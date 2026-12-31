# HANDOFF F37 — Paridade com o Claude Code e o zylos cuidando dos próprios PRs

> **Situação em 2026-12-25:** 29 itens no registro: 24 concluídos ✅, 5 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase foi aprovada pela pessoa dona do sistema em 2026-12-03: os 22 itens iniciais e, no mesmo dia, os itens 37.23 a 37.27. A origem e os detalhes estão em `docs/reverse-engineering/claude-code-paridade-2026-12-03.md`, levantamento de 66 páginas da documentação oficial do Claude Code cruzadas com o `master`, o plano e os PRs abertos.
O objetivo é a paridade com o Claude Code, com cerca de 90 a 108 dias de trabalho em blocos independentes. A ordem prevista é: 37.1 primeiro; 37.2, 37.3 e 37.4 em paralelo; 37.18 logo depois; o resto junto das fases ligadas (37.5 e 37.14 com 32.10, 37.7 com F25, 37.9 com 34.22, 37.12 e 37.16 depois de 34.21); P2 por último.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 37.1 | Crate `zylos-prs` com fila em lotes, divisão ao meio, conflito de lista resolvido sozinho, vigia de CI com 1 rerun, merge só com o sim preso ao commit ou por regra, só PRs do zylos/pessoa dona do sistema e nunca fork, reversão quando o master fica vermelho; comando `zylos-cli prs` (preparar, rodar, sim, nao, estado); lote 2 com rodada automática no gateway, pedido de sim no Telegram com botões "Pode entrar"/"Agora não" e rotas `/prs/estado`, `/prs/rodar`, `/prs/:n/nao` | `cargo test -p zylos-prs` (40+ testes + `tests/prova_pronto.rs`); `docs/fila-de-prs.md` |
| 37.2 | Instruções de projeto em arquivo (`ZYLOS.md`, lê `AGENTS.md`/`CLAUDE.md`), hierarquia por pasta, `@import`, regras por caminho e comando de criação | `crates/zylos-agente/src/instrucoes.rs` (13 testes), `crates/zylos-agente/tests/instrucoes.rs` (3 testes com o laço do agente), `zylos-cli instrucoes ver\|iniciar`, `docs/agente.md` |
| 37.3 | Ganchos do laço do agente (antes/depois de ferramenta, aprovação, fim de turno, compactação, sessão, arquivo mudou, subagente) que bloqueiam, reescrevem ou acrescentam contexto | `cargo test -p zylos-ganchos` (17) e `-p zylos-agente --test ganchos` (12); `zylos-cli ganchos` testada à mão |
| 37.3 (tela) | Tela de ganchos no cockpit: fontes, regras, conteúdo pendente com hash, aprovar e remover com confirmação; rotas `/ganchos` só para o administrador | `cargo test -p zylos-gateway --lib ganchos_api`, `-p zylos-agente --lib ganchos` (rotas com percent-encoding) |
| 37.4 | Modos de permissão nomeados (manual, aceitar edições, plano, automático, sem perguntar) e regras com curinga por ferramenta e argumento | `crates/zylos-agente/tests/modos.rs` (12), unitários em `zylos-pensar::permissoes` e `zylos-agente::modos`, gateway `trocar_modo_de_execucao_parada`, `modo_sem_perguntar_nao_para_esperando_aprovacao` e `so_papel_amplo_afrouxa_o_modo`; docs em `docs/agente.md` |
| 37.4 (seletor) | Seletor de modo no chat do cockpit, `/modo`, troca de modo de uma execução parada | `cargo test -p zylos-cockpit --lib seletor_modo` |
| 37.5 | Checkpoints dos arquivos mudados pelas ferramentas do zylos, `GET /pontos`, `POST /voltar` (código, conversa ou os dois), `/desfazer` no chat | `cargo test -p zylos-ferramentas --lib pontos`, `-p zylos-gateway --test execucoes_api voltar`, `-p zylos-cockpit --lib comandos_contexto` |
| 37.6 | `/contexto` (relatório por parte, limite, maior resultado) e `/compactar [foco]` no chat e pela API; compactação ociosa (cache expirado, acima de 50%) | `cargo test -p zylos-agente --lib contexto`, `--test laco compact`, `-p zylos-gateway --test execucoes_api contexto_e_compactar` |
| 37.7 | Cache de prompt: `cache_control` Anthropic (máx. 4, pula raciocínio, beta no TTL 1h), `prompt_cache_key` OpenAI, `ZYLOS_CACHE`/`ZYLOS_CACHE_TTL`, `gasto.taxa_cache` | `cargo test -p zylos-pensar --lib cache` |
| 37.8 | `/objetivo` com condição de término e avaliador (`cumprida`/`falta`/`impossivel`, 12 voltas) | `cargo test -p zylos-agente --test laco objetivo`, `--lib condicao` |
| 37.9 | Conselheiro: `[modelos] conselheiro`, `conselheiro.perguntar`, consulta automática após 2 falhas, limite por execução | `cargo test -p zylos-agente --lib conselheiro`, `--test laco conselheiro` |
| 37.10 | Formato garantido: `formato` (JSON Schema), 2 novas tentativas, `resposta_estruturada` | `cargo test -p zylos-agente --test laco formato`, `--lib formato` |
| 37.11 | Comandos com barra do usuário (`<casa>/comandos`, `bots/<bot>/comandos`, `$ARGUMENTS`, `$1`..`$9`) e `/ajuda` | `cargo test -p zylos-gateway --lib comandos_api`, `-p zylos-cockpit --lib comandos_contexto` |
| 37.12 | Skills: índice (só nome e descrição) na mensagem de sistema, cabeçalho com `allowed-tools`, `model`, `effort`, `context: fork`; skill isolada via `agente.delegar` com `skill` | `cargo test -p zylos-ferramentas --lib skills`, `-p zylos-gateway --lib agentes_arquivo` |
| 37.13 | Subagentes declarados em `bots/<bot>/agentes/*.md` e `<casa>/agentes/`: instruções, ferramentas (o resto negado e escondido), modelo, esforço | `cargo test -p zylos-gateway --test execucoes_api delega_para_um_agente_declarado_em_arquivo` |
| 37.14 | Processos em segundo plano: `testes.rodar` vai para o fundo sozinho depois de `esperar_s`, linhas novas e fim chegam ao modelo a cada volta (Monitor), `processo.ler/parar/listar`, parados no fim da execução; API `/api/v1/fundo` e cartões no chat | `cargo test -p zylos-ferramentas fundo` e `cargo test -p zylos-agente --test laco processo_em_segundo_plano` |
| 37.15 | Fluxos em leque que se repetem: `zylos.agente.delegar` de dentro de `programa.executar` (até 4 ao mesmo tempo, 50 por programa, orçamento do pai repartido, custo de cada filha no pai; salvo com `programa.salvar` para repetir) e `agente.delegar {isolar: true}` com `git worktree` própria por subagente (branch `zylos/<nome>`, commit no fim, apagada se nada mudou) | `cargo test -p zylos-agente --test programa --test worktree_subagente`, `-p zylos-agente --lib worktree` |
| 37.16 | Cliente MCP: responde a pedidos do servidor (ping, roots, elicitation recusada), tarefas longas com progresso (até 30 min), aviso de lista mudada, `mcp.chamar` (inclusive ferramentas novas sem reconectar), `mcp.recursos` e `mcp.prompts`; parte 2: pedidos do servidor também no HTTP (SSE lido evento a evento) e prompts como comandos com barra (`/mcp__servidor__prompt`, `GET /api/v1/mcp/prompts`); parte 3: login OAuth (`zylos-cli mcp login`), elicitation perguntando à pessoa, servidores MCP do repositório com aprovação por repositório | `cargo test -p zylos-ferramentas mcp`, `-p zylos-gateway --lib mcp_prompts`, `-p zylos-cockpit --lib comandos_contexto` |
| 37.17 | `/revisao` com quatro níveis (revisores por lente, verificação independente de cada achado de `alto` para cima), `corrigir` e `comentar`; papéis embutidos `revisor-codigo` e `verificador-achado`; nova ferramenta `github.comentar_pr` | `cargo test -p zylos-gateway --test execucoes_api revisao_vira_o_roteiro_com_verificacao` |
| 37.18 | Inteligência de código (LSP): erros de tipo logo depois de cada edição, "ir para a definição" e "quem usa isto" | `crates/zylos-ferramentas/src/lsp/` (19 unitários), `crates/zylos-ferramentas/tests/lsp_real.rs` com rust-analyzer de verdade (pulado se ele não estiver instalado); docs em `docs/agente.md` e `docs/ferramentas.md` |
| 37.19 | Eventos de fora na execução: `/orientar` pelo chat, link assinado `POST /api/v1/eventos/:token` para CI/webhook/monitor (cercado como externo, 16 KiB, 200 por execução, 5 min a 24 h, chave própria), `POST /execucoes/:id/eventos/link` e ferramenta `eventos.link`; aprovação pelo chat já existia | `cargo test -p zylos-gateway --lib -- eventos_api api_auth canais` |
| 37.20 | Modo sem tela `zylos -p` (saída texto/json/fluxo, esquema, tetos de dólar/passos/tempo, modo, modelo, objetivo, códigos de saída fixos 0-5) e guia de uso do `zylos-agente` como biblioteca (`docs/sem-tela-e-biblioteca.md`) | `cargo test -p zylos-cli sem_tela` |
| 37.21 | Sessões portáteis: exportar (`GET /threads/:id/exportar`, segredos mascarados) e importar (`POST /threads/importar`, sessão nova no topo, histórico avisado como vindo de fora), `zylos-cli sessao listar/renomear/exportar/importar/link`, link `zylos://sessao/<id>` no app | `cargo test -p zylos-gateway --lib threads_api`, `-p zylos-cli sessao`, desktop `deep_link` |
| 37.22 | Barra de status no chat (modelo, raciocínio, rápido, interruptores, estilo, contexto, cache, custo da conversa), `/estilo conciso\|explicativo` (e `estilo` na API), pergunta lateral `/lado` ou `/btw`; parte 2: resumo ao voltar (depois de 30 min fora, com botão que pede o resumo pela pergunta lateral) e ditado pelo microfone na caixa de mensagem; revisão das mudanças com comentário por linha (`GET /api/v1/execucoes/:id/diff`); parte 3: prévia do app com conferência automática (`previa.abrir/conferir/fechar`) | `cargo test -p zylos-cockpit --lib -- barra_status seletor_modelo chat_panel`, `-p zylos-gateway --lib interruptores` |
| 37.23 | Trocar modelo e esforço no meio da conversa (`/modelo`, `/esforco`, seletor no chat do cockpit, lista única de modelos de todos os provedores, aviso de custo) | `cargo test -p zylos-gateway --test execucoes_api` (13, 2 novos), `--lib modelos_api` (2), `-p zylos-cockpit --lib` (seletor) |
| 37.24 | Nível de raciocínio de baixo a máximo traduzido por provedor, raciocínio do modelo visível e dobrado no chat | `cargo test -p zylos-pensar --lib` (tradução, ida e volta, `<think>`), `-p zylos-agente --lib` (REASONING_*), teste do gateway com provedor falso que devolve `reasoning_content` |
| 37.25 | Modo rápido/prioridade: `speed: "fast"` na Anthropic e `service_tier: "priority"` na OpenAI onde existem, recusa lembrada, `/rapido` no chat, `rapido` na API e no AG-UI, `--rapido` no `zylos -p`, `[modelos] rapido`, aviso de custo, `chamadas_rapidas` no gasto e `multiplicador_rapido` na tabela de preços | `cargo test -p zylos-pensar --lib conversa`, `-p zylos-gateway --lib precos`, `-p zylos-cockpit --lib seletor_modelo` |
| 37.26 | Editar mensagem enviada e refazer resposta com versões navegáveis (‹ 2/3 ›), conversa temporária e histórico por pedido | `cargo test -p zylos-cockpit --lib` (7 novos em `versoes`), `-p zylos-gateway --lib` (`cortar_mensagens_da_thread`, `testes_historico`), `-p zylos-agente --lib` |
| 37.27 | Interruptores por conversa: `/web`, `/pesquisa`, `/conectores` no chat e `interruptores` na API e no AG-UI; web e conectores desligados somem para o modelo e são negados (subagentes herdam), pesquisa profunda junta um roteiro com citações | `cargo test -p zylos-gateway --lib interruptores`, `--test execucoes_api interruptores`, `-p zylos-cockpit --lib seletor_modelo` |

## 3. Blockers Conhecidos

- 37.1 (🟡): falta botão de sim no cockpit, investigador do 34.5, revisor de conflito de lógica e teste do lote no sandbox 17.10-12.
- 37.2 (✅): 1 achado aberto: `arquivos` do `git.*` relativos à pasta do repositório interno.
- 37.3 (🟡): revisão e auditoria na GhostCLI pendentes (HTTP 502).
- 37.4 (seletor) (🟡): falta prova em uso real; revisão Opus 5.5 via GhostCLI, sem achado grave.
- 37.7 (🟡): falta prova em uso real.
- 37.12 (✅): falta saída de comando no texto.
- 37.13 (✅): falta memória própria, worktree e retomar.
- 37.14 (✅): falta lista de subagentes rodando com espiar/responder.
- 37.25 (🟡): falta prova em uso real.

## 4. Próximo Passo Esperado

1. Fazer a prova em uso real do lote 37.1 no sandbox 17.10-12 e do botão de sim no cockpit, e ligar o investigador do 34.5 e o revisor de conflito de lógica.
2. Concluir a revisão e a auditoria de 37.3 na GhostCLI, quando ela voltar do HTTP 502.
3. Fazer a prova em uso real de 37.4 (seletor), 37.7 e 37.25.
4. Resolver o achado aberto de 37.2 (`arquivos` do `git.*` relativos à pasta do repositório interno).
5. Implementar os pendentes declarados: saída de comando no texto (37.12), memória própria, worktree e retomar (37.13) e lista de subagentes rodando com espiar/responder (37.14).

## 5. Perguntas Abertas

Nenhuma no registro.
