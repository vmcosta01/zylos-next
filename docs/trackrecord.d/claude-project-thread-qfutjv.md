### 2026-12-29 — aceite na nuvem: 22 itens provados em Linux com o programa ligado

Provas da rodada 6, no master `8b80f9f0`, em Linux, com a pasta de dados separada, modelo de mentira e só dados
inventados ou públicos. Entra aqui só item cujo aceite escrito não pede Windows, celular, modelo de verdade nem a pessoa.

Passam a ✅:

- **31.2 ✅** (#84). Com dois donos de login próprio, sem login a resposta foi 401, e cada dono recebeu 404 em tudo do
  projeto do outro: conversa, cartões, memória, biblioteca, pendências, ordens e presença. Dois projetos de mesmo nome não
  se misturam, e quem só lê não escreve (403).
- **35.11 ✅** (#122). `cargo xtask quarentena` recusou um pacote publicado havia menos de uma hora e aceitou um antigo;
  exceção sem motivo foi recusada e com motivo passou.
- **43.4 ✅** (#280). Outro repositório, caminho absoluto, `..`, endereço inteiro de PR ou issue, `issue transfer`,
  `auth token` e `pr merge` foram recusados; os pedidos do próprio repositório passaram. O `gh` recebeu só o acesso do
  zylos, e um repositório com `credential.helper` próprio foi recusado antes de rodar.
- **45.14 ✅** (#405, #576). O coordenador recebeu as 5 perguntas uma vez; depois de reiniciar, as respostas foram no
  pedido e nada foi perguntado de novo.
- **52.7 ✅** (#328, #331). Com comandos `bash` de verdade no Docker, reler todos os rastros duas vezes não mudou nenhuma
  confirmação, e reiniciar também não. O estado aprendido no uso diário do PC não foi olhado.
- **54.1 ✅** (#257). Seis repositórios com armadilha foram recusados em `git.status`, `git.diff`, `git.commit` e no pacote
  de exportação, e nenhum programa deles rodou; seis repositórios normais passaram.
- **58.8 ✅** (#284, #419). No noturno de 28/12, 38 das 41 travas desligadas de propósito foram pegas pelos testes e o
  relatório listou a que sobrou: `argumento-trocado-derruba-aprovacao`, repetida aqui com o mesmo resultado. Ela não é do
  classificador de risco e não deixa buraco, porque uma segunda conferência barra o argumento trocado antes de executar;
  falta o teste separar as duas (defeito 265).
- **63.6 ✅** (#379, #402). Com ganchos reais, o que falha e o que demora ficaram calados depois de 3 falhas, o bom seguiu
  rodando e o bot terminou. A tabela com o tempo dos ganchos apareceu no navegador.
- **63.17 ✅** (#379). O portão compilado sem o avaliador de custo reprovou uma execução gravada pelo programa com
  "verificador ausente: custo"; com os quatro avaliadores, a mesma execução passou.
- **65.4 ✅** (#474, #517). 25 de 25 textos de erro de cota, tirados de páginas públicas (alguns completados a partir do
  formato conhecido), deram a hora certa ou "não sei" quando não há hora.
- **65.21 ✅** (#419, #576). Duas telas reais: a mesma foto passou e a que teve uma zona alterada foi reprovada.
- **69.4 ✅** (#558). A documentação oficial do Python mudou de desenho entre a 3.9 e a 3.12 (`div.section` virou
  `section`). Em 4 páginas, os 12 seletores antigos deixaram de achar o elemento, os 12 foram reencontrados com o valor
  certo e cada troca foi avisada.
- **79.2 ✅** (#530). Com um GitHub de mentira cujo CI nunca começa, `zylos prs rodar` cancelou uma vez, rodou de novo uma
  vez e, vencido o prazo outra vez, avisou; não repetiu o ciclo nem fez merge, mesmo com o sim dado. No GitHub real não foi
  visto.
- **79.15 ✅** (#530). Um servidor MCP de teste mandou um evento e o bot acordou uma vez; três repetições, outro assunto e
  outro evento não o acordaram, e o que passou de 2 por minuto foi ignorado. O conteúdo chegou marcado como de fora.
- **84.1 ✅** (#547). Um lote público de 3.000 exemplos (Alpaca), contado com o tokenizador do Qwen4, foi aceito; quatro
  versões estragadas (cortada, com pergunta da prova, sem fim de resposta, prêmio à mais longa) foram recusadas, cada uma
  pelo seu motivo.
- **F39.2 ✅** (#172, #517). Em bot com pasta fixa e Docker, `git status`, `git log`, `git diff`, `grep`, `cat`, `ls`,
  `find` e `wc` rodaram sem pedir aprovação e registraram o que abriram; 27 comandos que apagam, gravam ou baixam pediram
  aprovação, inclusive escondidos em `$( )`, crase, `awk`, `xargs` e segunda linha.
- **F39.39 + F39.40 ✅** (#174, #570). A origem de cada valor apareceu para bot, projeto e canal; escolha impossível foi
  recusada com explicação, e quem não administra não muda o que vale para todos.
- **F39.54 ✅** (#174). O cliente ligou o daemon sozinho em 1,9 s; com o cofre estragado, mostrou o erro do registro de
  partida.
- **F39.67 ✅** (#587). A rodada do CI deixou 158 sobras, e o teto `max_sobras` baixou de 200 para 170.
- **F39.107 + F39.108 ✅** (#587). Documento e skill reprovados esperaram com o motivo na tela, a versão antiga seguiu no
  ar, publicar o mesmo conteúdo não fez nada e cada versão saiu assinada.

Continuam 🟡:

- 52.1: o fato entrou no pedido depois da terceira confirmação, saiu quando foi desmentido e o bloco coube no limite.
  Falta a comparação da 52.8.
- 58.12: o Miri do noturno, repetido no master, passou com 74 testes. O aceite pede Miri no índice, que é SQLite em C e o
  Miri não executa: é preciso mudar o aceite ou aceitar o que já roda.
- 63.7: com Docker e Podman reais e a contenção furada de propósito, o canário parou antes de qualquer código. Falta o
  Windows.
- C11: mesma prova, mas a execução segue com erro de ferramenta em vez de terminar em `abortada_canario`.
- 81.1: o hash de n-gramas bateu nas 6.046 posições conferidas. Falta o embedding com os pesos do modelo.
- 38.8: de 29 julgamentos repetidos, 27 não chamaram o modelo; 2, feitos ao mesmo tempo que o primeiro, chamaram
  (defeito 266). Com a correção mudada, nada do guardado foi usado.
- 38.7 (defeito 262), 41.14 (defeito 261), 47.3 (defeito 260) e 72.13 (defeito 263) falharam no critério.
