# 5. Agentes

Aqui você cria os bots e acompanha o que cada um faz. A tela Projetos, que também fica nesta área, tem um [capítulo próprio](02-projetos.md).

## Criar o seu primeiro bot

O caminho mais fácil é o assistente inicial. Ele cria o bot e já deixa tudo ligado.

**Passo a passo**

1. Abra **Preferências** e clique em **Abrir o assistente**.
2. Siga até **Primeiro bot**. Se o provedor já estiver testado, é só clicar em **Continuar**.
3. Escolha **Assistente geral**, **Pesquisador web** ou **Analista de planilhas**. Para ver mais opções, clique em **Ver a biblioteca de personas**.
4. Mude o nome, se quiser, e clique em **Criar o bot**.
5. Procure o bot em **Conversas**, na barra lateral, e clique nele para conversar.

**Bom saber**

- Criar um bot não custa nada. O que custa é cada pedido, cobrado pelo serviço de IA.
- Ao criar um projeto, você também escolhe a equipe, e os bots que faltam são instalados na hora.

## Agentes
Esta tela mostra os bots que já estão trabalhando no zylos. Você pode ver o nome de cada um, se ele está parado, trabalhando, bloqueado ou arquivado, quantas tarefas fez e quando foi a última vez que ele se mexeu.

**Onde fica:** Agentes > Agentes.

**Passo a passo**

1. Na barra lateral, abra **Agentes**.
2. Veja a lista. Ela pode aparecer vazia mesmo com bots instalados: os seus bots ficam em **Conversas**, na barra lateral.
3. Clique no nome de um bot para abrir a tela dele.
4. Se aparecer **Tentar novamente**, clique no botão para carregar a lista de novo.

**O que cada parte faz**

- **Tentar novamente**: carrega a lista de bots outra vez.
- **Tarefas**: mostra quantas tarefas o bot já fez.
- **Última atividade**: mostra quando o bot foi usado pela última vez.

**Bom saber**

- **Nenhum agente registrado** quer dizer que nenhum agente se registrou nesta tela. Os seus bots continuam funcionando.
- Os nomes de status aparecem em inglês: **Idle** significa parado, **Running** significa trabalhando, **Blocked** significa bloqueado e **Archived** significa arquivado.
- Se a tela mostrar **Carregando agentes...**, aguarde alguns segundos.

## Personalidades
Esta tela guarda perfis de comportamento que os bots podem usar. Cada perfil define como o bot deve agir, qual é a especialidade dele e um trecho de texto que orienta o comportamento. Você pode criar perfis novos, buscar os que já existem e apagar os que não quiser mais.

**Onde fica:** Agentes > Personalidades.

**Passo a passo**

1. Na barra lateral, abra **Personalidades**.
2. Use a busca ou o filtro de divisão para encontrar um perfil.
3. Para criar um perfil novo, preencha o **Identificador**, o **Nome**, a **Divisão**, a **Descrição** e o **Trecho de prompt**.
4. Clique em **Criar**. O perfil aparece na lista.
5. Para apagar um perfil, clique em **Apagar** ao lado dele.

**O que cada parte faz**

- **Buscar personalidade**: procura perfis pelo nome ou pela descrição.
- **Filtrar por divisão**: mostra só os perfis de uma área, como **Engenharia**, **Pesquisa** ou **Gestão**.
- **Trecho de prompt**: abre o texto que orienta o comportamento do bot.
- **Apagar**: remove o perfil da lista.
- **Identificador**: é o nome curto e sem espaços que o zylos usa para reconhecer o perfil.
- **Nome**: é o nome que aparece na tela.
- **Divisão**: é a área do perfil, como **Engenharia** ou **Pesquisa**.
- **Descrição**: explica, em poucas palavras, para que serve o perfil.
- **Trecho de prompt**: é o texto que diz como o bot deve agir quando usar esse perfil.
- **Criar**: salva o perfil novo.

**Bom saber**

- Se você apagar um perfil, ele some da lista na hora. Não há botão para desfazer.
- Se a busca não encontrar nada, a tela mostra **Nenhuma personalidade com esse filtro.** Nesse caso, crie um perfil novo ou limpe a busca.
- O **Identificador** e o **Nome** são obrigatórios. Sem eles, o zylos não cria o perfil.

## Subagentes
Esta tela mostra trabalhos menores que um bot principal divide com outros bots. Você pode ver se cada trabalho está esperando, trabalhando, esperando aprovação, concluído, falhou ou foi cancelado. Também aparece quantos passos foram feitos, quantos tokens foram usados e quanto tempo levou.

**Onde fica:** Agentes > Subagentes.

**Passo a passo**

1. Na barra lateral, abra **Subagentes**.
2. Veja os cartões de trabalho. Cada cartão mostra o nome, o objetivo, os passos feitos e o tempo.
3. Se a tela mostrar **Nenhum subagente no momento.**, nenhum trabalho menor está acontecendo agora.
4. Clique em **Atualizar** para ver os dados mais recentes.

**O que cada parte faz**

- **Atualizar**: carrega os dados de novo.
- **Passos**: mostra quantos passos já foram feitos de um total.
- **Tokens**: mostra quantos pedacinhos de texto foram usados. Os serviços de IA cobram por token.
- **Duração**: mostra quanto tempo o trabalho levou.
- **Tentar novamente**: carrega a lista de novo quando algo falha.

**Bom saber**

- A tela atualiza sozinha a cada poucos segundos.
- Se um campo mostrar só um traço, o zylos ainda não tem esse dado para aquele trabalho.
- Se aparecer **Carregando subagentes...**, aguarde alguns segundos.

## Topologia Swarm
Esta tela é técnica e um advogado quase nunca vai precisar dela. Ela mostra um desenho com bolinhas ligadas por linhas, representando como os bots se conectam e se comunicam. Serve para quem cuida do zylos ver se tudo está ligado e funcionando.

**Onde fica:** Agentes > Topologia Swarm.

**Passo a passo**

1. Na barra lateral, abra **Topologia Swarm**.
2. Veja os números no topo: quantos nós existem, quantos estão online, quantas conexões há e o peso médio.
3. Passe o mouse sobre uma bolinha para ver o nome, o tipo e se ela está online.
4. Se quiser voltar ao desenho original, clique em **↻ Restaurar layout**.

**O que cada parte faz**

- **Nós no total**: mostra quantas bolinhas há no desenho.
- **Online**: mostra quantas bolinhas estão ligadas e funcionando.
- **Conexões**: mostra quantas linhas ligam as bolinhas.
- **Peso médio**: mostra a força média das conexões.
- **↻ Restaurar layout**: volta o desenho para a posição inicial.

**Bom saber**

- Você pode arrastar as bolinhas para reorganizar o desenho. A posição fica salva no seu navegador.
- Se a tela mostrar **Sem dados de topologia**, o zylos ainda não recebeu os dados.
- Se aparecer **Gateway indisponível**, o zylos não está respondendo. Peça ajuda a quem instalou o zylos.

## Consciência
Esta tela mostra, em tempo real, o que cada bot está fazendo agora. Você pode ver quantos bots estão parados, pensando, trabalhando, esperando aprovação, com erro ou concluídos. Também aparece a lista de bots que precisam da sua atenção.

**Onde fica:** Agentes > Consciência.

**Passo a passo**

1. Na barra lateral, abra **Consciência**.
2. Veja os números: **Ocioso**, **Pensando**, **Executando**, **Esperando**, **Erro** e **Concluído**.
3. Se houver bots pedindo atenção, veja a lista abaixo dos números.
4. Se a tela mostrar **Nenhum agente pede atenção**, nenhum bot precisa de você agora.

**O que cada parte faz**

- **Ocioso**: bots parados, sem trabalho.
- **Pensando**: bots analisando o que fazer.
- **Executando**: bots trabalhando em uma tarefa.
- **Esperando**: bots esperando você aprovar algo.
- **Erro**: bots que encontraram um problema.
- **Concluído**: bots que terminaram o trabalho.

**Bom saber**

- Se aparecer **Carregando estados dos agentes...**, aguarde alguns segundos.
- Se um bot estiver em **Esperando**, ele precisa da sua aprovação para continuar.

## Avatares
Esta tela mostra os bots como uma equipe, com um desenho e uma cor para cada um. Você pode ver quantos bots existem e se cada um está online, ocupado ou offline. Também aparece se um bot está em prova, ou seja, ainda sendo avaliado antes de ficar pronto para uso.

**Onde fica:** Agentes > Avatares.

**Passo a passo**

1. Na barra lateral, abra **Avatares**.
2. Veja a lista de bots. Cada desenho tem o nome e a área do bot.
3. Se um bot estiver em prova, veja quantas aprovações ele já recebeu.
4. Se a tela mostrar **Nenhum agente**, ainda não há nenhum bot.

**O que cada parte faz**

- **Equipe de Agentes**: mostra quantos bots há na equipe.
- **Em prova**: mostra quantas aprovações o bot já recebeu de um total necessário.

**Bom saber**

- Se a tela mostrar **Nenhum agente**, crie um bot pelo assistente inicial.
- Se aparecer **Carregando agentes...**, aguarde alguns segundos.
- Um bot em prova precisa de aprovações suas no chat para sair da prova.
