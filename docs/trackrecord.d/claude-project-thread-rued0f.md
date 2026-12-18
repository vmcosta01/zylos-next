### 2026-12-18 — Itens do CÓRTEX: C22, C9, C6, C4, C5, C1 e C2

Rascunhos de código pelo GPTAstra (GhostCLI), ligação e testes na nuvem.

| # | Status | Evidência |
|---|---|---|
| C22 | 🟡 | `zylos_ferramentas::trailer::com_trailer_execucao`: `git.commit` do agente (`programador.rs`) e o commit da sessão longa (`sessao_longa.rs`) levam `Execucao: <id>` (sem repetir se já houver). 5 testes + teste do commit real (`git log -1` mostra o id). Revisado pelo Opus 5.5 (4 de 5 pontos corrigidos). Falta: execução real no PC. |
| C9 | 🟡 | `cargo xtask simulados`: todo `// SIMULADO:` em `apps/*/src` e `crates/*/src` cita `#N`; no noturno, `--abertas` com a lista de issues abertas (`gh api`) reprova issue fechada. Passo novo no `ci.yml` e no `noturno.yml` (manifesto regravado). Simulações só de teste viram `SIMULADO(teste):`. 6 testes. Revisado pelo Opus 5.5. Falta: primeira rodada do noturno. |
| C6 | 🟡 | `zylos_agente::esbocos`: `todo!()`, `unimplemented!()`, `raise NotImplementedError`, `throw new Error("not implemented")` e `TODO: implementar` nos arquivos editados na execução barram o "terminei" com arquivo e linha; na 4ª insistência libera com aviso no rastro e na resposta. 10 testes + teste do laço `esboco_no_arquivo_editado_barra_ate_a_quarta_insistencia`. |
| C4 | 🟡 | Releitura igual (mesmo caminho e faixa, conteúdo igual e ainda no histórico) devolve "já lido" (`zylos_agente::leituras`); `arquivos.ler` sem faixa acima de 20 KB é recortado (`zylos_ferramentas::recorte_leitura`). Testes: 4 + 4 + laço `releitura_sem_mudanca_devolve_ja_lido`. |
| C5 | 🟡 | `zylos_agente::imagens_pedido`: só as últimas 3 imagens do histórico vão como imagem ao modelo; as antigas viram nota de texto. Testes de unidade. Falta: medir tokens com 20 capturas no PC. |
| C1 | 🟡 | `zylos_agente::catraca`: antes de encerrar, cada arquivo de código/teste editado é comparado com `HEAD`; menos testes, menos asserções ou mais `assert!(true)` barra; depois de 3 avisos a execução falha. 5 testes + laço `catraca_de_assercoes_impede_concluir_com_teste_enfraquecido`. |
| C2 | 🟡 | `zylos_agente::alvo_aprovado`: no pedido de aprovação guarda o SHA-256 do conteúdo dos arquivos-alvo; ao aprovar, se um byte mudou, a aprovação vira recusa com o motivo. 4 testes + laço `alvo_que_mudou_depois_do_pedido_derruba_a_aprovacao`. |

Pendente: revisão por outro modelo de C6, C4, C5, C1 e C2 (a GhostCLI ficou instável em 2026-12-18: Opus, Sonnet, GPTAstra, GLM e MiMo falharam). C3, C15, C16, C12, C8 e C20 têm os pedidos prontos e entram quando a GhostCLI voltar. C7, C11, C14, C18 já cobertos (F63 e master); C10 coberto em parte pelo F44.5; C13 depende do roteador por classificador (32.16), que ainda não existe; C17 coberto em parte pelo vigia 63.15 (PR #402).
