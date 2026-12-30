### 2026-12-30 — aceite no PC: mais 8 itens provados com o programa de verdade

Provas feitas no Windows de 28 a 30/12, com código que entrou no master pelo lote 80 (`36b8a372`), pasta de dados separada e
só dados inventados. Onde o registro diz "modelo real", foi o `claude-sonnet-5-5`.

Passam a ✅:

- **33.17 ✅** (#182, #629). Com modelo real, um bot achou e usou as três skills, de Word, PowerPoint e Excel, no programa
  verdadeiro. No PowerPoint com imagens, contou as 7, disse que o modo de imagens não foi portado e tirou por programa os 6
  arquivos diferentes, conferidos.
- **45.7 ✅** (#391, #652). Uma orquestração real foi barrada por um termo da lista, sem o aviso mostrar o termo. A frase do
  aviso foi corrigida depois da prova e não foi repetida no PC.
- **46.5 ✅** (#388, #652). O cartão apareceu na aba Sentinel com um coletor OTLP local: 3 enviados e 1 falha, provocada de
  propósito. Limite: descarte por fila cheia não foi provocado.
- **60.5 ✅** (#318, #652). Um mod foi instalado, um arquivo dele foi editado e a atualização preservou a edição.
- **63.11 ✅** (#397, #412, #576). A cópia agendada rodou sozinha no PC, nos três casos do teste. A agenda confere a cada 10
  minutos. Limite: programa encerrado no meio da cópia deixa um arquivo `.zip.parcial`.
- **63.18 ✅** (#397, #402, #652). O alerta de verificação parada apareceu para os recibos de saída. O marcador foi envelhecido
  à mão; as outras verificações não foram exercitadas.
- **65.16 ✅** (#419, #652). Num repositório git do teste, a ligação antiga foi mantida quando o arquivo quebrou, voltou com o
  arquivo bom e saiu na segunda quebra seguida, com as quebras de linha do Linux e do Windows. Limite: arquivo que mistura as
  duas não foi coberto.
- **72.7 ✅** (#541, #591, #652). A limpeza rodou sozinha cerca de 10 minutos depois de ligar, tirou uma lembrança envelhecida
  à mão, e o bot voltou a responder com ela depois de restaurada. Das repetidas, uma saiu e a de outro bot ficou intacta.

Provado no PC, mas continua 🟡:

- **68.15** (#653). Num PDF de 340 páginas, com modelo real, passaram as duas buscas e o aviso de leitura parcial, no Windows com o
  `pdftotext` do Git. Quando o pedido era somar o documento todo, as 170 partes foram lidas e as contas parciais batiam com o
  gabarito, mas o tempo do teste (1200 s) acabou antes da resposta (defeito 328, em conserto).
- **57.10** (#278, #334, #652). A resposta da pessoa não virava decisão na memória no uso real (defeitos 319 e 322). O conserto
  está no #681, ainda fora do master.

Defeitos consertados e conferidos no PC, sem mudar o estado de outro item: 246 (conferir um conector não liga serviço nem
servidor, #657), 248 (junção de repetidas), 250 (mapa do código com quebra de linha do Windows), ambos do #652, e 259,
300 e 301 (leitura de documento enorme por programa, #653).
