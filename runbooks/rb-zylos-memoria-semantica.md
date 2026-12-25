# RB-zylos-memoria-semantica: Memória Semântica Local (F22)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F22 — Memória semântica local (ONNX) (PR #62, merge `19ceadc`)
**Componentes:** `crates/zylos-rag` (`embeddings_onnx.rs`, `indice.rs`, `formatos.rs`, `lib.rs`), `crates/zylos-tokens` (contagem de tokens pelo tokenizador do modelo de busca, com estimativa de 3 caracteres por token quando ele falta), `crates/zylos-ferramentas` (`documentos.*`, `memoria.*`), `apps/zylos-gateway/src/documentos_api.rs`, `apps/zylos-cli` (`modelos`), cockpit (aba Documentos, fontes no chat)
**Playbook Relacionado:** [`onboarding-devs.md`](../arquivo/operacao/playbooks/onboarding-devs.md) [VERIFICAR: não há playbook estratégico de memória/RAG; este é o mais próximo]
**POP Relacionado:** [`pop-memoria-trocar-modelo-reindexar.md`](../playbooks/pop-memoria-trocar-modelo-reindexar.md)
**SOAR:** nenhum
**Plano:** [PLANO-100 §F22](../docs/PLANO-100.md#f22-memória-semântica-local-de-verdade-5-a-6-dias) · **Status:** [TRACKRECORD §F22](../docs/TRACKRECORD.md#f22--memória-semântica-local-onnx) · **Resultado:** [`evals/rag/RESULTADO.md`](../evals/rag/RESULTADO.md)

> Os runbooks [`fase1-memory-system.md`](./fase1-memory-system.md) e [`fase2-memory-system.md`](./fase2-memory-system.md)
> tratam do `zylos-memory-system` antigo. A busca de documentos e a memória dos bots de hoje usam o
> motor descrito aqui.

---

## 1. Visão Geral

Busca por **palavras e significado**, toda local, em Rust, sem DLL do ONNX Runtime:

| Peça | O que é |
|---|---|
| Embeddings (22.1) | `multilingual-e5-large` int8 (padrão, 562 MB) ou `multilingual-e5-small` int8 (118 MB), rodando com `tract` na CPU; arquivos com SHA-256 fixo em `~/.zylos/modelos/<id>/` |
| Índice vetorial (22.2) | `sqlite-vec` (`vec0`, cosseno, por coleção) dentro do SQLite do índice |
| Busca híbrida (22.3) | FTS5/BM25 com raízes (Snowball PT) + vetor, fundidos por RRF ponderado (0,7/1, k=10); reordenador `jina-reranker-v2-base-multilingual` int8 (280 MB) nos 20 primeiros |
| Fatiamento (22.4) | Pedaços de 800 caracteres com 120 de sobreposição, por título, parágrafo e página |
| Memória do agente (22.5) | `memoria.buscar` usa o mesmo motor (`zylos_rag::do_ambiente`) |
| Citações (22.7) | `documentos.buscar` devolve `fontes`; evento `CUSTOM zylos.fontes`; o cockpit grava "Fontes: [1] ..." |
| Reindexação (22.8) | Hash por pedaço: só recalcula o que mudou; trocar o modelo reindexa a coleção sozinho |

Resultado de aceite: **88,0% acerto@5** em 200 perguntas (acerto@1 60%, MRR@10 0,712, ~2,5 s/consulta) com e5-large + reordenador; sem modelo (hashing) 53,5%.

---

## 2. Nível Senior

### 2.1 Decisões

| Decisão | Racional | Alternativa rejeitada |
|---|---|---|
| `tract` (Rust) em vez do ONNX Runtime | Nada de DLL para empacotar no Windows; regra "tudo em Rust" | `ort` com DLL |
| e5-large como padrão | 77% sozinho e 88% com o reordenador; e5-small fica em 72% | e5-small padrão (mais leve, abaixo da meta de 85%) |
| Reordenador só nos 20 primeiros, dividido entre núcleos | ~0,4 s por par num núcleo | Reordenar tudo |
| Download sob demanda com SHA-256 fixo | Arquivo diferente não carrega; instalador não incha | Embutir modelos no pacote |
| Sem modelo, cai para hashing (não falha) | O sistema funciona sem internet; a busca só fica pior | Recusar subir |
| Pedaço 800/120 | 72% × 68% contra 1.600 na avaliação | Pedaços maiores |

### 2.2 Riscos

- **Licença do reordenador:** `jina-reranker-v2-base-multilingual` é **CC-BY-NC-4.0 (uso não comercial)**. Uso comercial exige desligar (`ZYLOS_REORDENADOR=nenhum`) — a busca cai para a fusão palavras+vetor. Decisão de produto, não técnica.
- **Custo de CPU:** ~2,5 s por consulta com reordenador no runner do CI; máquinas fracas podem preferir e5-small ou desligar o reordenador.
- **Troca de modelo** reindexa coleções inteiras na próxima busca/indexação: planejar em coleções grandes ([`pop-memoria-trocar-modelo-reindexar.md`](../playbooks/pop-memoria-trocar-modelo-reindexar.md)).

---

## 3. Nível Pleno

### 3.1 Build, testes e avaliação

```bash
cargo test -p zylos-rag                                         # busca, reordenador (sem modelo pesado)
cargo run --release -p zylos-rag --example baixar_modelo        # baixa e confere os modelos (como o CI)
ZYLOS_MODELOS_DIR=$PWD/.modelos cargo test --release -p zylos-rag --test avaliacao --test modelo_local -- --nocapture
ZYLOS_ATUALIZAR_DOCS=1 cargo test --release -p zylos-rag --test avaliacao   # regrava evals/rag/RESULTADO.md
cargo test --release -p zylos-ferramentas --features memoria memoria
```

`tests/avaliacao.rs` falha abaixo de 85% no top 5. `ZYLOS_EXIGIR_MODELO=1` faz os testes de memória falharem sem modelo (CI `rag-modelo`). CI: jobs `rag-modelo` (Linux) e `rag-windows`.

### 3.2 Variáveis de ambiente

| Variável | Padrão | Efeito |
|---|---|---|
| `ZYLOS_EMBEDDINGS` | `auto` | `auto`: modelo local se já estiver na pasta, senão hashing (e o gateway baixa em segundo plano para a próxima subida). `local`/`onnx`/`e5`: modelo local, baixado no primeiro uso. `hash`: só hashing |
| `ZYLOS_MODELO_EMBEDDINGS` | `e5-large` | `e5-small` para o modelo leve |
| `ZYLOS_MODELOS_DIR` | `~/.zylos/modelos` | Pasta dos modelos |
| `ZYLOS_MODELOS_URL` | Hugging Face | Espelho (`<url>/<id do modelo>/...`); hash continua conferido |
| `ZYLOS_MODELOS_BAIXAR` | ligado | `0` impede o gateway de baixar em segundo plano |
| `ZYLOS_REORDENADOR` | ligado (se o modelo estiver presente) | `nenhum`/`0`/`nao`/`off`/`desligado` desliga |
| `ZYLOS_EMBEDDINGS_URL` + `ZYLOS_EMBEDDINGS_MODELO` (+ `ZYLOS_EMBEDDINGS_CHAVE`) | — | Usa um serviço remoto de embeddings em vez do local |
| `ZYLOS_DOCUMENTOS_DIR` | `~/.zylos/documentos` | Índice de documentos (`indice.db`), compartilhado com as ferramentas `documentos.*` |
| `ZYLOS_MEMORIA_DIR` | `~/.zylos/memoria` | Memória dos bots (`memoria.*`) |
| `ZYLOS_MEMORIA_SIMILARIDADE` | do crate | Similaridade mínima da memória |

### 3.3 CLI e API

```bash
zylos-cli modelos estado      # modelo local instalado?, embeddings em uso, reordenador em uso
zylos-cli modelos baixar      # baixa o modelo de ZYLOS_MODELO_EMBEDDINGS e o reordenador, conferindo o SHA-256
```
> O texto de ajuda de `modelos baixar` diz "multilingual-e5-small (~135 MB)", mas o código baixa o modelo de
> `ZYLOS_MODELO_EMBEDDINGS` (padrão e5-large) e o reordenador (`zylos_rag::baixar_modelo_local`).

| Rota (`/api/v1`) | Uso |
|---|---|
| `GET /documentos/colecoes` | Coleções, com o modelo de embeddings e os totais |
| `GET` / `DELETE /documentos/colecoes/:col` | Documentos da coleção / apagar a coleção |
| `POST /documentos/colecoes/:col/documentos` `{nome, texto \| base64}` | Indexa Markdown, texto, HTML, DOCX ou PDF (pelo nome; máx. 30 MB) |
| `DELETE /documentos/colecoes/:col/documentos?nome=...` | Tira um documento |
| `POST /documentos/colecoes/:col/buscar` `{consulta, limite}` | Busca híbrida |
| `POST /documentos/colecoes/:col/reindexar` | Refaz os vetores com o modelo atual: `{colecao, documentos, modelo}` |
| `POST /documentos/colecoes/:col/importar-rastreio` `{crawl_id}` | Indexa as páginas de um rastreamento |

Coleção inexistente → 404 com `problem+json`; consulta vazia → 422 `pedido-invalido`.

### 3.4 Troubleshooting

| Sintoma | Causa | Ação |
|---|---|---|
| `modelos estado` diz "não instalado" e a busca acha só por palavra | Sem modelo; caiu para hashing | `zylos-cli modelos baixar` e reiniciar o gateway |
| Log: "modelo de embeddings local ausente; usando hashing até ele ser baixado" | Primeira subida | Esperado; o gateway baixa em segundo plano e usa na próxima subida |
| Log: "não deu para baixar o modelo de embeddings; a busca segue por hashing" | Sem internet / espelho fora | `ZYLOS_MODELOS_URL` para espelho interno ou copiar a pasta de modelos |
| Modelo "não carrega" após cópia manual | SHA-256 diferente | Apagar a pasta do modelo e baixar de novo |
| Primeira busca depois de trocar o modelo demora | Reindexação automática da coleção | Esperado; ver o POP |
| Busca lenta (> 3 s) | Reordenador em CPU fraca | `ZYLOS_REORDENADOR=nenhum` ou `ZYLOS_MODELO_EMBEDDINGS=e5-small` |
| Aba Documentos 404 numa coleção | Coleção não existe (o cockpit cai na primeira) | Criar indexando um documento |

---

## 4. Nível Júnior

### 4.1 Ver se a busca por significado está ligada (1 min)
```bash
zylos-cli modelos estado
```
**Esperado:** `Modelo local multilingual-e5-large-q8: instalado (...)`, `Embeddings em uso: multilingual-e5-large-q8` (ou nome equivalente) e uma linha do reordenador. Se aparecer "não instalado — rode `zylos-cli modelos baixar`", siga 4.2.

### 4.2 Baixar os modelos (5–20 min, ~840 MB)
```bash
zylos-cli modelos baixar
```
**Esperado:** `Modelo pronto em <pasta>` para cada modelo e "O gateway passa a usá-lo na próxima vez que subir (coleções antigas são refeitas sozinhas)." Depois, reinicie o gateway ([`pop-gateway-restart.md`](../playbooks/pop-gateway-restart.md)).

### 4.3 Testar uma busca (1 min)
```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/documentos/colecoes/<colecao>/buscar \
  -H "Content-Type: application/json" -d '{"consulta":"quantos dias de férias tenho","limite":5}'
```
**Esperado:** resultados com o trecho mais relevante primeiro, mesmo sem a palavra exata.

### 4.4 Quando escalar

| Situação | Para quem |
|---|---|
| Avaliação abaixo de 85% no CI | Pleno responsável pelo `zylos-rag` |
| Uso comercial com o reordenador ligado | Victor (decisão de licença) |
| Download com hash que não confere no espelho oficial | Tech Lead |

---

## 5. Referências Cruzadas

- Código: `crates/zylos-rag/src/{lib,embeddings_onnx,indice,formatos}.rs`, `crates/zylos-ferramentas/src/{lib,memoria}.rs`, `apps/zylos-gateway/src/documentos_api.rs`, `apps/zylos-gateway/src/main.rs` (download em segundo plano), `apps/zylos-cli/src/main.rs` (`modelos`)
- Testes: `crates/zylos-rag/tests/{avaliacao,busca,modelo_local,reordenador}.rs`; dados em `evals/rag/`
- Plano: [PLANO-100 §F22](../docs/PLANO-100.md#f22-memória-semântica-local-de-verdade-5-a-6-dias) · Status: [TRACKRECORD §F22](../docs/TRACKRECORD.md#f22--memória-semântica-local-onnx)
- POP: [`pop-memoria-trocar-modelo-reindexar.md`](../playbooks/pop-memoria-trocar-modelo-reindexar.md)
- Desktop (pasta solta como coleção ainda pendente, 19.B7): [`rb-zylos-desktop-app.md`](./rb-zylos-desktop-app.md)

## Complemento de 2026-12-25: busca semântica (RAG): modelos, índice, pedaços

### Como usar (passo a passo simples)

1. Baixe os modelos locais com `zylos-cli modelos baixar`.
2. Confira o que está instalado com `zylos-cli modelos estado`.
3. Se o estado disser que o modelo não está instalado, baixe de novo e reinicie o gateway.
4. Para testar uma busca, use `POST /api/v1/documentos/colecoes/<colecao>/buscar` com `{"consulta": "...", "limite": 5}` numa coleção já existente.
5. Se a busca ficar lenta, desligue o reordenador ou use o modelo leve. `ZYLOS_REORDENADOR` e `ZYLOS_MODELO_EMBEDDINGS` são lidos ao iniciar o gateway: defina-os antes de subir o gateway.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli modelos baixar` | Baixa o modelo de `ZYLOS_MODELO_EMBEDDINGS` e o reordenador, conferindo o SHA-256; o gateway passa a usá-lo na próxima subida |
| `zylos-cli modelos estado` | Mostra se o modelo local está instalado e qual embedder o gateway vai usar |

| Variável | Padrão | Efeito |
|---|---|---|
| `ZYLOS_MODELOS_DIR` | `~/.zylos/modelos` | Pasta dos modelos |
| `ZYLOS_MODELO_EMBEDDINGS` | `e5-large` | `e5-small` para o modelo leve |
| `ZYLOS_REORDENADOR` | ligado se o modelo estiver presente | `nenhum` desliga o reordenador |
| `ZYLOS_RAG_PESOS_U8` | desligado | `1` converte os pesos u8 para i8 na carga |
| `ZYLOS_EXIGIR_MODELO` | desligado | `1` faz os testes falharem sem modelo |
| `ZYLOS_ATUALIZAR_DOCS` | desligado | `1` reescreve `evals/rag/RESULTADO.md` |
| `ZYLOS_CONFERIR_CACHE_MODELOS` | desligado | Liga a conferência do cache de modelos |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `zylos-cli modelos estado` diz "não instalado" | Sem modelo; caiu para hashing | `zylos-cli modelos baixar` e reiniciar o gateway |
| Modelo "não carrega" após cópia manual | SHA-256 diferente | Apagar a pasta do modelo e baixar de novo |
| Primeira busca depois de trocar o modelo demora | Reindexação automática da coleção | Esperado; aguarde |
| Busca lenta | Reordenador em CPU fraca | `ZYLOS_REORDENADOR=nenhum` ou `ZYLOS_MODELO_EMBEDDINGS=e5-small` (defina antes de subir o gateway) |
| Cache volta como esqueleto | Pasta e nomes existem, arquivos vazios ou truncados | Apagar os arquivos ruins e baixar de novo |

### Limites e riscos

- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- O e5-large int8 no `tract` levou 1970 s no primeiro documento da avaliação (47 pedaços) num runner AMD EPYC 7763 (Zen 3, só AVX2), contra 33 s num EPYC 9V74 com AVX-512.
- O cache de modelos confere só o tamanho dos arquivos; o SHA-256 é conferido ao carregar.
- O reordenador `jina-reranker-v2-base-multilingual` é CC-BY-NC-4.0 (uso não comercial).
- Pedaços de 800 caracteres com 120 de sobreposição, por título, parágrafo e página.
- A avaliação de 200 perguntas falha abaixo de 85% no top 5.
- O código não oferece um comando para isso: ligar o multimodal.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 22.1 | Embeddings ONNX locais: `tract` + tokenizers, e5-large (padrão) e e5-small, SHA-256 conferido | `crates/zylos-rag/src/embeddings_onnx.rs` |
| 22.2 | Índice vetorial `sqlite-vec` (`vec0`, cosseno, por coleção) dentro do SQLite do índice | `crates/zylos-rag/src/indice.rs` |
| 22.3 | Busca híbrida FTS5/BM25 com raízes (Snowball PT) + vetor, RRF ponderado (0,7/1, k=10) e reordenador jina-v2 nos 20 primeiros | `crates/zylos-rag/src/indice.rs` |
| 22.4 | Fatiamento melhor: pedaços de 800/120 por título, parágrafo e página | `crates/zylos-rag/src/indice.rs` |
| 22.5 | Memória do agente usa o mesmo motor | `crates/zylos-ferramentas/src/memoria.rs` |
| 22.6 | Conjunto de avaliação de 200 perguntas | `evals/rag/` |
| 22.7 | Citações no chat | `crates/zylos-ferramentas/src/documentos.rs` |
| 22.8 | Reindexação incremental: hash por pedaço | `crates/zylos-rag/src/indice.rs` |
| 22.9 | Modelo local rápido em CPU sem AVX-512 | `crates/zylos-rag/examples/perfil_modelo.rs` |
| 34.7 | RAG multimodal: figuras, tabelas e equações ligadas à seção | `zylos-rag/src/multimodal.rs` |
| F39.65 | Menos falha intermitente na instalação/local do RAG local (ONNX) | `crates/zylos-rag/src/cache_modelos.rs` |
| 47.5 | Ler mais formatos em Rust no `zylos-rag/src/formatos.rs`: XLSX e CSV (calamine)… | `crates/zylos-rag/src/formatos.rs` |
| 47.8 | Perguntar aos dados: ferramenta `dados.perguntar` sobre SQLite, Postgres e CSV … | `crates/zylos-ferramentas/src/dados.rs` |
| 57.8 | Limpeza do índice da 44.1: último uso renovado a cada acerto, fonte de execução… | `crates/zylos-rag/src/indice.rs` |
| 57.14 | Busca medida de verdade (aceite da 44.1): acerto nos 5 primeiros e posição do pr… | `crates/zylos-rag/src/indice.rs` |
| 66.6 | Busca por texto no acervo e referência auditável. Índice SQLite FTS5 por artigo… | `crates/zylos-juridico/src/indice.rs` |
| 78.11 | Busca nos documentos com mais de uma forma da pergunta em crates/zylos-rag: vari… | `crates/zylos-rag/src/indice.rs` |
