### 2026-12-24 — F74 (74.1 a 74.12): pedaços melhores para a busca

- 74.1 ✅ Crate `zylos-tokens`: conta com o tokenizador do modelo de busca e, sem ele, estima 3 caracteres por token (medido: 2,98 no corpus). Substitui as contas próprias de `zylos-mods`, `zylos-browser`, `zylos-grafo-codigo` e `zylos-agente`.
- 74.2 ✅ `comparar_cortes` (`crates/zylos-rag/tests/avaliacao.rs`) mede qualquer receita nas 200 perguntas, com o modelo completo. Resultado em `evals/rag/CORTES.md`: nenhum corte novo venceu, e o padrão continua `caracteres:800/120` (88,0% no top 5; `tokens:270/40` fez 86,5%, com mais acertos em 1º lugar).
- 74.3 ✅ Corte medido em tokens, com mínimo de frases e sobreposição em frases inteiras (`corte.rs`).
- 74.4 ✅ Tabela dividida repete legenda e cabeçalho em Markdown, HTML, CSV e XLSX (`tabela.rs`).
- 74.5 ✅ Código cortado por função e classe em Rust, Python, TypeScript, JavaScript e Go (`codigo.rs`, `zylos-grafo-codigo/src/partes.rs`). 1.501 arquivos do repositório cortados sem perder linha.
- 74.6 ✅ Contexto do vizinho antes, depois ou dos dois lados; entra na busca, não no texto mostrado.
- 74.7 ✅ Corte onde o assunto muda (`semantico.rs`), local.
- 74.8 ✅ Vetor do pedaço tirado da seção inteira (`Motor::tardios`, em `embeddings_onnx.rs`).
- 74.9 🟡 Corte por modelo de linguagem, desligado, com teto de US$ 0,05 por documento (`crates/zylos-rag/src/por_modelo.rs`). Testado só com modelo falso; aceite: cortar um documento real com um bot de verdade no PC.
- 74.10 ✅ Regras de corte em TOML, com padrão em português (`regras_pt_br.toml`, `ZYLOS_RAG_REGRAS`).
- 74.11 🟡 `zylos-cli rag pedacos --ver` gera a página colorida, e clicar num documento na aba Documentos mostra os pedaços (`apps/zylos-cockpit/src/components/documentos_panel.rs`). aceite: olhar a tela no aplicativo instalado.
- 74.12 ✅ Cada documento guarda a receita e o texto original; trocar a receita avisa no log e na tela, e `zylos-cli rag reindexar` refaz.
- Revisão pelo GPT-6.3 Astra em 7 partes: 5 defeitos confirmados no código e corrigidos (contas quadráticas em documento grande e vetores tardios desalinhados na reindexação, entre eles).
