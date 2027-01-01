# POP — Controle Emergencial de Computer View (Procedimento Operacional Padrão)

**Versão:** 2.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`pb-computer-view-setup.md`](./pb-computer-view-setup.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-computer-view.md`](../runbooks/rb-zylos-computer-view.md)
**Público:** a dona do Zylos (uma pessoa que não programa) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 10-20 minutos

## Objetivo

Padroniza o que fazer quando você precisa interromper ou retomar o controle do desktop que o agente está usando na sessão de Computer View: parar a execução que está agindo no computador, encerrar a sessão de visualização remota travada e ligar ou desligar o recurso com segurança.

## O que o código faz hoje (importante ler antes)

- Computer View é o painel do cockpit (crate `crates/zylos-computer-view`) que mostra sessões de visualização remota do desktop do agente **com controle humano**. A rota do gateway é **`/ws/computer-view/:session_id`** (WebSocket, método `GET`).
- **Não existe ainda** uma rota REST do tipo `POST .../take-control`, `POST .../release-control` ou `DELETE .../sessions` no gateway. Se um documento antigo mandar usar essas rotas, está desatualizado: elas não existem.
- O controle humano real hoje acontece de dois jeitos: (1) pelo painel do cockpit ligado ao WebSocket de `/ws/computer-view/:session_id`; e (2) pelo **modo assistido do desktop**: uma barra "o agente está controlando seu computador" aparece na tela, e apertar **Esc** (atalho global) para tudo imediatamente — as próximas ações daquela execução são recusadas e o desktop pede ao gateway para cancelar a execução.
- Cada ação do agente no computador guarda um print em `<dados>/computador/<execução>/`, e o caminho vai para o rastro da execução — é a evidência para revisar o que aconteceu.
- Variáveis de configuração que existem: `ZYLOS_COMPUTER_VIEW_CAPTURE`, `ZYLOS_COMPUTER_VIEW_CAPTURE_MS`, `ZYLOS_COMPUTER_VIEW_INPUT`, `ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT`.

## Pré-Condições

- [ ] O gateway está no ar: `curl -s http://127.0.0.1:3000/api/v1/health` — espere `{"status":"ok",...}`. Se não responder, pare: este POP não serve para consertar o gateway (veja § Quando NÃO Usar).
- [ ] Você sabe identificar a execução problemática: abra o cockpit e veja a lista em `GET /api/v1/execucoes` (o painel de execuções mostra o que está rodando e o que está aguardando).
- [ ] Você está no PC onde o desktop Zylos roda (o Esc global e a barra só funcionam ali).
- [ ] Não é preciso backup: este procedimento não apaga dados, só cancela execuções e sessões.
- [ ] Sem equipe para avisar — é uso pessoal. Ignore qualquer passo de "notificar stakeholders".

## Procedimento (Passos Numerados)

### Passo 1: Parar a ação imediatamente com o Esc (30 segundos)

Se o agente está controlando o computador pelo desktop, aperte **Esc** no teclado. A barra "o agente está controlando seu computador" desaparece, as próximas ações dessa execução são recusadas e o desktop pede o cancelamento da execução ao gateway.

**Output esperado:** a barra some e a execução aparece como cancelada na lista de execuções do cockpit.
**Se falhar:** o agente não estava no modo assistido, ou a barra não está visível. Vá para o Passo 2.

### Passo 2: Cancelar a execução pelo cockpit (1 minuto)

Se o Esc não resolveu, ou você só tem o cockpit aberto, cancele a execução pela rota do gateway:

```bash
curl -X POST http://127.0.0.1:3000/execucoes/NOME-DA-EXECUCAO/cancelar
```

Troque `NOME-DA-EXECUCAO` pelo id que você viu no painel de execuções (`GET /api/v1/execucoes`).

**Output esperado:** resposta de sucesso da API; a execução aparece com estado "cancelada" no cockpit.
**Se falhar:** o id está errado ou a execução já terminou. Confirme o id na lista de execuções e repita. Sem rota de "forçar" além desta: se ficar presa, reinicie o gateway (§ Rollback, Passo R2).

### Passo 3: Revisar o que o agente fez (3-5 minutos)

Cada ação no computador guardou um print. Olhe a pasta de dados:

```bash
explorer "%USERPROFILE%\.zylos\computador"
```

(No desktop, o caminho exato aparece em Preferências → pasta de dados; as capturas ficam em `<dados>/computador/<execução>/`.)

**Output esperado:** pastas nomeadas por execução, com imagens PNG das telas que o agente viu e causou.
**Se falhar:** a pasta não existe — ou o controle do computador nunca foi ligado (nada para revisar), ou a captura está desligada (`ZYLOS_COMPUTER_VIEW_CAPTURE`). Verifique a variável no ambiente do gateway.

### Passo 4: Encerrar a sessão de Computer View travada (2-3 minutos)

Se a visualização remota no cockpit ficou congelada ou irresponsiva: **não existe rota para encerrar uma sessão individual** ainda. O jeito disponível é reiniciar o gateway, o que encerra as sessões WebSocket de `/ws/computer-view/:session_id` de uma vez (§ Rollback, Passo R2). Depois da reinicialização, abra o Computer View de novo no cockpit — ele recria a sessão.

**Output esperado:** após a reinicialização, o painel de Computer View abre uma sessão nova e funciona.
**Se falhar:** rode o diagnóstico do desktop (comando `gerar_diagnostico` do app, no menu de Preferências) e veja os logs em "Abrir pasta de logs".

### Passo 5: Devolver o uso normal ao agente (1 minuto)

Depois de resolvido, não há "release" a fazer: a execução cancelada não volta. Se quiser que o agente continue o trabalho, **bifurque** a execução para uma nova tentativa:

```bash
curl -X POST http://127.0.0.1:3000/execucoes/NOME-DA-EXECUCAO/bifurcar
```

**Output esperado:** um novo id de execução é criado com o contexto da anterior.
**Se falhar:** o id da execução antiga está errado; confirme com `GET /api/v1/execucoes`.

## Validação Pós-Execução

- [ ] Nenhuma execução do agente continua "ativa" no painel de execuções do cockpit.
- [ ] A barra de controle assistido não está mais na tela.
- [ ] `curl -s http://127.0.0.1:3000/api/v1/health` responde `{"status":"ok",...}`.
- [ ] O painel de Computer View do cockpit abre e mostra a sessão (ou nenhuma sessão, se você desligou o recurso).
- [ ] Os prints de `<dados>/computador/<execução>/` foram revisados e a causa foi anotada (próxima seção).
- [ ] Se a causa foi uma ação perigosa, crie uma regra de gancho para impedir que se repita (CLI: `zylos ganchos`; rota: `POST /ganchos/aprovar` — veja o runbook `runbooks/rb-zylos-computer-view.md`).

## Rollback

**Quando acionar:** se depois do procedimento o agente voltar a agir sem querer, se a sessão de Computer View continuar travada, ou se você desligou algo e precisa voltar atrás.

### Passo R1: Reverter cancelamento

Um cancelamento não tem volta por rota. A única forma de continuar o trabalho é bifurcar uma execução nova (Passo 5). Não tente "des-cancelar": não existe rota para isso.

### Passo R2: Reiniciar o gateway

Pelo desktop: menu da bandeja → abrir Zylos → botão de reiniciar o gateway. Ou simplesmente feche e reabra o app Zylos — ele sobe o gateway embutido e cuida de mantê-lo vivo (o daemon `zylos-daemon` também reinicia o processo quando ele cai).

**Output esperado:** `curl -s http://127.0.0.1:3000/api/v1/health` volta a responder `{"status":"ok",...}` em até ~1 minuto.
**Se falhar:** rode o diagnóstico do desktop e consulte [`runbooks/rb-zylos-computer-view.md`](../runbooks/rb-zylos-computer-view.md).

### Passo R3: Desligar ou religar a entrada/captura do Computer View

Se o recurso é a fonte do problema, desligue a captura ou a entrada no ambiente do gateway (`ZYLOS_COMPUTER_VIEW_CAPTURE` e `ZYLOS_COMPUTER_VIEW_INPUT` como `0`) e reinicie o gateway (Passo R2). Para voltar, remova ou religue as variáveis e reinicie de novo. Se a causa está no controle pelo desktop, desligue "controle do computador" em Preferências (`definir_controle_computador`).

**Output esperado:** o painel de Computer View deixa de criar sessões (ou volta a criar, se religado).
**Se falhar:** confirme que a variável foi escrita no ambiente correto do gateway antes da reinicialização.

**Notificação:** não se aplica — sistema de uso pessoal, sem equipe de plantão.

## Quando NÃO Usar Este POP

- O gateway não responde em `/api/v1/health` → este POP não conserta o gateway; use o runbook do componente ([`runbooks/rb-zylos-computer-view.md`](../runbooks/rb-zylos-computer-view.md)) e o diagnóstico do desktop.
- O problema é uma aprovação pendente que você quer decidir → use o cartão de aprovações do cockpit (`GET /aprovacoes`, `POST /aprovacoes/:id/decidir`), não o controle emergencial.
- Você quer uma regra permanente do tipo "nunca enviar para fora sem teste verde" → crie um gancho (`zylos ganchos`), não use este POP.
- O agente travou numa tarefa comum sem envolver o computador → cancele direto no cockpit (`POST /execucoes/:id/cancelar`); o Passo 1 e o Passo 4 são desnecessários.
- O problema envolve violação de segurança no controle do computador (ação fora do que foi pedido, acesso a campo de senha) → use [`docs/soar/soar-computer-control-breach.md`](../docs/soar/soar-computer-control-breach.md).
- Você quer tomar controle de outro computador via VNC ou dar comandos administrativos de sessão (`take-control`, `release-control`) → **não existe ainda** no código; não tente rotas que não estão no gateway.

## Registro do incidente

Depois de usar este POP por causa de um incidente (ação não autorizada, sessão travada), anote em uma linha do seu caderno local: data, o que o agente fez, quanto tempo durou o controle humano, e o que mudou (execução cancelada, variável desligada, gancho criado). Os prints de `<dados>/computador/` servem como evidência — use `GET /execucoes/:id/rastro` para ver o rastro completo da execução.

## Ver também

- [POP — Parar bot que controla o celular e revogar o pareamento (Procedimento Operacional Padrão)](pop-celular-parar-controle.md)
- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](pop-desktop-controle-computador-emergencia.md)
