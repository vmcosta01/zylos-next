# Comparação do zylos com a nova leva de concorrentes (2026-12-01)

**Pedido do Victor (2026-12-01):** comparar o zylos com Claude Desktop, Codex, Hermes Agent, Orca, herdr, "claude duets", "grok bots", "dots openai", "muse meta" e mais alguns, usando o agente espectro, para descobrir o que ainda falta e colocar todos como concorrentes no plano.

**Status:** os 16 itens foram aprovados pelo Victor em 2026-12-02 e viraram a fase F32 (`docs/PLANO-100.md` e `docs/TRACKRECORD.md`). Nada implementado ainda.

## 1. Como foi feito

| Etapa | Quem fez | Onde está |
|---|---|---|
| Rascunho factual por repositório | GhostCLI (`gpt-6-astra`), no PC do Victor | `docs/reverse-engineering/rascunhos-ghost/` |
| Conferência no código (corrigiu 8 a 15 afirmações por repositório, de 40 a 70 conferidas) | agente `analisador-espectro`, no PC do Victor, clones `--depth 1`, sem executar código dos alvos | `docs/reverse-engineering/<repo>-report.md` |
| Fichas curtas (uma por relatório, 20 no total) | GhostCLI (`gpt-6-astra`) | `docs/reverse-engineering/fichas-concorrentes-2026-12-01.md` |
| Produtos fechados (sem código para o espectro) | pesquisa web nas páginas oficiais | `docs/reverse-engineering/fechados-web-2026-12-01.md` e seção 2.3 abaixo |
| Cruzamento com o zylos e itens priorizados | Claude, conferindo o código do zylos no `master` (`ec29323`) e os PRs abertos | este arquivo |

**Como os nomes foram lidos:**
- "claude duets" = CopilotKit **OpenDuet**.
- "dots openai" = CopilotKit **OpenDots**.
- "muse meta" = o **agente Muse da Meta** (setembro de 2026, sobre o modelo Muse Spark). Não é o `openmuse` da CopilotKit. O relatório do `openmuse` mostra que o produto se chama OpenFuse.
- "grok bots" = `awesome-grok-bot` (uma lista de 182 prompts, sem código) e `xai-org/grok-build` (o agente de código).
- Concorrentes que eu escolhi a mais: **Gemini CLI**, **opencode**, **Goose**, **Google Antigravity** e **Cursor 3**.

**Ressalvas:**
1. Nenhum relatório passou por auditoria isolada (juiz diferente de quem gerou).
2. Só rodou a lente de repositório do espectro. As lentes que exigem executar o alvo ficaram de fora.
3. A lista de bloqueio local impediu ler os módulos de credenciais de codex, orca e opencode. Esses pontos estão marcados `[NÃO-VERIFICADO]` nos relatórios.
4. Contagens de testes foram feitas por grep, sem rodar.
5. OpenDuet, OpenDots e openmuse estão **descontinuados** e foram fundidos no **CopilotKit/OpenBot**. Os relatórios de 29/11 continuam válidos como referência de ideias. O alvo vivo agora é o OpenBot, que ainda não foi analisado (proposta 4.4).

## 2. O que cada concorrente faz de diferente

Esta seção traz só o que importa para o zylos. Os detalhes e as fontes, com arquivo e linha, estão nos relatórios.

### 2.1 Projetos abertos desta rodada

| Concorrente | O que é | O que tem de marcante |
|---|---|---|
| **Codex** (openai/codex, Rust, 177 crates) | Agente de código CLI/TUI e servidor de app | Sandbox nativo do SO (Seatbelt no macOS; bubblewrap + seccomp no Linux; Windows) com política de execução em Starlark. **Guardian**: revisor automático de aprovações, com subagentes e quadro de evidências. Memória em duas fases, numa pasta versionada em git. Code mode e plugins em V8 isolado. Controle remoto pelo celular via relay. |
| **Hermes Agent** (Nous, Python) | Agente pessoal que "se melhora" | Depois de cada turno, uma revisão em segundo plano grava skills e memória sem quebrar o cache do prompt. Curador de skills roda quando o agente está ocioso: consolida e arquiva, nunca apaga. Chamada programática de ferramentas (o modelo escreve Python que chama ferramentas por RPC). Aprovação em camadas, com pisos que não se negociam e juiz LLM. Subagentes em worktree. Catálogo de plugins com SHA fixo, sem atualização automática e com consulta ao OSV antes de subir um servidor MCP. 21 canais de mensagem. |
| **Orca** (stablyai, Electron + Rust) | IDE para muitos agentes de CLI em paralelo | Um worktree por agente. Cliente ACP de vários dialetos, que sincroniza os servidores MCP do computador em cada agente. Bots com "alma" e memória em Markdown, editáveis no desktop e no celular. Relay do celular com criptografia ponta a ponta. Plugins com consentimento por impressão digital. |
| **herdr** (Rust) | Gerenciador de terminais para agentes de código | Mantém os terminais dos agentes vivos em segundo plano. Detecta o estado de 17 agentes (trabalhando, esperando você) por manifests TOML. Live handoff: passa os terminais para um servidor novo numa atualização sem matar os processos. API de socket com cerca de 128 métodos. |
| **Gemini CLI** (Google, TypeScript) | Agente de terminal | Motor de política em TOML com 5 camadas. Sandbox nativo no Windows (token restrito + Job Object). "Conseca": política allow/deny gerada por LLM a cada pedido. Memória automática (um subagente minera as sessões e propõe patches). ACP, A2A e MCP. Roteamento de modelo por classificador local. |
| **opencode** (TypeScript + Rust) | Agente de código local (terminal, desktop, web) | **Juiz de objetivo**: só aceita "terminei" com evidência de ferramenta ("dizer que acabou não é evidência"). Scanner de permissão de shell que entende o comando, inclusive PowerShell. Daemon de PTY em Rust. Usa o Claude Code como provedor. Todas as funções internas são plugins. |
| **Goose** (Block, Rust) | Agente geral (código, pesquisa, automação) | Acesso remoto P2P sem abrir portas (iroh, identidade ed25519, allowlist dos dois lados). É ao mesmo tempo servidor e cliente ACP. Code mode em JS. Inferência local no próprio processo, emulando chamada de ferramenta. Revisor adversarial de permissões. Receitas reutilizáveis com cron. |

### 2.2 Projetos da rodada de 29/11 que o Victor citou

| Concorrente | O que importa agora |
|---|---|
| **OpenDuet** ("claude duets") | Um computador isolado por bot (Chromium, shell e arquivos). Aprovação em quatro modos (permitir, pré-aprovado, perguntar, passar para a pessoa) com políticas em CEL que falham fechadas. Egress por bot. Resumo matinal e triagem de e-mail agendados. |
| **OpenDots** ("dots openai") | Um "computador" virtual por especialista, com permissões de navegador, arquivos e shell auditadas, e a pessoa pode assumir. Memória injetada inteira no prompt (sem busca). Edição de página com revisão humana antes de salvar. |
| **openmuse / OpenFuse** | Tarefas duráveis com lease em SQL e fencing. **Ações externas presas a um hash, com claim atômico e estado `outcome_unknown`**, para não repetir um envio depois de uma queda. Cofre AES-256-GCM. Defesa contra SSRF em três camadas. |
| **grok-build** e **awesome-grok-bot** ("grok bots") | grok-build: memória entre sessões com consolidação "Dream"; checkpoints e rewind com worktree por clonagem copy-on-write; Landlock/Seatbelt/seccomp; ACP. awesome-grok-bot: só prompts, mas o padrão de "rascunho e aprovação antes de agir" confirma a direção do zylos. |

### 2.3 Produtos fechados (pesquisa web)

| Concorrente | O que tem de marcante |
|---|---|
| **Claude Desktop / Cowork** (v4.16336, 03/11/2026) | Trabalha em pastas escolhidas e entrega para revisão. Divide tarefas grandes em partes paralelas e tem um painel de tarefas em segundo plano. Navegador próprio num painel lateral, que importa cookies do Chrome, Edge ou Firefox. Uso do computador com permissão por aplicativo. **Tarefas agendadas que tentam de novo por cerca de 3,5 h se o provedor cair.** Iniciar e acompanhar pelo celular, com a tarefa seguindo na nuvem com o notebook fechado. Admin limita pastas, ferramentas e hosts de rede. |
| **Codex app** (OpenAI, atualização de 16/04/2026) | Vários agentes usando o computador em segundo plano, com cursor próprio, sem atrapalhar a pessoa. Navegador embutido em que dá para comentar direto na página. **O agente agenda trabalho para si e acorda dias depois com o contexto da conversa.** Memória de preferências e correções. Sugestão de "por onde começar o dia". Worktree por conversa. |
| **Google Antigravity** | Agent Manager separado do editor, com vários agentes assíncronos. **Artefatos de verificação** (lista de tarefas, plano, capturas, gravação do navegador): a pessoa comenta no artefato e o agente incorpora sem parar. Políticas de autonomia (segura, revisão, agente decide, personalizada). Base de conhecimento que o próprio agente alimenta. |
| **Cursor 3** (02/04/2026) | Janela de agentes com todos os agentes locais e de nuvem numa barra lateral. Agentes de nuvem devolvem demo e capturas. **Passa uma sessão do local para a nuvem e de volta.** Agentes iniciados pelo celular, Slack, GitHub e Linear. Marketplace de plugins, incluindo marketplaces privados. |
| **Meta Muse** (agente, 09/2026) | Persegue metas longas com o app fechado e volta só para pedir aprovação. Envia e-mail, reserva e preenche formulários. **VM dedicada por usuário, com um agente "Sentinel" separado que controla tudo o que sai para a internet.** Compra com cartão de uso único. Memória com "esquecer" pontual. Funciona pelo WhatsApp. |

## 3. Onde o zylos já está à frente ou empatado

Conferido no código do `master` e nos PRs abertos. Esses pontos não viram item novo.

- **Governança e evidência**: aprovação única canônica (F15), egress com lista e detecção de injeção (`zylos-egress`), Sentinel, cápsulas de evidência (`zylos-proof`), trilha de auditoria. Nenhum concorrente aberto tem tudo isso junto. Codex e Hermes chegam perto só na aprovação.
- **Code mode**: F30 (PR #87) já cobre o que Codex (V8), Goose (JS), Hermes (Python por RPC) e opencode (interpretador próprio) fazem. Esta rodada confirma a direção do F30.
- **ACP nos dois sentidos e A2A**: F27 (PR #91). Goose, Gemini CLI, Raven e Orca têm partes disso. O zylos fecha os dois sentidos mais o A2A.
- **MCP servidor com aprovação**: F27A (PR #89).
- **Projetos com coordenador**: F31 (PR #84), na linha do Claude Code e do Cowork.
- **Celular**: F29 (PR #92) com app Android pareado e controle do aparelho, que nenhum desta lista faz (Orca e Codex só acompanham pelo celular).
- **Tudo em Rust, local e sem nuvem obrigatória**: OpenDuet, OpenDots e openmuse dependem do CopilotKit Intelligence na nuvem. Muse, Cursor e Cowork precisam de nuvem para seguir com o notebook fechado.

## 4. Itens novos propostos (aguardando ok do Victor)

Prioridade: **P0** = barato e protege ou destrava muita coisa; **P1** = diferencial forte; **P2** = bom, mas pode esperar.
Cada item diz onde encaixa no plano, para não duplicar o que já está em andamento.

### P0

| # | Item | De quem veio | Onde o zylos está hoje | Encaixe | Aceite mensurável |
|---|---|---|---|---|---|
| **32.1** | **Marcador de conteúdo não confiável com nonce por chamada** | Raven (`wrap_untrusted`) | `marcar_nao_confiavel` em `crates/zylos-agente/src/lib.rs:1244` usa a etiqueta fixa `<conteudo_externo nao_confiavel="sim">`. Uma página pode forjar o fechamento `</conteudo_externo>` e escrever fora da cerca | F14 / F26.1 | Teste com página que contém `</conteudo_externo>` e instruções: o modelo continua tratando tudo como conteúdo externo; nonce de 128 bits diferente a cada chamada |
| **32.2** | **Revisor automático de aprovações** (modo "inteligente") | Codex (Guardian), Hermes, Raven (`smart`), Goose | Toda ação marcada para aprovação vai para a pessoa | F15 (nova linha 15.10) | Um juiz LLM (modelo diferente do que agiu) resolve pedidos de risco baixo e médio com justificativa gravada na evidência. **Pisos fixos nunca passam pelo juiz** (apagar, pagar, enviar para fora, segredos). Banco de 100 comandos: 0 liberação indevida nos 30 perigosos e pelo menos 60% dos seguros resolvidos sem a pessoa. Desligado por padrão |
| **32.3** | **Juiz de objetivo por evidência** | opencode (`/goal`), Codex (`goal`) | `zylos-verification` tem juiz, mas o laço aceita "terminei" do modelo | F14 (laço) ou F31 (estado "pronta para revisão") | A execução só passa para concluída quando o juiz encontra evidência de ferramenta (teste rodou, arquivo existe, página respondeu). Em 20 tarefas com conclusão falsa semeada, o juiz barra pelo menos 18 |
| **32.4** | **Ações externas idempotentes** | openmuse/OpenFuse | `zylos-task-durability` retoma a tarefa, mas uma ferramenta que envia e-mail ou mensagem pode repetir depois de uma queda | F21 / F25 | Chave de idempotência por efeito externo, com claim atômico e estado `resultado_desconhecido`. Teste de caos: matar o processo no meio do envio e retomar resulta em 1 envio, não 2 |

### P1

| # | Item | De quem veio | Onde o zylos está hoje | Encaixe | Aceite mensurável |
|---|---|---|---|---|---|
| **32.5** | **Sandbox nativo do sistema, sem Docker nem WSL** | Codex, Gemini CLI, grok-build | `zylos-sandbox` tem Docker, WASM e WSL (F17). Não há Landlock, seccomp, Seatbelt nem token restrito do Windows | F17 (nova etapa 17.10 a 17.12) | Linux: Landlock + seccomp; macOS: Seatbelt; Windows: token restrito + Job Object. O mesmo teste de fuga do F17 passa nos três sem Docker. Em Rust (crates `landlock`, `seccompiler`, `windows`) |
| **32.6** | **Aprendizado em segundo plano e curador de memória e skills** | Hermes (revisão por turno e curador), Gemini CLI (subagente que propõe patches de memória), Codex (memória em duas fases versionada em git), grok-build ("Dream") | F22 dá busca semântica; F25 25.1e minera skills a partir de rastros. Não há consolidação periódica nem proposta automática de patch de memória | F22 + F25 (25.1e) | Tarefa noturna no daemon (F20): lê as conversas do dia, propõe patches de memória e de skill como diff para aprovar, arquiva e nunca apaga. Memória do bot numa pasta versionada em git (desfazer qualquer mudança). Em 30 dias de uso simulado, a acurácia de recordação no conjunto do F22 não cai |
| **32.7** | **O bot agenda a si mesmo e acorda com o contexto** | Codex app, Claude Desktop (agendadas com nova tentativa), Muse, Raven (motor proativo) | Há cron nos fluxos e pulso na Empresa, mas o bot não marca "volte nisto em 3 dias com esta conversa" | F20 (daemon) + F31 | Ferramenta `agenda.acordar_em(quando, motivo)` com o contexto da conversa. Se o provedor cair, tenta de novo com recuo por até 4 h e avisa se falhar. Teste: agendar para daqui a 2 min, reiniciar o PC e o bot retoma |
| **32.8** | **Política declarativa em arquivo, com testes** | Gemini CLI (TOML, 5 camadas), Codex (Starlark com exemplos), OpenDuet (CEL que falha fechado) | Permissões por bot no `bot.toml` e regras no código | F14 / F16 | `politicas.toml` por instalação, projeto e bot (camadas com precedência), com exemplos "deve permitir / deve negar" validados no carregamento. `zylos-cli politicas testar`. Regex de tempo linear |
| **32.9** | **Integridade de plugins, skills e servidores MCP** | Hermes (SHA fixo, sem atualização automática, OSV antes do MCP), Orca e Gemini CLI (consentimento preso ao hash do conteúdo) | Skills e MCP instalam sem hash fixo | F27A + catálogo do F25 | Cada item instalado guarda o SHA-256 do conteúdo; mudou o conteúdo, pede consentimento de novo. Antes de subir MCP por `npx` ou `uvx`, consulta o OSV (avisos `MAL-*`) e falha fechado quando o OSV responde que há aviso |
| **32.10** | **Painel de agentes paralelos com worktree e rewind** | Codex app, Cursor 3, Antigravity, Orca, grok-build | F31 tem conversas no projeto; F27 usa worktree só na delegação a Claude Code e Codex | F31 + F23 | Conversa de código no projeto ganha worktree próprio, diff para revisar e checkpoints com voltar no tempo (reaproveita o time-travel do 25.1c). Barra lateral com estado de todas as conversas. Aceite: 4 conversas em paralelo no mesmo repositório sem conflito, e voltar a um checkpoint restaura arquivos e conversa |
| **32.11** | **Comentar no artefato sem parar a execução** | Antigravity, Codex app (comentar na página), Cursor (demos) | Cápsulas de evidência e capturas existem, mas só para ver depois | F23 + F19 | A pessoa comenta numa captura, no plano ou no diff de uma execução em andamento, e o comentário entra como orientação no próximo passo do agente. Teste E2E no desktop |

### P2

| # | Item | De quem veio | Encaixe | Aceite |
|---|---|---|---|---|
| **32.12** | **Acesso remoto fora da rede local, sem abrir portas** | Goose (iroh P2P), Orca e Codex (relay com criptografia ponta a ponta) | F29 (o pareamento hoje é por Wi-Fi local) | Celular fora de casa aprova uma execução do PC por P2P (iroh, em Rust) sem porta aberta no roteador e sem servidor de terceiros guardando o conteúdo |
| **32.13** | **Terminais vivos para agentes de terceiros** | herdr (detecção de estado por manifests, live handoff), opencode (daemon de PTY) | F27 (agentes externos) | Agentes de CLI chamados pelo zylos rodam num PTY que sobrevive ao fechar a janela; o cockpit mostra "esperando você" detectado por manifest; atualizar o zylos não mata os terminais |
| **32.14** | **Navegador do desktop com cookies importados** | Claude Desktop, Codex app | F19 (G) / `zylos-browser-persistent` | Importar a sessão do Chrome ou Edge (com consentimento e só leitura do perfil) para o perfil persistente do bot |
| **32.15** | **Cartão de uso único para compras do agente** | Meta Muse (Link/Stripe) | F21/F25, depois de decisão do Victor | Só com decisão explícita; nenhuma compra sem aprovação por item |
| **32.16** | **Roteador por classificador com memória de recompensa** | Gemini CLI, Raven (KNN) | Critério extra do 25.1k | Em 200 tarefas, custo menor que o modelo fixo com qualidade igual ou melhor |

### 4.4 Pesquisa que falta

- **CopilotKit/OpenBot**: é para onde OpenDuet, OpenDots e openmuse foram. Vale uma rodada do espectro antes do bloco 25.1j (CopilotKit).
- **Auditoria isolada** destes 7 relatórios (juiz diferente, como o `agente-auditar`) antes de usar algum número deles como aceite.

## 5. Ordem que eu recomendo

1. **32.1** (meio dia, fecha uma brecha real de injeção).
2. **32.4** e **32.3** (barato, evita envio duplicado e "terminei" falso).
3. **32.2** (reduz o número de aprovações sem abrir mão dos pisos).
4. **32.5** (tira a dependência de Docker/WSL para isolar no Windows, que é onde o Victor usa).
5. **32.7**, **32.6**, **32.10**, **32.11** junto com F20, F22, F31 e F23.
6. **32.8**, **32.9**, e depois a fila P2.

Itens 32.1 a 32.4 cabem num PR cada. O 32.5 é uma etapa nova do F17.
