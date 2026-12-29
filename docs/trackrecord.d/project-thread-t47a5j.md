### 2026-12-29 — 85.8: o bot vê os campos também quando lê a ferramenta por um programa (defeito 244)

- 🟡 85.8 Telas ao vivo no chat. No PC, a tabela saiu cheia nas duas rodadas e o aviso de campo errado apareceu, mas ao corrigir o bot trocou a tabela por texto: ele releu a ferramenta por `programa.executar`, que só mostrava o texto e não os campos.
  - Programa que chama ferramenta de leitura termina com os campos dela, uma linha por ferramenta, até quatro (`crates/zylos-agente/src/programa.rs`, `crates/zylos-agente/src/lib.rs`). `programa.api` deixou de mostrar os campos do próprio formato.
  - O aviso da tela mostra o caminho completo do campo, como `dados.itens.caminho` (`crates/zylos-telas/src/avaliar.rs`).
  - `arquivos.listar` não mostra mais a pasta interna `.zylos`, a não ser que ela seja pedida em `caminho` (`crates/zylos-ferramentas/src/arquivos.rs`).
  - Testes: `quem_monta_tela_ve_pelo_programa_os_campos_da_ferramenta`, `campo_que_faltou.rs` e `listar_so_mostra_a_pasta_do_zylos_a_quem_pede`.
- Falta repetir no PC a correção pelo botão com um bot de verdade.
