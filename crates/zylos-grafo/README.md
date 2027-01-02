# zylos-grafo

Grafo de estado explícito do zylos: nós, arestas condicionais, ciclos, subgrafos, checkpoints com time-travel, interrupção humana, streaming e armazém de longo prazo.

Grafo de estado explícito (F25.1c): o equivalente do LangGraph em Rust.

## O que tem dentro

- `armazem`: Memória de longo prazo entre threads (o `Store` do LangGraph): itens por espaço de nomes (`["usuario", "ana", "preferencias"]`), com busca.
- `declarativo`: Grafo escrito em JSON (para a API e para quem não programa em Rust).
- `guardiao`: Onde os checkpoints ficam: na memória (testes, rodadas curtas) ou numa pasta, uma linha JSON por checkpoint em `<pasta>/<thread>.jsonl` (sobrevive a reinício).
- `prontos`: Nós prontos para conversar com um modelo e usar ferramentas, e o ReAct montado com eles.

## Testar

```sh
cargo test -p zylos-grafo
```

## Documentos

- [Runbook: Orquestração de Workflows Multi-Agente (Cerebelo)](../../runbooks/cerebelo-orchestration.md)
- [Runbook: fluxos, gatilhos, rotinas, etapas com contrato, execução em leque (zylos)](../../runbooks/rb-zylos-fluxos.md)
- [Runbook — zylos-gateway](../../runbooks/zylos-gateway.md)
