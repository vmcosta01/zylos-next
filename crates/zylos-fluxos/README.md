# zylos-fluxos

Fluxos do editor visual do zylos: formato (JSON/TOML), validação, conversão para o DAG do orquestrador, agenda cron e importação do langflow.

## O que tem dentro

- `agenda`: Cron de 5 campos
- `expressao`: Linguagem de condições (F21.1): pequena, segura e validada antes de rodar.
- `gatilhos`: Gatilhos por evento em `.zylos/gatilhos.toml`: arquivo mudou, evento do GitHub, horário, webhook com safe wrap, bot terminou → prompt para um bot.
- `gatilhos_editar`: Edição do `gatilhos.toml` pela tela (F34.12): muda só o gatilho pedido e mantém os comentários, a ordem e os campos que a pessoa escreveu à mão no resto do arquivo.
- `langflow`: Importa fluxos do langflow (JSON exportado, testado com os projetos de exemplo do langflow 1.13).
- `portao`: F45.3, bloco portão.
- `vigia`: Vigia de arquivos para os gatilhos "arquivo mudou" (F59.6, base do F34.12).

## Testar

```sh
cargo test -p zylos-fluxos
```

## Documentos

- [Runbook: fluxos, gatilhos, rotinas, etapas com contrato, execução em leque (zylos)](../../runbooks/rb-zylos-fluxos.md)
- [RB-zylos-soar: SOAR como fluxo com gatilho de incidente (F21)](../../runbooks/rb-zylos-soar.md)
- [Runbook: Orquestração de Workflows Multi-Agente (Cerebelo)](../../runbooks/cerebelo-orchestration.md)
- [📚 Runbooks — Zylos-Next](../../runbooks/README.md)
