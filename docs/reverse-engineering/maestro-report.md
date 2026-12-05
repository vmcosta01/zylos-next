# Relatório de engenharia reversa por leitura: mobile-dev-inc/maestro

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/mobile-dev-inc/maestro (`gradle.properties:7` POM_URL) |
| Commit | `ebdef8a7c948750afd4c25449f1b8bff77ba0f20`, de 27/11/2026 (`git log -1`). Clone raso: `git rev-parse --is-shallow-repository` = true, 1 commit visível |
| Versão | `VERSION_NAME=2.13.0` (`gradle.properties:5`); `CHANGELOG.md` tem "## Unreleased" e depois "## 2.13.0" |
| Licença | Apache-2.0 (`LICENSE`; `gradle.properties:12`) |
| Coordenadas Maven | `GROUP=dev.mobile` (`gradle.properties:4`); Maven Central assinado (`maestro-cli/build.gradle.kts`, bloco `mavenPublishing { publishToMavenCentral(true); signAllPublications() }`) |
| Linguagens | Kotlin (núcleo, CLI, drivers, servidor Android), Swift (runner XCTest iOS), Obj-C .h/.m (headers do XCTest), TS/TSX (visualizador MCP), YAML (flows/fixtures) |
| Arquivos versionados | 1582 (`git ls-files \| wc -l`) |

Medição de tamanho, com o comando `for e in ...; do git ls-files "*.$e" | wc -l; git ls-files -z "*.$e" | xargs -0 cat | wc -l; done`:

| Ext. | Arquivos | Linhas |
|---|---|---|
| .kt | 531 | 78.643 |
| .swift | 81 | 4.158 |
| .h / .m | 115 / 8 | 3.558 / 500 |
| .java | 1 | 21 |
| .tsx / .ts / .js | 2 / 1 / 23 | 1.034 / 12 / 434 |
| .sh | 18 | 981 |
| .proto | 1 | 115 |
| .kts | 17 | 1.418 |
| .yaml / .yml | 495 / 9 | 6.887 / 1.113 |

Fonte (.kt/.java/.swift/.m) por módulo: maestro-cli 155 arquivos e 20.649 linhas · maestro-orchestra 126 e 18.816 · maestro-client 108 e 18.310 · maestro-test 13 e 7.992 · maestro-ios-driver 53 e 4.638 · maestro-ios-xctest-runner 83 e 4.184 · maestro-orchestra-models 17 e 3.174 · maestro-android 19 e 1.841 · maestro-web 11 e 1.170 · maestro-utils 20 e 1.041 · maestro-ios 5 e 645 · maestro-ai 4 e 196 · maestro-proto 0 (só o `.proto`).

## 2. Propósito e público

- **O código faz:** é uma ferramenta de automação de UI e testes E2E. O usuário escreve um flow em YAML (`tapOn`, `inputText`, `assertVisible`...). A CLI faz o parse e o executa contra um device Android, um device ou simulador iOS, ou um navegador (Chrome via Selenium/CDP). O despacho por plataforma está em `maestro-cli/src/main/java/maestro/cli/session/MaestroSessionManager.kt:210-227` (`when (platform)` ANDROID/IOS/WEB).
- O POM diz "server-driven platform-agnostic library ... for both iOS and Android" (`gradle.properties:6`). Isso é o doc.
- **Público:** devs e QA de apps mobile e web. Há também o Maestro Cloud comercial, com login, upload, trial e orgs (`maestro-cli/src/main/java/maestro/cli/api/ApiClient.kt:331` runMaestroTest, `:429` start-trial, `:600-725` user/org/projects). Agentes de IA são atendidos por um servidor MCP (`maestro-cli/src/main/java/maestro/cli/mcp/McpServer.kt:70`).

## 3. Arquitetura e stack

Build Gradle multi-módulo (`settings.gradle.kts`): includes de maestro-utils, -android, -cli, -client, -ios, -ios-driver, -orchestra, -orchestra-models, -orchestra-proto, -proto, -test, -ai, -web. Também inclui `:maestro-driver-ios` e `:maestro-xcuitest-driver`, sem diretório homônimo na raiz [NÃO-VERIFICADO se resolvem para algo]. Usa JVM 17 (`build.gradle.kts`) e Kotlin 2.2.0 (`gradle/libs.versions.toml`).

| Camada | Módulo | Peças-chave (âncora) |
|---|---|---|
| CLI | maestro-cli | `App.kt:139` main; subcomandos picocli `App.kt:60-79`; MCP; reporters; analytics; cloud |
| Modelo de comandos | maestro-orchestra-models | `Commands.kt:49` `sealed interface Command`, com 48 `data class ...Command` |
| Parser e orquestração | maestro-orchestra | `yaml/MaestroFlowParser.kt:549` parseFlow; `yaml/YamlFluentCommand.kt:96` (chaves YAML), `:157` toCommands; `Orchestra.kt:228` runFlow, `:431` executeCommand |
| API de automação | maestro-client | `Maestro.kt:49`; `Driver.kt:28` `interface Driver` (cerca de 45 métodos); `drivers/AndroidDriver.kt`, `IOSDriver.kt`, `WebDriver.kt`, `CdpWebDriver.kt`; `js/GraalJsEngine.kt` |
| Agente on-device Android | maestro-android + maestro-proto | `maestro-proto/src/main/proto/maestro_android.proto:5` `service MaestroDriver`; servidor gRPC Netty em `maestro-android/src/androidTest/java/dev/mobile/maestro/MaestroDriverService.kt:97-101` (porta default 7001) |
| iOS host | maestro-ios, maestro-ios-driver | `maestro-ios-driver/src/main/kotlin/xcuitest/XCTestDriverClient.kt`; `device/SimctlIOSDevice.kt`; `xcuitest/installer/LocalXCTestInstaller.kt` |
| Agente on-device iOS | maestro-ios-xctest-runner | FlyingFox HTTP em `maestro-driver-iosUITests/Routes/XCTestHTTPServer.swift:34` (127.0.0.1, porta PORT ou 22087); handlers em `Routes/Handlers/*.swift` |
| Web | maestro-web | `selenium/ChromeSeleniumFactory.kt`, `cdp/CdpClient.kt`, `record/WebScreenRecorder.kt` |
| IA | maestro-ai | `CloudPredictionAIEngine.kt:6`, que delega a `cloud/ApiClient.kt` (`/v2/extract-text` :71, `/v2/find-defects` :105) |
| Utilitários | maestro-utils | `FileAccessScope.kt`, `HttpClient.kt`, `Metrics.kt`, `DepthTracker.kt` |
| Integração | maestro-test | `src/main/kotlin/maestro/test/drivers/FakeDriver.kt`; `src/test/kotlin/maestro/test/IntegrationTest.kt` |

### Fluxo de dados (YAML até o device)

1. `maestro test flow.yaml` chega em `TestCommand.kt:82`.
2. `MaestroSessionManager.createMaestro` (`:198`) escolhe `createAndroid` (`:332`, que instancia `AndroidDriver` em `:342`), `createIOS` (`:354`, `IOSDriver` em `:435`) ou `pickWebDevice` → `Maestro.web` (`:452`; `Maestro.kt:818`).
3. `YamlCommandReader.readCommands` (`yaml/YamlCommandReader.kt:50`) → `MaestroFlowParser.parseFlow` (`:549`; Jackson YAML) → `YamlFluentCommand.toCommands` → `List<MaestroCommand>`.
4. `Orchestra.runFlow` (`Orchestra.kt:228`) → `executeCommands` (`:322`) → `executeCommand` (`:431`, `when` sobre o tipo do comando) → `Maestro` (por exemplo `tap`, `Maestro.kt:221`) → `Driver`.
5. **Android:** instala `maestro-app.apk` e `maestro-server.apk` dos resources (`AndroidDriver.kt:1253`, `:1276`). Sobe `am instrument -w ... dev.mobile.maestro.MaestroDriverService#grpcServer -e port <p>` via dadb/adb (`AndroidDriver.kt:128-134`) e fala gRPC.
6. **iOS:** instala o runner XCUITest (zips em `maestro-ios-driver/src/main/resources/driver-*/`) e fala HTTP com 127.0.0.1:22087. Usa simctl e `applesimutils` para permissões (`SimctlIOSDevice.kt:181`).
7. **Web:** Selenium/Chrome e CDP (`CdpWebDriver.kt`, `ChromeSeleniumFactory.kt`).

Stack (`gradle/libs.versions.toml`): picocli 4.6.3, clikt 4.2.2, Jackson 2.17.1, gRPC 1.50.2, protobuf 3.21.9, dadb 2.0.0, ktor 2.3.13, okhttp 4.12.1, GraalJS 24.2.0, Selenium 4.51.0, skiko 0.8.18, jcodec 0.2.5, posthog-server 2.22.1, MCP kotlin-sdk 0.11.1, log4j 2.25.5, micrometer 1.13.4.

## 4. Funcionalidades principais

**Subcomandos da CLI** (`App.kt:60-79` e `name =` em `maestro-cli/src/main/java/maestro/cli/command/*.kt`):
- `test` (`TestCommand.kt:82`): execução local de flows e workspaces.
- `cloud` (`CloudCommand.kt:45`): zipa o workspace (`cloud/CloudInteractor.kt:135`) e o app (`:404`) e envia (`ApiClient.kt:177` upload).
- `record` (`RecordCommand.kt:50`): grava e renderiza o MP4 localmente (LocalVideoRenderer + SkiaFrameRenderer, `:192-199`). A flag `--local` está oculta e sem efeito (`:75-78`).
- `hierarchy` (`PrintHierarchyCommand.kt:47`) e `query` (`QueryCommand.kt:41`): inspeção da árvore de UI.
- `login` / `logout` (`LoginCommand.kt:19`, `LogoutCommand.kt:15`): OAuth via getAuthUrl/exchangeToken (`ApiClient.kt:105-113`), com servidor ktor/netty local de callback (`maestro-cli/src/main/java/maestro/cli/auth/Auth.kt:3-8`).
- `studio` (`StudioCommand.kt:12`): só imprime "no longer bundled" e a URL de download (`:29-32`; `util/StudioDownload.kt:6-8`).
- `chat` (`ChatCommand.kt:8-10`): "Discontinued. Use Maestro MCP instead".
- `download-samples` (`DownloadSamplesCommand.kt:94`): baixa `https://storage.googleapis.com/mobile.dev/samples/samples.zip`.
- `check-syntax` (`CheckSyntaxCommand.kt:14`) e `driver-setup` (`DriverCommand.kt:9`).
- `start-device`, `list-devices`, `list-cloud-devices`, `bugreport`, `mcp`, `generate-completion`.

**Comandos de flow YAML** (campos de `YamlFluentCommand.kt:96+`): tapOn, doubleTapOn, longPressOn, assertVisible, assertNotVisible, assertTrue, assertScreenshot, assertNoDefectsWithAI, assertWithAI, extractTextWithAI, back, clearKeychain, hideKeyboard, pasteText, scroll, scrollUntilVisible, swipe, inputText, inputRandomText / Number / Email / PersonName / CityName / CountryName / ColorName, launchApp, stopApp, killApp, clearState, setPermissions, openLink, pressKey, eraseText, takeScreenshot, extendedWaitUntil, runFlow, runScript, evalScript, repeat, retry, setLocation, travel, setOrientation, copyTextFrom, setClipboard, startRecording, stopRecording, addMedia, setAirplaneMode, toggleAirplaneMode, setDarkMode, toggleDarkMode, assertDarkMode, assertLightMode, waitForAnimationToEnd. Hooks: `YamlOnFlowStart.kt`, `YamlOnFlowComplete.kt`.

**Outras funcionalidades:**
- **Asserções por IA:** enviam o screenshot (ByteArray) para `api.copilot.mobile.dev` com Bearer (`maestro-ai/src/main/java/maestro/ai/cloud/ApiClient.kt:47`, `:69-79`, `:102-113`). Não há modelo local.
- **JS em flows:** runScript e evalScript em GraalJS (`maestro-client/src/main/java/maestro/js/GraalJsEngine.kt:190-195`), com helper HTTP (`js/GraalJsHttp.kt`: get/post/put/delete/request) e Faker.
- **Workspaces:** `WorkspaceConfig.kt:7`; `orchestra/workspace/WorkspaceExecutionPlanner.kt` (tags include/exclude); `DependencyResolver.kt`.
- **Relatórios:** JUnit, HTML, HTML-AI e Insights (`maestro-cli/src/main/java/maestro/cli/report/*.kt`).
- **Mock server:** `maestro-client/src/main/java/maestro/mockserver/MockInteractor.kt:38`, que fala com `api.copilot.mobile.dev` (`:105`).
- **simulator-server:** binário nativo empacotado, para espelhamento de tela (`maestro-cli/src/main/java/maestro/cli/Dependencies.kt:19-29`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Servidor MCP (stdio):** `McpServer.kt:5` (StdioServerTransport), `:70`. As ferramentas são registradas em `:90-102`:
  - ListDevices, TakeScreenshot, InspectScreen.
  - Run: YAML arbitrário com device_id (`mcp/tools/RunTool.kt:32`, `:121`, `:324`).
  - CheatSheet: GET `https://api.copilot.mobile.dev/v2/bot/maestro-cheat-sheet` (`CheatSheetTool.kt:30`).
  - OpenMaestroViewer, ListCloudDevices, RunOnCloud, GetCloudRunStatus, DescribeCloudRun.
  - O stdout é tomado antes de qualquer init (`App.kt:140-143`).
- **Visualizador MCP:** ktor em 127.0.0.1 com porta livre (`mcp/viewer/McpViewerServer.kt:109`, `:152-156`). O front é Vite/React em `maestro-cli/mcp-viewer/`, montado no build por `npm install` + `npm run build` (tasks installMcpViewerDeps e buildMcpViewer em `maestro-cli/build.gradle.kts`).
- **Protocolo Android:** gRPC `service MaestroDriver` (`maestro-proto/src/main/proto/maestro_android.proto:5-29`): deviceInfo, viewHierarchy, screenshot, tap, inputText, eraseAllText, setLocation, isWindowUpdating, launchApp, addMedia (stream), enable/disable de mock location.
- **Protocolo iOS:** HTTP/JSON. Os modelos ficam em `maestro-ios-driver/src/main/kotlin/xcuitest/api/*.kt` e os handlers em `maestro-ios-xctest-runner/maestro-driver-iosUITests/Routes/Handlers/`.
- **Scripting:** a HostAccess só libera membros `@HostAccess.Export` e os públicos de Faker (`GraalJsEngine.kt:169-172`). O Context.newBuilder("js") não chama allowIO nem allowAllAccess (`:190-195`); o efeito disso nos defaults do GraalJS é [NÃO-VERIFICADO].
- **Composição:** runFlow (sub-flows) e a config de workspace. Não foi visto sistema de plugins de terceiros [NÃO-VERIFICADO além dos módulos lidos].
- **Biblioteca JVM:** artefatos dev.mobile no Maven Central; Driver é uma interface pública (`Driver.kt:28`) com implementação fake em maestro-test.
- **Cloud REST** (`maestro-cli/src/main/java/maestro/cli/api/ApiClient.kt`), com base `MAESTRO_API_URL` ou `https://api.copilot.mobile.dev` (`util/EnvUtils.kt:17`, `:33-34`):
  - Erros e telemetria de tela: `/maestro/error` (`:86-94`), `/maestro/screen` (`:96-103`).
  - Login: `/v2/maestroLogin/*` (`:105-133`).
  - Execução: `/v2/project/ID/upload` (`:152`), `/v2/project/ID/runMaestroTest` (`:331`), `/v2/analyze` (`:560`), `/v2/device/list` (`:584`).
  - Conta: `/v2/start-trial` (`:429`), `/v2/maestro-studio/` user, org, orgs, org/switch e projects (`:600-725`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Diretório de estado | `$XDG_STATE_HOME/maestro`, senão `~/.maestro` | `maestro-cli/src/main/java/maestro/cli/util/EnvUtils.kt:36-42` |
| Analytics (uuid, enabled, **cachedToken**, email, user_id, org) | `<state>/analytics.json` | `analytics/Analytics.kt:31`; `analytics/AnalyticsStateManager.kt:27-40` |
| Token de auth (texto puro) | `~/.mobiledev/authtoken`; a env MAESTRO_CLOUD_API_KEY tem precedência | `maestro-client/src/main/java/maestro/auth/ApiKey.kt:11-41` |
| Sessões de device | `~/.maestro/sessions` (KeyValueStore em arquivo) | `session/SessionStore.kt:80-86`; `db/KeyValueStore.kt:11` |
| Artefatos e logs de teste | `<state>/tests/<pasta>` ou `<root>/.maestro/tests/<pasta>`; `maestro.log` | `report/TestDebugReporter.kt:223-224`, `:192` |
| Retenção | deleteOldFiles(days = 14) | `TestDebugReporter.kt:137` |
| Estado de promoção e de aviso | `promotion-state.json`, `analyze-notification.json` no state dir | `promotion/PromotionStateManager.kt:28`; `insights/TestAnalysisManager.kt:140` |
| Binários desempacotados | `~/.maestro/...` (applesimutils, simulator-server) | `Dependencies.kt:9-29`; `util/Unpacker.kt:125` |
| Diretório de trabalho do driver iOS | `~/.maestro` ou `<sourceRoot>/.maestro` | `driver/RealIOSDeviceDriver.kt:80`; `driver/DriverBuilder.kt:42` |
| Contexto JS | Um Context GraalJS compartilhado; as bindings de env são limpas e repostas a cada execução | `GraalJsEngine.kt:160-166`, `:183-187` |

Não foi visto banco de dados nem memória vetorial: a persistência é por arquivos JSON e KV.

## 7. Segurança, isolamento e supply-chain

### 7.1 Etapa 0 — threat-db e OSV
- O grep por maestro, mobile-dev e mobile.dev em `~/.claude/threat-db.yaml` (v2.27.0, 3704 linhas) **não achou nada**. Não há entrada para o repo nem para o autor.
- `osv-gate.mjs dev.mobile:maestro-client Maven` deu "sem advisory de malware", exit 0.

### 7.2 Forense automatizada (oss-forensics.mjs, read-only)
O resultado bruto foi **exit 1, "NÃO CLONAR", score 7450, cobertura parcial**. A triagem manual dos hits exibidos mostra **falsos positivos**:

| Hit | O que realmente é |
|---|---|
| colheita-credencial-alheia (dezenas de arquivos) | A palavra "keychain" do comando clearKeychain (`maestro-orchestra/src/main/java/maestro/orchestra/yaml/YamlLaunchApp.kt:29`) e a frase "local state" em comentário (`Analytics.kt:92`, `:106`). No binário `deps/applesimutils` o hit é a string `_performClearKeychainPass` do wix/AppleSimulatorUtils, que limpa o keychain do simulador, não o do host |
| exec-remoto em App.kt | A dica de upgrade impressa em `App.kt:228` (um curl de `https://get.maestro.mobile.dev` com pipe para o shell). O texto é impresso, não executado. O mesmo vale para `README.md` e `.claude/skills/release/SKILL.md:257` (doc de release) |
| arquivo-morto-com-executavel | Inventário legítimo do produto: zips do runner iOS com Mach-O/dylib e embedded.mobileprovision, e a fixture `test-ios.zip` (detalhe em 7.3) |

Não conferi um a um os outros 60 findings que o scanner não exibiu [NÃO-VERIFICADO]. Por isso, "falso positivo" vale só para os hits listados acima.

### 7.3 Binários versionados (inventário, nada desmontado)
O comando foi `git ls-files -z | xargs -0 file` filtrando o que não é texto nem imagem.

| Arquivo | Bytes | Natureza |
|---|---|---|
| `maestro-client/src/main/resources/maestro-app.apk` | 11.736.549 | APK do app auxiliar Android, instalado no device |
| `maestro-client/src/main/resources/maestro-server.apk` | 886.083 | APK de instrumentação (servidor gRPC) |
| `maestro-ios-driver/src/main/resources/driver-iPhoneSimulator/Debug-iphonesimulator/maestro-driver-iosUITests-Runner.zip` | 7.266.287 | Runner XCUITest para simulador |
| `maestro-ios-driver/src/main/resources/driver-iphoneos/Debug-iphoneos/maestro-driver-iosUITests-Runner.zip` | 9.122.165 | Runner para device físico |
| `.../maestro-driver-ios.zip` (sim / device) | 82.617 / 67.559 | App host iOS (dylibs e embedded.mobileprovision, segundo o oss-forensics) |
| `maestro-cli/src/main/resources/deps/applesimutils` | 660.736 | Mach-O universal x86_64+arm64 de terceiro (wix/AppleSimulatorUtils, pelas strings), sem fonte no repo |
| `gradle/wrapper/gradle-wrapper.jar` | 43.705 | Wrapper Gradle |
| `maestro-cli/jvm-version.jar` | 1.310 | Jar mínimo [NÃO-VERIFICADO: propósito] |
| `debug.keystore` | 2.473 | Keystore de debug Android, usado em `maestro-android/build.gradle.kts:66-70` (storeFile = ../debug.keystore), sem senha declarada; por convenção seria "android" [NÃO-VERIFICADO]. Assina os APKs de driver |
| `maestro-cli/src/test/resources/apps/test-ios.zip`, `maestro-orchestra/src/test/resources/YamlCommandReaderTest/flow.zip` | 62.458 / 235 | Fixtures de teste |

Os APKs de driver **são reconstruídos e commitados por bot de CI** (`.github/workflows/update-drivers.yaml:3-16`, `:85-113`: git add dos dois APKs, commit "[skip ci]" e push com token de GitHub App). O mesmo workflow tem um job para o driver iOS. Consequência: o binário que chega no jar não é conferível contra o fonte sem um rebuild reprodutível [NÃO-VERIFICADO se o build é reprodutível].

### 7.4 Build e supply-chain
- **Wrapper:** `gradle/wrapper/gradle-wrapper.properties` aponta para gradle-8.13-bin.zip em services.gradle.org, com `validateDistributionUrl=true`. **Não tem `distributionSha256Sum`.** A CI roda `gradle/actions/wrapper-validation@v6` (`.github/workflows/test.yaml:87`).
- **Sem verificação de dependências:** não existe `gradle/verification-metadata.xml`. Os repositórios são google(), mavenCentral() e gradlePluginPortal() (`settings.gradle.kts`), com FAIL_ON_PROJECT_REPOS.
- **Download no build:** a task downloadSimulatorServer (`maestro-cli/build.gradle.kts:231-295`) baixa assets da release `simulator-server-SHA` do repo GitHub mobile-dev-inc/simulator-server-releases. Confere o SHA-256 contra um SHA256SUMS **baixado da mesma release** (`:256-283`), o que protege a integridade do transporte, não a autenticidade. A tag vem de `simulatorServer = "37010dc7"` (`gradle/libs.versions.toml`).
- **npm no build:** `npm install`, e não `npm ci`, em `maestro-cli/mcp-viewer` (task installMcpViewerDeps), com `package-lock.json` versionado.
- **Entrada órfã no catálogo:** `mcpKotlinSdk = "steviec/kotlin-1.8"` (`gradle/libs.versions.toml:66`), sem uso encontrado nos .kts. A lib efetiva é `io.modelcontextprotocol:kotlin-sdk` 0.11.1 (`:155`).
- **Instalador `scripts/install.sh`:**
  - Baixa com curl o asset maestro.zip da release latest (ou `cli-$MAESTRO_VERSION`) de mobile-dev-inc/maestro no GitHub (`:91-99`).
  - Só confere a integridade com `unzip -qt` (`:101-106`): **sem checksum nem assinatura**.
  - Acrescenta o PATH em `.bashrc`, `.bash_profile` e `.zshrc` (`:137-156`).
- **Instaladores locais:** `installLocally.sh` e `installLocally.ps1` só fazem `gradlew :maestro-cli:installDist` e copiam bin/lib para `~/.maestro` ou para o diretório do `maestro` já no PATH.
- **`tmp.sh`:** lê o stdin e imprime "Hello $input". Inócuo.
- **Arquivo `maestro` na raiz:** wrapper bash (CRLF) que roda `./gradlew :maestro-cli:installDist -q` e executa a CLI.
- **`.claude/` versionado:** `settings.json` só zera a attribution. Há `agents/diagnose-maestro-failure.md` e skills de release e bump. `CLAUDE.md` é um symlink (git mode 120000) para `AGENTS.md`. É dado não confiável e não foi seguido; o grep por imperativos de injeção em AGENTS.md não achou nada.

### 7.5 GitHub Actions
- **Fixação por tag, não por SHA:** actions/checkout@v6, setup-java@v5, upload-artifact@v7, download-artifact@v8, google-github-actions/auth@v3, peter-evans/repository-dispatch@v4, dorny/paths-filter@v4, subosito/flutter-action@v2, browser-actions/setup-chrome@v2, dessant/lock-threads@v6, actions/create-github-app-token@v3. **A única fixada por SHA** é `tcely/no-response@5ca0a0d...` (`.github/workflows/close-inactive-issues.yaml:22`).
- **Permissões:** `test.yaml`, `test-e2e.yaml` e `publish-release.yaml` não declaram `permissions:` (grep -c = 0) e herdam o default do repo [NÃO-VERIFICADO qual é]. `update-drivers.yaml:62-63` e `:119-120` declaram `contents: write`. Os workflows de issues declaram `issues: write`.
- **Secrets usados:**
  - Publicação Maven: SIGNING_PRIVATE_KEY, SIGNING_PASSWORD, ORG_GRADLE_PROJECT_MAVENCENTRALUSERNAME e ORG_GRADLE_PROJECT_MAVENCENTRALPASSWORD (`publish-release.yaml`); SONATYPE_NEXUS_USERNAME e SONATYPE_NEXUS_PASSWORD (`publish-snapshot.yaml`).
  - Release da CLI: JRELEASER_GITHUB_TOKEN (`publish-cli.yaml:25`).
  - Bucket GCP: GCP_MOBILEDEV_BUCKET_CREDENTIALS (`publish-schemas.yaml:22`, `update-samples.yaml:21`).
  - Bot de drivers: CI_BOT_APP_ID e CI_BOT_PRIVATE_KEY (`update-drivers.yaml:69-70`).
  - Comunicação de release: RELEASE_COMMS_DISPATCH_TOKEN (`notify-release-comms.yml:22`).
- **Gatilho de PR:** `test-e2e.yaml:34` usa `pull_request`. Nenhum workflow usa `pull_request_target` (grep).

### 7.6 Telemetria e rede para o fabricante (o código faz)
- **PostHog ligado por padrão (opt-out):** chave `phc_XKhd...` e host `https://us.i.posthog.com` em `maestro-cli/src/main/java/maestro/cli/analytics/Analytics.kt:19-20`. O opt-out é a env `MAESTRO_CLI_NO_ANALYTICS` (`:21`, `:48-49`). No primeiro run aparece o aviso "Anonymous analytics enabled" (`:83-89`).
- **O que vai em todo evento:**
  - O argv sanitizado, como `commandStringUsed` (`:187-190`; `App.kt:154`).
  - O sanitizador (`CommandArgsSanitizer.kt:28-33`) redige só `--api-key`, `--apiKey`, `-e` e `--env`, e descarta posicionais.
  - Depois do login: email, nome, user_id e org via identify (`Analytics.kt:101-117`, `:279-288`).
- **Error report sem opt-out:** `ErrorReporter.report` (`App.kt:176`) faz POST da exceção serializada e da linha de comando para `/maestro/error` (`ApiClient.kt:86-94`). Ele **não consulta** MAESTRO_CLI_NO_ANALYTICS (`util/ErrorReporter.kt:16-33`; grep por DISABLE ou NO_ANALYTICS no arquivo = 0).
- **Possível bug em `ErrorReporter.kt:20`:** `arg.split("=", limit = 1)` seguido de `val (key, value)`. Com limit 1 a lista tem um único elemento, e a desestruturação deve lançar exceção, engolida pelo runCatching de `App.kt:176`. O efeito seria não enviar o report quando há `-e`. É inferência de leitura [NÃO-VERIFICADO em runtime].
- **Screen report:** POST de maxDepth para `/maestro/screen` (`util/ScreenReporter.kt:8-13`, chamado em `session/MaestroSessionManager.kt:127`), sem opt-out visível.
- **Checagem de update:** HEAD na página da release latest do repo no GitHub (`update/Updates.kt:24`, `:78-79`), com opt-out `MAESTRO_DISABLE_UPDATE_CHECK=true` (`:35`).
- **IA:** envia screenshots ao fabricante (`maestro-ai/src/main/java/maestro/ai/cloud/ApiClient.kt:69-113`).
- **Driver web:** abre `https://maestro.mobile.dev` ao iniciar (`maestro-client/src/main/java/maestro/drivers/WebDriver.kt:90`, `CdpWebDriver.kt:101`).
- **Credenciais:** `MAESTRO_CLOUD_API_KEY` ou `~/.mobiledev/authtoken` em texto puro (`ApiKey.kt`). O token é duplicado em analytics.json como cachedToken (`AnalyticsStateManager.kt:30`, `:83`).

### 7.7 Isolamento e escopo de arquivos
- **`FileAccessScope` tem dois modos** (`maestro-utils/src/main/kotlin/FileAccessScope.kt`): `Bounded`, que canonicaliza o caminho e rejeita fuga da raiz, e `everything`.
- **O default nos pontos de entrada é `everything`:** `GraalJsEngine.kt:37`, `GraalJsHttp.kt:14`, `maestro-client/src/main/java/maestro/utils/HttpUtils.kt:10`, `Orchestra.kt:145`, `YamlCommandReader.kt:50,56,59`, `MaestroFlowParser.kt:650`, `workspace/DependencyResolver.kt:34`. O único `FileAccessScope.under(dir)` em produção está no diretório de artefatos de screenshot (`Orchestra.kt:703`).
- **Consequência:** um flow ou script JS pode referenciar arquivos fora do workspace (por exemplo, multipart do helper http) e chamar qualquer host. Não vi allowlist de rede [NÃO-VERIFICADO de forma exaustiva].
- **MCP:** a ferramenta `run` executa YAML arbitrário vindo do agente (`RunTool.kt:324`).
- **Bind de rede:**
  - O runner iOS ouve só em 127.0.0.1 (`XCTestHTTPServer.swift:34`), assim como o viewer MCP (`McpViewerServer.kt:156`).
  - O gRPC Android usa `NettyServerBuilder.forPort(port)` no device (`MaestroDriverService.kt:101`), sem bind explícito em loopback. O acesso do host é via adb [NÃO-VERIFICADO se há bind restrito].

### 7.8 Veredito da lente (REPO_ANALYSIS_PROTOCOL)
- **Ameaça conhecida:** nenhuma. O threat-db e o OSV estão limpos. O vermelho do oss-forensics é, nos hits exibidos, falso positivo, triado acima.
- **GPU local:** não usa. Não há torch, CUDA, ollama nem llama.cpp em `gradle/libs.versions.toml`, e a IA é remota. O peso de emuladores Android e iOS é externo ao repo [NÃO-VERIFICADO].
- **Eixo instalar: SKIP como ferramenta residente.**
  - A telemetria vem ligada por padrão, e o error-report e o screen-report não têm opt-out.
  - IA, cloud, mock e cheat-sheet dependem de `api.copilot.mobile.dev`.
  - O instalador não confere checksum, e há binários pré-compilados commitados por bot.
  - Um uso pontual exigiria `MAESTRO_CLI_NO_ANALYTICS=1` e `MAESTRO_DISABLE_UPDATE_CHECK=true`, e mesmo assim `/maestro/error` e `/maestro/screen` continuariam ativos.
- **Eixo garimpo: vale a leitura.** A cadeia é limpa: comando tipado selado → orquestrador → interface Driver → agente on-device por gRPC/HTTP. Destaques:
  - `FileAccessScope` com canonicalização.
  - Sanitizador de argv para telemetria.
  - `FakeDriver` para testes de integração.
  - MCP stdio que toma o stdout antes do init.
  - Evals de MCP versionados.
- **Licença:** Apache-2.0, sem restrição.

## 8. Observabilidade, testes, CI, maturidade

- **Logs:** log4j. `LogConfig.configure` roda em todo comando (`App.kt:145-150`), e `maestro.log` vai para a pasta de debug (`TestDebugReporter.kt:192`). Há também `DebugLogStore.finalizeRun()` (`App.kt:212`), métricas micrometer (`maestro-utils/src/main/kotlin/Metrics.kt`) e coleta de logs e crashes do device (`Driver.kt:127-136`; `maestro-ios-driver/src/main/kotlin/xcuitest/crash/`; `maestro-client/src/main/java/maestro/android/crashes`).
- **Testes unitários Kotlin:** contados com `git ls-files | grep '/src/test/.*\.kt$'` por módulo. São 145 arquivos: maestro-cli 41, maestro-orchestra 35, maestro-client 31, maestro-ios-driver 10, maestro-test 10, maestro-utils 8, maestro-orchestra-models 6, maestro-web 3, maestro-ios 1.
- **Testes Swift:** 64 arquivos casados pelo padrão Tests/UITests.
- **Fixtures YAML:** 495 arquivos .yaml no repo, muitos em `maestro-test/src/test/resources/` e `maestro-orchestra/src/test/resources/YamlCommandReaderTest/`.
- **E2E:** a pasta `e2e/` tem os scripts run_tests, download_apps e install_apps, um app demo Flutter (`e2e/demo_app`) e 3 workspaces (`e2e/workspaces/`).
- **Evals de MCP:** `maestro-cli/src/test/mcp/` (full-evals.yaml, inspect-screen-evals.yaml, run_mcp_evals.sh).
- **CI** (`.github/workflows/`, 14 arquivos):
  - `test.yaml`: unit + wrapper-validation.
  - `test-e2e.yaml`: Android, iOS e web em PR ou dispatch, com gate final (`:766-767`).
  - `test-e2e-ios-intel.yaml` e `build-demo-app.yml`.
  - Publicação: `publish-release`, `publish-snapshot`, `publish-cli` (JReleaser), `publish-schemas` e `update-samples` (bucket GCP).
  - Drivers: `update-drivers` e `rebuild-ios-drivers`.
  - Manutenção: `close-inactive-issues`, `lock-closed-issues` e `notify-release-comms`.
- **Lint:** detekt 1.23.8 com autoCorrect (`build.gradle.kts`), mais `detekt.yml` e `detekt-guard.yml` (este com a regra ForbiddenMethodCall, citada em `GraalJsHttp.kt:20`).
- **Releases:** `CHANGELOG.md` detalhado (seção 2.13.0 por plataforma) e `RELEASING.md`. A CLI sai por JReleaser como maestro.zip nas releases do GitHub (bloco jreleaser em `maestro-cli/build.gradle.kts`; `scripts/install.sh:92-94`).
- **Maturidade:** cerca de 79k linhas de Kotlin, com CI multi-plataforma e e2e em PR. Stars, idade e cadência não foram medidos (clone raso, gh não consultado) [NÃO-VERIFICADO].

## 9. Limitações e lacunas observadas

1. **Telemetria opt-out, não opt-in.** O error-report e o screen-report ignoram o opt-out (7.6).
2. **Sanitização parcial do argv:** cobre só 4 flags sensíveis. Os demais valores de flag que não parecem caminho passam (`CommandArgsSanitizer.kt:14-21`), e o ErrorReporter manda expandedArgs quase cru.
3. **Token em texto puro** em `~/.mobiledev/authtoken`, duplicado em analytics.json.
4. **`FileAccessScope.everything` é o default:** não há sandbox de filesystem para flows e JS, nem restrição de rede no helper http.
5. **Supply-chain:**
   - Sem distributionSha256Sum e sem verificação de dependências Gradle.
   - Actions fixadas por tag.
   - install.sh sem checksum.
   - Binários commitados por bot.
   - applesimutils de terceiro, sem fonte.
   - `npm install` no build.
   - SHA256SUMS vindo da mesma origem do artefato.
6. **Dependência do fabricante** para IA, cloud, mock e cheat-sheet. A interface `AIPredictionEngine` existe (`maestro-ai/src/main/java/maestro/ai/IAPredictionEngine.kt`), mas a única implementação vista é a cloud.
7. **Stubs legados:** `studio`, `chat` e `record --local` (seção 4).
8. **iOS exige macOS e Xcode** (simctl, xcodebuild, runners Mach-O). No Windows sobram Android e web. Há indícios de Windows em `installLocally.ps1`, simulator-server.exe (`Dependencies.kt:33`) e na mensagem de `device/PickDeviceInteractor.kt:82`; o grau de suporte é [NÃO-VERIFICADO].
9. **Pontas soltas no build:** os includes `:maestro-driver-ios` e `:maestro-xcuitest-driver` sem diretório homônimo, o mcpKotlinSdk órfão e o `maestro-cli/jvm-version.jar` [NÃO-VERIFICADO].
10. **Clone raso:** sem histórico, não há como medir churn, autores ou frequência de release.

## 10. Lentes executadas e skips

- **REPO_ANALYSIS_PROTOCOL: EXECUTADA** por agente-avaliador-repo, só lendo o clone:
  - Etapa 0: threat-db, OSV e oss-forensics.
  - Etapa 1: leitura do código.
  - Etapa 2: licença conferida em LICENSE e no POM; stars e datas via gh **não** consultadas.
  - Etapa 4: claims de telemetria, rede, GPU e instalação conferidos no código.
  - Etapas 5 e 6 (ecossistema e cruzamento com o stack): fora do escopo, por instrução de não comparar com outros sistemas.
- **REA: SKIP.** Nenhum binário distribuído foi analisado. Os jars, APKs, zips e o Mach-O applesimutils versionados foram só inventariados (file, wc -c, sha256sum) e não foram desmontados. O grep de strings no applesimutils serviu só para atribuir a origem.
- **mimic: SKIP.** Nenhuma API viva foi capturada e nenhum código do repo foi executado: sem gradlew, sem scripts e sem instalar dependências.

Comandos principais (rodados no clone, só leitura):
```
git log -1 --format='%H %ad %an' ; git rev-parse --is-shallow-repository ; git log --oneline | wc -l
git ls-files | wc -l
for e in kt java swift ts tsx js m h py sh proto kts yaml yml; do git ls-files "*.$e" | wc -l; git ls-files -z "*.$e" | xargs -0 cat | wc -l; done
git ls-files | grep -E '\.(jar|apk|ipa|so|dylib|zip|keystore|aar|a|framework|xcframework|bin)$'
git ls-files -z | xargs -0 file | grep -v -E "text|empty|JSON|SVG|PNG|JPEG|GIF|image data|WebP"
wc -c e sha256sum nos binários versionados
cat gradle/wrapper/gradle-wrapper.properties tmp.sh scripts/install.sh installLocally.sh installLocally.ps1
grep -rn -E "uses:|permissions:|secrets\.[A-Z_]+|pull_request_target" .github/workflows .github/actions
grep -n -i -E "maestro|mobile-dev|mobile\.dev" ~/.claude/threat-db.yaml
node ~/.claude/scripts/osv-gate.mjs dev.mobile:maestro-client Maven
node ~/.claude/scripts/oss-forensics.mjs <clone>     (exit 1; triagem manual em 7.2)
git grep -il -E "posthog|analytics|telemetry|mixpanel|segment\.io" -- '*.kt'
git grep -n -E "https?://[a-zA-Z0-9.-]*(mobile\.dev|maestro\.dev|posthog|sentry|amplitude|copilot)" -- '*.kt' '*.swift' '*.kts'
git grep -n "FileAccessScope.under\|FileAccessScope\.everything" -- '*.kt'
Leitura direta: Analytics.kt, CommandArgsSanitizer.kt, ErrorReporter.kt, ScreenReporter.kt, EnvUtils.kt, ApiKey.kt, App.kt,
  GraalJsEngine.kt, McpServer.kt, AndroidDriver.kt (trechos), XCTestHTTPServer.swift, maestro-cli/build.gradle.kts, update-drivers.yaml
```
