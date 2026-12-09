# Catálogo — lote 083

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 4 · descartar 42 · indisponível 4 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [menloresearch/jan](https://github.com/menloresearch/jan) | garimpar | Código real e bem feito de runtime de agente com RPC de sessões, SDK tipado gerado de esquema e sandbox de extensões em worker com permissões — mecanismos concretos que servem ao harness 2.0 (F36) e à interoperabilidade (F27), embora o núcleo de inferência (llama.cpp/Tauri) não interesse ao zylos |
| 2 | [modelcontextprotocol/ext-apps](https://github.com/modelcontextprotocol/ext-apps) | garimpar | SDK TypeScript/React real e maduro para apps de MCP com UI embutida (iframe + postMessage), mas é TS e não Rust; útil como referência de protocolo e padrões de segurança para o cockpit, não como dependência. |
| 3 | [nibzard/decision-model-benchmark](https://github.com/nibzard/decision-model-benchmark) | garimpar | Harness de benchmark de decisões em Python real e bem testado; nada é Rust nem age como componente do zylos, mas o protocolo de execução com teto de custo, registros de tentativas e contabilidade de preço serve de referência para os itens de avaliação e gasto do plano. |
| 4 | [ojuschugh1/sqz](https://github.com/ojuschugh1/sqz) | garimpar | Código Rust real e denso de compressão/dedup de contexto que reduz tokens de resultados de ferramentas e MCP — alavanca direta para a meta de eficiência de tokens do zylos, sem duplicar nenhum mecanismo do plano. |
| 5 | [lewispb/rails-query-skill](https://github.com/lewispb/rails-query-skill) | descartar | Sem nenhum código: só manifesto de plugin do Claude, README e um SKILL.md em Markdown, nada reaproveitável para um projeto Rust. |
| 6 | [lexfrei/mcp-loki](https://github.com/lexfrei/mcp-loki) | descartar | Servidor MCP em Go que expõe consultas LogQL ao Grafana Loki; código real e bem testado, mas domínio (logs) e linguagem (Go) não servem ao núcleo Rust do zylos e o plano já cobre MCP servidor/cliente. |
| 7 | [llamadrive/bengo-toolkit](https://github.com/llamadrive/bengo-toolkit) | descartar | Toolkit Python de plugins Claude Code para direito japonês (calculadoras judiciais, templates XLSX, skills em Markdown); não é inferência/modelos nem Rust, e os mecanismos genéricos que tem (auditoria encadeada, detecção de ambiente/surface, PII scan) já são cobertos pelo plano. |
| 8 | [llm-d/llm-d](https://github.com/llm-d/llm-d) | descartar | Infra de inferência distribuída em Kubernetes (CI, guides e scripts Python/Bash); sem biblioteca Rust ou mecanismo reaproveitável ao zylos. |
| 9 | [llm-x-factorer/md2red](https://github.com/llm-x-factorer/md2red) | descartar | CLI TypeScript para converter Markdown em cartões de imagem estilo Xiaohongshu, com estratégia via LLM; domínio (redes sociais/geração de imagens) não serve ao núcleo do zylos. |
| 10 | [llow-group/swallow-claude-plugin](https://github.com/llow-group/swallow-claude-plugin) | descartar | Repositório sem nenhum código real: são só prompts, skills e agentes em Markdown de um plugin Claude para precificação atuária, nada reaproveitável em Rust para o zylos. |
| 11 | [llqqssttyy/website-quality-checker](https://github.com/llqqssttyy/website-quality-checker) | descartar | Não há código real: é só um plugin/skill de markdown com critérios e templates de avaliação de sites, sem nenhuma linha executável. |
| 12 | [lntzm/hicom](https://github.com/lntzm/hicom) | descartar | Biblioteca Python de pesquisa em vídeo-linguagem (treino/avaliação de VLM multimodal, herdeira do LLaVA), sem relação com gateway de modelos, agentes, ferramentas ou infraestrutura Rust do zylos. |
| 13 | [manthanmk66/review-ready](https://github.com/manthanmk66/review-ready) | descartar | Scanner determinístico de conformidade de apps móveis (Expo/React Native/iOS/Android) para revisão de lojas, em JavaScript — domínio sem relação com inferência/modelos nem com o núcleo Rust do zylos. |
| 14 | [meetstream-ai/claude-plugin](https://github.com/meetstream-ai/claude-plugin) | descartar | É um plugin de documentação/skills para integração com o MeetStream (Markdown, YAML de evals e scripts Python de geração/lint); não há código de produto reutilizável para o zylos. |
| 15 | [menloresearch/llama.cpp](https://github.com/menloresearch/llama.cpp) | descartar | motor de inferência C++ completo (GGML/llama.cpp) — código real e enorme, mas é uma dependência externa de runtime, não código a assimilar; o plano já cobre provedores locais via API (28A) e não pretende reimplementar inferência. |
| 16 | [microsoft/lora](https://github.com/microsoft/lora) | descartar | É a biblioteca LoRA original em PyTorch (treino de modelos), sem relação com os problemas de agente/gateway Rust do zylos |
| 17 | [microsoft/minference](https://github.com/microsoft/minference) | descartar | Biblioteca Python/CUDA de atenção esparsa para inferência de LLMs longos; nada disso é reaproveitável num projeto Rust de agentes, e o plano não tem fase de treino/kernel de GPU. |
| 18 | [microsoft/sammo](https://github.com/microsoft/sammo) | descartar | Biblioteca Python de otimização de prompts (estilo DSPy) sem Rust e sem mecanismo reaproveitável ao plano do zylos; veredito antigo de redundante se mantém. |
| 19 | [microsoft/taskmatrix](https://github.com/microsoft/taskmatrix) | descartar | Código Python de pesquisa antigo (2023) que faz planejamento de SOP via prompts e conversa com GPT-3.5; mecanismo frágil e já coberto pelo plano |
| 20 | [millix19/dbsa](https://github.com/millix19/dbsa) | descartar | Código acadêmico de pesquisa em ICL com máscaras de atenção FlexAttention e benchmarks de classificação de intents; Python/PyTorch sem relação com os crates Rust do zylos e sem licença. |
| 21 | [ml-explore/mlx](https://github.com/ml-explore/mlx) | descartar | Biblioteca C++/Python de tensores e inferência em Apple silicon (Metal/CUDA); nada reaproveitável para um gateway/agentes em Rust e o plano não tem lacuna de runtime de treino/tensor. |
| 22 | [ml-explore/mlx-lm](https://github.com/ml-explore/mlx-lm) | descartar | Framework de inferência de LLMs em Python/MLX para hardware Apple, sem sobreposição com as necessidades Rust do zylos; o plano já cobre provedores locais (F28A) e não há mecanismo reaproveitável em Rust. |
| 23 | [mnhlt/websearch-mcp](https://github.com/mnhlt/websearch-mcp) | descartar | Wrapper MCP trivial em TypeScript que só repassa uma busca a uma API de crawler externa (SearXNG-like em localhost:3001); sem motor próprio, sem licença e nada que o plano já não cubra. |
| 24 | [modelcontextprotocol/modelcontextprotocol](https://github.com/modelcontextprotocol/modelcontextprotocol) | descartar | É o repositório da especificação MCP (documentação, blog, SEPs), sem implementação reutilizável; os poucos códigos TypeScript são automação de governança e geração de schemas, não um SDK. |
| 25 | [morphllm/opencode-morph-plugin](https://github.com/morphllm/opencode-morph-plugin) | descartar | Plugin TypeScript de 3 arquivos acoplado ao host OpenCode e à API em nuvem da Morph; a única ideia aproveitável (compactação de contexto congelada por sessão) já é coberta pelo plano e não justifica integrar código JS específico de outro harness. |
| 26 | [mrthames/lean-pm-skills](https://github.com/mrthames/lean-pm-skills) | descartar | Repositório só de Markdown (skills/documentação de gestão de produto para Claude/Cursor), sem nenhum código executável em nenhuma linguagem. |
| 27 | [msishariful/claude-token-inspector](https://github.com/msishariful/claude-token-inspector) | descartar | Repositório sem nenhum código real: só arquivos Markdown de skills e manifests de plugin, nada de implementação |
| 28 | [mstroievus/playwright-aqa-plugin](https://github.com/mstroievus/playwright-aqa-plugin) | descartar | Não há nenhum código real: 7 arquivos, todos Markdown/JSON de manifesto de plugin Claude, com 0 bytes de código e sem licença. |
| 29 | [mtthwmllr/skill-safety-auditor-plugin](https://github.com/mtthwmllr/skill-safety-auditor-plugin) | descartar | Sem nenhum código real: 9 arquivos, todos Markdown/JSON de marketplace e workflows, zero bytes de código e sem licença. |
| 30 | [neo23x0/yargen](https://github.com/neo23x0/yargen) | descartar | Gerador de regras YARA para análise de malware em Python, sem relação com agentes de IA/gateway/CLI Rust do zylos e sem mecanismo reaproveitável coberto ou faltante no plano. |
| 31 | [nexusbuildsai/claude-time](https://github.com/nexusbuildsai/claude-time) | descartar | Não há nenhum código: apenas manifestos de plugin do Claude Code (.claude-plugin, hooks.json) e documentos, sem linguagem de programação detectada. |
| 32 | [nickmerrett/personality](https://github.com/nickmerrett/personality) | descartar | Não há código: só README.md e SKILL.md, zero bytes de código, sem licença. |
| 33 | [nielsrogge/transformers-tutorials](https://github.com/nielsrogge/transformers-tutorials) | descartar | Coleção de notebooks Jupyter de tutoriais de inferência/fine-tuning do Hugging Face, sem biblioteca ou mecanismo reutilizável em Rust para o zylos. |
| 34 | [nilbuild/developer-roadmap](https://github.com/nilbuild/developer-roadmap) | descartar | É o repositório de conteúdo educacional do roadmap.sh (Markdocs + scripts de sincronização TypeScript), sem nenhum código de inferência/modelos reaproveitável; a licença própria ('copyright laws... allowed to use this material') proíbe reuso. |
| 35 | [nokia-applied-research/anyjev](https://github.com/nokia-applied-research/anyjev) | descartar | Biblioteca Python de calibração de decisões sobre logits (debiasing por permutação/prior) para benchmarking de LLMs; mecanismo acadêmico sem encaixe no gateway/agente Rust do zylos. |
| 36 | [not-diamond/awesome-ai-model-routing](https://github.com/not-diamond/awesome-ai-model-routing) | descartar | Sem nenhum código: apenas README (lista de links sobre roteamento de modelos), CONTRIBUTING e LICENSE; nada aproveitável. |
| 37 | [nwithan8/unraid_templates](https://github.com/nwithan8/unraid_templates) | descartar | Repositório de templates XML de Docker para Unraid (ícones e scripts de manutenção em shell/Python); não há código de agentes, inferência ou integração aproveitável pelo zylos. |
| 38 | [obie/ruby_decision_model](https://github.com/obie/ruby_decision_model) | descartar | Gem Ruby pequeno que embrulha APIs de 'modelos de decisão' (ask com perguntas choice/score/noul); mecanismo trivial e em linguagem errada, nada que o plano Rust do zylos não cubra melhor. |
| 39 | [obra/superpowers-lab](https://github.com/obra/superpowers-lab) | descartar | É só um plugin de skills para Claude Code (4 scripts bash utilitários e Markdown); não há código Rust nem mecanismo arquitetural aproveitável ao zylos. |
| 40 | [oevortex/ddg_search](https://github.com/oevortex/ddg_search) | descartar | Servidor MCP em JavaScript que faz scraping não oficial de DuckDuckGo/iAsk/Monica; não é Rust, mecanismos frágeis de scraping dependente de markup e o plano do zylos já cobre busca web e cliente/servidor MCP. |
| 41 | [ollama/ollama](https://github.com/ollama/ollama) | descartar | Motor de inferência em Go/llama.cpp/MLX sem mecanismo reaproveitável para o zylos em Rust; o plano já cobre provedores locais Ollama (F28A, itens 28.5-28.6) e desktop/daemon já têm fases próprias (F19, F20). |
| 42 | [open-llm-vtuber/open-llm-vtuber](https://github.com/open-llm-vtuber/open-llm-vtuber) | descartar | VTuber em Python com ASR/TTS/Live2D; nada mecanicamente reaproveitável para o núcleo Rust do zylos |
| 43 | [open-pencil/open-pencil](https://github.com/open-pencil/open-pencil) | descartar | É um editor de design vetorial (Vue/WASM) com nuvem própria, não um projeto de inferência nem de agentes; os poucos arquivos Rust são do app Tauri e o que toca agentes (MCP/ACP/permissions no desktop) não tem código aproveitável mostrado e já está coberto pelo F27. |
| 44 | [openfunnel/openfunnel](https://github.com/openfunnel/openfunnel) | descartar | Pacote npm de skills de marketing (shell + docs) para a API SaaS do OpenFunnel; nada de Rust, mecanismo de inferência ou código reaproveitável ao zylos. |
| 45 | [openhands/openhands](https://github.com/openhands/openhands) | descartar | É o frontend React/TypeScript do OpenHands (biblioteca de UI de agente-server e habilidades de verificação E2E), sem nada de inferência/modelos nem mecanismo reaproveitável para um núcleo Rust |
| 46 | [openmatch/gist-coco](https://github.com/openmatch/gist-coco) | descartar | Pesquisa acadêmica em PyTorch (gist tokens para compressão de contexto em T5) sem relação com o stack Rust do zylos; nada reaproveitável como código. |
| 47 | [llm-vtuber/open-llm-vtuber](https://github.com/llm-vtuber/open-llm-vtuber) | indisponível | repositório inexistente ou privado |
| 48 | [meituan-longcat/longcat-v](https://github.com/meituan-longcat/longcat-v) | indisponível | repositório inexistente ou privado |
| 49 | [microsoft/llmlingu](https://github.com/microsoft/llmlingu) | indisponível | repositório inexistente ou privado |
| 50 | [muratcankoylan/llm-as-judge-skills](https://github.com/muratcankoylan/llm-as-judge-skills) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### menloresearch/jan — garimpar

- Código: 3136 arquivos, 49 KB; linguagens: ts 489 arq., rs 273 arq., tsx 261 arq., sh 33 arq., mjs 21 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O protocolo de sessões do ADK (turn/start, steer, interrupt, fork, tools set/get com serialização de mutações) é referência direta para o harness2 (F36) e para os itens 35.10 (preempção) e 34.19 (protocolo de sessão longa). O sandbox de extensões em worker com handles, permissões de rede e validação de manifest serve ao F27 (integridade de plugins/MCP, 32.9) e ao design de skills. Os tipos gerados de rpc-schema.json batem com o 30.5 (declarações geradas de esquemas).
- Já no plano: parcial: 34.19, 35.10, 32.9, 30.5 cobrem partes; o mecanismo de fork de sessão com troca de ferramentas e a fila de eventos com descarte controlado não estão cobertos (F36)

✓ SDK cliente do runtime de agente: processo `jan cli agent rpc` de longa vida serve várias sessões endereçáveis por JSON-RPC delimitado por LF, com handshake, versão de protocolo, ciclo de turno com streaming e retirada (interrupt) — `packages/adk/src/index.js` · `JanSession`
✓ Turno com fila de eventos limitada: um turno que ninguém drena mantém no máximo `maxBufferedEvents` e descarta os mais antigos contando quantos perdeu, evitando crescimento sem limite — `packages/adk/src/index.js` · `EventQueue`
✓ Steering de turno ativo: mensagem nova entra na execução em andamento em vez de ficar na fila — mecanismo igual ao item 35.10 do plano — `packages/adk/src/index.js` · `steer`
✓ Fork de sessão com substituição de ferramentas host serializada por mutações encadeadas, recusado durante turno ativo (código de erro -32001) — `packages/adk/src/index.js` · `fork`
✓ Runtime de extensões em worker: protocolo de fio, tabelas de handles para callbacks/disposables através da fronteira, composição do script do worker e globals removidos por segurança — `packages/extension-runtime/src/index.ts` · `HandleTable`
✓ API de extensão com validação de manifest, permissões por string de rede (detecção de localhost vs rede) e capacidades de modelo tipadas — `packages/extension-api/src/index.ts` · `validateManifest`
✓ Tipos de MCP presentes como entidade de primeira classe no núcleo, junto de tipos de inferência, thread e hardware — `core/src/types/index.ts` · `mcp`
✓ Rotas nativas do app incluem startServer/stopServer, deep link com ack e factory reset — superfície de API desktop comparável à do F19 — `core/src/types/api/index.ts` · `NativeRoute`

### modelcontextprotocol/ext-apps — garimpar

- Código: 512 arquivos, 206 KB; linguagens: ts 26 arq., mjs 10 arq., tsx 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O cockpit Leptos ou o desktop Tauri embutindo UIs de servidores MCP (F27A/27.5, 37.16) poderia seguir o contrato ui/initialize, tool input/result parcial, teardown e o modelo de CSP/permissions deste SDK. É referência de protocolo e padrões de segurança, não código a portar (é todo TypeScript).
- Já no plano: F27 (27.1, 27.4, 27.5, 27.24), 37.16, 32.1 (nonce para conteúdo não confiável)

✓ Classe App estende Protocol do SDK MCP e implementa o handshake ui/initialize, teardown, notificações de tool input/result e bridge opcional com WebMCP — `src/app.ts` · `App`
✓ Ponte do lado do host que faz proxy de tools/resources/prompts entre a view em iframe e o servidor MCP via PostMessageTransport — `src/app-bridge.ts` · `AppBridge`
✓ Helper no lado do servidor para registrar ferramentas que renderizam UI, com metadados ui.resourceUri e visibility model/app — `src/server/index.ts` · `registerAppTool`
✓ Constrói o atributo allow de iframe a partir de permissões pedidas (câmera, microfone, geolocalização, clipboard) — mecanismo concreto de permission policy — `src/app-bridge.ts` · `buildAllowAttribute`
✓ Valida/extrai a URI de UI da ferramenta nos formatos novo e legado, rejeitando URI inválida — `src/app-bridge.ts` · `getToolUiResourceUri`
✓ Exemplos do lado do host mostram allow-listing de URLs, confirmação de diálogo e rate limiting/approval antes de sampling — padrão de segurança reaproveitável — `src/app-bridge.examples.ts` · `AppBridge_onopenlink_handleRequest`
✗ Hooks React opcionais (useApp, useHostStyles) para conectar app MCP — irrelevante ao zylos (Leptos/Rust), mas mostra o contrato de lifecycle — `src/react/index.ts` · `useApp`

### nibzard/decision-model-benchmark — garimpar

- Código: 180 arquivos, 192 KB; linguagens: py 34 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Serve como referência de metodologia para os itens de avaliação do plano: recibos por tentativa (35.1), gasto contabilizado em código (35.2), conjunto de avaliação de RAG (22.6) e benchmarks reexecutáveis (26.7, 30.10). Os conceitos de teto de custo, hash de snapshot de preços e denominador que não esconde falhas podem ser reimplementados em Rust; o código Python em si não é incorporável.
- Já no plano: parcialmente: 22.6, 26.7, 30.10, 35.1, 35.2

✓ Runner de grade (contender x suite) com protocolo congelado: concorrência 4 por provedor, backoff exponencial, um retry por resposta malformada e gravação de toda tentativa em JSONL — `src/dmb/runner.py` · `execute_attempt`
✓ Estrutura de registro de tentativa com resultado (ok/malformed/rate_limited/transport/auth), tempo, tokens e resposta do provedor para auditoria — `src/dmb/runner.py` · `AttemptRecord`
✓ Contabilidade de custo por chamada com taxas de cache, marcando subtotal quando taxa não verificada em vez de inventar preço — `src/dmb/prices.py` · `account_usage`
✓ Tabela de preços com hash SHA-256 do snapshot que entra no manifest de cada run, recusando repriciar runs antigos — `src/dmb/prices.py` · `prices_table_hash`
✓ Métricas de decisão calibrada: acurácia, macro-F1 com rótulos estáveis, ECE de 10 bins, Brier, taxa de flip e bootstrap por item — `src/dmb/metrics.py` · `cluster_mean_interval`
✓ Curvas de risco-cobertura que mantêm falhas no denominador ao aceitar respostas por limiar de confiança — `src/dmb/metrics.py` · `score_risk_coverage`
✓ Ajuste de limiar em validação e aplicação congelada em teste, para aceitar/rejeitar decisões por confiança — `src/dmb/thresholds.py` · `choose_threshold`
✓ Verificação de integridade do relatório: hash dos itens congelados, validação de linhas contra o gold e rejeição de mistura de protocolos — `src/dmb/report.py` · `verify_runs`

### ojuschugh1/sqz — garimpar

- Código: 301 arquivos, 396 KB; linguagens: rs 112 arq., js 19 arq., py 5 arq., kt 4 arq., ps1 3 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na raiz e nos crates))
- Serve ao zylos: O proxy MCP e o cache de dedup com referências recuperáveis servem ao F27 (cliente/servidor MCP) e ao 25.2/34.21/35.8 (eficiência de tokens, índice de ferramentas sob demanda, contexto em camadas com poda antes de compactar). O verificador com fallback seguro é um padrão bom para o laço de compressão do cockpit/gateway. O modo --lazy-tools casa com 34.21.
- Já no plano: Parcialmente: 25.2 e 34.21 cobrem eficiência de tokens e índice de ferramentas, e 35.8 cobre contexto em 3 camadas, mas nenhum item cobre dedup persistente com refs recuperáveis, proxy de compressão de MCP upstream ou verificador de compressão com fallback — mecanismos novos a trazer (candidato a item F39)

✓ Servidor MCP de compressão com ferramentas de leitura/grep/listagem deduplicadas e proxy que comprime as respostas de qualquer servidor MCP upstream, incluindo modo --lazy-tools que encurta descrições de ferramentas — `sqz-mcp/src/lib.rs` · `McpServer`
✓ Proxy stdio que envolve um servidor MCP upstream e comprime resultados de tools/call, com injeção de ferramenta de expansão — `sqz-mcp/src/main.rs` · `run_proxy`
✓ Cache de dedup persistente por hash SHA-256 do conteúdo: re-leitura do mesmo arquivo volta como referência de ~13 tokens, com TTL configurável e delta para quase-duplicatas — `sqz_engine/src/engine.rs` · `compress_with_cache`
✓ Pipeline de compressão com roteador por confiança (seguro/padrão/agressivo) e verificador que re-comprime em modo seguro quando a confiança é baixa — `sqz_engine/src/engine.rs` · `SqzEngine`
✓ Compilação WASM autônoma do motor para uso no navegador, com presets minimal/default/aggressive — `sqz-wasm/src/lib.rs` · `SqzWasm`
✓ CLI de hooks de shell com compress/dedup/expand/recall e sinalizadores de segurança como --lossless e --no-abbrev para não corromper caminhos e SHAs — `sqz/src/main.rs` · `CliProxy`
✓ Motor expõe módulos adicionais reutilizáveis: cache de prompt, seletor de ferramentas por similaridade, textrank, simhash e minhash_lsh — `sqz_engine/src/lib.rs` · `ToolSelector`
✓ Formato de codificação JSON econômico em tokens (TOON) implementado tanto no motor quanto no build WASM — `sqz-wasm/src/lib.rs` · `encode_value`

### lewispb/rails-query-skill — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; apenas 6 arquivos de documentação/manifesto — `README.md` · `rails-query`
✗ Manifesto de marketplace de plugin do Claude, não biblioteca nem executável — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto de plugin do Claude apontando para a skill — `.claude-plugin/plugin.json` · `plugin.json`
✗ Único conteúdo útil é um SKILL.md, que é documentação, não implementação — `skills/rails-query/SKILL.md` · `SKILL.md`
✗ Licença MIT presente, mas licenciar não torna um doc em código — `LICENSE` · `LICENSE`

### lexfrei/mcp-loki — descartar

- Código: 41 arquivos, 25 KB; linguagens: go 12 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: Nada diretamente: é um servidor MCP de domínio específico (consultar logs no Loki) em Go. No máximo é exemplo de referência de uso do SDK MCP oficial em Go e do padrão stdio+HTTP streamable, que o zylos já implementará em Rust no F27.
- Já no plano: 27.1 (núcleo MCP servidor), 27.2 (transporte stdio), 37.16 (cliente MCP completo), F27A

✓ Servidor MCP com 6 ferramentas Loki registradas e 3 prompts, via SDK oficial modelcontextprotocol/go-sdk — `cmd/mcp-loki/main.go` · `registerTools`
✓ Cliente HTTP da API Loki com QueryRange, Labels, Series, Stats e autenticação básica/bearer/X-Scope-OrgID — `internal/loki/client.go` · `QueryRange`
✓ Tipos de resposta Loki com formatador legível de resultados de consulta — `internal/loki/types.go` · `FormatQueryResult`
✓ Configuração por variáveis de ambiente (LOKI_URL, credenciais, LOKI_ORG_ID, MCP_HTTP_PORT) — `internal/config/config.go` · `Load`
✓ Transporte duplo: stdio e HTTP streamable opcional com shutdown gracioso — `cmd/mcp-loki/main.go` · `runHTTPServer`
✓ Validação de entradas LogQL (selector, duração relativa, nome de label) por regex — `internal/tools/prompts.go` · `validateSelector`
✓ Erros categorizados com sentinelas (validação vs falha de requisição) — `internal/tools/errors.go` · `ErrValidation`

### llamadrive/bengo-toolkit — descartar

- Código: 207 arquivos, 190 KB; linguagens: py 37 arq., mjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Detecta o ambiente de execução (cowork vs code) via variável de ambiente com fallback de probe de escrita no FS, com cache e mensagens de bloqueio — `skills/_lib/runtime.py` · `surface`
✓ Verifica capacidades (local_fs, MCPs de docx/xlsx/pptx) e retorna resultado estruturado com o que falta — `skills/_lib/runtime.py` · `require`
✓ Escreve cadeia de auditoria em JSONL por pasta de caso, com verificação de encadeamento e retenção — `skills/_lib/audit.py` · `record`
✓ Script de E2E que valida workspace por caso, isolamento de audit entre pastas, instalação de templates idempotente e copy_file que rejeita symlink — `scripts/e2e.py` · `scenario_workspace_flow`
✓ Verificação pré-release que varre o repositório procurando artefatos de cliente e credenciais antes de cortar tag — `scripts/pre_release_check.py` · `scan`
✓ Escritor de XLSX em stdlib puro usado para gerar 23+ formulários judiciais japoneses empacotados com manifest SHA-256 — `skills/_lib/xlsx_writer.py` · `Workbook`
✓ Teste de verificação que valida .mcp.json com pacotes fixados por versão e escopo, além de sintaxe, fixtures e frontmatter de skills — `scripts/verify.py` · `check_mcp_json`

### llm-d/llm-d — descartar

- Código: 1810 arquivos, 171 KB; linguagens: sh 49 arq., py 44 arq., cjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ E2E que valida isolamento multitenant assíncrono do roteador llm-d em cluster com vLLM, orquestrando kubectl e benchmark de inferência — `.github/scripts/e2e/async-multitenant/run.py` · `Config`
✓ Validador/renderizador de 'guides' (YAML máquina + README) que monta scripts bash de deploy a partir das seções do guide.yaml — `scripts/guide.py` · `Guide`
✓ Bot de triagem de issues no GitHub: lembra responsáveis após 30 dias sem atividade e desatribui após 14 — `scripts/assigned-issue-reminder.py` · `decide`
✓ Verificação de drift de versão entre imagens de model-server upstream e builds AWS DLC em kustomizations — `scripts/check-aws-image-versions.py` · `release_version`
✓ Linter de Dockerfiles que cruza ARG/ENV declarados por stage com variáveis exigidas por scripts executados no RUN — `scripts/lint-dockerfile-envvars.py` · `DockerfileParser`
✓ Linter que exige que toda variável de ambiente usada em scripts shell esteja declarada num bloco de cabeçalho — `scripts/lint-envvars.py` · `lint_script`
✓ Cliente GitHub API mínimo compartilhado pelos scripts de automação do repositório — `scripts/github_api.py` · `ApiError`

### llm-x-factorer/md2red — descartar

- Código: 99 arquivos, 37 KB; linguagens: ts 50 arq., tsx 15 arq., sh 3 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada essencial. O único padrão marginalmente reutilizável é o reparador de JSON truncado de respostas de LLM, mas o item 37.10 do plano já cobre resposta em formato garantido por esquema JSON de forma mais robusta.
- Já no plano: não (reparo de JSON tangencialmente coberto por 37.10)

✓ CLI com comandos run/parse/generate/preview/history/init que orquestra pipeline parse → strategy → generate → preview — `src/cli/index.ts` · `runCommand`
✓ Parser de Markdown com remark que extrai frontmatter, título, texto de capa e blocos de conteúdo, baixando imagens remotas — `src/parser/index.ts` · `parseMarkdown`
✓ Gera estratégia de conteúdo via LLM (provedores OpenAI, Anthropic, Gemini, SiliconFlow) com plano de cartões e normalização/minCards — `src/strategy/index.ts` · `generateStrategy`
✓ Reparador de JSON truncado de respostas de LLM (fecha chaves, colchetes e strings antes de revalidar) — `src/strategy/index.ts` · `tryRepairJson`
✓ Renderiza cartões React a PNG por tipo (cover/content/code/summary) com temas dark/light e realce de código — `src/generator/index.ts` · `generateFromStrategy`
✓ Preview HTML embutido com carrossel, edição de título/tags e reordenação de cartões por arrastar — `src/preview/index.ts` · `buildPreviewHtml`
✓ Servidor HTTP próprio com roteador por regex e params, mais gerenciador de tarefas e SSE no web UI — `src/web/router.ts` · `dispatch`
✓ Histórico de gerações com deduplicação por hash do arquivo-fonte e flag --force — `src/tracker/index.ts` · `checkDuplicate`

### llow-group/swallow-claude-plugin — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Não há nenhum arquivo Rust, Python ou outro fonte no repositório (trechos centrais vazios) — `README.md` · `README.md`
✗ A árvore contém 20 arquivos e nenhum tem bytes de código; tudo é Markdown/JSON de configuração — `.claude-plugin/plugin.json` · `plugin.json`
✗ Os agentes são apenas arquivos de persona em Markdown, sem implementação — `agents/swallow-actuary.md` · `swallow-actuary.md`
✗ Skills são arquivos SKILL.md com instruções textuais, não mecanismos executáveis — `skills/build-pricing-model/SKILL.md` · `SKILL.md`
✗ Prompts são documentação de tarefas de modelo de precificação, não infraestrutura de agentes — `prompts/analyse-pricing-model.md` · `analyse-pricing-model.md`
✗ Configuração de MCP é só um arquivo JSON declarativo, sem servidor MCP implementado — `.mcp.json` · `.mcp.json`

### llqqssttyy/website-quality-checker — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código (0 bytes de código, 11 arquivos, todos markdown/JSON de metadados) — `README.md` · `website-quality-checker`
✓ A lógica é um skill em markdown que descreve instruções, não implementa nada — `skills/website-quality-checker/SKILL.md` · `website-quality-checker`
✗ É empacotado como plugin do Claude com plugin.json em vez de projeto de software — `.claude-plugin/plugin.json` · `plugin`
✗ Critérios de qualidade E-E-A-T em documento de referência textual — `skills/website-quality-checker/references/eeat-criteria.md` · `eeat-criteria`
✗ Resumo do Google QRG como referência documental, sem parser ou código — `skills/website-quality-checker/references/google-qrg-summary.md` · `google-qrg-summary`
✗ Pesos de pontuação definidos só em markdown, sem implementação de scoring — `skills/website-quality-checker/references/scoring-weights.md` · `scoring-weights`
✗ Template de relatório em markdown para o modelo preencher, não gerado por código — `skills/website-quality-checker/references/report-template.md` · `report-template`

### lntzm/hicom — descartar

- Código: 70 arquivos, 125 KB; linguagens: py 38 arq., sh 18 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ API de inferência multimodal (imagem/vídeo/texto) que monta prompt via chat template e chama model.generate do HF Transformers — `hicom/__init__.py` · `mm_infer`
✓ Definição dos tokens especiais de modalidade (<image>, <video>, <audio>) e constantes de frames usados no prompt — `hicom/constants.py` · `MODAL_INDEX_MAP`
✓ Classe de histórico de conversa com estilos de separador (LLaMA2, Qwen etc.) e processamento de imagem/vídeo para o chatbot Gradio — `hicom/conversation.py` · `Conversation`
✓ Trainer customizado sobre transformers.Trainer com sampler agrupado por modalidade/comprimento e.save de adaptador mm_projector — `hicom/hicom_trainer.py` · `HIComTrainer`
✓ Pré-processamento visual: anyres, extração de patches, grade de frames de vídeo com decord, reorganização de features com einops — `hicom/mm_utils.py` · `post_process_visual_feature`
✓ Pipeline de fine-tuning supervisionado (LoRA, DeepSpeed ZeRO, dataset lazy multimodal) herdado do LLaVA — `hicom/train.py` · `LazySupervisedDataset`
✓ Arquitetura do modelo multimodal registrado no AutoModelForCausalLM (variantes Llama e Qwen2) — `hicom/model/__init__.py` · `HIComQwen2ForCausalLM`
✓ Scripts de avaliação em benchmarks de vídeo (MVBench, MLVU, VideoMME, EgoSchema) via shell, não serviço reutilizável — `scripts/eval/video/eval_video_mcqa_mvbench.sh` · `eval_video_mcqa_mvbench`

### manthanmk66/review-ready — descartar

- Código: 52 arquivos, 38 KB; linguagens: js 14 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node que detecta a stack do projeto e roda um motor de regras determinístico, saindo com código 1 quando há blockers para travar CI — `packages/cli/bin/review-ready.js` · `main`
✓ Detecção de stack que classifica o projeto como expo, bare-rn, native-ios, native-android ou flutter a partir de package.json, pubspec.yaml e pastas ios/ e android/ — `packages/cli/src/detect.js` · `detect`
✓ Modo PR que reporta apenas problemas novos contra uma baseline, comparando por fingerprint independente de número de linha — `packages/cli/src/diff.js` · `applyDiff`
✓ Lê o estado do projeto num ref git base usando worktree destacado temporário, sem tocar na árvore de trabalho do usuário — `packages/cli/src/gitbase.js` · `scanBaseRef`
✓ Parsers leves e sem dependências para AndroidManifest.xml e Info.plist extraindo permissões, serviços e UIBackgroundModes com número de linha — `packages/cli/src/parse.js` · `parseAndroidManifest`
✓ Orquestrador que registra apenas duas categorias de regras (permissions e metadata) e calcula score 0-100 com pesos por severidade — `packages/cli/src/scan.js` · `scan`
✓ Gera relatório HTML autossuficiente com anel de score e selos de prontidão a partir do mesmo esquema de achados — `packages/cli/src/report-html.js` · `writeHtmlReport`
✓ Relatório de terminal com cores ANSI que respeita NO_COLOR e saída não-TTY para logs de CI — `packages/cli/src/report-terminal.js` · `renderTerminal`

### meetstream-ai/claude-plugin — descartar

- Código: 554 arquivos, 110 KB; linguagens: py 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas ideias de processo: geração de referências a partir de OpenAPI com hash versionado e um lint de texto para skills/docs (ecoa os itens 28.8/37.12 e o detector de simulação do F13.5). Nenhum mecanismo de código aproveitável.
- Já no plano: não

✓ Valida que as descrições dos skills contêm frases obrigatórias por regex, sem lógica de produto — `evals/check_descriptions.py` · `MUST`
✓ Gera builds por marketplace (Claude, Cursor, Antigravity etc.) a partir de um único diretório de skills, só com a biblioteca padrão do Python — `scripts/build_stores.py` · `copy_skills`
✓ Gera um relatório de cobertura que cruza operações do OpenAPI, rotas de guia e páginas de docs com o skill responsável — `scripts/check_coverage.py` · `build_report`
✓ Gera referências Markdown dos endpoints da API a partir de openapi.json e llms.txt — `scripts/gen_references.py` · `gen_endpoints`
✓ Lint de texto que reprova frases proibidas (afirmações sobre Zoom, pedir chave no chat, Bearer em REST, preços fora de prices.json) — `scripts/lint_text.py` · `lint_file`
✓ Divide referências Markdown grandes em partes abaixo de ~18 KB porque alguns harnesses ignoram arquivos maiores — `scripts/split_md.py` · `split`
✓ Sincroniza fontes versionadas (spec OpenAPI, llms.txt, lista de ferramentas MCP) com hash SHA-256 e verificação noturna de mudança de páginas — `scripts/sync_sources.py` · `check_pages`

### menloresearch/llama.cpp — descartar

- Código: 3389 arquivos, 119 KB; linguagens: cpp 524 arq., svelte 300 arq., ts 291 arq., h 255 arq., py 139 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada para assimilar como código: o zylos consomiria llama.cpp apenas como provedor local via endpoint OpenAI-compatível (já previsto em 28.5/28.6). O modo roteador e o parser de tool calls são inspiração conceitual, não reaproveitável em Rust.
- Já no plano: 28.5, 28.6 (provedores locais, incluir llama-server); 37.10 (formato garantido por esquema) já cobre a ideia de saída restrita sem precisar do motor

✓ Servidor HTTP com rotas OpenAI/Anthropic, modo roteador que faz proxy de múltiplas instâncias de modelo sem carregar modelo próprio — `tools/server/server.cpp` · `llama_server`
✓ Runtime Jinja próprio em C++ para renderizar templates de chat (AST com statements e expressões) — `common/jinja/runtime.h` · `statement`
✓ Cache de modelos do Hugging Face com download e verificação — `common/hf-cache.cpp` · `hf-cache`
✓ Parser de JSON Schema para gramática de saída restrita (constrained generation) — `common/json-schema-to-grammar.cpp` · `json-schema-to-grammar`
✓ Orquestração de decodificação especulativa — `common/speculative.cpp` · `speculative`
✓ Parser PEG para tool calls de modelos de chat — `common/peg-parser.cpp` · `peg-parser`
✓ Controle de orçamento de raciocínio (reasoning budget) — `common/reasoning-budget.cpp` · `reasoning-budget`
✓ CI que compila e testa em dezenas de backends (CUDA, ROCm, SYCL, Vulkan, Metal) — `ci/run.sh` · `gg_run_ctest_release`

### microsoft/lora — descartar

- Código: 1189 arquivos, 15 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa LoRA como subclasses de camadas PyTorch (Embedding, Linear, MergedLinear, ConvLoRA) com parâmetros lora_A/lora_B e merge/unmerge dos pesos — `loralib/layers.py` · `MergedLinear`
✓ Controla merge de pesos via transposição de lora_B @ lora_A escalada por lora_alpha/r nos modos train/eval — `loralib/layers.py` · `LoRALayer`
✓ Congela pesos pré-treinados e expõe apenas os parâmetros LoRA como treináveis — `loralib/layers.py` · `Embedding`
✓ Utilitário que marca só parâmetros com 'lora_' no nome como treináveis, com opções de bias none/all/lora_only — `loralib/utils.py` · `mark_only_lora_as_trainable`
✓ Exporta um state_dict contendo apenas os tensores LoRA (com variantes de bias) — `loralib/utils.py` · `lora_state_dict`
✓ Pacote publicado como loralib 0.1.2, PyTorch >= 3.6, sem qualquer código de inferência de agentes ou gateway — `setup.py` · `loralib`
✗ Exemplos de fine-tuning de GPT-2 para NLG e scripts de tarefas GLUE (DeBERTa) que dependem do ecossistema HuggingFace/DeepSpeed, fora do escopo do zylos — `examples/NLG/src/gpt2_ft.py` · `gpt2_ft`

### microsoft/minference — descartar

- Código: 322 arquivos, 37 KB; linguagens: py 169 arq., sh 35 arq., js 1 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote Python que acelera pré-filling de LLMs com atenção esparsa dinâmica via extensão CUDA compilada em setup.py — `setup.py` · `CUDAExtension`
✓ Ponto de entrada exporta patch de atenção e kernels esparso (vertical-slash, block-sparse, streaming) — `minference/__init__.py` · `MInference`
✓ Kernel C++/CUDA que converte índices vertical/slash para a máscara esparsa de atenção — `csrc/kernels.cpp` · `convert_vertical_slash_indexes`
✓ Patch de modelos HF (Llama/Qwen) para decodificação com KV cache esparsificado (LeanK) — `LeanK/leank/patch/llama.py` · `full_attn_forward_llama`
✓ Integra com vLLM/TRT-LLM/sglang como servidor de inferência para benchmarks RULER — `LeanK/eval/RULER/run.sh` · `serve_vllm`
✓ Treino de fatores de esparsificação por destilação com FSDP2 e NCCL — `LeanK/train.py` · `apply_fsdp`
✓ Configurações JSON de padrões de atenção pré-calculados por modelo (Llama, Qwen, Phi, Yi) — `minference/configs/model2path.py` · `get_support_models`
✓ Ops de atenção alternativa em Triton (MoBA, xattention, Quest, SnapKV, PyramidKV) — `minference/modules/xattention.py` · `xattention`

### microsoft/sammo — descartar

- Código: 84 arquivos, 62 KB; linguagens: py 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de componentes de prompt em Python com geração assíncrona via runner, não um gateway nem agente — `sammo/components.py` · `GenerateText`
✓ Tabela de dados tabular (inputs/outputs) para pipelines de prompt, com hash persistente — `sammo/data.py` · `DataTable`
✓ Árvore de resultados com pais e rastro de operadores, visualizável em grafo — `sammo/base.py` · `LLMResult`
✓ Controle de concorrência por minibatch com agendador de jobs e prioridade — `sammo/components.py` · `Minibatch`
✓ Barras de progresso compactas em terminal para lote — `sammo/compactbars.py` · `CompactProgressBars`
✓ Throttler próprio para limitar chamadas ao LLM — `sammo/throttler.py` · `throttler`
✓ Store de resultados de execuções para reuso/cache de chamadas — `sammo/store.py` · `store`
✗ Módulo de busca/otimização de instruções sobre espaço de componentes simbólicos (pyglove) — `sammo/search_op.py` · `search_op`

### microsoft/taskmatrix — descartar

- Código: 36 arquivos, 92 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Flask com rotas que geram, estendem e executam workflows de SOP via POST — `LowCodeLLM/src/app.py` · `get_workflow`
✓ Converte o texto do SOP gerado pelo LLM em JSON com stepId, stepName, stepDescription e jumpLogic usando regex — `LowCodeLLM/src/planningLLM.py` · `planningLLM`
✓ Serializa o workflow JSON de volta em texto de SOP com lógica de salto condicional — `LowCodeLLM/src/lowCodeLLM.py` · `lowCodeLLM`
✓ LLM executor que segue a SOP sem revelá-la ao humano, montando mensagens de sistema e histórico — `LowCodeLLM/src/executingLLM.py` · `executingLLM`
✓ Wrapper da API OpenAI com suporte a Azure e modelo fixo gpt-3.5-turbo — `LowCodeLLM/src/openAIWrapper.py` · `OpenAIWrapper`
✓ Agente de chat visual monolítico que registra dezenas de ferramentas de imagem em LangChain (Text2Image, InstructPix2Pix etc.) — `visual_chatgpt.py` · `InstructPix2Pix`

### millix19/dbsa — descartar

- Código: 62 arquivos, 46 KB; linguagens: py 11 arq., sh 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Define classe base de acesso a datasets de classificação que carrega do HuggingFace, renomeia colunas, mapeia rótulos e monta prompts com prefixos x/y — `datasets_loader.py` · `ClassificationDatasetAccess`
✓ Cria máscara de atenção em blocos fixos com condição causal via FlexAttention do PyTorch — `encoding_utils.py` · `make_flex_fixed_block_mask`
✓ Gera máscara streaming estilo janela deslizante com sink tokens para LLMs — `encoding_utils.py` · `make_flex_streaming_mask`
✓ Constrói máscara de blocos custom permitindo blocos âncora, blocos anteriores e mesmo bloco, com padding para múltiplo de 128 — `encoding_utils.py` · `make_flex_custom_block_mask`
✓ Específica dataset de intents bancárias com mapeamento de rótulos normalizando underscores — `datasets_loader.py` · `BANKING77`
✓ Scripts de ablação SLURM que variam seleção de blocos BM25, blocos de atenção anteriores e sink blocks no run_evaluation.py — `exp-abl-attn.sh` · `run_evaluation.py`
✗ Notebooks de análise e consolidação de resultados de experimentos, sem código de produto — `scripts/collate.ipynb` · `collate.ipynb`

### ml-explore/mlx — descartar

- Código: 1003 arquivos, 27 KB; linguagens: h 260 arq., cpp 203 arq., py 80 arq., sh 4 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o plano cobre provedores locais via F28 e embeddings ONNX em 22.1, mas nada requer um runtime de tensores próprio; usar Ollama/llama.cpp/serviço externo já atende)

✓ Framework de arrays com avaliação lazy e backends CPU/Metal/CUDA, não um servidor ou agente — `mlx/array.cpp` · `mlx::core`
✓ API de gerenciamento de memória de tensores (limite, cache, wired limit) que não se aplica a agentes — `mlx/memory.h` · `set_memory_limit`
✓ Alocador de buffers de GPU/host com rastreio em debug — `mlx/allocator.h` · `Allocator`
✓ Kernel SIMD próprio para GEMM em CPU (Apple Accelerate/NEON) — `mlx/backend/cpu/gemms/simd_gemm.h` · `simd_gemm`
✓ Ligação Python via nanobind expondo apenas métricas de memória de tensores — `python/src/memory.cpp` · `init_memory`
✓ Build empacota wheels separadas de backend (mlx-metal, mlx-cuda) — ecossistema Python, não Rust — `setup.py` · `CMakeBuild`
✗ Compilador JIT para grafos compilados no backend CPU — `mlx/backend/cpu/jit_compiler.h` · `jit_compiler`

### ml-explore/mlx-lm — descartar

- Código: 774 arquivos, 141 KB; linguagens: py 691 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é código Python atrelado ao MLX (Apple silicon) e o zylos já planeja provedores locais (Ollama, llama.cpp, vLLM) na F28A. O único paralelo conceitual é o engine de geração concorrente, mas o zylos não implementa inferência própria.
- Já no plano: 28.5, 28.6 (F28A, provedores locais)

✓ CLI com subcomandos de inferência, treino LoRA, quantização e servidor — `mlx_lm/cli.py` · `main`
✓ Servidor HTTP em Python com suporte a tool calling via parsers configuráveis — `mlx_lm/server.py` · `ToolCallFormatter`
✓ Servidor experimental v2 que expõe APIs OpenAI e Anthropic sobre um motor async — `mlx_lm/server_v2/cli.py` · `_run_server`
✓ Motor de geração concorrente com fila de comandos entre threads e cancelamento por handle — `mlx_lm/server_v2/engine/core.py` · `Engine`
✓ Cache LRU de prompts e geração em lote — `mlx_lm/models/cache.py` · `LRUPromptCache`
✓ Centenas de implementações de arquiteturas de modelo específicas para MLX — `mlx_lm/models/deepseek_v3/model.py` · `Model`
✓ Benchmark de servidor com métricas de TTFT e tokens/s — `benchmarks/server_benchmark.py` · `run_benchmark`

### mnhlt/websearch-mcp — descartar

- Código: 13 arquivos, 9 KB; linguagens: ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — o zylos já tem servidor MCP completo (F27A) e ferramentas HTTP próprias; este repo é um cliente de uma API de busca externa, sem mecanismo reaproveitável. Se um dia o zylos quiser uma ferramenta de busca web, bastaria apontar `http.requisitar` (28.7) a qualquer API de busca.
- Já no plano: não (coberto implicitamente por 27.1–27.5 servidor MCP e 28.7 http.requisitar)

✓ Servidor MCP com transporte stdio que expõe uma única ferramenta `web_search` via SDK oficial — `src/index.ts` · `McpServer`
✓ A ferramenta web_search aceita query, numResults, language, region, filtros de domínios e resultType validados com zod — `src/index.ts` · `web_search`
✓ Toda a busca real é delegada a uma API externa via POST ${API_URL}/crawl com axios; o código não implementa crawler nem busca — `src/index.ts` · `CrawlRequest`
✓ Configuração por variáveis de ambiente API_URL e MAX_SEARCH_RESULT com padrão http://localhost:3001 — `src/index.ts` · `API_URL`
✓ Tratamento de erro que detecta AxiosError e devolve conteúdo isError ao cliente MCP — `src/index.ts` · `isAxiosError`
✓ Cliente de teste manual que sobe o servidor como filho, fala JSON-RPC 2.0 (call_tool) por stdin/stdout e formata resultados — `src/test-client.ts` · `MCPMessage`
✓ Deploy empacotado via Docker/docker-compose/Smithery, sem lógica adicional relevante — `docker-compose.yml` · `services`

### modelcontextprotocol/modelcontextprotocol — descartar

- Código: 1071 arquivos, 30 KB; linguagens: ts 31 arq., mjs 3 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código. Como referência normativa, o spec já é indiretamente coberto pelo item 27.1 (núcleo MCP compartilhado); o JSON Schema dos protocolos (schema/<versão>/schema.json) poderia servir para validar conformidade dos zylos-mcp-servidor/cliente nos testes do 27.28, mas isso é consulta de documentação, não garimpo de código.
- Já no plano: F27 (27.1–27.28: servidor MCP completo, cliente MCP 37.16, conformidade e testes 27.28)

✓ Script de automação do ciclo de vida das SEPs (detecção, transições, pings de mantenedores, webhook Discord) — governança do spec, não código de protocolo — `tools/sep-automation/src/index.ts` · `SEPProcessor`
✓ Geração e verificação de JSON Schema de cada versão do protocolo (2024-11-05 a draft) via typescript-json-schema — `scripts/generate-schemas.ts` · `generateSchema`
✓ Conversão de issues de SEP em arquivos Markdown no formato seps/ — `migrate_seps.js` · `migrateSEPs`
✓ Checagem de comentários JS em blocos ESM de MDX para o parser do Mintlify — `scripts/check-mdx-comments.ts` · `main`
✓ Plugin TypeDoc que renderiza a página de referência de schemas do spec — `typedoc.plugin.mjs` · `renderReflection`
✓ Sincronização da documentação do registry por git subtree — `scripts/pull-registry-docs.sh` · `REGISTRY_REPO_PATH`
✓ A maior parte do repositório é documentação versionada do protocolo (docs/docs/2024-11-05 até draft, blog, SEPs), sem biblioteca consumível — `docs/docs/2025-06-18/learn/architecture.mdx` · `docs`

### morphllm/opencode-morph-plugin — descartar

- Código: 19 arquivos, 67 KB; linguagens: ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é JavaScript dependente do host OpenCode e de um serviço em nuvem (Morph) pago. A única lição transferível — compactação de contexto com bloco congelado por sessão para estabilidade de cache de prompt — já está coberta pelos itens 37.6 e 35.8 do plano, que devem ser feitos em Rust nativo.
- Já no plano: 37.6 (/contexto e /compactar com compactação ociosa) e 35.8 (contexto em 3 camadas)

✓ Registra ferramentas do Morph (fast apply, WarpGrep, compact) no OpenCode via plugin, com clientes do SDK @morphllm/morphsdk apontando para api.morphllm.com — `index.ts` · `initMorphClients`
✓ Compacta o histórico de mensagens quando o contexto estimado atinge fração da janela do modelo (padrão 0.7), controlado por variáveis de ambiente — `index.ts` · `COMPACT_CONTEXT_THRESHOLD`
✓ Mantém estado de compactação congelado por sessão num mapa, para não vazar o bloco compactado do pai para subagentes e preservar estabilidade do cache de prompt — `index.ts` · `compactionStateBySession`
✓ Muta o array de mensagens in place com splice porque o hook experimental.chat.messages.transform do OpenCode ignora o valor de retorno — `index.ts` · `replaceMessages`
✓ Serializa partes de mensagem para a compactação, descartando reasoning e truncando entrada/saída de ferramentas — `index.ts` · `serializePart`
✓ Adaptador que roda plugins V1 na API de plugin V2 do OpenCode, convertendo ferramentas e hooks; compactação fica indisponível no V2 (hooks não portados) — `v2.ts` · `adaptV1Plugin`
✓ Ponto de entrada único exportado para os hosts OpenCode V1 e V2 — `server.ts` · `adaptV1Plugin`
✓ Bloqueia a ferramenta de edição para agentes somente leitura (plan, explore) por padrão, com override por env — `index.ts` · `READONLY_AGENTS`

### mrthames/lean-pm-skills — descartar

- Código: 39 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 39 arquivos, todos Markdown/JSON/HTML, sem bytes de código em nenhuma linguagem — `README.md` · `lean-pm-skills`
✓ Conteúdo são 'skills' em SKILL.md, formato de plugins do Claude (instruções em texto, não código) — `skills/prd-writing/SKILL.md` · `SKILL.md`
✓ Toda a árvore é de skills de PM (roadmap, OKR, pricing), sem Rust, scripts ou fonte algum — `skills/roadmap-planning/SKILL.md` · `SKILL.md`
✓ Sem arquivo de licença no repositório — `CHANGELOG.md` · `CHANGELOG.md`
✗ Manifesto de plugin do Claude Code marketplace, apenas metadados de distribuição de prompts — `.claude-plugin/plugin.json` · `plugin.json`
✗ Arquivo de regras para o Cursor, também só documentação de fluxo de trabalho — `.cursor/rules/product-manager-guidelines.mdc` · `product-manager-guidelines.mdc`

### msishariful/claude-token-inspector — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill de inspeção de contexto que é documentação pura, sem implementação associada na árvore — `skills/inspect-context/SKILL.md` · `inspect-context`
✓ Skill de previsão de tokens só em Markdown, sem lógica — `skills/token-forecast/SKILL.md` · `token-forecast`
✓ Skill de poda de histórico só em Markdown — `skills/history-trim/SKILL.md` · `history-trim`
✓ Skill de auditoria de MCP só em Markdown, sem código de cliente/servidor MCP — `skills/mcp-audit/SKILL.md` · `mcp-audit`
✗ Árvore lista apenas 12 arquivos, todos .json/.md, com zero bytes de código em qualquer linguagem — `README.md` · `README.md`
✗ Repositório é um plugin do Claude Code com manifestos de marketplace e plugin, não uma biblioteca ou ferramenta executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT declarada no arquivo de licença, único conteúdo além de docs — `LICENSE` · `LICENSE`

### mstroievus/playwright-aqa-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore só contém manifestos JSON de plugin/marketplace e arquivos Markdown (README, SKILL.md, referências); nenhum arquivo de código. — `README.md` · `playwright-aqa-plugin`
✗ Não há arquivos de código e os bytes de código por linguagem são 'nenhuma' no resumo. — `.claude-plugin/marketplace.json` · `marketplace`
✗ O plugin se organiza como skill de Claude com SKILL.md e referências em Markdown (api-testing, cli-commands, patterns), não como biblioteca executável. — `playwright-aqa/skills/playwright-aqa/SKILL.md` · `SKILL.md`
✗ Sem arquivo de licença no repositório. — `.claude-plugin/marketplace.json` · `marketplace`

### mtthwmllr/skill-safety-auditor-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F32.9 e 35.4 já cobrem integridade de plugins/skills (SHA-256, OSV, assinatura Ed25519) com implementação real no plano

✓ Árvore contém apenas SKILL.md, JSON de marketplace e workflows, nenhum arquivo de código executável — `plugins/skill-safety-auditor/skills/skill-safety-auditor/SKILL.md` · `skill-safety-auditor`
✓ O resumo declara 9 arquivos com 0 KB e 'Linguagens (bytes de código): nenhuma' — `README.md` · `skill-safety-auditor`
✓ Lista de verificações apenas documental, sem lógica que as execute — `plugins/skill-safety-auditor/skills/skill-safety-auditor/references/CHECKS.md` · `CHECKS`
✗ Auditoria de segurança definida só como documento de referência em Markdown, sem implementação — `plugins/skill-safety-auditor/skills/skill-safety-auditor/references/security-checks.md` · `security-checks`
✗ Formato de relatório especificado só como texto, sem gerador de relatório — `plugins/skill-safety-auditor/skills/skill-safety-auditor/references/report-format.md` · `report-format`
✗ Workflow de publicação no marketplace é o único YAML automatizado, não audita nada — `.github/workflows/tessl-publish.yml` · `tessl-publish`
✗ Metadados de plugin sem nenhum binário, script ou código associado — `plugins/skill-safety-auditor/.claude-plugin/plugin.json` · `plugin.json`

### neo23x0/yargen — descartar

- Código: 10 arquivos, 107 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: LICENSE: yarGen - Yara Rule Generator, Copyright (c) 2015, Florian Roth All rights reserved. (modelo: Licença proprietária estilo BSD/All rights reserved do yarGen (Copyright (c) 2015, todos os direitos reservados))
- Serve ao zylos: nada
- Já no plano: não

✓ Gera regras YARA extraindo strings de amostras de malware com estatísticas de ocorrência por arquivo — `yarGen.py` · `parse_sample_dir`
✓ Compara amostras contra corpora de strings/opcodes 'bons' baixados de releases do GitHub para filtrar strings — `yarGen.py` · `parse_good_dir`
✓ Extrai strings ASCII e UTF-16LE de binários via expressões regulares sobre bytes — `yarGen.py` · `extract_strings`
✓ Extrai opcodes da seção .text de PE usando a biblioteca lief — `yarGen.py` · `extract_opcodes`
✓ Obtém imphash e exports de arquivos PE para uso nas regras — `yarGen.py` · `get_pe_info`
✓ Inclui comentário fixo para refinar regra via LLM escolhendo as 20 strings mais suspeitas — `yarGen.py` · `AI_COMMENT`
✓ Ferramenta auxiliar que gera assinaturas binárias por posição de byte com mapa de calor — `tools/byte-mapper.py` · `visiualizeStats`
✓ Script de empacotamento de release que copia yarGen.py e 3rdparty para tarball — `prepare-release.sh` · `RELDIR`

### nexusbuildsai/claude-time — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é um plugin de marketplace do Claude Code, não uma biblioteca ou ferramenta em Rust — `.claude-plugin/marketplace.json` · `marketplace`
✓ Ganchos declarados só como configuração JSON do Claude Code (hooks), sem implementação própria no repositório — `hooks/hooks.json` · `hooks`
✓ Zero bytes de código em qualquer linguagem (0 KB), confirmando que não há implementação a avaliar — `README.md` · `claude-time`
✓ Licença MIT nos termos padrão — `LICENSE` · `MIT`
✗ Registro de plugin do Claude Code com manifesto próprio, sem código executável — `.claude-plugin/plugin.json` · `plugin`
✗ Política de privacidade presente, típica de plugin de rastreamento de tempo, mas sem lógica associada — `PRIVACY.md` · `não_há_símbolo_de_código`

### nickmerrett/personality — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com apenas 2 arquivos e 0 KB, sem linguagens de código detectadas — `README.md` · `README.md`
✗ Arquivo de skill/documento sem implementação executável — `SKILL.md` · `SKILL.md`
✗ Nenhum trecho de código central encontrado na análise — `README.md` · `README.md`
✗ Ausência de arquivo de licença — `README.md` · `README.md`
✗ Sem crate, fonte Rust ou manifest de build no repositório — `SKILL.md` · `SKILL.md`

### nielsrogge/transformers-tutorials — descartar

- Código: 205 arquivos, 10 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único script Python real converte o dataset Balloon de anotações VIA em formato COCO/imagefolder do Hugging Face, com upload opcional ao Hub — `YOLOS/create_balloon_hf_dataset.py` · `create_dataset`
✓ O script converte polígonos VIA para bounding boxes COCO calculando área com fórmula do Shoelace — `YOLOS/create_balloon_hf_dataset.py` · `polygon_area`
✓ Valida o dataset gerado carregando com load_dataset('imagefolder') e contando exemplos por split — `YOLOS/create_balloon_hf_dataset.py` · `validate_dataset`
✓ O restante do repositório são ~200 notebooks .ipynb de tutorial organizados por modelo (BERT, DETR, LayoutLM, SAM etc.), sem código empacotado — `BERT/Custom_Named_Entity_Recognition_with_BERT.ipynb` · `Custom_Named_Entity_Recognition_with_BERT`
✓ Notebooks cobrem inferência e fine-tuning de modelos multimodais, não gateways, agentes ou orquestração — `Donut/DocVQA/Batched_generation_with_Donut.ipynb` · `Batched_generation_with_Donut`
✗ Configuração de projeto Python via uv/pyproject, não crate Rust reutilizável — `pyproject.toml` · `pyproject`

### nilbuild/developer-roadmap — descartar

- Código: 11480 arquivos, 21 KB; linguagens: ts 8 arq., cjs 1 arq.; licença detectada: license: Everything including text and images in this project are protected by the copyright laws. You are allowed to use this ma (modelo: Licença restritiva proprietária: 'Everything including text and images in this project are protected by the copyright laws' — uso permitido apenas para propósito pessoal/não comercial, sem reuso de código ou conteúdo)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Node que sincroniza conteúdo dos roadmaps com a API do roadmap.sh via fetch, para manter o repositório espelhando o site — `scripts/sync-content-to-repo.ts` · `fetchRoadmapJson`
✓ Script que envia tópicos de volta ao banco de dados do roadmap.sh via POST, parseando Markdown para extrair links de recursos — `scripts/sync-repo-to-database.ts` · `syncContentToDatabase`
✓ Script de limpeza de arquivos órfãos de conteúdo, comparando os .md do diretório com os nodes do JSON oficial e renomeando/apagando — `scripts/cleanup-orphaned-content.ts` · `cleanupRoadmap`
✓ Biblioteca trivial de renderização Markdown para HTML com substituição de variáveis via MarkdownIt — `scripts/lib/markdown.ts` · `markdownToHtml`
✓ Definição apenas de tipos TypeScript do documento de roadmap (nodes, edges, seo), sem lógica de runtime — `scripts/lib/official-roadmap.ts` · `OfficialRoadmapNode`
✓ Função utilitária de slugify com regex simples, única lógica reutilizável do repositório — `scripts/lib/slugger.ts` · `slugify`
✓ O CI é apenas automação editorial do site (custos AWS, cache CloudFront, labels de issues), nada de build/testes de agentes — `.github/workflows/sync-content-to-repo.yml` · `sync-content-to-repo`
✗ O núcleo do repositório são arquivos Markdown de conteúdo educacional sobre agentes de IA (roadmap ai-agents), não código executável — `roadmaps/ai-agents/content/[e-mail removido]` · `agent-loop`

### nokia-applied-research/anyjev — descartar

- Código: 118 arquivos, 61 KB; linguagens: py 29 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python, focado em benchmark de calibração de logits, não em inferência de agentes. A ideia de conselho/confiança calibrada já é coberta de outra forma pelos itens 34.11 (conselho multiprovedor com quórum) e 34.22 (modelo forte planeja, barato executa).
- Já no plano: não

✓ Pipeline Decider que transforma um LLM causal em modelo de decisão com níveis de calibração raw e L0, usando marginalização por permutação cíclica e correção de prior sem rótulos — `anyjev/decider.py` · `Decider`
✓ Especificação tipada de perguntas com três primitivas (choice/score/noul), chave estável por SHA-256 para artefatos de calibração — `anyjev/question.py` · `Question`
✓ Construção de prompts por permutação e mapeamento de rótulos para tokens únicos, recusando rótulos multi-token ou colisões — `anyjev/readout.py` · `resolve_labels`
✓ Resultados carregam nível de calibração e permitem exigir nível mínimo (LevelError se decisão raw onde L0 é exigido) — `anyjev/result.py` · `require_level`
✓ Backends plugáveis para HuggingFace, llama.cpp, vLLM e SGLang mais um backend fake para testes — `anyjev/backends/base.py` · `score_shared`
✓ Modelo Tacit auto-destilado com escalada adaptativa para raciocínio e teto de participação de CoT, exposto via gateway HTTP em frente a vLLM — `anyjev/serve.py` · `make_server`
✓ Demo Gradio que mostra o viés de posição: logits brutos invertem com ordem das opções, AnyJev L0 não — `space/app.py` · `on_gpu`
✓ Correção de prior contextual com probes content-free para debiasing zero-rótulo — `anyjev/calibrate/contextual.py` · `batch_prior`

### not-diamond/awesome-ai-model-routing — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com apenas 3 arquivos, todos documentação/licença, sem nenhum byte de código em qualquer linguagem — `README.md` · `(nenhum símbolo de código no arquivo)`
✗ O trecho de código retorna vazio: 'nenhum arquivo de código encontrado' na análise dos arquivos centrais — `README.md` · `(vazio)`
✗ Licença do projeto é Apache-2.0 — `LICENSE` · `Apache-2.0`
✗ Único conteúdo adicional é diretriz de contribuição, típico de lista curada — `CONTRIBUTING.md` · `(vazio)`

### nwithan8/unraid_templates — descartar

- Código: 1014 arquivos, 21 KB; linguagens: sh 5 arq., py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador em Python de templates XML do Unraid que confere formato do WebUI, portas e variáveis de ambiente — `automation/template_validation/validate_app_config.py` · `validate_template_file`
✓ Monitor de mudanças upstream que clona repositórios Git, detecta commits novos em arquivos e envia notificação via ntfy — `automation/change_monitoring/check_git_changes.py` · `AppDetails`
✓ Script que verifica se um template já existe na loja Community Apps raspando HTML com BeautifulSoup — `scripts/template_already_exists.py` · `check_template_exists`
✓ Script shell que copia templates via scp para o diretório dockerMan do Unraid — `scripts/copy_to_unraid.sh` · `TEMPLATE_PATH`
✓ Script que preenche ícones faltantes com um placeholder PNG — `scripts/populate_missing_icons.sh` · `TEMP_ICON`
✓ Script que baixa ícone SVG do Font Awesome e converte para PNG com cairosvg — `scripts/font_awesome_icon.sh` · `TMP_FILE`
✓ Script que compara ícones contra placeholder usando ImageMagick — `scripts/check_placeholder_icons.sh` · `PLACEHOLDER_IMAGE_SIZE_BYTES`
✗ Maior parte do repositório é imagens PNG de ícones e templates XML; sem código de modelo, gateway ou agente — `images/placeholder-icon.png` · `placeholder-icon`

### obie/ruby_decision_model — descartar

- Código: 41 arquivos, 22 KB; linguagens: rb 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Ruby, e o gateway de provedores, retry e erros do zylos já existem e seguem evoluindo nas fases de provedores. A ideia de 'perguntas de decisão tipadas' (choice/score com critérios) poderia inspirar levemente pedidos estruturados ao modelo, mas o item 37.10 (resposta com esquema JSON garantido) já cobre isso de forma mais geral.
- Já no plano: 37.10, 28.1–28.6, F13 (não cobre mais que o plano)

✓ Cliente HTTP único que envia estado e perguntas ao provedor e valida respostas tipadas — `lib/ruby_decision_model/client.rb` · `Client`
✓ Construtores puros de perguntas tipadas (noul, choice com 1..255 critérios, score com 2..10) — `lib/ruby_decision_model/questions.rb` · `Questions`
✓ Registro de 7 provedores com resolução por variável de ambiente e prioridade — `lib/ruby_decision_model/providers.rb` · `REGISTRY`
✓ Respostas tipadas com probabilidades, confiança e legenda — `lib/ruby_decision_model/answers.rb` · `Choice`
✓ Política de retry com backoff, orçamento de tempo total e respeitando Retry-After — `lib/ruby_decision_model/client.rb` · `perform_with_retry`
✓ Hierarquia de erros por status HTTP (401, 413, 422, 429, 529) e MissingAnswers com ids ausentes/recusados — `lib/ruby_decision_model/errors.rb` · `MissingAnswers`
✓ Helpers de data URL base64 para imagens, áudio e vídeo embutidos — `lib/ruby_decision_model/media.rb` · `Media`

### obra/superpowers-lab — descartar

- Código: 15 arquivos, 16 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial; no máximo a ideia de skills com scripts auxiliares (detectar funções duplicadas, wrapper de comandos interativos) como inspiração para o F37.12, mas sem mecanismo concreto a portar.
- Já no plano: F37.12 (skills completas) cobre o formato; nada além

✓ Skill de duplicatas extrai catálogo de funções TS/JS via ripgrep+jq para detecção por LLM, não é uma ferramenta de código — `skills/finding-duplicate-functions/scripts/extract-functions.sh` · `extract_functions`
✓ O processamento do JSON do ripgrep é feito em jq dentro do mesmo script, montando catálogo com file/name/line/exportType — `skills/finding-duplicate-functions/scripts/extract-functions.sh` · `process_output`
✓ Script auxiliar apenas divide o catálogo por categoria em arquivos JSON com 3+ funções para análise por LLM — `skills/finding-duplicate-functions/scripts/prepare-category-analysis.sh` · `usage`
✓ Relatório de duplicatas é só formatação Markdown de saída do modelo (HIGH/MEDIUM/LOW), sem lógica própria de análise — `skills/finding-duplicate-functions/scripts/generate-report.sh` · `usage`
✗ Wrapper tmux oferecido como skill para comandos interativos (start/send/capture/stop/list) em bash puro — `skills/using-tmux-for-interactive-commands/tmux-wrapper.sh` · `tmux-wrapper`
✗ Repositório não tem nenhum crate/struct/função Rust: só 15 arquivos, 4 .sh, JSON de manifesto e documentos — `skills/mcp-cli/SKILL.md` · `SKILL.md`

### oevortex/ddg_search — descartar

- Código: 34 arquivos, 17314 KB; linguagens: js 10 arq., cjs 1 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (busca web e ferramentas HTTP já em F28.7/F34.6; servidor MCP em 27A-27.4; cliente MCP completo em 37.16 — nada deste repo é necessário)

✓ Cria servidor MCP com transporte stdio e roteamento de três ferramentas (web-search, iask-search, monica-search) via setRequestHandler — `src/index.js` · `createServer`
✓ Faz scraping do HTML do DuckDuckGo com axios+cheerio, extrai URL direta dos redirects /l/ (uddg) e de anúncios /y.js, com cache de 5 minutos — `src/utils/search.js` · `searchDuckDuckGo`
✓ Ferramenta unificada web-search com inputSchema JSON (mode web/ai, backend iask/monica, numResults 1-20) e annotations readOnlyHint — `src/tools/searchTool.js` · `searchToolHandler`
✓ Conecta ao iask.ai via WebSocket Phoenix LiveView (phx_join, CSRF token, cookie jar) para obter respostas de IA e converte HTML em Markdown — `src/utils/search_iask.js` · `searchIAsk`
✓ Cliente que consome endpoint privado da Monica (monica.so/api/search_v1/search) com headers forjados de navegador e parse de stream SSE — `src/utils/search_monica.js` · `MonicaClient`
✓ Rotação de user agents aleatórios para evadir detecção de scraping — `src/utils/user_agents.js` · `getRandomUserAgent`
✓ Modo detalhado busca conteúdo das páginas via r.jina.ai com Promise.race e timeout de 15s — `src/utils/search.js` · `getJinaAiUrl`

### ollama/ollama — descartar

- Código: 1776 arquivos, 125 KB; linguagens: go 634 arq., tsx 46 arq., h 43 arq., ts 37 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: o zylos não precisa de motor de inferência próprio (F28A já integra Ollama/vLLM/llama.cpp como provedores externos). No máximo a ideia de expor embeddings/status do provedor, já coberta pela descoberta automática (28.5) e capacidades de modelo (28.3).
- Já no plano: F28A (28.1-28.6), e analogias de desktop/daemon em F19/F20; nada do núcleo de inferência

✓ CLI em Go que cria modelos a partir de Modelfile/safetensors via API, com parser próprio de Modelfile — `cmd/cmd.go` · `CreateHandler`
✓ Camada de servidor LLM que lança subprocesso llama-server, valida contexto contra o treinado e define interface de runner (Completion, Chat, Embedding, Tokenize) — `llm/server.go` · `NewLlamaServer`
✓ Runner MLX embutido (C via cgo) que expõe servidor HTTP com /v1/completions, /v1/embeddings, /v1/tokenize e controle de memória/queue de admissão — `mlxrunner/server.go` · `Execute`
✓ App desktop nativo que gerencia processo `ollama serve` como filho, com restart loop, pidfile, log rotativo e esquema de URL ollama:// — `app/cmd/app/app.go` · `osRun`
✓ UI web (React SPA) embutida no binário via embed, servida com fallback para index.html de React Router — `app/ui/app.go` · `appHandler`
✓ Métricas de memória do MLX via cgo (ativa, cache, pico, wired limit do Metal) — `mlx/memory.go` · `ActiveMemory`
✗ Ferramentas de browser/web search do app desktop com política de URL — `app/tools/browser.go` · `NewRegistry`

### open-llm-vtuber/open-llm-vtuber — descartar

- Código: 253 arquivos, 63 KB; linguagens: py 125 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor FastAPI que monta rotas WebSocket de cliente, web tool e arquivos estáticos (Live2D, avatares, cache) — `src/open_llm_vtuber/server.py` · `WebSocketServer`
✓ Fábrica de agentes com quatro tipos (basic_memory_agent, mem0_agent, hume_ai_agent, letta_agent) escolhidos por configuração pydantic — `src/open_llm_vtuber/config_manager/agent.py` · `AgentConfig`
✓ Cliente MCP com detecção de JSON, registro de servidores, executor e gerenciador de ferramentas — `src/open_llm_vtuber/mcpp/tool_manager.py` · `ToolManager`
✓ Histórico de chat persistido em JSON por conf_uid com sanitização de caminho contra traversal — `src/open_llm_vtuber/chat_history_manager.py` · `_get_safe_history_path`
✓ Gerenciador de grupos de chat em memória que agrupa clientes WebSocket, com promoção de dono ao sair — `src/open_llm_vtuber/chat_group.py` · `ChatGroupManager`
✓ Conversas em grupo multiagente separadas da conversa única — `src/open_llm_vtuber/conversations/group_conversation.py` · `GroupConversation`
✓ Handler de requisição-resposta com asyncio.Event e timeout por (tipo, request_id) por cliente — `src/open_llm_vtuber/message_handler.py` · `MessageHandler`
✓ ~20 backends de TTS e ~7 de ASR atrás de interfaces com fábricas — `src/open_llm_vtuber/tts/tts_factory.py` · `TTSFactory`

### open-pencil/open-pencil — descartar

- Código: 11139 arquivos, 16 KB; linguagens: ts 4379 arq., vue 768 arq., rs 100 arq., js 15 arq., tsx 12 arq.; licença detectada: MIT (modelo: MIT (com LICENSES/Apache-2.0 no REUSE))
- Serve ao zylos: nada
- Já no plano: não

✓ A aplicação é um editor de design com roteamento de workspace, embeds e documentos de nuvem, não infraestrutura de inferência — `src/router.ts` · `createRouter`
✓ Entrada do app com portão de suporte e boot preguiçoso, focada em editor de página única — `src/main.ts` · `runSupportGate`
✓ Portal de nuvem com páginas de login, 2FA, OAuth authorize e pareamento de agente — `src/cloud/router.ts` · `createCloudPortalRouter`
✓ Janela separada de permissão do app desktop para responder pedidos de permissão de agentes — `src/permission/main.ts` · `PermissionView`
✓ Janela de apresentação sincronizada por BroadcastChannel — `src/presenter/main.ts` · `PresenterView`
✓ Painel de métricas interno servido sob Cloudflare Access — `src/metrics/main.ts` · `fetchMetricsSnapshot`
✓ Árvore tem arquivos host de agentes no desktop (mcp, acp, harness, jsonrpc), mas sem nenhum trecho de código desses arquivos; o projeto principal é o editor, não modelos/inferência — `desktop/src/host/mcp.rs` · `mod`

### openfunnel/openfunnel — descartar

- Código: 59 arquivos, 16 KB; linguagens: sh 23 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote npm cujo postinstall injeta orientações no CLAUDE.md do projeto-alvo, sem código Rust em lugar nenhum — `postinstall.js` · `injectIntoClaudeMd`
✓ Smoke test que empacota o npm, instala em repo descartável e verifica a injeção do bloco CLAUDE.md — `scripts/smoke-test-npm.sh` · `install_and_verify`
✓ Wrapper genérico de API que lê OPENFUNNEL_API_KEY/OPENFUNNEL_USER_ID de .env e faz curl contra api.openfunnel.dev — `skills/account-scoring/api.sh` · `api.sh`
✓ Signup que faz sign-up/verify por OTP e grava a chave em .env local — `skills/account-scoring/signup.sh` · `signup.sh`
✓ Skills repetidas com o mesmo wrapper para endpoints de enriquecimento/scoring (23 scripts sh, 1 js, 59 arquivos) — `skills/advanced-account-setup/api.sh` · `api.sh`
✗ Conhecimento de GTM é só Markdown arquivado (docs, não código) — `archive/knowledge/buying-windows.md` · `n/a`

### openhands/openhands — descartar

- Código: 3074 arquivos, 14 KB; linguagens: ts 809 arq., tsx 709 arq., mjs 63 arq., cjs 5 arq., py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é UI React/TS do OpenHands; o cockpit do zylos é Leptos/Rust e a governança, MCP, ACP e projetos já estão nas fases F14, F27 e F31
- Já no plano: F14 (governança), F23 (cockpit), F27 (MCP/ACP), F31 (projetos com coordenador) já cobrem tudo que este repositório toca

✓ Biblioteca de UI exportando componentes de conversa, chat, terminal e navegador para um 'agent-server', não lógica de agentes — `src/lib/index.ts` · `AgentServerUIRoot`
✓ Configuração i18n com react-i18next e detecção de idioma do navegador, 16 línguas incluindo pt — `src/i18n/index.ts` · `createAgentServerI18n`
✓ Sistema de temas de cor que injeta tag <style> e persiste no localStorage, puramente cosmético — `src/themes/color-theme/runtime.ts` · `applyColorTheme`
✓ Componentes de painel de navegador e snapshot para exibir ação do agente na interface — `src/components/browser/index.ts` · `BrowserPanel`
✓ Exportações de telas de configuração (LLM, MCP, segredos) como rotas React — `src/components/settings/index.ts` · `MCPSettingsScreen`
✓ Scripts Node de automação de verificação E2E do próprio produto (fixtures, controle de navegador, gravação de evidências) — `.agents/skills/verify-openhands/scripts/control-openhands.mjs` · `control-openhands`
✓ Tipos de extensão de canvas com manifesto e versão de API do host, para apps embutidos na UI — `src/lib/index.ts` · `CanvasExtensionHost`

### openmatch/gist-coco — descartar

- Código: 33 arquivos, 54 KB; linguagens: py 15 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Modelo que estende o T5 com gist tokens: subclasses do T5ForConditionalGeneration que concatenam embeddings de task_prompt/knowledge_prompt à entrada do encoder — `src/train/label_prompt_model.py` · `Label_prompt_T5ForConditionalGeneration`
✓ Treinamento de compressão de contexto por destilação com perda KL entre logits de aluno e professor — `src/train/model.py` · `SModel`
✓ Pipeline de treinamento multi-KL que congela o decoder e o modelo professor e inicializa soft prompts a partir de tokens especiais — `src/train/train_multi_KL.py` · `otherArguments`
✓ Trainer customizado com compute_loss e create_optimizer que congela parâmetros do decoder — `src/train/trainer.py` · `STrainer`
✓ Inferência de generalização que extrai os hidden states dos gist tokens (hidden[:, :prompt_k, :]) e gera respostas a partir deles — `src/inference/generalize/get_generalize_passage_data.py` · `MultiEncoderDataset`
✓ Collator que apenas repassa compression_input/label/data_type como listas brutas, sem tensores — `src/train/data_collator.py` · `QPCollator`
✓ Avaliação de métricas ROUGE para os experimentos — `src/inference/evaluate_metrics/rouge/rouge.py` · `rouge`

### llm-vtuber/open-llm-vtuber — indisponível

repositório inexistente ou privado

### meituan-longcat/longcat-v — indisponível

repositório inexistente ou privado

### microsoft/llmlingu — indisponível

repositório inexistente ou privado

### muratcankoylan/llm-as-judge-skills — indisponível

repositório inexistente ou privado
