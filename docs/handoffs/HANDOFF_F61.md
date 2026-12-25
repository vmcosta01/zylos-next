# HANDOFF F61 — Terminar direito e lembrar melhor

> **Situação em 2026-12-25:** 16 itens no registro: 9 concluídos ✅, 7 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F61, "Terminar direito e lembrar melhor", foi aprovada pela pessoa dona do sistema em 2026-12-15, com 16 itens. O objetivo é que o bot confere o trabalho antes de dizer "pronto", a memória ganha força e histórico, o gasto se ajusta sozinho e tarefas de tela se repetem sem modelo.

As ideias foram tiradas do código de 24 repositórios (moss, zifamem, tela, genericagent, sculta, ultron, tailremote, heard, cpui, Arke, hindsight, t3code, argus, mobile-agent-testers, nedo, graphzero, grafeo, RPG-ZeroRepo, make-it-heavy, jido, Shannon, master-css, teaql-agent-kit, VoiceOS). Só ideias de repositórios AGPL/GPL (tela, tailremote, Arke, sculta) e do zifamem (sem licença): nenhum código copiado. A análise está em `docs/reverse-engineering/rodada-26-repos-2026-12-15.md`.

Conferido no master 43ea450: o zylos já tem orientação durante a execução (32.11), `resultado_desconhecido` (32.4), detecção de contradição com decaimento (`zylos-memory-system/src/contradiction.rs`), gancho `FimTurno` (37.3) e rastro virando teste (34.2); falta o que está abaixo.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 61.1 | Regra no 37.8/38.9: se o bot mexeu em arquivos, a condição de término inclui build e testes passando; zero testes rodados conta como falha. Aceite no PC em 2026-12-23: `/objetivo` exigiu os testes antes de terminar. | `zylos-ferramentas/src/programador.rs` (zero testes = falha), `pre_parada::falta_para_objetivo`; testes `zero_testes_rodados_nao_conta_como_verde`, `objetivo_pede_testes_verdes_depois_da_mudanca` |
| 61.2 | "Promete e não faz": 3 respostas seguidas dizendo "vou fazer" sem usar ferramenta disparam recuperação, refazendo a visão e mantendo as instruções. Aceite no PC em 2026-12-23: promessa vazia do modelo retirada. | `zylos-agente/src/reforcos.rs` (`Promessas::decidir`, `refazer_visao`); testes `promessa_sem_ferramenta_volta_ao_modelo`, `promessas_repetidas_refazem_a_visao_e_depois_param` |
| 61.3 | Resposta "não lida" em todos os canais: o resultado final fica marcado até a pessoa dona do sistema abrir no cockpit, celular ou Telegram, e o canal que ficou offline recebe de novo. | Em `apps/zylos-gateway/src/nao_lidas.rs`: resultado final entra como não lido e sai quando a dona abre, marca pela rota ou pelo canal; testes no gateway |
| 61.4 | Memória com força: cada lembrança ganha força que cai com o tempo e sobe quando é usada ou repetida; quase iguais se fundem; as frias são arquivadas. | `zylos-memory-system/src/forca.rs`; testes `forca_cai_pela_metade_em_30_dias_e_esfria_em_60`, `fria_fica_de_fora_ate_ser_pedida` |
| 61.5 | Memória que guarda a mudança: quando um fato novo contradiz um antigo, fica "antes X, agora Y" com quantas provas cada um tem, e o resumo é refeito ao apagar algo. | `forca::trocar`, `ContradictionDetector::detect_replaced`, `origem::marcar_desatualizado`; testes `trocar_guarda_antes_e_agora_com_as_provas`, `chave_troca_o_fato_e_guarda_o_antigo` |
| 61.6 | Perto do teto de gasto, trocar sozinho para um modelo mais barato, avisando no rastro. Aceite no PC em 2026-12-18: rodada real perto do teto (0,222 de 0,25) trocou uma vez para o econômico com aviso no rastro; terminou em 0,229, dentro do teto. | `zylos-agente/src/modelo_economico.rs`; testes `troca_so_perto_do_teto_e_uma_vez`, `perto_do_teto_troca_para_o_modelo_economico` |
| 61.7 | Ritmo por provedor: limite de pedidos e tokens por minuto declarado por provedor, com espera calculada. Aceite no PC em 2026-12-23: 5 pedidos espaçados num provedor real, nenhum recusado. | `zylos-pensar/src/ritmo.rs`, `CerebroProvedor::esperar_o_ritmo`; 4 testes em `ritmo.rs` |
| 61.8 | Avisos que não incomodam: evento simples vira aviso pronto sem modelo, só o importante passa por um modelo barato; eventos de vários bots do mesmo projeto viram um aviso só. | `zylos-empresa/src/projeto.rs` (`de_fora`, `importante`), gateway `coordenador::aviso_pelo_modelo`; teste `so_lote_importante_vai_ao_modelo` |
| 61.9 | Gravar e repetir: tarefa de celular ou navegador resolvida uma vez vira roteiro repetível sem modelo, pelo nome do elemento; se falhar, diz o motivo sem expor o conteúdo da tela. | `zylos-ferramentas/src/mobile/roteiro.rs`, `zylos_ferramentas::roteiro::das_chamadas_navegador`, `GET /api/v1/execucoes/:id/roteiro`; 5 testes + `executa_com_ferramenta_ate_o_fim` |
| 61.10 | Robô explorador sem modelo: percorre o app, evita botões perigosos (apagar, pagar, sair) e chama o modelo só onde travou. | Em `crates/zylos-ferramentas/src/mobile/explorar.rs`: `mobile.explorar` percorre o app sem o modelo (8 testes com app de mentira) |
| 61.11 | Conferir clique pela mudança na tela (captura antes e depois): sinal barato de que o clique funcionou. | `regras::mudanca_na_tela` em `computador.clicar`; testes `mudanca_na_tela_conta_os_pontos_que_mudaram`, `clique_diz_se_a_tela_mudou` |
| 61.12 | Teste de acessibilidade do cockpit: botões sem nome, alvos pequenos e simulação de daltonismo por aba; 49 de 49 abas sem erro no CI. | Em `apps/zylos-cockpit/navegador/src/`: axe com regras WCAG 2.2 AA e três simulações de daltonismo por aba |
| 61.13 | Orçamento de bytes por rota no CI: o PR que fizer o fluxo de eventos ou a API mandar bytes demais é reprovado. | teste `bytes_por_rota_dentro_do_orcamento` (`apps/zylos-gateway/tests/execucoes_api.rs`) contra `apps/zylos-gateway/tests/orcamento_bytes.toml` |
| 61.14 | Link de visitante: mostrar uma execução a alguém sem conta, só leitura, que expira e pode ser revogado. | Em `apps/zylos-gateway/src/execucoes_api.rs`: `POST /api/v1/execucoes/:id/visitante` cria link só de leitura (24 h, até 7 dias), `GET /api/v1/visitante/:token` sem login; revogável |
| 61.15 | Acordar o PC pela rede (Wake-on-LAN) pelo celular, via outro aparelho ligado na mesma casa. | Em `crates/zylos-ferramentas/src/acordar.rs`: pacote mágico, lista `ZYLOS_ACORDAR`, `/acordar` no Telegram e `GET /api/v1/acordar` |
| 61.16 | Servidor MCP que sobe mesmo sem um recurso e responde "indisponível, faça X" em vez de derrubar a conexão. | `zylos_mcp_servidor::indisponivel::Indisponivel`; testes `sem_o_motor_responde_indisponivel_e_o_que_fazer` e `sem_o_motor_o_binario_responde_o_motivo` |

## 3. Blockers Conhecidos

- 61.4 (🟡): falta prova em uso real — bot que repete e esquece fatos ao longo de dias, no PC.
- 61.5 (🟡): falta prova em uso real — bot que muda fatos ao longo de dias, no PC.
- 61.8 (🟡): falta prova em uso real — rodada com modelo real no PC.
- 61.9 (🟡): falta prova em uso real — roteiro de uma execução real no celular e no navegador.
- 61.10 (🟡): falta prova em uso real — celular de verdade e medir as chamadas poupadas.
- 61.11 (🟡): falta prova em uso real — clique que não pega no Windows, no PC.
- 61.15 (🟡): falta prova em uso real — acordar o PC de verdade pela rede.

## 4. Próximo Passo Esperado

1. Rodar o aceite de 61.4 no PC: bot que repete e esquece fatos ao longo de dias.
2. Rodar o aceite de 61.5 no PC: bot que muda fatos ao longo de dias.
3. Rodar a rodada de 61.8 com modelo real no PC.
4. Rodar o roteiro de uma execução real de 61.9 no celular e no navegador.
5. Rodar 61.10 num celular de verdade e medir as chamadas poupadas.
6. Rodar o clique de 61.11 que não pega no Windows, no PC.
7. Acordar o PC de verdade pela rede em 61.15.

## 5. Perguntas Abertas

Nenhuma no registro.
