# Zylos desktop

App desktop do zylos (F19 do [plano](../../docs/PLANO-100.md)): uma casca **Tauri v2** em volta do
**cockpit Leptos**, que é a única interface. Tudo o que o cockpit tem no navegador aparece aqui, e o
app soma o que só um programa instalado faz: subir o gateway sozinho, ficar na bandeja, abrir uma
instância só e lembrar a janela.

Não há Node nem no build nem em tempo de execução: o cockpit é compilado pelo `trunk` e o app pelo
`cargo tauri` (crate `tauri-cli`).

## Como funciona

```
zylos-desktop (Tauri)
 ├─ sobe zylos-gateway (sidecar) em 127.0.0.1:<porta livre a partir de 3917>
 │    · diretório de trabalho e ZYLOS_DADOS = pasta de dados do app
 │    · stdout/stderr → logs/gateway.log (gira a cada 10 MB) e memória (tela de erro)
 │    · espera GET /api/v1/health (20 s); cai → reinicia em 1, 2, 4, 8, 30 s; avisa após 3 quedas
 │    · Windows: sem console e num Job Object (KILL_ON_JOB_CLOSE); Linux: PR_SET_PDEATHSIG
 │    · sair: POST /api/v1/sistema/encerrar (quando existir, F18.7) ou Ctrl+C; mata após 10 s
 ├─ janela "principal" com o cockpit (frontendDist = ../../zylos-cockpit/dist)
 │    · window.__ZYLOS__ = { gateway, token, desktop: true, versao } injetado antes do cockpit
 │    · o cockpit fala HTTP + SSE direto com o gateway, como no navegador
 │    · enquanto o gateway sobe: "Iniciando o Zylos…"; se não sobe: tela de erro com a causa,
 │      o fim do log, "Tentar de novo" e "Abrir pasta de logs" (apps/zylos-cockpit/src/nativo.rs)
 └─ bandeja: abrir, pasta de dados, sair (Ctrl+Q); fechar a janela só esconde
```

Pasta de dados: `%APPDATA%\Zylos` (Windows), `~/Library/Application Support/Zylos` (macOS),
`~/.local/share/Zylos` (Linux). A configuração do desktop fica em `desktop.json` ali dentro.

**Gateway que já roda.** Se `~/.zylos/gateway.json` (`{"porta": 3000, "pid": 123}`, escrito pelo
serviço do F20) aponta para um gateway desta máquina que responde, o desktop usa esse e não sobe
outro. Para usar um gateway de outro computador, grave em `desktop.json`:

```json
{ "gateway_remoto": { "url": "https://gw.empresa.com", "token": "<token pessoal>" } }
```

Um gateway externo nunca é encerrado pelo desktop. Para desenvolvimento,
`ZYLOS_DESKTOP_GATEWAY_URL=http://127.0.0.1:3000` força o uso de um gateway já aberto.

## Desenvolver

Dependências no Linux: `libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev`.
No Windows, o WebView2 já vem no Windows 10/11.

```bash
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
rustup target add wasm32-unknown-unknown

cargo build -p zylos-gateway             # o desktop acha o gateway ao lado do próprio binário
cd apps/zylos-desktop/src-tauri
cargo tauri dev                          # trunk serve na 8080 + app apontando para ela
```

Testes (o ciclo de vida usa um gateway falso de verdade, `src/bin/gateway-falso.rs`):

```bash
cargo test -p zylos-desktop-app --features teste
cargo clippy -p zylos-desktop-app --features teste --all-targets -- -D warnings
```

## Empacotar

O `release.yml` compila o gateway, copia como `binaries/zylos-gateway-<triple>(.exe)` e roda
`cargo tauri build` com `externalBin`. O `beforeBuildCommand` compila o cockpit com `trunk build --release`.

Não mudar nunca:
- `identifier` = `dev.zylos.desktop` (muda a pasta de dados e o registro no sistema);
- `bundle.windows.wix.upgradeCode` = `c388fbd8-ff8a-4e12-8a0b-f599e2f11cdb` (trocar quebra a
  atualização do MSI: o Windows passa a instalar lado a lado).

Ícones: `cargo tauri icon icons/icon.svg -o icons` (depois apague `icons/android` e `icons/ios`).

## O que ainda vem (F19)

Bandeja com contador de aprovações e notificações com ação (B1 a B4), deep links `zylos://`,
pergunta rápida por atalho global e menu (B5, B6, B11), arquivos, pastas e cofre do sistema
(B7 a B10), assistente inicial e preferências (C1 a C3), CSP e capabilities mínimas (D1, D2),
atualizador assinado, diagnóstico e instalador (E1 a E8), E2E do app instalado (F2 a F5).
O andamento está em [docs/TRACKRECORD.md](../../docs/TRACKRECORD.md).
