# Origem

`xlsx_to_csv.py` é cópia sem mudanças de
`skills/productivity/microsoft-office/scripts/xlsx_to_csv.py` do
[Hermes Agent](https://github.com/NousResearch/hermes-agent), commit
`90f5ed2c426c6eb41f8975d243e4f697033ee760`, licença MIT (Copyright (c) 2025 Nous Research).

- `adaptador.py`: contrato JSON da skill para a gravação (só traduz entrada e erros).
- `gerar_planilhas.py`: gera as planilhas de `planilhas/`.
- `gravacao/`: gravação feita com openpyxl 3.1.5 e Python 3.13
  (`cargo run -p zylos-assimilator --example gravar_hermes_xlsx`).

O porte em Rust está em `crates/zylos-sandbox/plugins/hermes-xlsx-csv`. Fica de fora, e o
porte devolve `NaoSuportadoError`: fórmulas compartilhadas traduzidas, fórmulas de matriz e
de tabela, e células com data ISO 8601 (`t="d"`). Nenhuma delas aparece em planilha salva pelo
openpyxl; se aparecerem numa gravação nova, o portão aponta.
