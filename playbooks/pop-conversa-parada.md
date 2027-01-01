# POP — conversa parou, cortou ou repete (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-retomada.md, runbooks/rb-zylos-chat.md / **Público:** a pessoa dona do sistema e o próprio agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo

- [ ] Confirmar se a conversa parou, cortou ou repete, sem mandar a mesma mensagem duas vezes.
- [ ] Ver o que aconteceu na última execução antes de mexer em qualquer coisa.
- [ ] Retomar a conversa de onde parou, quando o código oferece um caminho para isso.

## 2. Pré-condições

- [ ] O gateway responde em `GET /api/v1/health`.
- [ ] Você sabe qual conversa parou, cortou ou repete.
- [ ] Você não enviou a mesma mensagem duas vezes seguidas.

## 3. Procedimento

1. Abra a conversa no cockpit web ou no app de celular e leia a última resposta.
- Se a resposta terminar no meio de uma frase, ou se o bot avisou que a resposta foi cortada, vá ao passo 2.
- Se a resposta repetir a mesma frase ou a mesma chamada várias vezes, vá ao passo 2.
- Se a resposta não apareceu, vá ao passo 2.

2. Liste as execuções recentes para achar a última:
`zylos-cli execucao listar`
- Se aparecer a execução da conversa, anote o id dela e vá ao passo 3.
- Se não aparecer nenhuma execução, o gateway pode estar fora do ar. Vá ao passo 6.

3. Veja os detalhes dessa execução:
`zylos-cli execucao descrever <ID>`
- Se o estado for `rodando` e aparecer `esperando_provedor_ate`, o provedor de IA está fora do ar. Não mande de novo: a execução continua sozinha quando ele voltar, ou falha quando a espera acabar.
- Se o estado for `aguardando_aprovacao`, o bot está esperando você aprovar ou recusar. Vá ao passo 4.
- Se o estado for `resultado_desconhecido`, uma ação ficou no meio de uma queda. Vá ao passo 5.
- Se o estado for `sem_entrega`, a tarefa terminou sem a entrega declarada. Vá ao passo 5.
- Se o estado for `sem_verificacao`, o bot terminou sem rodar os testes depois da última mudança. Vá ao passo 5.
- Se o estado for `truncada`, a resposta foi cortada no limite de saída. Vá ao passo 5.
- Se nenhum desses estados aparecer, vá ao passo 6.

4. Decida a aprovação ou a recusa:
`zylos-cli bot decidir <EXECUCAO> --recusar --motivo <MOTIVO>`
- Se o bot continuar depois da sua decisão, a conversa retomou. Vá ao passo 7.
- Se o bot não continuar, vá ao passo 6.

5. Leia o que falta e continue a conversa no chat, sem reenviar a mensagem anterior.
- Se o estado for `sem_verificacao`, peça para o bot rodar `testes.rodar` depois da última mudança e só então terminar.
- Se o estado for `sem_entrega`, peça para o bot deixar pronta a entrega declarada no início.
- Se o estado for `truncada`, peça para o bot continuar de forma mais curta.
- Se o bot repetir a mesma chamada várias vezes, espere o aviso de repetição e mande uma orientação nova, por exemplo pedindo outra abordagem.
- Se o bot não responder à orientação, vá ao passo 6.

6. Confira o serviço e o estado do gateway:
`zylos-cli servico estado`
- Se o serviço estiver rodando e o gateway responder, volte ao passo 2 e confira outra execução.
- Se o serviço não estiver rodando, rode `zylos-cli servico iniciar` e volte ao passo 2.

7. Confira se a conversa voltou a responder:
`zylos-cli execucao descrever <ID>`
- Se o estado for concluída, a conversa voltou. Encerre o procedimento.
- Se o estado ainda for de espera, volte ao passo 4.

## 4. Validação

- [ ] A última execução da conversa aparece em `zylos-cli execucao listar`.
- [ ] O estado da execução foi conferido com `zylos-cli execucao descrever <ID>`.
- [ ] A conversa respondeu de novo sem você reenviar a mesma mensagem.
- [ ] Nenhuma ação foi repetida duas vezes, como enviar o mesmo e-mail ou postar a mesma mensagem.

## 5. Como voltar atrás

- [ ] Se você aprovou algo por engano, o código não oferece um comando para desfazer a aprovação.
- [ ] Se a conversa ficou confusa, abra uma sessão nova e comece de novo, sem apagar a anterior.
- [ ] Se você mudou arquivos, use `/desfazer` no chat para voltar os arquivos da última execução, ou `POST /api/v1/execucoes/:id/voltar` com `{"passo": N, "o_que": "codigo"}`.

## 6. Quando parar e pedir ajuda

- [ ] O gateway não responde em `GET /api/v1/health`.
- [ ] A mesma execução fica em espera sem mudar de estado.
- [ ] O bot repete a mesma chamada sem parar depois de uma orientação nova.
- [ ] Você não sabe qual execução pertence à conversa.

## 7. Itens cobertos

- 34.10 — Resiliência de turno: hora de reset da cota, um cartão de status só, fila durável com veto terminal, retomada em lote. 🟡 Código pronto, ainda sem prova em uso real.
- 32.4 — Ações externas idempotentes (chave, claim atômico, `resultado_desconhecido`). ✅
- 37.5 — Checkpoints dos arquivos mudados pelas ferramentas do zylos, `GET /api/v1/execucoes/:id/pontos`, `POST /api/v1/execucoes/:id/voltar` (código, conversa ou os dois), `/desfazer` no chat. ✅
- 38.9 — Regra no 37.8: entrega declarada no início; a tarefa só termina quando ela existe. ✅
- F39.3 — Quando a resposta é cortada, o bot avisa em vez de fingir que terminou. ✅
- F39.12 — Mensagem enviada no meio de uma execução não se perde: ela entra na fila do turno atual, pode ser cancelada antes de entrar. ✅
- F39.52 — Fim de turno nunca prende o agente. ✅
- 63.22 — Agente andando em círculo. 🟡 Código pronto, ainda sem prova em uso real.

## Ver também

- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](../runbooks/rb-zylos-retomada.md)
