# Auditoria v3: higiene do manifesto, F16 no master (commits 5e209b5, 7129633 e 3137dfb)

**Objeto:** `git show 3137dfb` (16 arquivos `.md`), lido junto com os dois commits anteriores.
**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero, só leitura; instância nova). **Data:** 2026-12-01
**Veredito: CHANGES_REQUIRED**

> Correções no commit seguinte; verificação em `higiene-manifesto-audit-f16-v4.md`.

## 1. Método
- Diff inteiro do 3137dfb; estado atual de SECURITY, ARCHITECTURE, PRD, TESTING, APP_FLOW e dos HANDOFF F13–F28.
- Código: `webrtc_relay.rs` (`ws_computer_view` l.243-266, `handle_ws_socket` l.292-477, `get_or_create_channel` l.122-150, rota l.482), `computer_view_api.rs` (l.349-627), `remote_input.rs` (l.74-85, `autorizar` l.269-287), `api_auth.rs` (l.95-112, `rota_admin` l.115-126, `user_id` l.325-328), `lib.rs` (l.526-562), `crates/zylos-live-comm/src/{routes.rs,ws.rs,event_types.rs,approval.rs}`, `approvals_api.rs`, `bots_api.rs`, `tests/rotas_com_identidade.rs`.
- Grep de `_quem: Identidade` e `IdentidadeAdmin` em todo `apps/zylos-gateway/src` e de toda rota sob `/api/v1`, incluindo as que vêm de crates.
- Nada executado: comportamento em execução é [apenas-crido].

## 2. Achados anteriores (v2)

| Achado | Estado | Evidência |
|---|---|---|
| **C2** | **Resolvido**, com ressalva (C3) | `SECURITY.md:110`, `:147-155`, `:271-274`; `ARCHITECTURE.md:223-227`; `PRD.md:60`; `HANDOFF_F16.md:66-72`; código `webrtc_relay.rs:247,482`, `api_auth.rs:107` |
| **A6** | **Resolvido** | `HANDOFF_F16.md:81-85`; levantamento refeito |
| **N1** | **Resolvido** | `TESTING.md:54` |
| **N2** | **Resolvido** | `HANDOFF_F13.md:4-6` |
| **N3** | **Resolvido** | cabeçalhos atualizados; zero "base master 69c6add" fora de `evals/` |
| **N4** | **Persiste (nota)** | o arquivo da v2 entrou no commit de correção, gravado pelo gerador |

## 3. Achados novos

### Crítico
**C3.** "A entrada continua presa à concessão / furo só de confidencialidade" (`HANDOFF_F16.md:70-71`, `SECURITY.md:110`, `:153-154`, `ARCHITECTURE.md:227`) não se sustenta. `rota_admin` só exige `admin` sem tenant; `take_control` ignora `_quem`; o middleware grava `ControlLease.user_id = "<tenant>:<sub>"` de quem pede; `Entrada::autorizar` só compara esse `user_id`; a injeção vai sempre ao computador do gateway. Com as 3 travas ligadas, um `admin` do tenant B assume a concessão e digita na máquina da instalação [apenas-crido]. `get_screenshot` e a captura local fotografam o monitor da instalação para qualquer identidade. É furo de **controle**, não só de confidencialidade, e contradiz §3.1 ("o que mexe na máquina inteira" = `IdentidadeAdmin`).

**C4.** `/api/v1/events` (SSE) e `/api/v1/ws` vêm do crate `zylos-live-comm` (`routes.rs:28-32`, `ws.rs:19-25`, montados em `lib.rs:257,531`), não pedem `Identidade`, e `EventEnvelope` não tem tenant. Passam por eles pedidos e decisões de aprovação, estados de bot com títulos de erro, alertas do Sentinela e envelopes do Hermes. Qualquer token válido de qualquer tenant recebe tudo [apenas-crido]. Refuta `SECURITY.md:101`, `:147`, e o alcance dado ao teste `rotas_com_identidade` em `:171-175` (o teste só lê `apps/zylos-gateway/src`, rotas montadas de crates escapam); `ARCHITECTURE.md:230-231`; `PRD.md:60`.

### Avisos
- **A7.** O WS do computer-view cria canal de relay para qualquer `session_id` sem conferir se a sessão existe (`webrtc_relay.rs:254`, `:122-150`, teto 64 em `:70`): qualquer identidade esgota o teto e `push_frame` passa a 503 [apenas-crido]; um `Ping` de espectador vira `Quality` difundido a todos (`:443-450`).

### Notas
- **N5.** `apps/zylos-daemon` abre servidor próprio com `POST /soar/events` sem autenticação, só atrás do `local_guard` (`main.rs:217-243`). Fora da F16; registrar para F20/F26.
- **N6.** `SECURITY.md:177-179` é literalmente verdadeira; a lista de módulos crescerá com C4.

## 4. Conferências que passaram
- O 3137dfb só mexe em `.md`.
- `crdt_sync::ws_sync`, `eventos_painel::get_painel` e `agui_api` filtram por tenant [observado].
- `relay_api::post_pair` aceita qualquer `Identidade`, mas exige código que só `IdentidadeAdmin` gera.

## 5. Veredito
**CHANGES_REQUIRED.** Para APPROVED: C3 (tirar a atenuação e declarar o alcance real), C4 (documentar `/events` e `/ws` e corrigir o alcance do teste em §3.4); A7 como subitem do HANDOFF_F16. Correções de documento; o conserto do código segue para a `f16-audit.md`.
