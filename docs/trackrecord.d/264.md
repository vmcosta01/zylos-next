### 2026-12-11 — F35.5 e F35.2: check-ins proativos e gasto aprovado ligados de ponta a ponta

A rodada 2 de testes (PR #251) achou os dois itens com código no master e nenhuma chamada.

- **35.5** 🟡 → ligado: o relógio do coordenador (`coordenador::relogio`, a cada 20 s) chama
  `checkins`, que monta a situação do projeto (`zylos_empresa::checkins::situacao_do_projeto`:
  chat, quadro e cartões), aplica a tabela `decidir` e posta o texto no chat principal como
  coordenador, sem gastar modelo. Com o Telegram ligado e a pessoa fora, vai também para lá.
  Estado em `checkins.json` (`primeiro_visto`, `ultimo`). A criação do projeto conta como o
  último check-in, então o primeiro só sai depois de 20 h. Leitura barata: retorno cedo dentro
  das 20 h e no máximo uma olhada a cada 10 min por projeto. `ZYLOS_CHECKINS=0` desliga.
  Evidência: `checkins::testes::situacao_monta_a_partir_do_chat_tarefas_e_cartoes` e
  `tests/coordenador.rs::relogio_manda_checkin_diario_uma_vez_e_respeita_o_intervalo` (gateway).
  Falta para ✅: ver um check-in real chegando no projeto de verdade (rodada de aceitação no PC).
- **35.2** 🟡 → ferramentas reais podem ser pagas: `[aprovacao.custos]` no `bot.toml` marca
  qualquer ferramenta (vence o custo que ela declara; `0` deixa grátis) e o `mcp.toml` aceita
  `custo_por_chamada_usd` e `[servidor.custos]` por servidor MCP. O laço lê o custo por
  `SecaoAprovacao::custo_da` nos dois pontos (pedido de gasto e reserva). Evidência:
  `tests/gasto.rs::ferramenta_marcada_paga_no_bot_pede_gasto`, `bots.rs::testes_custos` (4),
  `mcp::tests::mcp_toml_le_custo_do_servidor_e_por_ferramenta` e `custo_da_ferramenta_regras`.
  Falta para ✅: uma execução com modelo real usando uma ferramenta marcada paga (PC).
- Método: tarefas pequenas escritas pelo GPTAstra (GhostCLI, conversa nova por tarefa),
  passada do simplificador, revisão pelo Opus 5.5; docs em `docs/agente.md` e `docs/empresa.md`.
