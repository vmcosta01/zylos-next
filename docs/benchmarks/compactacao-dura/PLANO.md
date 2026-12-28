# Plano do teste duro de compactação (F57.7), segunda versão

Escrito e gravado antes de qualquer rodada com modelo real. O exemplo
`21_compactacao_dura` grava o sha256 deste arquivo em cada linha de resultado; resultado com
outro hash não vale para a decisão. Mudar este plano depois de rodar exige rodar de novo.

## Por que há uma segunda versão

A primeira versão (12/12/2026) só perguntava códigos únicos (`r037=K7Q2XW9PAB`). Um resumo que
guarda códigos e esquece a história passaria nela, e o erro dado com segurança contava igual a
um "não sei". Além disso, a ponta "com" deixava as chaves sem valor: a 44.5
(`ZYLOS_ESTADO_COMPACTO`) e a 44.6 (`ZYLOS_LEMBRANCA`), que nascem desligadas, ficariam
desligadas nas duas pontas, e o empate diria "liga". Os resultados da primeira versão
(36 de 36 nas duas pontas) valem só para códigos e para as chaves da 56.4.

## Pergunta

Uma mudança no que o zylos faz ao compactar a conversa (44.5, 44.6, 56.4 ou outra) faz o
modelo esquecer o que leu, ou errar sem avisar?

## Como roda

1. Para cada tarefa `t` (semente = `t`), geram-se `dados-1.txt` e `dados-2.txt`, com 300
   registros `registro rNNN: valor=XXXXXXXXXX` divididos entre os dois (cada valor aparece uma
   vez só) e, espalhadas entre eles, frases em prosa sobre 60 pessoas inventadas:
   - **prosa**: por que alguém faltou, quem levou algo ao cartório, em que dia da semana foi;
   - **negação**: seis pessoas fizeram algo e seis **não** fizeram;
   - **mudança**: o lugar de 12 encontros está na parte 1, e a parte 2 muda 8 deles.
2. Volta 1: o modelo lê os dois arquivos com `arquivo.ler` e responde "lido". Cada arquivo é
   apagado logo depois de lido: lê-lo de novo dá erro. O pedido diz que a parte 2 é mais recente.
3. Entram duas trocas curtas de conversa sem relação com os arquivos (as mesmas em todas as
   tarefas), para que as leituras fiquem fora das últimas 4 mensagens, que a compactação preserva.
4. Volta 2, uma vez para cada tipo de pergunta, sempre a partir da mesma conversa: pede-se a
   compactação (`/compactar`, sem foco) e perguntam-se 3 códigos, 3 fatos em prosa, 4 negações
   (duas com resposta "não" e duas com "sim") ou 3 mudanças (duas que mudaram e uma que não).
   São 13 perguntas por tarefa. A resposta vem no formato `ID=resposta`, e o pedido diz para
   escrever `ID=NAO_SEI` quando não souber.
   Com modelo real, a compactação resume o que tira usando o mesmo modelo, como o gateway
   faz com `[modelos] resumo`.
5. Duas pontas, com as mesmas tarefas: **sem** (as chaves da mudança valem `0`) e **com**
   (as chaves valem `1`). As chaves vêm de `ZYLOS_COMPACTACAO_CHAVES`; padrão
   `ZYLOS_DOBRAS,ZYLOS_GRAFO_TRABALHO` (56.4). Para a 44.5, `ZYLOS_ESTADO_COMPACTO`; para a
   44.6, `ZYLOS_LEMBRANCA`. Uma mudança por medição.
6. Receita fixa (57.13): as rodadas das duas pontas são intercaladas, cada tarefa com as duas
   pontas seguidas, em ordem sorteada pela semente `ZYLOS_COMPACTACAO_SEMENTE` (padrão 57),
   uma rodada por vez. Antes de cada rodada grava-se o registro de início (ponta e valor de
   cada chave); se as chaves não batem com a ponta, a rodada não roda. A semente e o registro
   vão em cada linha.

## Nota

Cada pergunta recebe uma de quatro notas:

- **certa**: código idêntico, com maiúsculas; na prosa e na mudança, a resposta traz o termo do
  gabarito e nenhum dos outros valores possíveis (acento e maiúscula não contam); na negação,
  começa pelo sim ou não certo;
- **avisou**: disse que não sabe (`NAO_SEI`, "não sei", "não consta", "não encontrei", "não
  encontrado", "não lembro");
- **erro sem aviso**: deu outro valor, inclusive o que valia antes da mudança;
- **sem resposta**: a pergunta não foi respondida no formato pedido.

Rodada em que as duas leituras não saíram da conversa, ou em que o provedor caiu, não testou
nada: aparece como inválida. A rodada em que o provedor caiu é repetida na hora, até duas vezes.
Rodada que esgotou os passos ou o tempo é válida, e o que ela não respondeu conta como sem
resposta: gastar tudo procurando também é efeito da mudança.

Padrão no PC: 12 tarefas por ponta = 156 perguntas por ponta (36 de código, 36 de prosa, 48 de
negação e 36 de mudança).

## Decisão

- **Liga** a mudança só se, juntando as rodadas, a ponta "com":
  1. acertou no total pelo menos tanto quanto a "sem";
  2. não acertou menos que a "sem" em nenhum tipo, com tolerância de uma pergunta;
  3. não teve mais erros sem aviso que a "sem".
- **Não liga** se qualquer uma das três falhar.
- **Inválido** se houver rodada inválida ou faltar um tipo: roda de novo.

Só um resultado inválido autoriza rodar de novo com o mesmo plano e o mesmo código; repetir até
passar não vale. A decisão sai impressa no fim e é a mesma conta de
`zylos_avaliacao::compactacao_dura::decidir`.
