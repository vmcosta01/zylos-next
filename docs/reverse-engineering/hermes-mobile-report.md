# hermes-mobile: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/Hy4ri/hermes-mobile` (pedido como `Hy4ri/hermes-mobile`; `git remote -v` aponta para `https://github.com/Hy4ri/hermes-mobile.git`, sem redirecionamento; o pacote Android chama-se `com.m57.hermescontrol`, `app/build.gradle.kts`) @ `1a8ff9ad56e058918c5ec35d6471d7ce649f0e03` (commit de 2026-12-01 19:49:06 +0000, "chore(release): bump version to 3.8.0 (#1932)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/hermes-mobile` (clone raso, somente leitura; nenhum código, build, teste ou script do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/AGENTS/CONTRIBUTING/docs e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | Hermes Mobile, "Native Android companion app for your Hermes AI agent" | `README.md` |
| Pacote | `applicationId = "com.m57.hermescontrol"`; build debug ganha sufixo `.dev` (coexiste com a release) | `app/build.gradle.kts` |
| Versão | `3.8.0` em `release-version.txt`; no Gradle `versionName`/`versionCode` vêm de `-PversionName`/`-PversionCode` passados pela CI, com padrão local `1.0-dev`/`1` | `release-version.txt`, `app/build.gradle.kts` |
| Licença | Apache-2.0, "Copyright © 2026 M57 (Hy4ri)" | `LICENSE`, `README.md` |
| Financiamento | GitHub Sponsors (`hy4ri`) e Ko-fi (`m_5_7`) | `.github/FUNDING.yml` |
| Linguagens | Kotlin (app), Python (só automação de CI em `.github/scripts/`, 10 arquivos), Nix (`flake.nix`) | `git ls-files` (medido) |
| Tamanho | 1422 arquivos versionados: 1229 `.kt`, 81 `.xml`, 34 `.png`, 15 `.yml`, 13 `.json`, 10 `.py`. Por diretório: `app` 1335, `docs` 29, `.github` 26, `fastlane` 11 | `git ls-files` (medido) |
| LOC Kotlin | `app/src/main` 713 arquivos / ≈156,5 mil linhas; `app/src/test` 438 arquivos / ≈129,5 mil; `app/src/androidTest` 78 arquivos / ≈12,8 mil | `git ls-files <dir>/*.kt \| xargs cat \| wc -l` (medido) |
| Histórico | clone raso (1 commit); cadência não medível pelo git. O número do PR no último commit (#1932) sugere histórico longo (inferência) | `git log -1` |

## 2. Propósito e público

- App Android nativo que funciona como painel de controle móvel do Hermes Agent: conversar com o agente e gerir cron jobs, skills, modelos e mais pelo celular (só doc: `README.md`, "Overview"; `AGENTS.md`, "Project Overview").
- Conecta-se ao dashboard Hermes por REST e por um gateway WebSocket JSON-RPC 2.0; o dashboard precisa rodar num host alcançável pelo telefone (`README.md`). Conferido no código: cliente Retrofit em `app/src/main/java/com/m57/hermescontrol/data/remote/HermesApiService.kt` e cliente WebSocket em `app/src/main/java/com/m57/hermescontrol/data/ws/HermesWsClient.kt` + `WsTransport.kt`.
- O contrato do gateway vem do repositório `NousResearch/hermes-agent` (`app/src/test/resources/gateway-contract/SOURCE`: path `apps/shared/src/gateway-contract.openrpc.json`, sha `3262199…`, data 2026-11-30).
- Público: usuários do Hermes Agent que querem administrá-lo pelo telefone. Distribuição por F-Droid, Obtainium e APK de release do GitHub (só doc: `README.md`); há metadados fastlane em `fastlane/metadata/android/en-US`.

## 3. Arquitetura e stack

- **Plataforma:** Android, `minSdk = 26`, `targetSdk = 37`, `compileSdk` 37 minor 1 (`release(37) { minorApiLevel = 1 }`), `buildToolsVersion = "37.0.0"`, Java/Kotlin toolchain 21 (`app/build.gradle.kts`).
- **Bibliotecas (versões medidas em `gradle/libs.versions.toml`):** Kotlin 2.4.21, KSP 2.3.14 (versionamento independente), Navigation3 1.1.7, Room 3.0.3 (plugin `androidx.room3`), OkHttp 5.5.1, Retrofit 3.0.0, kotlinx-serialization-json 1.13.0, security-crypto 1.1.0, Media3/ExoPlayer 1.11.1, Coil 3, JSch (fork `com.github.mwiede:jsch` 2.28.8, para túnel SSH).
- **Navegação:** `androidx.navigation3`; `NavigationController.kt` (guarda contra entradas duplicadas), `NavigationKeys.kt` (44 declarações `data object`/`data class`, medido), `ScreenRegistry.kt`, `Navigation.kt` (`app/src/main/java/com/m57/hermescontrol/`). A regra "sempre usar `navigateTo()`" é convenção (só doc: `AGENTS.md`).
- **Pacotes de primeiro nível** em `app/src/main/java/com/m57/hermescontrol/`: `applock`, `assistant`, `data`, `notification`, `profilelock`, `share`, `shortcuts`, `theme`, `tile`, `ui`, `util`. `ui/` tem 33 subpacotes (32 de funcionalidade + `common`), entre eles `chat`, `cron`, `kanban`, `logs`, `mcp`, `memory`, `model`, `plugins`, `projects`, `localmodels`, `billing`, `achievements`, `webhooks`, `toolsets` (medido por `ls`). Observação: o `AGENTS.md` fala em "31 feature packages" e lista `process`, que não existe como pacote de UI; processos aparecem em `ui/chat/ChatProcessesDelegate.kt`.
- **Camada de dados** (`data/`): `config` (ServerStore, perfis de conexão, migrações), `local` (AuthManager, Room, caches), `remote` (Retrofit/OkHttp, cookies, TLS, login nativo), `tunnel` (SSH), `ws` (gateway WebSocket, contrato tipado), `repository`, `session`, `update`.
- **WebSocket:** `HermesWsClient` é `object` (singleton) que delega a `WsTransport` (`connect()`/`disconnect()` em `data/ws/HermesWsClient.kt` linhas 259/271). Antes de abrir o socket, quando o modo de auth é `ticket`, pede um ticket em `api/auth/ws-ticket` (`data/ws/WsTransport.kt`). Reconexão com backoff exponencial com jitter de 1 s a 30 s; se o endpoint de ticket responde 5xx, o teto fica fixo em 3 s ("server not ready") (`data/ws/ReconnectPolicy.kt`).
- **RPC tipado:** `RpcMethod<P, R>` com serializadores de params e resultado; `RpcMethods` declara 89 descritores (medido) em `data/ws/contract/RpcMethod.kt`; nomes de método em `data/ws/WsMethods.kt` por família (medido): `session.*` 24, `connectors.*` 10, `projects.*` 9, `vault.*` 8, `groups.*` 8, `subscription.*` 5, `subagent.*` 5, `prompt.*` 4, `process.*` 3, `approval.*` 3, demais ≤2. Métodos com escopo de perfil ficam em `WsMethods.PROFILE_SCOPED_METHODS` e recebem `profile` por `data/ws/WsProfileParams.kt` (`decorate`).
- **REST:** `HermesApiService.kt` com 183 anotações `@GET/@POST/@PUT/@DELETE/@PATCH` e `KanbanApiService.kt` com 36 (medido). Prefixos mais frequentes de `api/`: `sessions` 19, `ops` 13, `skills` 12, `profiles` 12, `cron` 12, `mcp` 11, `plugins` 10, `dashboard` 9 (medido).
- **Build:** Gradle Kotlin DSL; release com `isMinifyEnabled`/`isShrinkResources`; build reproduzível: o SHA do git entra no `BuildConfig` com prefixo fixo de 7 caracteres e o arquivo de version-control-info é esvaziado para que F-Droid e GitHub produzam APKs idênticos (`app/build.gradle.kts`, comentários junto a `gitSha` e `VersionControlInfo`). Dev shell Nix em `flake.nix` (JDK 21, SDK 37.1, ktlint, android-cli) (só doc: `AGENTS.md`).

## 4. Funcionalidades principais

- **Chat** com o agente: histórico local em Room, streaming, anexos de imagem, busca no chat, aprovações, clarify, subagentes, processos, troca de modelo (`ui/chat/ChatViewModel.kt`, `ChatStreamingController.kt`, `ChatAttachmentsDelegate.kt`, `ChatSearchController.kt`, `ChatApprovalsDelegate.kt`, `ChatClarifyDelegate.kt`, `ChatSubagentsDelegate.kt`, `ChatProcessesDelegate.kt`, `ChatModelSwitchDelegate.kt`). Rascunhos persistidos em `data/local/ComposerDraftStore.kt`.
- **Notificações** com resposta inline e ações de aprovação (`notification/NotificationReplyReceiver.kt`, `notification/ApprovalActionReceiver.kt`), serviço em primeiro plano do tipo `remoteMessaging` para manter conexão (`notification/ChatNotificationService.kt`, `app/src/main/AndroidManifest.xml`). Alerta de conclusão de cron por perfil (só doc: `README.md`).
- **Gestão do agente:** perfis, skills, plugins, toolsets, modelos/provedores, logs, cron, chaves de ambiente, webhooks, MCP, canais, OAuth, memória, Kanban, conquistas, analytics, cobrança, modelos locais, projetos (pacotes em `ui/`; endpoints em `data/remote/HermesApiService.kt` e `KanbanApiService.kt`). Detalhe funcional de cada tela `[NÃO-VERIFICADO]`.
- **Hosted rooms** (salas de grupo no gateway) via métodos `groups.*`, com exigência de capacidades `idempotent_send`, `monotonic_log` e `room_identity` (só doc: `docs/testing/hosted-rooms.md`; métodos conferidos em `data/ws/WsMethods.kt` e `data/ws/HostedRoomsSource.kt`).
- **Atalhos de launcher** (New Chat, History, conversas recentes) (`shortcuts/`, `app/src/main/res/xml/shortcuts.xml` referenciado no manifesto) e **tile de Configurações Rápidas** "New Chat" (`tile/NewChatTileService.kt`).
- **Alvo de compartilhamento**: recebe `SEND`/`SEND_MULTIPLE` de qualquer MIME e repassa ao chat (`share/ShareTargetActivity.kt`, `share/ShareStaging.kt`).
- **Assistente digital do sistema**: `VoiceInteractionService` + sessão + `RecognitionService`, ativo quando o app é o assistente padrão (`assistant/AssistantService.kt`, `AssistantSessionService.kt`, `AssistantRecognitionService.kt`; permissão `RECORD_AUDIO` no manifesto). Leitura em voz alta de respostas (`ui/chat/tool/render/MediaRenderers.kt`, `docs/testing/read-aloud.md`) `[NÃO-VERIFICADO]` em detalhe.
- **Autoatualização**: consulta a API de releases do GitHub, ignora drafts e releases sem APK, separa canal de release candidate, e instala APK (`data/update/AppUpdateChecker.kt`, `ui/settings/AppUpdateViewModel.kt` com MIME `application/vnd.android.package-archive`; permissão `REQUEST_INSTALL_PACKAGES`).
- **Temas:** 7 presets (Default, Monochrome, Gruvbox, Catppuccin, AMOLED, Nord, Garnet) + Material You (um arquivo `*Scheme.kt` por preset em `app/src/main/java/com/m57/hermescontrol/theme/presets/`, medido por `ls`).
- **Tradução:** Hosted Weblate (`.weblate.json`, template `app/src/main/res/values/strings.xml`), com 8 locales além do base: ar, de, es, it, ja, ko, ru, zh (medido por `git ls-files`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Integração principal:** REST do dashboard + gateway WebSocket JSON-RPC 2.0 (§3).
- **Contrato do gateway versionado no repo:** snapshot `app/src/test/resources/gateway-contract/openrpc.json` + proveniência em `SOURCE`; verificado por `GatewayContractTest.kt` e `GatewayRouteContractTest.kt` (`app/src/test/java/com/m57/hermescontrol/data/ws/`). `RawRpcParamsRatchetTest.kt` compara as chamadas RPC não tipadas encontradas em `app/src/main/java` com uma lista `BASELINE` (catraca contra regressão para chamadas cruas).
- **Sincronização automática do contrato:** `.github/workflows/gateway-contract-sync.yml` roda diariamente (cron `23 4 * * *`) e falha com erro explícito se faltar o segredo `GATEWAY_CONTRACT_SYNC_TOKEN`; script `scripts/sync-gateway-contract.sh`.
- **Superfícies que o app expõe a outros apps** (manifesto `app/src/main/AndroidManifest.xml`): `MainActivity` (launcher, exportada), `share.ShareTargetActivity` (exportada, recebe `SEND`/`SEND_MULTIPLE` `*/*`), `tile.NewChatTileService` (protegido por `BIND_QUICK_SETTINGS_TILE`), três serviços de assistente (protegidos por `BIND_VOICE_INTERACTION`/`BIND_RECOGNITION_SERVICE`). Receivers, `FileProvider` e os serviços de primeiro plano não são exportados. O app não expõe API de rede própria, exceto o servidor loopback efêmero do login nativo (§7).
- **Login nativo (RFC 8252):** navegador do sistema + redirect loopback `http://127.0.0.1:<porta>/…` + PKCE S256 e `state` de 256 bits, contra `auth/native/authorize` do gateway, que intermedeia OIDC, Nous Portal e senha (`data/remote/NativeLogin.kt`). Serviço em primeiro plano `specialUse` mantém o app vivo durante o login (`data/remote/LoginKeepAliveService.kt`).
- **Túnel SSH opcional** com JSch: encaminhamento de porta, arquivo `known_hosts` próprio, fingerprint `SHA256:` estilo OpenSSH e aceitação explícita de chave de host pendente (`data/tunnel/SshTunnelManager.kt`, `KnownHosts.kt`, `SshTunnelController.kt`).
- **mTLS e CA próprias:** certificados de cliente por origem via Android KeyChain (a chave fica no KeyChain), trust manager por origem, restrições de CA (`data/remote/ClientCertificates.kt`, `ClientCertificateKeyManager.kt`, `OriginCaTrustManager.kt`, `ServerCaRestrictions.kt`, `CertificateSocketFactory.kt`). Cabeçalhos customizados por servidor (ex.: Cloudflare Access) em `data/remote/ServerHeaders.kt` [NÃO-VERIFICADO] em detalhe.
- **Subagentes:** o app lista, acompanha e controla subagentes do gateway (`subagent.*` em `data/ws/WsMethods.kt`; `data/ws/SubagentRepository.kt`, `SubagentRosterDecoder.kt`, `data/ws/contract/SubagentControl.kt`, `SubagentTailParams.kt`). A orquestração em si é do servidor; o app é cliente.

## 6. Estado, persistência e memória

- **Room:** `HermesDatabase` com uma única entidade, `ChatMessageEntity`, `version = 11` (`data/local/HermesDatabase.kt`); 11 esquemas exportados em `app/schemas/com.m57.hermescontrol.data.local.HermesDatabase/1.json` a `11.json` (medido); `schemaDirectory` em `app/build.gradle.kts`.
- **Segredos/credenciais:** `EncryptedSharedPreferences` arquivo `hermes_secure_prefs`, chaves cifradas com AES256-SIV e valores com AES256-GCM, chave mestra `MasterKeys.AES256_GCM_SPEC` (`data/local/AuthManager.kt` linhas 53 e 214-221; migração em `data/config/ServerStoreMigration.kt`). Cookies persistidos cifrados (`data/remote/EncryptedCookieStore.kt`, `PersistentCookieJar.kt`).
- **Caches:** `SwrCache` em memória (stale-while-revalidate, TTL e capacidade limitada, sincronizado) (`data/local/SwrCache.kt`); caches de lista de sessões e de analytics (`data/local/SessionListCacheStore.kt`, `AnalyticsCacheStore.kt`); uso de slash commands (`SlashUsageStore.kt`); preferências de Kanban (`KanbanPreferencesStore.kt`).
- **Perfis:** perfil de conexão local (URL + credenciais) separado do perfil Hermes do servidor (só doc: `AGENTS.md`, "Profiles"; classes `data/config/ConnectionProfile.kt`, `data/local/ProfileContext.kt`).
- **Anexos de imagem:** cópia preparada em `filesDir/chat-send/<id>/`, liberada após merge de histórico (só doc: `docs/image-attachment-diagnostics.md`; classes `ui/chat/ChatAttachmentStager.kt`, `ui/chat/ReconciledImages.kt` [NÃO-VERIFICADO] em detalhe).
- **Backup:** `android:allowBackup="false"` (`app/src/main/AndroidManifest.xml`).

## 7. Segurança, isolamento e permissões

- **Permissões declaradas** (`app/src/main/AndroidManifest.xml`): `INTERNET`, `ACCESS_LOCAL_NETWORK` (comentário: exigida no Android 17/API 37 para IPs de LAN), `ACCESS_NETWORK_STATE`, `POST_NOTIFICATIONS`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_REMOTE_MESSAGING`, `FOREGROUND_SERVICE_SPECIAL_USE`, `RECORD_AUDIO`, `USE_BIOMETRIC`, `REQUEST_INSTALL_PACKAGES`.
- **Tráfego em claro permitido também na release:** `network_security_config.xml` tem `<base-config cleartextTrafficPermitted="true" />` (`app/src/main/res/xml/network_security_config.xml`) e tanto `debug` quanto `release` definem `usesCleartextTraffic = "true"` e `ALLOW_CLEARTEXT = true` (`app/build.gradle.kts`). Declarado como intencional para LAN confiável (só doc: `AGENTS.md`, "Security Considerations"); o README recomenda HTTPS fora da rede local.
- **App lock e profile lock:** biometria (`USE_BIOMETRIC`), com `FLAG_SECURE` na janela quando o app lock está ativo (bloqueia captura de tela) e janelas privadas não focáveis/não tocáveis/seguras (`applock/AppLockController.kt` linhas 78-84, `applock/PrivateWindowVisibility.kt`; `profilelock/ProfileLock.kt`, `ProfileLockStore.kt`).
- **Logs:** a tag de diagnóstico de imagem `ChatImageDiag` só emite em `BuildConfig.DEBUG` (`ui/chat/ChatImageDiagnostics.kt` linhas 48 e 88); a lista do que ela omite (legendas, paths, tokens etc.) é (só doc: `docs/image-attachment-diagnostics.md`). Regra de manter `HttpLoggingInterceptor.Level.BODY` atrás de `DEBUG` (só doc: `AGENTS.md`) `[NÃO-VERIFICADO]` em `data/remote/ApiClient.kt`.
- **Tokens:** ticket de WebSocket renovado antes de conectar; 401/403 levam ao estado `AUTH_EXPIRED` (`data/ws/WsTransport.kt` linhas 262-281); autenticadores de refresh e re-login (`data/remote/TokenRefreshAuthenticator.kt`, `DashboardSessionTokenRefresher.kt`, `ChatReloginAuthenticator.kt`).
- **Material criptográfico versionado:** `app/debug.keystore` (keystore de debug estável, referenciado em `signingConfigs.debug` de `app/build.gradle.kts`) e fixtures TLS de teste em `app/src/test/resources/tls/` (`client-identities.p12`, `server-trust.p12`, `cross-signed-chain.pem`, `cross-signed-user-root.pem`). Conteúdo não reproduzido aqui. A assinatura de release não usa esse keystore (CI assina fora do Gradle, §8).
- **Telemetria:** nenhuma biblioteca de analytics/crash (firebase, crashlytics, sentry) em `gradle/libs.versions.toml` (grep, medido). As "analytics" do app são as do próprio agente (`api/analytics` em `HermesApiService.kt`). A checagem de atualização contata a API do GitHub (`data/update/AppUpdateChecker.kt`).
- **Testes sem armazenamento real:** regra de usar `TemporaryFolder` ou Room in-memory (só doc: `CONTRIBUTING.md` linha 138).

## 8. Observabilidade, testes, CI e maturidade

- **Testes:** 5133 anotações `@Test` em `app/src/test` + `app/src/androidTest` (medido por grep); 438 arquivos de teste JVM e 78 instrumentados (medido). Testes Python offline das ferramentas de CI: `.github/scripts/test_*.py` (5 arquivos). Nenhum teste foi executado nesta análise.
- **CI (9 workflows em `.github/workflows/`, medido):** `android.yml` (ktlint 1.8.0, guarda de cor, Android Lint, testes JVM, testes instrumentados em emulador API 34 via `reactivecircus/android-emulator-runner@v2`, compilação release, APK debug, job "CI Summary"), `android-main-smoke.yml` (APK release candidato retido `retention-days: 30`), `codeql.yml` (cron diário 03:30 UTC), `gateway-contract-sync.yml`, `merge-conflict-detector.yml`, `pr-template.yml`, `pr-template-recovery.yml`, `release.yml`, `stale.yml`. Dependabot para `gradle` e `github-actions` (`.github/dependabot.yml`).
- **Release:** job `sign-release` com `contents: read`, assina com `apksigner`/`zipalign` do build-tools 37.0.0 sem Gradle e confere o fingerprint em `vars.RELEASE_CERTIFICATE_SHA256` (variável de repositório, não segredo); job `publish` separado com `contents: write`, `id-token: write`, `attestations: write` e `actions/attest-build-provenance@v4` (`.github/workflows/release.yml` linhas 18-228). Verificação do APK por `.github/scripts/verify_release_apk.py`.
- **Estilo:** ktlint 1.8.0 e tarefa Gradle `checkColorLiterals` que falha o build com literais `Color(0x…)`/cores nomeadas fora dos caminhos permitidos (`app/build.gradle.kts` linhas 252-295).
- **Observabilidade no app:** streaming de logs do agente (`ui/logs/`, `api/logs`), saúde da conexão (`data/ws/ConnectionHealth.kt`), diagnóstico de imagem só em debug (§7).
- **Documentação:** `README.md` (134 linhas), `AGENTS.md` (377), `CONTRIBUTING.md` (184), `DESIGN.md` (201) (medido); `THEMES.md` em `app/src/main/java/com/m57/hermescontrol/theme/`; `docs/` com 25 screenshots, `docs/index.html`, `docs/testing/hosted-rooms.md`, `docs/testing/read-aloud.md`. Wiki externa (só doc).
- **Maturidade:** versão 3.8.0, numeração de PR acima de 1900, base de testes com LOC comparável à do código principal (≈142 mil vs ≈156 mil, medido).

## 9. Limitações e lacunas observadas

- Depende do dashboard/gateway Hermes rodando e alcançável; sem ele o app não tem função própria (`README.md`).
- Tráfego em claro habilitado inclusive na release (§7); a proteção fica a cargo do usuário (HTTPS, túnel SSH, mTLS).
- Alertas de cron podem agrupar execuções rápidas porque a API expõe só o último resultado de cada job (só doc: `README.md`).
- O diagnóstico de imagem não normaliza payloads multipart antigos ("Mode A" da issue #1459) e os hashes de correlação "are correlation aids, not cryptographic anonymization" (só doc: `docs/image-attachment-diagnostics.md`).
- Hosted rooms exigem protocolo versão 2 anunciado pelo gateway; sem driver ficam somente leitura (só doc: `docs/testing/hosted-rooms.md`).
- A sincronização do contrato depende de um PAT dedicado (`gateway-contract-sync.yml`); releases já existentes, inclusive drafts, exigem recuperação manual (só doc: `AGENTS.md`).
- Só Android: não há `.swift` nem outra plataforma no repositório (contagem de extensões, medido).
- Divergências documentação × código: `AGENTS.md` cita 31 pacotes de funcionalidade e um pacote `process`; o código tem 32 + `common` e não tem `ui/process` (§3).

## 10. Lentes executadas e skips

- **Lente executada:** só a de repositório (leitura estática com Read/Grep/`git ls-files`/`wc`/`sed`/`ls`). Nenhum código, build, teste, Gradle ou script do alvo foi executado. Lentes REA (binário/APK/runtime) e mimic (tráfego real contra um gateway) não executadas: fora do escopo pedido e exigiriam rodar o alvo e um servidor Hermes.
- **Delegação:** a leitura foi feita diretamente, sem subagentes, conforme o brief.
- **Ponto de partida:** rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/hermes-mobile.md` (zylos-next), não conferido. Das ~70 afirmações dele, **7 foram corrigidas ou removidas** e **6 lacunas `[NÃO CONSTA NO RESUMO]` foram preenchidas**; o restante foi confirmado no código ou marcado (só doc). Exemplos:
  1. "Credenciais: EncryptedSharedPreferences (AES256-GCM)": só os valores usam AES256-GCM; as chaves usam AES256-SIV (`data/local/AuthManager.kt`).
  2. "Token login, túneis SSH, Cloudflare Access e mTLS documentados na wiki": não é só doc; túnel SSH (JSch, `data/tunnel/`), mTLS via KeyChain (`data/remote/ClientCertificates.kt`) e login nativo PKCE (`data/remote/NativeLogin.kt`) estão implementados.
  3. "Captura segura: inferência pela nomenclatura do screenshot": confirmado no código, e condicional: `FLAG_SECURE` só com app lock ativo (`applock/AppLockController.kt`).
  4. "Rascunhos de chat e travas de app/perfil (documentados na wiki)": implementados em `data/local/ComposerDraftStore.kt`, `applock/`, `profilelock/`.
  5. A seção "10. Multiagente, celular/remoto…" do rascunho não segue o formato pedido; o conteúdo foi redistribuído (§2, §5) e a seção 10 virou esta.
  6. Fonte inexistente "árvore do repositório" trocada por `git ls-files` medido; o financiamento omitia o GitHub Sponsors de `.github/FUNDING.yml`; o rascunho não dizia que o `RELEASE_CERTIFICATE_SHA256` é variável (`vars.`), não segredo.
  7. Lacunas preenchidas: permissões Android, APIs/superfícies expostas pelo app (share target, tile, assistente), multiagente (cliente de `subagent.*`), outras plataformas (só Android), caches (SwrCache e afins), telemetria (nenhuma lib de analytics/crash).
- Acrescentado o que o rascunho não tinha: ticket de WebSocket e política de backoff, 89 descritores RPC por família, 183+36 endpoints REST, assistente de voz do sistema, autoatualização via GitHub, build reproduzível F-Droid/GitHub, tráfego em claro também na release, `allowBackup=false`, keystore de debug e fixtures TLS versionados.

## Funcionalidades marcantes

- **RPC tipado contra contrato OpenRPC do servidor, com sincronização diária e catraca de chamadas cruas:** 89 descritores `RpcMethod<P, R>` checados contra o snapshot do upstream (`app/src/main/java/com/m57/hermescontrol/data/ws/contract/RpcMethod.kt`, `app/src/test/java/com/m57/hermescontrol/data/ws/GatewayContractTest.kt`, `RawRpcParamsRatchetTest.kt`, `.github/workflows/gateway-contract-sync.yml`).
- **Login nativo RFC 8252 com PKCE S256 e servidor loopback efêmero em `127.0.0.1`**, intermediando OIDC/Nous Portal/senha e convertendo o resultado em cookies de sessão (`app/src/main/java/com/m57/hermescontrol/data/remote/NativeLogin.kt`, `LoginKeepAliveService.kt`).
- **Conectividade avançada embutida no cliente:** túnel SSH com `known_hosts` próprio e confirmação de fingerprint, mTLS por origem via Android KeyChain, CA por origem (`app/src/main/java/com/m57/hermescontrol/data/tunnel/`, `data/remote/ClientCertificates.kt`, `data/remote/OriginCaTrustManager.kt`).
- **Reconexão de WebSocket ciente de "servidor subindo":** jitter 1-30 s, mas teto fixo de 3 s quando o endpoint de ticket responde 5xx (`app/src/main/java/com/m57/hermescontrol/data/ws/ReconnectPolicy.kt`).
- **App como assistente digital do Android, alvo de compartilhamento e tile de Configurações Rápidas** (`app/src/main/java/com/m57/hermescontrol/assistant/AssistantService.kt`, `share/ShareTargetActivity.kt`, `tile/NewChatTileService.kt`, `app/src/main/AndroidManifest.xml`).
- **Pipeline de release com separação de privilégios:** assinatura sem Gradle em job somente-leitura, verificação de fingerprint, atestação de proveniência em job separado (`.github/workflows/release.yml`, `.github/scripts/verify_release_apk.py`).
- **Build reproduzível entre F-Droid e GitHub:** SHA com prefixo fixo e version-control-info esvaziado (`app/build.gradle.kts`).
- **Guarda de cores no build:** tarefa `checkColorLiterals` bloqueia literais de cor fora do tema (`app/build.gradle.kts`).
