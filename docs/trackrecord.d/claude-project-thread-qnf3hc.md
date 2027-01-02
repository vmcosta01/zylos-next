### 2027-01-02 — F112: personagens 3D que se mexem

Aprovada pelo Victor em 2027-01-02. Crate nova `zylos-personagem`, em Rust puro, e a ferramenta `personagem.criar`. Nenhum programa novo no PC.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 112.1 | Corpo, roupa e esqueleto | 🟡 | #PR | `crates/zylos-personagem/src/corpo.rs` e `malha.rs`; `personagem_sai_conferido_com_foto_e_sem_programa_instalado` em `crates/zylos-ferramentas/tests/criacao.rs`. | aceite: três personagens de um bot andando num jogo no PC |
| 112.2 | Movimentos | 🟡 | #PR | `crates/zylos-personagem/src/movimento.rs`; `personagem_anda_no_godot_com_a_cor_pedida`, com o Godot 4.7 de verdade: os quatro movimentos existem, os que repetem repetem e a perna sai do lugar. | aceite: o mesmo da 112.1 |
| 112.3 | Conferência automática | 🟡 | #PR | `crates/zylos-personagem/src/confere.rs`, com um teste por defeito. Numa varredura de 45 fichas, nenhuma falhou. | aceite: o mesmo da 112.1 |
| 112.4 | Comparar com um desenho | 🟡 | #PR | `crates/zylos-personagem/src/compara.rs`; `desenho_de_referencia_melhora_a_ficha_e_respeita_o_pedido`: a forma foi de 63% a 78%, e a cor de 67% a 91%. O "desenho" desse teste é a foto de outro personagem da própria ferramenta, e não um desenho feito à mão. | aceite: um desenho do Victor |
| 112.5 | Pintura | 🟡 | #PR | O teste do Godot lê de volta a cor da camisa, das listras e da calça, iguais às pedidas. | aceite: o mesmo da 112.1 |
