# HANDOFF F43 — Pedidos vindos do GitHub e laço noturno de experimentos

> **Situação em 2026-12-25:** 17 itens no registro: 8 concluídos ✅, 9 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F43 foi aprovada em 2026-12-09, com 17 itens, para mudar o zylos de um trabalho "de dentro para fora" para um trabalho "de fora para dentro": um pedido numa issue ou comentário do GitHub vira tarefa, só de quem está autorizado, e a resposta sai na mesma conversa.
O laço noturno de experimentos generaliza o laço da 34.18 para código com nota medida: ramo próprio, um commit por tentativa, comando com tempo fixo, mantém ou desfaz conforme o número, e abre PR pelo `zylos-prs`.
A fase também cobre a porta do GitHub segura, a retomada de execução caída, a triagem com prazo, o motivo da parada por tarefa, a tela "o que precisa de você", os avisos agrupados e o detector de "sem saldo no modelo".

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 43.1 | Pedidos vindos do GitHub: o gateway consulta issues e comentários do repositório, cada evento com id fixo (nunca responde duas vezes), cria tarefa no coordenador e responde na mesma conversa pelo `zylos-prs`. | ver log 2026-12-12 (PR #280), 2026-12-13 (PR #291) e 2026-12-14 (issue #296) |
| 43.2 | Lista de quem pode pedir, por lugar (repositório, chat do Telegram, mensagem direta), com 3 níveis: explícito, inferido, ignorar; robôs e CI nunca autorizam; a decisão fica registrada com o motivo. | ver log 2026-12-12 (PR #280) |
| 43.3 | Texto citado ou encaminhado não vale como pedido; imagem só se veio na própria mensagem; o texto citado entra só como contexto. | ver log 2026-12-12 (PR #280) |
| 43.4 | Credenciais isoladas para o agente: invólucro de `gh`/`git` preso ao repositório da tarefa, sem `GH_TOKEN` nem identidade do Victor, recusa repositório com credencial em `.git/config` antes de rodar. | ver log 2026-12-12 (PR #280) |
| 43.5 | Modo desligado / observar / automático para trabalho inferido (proativo), começando em observar; em observar, o pedido inferido gera só o registro "aceitaria" e nenhuma ação. | `crates/zylos-prs/src/quem_pode.rs` (`ModoProativo`) e `apps/zylos-gateway/src/porta_github.rs`; testes `modo_proativo_*` e `inferido_em_observar_so_registra_e_em_automatico_gera` (PR #340) |
| 43.6 | Cada tarefa guarda a regra que a autorizou; quando a regra muda, a permissão é conferida de novo antes de retomar. | `apps/zylos-gateway/src/porta_github.rs` (`reconferir`) e `apps/zylos-gateway/src/coordenador.rs` (`quem_pediu_ainda_pode`); teste `retomar_reconfere_quem_pediu` (PR #344) |
| 43.7 | Uma vaga de agente sempre livre para mensagem de pessoa (limite de paralelos + 1); com todas as vagas ocupadas por trabalho automático, mensagem do Victor começa sem esperar. | ver log 2026-12-12 (PR #280) |
| 43.8 | Nota "confira o que já foi feito (git, PR) antes de repetir" injetada na retomada de execução caída. | `crates/zylos-agente/src/duravel.rs` (`anotar_retomada`) em `Agente::recuperar`; teste `recuperar_poe_a_nota_de_retomada_depois_dos_resultados` (PR #340) |
| 43.9 | Prazo na triagem de pedidos: travou, volta para a fila até 2 vezes, depois aparece como "não atendido". | `apps/zylos-gateway/src/coordenador.rs` (`Fila::depois_da_volta`); teste `triagem_que_falha_volta_duas_vezes_e_depois_nao_atendido` (PRs #341 e #508; aceite no PC 2026-12-23: pedido travado voltou 2 vezes e virou "não atendido") |
| 43.10 | Motivo da parada por tarefa: espera resposta, espera revisão, bloqueada, falhou, trabalhando, ociosa. | `crates/zylos-empresa/src/projeto.rs` (`estagio`), `apps/zylos-gateway/src/projetos_api.rs`; testes `estagio_pela_primeira_regra` e `projeto_mostra_conversas_com_estado_e_cartoes` (PR #341) |
| 43.11 | Tela única "o que precisa de você": respostas pendentes, PRs para revisar, falhas, pedidos não atendidos, caixa de aprovações. | `apps/zylos-cockpit/src/components/projetos_panel.rs` (`listas_do_precisa`) sobre `GET /projetos/:nome/precisa-de-mim`; teste `precisa_de_voce_em_tres_listas_com_a_conversa_da_fonte` (PR #344) |
| 43.12 | Avisos agrupados por assunto (o novo substitui o anterior não lido) e "PR aberto" deixa de ser motivo de aviso. | `crates/zylos-empresa/src/projeto.rs` (`FilaAvisos::chegou`); teste `cinco_avisos_da_mesma_conversa_viram_um` (PR #341) |
| 43.13 | Detector de "sem saldo no modelo": o cartão mostra "esperando saldo desde HH:MM" sem confundir com 401/429. | `crates/zylos-pensar/src/espera.rs` (`sem_saldo`), `crates/zylos-agente/src/cerebro.rs`; teste `sem_saldo_vira_cartao_e_429_nao` e cockpit `cartao_de_sem_saldo_mostra_desde_quando` (PR #340) |
| 43.14 | Laço noturno de experimentos sobre código com nota medida: ramo próprio, um commit por tentativa, comando com tempo fixo, mantém ou desfaz conforme o número, tabela de resultados e PR pelo `zylos-prs`. | `zylos-cli evolucao experimento` (`zylos-evolucao`, `tests/experimento.rs`); ver log 2026-12-15 (PR #302) |
| 43.15 | Arquivos que o laço pode mexer declarados (reaproveita 36.7) e comando de medição selado (reaproveita o selo O6). | medição selada em `zylos-evolucao` (`tests/experimento.rs`: recusa selado e fora da lista); ver log 2026-12-15 (PR #302) |
| 43.16 | Regra de simplicidade no portão: ganho pesado contra linhas adicionadas; mesma nota com menos código conta como vitória. | `crates/zylos-evolucao/src/experimento/laco.rs` (`decidir`, `custo_por_linha_pct`); testes `decidir_pesa_linhas` e `linhas_a_mais_conta_por_bloco` (PR #416) |
| 43.17 | Laço de fora que percebe quando o de dentro empacou (ideias repetidas, rodadas sem ganho) e pede direções novas. | `crates/zylos-evolucao/src/experimento/laco.rs` (`empacou`, `Estrategista`, `max_trocas`, `paciencia`); teste `ideia_repetida_troca_estrategia_antes_da_paciencia` (PR #416) |

## 3. Blockers Conhecidos

- 43.1: 🟡 código pronto, falta prova em uso real; o registro não traz aceite específico além dos logs de 2026-12-12, 2026-12-13 e 2026-12-14.
- 43.4: 🟡 código pronto, falta prova em uso real; o registro não traz aceite específico além do log de 2026-12-12.
- 43.6: 🟡 código pronto, falta prova em uso real; aceite: no PC, tirar a permissão de quem pediu e ver a tarefa parar ao retomar.
- 43.8: 🟡 código pronto, falta prova em uso real; aceite: execução real que cai e retoma no PC com modelo real não repete o push.
- 43.12: 🟡 código pronto, falta prova em uso real; aceite: 5 eventos do mesmo PR no gerenciador de PRs (Telegram) geram 1 aviso.
- 43.14: 🟡 código pronto, falta prova em uso real; aceite: alvo real do zylos com ganho medido e `--pr` contra o GitHub.
- 43.15: 🟡 código pronto, falta prova em uso real; aceite: alvo real do zylos com a medição selada.
- 43.16: 🟡 código pronto, falta prova em uso real; aceite: rodada real no PC com o alvo do 22.9.
- 43.17: 🟡 código pronto, falta prova em uso real; aceite: rodada real no PC com o alvo do 22.9.

## 4. Próximo Passo Esperado

1. Provar 43.6 no PC: tirar a permissão de quem pediu e ver a tarefa parar ao retomar.
2. Provar 43.8 com execução real que cai e retoma no PC com modelo real, sem repetir o push.
3. Provar 43.12 com 5 eventos do mesmo PR no gerenciador de PRs (Telegram) gerando 1 aviso.
4. Provar 43.14 com alvo real do zylos, ganho medido e `--pr` contra o GitHub.
5. Provar 43.15 com alvo real do zylos e a medição selada.
6. Provar 43.16 e 43.17 com rodada real no PC usando o alvo do 22.9.
7. Provar 43.1 e 43.4 em uso real, conforme os logs de 2026-12-12, 2026-12-13 e 2026-12-14.

## 5. Perguntas Abertas

Nenhuma no registro.
