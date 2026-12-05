### 2026-12-05 — F39 grupo A: economia de contexto e tokens (F39.5, 17, 18, 19, 24, 72, 73, 92)

- ✅ F39.24 fidelidade do resumo (`fidelidade.rs`): resumo que inventa é recusado e o texto fica arquivado. Testes de unidade + `tests/laco.rs::resumo_que_inventa_e_recusado_e_o_texto_fica_arquivado`.
- ✅ F39.5 minificação do que vai ao modelo (`minificar.rs`, níveis por `ZYLOS_MINIFICAR`); relatório de tokens poupados no detalhe do passo.
- ✅ F39.17 estimador de relevância na ordem da compactação (`estimador.rs`).
- ✅ F39.18 arquivo de contexto + ferramenta interna `contexto.recuperar_faixa` (`arquivo_contexto.rs`).
- ✅ F39.19 prefixo do cache de prompt e taxa de acerto por passo (`cache_prefixo.rs`, campo `cache_prompt` da execução).
- ✅ F39.72 ranking de símbolos (`zylos-grafo-codigo/src/ranking.rs`).
- ✅ F39.73 pacote de contexto + ferramenta `codigo.empacotar_contexto`; `FonteDisco` recusa `..`, absolutos, links para fora da raiz e arquivos > 5 MB.
- ✅ F39.92 orçamento de imagem em toda saída de ferramenta; recusa imagem com mais de 40 M pixels antes de decodificar.
- ✅ `docs/ferramentas.md` regenerado. `cargo test` de zylos-agente, zylos-ferramentas e zylos-grafo-codigo verde; clippy `-D warnings` limpo nos três.
- 🟡 Pendentes: F39.22 e F39.41 (esperam o PR #155), F39.25, break-even da reescrita no passo de compactação, medição em execução real.
- Método: cada tarefa rascunhada por GPTAstra (GhostCLI) em conversa nova, revisada por Opus 5.5 (spec + qualidade), lote auditado por Fable 5.2.
- Itens de revisão recusados, com motivo:
  - R-T12: voltar a não marcar `primeira_edicao = Some(0)` quando o sistema muda (a revisão de T6 pediu esse comportamento: sistema novo invalida o cache todo).
  - R-T8: trocar `div_ceil` pela fórmula manual (o clippy do workspace exige `div_ceil`); tirar o teste que lê `src/lib.rs` (o cargo roda os testes na pasta do crate).
  - R-T13: forma do `match` em `Registro::chamar` (equivalente) e remover o teste extra de "sem corte não muda" (cobre o caminho sem custo).
  - A-1: ordem de posição incluir mensagens que não são resultado (são puladas no laço); laço de linhas repetidas (já é linear); listar chaves existentes no erro de `contexto.recuperar_faixa` (chaves são hashes e ajudam o modelo a se corrigir); variáveis de ambiente no teste de fidelidade (CI não as define).
  - A-2: posição do item no teste de `codigo.empacotar_contexto` (o símbolo pedido é o primeiro por casamento exato); corte com 2 imagens restantes tira a última (só acontece quando a primeira sozinha já estoura o teto).
