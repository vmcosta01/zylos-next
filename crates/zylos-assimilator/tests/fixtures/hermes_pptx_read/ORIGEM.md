# Origem

`pptx_read.py` é cópia sem mudanças de
[o script de mesmo nome da skill microsoft-office](https://github.com/NousResearch/hermes-agent/blob/5578674c/skills/productivity/microsoft-office/scripts/pptx_read.py) do
[Hermes Agent](https://github.com/NousResearch/hermes-agent), commit
`5578674c`, licença MIT (Copyright (c) 2025 Nous Research).

- `adaptador.py`: contrato JSON da skill para a gravação (traduz entrada, chama o script e captura stdout).
- `gerar_documentos.py`: gera as apresentações de teste na pasta `documentos/`.
- `gravacao/`: gravação feita com python-pptx 1.0.2 e Python 3.13
  (`cargo run -p zylos-assimilator --example gravar_hermes_pptx`).

Fora de escopo desta gravação: modos que extraem imagens (`--images`) ou gravam arquivos no disco.
O porte em Rust/WASM cobre apenas os modos `padrao`, `outline` e `notas`, com o
inventário de imagens e gráficos (`imagens.pptx` e `graficos.pptx`).
