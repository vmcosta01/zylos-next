# RB-zylos-desktop-app: App Desktop Tauri v2 (F19)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F19 — App desktop completo (PRs #59, #67, #68, #70, #72, #75; 36 de 42 tarefas)
**Componentes:** `apps/zylos-desktop/src-tauri` (crate `zylos-desktop-app`, binário instalado `zylos-desktop`), `apps/zylos-desktop/e2e` (crate `zylos-desktop-e2e`), cockpit Leptos (`apps/zylos-cockpit`, única interface), gateway embutido (`zylos-gateway` como sidecar)
**Playbook Relacionado:** [`deploy-release.md`](../arquivo/operacao/playbooks/deploy-release.md)
**POPs Relacionados:** [`pop-desktop-atualizacao.md`](../playbooks/pop-desktop-atualizacao.md), [`pop-desktop-controle-computador-emergencia.md`](../playbooks/pop-desktop-controle-computador-emergencia.md)
**SOAR:** [`soar-computer-control-breach.md`](../docs/soar/soar-computer-control-breach.md) [VERIFICAR: escrito para o Computer View/VNC, não para o 19.G]
**Plano:** [PLANO-100 §F19](../docs/PLANO-100.md#f19-app-desktop-completo-15-a-20-dias) · **Status:** [TRACKRECORD §F19](../docs/TRACKRECORD.md#f19--app-desktop-completo)

> Substitui, para o app atual, [`zylos-desktop.md`](rb-zylos-desktop-app.md) e [`zylos-desktop-fase8.md`](rb-zylos-desktop-app.md)
> (descrevem a interface SolidJS e o crate `crates/zylos-desktop`, removidos no 19.A1, #59).
> Build de instaladores: [`desktop-installer-build.md`](./desktop-installer-build.md) e `apps/zylos-desktop/README.md`.

---

## 1. Visão Geral

O desktop é uma casca **Tauri v2** em volta do cockpit Leptos. Sem Node no build nem em execução (cockpit via `trunk`, app via `cargo tauri`). O que o app soma ao cockpit:

| Bloco | O que faz |
|---|---|
| **A — Partida** | Sobe o `zylos-gateway` embutido em `127.0.0.1:<porta livre a partir de 3917>`, espera a saúde (20 s), reinicia em 1/2/4/8/30 s se cair, avisa após 3 quedas; instância única; fechar a janela esconde na bandeja; tela de erro com "Tentar de novo" |
| **B — Integração** | Bandeja com contador de aprovações; notificações com Aprovar/Negar/Ver (alto risco só Ver/Negar); links `zylos://` (lista fechada); pergunta rápida (`CmdOrCtrl+Shift+Space`); anexos; pasta de trabalho por bot; **chaves no cofre do sistema**; iniciar com o sistema |
| **C — Configuração** | Assistente inicial, Preferências, importar configuração existente, mover a pasta de dados |
| **D — Segurança** | CSP real, capabilities mínimas por janela, **token local por partida** (`ZYLOS_TOKEN_PROCESSO`) |
| **E — Distribuição** | **Atualizador assinado** (minisign), cópia dos bancos antes de versão nova, **diagnóstico** mascarado, **logs** diários, instalador NSIS por usuário, AppImage/.deb, Windows ARM64 |
| **F — Testes** | Job `desktop` no CI (Linux, Windows, macOS para clippy/testes) e E2E do app instalado (`desktop-e2e.yml`, x64 e arm64), compilado com menos otimização que o produto; aos domingos, ou à mão com `completa`, com a otimização inteira |
| **G — Controle do computador** | Ferramentas `computador.*`, **desligado por padrão**, com aprovação, barra visível e parada por `Esc` |

### 1.1 Onde ficam as coisas (`<dados>`)

`<dados>` = `%APPDATA%\Zylos` (Windows), `~/Library/Application Support/Zylos` (macOS), `~/.local/share/Zylos` (Linux), ou `ZYLOS_DESKTOP_DADOS`. Se os dados foram movidos (Preferências → "Mover dados…"), a pasta padrão guarda só `pasta-de-dados.txt` com o endereço novo.

| Caminho | Conteúdo |
|---|---|
| `<dados>/desktop.json` | Configuração do desktop (porta, gateway remoto, notificações, atalho, **nomes** das chaves no cofre, pastas ligadas, SearXNG, atualizações, `controle_computador`) |
| `<dados>/data/` | Bancos do gateway embutido (diretório de trabalho e `ZYLOS_DADOS` dele; ex.: `data/approvals.db`) |
| `<dados>/logs/` | `desktop-AAAA-MM-DD.log`, `gateway-AAAA-MM-DD.log` (UTC; `.1.log`, `.2.log` a cada 10 MB; apagados com 7 dias) |
| `<dados>/backups/antes-de-<versão>-<unix>/` | Cópia de `data/` antes da primeira partida de uma versão nova (ficam as 3 mais novas) |
| `<dados>/versao-do-gateway` | Versão do gateway que subiu da última vez |
| `<dados>/diagnosticos/` | Zips gerados por "Gerar diagnóstico" |
| `<dados>/computador/<execução>/` | Prints de cada ação do controle do computador |

Instalação Windows (NSIS): por usuário, sem administrador, em `%LOCALAPPDATA%\Zylos`.

---

## 2. Nível Senior

### 2.1 Decisões

| Decisão | Racional | Alternativa rejeitada |
|---|---|---|
| Cockpit Leptos como única interface (19.A1) | Uma UI só para navegador e desktop; regra "tudo em Rust" | Manter o protótipo SolidJS |
| Token de 32 bytes novo a cada partida, só o app fala com o gateway embutido (19.D3) | Outro processo da máquina não comanda o agente; `ZYLOS_AUTH_SECRET` herdado é tirado do filho | Gateway aberto no loopback |
| Capabilities por janela; a pergunta rápida não alcança `guardar_chave`, `ligar_pasta` etc. (19.D2) | Menor privilégio no WebView | `core:default` em tudo |
| Chaves no cofre do SO; `desktop.json` só com nomes (19.B9) | Nada de `.env` em texto | Arquivo de chaves |
| Atualização só com assinatura minisign que bate com a chave pública do `tauri.conf.json` (19.E1) | Pacote adulterado é recusado ("The signature verification failed") | Atualizar por HTTPS sem assinatura |
| Backup dos bancos antes de versão nova e restauração automática após 3 partidas ruins (19.E2) | Migração ruim não perde dados | Confiar só na migração |
| Diagnóstico só gera o zip e abre a pasta; nada é enviado (19.E3) | Sem telemetria ("O Zylos não envia telemetria") | Upload automático |
| Controle do computador desligado de fábrica, por bot e por app, títulos bloqueados (senha, bancos, Pix), nunca janelas do próprio Zylos, nunca digita em login (19.G3) | O agente não pode aprovar o próprio pedido nem tocar credenciais | Liberar a área de trabalho inteira |
| Assinatura de código no Windows fora (19.D4 ➖) | Decisão do Victor (2026-11-29): uso pessoal, aviso do Windows aceito | Certificado pago |

### 2.2 Limites e pendências conhecidas (TRACKRECORD)

- 19.A3 🟡: falta `POST /sistema/encerrar` (F18.7); hoje o encerramento é SIGINT/Ctrl+C e morte após 10 s.
- 19.A4 🟡: falta o `~/.zylos/gateway.json` escrito pelo serviço (F20).
- 19.B7 🟡: soltar nativo no WebView2/WebKitGTK e pasta grande como coleção (F22).
- 19.B8 🟡: diálogo nativo de pasta no Windows a conferir.
- 19.D5 🟡: macOS assinado e notarizado (falta conta Apple Developer).
- 19.E1: **pendência do Victor** — salvar a chave privada como segredo `TAURI_SIGNING_PRIVATE_KEY`; sem ela os pacotes saem sem atualização automática.
- Aceites do F19 ainda desmarcados (Windows limpo ponta a ponta, instalador assinado etc.).

### 2.3 Medidas (19.F5, Windows)

Instalador 25,2 MB (x64) / 21,2 MB (arm64); chat utilizável 0,9–2,4 s após abrir; memória privada 159–164 MB parado.

---

## 3. Nível Pleno

### 3.1 Build e testes

```bash
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
rustup target add wasm32-unknown-unknown

cargo build -p zylos-gateway                  # o desktop acha o gateway ao lado do próprio binário
cd apps/zylos-desktop/src-tauri
cargo tauri dev                               # trunk serve + app

cargo test -p zylos-desktop-app --features teste
cargo clippy -p zylos-desktop-app --features teste --all-targets -- -D warnings
```

Linux precisa de `libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev`. Pacotes de release: `.github/workflows/release.yml` (sidecar copiado como `binaries/zylos-gateway-<triple>`). E2E do app instalado: `.github/workflows/desktop-e2e.yml`.

### 3.2 Variáveis de ambiente do desktop

| Variável | Efeito |
|---|---|
| `ZYLOS_DESKTOP_DADOS` | Troca a pasta de dados (testes) |
| `ZYLOS_DESKTOP_GATEWAY_URL` | Usa um gateway já aberto (desenvolvimento) em vez do embutido |
| `ZYLOS_GATEWAY_BIN` | Caminho do binário do gateway (padrão: ao lado do executável) |
| `ZYLOS_ATUALIZACAO_URL` | Troca o endereço do `latest.json` e liga o atualizador mesmo em dev/.deb (auditoria e testes) |
| `ZYLOS_DESKTOP_PORTA_DEPURACAO` | Abre a porta de depuração da WebView2 (só para o E2E; sem ela nada muda) |

Variáveis que o desktop **passa** ao gateway embutido: `ZYLOS_LISTEN`, `ZYLOS_EMBEDDED=1`, `ZYLOS_DADOS`, `ZYLOS_COCKPIT_DIR=""`, `ZYLOS_SHUTDOWN_TIMEOUT_SECS=2`, `ZYLOS_TOKEN_PROCESSO`, as chaves do cofre, `ZYLOS_PASTAS_APROVADAS`, `ZYLOS_SEARXNG_URL` e, só com o controle do computador ligado, `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN`.

### 3.3 Operações pela interface

| Tarefa | Onde |
|---|---|
| Atualizar | Preferências → Atualizações: canal (estável/beta), "Procurar agora", "Reiniciar agora". Procura sozinha 30 s após abrir e a cada 6 h (`procurar_atualizacoes`). Desligado no `.deb` e em dev. POP: [`pop-desktop-atualizacao.md`](../playbooks/pop-desktop-atualizacao.md) |
| Diagnóstico | Preferências → Ajuda → "Gerar diagnóstico": `.zip` em `<dados>/diagnosticos/` com `resumo.json`, `desktop.log`, `gateway.log` (últimas 2.000 linhas) e `desktop.json` sem o token do remoto. Tudo mascarado (valores do cofre, tokens, detector do F14, hex ≥ 40) |
| Logs | Aba Logs → painel "Logs do app" (desktop e gateway, mais novas primeiro) ou Preferências → "Abrir os logs" |
| Cofre | Preferências → "Chaves no cofre do sistema" (guardar/apagar; o valor nunca volta à tela). Importar o `.env` do Hermes: assistente inicial, passo "Neste computador" |
| Controle do computador | Preferências → "Controle do computador": "Ligar o controle do computador (reinicia o gateway)", "Liberar apps para este bot", títulos bloqueados. O bot também precisa de `computador.*` em `[ferramentas] permitidas` no `bot.toml`. Emergência: [`pop-desktop-controle-computador-emergencia.md`](../playbooks/pop-desktop-controle-computador-emergencia.md) |
| Mover dados | Preferências → "Mover dados…" (para o gateway, copia, confere arquivos e bytes, reabre; cópia que falha é desfeita) |
| Gateway remoto/existente | Preferências → Gateway (URL e token; o token não volta à tela) |

### 3.4 Controle do computador (19.G1–G3) em resumo

- Ferramentas de tela: `computador.listar_janelas`, `ler_elementos`, `ler_texto`, `arrumar_janelas`, `focar_janela`, `capturar_tela`, `clicar`, `rolar`, `arrastar`, `digitar`, `tecla`, `copiar`, `colar`, `abrir_programa`, `abrir_site` (F88). Ferramentas de arquivo: `pastas_liberadas`, `listar_pasta`, `procurar_arquivo`, `ler_arquivo`, `trazer_arquivo`, `escrever_arquivo`, `editar_arquivo`, `mover_arquivo`, `renomear_arquivos`, `quem_usa_arquivo`, `apagar_arquivo`. A lista com os argumentos está em [`docs/ferramentas.md`](../docs/ferramentas.md). Só existem quando o gateway recebe `ZYLOS_COMPUTADOR_URL` (só `http://127.0.0.1`) e `ZYLOS_COMPUTADOR_TOKEN` (≥ 16 caracteres) — o desktop só passa com o controle ligado.
- Todas pedem aprovação por padrão. Mouse, teclado e tela: um sim vale para a mesma ferramenta até o fim da execução. Programa e leitura de arquivo: um sim por nome ou caminho. Site, criar, editar, mover, renomear e apagar: um sim por chamada; apagar pede sempre, mesmo que o `bot.toml` dispense. Cada ação de tela gera um print em `<dados>/computador/<execução>/` que vai para o rastro.
- Modo assistido: barra "o agente está controlando o computador" sempre na frente enquanto houve ação nos últimos 20 s; **`Esc` global ou botão "Parar"** param todas as sessões, recusam as próximas ações daquela execução e cancelam a execução no gateway (`POST /api/v1/execucoes/:id/cancelar`).
- Regras: `apps_por_bot` (bot sem lista não usa o computador), `titulos_bloqueados` (padrão: senhas, gerenciadores de senha, bancos, Pix), nunca digitar em campo de senha nem em tela de login/2FA, nunca as janelas do Zylos.
- Pastas do PC (F88): em Preferências, "Liberar pasta" por bot, só leitura ou com escrita. Pastas do Windows, credenciais e arquivos com nome de senha ficam fora mesmo dentro de uma pasta liberada. Nada é sobrescrito; apagar vai para a Lixeira.
- "Computador inteiro" (F88), por bot e desligado de fábrica: vale qualquer programa e as pastas do disco, menos o que está bloqueado acima. Terminais, ferramentas de administração e gerenciadores de senha só entram com o nome escrito na lista do bot. Nesse modo o bot não digita nem cola no Explorador de Arquivos, porque a barra de endereço dele roda comandos.
- Itens do plano explicados nesta seção (F88): 88.1 (rolar e arrastar), 88.2 (abrir programa e site), 88.3 (copiar e colar), 88.4 (as ferramentas para os bots, com aprovação por tipo de ação), 88.5 (várias pastas do PC), 88.6 (mover e mandar para a Lixeira) e 88.7 (modo computador inteiro).

### 3.5 Troubleshooting

| Sintoma | Causa | Ação |
|---|---|---|
| Tela de erro de partida | Gateway não subiu em 3 tentativas | Ler o fim do log na própria tela; "Tentar de novo"; "Abrir pasta de logs"; gerar diagnóstico |
| Tela de erro diz qual versão rodava antes | Versão nova não sobe; os bancos voltaram da cópia (19.E2) | [`pop-desktop-atualizacao.md`](../playbooks/pop-desktop-atualizacao.md) § Rollback |
| `curl` no gateway do desktop dá 401 | Token por partida (19.D3) — esperado | Usar a interface; para scripts, rodar um gateway próprio |
| "The signature verification failed" na atualização | Pacote não assinado pela chave do app | Não instalar; conferir o release |
| Atualizador não aparece | `.deb`, versão de desenvolvimento, ou release sem `latest.json` (segredo de assinatura ausente) | Atualizar pelo gerenciador de pacotes ou baixar o instalador |
| Provedor diz "Chave de API faltando" (424) | Nome da chave não está em `chaves_no_cofre` ou o valor sumiu do cofre | Preferências → Chaves no cofre: guardar de novo |
| Linux: Secret Service falha na primeira vez | Chaveiro sem a coleção `login` | Criar/destravar o chaveiro e repetir |
| Diagnóstico trava em "Gerando…" | (corrigido no #68: cofre lido fora do runtime async) | Se voltar, registrar com o log |
| Ferramentas `computador.*` não aparecem | Controle desligado, bot sem app liberado ou sem `computador.*` no `bot.toml` | Ver §3.4 |
| `computador.*` recusada com 403 | Regra (título bloqueado, app não liberado, campo de senha, janela do Zylos) ou execução parada pelo `Esc` | Esperado |
| Gateway ficou rodando após sair | Bug de encerramento | Registrar; no Windows o Job Object deve matar o filho |

---

## 4. Nível Júnior

### 4.1 Instalar no Windows (5 min)
1. Rodar o instalador NSIS do release (não pede administrador; o Windows pode avisar que o app não é assinado — 19.D4).
2. Abrir "Zylos" pelo menu Iniciar. **Esperado:** o assistente inicial abre sozinho na primeira vez.
3. Instalação silenciosa (TI): `<instalador>.exe /S` instala em `%LOCALAPPDATA%\Zylos`.

### 4.2 Gerar um diagnóstico para pedir ajuda (2 min)
1. Preferências → Ajuda → "Gerar diagnóstico".
2. **Esperado:** abre a pasta `<dados>\diagnosticos\` com um `.zip`.
3. Antes de enviar a alguém, abra o zip e confira que não há chave nem token (devem aparecer como `••••`).

### 4.3 Ver os logs (1 min)
Aba Logs → "Logs do app". Ou abrir `%APPDATA%\Zylos\logs\` e o arquivo `gateway-<data de hoje em UTC>.log`.

### 4.4 Parar o agente que está usando o mouse e o teclado (segundos)
Apertar **`Esc`** ou o botão **"Parar"** da barra no topo. Detalhes e o desligamento completo: [`pop-desktop-controle-computador-emergencia.md`](../playbooks/pop-desktop-controle-computador-emergencia.md).

### 4.5 Quando escalar

| Situação | Para quem |
|---|---|
| Agente agiu fora dos apps liberados ou numa janela de senha/banco | Tech Lead (segurança), imediatamente — POP de emergência |
| Atualização recusada por assinatura | Tech Lead (release) |
| Dados sumiram após atualizar | Pleno — POP de atualização § Rollback |
| App não abre depois de "Tentar de novo" | Pleno, com o zip do diagnóstico |

---

## 5. Referências Cruzadas

- Código: `apps/zylos-desktop/src-tauri/src/{gateway,config,atualizacao,backup_gateway,diagnostico,logs,segredos,mover,notificacoes,bandeja,deep_link,pastas}.rs`, `apps/zylos-desktop/src-tauri/src/computador/{mod,regras,maquina}.rs`, `crates/zylos-ferramentas/src/computador.rs`, `apps/zylos-gateway/src/token_processo.rs`
- Configuração: `apps/zylos-desktop/src-tauri/tauri.conf.json`, `capabilities/principal.json`, `capabilities/rapida.json`, `apps/zylos-desktop/README.md`
- Plano: [PLANO-100 §F19](../docs/PLANO-100.md#f19-app-desktop-completo-15-a-20-dias) (Bloco G: "controle do computador pelo agente") · Status: [TRACKRECORD §F19](../docs/TRACKRECORD.md#f19--app-desktop-completo)
- POPs: [`pop-desktop-atualizacao.md`](../playbooks/pop-desktop-atualizacao.md), [`pop-desktop-controle-computador-emergencia.md`](../playbooks/pop-desktop-controle-computador-emergencia.md)
- Relacionados: [`rb-zylos-aprovacao-unica.md`](./rb-zylos-aprovacao-unica.md) (aprovações na bandeja e notificações), [`rb-zylos-governanca-agente.md`](./rb-zylos-governanca-agente.md) (detector usado no mascaramento), [`rb-zylos-executores-codigo.md`](./rb-zylos-executores-codigo.md) (executores no assistente)

## Complemento de 2026-12-25: app desktop: instalar, bandeja, atalhos, atualização

### Como usar (passo a passo simples)

1. Instale o app desktop pelo instalador do release. No Windows, o instalador NSIS não pedeadministrador e instala em `%LOCALAPPDATA%\Zylos`. No Linux, use o `.deb` ou o AppImage.
3. Para deixar o app na bandeja, feche a janela com o X. O app e o gateway continuam rodando. Para abrir de novo, clique com o botão esquerdo no ícone da bandeja.
4. Para sair de verdade, clique com o botão direito no ícone da bandeja e escolha "Sair", ou aperte `Ctrl+Q` com a janela aberta.
5. Para usar a pergunta rápida, aperte `CmdOrCtrl+Shift+Space`. Digite a pergunta e aperte Enter. Para esconder a janela, aperte `Esc` ou perca o foco dela.
6. Para ligar o app com o sistema, abra as Preferências e ative "Iniciar com o sistema". O app abre minimizado, só na bandeja.
7. Para atualizar, abra as Preferências e vá em Atualizações. Use "Procurar agora" e, se houver versão nova, "Reiniciar agora". No `.deb`, o atualizador fica desligado: atualize pelo gerenciador de pacotes.
8. Se a tela de erro de partida aparecer, leia a causa e o fim do log na própria tela. Clique em "Tentar de novo". Se continuar, clique em "Abrir pasta de logs" e gere um diagnóstico em Preferências → Ajuda → "Gerar diagnóstico".

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli status` | Mostra se o gateway e os subsistemas estão saudáveis |
| `zylos-cli servico estado` | Mostra se o serviço está instalado e rodando, e como está o gateway |
| `zylos-cli servico iniciar` | Inicia o serviço já instalado |
| `zylos-cli servico instalar` | Instala o zylos como serviço do sistema (no Windows, rode o terminal como administrador) |
| `zylos-cli servico parar` | Para o serviço |
| `zylos-cli servico remover` | Para e remove o serviço |
| `zylos-cli doutor` | Diagnóstico desta máquina: executores de código, agentes de código externos e a integridade dos bancos do zylos |
| `zylos-cli desinstalar` | Tira o zylos desta máquina: desliga o daemon depois da resposta em curso, tira só as entradas do zylos das configs de outros programas e, com `--apagar-dados`, apaga a pasta de dados se ela for prova |

| Variável | Efeito |
|---|---|
| `ZYLOS_DESKTOP_DADOS` | Troca a pasta de dados do app desktop |
| `ZYLOS_DESKTOP_GATEWAY_URL` | Usa um gateway já aberto em vez do embutido |
| `ZYLOS_GATEWAY_BIN` | Caminho do binário do gateway (padrão: ao lado do executável) |
| `ZYLOS_ATUALIZACAO_URL` | Troca o endereço do `latest.json` e liga o atualizador mesmo em dev ou `.deb` |
| `ZYLOS_DESKTOP_PORTA_DEPURACAO` | Abre a porta de depuração da WebView2 (só para o E2E; sem ela nada muda) |
| `ZYLOS_DADOS` | Pasta de dados do gateway embutido |
| `ZYLOS_TOKEN_PROCESSO` | Token de 32 bytes novo a cada partida, só o app e o cockpit dele conhecem |
| `ZYLOS_PASTAS_APROVADAS` | Pastas ligadas que o gateway confere antes de aceitar uma pasta fixa |
| `ZYLOS_EMBEDDED` | Marca o gateway como embutido no app desktop |
| `ZYLOS_LISTEN` | Endereço de escuta do gateway |
| `ZYLOS_SHUTDOWN_TIMEOUT_SECS` | Tempo de espera no encerramento limpo antes de matar o gateway |
| `ZYLOS_COCKPIT_DIR` | Pasta do cockpit servido pelo gateway |
| `ZYLOS_AUTH_SECRET` | Segredo herdado; o desktop tira do processo filho do gateway embutido |
| `ZYLOS_PRS_SEGREDO_JANELA` | Segredo da janela do app desktop |
| `ZYLOS_IMPORTAR_ENV` | Importa o `.env` do Hermes para o cofre do sistema |
| `ZYLOS_TESTE_COFRE_KEY` | Chave de teste do cofre do sistema |
| `ZYLOS_TRAVA_TELA` | Pasta da trava de tela usada pelos testes que abrem janela |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Tela de erro de partida | Gateway não subiu em 3 tentativas | Ler o fim do log na própria tela; clicar em "Tentar de novo"; clicar em "Abrir pasta de logs"; gerar diagnóstico |
| Tela de erro diz qual versão rodava antes | Versão nova não subiu; os bancos voltaram da cópia | Seguir o POP de atualização, seção Rollback |
| `curl` no gateway do desktop dá 401 | Token por partida (19.D3) — esperado | Usar a interface; para scripts, rodar um gateway próprio |
| "The signature verification failed" na atualização | Pacote não assinado pela chave do app | Não instalar; conferir o release |
| Atualizador não aparece | `.deb`, versão de desenvolvimento, ou release sem `latest.json` (segredo de assinatura ausente) | Atualizar pelo gerenciador de pacotes ou baixar o instalador |
| Provedor diz "Chave de API faltando" (424) | Nome da chave não está em `chaves_no_cofre` ou o valor sumiu do cofre | Preferências → Chaves no cofre: guardar de novo |
| Linux: Secret Service falha na primeira vez | Chaveiro sem a coleção `login` | Criar ou destrancar o chaveiro e repetir |
| Diagnóstico trava em "Gerando…" | (corrigido no #68: cofre lido fora do runtime async) | Se voltar, registrar com o log |
| Ferramentas `computador.*` não aparecem | Controle desligado, bot sem app liberado ou sem `computador.*` no `bot.toml` | Ver a seção de controle do computador |
| `computador.*` recusada com 403 | Regra (título bloqueado, app não liberado, campo de senha, janela do Zylos) ou execução parada pelo `Esc` | Esperado |
| Gateway ficou rodando após sair | Bug de encerramento | Registrar; no Windows o Job Object deve matar o filho |
| Segunda abertura abre outra janela | Instância única não pegou | Fechar uma das janelas e abrir de novo |
| Atalho da pergunta rápida não abre | Atalho vazio desliga; atalho inválido é recusado ao salvar | Conferir o atalho em Preferências |
| Notificação de alto risco não tem botão Aprovar | Alto risco só oferece Ver e Negar, nunca aprova sem abrir o cartão | Abrir "Ver detalhes" e ler antes de decidir |

### Limites e riscos

- O app desktop é pessoal e roda no PC da pessoa. O gateway embutido sobe só em `127.0.0.1`, numa porta livre a partir de 3917.
- O gateway embutido espera a saúde por 20 s e reinicia sozinho em 1, 2, 4, 8 e 30 s quando cai. Depois de 3 quedas seguidas, o app avisa na bandeja e com notificação.
- O encerramento pede o encerramento limpo e só mata o gateway depois de 10 s. No Windows, o processo nasce sem console e preso a um Job Object com `KILL_ON_JOB_CLOSE`. No Linux, usa `PR_SET_PDEATHSIG`.
- O token local é novo a cada partida. Outro programa da máquina ou uma página aberta no navegador não lê execuções nem aprova nada sem ele.
- O `.deb` não tem atualizador automático. O AppImage se atualiza sozinho (19.E1).
- A assinatura de código no Windows está fora (19.D4). O Windows pode avisar que o app não é assinado.
- A pergunta rápida é criada uma vez e só escondida, para a resposta que estava chegando continuar lá. Ela some ao perder o foco ou com `Esc`.
- O diagnóstico não envia nada sozinho. O app só abre a pasta com o arquivo para a pessoa decidir o que fazer.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real: 19.D5, 31.8, 47.9 e 79.8.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 19.A1 | Remover a interface SolidJS e apontar para o cockpit | `crates/zylos-desktop` apagado; `frontendDist = ../../zylos-cockpit/dist`, `beforeBuildCommand` = `trunk build --release` |
| 19.A3 | Ciclo de vida do sidecar | `apps/zylos-desktop/src-tauri/src/gateway.rs` |
| 19.A4 | Usar gateway já em execução | `apps/zylos-desktop/src-tauri/src/gateway.rs` |
| 19.A5 | Instância única | `tauri-plugin-single-instance` como primeiro plugin |
| 19.A6 | Estado da janela | `tauri-plugin-window-state`; fechar esconde (configurável `fechar_esconde`) |
| 19.A7 | Tela de erro de partida | `apps/zylos-cockpit/src/nativo.rs`: `PartidaDesktop` |
| 19.B1 | Bandeja de verdade | `apps/zylos-desktop/src-tauri/src/bandeja.rs` |
| 19.B2 | Ouvir o gateway | `apps/zylos-desktop/src-tauri/src/eventos.rs` |
| 19.B3 | Notificação de aprovação com ação | `apps/zylos-desktop/src-tauri/src/notificacoes.rs` |
| 19.B4 | Outras notificações | `apps/zylos-desktop/src-tauri/src/notificacoes.rs` |
| 19.B5 | Deep links | `apps/zylos-desktop/src-tauri/src/deep_link.rs` |
| 19.B6 | Pergunta rápida | `apps/zylos-desktop/src-tauri/src/atalhos.rs` |
| 19.B7 | Arrastar e soltar arquivos | `apps/zylos-cockpit/src/components/anexos.rs` |
| 19.B8 | Pasta de trabalho local | `apps/zylos-desktop/src-tauri/src/pastas.rs` |
| 19.B9 | Chaves no cofre do sistema | `apps/zylos-desktop/src-tauri/src/segredos.rs` |
| 19.B10 | Iniciar com o sistema | `apps/zylos-desktop/src-tauri/src/inicio.rs` |
| 19.B11 | Menu da aplicação e atalhos | `apps/zylos-cockpit/src/tabs.rs` |
| 19.C1 | Assistente inicial no cockpit | `apps/zylos-cockpit/src/components/assistente_inicial.rs` |
| 19.C2 | Preferências | `apps/zylos-cockpit/src/components/preferencias.rs` |
| 19.C3 | Importar configuração existente | `apps/zylos-desktop/src-tauri/src/importar.rs` |
| 19.D1 | CSP real | `tauri.conf.json` |
| 19.D2 | Capabilities mínimas | `apps/zylos-desktop/src-tauri/build.rs` |
| 19.D3 | Token local | `apps/zylos-gateway/src/token_processo.rs` |
| 19.D5 | macOS e Linux | `release.yml` (job `pacotes-linux`) |
| 19.E3 | Diagnóstico | `apps/zylos-desktop/src-tauri/src/diagnostico.rs` |
| 31.8 | Desktop: contador, link `zylos://projeto`, worktree por conversa | `crates/zylos-empresa/src/worktree.rs` |
| 46.6 | Desktop recupera a conversa depois de reiniciar | `apps/zylos-cockpit/src/components/resposta_pendente.rs` |
| 47.9 | Artefato instalável como app | `apps/zylos-desktop/src-tauri/src/apps_artefato.rs` |
| 59.10 | Trava de tela no PC | `xtask/src/trava_tela.rs` |
| 79.8 | Atualizar sem derrubar trabalho | `apps/zylos-desktop/src-tauri/src/andamento.rs` |

## Ver também

- [POP — Revogação de Tokens do Relay do Desktop (Procedimento Operacional Padrão)](../playbooks/pop-relay-token-revoke.md)
- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](rb-zylos-memoria-semantica.md)
- [RB-zylos-relogio-vigia: Vigia de travamento e testes com semente (F62.1 e F62.4)](rb-zylos-relogio-vigia.md)
