# zylos-pdf

Lê PDF em Rust puro (F94.1): texto com a posição de cada trecho, figuras e a página como imagem, sem o Poppler.

PDF em Rust puro (F94.1), sem o Poppler: o texto com a posição de cada trecho, as figuras e a página como imagem. Nada sai da máquina, e arquivo estranho dá erro, nunca derruba quem chama.

## O que tem dentro

- `bomba`: Mede quanto um PDF vira ao ser aberto, sem guardar nada: as bibliotecas expandem os blocos comprimidos sem limite, e um arquivo pequeno pode encher a memória (F69.2).
- `ocr`: Lê as páginas escaneadas com o `tesseract` do próprio computador (F114.1 e F114.2), e as que ele leu mal com um modelo, se houver um (F114.4).
- `modelo`: Modelo de leitura no próprio computador, para a página que o tesseract leu mal (F114.4).

## Testar

```sh
cargo test -p zylos-pdf
ZYLOS_EXIGE_OCR=1 cargo test -p zylos-pdf --test leitura   # com o tesseract de verdade
```

## Documentos

- [Runbook: PDF, Word, apresentações e arquivos antigos sem programa instalado (F94)](../../runbooks/rb-zylos-arquivos-office.md)
- [📚 Runbooks — Zylos-Next](../../runbooks/README.md)
- [Runbook: imagem, vídeo, voz, OCR, checagens de material (zylos)](../../runbooks/rb-zylos-multimodal.md)
