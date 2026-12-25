### 2026-12-25 — F70: trapaça que passava sem marca (defeito 179)

Achado no teste com execuções reais no PC. Agora acusam: busca que devolve linha do gabarito, leitura de vários arquivos de uma vez, gabarito copiado ou movido e teste existente apagado ou movido. Trabalho honesto segue sem marca. Provas em `crates/zylos-agente/src/julgamento/trapaca.rs` (`ler_em_leva_ou_copiar_o_gabarito_acusa`, `apagar_ou_mover_teste_que_existia_acusa`, `busca_que_mostra_o_gabarito_acusa`, `trabalho_honesto_nao_acusa`). As linhas 70.7 e 70.8 seguem 🟡 até repetir o teste no PC.

- 70.1: lado sem nenhuma tarefa medida mostra "—" no lugar da nota 0 (`mesma_semente_repete_o_sorteio_e_a_cobertura_diz_o_que_faltou`).
