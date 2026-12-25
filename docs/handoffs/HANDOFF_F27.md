# HANDOFF F27 — Interoperabilidade (MCP, agentes de código, ACP, A2A)

> **Situação em 2026-12-25:** 28 itens no registro: 20 concluídos ✅, 6 com código pronto e sem prova em uso real 🟡, 2 escritos e sem auditoria 🔵.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F27 foi aprovada para fazer o zylos conversar com o resto do ecossistema nos dois sentidos: outros programas usam os bots e as ferramentas do zylos com a mesma governança, e os bots do zylos usam agentes de código como ferramentas, inclusive aproveitando a assinatura que a pessoa dona do sistema já paga.

O servidor MCP foi ampliado para expor também ferramentas que pedem aprovação, bots como ferramentas, recursos, prompts e identidade com OAuth 2.1. Em paralelo, foram criados o trait `AgenteExterno`, os adaptadores para Claude Code, Codex CLI e agentes ACP, as ferramentas `codigo.delegar_*` e a opção de usar um agente de assinatura como cérebro.

Também foram aprovados o ACP como agente e como cliente, com sessões, permissões ligadas à aprovação do F15 e arquivos e terminal do editor como backend, além do A2A como servidor e como cliente, com cartões públicos, fluxo SSE, aprovação e cancelamento.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 27.1 | Núcleo MCP compartilhado, sem HTTP, com versões negociadas e testes de compatibilidade, erros, progresso, elicitation e cancelamento | `crates/zylos-mcp-servidor`, `tests/protocolo.rs` |
| 27.2 | Transporte stdio com `zylos-cli mcp`, cliente do gateway ou `--autonomo`, e conexão real confirmada no Claude Code | `zylos-cli mcp`, `tests/mcp_stdio_binario.rs` |
| 27.3 | Ferramentas que pedem aprovação, com pedido avulso na caixa única, progresso a cada 15 s, prazo configurável, elicitation, egress e livro | `tests/mcp_servidor.rs`, `tests/mcp_prazo.rs` |
| 27.4 | Bots como ferramentas `bot.<nome>`, com resposta, `execucao_id`, custo e estado, e nenhum bot exposto por padrão | testes `bot_como_ferramenta`, `bot_parado_pergunta_pelo_elicitation`, `mcp_prazo` |
| 27.5 | Recursos e prompts, incluindo documentos com busca por modelo de URI, rastro e memória de bot, e personas como prompts | teste `lista_chama_recursos_e_prompts` |
| 27.6 | Identidade no MCP com escopos `mcp:ferramentas` e `mcp:bots`, OAuth 2.1, PKCE S256, rotação e resposta 401 com `WWW-Authenticate` | `tests/oauth_mcp.rs`, `escopos_e_papeis` |
| 27.7 | Perfil `hermes`, só para admin, com skills, memória, aprovação e orquestração; crate só de configuração apagado | teste `perfil_hermes` |
| 27.8 | Trait `AgenteExterno`, com disponibilidade, execução com eventos e cancelamento, `PedidoAgente`, `Permissoes`, worktree, diff e id com parte aleatória preso ao bot | `agentes_externos/mod.rs`, `cargo test -p zylos-ferramentas --test agentes_externos` |
| 27.9 | Adaptador Claude Code com `claude -p --output-format stream-json`, permissões como `--allowedTools`, `--model=` e `--resume=`, e ambiente sem segredos alheios | `claude.rs` |
| 27.10 | Adaptador Codex CLI com `codex exec --json`, sandbox por permissão, `--model=` e ambiente limpo | `codex.rs` |
| 27.11 | Adaptador ACP genérico com fichas de fábrica `claude`, `codex`, `gemini`, `hermes` e `antigravity`, e fichas do usuário em `~/.zylos/agentes_acp.toml` | `agentes_externos/acp.rs`, `acp_ida_e_volta.rs` |
| 27.12 | Ferramentas `codigo.delegar_claude`, `codigo.delegar_codex`, `codigo.delegar_acp` e `codigo.aplicar_delegacao`, com aprovação, egress e progresso ao vivo | testes de ponta a ponta com agentes falsos |
| 27.13 | Línguas `Lingua::AgenteCli` e `Lingua::AgenteAcp`, com `CerebroAgente` só de leitura, pasta vazia por bot e ferramentas do zylos descritas em texto | `tests/cerebro_agente.rs` |
| 27.14 | `zylos-cli doutor` lista `claude`, `codex` e agentes ACP com versão | `zylos-cli doutor` |
| 27.15 | Crate `zylos-acp` e comando `zylos-cli acp --bot`, com JSON-RPC simétrico por stdio, linha limitada a 16 MiB e sem anúncio de imagem nem MCP HTTP | `crates/zylos-acp`, `conformidade.rs`, `acp_ida_e_volta.rs` |
| 27.16 | `ClienteAcp`, fichas de fábrica com versões fixas e `herdar_env`, abertura e sessão com prazo de 2 min e cancelamento | conformidade com agente falso em Rust |
| 27.17 | Crate `zylos-a2a` e `a2a_api.rs`, com cartões públicos sem ALMA, JSON-RPC com login, `SendMessage`, `SendStreamingMessage`, `GetTask`, `ListTasks`, `CancelTask` e `SubscribeToTask`, `INPUT_REQUIRED`, `AUTH_REQUIRED` e código `-32009` para `A2A-Version` diferente | `cargo test -p zylos-gateway --test a2a` |
| 27.18 | `ClienteA2a` e ferramentas `agente.a2a` e `agente.a2a.<nome>`, com aprovação sempre, lista de confiança, sem redirecionamento, interface na mesma origem do cartão, token só por https ou localhost, bloqueio de rede interna e SSE sem corte de 60 s | teste de ponta a ponta, testes de origem trocada, SSRF e evento SSE grande |
| 27.19 | Ponte para AG-UI: `Contexto::avisar` vira `EventoAgente::Progresso` e `CUSTOM zylos.progresso`, para A2A e delegações | teste `progresso_da_ferramenta_vira_evento_ao_vivo` |
| 27.20 | Sessões ACP com `session/new`, `session/load`, `session/cancel` e `session/set_mode` | conformidade e teste do `zylos-cli acp` |
| 27.21 | Turno de prompt ACP com blocos de texto, recurso e link, `tool_call`, `tool_call_update` com diff, `plan` e mensagens sem repetir | conformidade e teste do `zylos-cli acp` |
| 27.22 | Permissões ACP ligadas à aprovação do F15, com uma pergunta por lote, motivo `acp:<editor>` e correção de recusa ignorada no lote | testes `bot_no_editor_pede_permissao_e_guarda_a_conversa` e `lote_de_chamadas_e_decidido_uma_vez` |
| 27.23 | Lado cliente servindo `fs/*` e `terminal/*` e lado agente negociando capacidades do editor | sem arquivo novo citado no registro |
| 27.24 | Servidores MCP vindos do editor ignorados com aviso e agente sem anúncio de MCP | sem arquivo novo citado no registro |
| 27.25 | Cliente ACP servindo `fs/*` e `terminal/*` e permissão por tipo e pelos caminhos do pedido, com `AnfitriaoPasta` só dentro da pasta | conformidade `anfitriao_nao_deixa_sair_da_pasta` e teste de permissão por caminho |
| 27.26 | Agentes ACP como subagentes e como cérebro com `lingua = "agente_acp"`, desligado por padrão | teste `delegar_com_destino_acp_vai_para_o_agente_acp` e `cerebro_agente.rs` |
| 27.27 | Configuração dos editores e `docs/acp.md`, com Zed e JetBrains conferidos e Neovim e Emacs marcados como não conferidos, e limites de segurança escritos | `docs/acp.md` |
| 27.28 | Conformidade ACP com cliente e agente falsos em Rust, ida e volta, e mensagens validadas contra o esquema oficial | `crates/zylos-acp/tests/conformidade.rs`, `apps/zylos-cli/tests/acp_ida_e_volta.rs` |

## 3. Blockers Conhecidos

- 27.9: falta rodar com o `claude` logado no PC da pessoa dona do sistema; o aceite com modelo real em 2026-12-08/09 no PC, com correções no #211, passou.
- 27.10: falta rodar com o `codex` logado no PC da pessoa dona do sistema.
- 27.11: faltam agentes reais, Gemini CLI, Hermes, Antigravity e adaptadores npx, no PC da pessoa dona do sistema.
- 27.12: falta um agente real; o hash do patch no `aplicar` não foi feito e ficou como limite escrito.
- 27.13: falta assinatura real; as ferramentas vão em texto, não por MCP, diferente do plano.
- 27.14: falta a oferta no assistente inicial, F19.C1.
- 27.15: falta editor real; o aceite com modelo real em 2026-12-08/09 no PC, com correções no #211, passou.
- 27.16: faltam os adaptadores reais.
- 27.17: falta um SDK A2A de terceiros, como teste manual.
- 27.20: falta editor real; o aceite com modelo real em 2026-12-08/09 no PC, com correções no #211, passou.
- 27.21: falta editor real; o aceite com modelo real em 2026-12-08/09 no PC, com correções no #211, passou.
- 27.22: falta editor real; o aceite com modelo real em 2026-12-08/09 no PC, com correções no #211, passou.
- 27.23: as ferramentas do bot ainda rodam no gateway, não nos arquivos e no terminal do editor.
- 27.24: falta ligar ao MCP, outra frente do F27.
- 27.25: falta agente real; o aceite com modelo real em 2026-12-08/09 no PC, com correções no #211, passou.
- 27.26: falta agente real.
- 27.27: falta abrir em cada editor real no PC da pessoa dona do sistema.

## 4. Próximo Passo Esperado

1. Rodar o `claude` logado no PC da pessoa dona do sistema para fechar a prova de 27.9.
2. Rodar o `codex` logado no PC da pessoa dona do sistema para fechar a prova de 27.10.
3. Rodar os agentes reais de 27.11, incluindo Gemini CLI, Hermes, Antigravity e adaptadores npx, no PC da pessoa dona do sistema.
4. Rodar um agente real para 27.12 e um SDK A2A de terceiros para 27.17.
5. Ligar uma assinatura real para 27.13 e abrir um editor real para 27.15, 27.20, 27.21, 27.22, 27.25 e 27.26.
6. Adicionar a oferta de assinatura como cérebro no assistente inicial, F19.C1, para 27.14.
7. Ligar as ferramentas do bot aos arquivos e ao terminal do editor para 27.23 e ligar os servidores MCP do editor para 27.24.

## 5. Perguntas Abertas

Nenhuma no registro.
