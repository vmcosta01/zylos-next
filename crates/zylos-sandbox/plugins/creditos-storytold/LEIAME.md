# Peças da storytold

Os plugins `craft-*` são adaptadores do zylos em volta de peças dos programas Craft, da
[storytold](https://github.com/storytold), licença MIT ou Apache-2.0. Cada um usa uma versão fixa,
registrada no `Cargo.lock` dele:

| Plugin | De onde vem | O que faz |
| --- | --- | --- |
| `craft-tarja` | pdfcraft, craft-libs | apaga trechos de um PDF |
| `craft-word` | wordcraft, craft-libs | pagina e grava PDF; converte `.doc`, `.rtf` e `.odt` em `.docx` |
| `craft-slides` | deckcraft, craft-libs | monta, desenha e converte apresentações |
| `craft-planilha` | gridcraft, craft-libs | converte `.xls`, `.xlsb` e `.ods` em `.xlsx` |
| `craft-design` | craft-libs, indd-utils | lê Photoshop e InDesign |

Nesta pasta estão os avisos (`NOTICE-*`) e as licenças de cada projeto, como eles pedem. O
`craft-word.wasm` leva dentro as fontes Inter, Source Sans 3, Source Serif 4 e JetBrains Mono, sob a
SIL Open Font License 1.1 (`OFL-*.txt`).

O nome e a marca ArtCraft não são abertos, e o zylos não os usa. As peças rodam no sandbox, sem rede
e sem ver as pastas do computador.

## Trocar a versão

1. Leia o que mudou no repositório de origem, entre a versão fixa e a nova.
2. Troque o `rev` no `Cargo.toml` do plugin e rode `cargo update` dentro da pasta dele.
3. Rode `cargo xtask plugins` e os testes do `zylos-ferramentas` com `--all-features`.
4. Copie de novo o `NOTICE` do projeto.

Se o plugin deixar de carregar com `import ... __wbindgen_placeholder__`, uma dependência nova pediu
o navegador: as substitutas ficam em [`sem-navegador`](../sem-navegador).
