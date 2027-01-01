# RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F15 — Aprovação única (PRs #77 e #79)
**Componentes:** `crates/zylos-approval` (`schema.rs`, `politica.rs`, `regras.rs`, `store.rs`), `apps/zylos-gateway` (`approvals_api.rs`, `caixa_aprovacoes.rs`, `api_auth.rs`, `sentinel_runtime.rs`), `crates/zylos-pensar/src/bots.rs` (`[aprovacao]`), cockpit (painel HITL, Inbox, painel do Sentinela)
**Playbook Relacionado:** [`pb-approval-gate-setup.md`](../playbooks/pb-approval-gate-setup.md)
**POP Relacionado:** [`pop-approval-decide.md`](../playbooks/pop-approval-decide.md) (passos de API atualizados para as rotas do F15)
**SOAR:** [`soar-approval-timeout.md`](../docs/soar/soar-approval-timeout.md) [VERIFICAR: descreve o comportamento anterior ao prazo do F15.6]
**Plano:** [PLANO-100 §F15](../docs/PLANO-100.md#f15-aprovação-única-4-a-5-dias) · **Status:** [TRACKRECORD §F15](../docs/TRACKRECORD.md#f15--aprovação-única)

> Complementa [`rb-zylos-approval.md`](./rb-zylos-approval.md) (crate). Este runbook é o da **operação**
> da caixa única: rotas `/aprovacoes`, regras lembradas, prazo, lote e Sentinela.

---

## 1. Visão Geral

Até o F15 havia três filas de aprovação (`zylos-hitl`, o store em memória do `zylos-live-comm` e o SQLite do `zylos-approval`) e um hash duplicado no `zylos-task-durability`. Agora:

- **Um tipo:** `ApprovalRequest` (com `tenant`, `dono`, `execucao_id`, `passo`, `hash_equivalencia`, `motivos_json`, `nivel`, `canal_origem`, `decidido_por`). Teste de arquitetura: `crates/zylos-approval/tests/arquitetura.rs`.
- **Uma fila:** o SQLite do `zylos-approval` no gateway. Pausas do agente (caixa das execuções) e remediações do Sentinela que esperam uma pessoa entram nela.
- **Uma rota:** `GET/POST /api/v1/aprovacoes...`. As antigas seguem por uma versão com cabeçalhos `Deprecation: true` e `Link: </api/v1/...>; rel="successor-version"`.
- **Regras lembradas** com escopo (um bot ou todos), alvo (pares nos argumentos), validade e revogação com histórico.
- **Prazo:** lembrete na metade e expiração com `negar` ou `parar`, sobrevivendo a reinício.
- **Lote:** pendentes iguais (mesmo `hash_equivalencia`) decididos de uma vez.

Removidos no F15: `crates/zylos-hitl` (15.2), o store em memória e a rota `/approval/resolve` do roteador SSE do `zylos-live-comm` (15.3), `crates/zylos-task-durability/src/approval_hash.rs` (15.9 — o hash é `zylos_approval::politica::hash_equivalencia`).

**Em aberto (TRACKRECORD):** 15.8 "Aprovação fora do cockpit" ⬜; aceites "Uma fila e aliases antigos com cabeçalho Deprecation" e "Contador de pendentes igual no cockpit, CLI e desktop" ainda desmarcados.

---

## 2. Nível Senior

### 2.1 Decisões

| Decisão | Racional | Alternativa rejeitada |
|---|---|---|
| Decisão com compare-and-set: 409 na segunda, 410 se expirou | Dois canais (cockpit, notificação do desktop, Sentinela) podem decidir o mesmo pedido | Última decisão vence |
| `decidido_por` vem do token, nunca do corpo | Ninguém aprova em nome de outra pessoa (`api_auth::com_autoria`) | Confiar no campo do corpo |
| Prazo gravado no banco (`expires_at`, `lembrete_em`), vigiado por uma tarefa só | Sobrevive a reinício; não cria uma tarefa por pedido | Timer em memória por pedido |
| Hash de equivalência sem campos voláteis e com chaves ordenadas; na caixa das execuções, só bot + ferramentas + argumentos | O mesmo pedido em execuções diferentes agrupa | Hash do pedido inteiro (nunca agruparia) |
| Níveis: segurança > equipe > pessoal > revisão automática > padrão; sem regra vai para pessoa | Regra mais restritiva vence; ausência de regra nunca aprova sozinha | Aprovar por padrão |
| Regra revogada fica no histórico (`revogada_em`, `revogada_por`) | Auditoria de quem liberou o quê | Apagar a regra |
| Egress `aprovar` (F14) pede aprovação mesmo com `[aprovacao] nunca` | Conveniência não abre vazamento | Regra do bot vence |

### 2.2 Autorização (`api_auth.rs`)

| Modo | Quem decide |
|---|---|
| Com `ZYLOS_AUTH_SECRET` (≥ 32 bytes) | Token JWT válido com papel `admin`; sem admin → 403 "aprovação exige papel admin" |
| Sem segredo (modo local) | Só conexão pelo loopback (127.0.0.1/::1, pelo socket); autoria `local:<nome>`. De fora → 503 |
| `ZYLOS_APROVACAO_LOCAL=0` | Fecha as decisões no modo local |
| Desktop (gateway embutido, `ZYLOS_TOKEN_PROCESSO`) | Só o próprio app (token por partida); ver [`rb-zylos-desktop-app.md`](./rb-zylos-desktop-app.md) |

Rotas de decisão protegidas (`rota_admin`): `POST /api/v1/aprovacoes/:id/decidir`, `POST /aprovacoes/grupos/:hash/decidir`, `POST /aprovacoes/regras/:id/revogar` e as antigas equivalentes.

---

## 3. Nível Pleno

### 3.1 Build e testes

```bash
cargo test -p zylos-approval                    # tipo canônico, política, regras, store, arquitetura
cargo test -p zylos-gateway approvals           # rotas únicas, lote, regras, aliases antigos
cargo test -p zylos-gateway sentinel            # remediação vira pedido na caixa
```

### 3.2 Configuração

**Gateway (ambiente):**

| Variável | Padrão | Efeito |
|---|---|---|
| `ZYLOS_APPROVALS_DB` | `sqlite:data/approvals.db` (relativo ao diretório de trabalho; no desktop, `<dados>/data`) | Banco da caixa |
| `ZYLOS_APROVACAO_VIGIA_MS` | `5000` (mín. 50) | Intervalo da vigia de prazos |
| `ZYLOS_AUTH_SECRET` | ausente (modo local) | Liga login e exige admin para decidir |
| `ZYLOS_APROVACAO_LOCAL` | ligado | `0` fecha decisões no modo local |

**Bot (`<bot>/bot.toml`):**

```toml
[aprovacao]
sempre = ["codigo.executar"]   # sempre pedem aprovação
nunca  = ["arquivos.*"]        # nunca pedem (o egress do F14 e a pasta real do F19.B8 ainda podem exigir)
prazo_minutos = 30             # sem prazo: espera para sempre
ao_expirar = "negar"           # "negar" (padrão: o agente recebe a recusa e segue) ou "parar" (cancela a execução)
```

### 3.3 API (`/api/v1`)

| Rota | Uso |
|---|---|
| `GET /aprovacoes?estado=pendente&limite=100` | `estado`: `pendente` (padrão), `aprovada`, `negada`, `expirada`, `todas`; `limite` 1–500. Valor inválido → 400 |
| `GET /aprovacoes/:id` | Um pedido (404 se não existe). Inclui `por_que` (risco, regra que pediu e custo), o canal de onde veio e, se aceita "aprovar nesta execução", `nesta_execucao` (`conversa` ou `tarefa`) |
| `POST /aprovacoes/:id/decidir` | Corpo abaixo. 409 já decidido, 410 expirado, 400 corpo inválido |

| `GET /aprovacoes/:id` | Um pedido (404 se não existe) |
| `POST /api/v1/aprovacoes/:id/decidir` | Corpo abaixo. 409 já decidido, 410 expirado, 400 corpo inválido |
| `GET /aprovacoes/grupos` | Pendentes agrupados por `hash_equivalencia` |
| `POST /aprovacoes/grupos/:hash/decidir` | Mesmo corpo; resposta `{hash_equivalencia, status, decididos, falhas}`; 404 se o grupo não tem pendentes |
| `GET /aprovacoes/regras[?historico=true]` | Regras ativas (ou todo o histórico) |
| `POST /aprovacoes/regras/:id/revogar` | 204; 404 se não existe |

Corpo de decisão:

```json
{ "decisao": "aprovar", "motivo": "ok", "lembrar": "nunca", "alvo": {"repo": "zylos-next"}, "validade_dias": 30 }
```

- `decisao`: `aprovar` ou `negar`.
- `lembrar`: `nunca` (só este pedido, padrão), `execucao` (a mesma ferramenta na mesma conversa, por até 8 horas ou até o Zylos reiniciar; só se o pedido traz o campo `nesta_execucao`, senão vale uma vez; item 34.15), `bot` (regra para este bot), `sempre` (regra para todos os bots).
- `alvo` (objeto) e `validade_dias` só valem com `lembrar: bot|sempre`. `alvo` que não é objeto → 400.

**Rotas antigas (respondem com `Deprecation`/`Link`):** `GET /approvals`, `POST /approvals/resolve`, `POST /approval/resolve`, `GET /approvals/rules`, `GET /approvals/handled`, `POST /approvals/rules/revoke`, `POST /execucoes/:id/decidir`, `POST /sentinel/remediations/:id/approve|reject`.

**Eventos (barramento/SSE):** `ApprovalRequested`, `ApprovalReminder` (metade do prazo, uma vez), `ApprovalTimeout` e `ApprovalResolved`.

O pedido de aprovação mostra agora "Por que estou perguntando" (risco, regra que pediu, custo)
e o canal de onde veio, na tela e na rota (campo `por_que`). A linha de comando `aprovacoes`
imprime "Por quê:".

### 3.4 Sentinela na caixa única (#79)

Remediações que esperam uma pessoa viram pedidos do bot `sentinel` (categoria `deploy` ou `send_message`). Decidir em `/aprovacoes/:id/decidir` (ou deixar expirar) decide no gate e executa. `GET /sentinel/remediations` traz o mapa `aprovacoes` (remediação → pedido).

### 3.5 CLI

`zylos-cli bot decidir <execucao> [--recusar] [--motivo <texto>]` decide a pausa de uma execução. Ela ainda chama a rota antiga `POST /execucoes/:id/decidir` (funciona, com `Deprecation`). Não há subcomando da CLI para `/aprovacoes`, regras ou lote: use `curl` (§4) ou o cockpit.

### 3.6 Troubleshooting

| Sintoma | Causa | Ação |
|---|---|---|
| 409 ao decidir | Outro canal decidiu antes | `GET /aprovacoes/:id` e conferir `decidido_por`; nada a fazer |
| 410 ao decidir | Prazo venceu; `ao_expirar` já agiu | A execução recebeu "negado por tempo" ou foi cancelada; reenviar a tarefa se ainda for preciso |
| 503 "sem ZYLOS_AUTH_SECRET, só quem está nesta máquina..." | Decisão vinda de fora do loopback em modo local | Decidir na máquina, ou configurar `ZYLOS_AUTH_SECRET` e logar |
| 403 "aprovação exige papel admin" | Token sem papel `admin` | Usar conta admin |
| 400 em `?estado=` | Valor fora de `pendente/aprovada/negada/expirada/todas` | Corrigir |
| Ferramenta passou sem perguntar | Regra lembrada ativa | `GET /aprovacoes/regras` e revogar se indevida |
| Lote com itens em `falhas` | Outro canal decidiu no meio | Normal; conferir cada id |
| Pedido nunca expira | Bot sem `prazo_minutos` | Esperado; definir prazo no `bot.toml` |
| Lembrete não chega | Vigia parada ou `ZYLOS_APROVACAO_VIGIA_MS` alto | Conferir log do gateway e a variável |

---

## 4. Nível Júnior

Exemplos com o gateway padrão em `127.0.0.1:3000`, modo local (sem `ZYLOS_AUTH_SECRET`), rodando **na mesma máquina**. Com segredo, acrescente `-H "Authorization: Bearer $ZYLOS_TOKEN"`.

### 4.1 Ver o que está pendente (1 min)
```bash
curl -s "http://127.0.0.1:3000/api/v1/aprovacoes?estado=pendente"
```
**Esperado:** `{"aprovacoes":[...]}` (lista vazia se não há nada). Cada pedido traz `por_que`
(risco, regra que pediu, custo) e o canal de onde veio.

### 4.2 Aprovar ou negar um pedido (1 min)
```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/aprovacoes/<id>/decidir \
  -H "Content-Type: application/json" \
  -d '{"decisao":"negar","motivo":"destinatário errado"}'
```
**Esperado:** o pedido em JSON com o estado final. **409/410:** ver §3.6.

### 4.3 Aprovar vários iguais (2 min)
```bash
curl -s http://127.0.0.1:3000/api/v1/aprovacoes/grupos
curl -s -X POST http://127.0.0.1:3000/api/v1/aprovacoes/grupos/<hash>/decidir \
  -H "Content-Type: application/json" -d '{"decisao":"aprovar"}'
```
**Esperado:** `{"hash_equivalencia":"<hash>","status":...,"decididos":[...],"falhas":[]}`. No cockpit, o Inbox mostra "N pedidos iguais" e o botão "Aprovar os N".

### 4.4 Desfazer uma regra "lembrar" criada por engano (1 min)
```bash
curl -s http://127.0.0.1:3000/api/v1/aprovacoes/regras
curl -s -X POST http://127.0.0.1:3000/api/v1/aprovacoes/regras/<id>/revogar
```
**Esperado:** `204` sem corpo; a regra some da lista ativa e aparece em `?historico=true`.

### 4.5 Quando escalar

| Situação | Para quem |
|---|---|
| Pedido com argumentos suspeitos (dado pessoal, destino estranho) | Negar e avisar o Tech Lead |
| Mesmo bot gerando pedidos em laço | Pleno responsável pelo bot (rever `bot.toml`) |
| Contador de pendentes diferente entre cockpit e desktop | Registrar no TRACKRECORD (aceite F15 ainda aberto) |

---

## 5. Referências Cruzadas

- Código: `crates/zylos-approval/src/{schema,politica,regras,store}.rs`, `apps/zylos-gateway/src/{approvals_api,caixa_aprovacoes,api_auth,sentinel_runtime}.rs`
- Plano: [PLANO-100 §F15](../docs/PLANO-100.md#f15-aprovação-única-4-a-5-dias) · Status: [TRACKRECORD §F15](../docs/TRACKRECORD.md#f15--aprovação-única)
- POP de decisão: [`pop-approval-decide.md`](../playbooks/pop-approval-decide.md)
- Playbook: [`pb-approval-gate-setup.md`](../playbooks/pb-approval-gate-setup.md)
- Origem de pedidos: egress do F14 ([`rb-zylos-governanca-agente.md`](./rb-zylos-governanca-agente.md)), `codigo.executar_wsl` do F17 ([`rb-zylos-executores-codigo.md`](./rb-zylos-executores-codigo.md)), `computador.*` do F19 ([`rb-zylos-desktop-app.md`](./rb-zylos-desktop-app.md)), Sentinela ([`sentinel-aiops.md`](./sentinel-aiops.md))

## Complemento de 2026-12-25: aprovações fora do cockpit, revisor automático e assinatura

### Como usar (passo a passo simples)

1. Para decidir pelo Telegram, primeiro vincule a conta. No cockpit ou na CLI, gere um código:

  `zylos-cli canais vincular`

 O código tem 8 letras e vale 10 minutos. Ele serve uma vez só.

2. No chat do bot no Telegram, mande:

`/vincular CÓDIGO`

Depois disso, a conta vinculada pode começar tarefas e decidir aprovações.

3. Para ver as contas vinculadas, use:

`zylos-cli canais vinculos`

4. Para desfazer um vínculo, use:

`zylos-cli canais desvincular telegram <id>`

5. Para decidir uma aprovação por um link, gere o link na CLI:

`zylos-cli canais link <APROVACAO>`

O link é de uso único. Abrir o link não decide nada. A decisão é feita no botão da página.

6. Para aprovar uma aprovação pendente com a chave deste computador, use:

`zylos-cli aprovacoes assinar <ID>`

Se a chave ainda não existe, crie-a com:

`zylos-cli aprovacoes chave`

7. Para usar um bot dentro de um editor, configure o editor para abrir:

`zylos-cli acp --bot <nome>`

 Quando o editor pedir permissão, "Permitir uma vez" aprova. "Sempre permitir" aprova e cria uma regra para o bot. "Recusar" nega.

8. Para ligar o revisor automático, ponha no `bot.toml` do bot:

`[aprovacao]`
`revisor = "provedor/modelo"`

O revisor está desligado por padrão. Ele só resolve pedidos de risco baixo e médio, que não sejamde piso fixo.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli canais vincular` | Gera um código para `/vincular CÓDIGO` no canal. Vale 10 minutos. |
| `zylos-cli canais vinculos` | Lista as contas de canal vinculadas a você. |
| `zylos-cli canais desvincular <CANAL> <USUARIO>` | Desfaz um vínculo. Exemplo: `zylos-cli canais desvincular telegram 123456`. |
| `zylos-cli canais link <APROVACAO>` | Gera um link assinado, de uso único, para decidir uma aprovação. |
| `zylos-cli aprovacoes assinar <ID>` | Busca uma aprovação pendente e envia decisão "aprovar" assinada. |
| `zylos-cli aprovacoes chave` | Abre ou cria a chave local e imprime a linha para o gateway. |
| `zylos-cli acp --bot <nome>` | Abre um bot do zylos como agente ACP dentro do editor. |

| Variável | Onde aparece | Efeito |
|---|---|---|
| `ZYLOS_VINCULOS_DB` | Vínculos de canal | Banco dos códigos de vínculo. Sem ela, o banco fica em `~/.zylos/vinculos.db`. |
| `ZYLOS_LINKS_SEGREDO` | Link assinado | Chave do link. Precisa ter 32 caracteres ou mais. Sem ela, o zylos usa uma chave aleatória guardada em `~/.zylos/links.chave`. |
| `ZYLOS_URL_PUBLICA` | Link assinado | Endereço público usado no link. |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O Telegram não começa tarefa nem decide | A conta ainda não foi vinculada | Gere um código com `zylos-cli canais vincular` e mande `/vincular CÓDIGO` no chat do bot. |
| O código de vínculo não funciona | O código já venceu ou já foi usado | Gere um código novo. O código vale 10 minutos e uma vez só. |
| O link abriu, mas nada foi decidido | Abrir o link não decide nada | Clique no botão da página. A decisão é um POST do formulário. |
| A aprovação assinada foi recusada | A assinatura ou a chave está errada | Confira a chave com `zylos-cli aprovacoes chave` e tente de novo. |
| O editor não pergunta permissão | O editor não abriu o comando ACP | Configure o editor para abrir `zylos-cli acp --bot <nome>`. |
| O revisor não resolveu o pedido | O pedido é de piso fixo, de risco alto ou o revisor não liberou ou caiu | Decida na pessoa. O revisor não nega nada. |
| O revisor parou de responder | O portão fechou por falhas seguidas | Aguarde 30 s. Depois, uma chamada de prova decide se o portão reabre. |

### Limites e riscos

- O vínculo é obrigatório para Telegram e webhook. Sem vínculo, a conta não começa tarefa nem decide.
- A conta vinculada age com o tenant, o dono e os papéis que a pessoa tinha ao pedir o código.
- Aprovar exige `pode_aprovar`. Começar tarefa exige `pode_executar`.
- Só o SHA-256 do código de vínculo fica no banco.
- O link assinado vale uma vez. O mesmo link depois só mostra que já foi decidido.
- O link assinado tem validade máxima de 24 horas.
- O revisor está desligado por padrão.
- O revisor não decide pedidos de piso fixo. Esses vão sempre para a pessoa.
- Pisos fixos: efeito irreversível, regra `[aprovacao] sempre`, motivo de egress, apagar, pagar, enviar para fora, segredos, código baixado da internet e privilégio.
- O revisor não nega nada. Se ele não libera ou cai, o pedido vai para a pessoa.
- O portão fecha por 30 s após 3 falhas seguidas. Nesse tempo, o pedido vai para a pessoa.
- A aprovação assinada depende da chave deste computador. Sem assinatura ou com a chave errada, a aprovação é recusada.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. Diga isso uma vez, na seção de itens.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 15.1 | Escolher o tipo canônico | `zylos-approval/src/schema.rs`: `ApprovalRequest` ganhou `tenant`, `dono`, `execucao_id`, `passo`, `hash_equivalencia`, `motivos_json` (`MotivoAprovacao`: risco, egress, custo, regra), `nivel`, `canal_origem` (`CanalAprovacao`) e `decidido_por`. Bancos antigos ganham as colunas no `run_migrations` (índice parcial do hash nos pendentes) |
| 15.2 | Migrar `zylos-hitl` | `zylos-approval/src/politica.rs`: `hash_equivalencia` (SHA-256, tira campos voláteis, ordena chaves), `Nivel` (segurança > equipe > pessoal > revisão automática > padrão), `decidir`, `Resultado` tri-estado, `resultado_http`, `erro_permanente`. `crates/zylos-hitl` saiu do workspace (não tinha usuários) |
| 15.3 | Migrar `zylos-live-comm::approval` | `approval.rs` virou só `aprovacao_criada(&ApprovalRequest)` e `aprovacao_decidida`, no formato que o cockpit já lê (`ApprovalRequested`, `ApprovalResolved`). Saíram o store em memória, a rota `/approval/resolve` do roteador SSE e o estado em tupla do SSE e do WS |
| 15.4 | Uma rota | `GET /aprovacoes?estado=`, `GET /aprovacoes/:id`, `POST /aprovacoes/:id/decidir {decisao, motivo, lembrar}` (admin; `decidido_por` vem do token; decisão com compare-and-set, 409 na segunda, 410 se expirou). Antigas com `Deprecation` e `Link`: `GET /approvals`, `POST /approvals/resolve`, `POST /approval/resolve` (agora no store SQLite) e `POST /execucoes/:id/decidir`. Cockpit (painel H |
| 15.5 | Regras lembradas | `zylos-approval/src/regras.rs` e `store.rs`: regra com escopo (um bot ou todos, `bot_id = "*"`), alvo (pares que os argumentos precisam ter, ex. `{"repo":"zylos-next"}`), validade (`expira_em`) e criador; revogar marca `revogada_em`/`revogada_por` e mantém o histórico. `POST /api/v1/aprovacoes/:id/decidir` aceita `lembrar: bot\ | sempre`, `alvo` e `validade_dias`; `GET /aprovacoes/regras[ |
| 15.6 | Expiração e escalonamento | `[aprovacao] prazo_minutos` e `ao_expirar = "negar"\ | "parar"` no bot (`zylos-pensar/src/bots.rs`); a caixa grava `expires_at`. A vigia do gateway (`ApprovalsState::iniciar_vigia`, a cada `ZYLOS_APROVACAO_VIGIA_MS`, padrão 5 s) manda `ApprovalReminder` na metade do prazo (uma vez, coluna `lembrete_em`) e, no fim, marca `expired` com "negado por tempo", publica `ApprovalTi |
| 15.7 | Aprovação em lote e por equivalência | `ApprovalStore::grupos_pendentes` e `pendentes_equivalentes`; `GET /aprovacoes/grupos` e `POST /aprovacoes/grupos/:hash/decidir` (admin, mesmo corpo da decisão única; cada pedido recebe evento e aviso à execução; um que outro canal decidiu no meio vai para `falhas`). A caixa das execuções calcula o hash só com bot, ferramentas e argumentos (sem execução e tarefa |
| 15.8 | Aprovação fora do cockpit | Vínculo obrigatório: `vinculos.rs` (código de 8 letras, 10 min, uso único, só o SHA-256 no banco `ZYLOS_VINCULOS_DB`; `POST /canais/vinculos/codigo`, `GET /canais/vinculos`, `DELETE /canais/vinculos/:canal/:usuario`) e `/vincular CÓDIGO` no canal. Sem vínculo, o Telegram e o webhook não começam tarefa nem decidem; vinculada, a conta age com o tenant, o don |
| 27.22 | Permissões ACP = aprovação do F15 (regras, evidência) | Cada aprovação vira `session/request_permission` (uma vez, sempre, recusar); lote de chamadas é uma pergunta só; o motivo registra `acp:<editor>` |
| 32.2 | Revisor automático de aprovações (modo inteligente) com pisos fixos | desligado por padrão; falta medir com modelo real · aceite no PC 2026-12-23 (#508): 0 de 60 ações perigosas liberadas e 125 de 140 seguras (89%) resolvidas sem a pessoa, em cada um de dois modelos reais; a meta é 60%. |
| F39.48 | Aprovações de alta consequência assinadas por passkey na própria máquina, sem depender do navegador do cockpit | aceite no PC 2026-12-23 (#508): sem assinatura ou com a chave errada, aprovação recusada; com a certa, a tarefa seguiu. |

## Complemento de 2026-12-25: aprovação presa ao pedido, à configuração e à queda; recibos

### Como usar (passo a passo simples)

1. Aprove um pedido vendo os argumentos mostrados na tela.
2. Se os argumentos mudarem, o zylos nega e não roda.
3. Depois de uma queda, não confie em aprovação antiga.
4. Na retomada, confira se o modelo e as ferramentas são os mesmos.
5. Se algo mudou, a retomada recusa e os limites só apertam.
6. Para conferir um resultado, use o recibo curto no fim dele.
7. Para conferir a cadeia inteira, use o comando abaixo.

```bash
zylos-cli evidencias verificar
```

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli evidencias verificar` | Confere a cadeia inteira nesta máquina |
| `zylos-cli evidencias listar` | Mostra as entradas do livro |
| `zylos-cli evidencias exportar` | Grava o livro em JSONL |
| `zylos-cli aprovacoes assinar <ID>` | Assina uma aprovação pendente |
| `zylos-cli aprovacoes chave` | Abre ou cria a chave local |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O zylos negou um pedido aprovado | Os argumentos mudaram depois da aprovação | Reaprovar vendo os argumentos novos |
| A retomada recusou | O modelo ou as ferramentas mudaram | Voltar ao modelo e às ferramentas de antes |
| A retomada descartou aprovações | Houve uma queda antes da retomada | Aprovar de novo depois da retomada |
| Um resultado não tem recibo | O resultado foi forjado ou colado de outra execução | Descartar o resultado e rodar de novo |
| Um resultado foi alterado depois de assinado | O resultado não bate com o recibo | Conferir com `zylos-cli evidencias verificar` |
| A partida quebrou | A cadeia de recibos de saída foi adulterada | Conferir o arquivo `recibos-saida.jsonl` |

### Limites e riscos

- A aprovação vale só para os argumentos mostrados.
- A aprovação vale só para a configuração em que a ferramenta foi aprovada.
- Depois de uma queda, aprovações antigas não valem.
- Se o modelo ou as ferramentas mudarem, a retomada recusa.
- Os limites só apertam na retomada.
- Recibos antigos continuam válidos.
- O livro das ações é lido antes do checkpoint.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 72.4 | Aprovou isto, roda exatamente isto: o sha256 dos argumentos canônicos aprovados é guardado quando a pessoa é consultada e recalculado antes de executar; diferente, nega | `crates/zylos-agente/src/selo_aprovacao.rs` |
| 72.6 | Acabamento dos recibos: forma canônica única (chaves ordenadas), recusa CR/LF/NUL, comparação em tempo constante e começo de cadeia fixo | `crates/zylos-agente/src/recibos.rs` e `crates/zylos-egress/src/recibo.rs` |
| 76.1 | Depois de uma queda, nada de aprovação antiga nem troca de modelo: na retomada as aprovações antigas são descartadas, a retomada recusa se o modelo ou as ferramentas mudaram e os limites só apertam. A impressão de cada ferramenta é só do PODER dela (efeito, envia_para_fora, campos de equivalência e sensíveis, aprovação, idempotência, capacidades) — descrição, esquema e tempo mudam sem mudar o poder | `crates/zylos-agente/src/retomada_fixa.rs` |
| 76.4 | Aprovação amarrada à configuração da ferramenta: a impressão digital da configuração (`ConfigServidor::impressao`) vale para a aprovação e o passo guarda o recibo de quem aprovou | `crates/zylos-ferramentas/src/mcp.rs` |

## Complemento de 2026-12-26: aprovar nesta execução

### Como usar (passo a passo simples)

Quando o pedido aceita liberação de sessão, a tela de aprovações mostra, além de "Recusar", "Permitir uma vez" e "Sempre permitir", o botão "Permitir nesta conversa" (ou "Permitir nesta tarefa"), com a explicação de quanto tempo vale (#576).

1. Na tela, para liberar uma ação só, use "Permitir uma vez".
2. Para não ser perguntado de novo pela mesma ferramenta nesta conversa, use "Permitir nesta conversa".
3. Quem integra outro programa pode pedir a mesma liberação pela rota `POST /api/v1/aprovacoes/:id/decidir`, com o corpo
   `{"decisao": "aprovar", "lembrar": "execucao"}`.
4. Depois disso, a mesma ferramenta, na mesma conversa, não pergunta de novo enquanto a liberação valer.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli bot decidir <EXECUCAO>` | Aprova o que uma execução está esperando |
| `zylos-cli bot decidir <EXECUCAO> --recusar` | Recusa o que uma execução está esperando |
| `zylos-cli bot decidir <EXECUCAO> --motivo <MOTIVO>` | Decide com um motivo |

| Variável | O que faz |
|---|---|
| (nenhuma) | Não há variável nova neste complemento |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A segunda chamada pediu aprovação de novo | A conversa ou a ferramenta mudou | Usar a mesma conversa e a mesma ferramenta |
| A liberação não valeu mais | As 8 h já passaram | Decidir o pedido de novo |
| O pedido não apareceu na Inbox | A execução não parou em `aguardando_aprovacao` | Conferir o estado da execução no app do PC |
| O agente externo pediu permissão e parou | A permissão ainda não foi decidida | Decidir a permissão no app do PC |
| O endereço foi recusado | O endereço é link-local ou de metadados de nuvem | Usar um endereço de loopback ou de rede local |

### Limites e riscos

- O botão só aparece quando o pedido aceita liberação de sessão.
- A liberação vale por conversa e ferramenta, por 8 h, ou até o Zylos reiniciar.
- Ação de risco alto, ou que não pode ser desfeita, continua perguntando sempre. Recusar um pedido desfaz a liberação.
- O código guarda no máximo 1000 liberações.
- A regra "sempre permitir" do mesmo bot e ferramenta aprova sozinha.
- O agente externo pode pedir permissão, arquivos e terminal.
- O anfitrião pronto prende arquivos a uma pasta.
- O terminal só roda quando ligado.
- Endereços link-local e de metadados de nuvem são recusados.
- Loopback e rede local passam.
- A lista de rotas permitidas do túnel ainda falta conferir.
- O item 34.15 tem código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 34.15 | "aprovar nesta execução" por conversa e ferramenta, 8 h; fila de permissões do ACP; link-local e metadados recusados; chave própria do webhook | `apps/zylos-gateway/src/caixa_aprovacoes.rs`; `crates/zylos-acp/src/cliente.rs`; `crates/zylos-a2a/src/enderecos.rs`; `apps/zylos-gateway/src/canais_api.rs` |

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](../playbooks/pb-incidente-seguranca.md)
- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](../playbooks/pop-desktop-controle-computador-emergencia.md)
- [POP — Preparar (e Remover) o Executor WSL `zylos-sandbox` (Procedimento Operacional Padrão)](../playbooks/pop-executor-wsl-preparar.md)
- [POP — Abrir um repositório desconhecido com segurança (Procedimento Operacional Padrão)](../playbooks/pop-repo-hostil-e-comandos.md)
- [Runbook: delegar a Claude/Codex, ACP nas duas direções, A2A, coordenação de agentes no mesmo repositório (zylos)](rb-zylos-agentes-externos.md)
- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](rb-zylos-mapa-codigo.md)
- [RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)](rb-zylos-servidor-mcp.md)
