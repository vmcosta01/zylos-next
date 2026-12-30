### 2026-12-30 — F95: ver e mexer no PC pelo celular (95.1 e 95.2)

| Item | Status | Evidência |
|---|---|---|
| 95.1 | 🟡 | `crates/zylos-tela` (pedaços, mensagens e ritmo, 25 testes), `apps/zylos-gateway/src/celular/tela.rs` (permissão, prazo, uma sessão por vez), `apps/zylos-celular/nucleo/src/sessao.rs` (PIN a cada abertura), `apps/zylos-desktop/src-tauri/src/aviso_celular.rs` (barra com Parar). O teste `tela_do_pc_so_com_permissao_dada_no_pc` passa pela porta real do celular. aceite: falta ver a imagem e a barra num Windows de verdade e no celular do dono |
| 95.2 | 🟡 | `apps/zylos-gateway/src/celular/maos.rs`, `apps/zylos-cockpit/src/gestos_pc.rs`, `apps/zylos-cockpit/src/components/pc_tela.rs`; o roteiro do Android simulado abre, clica, manda Esc e para pelo PC (`apps/zylos-celular/e2e/src/tela.rs`). aceite: falta mexer num Windows de verdade |
| 95.3 | ⬜ | depois da 95.4; depende da medida da 95.1 no PC |
| 95.4 | ⬜ | próximo PR |

- O injetor de mouse e teclado passa a ir compilado no gateway. A entrada remota do cockpit continua desligada pela variável de sempre.
