# RB-zylos-approval: Runbook Operacional

**Version:** 1.1.0
**Crate:** [zylos-approval](../crates/zylos-approval/)
**Last Updated:** 2026-12-15
**Related Playbook:** [pb-approval-gate-setup.md](../playbooks/pb-approval-gate-setup.md)
**Related POP:** [pop-approval-decide.md](../playbooks/pop-approval-decide.md)
**Related SOAR:** soar-approval-timeout.md (em `docs/soar/`, se existir na instalação)

> **Correção 2026-12-15:** as rotas antigas `/api/v1/approvals/*` continuam funcionando só por
> compatibilidade (RFC 9745 e RFC 8594); a caixa única de aprovações usa as rotas
> `/api/v1/aprovacoes/*`. A rota `/api/v1/approvals/pending` nunca existiu; a lista de pendentes
> é `GET /api/v1/aprovacoes?estado=pendente`. A operação completa da caixa única (prazo, lote,
> lembretes e Sentinela) está em `runbooks/rb-zylos-aprovacao-unica.md`.

## Visão Geral

O `zylos-approval` é o portão de aprovação humana (HITL) do zylos: quando o agente vai fazer
uma ação externa (enviar mensagem, deploy, pagamento, assinar documento), o pedido para aqui
até uma pessoa decidir. Uma pessoa só, que não programa, usa o cockpit (`http://127.0.0.1:3000`)
ou a CLI `zylos`; o próprio agente zylos executa os passos de diagnóstico deste runbook.

Módulos do crate: `schema` (tipos), `store` (SQLite via sqlx), `politica` (hash de equivalência
e níveis de decisão), `regras` (regras "sempre permitir" lembradas), `assinatura_local`
(Ed25519 para decisões de alta consequência), `relogio` (resiste a relógio voltado) e `error`.
Integração: o gateway (`apps/zylos-gateway`) monta as rotas em `src/approvals_api.rs`; a vigia
de prazos (`iniciar_vigia`) lembra na metade e expira no fim.

## Nível Senior

Decisões de arquitetura e por quê:

- **Caixa única (ADR-014):** só existe um tipo de pedido (`ApprovalRequest`); o painel HITL, a
caixa das execuções, o SOAR e os canais usam o mesmo store. Rotas antigas (`/approvals`,
`/approval/resolve`, `/approvals/rules`, `/approvals/handled`) continuam por uma versão e
respondem com cabeçalhos apontando para a rota nova.
- **Hash de equivalência:** pedidos iguais (mesmo `[quem, bot, ferramenta, efeito, escopo,
alvo, argumentos]`) ficam agrupados e podem ser decididos de uma vez
(`POST /api/v1/aprovacoes/grupos/:hash/decidir`). Campos voláteis saem antes do hash.
- **Níveis de política:** segurança vence regra, que vence revisão automática; sem decisão,
o pedido vai para uma pessoa. Risco alto (pagamento, deploy, assinatura) **nunca** vira regra
"sempre permitir": o gateway recusa com 422, mesmo que a tela mostre o botão.
- **Assinatura local (F39.48):** com `ZYLOS_APROVACAO_ASSINADA=1` e chaves em
`ZYLOS_APROVACAO_CHAVES`, decisões de alta consequência exigem uma assinatura Ed25519 feita
nesta máquina (chave em `ZYLOS_APROVACAO_CHAVE_ARQUIVO`, senão `~/.zylos/aprovacao.chave`);
cada nonce vale uma vez (contra replay).
- **Relógio:** validades usam `ApprovalStore::agora`, que nunca volta atrás da maior marca
gravada no banco; voltar o relógio não ressuscita aprovação vencida.
- **Trade-off aceito:** o modo local (sem `ZYLOS_AUTH_SECRET`) aceita decisão de quem conecta
pelo loopback; `ZYLOS_APROVACAO_LOCAL=0` fecha isso. Só é seguro porque o gateway escuta em
127.0.0.1, no PC da própria pessoa.

## Nível Pleno

### Build e teste

```
cargo build -p zylos-approval
cargo test -p zylos-approval
```
Esperado: compila sem aviso novo; os testes do crate passam.

### Variáveis de ambiente

| Variável | Para quê |
|---|---|
| `ZYLOS_APPROVALS_DB` | Caminho do banco SQLite de aprovações |
| `ZYLOS_APROVACAO_LOCAL` | `0` fecha decisões pelo loopback no modo local |
| `ZYLOS_APROVACAO_ASSINADA` | `1` exige assinatura local nas decisões de alta consequência |
| `ZYLOS_APROVACAO_CHAVES` | Chaves públicas Ed25519 (hex, separadas por vírgula) |
| `ZYLOS_APROVACAO_CHAVE_ARQUIVO` | Caminho da chave local (padrão `~/.zylos/aprovacao.chave`) |
| `ZYLOS_APROVACAO_VIGIA_MS` | Intervalo da vigia de prazos |
| `ZYLOS_LINKS_SEGREDO` | Segredo dos links assinados de decisão (`/aprovacoes/:id/link`) |

### Rotas reais (as de hoje)

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/v1/aprovacoes?estado=pendente` | Lista pendentes (`aprovada`, `negada`, `expirada`, `todas`) |
| GET | `/api/v1/aprovacoes/:id` | Um pedido |
| POST | `/api/v1/aprovacoes/:id/decidir` | Decide (`allow_once`, `allow_session`, `allow_always`, `refuse`) |
| GET | `/api/v1/aprovacoes/grupos` | Pendentes agrupados por hash |
| POST | `/api/v1/aprovacoes/grupos/:hash/decidir` | Decide o grupo de uma vez |
| GET | `/api/v1/aprovacoes/regras` | Regras ativas (`historico=true` traz revogadas e vencidas) |
| POST | `/api/v1/aprovacoes/regras/:id/revogar` | Revoga (fica no histórico) |
| GET | `/api/v1/aprovacoes/tratadas` | Resolvidas por regra sem perguntar |
| POST | `/api/v1/aprovacoes/:id/link` | Cria link assinado de uso único |
| GET/POST | `/api/v1/aprovacoes/link/:token` | Mostra e decide pelo link |

### Checklist de saúde

- `curl -sf http://127.0.0.1:3000/api/v1/health` → `ok`
- `curl -sf http://127.0.0.1:3000/api/v1/aprovacoes?estado=pendente` → lista (pode ser vazia)

## Nível Júnior (passo a passo)

### 1. Ver se há aprovações esperando

**Entrada:** gateway rodando. **Ação:** abrir `http://127.0.0.1:3000` no cockpit, caixa de
aprovações; ou pela CLI `zylos aprovacoes`. **Saída esperada:** lista de pedidos pendentes ou
vazia. Pela rota: `GET /api/v1/aprovacoes?estado=pendente`.

### 2. Decidir um pedido

**Entrada:** o `id` do pedido. **Ação:** no cockpit, escolher aprovar ou negar; ou pela CLI
`zylos aprovar <id>` (ver `zylos aprovacoes --help` para as variantes). A rota é
`POST /api/v1/aprovacoes/:id/decidir` com `{decisao, motivo, lembrar}`. **Saída esperada:**
pedido sai da lista de pendentes; a execução parada nele destrava; se escolheu lembrar com
`bot` ou `sempre`, a regra aparece em `GET /api/v1/aprovacoes/regras`.

**Gate:** decidir não é automático. O agente zylos nunca decide sozinho; só a pessoa (ou o
link assinado dela) decide.

### 3. Decidir vários pedidos iguais de uma vez

**Entrada:** nada. **Ação:** `GET /api/v1/aprovacoes/grupos`, escolher o grupo, e
`POST /api/v1/aprovacoes/grupos/:hash/decidir` com o mesmo corpo da decisão única.
**Saída esperada:** todos os pedidos do grupo recebem a decisão.

### 4. Revogar uma regra que se arrependeu

**Entrada:** o `id` da regra (de `GET /api/v1/aprovacoes/regras`). **Ação:**
`POST /api/v1/aprovacoes/regras/:id/revogar`. **Saída esperada:** a regra para de aprovar e
fica no histórico (`historico=true`). Rota antiga equivalente: `POST /approvals/rules/revoke`.

### 5. Se algo der errado

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| Lista de pendentes não abre | Gateway parado | Ver o daemon (`zylos-daemon`) reiniciou o `zylos-gateway`; conferir `/api/v1/health` |
| Decisão devolve erro "já decidido" (`AlreadyDecided`) | Duplo clique ou retry | Conferir em `GET /api/v1/aprovacoes/:id`; se já decidido, não fazer nada |
| Decisão devolve "expirada" (`Expired`) | Prazo venceu | O agente deve abrir pedido novo se a ação ainda for precisa |
| Regra "sempre permitir" não vale | Regra vencida ou revogada | Ver `GET /api/v1/aprovacoes/regras?historico=true`; recriar com `lembrar` na próxima decisão |
| Aprovar pagamento/deploy devolve 422 | Risco alto não vira regra "sempre" | É de propósito (decisão D1); decidir `allow_once` ou `allow_session` |
| Assinatura recusada | Relógio muito atrás/frente ou chave errada | Conferir a chave em `ZYLOS_APROVACAO_CHAVES` e o relógio da máquina (tolerância de 120 s) |

### 6. Banco de dados

As migrações são aplicadas pelo padrão do `zylos-migracoes` (a versão é o `PRAGMA
user_version` de cada banco; cada migração roda numa transação). Não existe comando de
reparo de migration do approval na CLI ainda. Se o banco `ZYLOS_APPROVALS_DB` estiver
corrompido, restaurar um backup do gateway (`zylos-gateway dados restaurar <arquivo.zip>`,
com o gateway parado).

## Referências Cruzadas

- Código: `crates/zylos-approval/src/` (`store.rs`, `politica.rs`, `regras.rs`,
`assinatura_local.rs`, `relogio.rs`, `schema.rs`, `error.rs`)
- Rotas no gateway: `apps/zylos-gateway/src/approvals_api.rs`
- Runbook irmão: `runbooks/rb-zylos-aprovacao-unica.md` (caixa única na prática)
- Migrações: `crates/zylos-migracoes`
- Índice: `docs/INDICE.md` (atualizar com `cargo xtask indice`; links com `cargo xtask links`)
- Playbook pai: `playbooks/pb-approval-gate-setup.md`; POP: `playbooks/pop-approval-decide.md`

## Ver também

- [SOAR: Approval Timeout Response](../docs/soar/soar-approval-timeout.md)
- [SOAR: Detecção e Resposta a Anomalias no Audit Log](../docs/soar/soar-audit-anomaly.md)
- [Playbook: Estratégia de Resolução de Conflitos Multi-Agente](../playbooks/conflict-resolution.md)
- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](../playbooks/pb-incidente-seguranca.md)
- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](../playbooks/soar-guardrail-enforcement.md)
- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](rb-zylos-aprovacao-unica.md)
