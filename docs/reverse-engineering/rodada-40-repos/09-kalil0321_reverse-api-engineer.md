## kalil0321/reverse-api-engineer (5868cae, Python, MIT)
**O que é:** CLI que transforma sites em clientes de API tipados: um navegador (humano ou agente) grava o tráfego HTTP em HAR e um agente de código escreve o cliente em 10 linguagens.
**Como funciona:**
- `src/reverse_api/chrome_mcp.py`: anexa ao Chrome do usuário via DevTools (`--autoConnect`).
- `src/reverse_api/auto_engineer.py` + `agent_browser.py`: modo automático (Playwright MCP grava HAR); prompts em `prompts/auto/*.md`.
- `src/reverse_api/verification_mcp.py` + `engineer.py`: ferramenta MCP `report_client_verified` que o agente precisa chamar depois de rodar o cliente de verdade, em vez de adivinhar sucesso por comandos de shell.
**Ideias novas para o zylos:**
- Site → cliente de API: gravar HAR navegando e gerar um conector/ferramenta tipada a partir dele — novo; estende F14/F27 (conectores) e o rastreador.
- Ferramenta explícita de "verifiquei de verdade" — estende 35.1/32.3.
- run_id + HAR guardado permite regerar o cliente sem navegar de novo — estende 34.2/44.1.
- Lançador `.cmd` seguro no Windows (rejeita metacaracteres de batch, `runtime_commands.py`) — estende 34.1.
**Veredito:** garimpar (forte).
