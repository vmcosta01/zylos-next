# Decisões — F29 Celular (ADRs)

## ADR-F29-1 · Escopo e exceção Kotlin (2026-12-01, Victor)
**Decisão:** fazer os 4 passos (app, bots pelo `adb` Wi-Fi, ideias do Artemis, controle pelo próprio app). Kotlin permitido **só** no plugin de acessibilidade/primeiro plano.
**Por quê:** o Android só aceita `AccessibilityService` e serviço em primeiro plano em código JVM. Toda decisão fica no Rust.

## ADR-F29-2 · App Tauri v2 separado (`apps/zylos-celular`), não um alvo do desktop
**Decisão:** app próprio que reaproveita o cockpit Leptos.
**Alternativas:** alvo mobile dentro de `apps/zylos-desktop` (rejeitado: o desktop embute gateway, bandeja, atualizador e controle do computador, que não existem no celular; `cfg` demais); PWA pura (rejeitado: sem serviço de acessibilidade, sem certificado fixado, notificação fraca em segundo plano).

## ADR-F29-3 · Porta do celular com TLS fixado, sem nuvem
**Decisão:** segundo listener no gateway, desligado por padrão, TLS com certificado próprio cuja impressão digital vai no QR. Fora de casa: Tailscale.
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

## ADR-F29-7 · `crates/zylos-mobile` vai para o F24 (arquivar)
**Decisão:** não reaproveitar o servidor MCP antigo; acrescentar à lista "Arquivar" do F24.
**Por quê:** órfão, as ferramentas dele (`send_message`, anexos) não servem ao app e o gateway já é servidor MCP (F27).

## ADR-F29-8 · Sem Firebase
**Decisão:** notificação local disparada pelo app pareado (SSE), com serviço em primeiro plano.
**Custo aceito:** sem notificação com o app parado à força; a notificação fixa fica visível enquanto pareado.

## ADR-F29-9 · Uso de modelos GhostCLI no desenvolvimento (2026-12-01, Victor)
**Decisão:** revisões de juiz, rascunhos e leitura em massa do F29 vão primeiro para modelos da API GhostCLI (chave no PC do Victor, nunca impressa), para poupar tokens da Anthropic.
