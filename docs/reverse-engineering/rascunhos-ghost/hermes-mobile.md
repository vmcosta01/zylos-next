<!-- rascunho GhostCLI; modelo: z-ai/glm-5.3; repo hermes-mobile @ 1a8ff9ad56e058918c5ec35d6471d7ce649f0e03 2026-12-01 19:49:06 +0000; resumo 50608 chars; gerado em 2026-12-02T11:42:55.069Z; NAO conferido no codigo -->
## 1. Identificação

- **Nome:** Hermes Mobile (`README.md`)
- **Repositório:** `Hy4ri/hermes-mobile` (`README.md`)
- **Pacote:** `com.m57.hermescontrol` (`AGENTS.md`)
- **Commit analisado:** `1a8ff9a`, datado de 2026-12-01 19:49:06 UTC [NÃO CONSTA NO RESUMO quanto ao histórico anterior]
- **Licença:** Apache License 2.0, Copyright © 2026 M57 (Hy4ri) (`LICENSE`)
- **Tamanho:** 1.422 arquivos versionados, com predominância de `.kt` (1.229), `.xml` (81) e `.png` (34)
- **Financiamento:** suporte via Ko-fi (`README.md`, `.github/FUNDING.yml`)

## 2. Propósito e público

- App Android nativo que funciona como **painel de controle móvel para o Hermes Agent**, permitindo conversar com o agente e gerenciar cron jobs, skills, modelos, plugins e mais pelo celular (`README.md`, `AGENTS.md`).
- Conecta-se ao dashboard Hermes via API REST e gateway WebSocket; o dashboard precisa rodar em um host alcançável pelo telefone (`README.md`).
- **Público:** usuários do Hermes Agent (produto da Nous Research) que queiram administrá-lo remotamente (`README.md`).
- **Distribuição:** F-Droid, Obtainium e APKs de release no GitHub (`README.md`).

## 3. Arquitetura e stack

- **Linguagem/plataforma:** Kotlin com Jetpack Compose; Min SDK 26, Target SDK 37, Compile SDK 37.1 (`AGENTS.md`, `README.md`)
- **Bibliotecas:** Room, Navigation3, OkHttp WebSocket, Retrofit, Kotlinx Serialization; versões fixadas em `gradle/libs.versions.toml` (`AGENTS.md`)
- **Navegação:** `androidx.navigation3` (`NavKey`, `NavBackStack`, `NavDisplay`, `entry<T>`), sempre via `NavigationController.navigateTo()` com guarda de duplicação; estado de gesto do drawer é de propriedade de cada tela (`AGENTS.md`)
- **ViewModels em escopo de Activity** sobrevivem à navegação; exige limpeza de estado transitório via `DisposableEffect` (`AGENTS.md`)
- **WebSocket:** `HermesWsClient` é singleton que sobrevive às telas; desconexão no logout e reconexão após login com guarda em `connect()` (`AGENTS.md`)
- **RPC tipado:** cada método do gateway é chamado por descritor (`HermesWsClient.call(RpcMethods.X, params)`); chamadas não tipadas são `internal`, restritas a `gateway.ping` e fallbacks legados (`clarify`, `sudo`, `secret`, `vault.*`) (`AGENTS.md`)
- **Componentes compartilhados:** `HermesScaffold` (obrigatório em novas telas) e `StateViews` (`LoadingState`, `ErrorState`, `EmptyState`) (`AGENTS.md`)
- **Build:** Gradle com Kotlin DSL, JDK 21+, Android SDK; dev shell Nix via `flake.nix` com JDK 21, SDK 37.1, ktlint e android-cli (`README.md`, `AGENTS.md`, `flake.nix`)
- **KSP** com versionamento independente do Kotlin (`AGENTS.md`)

## 4. Funcionalidades principais

- Chat com o agente, com histórico local em Room e notificações com resposta inline (`README.md`)
- Notificação "Notify when a cron job completes" para resultados de cron no perfil selecionado, com app conectado em segundo plano (`README.md`)
- Gerenciamento de perfis, skills, plugins, toolsets e seleção de modelo/provedor (`README.md`)
- Streaming e filtro de logs ao vivo, gerenciamento de cron jobs, edição de chaves de ambiente, teste de webhooks e monitoramento de processos (`README.md`)
- Verificação de conexão WebSocket, servidores MCP, canais de mensageria e provedores OAuth (`README.md`)
- Kanban de tarefas, marcos do agente e histórico de sessões (`README.md`)
- Atalhos de launcher via long-press do ícone (New Chat, History, conversas recentes) (`README.md`)
- Análises de uso e gerenciamento de cobrança/assinaturas (`README.md`)
- Sete temas pré-definidos (Default, Monochrome, Gruvbox, Catppuccin, AMOLED, Nord, Garnet) ou cores dinâmicas Material You (`README.md`)
- Rascunhos de chat e travas de app/perfil (documentados na wiki) (`README.md`)

## 5. Modelo de extensão, integrações e APIs expostas

- **Integração principal:** REST API + WebSocket TUI Gateway (JSON-RPC 2.0) do dashboard Hermes (`AGENTS.md`)
- **Contrato de gateway:** snapshot vendido em `app/src/test/resources/gateway-contract/openrpc.json` (cópia do `gateway-contract.openrpc.json` do hermes-agent, proveniência em `SOURCE`), verificado por `GatewayContractTest` e `GatewayRouteContractTest` (`CONTRIBUTING.md`)
- **Sincronização do contrato:** `scripts/sync-gateway-contract.sh` e workflow "Update gateway contract" que verifica o upstream diariamente e abre PR quando o `openrpc.json` muda; requer o secret `GATEWAY_CONTRACT_SYNC_TOKEN` (PAT fine-grained dedicado) (`CONTRIBUTING.md`)
- **Extensão de métodos RPC:** adicionar classe de params, registrar em `RpcMethods`/`RpcMethods.all`; `RawRpcParamsRatchetTest.BASELINE` deve permanecer vazio; parâmetros opcionais são `T? = null` com `encodeDefaults = false`; `WsProfileParams.decorate` injeta `profile` em métodos com escopo de perfil (`AGENTS.md`)
- **APIs expostas pelo app:** [NÃO CONSTA NO RESUMO]

## 6. Estado, persistência e memória

- **Histórico de chat:** armazenado localmente em Room; há 11 esquemas versionados em `app/schemas/com.m57.hermescontrol.data.local.HermesDatabase/` (`README.md`, árvore do repositório)
- **Credenciais:** `EncryptedSharedPreferences` (AES256-GCM) (`AGENTS.md`)
- **Rascunhos de chat:** persistidos (documentados na wiki) (`README.md`)
- **Ciclo de vida do WebSocket:** singleton, com desconexão obrigatória no logout antes de limpar tokens e reconexão após `ApiClient.rebuild()` no login (`AGENTS.md`)
- **Diagnóstico de imagens:** cópias de imagem enviadas são staging em `filesDir/chat-send/<id>/`; histórico consolidado por merges de cache/REST com aliases canônicos (`docs/image-attachment-diagnostics.md`)
- **Outros detalhes de cache/memória:** [NÃO CONSTA NO RESUMO]

## 7. Segurança, isolamento e permissões

- **Autenticação:** login no dashboard (usuário/senha quando escuta além de localhost); HTTPS recomendado fora da rede local; token login, túneis SSH, Cloudflare Access e mTLS documentados na wiki (`README.md`)
- **Credenciais locais:** `EncryptedSharedPreferences` AES256-GCM (`AGENTS.md`)
- **App lock e profile lock** (documentados na wiki) (`README.md`)
- **Captura segura:** screenshot `docs/screenshots/app-lock-secure-capture.png` sugere bloqueio de captura [inferência da nomenclatura — o resumo não detalha]
- **Diagnósticos com redação:** a tag `ChatImageDiag:D` não contém legendas, nomes de arquivos, paths, URLs, tokens, cookies, bytes de imagem ou mensagens de exceção; hashes de `row` são de identidade de mensagem, não de conteúdo (`docs/image-attachment-diagnostics.md`)
- **Permissões Android:** [NÃO CONSTA NO RESUMO]
- **Isolamento de testes:** testes não podem tocar armazenamento real do dispositivo; usar `TemporaryFolder` ou Room in-memory (`CONTRIBUTING.md`)

## 8. Observabilidade, testes, CI e maturidade

- **CI (GitHub Actions, 9 workflows):**
  - PR (`android.yml`): ktlint, color guard, Android Lint, testes JVM e suíte de emulador API 34, compilação release e APK debug; "CI Summary" obrigatório; docs-only pula o trabalho Android (`AGENTS.md`, `CONTRIBUTING.md`)
  - Push em main (`android-main-smoke.yml`): APK release unsigned minificado + testes JVM de contrato do gateway; retém release candidate por 30 dias (`AGENTS.md`)
  - CodeQL: PRs aplicáveis e varredura noturna da branch default (`AGENTS.md`)
  - Demais: `gateway-contract-sync.yml`, `merge-conflict-detector.yml`, `pr-template-recovery.yml`, `pr-template.yml`, `release.yml`, `stale.yml` (`.github/workflows/`)
- **Releases:** versão em `release-version.txt`; tag `v*` após smoke em main; job `sign-release` assina sem Gradle, com permissões read-only e segredos separados do job `publish` (contents/attestations write + OIDC); `RELEASE_CERTIFICATE_SHA256` verifica a impressão digital do assinante; APK é atestado e verificado antes da publicação (`AGENTS.md`); script `verify_release_apk.py` (`.github/scripts/`)
- **Testes:** unitários com MockK (`testDebugUnitTest`), testes instrumentados Compose em emulador, testes offline de tooling em Python (`.github/scripts/test_*.py`), testes de contrato do gateway (`CONTRIBUTING.md`, `AGENTS.md`)
- **Estilo:** ktlint 1.8.0 (ordem de imports ASCII é a falha #1 de CI), trailing commas, 120 colunas, `checkColorLiterals` proíbe literais `Color(0x...)` fora de `theme/`/previews/auth (`AGENTS.md`, `CONTRIBUTING.md`)
- **Observabilidade no app:** streaming e filtro de logs ao vivo do agente (`README.md`); diagnostics de imagens via logcat (`docs/image-attachment-diagnostics.md`)
- **Preview headless:** renderização de `@Preview` via `android preview render` no shell Nix, com árvore de componentes em JSON (`AGENTS.md`)
- **Tradução:** Hosted Weblate, strings em `app/src/main/res/values/strings.xml` (`CONTRIBUTING.md`, `.weblate.json`)
- **Documentação:** README, wiki, `DESIGN.md`, `AGENTS.md`, `CONTRIBUTING.md`, `THEMES.md`, `docs/` com 25 screenshots (`README.md`)

## 9. Limitações e lacunas observadas

- Requer que o dashboard Hermes esteja rodando e acessível pelo telefone; conexão via HTTP puro não é criptografada (`README.md`)
- Alertas de cron podem agrupar execuções sucessivas rápidas, pois a API expõe apenas o último resultado de cada job (`README.md`)
- Diagnóstico de imagens não normaliza payloads multipart antigos voltados ao modelo ("Mode A" da issue #1459) (`docs/image-attachment-diagnostics.md`)
- Diagnósticos `ChatImageDiag` só existem em builds debug; builds release não os emitem (`docs/image-attachment-diagnostics.md`)
- Hashes de correlação "não são anonimização criptográfica" (`docs/image-attachment-diagnostics.md`)
- Workflows de recuperação de template de PR exigem scripts confiáveis vindos de `main`; runs antigos de fork sem número de PR não podem ser associados (`CONTRIBUTING.md`)
- Sincronização do contrato de gateway depende de PAT dedicado; sem ele o workflow falha e exige intervenção de mantenedor (`CONTRIBUTING.md`)
- Releases existentes (inclusive drafts) exigem recuperação manual (`AGENTS.md`)
- Permissões Android, telemetria embutida e política de privacidade: [NÃO CONSTA NO RESUMO]

## 10. Multiagente, celular/remoto e outras superfícies

- **Celular/remoto:** é a superfície principal — app Android para acesso remoto ao agente via REST + WebSocket; perfis múltiplos suportados (`README.md`, `AGENTS.md`)
- **Perfis:** métodos RPC com escopo de perfil via `WsProfileParams.decorate`; cron notifications por perfil selecionado (`AGENTS.md`, `README.md`)
- **Kanban, marcos e sessões:** gestão de tarefas em boards Kanban, marcos do agente e histórico de sessões (`README.md`)
- **MCP, canais de mensageria e OAuth:** verificação de servidores MCP, canais e provedores OAuth pelo app (`README.md`)
- **Orquestração multiagente:** [NÃO CONSTA NO RESUMO]
- **Outras plataformas (iOS/desktop):** [NÃO CONSTA NO RESUMO]

## Funcionalidades marcantes

- **Painel completo do agente no bolso:** logs ao vivo, cron, skills, plugins, toolsets, webhooks, processos, Kanban e billing em um app Android nativo (`README.md`)
- **Contrato RPC verificado em CI:** snapshot OpenRPC do gateway sincronizado automaticamente do upstream e testado a cada PR — deriva de contrato é detectada antes do merge (`CONTRIBUTING.md`)
- **Pipeline de release com dupla separação de confiança:** assinatura sem Gradle em job sem segredos de publicação, atestação dos bytes do APK e verificação de fingerprint independente (`AGENTS.md`)
- **Diagnósticos de anexos de imagem com privacidade embutida:** tag de logcat filtrada, com hashes em vez de identificadores e redação garantida por testes (`docs/image-attachment-diagnostics.md`)
- **Flake Nix com renderização headless de previews Compose**, incluindo árvore de componentes JSON com bounds e semântica (`AGENTS.md`)
- **Sete temas + Material You** com guard de CI contra literais de cor fora do diretório de tema (`README.md`, `CONTRIBUTING.md`)
