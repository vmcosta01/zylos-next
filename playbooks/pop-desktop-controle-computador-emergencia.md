# POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-01
**Playbook Relacionado:** [`incident-response.md`](../arquivo/operacao/playbooks/incident-response.md), [`soar-guardrail-enforcement.md`](./soar-guardrail-enforcement.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-desktop-app.md`](../runbooks/rb-zylos-desktop-app.md) (§3.4)
**SOAR:** [`soar-computer-control-breach.md`](../docs/soar/soar-computer-control-breach.md) [VERIFICAR: escrito para o Computer View/VNC; não automatiza este POP]
**Plano/Status:** [PLANO-100 §F19, Bloco G](../docs/PLANO-100.md#bloco-g-opcional-diferencial-controle-do-computador-pelo-agente) · [TRACKRECORD 19.G1–19.G3](../docs/TRACKRECORD.md#f19--app-desktop-completo)
**Público:** Qualquer pessoa sentada no computador (Júnior inclusive), Tech Lead para a análise
**Tempo Estimado:** parar: segundos · desligar: 1–2 minutos · preservar evidência: 5–10 minutos

> Este POP é do **controle do computador pelo app desktop** (ferramentas `computador.*`, 19.G).
> O controle de sessões **Computer View/VNC** do gateway tem POP próprio:
> [`pop-computer-control-emergency.md`](./pop-computer-control-emergency.md).

---

## 1. Objetivo

Parar imediatamente um agente que está usando mouse, teclado ou tela deste computador, desligar o recurso por completo e preservar o que aconteceu para análise.

## 2. Pré-Condições

Este é um POP de emergência: **não espere nenhuma pré-condição para o Passo 1**. Para os passos seguintes:

- [ ] Você está fisicamente no computador (o controle é local; não há como parar remotamente)
- [ ] Sabe onde fica a pasta de dados: `%APPDATA%\Zylos` (Windows), `~/.local/share/Zylos` (Linux), `~/Library/Application Support/Zylos` (macOS) — ou o caminho em `pasta-de-dados.txt` se os dados foram movidos

**Sinais de que este POP se aplica:** a barra "Zylos: o agente está controlando o computador" está à vista e o agente faz algo que você não quer; o mouse ou o teclado se mexem sozinhos; uma janela de senha, banco ou Pix foi alvo; o agente insiste numa janela que não é a dos apps liberados.

## 3. Procedimento

### Passo 1: PARAR (imediato, < 1 s)
Aperte **`Esc`** (atalho global enquanto a barra está visível) **ou** clique em **"Parar"** na barra do topo.
**Output esperado:** a barra some; notificação "Controle do computador parado. A execução foi cancelada."; as próximas ações daquela execução são recusadas e o desktop pede ao gateway para cancelar a execução (`POST /api/v1/execucoes/:id/cancelar`). Medido no 19.G2: parada em 0,9 s.
**Se o `Esc` não fizer nada:** o atalho pode não ter sido registrado (log: "Esc para parar o controle não registrado") → use o botão "Parar"; se a barra não estiver acessível → Passo 2B.

### Passo 2A: Desligar o recurso (1–2 min)
Preferências → "Controle do computador" → desmarcar **"Ligar o controle do computador (reinicia o gateway)"**.
**Output esperado:** o gateway embutido reinicia **sem** `ZYLOS_COMPUTADOR_URL`/`ZYLOS_COMPUTADOR_TOKEN`; as ferramentas `computador.*` deixam de existir para todos os bots; `desktop.json` passa a ter `"controle_computador": {"ligado": false, ...}`.
**Se as Preferências não abrirem:** Passo 2B.

### Passo 2B: Fechar tudo (se 1 ou 2A falharem) (1 min)
Bandeja → **Sair** (ou `Ctrl+Q` na janela). Fechar o app encerra o gateway embutido e, com ele, a execução.
**Output esperado:** nenhum processo `zylos-desktop` nem `zylos-gateway`.
**Se o app não responder:** no Windows, encerrar pelo Gerenciador de Tarefas os processos `zylos-desktop.exe` e `zylos-gateway.exe` (ou `taskkill /IM zylos-desktop.exe /F` e `taskkill /IM zylos-gateway.exe /F`); no Linux, `pkill zylos-desktop` e `pkill zylos-gateway`.
Depois, **antes de reabrir**, edite `<dados>/desktop.json` e ponha `"ligado": false` dentro de `"controle_computador"` (o recurso volta desligado na próxima partida).

### Passo 3: Revogar o que liberou a ação (2 min)
- Se uma aprovação foi dada com "lembrar", revogar a regra: caixa única, `GET /api/v1/aprovacoes/regras` → `POST /api/v1/aprovacoes/regras/:id/revogar` ([`rb-zylos-aprovacao-unica.md` §4.4](../runbooks/rb-zylos-aprovacao-unica.md)). No desktop o gateway exige o token do app: faça pela interface de aprovações.
- Tirar o app do bot em Preferências → "Controle do computador" (botão "Tirar") e conferir os "Títulos bloqueados".
- No mesmo lugar, desmarcar "Computador inteiro" e tirar as pastas liberadas do bot, se houver. Um arquivo que o bot apagou está na Lixeira do Windows; a versão anterior de um arquivo editado fica ao lado dele.
- Se preciso, tirar `computador.*` de `[ferramentas] permitidas` no `bot.toml` do bot.
**Output esperado:** o bot não tem mais app nem pasta liberados, nem o modo "Computador inteiro", nem regra ativa para `computador.*`.

### Passo 4: Preservar evidência (5–10 min)
Copie, sem editar, para uma pasta de incidente:
- `<dados>/computador/<id da execução>/` — um print por ação, se a pessoa escolheu guardar nas Preferências (de fábrica não fica nenhum);
- `<dados>/logs/desktop-<data>.log` e `gateway-<data>.log` (UTC);
- o zip de Preferências → Ajuda → "Gerar diagnóstico";
- a exportação do livro de evidências da execução ([`pop-evidencias-verificacao-independente.md`](./pop-evidencias-verificacao-independente.md)) [VERIFICAR: com o gateway embutido a exportação exige o token do processo; alternativa é copiar `~/.zylos/evidencias.db` com o app fechado].
**Output esperado:** pasta de incidente com prints, logs, zip e livro, cada arquivo com `sha256` anotado.

## 4. Validação Pós-Execução

- [ ] Barra de controle não está visível e o mouse/teclado não se movem sozinhos
- [ ] Preferências → "Controle do computador" desmarcado (ou `desktop.json` com `"ligado": false`)
- [ ] A execução aparece como cancelada no cockpit (Execuções)
- [ ] Nenhuma regra ativa de aprovação para `computador.*` (`/aprovacoes/regras`)
- [ ] Evidências do Passo 4 guardadas
- [ ] Senhas digitadas ou telas sensíveis expostas durante o incidente → trocar as senhas afetadas

## 5. Rollback (religar o controle depois da análise)

**Gatilho:** causa entendida e corrigida (app liberado errado, título faltando em `titulos_bloqueados`, bot com permissão demais), com decisão registrada pelo Tech Lead.

1. Preferências → "Controle do computador" → marcar "Ligar o controle do computador (reinicia o gateway)".
2. "Liberar apps para este bot" só com os apps necessários; acrescentar títulos bloqueados que faltaram.
3. Conferir `[ferramentas] permitidas` do bot (só o bot que precisa).
4. **Validação pós-rollback:** uma tarefa de teste num app liberado (ex.: Bloco de Notas) pede aprovação, a barra aparece, e o `Esc` para em menos de 1 s.
5. **Notificar:** registrar no TRACKRECORD (diário) o incidente, a causa e a mudança de regra.

Se a causa não for entendida, **não religar**.

## 6. Quando NÃO Usar Este POP

- Sessões de Computer View/VNC no gateway (`/api/v1/computer-view/...`) → [`pop-computer-control-emergency.md`](./pop-computer-control-emergency.md)
- Controle remoto pelo relay/WebRTC → [`pop-relay-emergency-stop.md`](./pop-relay-emergency-stop.md)
- Agente pedindo aprovação de `computador.*` que você só quer negar → negue o cartão/notificação ([`pop-approval-decide.md`](./pop-approval-decide.md))
- Execução sem controle do computador que precisa parar → cancelar a execução (`zylos-cli task cancel <id>` num gateway sem token de processo)

## Ver também

- [POP — Parar bot que controla o celular e revogar o pareamento (Procedimento Operacional Padrão)](pop-celular-parar-controle.md)
