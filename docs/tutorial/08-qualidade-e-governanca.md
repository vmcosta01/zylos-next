# 8. Qualidade e governança

Para conferir se os bots trabalham bem, quanto custam e o que fizeram. Você pode passar semanas sem abrir estas telas.

## Avaliações
Serve para testar bots com casos de exemplo e comparar quem respondeu melhor, gastando menos tempo e dinheiro.

**Onde fica:** Qualidade > Avaliações.

**Passo a passo**

1. Dataset é um conjunto de perguntas de teste. Em **Novo dataset**, escreva um nome e, em **Casos**, uma pergunta por linha, com a resposta esperada depois de `=>`. Clique em **Criar**.
2. Em **Rodar experimento**, escolha o dataset, escreva os bots separados por vírgula e, se quiser, um **Bot juiz** para avaliar as respostas.
3. Clique em **Rodar**. A tela mostra o andamento e, ao terminar, a nota, o custo, o tempo médio, as falhas e quantas respostas foram medidas. Cada bot aparece como um lado: o primeiro que você escreveu é o lado 1.

**O que cada parte faz**

- **Atualizar**: busca de novo os datasets e os experimentos já feitos.
- **Novo dataset**: abre o formulário para criar um conjunto de casos de teste.
- **Casos**: cada linha é um caso; o texto antes de `=>` é a pergunta e o texto depois é a resposta esperada.
- **Dataset...**: lista os conjuntos de casos já criados para escolher um.
- **Bots**: nomes dos bots que vão ser comparados, separados por vírgula.
- **Bot juiz**: bot que avalia as respostas; é opcional.
- **Rodar**: começa a comparação com os dados escolhidos.

**Bom saber**

- Para criar um dataset, é preciso nome e pelo menos um caso.
- Para rodar, é preciso escolher um dataset e pelo menos um bot.
- A tela fica vazia de experimentos quando ainda não foi rodado nenhum.

## Analytics
Mostra como os bots estão trabalhando: quantas execuções houve, quantas deram certo, quanto tempo levaram e quanto custaram.

**Onde fica:** Qualidade > Analytics.

**Passo a passo**

1. Escolha o período em **Período** e, se quiser, como os dados serão agrupados em **Granularidade**.
2. Se quiser, filtre por **Agente**, **Skill** ou **Status**.
3. Veja os gráficos e a tabela de detalhe por skill.
4. Se quiser levar os dados para outra planilha, clique em **CSV série**, **CSV por skill** ou **CSV eventos**.

**O que cada parte faz**

- **Período**: escolhe entre **24 h**, **7 dias**, **30 dias** e **90 dias**.
- **Granularidade**: agrupa os dados por **Hora**, **Dia**, **Semana** ou **Mês**.
- **Agente**: mostra só um bot ou **Todos**.
- **Skill**: mostra só uma habilidade ou **Todas**.
- **Status**: mostra só **Sucesso**, só **Falha** ou **Todos**.
- **CSV série**: baixa os dados do gráfico de evolução.
- **CSV por skill**: baixa os dados resumidos por habilidade.
- **CSV eventos**: baixa a lista de eventos do período.
- **Auto-melhoria: recomendações**: sugere melhorias quando uma skill fica abaixo do esperado.
- **Relatórios preset**: baixa relatórios prontos em **PDF**, **CSV** ou **JSON**.

**Bom saber**

- Quando não há execuções no período ou filtro escolhido, a tela mostra **Nenhum evento no período/filtro selecionado.**
- A seção **O que automatizar** ajuda a decidir se uma tarefa vale a pena automatizar, com perguntas sobre repetição, regra clara, se é digital e se errar é barato.
- Os relatórios prontos são **Weekly Bot Performance**, **Monthly Cost Analysis** e **Skill Evolution Summary**.

## Frota
Mostra, de relance, como cada bot está se saindo: quantas perguntas respondeu, quantas falharam, quanto tempo levou e quanto custou.

**Onde fica:** Qualidade > Frota.

**Passo a passo**

1. Abra a tela e veja os totais no topo: perguntas, falhas, taxa de sucesso, latência média (quanto demora a resposta), tokens e custo.
2. Role para baixo e veja um cartão por bot, com os mesmos números só daquele bot.
3. Se um bot estiver abaixo de 80% de sucesso e já tiver respondido pelo menos 5 perguntas, aparece um aviso no cartão dele.

**O que cada parte faz**

- **Perguntas**: total de perguntas respondidas pelos bots.
- **Falhas**: total de respostas que falharam.
- **Taxa Sucesso**: porcentagem de respostas bem-sucedidas.
- **Latência média**: tempo médio de resposta.
- **Tokens**: pedacinhos de texto pelos quais os serviços de IA cobram.
- **Custo**: quanto custou, quando o preço está configurado.
- **SUCESSO**: selo que aparece no cartão de cada bot quando ele está respondendo.

**Bom saber**

- Os números contam só desde que o programa foi ligado; reiniciar zera tudo.
- O custo só aparece se alguém configurou a tabela de preços fora da tela; sem isso, aparece um traço.
- Se nenhum bot estiver configurado, a tela mostra **Nenhum bot configurado na pasta de bots do gateway.**

## Logs
Mostra, ao vivo, o que está acontecendo por trás da tela, para você acompanhar o trabalho dos bots em tempo real.

**Onde fica:** Qualidade > Logs.

**Passo a passo**

1. Abra a tela e espere os eventos chegarem.
2. Se a tela estiver vazia, aguarde um pouco: os eventos aparecem conforme os bots trabalham.
3. Se você usa o programa no computador, pode escolher entre **Gateway** e **Desktop** e clicar em **Atualizar** para ver as últimas linhas.

**O que cada parte faz**

- **Ao vivo**: mostra os eventos conforme eles acontecem.
- **Aguardando eventos...**: aparece quando ainda não chegou nenhum evento.
- **Gateway**: mostra os registros do serviço que fica trabalhando por trás da tela.
- **Desktop**: mostra os registros do programa no seu computador.
- **Atualizar**: busca de novo as últimas linhas.
- **Abrir a pasta**: abre a pasta onde ficam os registros.

**Bom saber**

- A parte de **Logs do app** só aparece quando o programa está rodando no seu computador.
- As chaves e os tokens aparecem escondidos, para não vazar informação sensível.
- As linhas mais novas aparecem primeiro.

## Livro de Evidências
Guarda um registro assinado de cada vez que um bot usa uma ferramenta, para você conferir depois se tudo aconteceu como deveria.

**Onde fica:** Governança > Livro de Evidências.

**Passo a passo**

1. Veja no topo quantas entradas já existem e a chave usada para assinar.
2. Se quiser, escreva o identificador de uma execução em **Filtrar por execução** e clique em **Filtrar**.
3. Clique em **Verificar cadeia** para conferir se as entradas estão íntegras.
4. Clique em **Exportar JSONL** para baixar o arquivo com todas as entradas.

**O que cada parte faz**

- **Entradas**: total de registros guardados.
- **Raiz Merkle**: resumo que permite conferir se o conjunto de entradas não foi alterado.
- **Chave pública (Ed25519)**: chave usada para conferir as assinaturas.
- **Filtrar por execução**: mostra só as entradas de uma execução específica.
- **Filtrar**: aplica o filtro digitado.
- **Verificar cadeia**: confere se todas as entradas estão íntegras e na ordem certa.
- **Exportar JSONL**: baixa um arquivo com as entradas para conferir fora do programa.
- **Baixar**: aparece depois de exportar, para salvar o arquivo.

**Bom saber**

- Cada chamada de ferramenta de um bot vira uma entrada assinada aqui.
- Se ainda não houve nenhuma chamada, a tela mostra **Nenhuma entrada**.
- As entradas mostram selos como **bloqueada pelo egress**, **possível injeção** e **aprovada por** quando algo chamou atenção.

## Sentinela
Fica de olho no programa em tempo real e avisa quando algo está fora do normal, como uso alto de memória ou muitas falhas.

**Onde fica:** Governança > Sentinela.

**Passo a passo**

1. Veja os gráficos de **CPU**, **Memória**, **Latência p95**, **Taxa de erro** e **Fila**, com o limite de cada um.
2. Role para **Alertas recentes** para ver o que disparou.
3. Se houver uma correção sugerida, escreva seu nome em **Aprovador:** e clique em **Aprovar** ou **Rejeitar**.

**O que cada parte faz**

- **Anomalias em tempo real**: gráficos que se atualizam a cada 3 segundos.
- **Gate de remediação**: mostra quantas correções estão esperando sua aprovação.
- **Alertas recentes**: lista os alertas que apareceram.
- **Remediações (HITL)**: correções sugeridas que precisam da sua decisão.
- **Aprovador:**: seu nome, para registrar quem aprovou ou recusou.
- **Aprovar**: aceita a correção sugerida.
- **Rejeitar**: recusa a correção sugerida.

**Bom saber**

- Se ainda não houve nenhum evento, a tela mostra **Nenhum evento de segurança registrado**.
- Se não houver correção sugerida, aparece **Nenhuma remediação proposta.**
- A tela atualiza sozinha a cada 3 segundos.

## Segurança
Mostra, em números, quantas proteções estão ligadas e quantas decisões foram bloqueadas.

**Onde fica:** Governança > Segurança.

**Passo a passo**

1. Abra a tela e veja os números no topo.
2. Confira se **Proteções ativas** não está zerado e se **Decisões bloqueadas** faz sentido para o uso recente.

**O que cada parte faz**

- **Proteções ativas**: quantas regras de proteção estão ligadas agora.
- **Decisões bloqueadas**: quantas vezes uma proteção impediu uma ação.
- **Tokens de capacidade**: quantos tokens de permissão estão ativos.
- **Regras de saída**: quantas regras controlam o que sai para fora.
- **Regras de limpeza**: quantas regras limpam dados sensíveis antes de enviar.

**Bom saber**

- Esta tela só mostra números; para mudar as regras, é preciso configuração feita fora dela.
- Se os números estiverem todos zerados, pode ser que as proteções ainda não tenham sido configuradas.

## Governança
Mostra os cargos dos funcionários do sistema e se os planos de ação estão sendo aprovados antes de agir.

**Onde fica:** Governança > Governança.

**Passo a passo**

1. Veja a lista de **Cargos padronizados** e quantos funcionários há em cada um.
2. Confira **Plano antes de agir** para ver quantos planos estão pendentes, aprovados ou recusados.
3. Veja **Limitado por taxa** e **Rotinas no total** para entender o volume de trabalho.

**O que cada parte faz**

- **Cargos padronizados**: lista os 8 cargos, como **developer**, **designer** e **security auditor**.
- **Plano antes de agir**: mostra quantos planos esperam aprovação, foram aprovados ou recusados.
- **Limitado por taxa**: quantos funcionários estão com o ritmo limitado.
- **Rotinas no total**: total de rotinas cadastradas.

**Bom saber**

- Esta tela é mais técnica e um advogado quase nunca vai precisar mexer nela.
- Os números vêm de uma configuração feita fora da tela; se algo estiver zerado, pode ser que ainda não haja funcionários cadastrados.

## Tokens e cofre
Guarda as chaves de acesso dos bots e as informações para consultar processos do PJe, tudo em um só lugar.

**Onde fica:** Governança > Tokens e cofre.

**Passo a passo**

1. Para criar um token novo, escreva um nome, escolha a validade em dias e clique em **Criar token**.
2. Copie o valor que aparece na hora, porque ele não volta a aparecer.
3. Para guardar uma chave de provedor, escreva o nome e o valor e clique em **Guardar**.
4. Para consultar processos do PJe, preencha **CPF**, **Senha do PJe** e os endereços do 1º e do 2º grau, e clique em **Guardar**.

**O que cada parte faz**

- **Nome do token**: nome para identificar o token, como **cli do notebook**.
- **Validade (dias)**: por quantos dias o token fica válido.
- **Só leitura**: marca se o token só pode ler, sem alterar nada.
- **Criar token**: gera o token e mostra o valor uma única vez.
- **Revogar**: cancela um token já criado.
- **Nome da chave** e **Valor da chave**: nome e segredo de uma chave de provedor.
- **Guardar**: salva a chave no cofre.
- **Apagar**: remove uma chave do cofre.
- **CPF** e **Senha do PJe**: dados para o zylos consultar processos.
- **Endereço do 1º grau** e **Endereço do 2º grau**: endereço do serviço do tribunal, terminado em **.jus.br**.
- **Número do processo** e **Motivo**: para liberar um processo em segredo de justiça.
- **Liberar**: libera o processo escolhido.
- **Vincular Telegram**: gera um código para conectar seu Telegram.

**Bom saber**

- O valor do token aparece só uma vez; se fechar sem copiar, terá que criar outro.
- O cofre mostra só os nomes das chaves, nunca os valores.
- O zylos lê os processos do PJe só para consultar; não abre intimação e não protocola nada.
- O código do Telegram vale 10 minutos e só pode ser usado uma vez.
