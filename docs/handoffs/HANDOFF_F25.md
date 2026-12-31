# HANDOFF F25 — Superioridade sobre os concorrentes

> **Situação em 2026-12-25:** 16 itens no registro: 11 concluídos ✅, 5 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

- A fase fecha o que ficou de fora da v1.0, comparando o zylos com os concorrentes um a um e cobrando um aceite mensurável para cada bloco.
- Antes de cada bloco, o README atual do concorrente deve ser relido, porque os concorrentes mudam rápido e o critério de "supera" pode mudar junto.
- O aceite da fase exige: cada linha da tabela 25.1 com seu aceite mensurável cumprido, tokens por tarefa menores ou iguais aos do LangGraph e aprovação pelo celular.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 25.1a crawl4AI | Login e sessões, XPath, rolagem e cliques, esquema JSON, filtro BM25 e embedding, deep crawl; benchmark de 50 páginas reais | `crates/zylos-rastreador`, `zylos-ferramentas::roteiro`, `navegador::Sessoes`, `apps/zylos-gateway/src/crawl_perfis.rs`, `evals/rastreador/paginas-50.txt`, `bench_rastreador`, `docs/benchmarks/scripts/real_50.py`, `docs/rastreador.md` |
| 25.1b langflow | Blocos automáticos do registro, passo a passo, playground, fluxo como API; importar 10 fluxos e rodar 8 | `crates/zylos-fluxos/src/langflow.rs`, `fluxos_api.rs`, `evals/langflow`, `docs/fluxos.md` |
| 25.1c langgraph | API de grafo explícita, time-travel na UI, store de longo prazo, streaming de estado; 5 exemplos oficiais | `crates/zylos-grafo`, `apps/zylos-gateway/src/grafos_api.rs`, `grafos_panel.rs`, `bench_grafo`, `docs/benchmarks/scripts/grafos_langgraph.py`, `docs/grafos.md` |
| 25.1d deepagents | Subagentes com contexto isolado, FS virtual com instantâneos, pesquisa profunda citada com 20 fontes | `crates/zylos-agente/src/pesquisa.rs`, `instantaneos.rs`, `apps/zylos-gateway/src/instantaneos_api.rs`, `docs/exemplos/bots/pesquisa-profunda`, `bench_pesquisa`, `docs/benchmarks/scripts/pesquisa_deepagents.py`, `docs/agente.md` |
| 25.1e langsmith/smithtune | Otimizador de prompt, minerador de skills, comparação de experimentos, CLI com paridade, export OTLP/Langfuse/Phoenix | `crates/zylos-agente/src/otimizador.rs`, `minerador.rs`, `apps/zylos-gateway/src/otimizacoes_api.rs`, `evals/otimizador/formato-50.jsonl`, `bench_otimizador`, `docs/agente.md` |
| 25.1f vercel/sandbox | API pública `/sandboxes` e SDK Rust/TS, cotas, URL de pré-visualização em menos de 5 s com Docker | `crates/zylos-sandbox/src/sandboxes.rs`, `apps/zylos-gateway/src/sandboxes_api.rs`, `sdk/typescript/sandbox`, `docs/sandbox.md` |
| 25.1g maestro | Gravação de fluxo, asserções visuais, paralelo, relatório com vídeo; iOS via simctl por último | `zylos_ferramentas::mobile::{visual, gravar, relatorio}`, `zylos-cli mobile`, `docs/exemplos/mobile/ci/configuracoes.yaml`, `docs/mobile.md` |
| 25.1h paperclip/agency-agents/ruflo | Catálogo curado, contratar persona em 1 clique, hooks de ciclo de vida, relatório semanal; empresa de 5 agentes cumpre meta | `crates/zylos-empresa/src/relatorio.rs`, `POST /empresas/:nome/contratar`, `GET /empresas/:nome/relatorio[s]`, `docs/empresa.md`, `docs/agente.md` |
| 25.1i ecc | AGENTS.md/CLAUDE.md lidos pelo agente de código, hooks pré-commit, skills de código; 10 tarefas | `crates/zylos-agente/src/regras.rs`, `docs/exemplos/skills/codigo`, `docs/benchmarks/regras-repositorio/tarefas.json`, `bench_regras`, `docs/agente.md` |
| 25.1j CopilotKit/OpenMausBot | Teste com cliente CopilotKit oficial, pacote `@zylos/agui`, STATE_DELTA do cliente | `crates/zylos-agente/src/cliente.rs`, `agui.rs`, `apps/zylos-gateway/src/agui_api.rs`, `sdk/typescript/agui`, `servidor_agui`, `modelo_falso` |
| 25.1k AnyModelBot/grok-bot | `zylos-router` ligado, Discord e WhatsApp nativos, cache de prompt com telemetria | `crates/zylos-agente/src/roteador.rs`, `apps/zylos-gateway/src/telemetria_api.rs`, `apps/zylos-gateway/src/canais_nativos.rs`, `docs/canais.md`, `docs/agente.md` |
| 25.1l grok-build | Diff revisável, testes no sandbox, laço testa-corrige, delegação; 7 de 10 bugs semeados | `crates/zylos-ferramentas/src/diff.rs`, `codigo.rs`, `bench_bugs`, `docs/benchmarks/bugs-semeados`, `docs/agente.md` |
| 25.1m rerun | Visualizador de capturas e séries por passo, linha do tempo navegável com 20 capturas | `zylos_agente::capturas`, `apps/zylos-gateway/src/quadros_api.rs`, `components/quadros.rs`, `docs/agente.md` |
| 25.1n hallmark, raven e demais | Reler README e encaixar | `docs/reverse-engineering/encaixe-25-1n-2026-12-02.md`, `zylos_ferramentas::design`, `zylos_agente::trajetorias`, `docs/agente.md`, `docs/ferramentas.md` |
| 25.2 Eficiência de tokens | Tokens por tarefa menores ou iguais aos do LangGraph | `crates/zylos-agente/src/economia.rs`, `bench_agente`, `docs/agente.md` |
| 25.3 Celular | PWA e pareamento por QR, aprovar pelo celular | `relay_api.rs`, `qr_svg`, `celular/acesso.rs`, `sw.js` |

## 3. Blockers Conhecidos

- 25.1a: falta a medida das 50 páginas reais contra o crawl4AI, que roda no runner do PC.
- 25.1d: falta a medida com modelo real, 20 fontes e menos tokens que o deepagents, que roda no runner do PC pela GhostCLI.
- 25.1e: falta a medida com modelo real, mais 10 pontos em 50 casos, que roda no runner do PC pela GhostCLI; a comparação de experimentos na interface é do F23.9.
- 25.1g: falta a 1ª rodada do workflow no emulador; o fluxo de login em app de exemplo do aceite espera o app Android em Rust do F29, e hoje a CI usa as Configurações do Android; iOS via `simctl` num runner `macos-latest` foi adiado pelo plano.
- 25.1i: falta a rodada com modelo real, aceite 10 de 10, no runner do PC; o aceite no PC de 2026-12-18 (#438) já mostrou as 10 tarefas seguindo a regra do AGENTS.md do repositório.
- 25.1k: Discord e WhatsApp contra os serviços reais pedem app e túnel da pessoa dona do sistema.
- 25.3: falta o app instalável, PWA, testado no celular; pendente para ✅, aceite: aprovar uma ação real pelo celular.

## 4. Próximo Passo Esperado

1. Rodar a medida das 50 páginas reais de 25.1a contra o crawl4AI no runner do PC.
2. Rodar a medida de 25.1d com modelo real, 20 fontes e menos tokens que o deepagents, no runner do PC pela GhostCLI.
3. Rodar a medida de 25.1e com modelo real, mais 10 pontos em 50 casos, no runner do PC pela GhostCLI.
4. Rodar a 1ª rodada do workflow de 25.1g no emulador e, depois, o fluxo de login em app de exemplo quando o app Android em Rust do F29 estiver pronto.
5. Rodar a rodada com modelo real de 25.1i, aceite 10 de 10, no runner do PC.
6. Testar o app instalável PWA de 25.3 no celular e aprovar uma ação real pelo celular.
7. Conferir os itens 25.1b, 25.1c, 25.1f, 25.1h, 25.1j, 25.1k, 25.1l, 25.1m, 25.1n e 25.2 contra os aceites mensuráveis da tabela e marcar a fase como concluída quando todos estiverem cumpridos.

## 5. Perguntas Abertas

Nenhuma no registro.
