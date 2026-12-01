# HANDOFF F21 — SOAR real de ponta a ponta

> **Status:** implementação das 7 tarefas (21.1 a 21.7) na branch `claude/project-thread-jqp974`. A fase só
> fecha com a auditoria adversarial `evals/audits/f21-audit.md` (juiz diferente do gerador) e a isolada
> `f21-audit-v2.md`, ambas APPROVED, citadas aqui e no [TRACKRECORD](../TRACKRECORD.md).

**Data:** 2026-12-01 · **Plano:** [PLANO-100, F21](../PLANO-100.md) · **Decisão:** ADR-063 em
[DECISIONS.md](../../DECISIONS.md) · **Operação:** [rb-zylos-soar](../../runbooks/rb-zylos-soar.md) ·
**POP:** [pop-soar-ligar-origem](../../playbooks/pop-soar-ligar-origem.md)

## 1. Contexto Aprovado

- **21.4 (decidido primeiro):** playbook SOAR = fluxo com `incidente: {filtro}`; um motor só (ADR-063). Era a
  recomendação do plano (§9, decisão 5).
- **21.1:** `crates/zylos-fluxos/src/expressao.rs`, linguagem própria (sem `evalexpr`): comparação, `contem`,
  `em`, `e/ou/não` em pt e en, caminhos com `.`, `[n]`, `['k']`, severidade ordenada. Erros na validação do
  fluxo (filtro e nós `condicao` com `expressao`) e do playbook YAML do `zylos-soar`; tipos diferentes dão
  falso. O `zylos-soar` reexporta como `zylos_soar::condicao` e o roteador e o `advance` usam a mesma
  linguagem (sem o antigo "primeira transição se nenhuma casar").
- **21.2:** `POST /api/v1/soar/webhook/:origem` com HMAC-SHA256 por origem (segredo `SOAR_ORIGEM_<ORIGEM>` no
  cofre do tenant; aceita o `X-Hub-Signature-256` do GitHub). O incidente é gravado por tenant e devolve
  `incidente_id`, as execuções lançadas (persistidas pelo motor do F18) e a evidência. No crate, o
  `webhook.rs` deixou de descartar o evento: com orquestrador, processa; sem, dá 503.
- **21.3:** o playbook usa os nós de fluxo `agente` (bot com governança F14) e `humano` (caixa F15). Ações
  `soar.avisar`, `soar.revogar_segredo` e `soar.abrir_issue` como nós `ferramenta`; revogar exige `humano`
  aprovado antes, e abrir issue exige aprovação ou `"sem_aprovacao": true`.
- **21.5:** removidos `[soar] audit_key` da config e o `AuditTrail::new(b"placeholder")` do orquestrador. A
  trilha do SOAR no gateway é o livro de evidências (chave no cofre): `soar_incidente`, `soar_execucao` e
  `soar_acao`. No crate, o orquestrador grava na trilha do próprio estado, e há teste.
- **21.6:** `soar_dashboard.rs` lê `/soar/playbooks`, `/soar/events`, `/soar/execucoes` e `/soar/modelos`;
  sem `sample_*` nem saúde fixa; estado vazio "Nenhum playbook. Importe um de `playbooks/` ou crie um"; aba
  Testar abre incidente com `POST /soar/events`.
- **21.7:** `playbooks/soar/{ci-falhou,segredo-vazado,site-fora-do-ar}.json`, embutidos no gateway e
  instaláveis por `POST /soar/modelos/:id/instalar`; bot de exemplo `docs/exemplos/bots/investigador/`.
- **Ligações:** egress → SOAR (o livro chama um gancho quando barra segredo/chave; os segredos agora têm nome
  em `Segredos::acrescentar_nomeado` e o `RegistroChamada` guarda os nomes, nunca os valores) e Sentinela →
  SOAR (`ParaIncidentes` no lugar do `OrchestratorForwarder`).

## 2. Artefatos Gerados

Novos: `crates/zylos-fluxos/src/expressao.rs`, `apps/zylos-gateway/tests/soar_api.rs`, `playbooks/soar/*`,
`docs/exemplos/bots/investigador/*`, `runbooks/rb-zylos-soar.md`, `playbooks/pop-soar-ligar-origem.md`, este
handoff. Reescritos: `apps/zylos-gateway/src/soar_api.rs`, `apps/zylos-cockpit/src/components/soar_dashboard.rs`.
Alterados: `orchestrate_api.rs`, `execucoes_api.rs`, `livro.rs`, `sentinel_runtime.rs`, `lib.rs`, `main.rs`,
`config.rs`, `api_auth.rs` (rota pública do webhook), `tests/rotas_sem_identidade.txt`,
`crates/zylos-soar/src/{playbook,router,orchestrator,webhook}.rs`, `crates/zylos-egress/src/varredura.rs`,
`crates/zylos-agente/src/governanca.rs`, `scripts/simulados_permitidos.txt` (linhas do F21 removidas).

Testes de ponta a ponta (`tests/soar_api.rs`, com modelo, Telegram e GitHub falsos):
`soar_de_ponta_a_ponta` (assinatura certa e errada, filtro verdadeiro e falso, passo do agente, aviso,
issue, evidência encadeada), `acoes_que_mexem_no_cofre_pedem_aprovacao_antes` (egress barra → incidente →
aprovação → revogação no cofre) e `incidente_com_login_e_validacao`.

## 3. Blockers Conhecidos

- **Auditoria dupla pendente** (ver o topo).
- **Fora do F21:** o `apps/zylos-daemon` ainda tem um `POST /soar/events` próprio, só atrás do `local_guard`
  (nota N5 da auditoria do F16, registrada para F20/F26).
- Os YAML antigos (`playbooks/*.yaml`, `docs/soar/runbooks/*.yaml`) não são mais carregados no boot do
  gateway; continuam como documentação. [VERIFICAR] se algum deve virar fluxo.
- `soar.avisar` só fala Telegram; outros canais (e-mail, Slack) ficam para quando o F24/F27 tiverem envio.

## 4. Próximo Passo Esperado

1. Auditoria adversarial `f21-audit.md` com o gateway real: criar origem, mandar webhook assinado, ver o
   incidente, a execução e a evidência no cockpit; depois a isolada `f21-audit-v2.md`.
2. Marcar o aceite da F21 no TRACKRECORD só depois das duas APPROVED.

## 5. Perguntas Abertas

- O padrão de `abrir_issue` com `"sem_aprovacao": true` no modelo de CI fica, ou toda saída para o GitHub deve
  pedir aprovação? (decisão do Victor; hoje o modelo de CI não pede)
