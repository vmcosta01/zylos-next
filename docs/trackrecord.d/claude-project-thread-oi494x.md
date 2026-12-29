### 2026-12-29 — F94: PDF, Word, apresentações e formatos antigos sem programa instalado

- 94.1 🟡 `crates/zylos-pdf`: lê PDF sem o Poppler. PDF público de 319 páginas: 99,6% das palavras do `pdftotext`, nenhuma página perdida, 5,7 s no programa final. As tabelas 3 e 4 de arXiv 1706.03762v7 saem com linhas e colunas; na 3, os hiperparâmetros da esquerda se juntam numa coluna. aceite: falta rodar no Windows
- 94.2 🟡 `crates/zylos-ferramentas/src/word_pdf.rs`: `documentos.word_para_pdf`. Seis documentos com o mesmo número de páginas do LibreOffice. aceite: falta comparar com PDFs feitos pelo Word
- 94.3 🟡 `crates/zylos-ferramentas/src/tarja.rs`: `documentos.tarjar_pdf` apaga do texto, das fotos e do resto do arquivo, e confere a cópia com outro leitor. Testes com página virada e cortada. aceite: falta rodar com modelo real no PC
- 94.4 🟡 `crates/zylos-ferramentas/src/apresentacao.rs`: `documentos.criar_apresentacao`, com a imagem de cada slide e aviso do que não coube. Mesma disposição no LibreOffice. aceite: falta abrir no PowerPoint
- 94.5 🟡 `crates/zylos-ferramentas/src/antigos.rs`: 316 de 338 arquivos públicos do Apache POI abriram, os outros dão o motivo. Palavras: 98,9% das do LibreOffice em .doc e .ppt; 99,8% das células de .xls iguais às do xlrd. aceite: falta rodar com modelo real no PC
- 94.6 🟡 `crates/zylos-ferramentas/src/photoshop_indesign.rs`: `documentos.abrir_design`. 34 arquivos do Photoshop e os de InDesign abriram. aceite: falta rodar com modelo real no PC

As peças da storytold rodam dentro do sandbox, em versão fixa; créditos em
`crates/zylos-sandbox/plugins/creditos-storytold`. Não abrem: Excel 95, .xlsb de versão beta e
Word 95 do Leste Asiático.

**Para a fila de merge:** fase nova, aprovada pelo Victor em 2026-12-29 (6 itens, plano em
`docs/PLANO-100.md`, seção F94). No título do TRACKRECORD, a última fase passa a F94; no resumo,
mais 6 tarefas em andamento, com as linhas acima na tabela da fase.

Em `docs/deriva/documentos-por-item.txt`:

```
94.1 runbooks/rb-zylos-arquivos-office.md
94.2 runbooks/rb-zylos-arquivos-office.md
94.3 runbooks/rb-zylos-arquivos-office.md
94.4 runbooks/rb-zylos-arquivos-office.md
94.5 runbooks/rb-zylos-arquivos-office.md
94.6 runbooks/rb-zylos-arquivos-office.md
```
