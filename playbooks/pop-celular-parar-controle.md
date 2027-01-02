# POP — Parar bot que controla o celular e revogar o pareamento (Procedimento Operacional Padrão)

**Versão:** 1.2
**Data:** 2026-12-24
**Playbook Relacionado:** [`playbooks/pb-incidente-seguranca.md`](./pb-incidente-seguranca.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-celular.md`](../runbooks/rb-zylos-celular.md)
**Público:** a dona do PC (que não programa) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 5-10 minutos

## Objetivo
Este POP padroniza a parada de emergência de um bot que está controlando o celular pela porta do celular do zylos (`ZYLOS_CELULAR=1`, porta TLS em `0.0.0.0:3918`) e a revogação do pareamento do aparelho Android.

## Pré-Condições
Antes de começar, confira cada item. Se algum falhar, resolva antes ou pule para o § Rollback.
- [ ] O gateway está no ar: `curl http://127.0.0.1:3000/api/v1/health` responde 200 (esperado: um JSON com estado saudável).
- [ ] Você consegue abrir um terminal no PC (PowerShell) e rodar comandos `curl`.
- [ ] Você sabe o nome do bot que está controlando o celular (se não sabe, o Passo 1 descobre pela lista de execuções).
- [ ] Não é preciso backup: este procedimento não apaga dados, só cancela uma execução e desliga/revoga o acesso do celular.

## Procedimento

### Passo 0: Com o celular na mão, toque em Parar (3 segundos)
Se o bot usa o celular pelo app do zylos, há uma notificação fixa com o botão **Parar**. Ele desliga o controle na hora, sem PIN, e o bot recebe um erro na próxima ação.
**Output esperado:** a notificação some e a aba **Celular** do app mostra o controle desligado.
**Se falhar** (ou se o celular não está com você): no computador, abra a aba do celular no cockpit e desligue **Bots podem usar este celular** no aparelho. Depois siga o Passo 1.

### Passo 1: Encontrar a execução que o bot está rodando (1 minuto)
```bash
curl -s http://127.0.0.1:3000/execucoes
```
**Output esperado:** uma lista JSON de execuções. Ache a execução ativa do bot suspeito (estado em andamento). Anote o `id` dela. Se a lista não mostrar claramente quem controla o celular, veja também os eventos: `curl -s http://127.0.0.1:3000/execucoes/:id/eventos` (troque `:id` pelo id anotado).
**Se falhar:** gateway fora do ar → vá para § Rollback (Passo R2), que desliga a porta do celular sem precisar do gateway respondendo.

### Passo 2: Cancelar a execução do bot (1 minuto)
```bash
curl -X POST http://127.0.0.1:3000/execucoes/:id/cancelar
```
**Output esperado:** resposta de sucesso do gateway e a execução passa a estado cancelado. Confirme consultando de novo o Passo 1: a execução não deve mais aparecer como em andamento.
**Se falhar:** repita o pedido uma vez; persistindo, vá para § Rollback (Passo R1), que desliga a porta do celular e corta o acesso mesmo com a execução viva.

### Passo 3: Revogar o pareamento do aparelho (1 minuto)
No computador, abra a aba do celular no cockpit, ache o aparelho na lista e clique em **Revogar**. O app perde a conexão em segundos e volta para a tela de parear. Com o celular na mão, **Desparear do PC** na aba **Celular** do app faz o mesmo.
**Output esperado:** o aparelho sai da lista de pareados.
**Se falhar:** use **Trocar identidade do PC**, que invalida TODOS os aparelhos pareados (SEGURANCA E5), ou desligue a porta (Passo R1), que corta todo acesso do celular imediatamente.

### Passo 4: Conferir que nada mais sai pela porta do celular (1 minuto)
```bash
curl -s https://127.0.0.1:3918/api/v1/celular/eu --insecure
```
**Output esperado:** 401 com `erro: "aparelho"` (token revogado) ou conexão recusada (porta desligada no Rollback). Qualquer resposta de dados válidos significa que a revogação não funcionou → repita o Passo 3 ou vá para § Rollback.

### Passo 5: Fechar a vulnerabilidade para não repetir (2 minutos)
Com a porta do celular ligada (`ZYLOS_CELULAR=1`), qualquer aparelho que parear de novo volta a ter acesso. Depois de um susto, desligue a chave **"Permitir acesso do celular"** no desktop (ela controla `ZYLOS_CELULAR`), ou reinicie o gateway sem essa variável. A porta só volta quando você quiser parear de novo e gerar um QR novo.
**Output esperado:** a porta `3918` não responde mais; o `curl` do Passo 4 dá conexão recusada.
**Se falhar:** confira que o gateway foi de fato reiniciado sem `ZYLOS_CELULAR=1`.

## Validação Pós-Execução
- [ ] `curl http://127.0.0.1:3000/api/v1/health` responde 200.
- [ ] `GET /execucoes` não mostra mais a execução cancelada como ativa.
- [ ] A porta `3918` está desligada ou recusa o aparelho com 401.
- [ ] O celular parou de reagir a ações do bot (teste tocando no app: nada muda no PC).
- [ ] O gateway registrou os eventos da execução cancelada; confira em `curl -s http://127.0.0.1:3000/execucoes/:id/eventos`.

## Rollback
**Quando acionar:** o procedimento travou no meio (gateway não responde, cancelamento não aceita, revogação não funciona) e você precisa cortar o acesso do celular AGORA, mesmo quebrando o pareamento por completo.

- **R1 — Desligar a porta do celular na hora:** feche o gateway e o daemon (`zylos-stop.sh`, ou feche o zylos pelo desktop) e reinicie-os SEM `ZYLOS_CELULAR=1`. A porta `3918` não sobe e nenhum aparelho tem acesso. Isso reverte a parte "celular" do sistema; o resto do zylos volta a funcionar normalmente em `127.0.0.1:3000`. Para revogar de vez (e não só desligar), depois use o botão **"Trocar identidade do PC"** no desktop, que invalida todos os aparelhos.
- **R2 — Se o cancelamento falhou mas o gateway está de pé:** desligue a porta (R1) e, quando o gateway estiver saudável, repita o Passo 2 para cancelar a execução.
- **R3 — Voltar atrás (reverter o rollback):** ligue de novo **"Permitir acesso do celular"** no desktop e gere um QR novo no app (`POST /api/v1/celular/parear` é feita pelo app com o código do QR). Isso recria o pareamento; a execução cancelada precisa ser reaberta à mão pelo cockpit.

Valide o rollback com: `curl https://127.0.0.1:3918/api/v1/celular/eu --insecure` → deve dar conexão recusada (porta desligada) ou 401 de aparelho revogado.

Notificações: neste sistema não há plantão nem canal corporativo; avise a você mesma anotando o ocorrido. Se quiser registrar a falha para virar teste no futuro, o caminho do projeto é transformar o caso em regressão (`crates/zylos-regressao`).

## Quando NÃO Usar Este POP
- O bot não está usando o celular, só está lento ou travado → cancele direto pela execução no cockpit; não mexa no pareamento.
- O problema é o controle do COMPUTADOR (visão remota de tela de PC, não celular) → veja [`playbooks/pop-computer-control-emergency.md`](./pop-computer-control-emergency.md) e [`playbooks/pop-desktop-controle-computador-emergencia.md`](./pop-desktop-controle-computador-emergencia.md).
- Você quer revogar um pareamento de DESKTOP (relay do Hermes), não do celular → veja [`playbooks/pop-relay-token-revoke.md`](./pop-relay-token-revoke.md).
- Quer apenas impedir que o app veja dados, sem emergência → desligue "Permitir acesso do celular" no desktop; não precisa deste POP inteiro.

## Ver também


