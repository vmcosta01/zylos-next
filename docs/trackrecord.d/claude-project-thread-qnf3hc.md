### 2026-12-29 — 93.25 a 93.28: peça conferida, foto do jogo, .glb menor e Sculta

Aprovados pelo Victor em 2026-12-29, depois do estudo do Sculta. Em 11 peças medidas, 13 das 19 peças erradas que o Blender entregou sem erro tinham malha aberta ou pedaços soltos.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 93.25 | Conferência da peça no Blender | 🟡 | #PR | `crates/zylos-ferramentas/src/criacao/pecas.rs` e `blender_epilogo.py`; `conferencia_aponta_peca_partida_e_aberta` em `crates/zylos-ferramentas/tests/criacao.rs`, com o Blender de verdade: unida, empilhada, aberta e do avesso. Skill `skills/pecas-3d`. | aceite: o bot conserta ou conta o defeito de uma peça no PC |
| 93.26 | Foto do jogo no Godot e física Jolt | 🟡 | #PR | `foto` em `crates/zylos-ferramentas/src/criacao/godot.rs`; a parte da foto em `foto_mostra_a_tela_do_jogo` ainda não rodou: só vale no Windows, e o do GitHub não prende o programa, então a prova é no PC. No Linux a foto é recusada com o motivo, e isso está testado. | aceite: o bot vê a tela de um jogo no PC |
| 93.27 | Arquivo 3D menor | 🟡 | #PR | `crates/zylos-ferramentas/src/criacao/compactar.rs`; `glb_menor_para_a_web_e_para_o_godot`, com o gltfpack 1.3 e o Godot de verdade. O Godot 4.7 recusa a malha comprimida, então o arquivo dele perde triângulos em vez de ser comprimido. | aceite: um modelo real numa página e num jogo |
| 93.28 | Sculta ao lado do Blender | 🟡 | #PR | `crates/zylos-ferramentas/src/criacao/sculta.rs`; `sculta_cria_confere_e_aponta_a_linha`, com o Sculta 0.6.0 de verdade: .stl, .3mf e .step com as medidas conferidas. Skill `skills/sculta`, com as receitas do guia oficial (MIT, no NOTICE). | aceite: instalar no PC, com o sim da pessoa, e uma peça impressa |
