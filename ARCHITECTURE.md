# Architecture — Zylos-Next

Atualizado em 2026-12-01 · base master 82a7f56 (com o #80, F16)

> Descreve o código do `master` em 82a7f56 (69c6add + PR #80, identidade e isolamento por
> tenant). Status de cada peça vem do
> [TRACKRECORD](docs/TRACKRECORD.md). A versão de 2026-11-05 descrevia "6 sistemas core
> soberanos" (BOT_SYSTEM, MEMORY_SYSTEM...) ligados a um gateway por um event bus; o código não é
> organizado assim: `zylos-bot-system` e `zylos-core`, por exemplo, nunca foram usados por nenhum
> app e foram arquivados na F24 (ver §2.3). O centro real do sistema é o **laço do agente** (`zylos-agente`) dentro do gateway.
> Ver também: [PRD.md](./PRD.md) · [SECURITY.md](./SECURITY.md) · [PROJECT_STRUCTURE.md](./PROJECT_STRUCTURE.md) · [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) · [DECISIONS.md](./DECISIONS.md)

## 1. Diagrama do sistema atual

```mermaid
flowchart LR
  subgraph Desktop["App desktop (Tauri v2) — apps/zylos-desktop/src-tauri"]
    WV["WebView com o cockpit Leptos (apps/zylos-cockpit/dist)"]
    SUP["Supervisor do gateway (gateway.rs): porta livre em 127.0.0.1, health, reinício, Job Object / PDEATHSIG"]
    NAT["Nativo: bandeja, notificações com ação, deep link zylos://, atalhos, autostart, atualizador assinado, cofre do sistema (keyring)"]
    COMP["Controle do computador (computador/): servidor 127.0.0.1 + token por partida, regras, barra assistida, Esc global; enigo + xcap"]
  end
  CLI["zylos-cli"]
  NAV["Cockpit no navegador (Trunk / estático)"]
  EXT["Clientes MCP por HTTP"]
  subgraph GW["zylos-gateway (Axum) — 127.0.0.1:3000 por padrão"]
    MW["Camadas: local_guard → CORS → rate limit → log → security_headers → sentinel → token_processo → api_auth (põe a Identidade: tenant, dono, papéis) → auditoria"]
    TEN["Por tenant (F16): identidade.rs, tokens_pessoais.rs, cofre_tenant.rs, cotas.rs, auditoria.rs"]
    API["/api/v1/*: bots, execucoes, aprovacoes, evidence, documentos, fluxos, empresas, provedores, mcp, eventos/painel, sistema/executores ..."]
    LACO["Laço do agente (zylos-agente)"]
    GOV["Governança: GovernancaEgress (zylos-egress) + livro (livro.rs → zylos-evidence-ledger)"]
    APR["Caixa única de aprovação (caixa_aprovacoes.rs → zylos-approval)"]
    FER["Ferramentas (zylos-ferramentas): arquivos, web, navegador, codigo.*, memória, documentos, MCP, mobile, computador.*"]
  end
  subgraph Dados["SQLite (rusqlite / sqlx)"]
    EXE[("execuções (checkpoint)")]
    EVI[("evidencias.db (Ed25519, encadeado)")]
    APDB[("aprovações e regras")]
    RAG[("índice RAG: BM25 + sqlite-vec")]
    COF[("cofre.db do livro + cofres/<tenant>.db (AES-256-GCM)")]
    TOK[("tokens.db (SHA-256 do segredo) e auditoria.db")]
  end
  SBX["Executores de código (zylos-sandbox): docker → podman → wasm (wasmtime) ; wsl com aprovação"]
  PROV["Provedores de IA (zylos-pensar): fichas openai_chat / anthropic_messages, locais e remotos"]
  ONNX["Embeddings locais ONNX (zylos-rag, tract): e5 + reordenador"]

  WV -- "HTTP/SSE + ZYLOS_TOKEN_PROCESSO" --> MW
  SUP -- "sobe/encerra" --> GW
  NAT -- "SSE /eventos/painel" --> MW
  CLI --> MW
  NAV --> MW
  EXT --> MW
  MW --> API --> LACO
  MW --> TEN
  API --> TEN
  TEN --> TOK
  TEN --> COF
  LACO --> GOV
  LACO --> APR
  LACO --> FER
  LACO --> PROV
  LACO --> EXE
  GOV --> EVI
  GOV --> COF
  APR --> APDB
  FER --> SBX
  FER --> RAG
  RAG --> ONNX
  FER -- "computador.* via ZYLOS_COMPUTADOR_URL/TOKEN" --> COMP
```

Notas do diagrama, conferidas no código:
- O gateway escuta em `127.0.0.1:3000` por padrão (`config.rs`); `ZYLOS_LISTEN` muda.
- Hoje quem entrega o cockpit ao usuário é o desktop (`frontendDist` em `tauri.conf.json`) ou um
  servidor estático; o gateway **não** serve o cockpit (F18.5 ⬜). A CSP do gateway
  (`security_headers.rs`) é a de API pura.
- `apps/zylos-daemon` existe mas não supervisiona nada (F20 ⬜); no desktop quem supervisiona o
  gateway é o próprio app.

## 2. Componentes

### 2.1 Apps (binários)

| App | Pacote | Papel hoje |
|---|---|---|
| `apps/zylos-gateway` | `zylos-gateway` | Servidor Axum com todas as rotas `/api/v1`, o laço do agente, governança, aprovação e ferramentas. Feature `input-injection` (enigo), ligada, para a tela do PC no celular e a entrada remota |
| `apps/zylos-cockpit` | `zylos-cockpit` | Frontend Leptos 0.7 em WASM (`csr`), construído com Trunk |
| `apps/zylos-desktop/src-tauri` | `zylos-desktop-app` (binário `zylos-desktop`) | App Tauri v2, identificador `dev.zylos.desktop`, gateway embutido como sidecar |
| `apps/zylos-cli` | `zylos-cli` | CLI por HTTP: `status`, `bot`, `provedores`, `eval`, `crawl`, `mobile`, `custo`, `evidencias`, `rastros`, `modelos`, `doutor`, `sandbox`, `logs`, entre outros |
| `apps/zylos-daemon` | `zylos-daemon` | Casca: o doc do módulo promete supervisor/health/logs, a F20 ainda não implementou |
| `crates/zylos-independent-verifier` | binário `zylos-verificar` | Verificador independente do livro (F14.10): recebe só saídas, não o histórico |

### 2.2 Crates usados pelos apps

Dependências normais (sem `dev-dependencies`) alcançáveis a partir dos cinco apps, conferidas com
`cargo metadata` em 82a7f56 (34 crates, mais o `zylos-mcp-servidor` da F27.1): `zylos-adapters`, `zylos-agent-shield`, `zylos-agente`,
`zylos-analytics`, `zylos-approval`, `zylos-audit-log` (desde o #80), `zylos-auth`, `zylos-browser`, `zylos-browser-takeover`,
`zylos-channels`, `zylos-computer-view`, `zylos-egress`, `zylos-empresa`,
`zylos-evidence-ledger`, `zylos-ferramentas`, `zylos-fluxos`, `zylos-goals`,
`zylos-integrations`, `zylos-live-comm`, `zylos-mcp-servidor` (F27.1), `zylos-memory-sync`, `zylos-memory-system`,
`zylos-pensar`, `zylos-personalities`, `zylos-rag`, `zylos-rastreador`, `zylos-sandbox`,
`zylos-search-mcp`, `zylos-sentinel`, `zylos-skills`, `zylos-soar`, `zylos-swarm-orchestrator`,
`zylos-vault`, `zylos-verification`, `zylos-vlm-ocr`.

As peças centrais:

| Crate | Responsabilidade |
|---|---|
| `zylos-agente` | Laço pensar → ferramenta → observar; limites de passos, tempo ativo e custo; pausa em `AguardandoAprovacao` e `retomar`; `duravel` (checkpoint), `rastro`, `agui`, `subagentes`, `avaliacao`, `governanca` (trait `Governanca`, `GovernancaEgress`, `SemGovernanca` só para testes) |
| `zylos-pensar` | Conversa, bots (`[aprovacao]`, `[egress]`), fichas de provedores, línguas `openai_chat`/`anthropic_messages`, descoberta de provedores locais |
| `zylos-ferramentas` | Registro de ferramentas com `Perfil` (efeito, se envia dados para fora); `codigo.*`, `computador.*`, web, navegador, memória, documentos, MCP |
| `zylos-egress` | Varredura de segredos/chaves/dados pessoais nos argumentos; detector de injeção no resultado (`injecao.rs`, limiar de pontos) |
| `zylos-ponte` | Pontes para programas sem API (F73): autorização, mapa com provas, contrato, consulta e gravação só pelo caminho observado; lê os bancos por `zylos-bancos-locais` |
| `zylos-evidence-ledger` | Livro append-only, entradas Ed25519 encadeadas por hash, raiz Merkle, persistência SQLite |
| `zylos-approval` | Tipo canônico de aprovação (ADR-014): store SQLite, `politica` (hash de equivalência, níveis, tri-estado), `regras` |
| `zylos-sandbox` | Trait `Executor`; `executor_conteiner` (Docker/Podman), `executor_wasm` (wasmtime 36, Python 3.12 WASI e QuickJS), `executor_wsl` |
| `zylos-rag` | Embeddings (`Hash`, `Remoto`, ONNX local), fatiamento, índice híbrido BM25 + cosseno com `sqlite-vec`, leitura de MD/HTML/DOCX/PDF |
| `zylos-vault` | Cofre AES-256-GCM com derivação Argon2id |
| `zylos-auth` | JWT HS256 com TTL curto, refresh com rotação, revogação persistente; o login aceita os papéis `admin`/`editor`/`viewer`/`service_account` |
| `zylos-audit-log` | `acesso.rs` (F16.8): `AcessoStore` com tenant, ator, ação, alvo, status e sucesso; nunca corpo nem segredo |

### 2.3 Crates sem dono (F24, #86)

A F24 conferiu com `cargo metadata` no `6acc349` e decidiu cada um (destino e onde a função vive
hoje em [arquivo/README.md](arquivo/README.md)):

- **Arquivados** em `arquivo/crates/`, fora do workspace (17): `zylos-a2m`, `zylos-ag-ui`,
  `zylos-bot-system`, `zylos-brief`, `zylos-cerebelo`, `zylos-core`,
  `zylos-docker`, `zylos-learn`, `zylos-model-config`, `zylos-proof`, `zylos-resolver`,
  `zylos-router`, `zylos-soar`, `zylos-spaces`, `zylos-task-durability`, `zylos-templates`,
  `zylos-triage`. Também 7 módulos
  simulados sem uso de `zylos-browser` e `zylos-sandbox` (em `arquivo/modulos/`).
- **Reservados**, ainda no workspace e sem dono, com tarefa que vai ligá-lo (1): `zylos-mobile`
  (25.3 e F29).
- **Apagado** na F27.7: `zylos-hermes-adapter` (o perfil Hermes vive no servidor MCP do gateway,
  sobre o `zylos-mcp-servidor`).
- `zylos-independent-verifier` tem dono: é o binário `zylos-verificar` (14.10).

O teste `examples/tests/arquitetura.rs` falha se aparecer crate sem dono fora da lista de reservados.

### 2.4 Identidade e tenant no gateway (F16, no master desde o #80)

| Módulo | O que faz |
|---|---|
| `identidade.rs` | `Identidade { tenant, dono, papeis }`, extrator `FromRequestParts` (sem ela, 401) e `IdentidadeAdmin` para rotas da instalação; papéis `dono_tenant`, `admin`, `operador`, `aprovador`, `leitor`; regra única: ler = mesmo tenant, alterar = mesmo tenant e (papel amplo ou o próprio dono), aplicada handler a handler (nos que a aplicam, outro tenant recebe 404); `colunas_de_tenant` migra tabelas SQLite antigas para o tenant `local` |
| `tokens_pessoais.rs` | `/api/v1/tokens`: tokens `zyl_pat_<id>_<segredo>` com escopos `ler`/`escrever`, validade de 1 a 365 dias (padrão 90), no máximo os papéis de quem criou |
| `cofre_tenant.rs` | `/api/v1/cofre`: um cofre `zylos-vault` por tenant, senha derivada por HMAC-SHA256 da senha da instalação |
| `cotas.rs` | `/api/v1/cotas`: execuções simultâneas e custo diário por tenant (429 ao passar) |
| `auditoria.rs` | Middleware `auditar` (por dentro do `exigir_auth`) e `GET /api/v1/auditoria` |

Execuções (`zylos-agente::duravel`, `user_version = 2`) ganharam as colunas `tenant` e `dono`;
os espaços de trabalho de tenants que não são o `local` ficam em `<espacos>/.tenants/<tenant>/`.
O teste `apps/zylos-gateway/tests/rotas_com_identidade.rs` falha se aparecer handler sem
`Identidade` fora da lista `tests/rotas_sem_identidade.txt` (hoje 6 exceções: login, refresh,
registro, logout, esquemas e validação de fluxo). Ele só lê `apps/zylos-gateway/src`: rotas
montadas a partir de crates (como `/events` e `/ws` do `zylos-live-comm`) ficam fora, e ele
confere que o handler pede a identidade, não que a usa.

**O isolamento por tenant é feito handler a handler; NÃO está garantido até a
`evals/audits/f16-audit.md` e a `-v2` saírem APPROVED.** Exceções conhecidas em 82a7f56
(detalhe em [SECURITY.md](./SECURITY.md) §3.0):
- computer-view inteiro, REST (`computer_view_api.rs`) e WS (`webrtc_relay.rs`): a entrada remota e
  a captura agem na máquina da instalação; basta `admin` de qualquer tenant para a entrada e
  qualquer identidade para a tela;
- `/api/v1/events` (SSE) e `/api/v1/ws`, do crate `zylos-live-comm`: barramento global sem tenant,
  com aprovações, estados de bot e alertas do Sentinela;
- relay do computer-view: aceita `session_id` inventado e esgota o teto de 64 canais.

## 3. Fluxo do laço do agente com governança

```mermaid
sequenceDiagram
  autonumber
  participant U as Pessoa (cockpit/desktop/CLI)
  participant G as Gateway /api/v1
  participant A as zylos-agente (laço)
  participant M as Provedor (zylos-pensar)
  participant Gv as GovernancaEgress
  participant Cx as Caixa de aprovação (zylos-approval)
  participant F as Ferramenta
  participant L as Livro (evidencias.db)

  U->>G: POST /bots/:nome/executar
  G->>A: executar (checkpoint em SQLite a cada passo)
  loop até responder sem ferramenta ou bater limite
    A->>M: conversa + ferramentas
    M-->>A: chamada de ferramenta
    A->>A: valida esquema
    A->>Gv: antes(chamada, perfil)
    alt Bloquear
      Gv-->>A: bloqueia (sem aprovação possível); argumentos redigidos no rastro
    else ExigirAprovacao ou ferramenta com [aprovacao]
      A-->>G: estado AguardandoAprovacao
      G->>Cx: Ponte cria pedido (ou regra "sempre permitir" aprova)
      Cx-->>U: cockpit, notificação do desktop (SSE /eventos/painel)
      U->>G: POST /aprovacoes/:id/decidir (admin ou loopback)
      G->>A: retomar com a decisão
    end
    A->>F: executa (codigo.* → executor da escada; computador.* → desktop)
    F-->>A: resultado
    A->>A: detector de injeção: suspeito → embrulha em <dados_nao_confiaveis>
    A->>Gv: depois(...)
    Gv->>L: entrada Ed25519 encadeada (uma por chamada)
  end
  A-->>G: resultado, rastro (spans GenAI), custo
  G-->>U: SSE (AG-UI) / resposta
```

Ordem conferida no doc de `crates/zylos-agente/src/governanca.rs`: "esquema → governança →
aprovação humana → ferramenta". O egress só varre ferramentas cujo `Perfil` envia dados para
fora; `computador.*` é marcado com `com_envio_para_fora(false)` (os argumentos só vão ao desktop
local). A chave de assinatura do livro fica no cofre (`livro.chave_assinatura`), e os valores do
cofre também entram na varredura do egress (`apps/zylos-gateway/src/livro.rs`).

## 4. Tech Stack

| Camada | Tecnologia (versão no `Cargo.toml`) | Uso |
|---|---|---|
| Linguagem | Rust, toolchain `stable` (`rust-toolchain.toml`), `rust-version = "1.82"` | tudo ("tudo em Rust") |
| Async | Tokio 1.40, `tokio-util` (`CancellationToken`) | gateway, laço, desktop |
| HTTP | Axum 0.7, tower 0.5, tower-http 0.6 | gateway, servidor local do controle do computador |
| Frontend | Leptos 0.7 (`csr`), Trunk | cockpit |
| Desktop | Tauri 2 + plugins single-instance, window-state, opener, notification, deep-link, global-shortcut, autostart, dialog, updater; `xcap` 0.9, `enigo` 0.3, `keyring` | app desktop |
| Banco | SQLite: `rusqlite` 0.32 (bundled) e `sqlx` 0.8; `sqlite-vec` 0.1.9 | todos os stores |
| WASM | `wasmtime`/`wasmtime-wasi` 36 | executor de código |
| ML local | `tract-onnx` 0.23 + `tokenizers` (feature `local` do `zylos-rag`, padrão) | embeddings e reordenador |
| Cripto | `ed25519-dalek` (livro), `aes-gcm` + `argon2` (cofre), `jsonwebtoken` HS256 (auth), `sha2` | governança e auth |
| Esquema | `serde`, `jsonschema` 0.18 | ferramentas e skills |
| CRDT | `yrs` 0.28 | `/crdt/*` |
| Observabilidade | `tracing`, `sentry`, rastro com spans GenAI exportável em OTLP (`/execucoes/:id/rastro/otlp`), `/sentinel/metrics` | gateway |

Endpoint Prometheus nativo: não encontrado no gateway em 82a7f56 (a versão anterior deste
documento afirmava que existia). [VERIFICAR] se algum crate expõe formato Prometheus.

## 5. Padrões de API

- **Prefixo e versão:** tudo sob `/api/v1`; fora dele só as sondas `GET /gateway/health`, `GET /gateway/ready` e `GET /gateway/live` (`apps/zylos-gateway/src/lib.rs`).
- **Autenticação** (`api_auth.rs`): com `ZYLOS_AUTH_SECRET` (≥ 32 bytes) toda rota exige
  `Authorization: Bearer <jwt>` ou um token pessoal `zyl_pat_...` (F16.6), exceto
  `/api/v1/health`, `/api/v1/cockpit/health`, `/auth/login` e `/auth/refresh`; em
  WebSocket/EventSource o token vale em `?access_token=`. Sem segredo (modo local) todo pedido
  recebe a identidade do dono do tenant `local` e as rotas de decisão só aceitam loopback.
  Os handlers recebem `Identidade` e cada um decide se filtra por tenant. **O isolamento por
  tenant é feito handler a handler; NÃO está garantido até a `f16-audit.md` e a `-v2` APPROVED.**
  Exceções conhecidas: computer-view inteiro, REST e WS (entrada remota e captura na máquina da
  instalação; `admin` de qualquer tenant assume a entrada, qualquer identidade vê a tela);
  `/api/v1/events` e `/api/v1/ws` do `zylos-live-comm`, barramento global sem tenant; relay do
  computer-view esgotável com `session_id` inventado (teto 64). Detalhes e papéis:
  [SECURITY.md](./SECURITY.md) §3.0 e §3.2.
- **Desktop:** com `ZYLOS_TOKEN_PROCESSO` (gateway embutido) todo pedido precisa do token do processo.
- **Streaming:** SSE (`/execucoes/:id/eventos`, `/eventos/painel`, AG-UI em `/agui/run` e
  `/agui/:bot/run`) e WebSocket (`/ws`, `/ws/computer-view/:session_id`).
- **Rotas antigas de aprovação** (`/approvals*`, `/approval/resolve`) continuam por uma versão e
  respondem com cabeçalho `Deprecation`; a rota canônica é `/aprovacoes`.
- **Limite de taxa:** balde por IP, `ZYLOS_RATE_LIMIT_RPS` (padrão 100).
- **Paginação/cache:** não há padrão único documentado entre as rotas. [VERIFICAR] por rota.
- **Feature flags:** `input-injection` (gateway, ligada por padrão; quem libera o uso é a permissão do celular ou a variável), `local` (`zylos-rag`,
  ligada por padrão), interruptores por ambiente como `ZYLOS_APROVACAO_LOCAL=0`,
  `ZYLOS_CODIGO_EXECUTORES`, `ZYLOS_EMBEDDINGS`, `ZYLOS_MODELO_EMBEDDINGS`; o controle do
  computador é ligado nas Preferências do desktop (`desktop.json`, desligado de fábrica).

## 6. Armazenamento

SQLite em arquivos separados por store, com caminho por variável: `ZYLOS_EXECUCOES_DB`,
`ZYLOS_APPROVALS_DB`, `ZYLOS_EVIDENCIAS_DB` (padrão `~/.zylos/evidencias.db`), `ZYLOS_COFRE_DB`,
`ZYLOS_MEMORY_DB`, `ZYLOS_CHANNELS_DB` (padrão `sqlite://data/channels.db`), `ZYLOS_CRDT_DB`
(padrão `data/crdt.db`), entre outros. Desde o #80 (F16): `ZYLOS_TOKENS_DB` (padrão
`~/.zylos/tokens.db`), `ZYLOS_AUDITORIA_DB` (padrão `~/.zylos/auditoria.db`), `ZYLOS_COFRES_DIR`
(padrão `~/.zylos/cofres`, um arquivo por tenant) e `ZYLOS_COTAS_ARQUIVO` (padrão
`~/.zylos/cotas.json`); as tabelas das stores ganharam colunas `tenant` e `dono`. Vários padrões ainda são relativos ao diretório de trabalho
e alguns stores ainda abrem `:memory:` no caminho de produção; o diretório de dados único,
migrações versionadas e backup são a **F18 ⬜**. O desktop passa a pasta de dados como diretório
de trabalho do gateway embutido (`gateway.rs`). Modelos ONNX ficam em `ZYLOS_MODELOS_DIR`, senão
`~/.zylos/modelos`; runtimes WASM em `~/.zylos/runtimes`.

## 7. Decisões Arquiteturais

| Decisão | Alternativas rejeitadas | Racional | Registro |
|---|---|---|---|
| Rust para todo o sistema | TypeScript/JS/Python para scripts e UI | Um só toolchain, auditoria "Rust: ok" em toda PR | TRACKRECORD regra 7, 13.10 |
| SQLite (arquivo) como armazenamento | Postgres, Qdrant/LanceDB | Zero configuração na máquina do usuário; `sqlite-vec` cobre o vetor | ADR-002 (v6.0), F22 |
| Desktop = Tauri v2 + cockpit Leptos como interface única | Manter o protótipo SolidJS separado | Uma interface só; o protótipo não tinha bandeja, atualização nem chat funcional | Decisão 1, 19.A1 |
| Execução de código por escada de executores, WASM sempre disponível | Exigir Docker | Windows comum não tem Docker | F17, `docs/execucao-codigo.md` |
| WSL fora da escada padrão, com aprovação | WSL automático | Isolamento mais fraco (VM compartilhada) | F17 |
| `zylos-approval` como tipo canônico de aprovação | `zylos-hitl`, cópias em `zylos-live-comm`, `approval_hash.rs` | Uma fonte de verdade para pausar/retomar | [ADR-014](docs/ADR-014-aprovacao-canonica.md) |
| Governança como trait no laço, antes da aprovação | Egress só como crate solto (situação da v1.0) | A auditoria de 2026-11-29 achou que o laço não passava pelo egress | F14 |
| Livro de evidências Ed25519 persistente com chave no cofre | Livro em memória (v1.0) | Evidência que sobrevive a reinício e é verificável por terceiro (`zylos-verificar`) | F14.4, 14.10 |
| Embeddings locais ONNX com `tract` | Hash por trigramas (v1.0); serviço externo obrigatório | Busca semântica sem rede e sem Python | F22; o código usa `multilingual-e5-large` por padrão, a decisão 7 do TRACKRECORD fala em `-small` [VERIFICAR qual é o padrão pretendido] |
| Controle do computador no processo do desktop, canal local autenticado | No gateway | Só o desktop tem a sessão gráfica do usuário; o gateway pode estar em outro lugar | 19.G1, decisão 4 |
| Daemon vira serviço do sistema que supervisiona o gateway | Daemon próprio de agentes | Simplicidade | Decisão 3, F20 ⬜ |

## 8. Escalabilidade

- **Hoje:** um gateway por máquina, um usuário. O `local_guard` recusa (403) pedidos cujo `Host`
  não seja desta máquina, mesmo com `ZYLOS_LISTEN=0.0.0.0` (ver [SECURITY.md](./SECURITY.md) §3.2). O desktop sobe um gateway embutido ou usa um
  externo já rodando (19.A4 🟡).
- **Vários usuários:** a identidade e o filtro por tenant feito handler a handler estão **no
  master desde o #80** (F16: 9 de 9 tarefas ✅ e aceites marcados). A fase não está concluída
  (falta a dupla auditoria `evals/audits/f16-audit.md` e `-v2`), e o isolamento **não está
  garantido**: ver as exceções conhecidas na §2.4. Cotas por tenant limitam execuções simultâneas
  e custo diário. O `local_guard` não mudou no #80: o gateway exposto na rede continua recebendo
  403 quando o `Host` não é desta máquina [VERIFICAR como o modo servidor com vários tenants
  convive com isso].
- **Várias réplicas:** F26.5 ⬜. Não há números medidos de agentes simultâneos; as metas antigas
  (50+ agentes, 2400 tasks/s) foram retiradas até a F26.7 medir.

## 9. Deploy

- **CI** (`.github/workflows/ci.yml`): `check`, `fmt`, `clippy`, `test`, `test-windows`,
  `test-docker`, `caos`, `examples`, `executores-windows`, `rag-modelo`, `rag-windows`, `docs`,
  `coverage`, `security-audit` (`cargo deny`, bloqueante), `msrv`, `desktop`, `build-release`,
  `docker`, `wasm-build`, `wasm-size-check`. Também: `desktop-e2e.yml` (E2E do app instalado),
  `noturno.yml` (modelos reais, 13.7 ✅), `integrations-sandbox.yml`.
- **Release** (`release.yml`, por tag): binários `zylos-gateway` e `zylos-cli` para Linux,
  Windows x64, Windows ARM64 e macOS; instaladores Windows NSIS/MSI (x64) e NSIS (ARM64) com
  gateway embutido; AppImage e `.deb`; `SHA256SUMS.txt`; imagem Docker. Atualização do desktop
  assinada pelo plugin updater do Tauri (a chave privada ainda precisa virar segredo do repositório).
- **Imagem Docker:** `Dockerfile` multi-stage, `CMD ["zylos-gateway"]`, `EXPOSE 8080`. Ainda não
  serve o cockpit (F18.5).
- **`deploy-preview.yml` / `deploy-prod.yml` e `helm/zylos-gateway`:** existem no repositório;
  [VERIFICAR] para onde publicam e se estão em uso.
- **Rollback:** desktop volta pela atualização assinada (19.E2 garante cópia dos bancos antes de
  trocar o gateway); para servidor, [VERIFICAR].

## Referências
- [PRD.md](./PRD.md) · [SECURITY.md](./SECURITY.md) · [PROJECT_STRUCTURE.md](./PROJECT_STRUCTURE.md) · [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) · [DECISIONS.md](./DECISIONS.md)
- [docs/PLANO-100.md](docs/PLANO-100.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md) · [docs/execucao-codigo.md](docs/execucao-codigo.md) · [docs/provedores-locais.md](docs/provedores-locais.md)
