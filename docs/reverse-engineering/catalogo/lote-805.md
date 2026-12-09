# Catálogo — lote 805

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 45 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [apodexai/agentcore](https://github.com/apodexai/agentcore) | garimpar | Kernel de agentes em Python (não Rust) bem construído e testado; o código não é portável direto, mas os mecanismos de taxonomia de falhas de stream LLM e escopo de execução valem como referência de design. |
| 2 | [apodexai/agentharness](https://github.com/apodexai/agentharness) | garimpar | Harness de agentes em Python real e funcional para benchmarks (Harbor), com laço ReAct, middleware/observadores e DAG runtime — código legítimo, mas em Python e coberto em grande parte pelo plano; vale garimpar padrões e mecânicas, não portar direto. |
| 3 | [apodexai/frontieragent](https://github.com/apodexai/frontieragent) | garimpar | Código Python real e denso (agente de terminal estilo Claude Code com TUI Textual, classificador de risco de comandos, sandbox bwrap/docker e benchmark com scorers), mas é tudo que o plano já cobre em Rust — vale só como referência de ideias, não como código reaproveitável. |
| 4 | [browser-use/browser-use](https://github.com/browser-use/browser-use) | garimpar | Código Python maduro de agente de navegador com mecanismos concretos e reaproveitáveis (árvore de acessibilidade com refs estáveis, detecção de mudança de página, REPL de código no lugar de chamadas por ferramenta) que reforçam itens já planejados, sem mecanismo novo que o plano não cubra. |
| 5 | [browser-use/workflow-use](https://github.com/browser-use/workflow-use) | garimpar | Código real de gravar fluxo no navegador e virar workflow determinístico executável, com 'healing' de passos quebrados; a gravação já é o 35.9, mas o auto-reparo de seletores quebrados não está no plano — só a ideia serve (AGPL impede reaproveitar código). |
| 6 | [anil-matcha/android-protips-location](https://github.com/anil-matcha/android-protips-location) | descartar | App Android Java de 2011 sobre geolocalização do Google Places, sem qualquer relação com agentes de IA, Rust ou o ecossistema do zylos. |
| 7 | [anil-matcha/balio](https://github.com/anil-matcha/balio) | descartar | Repositório é um projeto Unity 2D de plataforma (assets, animações, sons), sem nenhum código relevante a agentes de IA; nenhum arquivo de código central foi encontrado e bytes de código é nulo. |
| 8 | [anil-matcha/densenet](https://github.com/anil-matcha/densenet) | descartar | Não há código real: só um notebook e um README, sem nenhum arquivo de código-fonte, sem licença e nada relacionado a agentes de IA ou Rust. |
| 9 | [anil-matcha/facenet](https://github.com/anil-matcha/facenet) | descartar | Não há nenhum código: o repositório contém apenas um README.md, sem arquivos fonte, sem licença e sem linguagem de programação detectada. |
| 10 | [anil-matcha/flatgenie](https://github.com/anil-matcha/flatgenie) | descartar | Bot Django de 2017 para alugar apartamentos via Facebook Messenger/Dialogflow; nada de agentes, gateway de modelos ou infraestrutura reaproveitável, além de vazar chaves no código. |
| 11 | [anil-matcha/jarvis](https://github.com/anil-matcha/jarvis) | descartar | Tutorial trivial de reconhecimento de voz em Python (2 arquivos, ~1,5 KB), sem relação com Rust, agentes ou gateway; código é demo hard-coded sem licença. |
| 12 | [anil-matcha/lancemain](https://github.com/anil-matcha/lancemain) | descartar | Não é um projeto de agentes de IA: é um boilerplate Truffle/Ganache com contratos Solidity de exemplo (Metacoin), sem nenhum código de agente, gateway, CLI ou orquestração, e ainda contém um arquivo de swap de editor (.swp) — praticamente um template clonado sem código real próprio. |
| 13 | [anil-matcha/matchacodes](https://github.com/anil-matcha/matchacodes) | descartar | Não há código: só um notebook (DenseNet.ipynb) e README, sem licença e sem nada relacionado a agentes de IA em Rust. |
| 14 | [anil-matcha/opencv_codes](https://github.com/anil-matcha/opencv_codes) | descartar | Scripts tutoriais de OpenCV em Python (homografia, detecção de blobs, billboard virtual), sem relação com agentes de IA, gateways ou qualquer mecanismo do zylos. |
| 15 | [anil-matcha/practical-reinforcement-learning---coursera-advanced-machine-learning](https://github.com/anil-matcha/practical-reinforcement-learning---coursera-advanced-machine-learning) | descartar | Não há código real: é um curso (notebooks didáticos de RL) sem nenhum arquivo de código-fonte, sem licença e nada aproveitável para os mecanismos do zylos. |
| 16 | [anil-matcha/python](https://github.com/anil-matcha/python) | descartar | Script Python 2 de ~3,7 KB que detecta idioma por contagem de stopwords em listas fixas; sem licença, sem testes, sem relação com agentes de IA em Rust. |
| 17 | [anil-matcha/style-transfer](https://github.com/anil-matcha/style-transfer) | descartar | Não há código real: apenas um README e um notebook, sem bytes de código nem licença; nada aproveitável para o zylos. |
| 18 | [anil-matcha/twitterbot](https://github.com/anil-matcha/twitterbot) | descartar | Scripts Selenium de tutorial (2 arquivos Python, 2 KB) que automatizam login e postagem no Twitter/Facebook com XPath quebrado e credenciais embutidas; sem qualquer mecanismo reaproveitável para o zylos. |
| 19 | [anil-matcha/weavedin](https://github.com/anil-matcha/weavedin) | descartar | CRUD de catálogo de roupas em Flask/Python sem nenhum mecanismo de agentes de IA; nada aproveitável ao zylos. |
| 20 | [anil-matcha/webscraping](https://github.com/anil-matcha/webscraping) | descartar | Script Python tutorial de raspagem do Flipkart, sem licença, sem mecanismo reaproveitável em Rust e nada que o plano já não cubra melhor. |
| 21 | [apodexai/executable-world-examples](https://github.com/apodexai/executable-world-examples) | descartar | Pacote didático em Python (só biblioteca padrão) que imita o formato de tarefas 'Executable World' para benchmark de agentes; código real, mas pequeno, sem licença e sem mecanismo que o plano do zylos ainda não cubra. |
| 22 | [athena-os/.github](https://github.com/athena-os/.github) | descartar | Repositório sem nenhum código: apenas 4 arquivos de metadados da organização (perfil, funding, conduta, segurança), nada reaproveitável ao zylos. |
| 23 | [athena-os/athena](https://github.com/athena-os/athena) | descartar | É uma distribuição Arch Linux (ISO, PKGBUILDs, temas, scripts de build de pacotes), sem qualquer código de agentes de IA, Rust, gateway ou MCP — nada reaproveitável ao zylos. |
| 24 | [athena-os/athena-base-docker](https://github.com/athena-os/athena-base-docker) | descartar | Sem código real: é um repositório de config de imagem base Docker (13 arquivos, 0 bytes de código), apenas Dockerfile.template, Makefile e configs de locale do Arch Linux. |
| 25 | [athena-os/athena-blue-base](https://github.com/athena-os/athena-blue-base) | descartar | Repositório sem código algum: apenas 38 arquivos de ícones SVG, papéis de parede e XML de temas do GNOME (0 KB de código, nenhuma linguagem detectada), nada reaproveitável ao zylos. |
| 26 | [athena-os/athena-config-nix](https://github.com/athena-os/athena-config-nix) | descartar | Repositório de configuração Nix de uma distro de pentest: só arquivos .desktop e scripts shell, sem código Rust nem mecanismo reaproveitável ao zylos. |
| 27 | [athena-os/athena-cyan-base](https://github.com/athena-os/athena-cyan-base) | descartar | Não há nenhum código: 43 arquivos são só papéis de parede, ícones SVG e XMLs de tema do GNOME, sem linguagem de programação detectada |
| 28 | [athena-os/athena-docs](https://github.com/athena-os/athena-docs) | descartar | É apenas o site de documentação (Astro/Starlight) de uma distribuição Linux de pentest, sem nenhum código reaproveitável para agentes de IA. |
| 29 | [athena-os/athena-green-base](https://github.com/athena-os/athena-green-base) | descartar | Repositório sem nenhum código: só ícones SVG, papéis de parede e XML de tema GNOME (tema visual do Athena OS), nada reaproveitável em Rust ou qualquer lógica. |
| 30 | [athena-os/athena-gruvbox-base](https://github.com/athena-os/athena-gruvbox-base) | descartar | Apenas tema visual (ícones SVG, papel de parede e XML de tema GNOME); nenhum código real, nada reaproveitável ao zylos. |
| 31 | [athena-os/athena-nexus](https://github.com/athena-os/athena-nexus) | descartar | É um app desktop Tauri (React + Rust) para gerenciar ferramentas em contêineres Podman/Docker — sem nenhum laço com agentes de IA, gateway de modelos, MCP ou coordenação; o que vale (desktop Tauri, auditoria, cofre, deploy de contêiner) já é coberto pelo plano. |
| 32 | [athena-os/athena-nix](https://github.com/athena-os/athena-nix) | descartar | É uma configuração NixOS/home-manager (temas, Neovim, XFCE, ISOs de instalação) sem nenhum código Rust ou mecanismo de agentes; nada reaproveitável ao zylos. |
| 33 | [athena-os/athena-purple-base](https://github.com/athena-os/athena-purple-base) | descartar | Repositório sem nenhum código real: são só ícones SVG, papéis de parede e XML de tema GNOME, sem lógica reaproveitável. |
| 34 | [athena-os/athena-red-base](https://github.com/athena-os/athena-red-base) | descartar | Sem nenhum código: o repositório contém apenas papéis de parede, ícones SVG e XML de tema GNOME (38 arquivos, 0 bytes de código) |
| 35 | [athena-os/athena-tweak-tool](https://github.com/athena-os/athena-tweak-tool) | descartar | Ferramenta GUI GTK/Python de tweaks de desktop e temas do Athena OS (dnf/rpm-ostree), sem nada reaproveitável para agentes de IA em Rust. |
| 36 | [athena-os/athena-welcome](https://github.com/athena-os/athena-welcome) | descartar | App de boas-vindas em Python/GTK para distro Athena OS (instalar pacotes, links, autostart) — Python GTK, domínio de desktop de distro, zero relação com agentes de IA em Rust; nada mecanicamente reaproveitável ao zylos. |
| 37 | [athena-os/athena-win-kex](https://github.com/athena-os/athena-win-kex) | descartar | Repositório de empacotamento binário (VcXsrv/TigerVNC e script shell kex) para rodar GUI Linux no Windows, sem código fonte reaproveitável e sem relação com agentes de IA em Rust. |
| 38 | [athena-os/athena-wsl](https://github.com/athena-os/athena-wsl) | descartar | Repositório de configuração de imagem WSL2 com xrdp/RemoteFX (1 script shell e arquivos de config), sem nenhum mecanismo reaproveitável para agentes de IA em Rust. |
| 39 | [athena-os/bspwm](https://github.com/athena-os/bspwm) | descartar | Configuração pessoal de dotfiles de desktop BSPWM (rices, scripts de shell e plugins do ranger); nenhum mecanismo relevante ao zylos. |
| 40 | [athena-os/codex](https://github.com/athena-os/codex) | descartar | Site de documentação ofensiva em Astro/Starlight (apenas MDX, dados de taxonomia e componentes visuais) — sem nenhum código Rust ou mecanismo de agente aproveitável ao zylos. |
| 41 | [athena-os/community-artwork](https://github.com/athena-os/community-artwork) | descartar | Repositório só de imagens (PNG/JPG) sem nenhum arquivo de código, sem licença; nada aproveitável pelo zylos. |
| 42 | [athena-os/cyber-toolkit](https://github.com/athena-os/cyber-toolkit) | descartar | É apenas um instalador de pacotes de pentest por 'papel' (pacman no Arch/Athena), sem nenhum mecanismo reutilizável para agentes de IA |
| 43 | [athena-os/devotio](https://github.com/athena-os/devotio) | descartar | Script shell único de apagamento seguro de discos Linux, sem relação alguma com agentes de IA, Rust ou qualquer mecanismo reaproveitável pelo zylos. |
| 44 | [athena-os/dory](https://github.com/athena-os/dory) | descartar | Instalador TUI de distribuição Linux (Athena OS) em ratatui; código real e bem feito, mas sem qualquer relação com agentes de IA, gateway, MCP, RAG ou execução sandbox do zylos. |
| 45 | [athena-os/htb-toolkit](https://github.com/athena-os/htb-toolkit) | descartar | CLI pequena e específica para a API do Hack The Box (listar/spawnar/resetar máquinas, submeter flags, VPN), sem mecanismo reaproveitável para agentes de IA. |
| 46 | [athena-os/linux-aegis](https://github.com/athena-os/linux-aegis) | descartar | Repositório sem nenhum código real: só PKGBUILD/CI/README de empacotamento, com 0 bytes de código em qualquer linguagem. |
| 47 | [athena-os/settings](https://github.com/athena-os/settings) | descartar | Repositório só de arquivos de configuração de um OS de pentest (menus .desktop, sysctl, udev); nenhum código Rust ou mecanismo de agentes, sem nada reaproveitável ao zylos. |
| 48 | [athena-os/sponsors-hall-of-fame](https://github.com/athena-os/sponsors-hall-of-fame) | descartar | Script único em Python para gerar imagens SVG/PNG de patrocinadores a partir de CSVs; zero relação com agentes de IA, Rust ou qualquer mecânica do zylos. |
| 49 | [athena-os/uki](https://github.com/athena-os/uki) | descartar | Sem nenhum código real: são 5 arquivos de hooks de mkinitcpio (scripts shell para rebuild de unified kernel images), 0 bytes de código, nada relacionado a agentes de IA. |
| 50 | [browser-use/web-ui](https://github.com/browser-use/web-ui) | descartar | UI Gradio fina sobre a biblioteca browser-use em Python: é um cliente/demo do navegador automatizado, sem mecanismo próprio reaproveitável pelo zylos em Rust |

## Detalhe por repositório

### apodexai/agentcore — garimpar

- Código: 333 arquivos, 46 KB; linguagens: py 178 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Como referência de design, não como código: a taxonomia de falhas de stream (truncado, vazio, reasoning runaway), a guarda de conclusão vazia e a devolução de resultado de sub-agente como mensagem durável e correlacionada enriqueceriam os itens de resiliência e subagentes do plano. O stack é Python, então nada compila direto nos crates Rust.
- Já no plano: Parcial: 34.2 (falha vira teste de regressão), 37.13 (subagentes declarados) e 14.x (rastro/evidências) cobrem parte; a taxonomia de falhas de stream LLM e o hand-back durável de subresultado não têm item próprio

✓ Runtime genérico do AgentBus adapta resultados de sub-agentes em SubAgentResult com fan-in e metadados preservados — `agent_core/components/agent_bus/runtime.py` · `adapt_default_subagent_result`
✓ Resultado de sub-agente é devolvido ao pai como mensagem durável endereçável (to_agent, correlation_id, parent_id) e não só por estado em memória — `agent_core/components/agent_bus/runtime.py` · `send_subtask_result_message`
✓ Sessão de sub-agente mantém fronteiras de tarefa e injeta stub de aborto quando não há resposta final — `agent_core/components/agent_bus/runtime.py` · `close_session_boundary_aborted`
✓ Taxonomia de erros LLM distingue stream truncado sem terminador de protocolo (Anthropic message_stop / OpenAI DONE) com métricas carregadas — `agent_core/errors.py` · `LLMTruncatedStream`
✓ Guarda de conclusão vazia que considera usage estimado, refusal e blocos de reasoning antes de descartar a tentativa — `agent_core/completion.py` · `is_wholly_empty_response`
✓ Detecção de stream que só gera reasoning sem texto visível, com orçamento semântico e resposta parcial separada da contabilidade — `agent_core/errors.py` · `LLMReasoningRunaway`
✓ Escopo de execução por ContextVar com tool_call_id e orçamento de ferramenta, marcando fallback de cadeia de provedores — `agent_core/execution_context.py` · `ExecutionScope`
✓ StreamDelta carrega reasoning_blocks com assinatura criptográfica do Anthropic extended thinking para replay fiel no próximo turno — `agent_core/llm.py` · `StreamDelta`

### apodexai/agentharness — garimpar

- Código: 145 arquivos, 10 KB; linguagens: py 123 arq., sh 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Padrões para o laço de avaliação do F36 (sessão de benchmark reutilizável, extração de resposta por tipo, runner com concorrência e re-julgamento) e ideias de observadores do laço do agente que reforçam 35.8 e 37.3 (guarda de contexto, retry de tool call vazado, rollback por recusa/query duplicada). O código é Python, então serve como referência de desenho, não como dependência.
- Já no plano: F36 (36.1–36.9 laço de melhoria e juiz), 35.8 (contexto em camadas), 37.3 (ganchos do laço), 22.6/26.7 (conjuntos de avaliação e benchmarks); observadores como retry/rollback não têm item exato

✓ Adaptador de agente que integra o harness ao framework Harbor: faz setup do runtime, roda o pipeline por questão e escreve final_answer.txt e error.log por trial — `benchmarks/harbor_agent/agent.py` · `AgentHarnessAgent`
✓ Parser de metadados TOML por regex, sem dependência externa, lendo task.toml do trial para decidir answer_type e pipeline_id — `benchmarks/harbor_agent/agent.py` · `parse_task_metadata`
✓ Execução do pipeline através de uma sessão de benchmark reutilizada entre trials (async context manager com restauração de snapshot do registro) — `benchmarks/harbor_agent/agent.py` · `BenchmarkSession`
✓ Extração da resposta pontuada a partir de state['final_answer'] do pipeline react_base, com marcador <ANSWER_NOT_FOUND> quando vazio — `benchmarks/harbor_agent/agent.py` · `_extract_predicted_answer`
✓ Runner de benchmark via subprocess com concorrência 50 e pasta de resultados datada, um script por família de benchmark — `scripts/evaluate-browsecomp.sh` · `run_subprocess`
✓ Script de acompanhamento de progresso das rodadas de avaliação (comentado como passo opcional do runner) — `scripts/evaluate-browsecomp.sh` · `check_progress`
✗ Árvore mostra camada de observadores de execução (guarda de tamanho de contexto, retry de tool call vazado, rastreador de passos ReAct, orçamento) e runtime DAG — mecanismos reais de laço de agente — `agent_harness/components/observers/context_size_guard.py` · `AgentHarnessAgent`

### apodexai/frontieragent — garimpar

- Código: 784 arquivos, 165 KB; linguagens: py 409 arq., sh 29 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python, e o zylos já cobre em Rust praticamente tudo que o código faz (classificador de risco 34.1, paridade Claude Code 37.1-37.13, modo plano 37.4, /compactar 37.6, sandbox F17, sessões 37.21). Vale só folhear como referência: a granularidade do allowlist de bash somente-leitura por segmento e os padrões de perigo de detect_danger podem refinar o 34.1.
- Já no plano: 34.1 (classificador de risco), 37.1-37.13 (paridade Claude Code: plano, comandos, compactar, sessões, revert), F17 (sandbox), 34.20 (benchmark/avaliação)

✓ Classificador determinístico de risco de comando bash: regex de padrões destrutivos (sudo, pipe-to-shell, dd, mkfs, git push --force, installs) que retornam rótulo de perigo para exigir confirmação digitada — `apodex/agent_tools.py` · `detect_danger`
✓ Decisão de leitura/aprovação por allowlist: só aprova automaticamente bash se todos os segmentos (&&/\|\|/\|/;) usarem programas de inspeção e não houver redirecionamento, substituição de comando ou verbo mutante — fail-safe para 'confirm' — `apodex/agent_tools.py` · `is_read_only_bash`
✓ Estrutura de risco por ferramenta com nível (safe/confirm/deny), rótulo de destrutividade e flag must_ask que impede auto-aprovação e regras salvas de aprovarem — só humano respondendo àquele prompt — `apodex/agent_tools.py` · `ToolRisk`
✓ CLI de agente one-shot e interativo com modos de workflow (react/agent_team), modo plano, retomada de sessão e opções de sandbox (--docker, --bwrap, --no-sandbox) — `apodex/cli.py` · `build_parser`
✓ TUI Textual com ~35 comandos de barra incluindo /plan, /revert (desfazer mudanças de arquivo da sessão), /compact, /context, /cost e /fork de sessão — paridade Claude Code — `apodex/tui/app.py` · `FrontierAgentApp`
✓ Anexos por sessão com separação física entre diretório de staging (leitura-escrita do harness) e diretório do agente (montagem read-only no Docker), recusando symlinks e escape do workspace — `apodex/attachments.py` · `AttachmentManager`
✓ Motor ReAct reaproveitado de outro núcleo (run_agent_loop) com observadores transmitindo eventos para a UI sem tocar no motor — `apodex/__init__.py` · `run_agent_loop`
✓ Benchmark com pipeline verificável real: 41 consultas, cada uma com extrator e auto_scorer Python próprios, mais scripts anti-vazamento (check_public_leaks.py) e política de jobs — `benchmarks/frontierchallenge/scripts/check_public_leaks.py` · `check_public_leaks`

### browser-use/browser-use — garimpar

- Código: 148 arquivos, 124 KB; linguagens: py 49 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A árvore de acessibilidade com refs estáveis e detecção de mudança real de página (PROBE_JS/POINT_JS) reforça o item 34.24 e pode virar referência de desenho para o rastreador/RAG multimodal (34.6, 34.7). O REPL de código no lugar de chamadas por ferramenta valida a abordagem do F30 (code mode) e o scrub de telemetria antes do envio ecoa o 35.7 (filtro de dados sensíveis). Como é Python, serviu mais como referência de mecanismo do que código a assimilar direto.
- Já no plano: 34.24, 34.6, 34.7, F30, 35.7

✓ Agente que escreve Python contra o navegador em vez de chamar ferramenta por ferramenta, com helpers globais bu.state()/bu.click(id)/bu.type(id) e prompt dedicado de modo ultrafast — `browser_use/ax.py` · `AX_PROMPT`
✓ Snapshot da página como árvore de acessibilidade com IDs estáveis (backendNodeIds), marcação de ids novos com '*' e estados/visibilidade filtrada por checkOpacity — `browser_use/ax.py` · `bu.state`
✓ Sonda JavaScript em JavaScript injetado que detecta mudança real de página via MutationObserver (ignorando overlay próprio e animações de estilo), contando iframes same-origin — `browser_use/ax.py` · `PROBE_JS`
✓ Verificação de clicabilidade antes do clique: elemento coberto, fora do viewport, desabilitado ou oculto, com correção de coordenadas dentro de iframes — `browser_use/ax.py` · `POINT_JS`
✓ Cliente MCP em stdio que expõe browser_exec/browser_screenshot/browser_login/browser_feedback sobre uma sessão de navegador própria, com restrições de domínio do config 0.x reaplicadas — `browser_use/cli.py` · `_run_mcp_server`
✓ Login automático com fallback entre métodos browser e device-code conforme ambiente (SSH, CI, container), com lock por processo e interrupção por Ctrl-C — `browser_use/auth.py` · `auto_login_method`
✓ Scrub de telemetria que intercepta o sink da biblioteca subjacente para filtrar código, saída e argumentos antes do envio, controlado por ANONYMIZED_TELEMETRY — `browser_use/cli.py` · `_scrub_harness_telemetry`
✓ Módulo de skills instalável com SKILL.md por skill e instalador dedicado — `browser_use/skills/install.py` · `install`

### browser-use/workflow-use — garimpar

- Código: 189 arquivos, 99 KB; linguagens: py 43 arq., tsx 18 arq., ts 16 arq., cjs 2 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL (obra derivada teria de ser AGPL; usar só como referência de ideia))
- Serve ao zylos: O mecanismo de healing (regravar/reparar seletores quebrados de um fluxo determinístico usando LLM só na falha) e a correção de navegação ausente em formulários multipágina podem inspirar o item 35.9 e o F21. A extensão de gravação confirma o desenho do 35.9 (segredos mascarados, fluxo vira skill). Código em Python sob AGPL: nada copiável diretamente para o Rust do zylos.
- Já no plano: 35.9 cobre a gravação por demonstração; healing/auto-reparo de fluxo quebrado e inferência de navegação não estão cobertos (relação com 34.2/F21 é só tangencial)

✓ CLI Typer que constrói e salva workflow a partir de gravação, com serviços de builder, recorder, healing e storage instanciados no topo do arquivo — `workflows/cli.py` · `BuilderService`
✓ Constrói workflow semântico a partir do JSON da gravação, com opções simulate_interactions e auto_fix_navigation — `workflows/cli.py` · `_build_and_save_semantic_workflow_from_recording`
✓ Correção automática de passos de navegação ausentes em formulários de várias páginas, inferindo o botão de navegação por padrões de URL e texto — `workflows/cli.py` · `_fix_missing_navigation_steps`
✓ Healing com agente próprio (prompt, controller, validador, gerador de seletores, otimizador de XPath e extrator de variáveis) para reparar workflows que quebraram — `workflows/workflow_use/healing/service.py` · `HealingService`
✓ Extensão de navegador com sidepanel React que grava interações do usuário em estados recording/stopped/idle — `extension/src/entrypoints/sidepanel/index.tsx` · `SidepanelApp`
✓ Servidor MCP que expõe os workflows como ferramentas, com testes próprios — `workflows/workflow_use/mcp/service.py` · `get_mcp_server`
✓ UI de visualização de execução com React Flow mostrando os passos do workflow como grafo — `ui/src/App.tsx` · `WorkflowLayout`
✗ Executor semântico de workflow que roda passos gravados e pode voltar ao LLM quando o passo determinístico falha — `workflows/workflow_use/workflow/semantic_executor.py` · `semantic_executor`

### anil-matcha/android-protips-location — descartar

- Código: 61 arquivos, 57 KB; linguagens: java 36 arq.; licença detectada: sem arquivo de licença (modelo: Apache 2.0 (cabeçalhos dos arquivos) e sem arquivo LICENSE no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicativo Android de busca de lugares com key do Google Places e constantes de raio/intervalo de atualização de localização — `src/com/radioactiveyak/location_best_practices/PlacesConstants.java` · `PlacesConstants`
✓ Fábrica que escolhe implementações por versão da plataforma (Eclair a Honeycomb) para lastLocationFinder e locationUpdateRequester — `src/com/radioactiveyak/location_best_practices/utils/PlatformSpecificImplementationFactory.java` · `PlatformSpecificImplementationFactory`
✓ Activity principal que gerencia fragments de lista, detalhe e check-in e registra receivers de localização — `src/com/radioactiveyak/location_best_practices/UI/PlaceActivity.java` · `PlaceActivity`
✓ Content Provider com banco SQLite cacheando detalhes de lugares consultados — `src/com/radioactiveyak/location_best_practices/content_providers/PlaceDetailsContentProvider.java` · `PlaceDetailsContentProvider`
✓ Fila persistente de check-ins que falharam, para reenvio posterior via serviço — `src/com/radioactiveyak/location_best_practices/content_providers/QueuedCheckinsContentProvider.java` · `QueuedCheckinsContentProvider`
✓ Receiver de boot que religa atualizações passivas de localização após reinício do aparelho — `src/com/radioactiveyak/location_best_practices/receivers/BootReceiver.java` · `BootReceiver`
✓ Serviço de atualização de lugares em segundo plano com políticas de bateria/Wi-Fi — `src/com/radioactiveyak/location_best_practices/services/PlacesUpdateService.java` · `PlacesUpdateService`

### anil-matcha/balio — descartar

- Código: 3930 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um projeto Unity com csproj gerados e assets de jogo 2D de plataforma com personagem RobotBoy — `Assembly-CSharp.csproj` · `Assembly-CSharp`
✓ Animações de jogo de plataforma (idle, agachar, pular, correr, andar) para o personagem — `Assets/Animations/RobotBoyIdle.anim` · `RobotBoyIdle`
✓ Pacote de explosão com script de demo em JavaScript de Unity e script de destruição de efeito em C# — `Assets/Fx Explosion Pack/Script/DestroyEffect.cs` · `DestroyEffect`
✓ Prefabs de level de jogo (plataformas, killzone, câmera, canvas) — `Assets/Prefabs/Level1/Killzone.prefab` · `Killzone`
✓ Material de fundo e sprite lit para renderização 2D — `Assets/Materials/SpriteLit.mat` · `SpriteLit`
✓ Controladores de animator para personagem, arco, cobra e galinha — `Assets/Animator/2dCharacterAnimator.controller` · `2dCharacterAnimator`
✗ Scripts de editor de input multiplataforma do Unity — `Assets/Editor/CrossPlatformInput/CrossPlatformInputInitialize.cs` · `CrossPlatformInputInitialize`
✗ Música e efeitos sonoros de level (jump, laser, pickup, gunshot, explosão) — `Assets/Music/Level1.mp3` · `Level1`

### anil-matcha/densenet — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhuma linguagem de programação detectada nos bytes de código — `DNST_CIFAR10_AUG.ipynb` · `DNST_CIFAR10_AUG`
✗ O repositório tem apenas 2 arquivos, ambos não-código, e 0 KB de tamanho — `README.md` · `DNST_CIFAR10_AUG`
✗ Não há arquivo de licença no repositório — `README.md` · `LICENSE`

### anil-matcha/facenet — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, README.md, e nenhum código-fonte — `README.md` · `(nenhum símbolo: não há código no arquivo)`
✗ A contagem de linguagens em bytes de código é 'nenhuma', confirmando ausência de código real — `README.md` · `(nenhum símbolo)`

### anil-matcha/flatgenie — descartar

- Código: 24 arquivos, 29 KB; linguagens: py 18 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Bot do Facebook Messenger que responde webhooks com envio de mensagens via Graph API — `Geniebot/views.py` · `jokebot`
✓ Roteia intenções (localização, aluguel, paginação, inscrição) pelo Dialogflow (api.ai) conforme intentName — `Geniebot/views.py` · `send_response`
✓ Raspa posts de um grupo do Facebook e extrai aluguel, depósito, gênero e comodidades com parsing por string — `Geniebot/utils.py` · `store_flat_data`
✓ Reconhece localização comparando palavras com SequenceMatcher e limiar de similaridade 0.75 — `Geniebot/utils.py` · `check_location`
✓ Filtra imóveis por faixa de aluguel e distância haversine menor que 5 km, com paginação manual — `Geniebot/utils.py` · `get_flats_by_location_and_rate`
✓ Notifica usuários inscritos com carrossel de imóveis e quick replies, via tarefa Celery periódica — `Geniebot/tasks.py` · `notify_users`
✓ Geocodifica endereços com Google Maps para popular lat/lng de localizações — `Geniebot/add_locations.py` · `store_locations`
✓ Contém chaves hardcoded: token de acesso do Facebook exposto em tasks.py e chave do Google Maps em utils.py — `Geniebot/tasks.py` · `update_flats_data`

### anil-matcha/jarvis — descartar

- Código: 2 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Loop infinito que escuta o microfone e reconhece fala via Google Speech Recognition — `speech_rec.py` · `listen_to_audio`
✓ Reconhecimento com a biblioteca speech_recognition (r.recognize_google) — `speech_rec.py` · `recognize_google`
✓ Executa comandos por substring fixa: se a fala contém 'play', abre espeak e vlc com caminhos hard-coded — `speech_rec.py` · `execute_command`
✓ Caminhos de executáveis e da música são placeholders literais ('path to vlc.exe', 'path to song') — `speech_rec.py` · `fav_song_path`
✓ Código em Python 2/3 compatível e sem tratamento além de exceções de reconhecimento — `speech_rec.py` · `sr.UnknownValueError`
✗ Repositório tem apenas README.md e speech_rec.py, sem testes, pacotes ou módulos — `README.md` · `README.md`

### anil-matcha/lancemain — descartar

- Código: 11 arquivos, 0 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Projeto é um template Truffle de contratos Ethereum, com contrato principal chamado Lancemain herdados do exemplo Metacoin — `contracts/Lancemain.sol` · `Lancemain`
✓ Arquivo de teste Solidity é o padrão do scaffold do Truffle para o exemplo Metacoin, sem relação com agentes — `test/TestMetacoin.sol` · `TestMetacoin`
✓ Build do contrato gerado pelo Truffle (artefato JSON compilado, não código de aplicação) — `build/contracts/Lancemain.json` · `Lancemain`
✓ Migração inicial idêntica à do template Truffle Migrations — `migrations/1_initial_migration.js` · `Migrations`
✗ Teste JavaScript do contrato segue o scaffold padrão do Metacoin do Truffle — `test/metacoin.js` · `metacoin`
✗ Configuração de rede do Truffle, indicando que o projeto não passou do scaffold — `truffle.js` · `truffle`
✗ Migrações de deploy são as padrão do scaffold, sem lógica de agentes ou ferramentas — `migrations/2_deploy_contracts.js` · `deploy_contracts`
✗ Há um arquivo de swap de editor (.swp) commitado, sinal de repositório abandonado/sem higiene — `migrations/.2_deploy_contracts.js.swp` · `swp`

### anil-matcha/matchacodes — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Não há nenhum arquivo de código-fonte (0 bytes de código em linguagens detectadas) — `DenseNet.ipynb` · `DenseNet`
✓ O conteúdo é um notebook de rede neural densa, sem relação com gateway de modelos, CLI, daemon, MCP, ACP ou RAG — `DenseNet.ipynb` · `DenseNet`
✗ O repositório contém apenas 2 arquivos, um notebook Jupyter e um README — `README.md` · `README`
✗ Sem arquivo de licença, o que impede qualquer reaproveitamento — `README.md` · `README`

### anil-matcha/opencv_codes — descartar

- Código: 15 arquivos, 8 KB; linguagens: py 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de exemplo que detecta blobs com cv2.SimpleBlobDetector e mostra keypoints numa janela — `blob_detection.py` · `SimpleBlobDetector_create`
✓ Tutoriais de homografia que pedem 4 cliques do mouse e aplicam warpPerspective — `homography.py` · `findHomography`
✓ Segunda variante de homografia que compõe imagem de origem sobre destino com fillConvexPoly — `homography2.py` · `warpPerspective`
✓ Script com pontos de canto hardcoded para endireitar a foto de um livro — `homography_book.py` · `warpPerspective`
✓ Busca de imagens parecidas por bag-of-visual-words com AKAZE, KMeans e NearestNeighbors do scikit-learn — `kaze_vbow.py` · `build_histogram`
✓ Correção de perspectiva interativa reutilizando utilitário de captura de 4 pontos — `perspective-correction.py` · `get_four_points`
✓ Utilitário compartilhado com callback de mouse que coleta pontos clicados — `utils.py` · `mouse_handler`
✓ Inserção de imagem em billboard virtual de Times Square via homografia — `virtual-billboard.py` · `get_four_points`

### anil-matcha/practical-reinforcement-learning---coursera-advanced-machine-learning — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código foi encontrado (bytes de código: nenhuma), só notebooks didáticos — `bandits.ipynb` · `bandits`
✓ Notebook de exercício de Q-learning de curso, conteúdo didático sem engine reaproveitável — `week3_qlearning.ipynb` · `qlearning`
✓ Notebook de exercício de SARSA, material de aula — `week3_sarsa.ipynb` · `sarsa`
✓ Notebook sobre experience replay, tutorial de curso — `week3_experience_replay.ipynb` · `experience replay`
✓ Notebook de prática com REINFORCE, material de aula — `week5_practice_reinforce.ipynb` · `reinforce`
✓ Notebook de interface com gym, tutorial — `gym_interface.ipynb` · `gym`
✗ A árvore contém só README e notebooks de exercícios de um curso de RL, sem nenhum arquivo de código-fonte (.rs, .py etc.) — `README.md` · `practical reinforcement learning`
✗ Sem arquivo de licença no repositório — `README.md` · `license`

### anil-matcha/python — descartar

- Código: 2 arquivos, 4 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Detecta idioma contando palavras de entrada em listas fixas de stopwords de inglês, alemão, espanhol e francês — `findlanguage.py` · `arr`
✓ Lê o texto pela entrada padrão (stdin) linha por linha — `findlanguage.py` · `sys.stdin`
✓ Escolhe o idioma pelo máximo de contagens (empate favorece inglês) — `findlanguage.py` · `maxv`
✓ Usa sintaxe print sem parênteses, ou seja, código Python 2 que não roda em Python 3 — `findlanguage.py` · `print`
✓ Não há código Rust, servidor, agente nem ferramenta; o repositório tem apenas 2 arquivos e 1 script — `findlanguage.py` · `ecount`
✗ Sem arquivo de licença nem empacotamento/testes — `README.md` · `README`

### anil-matcha/style-transfer — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O único conteúdo além do README é um notebook Jupyter de transferência de estilo, sem trecho de código extraído — `Style_Transfer.ipynb` · `Style_Transfer.ipynb`
✓ Nenhuma função, struct ou módulo Rust aparece na árvore; não há código fonte real para avaliar mecanismos — `Style_Transfer.ipynb` · `Style_Transfer.ipynb`
✗ O repositório tem apenas 2 arquivos e nenhum byte de código em linguagem alguma — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`

### anil-matcha/twitterbot — descartar

- Código: 4 arquivos, 2 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Selenium que abre o Facebook e digita credenciais fixas no código (email e senha reais embutidos) para postar um status — `facebookbot.py` · `webdriver.Firefox`
✓ Posta no Facebook localizando textarea por XPath e clicando em 'Post' — `facebookbot.py` · `statusbox`
✓ Script Selenium que abre o Twitter, clica no botão de login e envia placeholders ('Enter your email address here') como credenciais — `twitterbot.py` · `login.click`
✓ Publica um tweet digitando em send_keys na caixa da timeline e clicando no botão de tweet — `twitterbot.py` · `tweetbutton.click`
✓ Usa apenas sleep(time) entre ações, sem esperas condicionais reais, apesar de importar WebDriverWait — `twitterbot.py` · `WebDriverWait`
✗ Sem estrutura de projeto: nenhum requisito, testes, CLI, API ou abstração — só dois scripts lineares — `README.md` · `README`

### anil-matcha/weavedin — descartar

- Código: 8 arquivos, 14 KB; linguagens: py 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação Flask com SQLAlchemy que cria o esquema no boot e roda na porta 8080 — `run.py` · `app.run`
✓ Modelo de catálogo Item com marca, categoria e código de produto e relação cascade para Variant — `models.py` · `Item`
✓ Variantes de produto com preço de custo/venda, propriedades JSON em Text e chave estrangeira para item — `models.py` · `Variant`
✓ Rotas CRUD protegidas por flask_login que persistem Item via db.session — `routes.py` · `add_item`
✓ Registro de auditoria simples: operações ADD/MODIFY/DELETE agregadas em janela de 5 minutos por usuário — `utils.py` · `add_update`
✓ Autenticação por e-mail/senha com consulta direta filter_by(email,password) sem hash — `routes.py` · `login`
✓ Endpoint que lista atualizações filtráveis por user_id e devolve JSON — `routes.py` · `get_updates`
✓ Enumerações de tipo de operação e objeto usadas apenas para o log de atualizações — `utils.py` · `OPER`

### anil-matcha/webscraping — descartar

- Código: 6 arquivos, 2 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (rastreamento/leitura de sites já coberto pelo 34.6 no zylos-rastreador)

✓ Raspa busca e páginas de produto do Flipkart com requests e BeautifulSoup — `req.py` · `soup.find_all`
✓ Extrai hrefs de produtos de divs com classe fixa — `req.py` · `collection`
✓ Extrai avaliações de divs 'review bigReview' — `req.py` · `reviewarray`
✓ Dedupe simples de textos de avaliação em lista em memória — `req.py` · `paraarray`
✓ Grava resultados crus em arquivos de texto planos — `req.py` · `flipkartdata.txt`
✓ Atraso fixo de 1 segundo entre pedidos — `req.py` · `time.sleep`
✓ Auxiliar apenas para imprimir com codificação de terminal não UTF-8 — `req.py` · `uprint`
✓ Cache de bytecode Python 3.5 no repositório e saída de dados commitadas, sem código modular — `__pycache__/re.cpython-35.pyc` · `re`

### apodexai/executable-world-examples — descartar

- Código: 16 arquivos, 62 KB; linguagens: py 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Apenas ideias de avaliação: orçamento de ações por episódio, envelope único de resposta, verificação de campo não verificado antes de pontuar e trajetória JSONL. Nada reutilizável como código, pois é Python independente, sem licença, e o plano já cobre rastro, evals de RAG e o laço de melhoria honesto (F36).
- Já no plano: 22.6 (conjunto de avaliação de 200 perguntas), 34.2 (fala de trajetória como teste de regressão), 35.8/35.3 (contexto e pedidos tipados) e F36 inteira (juiz cego, teto de custo, falha do juiz não conta) já cobrem o espírito; nada literal

✓ Motor de episódio com orçamento de ações, envelope de resposta único e gravação de trajetória em JSONL — `ew_examples/engine.py` · `Episode`
✓ Bloqueia qualquer chave de observação iniciada por '_' para impedir vazamento da resposta oculta da tarefa — `ew_examples/engine.py` · `_assert_no_hidden`
✓ Classe base de tarefa com ações, orçamento inicial e pontuação por submissão executada contra verdade oculta — `ew_examples/engine.py` · `Task`
✓ Agente LLM genérico que extrai a última ação JSON válida da resposta do modelo e dirige qualquer tarefa — `llm_agent.py` · `solve`
✓ Adaptador que converte ações da tarefa em esquemas de ferramenta estilo OpenAI/Anthropic mais um despachante — `llm_agent.py` · `tools_for`
✓ Tarefa clínica que zera a nota se o agente usar campo ambíguo sem verificar ou declarar limitação — `ew_examples/tasks/clinical_signal.py` · `ClinicalSignal`
✓ Tarefa de deduplicação de corpus com contenção de benchmark, submissões repetidas e feedback estruturado — `ew_examples/tasks/corpus_dedup.py` · `CorpusDedup`
✓ Deduplicação por similaridade bag-of-words deliberadamente rudimentar, apenas para didática — `ew_examples/tasks/corpus_dedup.py` · `_cosine`

### athena-os/.github — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém apenas 4 arquivos e nenhuma linguagem com bytes de código — `profile/README.md` · `README`
✗ Arquivo de financiamento da organização, sem código — `FUNDING.yml` · `FUNDING`
✗ Política de segurança em Markdown, sem implementação — `SECURITY.md` · `SECURITY`
✗ Código de conduta em Markdown, sem implementação — `CODE_OF_CONDUCT.md` · `CODE_OF_CONDUCT`

### athena-os/athena — descartar

- Código: 1550 arquivos, 5 KB; linguagens: sh 66 arq., mjs 14 arq., py 5 arq., js 4 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório constrói uma ISO Arch Linux com archiso, não um sistema de agentes — `.github/workflows/archiso.yml` · `archiso`
✓ CI de empacotamento verificando saídas de build de pacotes, sem lógica de agentes — `.github/ci/verify-output.py` · `verify-output`
✓ Script de build de pacote AUR que só roda updpkgsums/makepkg para temas GTK — `src/environments/design/athena-frost-design/build.sh` · `updpkgsums`
✓ Auto-update de pacotes via nvchecker (monitor de versões de pacotes upstream) — `.nvchecker/nvchecker.toml` · `nvchecker`
✓ Configuração de livecd (autologin, NetworkManager, journald), sem código de aplicação — `iso/airootfs/etc/systemd/system/[e-mail removido].d/autologin.conf` · `autologin`
✓ Substituto de neofetch empacotado, sem mecânica de agentes — `src/os-specific/configuration/athena-neofetch-config/neofetch.new` · `neofetch`
✗ Ferramenta de monitoramento de feeds NIST como PKGBUILD de empacotamento — `src/os-specific/applications/nist-feed/nist-feed.install` · `nist-feed`
✗ Scripts de geração de imagens de VM (OVF/VirtualBox) para distribuir a ISO — `scripts/generate-ovf.sh` · `generate-ovf`

### athena-os/athena-base-docker — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivos de esqueleto de shell do usuário, sem mecanismo executável — `rootfs/etc/skel/.bashrc` · `.bashrc`
✗ Repositório tem 13 arquivos e nenhuma linguagem com bytes de código (resumo diz 'nenhuma') — `Dockerfile.template` · `Dockerfile.template`
✗ Apenas configurações de locale/OS no rootfs, sem lógica de programa — `rootfs/etc/os-release` · `os-release`
✗ Workflow único de CI só para publicar imagem Docker — `.github/workflows/docker-publish.yml` · `docker-publish.yml`
✗ Config de pacman para noextract do Arch, nada relacionado a agentes — `pacman-conf.d-noextract.conf` · `pacman-conf.d-noextract.conf`
✗ Nenhum trecho de código central foi encontrado no resumo ('nenhum arquivo de código encontrado') — `Makefile` · `Makefile`

### athena-os/athena-blue-base — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Propriedades de fundo de tela do GNOME são os únicos XMLs do repositório, pura configuração de tema — `gnome-background-properties/arch-ascii.xml` · `arch-ascii`
✓ Sem trechos de código: o resumo indica explicitamente 'nenhum arquivo de código encontrado' e 0 KB — `LICENSE` · `GPL`
✗ A árvore contém apenas recursos visuais (SVG e PNG), nenhum arquivo Rust, Python ou de outra linguagem — `icons/categories/athena-exploitation-tools-trans.svg` · `athena-exploitation-tools-trans`
✗ Papéis de parede em PNG sem qualquer lógica associada — `wallpapers/nix-behind.png` · `nix-behind`
✗ Ícones de aplicações comuns de desktop, sem manifesto ou script que os use — `icons/apps/firefox-logo.svg` · `firefox-logo`

### athena-os/athena-config-nix — descartar

- Código: 1262 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo .rs; linguagens de código reportadas como 'nenhuma' apesar de 1262 arquivos — `(raiz)` · `(nenhum símbolo de código — sem arquivos de código)`
✗ A maioria absoluta dos arquivos são entradas .desktop que apenas empacotam ferramentas de segurança de terceiros (metasploit, nmap, burpsuite etc.) — `share/applications/athena-metasploit-framework.desktop` · `(arquivo .desktop sem código)`
✗ Scripts binários de shell do sistema, como MOTD e troubleshooting, sem lógica de agentes — `bin/athena-motd` · `(script shell)`
✗ Segundo script utilitário da distro, sem relação com gateways de modelo ou orquestração de agentes — `bin/shell-rocket` · `(script shell)`
✗ Mais um script de suporte/troubleshooting, mantendo o padrão de pacote de distro, não biblioteca — `bin/troubleshoot` · `(script shell)`
✗ Licença GPL em repositório de empacotamento Nix, não base para assimilação de código em projeto Rust de agentes — `LICENSE` · `(arquivo de licença)`

### athena-os/athena-cyan-base — descartar

- Código: 43 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada. É um pacote de tema visual (wallpapers e ícones) para uma distro Linux, sem qualquer código executável.
- Já no plano: não

✓ Arquivos PNG de wallpapers, recursos estáticos de tema visual — `wallpapers/nike-holo.png` · `—`
✓ Nenhuma função, struct ou crate Rust em todo o repositório — nada compilável nem reaproveitável — `wallpapers/temple.png` · `—`
✗ Repositório sem nenhum arquivo de código (0 bytes de linguagem de programação; trechos centrais indicam 'nenhum arquivo de código encontrado') — `LICENSE` · `—`
✗ Apenas definições de papel de parede para o GNOME (XMLs que registram wallpapers) — `gnome-background-properties/nike.xml` · `—`
✗ Ícones SVG de categorias temáticas de segurança (redteam/blueteam, forensics, exploitation etc.), arte de interface, não lógica — `icons/categories/athena-forensics-trans.svg` · `—`
✗ Ícones SVG de aplicativos (navegadores, terminal, vscode) para menu/tema de desktop — `icons/apps/brave.svg` · `—`

### athena-os/athena-docs — descartar

- Código: 449 arquivos, 50 KB; linguagens: js 4 arq., ts 3 arq., mjs 2 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração de site Astro com Starlight, Tailwind e adapter Netlify para publicar a documentação do Athena OS — `astro.config.mjs` · `defineConfig`
✓ Ações de servidor que consultam uma API Strapi para contagem de downloads e listagem de pacotes — `src/actions/index.ts` · `defineAction`
✓ Dados de pacotes embutidos em arquivo JS com entradas duplicadas e placeholder 'Lorem ipsum' — `src/javascript/packagesData.js` · `packagesdata`
✓ Dados estáticos de imagens de download (ISO, Docker, WSL) com hashes SHA256 — `src/javascript/downloadsData.js` · `data`
✓ Dados de status de build de pacotes como array estático com entradas repetidas — `src/javascript/builderData.js` · `builderData`
✓ Animação de texto decorativa na página inicial — `src/javascript/utils.js` · `animate`
✓ Processador rehype herdado do Starlight para painéis de abas na documentação — `src/components/tabs/rehype-tabs.ts` · `processPanels`
✓ Definição de coleção de conteúdo da documentação — `src/content.config.ts` · `defineCollection`

### athena-os/athena-green-base — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Tema de papel de parede para GNOME via XML de propriedades de fundo, um único arquivo de configuração de tema — `gnome-background-properties/hackthebox.xml` · `hackthebox`
✓ Relatório indica 0 bytes de código e 'nenhum arquivo de código encontrado' nos trechos centrais — `LICENSE` · `LICENSE`
✓ Tema com variante Nix (nix-hackthebox), indicando empacotamento NixOS do tema, não um componente de runtime — `gnome-background-properties/nix-hackthebox.xml` · `nix-hackthebox`
✗ A árvore contém apenas 36 arquivos de recursos visuais, sem nenhum arquivo .rs, .py ou de código executável — `icons/categories/athena-exploitation-tools-trans.svg` · `athena-exploitation-tools-trans`
✗ Wallpapers estáticos (PNG) do tema HackTheBox, sem lógica — `wallpapers/hackthebox.png` · `hackthebox`
✗ Ícones de aplicações empacotadas (brave, firefox, mullvad, vscode, terminal), parte de theming de distro de pentest — `icons/apps/vscode.svg` · `vscode`
✗ Ícones de categorias de segurança ofensiva/defensiva (redteam, blueteam), puramente visual — `icons/categories/redteam.svg` · `redteam`

### athena-os/athena-gruvbox-base — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório só contém recursos visuais; 34 arquivos, zero bytes de código em nenhuma linguagem — `LICENSE` · `GPL`
✓ Ícones de aplicativos são arquivos SVG estáticos, sem lógica — `icons/apps/firefox-logo.svg` · `svg`
✓ Ícones de categorias temáticas de segurança (redteam, forensics etc.), todos SVG de ícone — `icons/categories/redteam.svg` · `svg`
✓ Papel de parede PNG, recurso de imagem — `wallpapers/cyborg-gruv.png` · `png`
✓ A seção de trechos de código central está vazia (nenhum arquivo de código encontrado) — `icons/categories/athena-menu.svg` · `svg`
✗ Tema de fundo do GNOME definido por XML declarativo, sem código executável — `gnome-background-properties/cyborg-gruv.xml` · `cyborg-gruv.xml`

### athena-os/athena-nexus — descartar

- Código: 101 arquivos, 33 KB; linguagens: jsx 24 arq., rs 21 arq., js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: é um 'Docker Desktop' de ferramentas de segurança em contêiner, não um agente de IA. O suporte Tauri já é tema do F19, auditoria encadeada do 14.4/16.8, cofre do 16.5 e execução em contêiner do F17 — todos com desenho próprio no plano. No máximo, a detecção de socket Podman/Docker em container/mod.rs seria referência menor para os executores do F17.2.
- Já no plano: F19 (desktop Tauri), 14.4/14.8/16.8 (livro de evidências e auditoria), 16.5 (cofre por tenant), 17.2 (Docker/Podman), 20.x (daemon/serviço)

✓ Frontend React com páginas de registry, vault, snapshot e audit, não cockpit de agentes — `src/App.jsx` · `AppInner`
✓ Cliente Rust que fala direto com o socket do Podman (API libpod v5) ou Docker (v1.53) via Unix socket, com detecção de socket e probe HTTP /_ping — `src-tauri/src/container/mod.rs` · `ContainerClient`
✓ Log de auditoria encadeado com hash, mas implementado com DefaultHasher (FNV) em vez de SHA-256 real, admitido no comentário como 'não para produção' — `src-tauri/src/audit/mod.rs` · `AuditEvent`
✓ Comandos de deploy de ferramentas como imagem única ou stack docker-compose, com verificação de porta em uso — `src-tauri/src/deploy/mod.rs` · `is_port_in_use`
✓ Registro declarativo de ferramentas (tools.json) com ToolDefinition, fontes de deploy (imagem ou compose) e variáveis de ambiente com flag de segredo — `src-tauri/src/registry/mod.rs` · `ToolDefinition`
✓ Cofre de segredos com comandos CRUD e obtenção de valores como env vars para os contêineres — `src-tauri/src/main.rs` · `vault_get_env_vars`
✓ Snapshots com criar/exportar/restaurar e notas, persistidos via Tauri commands — `src-tauri/src/main.rs` · `snapshot_restore`

### athena-os/athena-nix — descartar

- Código: 287 arquivos, 17 KB; linguagens: lua 33 arq., sh 1 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração de Neovim com plugins de edição (cmp, copilot, telescope), sem relação com agentes de IA — `nixos/modules/dev/neovim/lua/user/completion.lua` · `cmp.setup`
✓ Configuração do plugin copilot apenas como autocomplete no editor — `nixos/modules/dev/neovim/lua/user/copilot.lua` · `copilot.setup`
✓ Dashboard do Neovim com atalhos de UI, sem lógica de execução de agentes — `nixos/modules/dev/neovim/lua/user/dashboard.lua` · `dashboard.setup`
✓ Módulo nix de papel/função de segurança cibernética (blue team, OSINT, forense) apenas instalando ferramentas — `nixos/modules/cyber/default.nix` · `default`
✓ Pacote nix do feed NIST aplicado via cron, sem motor de análise — `nixos/pkgs/nist-feed/package.nix` · `nist-feed`
✓ Perfil de shell PowerShell apenas cosmético (prompt colorido) — `nixos/home-manager/shells/powershell/Microsoft.PowerShell_profile.ps1` · `prompt`
✗ Script shell de widget eww para CPU, sem função nomeada — `nixos/home-manager/desktops/xfce/config/eww/scripts/cpu` · `(script shell sem função nomeada)`
✗ Definições de ISOs de instalação gráfica do NixOS — `nixos/installation/iso.nix` · `iso`

### athena-os/athena-purple-base — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código (0 bytes de código, nenhuma linguagem detectada); só assets gráficos e licença — `LICENSE` · `GPL`
✓ Ícones de aplicativos usados pelo tema (navegadores, terminal, vscode) são SVGs estáticos — `icons/apps/brave.svg` · `svg`
✓ Ícones de categorias de ferramentas de segurança ofensiva/defensiva do tema Athena — `icons/categories/athena-forensics-trans.svg` · `svg`
✓ Arquivo XML de propriedades de plano de fundo do GNOME, apenas configuração de tema de desktop — `gnome-background-properties/neon-circle.xml` · `xml`
✓ Papéis de parede PNG do tema, sem qualquer lógica — `wallpapers/neon-circle.png` · `png`

### athena-os/athena-red-base — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ XML de propriedade de papel de parede do GNOME, tema de desktop — `gnome-background-properties/redmoon.xml` · `redmoon`
✓ Nenhuma linguagem de programação detectada por bytes de código e nenhum trecho de código central — `LICENSE` · `LICENSE`
✗ A árvore contém apenas assets visuais (PNG, SVG, XML) e LICENSE, sem nenhum arquivo de código-fonte — `wallpapers/redmoon.png` · `redmoon`
✗ Ícones de aplicativos (Brave, Firefox, VS Code etc.) apenas como SVG, sem lógica — `icons/apps/vscode.svg` · `vscode`
✗ Ícones de categorias de ferramentas de segurança (redteam, forensics etc.), sem implementação — `icons/categories/athena-redteam.svg` · `redteam`

### athena-os/athena-tweak-tool — descartar

- Código: 113 arquivos, 82 KB; linguagens: py 16 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Instala temas/designs via pkexec dnf ou rpm-ostree e alterna com theme-switcher usando ambiente de sessão lido de /proc — `athena-tweak-tool/design.py` · `install_design`
✓ Instala ambientes de desktop (Cinnamon, GNOME, Hyprland, MATE, Plasma, XFCE), detectando sessões em /usr/share/xsessions e wayland-sessions e copiando configs de /etc/skel com backup de ~/.config — `athena-tweak-tool/desktopr.py` · `install_desktop`
✓ Verifica pacote instalado chamando rpm -q via shell — `athena-tweak-tool/functions.py` · `check_package_installed`
✓ Define cursor global editando Inherits= em /usr/share/icons/default/index.theme — `athena-tweak-tool/fixes.py` · `set_global_cursor`
✓ Lê DISPLAY, XAUTHORITY e DBUS_SESSION_BUS_ADDRESS do /proc/<pid>/environ de processos de sessão (gnome-session, plasmashell, Hyprland etc.) — `athena-tweak-tool/functions.py` · `get_user_env_from_proc`
✓ GUI principal GTK3 que orquestra abas de design, desktop e login e cria lock em /tmp/att.lock — `athena-tweak-tool/athena-tweak-tool.py` · `Main`
✓ Verifica se serviço ou socket systemd está ativo via systemctl is-active — `athena-tweak-tool/functions.py` · `check_service`
✓ Preenche combo com temas de cursor presentes em /usr/share/icons/*/cursors — `athena-tweak-tool/fixes.py` · `pop_gtk_cursor_names`

### athena-os/athena-welcome — descartar

- Código: 29 arquivos, 53 KB; linguagens: py 5 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Detecta o gerenciador de pacotes lendo /etc/os-release e mapeia para pacman/dnf/apt/zypper/apk/nix — `athena-welcome/ui/GUI.py` · `detect_package_manager`
✓ Dicionários de comandos de verificação e atualização de pacotes por gerenciador, executados via pkexec — `athena-welcome/athena-welcome.py` · `CHECK_COMMANDS`
✓ Janela GTK principal que carrega CSS, cria configuração em ~/.config/athena-welcome e roda thread de notificação de internet — `athena-welcome/athena-welcome.py` · `Main`
✓ Executa comandos externos (shell-rocket, pkexec aegis, gparted) em threads daemon via subprocess — `athena-welcome/athena-welcome.py` · `run_app`
✓ Seleção de 'roles' de segurança (blue/red/osint etc.) que dispara cyber-toolkit ou edição de configuration.nix do NixOS — `athena-welcome/athena-welcome.py` · `on_roles_clicked`
✓ Persistência trivial de settings em arquivo de texto (autostart=True, role=none) — `athena-welcome/athena-welcome.py` · `save_settings`
✓ Verifica se um pacote está instalado rodando o comando do gerenciador detectado — `athena-welcome/athena-welcome.py` · `check_package_installed`
✓ Janela informativa estática com avisos de conflitos de pacotes — `athena-welcome/conflicts.py` · `Conflicts`

### athena-os/athena-win-kex — descartar

- Código: 5341 arquivos, 0 KB; linguagens: sh 2 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ O projeto é um empacotamento de binários de terceiros (VcXsrv com fontes PCF e DLLs), não código fonte próprio — `usr/lib/win-kex/VcXsrv/dxtn.dll` · `dxtn.dll`
✓ O comando principal é um script executável que orquestra VNC/X11 no Windows — `usr/bin/kex` · `kex`
✓ Nenhum arquivo Rust, Cargo.toml, crate ou mecanismo de agente aparece na árvore inteira — `LICENSE` · `LICENSE`
✗ A única lógica própria é um script de perfil shell para o kex — `etc/profile.d/win-kex.sh` · `win-kex.sh`
✗ Empacota o binário do TigerVNC para Windows junto com o script — `usr/lib/win-kex/TigerVNC/win-kex-win-x64` · `win-kex-win-x64`
✗ Inclui arquivo de configuração sudoers específico da distribuição — `etc/sudoers.d/athena-win-kex` · `athena-win-kex`
✗ Documentação em página de manual Unix, sem código compilável próprio — `docs/man/kex.1` · `kex.1`
✗ Sem linguagens relevantes: apenas 2 arquivos shell; nenhum trecho de código central foi extraído pelo resumo — `README.md` · `README.md`

### athena-os/athena-wsl — descartar

- Código: 24 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de mecanismo de código: é tuning de imagem WSL para desktop remoto (xrdp/RemoteFX). No máximo serviria como referência de configuração de WSL2, mas o item 17.6 do plano (executor WSL2 no zylos-sandbox) já cobre a integração com WSL de forma concreta.
- Já no plano: 17.6 (executor WSL2) e F17 cobrem a integração com WSL; nada deste repo agrega além disso

✓ Script shell que valida a variável DISPLAY contra a regex (^:([0-9]+)(\.[0-9]+)?$) e extrai o número do display com BASH_REMATCH — `rootfs/usr/local/bin/check-xrdp-rfx.sh` · `DISPLAY_NO`
✓ Script verifica o log do xorgxrdp procurando a marcação de captura RFX e avisa via zenity se RemoteFX não está habilitado — `rootfs/usr/local/bin/check-xrdp-rfx.sh` · `XORGXRDP_LOG`
✓ Script busca literalmente a linha 'rdpClientConProcessMsgClientInfo: got RFX capture' no log para confirmar RemoteFX ativo — `rootfs/usr/local/bin/check-xrdp-rfx.sh` · `rdpClientConProcessMsgClientInfo`
✓ Script usa bash estrito com set -Eeuo pipefail e falha se o log do xorgxrdp não existir — `rootfs/usr/local/bin/check-xrdp-rfx.sh` · `set -Eeuo pipefail`
✗ Repositório tem só 24 arquivos: configs de rootfs (wsl.conf, xrdp.ini, serviços systemd como fix-colord.service) e um workflow de publicação, sem código Rust ou lógica de agentes — `.github/workflows/wsl-publisher.yml` · `wsl-publisher.yml`

### athena-os/bspwm — descartar

- Código: 280 arquivos, 33 KB; linguagens: sh 14 arq., py 6 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts de shell apenas para controle de volume, brilho, VPN e widgets do Hack The Box no desktop — `.config/bspwm/scripts/htb.sh` · `hacktheboxip`
✓ Plugins Python para o ranger (não para IA), como integração fzf e pesquisa com fd — `.config/ranger/commands.py` · `fzf_select`
✓ Gerenciador de metadados do ranger que lê/grava metadados de arquivo em JSON local — `.config/ranger/metadata.py` · `MetadataManager`
✓ Plugin que sobrescreve os metadados do ranger via atributos estendidos xattr do Linux — `.config/ranger/plugins/xattr_metadata.py` · `set_metadata`
✓ Cliente de menu rofi para a API do Hack The Box via curl e secret-tool — `.config/rofi/htb/machine_spawn.sh` · `show_machine_menu`
✗ Configurações temáticas para gerenciador de janelas bspwm, picom, dunst, polybar e eww — `.config/bspwm/bspwmrc` · `bspwmrc`

### athena-os/codex — descartar

- Código: 228 arquivos, 41 KB; linguagens: ts 7 arq., mjs 1 arq.; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0 (Attribution-ShareAlike 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um site estático Astro/Starlight de referência de segurança ofensiva, sem nenhum arquivo Rust na árvore (228 arquivos: .astro, .ts, .mjs, .mdx). — `astro.config.mjs` · `defineConfig`
✓ Validação de frontmatter que confere IDs MITRE/OWASP/D3FEND contra registros fechados e falha o build em ID desconhecido. — `src/content.config.ts` · `registryTags`
✓ Tabela de técnicas MITRE ATT&CK com construção de URL canônica por ID (incluindo sub-técnicas com ponto). — `src/data/mitre.ts` · `mitreUrl`
✓ Tabela OWASP Top 10:2025 com funções de lookup de nome e URL por categoria. — `src/data/owasp.ts` · `owaspUrl`
✓ Taxonomia de impacto com vocabulário fechado (RCE, AuthBypass, DataExfil etc.) e lookup de rótulo/descrição. — `src/data/impact.ts` · `impactLabel`
✓ Endpoint que serve o Markdown cru de cada página de documentação para consumo por agentes de IA (Content-Type text/markdown). — `src/pages/[...slug].md.ts` · `GET`
✓ Template de consulta para LLMs que lê a URL da página e responde perguntas sobre o conteúdo. — `src/data/codex-meta.ts` · `aiQueryTemplate`

### athena-os/community-artwork — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas 10 arquivos de imagem e um README, sem nenhum código em nenhuma linguagem — `README.md` · `README.md`
✗ Arte em PNG/JPG com nomes de variações visuais (gradiente, cinza, 3D), sem scripts ou fontes editáveis — `athena-gradient.png` · `athena-gradient.png`
✗ Sem arquivo de licença definindo uso das imagens — `README.md` · `README.md`
✗ Nenhum mecanismo, função ou estrutura reutilizável existe no repositório — `athena-3D.png` · `athena-3D.png`

### athena-os/cyber-toolkit — descartar

- Código: 20 arquivos, 33 KB; linguagens: rs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que detecta gerenciador de pacotes e só suporta pacman ou nenhum — `src/main.rs` · `detect_package_manager`
✓ Mapeia papel (blue, red, osint, web...) para arquivo .role com lista de pacotes — `src/main.rs` · `role_to_filebase`
✓ Instala pacotes via 'sudo pacman -Syyu --noconfirm' com repetição de até 15 tentativas — `src/install.rs` · `install`
✓ Baixa payloads (seclists, rockyou.txt) e extrai com 'sudo tar' — `src/install.rs` · `getpayloads`
✓ Trata stderr do pacman para trocar espelho de repositório instável (blackarch, chaotic-aur) e repetir — `src/install.rs` · `move_server_line`
✓ Lê arquivos .role de ~/.config/cyber-toolkit, diretório atual ou /usr/share/cyber-toolkit — `src/utils.rs` · `load_role_packages`
✓ Detecta home do usuário real sob sudo/su via /etc/passwd e XDG_RUNTIME_DIR e semeadura de papéis — `src/utils.rs` · `ensure_user_config_initialized`

### athena-os/devotio — descartar

- Código: 3 arquivos, 9 KB; linguagens: sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Script shell que exige root e imprime uma arte ASCII embutida em base64+gzip antes de operar — `devotio.sh` · `getopts`
✓ Coleta discos de /sys/block, pulando dispositivos ópticos, loop e o de boot via /proc/cmdline — `devotio.sh` · `device_list`
✓ Classifica cada disco como LUKS, zram, SSD, HDD, USB ou swap consultando blkid e /sys/block/*/queue/rotational — `devotio.sh` · `blkid`
✓ Apagamento seguro de HDD com mkfs.ext4, shred de 3 passadas e três dd (zeros, uns, aleatório), seguido de criptografia LUKS e destruição do cabeçalho — `devotio.sh` · `secure_erase_hdd`
✓ Apagamento de SSD via blkdiscard (TRIM) e ATA Secure Erase com hdparm usando senha aleatória do openssl — `devotio.sh` · `secure_erase_ssd`
✓ Apaga dispositivos LUKS com dd de dados aleatórios, shred e cryptsetup luksErase — `devotio.sh` · `secure_erase_luks`
✓ Zera memória volátil (drop_caches) quando o usuário escolhe apagar tudo — `devotio.sh` · `perform_erase`
✓ Despacho do apagamento por tipo de dispositivo em um case; repositório tem só 3 arquivos (LICENSE, README, script), nenhum código Rust — `devotio.sh` · `perform_erase`

### athena-os/dory — descartar

- Código: 48 arquivos, 153 KB; linguagens: rs 38 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ TUI de instalador com pilha de páginas, sinais de navegação e laço de eventos em ratatui/crossterm — `dory/src/main.rs` · `run_app`
✓ Struct de estado do instalador que serializa configuração (usuários, drives, desktop) para JSON e grava arquivos temporários 0600 — `dory/src/installer/mod.rs` · `Installer`
✓ Trait de página de UI com render, handle_input e sinal — `dory/src/installer/mod.rs` · `Page`
✓ Configuração de acessibilidade/speech (espeakup, Orca, ALSA) para o sistema instalado — `core/src/functions/accessibility.rs` · `configure`
✓ Instalação de base Arch com pacstrap, mkinitcpio, UKIs assinadas com ukify e chaves PCR TPM2 — `core/src/functions/base.rs` · `install_packages`
✓ Seleção e configuração de ambientes de desktop (pacotes e ajustes por desktop) — `core/src/functions/desktops.rs` · `install_desktop_setup`
✓ Configuração de display managers (GDM, LightDM, Ly, SDDM) — `core/src/functions/displaymanagers.rs` · `configure_sddm`
✓ Aplicação de locale e keymap no sistema alvo (/mnt) e no ambiente live — `core/src/functions/locale.rs` · `set_keyboard_live`

### athena-os/htb-toolkit — descartar

- Código: 15 arquivos, 61 KB; linguagens: rs 10 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com comandos de máquina (-l, -m, -r, -s, -f, -v) que só conversa com a API do HTB — `src/main.rs` · `main`
✓ Cliente HTTP simples com Bearer token e tratamento de 401/429/5xx, sem retry nem streaming — `src/api.rs` · `fetch_api_async`
✓ Gerencia token de API via secret-tool/keyring, segredo Docker e arquivo de fallback — `src/appkey.rs` · `get_appkey`
✓ Polling de endpoint até a VM ter IP (20 tentativas de 15s), lógica de domínio HTB — `src/types.rs` · `get_ip`
✓ Submissão de flag e avaliação de máquina por POST JSON — `src/play.rs` · `submit_flag`
✓ Escrita de menu JSON do Kando e /etc/hosts, nada genérico — `src/manage.rs` · `update_machines`
✓ Listagem paginada de máquinas da API v5 — `src/list.rs` · `fetch_all_machines`

### athena-os/linux-aegis — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de build do Arch Linux (empacotamento, não mecanismo reaproveitável) — `PKGBUILD` · `PKGBUILD`
✗ Árvore contém apenas 4 arquivos de empacotamento/documentação, nenhum código-fonte — `README.md` · `README`
✗ Workflow de CI apenas para build e publicação do pacote — `.github/workflows/build-and-publish.yml` · `build-and-publish`
✗ Resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `README`

### athena-os/settings — descartar

- Código: 1303 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts shell de sistema (motd/os-release do distro), sem relação com agentes de IA — `usr/local/bin/athena-motd` · `athena-motd`
✗ Árvore é composta de arquivos .desktop que apenas listam ferramentas de pentest como entradas de menu, sem lógica — `usr/share/applications/athena-metasploit-framework.desktop` · `athena-metasploit-framework.desktop`
✗ Configuração de sudo sem senha, apenas policy de sistema, sem código — `etc/sudoers.d/sudo_nopasswd_psd` · `sudo_nopasswd_psd`
✗ Ajustes de kernel via sysctl, puramente declarativo — `usr/lib/sysctl.d/70-athena-settings.conf` · `70-athena-settings.conf`
✗ Regras udev para permissões de dispositivos, sem lógica executável relevante — `usr/lib/udev/rules.d/40-hpet-permissions.rules` · `40-hpet-permissions.rules`
✗ Unidade systemd que dispara um script de domínio wireless, automação de SO e não de agentes — `usr/lib/systemd/system/iw-set-regdomain.service` · `iw-set-regdomain.service`

### athena-os/sponsors-hall-of-fame — descartar

- Código: 43 arquivos, 19 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera SVGs de grade de apoiadores com avatares recortados em círculo e selos por faixa de doação — `generate.py` · `writeAvatarGrid`
✓ Baixa avatares via HTTP e compõe imagens com Pillow, codificando em base64 para embutir no SVG — `generate.py` · `createAvatarImage`
✓ Lê exportações CSV do GitHub Sponsors, Ko-fi e PayPal, filtrando patrocínios privados — `generate.py` · `getGitHubSponsors`
✓ Classifica doações em 12 faixas (tier0 a tier11) por valor mínimo — `generate.py` · `tiers`
✓ Produz múltiplas variantes de SVG (tiny, small, large, claro/escuro) para README e site — `generate.py` · `writeTinySVG`
✓ Soma doações acumuladas a partir de uma data para exibição de totais — `generate.py` · `getGitHubAmountSince`
✓ Site estático simples com SVGs e QR codes de doação, sem backend — `www/index.html` · `index`
✓ Workflows de CI apenas para gerar badges e fazer deploy da página — `.github/workflows/deploy.yml` · `deploy`

### athena-os/uki — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas hooks de mkinitcpio (90-rebuild-ukis.hook, 95-amd-ucode.hook, 95-intel-ucode.hook), um script rebuild-ukis e LICENSE — nenhum arquivo de código de agente/gateway/CLI — `rebuild-ukis` · `rebuild-ukis`
✗ Relatório declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' nos trechos centrais — `LICENSE` · `LICENSE`
✗ Hooks são do domínio de boot/initramfs de distro Linux (UCODE da AMD/Intel), alheio ao escopo zylos — `90-rebuild-ukis.hook` · `90-rebuild-ukis.hook`

### browser-use/web-ui — descartar

- Código: 43 arquivos, 43 KB; linguagens: py 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Web UI construída em Gradio com abas de configuração de agente, navegador e execução — `src/webui/interface.py` · `create_ui`
✓ Subclasse do Browser do browser-use que monta contexto customizado e args do Chrome (anti-detecção, headless, Docker) — `src/browser/custom_browser.py` · `CustomBrowser`
✓ Controller que registra ações extras (upload de arquivo, pedir ajuda humana) e executa via registry do browser-use — `src/controller/custom_controller.py` · `CustomController`
✓ Registro dinâmico de ferramentas MCP no registry de ações, com nome mcp.servidor.ferramenta — `src/controller/custom_controller.py` · `register_mcp_tools`
✓ Converte JSON Schema de ferramentas LangChain/MCP em modelos Pydantic dinâmicos — `src/utils/mcp_client.py` · `create_tool_param_model`
✓ Fábrica de LLMs por provedor (OpenAI, Anthropic, Ollama, DeepSeek etc.) com tratamento do reasoning_content do DeepSeek R1 — `src/utils/llm_provider.py` · `get_llm_model`
✓ Cliente MCP multisservidor via langchain_mcp_adapters apenas configurado e iniciado — `src/utils/mcp_client.py` · `setup_mcp_client_and_tools`
✗ Agente de deep research como aba do marketplace, sem lógica própria além da UI — `src/agent/deep_research/deep_research_agent.py` · `deep_research_agent`
