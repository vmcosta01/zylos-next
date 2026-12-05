### 2026-12-05 — F38 celular (38.2, 38.3) e correções da auditoria da F38

Em cima do PR #165 (F29). Escrito com o método de subagentes (lista de tarefas pequenas, uma conversa nova por tarefa, revisão por outro modelo); onde a GhostCLI estava fora do ar (502 em todos os modelos), o código foi escrito na thread e a revisão Opus 5.5 fica para quando ela voltar.

| # | Tarefa | Status | Evidência |
|---|---|---|---|
| 38.2a | Teto de aparelhos por tenant; código vencido não conta como erro | 🟡 | `MAX_APARELHOS = 5` (`ZYLOS_CELULAR_MAX_APARELHOS`, 1..=50), 409 com mensagem clara, o código não é gasto quando o teto recusa; código vencido não soma no limite de 10 erros (achado da revisão Opus do #165). Testes: `teto_de_aparelhos_recusa_e_nao_gasta_o_codigo`, `outro_tenant_nao_conta_para_o_teto`, `codigo_vencido_nao_conta_como_erro` |
| 38.2b | Conexão aberta do celular cai em até 10 s ao revogar | 🟡 | `so_celular` reconfere o token a cada 5 s em respostas `text/event-stream` e encerra o stream se o aparelho não está mais ativo (auditoria registra). Testes com relógio parado: `stream_cai_em_ate_10s_depois_de_revogar`, `stream_segue_sem_revogar` |
| 38.3 | Celular só lê por padrão: papel por aparelho, padrão leitor | 🟡 | Migração `003_papel.sql` (aparelhos antigos também viram leitor); papel efetivo nunca passa de quem gerou o código; `POST /hermes/desktop/relay/devices/:id/papel` (admin, só leitor/aprovador/operador); a porta do celular barra mutações que o papel não permite (403 `papel`); `/celular/eu` mostra `papel` e `pode`. Testes: `papel_leitor_so_le_e_aprovador_so_decide` (9 mutações, 0 passam como leitor), `papel_do_aparelho_nunca_passa_de_quem_gerou_o_codigo`, `definir_papel_recusa_admin_e_outro_tenant`, e o ponta a ponta `aprovar_pelo_celular_grava_dono_e_aparelho` (leitor 403, dono sobe para aprovador, a lista anunciada muda, aprovação passa) |
| 38.4 | Visão remota com lista fechada de campos | ⬜ | Pedido pronto para a GhostCLI; precisa incluir todo campo que o cockpit lê, para o app do celular não quebrar |
| Auditoria F38 | Achados reais da auditoria Fable 5.2 do que já está no master | ✅ | 43 achados triados, 2 reais: função aninhada em Python virava método (`python_funcao_aninhada_nao_e_metodo`) e comentário/mensagens do teste do resolvedor |

`cargo test -p zylos-gateway --lib` 356 ok; `--test celular` 9 ok; clippy limpo; `cargo xtask deriva` sem deriva nova.
