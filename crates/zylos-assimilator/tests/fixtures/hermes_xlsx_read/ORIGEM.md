# Origem

`xlsx_read.py` é cópia sem mudanças de
[o script de mesmo nome da skill microsoft-office](https://github.com/NousResearch/hermes-agent/blob/5578674c/skills/productivity/microsoft-office/scripts/xlsx_read.py) do
[Hermes Agent](https://github.com/NousResearch/hermes-agent), commit
`5578674c`, licença MIT (Copyright (c) 2025 Nous Research).

- `adaptador.py`: contrato JSON da skill para a gravação (traduz entrada, chama o script original e formata saída).
- `gerar_documentos.py`: gera as planilhas de teste na pasta `documentos/`.
- `gravacao/`: gravação feita com openpyxl 3.1.5 e Python 3.13
  (`cargo run -p zylos-assimilator --example gravar_hermes_xlsx_read`).

Fora de escopo: modos que extraem imagens ou gravam arquivos (ex.: `--csv --out`).
O porte em Rust focará apenas nos modos que escrevem no stdout (`--sheets`, `--json`,
`--csv` sem `--out`, `--formulas`, `--notes`, `--names`). O `--sheets` lista as tabelas e conta
os gráficos, como o original (`quadros.xlsx`).
