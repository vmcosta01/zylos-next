# POP — Parada Emergencial do Relay de Tela (Computer View)

**Versão:** 2.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/pb-computer-view-setup.md`](./pb-computer-view-setup.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-computer-view.md`](../runbooks/rb-zylos-computer-view.md)
**Público:** a dona do zylos (uma pessoa, no PC Windows dela) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 5-10 minutos

## Objetivo

Interromper imediatamente o relay de visualização remota da tela (WebSocket `/ws/computer-view/:session_id`, crate `crates/zylos-computer-view`) quando algo der errado — latência alta, conteúdo sensível aparecendo, entrada remota indesejada ou o relay travado.

## Como o relay funciona hoje (o que o código faz)

- O cockpit (web ou app do celular) conecta no WebSocket `GET /ws/computer-view/:session_id` do gateway em `127.0.0.1:3000`.
- O estado das sessões vive dentro do processo do `zylos-gateway`. **Não existe ainda** uma rota REST para encerrar uma única sessão (por exemplo, um `DELETE /api/v1/computer-view/sessions/:id` não está na lista de rotas do gateway). A única forma de matar todas as sessões de relay de uma vez é reiniciar o gateway: o estado é só em memória e some com o processo.
- O daemon (`apps/zylos-daemon`) mantém o gateway vivo: se o processo cai, ele sobe de novo. Por isso, para parar de verdade, use o encerramento limpo pelo daemon, não mate o processo à mão.

## Pré-Condições

Antes de começar, confira:

- [ ] O gateway está rodando: `curl http://127.0.0.1:3000/api/v1/health` — espere `ok`.
- [ ] Você tem acesso ao PC onde o zylos roda (o cockpit web aberto ajuda a ver o painel depois).
- [ ] Você sabe o motivo da parada (latência, conteúdo sensível, controle não autorizado ou travamento) — anote para o registro do fim do procedimento.
- [ ] Não há execução do agente esperando sua aprovação que você queira decidir antes de reiniciar (o reinício derruba as sessões abertas do cockpit, mas as aprovações ficam gravadas no banco).

Se o gateway não responde ao health check, pule direto para o Passo 2.

## Procedimento

### Passo 1: Fechar a aba/conexão do lado do cockpit (30 segundos)

No cockpit (navegador ou celular), saia do painel de visualização remota (painel de relay do computador) e feche a aba ou desconecte. Isso encerra o WebSocket daquele visor.

**Comando:** nenhum (operação na tela).
**Output esperado:** o painel mostra estado "desconectado"; a captura de tela para de atualizar.
**Se falhar:** vá para o Passo 2 (reiniciar o gateway encerra todas as sessões).

### Passo 2: Encerrar o gateway de forma limpa (1-2 minutos)

Pela CLI do zylos, peça o encerramento limpo (o gateway publica `POST /api/v1/sistema/encerrar` e o daemon reinicia quando você quiser):

```bash
curl -X POST http://127.0.0.1:3000/api/v1/sistema/encerrar
```

**Output esperado:** resposta de sucesso (2xx) e o processo `zylos-gateway` termina em alguns segundos.
**Se falhar:** use o script de parada do repositório: `scripts/zylos-stop.sh` (Git Bash/WSL no Windows). Espere o processo sair.

### Passo 3: Conferir que o relay parou (30 segundos)

```bash
curl http://127.0.0.1:3000/api/v1/health
```

**Output esperado:** erro de conexão (o gateway está fora). Enquanto ele estiver fora, **nenhuma sessão de relay pode existir** — o estado era só memória.
**Se falhar (gateway ainda de pé):** repita o Passo 2. Se mesmo assim não sair, o reinício forçado pelo daemon pode ser interrompido desligando o serviço do daemon no Windows (Gerenciador de Tarefas → encerrar o processo do `zylos-daemon`) antes de encerrar o gateway.

### Passo 4: Investigar o motivo antes de voltar (2-5 minutos)

Antes de religar, veja o que causou a parada:

- Se foi conteúdo sensível: verifique que o que estava na tela era o que você queria compartilhar com o relay (o relay mostra a tela inteira).
- Se foi entrada remota indesejada: o injetor de mouse/teclado só age pelo cockpit com `ZYLOS_COMPUTER_VIEW_INPUT` ligada, e pelo celular com a permissão "ver e mexer" dada na tela Celular do PC — confira as duas.
- Se foi latência ou travamento: anote o horário; se voltar a acontecer, registre um caso de regressão (crate `crates/zylos-regressao`).

**Output esperado:** você consegue dizer em uma frase o motivo da parada (vai no registro do fim).
**Se falhar:** anote "motivo desconhecido" e siga; não bloqueia a religada.

### Passo 5: Religar o gateway (1-2 minutos)

```bash
scripts/zylos-start.sh
```

**Output esperado:** o daemon sobe o `zylos-gateway` e o `GET /api/v1/health` volta a responder `ok`.
**Se falhar:** rode o binário direto (`cargo run -p zylos-gateway` ou o binário de `target/debug`) e observe o log no console; a variável `ZYLOS_DADOS` define a pasta de dados usada.

## Validação Pós-Execução

- [ ] `curl http://127.0.0.1:3000/api/v1/health` responde `ok`.
- [ ] Nenhuma sessão de relay ativa: nenhuma tela está sendo transmitida (confira no PC e, se usava o celular, que o app parou de mostrar a tela).
- [ ] O cockpit web carrega de novo sem erros de console.
- [ ] O motivo da parada foi anotado (Passo 4 e registro abaixo).
- [ ] Se a parada foi por conteúdo sensível exposto: decida se precisa de alguma mudança (fechar o relay, mudar o que fica na tela) antes de usar o relay de novo.

## Rollback

A parada é reversível por desenho: religar o gateway volta ao estado normal.

1. Rode `scripts/zylos-start.sh` (ou suba o gateway como no Passo 5).
2. Espere o `GET /api/v1/health` responder `ok`.
3. Reabra o painel de visualização remota no cockpit para recriar a sessão (o WebSocket `/ws/computer-view/:session_id` é aceito de novo).
4. Valide no cockpit que a transmissão volta e que a entrada remota (se usada) responde.

**Quando acionar o rollback:** sempre que a parada foi por engano ou o problema já foi resolvido (Passo 4). Não há mudança em disco a reverter — o estado do relay era só memória.

## Registro do incidente

Anote no seu caderno de manutenção (não existe ainda um log de incidentes dedicado no repositório):

```markdown
### 2026-12-15 HH:MM
- Incidente: parada emergencial do relay de tela
- Motivo: (latência / conteúdo sensível / entrada não autorizada / travamento)
- Duração: (tempo com o relay fora)
- Resolução: (reinício do gateway / apenas fechou o visor)
- Pendência: (investigar causa / ajustar uso)
```

## Quando NÃO Usar Este POP

- O problema é de outro componente (navegador controlado pelo agente, sandbox, takeover de navegador) → veja a documentação de `crates/zylos-browser-takeover` e `crates/zylos-sandbox`; este POP cobre só o relay de tela de `crates/zylos-computer-view` e o WebSocket `/ws/computer-view/:session_id`.
- Você quer apenas verificar a saúde do sistema, sem parar nada → use `GET /api/v1/health` e `GET /api/v1/health/detalhada`; não reinicie.
- O gateway está fora e o daemon está tentando subir de novo sem parar → trate como problema do daemon (`apps/zylos-daemon`); este POP não cobre.
- Precisa encerrar UMA sessão específica sem derrubar o gateway → **não existe ainda** uma rota para isso; se for essencial, é uma melhoria a pedir ao zylos (nova rota no `computer_view_api`), não um procedimento.
- A parada foi por latência ou qualidade da transmissão, não por emergência → veja [`playbooks/pot-relay-quality-tuning.md`](./pot-relay-quality-tuning.md) e o alerta de latência em `docs/soar/soar-relay-latency-alert.md`.

## Componentes

- `apps/zylos-gateway/src/computer_view_api.rs` — rotas REST do computer view no gateway.
- `apps/zylos-gateway/src/lib.rs` — rota do WebSocket `/ws/computer-view/:session_id` e montagem do roteador.
- `crates/zylos-computer-view` — gerenciamento das sessões de visualização remota.
- `apps/zylos-gateway/src/relay_api.rs` e `apps/zylos-gateway/src/remote_input.rs` — relay e entrada remota (desligada por variável) e `celular/tela.rs` (tela do PC no celular).
- `apps/zylos-cockpit/src/components/phone_relay_panel.rs` — painel do relay no cockpit.
- `apps/zylos-daemon` — supervisor que mantém o gateway vivo e reinicia após queda.
- `scripts/zylos-start.sh`, `scripts/zylos-stop.sh` — scripts de religar/parar do repositório.

## Ver também

- [SOAR: Relay Latency Alert Response](../docs/soar/soar-relay-latency-alert.md)
- [PB-010: Configuração do WebRTC Relay para Phone Relay](pb-webrtc-setup.md)
- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](pop-desktop-controle-computador-emergencia.md)
- [POP — Revogação de Tokens do Relay do Desktop (Procedimento Operacional Padrão)](pop-relay-token-revoke.md)
