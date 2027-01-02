# RB-zylos-computer-view: Runbook Operacional

**Version:** 1.1.0
**Crate:** `crates/zylos-computer-view`
**Last Updated:** 2026-12-15
**Playbook pai:** `playbooks/pb-computer-view-setup.md` (se existir na sua instalação)
**POP:** `playbooks/pop-computer-control-emergency.md` (se existir)
**SOAR:** `docs/soar/soar-computer-control-breach.md` (se existir)

## Visão Geral

O `zylos-computer-view` é o painel de visualização remota do Zylos Cockpit v2: permite que a pessoa veja (e, com o controle humano, opere) o desktop do agente em tempo real, com fallback para capturas de tela estáticas quando o VNC não está disponível.

Módulos do crate:
- `crates/zylos-computer-view/src/schema.rs` — tipos (`ComputerSession`, `SessionState`, `ControlLease`, pedidos e respostas).
- `crates/zylos-computer-view/src/session.rs` — `ComputerSessionManager`: sessões em memória (DashMap), leases de controle com expiração automática e captura real da tela local via `xcap`.
- `crates/zylos-computer-view/src/rfb.rs` — cliente RFB (protocolo do VNC) mínimo, só leitura: RFB 3.3/3.7/3.8, sem autenticação (tipo 1), codificação Raw. Não envia mouse nem teclado.

Integração: o gateway (`apps/zylos-gateway`) depende do crate e serve as rotas em `apps/zylos-gateway/src/computer_view_api.rs`, além do WebSocket `/ws/computer-view/:session_id` (a entrada de vídeo ao vivo). Não existe CLI `zylos` para computer-view ainda.

## Nível Senior

Decisões de arquitetura:
- Sessões ficam **em memória** (DashMap v6, sharding interno). Reiniciar o gateway perde as sessões; não há persistência em SQLite neste crate. Isso é de propósito: sessão de visualização é efêmera.
- Lease de controle humano tem duração máxima de **8 horas** (`MAX_LEASE_MINUTES = 480`), qualquer que seja o pedido. O padrão de lease novo é o valor passado a `ComputerSessionManager::new` (5 minutos na integração atual).
- Captura de tela é **real**: `capture_screenshot` fotografa o monitor primário com `xcap` e devolve PNG em base64. Em ambiente sem display (headless/CI) devolve `Err` (`ErroCaptura`), nunca uma imagem falsa.
- O cliente RFB é deliberadamente limitado: sem senha de VNC, sem Tight/ZRLE/Hextile. Servidor que exigir mais que "sem autenticação" ou mandar codificação diferente de Raw é derrubado com erro claro. Limites de segurança: lado até 8192 px, framebuffer até 64 MB.
- O tamanho da imagem da captura é o espaço de coordenadas que o cockpit usa para cliques; com ampliação do Windows (125%, 150%) ele é maior que o tamanho lógico do mouse. Use `tamanho_do_monitor_primario()` para conferir.
- Com `ZYLOS_COMPUTER_VIEW_INPUT` ligada (feature `input-injection` do gateway, que vem compilada), o cockpit usa o injetor real de mouse/teclado via `enigo`; a variável vem desligada.
- Trade-off rejeitado: proxy VNC completo com entrada (escrever no servidor VNC) — o cliente RFB é só leitura por segurança; entrada remota passa pelo injetor do gateway, auditável.

Variáveis de ambiente relevantes:

| Variável | Efeito |
|---|---|
| `ZYLOS_COMPUTER_VIEW_CAPTURE` | Liga/desliga a captura de tela |
| `ZYLOS_COMPUTER_VIEW_CAPTURE_MS` | Intervalo da captura (ms) |
| `ZYLOS_COMPUTER_VIEW_INPUT` | Injeção de entrada remota (exige feature `input-injection`) |
| `ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT` | Limite de sessões simultâneas por tenant |

## Nível Pleno

Build e testes:

```
cargo build -p zylos-computer-view --release
cargo test -p zylos-computer-view
```

Os testes marcados `-- --ignored` precisam de um monitor real (não rodam no CI):

```
cargo test -p zylos-computer-view -- --ignored
```

Rotas do gateway (todas sob `/api/v1`, com login quando `ZYLOS_AUTH_SECRET` está configurado):

| Método | Rota | O que faz |
|---|---|---|
| GET | `/api/v1/computer/sessions` | Lista sessões ativas |
| POST | `/api/v1/computer/sessions` | Cria sessão |
| POST | `/api/v1/computer/sessions/:id/take-control` | Pessoa assume o controle |
| POST | `/api/v1/computer/sessions/:id/release-control` | Pessoa devolve o controle ao agente |
| DELETE | `/api/v1/computer/sessions/:id` | Encerra a sessão |
| GET | `/api/v1/computer/sessions/:id/screenshot` | Captura estática (fallback) |
| GET | `/ws/computer-view/:session_id` | Vídeo ao vivo (WebSocket) |

Checklist operacional:
1. Gateway de pé: `curl -sf http://127.0.0.1:3000/api/v1/health` → `ok`.
2. Sessões visíveis: `curl -sf http://127.0.0.1:3000/api/v1/computer/sessions` → lista (pode vir vazia).
3. Captura funcionando: `curl -sf http://127.0.0.1:3000/api/v1/computer/sessions/<id>/screenshot` → JSON com PNG em base64.

Problemas comuns:

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| 404/401 nas rotas | Router não integrado ou token exigido | Conferir `ZYLOS_AUTH_SECRET` e log do gateway |
| Take-control devolve 409 | Lease ativo de outra sessão de controle | Esperar o vencimento do lease ou `release-control` |
| Sessão presa em `connecting` | Servidor VNC inacessível | Conferir o endereço do VNC; o cliente RFB só fala "sem autenticação" e Raw |
| Screenshot devolve erro | Sem display ou sem permissão de captura | Comportamento esperado headless; na máquina da pessoa, conferir permissões |
| Sessões somem após reinício | Estado em memória | Esperado; recriar a sessão |

## Nível Júnior

Passo a passo para conferir que o computer-view está funcionando (a pessoa pede ao agente zylos, que roda os comandos):

1. Conferir o gateway.
- Entrada: gateway instalado (`cargo build --release` do workspace).
- Comando: `curl -sf http://127.0.0.1:3000/api/v1/health`
- Saída esperada: `ok`. Se der connection refused, subir o gateway (o `zylos-daemon` normalmente o mantém vivo).

2. Criar uma sessão de computer view pelo cockpit e listar.
- Entrada: gateway no ar, token pessoal se houver login.
- Comando: `curl -sf http://127.0.0.1:3000/api/v1/computer/sessions`
- Saída esperada: lista JSON com as sessões e o estado (`connecting`, `active`, `paused`, `ended`, `error`).

3. Pedir uma captura de tela.
- Entrada: um `id` de sessão da lista anterior.
- Comando: `curl -sf http://127.0.0.1:3000/api/v1/computer/sessions/<id>/screenshot`
- Saída esperada: JSON com imagem PNG em base64. Erro descritivo significa sem display/permissão — não invente imagem.

4. Assumir e devolver o controle.
- Entrada: `id` da sessão.
- Comandos: `POST /api/v1/computer/sessions/<id>/take-control` e depois `POST /api/v1/computer/sessions/<id>/release-control` (corpo do tipo `TakeControlRequest`).
- Saída esperada: lease criado e depois liberado. 409 significa que já existe lease não expirado.

5. Encerrar.
- Comando: `DELETE /api/v1/computer/sessions/<id>`
- Saída esperada: sessão no estado `ended`; some da lista de ativas.

Regra de escala (uma pessoa só): se algo aqui não puder ser resolvido com os comandos acima, o agente zylos coleta os logs do gateway e propõe correção pelos documentos do manifesto (`crates/zylos-documentos`); não existe plantão nem equipe de escalonamento.

## Referências Cruzadas

- Código: `crates/zylos-computer-view/src/lib.rs`, `src/schema.rs`, `src/session.rs`, `src/rfb.rs`, `src/Cargo.toml`
- Gateway: `apps/zylos-gateway/src/computer_view_api.rs`, `apps/zylos-gateway/Cargo.toml`
- Playbook pai: `playbooks/pb-computer-view-setup.md`
- POP de controle emergencial: `playbooks/pop-computer-control-emergency.md`
- Workflow SOAR: `docs/soar/soar-computer-control-breach.md`
- Índice do projeto: `docs/INDICE.md` (atualizado por `cargo xtask indice`; checagem de links por `cargo xtask links`)

## Ver também

- [PB-005: Configuração do Computer View Panel](../playbooks/pb-computer-view-setup.md)
- [POP — Controle Emergencial de Computer View (Procedimento Operacional Padrão)](../playbooks/pop-computer-control-emergency.md)
- [POP — Parada Emergencial do Relay de Tela (Computer View)](../playbooks/pop-relay-emergency-stop.md)
