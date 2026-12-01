# Auditoria v2: higiene do manifesto, F16 no master (commits 5e209b5 + 7129633)

**Objeto:** `git show HEAD~1 HEAD`, 11 arquivos `.md`. O 7129633 traz as correções e acrescenta `higiene-manifesto-audit-f16.md`.
**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero, só leitura; instância nova). **Data:** 2026-12-01
**Veredito: CHANGES_REQUIRED**

> Correções no commit seguinte; verificação em `higiene-manifesto-audit-f16-v3.md`.

## 1. Método
- Diff do 7129633 inteiro e linhas `+` dos dois commits.
- Afirmações de segurança conferidas em `apps/zylos-gateway/src`: `api_auth.rs` (`rota_admin`, `exigir_auth`, `eh_admin`), `identidade.rs`, `tokens_pessoais.rs`, `computer_view_api.rs`, `webrtc_relay.rs` (`ws_computer_view`, `handle_ws_socket`), `lib.rs:505`.
- Levantamento de `_quem: Identidade` vs `IdentidadeAdmin` nos 14 módulos de `tests/rotas_sem_identidade.txt`.
- Contagem com awk nas linhas por tarefa de `docs/TRACKRECORD.md`.

## 2. Achados anteriores

| Achado | Estado | Evidência |
|---|---|---|
| **C1** | **Parcial** | REST resolvido: `SECURITY.md:146-150`, `:108-109`, `:267-268`; `ARCHITECTURE.md:223-226`; `PRD.md:60`; código `computer_view_api.rs:349-543`, router `:604-626`, `rota_admin` `api_auth.rs:115-126` [observado]. Falta o WebSocket (C2). |
| **A1** | **Resolvido** | `SECURITY.md:79`, `:133-143`; `HANDOFF_F16.md:66-70`; código `tokens_pessoais.rs:365-366,266-292`, `identidade.rs:44,120-123`, `api_auth.rs:206-208` [observado no código; comportamento apenas-crido] |
| **A2** | **Resolvido** | `HANDOFF_F16.md:57-77` com os 6 pontos de `SECURITY.md:264-271` |
| **A3** | **Resolvido** | `MEMORY.md:9-10` separados |
| **A4** | **Resolvido** | `TASKS.md:39-42`, `MEMORY.md:12,124` pedem a troca para 🔵 |
| **A5** | **Parcial (aceitável)** | Corrigidos EVALUATION:122, MEMORY:4/6, HANDOFF_F22:4; README e estado.md em TASKS. Sobrou `TESTING.md:54` (N1) |
| **N1/N2 (v1)** | Resolvidos | `HANDOFF_F13.md:8`; "10 modelos (11 jobs)" |

## 3. Achados novos

### Crítico
**C2.** O WebSocket `/ws/computer-view/:session_id` (`webrtc_relay.rs:243-265`, rota em `:482`) recebe `_quem: Identidade` e não usa; `handle_ws_socket` (`:295-325`) repassa todo frame da sessão sem conferir o tenant. Com login ligado, qualquer token válido de qualquer tenant abre o WS com `?access_token=` (`api_auth.rs:107`) e assiste à tela de outra sessão; o `session_id` vaza pelo `GET /computer-view/sessions` sem filtro [apenas-crido quanto à execução]. A entrada continua presa à concessão `tenant:sub`: o furo é de confidencialidade, não de controle. Nenhum documento cita esse caminho. Conserto: incluir o WS na exceção do §3.3, na matriz §3.2, no §8, em ARCHITECTURE §5, no PRD 4b e no item [PRIORIDADE] 1 do HANDOFF_F16 (ou "o recurso computer-view, REST e WS").

### Avisos
- **A6.** `HANDOFF_F16.md:74-76` diz que os 14 módulos comentados em `rotas_sem_identidade.txt` estão "ainda sem filtro por tenant". Pelo levantamento, a maioria já usa `IdentidadeAdmin` ou filtra por tenant; só `computer_view_api` e `webrtc_relay` ignoram a identidade em dado de tenant.

### Notas
- **N1.** `TESTING.md:54` diz "F13.7 🟡" (é ✅).
- **N2.** `HANDOFF_F13.md:4-5` com parênteses aninhados quebrando a frase.
- **N3.** Cabeçalhos "base master 69c6add" em APP_FLOW, DESIGN_SYSTEM, EVALUATION, TESTING e nos HANDOFF F14, F15, F17, F19, F22, F28.
- **N4.** O arquivo da v1 entrou no mesmo commit das correções, gravado pelo gerador; o texto não pôde ser confirmado como o do auditor original.

## 4. Conferências que passaram
- Contagens: 199 linhas de tarefa, 95 ✅, 97 ⬜, 6 🟡, 1 ➖; por fase F13 10/11, F14 9/10, F15 8/9, F16 9/9, F17 9/9, F19 36/42, F22 8/9, F28 6/10 — batem com MEMORY, TASKS, PRD e HANDOFFs.
- Aceite do noturno `[ ]`; 3 aceites da F16 `[x]`.
- Nenhuma fase dada como concluída.

## 5. Veredito
**CHANGES_REQUIRED.** Para APPROVED: corrigir C2 nos 6 lugares; A6 e N1 podem virar itens no TASKS.
