### 2026-12-29 — aceite na nuvem: 34 itens provados sem o PC

Provas da rodada 6, no master `8b80f9f0`, em Linux, com a pasta de dados separada, modelo de mentira e só dados
inventados ou públicos. Entra aqui só item cujo aceite escrito não pede Windows, celular, modelo de verdade nem a pessoa. Os dois de Windows (20.2 e 29.B6) vêm do CI.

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
- **20.2 ✅** (#121). No CI do lote 78, o job "Serviço do sistema (windows-latest)" instalou o serviço, iniciou, matou o
  gateway e viu o pid novo, parou e removeu sem deixar nada rodando.
- **29.B1 ✅** (#165). Com o gateway ligado: aparelho pendente recebe 401, confirmado recebe 200, o segredo do token não
  aparece no disco, 31 dias sem uso dão 401 e outro dono não vê o aparelho.
- **29.B2 ✅** (#165). Cinco pedidos por minuto por origem e depois 429; com 10 códigos errados o pareamento fecha por
  5 minutos até para o código certo. A origem pública com 403 é provada só por teste.
- **29.B3 ✅** (#165). A impressão no QR é o SHA-256 do certificado servido, com os IPs da rede local e do Tailscale, e o
  certificado é o mesmo depois de reiniciar.
- **29.B4 ✅** (#165). Sem `ZYLOS_CELULAR` a porta não abre; com ela, sem token dá 401, com `Origin` dá 403, e HTTP sem
  cifra e TLS 1.2 são recusados. A origem pública com 403 é provada só por teste.
- **29.B5 ✅** (#165). Aprovar pelo cliente de teste gravou o aparelho na auditoria, com e sem login configurado.
- **29.B6 ✅** (#165). No CI, o job "App instalado (Windows x64)" ligou a chave, mostrou o QR, pareou o cliente de teste e
  o aparelho ficou na lista. Os 29.B não pedem telefone; o uso num telefone de verdade fica nos itens do aplicativo.
- **35.5 ✅** (#122, #264, #517). Nove projetos com o gateway ligado: os quatro casos que pedem aviso avisaram, os cinco que
  pedem silêncio ficaram quietos, e com o relógio 19 horas à frente ninguém recebeu de novo.
- **38.3 ✅** (#170). Um aparelho recém-pareado é leitor: 358 rotas que mudam algo deram 403, as de leitura deram 200, e a
  lista do que ele pode fazer mudou com o papel.
- **41.15 ✅** (#195). O mesmo mod barrou `arquivos.escrever` pela CLI sem cockpit aberto; com o mod desligado, o arquivo
  foi criado depois do sim. O comando do mod também respondeu na CLI.
- **63.15 ✅** (#397). Com um endereço https real, o daemon mandou o sinal a cada 30 s e parou de mandar 90 s depois de o
  gateway congelar. Sem configuração nada sai, e endereço fora do ar só vira aviso no registro.
- **C9 ✅** (#432). O noturno de 28/12 rodou `simulados --abertas` sem achar marcador. Com um marcador plantado aqui, o mesmo
  comando saiu com erro para a issue fechada #296 e para marcador sem número, e passou para a issue aberta #66.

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
  (defeito 266; com o conserto, ainda fora do master, nenhuma repetiu). Com a correção mudada, nada do guardado foi usado.
- 38.7 (defeito 262), 41.14 (defeito 261), 47.3 (defeito 260) e 72.13 (defeito 263) falharam no critério.
- 32.13: com o Claude Code num terminal vivo, matar o gateway não matou o terminal. O aviso "esperando você" apareceu em
  1,5 s, mas sumiu uns 5 s depois com a pergunta ainda na tela (defeito 268). Com o conserto aplicado, que ainda não está no
  master, o aviso ficou até a resposta e apareceu no cockpit.
- 41.5: HTML, campo a mais e `javascript:` foram recusados; clicar num botão esvaziava o painel (defeito 267). Passou com
  o conserto aplicado, que ainda não está no master.
- F39.28 + F39.30: `zylos doutor` não mostra o estado do modelo local, que só existe na API (defeito 269). Com o
  conserto, ainda fora do master, mostrou carregando, pronto, dormindo e erro.
- F39.77 + F39.79: quando a rede cai, a CLI não diz se é seguro repetir (defeito 270). Com o conserto,
  ainda fora do master, passou a dizer.
- F39.93 + F39.96: o ffmpeg ausente é avisado e três quadros com marca de tempo chegaram ao modelo. Falta um modelo de
  verdade descrever o vídeo.
- 80.5: compila no macOS, mas os cinco testes de unidade só existem no Linux; no Windows não roda nenhum.

Aceites trocados em 29/12/2026, com o sim do Victor, porque os antigos eram vagos ou não tinham como ser provados: 32.6,
33.17, F39.81, 42.17, 50.10 e 71.27. O texto novo está em `docs/PLANO-100.md`. Passam a ✅:

- **32.6 ✅** (#660). Em 30 noites simuladas, com 20 memórias, cada mudança veio num cartão com o antes e o depois, a recusa
  não mexeu em nada, as 20 versões anteriores ficaram guardadas e a busca achou 20 de 20 no começo e no fim. O coordenador
  ainda podia trocar uma memória direto, sem cartão nem cópia (defeito 272); com o #660, não pode mais.
- **71.27 ✅** (#532). `docs/f71-notas-do-portao.md` foi refeito e descreve o portão do master `8b80f9f0`, já com o #660. O GPTAstra conferiu
  26 das 27 afirmações sem achar erro, e a que faltou, por não estar no trecho enviado, foi conferida no código. A ordem
  original, notas revisadas antes de mexer no código, não foi cumprida.

Seguem 🟡:

- 42.17: a fila avisa, uma vez por commit, quem edita `docs/TRACKRECORD.md` direto; ganhou teste em
  `crates/zylos-prs/src/ciclo.rs`. Falta o modelo de verdade seguir uma lição do caderno.
- F39.81: as duas pausas fora de laço ganharam o motivo escrito, e `xtask/src/pausas.rs` reprova pausa nova sem ele. Faltam
  20 rodadas do teste no Windows sem falha que passe só repetindo; em 28/12 uma ainda passou na segunda tentativa.
- 33.17 e 50.10: só o aceite mudou.

Auditoria isolada da F70, da F56 e do 63.16, com o Fable 5.2 e conferência no código: `evals/audits/f70-audit.md`,
`f56-audit.md` e `f63-audit.md`. Passam a ✅:

- **56.13 ✅** (#290, #460, #569). Nenhum achado se confirmou.
- **70.5 ✅** (#533, #557, #591). Nenhum achado se confirmou.
- **70.9 ✅** (#533, #591). Nenhum achado se confirmou.
- **70.12 ✅** (#533, #591). Nenhum achado se confirmou.

- **70.2 ✅** (#533, #591, #660). Nota e veredito escritos pelo bot em JSON chegavam ao juiz (defeito 275). Consertado no
  #660 e repetido: somem do pensamento e da resposta, também no meio do texto.

Seguem ✅, com defeito que a auditoria achou e o #660 consertou, repetido na nuvem:

- 56.1: duas rotinas de nome comprido viravam o mesmo mod, e a segunda gravava por cima (defeito 276). Agora são dois mods.
- 56.9: se o provedor mandava esperar zero, o rodízio insistia na mesma chave, 220 pedidos em 10 segundos (defeito 273).
  Agora são 2 pedidos, um em cada chave.
- 70.7: proibir um arquivo na tarefa valia como pedir por ele (defeito 274). Agora a leitura é acusada.

Segue 🟡: 63.16, porque 33 das 41 guardas não dizem qual teste tem de falhar e guarda morta não reprova o noturno
(defeito 278).
