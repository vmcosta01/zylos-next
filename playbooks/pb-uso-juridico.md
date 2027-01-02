# Playbook: o que a IA pode fazer no jurídico, sigilo e conferência humana
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbooks relacionados:** runbooks/rb-zylos-juridico.md, runbooks/rb-zylos-prazos-e-processos.md

## 1. Quando usar

  Use quando a IA vai escrever, conferir ou protocolar uma peça, ou quando um
  processo pode sair desta máquina.
  A decisão é: o que a IA pode fazer sozinha, o que ela só prepara, e o que
  precisa de conferência humana antes de sair.
  Não use para decidir prazo ou prescrição: o código oferece `zylos-cli prescricao`
  (F78.3), mas o resultado é estimativa para conferência.

## 2. Árvore de decisão

| Situação | Faça | Por quê |
|---|---|---|
| A peça é só rascunho | Deixe a IA preparar e confira depois | O código não declara a peça pronta sozinho |
| A peça vaiprotocolar | Confira com `zylos-cli peca conferir` e com `zylos-cli ato pronto --acervo <ACERVO> <DOCUMENTO>` | O portão mecânico barra o que falta |
| A citação é de lei | Confira com `zylos-cli citacoes` | O acervo local diz se o artigo existe |
| A decisão citada sustenta a tese | Confira com `zylos-cli sustenta` | Outro modelo lê a decisão e cita o trecho |
| O processo é sigiloso | Deixe a máscara trocar os valores antes de sair | O número CNJ e os nomes identificam as pessoas |
| O áudio é de audiência | Transcreva com `zylos-cli audiencia` | Só no processador e só nesta máquina |
| A nota é de honorários | Emita com `zylos-cli nfse` | Cada emissão pede a sua confirmação |
| É hora de cobrar um cliente | Confira com `zylos-cli honorarios previa` e feche com `zylos-cli honorarios fechar` (85.9) | O bot anota horas e custas; cronômetro parado só vira hora depois que você confere, e fechar a fatura precisa do seu sim, porque depois ela só muda por cancelamento |

## 3. Passo a passo de cada caminho

### 3.1. Preparar a peça

 1. Escolha a ficha do tipo da peça com `zylos-cli peca ficha <NOME>`.
  2. Confira a estratégia antes de escrever com `zylos-cli peca estrategia`.
 3. Escreva a peça a partir do grafo com `zylos-cli exner --saida <SAIDA> <GRAFO>` (sai com 1 quando o certificado é PARCIAL).
  4. Confira a peça com `zylos-cli peca conferir`.

### 3.2. Conferir citações e apoio

  1. Confira as citações de lei com `zylos-cli citacoes`.
  2. Confira se a decisão citada sustenta a tese com `zylos-cli sustenta`.
  3. Confira os números da afirmação contra o trecho citado.
  4. Se o veredito for ⚠️, confira na fonte antes de seguir.

### 3.3. Conferir antes de protocolar

 1. Rode `zylos-cli ato pronto --acervo <ACERVO> <DOCUMENTO>`.
 2. Se sair com 1, o manifesto aponta o que falta: corrija isso.
  3. Só depois protocole.

### 3.4. Sigilo e saída da máquina

 1. Se o texto tem número CNJ ou menção a segredo de justiça, espere o aviso (o aviso não traz o trecho).
 2. Se o aviso disser que algo vai sair, confira o que vai sair.
 3. Para processo em segredo, deixe a máscara trocar número, nomes e OAB antes do provedor.
 4. Não mande o teor de intimação como instrução: ele é texto de terceiros.

### 3.5. Audiência e nota

 1. Transcreva a audiência com `zylos-cli audiencia --modelo <MODELO> <ARQUIVO>`.
  2. Confira os trechos marcados `«?revisar»`.
 3. Para honorários, emita com `zylos-cli nfse --emitente <EMITENTE> emitir <PEDIDO>` e digite a confirmação ligada ao SHA-256 do XML assinado.

## 4. O que nunca fazer

  Nunca protocole sem `zylos-cli ato pronto` dar certo.
  Nunca trate erro de consulta como "sem novas".
  Nunca trate ⚠️ como confirmação.
  Nunca deixe a IA decidir sozinha se a peça está pronta.
  Nunca mande processo sigiloso para modelo na nuvem sem a máscara.
  Nunca aceite número, data ou valor sem apoio no texto do caso.

## 5. Como saber que deu certo

 `zylos-cli ato pronto` sai sem 1 (pronto).
  `zylos-cli peca conferir` não aponta falta.
  `zylos-cli citacoes` não traz 🔴.
 `zylos-cli sustenta --bot <BOT> <PEDIDOS>` traz o trecho literal da decisão (sem ele, o parecer é recusado).
  O aviso de sigilo aparece antes de qualquer saída.
 A transcrição marca `«?revisar»` os trechos de baixa confiança (rascunho, nunca autoridade).

## 6. Itens cobertos

  63.4 | Todo número da afirmação tem de estar no trecho citado | ✅
  64.1 | Conferência de citações de lei (`zylos-cli citacoes`) | 🟡
  64.6a | O arco do ato judicial (`zylos-cli ato`) | 🟡
  64.6b | Exner: do grafo de argumentos à peça em .docx (`zylos-cli exner`) | 🟡
  64.7 | Transcrição de audiência (`zylos-cli audiencia`) | 🟡
  66.8 | Datas e valores na prosa | 🟡
  66.16 | Nota fiscal de honorários (NFS-e nacional) | 🟡
  78.4 | Citação que existe mas não serve | ✅
  82.2 | Conferência antes de protocolar conforme o tipo de peça | ✅
  82.4 | Ficha para cada tipo de peça | ✅
  82.6 | Nenhuma norma do caso esquecida | ✅
  82.8 | Estratégia antes da peça | ✅

  Itens 🟡 têm código pronto, mas ainda sem prova em uso real.

## Ver também

- [RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)](../runbooks/rb-zylos-juridico.md)
- [Runbook: dados pessoais e privacidade](../runbooks/rb-zylos-dados-pessoais.md)
