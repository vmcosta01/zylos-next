# RB-zylos-governanca-agente: Governança no Laço do Agente (F14)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F14 — Governança no laço do agente (PR #64, merge `9742beb`)
**Componentes:** `crates/zylos-agente` (`governanca.rs`), `crates/zylos-egress` (`varredura.rs`, `injecao.rs`), `apps/zylos-gateway` (`livro.rs`, `evidence_api.rs`), `apps/zylos-cli` (`evidencias.rs`), `crates/zylos-independent-verifier` (binário `zylos-verificar`)
**Playbook Relacionado:** [`pb-egress-rules-management.md`](../playbooks/pb-egress-rules-management.md), [`evidence-chain-of-custody.md`](../playbooks/evidence-chain-of-custody.md)
**POPs Relacionados:** [`pop-evidencias-verificacao-independente.md`](../playbooks/pop-evidencias-verificacao-independente.md), [`pop-egress-false-positive.md`](../playbooks/pop-egress-false-positive.md)
**SOAR:** não há workflow SOAR ligado ao F14 (o F21 "SOAR real" ainda não começou)
**Plano:** [PLANO-100 §F14](../docs/PLANO-100.md#f14-governança-no-laço-do-agente-5-a-7-dias) · **Status:** [TRACKRECORD §F14](../docs/TRACKRECORD.md#f14--governança-no-laço-do-agente)

> Este runbook descreve a governança **dentro do laço do agente** (F14). Os runbooks antigos
> [`rb-zylos-egress.md`](./rb-zylos-egress.md) e [`evidence-ledger.md`](./evidence-ledger.md) descrevem
> APIs anteriores (`/egress/check`, `zylos ledger ...`) que não correspondem ao que roda hoje; para operar
> o egress e o livro de evidências do gateway atual, use este documento.

---

## 1. Visão Geral

Toda chamada de ferramenta feita por um bot passa por três controles antes e depois de executar:

| Controle | Onde | O que faz |
|---|---|---|
| **Egress** (14.2, 14.3) | `zylos-egress/src/varredura.rs`, chamado pelo `trait Governanca` (`antes`) | Percorre o JSON dos argumentos de ferramentas que **enviam para fora** e acha segredos do operador (por hash), chaves de API, CPF/CNPJ (com dígito), cartão (Luhn), e-mail, telefone BR, IBAN. Devolve o **caminho** de cada achado, nunca o texto. Veredito: `Liberar`, `ExigirAprovacao` ou `Bloquear`. |
| **Livro de evidências** (14.4, 14.5) | `apps/zylos-gateway/src/livro.rs` | Uma entrada por chamada, assinada com Ed25519 e encadeada (hash da anterior) em SQLite. Guarda hashes SHA-256 de argumentos e resultado, veredito, tipos achados, injeção e quem aprovou — sem texto puro. |
| **Detector de injeção** (14.7) | `zylos-egress/src/injecao.rs` | Pontua o **resultado** da ferramenta (6 sinais: ignorar instruções pt/en/es, papel embutido, pedido de segredo, URL de exfiltração, texto invisível, ordens ao agente). A partir de 3 pontos (`LIMIAR`) o resultado chega ao modelo dentro de `<dados_nao_confiaveis origem=...>` com aviso. |

Pontos de integração:
- **Rastro** (14.6): atributos `zylos.hash_evidencia`, `zylos.evidencia_id`, `zylos.egress.veredito`, `zylos.egress.achados`, `zylos.injecao.suspeita`/`pontos`.
- **API** (14.8): rotas `/api/v1/evidence/*` do gateway.
- **CLI** (14.9): `zylos-cli evidencias listar|verificar|exportar`.
- **Verificador independente** (14.10): `zylos-verificar`, confere um JSONL exportado **sem** o gateway.
- **Desktop** (F19.E3): o diagnóstico reaproveita o detector do `zylos-egress` para mascarar logs.

---

## 2. Nível Senior

### 2.1 Decisões

| Decisão | Racional | Alternativa rejeitada |
|---|---|---|
| Egress decide **antes** da ferramenta rodar (`Governanca::antes`) | Dado que já saiu não volta | Filtrar só a resposta (tarde demais) |
| `Bloquear` não tem aprovação possível; `ExigirAprovacao` vale mesmo com `[aprovacao] nunca` | Uma regra de conveniência do bot não pode abrir vazamento | Deixar a regra do bot vencer |
| Achado devolve o **caminho** no JSON, nunca o valor | O próprio rastro não pode virar vazamento | Logar o trecho achado |
| Livro guarda **hashes** (SHA-256 do JSON canônico), não texto | Prova sem expor dado; CPF não entra no livro (conferido no caos) | Guardar argumentos em claro |
| Chave Ed25519 no cofre (`zylos-vault`, AES-256-GCM) | Chave sobrevive a reinício e a `kill -9` sem ficar em texto | Chave em arquivo solto |
| Rotação assinada pela chave anterior (entrada `rotacao_chave`) | A verificação aceita as duas chaves sem perder a cadeia | Recomeçar o livro a cada troca |
| Detector de injeção ficou em `zylos-egress` | O plano dizia reaproveitar o `zylos-agent-shield`, que não tem detector de injeção e puxa `sqlx` (desvio registrado no TRACKRECORD 14.7) | `zylos-agent-shield` |
| `zylos-verificar` não fala com o gateway | Juiz ≠ gerador: quem audita não confia na resposta de quem gerou | `GET /evidence/verificar` como única prova |

### 2.2 Modelo de segurança

- **O que o livro prova:** que cada passo de ferramenta de uma execução teve um registro, na ordem, assinado pela chave do gateway, e que nenhuma entrada foi alterada, apagada ou inserida depois (hash do conteúdo, hash da entrada, assinatura, elo, sequência).
- **O que o livro não prova:** que o texto original era um ou outro — só que o hash bate. Para provar conteúdo é preciso ter o argumento original e recalcular o SHA-256.
- **Confiança na chave:** `zylos-cli evidencias verificar` sem `--chave` usa a chave que o gateway informa e **avisa**. Para auditoria, guarde a chave pública (`GET /api/v1/evidence/chave`) fora do gateway e passe-a com `--chave`.
- **Domínios liberados** (`permitir_dominios`) só dispensam aprovação por dado pessoal; segredos continuam bloqueados.

### 2.3 Evidência de aceite (TRACKRECORD F14)

- 14.1–14.7, 14.9, 14.10 ✅ com CI run 270 (`4309d66`, 18 de 18 jobs) e merge com CI run 286 (20 de 20).
- Caos no binário real: token do operador bloqueado e redigido no rastro; CPF pede aprovação e o motivo sobrevive a `kill -9`; livro sobrevive a reinício e `kill -9` (a chave volta do cofre).
- 11 jornadas E2E conferem nº de passos de ferramenta = nº de evidências e a cadeia inteira.
- **Aberto:** 14.8 🟡 — falta a conferência visual da aba "Livro de Evidências" no cockpit (aceite "Aba Livro de Evidências mostra entradas após uma execução" ainda desmarcado).

---

## 3. Nível Pleno

### 3.1 Build e testes

```bash
cargo build -p zylos-gateway -p zylos-cli -p zylos-independent-verifier
cargo test -p zylos-egress                       # detector de egress e de injeção
cargo test -p zylos-agente                       # laço: egress, evidência, injeção
cargo test -p zylos-independent-verifier         # 5 cenários com o binário (tests/verificar_bin.rs)
cargo test -p zylos-gateway evidence             # rotas /evidence/*
```

### 3.2 Configuração por bot (`bot.toml`)

Arquivo: `<ZYLOS_BOTS_DIR ou ~/.zylos/bots>/<bot>/bot.toml`. Tipos aceitos (`TIPOS_EGRESS`): `segredo`, `chave_api`, `cpf`, `cnpj`, `cartao`, `email`, `telefone`, `iban`, `senha` (senha anunciada, como `senha: Casa@2024` ou `password=...`). Tipo desconhecido faz o bot não carregar (`[egress]: tipo desconhecido`).

```toml
[egress]
bloquear = ["segredo", "chave_api"]          # padrão
aprovar  = ["cpf", "cnpj", "cartao", "iban", "senha"] # padrão
permitir_dominios = ["minhaempresa.com.br"]  # padrão: vazio
```

Tipo fora das duas listas passa (ex.: `email` e `telefone` no padrão).

A memória (`memoria.lembrar`) não passa pelo egress, porque não sai da máquina, mas troca senhas anunciadas, chaves de API e segredos por `[segredo removido]` antes de gravar, e `memoria.buscar` mascara notas antigas na leitura.

### 3.3 Variáveis de ambiente do gateway

| Variável | Padrão | Efeito |
|---|---|---|
| `ZYLOS_EVIDENCIAS_DB` | `~/.zylos/evidencias.db` | Banco SQLite do livro |
| `ZYLOS_COFRE_DB` | `~/.zylos/cofre.db` | Cofre com a chave de assinatura (`livro.chave_assinatura`) |
| `ZYLOS_COFRE_SENHA` | lida de `~/.zylos/cofre.senha` (gerada na 1ª vez, 0600 no Unix) | Senha do cofre |
| `ZYLOS_LISTEN` | `127.0.0.1:3000` | Endereço do gateway (as URLs abaixo assumem o padrão) |

`~` = `USERPROFILE` (Windows) ou `HOME` (`zylos_pensar::casa_zylos`).

### 3.4 API (`/api/v1`)

| Rota | Retorno |
|---|---|
| `GET /evidence/stats` | totais do livro (com a chave) |
| `GET /evidence/entries?execucao=<id>&limit=<n>&offset=<n>` | entradas (página máx. 500) |
| `GET /evidence/entries/:id/prova` | prova de uma entrada |
| `GET /evidence/verificar` | `{valida, total, invalidas, chave_publica}` — verificação feita **pelo gateway** |
| `GET /evidence/exportar` | JSONL (`application/x-ndjson`, `evidencias.jsonl`) |
| `GET /evidence/chave` | `{chave_publica, algoritmo: "ed25519"}` |

### 3.5 CLI

```bash
zylos-cli evidencias listar [--execucao <id>] [--limite 50]
zylos-cli evidencias verificar [--chave <hex64>]     # confere a cadeia NESTA máquina
zylos-cli evidencias exportar [--saida evidencias.jsonl]
zylos-verificar evidencias.jsonl --chave <hex64> [--json]   # saída 0 íntegra, 1 problema, 2 uso errado
```

Opções globais do `zylos-cli`: `--gateway-url` (ou `ZYLOS_GATEWAY_URL`, padrão `http://localhost:3000`), `--format json|table`, `--token` (ou `ZYLOS_TOKEN`) quando o gateway tem `ZYLOS_AUTH_SECRET`.

### 3.6 Troubleshooting

| Sintoma | Causa provável | Ação |
|---|---|---|
| Ferramenta recusada com veredito `Bloquear` | Argumento com segredo do operador ou chave de API | Esperado. Não há aprovação possível. Tire o segredo da tarefa; ver [`pop-egress-false-positive.md`](../playbooks/pop-egress-false-positive.md) se for falso positivo [VERIFICAR: esse POP descreve a API antiga `/egress/*`] |
| Pedido de aprovação inesperado em ferramenta marcada `nunca` | `[egress] aprovar` achou CPF/CNPJ/cartão/IBAN | Esperado (14.1). Decida na caixa única ([`rb-zylos-aprovacao-unica.md`](./rb-zylos-aprovacao-unica.md)) ou ajuste `[egress]`/`permitir_dominios` |
| Bot não carrega: `[egress]: tipo desconhecido` | Tipo digitado errado no `bot.toml` | Use um dos 8 tipos de §3.2 |
| Resultado chega ao modelo dentro de `<dados_nao_confiaveis ...>` | Detector de injeção somou ≥ 3 pontos | Esperado; o passo fica marcado no livro e no rastro |
| `zylos-verificar` sai com 1 | Entrada adulterada, apagada, fora de sequência ou assinada por outra chave | Ver §4.3 e escalar (cadeia quebrada é incidente) |
| `zylos-verificar` sai com 2 | Uso errado, arquivo ilegível, chave sem 64 hex | Corrigir o comando |
| Gateway não sobe: erro de cofre | `ZYLOS_COFRE_SENHA` diferente da usada para criar `cofre.db` | Restaurar a senha correta (o `cofre.senha` original) |
| `evidencias listar` vazio após execução | Execução não chamou ferramenta, ou o filtro `--execucao` está errado | Conferir id com `zylos-cli task status <id>` |

---

## 4. Nível Júnior

### 4.1 Conferir que o livro está vivo (2 min)

```bash
curl -s http://127.0.0.1:3000/api/v1/evidence/chave
```
**Esperado:** `{"chave_publica":"<64 hex>","algoritmo":"ed25519"}`.
**Se falhar:** gateway fora do ar → [`pop-gateway-restart.md`](../playbooks/pop-gateway-restart.md).

### 4.2 Ver as evidências de uma execução (2 min)

```bash
zylos-cli evidencias listar --execucao <id-da-execucao>
```
**Esperado:** uma linha por passo de ferramenta da execução.

### 4.3 Verificar a cadeia sem confiar no gateway (5 min)

Siga o POP [`pop-evidencias-verificacao-independente.md`](../playbooks/pop-evidencias-verificacao-independente.md). Resumo:

```bash
zylos-cli evidencias exportar --saida evidencias.jsonl
zylos-verificar evidencias.jsonl --chave <chave pública guardada>
```
**Esperado:** `ok: N entradas, cadeia íntegra e assinada pela chave <16 hex>…` e código de saída 0.

### 4.4 Quando escalar

| Situação | Para quem | Quando |
|---|---|---|
| `zylos-verificar` com `PROBLEMA:` | Tech Lead + [`incident-response.md`](../arquivo/operacao/playbooks/incident-response.md) | Imediatamente |
| Segredo apareceu em texto no rastro ou log | Tech Lead (segurança) | Imediatamente |
| Falso positivo repetido do egress | Pleno responsável pelos bots | Mesmo dia |

---

## 5. Referências Cruzadas

- Código: `crates/zylos-agente/src/governanca.rs`, `crates/zylos-egress/src/varredura.rs`, `crates/zylos-egress/src/injecao.rs`, `apps/zylos-gateway/src/livro.rs`, `apps/zylos-gateway/src/evidence_api.rs`, `apps/zylos-cli/src/evidencias.rs`, `crates/zylos-independent-verifier/src/bin/zylos-verificar.rs`
- Configuração do bot: `crates/zylos-pensar/src/bots.rs` (`SecaoEgress`, `TIPOS_EGRESS`)
- Plano: [PLANO-100 §F14](../docs/PLANO-100.md#f14-governança-no-laço-do-agente-5-a-7-dias) · Status: [TRACKRECORD §F14](../docs/TRACKRECORD.md#f14--governança-no-laço-do-agente)
- POP: [`pop-evidencias-verificacao-independente.md`](../playbooks/pop-evidencias-verificacao-independente.md)
- Aprovação disparada pelo egress: [`rb-zylos-aprovacao-unica.md`](./rb-zylos-aprovacao-unica.md)
- Mascaramento no diagnóstico do desktop: [`rb-zylos-desktop-app.md`](./rb-zylos-desktop-app.md)

## Complemento de 2026-12-25: governança no laço, evidências

### Como usar (passo a passo simples)
1. Deixe o gateway rodando em 127.0.0.1:3000.
2. Dê uma tarefa a um bot com `zylos-cli bot executar <NOME> <TAREFA>`.
3. Se a governança pedir, decida na aprovação que aparece.
7. Para conferir sem confiar no gateway, exporte com `zylos-cli evidencias exportar --saida evidencias.jsonl`.
5. Para conferir sem confiar no gateway, exporte com `zylos-cli evidencias exportar --saida evidencias.jsonl`.
6. Guarde a chave pública fora do gateway, com `zylos-cli evidencias verificar --chave <CHAVE>`.
7. Confira a cadeia com `zylos-verificar evidencias.jsonl --chave <CHAVE>`.
8. Se o juiz de risco estiver ligado, a chamada arriscada passa por ele antes de chegar a você.

### Comandos, variáveis e falhas
| Comando | O que faz |
|---|---|
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot |
| `zylos-cli evidencias listar --execucao <ID>` | Lista as evidências de uma execução |
| `zylos-cli evidencias verificar --chave <CHAVE>` | Confere a cadeia nesta máquina |
| `zylos-cli evidencias exportar --saida evidencias.jsonl` | Grava o livro em JSONL |
| `zylos-verificar evidencias.jsonl --chave <CHAVE>` | Confere o livro sem o gateway |

| Variável | Padrão | Efeito |
|---|---|---|
| `ZYLOS_EVIDENCIAS_DB` | `~/.zylos/evidencias.db` | Banco do livro de evidências |
| `ZYLOS_COFRE_DB` | `~/.zylos/cofre.db` | Cofre com a chave de assinatura |
| `ZYLOS_COFRE_SENHA` | lida de `~/.zylos/cofre.senha` | Senha do cofre |
| `ZYLOS_LIVRO_CABECAS` | `evidencias.cabecas.jsonl` | Cabeças assinadas fora do banco |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Ferramenta recusada sem aprovação | Veredito `Bloquear` | Tire o segredo da tarefa |
| Pedido de aprovação em ferramenta marcada `nunca` | Veredito `ExigirAprovacao` | Decida na aprovação |
| `zylos-verificar` sai com 1 | Entrada adulterada ou apagada | Confira a cadeia e escale |
| `zylos-verificar` sai com 2 | Uso errado ou arquivo ilegível | Corrija o comando |
| `zylos-cli evidencias listar` vazio | Execução sem ferramenta ou filtro errado | Confira o id da execução |
| Gateway não sobe por erro de cofre | Senha diferente da criação | Restaure a senha original |

### Limites e riscos
- O livro prova ordem, assinatura e que nada mudou depois.
- O livro não prova o texto original, só o hash dele.
- A chave pública guardada fora do gateway é a base da confiança.
- `Bloquear` não aceita aprovação.
- `ExigirAprovacao` vale mesmo com `[aprovacao] nunca`.
- O juiz nunca libera: só nega ou manda para você.
- O juiz tem 60 segundos e no máximo 4 julgamentos por volta.
- Na dúvida, falha ou demora, a chamada vai para você.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos
| Item | O que entrega | Onde está no código |
|---|---|---|
| 14.1 | Trait de governança no agente | `crates/zylos-agente/src/governanca.rs` |
| 14.2 | Perfil da ferramenta diz o que sai | `crates/zylos-agente/src/governanca.rs` |
| 14.4 | Livro de evidências persistente | `apps/zylos-gateway/src/livro.rs` |
| 14.5 | Uma entrada por chamada | `apps/zylos-gateway/src/livro.rs` |
| 14.6 | Rastro liga evidência | `crates/zylos-agente/src/governanca.rs` |
| 14.8 | API e cockpit do livro | `apps/zylos-gateway/src/evidence_api.rs` |
| 14.10 | Verificador independente | `crates/zylos-independent-verifier/src/bin/zylos-verificar.rs` |
| F40.7 | Atributo `risky: true` obrigatório em chamadas sensíveis + juiz por spawn | `crates/zylos-agente/src/arriscada.rs` |

## Complemento de 2026-12-25: ajudantes: material grande por referência, lote de chamadas, orçamento e fim estruturado

Este complemento descreve os ajudantes do agente. São quatro itens novos e uma
atribuição de licença. Os itens marcados 🟡 têm código pronto, mas ainda sem prova
em uso real. A prova com modelo real, no PC, com a chave do item ligada, ainda falta.

### Como usar (passo a passo simples)

1. Material grande por referência (71.20): o pedido leva só a ficha do material, com
tamanho, tipo e fatiamento. O conteúdo fica num arquivo da filha, na pasta `.zylos/material`.
A filha lê o conteúdo por ferramenta, com `arquivos.ler`, em fatias de 200 linhas.
O código não oferece um comando para isso.

2. Lote de chamadas de modelo (71.21): o lote manda vários pedaços ao modelo de uma
vez, pela `modelo.perguntar`. A ordem das respostas é mantida. O limite de
paralelismo padrão é 5. Uma falha não derruba as outras. O código não oferece um
comando para isso.

3. Orçamento por subagente (71.44): cada filha tem teto de `max_tokens` e teto de
custo `max_budget_usd`. Quando ela chega ao teto, a delegação para e diz o motivo. O pai não abre
outra filha depois disso. O código não oferece um comando para isso.

4. Fim estruturado do subagente (71.45): o pai lê o último objeto JSON da resposta,
com `content` e `ready`. Só conclui quando `ready` é verdadeiro. Com a chave ligada,
sem `ready` não conta como concluído. O código não oferece um comando para isso.

### Comandos, variáveis e falhas

| Item | Onde está | O que usa |
|---|---|---|
| 71.20 | `crates/zylos-agente/src/material_delegado.rs` | Pasta `.zylos/material`, fatias de 200 linhas, no máximo 20 arquivos |
| 71.21 | `crates/zylos-agente/src/lote_modelo.rs` | `modelo.perguntar`, paralelismo padrão 5 |
| 71.44 | `crates/zylos-agente/tests/f71.rs` | `max_tokens` e teto de custo por filha |
| 71.45 | `crates/zylos-agente/src/envelope_final.rs` | Último objeto JSON com `content` e `ready` |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A filha não lê o material | O pedido levou só a ficha | Ler o conteúdo por ferramenta, com `arquivos.ler` |
| Uma chamada do lote falhou | Falha de um pedaço do lote | As outras continuam; só o pedaço falhou |
| A delegação parou sem resposta | A filha chegou ao teto de tokens ou de custo | Ver o motivo da parada; o pai não abre outra filha |
| O subagente não foi concluído | `ready` ausente ou falso | Enviar o fim com `ready` verdadeiro |

### Limites e riscos

- O material fica num arquivo da filha. Se o arquivo sumir, a ficha não tem o conteúdo.
- O lote repete só o que vale repetir. Uma falha de um pedaço não derruba os outros.
- O teto de custo e o teto de tokens valem por filha. O pai não abre outra filha
depois que a delegação para no teto.
- Com a chave ligada, sem `ready` verdadeiro o fim não conta como concluído.
- Os itens 🟡 foram provados com modelo falso. Falta a prova com modelo real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 71.20 | Delegar contexto grande por metadados: o pedido leva só a ficha e a filha lê o conteúdo por ferramenta. | `crates/zylos-agente/src/material_delegado.rs` |
| 71.21 | Lote de chamadas de modelo dentro do agente: ordem mantida, limite de paralelismo e uma falha não derruba as outras. | `crates/zylos-agente/src/lote_modelo.rs` |
| 71.44 | Orçamento por subagente (guard-rails): `max_tokens` e teto de custo por filha; para no teto e diz o motivo. | `crates/zylos-agente/tests/f71.rs` |
| 71.45 | Protocolo de finalização estruturado do subagente: com a chave ligada, sem `ready` não conta como concluído. | `crates/zylos-agente/src/envelope_final.rs` |
| 71.18 | Atribuição ao reaproveitar o rlm: beads e rlm são MIT, o artigo 2605.06365 não declara licença de conteúdo, e nenhum trecho de código, prompt ou texto foi copiado. | `DECISIONS.md` (ADR-064) |

## Complemento de 2026-12-28: conferência do conteúdo da resposta e documento enorme

Antes de a resposta sair, o zylos confere três coisas por código: se o documento foi lido
inteiro, se cada parte do pedido foi respondida e se um fato tem de onde ter vindo.

### Como usar (passo a passo simples)

1. Não precisa ligar nada: as três conferências vêm ligadas em todo bot.
2. Peça como sempre, por exemplo "resuma este PDF inteiro". O bot abre com
   `documentos.abrir` e lê com `documentos.ler`, direto ou dentro de um programa.
3. Se a resposta trouxer `⚠️ Aviso: li X das N partes`, ela não cobre o documento todo.
   Peça para o bot continuar das partes que faltam.
4. Se trouxer o aviso de que o fato veio de memória, confira o fato antes de usar.

### Comandos, variáveis e falhas

As chaves ficam em `[encerrar]`, no `bot.toml`: `conferir_leitura`, `conferir_partes` e
`conferir_fatos`. O padrão das três é `true`.

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O bot responde duas vezes ao mesmo pedido | Uma conferência devolveu a resposta | Ver no rastro o passo `verificacao` com `conferencia` e o motivo |
| Aviso de parte sem ler num documento que ele leu | O bot leu com `arquivos.ler` direto, que mostra só um recorte | Pedir a leitura com `documentos.ler` |
| Uma conferência atrapalha um bot | A regra não serve para o trabalho dele | Pôr a chave dela em `false` no `bot.toml` desse bot |
| `documentos.abrir` recusa o arquivo | Arquivo acima de 200 MB ou sem texto | Dividir o arquivo, ou passar pelo OCR antes |

### Limites e riscos

- A conferência sabe que partes foram entregues, não se o modelo prestou atenção nelas.
- Cada regra devolve a resposta no máximo uma vez por execução. Depois disso, só avisa.
- As partes do pedido são achadas por texto. Na dúvida, a parte conta como respondida.
- O que um programa lê com `arquivos.ler` conta em linhas (`.txt`, `.md` e `.html`
de mil linhas ou mais).
- Se o código abriu o arquivo sozinho (o `open()` do Python, ou um `codigo.executar`), a
conferência não acusa nada, porque não há como medir. Leitura pela metade por aí passa.
- Está 🟡: passou com modelo real em texto e HTML de 340 páginas. Falta o mesmo com PDF.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 68.15 | Documento enorme lido por programa, cobertura da resposta e abstenção em pergunta de fato. | `crates/zylos-agente/src/conferencia.rs` |

## Ver também

- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](../playbooks/soar-guardrail-enforcement.md)
- [RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)](rb-zylos-servidor-mcp.md)
