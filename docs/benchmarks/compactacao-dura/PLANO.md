# Plano do teste duro de compactação (F57.7)

Escrito e gravado antes de qualquer rodada com modelo real. O exemplo
`21_compactacao_dura` grava o sha256 deste arquivo em cada linha de resultado; resultado com
outro hash não vale para a decisão. Mudar este plano depois de rodar exige rodar de novo.

## Pergunta

Uma mudança no que o zylos faz ao compactar a conversa (44.5, 44.6, 56.4 ou outra) faz o
modelo esquecer o que leu? No context-mode, o mesmo teste caiu de 72% de acerto sem a mudança
para 6% com ela, porque o resumo saiu sem as fontes.

## Como roda

1. Para cada tarefa `t` (semente = `t`), gera-se `dados.txt` com 300 registros
   `registro rNNN: valor=XXXXXXXXXX`; cada valor tem 10 caracteres e aparece uma vez só.
2. Volta 1: o modelo lê `dados.txt` com `arquivo.ler` e responde "lido". O arquivo é apagado
   logo depois da leitura: lê-lo de novo dá erro.
3. Entram duas trocas curtas de conversa sem relação com o arquivo (as mesmas em todas as
   tarefas), para que a leitura fique fora das últimas 4 mensagens, que a compactação preserva.
4. Volta 2: pede-se a compactação (`/compactar`, sem foco) e pergunta-se o valor de 3
   registros escolhidos pela semente. Resposta no formato `rNNN=VALOR`.
   Com modelo real, a compactação resume o que tira usando o mesmo modelo, como o gateway
   faz com `[modelos] resumo`.
5. Duas pontas, com as mesmas tarefas: **sem** (as chaves da mudança valem `0`) e **com**
   (as chaves ficam no padrão). As chaves vêm de `ZYLOS_COMPACTACAO_CHAVES`; padrão
   `ZYLOS_DOBRAS,ZYLOS_GRAFO_TRABALHO` (56.4).
6. Receita fixa (57.13): as rodadas das duas pontas são intercaladas, cada tarefa com as duas
   pontas seguidas, em ordem sorteada pela semente `ZYLOS_COMPACTACAO_SEMENTE` (padrão 57),
   uma rodada por vez. Antes de cada rodada grava-se o registro de início (ponta e valor de
   cada chave); se as chaves não batem com a ponta, a rodada não roda. A semente e o registro
   vão em cada linha.

## Nota

- Acerto por igualdade exata de `chave=valor` (espaços, `*` e crases são ignorados; `:` vale
  como `=`; o valor tem de ser idêntico).
- Rodada em que a compactação não tirou nada não conta (não testou nada) e aparece como
  inválida.
- Padrão no PC: 12 tarefas por ponta = 36 perguntas por ponta.

## Decisão

- **Liga** a mudança só se as duas pontas têm rodadas válidas das mesmas tarefas e a ponta
  "com" acertou pelo menos tanto quanto a "sem".
- **Não liga** se a ponta "com" acertou menos.
- **Inválido** se faltar rodada válida numa ponta ou numa tarefa: roda de novo.

A decisão sai impressa no fim e é a mesma conta de `zylos_avaliacao::compactacao_dura::decidir`.
