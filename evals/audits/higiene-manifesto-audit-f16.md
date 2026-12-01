# Auditoria: higiene do manifesto, F16 no master (commit 5e209b5)

**Objeto:** só `git show 5e209b5` ("docs: F16 no master (#80)"), 9 arquivos `.md`, +323/−118.
**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero, só leitura). **Data:** 2026-12-01
**Veredito: CHANGES_REQUIRED**

> As correções e a verificação delas ficam em `higiene-manifesto-audit-f16-v2.md`.

## 1. Método
1. O que a mudança precisa cumprir (AGENTS.md, Conceito #7, TRACKRECORD como fonte): documentos descrevem o master `82a7f56` como ele é no código; nenhuma fase "concluída" sem `fN-audit.md` e `fN-audit-v2.md` APPROVED; números batem com as linhas por tarefa; documentos não se contradizem; afirmações de segurança só se o código as sustenta.
2. Diff inteiro lido; o commit só mexe em `.md`.
3. Fontes: `apps/zylos-gateway/src` (`api_auth.rs`, `identidade.rs`, `tokens_pessoais.rs`, `cofre_tenant.rs`, `cotas.rs`, `auditoria.rs`, `computer_view_api.rs`, `lib.rs`); `cargo metadata --no-deps --offline` com alcance transitivo; `git show <rev>:docs/TRACKRECORD.md` em 69c6add, 82a7f56 e HEAD; `gh run view 46595741008`; `gh pr view 80`.
4. Rótulos: **[observado]** = saída ou código visto; **[apenas-crido]** = concluído lendo o código sem executar.

## 2. Amostras conferidas

| # | Afirmação | Onde conferi | Resultado |
|---|---|---|---|
| 1 | #80 mergeado como 82a7f56; 100 arquivos, +7295/−657 | `gh pr view 80`; `git diff --shortstat` | Confere [observado] |
| 2 | Arquivos novos no HANDOFF_F16 §2 | `git diff --name-status 69c6add 82a7f56` | Confere, 11 arquivos [observado] |
| 3 | 34 crates usados, 21 sem dono; `zylos-audit-log` saiu dos órfãos | `cargo metadata` | Confere [observado] |
| 4 | F16 9/9 ✅ e 3 aceites [x] | TRACKRECORD l.157–171 | Confere [observado] |
| 5 | Resumo do TRACKRECORD: total 62, cabeçalho "56 de 198", linhas somam 95 de 199 | regex nas linhas | Confere; as linhas por fase da tabela já somam 95, atrasados só o Total e o cabeçalho [observado] |
| 6 | 13.7 ✅ pelo run 46595741008, 10 modelos verdes | `gh run view`; TRACKRECORD l.98 | Confere (11 jobs: o glm-5.3-flash roda em 2 modos); aceite l.109 segue `[ ]` [observado] |
| 7 | 22.9 ⬜, F22 8 de 9 | TRACKRECORD l.311 | Confere [observado] |
| 8 | Ordem das camadas até `exigir_auth` → `auditar` | `lib.rs:574-589` | Confere [observado] |
| 9 | Login só aceita `admin/editor/viewer/service_account`; `editor`/`service_account` → `leitor` | `auth_api.rs:32`; `identidade.rs:42-51,74-86` | Confere [observado] |
| 10 | Decisão exige `admin` no middleware e `pode_aprovar` | `api_auth.rs:206,321-323`; `identidade.rs:108` | Confere [observado] |
| 11 | `take_control` recebe `_quem` e não usa | `computer_view_api.rs:500-506` | Confere [observado] |
| 12 | Tokens pessoais: até 50, 1–365 dias (padrão 90), escopo `ler` só GET/HEAD, token não cria token, papéis ≤ criador | `tokens_pessoais.rs:39-42,343-385`; `api_auth.rs:298-304` | Confere [observado] |
| 13 | `rotas_sem_identidade.txt`: 6 exceções e bloco comentado com 14 módulos fora do teste | o arquivo; `rotas_com_identidade.rs:119` | Confere [observado] |
| 14 | Auditoria: leitor 403; `?todos=1` só para quem administra a instalação; variáveis e caminhos | `auditoria.rs`, `cofre_tenant.rs:83`, `cotas.rs:90-98`, `tokens_pessoais.rs:116` | Confere [observado] |
| 15 | "Ninguém vê nem altera recurso de outro tenant (404), nem `admin`" (SECURITY §3.3) | `computer_view_api.rs`: 8 handlers com `_quem` sem uso | **Refutada** (C1) |
| 16 | Tokens criados no modo local não dão acesso extra (SECURITY [^2]) | `tokens_pessoais.rs`, `identidade.rs`, `api_auth.rs` | **Refutada** (A1) [apenas-crido] |
| 17 | MEMORY.md como lista legível | `MEMORY.md:9` | **Defeito de formato** (A3) |

## 3. Achados

### Crítico
**C1.** `SECURITY.md:136` declara isolamento absoluto entre tenants. Em `computer_view_api.rs`, 8 handlers recebem `_quem: Identidade` e não usam (`push_frame`, `list_sessions`, `get_session`, `create_session`, `terminate_session`, `take_control`, `release_control`, `get_screenshot`), e `DELETE /computer-view/sessions/:id` não está em `rota_admin`: qualquer identidade, inclusive `leitor` de outro tenant, lista e encerra sessões alheias [apenas-crido quanto à execução]. SECURITY:108 e §8 só admitem o `take_control`; ARCHITECTURE:223 e PRD:60 generalizam sem ressalva. Conserto: exceção explícita no §3.3, linha 108 e §8 ampliados ao módulo, ressalva em ARCHITECTURE §5 e PRD 4b.

### Avisos
- **A1.** `SECURITY.md:132-133` ([^2]): no modo local, `POST /api/v1/tokens` grava token com `papeis=[dono_tenant]`; se depois a instalação liga `ZYLOS_AUTH_SECRET`, `TokensPessoais::validar` não confere em que modo o token nasceu, e o token vira `dono_tenant` com `administra_a_instalacao()`, abrindo as rotas `IdentidadeAdmin` por até 365 dias. `SECURITY.md:79` omite esse caminho de emissão.
- **A2.** `HANDOFF_F16.md:54-65` (Blockers) não traz os pontos que `SECURITY.md:251-255` manda a auditoria olhar.
- **A3.** `MEMORY.md:9` termina em `…HANDOFF_F16.md).- **Não iniciadas:** …`, sem quebra de linha.
- **A4.** O resumo do TRACKRECORD (l.69) marca a F16 ✅; TASKS:39-41 e MEMORY:11 não pedem trocar para 🔵.
- **A5.** Documentos vizinhos contraditórios: README.md:22 e docs/estado.md:15 ("execuções não são isoladas por tenant"); EVALUATION.md:122 ("F13.7 🟡"); MEMORY.md:6 e HANDOFF_F22.md:4 ("8 tarefas" da F22, agora 8 de 9); MEMORY.md:4 ("198 tarefas", são 199).

### Notas
- **N1.** HANDOFF_F13.md:8 mantém "Base 69c6add".
- **N2.** "10 modelos" = 11 jobs.
- **N3.** O ramo do F19 lote 10 (38 de 42) envelhece o "36 de 42" quando entrar.
- **N4.** Nenhum documento declara a F16 concluída [observado].
- **N5.** Os `[VERIFICAR]` do diff são honestos e sustentados pelo código.

## 4. Veredito
**CHANGES_REQUIRED.** Números, hashes, run de CI, contagem de crates e a maior parte da matriz conferem. Para APPROVED: corrigir C1 e A1 a A4; A5 pode virar itens no TASKS.
