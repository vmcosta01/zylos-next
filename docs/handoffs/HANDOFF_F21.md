# HANDOFF F21 — SOAR real de ponta a ponta

> **Status:** 7 de 7 tarefas ✅ no [#90](https://github.com/vmcosta01/zylos-next/pull/90). Auditorias: a
> adversarial [f21-audit.md](../../evals/audits/f21-audit.md) e a isolada [v2](../../evals/audits/f21-audit-v2.md)
> reprovaram e foram corrigidas; a isolada [v3](../../evals/audits/f21-audit-v3.md) **APPROVED** (0 críticos,
> 0 altos, 0 médios).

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

- **Auditoria 1** ([f21-audit.md](../../evals/audits/f21-audit.md)): REJECTED com 0 críticos, 2 altos, 6 médios e
  6 baixos. Corrigidos na mesma PR: aprovação forjável pelas entradas (agora só vale bloco `humano` ancestral
  com pedido aprovado na caixa), texto de saída sem egress completo (agora cofre do tenant + formatos de chave),
  Telegram da instalação usado por qualquer tenant, cache do cofre crescendo com `?tenant=` inventado, origens
  `egress`/`sentinela` forjáveis, incidente do egress caindo no tenant `local`, falta de proteção contra
  repetição/limite/corpo grande, filtro do playbook do site enganável (`comeca_com`), `repo` sem validação,
  colisão `-`/`_` no nome da origem, filtro inválido silencioso, `jq` errados no runbook, testes só no modo
  local. Testes novos em `tests/soar_api.rs`: `com_login_e_dois_tenants`,
  `saidas_passam_pelo_egress_e_telegram_e_da_instalacao`, `webhook_repetido_grande_e_limite` e a aprovação
  forjada em `acoes_que_mexem_no_cofre_pedem_aprovacao_antes`.
- **Auditoria 2 isolada** ([f21-audit-v2.md](../../evals/audits/f21-audit-v2.md)): REJECTED com 1 alto (N1) e 4
  médios. Corrigidos: N1 (o motor marca o `humano` ancestral de `soar.revogar_segredo` com
  `exige_papel_amplo`; `aplicar_decisao` dá 403 a quem não é dono/admin, em todas as rotas de decisão; a ação
  só aceita pedido marcado), N2 (a chave de repetição inclui os dados, sem `execucao_id`/`passo`), N3 (o pedido
  do `humano` nasce no tenant e com o dono de quem roda o fluxo), N4 (`egress` e `sentinela` fora do limite
  por minuto), N5 (TRACKRECORD), N8 (falha fechado sem cofre; `rotulos` varridos) e N9 (filtro sem `down`).
- **Pendências registradas da auditoria 2 (baixas):** N6 (`sem_aprovacao` deixa operador usar o
  `GITHUB_TOKEN` do tenant para abrir issue; decisão do Victor), N7 (o webhook responde 404 para origem/tenant
  desconhecido e 401 para assinatura errada, o que revela origens existentes), o `decidido_por` da caixa ainda
  vem do corpo da decisão (é do F15; o papel de quem decide já é conferido), replay depois de 10 minutos e
  ausência de teto de playbooks simultâneos (o limite por minuto segura a entrada).
- **Baixos da auditoria 3 (pendências):** B1 `egress` e `sentinela` sem teto próprio (o Sentinela varia o
  `raw_payload`, então a repetição não o segura); B2 falta teste do pedido do `humano` com dois tenants e do 403
  nas outras 3 rotas de decisão; B3 o resumo do pedido é texto do autor e não diz qual segredo a revogação apaga
  (o motor devia acrescentar o nome), junto do `decidido_por` vindo do corpo.
- **Achado 14 da auditoria 1 (registrado, não corrigido):** o crate `zylos-soar` ficou como biblioteca; o
  `webhook.rs` dele não tem autenticação, mas não é montado em nenhum binário. Sem app dono depois do F21, o
  crate fica reservado para a tarefa 20.5 em `examples/tests/arquitetura.rs` (teste do F24).
- **Fora do F21:** o `apps/zylos-daemon` ainda tem um `POST /soar/events` próprio, só atrás do `local_guard`
  (nota N5 da auditoria do F16, registrada para F20/F26).
- Os YAML antigos (`playbooks/*.yaml`, `docs/soar/runbooks/*.yaml`) não são mais carregados no boot do
  gateway; continuam como documentação. [VERIFICAR] se algum deve virar fluxo.
- `soar.avisar` só fala Telegram; outros canais (e-mail, Slack) ficam para quando o F24/F27 tiverem envio.

## 4. Próximo Passo Esperado

1. Execução real feita em 2026-12-01: binário do gateway com modelo e Telegram falsos; webhook assinado → `202`,
   execução `ok` do `soar-site-fora-do-ar`, livro `valida: true`; painel SOAR do cockpit (build `trunk`)
   mostrando incidentes, execuções e hash da evidência (capturas em `/mnt/project-files/f21-soar/`).
2. Decidir o achado 14 (apagar o `webhook.rs` do crate ou montar com HMAC) junto com o F20/F26.

## 5. Perguntas Abertas

- O padrão de `abrir_issue` com `"sem_aprovacao": true` no modelo de CI fica, ou toda saída para o GitHub deve
  pedir aprovação? (decisão do Victor; hoje o modelo de CI não pede)
