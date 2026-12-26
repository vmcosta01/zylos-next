# HANDOFF F76 — Agir na tela sem susto

> **Situação em 2026-12-26:** 10 itens no registro, todos concluídos ✅.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md) · **Auditoria:** [f76-audit](../../evals/audits/f76-audit.md)

## 1. Contexto Aprovado

A fase F76 foi aprovada pela pessoa dona do sistema em 2026-12-21, com 10 itens.
O objetivo é o zylos agir no computador sem repetir, sobrescrever ou clicar no lugar errado, mesmo depois de uma queda.
As ideias vêm do NVIDIA NOCA; o código é próprio, em Rust.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde |
|---|---|---|
| 76.1 | Retomada depois de uma queda sem aprovação antiga nem troca de modelo ou ferramenta | `crates/zylos-agente/src/retomada_fixa.rs` |
| 76.2 | Tecla e clique em três estados, com trava quando o resultado é incerto | `apps/zylos-desktop/src-tauri/src/computador/entrada.rs` |
| 76.3 | Conferências coladas no clique e um prazo só | `apps/zylos-desktop/src-tauri/src/computador/conferencia.rs` |
| 76.4 | Aprovação amarrada à configuração do servidor MCP | `crates/zylos-ferramentas/src/mcp.rs` |
| 76.5 | `arquivos.copiar`, que nunca sobrescreve e continua de onde parou | `crates/zylos-ferramentas/src/copiar.rs` |
| 76.6 | `computador.ler_elementos` e clique pelo elemento | `apps/zylos-desktop/src-tauri/src/computador/uia.rs` e `elementos.rs` |
| 76.7 | Servidor MCP conferido contra o processo que o zylos lançou | `crates/zylos-ferramentas/src/mcp_lancamento.rs` |
| 76.8 | Contexto mínimo para cada ajudante, com a lista do que ficou de fora | `crates/zylos-agente/src/pacote_papel.rs` |
| 76.9 | Terminal que sabe o fim do comando, o código de saída e a pasta | `crates/zylos-terminais/src/comando.rs` e `marcas.rs` |
| 76.10 | Limpeza e saúde pelo pior resultado, erros sem caminhos nem valores | `crates/zylos-sentinel/src/honesto.rs` |

## 3. Blockers Conhecidos

Nenhum. Limites aceitos: no macOS o executável do servidor MCP não é conferido; `sem_dados` não reconhece um segredo solto no meio do texto; no cmd, `ocupado` não é informado.

## 4. Próximo Passo Esperado

Nenhum obrigatório. Os achados baixos 4 a 6 da auditoria podem entrar numa próxima mudança nesses arquivos.

## 5. Perguntas Abertas

Nenhuma no registro.
