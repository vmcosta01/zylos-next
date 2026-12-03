> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# andrewyng/openworker — relatório espectro

## Veredito (uma frase)
Código Python de produção com um laço de agente excepcionalmente completo — governança em camadas (motor de permissões + revisores automáticos + classificador read-only + caminhos protegidos), concorrência por risco, roteador de provedores e compaction com validação de qualidade — que vale como desenho a portar para o Rust do zylos, não como dependência.

## O que o repositório faz de verdade (lido no código)

1. **TurnEngine com concorrência por risco** — um turno atravessa muitas iterações modelo↔ferramenta; chamadas de baixo risco (leituras, buscas) rodam concorrentes, escritas e shell ficam estritamente ordenadas. Aprovação é fora de banda, via `approver` assíncrono injetado (`coworker/engine.py`, `TurnEngine`).

2. **Resumo de fim de turno do que rodou sem perguntar** — `_summarizes_turn` envolve o gerador do turno e emite um evento `TURN_SUMMARY` listando toda ação com `approval_origin` em `gate_tier`/`reviewer` (rodou sem cartão), logo antes do evento que encerra o turno, como índice (call id, nome, origem, efeito, status), não como cópia (`coworker/engine.py`, `_summarizes_turn`).

3. **Outcomes de aprovação duráveis e escalonados** — `ApprovalOutcome` cobre `ONCE`, `ALWAYS_TOOL`, `ALWAYS_COMMAND`, `ALWAYS_DOMAIN`, `ALWAYS_SITE` (o site entra na lista do sandbox), `READONLY_SESSION`, `ALWAYS_TRUST` (regra "não perguntar" por ferramenta MCP, revogável), `THIS_RUN` (confiança só até o fim da execução) e `SUPERSEDED` (`coworker/engine.py`, `ApprovalOutcome`).

4. **Piso de segurança que nenhum modo ultrapassa** — `protected_paths()` impede que qualquer ferramenta escreva nos arquivos que governam o próprio sistema de permissões (`config.toml`, `risk_overrides.json`, `workspace_trust.json`, `coworker.db`, `secrets.json`), e `_PROTECTED_IN_PROJECT` lista caminhos do projeto que executam depois (`.git/hooks/`, workflows de CI, `conftest.py`, `.cargo/config.toml`, `AGENTS.md`, `sitecustomize.py`): escrever neles é comando adiado, nunca auto-aprovado (`coworker/permissions.py`, `protected_paths` / `_PROTECTED_IN_PROJECT`).

5. **Análise de comandos compostos que falha fechada** — separadores (`&&`, `||`, `;`, `|`, `|&`, `&`, quebra de linha) dividem o comando e cada parte é verificada sozinha; construtores opacos (substituição, redirecionamento, expansão) desqualificam o prefixo; executores por argumento (`xargs`, `env`, `sudo`, `docker`, `npx`) e interpretadores com código inline (`python -c`) nunca recebem voto de um prefixo; flags perigosas (`-exec`, `-delete`, `-fprint`) bloqueiam (`coworker/permissions.py`, `_split_commands` / `_is_prefix_eligible`).

6. **Classificador read-only por sessão, com contrato explícito** — só leitura do sistema de arquivos local; rede excluída de propósito (comando de rede auto-aprovado é canal de exfiltração sob injeção); allowlist de flags por programa (flag não revisada rejeita); pipelines onde cada estágio precisa classificar; detecção de expansão shell consciente de aspas; PowerShell com conjunto fechado de cmdlets; o mesmo parse que aceita nomeia os arquivos lidos (`coworker/readonly.py`, `SHELLS` / `_stages` / `_Spec`).

7. **Revisores automáticos tipo decisões sim/não** — além do revisor do modelo de sessão, há "OpenAI Decisions" e "TypeSafe Jev": a ação vira perguntas pequenas ("o usuário pediu isto?", "age em alvo diferente do nomeado?", "lugar parecido demais?") com probabilidades combinadas em código, cortes congelados em conjunto de desenvolvimento, falha fechada, e o juiz nunca lê conteúdo não confiável (`coworker/decision_reviewer.py`, `DECISIONS_QUESTIONS`).

8. **Disjuntor do revisor com semântica de sequência** — após 5 negações seguidas, a auto-aprovação pausa pelo resto do turno e as cartas voltam ao humano; comentário registra por que o acumulativo antigo rebaixava turnos longos demais (`coworker/engine.py`, `_REVIEWER_TRIP` / `_REVIEWER_PAUSED_TEXT`).

9. **Nudge de truncamento** — resposta cortada no limite de tokens de saída, sem chamada de ferramenta, não é resposta: o motor empurra o modelo a agir (no máximo 2 vezes) e depois encerra como "truncated"; um stub substitui o bloco de pensamento parcial sem assinatura, que o provedor rejeitaria ao reenviar (`coworker/engine.py`, `MAX_TRUNCATION_CONTINUATIONS` / `TRUNCATION_NUDGE` / `TRUNCATION_STUB`).

10. **Cache de prompt preservado contra o contexto volátil** — o bloco de contexto por turno (que carrega um relógio) vai como mensagem própria no fim, aberta por `<system-context>`, para o ponto de quebra do cache ficar no último bloco estável (`coworker/engine.py`, `EPHEMERAL_CONTEXT_OPEN`).

11. **Roteador de provedores por prefixo** — `ProviderRouter` é o único cliente entregue às sessões; `ollama:llama3.3` despacha ao cliente Ollama, id sem prefixo ao padrão; clientes construídos sob demanda dos perfis de segredo, cacheados com `invalidate()` por mudança de config; prefixo do provedor padrão é removido na canonicalização, e dois pontos que não são provedor conhecido (ex. tag de versão do Ollama) não confundem o parser (`coworker/providers/router.py`, `ProviderRouter` / `canonical_model`).

12. **Compaction com validação de qualidade, não só gatilho** — gatilho `min(80% da janela, teto)`; resumo estruturado em 8 seções com tamanho mínimo e checagem dos marcadores antes de aceitar; primeira mensagem do usuário fixada inteira (é o mandato da sessão); imagens/PDFs cobrados por custo estimado e não por base64 (evita recompactar sempre); transcrição integral gravada em arquivo e nomeada no bloco (`coworker/compaction.py`, `CompactionState`, `SUMMARY_MIN_CHARS`, `_USER_PIN_MAX_TOKENS`).

13. **Memória com diretriz de quando lembrar e modo desligado honesto** — `_MEMORY_GUIDANCE` ensina escopo (global vs. workspace), viés conservador, tópicos sensíveis só com pergunta, dedupe via `memory_update`/`memory_forget`; quando desligada, injeta um aviso explícito ("pare de aprender, não de lembrar") porque sem ele o modelo fingia salvar via todo list — observado ao vivo (`coworker/agent.py`, `_MEMORY_GUIDANCE` / `_MEMORY_OFF_NOTICE`).

14. **Gateway de mensagens como roteador de entrada fino** — allowlist por plataforma antes de tudo; remetentes não autorizados são estacionados (não descartados) para permitir "permitir e entregar" em um passo; respostas de Inbox com token `[ow:<id>]` são consumidas pelo resolvedor e não viram turno novo; cliques de botão recusados recebem feedback efêmero; `supports_interactive` impede degradar um prompt de botões para texto sem resposta possível (`coworker/connectors/gateway.py`, `Gateway`).

15. **Autoridade que sobrevive à sessão nunca é auto-aprovada** — ferramentas que deixam instruções ou tarefas para depois (`save_skill`, criar/atualizar/apagar tarefa agendada) têm piso: o revisor automático nunca as limpa, porque o efeito cai depois que quem autorizou saiu da sala (`coworker/permissions.py`, `PERSISTENT_AUTHORITY_TOOLS`).

## Mecanismos que valem para o zylos

- **Camadas de decisão com piso invariável.** Onde: `permissions.py` (`protected_paths`, `PERSISTENT_AUTHORITY_TOOLS`). Por quê: o zylos tem F14 e 37.4, mas o insight é estrutural — distinguir "regra de modo" de "piso" (não muda nunca, nem sob bypass), e definir pisos por *efeito adiado* (arquivo que executa depois), não só por risco imediato.
- **Perguntas pequenas + combinação em código como revisor.** Onde: `decision_reviewer.py` (`DECISIONS_QUESTIONS`). Por quê: o 32.2 pode sair de "modelo julga em prosa" para "modelo responde sim/não por aspecto, código combina"; mais testável, mais barato, falha fechada natural.
- **Concorrência por classe de risco no turno.** Onde: `engine.py` (docstring do `TurnEngine`). Por quê: latência sem ampliar superfície de escrita; cabe como regra do executor de chamadas no laço do agente.
- **Nudge de truncamento + estado "truncated" distinto.** Onde: `engine.py` (`MAX_TRUNCATION_CONTINUATIONS`). Por quê: reasoning consumindo todo o orçamento de saída é falha comum e silenciosa; hoje o zylos terminaria o turno como concluído.
- **Bloco efêmero separado para o cache de prompt.** Onde: `engine.py` (`EPHEMERAL_CONTEXT_OPEN`). Por quê: o 37.7 precisa exatamente disto — separar o que muda por turno do prefixo estável.
- **Resumo fim-de-turno como índice.** Onde: `engine.py` (`_summarizes_turn`). Por quê: transparência barata de "o que rodou sem perguntar" sem duplicar o livro de evidências (14.4/14.5).
- **Classificador read-only com contratos por flag e por shell.** Onde: `readonly.py` (`SHELLS`, `_stages`, `_Spec`). Por quê: reduz fadiga de aprovação em sessões de leitura sem abrir exfiltração; conecta ao 15.5/15.7.
- **Gateway de canais: estacionar, não descartar.** Onde: `connectors/gateway.py` (`Gateway._on_inbound`, `deliver_interactive`, `supports_interactive`). Por quê: o 15.8 e os canais ganham dois detalhes que faltam: remetente desconhecido vira item de "permitir e entregar", e plataforma sem botões não recebe pergunta que ninguém consegue responder.
- **Honestidade no modo desligado de memória.** Onde: `agent.py` (`_MEMORY_OFF_NOTICE`). Por quê: desligar aprendizado exige avisar o modelo, senão ele narra falsas gravações.
- **Compaction com barra de qualidade e mandato fixado.** Onde: `compaction.py` (`SUMMARY_MIN_CHARS`, `_USER_PIN_MAX_TOKENS`, `carries_outside`). Por quê: o 35.8 e a compactação do 37.6 podem adotar "primeira mensagem do usuário nunca é resumida" e a checagem de marcadores.

## O que já existe no plano do zylos

- Modos nomeados de permissão → **37.4** e **14.1**; egress e mascaramento → **14.3**/**35.7** (não duplicar: o openworker faz egress via sandbox de rede, não por mascaramento).
- Outcomes duráveis (sempre-ferramenta, regras lembradas, expiração) → **15.5**, **15.6**, **15.7**; aprovação fora do cockpit → **15.8**; bypass por sessão → **34.15**.
- Sandbox nativo por SO → **17.10**–**17.12** e **32.5**; perfis de rede → **17.9**/**34.23** parcialmente; o detalhe que falta ao 17.8/17.12 é "site aprovado entra na lista do sandbox" (`ALWAYS_SITE`).
- Roteador por prefixo de modelo e cache de clientes → **28.1**–**28.6** (28A); cache de prompt com bloco efêmero → **37.7** (a mecânica do `EPHEMERAL_CONTEXT_OPEN` é o "como").
- Memória persistente com diretriz de escrita e dedupe → **22.5**, **32.6**, **34.20**; o aviso de modo desligado é um acréscimo ao 22.5, não item novo.
- Revisor automático → **32.2**; o esquema "perguntas sim/não combinadas em código" é o *como* do 32.2, não item novo; juiz por evidência → **32.3** (reaproveitar as 20 tarefas como conjunto de avaliação).
- Compactação → **35.8**, **37.6**; a regra "mandato nunca resumido" e a checagem de marcadores entram nesses itens.
- Rastro/observabilidade → **14.4**–**14.6**, **23.9**; o `TURN_SUMMARY` como evento tipado cabe no **14.5** sem novo item.
- Resiliência de turno, cartão de status único → **34.10**.

## O que construir no zylos (como e por quê)

O que segue não está no índice, mesmo com leitura generosa.

1. **Piso de arquivos protegidos como camada separada do modo.** Crate: `zylos-permissions` (ou `governanca.rs`), módulo `pisos.rs`. Passos: (a) tabela estática de caminhos do sistema que governam permissões (config, cofre, banco de aprovações) e de caminhos do projeto que executam depois (hooks de git, workflows de CI, `conftest.py`, `.cargo/config.toml`, `AGENTS.md`, `build.rs`, os próprios binários do zylos); (b) checagem antes da decisão de modo, em qualquer ferramenta de escrita; (c) teste que tenta auto-aprovar escrita em cada caminho e espera negação. Risco: a lista é específica de ecossistema — a do openworker é Python/Node/git; a do zylos precisa do lado cargo/rustc. ~2 dias.

2. **Classificador read-only de comandos por sessão.** Crate: módulo em `zylos-ferramentas::shell`, com specs declarativas por programa (flag aceita, tipo de valor, operandos). Passos: tokenizer consciente de aspas, pipeline em que cada estágio precisa classificar, versão PowerShell para Windows em primeiro lugar, nomes de arquivos lidos devolvidos para validação contra a raiz da sessão. Risco: manutenção da tabela de flags; mitigar começando com 10 programas (git, rg, ls/dir, cat/type, find-like, cargo em modo leitura). ~4 dias.

3. **Nudge de truncamento + estado `truncated`.** Crate: `zylos-agente` (laço do turno). Passos: no fim de resposta com `finish_reason=length` sem chamada de ferramenta, injetar mensagem curta de nudge (máx. 2), substituir bloco de raciocínio parcial por stub antes de reenviar, encerrar como `truncated` depois. Risco: baixo. ~1 dia.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.1 | P0 | 2 d | Piso de caminhos protegidos (sistema e "executam depois") acima de qualquer modo, inclusive bypass | Teste tenta escrever em cada caminho da tabela com bypass ligado; todos negados; lista revisada inclui cargo/AGENTS.md/hooks/binários do zylos |
| F39.2 | P1 | 4 d | Classificador read-only por sessão com specs por programa, pipeline por estágio e PowerShell | Comando `git status && rg -n x` roda sem cartão; `find . -delete` e `curl` nunca classificam; cada aceito lista os arquivos lidos dentro da raiz |
| F39.3 | P1 | 1 d | Nudge de truncamento (máx. 2) e fim de turno como `truncated` | Teste com resposta cortada sem ação: turno não termina "concluído"; reasoning parcial nunca reenviado cru |

(O revisor por perguntas sim/não não entra como item: já é o 32.2; incorporar o *como* lá.)

## Licença e riscos de reaproveitamento
MIT — reaproveitamento livre, inclusive como referência literal de desenho. O código é Python async; tudo vira desenho, não cópia. Riscos: (a) as listas de segurança (`_PROTECTED_IN_PROJECT`, specs do read-only, perguntas do revisor) embutem anos de decisões de dono — portar a *estrutura*, refazer o *conteúdo* para o ecossistema Rust/Windows do zylos; (b) os revisores automáticos têm limites documentados por eles mesmos (nomes parecidos de workspace passam; comandos copiados de conteúdo não confiável são invisíveis a todos os revisores) — não tratar como substituto da aprovação humana; (c) a tabela PSL gerada é MPL 2.0; se vier, mantenha separada.

## Recomendação (uma linha)
Portar os três mecanismos acima (piso de caminhos, classificador read-only, nudge de truncamento) com prioridade ao piso de caminhos; o resto confirma o que o plano já cobre (32.2, 37.7, 35.8).

## Conferência automática das âncoras

23 caminhos citados; não encontrados na árvore: `config.toml`, `risk_overrides.json`, `workspace_trust.json`, `secrets.json`, `.cargo/config.toml`, `AGENTS.md`, `sitecustomize.py`. 57 símbolos citados; todos achados nos arquivos lidos.
