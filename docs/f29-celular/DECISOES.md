# Decisões — F29 Celular (ADRs)

## ADR-F29-1 · Escopo e exceção Kotlin (2026-12-01, Victor)
**Decisão:** fazer os 4 passos (app, bots pelo `adb` Wi-Fi, ideias do Artemis, controle pelo próprio app). Kotlin permitido **só** no plugin de acessibilidade/primeiro plano.
**Por quê:** o Android só aceita `AccessibilityService` e serviço em primeiro plano em código JVM. Toda decisão fica no Rust.

## ADR-F29-2 · App Tauri v2 separado (`apps/zylos-celular`), não um alvo do desktop
**Decisão:** app próprio que reaproveita o cockpit Leptos.
**Alternativas:** alvo mobile dentro de `apps/zylos-desktop` (rejeitado: o desktop embute gateway, bandeja, atualizador e controle do computador, que não existem no celular; `cfg` demais); PWA pura (rejeitado: sem serviço de acessibilidade, sem certificado fixado, notificação fraca em segundo plano).

## ADR-F29-3 · Porta do celular com TLS fixado, sem nuvem
**Decisão:** segundo listener no gateway, desligado por padrão, TLS com certificado próprio cuja impressão digital vai no QR. Fora de casa: Tailscale; desde 2026-12-26, também o túnel da ADR-F29-13.
**Alternativas:** expor a porta principal (rejeitado: ela confia no loopback no modo local e tem rotas administrativas); relay na nuvem/Firebase (rejeitado: terceiro no meio, custo, conta Google; fora de escopo).

## ADR-F29-4 · Proxy local no celular
**Decisão:** o cockpit no app fala com um servidor HTTP local em Rust que repassa ao PC com TLS fixado e põe o token.
**Por quê:** a WebView não fixa certificado autoassinado, e o token não deve ficar ao alcance da WASM. O cockpit fica igual ao do desktop (fala com `127.0.0.1`).

## ADR-F29-5 · Um motor `mobile.*`, dois aparelhos
**Decisão:** trait `Aparelho` com `AparelhoAdb` e `AparelhoRemoto`; as mesmas ferramentas e o mesmo executor de fluxo YAML servem aos dois.
**Por quê:** nada de segundo conjunto de ferramentas; o que melhora num melhora no outro.

## ADR-F29-6 · Artemis como referência, não dependência
**Decisão:** reimplementar em Rust as ideias (árvore+OCR+visão, verificador, modos); Artemis pode ser ligado como servidor MCP externo opcional e entra no benchmark (script de concorrente, exceção (c)).
**Por quê:** regra do Rust; Python no sistema não entra.

## ADR-F29-7 · `zylos-mobile` vai para o F24 (arquivar)
**Decisão:** não reaproveitar o servidor MCP antigo; acrescentar à lista "Arquivar" do F24 (feito em 2027-01-01: está em `arquivo/crates/zylos-mobile`).
**Por quê:** órfão, as ferramentas dele (`send_message`, anexos) não servem ao app e o gateway já é servidor MCP (F27).

## ADR-F29-8 · Sem Firebase
**Decisão:** notificação local disparada pelo app pareado (SSE), com serviço em primeiro plano.
**Custo aceito:** sem notificação com o app parado à força; a notificação fixa fica visível enquanto pareado.

## ADR-F29-9 · Pareamento confirmado no desktop (revisão A, achado 1)
**Decisão:** consumir o código cria aparelho pendente; o desktop confirma com número de conferência.
**Por quê:** o código fica visível na tela; quem o fotografar não pode virar o dono sem o Victor confirmar no PC.

## ADR-F29-10 · Proxy local com token de sessão (revisão A, achado 3)
**Decisão:** o proxy do celular exige um token de sessão entregue à WebView por IPC; outros apps do celular não o têm.
**Alternativa rejeitada:** protocolo próprio do Tauri sem porta (não serve SSE/WebSocket, que o cockpit usa ao vivo).

## ADR-F29-11 · Aprovar pelo celular pede biometria/PIN (revisão A, achado 4)
**Decisão:** antes de cada aprovação, biometria forte (classe 3) ou o PIN próprio do zylos (6 dígitos, hash Argon2); o PIN de desbloqueio do Android não vale. 5 PINs errados travam as aprovações pelo celular até confirmar no PC. Token vence com 30 dias sem uso (só `last_seen` muda).
**Por quê (revisão A, achado 21):** quem sabe o PIN de desbloqueio do celular não deve conseguir aprovar; e falha do sensor não pode travar o Victor.

## ADR-F29-12 · Teste no emulador do GitHub e botão do painel rápido em Kotlin (2026-12-24, Victor)
**Decisão:** o GitHub testa o app num Android simulado e gera o instalador (`celular.yml` e `release.yml`); e o painel rápido do Android ganha um botão do zylos (`Botao.kt`, um `TileService`), que só abre a conversa. O Kotlin permitido passa a ser uma lista fechada de cinco arquivos, conferida pelo teste `so_kotlin_permitido`: `Plugin.kt`, `ServicoAcessibilidade.kt`, `ServicoPrimeiroPlano.kt`, `Teclado.kt` e `Botao.kt`.
**Por quê:** o Android só aceita serviço de acessibilidade, teclado, serviço em primeiro plano e botão do painel em classe Java ou Kotlin. O emulador acha defeitos antes do celular de verdade, que fica para o fim do projeto.
**Limite:** o Kotlin lê, executa, avisa e afasta a tela das barras do Android; travas, PIN, rede e qualquer decisão ficam no Rust. O botão não aprova nem liga o controle.

## ADR-F29-13 · Fora de casa por túnel `iroh`, com ponte pública (2026-12-26, Victor)
**Decisão:** com a chave "Usar fora de casa" ligada (vem desligada), o app alcança o PC por um túnel QUIC (`iroh`, crate `zylos-celular-tunel`). Os dois lados saem para uma ponte pública gratuita e passam à ligação direta quando a rede deixa. O TLS com certificado fixado e o token do aparelho continuam por dentro, sem mudança.
**Por quê:** o Tailscale exige conta e outro app no celular. Aqui não há conta, custo, porta aberta nem servidor nosso.
**O que se aceita:** a ponte é de terceiros: vê IPs e volume, não o conteúdo, e pode ficar lenta ou cair. `ZYLOS_CELULAR_PONTES` troca a lista por pontes próprias.
**Limites:** só entra a chave de túnel que um aparelho pareado e ativo registrou pela rede privada; o token usado por dentro tem de ser do mesmo aparelho; parear pelo túnel é recusado; o endereço do PC não é publicado em serviço de nomes.
**Alternativas:** abrir porta no roteador (rejeitada: expõe a porta do celular na internet, ameaça E6); servidor próprio (rejeitada: custo e manutenção); só Tailscale (continua valendo para quem já usa).

## Nota de processo (não é arquitetura)
Revisões de juiz, rascunhos e leitura em massa do F29 vão primeiro para modelos da API GhostCLI (pedido do Victor em 2026-12-01, para poupar tokens da Anthropic). A chave fica no PC do Victor e nunca é impressa. Só vão documentos e código do repositório e telas sintéticas do emulador.
