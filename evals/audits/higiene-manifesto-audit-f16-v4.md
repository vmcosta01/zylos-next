# Auditoria v4: higiene do manifesto, F16 no master (commit abf7e31)

**Objeto:** `git show abf7e31` (só `.md`: ARCHITECTURE, PRD, SECURITY, TASKS, HANDOFF_F16 e o arquivo da v3), lido junto com o estado atual de SECURITY.md, ARCHITECTURE.md, PRD.md, TASKS.md e docs/handoffs/HANDOFF_F16.md.
**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero, só leitura; instância nova). **Data:** 2026-12-01
**Veredito: APPROVED** (nenhum documento afirma uma garantia que o código contradiga; ficam notas para a `f16-audit.md`)

> Este relatório entrou num commit próprio, só com ele, e sem edições do gerador (resposta à nota N4).

## 1. Método
- Diff inteiro do abf7e31 e estado atual dos 5 documentos; grep de afirmações de garantia (`isolad|isolamento|outro tenant|garant|por tenant|cobert|todo pedido|nenhuma rota`); referências cruzadas conferidas (ARCHITECTURE §2.4 na l.133; SECURITY §3.0 na l.67).
- Código conferido para cada afirmação nova do §3.0: `webrtc_relay.rs` (`DEFAULT_MAX_RELAY_SESSIONS = 64` l.70, `get_or_create_channel` l.122, "relay session limit reached" l.135 e l.257, `_quem: Identidade` l.247, `Ping`→`Quality` l.443-445); `computer_view_api.rs` (8 `_quem: Identidade` l.351-543; `take_control` l.500-516 não usa); `remote_input.rs::autorizar` (l.269-287, só `lease.user_id`); `api_auth.rs::rota_admin` (l.115-126, só `/control`); `aceita_token_na_query` inclui `/api/v1/events` e `/api/v1/ws` (l.104-105); publicadores no barramento `approvals_api.rs:96`, `bots_api.rs:179,436`, `sentinel_runtime.rs:388,450,769`; `create_sse_router` em `lib.rs:73,257,531`; `rotas_com_identidade.rs:91` lê só `src`; daemon `main.rs:226,233` (`so_desta_maquina`); `get_auditoria` `auditoria.rs:165`; `put_cota` `cotas.rs:194`.
- Routers de crates montados no gateway (`lib.rs:526-570`): `create_cockpit_router`, `create_sse_router`, `create_skills_router` do `zylos-live-comm`.
- Matriz §3.2 nas rotas antigas de decisão: `resolve_approval` e `resolve_agui` chamam `state.do_tenant(&identidade.tenant)` (`approvals_api.rs:557,611`) [observado].
- Nada executado: comportamento em execução é [apenas-crido]. `git status` limpo.

## 2. Achados anteriores (v3)

| Achado | Estado | Evidência |
|---|---|---|
| **C3** | **Resolvido** | Atenuação removida dos 5 documentos. SECURITY.md:76-87, :30, :127-128, :147, :187-192; ARCHITECTURE.md:155-157, :237-239; PRD.md:46-48, :63; HANDOFF_F16.md:66-76 ("furo de **controle**"). Código: `computer_view_api.rs:500-516`, `remote_input.rs:283-286`, `api_auth.rs:119-126` |
| **C4** | **Resolvido** | SECURITY.md:88-93, :32, :151, :212-218; ARCHITECTURE.md:145-147, :158-159, :239-240; PRD.md:48-49, :63; HANDOFF_F16.md:84-88, :93-95; TASKS.md:15-18. Código: `lib.rs:257,531`, `rotas_com_identidade.rs:91`, `api_auth.rs:104-105` |
| **A7** | **Resolvido** | SECURITY.md:94-97, :149; HANDOFF_F16.md:89-92; ARCHITECTURE.md:160, :240; PRD.md:49. Código: `webrtc_relay.rs:70,122-135,257,443-450` |
| **N4** | **Persiste (nota)** | o relatório da v3 entrou no commit de correção, e a l.6 dele é ponteiro de rodada de autoria incerta |
| **N5** | **Resolvido (registrado)** | SECURITY.md:99-101, :323; TASKS.md:102-104; HANDOFF_F16.md:118-119 |
| **N6** | **Resolvido** | SECURITY.md:71-72 ("pode estar incompleta"); §3.4 separa o bloco comentado do alcance do teste (:219-221) |

## 3. Achados novos

### Críticos
Nenhum.

### Avisos
Nenhum.

### Notas (para a `f16-audit.md`; não bloqueiam, porque os documentos já declaram que o isolamento não está garantido e que a lista pode estar incompleta)
- **N7.** O router de skills do `zylos-live-comm` (`crates/zylos-live-comm/src/skills_api.rs:93-98`, montado em `lib.rs:532`) também vem de crate e não pede `Identidade`: `GET /api/v1/skills`, `GET /api/v1/skills/:id` e `POST /api/v1/eval/run`, que escreve no `eval_flywheel` global (`skills_api.rs:150`). SECURITY.md:216-217 diz "como `/events` e `/ws`", mantendo a lista aberta. A `f16-audit.md` deve incluí-lo na varredura da classe "rotas de crate".
- **N8.** A lista de quem publica no barramento (SECURITY.md:90-92) está incompleta: `hermes_api.rs` (l.65, l.469), `orchestrate_api.rs` e os demais `hermes_*_api.rs` também tocam o `EventBus`. Não afirma "só estes"; o inventário completo deve sair da `f16-audit.md`.
- **N9.** HANDOFF_F16.md:26-29 e :40 repetem o TRACKRECORD (16.3 com filtro em aprovações; aceite "nenhuma rota de dados sem `Identidade`"). Estão neutralizadas pelo banner (l.8-10) e pela nota (l.93-95); sugestão, não exigência: "(ver §3, 1b)" junto delas.
- **N10.** SECURITY §5 (l.281-284) descreve as três travas da entrada remota sem remeter ao §3.0 item 1.
- **N11.** Fora do escopo dos documentos: `api_health` e `create_cockpit_router` (que monta `/health`) entram no mesmo `.merge` sob `/api/v1` (`lib.rs:529-530`); se ambos definirem `/health`, o axum entra em pânico [apenas-crido, não verificado].

## 4. Conferências que passaram
- O abf7e31 só mexe em `.md`.
- Os 5 documentos dizem que o isolamento por tenant é feito handler a handler e não está garantido até a `f16-audit.md` e a `-v2` APPROVED: SECURITY.md:18, :31, :69-72, :135-136, :187-188; ARCHITECTURE.md:137, :151-152, :235-236, :289-292; PRD.md:44-46, :63; TASKS.md:16-18; HANDOFF_F16.md:8-10.
- A cobertura de teste deixou de ser apresentada como prova de isolamento (SECURITY.md:218, ARCHITECTURE.md:145-147, HANDOFF_F16.md:93-95).
- As linhas "❌ 404" da matriz §3.2 vêm qualificadas como "descreve o código lido, não uma garantia" (SECURITY.md:135-136).
- Referências cruzadas novas apontam para seções que existem.

## 5. Veredito
**APPROVED.** C3, C4 e A7 resolvidos nos 5 documentos; as afirmações novas batem com o código lido. N7 a N11 são entradas para a `evals/audits/f16-audit.md`. N4 continua como nota de processo.
