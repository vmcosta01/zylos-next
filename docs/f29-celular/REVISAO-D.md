# F29 etapa D: revisão independente

**Data:** 2026-12-06 · **Juiz:** gpt-6-astra (via GhostCLI), diferente dos autores (claude-sonnet-5-5 e claude-fable-5.2 escreveram os rascunhos; o coordenador aplicou e testou). Entrada: `TAREFAS-D.md` e o diff da etapa (sem PNG/XML gerados). Veredito do juiz: **aprovado com correções**.

| # | Achado do juiz | Sev. | Conferido no código | O que foi feito |
|---|---|---|---|---|
| 1 | D-T5: falta o workflow da CI que baixa os modelos do OCR; sem ele a medida com OCR não roda na CI | Alta | Procede | Mudar `.github/workflows/` precisa de aprovação (AGENTS.md, Boundaries). A medida só-árvore roda em todo `cargo test`; a com OCR roda no PC (`ZYLOS_OCR_MODELOS`) e o resultado fica em `evals/mobile/medidas.json` com o SHA-256 dos modelos. Pendência registrada. |
| 2 | `verificar_depois` tirava uma segunda captura para o OCR de `esperar_ver`, diferente da usada para ver se a tela mudou | Média | Procede | Uma captura só depois da ação, reaproveitada pelo OCR (`ler_png`). |
| 3 | Custo em US$ do verificador do modo cuidadoso não é somado | Média | Não procede | O uso do verificador entra com `e.gasto.somar_uso`, o mesmo caminho do modelo ajudante (`uso_ajudante`), que o precificador converte. |
| 4 | Desempate por `numero` em `achar_sem_acento` contradiz "empate, o primeiro" | Média | Não procede | `max_by` com `b.numero.cmp(&a.numero)` trata o menor número como maior, então o primeiro ganha; coberto pelos testes do `localizar`. |
| 5 | Comparar bytes do PNG para `tela_mudou` é frágil | Média | Em parte | Só é usado quando a árvore é idêntica; o `screencap` do mesmo aparelho é estável. Mantido e documentado em `docs/mobile.md`. |
| 6 | Texto da tela entra no pedido ao verificador sem escapar (injeção) | Média | Em parte | O pedido marca tudo como dado; o pior caso é um veredito errado, que só orienta o agente (não executa nada). Mantido. |
| 7 | `validar` do gerador não confere que exatamente um elemento tem a caixa do alvo | Baixa | Procede | `validar` confere agora, com teste. |
| 8 | `allow(dead_code)` repetido nos campos do YAML | Baixa | Procede | Comentado (os campos são lidos pela medida, não pelo gerador). |
| 9 | `Tocar` e `Digitar` repetem o mesmo padrão | Baixa | Procede | Mantido por ora; anotado para quando `deslizar` ganhar verificação. |

Achado do coordenador ao revisar: o modo cuidadoso pedia a tela depois com o argumento `dispositivo`, mas as ferramentas usam `aparelho`. Corrigido.
