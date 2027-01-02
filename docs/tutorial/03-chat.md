# 3. Chat

É a tela principal: aqui você pede, acompanha, aprova e corrige.

## Chat
A tela onde você conversa com um bot do zylos e pede trabalho, como revisar um contrato ou pesquisar um tema. É o lugar principal do dia a dia.

**Onde fica:** atalhos no alto da barra lateral > **Chat**.

![Lista de comandos que abre ao digitar a barra](fotos/chat-comandos.png)

**Passo a passo**

1. Escolha o bot no campo **Escolher agente**; só aparecem os bots prontos para responder.
2. Escreva a mensagem no campo **Mensagem para o agente**.
3. Se quiser, ajuste o modelo, o raciocínio, o modo de permissão ou o fluxo nas seções abaixo.
4. Clique em **Enviar** ou aperte Enter. Shift+Enter quebra a linha sem enviar.
5. A resposta aparece na conversa, com o raciocínio dobrado embaixo do nome do bot quando ele mostra um.

**O que cada parte faz**

- **Escolher agente**: escolhe com qual bot você conversa; os bots com problema ficam de fora da lista.
- **Mensagem para o agente**: o texto do pedido; digitar `/` mostra os comandos.
- **Temporária**: marca a conversa como temporária, que não fica guardada como conversa comum.
- **Anexar arquivos**: abre a escolha de arquivos para juntar à mensagem.
- **Ditar a mensagem**: dita o texto em vez de digitar.
- **Enviar**: envia a mensagem ao bot escolhido.

**Bom saber**

- A conversa fica vazia até você escolher um bot e enviar a primeira mensagem.
- A escolha de modelo, raciocínio e modo vale por bot e fica guardada neste navegador. A do fluxo não: em conversa nova, o zylos volta a escolher pelo que você escreveu.
- Trocar de modelo no meio da conversa faz a próxima mensagem custar mais, porque o serviço relê a conversa inteira.
- Se o bot escolhido não existir mais, o envio é recusado com aviso.

### Escolher o modelo e o raciocínio
O modelo é o serviço de inteligência artificial que responde; o raciocínio é o quanto ele pensa antes de responder. Você pode deixar como o bot veio ou escolher outro.

**Passo a passo**

1. Na barra acima da caixa de mensagem, abra o seletor **Modelo**.
2. Escolha um modelo da lista, agrupado por provedor, ou deixe **Do bot** para usar o modelo padrão do bot.
3. Abra o seletor **Raciocínio** e escolha um nível, ou deixe **Padrão do bot**.
4. Para voltar ao padrão do bot, escolha a primeira opção de novo.
5. A escolha vale para as próximas mensagens com esse bot.

**O que cada parte faz**

- **Modelo**: troca o serviço de inteligência artificial que responde; a lista mostra o preço por milhão de tokens quando o zylos conhece o preço.
- **Raciocínio**: define o nível de pensamento antes da resposta; os níveis vêm do programa, do mais baixo ao máximo.
- **Do bot**: usa o modelo que o bot já tem configurado.
- **Padrão do bot**: usa o nível de raciocínio que o bot já tem configurado.

**Bom saber**

- Se o modelo escolhido custa mais que o do bot, aparece um aviso com a diferença de preço.
- Raciocínio muito alto ou máximo gasta bem mais tokens e demora mais; use para problemas difíceis.
- Se o modelo escolhido não estiver mais na lista, a escolha volta para o do bot.
- Sem provedor configurado com chave, a lista fica vazia e o aviso pede para configurar um provedor em **Preferências**.

### Escolher o modo de permissão
O modo de permissão diz quanto o bot pode fazer sem parar para perguntar a você antes.

**Passo a passo**

1. Na barra acima da caixa de mensagem, abra o seletor **Modo de permissão**.
2. Escolha um modo da lista, ou deixe **Padrão do bot**.
3. O aviso embaixo do seletor explica o que o modo escolhido permite.
4. Para usar um modo só numa mensagem, escreva `/plano faça X` ou `/modo manual faça X` no começo do texto.

**O que cada parte faz**

- **Modo de permissão**: define o quanto o bot pode fazer sem parar para perguntar.
- **Padrão do bot**: usa o modo que o bot já tem configurado.
- **Trocar o modo de permissão**: quando uma execução para esperando você, permite trocar o modo dela e clicar em **Trocar modo**.

**Bom saber**

- Afrouxar o modo, como passar para automático ou sem perguntar, só o dono ou um administrador pode fazer.
- No modo **Automático**, um revisor automático aprova sozinho o que for de risco baixo; confira as mudanças depois.
- No modo **Sem perguntar**, o que pediria aprovação é negado, porque o zylos não para para perguntar.
- No modo **Sem supervisão**, os passos graves que você não liberou em **Preferências** ainda pedem o seu sim.

| modo | o que o bot pode fazer sem perguntar |
|---|---|
| **Perguntar antes de mudar** | Pergunta antes de mudar qualquer coisa. |
| **Aceitar edições** | Aceita as edições que ele mesmo propõe, sem perguntar a cada uma. |
| **Só planejar** | Só planeja; não muda nada. |
| **Automático** | Faz o trabalho e um revisor automático aprova o de risco baixo. |
| **Sem perguntar** | Não para para perguntar; o que pediria aprovação é negado. |
| **Sem supervisão** | Trabalha sem perguntar, mas os passos graves que você não liberou ainda pedem o seu sim. |

### Escolher um fluxo
O fluxo é o caminho que o bot segue: explorar uma ideia, escrever um rascunho, revisar ou executar de fato.

**Passo a passo**

1. Na barra acima da caixa de mensagem, abra o seletor **Fluxo de trabalho**.
2. Escolha **Ideia**, **Rascunho**, **Revisar** ou **Executar**, ou deixe **Entender pelo texto**.
3. Escreva a mensagem e envie; o fluxo escolhido vale só para essa mensagem.

**O que cada parte faz**

- **Entender pelo texto**: o zylos reconhece pelo pedido se é ideia, rascunho, revisão ou execução.
- **Ideia**: explora opções e perguntas, sem mudar nada.
- **Rascunho**: escreve um rascunho para você revisar antes de valer.
- **Revisar**: aponta os problemas do mais grave ao menos grave, sem mudar nada.
- **Executar**: faz o que foi pedido e confere o resultado.

**Bom saber**

- A escolha não fica guardada: cada conversa nova começa entendendo pelo texto.
- Se a mensagem já começa com `/`, o comando digitado vale mais que o fluxo escolhido.

### Anexar arquivos
Você pode juntar arquivos à mensagem para o bot ler junto com o pedido, soltando-os na janela ou escolhendo pelo botão.

**Passo a passo**

1. Clique em **Anexar arquivos** ou solte os arquivos sobre a janela.
2. Os arquivos aparecem como etiquetas acima do campo; se algum passar do limite, aparece um aviso.
3. Escreva a mensagem e clique em **Enviar**; os arquivos vão junto com ela.

**O que cada parte faz**

- **Anexar arquivos**: abre a escolha de arquivos para anexar.
- **Solte para anexar**: faixa que aparece enquanto um arquivo é arrastado sobre a janela.
- **Tirar**: remove a etiqueta do arquivo da lista.
- **Indexar**: quando uma pasta grande é solta, pergunta se indexa os arquivos que o índice lê como coleção de documentos.
- **Agora não**: descarta a pergunta da pasta sem indexar.

**Bom saber**

- Cabem até 20 arquivos por mensagem. O que passar do limite de tamanho fica de fora, com aviso.
- Uma pasta pequena, de até 5 arquivos dentro do limite, vira anexos, um por arquivo.
- Uma pasta maior pergunta se indexa como coleção; o índice lê PDF, Word, Excel, PowerPoint, páginas HTML e arquivos de texto.
- Pastas escondidas e pastas de dependências e de saída de compilação nunca entram.

### Conversa temporária
A conversa temporária é uma conversa que não fica guardada como conversa comum.

**Passo a passo**

1. Clique em **Temporária** antes de enviar a mensagem.
2. Escreva a mensagem e clique em **Enviar**.
3. A conversa roda sem ficar guardada como conversa comum.

**O que cada parte faz**

- **Temporária**: marca a conversa como temporária.

**Bom saber**

- A marcação vale para a conversa inteira, não só para uma mensagem.
- Se você não clicar, a conversa segue o comportamento normal de guardá-la.

### Cartões que aparecem na conversa
Alguns cartões aparecem dentro da conversa quando o bot precisa de algo seu: uma pergunta, uma aprovação ou uma tela interativa.

**Passo a passo**

1. Envie uma mensagem ao bot.
2. Se o bot precisar de algo, o cartão aparece dentro da conversa.
3. Responda no cartão, como confirmar uma aprovação ou responder a uma pergunta.

**O que cada parte faz**

- **Perguntas**: perguntas que o bot faz durante o trabalho.
- **Aprovação**: confirmação de uma ação antes de ela valer.
- **Telas**: telas interativas que o bot mostra dentro da conversa.

**Bom saber**

- Os cartões aparecem só quando há algo pendente; a tela fica sem cartões quando o bot não precisa de nada.
- As telas interativas aparecem no lugar do texto da resposta, dentro da conversa.

### Comandos com barra

Digite **/** na caixa de mensagem do Chat e escolha um comando. Alguns abrem uma tela do zylos; outros são pedidos ao bot, que trabalha com eles. Digite **/ajuda** para ver a lista completa dentro do próprio Chat.

| Comando | O que faz |
|---|---|
| **/nova** | Começa uma conversa nova. |
| **/continuar** | Começa uma conversa nova com o resumo desta. |
| **/buscar** | Procura qualquer tela pelo nome. |
| **/atalhos** | Mostra os atalhos de teclado. |
| **/aprovacoes** | Abre as aprovações pendentes. |
| **/entrada** | Abre a caixa de entrada. |
| **/projetos** | Abre os projetos. |
| **/agentes** | Abre a visão geral dos agentes. |
| **/execucoes** | Abre as execuções. |
| **/dia** | Abre o painel do dia. |
| **/tarefas** | Abre as tarefas. |
| **/fluxos** | Abre os fluxos. |
| **/memoria** | Abre a memória. |
| **/caderno** | Abre as suas notas. |
| **/documentos** | Abre os documentos. |
| **/habilidades** | Abre as habilidades. |
| **/evolucao** | Abre a evolução das habilidades. |
| **/tokens** | Abre o uso de tokens e custos. |
| **/logs** | Abre os logs. |
| **/preferencias** | Abre as preferências. |
| **/enviar** | Faz o commit, abre o PR e leva até o merge. |
| **/vigiar** | Vigia um PR já aberto (diga o número). |
| **/conselheiro** | Faz a tarefa com outro modelo de conselheiro (diga o modelo e a tarefa). |
| **/tutorial** | Abre este tutorial. |
| **/ajuda** | Mostra a lista de comandos do chat. |
| **/modelo** | Troca o modelo (sem nome, mostra a lista). |
| **/esforco** | Troca o nível de raciocínio. |
| **/modo** | Troca o modo de permissão. |
| **/plano** | Só planeja, sem mudar nada. |
| **/objetivo** | Trabalha até a condição ser cumprida. |
| **/contexto** | Mostra quanto da memória de trabalho a execução em andamento ocupa. |
| **/compactar** | Compacta a execução em andamento agora. |
| **/desfazer** | Desfaz as mudanças de arquivo da última execução. |
| **/estado** | Mostra o texto de recuperação que a execução recebeu no arranque. |
| **/rapido** | Liga ou desliga o modo rápido do provedor (Anthropic e OpenAI); custa mais por token. |
| **/lado** | Pergunta rápida respondida ao lado, sem entrar na conversa. |
| **/estilo** | Troca o estilo das respostas nesta conversa. |
| **/web** | Liga ou desliga nesta conversa a busca na web, a pesquisa profunda e os conectores. |
| **/revisao** | Revisão de código; de alto para cima, cada achado é conferido por outro verificador. |
| **/simplificar** | Simplifica o código que mudou sem mudar o que ele faz; testes antes e depois, desfaz o que quebrar. |
| **/podar-testes** | Tira testes que não guardam comportamento; cada um passa por um verificador antes de sair. |
| **/desembaracar** | Desembaraça o código até não sobrar nada; testes antes e depois. |
| **/despedida** | Antes de trocar de modelo, o atual deixa de 10 a 16 skills (rascunho) de como trabalha aqui. |

### Ditar em vez de digitar

1. No Chat, clique no botão do microfone ao lado da caixa de mensagem.
2. Fale a mensagem. O que você diz aparece na caixa enquanto você fala.
3. Confira o texto e envie como de costume.

O ditado não envia sozinho: você confere antes de mandar. Se o zylos não tiver o modelo de fala baixado no computador, o navegador faz a transcrição. Se o navegador não tiver ditado, o zylos pede para baixar o modelo de fala no computador.

### Avaliar e corrigir uma resposta

1. Abaixo de uma resposta do bot, clique em **Gostei** ou em **Não gostei**. Clicar de novo no mesmo botão desmarca.
2. Para corrigir, clique em **Corrigir**.
3. Escreva como a resposta deveria ser e clique em **Guardar correção**.

A correção fica guardada só neste computador e serve para ensinar o bot. Em uma conversa guardada, o botão **Não usar para ensinar** tira a conversa inteira do que ensina o modelo.

### Conselho de modelos

1. Abra **Trabalho > Metas** e desça até **Conselho de modelos**.
2. Escreva a pergunta no campo **Pergunta**.
3. Marque ao menos dois bots, de provedores diferentes. Cada bot marcado gasta uma resposta de modelo.
4. Se quiser, escolha um **Bot que desempata (opcional)**.
5. Clique em **Perguntar ao conselho**.

Depois, a tela mostra a **Decisão**, se houver, e a seção **Quem votou em quê**, com o que cada bot respondeu. Se os bots não chegarem a um consenso, aparece **Sem decisão: os bots não chegaram a um consenso.** Também aparecem quem ficou de fora e o custo da consulta.

### Pergunta rápida

1. No app do Windows, abra a janela de pergunta rápida pelo atalho **Ctrl+Shift+Espaço** ou pela bandeja.
2. Escolha o bot no menu **Bot**. O último usado fica guardado.
3. Digite a pergunta e aperte **Enter**. A resposta chega ali mesmo.
4. Para levar a execução para a janela principal, clique em **Abrir no Zylos**.

**Enter** manda, **Shift+Enter** quebra a linha e **Esc** esconde a janela. Arquivos soltos na janela vão como anexos.

### Trazer uma conversa guardada

1. Abra **Conversar > Threads**. Em **Importar conversa**, clique em **Arquivo da conversa** e escolha um arquivo **.json** guardado.
2. Se o arquivo for de uma conversa de projeto, escolha o **Projeto** e clique em **Importar**.

O arquivo pode ter no máximo 10 MB. Se o arquivo não for uma conversa exportada, aparece a mensagem **Este arquivo não é uma conversa exportada.**

### De onde veio a resposta

Quando o bot entrega uma resposta com origens, aparece a seção **De onde veio** abaixo da resposta. Clique em um número entre colchetes no texto, como **[1]**, para abrir o trecho de onde a informação veio.

### Quando as regras de um bot mudam

1. Ao enviar uma mensagem, o zylos avisa que as regras do bot mudaram.
2. Clique em **Aceitar a mudança**.
3. O botão vira **Confirmar: fui eu que mudei**. Clique de novo para confirmar.

Se você não fez a mudança, não confirme: ela pode ter sido feita por outra pessoa ou por um programa ligado.

### Perguntas de programas ligados

1. Quando um programa ligado faz uma pergunta, um cartão aparece no Chat com a mensagem do programa.
2. Preencha os campos pedidos no cartão.
3. Clique em **Recusar** para recusar, em **Agora não** para responder depois, ou envie a resposta preenchida.

Se um repositório quer ligar programas, aparece um cartão pedindo aprovação, mostrando os comandos que vão rodar no seu computador. Clique em **Aprovar** ou em **Recusar**. Só quem é administrador consegue aprovar.

### Aplicativos feitos pelo bot

1. No app do Windows, o bot pode criar um aplicativo e abri-lo numa janela própria.
2. Se o aplicativo pedir para mostrar notificações no computador, clique em **Permitir** ou em **Negar**.

O aplicativo roda isolado: ele não alcança arquivos, rede nem outras partes do zylos, só pode pedir notificações.
