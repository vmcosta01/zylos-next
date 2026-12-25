### 2026-12-25 — F85 (85.3 e 85.7): tabela dos autos com página e trecho, e prova de que o teste pega o defeito

- 🟡 **85.3 Tabela dos autos.** `juridico.tabela_autos` (criar, ler, preencher, ver), registrada pelo
  gateway: perguntas nas colunas, uma linha por peça ou PDF. A resposta só entra se o trecho existe na
  página citada e os números dela estão no trecho; "não consta" só depois de todo o texto ser lido.
  Página HTML com link para o trecho marcado e planilha com a aba "Provas". Evidência:
  `crates/zylos-juridico-ferramentas/tests/tabela.rs` (10 documentos inventados: 14 respostas com link
  e alvo, 6 "não consta"; trecho inventado e documento não lido recusados; arquivo trocado recusado).
  Rodada à mão com 10 PDFs inventados pelo `pdftotext` e clique conferido no Chromium. Falta ver um
  modelo de verdade preencher a tabela.
- ✅ **85.7 Prova de que o teste pega o defeito.** Em PR de conserto do zylos, a fila roda os testes
  novos com o conserto e sem ele (`zylos-prs/src/prova_do_teste.rs`, `GitLocal::provar_teste`).
  Evidência: testes `prova_*` em `git.rs` (bom passa, o que passa sem o conserto é recusado,
  interrompido devolve a pasta idêntica e não aprova) e
  `conserto_so_entra_com_a_prova_de_que_o_teste_pega_o_defeito` em `ciclo.rs`; rodada à mão com
  `cargo test` de verdade nos três desfechos.
- ✅ **Defeito achado no caminho:** no Linux com procps 4.0.4, o tempo limite do teste da fila encerrava
  todos os processos do usuário quando o número do grupo começava por 1 (`kill -KILL -1840` vira `-1`).
  Conferido com `strace`; conserto com `--` em `matar_arvore`.
