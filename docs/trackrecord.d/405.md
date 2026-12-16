### 2026-12-16 — F45 (método ICM), terceira leva: 45.9 a 45.14

- 45.9 🟡 `_index.md` gerado por pasta (`zylos_documentos::indice_pasta`, `zylos-cli documentos indice [--conferir]`): 2 testes.
- 45.10 🟡 impacto de mudar um documento (`zylos_grafo_codigo::impacto_docs`, `consumes`/`produces` no frontmatter, Entradas/Saídas de `CONTEXT.md`, links e `.zylos/consumidores.toml`; `zylos-cli documentos impacto`): 3 testes.
- 45.11 🟡 reorganizar pastas com segurança (`zylos_documentos::reorganizar`, `documentos reorganizar propor|aplicar --aprovado`): copia, confere quantidade e sha256, corrige links (inclusive de referência), só então apaga; plano aprovado por hash. 5 testes.
- 45.12 🟡 teste do agente frio (`zylos_documentos::agente_frio`, `documentos frio`): 2 testes.
- 45.13 🟡 um lugar por fato (`zylos_documentos::fatos`, `documentos fatos`): 2 testes.
- 45.14 🟡 questionário fixo de projeto e alerta de estrutura em excesso (`zylos_empresa::questionario`, `Loja::questionario`, `excesso()`): 2 testes. Falta ligar o questionário à criação de projeto (F31).
- Processo: rascunhos do MiMo pela GhostCLI (45.9, 45.11, 45.13, 45.14) com boa parte reescrita; simplificador e revisão independente pelo MiMo (o Opus estourou o tempo nas 5 tentativas); 7 achados reais corrigidos. Testes e clippy verdes no PC e na nuvem.
