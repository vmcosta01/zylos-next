# PB-001: Configuração dos Approval Gates HITL

**Versão:** 1.0.1
**Responsável:** a dona do zylos (decide) e o agente zylos (executa)
**Última atualização:** 2026-12-15
**Próxima revisão obrigatória:** 2027-03-15
**POPs relacionados:** `playbooks/pop-approval-decide.md`
**Runbooks relacionados:** `runbooks/rb-zylos-approval.md`
**SOAR relacionado:** `docs/soar/soar-approval-timeout.md`

## 1. Visão Geral

**Cenário coberto:** configurar o sistema de aprovações humanas (HITL) do zylos para que
ações externas dos agentes — enviar mensagem, fazer deploy, pagar, assinar documento,
apagar recurso — parem e esperem a decisão da dona antes de executar.

**Gatilho de ativação:** configuração inicial do zylos, um pedido de aprovação que se
repetiu demais (criar regra), ou revisão depois de um incidente de aprovação errada.

**Garantias:** as decisões ficam gravadas em SQLite e sobrevivem a queda do gateway
(RPO 0). Não há SLA de equipe: é um sistema de uma pessoa, no próprio PC Windows, com o
gateway em `127.0.0.1:3000` e o cockpit servido pelo mesmo gateway.

**Documentos filhos:** o runbook `runbooks/rb-zylos-approval.md` traz os passos técnicos;
o POP `playbooks/pop-approval-decide.md` traz o procedimento de decidir; o SOAR
`docs/soar/soar-approval-timeout.md` cobre lembrete e expiração. (Caminhos citados em
crases; os arquivos não estão confirmados na lista de fatos do código.)

## 2. Nível Sênior (a dona decide; o agente zylos prepara)

**Matriz RACI**

| Papel | Quem é | Responsabilidade |
|---|---|---|
| Responsible | Agente zylos | Rodar os passos do runbook, aplicar configuração, relatar resultado |
| Accountable | Dona do zylos | Decidir categorias, cadastrar chaves, aprovar regras "sempre permitir" |
| Consulted | Painel HITL do cockpit | Mostra os pedidos pendentes e o histórico de regras |
| Informed | Livro de evidências | Registra cada decisão com hash dos argumentos |

**Classificação de risco** (categorias reais do código, em `crates/zylos-approval/src/schema.rs`):
`send_message` (sempre pede), `deploy` (sempre pede), `payment` (sempre pede),
`sign_document` (sempre pede), `delete_resource` (pede em produção), `read_sensitive`
(pede com PII), `low_risk` (não pede por padrão). As categorias são fixas no código;
**não existe arquivo de configuração YAML para remapear categorias por bot** — se isso
um dia for necessário, hoje não existe ainda.

**Gates de decisão (condições objetivas):**

1. **Gate antes de ligar assinatura local** (`ZYLOS_APROVACAO_ASSINADA=1`): só ligar
depois de criar a chave do computador e cadastrar a chave pública em
`ZYLOS_APROVACAO_CHAVES`. Sem chave cadastrada, nenhuma decisão de alto risco passa.
2. **Gate antes de criar regra "sempre permitir"**: regra de categoria de risco alto
(payment, deploy, sign_document, send_message, delete_resource) **nunca** vira regra
automática — o gateway recusa a decisão com erro 422 (decisão D1). Só criar regra para
o que a dona repetiu aprovar e é de baixo risco.
3. **Gate antes de fechar o modo local** (`ZYLOS_APROVACAO_LOCAL=0`): só fechar quando
existir `ZYLOS_AUTH_SECRET` (32 bytes ou mais). Sem segredo, as decisões de loopback
ficam abertas e o gateway exposto recusa conexões de fora com 503.

**Trade-off aceito:** o modo local (sem login) é conveniente para uma pessoa sentada no
PC; custa a proteção de quem acessa pela rede. O gate 3 existe para nunca ter os dois
"frouxos" ao mesmo tempo.

## 3. Nível Pleno (o agente zylos executa)

**Fluxo de decisão (texto estruturado):**

- SE uma regra "sempre permitir" cobre o pedido (mesmo bot, ferramenta e categoria, alvo
contido nos argumentos) → aprova sozinho (`auto_resolve`) e registra na lista de
tratados; a dona vê depois e pode revogar.
- SENÃO SE a ferramenta é de baixo risco e nada pede aprovação → executa direto.
- SENÃO → o store cria um pedido pendente com hash de equivalência, e a execução do
agente para esperando a pessoa.
- A vigia de prazos (`iniciar_vigia`, intervalo lido de `ZYLOS_APROVACAO_VIGIA_MS`) manda
lembrete na metade do prazo e expira o pedido vencido ("negado por tempo").

**Rotas reais do gateway** (todas sob `/api/v1`):

- `GET /api/v1/aprovacoes?estado=pendente` — a lista única de pendentes (as rotas antigas
`GET /approvals`, `GET /approvals/handled` e `POST /approval/resolve` ainda respondem,
mas são rotas antigas; prefira as novas).
- `GET /api/v1/aprovacoes/:id` — um pedido.
- `POST /api/v1/aprovacoes/:id/decidir` — a rota única de decisão (opções
`allow_once`, `allow_session`, `allow_always`, `refuse`; com `lembrar: bot|sempre`
cria a regra).
- `GET /api/v1/aprovacoes/grupos` e `POST /api/v1/aprovacoes/grupos/:hash/decidir` —
decidir de uma vez pedidos idênticos ("aprovar os 5").
- `GET /api/v1/aprovacoes/regras` (com `historico=true` traz revogadas e vencidas) e
`POST /api/v1/aprovacoes/regras/:id/revogar`.
- `GET /api/v1/aprovacoes/tratadas` — o que uma regra resolveu sem perguntar.
- `POST /api/v1/aprovacoes/:id/link` e `GET /api/v1/aprovacoes/link/:token` — link
assinado de uso único para decidir fora do cockpit.

**Comunicação:** o cockpit recebe os eventos de aprovação pelo barramento de eventos
(SSE) do gateway — o stream do cockpit usa as rotas de eventos do painel (`/eventos/painel`)
e os eventos são publicados no SSE do gateway — e mostra o cartão no chat e no painel
HITL. Não existe Slack, PagerDuty nem e-mail corporativo — a notificação é o próprio
cockpit (e o link assinado, se a dona estiver longe do PC).

**Métricas de sucesso:** zero ações externas executadas sem decisão registrada; pedidos
pendentes decididos antes de expirar; pedidos idênticos agrupados decididos juntos.

**Migração:** o banco de aprovações usa o mesmo padrão de migrações do projeto
(`crates/zylos-migracoes`); o `ApprovalStore::run_migrations` aplica as que faltam na
abertura. Se o gateway não sobe por erro de banco, o runbook do zylos cuida disso.

## 4. Nível Júnior (triagem e teste, copiar-colar)

**Teste de ponta a ponta (5 minutos):**

1. Confirmar o gateway de pé: `curl http://127.0.0.1:3000/api/v1/health` — espera-se `ok`.
2. Confirmar lista de pendentes: `curl http://127.0.0.1:3000/api/v1/aprovacoes?estado=pendente`
— espera-se JSON com lista (pode vir vazia; erro 500 é problema).
3. Abrir o cockpit e pedir no chat uma ação externa de teste
(ex.: "envie uma mensagem para mim de teste").
4. Espera-se: a execução para e o cartão de aprovação aparece no chat e no painel HITL.
5. Decidir "permitir uma vez" → a ação executa. Repetir e escolher "sempre permitir" →
o pedido seguinte do mesmo tipo resolve sozinho (aparece em `/api/v1/aprovacoes/tratadas`).
6. Repetir e recusar → a ação não executa e o motivo fica registrado.

**Quando NÃO agir e chamar a dona:**

- A decisão assinada é recusada (nonce repetido, chave não cadastrada, tempo fora da
validade): não tentar de novo nem contornar — reportar.
- Um pedido de categoria de risco alto aparece com opção de "sempre permitir": o gateway
deveria ter recusado (422); é sinal de algo errado, reportar.
- O relógio do PC voltou (aparece aviso de retrocesso do `crates/zylos-approval/src/relogio.rs`):
não forçar nada; a saída de emergência `forcar_marca` é só da CLI do operador, nunca de
rota que o agente alcance.

**Glossário:** *pedido* = ação parada esperando pessoa; *regra* = "sempre permitir"
lembrada com escopo e validade; *hash de equivalência* = impressão que diz quais pedidos
são "a mesma coisa"; *vigia* = laço que lembra e expira pedidos; *assinatura local* =
decisão de alto risco assinada pela chave do próprio computador
(`ZYLOS_APROVACAO_CHAVE_ARQUIVO`, padrão `~/.zylos/aprovacao.chave`).

## 5. Referências Cruzadas

- Runbook de execução: `runbooks/rb-zylos-approval.md` (não confirmado nos fatos; citar
só o caminho até confirmação)
- POP de decisão: `playbooks/pop-approval-decide.md` (mesma observação)
- SOAR de lembrete e expiração: `docs/soar/soar-approval-timeout.md` (mesma observação)
- Índice geral de documentos: `docs/INDICE.md` (rodar `cargo xtask indice` depois de
criar ou mudar documento)
- Regras do projeto: `AGENTS.md` e `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`
- Código-fonte da verdade: `crates/zylos-approval/` (store, política, regras,
`assinatura_local`) e `apps/zylos-gateway/src/approvals_api.rs` (rotas)
- Última revisão: 2026-12-15. Próxima revisão obrigatória: 2027-03-15, ou antes se
ocorrer incidente de aprovação errada (decisão recusada indevidamente ou ação externa
executada sem pedido).

## Ver também

- [POP — Decidir um pedido de aprovação (Procedimento Operacional Padrão)](pop-approval-decide.md)
- [POP — Exportar o Audit Log (Procedimento Operacional Padrão)](pop-audit-log-export.md)
- [RB-zylos-approval: Runbook Operacional](../runbooks/rb-zylos-approval.md)
- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](../runbooks/rb-zylos-aprovacao-unica.md)
- [RB-zylos-audit-log: Runbook Operacional](../runbooks/rb-zylos-audit-log.md)
