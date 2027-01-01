# Playbook: Auth Setup (pb-auth-setup)

**Versão:** 1.2.1 · **Data:** 2026-12-15 · **Próxima revisão:** 2027-03-15 (ou após qualquer incidente de acesso)

## 1. Visão Geral

**Cenário coberto:** ligar e validar a autenticação de tokens (JWT) do zylos-gateway nesta máquina, quando se quer sair do "modo local" (rotas abertas) para o modo com login.

**Gatilho de ativação:** decisão da dona de expor o gateway além do loopback, ou desejo de ter tokens pessoais e revogação; pode ser manual ou disparado pelo agente zylos como tarefa.

**SLA/RTO/RPO:** não se aplica a prazo de serviço (uso pessoal). Meta prática: gateway autenticado funcionando na mesma sessão; rollback é voltar a variável de ambiente e reiniciar.

**Runbooks referenciados:** [runbooks/rb-zylos-auth.md](../runbooks/rb-zylos-auth.md) (execução passo a passo do auth) e [docs/soar/soar-auth-breach.md](../docs/soar/soar-auth-breach.md) (resposta a vazamento de credencial). Não existe ainda um arquivo `.runbook.yaml` específico para este playbook; os passos executáveis estão na seção 4 deste documento e no runbook citado.

**Como o zylos funciona aqui (importante):**
- O gateway roda em `127.0.0.1:3000`. Sem `ZYLOS_AUTH_SECRET`, o modo local deixa as rotas comuns abertas para quem está na própria máquina; decisões humanas só pelo loopback.
- Com `ZYLOS_AUTH_SECRET` (32 bytes ou mais), toda rota sob `/api/v1` exige `Authorization: Bearer <jwt>`, exceto as públicas (`/api/v1/health` e as de login/refresh).
- Não há usuários e senhas no gateway ainda. Emitir token exige a credencial de bootstrap `ZYLOS_AUTH_BOOTSTRAP_TOKEN` (32 bytes ou mais). Sem ela, `/api/v1/auth/login` e `/api/v1/auth/register` respondem 503 (falha fechada). `/auth/register` está desabilitado (501) até existir um user store — **não existe ainda**.

## 2. Nível Senior (a dona do sistema + o agente zylos como arquiteto)

Não há equipe: os papéis abaixo são exercidos pela própria pessoa (dona) e pelo agente zylos que executa o procedimento.

**RACI:**
| Papel | Dona do PC (pessoa que não programa) | Agente zylos (executa) | Gateway (comporta-se) |
|---|---|---|---|
| Definir `ZYLOS_AUTH_SECRET` e `ZYLOS_AUTH_BOOTSTRAP_TOKEN` | Accountable (decide quando ligar) | Responsible (escreve na configuração, nunca mostra o valor) | Consulted (valida tamanho no arranque) |
| Emitir o primeiro token | Informed (só vê que funcionou) | Responsible (faz o POST com o bootstrap) | Responsible (emite e valida) |
| Decidir papel de cada token (`admin`/`editor`/`viewer`/`service_account`) | Accountable | Consulted (sugere o menor papel suficiente) | Informed (aplica) |
| Revogar/rotacionar | Accountable | Responsible | Informed |

**Severidade (adaptada a uso pessoal):**
- **SEV-1:** secret ou bootstrap vazou para fora da máquina → revogar tudo e trocar imediatamente (seguir [docs/soar/soar-auth-breach.md](../docs/soar/soar-auth-breach.md)).
- **SEV-2:** gateway exposto à rede sem secret (`ZYLOS_SEM_LOGIN_NA_REDE=1` ligado sem necessidade) → desligar já.
- **SEV-3:** token vencido ou revogado sendo usado (401 esperado) → só emitir novo.
- **SEV-4:** dúvida sobre tamanho do secret → conferir antes de ligar.

**Gates de decisão (objetivos):**
- Gate 1: `ZYLOS_AUTH_SECRET` tem 32 bytes ou mais? (Sim → seguir; Não → gerar maior.)
- Gate 2: `ZYLOS_AUTH_BOOTSTRAP_TOKEN` definido e com 32 bytes ou mais? (Sim → seguir; Não → as rotas de login devolvem 503.)
- Gate 3: login devolveu token e uma chamada com Bearer em rota **protegida** (por exemplo `GET /api/v1/bots`) respondeu 200? (Sim → concluído; Não → voltar ao modo local e revisar. `/api/v1/health` não serve para este teste: é rota pública e responde mesmo sem token.)

**Trade-offs:** o modo sem senhas com token de bootstrap é deliberado (F11.11.1/F11.11.8) — evita que qualquer processo local cunhe token `admin`. O custo é que só quem tem o bootstrap emite o primeiro token. `ZYLOS_AUTH_SECRET` ausente = modo local fail-closed para decisões; não há segredo fallback no código.

## 3. Nível Pleno (o agente zylos executando)

Fluxo de decisão:
- SE o secret não existe OU tem menos de 32 bytes → ENTÃO gerar e definir `ZYLOS_AUTH_SECRET` antes de tudo.
- SE o bootstrap não existe OU tem menos de 32 bytes → ENTÃO definir `ZYLOS_AUTH_BOOTSTRAP_TOKEN`; SENÃO as rotas de login devolvem 503.
- SE o POST de login devolve `access_token` → ENTÃO validar com uma rota **protegida** (`GET /api/v1/bots` ou `GET /api/v1/aprovacoes`); SENÃO registrar o erro e parar no Gate 2.
- SE a validação devolve 401 → ENTÃO parar, voltar ao modo local (sem secret) e revisar; NÃO expor o gateway nesse estado.

Tabela de escalação (não há quem contatar além de você mesma e do agente):
| Condição | O que fazer | Onde olhar | Tempo |
|---|---|---|---|
| Login 503 | Conferir as duas variáveis de ambiente | `crates/zylos-auth/src/tokens.rs` e `apps/zylos-gateway/src/auth_api.rs` | imediato |
| Login 401/400 | Papel desconhecido ou bootstrap errado | `crates/zylos-auth/src/roles.rs` | imediato |
| Tudo 401 com secret válido | Token revogado ou vencido | banco `ZYLOS_REVOKED_DB` (padrão `data/revoked.db`) | minutos |

**Comunicação:** interna é o próprio registro da máquina (auditoria em `ZYLOS_AUDITORIA_DB`, visível em `GET /api/v1/auditoria`); externa não existe — não há Slack, PagerDuty nem clientes neste sistema.

**Métricas de sucesso:** 100% das rotas de decisão exigindo Bearer; 0 chamadas 401 em uso normal após emissão; revogação confirmada em uma tentativa com token revogado.

## 4. Nível Júnior (qualquer pessoa na frente do terminal — copiar e colar)

Passos de verificação rápida:

1. **Conferir o secret.** Rode `echo $ZYLOS_AUTH_SECRET | wc -c` (Linux/macOS) ou conte o valor no PowerShell. Esperado: um número maior ou igual a 33 (32 do secret + 1 do `echo`). Se der menos, gere outro antes de continuar.
2. **Emitir o primeiro token.** Faça `POST http://127.0.0.1:3000/api/v1/auth/login` com `Authorization: Bearer <ZYLOS_AUTH_BOOTSTRAP_TOKEN>` e o corpo JSON com `user_id`, `tenant_id` e `roles` (papéis válidos: `admin`, `editor`, `viewer`, `service_account`; qualquer papel fora dessa lista devolve 400). Esperado: JSON com `access_token` (e `refresh_token` se o par for emitido). Se vier 503, o bootstrap não está definido ou é curto.
3. **Validar o token em rota protegida.** Faça `GET http://127.0.0.1:3000/api/v1/bots` com o cabeçalho `Authorization: Bearer <token>`. Esperado: resposta 200 com a lista de bots. Não use `/api/v1/health` para este teste: é rota pública e responde mesmo sem token, então não valida nada. Também serve `GET /api/v1/aprovacoes`.
4. **Criar mais tokens para outros papéis.** Repita o passo 2 com `roles` diferentes. Não existe ainda um endpoint de gestão de usuários (`/api/v1/auth/register` responde 501) — cada token é emitido pelo login com bootstrap.
5. **Revogar um token.** O passo a passo de revogação está em [runbooks/pop-token-revoke.md](../runbooks/pop-token-revoke.md).

**Quando NÃO agir e parar:**
- Nunca coloque o secret ou o bootstrap em arquivo dentro do repositório (ele é público).
- Se qualquer passo devolver erro que você não entende, não tente "consertar" expondo o gateway à rede; volte ao modo local e refaça.
- Nunca use papel `admin` num token que um fluxo automatizado vai usar; use `service_account`.

**Glossário:**
- **JWT:** o "crachá" que o gateway emite e confere em cada pedido.
- **Bootstrap:** credencial de uma vez que autoriza o primeiro login; não é usada nas rotas normais.
- **jti:** o número de identificação do token; revogar = colocar esse número na lista negra (`ZYLOS_REVOKED_DB`).
- **Refresh:** token de troca que dá um novo par; apresentar um já usado revoga a família inteira (detecção de roubo).

## 5. Referências Cruzadas

- **Runbook:** [runbooks/rb-zylos-auth.md](../runbooks/rb-zylos-auth.md) é o runbook de execução do auth; a revogação passo a passo está em [runbooks/pop-token-revoke.md](../runbooks/pop-token-revoke.md). Não existe ainda um `.runbook.yaml` específico deste playbook; quando for criado (formato de `crates/zylos-documentos/src/runbook.rs`), os passos da seção 4 devem migrar para lá.
- **SOAR:** [docs/soar/soar-auth-breach.md](../docs/soar/soar-auth-breach.md) cobre a resposta a vazamento de credencial. Não existe ainda um workflow SOAR de setup de auth.
- **SOP/POP:** não existe ainda um documento de gestão de usuários; a revogação pelo `jti` está no código (`zylos-auth/src/tokens.rs`, `revoke_jti`/`revoke_token`) e o store persistente em `crates/zylos-auth/src/revocation_store.rs`.
- **Código:** `crates/zylos-auth/` (em especial `src/tokens.rs`, `src/claims.rs`, `src/roles.rs`, `src/revocation_store.rs`), `apps/zylos-gateway/src/auth_api.rs` e `apps/zylos-gateway/src/api_auth.rs` (política das rotas `/api/v1`, rotas públicas e modo local).
- **Variáveis envolvidas:** `ZYLOS_AUTH_SECRET`, `ZYLOS_AUTH_BOOTSTRAP_TOKEN`, `ZYLOS_REVOKED_DB`, `ZYLOS_AUDITORIA_DB`, `ZYLOS_APROVACAO_LOCAL`, `ZYLOS_SEM_LOGIN_NA_REDE`.
- **Monitoramento:** não há dashboards externos (Grafana etc. não existem aqui); o que existe é `GET /api/v1/auditoria` e o log do gateway. Rotas antigas (`/approvals`, `/auth/refresh`, `/auth/logout`) continuam por compatibilidade, mas prefira as canônicas.

**Última revisão:** 2026-12-15 · **Próxima revisão obrigatória:** 2027-03-15, ou imediatamente após qualquer incidente SEV-1/SEV-2.

## Ver também


