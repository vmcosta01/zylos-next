# RB-012: WebRTC Relay — Diagnóstico e Monitoramento

**Version:** 2.0.0
**Owner:** dono do zylos (uma pessoa; o procedimento pode ser executado pelo próprio agente zylos)
**Last Updated:** 2026-12-15
**Playbook pai:** não existe ainda (`pb-webrtc-setup.md` não está no repositório)
**POP:** não existe ainda
**SOAR:** não existe ainda

## Visão Geral

Este runbook cobre diagnóstico e acompanhamento do relay de tela via WebSocket no zylos-gateway. Serve quando o painel de relay do cockpit não conecta, mostra a imagem parada ou travada, ou quando as sessões de computer view ficam órfãs. É para UMA pessoa que não programa, rodando no próprio PC Windows: nada de plantão, nuvem ou equipe. Quem executa é você (pelo cockpit ou pela CLI `zylos`) ou o agente zylos seguindo os passos.

## Nível Sênior (decisões e arquitetura)

O relay funciona assim: o gateway mantém uma sessão de computer view (`zylos-computer-view`), captura a tela local (ou lê um VNC externo) e empurra quadros para o cockpit por WebSocket em JSON, com o PNG em base64. O estado das sessões vive em `DashMap` (sessão → canal de broadcast); um canal criado sob demanda some quando para de ser usado.

Decisões relevantes:

| Decisão | Alternativa recusada | Por quê |
|---|---|---|
| WebSocket/JSON com base64 | VNC puro no navegador | o cockpit é WASM (Leptos); WebSocket simples e auditável |
| `zylos-computer-view` como crate próprio | tudo dentro do gateway | o gateway só expõe as rotas; captura e leases ficam isoladas |
| Cliente RFB só leitura (Raw, sem senha) | cliente VNC completo | menor superfície de risco; envio de entrada é separado (`remote_input.rs`, feature `input-injection`) |

Segurança: as rotas sob `/api/v1` passam pelo login (`api_auth`). Em WebSocket o navegador não manda cabeçalho, então o token vai como `?access_token=` na URL. No modo local (sem `ZYLOS_AUTH_SECRET`), quem conecta pelo loopback (127.0.0.1) é a pessoa sentada na máquina.

## Nível Pleno (comandos e verificação)

Componentes:

| Componente | Caminho |
|---|---|
| Handler do relay WS | `apps/zylos-gateway/src/webrtc_relay.rs` |
| API REST de sessões | `apps/zylos-gateway/src/computer_view_api.rs` |
| Painel do cockpit | `apps/zylos-cockpit/src/components/phone_relay_panel.rs` |
| Sessões, leases e captura | `crates/zylos-computer-view/src/session.rs` |
| Tipos | `crates/zylos-computer-view/src/schema.rs` |
| Cliente VNC (só leitura) | `crates/zylos-computer-view/src/rfb.rs` |
| Injetor de entrada | `apps/zylos-gateway/src/remote_input.rs` |

Variáveis de ambiente úteis:

| Variável | Efeito |
|---|---|
| `ZYLOS_COMPUTER_VIEW_CAPTURE` | liga/desliga a captura de tela |
| `ZYLOS_COMPUTER_VIEW_CAPTURE_MS` | intervalo entre capturas (ms) |
| `ZYLOS_COMPUTER_VIEW_INPUT` | liga/desliga a entrada remota |
| `ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT` | limite de sessões simultâneas |
| `ZYLOS_VNC_ALLOW_HOSTS` | servidores VNC externos permitidos |
| `ZYLOS_LISTEN` | endereço/porta do gateway (padrão 127.0.0.1:3000) |

## Nível Júnior (passo a passo)

### 1. O gateway está vivo?

**Entrada:** nada. **Saída:** o gateway responde ou não.

```bash
curl -s http://127.0.0.1:3000/api/v1/health
```

Esperado: `ok` (ou JSON de saúde). Se não responder, rode `zylos` (CLI) para administrar, ou suba o gateway de novo; o daemon (`apps/zylos-daemon`) reinicia o gateway sozinho quando ele cai.

### 2. A sessão de computer view existe?

**Entrada:** o gateway de pé. **Saída:** lista de sessões ativas.

```bash
curl -s http://127.0.0.1:3000/api/v1/computer/sessions
```

Esperado: JSON com as sessões (`SessionResponse`). Se vier vazio, crie uma sessão nova:

```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/computer/sessions -H "Content-Type: application/json" -d "{}"
```

O corpo aceita os campos de `CreateSessionRequest` (ver `crates/zylos-computer-view/src/schema.rs`). Anote o `id` da sessão criada.

### 3. Captura estática (fallback) funciona?

**Entrada:** o `id` da sessão. **Saída:** um PNG em base64.

```bash
curl -s http://127.0.0.1:3000/api/v1/computer/sessions/SEU_ID/screenshot
```

Esperado: JSON com a imagem em base64. Se der erro e a sessão existir, a captura falhou (sem display ou sem permissão do Windows — confira `ZYLOS_COMPUTER_VIEW_CAPTURE`).

### 4. O WebSocket conecta?

**Entrada:** o `id` da sessão e o token, se houver login. **Saída:** o navegador do cockpit recebe quadros.

A rota do relay é `GET /api/v1/ws/computer-view/:session_id` (WebSocket). Não existe comando de teste de WebSocket pronto na CLI: verifique abrindo o cockpit e observando o painel de relay. No cockpit, o token vai na URL como `?access_token=` (feito automaticamente pelo `auth.rs`). Se o painel não conecta: confira o passo 2 (sessão precisa existir) e se há login exigido (`ZYLOS_AUTH_SECRET` definido) — então use um token válido.

### 5. A imagem está travada ou ruim?

**Entrada:** o painel aberto. **Saída:** diagnóstico.

- Imagem nunca aparece: a captura está falhando — volte ao passo 3.
- Imagem travada: a captura parou — confira `ZYLOS_COMPUTER_VIEW_CAPTURE_MS` (intervalo em ms) e recarregue o painel.
- Latência alta: reduza a frequência (aumente `ZYLOS_COMPUTER_VIEW_CAPTURE_MS`) ou feche sessões que não usa (limite de `ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT`).
- Não há endpoint de métricas de qualidade (fps/latência) exposto no relay: não existe ainda.

### 6. Controle remoto não funciona?

**Entrada:** painel aberto. **Saída:** clique/teclado chega ao desktop.

A entrada remota depende da feature `input-injection` do gateway (`remote_input.rs`, via `enigo`) e das variáveis `ZYLOS_COMPUTER_VIEW_INPUT` e `ZYLOS_COMPUTER_VIEW_CAPTURE`. A feature vem ligada desde a F95; só um binário feito com `--no-default-features` fica sem ela. Se as variáveis estão desligadas, ligue-as e reinicie o gateway. O relay WS não encaminha cliques por si só — o caminho de entrada é o `remote_input.rs`.

### 7. Sessões órfãs (limpeza)

**Entrada:** nada. **Saída:** contagem de sessões coerente.

O `ComputerSessionManager` tem `cleanup_stale_sessions` (remove sessões encerradas/erro) e `expire_leases` (vence concessões de controle; máximo de 8 h por lease). Não há rota de admin para disparar essas limpezas manualmente: não existe ainda. Se as sessões crescerem sem fim, reinicie o gateway — o daemon faz isso de forma controlada.

### 8. Porta de decisão

**Gatilho:** depois dos passos 1–7. **Critério:** se o problema persistir após reiniciar o gateway com as variáveis conferidas, pare e registre o que observou (passos que falharam, mensagens de erro) em vez de tentar mudar código.

## Referências Cruzadas

- Crate de sessões: `crates/zylos-computer-view` (`src/session.rs`, `src/schema.rs`, `src/rfb.rs`)
- Gateway: `apps/zylos-gateway/src/webrtc_relay.rs`, `src/computer_view_api.rs`, `src/remote_input.rs`
- Cockpit: `apps/zylos-cockpit/src/components/phone_relay_panel.rs`
- Documentos do manifesto: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` (índice via `cargo xtask indice`)
- Playbook, POP e SOAR correspondentes: não existem ainda no repositório.

## Ver também

- [SOAR: Relay Latency Alert Response](../docs/soar/soar-relay-latency-alert.md)
- [PB-010: Configuração do WebRTC Relay para Phone Relay](../playbooks/pb-webrtc-setup.md)
- [POT-005: WebRTC Relay Quality Tuning](../playbooks/pot-relay-quality-tuning.md)
