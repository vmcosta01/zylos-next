# Arquitetura — F29 Celular

**Versão:** 1.0 · **Data:** 2026-12-01 · Ver [PRD](./PRD.md), [SEGURANCA](./SEGURANCA.md), [DECISOES](./DECISOES.md).

## 1. Visão geral

```mermaid
flowchart LR
  subgraph PC["PC do Victor"]
    D["zylos-desktop (Tauri v2)<br/>cockpit Leptos"] -->|127.0.0.1 + token de processo| G
    G["zylos-gateway<br/>porta principal 127.0.0.1:3917"]
    PCel["porta do celular<br/>0.0.0.0:3918 TLS (desligada por padrão)"] --> G
    ADB["adb do PC"]
    G -- "mobile.* backend adb" --> ADB
  end
  subgraph CEL["Celular Android"]
    A["zylos-celular (Tauri v2 mobile)<br/>mesmo cockpit Leptos"]
    P["proxy local Rust<br/>127.0.0.1:porta aleatória"]
    K["plugin Kotlin<br/>ServicoAcessibilidade + ServicoPrimeiroPlano"]
    A -->|HTTP local| P
    P <-->|JNI / plugin Tauri| K
  end
  P == "HTTPS com certificado fixado (fingerprint do QR)<br/>Bearer zyl_cel_..." ==> PCel
  P == "WebSocket /api/v1/celular/canal<br/>(gateway pede ações, celular responde)" ==> PCel
  ADB -. "depuração por Wi-Fi (adb pair/connect)" .-> CEL
```

Três caminhos, todos opcionais e desligados por padrão:

1. **Celular → PC (app):** o app conversa, acompanha e aprova pela porta do celular.
2. **PC → celular pelo `adb` (sem cabo):** o gateway usa as `mobile.*` atuais sobre `adb` conectado por Wi-Fi.
3. **PC → celular pelo app (sem `adb`):** o gateway manda a ação pelo canal WebSocket do aparelho pareado; o plugin Kotlin executa com o serviço de acessibilidade.

## 2. Componentes

### 2.1 Gateway (`apps/zylos-gateway`)

| Módulo | Novo/alterado | Papel |
|---|---|---|
| `relay_api.rs` | alterado | Pareamento: o código guarda **quem** gerou (tenant, dono, papéis); o aparelho herda essa identidade. Token `zyl_cel_<id>_<segredo>` (só SHA-256 no banco). Limite de 10 tentativas erradas → pareamento fechado 5 min. Payload do QR ganha endereços e fingerprint |
| `celular/porta.rs` | novo | Segundo `TcpListener` com `rustls` (certificado `rcgen` guardado em `~/.zylos/celular/`), ligado por `ZYLOS_CELULAR=1` ou pela preferência do desktop. Monta o **mesmo** roteador do app com a camada `so_celular` na frente |
| `celular/acesso.rs` | novo | Camada `so_celular`: exige `Bearer zyl_cel_...` (ou `?access_token=` nas rotas de stream), valida no `RelayStore`, confere a **lista de rotas do celular**, põe a extensão `AparelhoPareado { claims, id }`. Única rota sem token: `POST /api/v1/celular/parear` (o código é o segredo) |
| `api_auth.rs` | alterado | Se há `AparelhoPareado`, usa as claims dele (nos dois modos, com e sem `ZYLOS_AUTH_SECRET`); decisões gravam autoria = `sub` de quem pareou e o aparelho vai na evidência |
| `celular/canal.rs` | novo | WebSocket `/api/v1/celular/canal`: o app pareado se registra como **executor de ações** (`hello {versao, capacidades}`), recebe `acao {id, tipo, args}`, responde `resultado {id, ok, dados}`; batimento a cada 15 s; o aparelho fica "online" no `RelayStore` |
| `celular/aparelhos.rs` | novo | Registro em memória dos canais online; implementa o `Aparelho` remoto usado pelas `mobile.*` |

**Lista de rotas do celular** (o resto dá 403 na porta do celular):
`GET /api/v1/health`, `GET /bots`, `POST /bots/:nome/perguntar|executar`, `GET|POST /threads*`, `GET /execucoes*`, `POST /execucoes/:id/(cancelar|decidir|responder)`, `GET /execucoes/:id/eventos`, `GET /aprovacoes*`, `POST /aprovacoes/:id/decidir`, `GET /eventos/painel`, `GET /api/v1/events`, `GET /celular/eu`, `GET /celular/canal` (WS). Ficam de fora de propósito: provedores, chaves, cofre, regras de aprovação, MCP, federação, controle do computador, pareamento de outros aparelhos, tudo que `IdentidadeAdmin` protege.

### 2.2 Ferramentas (`crates/zylos-ferramentas/src/mobile.rs`)

- Trait novo `Aparelho` (`dump_tela`, `tocar`, `digitar`, `deslizar`, `tecla`, `abrir`, `captura`, `info`) com duas implementações: `AparelhoAdb` (o código atual) e `AparelhoRemoto` (via `celular/aparelhos.rs`, injetado pelo gateway no `Contexto`). As `mobile.*` e o executor de fluxo YAML passam a falar com o trait.
- Escolha do aparelho: argumento `aparelho` (serial do `adb` ou `cel:<id>`), senão `ZYLOS_ADB_SERIAL`, senão o único disponível.
- `mobile.parear_wifi {endereco, codigo}` → `adb pair` + `adb connect`; `Efeito::Externo`, sempre com aprovação.
- **Aprovação:** `Perfil.precisa_aprovacao` vira função do alvo: aparelho real (`cel:*` ou serial que não começa com `emulator-`) → pede aprovação nas ações; emulador → como hoje.
- **Localização (Artemis):** `localizar(alvo)` combina árvore (texto, `content-desc`, id) → OCR do `zylos-vlm-ocr` na captura → coordenada. Cada `mobile.tocar|digitar` devolve `verificacao {tela_mudou, alvo_esperado_visto}`. Modo `cuidadoso` no bot (`[mobile] modo = "cuidadoso"`): depois de cada ação, uma segunda chamada ao modelo ("verificador") compara antes/depois e pode pedir para desfazer ou repetir.

### 2.3 App `apps/zylos-celular` (Tauri v2 mobile)

```
apps/zylos-celular/
  src-tauri/                 # Rust: lib com #[tauri::mobile_entry_point]
    src/lib.rs               # setup, comandos, estado
    src/pareamento.rs        # lê o QR (plugin barcode-scanner), POST /celular/parear, guarda token no keystore
    src/proxy.rs             # servidor HTTP local (axum) que serve o cockpit e repassa /api/v1 com TLS fixado
    src/canal.rs             # cliente WS do canal: recebe ações, chama o plugin, responde
    src/notificar.rs         # escuta /api/v1/events (aprovações) e dispara notificação local
    gen/android/             # gerado pelo `tauri android init`
  plugin-acessibilidade/     # plugin Tauri (Rust + Kotlin)
    src/lib.rs               # API Rust do plugin
    android/src/main/java/dev/zylos/celular/
      Plugin.kt              # ponte Tauri ↔ serviços
      ServicoAcessibilidade.kt  # árvore, gestos (dispatchGesture), texto, takeScreenshot (API 30+)
      ServicoPrimeiroPlano.kt   # mantém o processo vivo com notificação fixa + botão Parar
```

- **Interface:** o mesmo cockpit (`apps/zylos-cockpit`, `trunk build --features celular`), com um layout de celular: barra inferior com Conversar, Execuções, Aprovações, Celular. A WASM fala com `http://127.0.0.1:<porta>` do proxy local, igual ao desktop fala com o gateway, então o cockpit não precisa conhecer TLS nem fingerprint.
- **Por que proxy local e não fetch direto:** a WebView do Android não aceita certificado autoassinado fixado; o `reqwest` com `rustls` e verificador próprio aceita (fixa o SHA-256 do certificado lido no QR). O token também fica só no lado Rust (keystore do Android via plugin `stronghold`/`keystore`), nunca no JavaScript/WASM.
- **iOS:** mesmo app, sem o plugin de acessibilidade (`cfg(target_os = "android")`). Build de simulador no CI `macos-latest`.

### 2.4 Desktop (`apps/zylos-desktop`) e cockpit

- Preferências → **Celular**: "Permitir acesso do celular" (liga a porta 3918 e reinicia o gateway filho), mostra o QR, lista aparelhos (online/offline, última vez), revogar, "Deixar bots usarem este celular" por aparelho.
- O `phone_relay_panel.rs` passa a mostrar os estados reais e o aparelho online pelo canal.

## 3. Fluxos de dados

### 3.1 Pareamento
1. Desktop: `POST /relay/pair-code` (admin) → código + payload `zylos://parear?c=ABCD-EFGH&e=192.168.0.10:3918,100.101.1.2:3918&f=<sha256-hex do certificado>&n=<nome do PC>`.
2. Celular lê o QR, abre TLS para cada endereço até um responder com o certificado de fingerprint `f`.
3. `POST /api/v1/celular/parear {codigo, nome, plataforma}` → `{aparelho, token}` (uma vez). Token vai para o keystore.
4. App abre o canal WS e passa a mostrar o cockpit.

### 3.2 Aprovação pelo celular
Execução no PC pede aprovação → evento `ApprovalRequested` no barramento → `/api/v1/events` (SSE) → `notificar.rs` mostra a notificação → toque abre `Aprovações` → `POST /aprovacoes/:id/decidir` pelo proxy → `so_celular` → `exigir_auth` (claims do aparelho) → decisão grava autoria e `aparelho: dev-…` na evidência → a execução segue no PC.

### 3.3 Bot age no celular pelo app
Bot chama `mobile.tocar {aparelho:"cel:dev-1", texto:"Entrar"}` → governança (aprovação, porque é aparelho real) → `AparelhoRemoto` → canal WS → `canal.rs` no celular confere a chave local "Deixar o zylos controlar" e a lista de apps proibidos (app em primeiro plano) → plugin Kotlin executa → resultado com árvore nova e captura opcional → volta ao bot. Parar no celular → o canal responde `parado` a tudo até religar.

## 4. Armazenamento

| Onde | O quê |
|---|---|
| `data/relay.db` (gateway) | `relay_devices` (+ colunas `tenant`, `dono`, `papeis`, `online_em`, `controle_permitido`), `relay_pair_codes` (+ `tenant`, `dono`, `papeis`), `relay_tentativas` |
| `~/.zylos/celular/` | `cert.pem`, `chave.pem` (0600), fingerprint |
| Celular | token e fingerprint no keystore; preferências (chave de controle, apps proibidos) no armazenamento do app |

## 5. Decisões de API

- Paginação e filtros das rotas reaproveitadas não mudam.
- Versão do protocolo do canal: `hello.versao = 1`; gateway recusa versão desconhecida com `erro {codigo:"versao"}`.
- Configuração: `ZYLOS_CELULAR` (0/1), `ZYLOS_CELULAR_ENDERECO` (padrão `0.0.0.0:3918`), `ZYLOS_CELULAR_DIR` (padrão `~/.zylos/celular`). Documentadas no `.env.example`.

## 6. Deploy

- Gateway e desktop: como hoje (release do GitHub, atualizador).
- APK: job `celular-android` no `release.yml` gera APK assinado com uma chave de upload própria (segredo `ZYLOS_ANDROID_KEYSTORE`; sem segredo, APK de debug com aviso, como no desktop) e anexa ao release.
- CI: job `celular` (build Android x86_64 + E2E no emulador com `reactivecircus/android-emulator-runner`), job `celular-ios` (só build de simulador).
