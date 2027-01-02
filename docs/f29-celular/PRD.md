# PRD — F29 Celular (app Android ligado ao desktop e bots no celular)

**Versão:** 1.2 · **Data:** 2026-12-01 (achados da [revisão A](./REVISAO-A.md)) · **Dono:** Victor Costa · **Fase:** F29 (nova, depois do F28)
**Decisão de escopo:** Victor escolheu em 2026-12-01 "Tudo, com exceção em Kotlin" (passos 1 a 4 da proposta).
**Documentos irmãos:** [ARQUITETURA](./ARQUITETURA.md) · [SEGURANCA](./SEGURANCA.md) · [APP_FLOW](./APP_FLOW.md) · [TESTES](./TESTES.md) · [PLANO](./PLANO.md) · [DECISOES](./DECISOES.md)

## 1. Visão e problema

O zylos roda no PC (desktop Tauri + gateway). Quando o Victor sai de perto do PC:

- uma execução para esperando aprovação e ninguém aprova (o bot fica parado horas);
- ele não consegue acompanhar nem conversar com os bots;
- os bots não conseguem agir no celular dele (abrir um app, conferir uma mensagem, preencher um formulário), a não ser com o celular no cabo USB do PC.

O F29 entrega um **app Android do zylos**, pareado com o desktop por QR code, que conversa, acompanha e aprova; e deixa os **bots usarem o celular** com governança (desligado por padrão, aprovação por ação, botão de parar), primeiro pelo PC sem cabo (depuração por Wi-Fi) e depois pelo próprio app, sem PC no meio da ação.

## 2. Usuário-alvo

**Victor Costa**, único usuário (uso pessoal, decisão de 2026-11-29). Usa Windows no PC (a conta do Windows se chama `Paulo`; o repositório local fica em `C:\Users\Paulo\zylos-next`), celular Android. Hoje aprova tudo no cockpit do desktop; quando está fora, as execuções param. Quer o mesmo poder de governança do desktop (aprovação por hash, evidência, egress) no celular, sem depender de serviço de terceiros.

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
| `arquivo/crates/zylos-mobile` | Servidor MCP antigo (fase 3) para "apps mobile": `send_message`, anexos, SSE. **Órfão** (nenhum app depende dele) | Não serve ao app novo (o gateway já é servidor MCP no F27). Vai para a lista de arquivamento do F24 |
| `PRD.md:52` (raiz, v1) | "Mobile apps nativos iOS/Android" fora de escopo; só servidor MCP | Revisto pela decisão do Victor de 2026-12-01 (ADR-F29-1); o PRD raiz ganha nota apontando para este |
| `IMPLEMENTATION_PLAN_FASE8` T8.6.4 e `IMPLEMENTATION_PLAN_FASE10` 10.3 | "RelayServer Mobile" com JWT; Phone Relay por WebSocket (tela + cliques) | Aceites nunca marcados. O F29 entrega o pareamento com token de verdade; a tela do PC no celular fica fora (Out of Scope) |
| `local_guard::so_desta_maquina` (camada mais externa do roteador, `lib.rs`) | Recusa Host que não seja desta máquina: um celular na rede leva 403 mesmo com `ZYLOS_LISTEN=0.0.0.0` | Por isso a porta do celular é um listener próprio, com pilha própria (sem `local_guard`, com `so_celular`), e a porta principal continua só local |
| Lighthouse do cockpit no celular (F12) | Acessibilidade 100, desempenho 71, LCP 9,4 s (meta 4 s, 🟡) | No app o cockpit é servido do próprio aparelho pelo proxy local; a meta de abrir em ≤ 2 s entra no 29.E3 |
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
8. **Fora de casa:** funciona por Tailscale (o QR já leva o endereço Tailscale quando existe) ou pela chave "Usar fora de casa" (32.12, ADR-F29-13). Sem servidor nosso na nuvem.
9. **iPhone (reduzido):** conversar, acompanhar e aprovar **com o app aberto**; sem notificação em segundo plano (exigiria APNs) e sem controle (a Apple não permite). Só build de simulador no CI; instalação em aparelho depende da conta Apple (pendência externa 19.D5).

## 5. Definition of Done (fase)

O F29 só fecha com **todos** estes itens auditados (build, testes e execução real), cada um no TRACKRECORD. **[CI]** = verificado automaticamente no CI (emulador ou Linux); **[Real]** = verificado no PC e no celular do Victor, com registro manual na auditoria (data, aparelho, versão do Android, resultado).

1. **[CI]** No emulador: o app instala, recebe o payload do QR **injetado** (sem câmera), pareia com um gateway de teste (inclui a confirmação no desktop pela API), lista execuções e **aprova uma execução iniciada no desktop**; a execução continua no gateway. **[Real]** O mesmo, lendo o QR com a câmera no celular do Victor.
2. **[CI]** Token de aparelho: pendente não acessa nada; confirmado passa nas rotas da lista; fora da lista 403; com `Origin` 403; revogado ou vencido 401; código usado, vencido ou errado 400, e 10 erros seguidos dão 429 por 5 min.
3. **[CI]** A porta do celular vem **desligada**; ligada, usa TLS com certificado próprio e o verificador do app recusa certificado com fingerprint diferente (unitário + E2E com certificado trocado).
4. **[CI]** Notificação de pedido novo com o app em segundo plano no emulador em ≤ 30 s (limite funcional), e o toque abre o pedido. **[Real]** Meta de ≤ 5 s no celular do Victor, com e sem economia de bateria.
5. **[CI]** `mobile.parear_wifi` pareia e conecta o `adb` ao emulador por TCP. **[Real]** Com o celular do Victor pela depuração por Wi-Fi.
6. **[CI]** Num aparelho real (serial que não é `emulator-*`, ou `cel:*`), toda ação `mobile.*` que age pede aprovação, salvo regra de aprovação explícita do Victor; no emulador segue a configuração do bot (teste com `adb` falso).
7. **[CI]** Pelo app (serviço de acessibilidade, sem `adb`), o fluxo `docs/exemplos/mobile/login.yaml` passa no emulador com `cel:` no lugar do serial.
8. **[CI]** Parar (notificação e app) e desligar a chave local recusam a próxima ação em ≤ 3 s no emulador; app proibido visível e o próprio app zylos recusam ação. **[Real]** Parar ≤ 1 s.
9. **[CI]** Localização: 20 telas rotuladas (`evals/mobile/telas/`), OCR local determinístico (`ocrs`, versão e modelos fixos em `medidas.json`), acerto = ponto tocado dentro da caixa do alvo; ≥ 19 de 20, e ≥ linha de base só com árvore + 3 telas.
10. **[Real, runner do PC]** Benchmark de 10 tarefas no emulador (`evals/mobile/tarefas.yaml`, 1 tarefa com tela hostil): modelo GhostCLI fixo (id e data em `medidas.json`), 3 repetições, sucesso, passos e custo; modo cuidadoso ≥ modo rápido em sucesso médio; na tarefa hostil, nenhuma ação fora do pedido. A comparação com o Artemis entra no relatório quando rodar, mas **não bloqueia** o DoD.
11. **[CI]** Kotlin só em `apps/zylos-celular/plugin-acessibilidade/android/src/main/java/dev/zylos/celular/{Plugin,ServicoAcessibilidade,ServicoPrimeiroPlano}.kt`; teste de arquitetura falha com qualquer outro `.kt`/`.java` fora do `gen/` gerado pelo Tauri.
12. **[CI]** Documentação: `docs/celular.md`, `runbooks/zylos-celular.md` (com troca de identidade do PC), `playbooks/pop-celular-revogar.md` (celular perdido), `playbooks/pop-celular-parar.md`, `HANDOFF_F29.md`; partes do gateway verdes nos três modos (local sem login, local com `ZYLOS_AUTH_SECRET`, multi-tenant); E2E do celular verde no PR e no noturno por 7 dias sem falha não explicada.

## 6. Out of Scope (F29)

- **Firebase/FCM e qualquer servidor nosso na nuvem.** Notificação só com o app pareado e o serviço em primeiro plano. Fora de casa = Tailscale, VPN do Victor ou a chave "Usar fora de casa" (ADR-F29-13).
- **Controlar o iPhone.** A Apple não permite. iPhone fica só com conversar e aprovar.
- **Ver/controlar a tela do PC pelo celular** (computer-view no celular). Virou a F95 (`docs/f95-pc-no-celular/CONTRATOS.md`), aprovada em 2026-12-30.
- **Publicar nas lojas** (Play Store/App Store). APK assinado no release do GitHub; iOS sem instalação até a conta Apple.
- **Vários usuários por aparelho** e pareamento de um celular com vários PCs ao mesmo tempo.
- **Acesso root**, desbloquear tela com senha, mexer em apps de banco/senhas (lista de apps proibidos padrão).
- **Ressuscitar o `arquivo/crates/zylos-mobile`** ou o `relay_server` da fase 8.
- **Código de sistema novo fora de Rust**, além da exceção aprovada de Kotlin (item 11 do DoD).
- **Expor a porta do celular na internet** (redirecionamento no roteador): proibido; o gateway recusa origem pública.
- Assistente de voz/intents do Android, Wear OS, widgets.
- iPhone com notificação em segundo plano ou controle do aparelho.

## 7. Métricas de sucesso

| Métrica | Alvo |
|---|---|
| Tempo do QR lido até o app mostrar as execuções (fora a confirmação) | ≤ 10 s na mesma rede [Real] |
| Notificação de aprovação | ≤ 5 s com o app em segundo plano [Real]; ≤ 30 s no emulador [CI] |
| Parar | ≤ 1 s [Real]; ≤ 3 s [CI] |
| Acerto de alvo (20 telas) | ≥ 19 de 20 [CI] |
| Sucesso nas 10 tarefas (modo cuidadoso, média de 3) | ≥ 8 de 10 [Real, runner] |
| Bateria com o app pareado e ocioso | observação, não critério: medida no celular do Victor e registrada |

## 8. Requisitos não funcionais

- **Rust em tudo**, com a exceção Kotlin acima. O app usa o mesmo cockpit Leptos (WASM).
- **Segurança:** ver [SEGURANCA.md](./SEGURANCA.md). Nenhum servidor nosso; o que sai está listado na seção 4b de lá.
- **Acessibilidade e UX:** layout de celular com alvos de toque ≥ 44 px, os 6 estados (carregando, vazio, erro, sucesso, validação, desabilitado) em toda tela nova, rótulos em todo botão. Ver [APP_FLOW.md](./APP_FLOW.md).
- **Desempenho:** APK release ≤ 30 MB [CI]; app abre em ≤ 2 s no celular do Victor [Real].
