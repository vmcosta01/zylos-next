### 2026-12-29 — aceite no PC: 18 itens provados com o programa de verdade

Provas da rodada 6, feitas no Windows nas noites de 28 e 29/12, com o master `8b80f9f0` e os PRs do lote 79 juntos, pasta de
dados separada e só dados inventados. Onde o registro diz "modelo real", foi o `claude-sonnet-5-5`, salvo indicação.

Passam a ✅:

- **26.2 ✅** (#548, #601). Noite de 29/12 no master `8b80f9f0`: os seis alvos de fuzz passaram sem achado, com cerca de
  70 milhões de entradas somadas. A linha da tabela fala em sete alvos no aceite; são seis, em `fuzz/fuzz_targets/` e na
  matriz de `.github/workflows/noturno.yml`.
- **34.10 ✅** (#123, #630). Provedor real atrás de um repasse local que devolveu 529 por 3 minutos, com o servidor derrubado
  no meio. As três execuções concluíram sozinhas, as 24 gravações saíram sem repetir e a orientação chegou uma vez só.
- **34.17b ✅** (#431, #576). No PC, mostrou os 24 GB de memória e a placa RTX 3050 de 6 GB certos e sugeriu três modelos
  que cabem.
- **46.9 ✅** (#394, #625). No GitHub real, em repositório privado de teste: com a permissão válida a fila publicou, e com a
  vencida recusou. As revogadas aparecem como revogadas. Não testado: publicar com permissão revogada. O carimbo de um PR
  que entrou com a permissão vencida se perdia (defeito 251, em conserto).
- **47.4 ✅** (#339, #384). Com modelo real, a troca do modelo padrão sugeriu a carta; ela trouxe 12 rascunhos, e um foi
  publicado e apareceu na lista de skills. Quem respondeu ao pedido de aprovação foi o roteiro do teste, não uma pessoa
  na tela.
- **47.7 ✅** (#339, #382). O resumo de 1, 3 e 6 meses bateu com o banco em 540 execuções simuladas. Limite: não foi usado um
  mês real, por serem dados pessoais, e a tela não foi vista.
- **75.12 ✅** (#536, #553). As frases de ataque do teste, repetidas no PC, deram o resultado esperado (25/12).
- **79.5 ✅** (#530). Com modelo real, o segundo pedido do mesmo item foi apontado. Se o primeiro já terminou, abre sem aviso.
- **79.6 ✅** (#530). Leitura verdadeira dos discos e da memória do Windows. Com o mínimo posto em 90%, segurou o trabalho
  pesado e avisou uma vez; com 1%, deixou rodar. Limite: não foi visto com o disco realmente acabando.
- **79.7 ✅** (#530). Com modelo real, as conversas registraram os pedidos, nenhuma notificou, e a lista saiu completa.
- **79.11 ✅** (#530). Com modelo real, quem escreveu não revisou; quando o único revisor era o autor, a revisão não abriu.
- **79.12 ✅** (#530). Com modelo real, a conversa que ia desistir achou a saída num arquivo da biblioteca do projeto, tentou
  mais uma vez, acertou e citou a fonte. Limite: que ela para depois de uma segunda falha só está nos testes automáticos.
- **79.13 ✅** (#530). Com modelo real, só o texto do cartão atravessou para o outro projeto, e só com o sim.
- **85.8 ✅** (#583, #644). Com modelo real, a tabela saiu cheia nas duas rodadas, o campo errado gerou aviso e o botão "Pedir ao
  bot para corrigir" mandou o pedido na conversa (defeito 244 consertado).
- **90.3 ✅** (#613). Com modelo real, a lição "Procurar o mesmo padrão no resto do código" chegou ao coordenador e ao
  programador, que consertou também os dois arquivos irmãos.
- **90.4 ✅** (#613). Com modelo real, num repositório plantado, o bot leu 11 de 11 arquivos e achou as duas ideias que
  estavam fora do README e dos 8 primeiros arquivos.
- **89.13 ✅** (#640). Pelo gateway, o segundo modelo, real, barrou a frase que a fonte não sustentava. Quem escreveu a frase foi
  um autor simulado.
- **89.14 ✅** (#640). Com modelo real, datas e validade certas em 3 de 3 rodadas.

Regras do #610 (segundo registro de 2026-12-25): passam a ✅ as duas linhas que esperavam modelo real, plano, tarefa e
simplificação antes do PR, e o PR com exceção de fase sem auditoria. No PC, a exceção parou o PR até o sim; que ela segure
sozinha está no teste de `crates/zylos-prs/src/ciclo.rs` (#642). Nas linhas do #642, passam a ✅ a 242 e a 245.

Provado no PC, mas continua 🟡:

- **89.2, 89.3, 89.5, 89.6** (#608, #640): páginas e ligações, caderno, origem das respostas e separação de clientes passaram com
  modelo real no PC. Falta o celular, que o aceite pede. Na 89.2, abrir a pasta no Obsidian não foi provado.
- **89.7 e 89.11** (#608): os defeitos achados no PC, mistura de duas empresas numa página (257) e nome que sobrava no histórico
  (258), passaram no reteste com os consertos do #640 que ainda vão entrar.
- **47.1** (#336, #385): a entrevista com modelo real virou skill publicada com o sim, mas o bot fez perguntas próprias, não as
  oito previstas (defeito 256, em conserto).
- **79.3** (#530): com modelo real, resposta cortada ou vazia não levou à nova tentativa nem à troca de modelo (252).
- **79.10** (#530): tarefa que ainda esperava aparecia como "trabalhando", e saíram dois resumos no fim (254).
- **85.12** (#583): janelas e menus só com o teclado passaram no aplicativo do Windows. Falta o Android.
- **88.4** (#571): 5 das 7 tarefas do plano passaram com modelo real. Faltam mover e renomear no Explorador e ler a versão do
  Windows nas Configurações.
- **32.9**: a recusa de um pacote malicioso conhecido passou, sem baixar nada. Falta rodar um conector bom pelo `npx`.

A 38.10, que já era ✅, foi repetida com o ajuste do #625: com modelo real e o ajuste em "Em todos os bots", o pedido grande
mostrou o resumo e esperou o sim em 4 de 4. O ajuste foi mudado pelo servidor, não pela tela.

Defeitos consertados e conferidos, sem mudar o estado de nenhum item: 126 (17 de 17 frases), 228 (gravar uma lembrança caiu de
uns 16 s para no máximo 2 s), 236, 238, 239 (o juiz aceitou 58 de 60 e 19 de 20 verdadeiras, e barrou todas as falsas) e 240
(exemplo 25, 8 de 8).
