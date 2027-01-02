# Runbook: PDF, Word, apresentações e arquivos antigos sem programa instalado (F94)

## Visão geral

O zylos lê e cria documentos sem o Poppler, o Word, o PowerPoint ou o LibreOffice.

| Item | Ferramenta | O que faz | Onde está no código |
| --- | --- | --- | --- |
| 94.1 | `documentos.importar` e a leitura dos autos | lê PDF: texto, lugar de cada letra e figuras | `crates/zylos-pdf` |
| 94.2 | `documentos.word_para_pdf` | faz o PDF de `.docx`, `.doc`, `.rtf` e `.odt` | `crates/zylos-ferramentas/src/word_pdf.rs` |
| 94.3 | `documentos.tarjar_pdf` | apaga nome, número ou área de um PDF, numa cópia | `crates/zylos-ferramentas/src/tarja.rs` |
| 94.4 | `documentos.criar_apresentacao` | grava um `.pptx` e mostra a imagem de cada slide; num pedido de slides, o bot recebe antes o guia `apresentacao_guia.md` (F107.4) | `crates/zylos-ferramentas/src/apresentacao.rs` |
| 94.5 | `documentos.importar` | lê `.doc`, `.rtf`, `.odt`, `.xls`, `.xlsb`, `.ods` e `.ppt` | `crates/zylos-ferramentas/src/antigos.rs` |
| 94.6 | `documentos.abrir_design` e `documentos.importar` | lê Photoshop e InDesign: camadas, textos e imagem | `crates/zylos-ferramentas/src/photoshop_indesign.rs` |

## Nível Senior

- **PDF.** O leitor é o `hayro`, em Rust, dentro do próprio zylos. O Poppler saiu: no Windows ele não
  vem instalado, e sem ele nenhum PDF era lido.
- **Peças da storytold.** Os outros itens usam peças dos programas Craft, em versão fixa, como plugins
  WASM (`crates/zylos-sandbox/plugins/craft-*`). Cada uma recebe o arquivo e devolve o resultado: não
  vê rede nem pastas. Têm limite próprio de memória e de trabalho (`Pacote::grande`), maior que o dos
  outros plugins. Créditos, licenças e como trocar a versão:
  [`creditos-storytold`](../crates/zylos-sandbox/plugins/creditos-storytold/LEIAME.md).
- **Tarja.** A peça troca o conteúdo da página, e o zylos confere a cópia com outro leitor, o dele:
  texto, imagens, marcadores, anexos, comentários, metadados e versões antigas. Se o termo sobrar em
  algum lugar, nada é gravado. Cada foto é lida pelo OCR duas vezes, uma com a página e outra sozinha,
  porque texto escrito por cima dela esconde do OCR o que há embaixo.
- **Formatos antigos.** São convertidos para o formato novo e lidos pelo leitor de sempre. Assim só há
  um leitor de Word, um de Excel e um de PowerPoint para manter. `documentos.ler_word`, `ler_excel` e
  `ler_powerpoint` também os aceitam e convertem antes.
- **Tabela com bordas em PDF.** O leitor segue os riscos da página: cada texto vai para a célula em que
  está. Tabela sem bordas continua sendo achada pelo alinhamento dos textos.
- **Fontes.** A peça do Word não vê as fontes do computador: pede pelo nome, e o zylos as entrega. Se
  faltar, usa uma livre de mesma medida (Liberation, Carlito, Caladea) ou avisa qual trocou.
- **Alterações controladas.** O PDF sai com o texto final, sem o que foi excluído, e o resultado manda o
  bot contar que havia alterações sem aceitar. Com `mostrar_alteracoes`, elas saem riscadas e sublinhadas, como o
  Word faz por padrão. Comentários da margem ficam de fora, com aviso.

## Nível Pleno

```
cargo xtask plugins
cargo test -p zylos-pdf
cargo test -p zylos-ferramentas --all-features --lib tarja
```

O último comando também aceita `word_pdf`, `apresentacao`, `antigos` e `photoshop_indesign`. Sem
`--all-features` ele passa com zero testes.

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| "têm imagem que não consegui ler" na tarja | falta o `tesseract` | instale o `tesseract`; ou confira as páginas e peça de novo com `aceitar_imagem_sem_leitura` |
| "uma das áreas está fora da página" na tarja | as medidas não são desta página | nada foi gravado; use pontos de 1/72 de polegada desde o canto de cima, dentro do tamanho que a mensagem diz |
| "o termo ainda aparece em" na tarja | o termo sobrou no lugar citado | a cópia não foi gravada; peça a área desse lugar em `areas` |
| "nenhum dos termos aparece nas páginas" | o nome está escrito de outro jeito, ou é letra de mão | use outro termo ou marque a área |
| O PDF do Word tem mais ou menos páginas que o original | fonte trocada (o resultado diz qual) | instale a fonte e refaça |
| O PDF do Word saiu sem um trecho que aparece riscado no Word | o trecho foi excluído com controle de alterações | é o esperado; para vê-lo, peça "mostre as alterações" |
| "não coube no lugar" na apresentação | texto demais no slide | divida em dois slides |
| "o arquivo tem senha" | documento protegido | tire a senha no programa de origem |
| "a planilha é do Excel 95 ou mais velha" | formato que a peça não lê | abra num Excel ou LibreOffice e salve como `.xlsx` |
| "só veio o resultado da primeira célula" | fórmula de várias células em `.xls` | abra no Excel e salve como `.xlsx` |
| "foi salvo sem a imagem do conjunto" | Photoshop sem "maximizar compatibilidade" | salve de novo com essa opção; camadas e textos vêm assim mesmo |

## Nível Júnior

1. Ponha o arquivo na pasta de trabalho do bot.
2. Peça em português, por exemplo:
   - "Faça o PDF de `peticao.docx`."
   - "Apague o nome e o CPF da autora em `laudo.pdf`."
   - "Monte uma apresentação de 6 slides sobre este caso."
   - "Abra `cartaz.psd` e me diga os textos."
3. Leia o que o bot devolver. Fonte trocada, texto que não coube e página com imagem aparecem ali.
4. **Tarja: abra a cópia e olhe todas as páginas com imagem antes de enviar a alguém.** O OCR erra e não
   lê letra de mão. O original não muda.

Pare e peça ajuda se a cópia tarjada ainda mostrar algo que devia sumir. Não a envie.

## Word difícil nos testes (99.7)

Os documentos de teste de `crates/zylos-word/tests/dados/everything/` vêm do HeyPuter/everything (MIT,
crédito no `NOTICE`). `cargo test -p zylos-word --test dificeis` lê os 14 que já derrubaram a leitura:
texto de campo, grupo de formas e caixa com tabela. Dos 2.218 arquivos da coleção, 2.215 são lidos; os 3
com XML de prefixo fora do comum são recusados com mensagem. A aparência do PDF ainda não foi comparada
com a do Word.

## Referências cruzadas

- [Documentos e busca](../docs/documentos.md)
- [Runbook de imagens e figuras](rb-zylos-multimodal.md)
- Plano: F94 em [`docs/PLANO-100.md`](../docs/PLANO-100.md)

## Ver também


