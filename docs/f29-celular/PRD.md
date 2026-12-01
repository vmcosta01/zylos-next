# PRD — F29 Celular (app Android ligado ao desktop e bots no celular)

**Versão:** 1.0 · **Data:** 2026-12-01 · **Dono:** Victor Costa · **Fase:** F29 (nova, depois do F28)
**Decisão de escopo:** Victor escolheu em 2026-12-01 "Tudo, com exceção em Kotlin" (passos 1 a 4 da proposta).
**Documentos irmãos:** [ARQUITETURA](./ARQUITETURA.md) · [SEGURANCA](./SEGURANCA.md) · [APP_FLOW](./APP_FLOW.md) · [TESTES](./TESTES.md) · [PLANO](./PLANO.md) · [DECISOES](./DECISOES.md)

## 1. Visão e problema

O zylos roda no PC (desktop Tauri + gateway). Quando o Victor sai de perto do PC:

- uma execução para esperando aprovação e ninguém aprova (o bot fica parado horas);
- ele não consegue acompanhar nem conversar com os bots;
- os bots não conseguem agir no celular dele (abrir um app, conferir uma mensagem, preencher um formulário), a não ser com o celular no cabo USB do PC.

O F29 entrega um **app Android do zylos**, pareado com o desktop por QR code, que conversa, acompanha e aprova; e deixa os **bots usarem o celular** com governança (desligado por padrão, aprovação por ação, botão de parar), primeiro pelo PC sem cabo (depuração por Wi-Fi) e depois pelo próprio app, sem PC no meio da ação.

## 2. Usuário-alvo

**Victor Costa**, único usuário (uso pessoal, decisão de 2026-11-29). Usa Windows no PC (`C:\Users\Paulo\zylos-next`), celular Android. Hoje aprova tudo no cockpit do desktop; quando está fora, as execuções param. Quer o mesmo poder de governança do desktop (aprovação por hash, evidência, egress) no celular, sem depender de serviço de terceiros.

Não é alvo nesta versão: equipes, vários usuários por celular, lojas de apps.

## 3. Pesquisa (o que já existe e o que foi lido)

| Fonte | O que tem | Como o F29 usa |
|---|---|---|
| `crates/zylos-ferramentas/src/mobile.rs` (F11) | `mobile.*` sobre `adb`: tela (uiautomator), tocar, digitar, deslizar, tecla, abrir, captura, fluxo YAML; `zylos-cli mobile` na CI | Vira o motor comum. Ganha um segundo "aparelho" (o app pareado) além do `adb` |
| `apps/zylos-gateway/src/relay_api.rs` | Pareamento por código de 5 min + QR SVG, store SQLite só com hash; **o token emitido não autentica nada** | Base do pareamento. O token passa a valer, com escopo, e o QR passa a levar endereço e impressão digital do certificado |
| `apps/zylos-cockpit/src/components/phone_relay_panel.rs` | Painel que gera o QR, lista e revoga aparelhos | Reaproveitado no desktop; ganha estados e o "ligar o acesso do celular" |
| Cockpit PWA (`manifest.json`, `sw.js`, F12) | Leitura offline de execuções e rastros | O app Android carrega o mesmo cockpit (WASM) com layout de celular |
| `webrtc_relay.rs`, `remote_input.rs`, `computer_view_api.rs` | Ver e controlar a tela do PC por WebSocket, com concessão e travas | Fora do F29 no celular (ver Out of Scope); só a lição das travas (lease, lista de teclas, taxa) |
| Desktop F19 (G1–G3, #75) | Controle do computador pelo agente: desligado por padrão, aprovação, overlay, parar | Mesmo modelo de governança para o controle do celular |
| Fase 8 (`zylos-desktop::relay_server`, porta 9877, runbook `zylos-desktop-fase8.md`, POPs `pop-relay-token-revoke`/`pop-relay-emergency-stop`) | Relay celular→desktop só em tipos; apagado no F19 lote 1 com a nota "fica para o F25 sobre o `relay_api.rs`" | Não é ressuscitado; os POPs são reescritos para o desenho novo |
| `crates/zylos-mobile` | Servidor MCP antigo (fase 3) para "apps mobile": `send_message`, anexos, SSE. **Órfão** (nenhum app depende dele) | Não serve ao app novo (o gateway já é servidor MCP no F27). Vai para a lista de arquivamento do F24 |
| PLANO-100 25.3 | "PWA + QR, aprovar pelo celular" | Absorvido e ampliado pelo F29 (25.3 passa a apontar para o F29) |
| google/artemis (Apache-2.0, Python, só Android) | ADB + serviço de acessibilidade no aparelho; árvore + OCR + visão, coordenada como último recurso; modo Flash (laço único) e Pro (planejador, operador, verificador, rede de segurança); 99% declarado no AndroidWorld | Ideias reimplementadas em Rust (regra do Victor). Pode ser ligado como servidor MCP externo opcional. Benchmark comparativo (script do concorrente é exceção (c) da regra) |
| Tauri v2 mobile | Android e iOS a partir do mesmo projeto; plugins com código nativo em Kotlin/Swift | App `apps/zylos-celular`. O Kotlin entra só no plugin de acessibilidade e no serviço em primeiro plano |

## 4. Funcionalidades core

1. **Parear** o celular com o desktop lendo um QR code (ou digitando o código), sem conta em serviço de terceiros.
2. **Conversar** com os bots, **acompanhar** execuções ao vivo e **aprovar ou recusar** pedidos, com a mesma regra de autoria e evidência do desktop.
3. **Notificar** pedidos de aprovação no celular enquanto o app está pareado (serviço em primeiro plano, sem Firebase).
4. **Bots no celular pelo PC sem cabo:** parear o `adb` do PC com o celular pela depuração por Wi-Fi do Android 11+, uma vez por aparelho.
5. **Bots no celular pelo próprio app (sem PC no meio):** o app executa as ações `mobile.*` pedidas pelo gateway, por um serviço de acessibilidade em Kotlin.
6. **Governança do controle do celular:** desligado por padrão nos dois lados (bot e celular), aprovação por ação num aparelho real, botão **Parar** sempre visível, lista de apps proibidos, tudo no livro de evidências.
7. **Localização melhor na tela (ideias do Artemis):** árvore de acessibilidade + OCR + visão, coordenada só como último recurso; verificação depois de cada ação; modos rápido e cuidadoso.
8. **Fora de casa:** funciona por Tailscale (o QR já leva o endereço Tailscale quando existe). Sem servidor nosso na nuvem.
9. **iPhone:** só conversar, acompanhar e aprovar (a Apple não permite um app controlar o aparelho). Build no CI; instalação em aparelho depende da conta Apple (pendência externa 19.D5).

## 5. Definition of Done (fase)

O F29 só fecha com **todos** estes itens auditados (build, testes e execução real), cada um no TRACKRECORD:

1. No emulador Android do CI: o app instala, pareia com um gateway de teste lendo o payload do QR, lista execuções e **aprova uma execução iniciada no desktop**; a execução continua no gateway. (Aceite herdado do 25.3.)
2. Token de aparelho: chamada com token válido passa nas rotas da lista do celular; qualquer rota fora da lista dá 403; token revogado dá 401 em ≤ 1 s; código de pareamento usado, vencido ou errado dá 400, e 10 erros seguidos fecham o pareamento por 5 min.
3. A porta do celular vem **desligada**; ligada, usa TLS com certificado próprio e o app recusa conexão se a impressão digital não bate com a do QR (teste com certificado trocado).
4. Notificação: com o app em segundo plano no emulador, um pedido de aprovação novo vira notificação em ≤ 5 s; tocar abre o pedido.
5. `mobile.parear_wifi` pareia e conecta o `adb` a um aparelho por Wi-Fi (no CI: emulador com `adb tcpip`; no PC do Victor: celular real, registro no log da auditoria).
6. Num aparelho real (serial que não é `emulator-*`), toda ação `mobile.*` que age pede aprovação, a não ser que uma regra de aprovação do próprio Victor libere; no emulador, segue a configuração do bot.
7. Pelo app (serviço de acessibilidade, sem `adb`): o mesmo fluxo YAML de exemplo (`docs/exemplos/mobile/login.yaml`) passa no emulador do CI com o aparelho "pareado" em vez do `adb`.
8. Botão Parar (notificação e app) interrompe a ação em curso e recusa as próximas em ≤ 1 s; desligar a chave "Deixar o zylos controlar este celular" tem o mesmo efeito.
9. Localização: num conjunto versionado de 20 telas com rótulos (`evals/mobile/telas/`), acerto do alvo ≥ 95% com árvore+OCR, contra a linha de base só com árvore medida antes.
10. Benchmark de tarefas (conceito 22): 10 tarefas no emulador (`evals/mobile/tarefas.yaml`), taxa de sucesso, passos e custo medidos com um modelo GhostCLI; modo cuidadoso ≥ modo rápido em sucesso. O mesmo conjunto roda no Artemis (script Python do concorrente) quando houver modelo compatível, e o relatório compara.
11. Kotlin: só nos dois arquivos do plugin (`ServicoAcessibilidade.kt`, `ServicoPrimeiroPlano.kt`) mais o `Plugin.kt` de ponte, com teste de arquitetura que falha se surgir outro `.kt`/`.java` fora de `apps/zylos-celular/plugin-acessibilidade/android/`.
12. Documentação: `docs/celular.md` (guia do usuário), runbook e POPs reescritos (`runbooks/zylos-celular.md`, `playbooks/pop-celular-revogar.md`, `playbooks/pop-celular-parar.md`), `HANDOFF_F29.md`; CI verde nos três modos (local sem login, local com `ZYLOS_AUTH_SECRET`, multi-tenant) para as partes do gateway.

## 6. Out of Scope (F29)

- **Firebase/FCM e qualquer servidor nosso na nuvem.** Notificação só com o app pareado e o serviço em primeiro plano. Fora de casa = Tailscale (ou VPN do Victor).
- **Controlar o iPhone.** A Apple não permite. iPhone fica só com conversar e aprovar.
- **Ver/controlar a tela do PC pelo celular** (computer-view no celular). Possível depois sobre o `webrtc_relay.rs`; não entra agora.
- **Publicar nas lojas** (Play Store/App Store). APK assinado no release do GitHub; iOS sem instalação até a conta Apple.
- **Vários usuários por aparelho** e pareamento de um celular com vários PCs ao mesmo tempo.
- **Acesso root**, desbloquear tela com senha, mexer em apps de banco/senhas (lista de apps proibidos padrão).
- **Ressuscitar o `crates/zylos-mobile`** ou o `relay_server` da fase 8.
- **Código de sistema novo fora de Rust**, além da exceção aprovada de Kotlin (item 11 do DoD).

## 7. Métricas de sucesso

| Métrica | Alvo |
|---|---|
| Tempo do QR lido até o app mostrar as execuções | ≤ 10 s na mesma rede |
| Notificação de aprovação | ≤ 5 s com o app em segundo plano |
| Parar | ≤ 1 s até recusar a próxima ação |
| Acerto de alvo (20 telas) | ≥ 95% |
| Sucesso nas 10 tarefas (modo cuidadoso) | ≥ 8 de 10 |
| Bateria com o app pareado e ocioso | ≤ 3% por hora no emulador medido pelo `dumpsys batterystats` (referência; aparelho real medido no PC do Victor) |

## 8. Requisitos não funcionais

- **Rust em tudo**, com a exceção Kotlin acima. O app usa o mesmo cockpit Leptos (WASM).
- **Segurança:** ver [SEGURANCA.md](./SEGURANCA.md). Nada sai do PC e do celular do Victor.
- **Acessibilidade e UX:** layout de celular com alvos de toque ≥ 44 px, os 6 estados (carregando, vazio, erro, sucesso, validação, desabilitado) em toda tela nova, rótulos em todo botão. Ver [APP_FLOW.md](./APP_FLOW.md).
- **Desempenho:** APK release ≤ 30 MB; app abre em ≤ 2 s num emulador x86_64 do CI.
