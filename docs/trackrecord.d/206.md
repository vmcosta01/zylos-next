### 2026-12-08 — /simplificar: versão zylos do code-simplifier da Anthropic

| Item | O quê | Status | Evidência |
|---|---|---|---|
| simplificar | Comando `/simplificar [sugerir] [profundo] [alvo]` (e `/simplifique`, `/simplify`) trocado no gateway por um roteiro: escopo pelo diff, testes antes, papel embutido `simplificador-codigo` (adaptado do code-simplifier da Anthropic, Apache-2.0), testes depois com volta ao texto guardado do que quebrar, `verificador-simplificacao` independente no modo profundo; `sugerir` usa `propositor-simplificacao`, sem ferramentas de edição | 🟡 | `cargo test -p zylos-gateway --lib -- simplificacao agentes_arquivo comandos_api`; `cargo test -p zylos-gateway --test execucoes_api simplificar_vira_o_roteiro_com_prova` |

Escrito por GPTAstra e revisado por Opus 5.5 (GhostCLI). Da revisão: o modo sugerir ganhou um papel
sem edição; o verificador e o desfazer usam o texto guardado antes da simplificação (o git.diff
misturava as mudanças da pessoa); separadores de linha Unicode saem do alvo; o teste de
integração confere as frases da prova. Falta: rodada real com modelo no PC.
