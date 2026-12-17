<!-- modelo: claude-fable-5.2 -->
## 1. O que este código faz

- **Fim de `forward` (decode)**: dois caminhos — caminho **CUDA Graph** (B=1, `1<=T<=6`, cache pronto, sem `automaton_routes`, KV `host_q8` só com UVA) e caminho **eager/prefill**.
- **PLE em host

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-fable-5.2 via GhostCLI · entrada 6674 / saída 3000 tokens
