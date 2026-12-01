# Auditoria adversarial — F22 Memória semântica local (ONNX)

**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero) · **Data:** 2026-12-01 · **Base:** `master` em `69c6add` · **Máquina:** Windows 11, sem modelo local baixado
**Veredito: CHANGES_REQUIRED** (sem críticos técnicos; os dois aceites batem; há avisos de escopo e de rigor da avaliação)

> Auditoria #1 da auditoria dupla do AGENTS.md. O relatório v2 (`f22-audit-v2.md`) sai depois das correções.

## O que precisa ser verdade (tirado dos documentos)
- **PLANO-100 §F22:** tarefas 22.1 a 22.8.
  - 22.4: pedaços de 400 a 800 **tokens** com 15% de sobreposição.
  - 22.5: o teste instável é reescrito para ser determinístico.
  - 22.7: fontes **clicáveis** (documento, página, trecho).
  - 22.8: hash por arquivo **e** "vigia a pasta ligada no desktop (F19.B8)".
  - Aceite: 85% no top 5 nas 200 perguntas, no CI com o modelo local; a aba Documentos abre sem 404 e mostra coleções reais.
- **TRACKRECORD:** a fase está marcada ✅. Pelas regras 2, 4 e 5 isso exige execução real e critério medido igual ao plano. **AGENTS.md:** relatórios da auditoria dupla.

## O que conferi, com comando e saída

| # | Conferência | Comando | Saída observada |
|---|---|---|---|
| 1 | Aceite 1 no CI do **HEAD atual** (não só no `64eabe2` do PR #62) | `gh run view --job 142555521942 --log` (run 46622477999, headSha `69c6add`) | `multilingual-e5-large-q8 + jina-reranker-v2-base-multilingual-q8: acerto@1 60.0%, acerto@5 88.0%, MRR@10 0.712, 2196.6 ms/consulta`; `modelo_local_acerta_85_por_cento_no_top_5 ... ok`; hash-512: 53,5% [observado] |
| 2 | Recontagem do 88% | lista de perguntas fora do top 5 no log | 24 ids → 176/200 = 88,0%. Bate com `evals/rag/RESULTADO.md`, que tem a mesma lista de 24 [observado] |
| 3 | O teste falha sem modelo? | leitura de `tests/avaliacao.rs:226-277` e do `ci.yml` | `ZYLOS_EXIGIR_MODELO=1` no job, `assert_ne!` quando o modelo falta, `assert!(r.acerto5 >= 0.85)`, `assert_eq!(qs.len(), 200)`, cada trecho aparece 1 vez no documento [observado] |
| 4 | O conjunto de avaliação | `node ds.mjs evals/rag/perguntas.jsonl` | 200 perguntas, 200 ids únicos, 200 textos únicos, 19 dos 25 documentos usados (agente.md 38, FAQ 24…); 83/200 perguntas têm palavra de 5+ letras em comum com o trecho [observado] |
| 5 | Windows (`rag-windows` no HEAD) | log do job | `--lib` 12 passed; `modelo_local` 4 passed (464 s); `reordenador` 1 passed. Nenhum "pulado" [observado] |
| 6 | 22.5 no CI | log do `rag-modelo` | `busca_por_significado_acha_palavra_parecida ... ok`, `modelo_local_acha_sinonimo_sem_palavra_em_comum ... ok` [observado]. O teste roda 5 vezes com o modelo fixo (hash) e compara as respostas: é determinístico [observado no código, `memoria.rs:499-541`] |
| 7 | 22.2, 22.8 e migração, local | `cargo test -p zylos-rag --test busca` | 5 passed (incluindo `documento_alterado_so_recalcula_as_fatias_que_mudaram` e `indice_da_versao_anterior_e_migrado`) [observado] |
| 8 | Mordida M3: reaproveitamento de vetores | cópia, `indice.rs:573` `antigos.insert(...)` → descartado; sha `bbda0b1a…` → `ae050ba7…` | `documento_alterado_so_recalcula_as_fatias_que_mudaram ... FAILED` (busca.rs:215). A suíte morde; o repositório ficou em `bbda0b1a…` [observado] |
| 9 | Aceite 2, gateway real | `zylos-gateway` em HOME isolado, porta 18731, `ZYLOS_MODELOS_BAIXAR=0`; cliente `fetch` do Node | `GET /documentos/colecoes` → 200 `{"colecoes":[],"modelo":"hash-512"}`; `POST /rh/documentos` → 201 (`pedacos:2`); listagem → 200 com a coleção `rh`; buscar "quantos dias de férias tenho" → seção "Férias" em 1º (`por_palavras:1, por_significado:1`); coleção inexistente → 404 `application/problem+json` [observado] |
| 10 | 22.7 no código | `execucao_ao_vivo.rs:441-463` | cada fonte vira `<details>` com `[n]`, citação (documento › seção · p.) e o trecho ao expandir. Teste `fontes_aparecem_sem_repetir_e_ficam_na_resposta` [observado no código, cockpit não rodado] |

## Achados

### Críticos
Nenhum técnico. Quanto ao processo: a fase está ✅ no TRACKRECORD sem `f22-audit.md` e `f22-audit-v2.md` em `evals/audits/`. A regra do AGENTS.md proíbe declarar fase concluída assim. Este relatório é o #1; **até sair o v2 APPROVED, o status correto não é ✅.**

### Avisos
- **A1. A 22.8 está pela metade e marcada ✅.** O plano pede "vigia a pasta ligada no desktop (F19.B8)". Não há vigia de arquivos: nenhuma dependência `notify` e nenhum vigia em `documentos_api.rs`, no desktop ou em `zylos-rag`. A F19.B8 ainda está 🟡. A linha da 22.8 nem menciona a lacuna. Ou implementar, ou registrar a parte como ➖ ou ⏸️ com motivo.
- **A2. A unidade do fatiamento difere do plano.** O plano pede 400 a 800 **tokens**; o código usa `TAMANHO: usize = 800` **caracteres** (`indice.rs:24-26`), cerca de 200 tokens. A escolha tem medição (800 > 1.600 caracteres, 72% x 68%), mas o TRACKRECORD escreve "800/120" sem unidade e não registra o desvio.
- **A3. A avaliação foi ajustada no próprio conjunto de teste.** Modelo, reordenador, pesos da fusão (0,7, k=10), 20 reordenados e tamanho do pedaço foram escolhidos medindo nas mesmas 200 perguntas do aceite (log de 2026-11-30). Não existe conjunto separado. O corpus é a documentação do próprio zylos, e a margem sobre a meta é de **6 perguntas** (176 contra 170). O 88% é verdadeiro sobre este conjunto [observado], mas a generalização é [apenas-crida].
- **A4. Licença do reordenador padrão.** `jina-reranker-v2` é CC-BY-NC-4.0 (uso não comercial), documentado em `docs/documentos.md:34` e `embeddings_onnx.rs:594`. O plano pedia licença conferida (MIT/Apache). O "ok para uso pessoal" do log não está atribuído a uma decisão do Victor. Num release 2.0 com download automático pelo gateway (`main.rs:214-235`), isso precisa de decisão registrada.
- **A5. 22.7 "clicáveis".** As fontes expandem o trecho (`<details>`), mas não abrem o documento. Aceitável como leitura do plano; precisa ficar explícito.
- **A6. Os 3 modos** (sem login, com `ZYLOS_AUTH_SECRET`, multi-tenant) da regra 5 não têm evidência na linha da fase. Só o modo local sem login foi conferido.

### Notas
- **N1.** Contador de progresso do teste com erro de 1: em `avaliacao.rs:127-133` o `eprintln!` sai antes de pontuar a pergunta corrente. O log do CI mostra "200 de 200 perguntas, 175 no top 5" quando o real é 176. Só cosmético; a métrica final está certa.
- **N2.** Sem modelo baixado, o padrão `auto` cai para hashing (53,5%). O aviso é `tracing::info` e o download roda em segundo plano, valendo na próxima subida. A API mostra `"modelo":"hash-512"`, então é transparente, mas é um modo degradado silencioso para quem não lê o log.
- **N3.** No Windows a avaliação de 200 perguntas não roda (passou de 2 h). Só os testes do modelo rodam lá, e o aceite numérico vem só do Linux.
- **N4.** O `curl` do Git Bash corrompeu acentos no corpo JSON (400 "invalid unicode code point"). Com `fetch` do Node funcionou. É do ambiente de linha de comando, não do produto.

## O que não pude conferir aqui, e por quê
- **A avaliação de 200 perguntas com o modelo, rodada pelo auditor:** o e5-large (562 MB) e o jina-v2 (280 MB) não estavam na máquina; baixar 842 MB e indexar por cerca de 20 min de CPU ficou fora do orçamento. Foi usado o log do CI do HEAD, artefato observado mas não recomputado localmente.
- **Cockpit e desktop visualmente** (aba Documentos renderizada, fontes no chat): só API e código conferidos.
- **Os 3 modos de autenticação:** não testados.

## Para chegar a APPROVED
1. Resolver a 22.8: implementar o vigia, ou registrar o pedaço como dependente da F19.B8 e mudar o status da tarefa.
2. Registrar no TRACKRECORD a unidade do fatiamento (caracteres) e o desvio do plano.
3. Decisão do Victor sobre a licença NC do reordenador padrão.
4. Opcional, recomendado: um conjunto separado (por exemplo 50 perguntas sobre outro corpus) para medir generalização.
5. Gerar o `f22-audit-v2.md` e atualizar o HANDOFF; manter a fase em 🟡 até lá.
