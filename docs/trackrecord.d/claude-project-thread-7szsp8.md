### 2026-12-30 — F95: arquivos e texto do PC no celular (95.4)

| Item | Status | Evidência |
|---|---|---|
| 95.4 | 🟡 | `apps/zylos-gateway/src/celular/arquivos.rs` e `pasta.rs` (pasta escolhida pelo dono, só leitura, continua do meio), `apps/zylos-celular/nucleo/src/arquivos.rs` (PIN por arquivo, continua se a rede cair), `apps/zylos-cockpit/src/components/pc_arquivos.rs`; testes `arquivos_e_texto_do_pc_so_com_o_que_o_dono_liberou` e `arquivo_continua_de_onde_a_rede_caiu`, e o passo "baixar um arquivo do PC" no Android simulado. aceite: falta o texto copiado num Windows de verdade |
