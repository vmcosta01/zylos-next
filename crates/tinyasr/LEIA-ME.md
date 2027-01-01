# tinyasr (cópia)

Cópia do [tinyasr](https://github.com/dkaraush/tinyasr), commit `c2e03f2` de 29/12/2026, sob a
licença Apache 2.0 (`LICENSE`). A versão 0.1.0 do crates.io ainda é GPL: não a use.

Veio copiado, e não como dependência de git, porque o repositório original pesa mais de 1 GB com os modelos.

O que mudou aqui:

- `Word` ganhou `lp`, o log da probabilidade do token menos provável da palavra (o original
  guardava só o do último token e não o entregava).
- Saíram a interface em C (`ffi.rs`), o identificador de idioma (`lid/`) e o modo sem biblioteca padrão
  (`no_std_runtime.rs`), que o zylos não usa.
- Saíram as variáveis de ambiente de teste (`TINYASR_*`, `INT8_DOT`, `MAX_SYMBOLS`): o programa não
  muda de comportamento por uma variável esquecida.
- Saiu o teste de `tinypar.rs` que dependia de um arquivo no computador do autor.
- O código foi formatado com o `cargo fmt` do repositório. Para comparar com o original, formate os dois.

Os modelos não estão aqui: `zylos-fala` diz de onde baixá-los e confere o SHA-256.
