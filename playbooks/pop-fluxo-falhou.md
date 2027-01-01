# POP — Fluxo ou rotina falhou (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-fluxos.md / **Público:** a pessoa dona do sistema e o próprio agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo

- Identificar o fluxo ou a rotina que falhou.
- Ver o que aconteceu na execução.
- Corrigir a causa e rodar de novo.
- Voltar atrás se a correção não resolver.

## 2. Pré-condições

- [ ] O gateway está rodando.
- [ ] Você sabe o nome do fluxo ou o nome da rotina.
- [ ] Você sabe o id da execução, se houver.
- [ ] Você tem o terminal aberto.

## 3. Procedimento

1. Abra o cockpit web e vá para a tela de fluxos.
- Deve aparecer a lista de fluxos.
- Se a lista não aparecer, confira se o gateway está rodando.
- Se o gateway não estiver rodando, rode `zylos-cli servico iniciar`.
- Se ainda não aparecer, rode `zylos-cli status` e veja o que ele mostra.

2. Abra o fluxo que falhou.
- Deve aparecer o desenho do fluxo e o histórico de execuções.
- Se o fluxo não aparecer, confira o nome digitado.
- Se o nome estiver certo e o fluxo não aparecer, pare e peça ajuda.

3. Abra a execução que falhou.
- Deve aparecer o estado da execução e os eventos dela.
- Se a execução não aparecer, confira o id da execução.
- Se o id estiver certo e a execução não aparecer, pare e peça ajuda.

4. Leia os eventos da execução para achar onde parou.
- Deve aparecer o passo em que houve falha.
- Se nenhum passo mostrar falha, confira se a execução ainda está rodando.
- Se estiver rodando, espere terminar antes de seguir.

5. Se o fluxo usa um bloco portão, confira o arquivo `check.md` da pasta do fluxo.
- A primeira linha deve ser `pass` ou `fail: motivo`.
- Se a primeira linha for `fail: motivo`, o fluxo parou por causa desse motivo.
- Se o arquivo não existir, pare e peça ajuda.

6. Se a falha for de um gatilho, confira o arquivo `.zylos/gatilhos.toml`.
- Deve aparecer o gatilho com o id do fluxo que falhou.
- Se o gatilho não estiver no arquivo, o fluxo não foi chamado por gatilho.
- Se o gatilho estiver no arquivo e não disparou, confira o tipo do gatilho.

7. Se a falha for de uma rotina gravada, rode `zylos-cli rotina repetir <NOME>`.
- Deve aparecer a rotina rodando sem ninguém.
- Se a rotina falhar de novo, anote o passo em que parou.
- Se a rotina não existir, rode `zylos-cli rotina gravar <NOME> <URL>` para gravar de novo.

8. Corrija a causa encontrada e rode o fluxo de novo.
- Deve aparecer uma nova execução.
- Se a nova execução falhar no mesmo passo, a causa ainda não foi corrigida.
- Se a nova execução concluir, o problema foi resolvido.

## 4. Validação

- A nova execução conclui sem parar no mesmo passo.
- O passo que falhava antes agora passa.
- Se o fluxo usa um bloco portão, a primeira linha de `check.md` é `pass`.
- Se a rotina foi regravada, ela roda com `zylos-cli rotina repetir <NOME>` sem parar.

## 5. Como voltar atrás

- Se a correção piorou o fluxo, volte para a versão anterior do fluxo.
- As versões ficam em `ZYLOS_FLUXOS_DIR`, no padrão `~/.zylos/fluxos`.
- Cada versão fica em `<id>/vN.json`.
- Para abrir uma versão anterior, use `?versao=N` na rota `GET /api/v1/fluxos/:id`.
- Se a rotina foi regravada, grave de novo com `zylos-cli rotina gravar <NOME> <URL>`.

## 6. Quando parar e pedir ajuda

- O fluxo não aparece no cockpit.
- A execução não aparece no histórico.
- A nova execução falha no mesmo passo depois da correção.
- O arquivo `check.md` não existe e o fluxo parou sem motivo claro.
- O gatilho está no arquivo `.zylos/gatilhos.toml` e não dispara.

## 7. Itens cobertos

- 25.1b — Fluxos visuais com passo a passo e execução.
- 34.12 — Gatilhos por evento em `.zylos/gatilhos.toml`.
- 35.9 — Rotina por demonstração gravada no navegador.
- 45.3 — Bloco portão que lê `check.md`.
- 45.4 — Saída de cada etapa gravada como arquivo editável em `output/`.
- 59.6 — Vigia de arquivos para os gatilhos.
- 78.13 — Acordar o bot quando um comando demorado avisa.

## Ver também

- [Runbook: fluxos, gatilhos, rotinas, etapas com contrato, execução em leque (zylos)](../runbooks/rb-zylos-fluxos.md)
