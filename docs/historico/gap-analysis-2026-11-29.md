# zylos-next: mapa do que existe, o que é de verdade e o que falta (29/11/2026)

Leitura feita no `master` (commit ac34505). CI do master está verde (run #186). Só leitura, nada foi alterado.

## 1. O que existe

- Workspace Rust com 50 crates + 5 apps (~190 mil linhas). Os maiores: gateway Axum (23k), cockpit Leptos (22k), skills (10k), live-comm (10k), memory-system (9k).
- Gateway com ~45 módulos de API (bots, memória, skills, aprovações/HITL, SOAR, sentinel, metas, integrações, relay WebRTC/VNC, entrada remota, federação, analytics, custos).
- Cockpit com ~50 painéis (chat, DAG do swarm, HITL, evidências, memória, skills, VNC, voz, integrações...).
- Partes que fazem trabalho real: chamada a LLM (`zylos-pensar`, várias "línguas" de provedor), integrações HTTP (Slack, Notion, Linear, Composio, OAuth, cofre AES-GCM), Feishu/WeChat, VLM-OCR, relay VNC/RFB e entrada remota (trabalho recente, bem auditado), auth/JWT, rate limit, SQLite.

## 2. O que é casca, simulação ou não está ligado

| Área | Situação encontrada | Evidência |
|---|---|---|
| Agente com ferramentas | Não existe. `zylos-pensar` faz uma pergunta e devolve texto: sem tool calling, sem histórico, sem memória. O próprio código diz "Nada de memória, ferramentas ou rotinas nesta fatia". | `crates/zylos-pensar/src/lib.rs:1-6`, `perguntar()` |
| Navegador | Simulado. `navigate()` não abre página nenhuma: inventa tempo de carga, título e hash. Nenhum outro crate usa o `HeadlessBrowser`. | `crates/zylos-browser/src/headless.rs` ("Simulate navigation") |
| Busca web | Só `MockProvider`/`FailingProvider`; nenhum provedor real, sem HTTP. Não é usada pelo gateway. | `crates/zylos-search-mcp/src/lib.rs` |
| Sandbox (WASM/Docker) | Código existe no crate, mas o gateway não usa. No orquestrador, `sandbox/wasm_check` devolve um JSON fixo. | `apps/zylos-gateway/src/orchestrate_api.rs:218` |
| Orquestrador `/api/v1/orchestrate` | Os despachos são demonstrações: `memory/consolidate` cria um grafo vazio em memória a cada chamada. | `orchestrate_api.rs:81` |
| Memória vetorial | Não há gerador de embeddings; o vetor tem que vir pronto de fora. Busca semântica real não acontece no fluxo do app. | `crates/zylos-memory-system` |
| README | Clone aponta para `nousresearch/zylos-next`; exemplos de código não batem com a API real (ex.: `ProofBuilder::new` recebe `Ground`, não `Claim`). | `README.md:20` |
| Documentação de estado | ~40 arquivos de HANDOFF/AUDIT/PLAN na raiz e em `docs/`, vários afirmando "0 gaps", "100% funcional". Isso não confere com o código. | `MEMORY.md`, `GAP_ANALYSIS_FASE7B_7C.md` |

Resumo honesto: a plataforma tem muita infraestrutura (segurança, auditoria, painéis, relay) mas o "motor" que faria um agente trabalhar sozinho (pensar → usar ferramenta → observar → repetir) ainda não existe. Isso é o que todos os concorrentes têm como base.

## 3. Comparação com os concorrentes (pelo que cada um oferece de central)

| Concorrente | Ponto central | zylos-next hoje |
|---|---|---|
| langgraph / langchain | Grafo de estado com laço de agente, tool calling, checkpoints, interrupção para humano e retomada | Tem DAG e HITL separados, mas sem laço de agente nem checkpoint de conversa |
| deepagents | Agente que planeja (todo list), cria subagentes, usa sistema de arquivos virtual | Não tem planejador nem subagentes que pensam de verdade |
| crawl4AI | Crawler real com navegador, saída em Markdown limpo para LLM, extração estruturada | Navegador simulado, sem crawler |
| vercel/sandbox | Executar código não confiável em VM efêmera via API | Sandbox existe no crate mas não é exposta |
| langsmith-cli / workshop / smithtune | Tracing de cada passo, datasets, avaliação, ajuste de prompts | Tem auditoria e "eval flywheel", mas sem trace por passo de LLM/ferramenta nem custo por execução |
| langflow | Editor visual de fluxos que executa | Painel de DAG visual, sem execução de fluxo com LLM |
| CopilotKit (OpenDuet/openmuse/OpenDots), OpenMausBot | AG-UI: o agente transmite texto, chamadas de ferramenta e estado para a interface em tempo real | Tem tipos AG-UI e SSE, mas não há agente real gerando esses eventos |
| paperclip / agency-agents | "Empresa" de agentes com papéis, metas, orçamento | Tem personalidades, metas, custos: falta o agente executor por trás |
| ruflo / ecc | Swarms, hooks, skills, memória entre ferramentas | Bem coberto em estrutura (skills, swarm, memory-sync); falta execução |
| maestro | Testes de UI mobile em YAML | Fora do núcleo; `zylos-mobile` é servidor MCP, sem automação de app |
| rerun / hallmark / AnyModelBot / grok-build / awesome-grok-bot | Visualização de dados multimodais / UI / bot multi-modelo / agente de código | Multi-modelo parcial (catálogo de provedores); sem agente de código |

Onde o zylos-next já está à frente: camada de segurança e governança (aprovação por hash, egress, cofre, sentinel, auditoria), relay remoto e cockpit amplo. Isso só vira vantagem quando houver um agente real usando tudo.

## 4. Prioridades sugeridas (top 5, em ordem)

1. **Laço de agente com ferramentas no `zylos-pensar`** (tool calling OpenAI/Anthropic, histórico de conversa, limite de passos e custo). Sem isso nada mais funciona de verdade. Base para tudo abaixo.
2. **Ferramentas reais ligadas ao laço**: buscar e ler página (HTTP + extração para Markdown, depois Chromium via CDP no estilo crawl4AI), busca web com um provedor real, ler/gravar arquivos num espaço de trabalho, executar código na sandbox Docker/WASM que já existe. Toda chamada passa pela aprovação/egress que já existe.
3. **Streaming AG-UI do agente para o cockpit**: cada passo (texto, chamada de ferramenta, resultado, pedido de aprovação) vira evento SSE; o chat do cockpit mostra ao vivo e o HITL pausa e retoma.
4. **Execução durável com checkpoint**: salvar o estado da conversa a cada passo no SQLite (`zylos-task-durability` já tem leases), para retomar após queda ou após aprovação humana, como langgraph.
5. **Trace e avaliação por execução**: registrar cada passo com tempo, tokens e custo (usando `precos.rs`), tela de trace no cockpit, e rodar as avaliações das skills contra execuções reais. Junto: arrumar o README (URL, exemplos) e arquivar os relatórios que dizem "100% completo".

Depois disso: subagentes e planejador (deepagents), editor visual que executa (langflow), memória com embeddings reais.
