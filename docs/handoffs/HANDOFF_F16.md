# HANDOFF F16 — Identidade e isolamento por tenant

> **Handoff parcial. A fase NÃO está concluída pelo AGENTS.md.** No [TRACKRECORD](../TRACKRECORD.md) as
> 9 tarefas (16.1 a 16.9) e os 3 aceites estão ✅/[x], mergeados no `master` pelo
> [#80](https://github.com/vmcosta01/zylos-next/pull/80) (`82a7f56`). Falta a dupla auditoria:
> `evals/audits/f16-audit.md` e `f16-audit-v2.md`, ambas APPROVED, ainda não existem.

**Data:** 2026-12-01 · **Base:** `master` em `82a7f56` · **Plano:** [PLANO-100, F16](../PLANO-100.md)
· **Quadro:** [TASKS.md](../../TASKS.md) · **Memória:** [MEMORY.md](../../MEMORY.md)

## 1. Contexto Aprovado

Só o que o TRACKRECORD registra. A coluna Auditoria de cada linha cita build, testes, clippy e fmt ("Rust: ok");
o 16.8 cita também execução real do binário no modo local. Não há entrada do #80 no log cronológico.

- **Modelo (plano):** tudo pertence a `(tenant, dono)`; tenant implícito `local` e dono `local:dono` no modo
  local; papéis `dono_tenant`, `admin`, `operador`, `aprovador`, `leitor`.
- **16.1** (lote 1): banco de execuções `user_version = 2` com `tenant` e `dono` e índice `(tenant, criada_em)`;
  migração testada sobre a fixture v1 real.
- **16.2** (lotes 1 e 2): `Identidade { tenant, dono, papeis }` com `FromRequestParts` (sem ela, 401); teste do
  roteador falha se um handler não pede `Identidade` e não está na lista de exceções.
- **16.3** (lotes 1 a 10): filtro por tenant em execuções, threads, fluxos, documentos, rastreamentos,
  rastro/custos, aprovações e regras, Spaces, memória, arquivos, goals, datasets e experimentos, bots e frota,
  empresas, rotas da instalação (`IdentidadeAdmin`), painel do desktop, reações, canais, documentos CRDT e
  webhooks. Outro tenant leva 404; quem não pode alterar leva 403.
- **16.4** (lote 11): espaço de trabalho por tenant em `<espacos>/.tenants/<tenant>/<execução>`. A auditoria do
  lote achou o `runId` do AG-UI aceitando `..` e `.tenants`; corrigido.
- **16.5** (lote 12): um cofre `zylos-vault` por tenant, senha derivada por HMAC-SHA256; rotas `/cofre`. A
  auditoria do lote achou que qualquer tenant usava o Slack, o Notion e o Linear do dono da máquina; corrigido.
- **16.6** (lote 13): tokens pessoais `zyl_pat_…` (só o SHA-256 guardado), escopo `ler`, validade de 1 a 365
  dias; `zylos-cli login`/`logout`; aba "Tokens e cofre" no cockpit.
- **16.7** (lote 14): cotas por tenant (`max_simultaneas`, `max_custo_diario_usd`), 429 `cota-do-tenant`.
- **16.8** (lote 15): auditoria de acesso no `zylos-audit-log` (antes órfão), `GET /auditoria`. No CI do #80:
  corrida de migração (`duplicate column name: tenant`) e um teste instável no Windows, os dois corrigidos.
- **16.9** (lote 1): `/execucoes/:id/eventos` dá 404 para outro tenant.
- **Aceites [x]:** leitor de outro tenant lista execuções vazias (JWT real); nenhuma rota de dados sem
  `Identidade` (`tests/rotas_sem_identidade.txt` só com 6 rotas: login, refresh, registro, logout, esquemas e
  validação de fluxo); modo local sem login funciona sem configuração (binário real com `HOME` vazio).

## 2. Artefatos Gerados

Arquivos novos no #80 (`git diff --name-status 69c6add 82a7f56`):

- `apps/zylos-gateway/src/identidade.rs`, `cofre_tenant.rs`, `tokens_pessoais.rs`, `cotas.rs`, `auditoria.rs`
- `apps/zylos-gateway/tests/rotas_com_identidade.rs`, `apps/zylos-gateway/tests/rotas_sem_identidade.txt`
- `crates/zylos-agente/tests/fixtures/execucoes_v1.db`
- `crates/zylos-audit-log/src/acesso.rs`
- `apps/zylos-cli/src/login.rs`
- `apps/zylos-cockpit/src/components/tokens_panel.rs`

Alterados (entre outros): `crates/zylos-agente/src/duravel.rs` e as APIs do gateway citadas no 16.3;
`docs/agente.md` (cofre e `ZYLOS_TENANT_INSTALACAO`). O #80 mexeu em 100 arquivos (+7295/−657).

## 3. Blockers Conhecidos

- **Dupla auditoria inexistente** para a fase (nem `f16-audit.md` nem `f16-audit-v2.md`).
- **Pontos que a `f16-audit.md` deve olhar**, da lista do `SECURITY.md` §8 e da auditoria de documentos
  [higiene-manifesto-audit-f16.md](../../evals/audits/higiene-manifesto-audit-f16.md). Os dois primeiros são
  furos de segurança e têm **prioridade**:
  1. **[PRIORIDADE] Controle remoto do computador sem filtro de tenant:** em
     `apps/zylos-gateway/src/computer_view_api.rs`, 8 handlers recebem `_quem: Identidade` e não a usam
     (`push_frame`, `list_sessions`, `get_session`, `create_session`, `terminate_session`, `take_control`,
     `release_control`, `get_screenshot`). Além disso, o `DELETE /computer-view/sessions/:id` não está em
     `rota_admin`. Pela leitura do código, qualquer identidade, até um `leitor` de outro tenant, lista e
     encerra sessões alheias (não executado; achado C1 da auditoria de documentos).
     **1a. O WebSocket `/ws/computer-view/:session_id` também:** `ws_computer_view` em
     `apps/zylos-gateway/src/webrtc_relay.rs` (l. 243 a 265) recebe `_quem: Identidade` e não usa, e
     `handle_ws_socket` repassa a tela da sessão sem conferir o tenant. Com login ligado, um token válido de
     outro tenant (`?access_token=`) assiste à tela de qualquer sessão; o `session_id` aparece no
     `GET /computer-view/sessions`, que não filtra. É furo de **confidencialidade**: a entrada (mouse e
     teclado) continua presa à concessão `tenant:sub` (achado C2 da
     [auditoria v2](../../evals/audits/higiene-manifesto-audit-f16-v2.md), pela leitura do código).
  2. **[PRIORIDADE] Token pessoal criado no modo local vira `dono_tenant` quando a instalação liga
     `ZYLOS_AUTH_SECRET`:** no modo local, `POST /api/v1/tokens` grava o token com `papeis=[dono_tenant]`, e
     `TokensPessoais::validar` não confere em que modo o token nasceu. Com login ligado, esse token passa por
     `administra_a_instalacao()` e abre as rotas `IdentidadeAdmin` por até 365 dias (achado A1, só pela leitura
     do código).
  3. **Papéis `operador` e `aprovador` sem caminho de emissão:** o login só aceita
     `admin/editor/viewer/service_account` (`auth_api.rs`).
  4. **`editor` e `service_account` viram `leitor`** na conversão para os papéis novos (`identidade.rs`).
  5. **Bloco comentado em `apps/zylos-gateway/tests/rotas_sem_identidade.txt`:** sobrou um comentário com 14
     módulos e o título "Ainda sem filtro por tenant: o restante do 16.3". Pelo levantamento da
     [auditoria v2](../../evals/audits/higiene-manifesto-audit-f16-v2.md), o título está velho: a maioria
     desses módulos já usa `IdentidadeAdmin` ou filtra por tenant, e só `computer_view_api` e `webrtc_relay`
     ignoram a identidade em dado de tenant (itens 1 e 1a). Tarefa: limpar o bloco comentado.
  6. **Convivência do `local_guard` com o modo servidor** (multi-tenant atrás de proxy).
- **Desvios do plano registrados no TRACKRECORD:**
  - 16.4: caminho `.tenants/` em vez de `~/.zylos/tenants/<tenant>/espacos/`.
  - 16.6: o `zylos-cli login` não abre o navegador; pede o token criado no cockpit.
  - 16.7: módulo próprio `cotas.rs`, em vez de `rate_limit.rs`/`precos.rs`.
- **Testes do plano sem registro no TRACKRECORD:** a "matriz automática" (tenant B tentando ler, alterar e
  apagar recursos do tenant A com cada papel, gerada da lista de rotas) e "CLI com PAT: listar, executar bot,
  aprovar". O que está registrado são testes por store e o teste de roteador que exige `Identidade`. [VERIFICAR]
- **Achado no #80 fora da F16:** 22.9 (modelo local lento em CPU sem AVX-512) entrou como ⬜ no TRACKRECORD.

## 4. Próximo Passo Esperado

1. **Dupla auditoria:** rodar a auditoria adversarial `evals/audits/f16-audit.md` (juiz ≠ gerador, com JWT real
   nos 3 modos: local sem login, local com `ZYLOS_AUTH_SECRET`, multi-tenant). Depois das correções, rodar a
   isolada `f16-audit-v2.md`. A fase só fecha com as duas **APPROVED**, citadas neste handoff. Começar pelos
   dois itens marcados [PRIORIDADE] na seção 3.
2. Acrescentar ao log do TRACKRECORD a entrada do #80 e corrigir o "Resumo por fase".
3. Liberado pelo F16: 15.8 (vínculo do canal a um `dono`), F18, F24 e F27A (tokens pessoais para clientes MCP).

## 5. Perguntas Abertas

- A matriz automática de rotas × papéis que o plano pede existe, ou o teste de roteador mais os testes por store
  a substituem? [VERIFICAR]
- O `zylos-cli` aprova pedidos com token pessoal (teste do plano "CLI com PAT ... aprovar")? Hoje não há
  subcomando `aprovacoes` no `zylos-cli` (ver [HANDOFF_F15](HANDOFF_F15.md)). [VERIFICAR]
- O desvio do 16.6 (login sem abrir o navegador) é aceito como definitivo? (decisão do Victor)
