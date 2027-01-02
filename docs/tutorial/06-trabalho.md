# 6. Trabalho

O que está andando, o que espera um sim seu e o que se repete sozinho. Comece por Painel do dia e Aprovações; as telas do fim são para casos raros.

## Painel do dia
Mostra, em um só lugar, os prazos que você já conferiu, os que o zylos sugere conferir e o que chegou de novo, para você não precisar abrir vários lugares. Se uma fonte não respondeu, a tela avisa em vez de fingir que não há nada.

**Onde fica:** Trabalho > Painel do dia.

![Painel do dia antes de informar a OAB](fotos/painel-do-dia.png)

**Passo a passo**

1. Abra o **Painel do dia** e veja a data no topo. A lista já vem carregada.
2. Se quiser buscar de novo, clique em **Atualizar agora**. Enquanto busca, o botão muda para **Consultando o Diário...** e a tela se atualiza sozinha.
3. Nos prazos sugeridos, confira a data e clique em **Conferi, gravar este prazo**. O prazo passa para **Prazos conferidos**.
4. Para um item que já foi conferido, use **Desfazer a conferência** se mudar de ideia, ou **Concluir** quando o trabalho estiver feito.
5. Em **Chegou**, use **Marcar como vista** para tirar o item da lista de novidades.
6. Se aparecer **OAB consultada no Diário**, preencha **Número da OAB**, **UF** e **Letras depois do número (se houver)**, e clique em **Guardar**.

**O que cada parte faz**

- **Fontes consultadas**: mostra de onde veio a informação, se respondeu e a **última consulta boa**. Se uma fonte não respondeu, a tela avisa que a lista pode estar incompleta.
- **Prazos sugeridos, ainda não conferidos**: prazos que o zylos achou, mas que ainda não viraram conferidos. Cada um traz o selo **Sugestão, confira** e o campo **Vence em** para você ajustar a data antes de gravar.
- **Já vencidos quando chegaram, para conferir se o ato foi cumprido**: itens que já passaram do prazo quando chegaram. Eles ficam separados para você verificar se o ato foi feito.
- **Chegou**: itens novos que chegaram e ainda não foram marcados como vistos.
- **Contratos assinados**: avisos sobre contratos já assinados, como renovação ou aviso prévio. Use **Já resolvi** quando cuidar do aviso.
- **Processos parados**: processos sem novidade há um tempo. Use **Não avisar deste processo** para parar de receber esse aviso.
- **Concluídos**: itens já concluídos, guardados numa lista fechada que você abre quando quiser.
- **Texto publicado**: abre o texto completo que foi publicado no Diário.
- **Abrir no tribunal**: abre a página do tribunal em outra aba.
- **Guardar a certidão** e **Baixar a certidão**: salvam ou baixam a certidão do item, conforme o caso.
- **Rascunho de aviso ao cliente**: permite escrever um rascunho para o cliente e copiar o texto. O zylos não envia o aviso sozinho.
- **Processos não consultados pelo número**: mostra processos que não foram consultados, com o motivo e a última consulta boa.

**Bom saber**

- A data sugerida é um palpite do zylos. Confira na publicação e no calendário do tribunal antes de gravar.
- Um prazo só vira conferido quando você grava a data. Antes disso, ele continua como sugestão.
- Se uma fonte não respondeu, a tela não diz que não há nada a fazer. Ela avisa que a lista pode estar incompleta.
- O que você muda no rascunho de aviso ao cliente não fica guardado. Confira antes de mandar e troque **[nome do cliente]** pelo nome.
- Se a OAB ainda não estiver guardada, a tela abre pedindo **Número da OAB**, **UF** e **Letras depois do número (se houver)**.

## Execuções
Mostra o trabalho de cada bot, do pedido ao resultado, para você acompanhar o que foi feito e quanto custou. É uma tela mais técnica, que um advogado quase nunca precisa abrir no dia a dia.

**Onde fica:** Trabalho > Execuções.

**Passo a passo**

1. Abra **Execuções**. A tela mostra o gasto dos últimos 7 dias e a lista de trabalhos.
2. Clique em **Atualizar** para buscar a lista de novo.
3. Clique em um trabalho da lista para abrir os passos dele.
4. Na tela do trabalho, veja o **Rastro** e a lista de **Passos**, com o que o bot fez em cada etapa.
5. Se quiser começar de novo a partir de um passo, escreva a instrução no campo **Mensagem nova ao bifurcar (opcional)** e clique em **Bifurcar daqui** no passo. Isso cria uma execução nova a partir daquele passo.
6. Se quiser guardar o trabalho como exemplo, escolha em **Adicionar ao dataset...**. Depois disso, aparece **Virou um caso do dataset.**

**O que cada parte faz**

- **Atualizar**: busca a lista de trabalhos de novo.
- **US$ 0.0000 em 7 dias, 0 execuções**: mostra o gasto total dos últimos 7 dias e quantos trabalhos foram feitos. Abaixo, aparece o gasto por bot.
- **Nenhuma execução ainda.**: aparece quando ainda não houve nenhum trabalho.
- **Escolha uma execução para ver os passos.**: aparece quando nenhum trabalho foi escolhido ainda.
- **Bifurcar daqui**: cria uma execução nova a partir do passo escolhido.
- **Comparar com...**: abre outra execução para comparar com a atual.
- **Adicionar ao dataset...**: guarda o trabalho como caso de exemplo para uso futuro.
- **Mensagem nova ao bifurcar (opcional)**: permite escrever uma mensagem nova antes de criar a execução bifurcada.
- **Rastro**: mostra o caminho do trabalho, de onde ele veio e para onde foi.
- **Passos**: lista cada etapa do trabalho, com o custo de cada uma quando houver.

**Bom saber**

- Uma execução é um trabalho de um bot, do pedido ao resultado. O gasto aparece em dólares, porque os serviços de IA cobram assim.
- Se um trabalho disse que terminou sem verificar, a lista mostra um aviso com o número de vezes que isso aconteceu.
- A tela só mostra os trabalhos mais recentes. Se a lista estiver vazia, ainda não houve nenhum trabalho.
- O botão **Parar** aparece só enquanto o trabalho está rodando.

## Aprovações HITL
HITL quer dizer que uma pessoa decide: quando um bot quer fazer algo que precisa de confirmação, o pedido aparece aqui para você permitir, recusar ou liberar para sempre. É o lugar onde você mantém o controle antes de uma ação acontecer.

**Onde fica:** Trabalho > Aprovações HITL.

**Passo a passo**

1. Abra a tela e veja os pedidos esperando, cada um com o que o bot quer fazer, o risco e os motivos da pergunta.
2. Para um pedido simples, clique em **Permitir uma vez** para autorizar só aquela ação, ou em **Recusar** para dizer não.
3. Ao recusar, abre um campo de motivo, que é opcional. Clique em **Recusar** de novo para confirmar.
4. Se quiser liberar esse tipo de ação sem perguntar de novo, clique em **Sempre permitir** e depois em **Confirmar regra**. A partir daí, pedidos iguais passam direto.
5. Se o pedido permitir, clique em **Permitir nesta conversa** ou em **Permitir nesta tarefa** para liberar só naquele lugar, por até 8 horas ou até o zylos reiniciar.
6. Depois da sua escolha, o pedido sai da lista e aparece em **Resolvidas (7 dias)**.

**O que cada parte faz**

- **Permitir uma vez**: autoriza apenas o pedido que está na tela.
- **Recusar**: recusa o pedido; o motivo escrito, quando houver, vai junto com a recusa.
- **Permitir nesta conversa** ou **Permitir nesta tarefa**: libera o mesmo bot para usar a mesma ferramenta sem perguntar de novo, só naquela conversa ou tarefa, por até 8 horas ou até o zylos reiniciar. Só aparece quando o pedido aceita esse tipo de liberação.
- **Sempre permitir**: cria uma regra permanente para aquele bot e ferramenta. Não aparece para risco alto.
- **Confirmar regra**: confirma a criação da regra permanente.
- **Revogar**: cancela uma regra permanente da lista **Regras permanentes**; os próximos pedidos voltam a perguntar.
- **Ver argumentos**: abre os detalhes técnicos do que o bot pediu.
- **Por que estou perguntando:** mostra os motivos pelos quais o pedido precisa da sua confirmação.
- **Tentar novamente**: recarrega a lista quando algo falha ao carregar.

**Bom saber**

- Se não há pedidos, a tela mostra **Nenhuma aprovação pendente** e explica que os pedidos aparecem quando agentes solicitarem ações que requerem confirmação humana.
- As decisões ficam guardadas por 7 dias neste computador.
- Algumas aprovações de risco alto só podem ser assinadas no app do Windows. Nesse caso, abra o zylos pelo app e decida lá.
- Pedidos iguais podem ser agrupados e decididos juntos em outras telas, como a Caixa de entrada.

## Triagem
A Triagem junta, numa só tela, o que precisa da sua atenção agora, os erros recentes, o que pode esperar e o que já foi concluído nas últimas 24 horas. É um resumo para você decidir por onde começar.

**Onde fica:** Trabalho > Triagem.

**Passo a passo**

1. Abra a tela e veja os quatro grupos: **Precisa de Você**, **Erros**, **Pode Esperar** e **Concluídas (24h)**.
2. Comece por **Precisa de Você**: são aprovações pendentes e outras ações urgentes. Clique em **Ver →** quando houver, para ir direto ao pedido.
3. Confira **Erros** para ver falhas recentes de bots.
4. Veja **Pode Esperar** para tarefas em andamento que não pedem ação imediata.
5. Se quiser, clique em **Concluídas (24h)** para abrir a lista do que foi resolvido nas últimas 24 horas.
6. Clique em **Atualizar** para recarregar os quatro grupos.

**O que cada parte faz**

- **Precisa de Você**: lista aprovações pendentes e outras ações urgentes, com o número de itens.
- **Erros**: lista falhas recentes, com o número de itens.
- **Pode Esperar**: lista objetivos em andamento, com o número de itens.
- **Concluídas (24h)**: abre e fecha a lista de itens concluídos nas últimas 24 horas, com o número de itens.
- **Atualizar**: recarrega os dados da tela.
- **Ver →**: leva você ao pedido ligado ao item, quando o item tem um lugar para abrir.

**Bom saber**

- Quando um grupo está vazio, a tela mostra uma mensagem curta, como **Nenhuma ação urgente pendente**, **Sem erros recentes** ou **Nenhuma tarefa em andamento**.
- **Concluídas (24h)** começa fechada; você precisa clicar para ver a lista.
- Se a tela falhar ao carregar, ela mostra o motivo e você pode clicar em **Atualizar** de novo.

## Activity
A Activity mostra o que você decidiu e o que o zylos avisou. É um registro simples para você conferir, depois, quais aprovações você resolveu e quais avisos chegaram enquanto o zylos estava trabalhando.

**Onde fica:** Trabalho > Activity.

**Passo a passo**

1. Abra a tela e veja primeiro **Resolvido por regras (sem perguntar)**: pedidos que passaram por uma regra **Sempre permitir**.
2. Se quiser, clique em **Revogar regra** para cancelar a regra daquele pedido.
3. Confira **Decisões suas (7 dias)** para ver as aprovações que você resolveu.
4. Em **Linha do tempo (esta sessão)**, use **Tudo**, **Aprovações** ou **Alertas e erros** para filtrar os avisos que chegaram nesta sessão.
5. Leia os avisos na ordem em que chegaram, do mais recente para o mais antigo.

**O que cada parte faz**

- **Resolvido por regras (sem perguntar)**: lista pedidos liberados por uma regra **Sempre permitir**, sem você precisar confirmar.
- **Revogar regra**: cancela a regra permanente daquele pedido; os próximos voltam a perguntar.
- **Decisões suas (7 dias)**: lista as decisões que você tomou, com o que foi decidido e a hora.
- **Tudo**: mostra todos os avisos da linha do tempo.
- **Aprovações**: mostra só os avisos de aprovação.
- **Alertas e erros**: mostra só alertas e erros, sem aprovações.

**Bom saber**

- Quando ainda não há nada, a tela mostra **Nada ainda**, **Nenhuma decisão ainda** ou **Sem atividade ainda**, conforme a seção.
- A linha do tempo só guarda os avisos desta sessão; ao fechar e abrir de novo, ela começa vazia.
- As decisões suas ficam guardadas por 7 dias neste computador.

## Fluxos
Um fluxo é um desenho de blocos ligados por setas, que você monta arrastando e ligando. Ele serve para deixar um trabalho repetido pronto: por exemplo, um fluxo que recebe um contrato, pede a um bot para resumir os pontos principais e só depois mostra o resumo para você aprovar. Você cria o desenho uma vez e pode rodá-lo de novo quando quiser.

**Onde fica:** Trabalho > Fluxos.

![Tela de Fluxos com um fluxo novo](fotos/fluxos.png)

**Passo a passo**

1. Clique em **Novo** para começar um fluxo em branco, ou clique num fluxo já salvo na lista para abrir o desenho dele.
2. Clique nos botões **+ Entrada**, **+ Agente**, **+ Ferramenta**, **+ Condição**, **+ Laço**, **+ Juntar**, **+ Humano**, **+ Saída**, **+ Chamar fluxo** ou **+ Encaixe** para colocar blocos no desenho. Arraste um bloco para mover e clique na bolinha da direita dele e depois no bloco de destino para ligar os dois.
3. Clique num bloco para editar o que ele faz no painel **Propriedades**, à direita. Por exemplo, num bloco **Agente**, escolha o bot e escreva a tarefa dele.
4. Clique em **Validar** para conferir se o desenho está certo. Se houver problema, ele aparece na tela.
5. Clique em **Salvar** para guardar o fluxo. Depois de salvo, o nome dele aparece na lista, com a versão e a quantidade de blocos.
6. Escreva as entradas da execução no campo **Entradas da execução (JSON)** e clique em **Executar**. Os blocos mudam de cor conforme rodam: amarelo tracejado está rodando, verde terminou bem, vermelho falhou e apagado foi pulado.

**O que cada parte faz**

- **Novo**: começa um fluxo em branco, com um bloco de entrada e um de saída já colocados.
- **Id do fluxo**: o nome curto e único do fluxo, usado para encontrá-lo depois. Só pode ser alterado antes de salvar.
- **Nome do fluxo**: o nome que aparece na lista.
- **Validar**: confere o desenho sem rodar e avisa se algo está errado.
- **Salvar**: guarda o fluxo. Cada salvamento cria uma nova versão, que fica guardada e pode ser reaberta depois.
- **Exportar TOML**: mostra o fluxo em um formato de texto simples, para guardar ou revisar fora do zylos.
- **Apagar**: remove o fluxo da lista. Ele fica guardado em uma pasta de apagados no computador, então não some de vez.
- **+ Entrada**: bloco que entrega os valores que a execução recebe.
- **+ Agente**: bloco que pede a um bot para fazer uma tarefa.
- **+ Ferramenta**: bloco que usa uma ferramenta direto, sem passar por um bot.
- **+ Condição**: bloco que escolhe um dos dois caminhos, verdadeiro ou falso, conforme um valor.
- **+ Laço**: bloco que repete um passo para cada item de uma lista.
- **+ Juntar**: bloco que junta as saídas anteriores ou preenche um modelo de texto.
- **+ Humano**: bloco que para e espera você responder uma pergunta.
- **+ Saída**: bloco que entrega o resultado final do fluxo.
- **+ Chamar fluxo**: bloco que roda outro fluxo dentro deste.
- **+ Encaixe**: lugar marcado onde um fluxo derivado pode acrescentar passos.
- **Entradas da execução (JSON)**: os valores iniciais da execução, escritos em JSON.
- **Executar**: roda o fluxo com as entradas escritas.
- **Passo a passo**: quando marcada, a execução para antes de cada bloco e você libera um por vez com **Próximo passo**.
- **Importar (TOML, JSON do zylos ou do langflow)**: abre um campo para colar um fluxo já pronto, de outro lugar, e trazê-lo para o desenho. Depois de importar, revise e salve.
- **Versões**: lista as versões guardadas do fluxo aberto. Clique numa versão para abrir aquele desenho.
- **Execuções**: lista as execuções já feitas do fluxo aberto. Clique numa para ver o estado final de cada bloco.

**Bom saber**

- Um fluxo precisa de um bloco de entrada e de um de saída para fazer sentido. O editor recusa ligações que criam um ciclo, ligações repetidas e setas que entram num bloco de entrada.
- Rodar um fluxo gasta tokens, porque os blocos de agente chamam um bot. O quanto custa depende do bot escolhido e do tamanho da tarefa.
- Se o fluxo ainda não foi salvo, o botão **Executar** avisa para salvar antes. O campo de identificação do fluxo também só pode ser mudado antes do primeiro salvamento.
- O zylos já traz fluxos de exemplo na lista. Abra um para ver como ele foi montado.

## Grafos
Um grafo é um desenho de passos que leem e escrevem um estado comum, com caminhos fixos ou condicionais entre eles. Serve para trabalhos que precisam de uma ordem bem definida e de voltar a um passo anterior para corrigir algo. É uma tela técnica, feita para quem já sabe escrever JSON, e um advogado quase nunca vai precisar dela no dia a dia.

**Onde fica:** Trabalho > Grafos.

**Passo a passo**

1. Clique em **Novo grafo**, escreva um nome e cole o grafo em JSON (um jeito de escrever dados que os programas leem) no campo **Grafo em JSON**. O exemplo já vem preenchido com dois passos: um escreve um texto e outro pergunta se ele deve ser publicado.
2. Clique em **Criar**. O grafo aparece na lista, com a quantidade de nós dele.
3. Clique no grafo para abri-lo. Escreva a entrada inicial em JSON (um jeito de escrever dados que os programas leem) no campo **Entrada (JSON)** e clique em **Rodar**. Se quiser, dê um nome à execução no campo **thread (opcional)**.
4. Acompanhe a execução na parte de baixo da tela. Se o grafo parar para perguntar algo, responda no campo **Resposta** e clique em **Responder e seguir**.
5. Para voltar a um passo anterior, clique num item da **Linha do tempo (checkpoints)**. O estado daquele passo aparece em **Estado do checkpoint**. Edite o texto e clique em **Salvar a edição e seguir** para continuar dali, criando um ramo novo. O passo antigo continua guardado na linha do tempo.

**O que cada parte faz**

- **Atualizar**: recarrega a lista de grafos.
- **Novo grafo**: abre o formulário para criar um grafo a partir de um JSON.
- **Nome do grafo**: o nome do novo grafo.
- **Grafo em JSON**: o desenho completo do grafo, escrito em JSON.
- **Criar**: guarda o novo grafo.
- **Threads**: lista as execuções do grafo aberto. Um símbolo de pausa ao lado indica que ela parou esperando você.
- **Entrada (JSON)**: os valores iniciais da execução, escritos em JSON.
- **thread (opcional)**: um nome para a execução. Se ficar vazio, o zylos escolhe um.
- **Rodar**: começa a execução do grafo com a entrada escrita.
- **Cancelar**: para a execução que está rodando.
- **Resposta**: a resposta para a pergunta que o grafo fez.
- **Responder e seguir**: envia a resposta e continua a execução.
- **Estado atual**: mostra, em texto, o estado da execução neste momento.
- **Linha do tempo (checkpoints)**: lista cada passo já feito, com o número do passo, o que foi escrito e para onde foi. Itens recuados com o selo **ramo** são passos de uma continuação feita a partir de um ponto anterior.
- **Estado do checkpoint**: o estado guardado naquele passo, pronto para editar.
- **Seguir daqui sem mudar**: continua a execução a partir do passo escolhido, sem alterar o estado.
- **Salvar a edição e seguir**: guarda a edição do estado e continua a partir dali, criando um ramo novo.

**Bom saber**

- Esta tela é técnica: o grafo inteiro é escrito em JSON, e a entrada também. Se o JSON estiver errado, o zylos avisa e não roda.
- Cada passo guarda um checkpoint, então dá para voltar e corrigir sem perder o que já foi feito. A continuação vira um ramo novo; o antigo fica na linha do tempo.
- Um grafo pode parar no meio para perguntar a você, e a execução só continua depois da resposta. Se a execução estiver rodando, o botão **Cancelar** aparece.
- Se nenhum grafo foi criado ainda, a lista fica vazia e só aparece o formulário de **Novo grafo**.

## Tarefas
Esta tela mostra, de uma só vez, as tarefas de todos os seus projetos. Serve para ver o que está sendo feito, em qual projeto e em que etapa, sem abrir um por um. É uma tela de consulta: você não cria tarefa aqui, só acompanha.

**Onde fica:** Trabalho > Tarefas.

**Passo a passo**

1. Abra a tela. Ela já carrega as tarefas de todos os projetos, agrupadas por etapa.
2. Clique em **Atualizar** se quiser ver a situação mais recente.
3. Leia cada coluna pelo nome da etapa e veja, em cada tarefa, o número, o título, o projeto e o cargo de quem cuida dela. Se houver erro, ele aparece junto da tarefa.

**O que cada parte faz**

- **Atualizar**: busca as tarefas de novo e mostra a situação atual.
- **Tentar novamente**: aparece quando a busca falhou. Clique para tentar de novo.

**Bom saber**

- As tarefas nascem dos pedidos e das metas de um projeto. Sem projeto, a tela mostra **Nenhum projeto ainda.**
- Para pedir algo novo, abra o projeto e escreva para o coordenador.

## DAG do Swarm
Esta tela mostra a árvore de execuções: cada trabalho de um bot e os subagentes que ele criou para ajudar. Serve para entender, depois de uma tarefa, quem fez o quê e quanto custou. É uma tela de consulta, sem botões para criar ou editar nada.

**Onde fica:** Trabalho > DAG do Swarm.

**Passo a passo**

1. Abra a tela. Ela já carrega as execuções mais recentes e atualiza sozinha a cada 10 segundos.
2. Leia a árvore de cima para baixo: cada execução principal aparece com os subagentes que ela criou, recuados abaixo dela.
3. Clique numa linha para abrir aquela execução na tela de execuções e ver os detalhes.

**O que cada parte faz**

- **Atualizar**: busca as execuções de novo na hora.
- **Tentar novamente**: aparece quando a busca falhou. Clique para tentar de novo.
- Cada linha mostra o bot, o estado da execução, o custo em dólares e o começo da tarefa. Linhas recuadas são subagentes criados por uma execução acima.

**Bom saber**

- Se ainda não houve nenhuma execução, a tela mostra **Nenhuma execução ainda.** e orienta a mandar uma tarefa a um bot no Chat. A árvore só aparece quando um bot delega trabalho a subagentes.
- A tela atualiza sozinha a cada 10 segundos, então não é preciso ficar clicando em **Atualizar**.
- Ela mostra no máximo as 100 execuções mais recentes. Se você fizer mais do que isso, as mais antigas ficam de fora.

## Metas
Esta tela serve para registrar objetivos e acompanhar o progresso deles com resultados-chave, que são os números que mostram se você está no caminho. Serve para planejar o trabalho do escritório, como lançar uma nova versão ou fechar um número de contratos, e ver em que ponto cada objetivo está.

**Onde fica:** Trabalho > Metas.

**Passo a passo**

1. Escreva o título da meta no campo **Título da meta**, escolha a prioridade e, se quiser, o prazo. Clique em **Criar meta**.
2. Clique na meta criada para abrir os detalhes dela. A tela mostra o estado atual e o percentual dos resultados-chave.
3. Para mudar o estado da meta, use o campo **Estado da meta** e escolha, por exemplo, **Ativa**, **Em risco**, **Bloqueada** ou **Concluída**.
4. Para acompanhar um número, crie um resultado-chave com **Novo resultado-chave**: escreva o título e o alvo, e clique em **Adicionar**. Depois, atualize o valor atual no campo ao lado do resultado-chave.
5. Para planejar com um bot forte e executar com um bot barato, use a seção **Planejar com um bot forte, executar com um barato**: escreva o objetivo, escolha os dois bots e clique em **Começar**. Você só responde às perguntas que aparecerem.
6. Para perguntar a vários bots ao mesmo tempo, use a seção **Conselho de modelos**: marque ao menos dois bots, de provedores diferentes, escreva a pergunta e clique em **Perguntar ao conselho**.

**O que cada parte faz**

- **Atualizar**: recarrega a lista de metas.
- **Título da meta**: o nome da nova meta.
- **Prioridade**: a importância da meta, de **Prioridade baixa** a **Prioridade crítica**.
- **Prazo**: a data até a qual a meta deve ser cumprida.
- **Criar meta**: guarda a nova meta.
- **Estado da meta**: muda o estado da meta aberta, como **Ativa**, **No caminho**, **Em risco**, **Bloqueada**, **Concluída** ou **Cancelada**.
- **Novo resultado-chave**: cria um número a acompanhar, com título e alvo.
- **Adicionar**: guarda o resultado-chave novo.
- **Valor atual**: o valor já alcançado de um resultado-chave. Ao mudar, o progresso dele é recalculado.
- **Objetivo**: o objetivo que o bot forte vai planejar.
- **Contexto (opcional)**: informações extras para ajudar o planejamento.
- **Bot forte**: o bot que faz o plano.
- **Bot que executa**: o bot que executa o plano.
- **Começar**: inicia o planejamento com os dois bots escolhidos.
- **Começar de novo**: reinicia o planejamento.
- **Pergunta**: a pergunta feita ao conselho de bots.
- **Bots**: os bots marcados para responder. Marque ao menos dois, de provedores diferentes.
- **Bot que desempata (opcional)**: um bot que decide quando os outros discordam.
- **Perguntar ao conselho**: envia a pergunta aos bots marcados e mostra em que eles concordam.

**Bom saber**

- Uma meta sem título não é criada. A tela avisa **Dê um título à meta.** se você tentar.
- O progresso de um resultado-chave é calculado pelo valor atual dividido pelo alvo. Se o alvo for zero, o progresso fica em zero.
- Cada bot marcado no **Conselho de modelos** gasta uma resposta de modelo, então marcar vários bots custa mais tokens.
- Se ainda não há nenhuma meta, a tela mostra **Nenhuma meta ainda.** e orienta a criar a primeira acima.

## SOAR
Esta tela é o painel de incidentes e respostas automáticas do zylos. Serve para quando algo acontece, como um site fora do ar, e você quer que o zylos reaja sozinho seguindo um roteiro pronto, chamado playbook. É uma tela técnica, feita para quem cuida do funcionamento do zylos, e um advogado quase nunca vai precisar dela no dia a dia.

**Onde fica:** Trabalho > SOAR.

**Passo a passo**

1. Abra a tela. A **Visão geral** mostra quantos playbooks existem, quantos incidentes chegaram e quantas execuções terminaram bem, falharam ou ainda estão rodando.
2. Para testar, clique em **Mandar incidente de teste**. Escreva um título, escolha a severidade, a categoria e o ativo, e clique em **Mandar**. O zylos recebe o incidente e dispara os playbooks que combinam com ele.
3. Para ver os playbooks, clique em **Playbooks**. Lá estão os playbooks instalados e os modelos prontos para instalar. Clique em **Instalar** no modelo que quiser.
4. Para acompanhar o que chegou, clique em **Incidentes** e veja cada incidente com a severidade, a origem e os playbooks que dispararam. Para ver o detalhe de cada execução, clique em **Execuções**.

**O que cada parte faz**

- **Visão geral**: mostra os números principais: playbooks, incidentes dos últimos 50, altos ou críticos, execuções ok, execuções com falha e execuções rodando ou esperando aprovação.
- **Playbooks**: lista os playbooks instalados, com o filtro, a quantidade de blocos e a última execução, e os modelos prontos para instalar.
- **Incidentes**: lista os incidentes recebidos, com título, severidade, origem e os playbooks que dispararam.
- **Execuções**: lista as execuções de playbooks, com o estado de cada bloco e o tempo que levou.
- **Mandar incidente de teste**: abre o formulário para enviar um incidente falso e ver a reação.
- **Atualizar**: recarrega os números e as listas.
- **Instalar**: instala um modelo de playbook, para ele passar a reagir aos incidentes.
- **Título**: o título do incidente de teste.
- **Severidade**: a gravidade do incidente, de **info** a **critica**.
- **Categoria**: o tipo do incidente, como **site_fora**.
- **Ativo**: o que está envolvido, como um endereço de site.
- **Mandar**: envia o incidente de teste.

**Bom saber**

- Se nenhum playbook estiver instalado, a tela mostra **Nenhum playbook.** e orienta a instalar um dos modelos ou criar um fluxo com gatilho de incidente na tela **Fluxos**.
- Se ainda não chegou nenhum incidente, a tela mostra **Nenhum incidente ainda.** e orienta a ligar uma origem ou mandar um de teste.
- Um incidente igual ao de um dos últimos 10 minutos não dispara de novo. A tela avisa que nada rodou de novo.
- Os números da visão geral mostram só os últimos 50 incidentes e as últimas 50 execuções.
