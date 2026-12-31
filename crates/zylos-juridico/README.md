# zylos-juridico

Rotinas jurídicas do zylos (F64). Hoje: a conferência de citações de lei.

Dado um texto (peça, minuta, resposta de modelo), acha cada citação de artigo ou súmula e
confere contra um acervo local de normas:

- ✅ **confirmada**: o dispositivo existe no acervo (não prova que a frase diz o que ele diz);
- 🔴 **inexistente**: a norma está completa no acervo e o artigo não existe nela;
- ⚠️ **fora do corpus**: não dá para afirmar nem negar. Na dúvida, é sempre ⚠️.

Sem modelo e sem rede. O acervo é só lido.

## Uso

```sh
zylos citacoes peca.txt --acervo <pasta-do-acervo>      # ou ZYLOS_CORPUS_LEIS=<pasta>
echo "art. 186 do Código Civil" | zylos citacoes - --acervo <pasta> --format json
```

Sai com 1 quando há alguma 🔴, para servir de portão antes de mandar uma peça.

## Formato do acervo

```
<pasta>/jsonl/<categoria>/<id-da-norma>.jsonl   (ou <pasta>/jsonl/<id>.jsonl)
<pasta>/corpus-baseline.json                    (opcional: {"normas": {"<id>": <verbetes>}})
```

Uma linha por dispositivo: `{"artigo": "186", "texto": "Aquele que..."}`. O id é o nome do
arquivo (`codigo-civil`, `cdc`, ...; a tabela de apelidos está em `src/normas.rs`). Pastas que
começam com "." ficam de fora. Linha que não é JSON válido fica de fora e é contada no relatório.

## Quando 🔴 vira ⚠️

A negativa só vale com a norma completa. Vira ⚠️: acervo abaixo de 100 verbetes, norma abaixo da
linha de base, constituição estadual ou lei orgânica (edições datadas), artigo na faixa da norma
que esta substituiu (CPC/1973, CC/1916, Lei 8.666) e súmula ausente da compilação.

## Regras vencidas (F83.5)

`src/vencidas.rs` guarda as regras de contratos, sociedades e família que mudaram há pouco tempo,
cada uma com a regra de hoje, a fonte oficial e a data em que foi conferida. `verificar` acusa a
frase que ainda ensina a regra antiga (🟠 REGRA VENCIDA). É busca por palavras, sem modelo: frase
escrita de um jeito incomum pode passar. O aviso não muda o código de saída de `zylos citacoes`.

Para acrescentar uma regra: um item em `REGRAS`, com o que acusa e o que salva, e frases dos dois
tipos em `tests/dados/regras-vencidas.txt`.
