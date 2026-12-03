<!-- Linha da F37.18 para a fila juntar ao docs/TRACKRECORD.md (PRs não editam o TRACKRECORD). -->

### F37 — Paridade com o Claude Code

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 37.18 | Inteligência de código (LSP): erros de tipo logo depois de cada edição, "ir para a definição" e "quem usa isto" | ✅ | (este PR) | `crates/zylos-ferramentas/src/lsp/` (19 unitários), `crates/zylos-ferramentas/tests/lsp_real.rs` com rust-analyzer de verdade (pulado se ele não estiver instalado); docs em `docs/agente.md` e `docs/ferramentas.md` | Rascunho DeepSeek-V4.1-Flash, revisão GLM-5.3 e auditoria MiMo-V2.6-Pro via GhostCLI; 11 achados corrigidos |

**Registro (2026-12-03/04).** Ferramentas novas `codigo.diagnosticos`, `codigo.definicao` e `codigo.referencias`. `arquivos.escrever`, `arquivos.editar` e `arquivos.editar_varios` anexam à saída uma nota "Erros que o servidor de linguagem viu" quando o arquivo editado ficou com erro. Servidores: rust-analyzer (`.rs`), pyright (`.py`), typescript-language-server (`.ts/.tsx/.js/.jsx/.mjs/.cjs`) e gopls (`.go`), um por projeto e linguagem, reaproveitados. Chaves: `ZYLOS_LSP=desligado` desliga tudo, `ZYLOS_LSP_APOS_EDITAR=desligado` só a nota, `ZYLOS_LSP_<LINGUAGEM>` troca o comando. A espera pelos erros acompanha o progresso do servidor (`$/progress` e `experimental/serverStatus`), para não responder "nenhum erro" enquanto ele ainda indexa.

**Revisão (2026-12-03).** Corrigido: pedidos que expiram saem da lista de espera; `initialize` com falha mata o servidor; dois pedidos ao mesmo tempo não sobem dois servidores (o segundo ficaria órfão); a espera pelos erros não perde aviso e dá erro se o servidor cai; limites de 8 KiB por cabeçalho e 64 MiB por mensagem; trecho da linha fatiado por caractere (sem pânico com acentos); número de linha acima de u32 recusado; detecção de `[workspace]` mais tolerante. Rejeitado: "linha impressa a partir de 0" (já é a partir de 1). Pendente, baixo: lista de textos abertos não encolhe; comando com espaço no caminho em `ZYLOS_LSP_<LINGUAGEM>`; `codigo.referencias` relê o arquivo para cada linha.
