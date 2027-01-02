# HANDOFF F94 — PDF, Word e apresentações sem programa instalado

> **Situação em 2027-01-01:** 6 itens no registro, todos concluídos ✅.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md) · **Auditoria:** [f94-audit](../../evals/audits/f94-audit.md)

## 1. Contexto Aprovado

A fase F94 foi aprovada pela pessoa dona do sistema em 2026-12-29, com 6 itens.
O objetivo é ler, converter, tarjar e criar documentos sem Word, LibreOffice, Poppler nem programa da Adobe no computador.
As peças de Word, planilha, apresentação, tarja e design vêm da storytold (MIT ou Apache-2.0, com crédito), em versão fixa, e rodam no sandbox WASM, sem rede nem pastas.

## 2. Artefatos Gerados

Os arquivos sem pasta ficam em `crates/zylos-ferramentas/src/`; as peças, em `crates/zylos-sandbox/plugins/craft-*`.

| Item | O que ficou pronto | Onde |
|---|---|---|
| 94.1 | Texto com posição, tabelas, figuras e página como imagem | `crates/zylos-pdf` e `crates/zylos-rag/src/pdf_*.rs` |
| 94.2 | PDF de .docx, .doc, .rtf e .odt, com aviso de fonte trocada e de alteração sem aceitar | `word_pdf.rs` |
| 94.3 | Tarja que apaga do arquivo inteiro e confere a cópia antes de gravar | `tarja.rs` e `crates/zylos-pdf/src/sobras.rs` |
| 94.4 | Apresentação .pptx com a imagem de cada slide e aviso do que não coube | `apresentacao.rs` |
| 94.5 | Leitura de .doc, .xls, .ppt e parentes | `antigos.rs` |
| 94.6 | Leitura de Photoshop e InDesign | `photoshop_indesign.rs` |

Como usar e o que fazer quando falha: [rb-zylos-arquivos-office](../../runbooks/rb-zylos-arquivos-office.md).

## 3. Blockers Conhecidos

Nenhum. Limites aceitos: o OCR da tarja pode não ver letra de mão, e a resposta pede que a pessoa olhe essas páginas; planilha do Excel 95 e Word 95 em alfabeto oriental não abrem, e o motivo é dito.

## 4. Próximo Passo Esperado

Nenhum obrigatório.

## 5. Perguntas Abertas

Nenhuma.
