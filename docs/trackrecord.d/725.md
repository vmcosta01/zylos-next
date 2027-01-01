### 2027-01-01 — aceite no PC: itens provados de 31/12 a 01/01 com o programa de verdade

Provas feitas no Windows com o lote 84 (`8d357e34`), pasta de dados separada, e só dados inventados ou consultas públicas. Onde
não diz outro, o modelo foi o `claude-sonnet-5-5`. Uma execução por item, salvo indicação.

Passam a ✅:

- **33.12 ✅** (#702). Um plugin fictício foi promovido pelo painel, que abriu um PR de rascunho de verdade neste repositório
  (#706), fechado depois sem juntar. Prova de 31/12, com o código do #702, que está no lote 84.
- **43.1 ✅** (#280). Pedido numa issue real de um repositório de teste, com resposta certa; depois de religar, nada se repetiu.
- **43.6 ✅** (#340). A pessoa foi tirada da lista no meio da tarefa; a conversa não voltou e disse o motivo.
- **50.4 ✅**. PRs fictícios no GitHub real só entraram com 2 rodadas limpas (Sonnet e Astra).
- **54.11 ✅** (#335). 3 PRs fictícios entraram com um só teste do lote, com o master conferido.
- **66.3 ✅**. Consulta real ao DataJud com a chave pública, num processo público; a segunda consulta disse que não havia
  novidade. Sem modelo.
- **71.15 ✅**. 12 pedidos reais ao juiz em três blocos, com escala de 1 a 5.
- **71.23 ✅**. 3 fatias e 1 junção; a reflexão rara saiu em 2 fatias.
- **71.28 ✅**. Uma página da wiki que já existia foi corrigida por remendo, em commit.
- **71.40 ✅**. Entrada diferente com o mesmo nome de nó não foi reaproveitada.
- **75.15 ✅**. Wikipédia e GitHub lidos pela API oficial, antes do HTML.
- **79.1 ✅**. Dois PRs aprovados sozinhos foram acusados de quebrar juntos (Sonnet e Astra).
- **91.5 ✅** (#641). A página municipal do TJES foi aberta pelo programa, com 246 feriados lidos. Sem modelo.
- **92.1 ✅**. 4 de 4 perguntas com o arquivo certo em primeiro. Limite: projeto de 8 arquivos pequenos.
- **92.4 ✅**. Página do projeto e visita guiada escritas. Limite: a primeira chamada estourou 30 s e foi repetida.
- **F39.91 ✅**. Com a legenda, o modelo sem visão leu a placa e a cor; sem ela, disse que não via. Uma imagem.
- **D.9 ✅** (#224, #570). PR com 8 fotos reais da tela. A mudança de estilo era de teste.
- **D.10 ✅** (#224). O rascunho só saiu com 3 revisões limpas de 2 famílias de modelo; um commit novo exigiu outras.

Cumprem o aceite, mas continuam 🟡 porque fecham a fase e falta a auditoria dela:

- **51.6** (#363, #376, #545). PR aberto pelo zylos com plano, hash da evidência e risco; métricas de 15 PRs. Falta a da F51.
- **82.7**. Citação falsa reprovada com o acervo de leis ligado, prazo pela ferramenta e consulta real ao DataJud. Limite:
  3 das 10 rotinas. Falta a da F82.

Provados em parte, continuam 🟡:

- **43.8**: caiu, voltou com a nota e não repetiu o envio, mas era um POST local. Falta com push.
- **47.10**: `zylos prs enviar` levou um PR fictício até o merge. Falta `/enviar` digitado no chat.
- **50.3**: uma contestação foi mantida pelos dois revisores e subiu para decisão. Falta uma contestação aceita.
- **54.16**: o conserto com as 4 rodadas entrou, e sem elas ficou fora. O erro era fictício, e as rodadas, por linha de comando.
- **61.5**: fato trocado, com "antes" e "agora", depois de religar. Falta ao longo de dias.
- **64.2**: consulta real ao DJEN com inscrição fictícia, sem publicação nova.
- **71.8**: o erro 429 foi repetido e deu certo. Faltam 5xx, prazo e cancelar no meio.
- **71.24**: 3 medidas guardadas e curva calculada. Falta ver o tamanho escolhido em uso.
- **71.32**: o propositor leu rastros e aplicou uma mudança. Faltam os 4 rastros confirmados.
- **71.37**: 3 de 3 nós reaproveitados; mudando só o último, só ele rodou. As três classes não aparecem na resposta.
- **77.1**: a sombra gravou 1 caso sem mudar a decisão. Faltam 5 dos 6 pontos.
- **80.2**: 8 de 8 contas certas com a opção ligada. Amostra pequena.
- **91.3**: DJEN real pelo número, sem repetição. Falta a mesma publicação pelos dois caminhos.
- **F39.7**: memória parecida esperou o sim, com o motivo, pela API. Falta ver o pedido na tela.
