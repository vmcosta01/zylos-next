# Auditoria isolada da F94 "PDF, Word e apresentações sem programa instalado"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | `5d3d14ec` (PR 708, com os consertos dos defeitos 342 e 344) |
| Escopo | Tarefas 94.1 a 94.6: aceite, linha do TRACKRECORD (como alegação) e os arquivos principais de cada uma |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6, inclusive no das peças da storytold |
| Limites | O auditor não rodou nada e não viu o código das peças da storytold nem os arquivos usados nas medições. Respondeu "refutado em parte" nos seis itens. O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado; as provas no PC estão no TRACKRECORD.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 94.1 | REFUTADO EM PARTE | REFUTADO EM PARTE | `bomba.rs`; ver achados 1 e 2 |
| 94.2 | REFUTADO EM PARTE | NÃO-REFUTADO | A peça diz toda fonte trocada, também a que passou do limite; cada chamada tem memória nova |
| 94.3 | REFUTADO EM PARTE | REFUTADO EM PARTE | `tarja.rs` e `sobras.rs`; ver achados 3, 4 e 5 |
| 94.4 | REFUTADO EM PARTE | NÃO-REFUTADO | `fit_height` da peça já soma as margens de dentro da caixa |
| 94.5 | REFUTADO EM PARTE | NÃO-REFUTADO | Todos os avisos de senha das três peças caem em `SenhaError` ou `password` |
| 94.6 | REFUTADO EM PARTE | NÃO-REFUTADO | No Photoshop, 255 é opaco: `255 - valor` é mesmo o que falta |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência: testes de `zylos-pdf`, da leitura de PDF e da tarja, um `.odt` remontado com o `mimetype` no fim, e a abertura de 1.011 PDFs públicos e de teste antes e depois dos consertos, com o mesmo resultado em todos.

## 3. Achados

Os cinco foram consertados junto com este relatório.

1. **Média. 94.1.** A medida contra arquivo-bomba ia só até o primeiro `endstream` nos filtros que ela não sabe abrir; em LZW, essa palavra pode estar no meio dos dados. O auditor apontou o caso no Flate, onde ele não acontece. Na conferência apareceu também que o filtro RunLength não entrava na conta. Agora vale o tamanho declarado, quando é maior, e o RunLength conta.
2. **Média. 94.1.** Um bloco que passasse por imagem sem ser, como o desenho de uma página, ficava sem medir. Agora é medido depois de o arquivo abrir.
3. **Média. 94.3.** Com `aceitar_imagem_sem_leitura`, a resposta dizia que nenhum termo sobrou no arquivo, sem contar que a imagem não foi conferida. Agora manda avisar a pessoa e diz quais páginas.
4. **Média. 94.3.** Uma área toda fora da página não apagava nada, e a resposta dizia que havia tarja. Agora é recusada, com o tamanho da página.
5. **Baixa. 94.3.** A conferência da cópia pulava todo bloco com `/Width`, e não só as imagens.

## 4. Becos

- 94.1: palavra não se parte no risco (`pdf_xml.rs::pedacos`); vão de 5% da letra é ajuste de desenho, não espaço.
- 94.2: um `.odt` com o `mimetype` fora do lugar, contra a norma, é recusado com o motivo; não sai PDF errado.
- 94.3: a conferência percorre todos os objetos do arquivo, então os indiretos também são lidos.
- 94.4: tabela que passa da área reservada, mas cabe no slide, continua à vista.
- 94.5: o nome `a.doc.docx` é de propósito: mostra o original.
- 94.6: texto transformado em pontos é imagem, e o arquivo não guarda que foi texto; a miniatura do InDesign é sempre JPEG.

## 5. Situação

Os cinco achados foram consertados. O 94.2, que só esperava esta auditoria, passa.

Veredito: APROVADO.
