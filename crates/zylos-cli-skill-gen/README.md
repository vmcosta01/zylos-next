# zylos-cli-skill-gen

F33 trilha B / item 34.8: gera skill a partir do --help de qualquer CLI instalada e verifica rodando

Skill gerada a partir do `--help` de qualquer CLI instalada (item 34.8, F33 trilha B).

## O que tem dentro

- `emitter`: Escreve o `SKILL.md` e os casos de verificação.
- `parser`: Leitura do texto de ajuda.
- `verifier`: Verificação por execução: cada caso só pede ajuda, numa pasta temporária vazia, com ambiente limpo e tempo limite.

## Testar

```sh
cargo test -p zylos-cli-skill-gen
```

## Documentos

- [Runbook: Fases 4–7B — Sandbox, Skills, Search e Verificação (padrões CORTEX)](../../runbooks/fase4-7b-sandbox-skills-cortex.md)
- [Runbook — zylos-browser (navegador real via CDP + WebMCP)](../../runbooks/zylos-browser.md)
- [Runbook: HTTP, OpenAPI, Composio, Google Workspace, bancos, canais (Telegram, Discord, WhatsApp), adaptadores (zylos)](../../runbooks/rb-zylos-integracoes.md)
- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](../../runbooks/rb-zylos-skills.md)
