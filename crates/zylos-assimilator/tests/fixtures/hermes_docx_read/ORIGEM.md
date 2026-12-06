# Origem

`docx_read.py` é cópia sem mudanças de
[o script de mesmo nome da skill microsoft-office](https://github.com/NousResearch/hermes-agent/blob/5578674c/skills/productivity/microsoft-office/scripts/docx_read.py) do
[Hermes Agent](https://github.com/NousResearch/hermes-agent), commit
`5578674c`, licença MIT (Copyright (c) 2025 Nous Research).

- `adaptador.py`: contrato JSON da skill para a gravação (só traduz entrada, modos e erros).
- `gerar_documentos.py`: gera os documentos de teste em `documentos/`.
- `gravacao/`: gravação feita com python-docx 1.2.0 e Python 3.13
  (`cargo run -p zylos-assimilator --example gravar_hermes_docx`).

Escopo desta gravação: apenas os modos `--text`, `--structure` e `--styles`, que devolvem JSON
no stdout e não gravam arquivos. Os modos `--images` e `--revisions` estão fora de escopo.
O porte em Rust deverá reproduzir 100% dos casos gravados aqui.
