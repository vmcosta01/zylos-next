# PB-005: Configuração do Computer View Panel

**Version:** 1.1.0
**Owner:** a pessoa dona do zylos (uma única pessoa; quem executa no dia a dia é o próprio agente zylos)
**Last Updated:** 2026-12-15
**Related POPs:** [pop-computer-control-emergency.md](./pop-computer-control-emergency.md)
**Related Runbooks:** [rb-zylos-computer-view.md](../runbooks/rb-zylos-computer-view.md)
**Related SOAR:** `docs/soar/soar-computer-control-breach.md`

## 1. Visão Geral

**Cenário coberto:** configurar e validar o Computer View Panel — o painel do cockpit que mostra a tela do agente (desktop/browser) e permite que a pessoa assuma o controle por um tempo combinado (lease), com devolução automática depois.

**Gatilho de ativação:** pedido manual da dona no cockpit, ou o próprio agente zylos seguindo o runbook associado depois de instalar/atualizar o gateway.

**SLA/RTO/RPO:** este é um sistema pessoal em uma máquina Windows, sem SLA de serviço. Referências práticas: retomar após reinício do gateway leva cerca de 2 minutos; sessões são efêmeras (ficam em memória, no `ComputerSessionManager`), então não há dados persistentes a recuperar (RPO 0).

**Runbooks referenciados:**
- [rb-zylos-computer-view.md](../runbooks/rb-zylos-computer-view.md) — os passos técnicos de verificação e criação de sessão.
- [pop-computer-control-emergency.md](./pop-computer-control-emergency.md) — o que fazer se o controle remoto se comporta mal.

**O que existe no código (e o que não existe):**
- Existe o crate `crates/zylos-computer-view` (sessões em memória, lease de controle, captura real de tela com `xcap`, cliente RFB/VNC só de leitura em `rfb.rs`).
- Existe a rota WebSocket `/ws/computer-view/:session_id` no gateway (rota real, listada nos fatos).
- **Não existem ainda** rotas REST `POST/GET/DELETE /api/v1/computer/sessions`, nem `take-control`/`release-control` por HTTP: a criação e o controle de sessão hoje passam pela API interna do crate e pelo WebSocket acima. Se um documento pedir essas rotas, está errado.
- A captura de tela é **real** (monitor primário via `xcap`, PNG em base64), não um placeholder.

## 2. Nível Senior (o agente zylos como responsável técnico)

**RACI (uma pessoa; papéis nomeados, sem "equipe"):**

| Papel | Responsabilidade |
|---|---|
| Dona do zylos (Accountable) | aprova ligar o computer view e decide limites |
| Agente zylos (Responsible) | executa o runbook, valida sessões e leases |
| Gateway `zylos-gateway` (Consulted/Informed) | fornece `/ws/computer-view/:session_id` e o estado do `ComputerSessionManager` |

**Severidade:**
- **SEV-1:** a pessoa assume controle e o agente continua digitando/movendo o mouse ao mesmo tempo (conflito de controle real). Interromper o agente na hora (POP associado).
- **SEV-2:** sessões que não encerram (lease nunca expira) ou captura que trava o gateway.
- **SEV-3:** captura falha (sem display, sem permissão) — `ErroCaptura` claro, degradar para sem visual.
- **SEV-4:** estilo/renderização do painel.

**Gates de decisão (condições objetivas):**
- Gate 1 → ligar o recurso: só depois de `cargo build -p zylos-gateway` verde e de uma sessão de teste criada e encerrada sem erro.
- Gate 2 → liberar uso: captura de tela devolve PNG válido (tamanho igual a `tamanho_do_monitor_primario()`) e o lease expira sozinho no teste.
- Gate 3 → bloquear: qualquer SEV-1/SEV-2 desliga o recurso até correção.

**Trade-offs documentados:** o `rfb.rs` é cliente VNC **só de leitura** (RFB 3.3/3.7/3.8, sem senha, codificação Raw) — escolheu-se segurança e simplicidade: ele nunca envia mouse/teclado. A entrada real de mouse/teclado vive no gateway, atrás da feature `input-injection` (compilada por padrão desde a F95), governada por `ZYLOS_COMPUTER_VIEW_INPUT`. A captura local via `xcap` substitui VNC na maioria dos casos nesta máquina.

## 3. Nível Pleno (o agente zylos executando a configuração)

**Fluxo de decisão (texto estruturado):**
- IF o gateway não está de pé → rodar o runbook de saúde (health check em `GET /api/v1/health`) antes de qualquer coisa.
- ELSE IF captura de tela retorna `ErroCaptura` → não insistir: registrar a causa e seguir sem visual (o resto do agente funciona).
- ELSE IF lease venceu durante uso → o `expire_leases` devolve o controle ao agente automaticamente; renovar só com pedido novo da dona.
- ELSE → seguir o runbook na ordem.

**Escalação:** nesta instalação não há plantão nem PagerDuty. A "escalação" é: o agente zylos para, registra o problema e a dona decide no cockpit (ou pela caixa de aprovações em `/api/v1/aprovacoes` quando envolve ação externa).

**Checklist de comunicação:** nada de Slack/e-mail corporativo. Todo achado vai para a linha do tempo de eventos da execução (`/api/v1/execucoes/:id/eventos`) e, se virar falha reprodutível, para um caso de regressão (`zylos-regressao`).

**Variáveis de configuração reais (todas em `fatos-codigo.md`):**
- `ZYLOS_COMPUTER_VIEW_CAPTURE` — liga/desliga a captura.
- `ZYLOS_COMPUTER_VIEW_CAPTURE_MS` — intervalo de captura.
- `ZYLOS_COMPUTER_VIEW_INPUT` — governa a entrada remota (desligada por padrão; a feature `input-injection` do gateway vem compilada).
- `ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT` — limite de sessões por tenant.

**Métricas de sucesso:** sessão de teste criada e encerrada sem erro; lease expira no prazo configurado (máximo absoluto `MAX_LEASE_MINUTES` = 8 h, definido no código); zero SEV-1.

## 4. Nível Júnior (passo a passo de triagem — quem executa é o agente zylos)

Comandos detalhados ficam no runbook [rb-zylos-computer-view.md](../runbooks/rb-zylos-computer-view.md). Aqui só a triagem e o que esperar:

1. Conferir que o gateway responde em `GET /api/v1/health`. Esperado: `ok`.
2. Conferir que a rota WebSocket `/ws/computer-view/:session_id` está no router do gateway (está nos fatos do código).
3. Pedir uma captura de teste ao `ComputerSessionManager`. Esperado: PNG válido; se vier `ErroCaptura`, anotar a variante (sem sessão / tela ilegível) e não repetir em laço.
4. **Quando NÃO agir:** se a dona não pediu, nunca abrir sessão nem injetar entrada; se houver qualquer conflito de controle, parar e escalar (POP).
5. Glossário: **lease** = tempo em que a pessoa controla a tela; **sessão** = a visualização de um bot; **captura** = o PNG do monitor primário; **RFB** = o protocolo do VNC (aqui, só leitura).

## 5. Referências Cruzadas

- Runbook de execução: [rb-zylos-computer-view.md](../runbooks/rb-zylos-computer-view.md)
- POP de emergência: [pop-computer-control-emergency.md](./pop-computer-control-emergency.md)
- SOAR de automação: `docs/soar/soar-computer-control-breach.md`
- Código: `crates/zylos-computer-view/src/lib.rs`, `schema.rs`, `session.rs`, `rfb.rs`; no gateway, `apps/zylos-gateway/src/computer_view_api.rs` e a rota `/ws/computer-view/:session_id`.
- Monitoramento: nesta instalação pessoal não há Grafana nem dashboards externos; o acompanhamento é a aba de eventos da execução no cockpit e o health do gateway (`GET /api/v1/health`).
- Manifesto e gatilhos: [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e [AGENTS.md](../AGENTS.md).
- **Última revisão:** 2026-12-15. **Próxima revisão obrigatória:** 2027-03-15, ou imediatamente após qualquer SEV-1/SEV-2.

## Ver também

- [PB-010: Configuração do WebRTC Relay para Phone Relay](pb-webrtc-setup.md)
- [POP — Parada Emergencial do Relay de Tela (Computer View)](pop-relay-emergency-stop.md)
