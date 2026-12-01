# Segurança Camada Zero — Zylos-Next

Atualizado em 2026-12-01 · base master 69c6add

## Princípio Fundamental
Segurança é definida **antes** do código (Conceito #12) e a autorização é verificada **no
servidor** (Conceito #13). Este arquivo separa três coisas que a versão de 2026-11-05 misturava:
o que **está no código** do `master` 69c6add (conferido lendo o código), o que está **entregue
mas não mergeado**, e o que é **plano**. Status vem do [TRACKRECORD](docs/TRACKRECORD.md).
Ver também [ARCHITECTURE.md](./ARCHITECTURE.md), [AGENTS.md](./AGENTS.md), [PRD.md](./PRD.md) e
[specs/SECURITY-MODEL.md](specs/SECURITY-MODEL.md).

## 1. Modos de operação

| Modo | Como liga | O que vale |
|---|---|---|
| Local sem login (padrão) | sem `ZYLOS_AUTH_SECRET` | Gateway em `127.0.0.1`; `local_guard` recusa `Origin` de outro site e `Host` que não seja desta máquina (anti DNS rebinding); rotas comuns abertas; rotas de decisão só pelo loopback, com autoria `local:<nome>`. `ZYLOS_APROVACAO_LOCAL=0` fecha as decisões. Conexão de fora numa rota de decisão recebe 503 |
| Local/servidor com login | `ZYLOS_AUTH_SECRET` ≥ 32 bytes | Toda rota `/api/v1` exige JWT, menos health e `/auth/login`/`/auth/refresh` |
| Desktop (gateway embutido) | `ZYLOS_TOKEN_PROCESSO` gerado a cada partida | Além do acima, todo pedido (menos a saúde) precisa do token do processo, que só o app e o cockpit dele conhecem |
| Servidor com vários tenants | F16 | **Entregue no PR #80, aguardando CI e merge.** Não existe no `master` 69c6add |

## 2. Threat Model

### Assets críticos
| Asset | Sensibilidade | Proteção no código hoje |
|---|---|---|
| Chaves de provedor e segredos do operador | Crítica | Desktop: cofre do sistema (Credential Manager / Keychain / Secret Service, crate `keyring`), só nomes em `desktop.json`; gateway: `.env`/ambiente; egress varre argumentos atrás delas |
| Chave de assinatura do livro | Crítica | `zylos-vault` (AES-256-GCM, Argon2id), item `livro.chave_assinatura`; senha em `ZYLOS_COFRE_SENHA` ou gerada em `~/.zylos/cofre.senha` (0600 no Unix) |
| Livro de evidências | Alta | Entradas Ed25519 encadeadas por hash, raiz Merkle, SQLite persistente; verificação por terceiro com `zylos-verificar` |
| Decisões de aprovação | Alta | Só `admin` (com segredo) ou loopback (sem segredo); autoria sobrescrita pelo `sub` do token |
| Tela, mouse e teclado do usuário | Crítica | Controle do computador desligado de fábrica, aprovação por padrão, regras por bot, `Esc` global (§5) |
| Execuções e memória dos bots | Alta | Arquivos SQLite locais; **sem isolamento por tenant no `master`** (F16, PR #80) |

### Vetores de ataque e mitigação atual
1. **Injeção de instruções em resultado de ferramenta** — `zylos-egress::injecao` pontua sinais
   (ignorar instruções, papel embutido, pedido de segredo, URL de exfiltração); acima do limiar o
   laço entrega o texto dentro de `<dados_nao_confiaveis>`. Não bloqueia (F14.7 ✅).
2. **Exfiltração de segredo pelo agente** — `GovernancaEgress` varre os argumentos das
   ferramentas que enviam dados para fora atrás de segredos do operador, chaves de API e dados
   pessoais, conforme o `[egress]` do bot; resultado é liberar, exigir aprovação ou bloquear
   (bloqueio não tem aprovação). Argumentos bloqueados vão redigidos para o rastro (F14.3 ✅).
3. **Página web atacando o gateway local** — `local_guard` (Origin/Host) + CORS só para origens
   locais (ou `ZYLOS_CORS_ORIGINS`) + token do processo no desktop.
4. **Fuga do sandbox de código** — escada `docker → podman → wasm`; contêiner sem rede, só
   leitura, sem capacidades, limites de memória/CPU/processos; WASM sem sockets, só `/work`,
   memória e tempo cortados. WSL tem isolamento fraco e fica fora da escada padrão, com aprovação
   a cada execução (`codigo.executar_wsl`) — ver [docs/execucao-codigo.md](docs/execucao-codigo.md).
5. **SSRF pelas ferramentas web/navegador** — tratado em `zylos-ferramentas` (`web.rs`,
   `navegador.rs`). [VERIFICAR] a lista exata de destinos bloqueados.
6. **Cadeia de suprimentos** — `cargo deny` bloqueante no CI (13.9 ✅). Exceções em `deny.toml`
   com motivo: RUSTSEC-2026-0459 (pendente 13.11, migrar `sqlx` 0.9 / `rusqlite` 0.41),
   RUSTSEC-2026-0543 (rever no F24), RUSTSEC-2026-0620 (não se aplica em stable).
7. **Token vazando em log** — a camada de log não grava a query string (onde vai o
   `?access_token=`); há teste para isso em `apps/zylos-gateway/src/lib.rs`.
8. **Execução de comandos no desktop pelo webview** — CSP real (`tauri.conf.json`:
   `default-src 'self'`, `frame-src 'none'`, `object-src 'none'`, `form-action 'none'`) e
   capabilities mínimas (19.D1, 19.D2 ✅).

## 3. Regras de Acesso (RBAC)

### 3.1 Papéis definidos

Papéis aceitos num token (`zylos-auth::Role` e `KNOWN_ROLES` em `auth_api.rs`); papel
desconhecido no login dá 400.

| Papel | Descrição | Escopo no `master` hoje |
|---|---|---|
| `admin` | Decide pedidos humanos | Todas as rotas; únicas que exigem papel são as de decisão (§3.2) |
| `editor` | Previsto para criar/editar recursos | Igual a qualquer token válido: **nenhuma rota distingue `editor`** ainda |
| `viewer` | Previsto para leitura | Igual a qualquer token válido: **nenhuma rota restringe `viewer` a leitura** ainda |
| `service_account` | Conta de serviço | Igual a qualquer token válido |
| `local:<nome>` (sem token) | Pessoa nesta máquina, modo local | Rotas comuns + decisões pelo loopback |

### 3.2 Matriz de permissões (estado do código em 69c6add)

| Operação | admin | editor / viewer / service_account | local (loopback, sem segredo) | conexão externa sem segredo |
|---|---|---|---|---|
| Ler e criar recursos comuns (`/bots`, `/execucoes`, `/documentos`...) | ✅ | ✅ | ✅ | ✅ [^1] |
| Decidir aprovação (`POST /aprovacoes/:id/decidir`, `/aprovacoes/grupos/:hash/decidir`, `/approvals/resolve`, `/approval/resolve`) | ✅ | ❌ 403 | ✅ | ❌ 503 |
| Revogar regra lembrada (`/aprovacoes/regras/:id/revogar`, `/approvals/rules/revoke`) | ✅ | ❌ 403 | ✅ | ❌ 503 |
| Aprovar/recusar/responder pela execução (`/execucoes/:id/decidir`, `/responder`) | ✅ | ❌ 403 | ✅ | ❌ 503 |
| Aprovar/rejeitar remediação do Sentinela | ✅ | ❌ 403 | ✅ | ❌ 503 |
| Assumir/liberar controle de computador remoto (`/computer-view/sessions/:id/control`) | ✅ | ❌ 403 | ✅ | ❌ 503 |
| Emitir token (`/auth/login`) | só com `ZYLOS_AUTH_BOOTSTRAP_TOKEN` (≥ 32 bytes) | idem | idem | idem |
| Registrar usuário (`/auth/register`) | 501 (sem user store) | 501 | 501 | 501 |

[^1]: O gateway escuta em `127.0.0.1` por padrão; "conexão externa sem segredo" só acontece se
alguém expuser o gateway com `ZYLOS_LISTEN` sem configurar `ZYLOS_AUTH_SECRET`. Mesmo assim, em
69c6add o `local_guard` (camada mais externa, sem variável para desligar) responde 403 a todo
pedido cujo `Host` não seja `localhost`/`127.0.0.1`/`[::1]`; um cliente que não é navegador pode
mandar `Host: localhost` e passar, por isso a autenticação não deve depender dessa trava. A
decisão (§3.2) é conferida no endereço do socket, não em cabeçalho. Como o modo servidor convive
com essa trava: [VERIFICAR].

### 3.3 Boundaries negativos (o que ninguém pode)
- Ninguém registra decisão em nome de outra pessoa: o campo de autoria do corpo (`resolved_by`,
  `decidido_por`, `revogada_por`, `revoked_by`, `quem`, `approver`, `user_id`) é sobrescrito com
  o `sub` do token, ou com `local:<nome>` no modo local.
- Veredito `Bloquear` da governança não pode ser aprovado por ninguém, nem `admin`.
- O agente não age nas janelas do próprio Zylos (não aprova o próprio pedido) nem digita em campo
  de senha ou janela com cara de login (19.G3).
- Sem `ZYLOS_AUTH_SECRET` válido, `/auth/login` responde 503 (sem segredo de reserva).
- Bot sem lista de aplicativos liberados não usa o computador.

### 3.4 Enforcement server-side
- Middleware `api_auth::exigir_auth` (Axum) sobre todo `/api/v1`, depois de `local_guard`, CORS,
  limite de taxa e `token_processo`. Ordem das camadas em `apps/zylos-gateway/src/lib.rs`.
- JWT HS256 (`jsonwebtoken`), TTL de acesso padrão de 15 min (máximo 24 h), refresh opaco com
  rotação e detecção de reuso, revogação persistente em SQLite (`revocation_store.rs`).
- Limite de taxa por IP (`ZYLOS_RATE_LIMIT_RPS`, padrão 100), igual para todos os papéis.
- Logs: JWT recusado gera `warn` ("JWT recusado"). [VERIFICAR] se as recusas 403 (não-admin) e
  503 (decisão sem loopback) também são registradas.

### 3.5 O que muda com a F16 (PR #80, aguardando CI e merge)
Tarefas 16.1 a 16.9: migração do banco de execuções, extrator único de identidade, filtro por
tenant em todas as stores, arquivos e cofre por tenant, tokens pessoais, cotas, auditoria de
acesso e eventos SSE filtrados. Quando o PR #80 entrar no `master`, esta seção e a matriz 3.2
precisam ser refeitas a partir do código mergeado (Conceito #17). Nada disso vale no 69c6add.

## 4. Secrets Policy (o que o código faz)
1. Nenhum segredo no repositório; `.env.example` só com nomes.
2. Fichas de provedor guardam só o **nome** da variável (`nome_chave`), nunca o valor
   ([docs/provedores-locais.md](docs/provedores-locais.md)); sem `nome_chave` o pedido vai sem
   `Authorization`.
3. Desktop: chaves digitadas vão para o cofre do sistema; a importação do `.env` do Hermes
   confere cada chave lendo de volta antes de apagar o arquivo (19.B9).
4. Valores guardados no cofre entram na varredura do egress e nunca saem numa chamada.
5. Mascaramento de senhas em JSON (`password_masking.rs`) e de chaves no texto (chaves curtas
   demais não são trocadas, para não estragar palavras comuns — `zylos-pensar`).
6. Rotação da chave do livro: entrada `rotacao_chave` com a chave anterior assinando a nova; a
   verificação aceita as duas.

**Não implementado** (estava na versão anterior como regra, mas não existe no código nem no CI):
vault externo (HashiCorp/AWS) e KMS, rotação automática de 90 dias, `gitleaks` e `trivy` no CI
ou em pre-commit, criptografia SQLite com SEE, endpoint `/api/v1/gdpr/delete-user`, rate limit por
papel, lockout após falhas de login, relatórios SOC2/ISO27001. Se algum voltar a ser requisito,
entra como tarefa no plano, não como regra deste arquivo.

## 5. Controle do computador e entrada remota

- **Controle pelo agente (F19.G ✅, #75):** desligado de fábrica nas Preferências; ligado, o
  desktop abre um servidor só em `127.0.0.1` com token novo a cada partida e passa
  `ZYLOS_COMPUTADOR_URL`/`ZYLOS_COMPUTADOR_TOKEN` ao gateway embutido. As ferramentas
  `computador.*` pedem aprovação por padrão. Barra "o agente está controlando o computador",
  `Esc` global para tudo e cancela a execução; um print por ação vai para
  `<dados>/computador/<execução>/` e o caminho para o rastro. Regras: aplicativos por bot,
  títulos bloqueados (senha, banco), nada de texto em campo de senha.
- **Entrada remota pelo cockpit (`webrtc_relay`/`remote_input`):** só com o gateway compilado com
  `--features input-injection`, a variável de entrada ligada **e** a captura local ligada; fora
  disso continua desligada e o log diz por quê. Logout ou token vencido derruba a entrada de uma
  conexão aberta. Servidores VNC só os de `ZYLOS_VNC_ALLOW_HOSTS` (vazia = nenhum).

## 6. Pipeline de entrega
- CI: `fmt`, `clippy -D warnings`, testes Linux e Windows, Docker real, caos com `kill -9`,
  `cargo deny`, E2E do desktop instalado, detector de simulação (`examples/tests/regras.rs`).
- Release por tag com `SHA256SUMS.txt`; atualizador do desktop assinado (chave pública em
  `tauri.conf.json`; a chave privada ainda precisa virar segredo do repositório).
- Instalador Windows sem assinatura de código (19.D4 ➖, decisão do Victor): o SmartScreen avisa.
- macOS sem assinatura/notarização (falta conta Apple Developer, 19.D5 🟡).
- Ambientes `preview`/`prod`: existem `deploy-preview.yml` e `deploy-prod.yml`; [VERIFICAR] o que
  publicam. A versão anterior descrevia LOCAL → PREVIEW → QA → PROD com k6, OWASP ZAP e
  blue-green; nada disso foi encontrado nos workflows.

## 7. Incident Response
1. **Detecção:** Sentinela (`/sentinel/*`), notificações do desktop, CLI `zylos-cli doutor` e `logs`.
2. **Contenção:** `Esc` global para o controle do computador; cancelar execução
   (`POST /execucoes/:id/cancelar`); revogar regra lembrada; logout revoga o token.
3. **Erradicação e recuperação:** desktop guarda cópia dos bancos antes de trocar a versão do
   gateway (`backup_gateway.rs`, 19.E2). Backup/restauração geral é F18.4 ⬜.
4. **Evidência:** exportar e verificar o livro (`/evidence/exportar`, `/evidence/verificar`,
   `zylos-cli evidencias`, `zylos-verificar`).
5. **Lições:** registradas em `DECISIONS.md` e no log do TRACKRECORD.

## 8. Planejado (não pronto)
- F16 tenants e RBAC por rota — PR #80, aguardando CI e merge.
- 15.8 aprovação fora do cockpit; 14.8 conferência visual do painel do livro.
- F18.6 cabeçalhos de segurança para o cockpit servido pelo gateway.
- F21.5 chave de auditoria do SOAR no cofre (hoje `ZYLOS_SOAR_AUDIT_KEY` no ambiente).
- F26.1 modelo de ameaças atualizado, F26.2 fuzzing, F26.4 revisão de segurança dirigida,
  F26.6 SBOM e proveniência.
- F27.6 identidade no MCP; F27.22 permissões ACP = aprovação do F15.

## Referências
- [Manifesto, Conceitos #12 e #13](docs/CONCEITOS-DESENVOLVIMENTO-IA.md) · [AGENTS.md](./AGENTS.md) · [ARCHITECTURE.md](./ARCHITECTURE.md)
- [docs/seguranca.md](docs/seguranca.md) · [docs/ADR-014-aprovacao-canonica.md](docs/ADR-014-aprovacao-canonica.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md)
