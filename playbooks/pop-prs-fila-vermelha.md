# POP — Fila de merge (trem) vermelha ou travada (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-15
**Playbook Relacionado:** `docs/fila-de-prs.md`
**Runbook Relacionado:** não existe ainda (não há runbook para a fila de PRs no código)
**Público:** a própria pessoa (Victor) e o agente zylos que executa o procedimento
**Tempo Estimado:** 15-40 minutos

## Objetivo
Padronizar o que fazer quando a fila de merge (trem) dos PRs do próprio zylos fica vermelha ou travada: conferir o estado, descobrir qual PR é o culpado, tirá-lo do trem e destravar a fila.

## Pré-Condições
- [ ] O gateway está de pé: `zylos diagnostico` responde sem erro, ou `GET /api/v1/health` em `http://127.0.0.1:3000` responde ok.
- [ ] A fila tem configuração: o arquivo `%USERPROFILE%\.zylos\prs\config.json` existe e declara `repositorio`, `comando_teste`, `login_zylos` e `logins_victor`.
- [ ] O token do GitHub está disponível na variável `ZYLOS_GITHUB_TOKEN` (ou `GITHUB_TOKEN`), sem estar vazio.
- [ ] O clone dedicado da fila existe em `%USERPROFILE%\.zylos\prs\repo` (se não existir, rode `zylos prs clonar --url https://github.com/dono/nome` uma vez).
- [ ] Não há outra rodada da fila em andamento ao mesmo tempo (uma pessoa só: espere a rodada atual terminar antes de agir).

## Procedimento (Passos Numerados)

### Passo 1: Ver o estado da fila (2 minutos)
```bash
zylos prs estado
```
**Output esperado:** a lista de sims dados, merges conferidos e o gasto do dia com modelos. Preste atenção em dois campos: `congelado` (o commit do master que congelou a fila) e `pedidos` (PRs verdes esperando o seu sim).
**Se falhar:** arquivo de estado ausente é normal (fila nova); erro de leitura do `config.json` volta às Pré-Condições.

### Passo 2: Rodar uma rodada de olho, sem mudar nada (10 minutos)
```bash
zylos prs rodar --simular
```
**Output esperado:** um relatório em português dizendo o que a fila faria: quem pode entrar, qual lote ficou vermelho, quais testes falharam e quem é o suspeito. Nada é mergeado, enviado ou comentado.
**Se falhar:** rode sem `--simular` para ver o erro de verdade; erro de rede do GitHub volta a este passo após conferir o token nas Pré-Condições.

### Passo 3: Entender por que está vermelha (5 minutos)
Leia o relatório do Passo 2 e classifique o motivo:
- **Master vermelho de verdade (54.14):** o relatório diz `congelado` com o commit. A fila já abre sozinha um PR de reversão; ele precisa do seu sim (vá ao Passo 6).
- **Falha passageira de CI:** rede, fila cancelada, runner perdido. O vigia roda de novo uma vez sozinho; espere a próxima rodada automática.
- **Falha da máquina do CI:** comando sumido, disco cheio, limite de chamadas. Não é culpa de PR nenhum; não investigue PR, espere o CI da forja voltar.
- **Falha real no código:** um teste quebrou. A divisão ao meio da fila (item 37.1) já isola o PR culpado na rodada automática; veja o Passo 4.
- **Conflito de lógica:** o PR não junta com o master e o conflito não é de lista simples. O PR fica para revisão; não tente resolver sozinho (Passo 4).

### Passo 4: Acompanhar o isolamento do PR culpado (10 minutos)
Você não tira o PR culpado do trem à mão: em qualquer rodada (a automática do daemon ou a que você dispara), a fila testa o lote em cima do master, divide ao meio até achar o culpado, devolve o motivo a ele e deixa os outros entrarem. Seu papel é disparar (ou esperar) a rodada e conferir no relatório:
```bash
zylos prs rodar
```
**Output esperado:** o relatório mostra os PRs bons entrando na ordem e o culpado separado com o motivo (nomes dos testes que falharam, sem segredos).
**Se falhar:** se o mesmo PR voltar a quebrar rodadas seguidas e estiver preso esperando o seu sim, retire o sim dele (Passo 5); isso o tira da lista de pedidos, e a fila deixa de considerar o PR.

### Passo 5: Tirar do trem o PR preso em pedido de sim (3 minutos)
Se um PR está travado esperando o seu sim e você decidiu não aceitá-lo:
```bash
zylos prs nao <numero>
```
**Output esperado:** confirmação de que o sim do PR `<numero>` foi retirado; o PR sai da lista de pedidos no próximo `zylos prs estado`.
**Se falhar:** confira o número com `zylos prs estado`; número inexistente só devolve erro e não muda nada.

### Passo 6: Descongelar a fila (master vermelho) (10 minutos)
1. Veja no `zylos prs estado` o commit que congelou.
2. Confirme que existe um PR de reversão aberto pela própria fila (ela abre sozinha; o merge da reversão também precisa do sim).
3. Dê o sim para a reversão:
```bash
zylos prs sim <numero-da-reversao>
```
**Output esperado:** confirmação do sim preso ao commit atual da reversão. Na próxima rodada, o master volta ao verde e o relatório avisa que a fila destravou.
**Se falhar:** se não houver PR de reversão aberto, rode `zylos prs rodar` de novo (a rodada confere o master e abre a reversão); se o master seguir vermelho sem reversão, anote o motivo no relatório da rodada para o caso virar um caso de regressão depois.

## Validação Pós-Execução
- [ ] `zylos prs estado` não mostra mais `congelado` (ou mostra o motivo resolvido).
- [ ] `zylos prs rodar --simular` mostra o trem andando: PRs bons prontos para merge, culpado isolado.
- [ ] Uma `zylos prs rodar` real termina com o master verde após os merges conferidos.
- [ ] O gasto do dia em modelos, em `zylos prs estado`, ficou dentro do teto configurado.
- [ ] O que aprendeu com a falha foi registrado (o pior teste instável é avisado uma vez por dia pela própria fila).

## Rollback
**Quando acionar:** se depois de tirar o PR culpado ou dar sim à reversão o master continuar vermelho por duas rodadas seguidas.
1. Confirme que a fila não fez merge novo: rode `zylos prs rodar --simular` e confira que nenhum merge é proposto.
2. Retire qualquer sim dado por engano nesta execução com `zylos prs nao <numero>`.
3. Se um merge ruim entrou no master, a própria fila abre a reversão (54.14): dê sim a ela como no Passo 6.
4. Valide: `zylos prs estado` sem merges pendentes não conferidos e master de volta ao verde.
**Notificação:** registre no relatório da rodada (o próprio zylos guarda em `estado.json` os avisos já mandados, para não repetir).

## Quando NÃO Usar Este POP
- O problema é um PR que afrouxa testes (asserts sumidos, teste ignorado): isso já é barrado pela regra do anti-eco e pede o seu sim com motivo; espere o pedido, não rode este POP.
- O problema é um PR editando `docs/TRACKRECORD.md` direto: a lição da fila já avisa o autor; não mexa na fila.
- Falha de CI é da máquina (comando sumido, disco cheio): não investigue PR nem rode este POP além do Passo 3.
- O trem nunca foi configurado: comece por `docs/fila-de-prs.md` e pelo modelo de `config.json`, não por este POP.
- Você quer revisar o código de um PR em detalhe: use o marcador de revisão (`zylos-revisao conferir`), não este POP.

## Ver também

- [Runbook: checagens automáticas do CI pelo `cargo xtask`](../runbooks/rb-zylos-checagens-ci.md)
