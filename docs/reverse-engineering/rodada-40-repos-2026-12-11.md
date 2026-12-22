# Ideias de 40 repositórios para o zylos (proposta F56, 2026-12-11)

**Status:** aprovada pelo Victor em 2026-12-11 (os 17 itens); seção F56 no `PLANO-100.md`.
**Créditos:** cada item cita o repositório de origem. O zylos só aproveita ideias, reescritas em Rust. Nenhum código é copiado (alguns repositórios são GPL/AGPL: Dulus, itsaplan; deles só a ideia).

## Como foi feito

- Os 40 repositórios foram clonados no commit de hoje (lista e commits nas fichas). Para cada um foi montado um pacote do **código** (árvore completa + até ~460 KB dos arquivos centrais, sem testes, imagens e lockfiles), não só o README.
- **Fichas:** GLM-5.3 na GhostCLI, uma conversa nova por repositório, com o índice do plano do zylos ao lado para não repetir o que já existe. Fichas em `docs/reverse-engineering/rodada-40-repos/`.
- **Rascunho da proposta:** GPTAstra. **Conferência no código do zylos** (`master` 9ac3058): busca nos crates de cada ideia. Achados da conferência: o laço já detecta chamadas repetidas e oscilação (F40.1, `zylos-agente/src/assinaturas.rs`); o conserto de JSON de ferramenta cortado já existe (F39.13, `zylos-pensar/src/falhas.rs`); o sandbox já tem um cofre de marcadores de segredo por host (`zylos-sandbox/src/segredos.rs`), mas ele **não está ligado** a nenhum executor nem a um proxy de saída; não existe pool de chaves por provedor, nem "aviso só quando ausente", nem origem/validade nas memórias. Itens que o zylos já tem saíram da lista.
- **Revisão:** Opus 5.5. **Auditoria:** Fable 5.2 (resultado no fim).

## Resumo em uma página

São **17 itens, total estimado de 58 dias**, em 5 temas. Só 1 é urgente (P0):

- **56.2 Recibo para gravar memória ou skill (P0).** Com o autoaprendizado (F33) ligado, uma página ou arquivo malicioso pode convencer o agente a gravar uma "lição" falsa que fica para sempre. O recibo prova que o que vai ser gravado veio de verdade da conversa.

Os de maior retorno depois dele: **56.1 site vira conector** (o zylos aprende a API de um site navegando nele uma vez), **56.4 turnos dobráveis** (menos tokens em sessões longas; o repositório relata 31,8% menos turnos no Terminal-Bench 2.1), **56.9 rodízio das 3 chaves GhostCLI** e **56.6 revisão de PR com prova no próprio PR** (ajuda a fila de merge).

---

## Tema A: segurança e memória confiável

### 56.2 Recibo para gravar memória ou skill · P0 · 2 dias
- **O que é:** antes de gravar um aprendizado, uma memória ou uma skill, o zylos exige um recibo: o trecho da conversa de onde veio (posição + hash). Sem recibo, ou com recibo de outra conversa, a gravação é recusada.
- **De onde vem:** trailhq/Trail-Code (`src/skills/save-gate.ts`, `src/skills/receipts.ts`).
- **Como no zylos:** estende o recibo de execução da 35.1 (uma assinatura digital por execução) para o portão de escrita da memória (`zylos-memory-system/src/write_gate.rs`, que já exige "cápsula de evidência") e para o curador de skills da F33. O recibo aponta para o rastro da execução.
- **Por que vale:** bloqueia a injeção que vira lição permanente, o pior caso do autoaprendizado.
- **Pronto quando:** gravação sem recibo falha; recibo de outra sessão falha; recibo com hash que não bate falha; gravação legítima passa.

### 56.3 Memória com origem e prazo de validade · P1 · 3 dias
- **O que é:** cada memória diz de onde veio (o Victor disse / veio de uma fonte / o agente deduziu / resumo) e até quando vale. Memória vencida aparece com aviso "confira antes de usar".
- **De onde vem:** joacod/self-context (`scripts/vault_utils.py`), KevRojo/Dulus (`memory/scan.py`).
- **Como no zylos:** campos novos em `zylos-memory-system` (migração versionada) e aviso na busca; o cockpit mostra a origem.
- **Por que vale:** evita que uma dedução errada do agente seja tratada como ordem do Victor.
- **Pronto quando:** memória com validade de 1 dia volta com aviso depois de 25 h; "deduzido" aparece diferente de "o Victor disse" no cockpit.

### 56.12 Proxy de saída que injeta a credencial real · P1 · 4 dias
- **O que é:** o código que roda no sandbox só recebe um marcador falso; um proxy no lado de fora troca o marcador pela chave real, e só para os sites permitidos. Junto: regras de "negar" por cima de permissões largas; a política nova só vale depois de passar numa bateria de testes obrigatória (no OpenShell, um verificador formal); cada decisão do proxy fica no log com a versão da política que a tomou; e um aviso quando uma credencial passaria por tráfego que o proxy não inspeciona.
- **De onde vem:** scoutapp/corral (`sandbox/allowlist-proxy/main.go`, `host/proxy-addon.py`), ai-openshell/openshell (`crates/openshell-credential-issuer/`, `crates/openshell-core/src/proposals.rs`).
- **Como no zylos:** ligar o cofre de marcadores que já existe (`zylos-sandbox/src/segredos.rs`) aos executores e a um proxy no `zylos-egress`.
- **Por que vale:** se o código do sandbox for malicioso, ele não consegue ler nem vazar a chave.
- **Pronto quando:** dentro do sandbox, `env` e arquivos só mostram o marcador; a chamada à API permitida funciona; a mesma chamada para outro site sai sem a chave e fica no log.

## Tema B: gastar menos tokens

### 56.4 Turnos dobráveis e grafo de trabalho · P1 · 5 dias
- **O que é:** o próprio modelo pode "dobrar" turnos antigos (resposta + ferramentas + resultados) em uma linha e desdobrar quando precisar, sem perda. Ele também mantém um pequeno grafo com objetivo, achados e hipóteses.
- **De onde vem:** XMUDeepLIT/Self-Context (`src/self_context/engine/graph.py`, `engine/proxy/native_history.py`). O repositório relata 31,8% menos turnos no Terminal-Bench 2.1.
- **Como no zylos:** no estado de compactação (44.5) e no contexto em camadas (35.8), em `zylos-agente/src/contexto.rs`. Cada mecanismo pode ser desligado para medir (A/B do 52.8).
- **Por que vale:** sessões longas são onde mais se gasta.
- **Pronto quando:** em 20 tarefas longas, tokens caem pelo menos 20% sem cair o acerto; desdobrar devolve o texto exato.

### 56.16 Pacote de reforços pequenos do laço · P1 · 6 dias
Sete ajustes curtos, cada um com teste próprio:
- **ID inventado:** contar erros "esse id não existe" entre lotes e encerrar o turno com mensagem honesta (OpenMonoAgent, `ArtifactReadGuard.cs`).
- **Busca sem progresso:** várias rodadas de leitura sem nenhum fato novo encerram a busca (OpenCursor, `agent/retrievalProgress.ts`). Complementa a detecção de repetição que já existe (F40.1).
- **Humano assumiu:** quando o Victor mexe no navegador ou terminal que o agente usa, o agente para na hora (ego-lite, `ego-errors.ts`).
- **Só para a tela:** ferramentas cuja saída vai só para o Victor, sem voltar ao modelo (Dulus, `tool_registry.py`).
- **Resultado compacto:** listas grandes voltam resumidas; o completo só se pedido (itsaplan, `apps/api/src/mcp/compact.ts`).
- **Heartbeat x cron:** uma rodada proativa periódica em lote, separada do agendamento de hora exata (QwenPaw, `HEARTBEAT.md`).
- **Código com estado:** sessão Python/JS que guarda variáveis entre chamadas (agent-infra/sandbox, `session_id`).
- **Pronto quando:** cada um tem um teste que falha antes e passa depois.

### 56.13 Harness mínimo como régua · P2 · 3 dias
- **O que é:** um modo "cru" (prompt curto + só bash) para rodar os mesmos benchmarks e ver quanto cada camada do zylos ajuda ou atrapalha. Junto, um rastro sem perda que reconstrói exatamente cada pedido ao modelo.
- **De onde vem:** microsoft/FreeHand (`src/freehand/runtime/agent.py`, `runtime/calltrace.py`). A Microsoft diz que esse harness mínimo bate Codex e Claude Code em 5 benchmarks.
- **Como no zylos:** opção nos benchmarks da F25/F36.
- **Por que vale:** impede que o zylos acumule camadas que custam tokens e não ajudam.
- **Pronto quando:** relatório A/B nas tarefas padrão mostra custo e acerto dos dois modos.

## Tema C: o zylos faz mais coisas

### 56.1 Site vira conector · P1 · 5 dias
- **O que é:** o zylos navega num site uma vez (ou observa o Victor navegando), grava as chamadas que o site faz por trás e gera uma ferramenta tipada que usa essas chamadas direto, sem abrir navegador de novo. Antes de aceitar, ele precisa rodar a ferramenta de verdade e registrar isso por uma ferramenta própria de "verifiquei" (no original, `report_client_verified`), em vez de deduzir o sucesso pela saída de comandos.
- **De onde vem:** kalil0321/reverse-api-engineer (`src/reverse_api/auto_engineer.py`, `verification_mcp.py`).
- **Como no zylos:** captura das chamadas do site (um arquivo HAR, que é a gravação do tráfego de rede) no `zylos-browser`, geração via `zylos-cli-skill-gen`, a ferramenta nova entra como mod com permissões (F41) e passa pela aprovação.
- **Por que vale:** tarefas repetidas em sites viram chamadas rápidas e baratas, sem gastar tokens com páginas.
- **Pronto quando:** em 3 sites de teste (pelo menos 2 deles simulados localmente, para o teste não depender da internet), a ferramenta gerada repete a ação sem navegador e o registro de verificação existe.

### 56.11 Aprender com as sessões dos outros agentes do PC · P2 · 4 dias
- **O que é:** o zylos lê, só no PC do Victor, as sessões de Claude Code, Codex e Cursor e propõe memórias e skills. Nada entra sem o Victor aprovar item por item.
- **De onde vem:** asymptote-labs/agent-beacon (`pkg/asymptoteobserve/learning_skill.go`), Dpro-at/Girru (`skills/computer-discovery/SKILL.md`).
- **Como no zylos:** importador no autoaprendizado (F33), usando o recibo do 56.2 e a origem do 56.3. Nada sai do PC.
- **Por que vale:** o Victor já trabalha muito com esses agentes; as lições ficam perdidas.
- **Cuidado:** essas sessões podem ter dados de clientes e chaves. O importador roda só no PC, mascara credenciais antes de qualquer chamada a modelo, e nada disso vai para o repositório (que é público) nem para logs de CI.
- **Pronto quando:** importa 10 sessões de teste com chaves falsas plantadas; nenhuma chave aparece em nada que sai do PC nem nas propostas; cada item mostra a origem; e nada é gravado sem aprovação.

### 56.10 Avisar só quando o Victor está ausente · P1 · 2 dias
- **O que é:** se o cockpit ou o app estão abertos e em uso, os avisos não vão para o Telegram/celular. Só vão quando ele está ausente há mais de 90 s.
- **De onde vem:** agentverse-os/AgentVerse-OS (`cloudd/src/agents.rs`).
- **Como no zylos:** presença por sinal periódico do cockpit/desktop no gateway; os canais consultam antes de enviar.
- **Pronto quando:** com o cockpit ativo, nenhum aviso chega ao Telegram por 5 min; ao sair, o próximo chega em até 10 s.

### 56.7 Especificação com mudanças revisáveis · P2 · 4 dias
- **O que é:** antes de programar algo grande, o zylos escreve o que muda na especificação (acrescenta, altera, remove, com cenários "quando/então"), o Victor aprova, e só depois o código é feito e conferido contra isso.
- **De onde vem:** Fission-AI/OpenSpec (`src/core/artifact-graph/`, `skills/openspec-*.md`).
- **Como no zylos:** junto do modo plano (37.4) e do contrato de etapa (45.1).
- **Pronto quando:** uma mudança de teste passa por proposta → aprovação → código → verificação, e a especificação final fica atualizada.

### 56.8 Um catálogo único de operações · P2 · 5 dias
- **O que é:** cada operação do zylos é declarada uma vez (nome, permissão, risco) e daí saem a API HTTP e o MCP. O MCP só repassa para a API real.
- **De onde vem:** langbot-app/LangBot (`src/langbot/pkg/api/application/service_operations.py`), croffasia/itsaplan (`apps/api/src/mcp/dispatch.ts`).
- **Como no zylos:** gateway + `zylos-mcp-servidor`. Junto: cada execução fixa a versão exata do mod/skill que usou, para um reinício não trocar a versão no meio (LangBot, `sdk/src/langbot_plugin/skill_store.py`; reforço da F41).
- **Por que vale:** acaba com diferenças entre o que a API aceita e o que o MCP expõe.
- **Pronto quando:** uma operação nova declarada no catálogo aparece na API e no MCP com o mesmo teste.

## Tema D: revisão e fila de merge

### 56.6 Revisão com prova no próprio PR · P1 · 4 dias
- **O que é:** a revisão automática deixa no PR um marcador escondido com o veredito, quem revisou e o commit revisado. Um check do GitHub barra o merge se o commit atual não foi revisado, se teve só um revisor, ou se o veredito é "precisa discutir". O diff é dividido por assunto e cada parte revisada separadamente; a lista de arquivos ignorados mostra o motivo.
- **De onde vem:** spencermarx/open-code-review (`.github/scripts/ocr-review-gate.ts`), alibaba/open-code-review (`internal/agent/grouping.go`, `internal/agent/selection.go`).
- **Como no zylos:** `zylos-prs` + um workflow novo (que não roda no runner do PC, por o repositório ser público).
- **Por que vale:** a regra de revisão multimodelo de cada lote fica comprovada no PR, sem conferir à mão.
- **Pronto quando:** PR sem marcador, ou com marcador de commit antigo, fica vermelho; PR revisado por 2 modelos no commit atual fica verde.

### 56.5 Linha de base congelada para reescritas grandes · P1 · 4 dias
- **O que é:** antes de uma reescrita grande (assimilador, `/simplificar`, conversão Python→Rust), o zylos grava o estado e os resultados de teste atuais. Cada versão nova é conferida contra isso. Se um arquivo falha várias vezes, ele sugere "manter este como está".
- **De onde vem:** NVlabs/nanolize (`src/nanolize/baseline_guard.py`, `suggest.py`, `job_tools/joins.py`), lamalab-org/corral (`src/corral/core/commit.py`).
- **Como no zylos:** no assimilador (F33 trilha B) e no laço de melhoria (F36).
- **Pronto quando:** uma reescrita que muda um comportamento testado é barrada; imports quebrados entre código mantido e reescrito são apontados.

### 56.15 Regras de arquitetura no CI · P2 · 1 dia
- **O que é:** um check que barra quando um crate passa a depender de outro que não deveria (por exemplo, o cockpit puxando o sandbox).
- **De onde vem:** openvetta/open-vetta (`scripts/quality/check-package-boundaries.mjs`).
- **Como no zylos:** regras num arquivo + `cargo metadata` no CI.
- **Pronto quando:** um PR com dependência proibida falha com a regra citada.

## Tema E: operação

### 56.9 Rodízio das chaves GhostCLI · P1 · 2 dias
- **O que é:** o zylos usa as 3 chaves GhostCLI em rodízio. Se uma bate no limite, marca a espera que o provedor pediu (ou uma espera crescente, se ele não disser, como faz o sapper-v2 contra rajadas) e passa para a próxima, sem disparar todas de uma vez. Se todas acabam, para com um aviso claro.
- **De onde vem:** N1nEmAn/sapper-v2 (`docker/commander/watchdog.sh`), PawanOsman/OpenCursor (`packages/core/src/agent/provider.ts`).
- **Como no zylos:** `zylos-pensar` (hoje lê uma chave por provedor; a reação a limite já existe em `falhas.rs`).
- **Pronto quando:** limite simulado na chave 1 passa para a 2 sem erro; 3 chaves esgotadas geram um cartão, não uma cascata de falhas.

### 56.14 Testar a chave antes de salvar, e preços atualizados · P2 · 2 dias
- **O que é:** ao cadastrar uma integração, o zylos faz uma chamada grátis para ver se a chave funciona. A tabela de preços dos modelos se atualiza sozinha toda semana.
- **De onde vem:** croffasia/itsaplan (`packages/agent-tools/src/tools/*/verify.ts`, `scripts/update-model-prices.ts`).
- **Pronto quando:** chave errada é recusada na hora; a tabela de preços tem data de atualização.

### 56.17 Testes de teclado e acessibilidade no cockpit · P2 · 2 dias
- **O que é:** testes que conferem se menus, listas e abas do cockpit funcionam com teclado (setas, tab, digitar para buscar), não só cores e contraste.
- **De onde vem:** vercel-labs/ui (`packages/core/src/testing/check-pattern.ts`).
- **Como no zylos:** nos testes do cockpit (23.4/F26).
- **Pronto quando:** cada componente interativo do cockpit passa no teste do seu padrão.

---

## Os 40 repositórios

| Repositório | Veredito | Itens |
|---|---|---|
| StartupHakk/OpenMonoAgent.ai | garimpar | 56.16 |
| agent-infra/sandbox | garimpar | 56.16 |
| zed-industries/gpui | descartar | não trocar Leptos/Tauri; só método de benchmark |
| vercel-labs/ui | garimpar | 56.17 |
| langbot-app/langbot | garimpar | 56.8 |
| Dpro-at/Girru | garimpar | 56.11 |
| agentverse-os/AgentVerse-OS | garimpar | 56.10, 56.9 |
| citrolabs/ego-lite | garimpar | 56.16 |
| kalil0321/reverse-api-engineer | garimpar (forte) | 56.1 |
| andrew-babo/muse4ai | garimpar (fraco) | sem item: identidade com desfazer, escopo de ferramentas e leases ficam perto de F22, 14.2 e 32.10 |
| Fission-AI/openspec | garimpar | 56.7 |
| scoutapp/corral | garimpar (forte) | 56.12 |
| keyuraghao/corral | descartar | executores já cobertos (F17) |
| lamalab-org/corral | garimpar | 56.5 |
| walidboulanouar/loop-engineering | descartar | prática já coberta (42.5, 45.1) |
| agentscope-ai/QwenPaw | garimpar | 56.16 |
| goombalab/hnet | descartar | arquitetura de treino de modelo |
| CaraccioloFrancesco/HNet-GPT | descartar | protótipo com resultados suspeitos |
| h-network/h-cli | descartar | sem código |
| only-cli/oc | garimpar | reforço de 34.6/39.18 (ver nota) |
| voltagent/voltagent | descartar | zylos já cobre quase tudo |
| NVlabs/nanolize | analisar a fundo | 56.5 |
| trailhq/Trail-Code | garimpar (forte) | 56.2 |
| microsoft/FreeHand | garimpar | 56.13 |
| spencermarx/open-code-review | garimpar (forte) | 56.6 |
| alibaba/open-code-review | garimpar | 56.6 |
| crmne/zapfast | guardar | WhatsApp em Rust: rever na fase Meta, depois da F29 |
| openvetta/open-vetta | garimpar | 56.15 |
| croffasia/itsaplan | garimpar | 56.8, 56.14, 56.16 |
| bingreeky/JIT | guardar | pesquisa útil para o laço de evolução (F36) |
| N1nEmAn/sapper-v2 | garimpar | 56.9 |
| PawanOsman/OpenCursor | garimpar | 56.16, 56.9 |
| KevRojo/Dulus | garimpar | 56.3, 56.16 |
| asymptote-labs/agent-beacon | garimpar | 56.11 |
| joacod/self-context | garimpar | 56.3 |
| XMUDeepLIT/Self-Context | analisar a fundo | 56.4 |
| joshbotz/contextOS-personal | descartar | modelo de documentação |
| Agoragentic/agoragentic-desktop | descartar | ideias já cobertas (34.1, 35.1, 51.2) |
| ai-openshell/openshell | garimpar (forte) | 56.12 |
| cosmicstack-labs/mercury-agent-skills | descartar | catálogo genérico; opcional na F51 |

**Nota sobre only-cli/oc:** a ideia de "página ilegível por evidência" e de links numerados com orçamento de tokens cabe dentro dos itens 34.6 e 25.2 que já existem; não virou item novo.

## Revisão e auditoria

- **Revisão (Opus 5.5), 10 apontamentos, 10 aplicados:** ligação do 56.2 com o recibo da 35.1; ganho do 56.4 atribuído ao repositório; verificação de política e log por versão no 56.12; 56.16 passou de 4 para 6 dias; cuidado de privacidade no 56.11; testes do 56.1 sem depender da internet; espera do 56.9 especificada; travamento de versão de mod/skill (LangBot) no 56.8; veredito do muse4ai alinhado à ficha.
- **Auditoria (Fable 5.2), veredito "aprovar com correções", 8 apontamentos:** 5 aplicados (verificação explícita no 56.1, total de dias, siglas explicadas, privacidade no critério de pronto do 56.11, espera do 56.9). 2 conferidos e rejeitados: as âncoras `crates/openshell-core/src/proposals.rs` e `packages/core/src/agent/retrievalProgress.ts` existem nos clones (só não estavam nas fichas resumidas). 1 rejeitado: o 56.8 é uma proposta de desenho para o zylos, não uma descrição do itsaplan.
- Todas as 15 âncoras de arquivo citadas nos itens foram conferidas nos clones.
