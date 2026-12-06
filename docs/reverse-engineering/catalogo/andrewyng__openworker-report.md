> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# andrewyng/openworker — relatório espectro

## Veredito (uma frase)
Código Python de produção com um laço de agente excepcionalmente completo — governança em camadas (motor de permissões com pisos invariáveis + classificador read-only + caminhos protegidos), concorrência por risco, roteador de provedores e resumo de fim de turno — que vale como desenho a portar para o Rust do zylos, não como dependência.

## O que o repositório faz de verdade (lido no código)

1. **TurnEngine com concorrência por risco** — um turno atravessa muitas iterações modelo↔ferramenta; chamadas de baixo risco (leituras, buscas) rodam concorrentes, escritas e shell ficam estritamente ordenadas. Aprovação é fora de banda, via `approver` assíncrono injetado (`coworker/engine.py`, `TurnEngine`).

2. **Resumo de fim de turno do que rodou sem perguntar** — `_summarizes_turn` envolve o gerador do turno e emite um evento `TURN_SUMMARY` listando toda ação com `approval_origin` em `gate_tier`/`reviewer` (`_UNASKED_ORIGINS`), logo antes do evento que encerra o turno (`_TURN_ENDINGS`), como índice (call id, nome, origem, efeito, status, nota, exit code), não como cópia (`coworker/engine.py`, `_summarizes_turn`).

3. **Outcomes de aprovação duráveis e escalonados** — `ApprovalOutcome` cobre `ONCE`, `ALWAYS_TOOL`, `ALWAYS_COMMAND`, `ALWAYS_DOMAIN`, `ALWAYS_SITE` (o site entra na lista do sandbox), `READONLY_SESSION` (sessão inteira para comandos do classificador), `ALWAYS_TRUST` (regra "não perguntar" por ferramenta MCP, revogável), `THIS_RUN` (confiança só até o fim da execução, em memória) e `SUPERSEDED` (`coworker/engine.py`, `ApprovalOutcome`).

4. **Piso de segurança que nenhum modo ultrapassa** — `protected_paths()` impede que qualquer ferramenta escreva nos arquivos do state_dir que governam o próprio sistema de permissões (incl. `coworker.db`, que carrega as regras salvas de "sempre permitir"), e `_PROTECTED_IN_PROJECT` lista caminhos do projeto que executam depois (`.git/hooks/`, workflows e actions de CI, `.gitlab-ci.yml`, `pytest.ini`, `.pre-commit-config.yaml`, `.envrc`, `tox.ini`, `.git/config`, `.vscode/launch.json`, rc de npm/yarn, arquivos do mise): escrever neles é comando adiado, nunca auto-aprovado (`coworker/permissions.py`, `protected_paths` / `_PROTECTED_IN_PROJECT`).

5. **Análise de comandos compostos que falha fechada** — separadores (`&&`, `||`, `;`, `|`, `|&`, `&`, quebra de linha) dividem o comando e cada parte é verificada sozinha; construtores opacos (substituição, redirecionamento, expansão) desqualificam o prefixo; executores por argumento (`xargs`, `env`, `sudo`, `docker`, `npx`, `ssh`, `kubectl`) e interpretadores com código inline (`python -c`, `-EncodedCommand`) nunca recebem voto de um prefixo; flags perigosas (`-exec`, `-delete`, `-fprint`, `-fls`) bloqueiam, com cópia sincronizada do conjunto em `readonly.py` (`coworker/permissions.py`, `_split_commands` / `_is_prefix_eligible` / `_DANGEROUS_FLAGS`).

6. **Classificador read-only por sessão, com contrato explícito** — só leitura do sistema de arquivos local; rede excluída de propósito (comando de rede auto-aprovado é canal de exfiltração sob injeção); allowlist de flags por programa (flag não revisada rejeita); pipelines onde cada estágio precisa classificar (`_stages` rejeita todo operador exceto pipe simples); detecção de expansão shell consciente de aspas (`_has_unquoted_expansion`); PowerShell com conjunto fechado de cmdlets e conjunto de caracteres inseguros; o mesmo parse que aceita nomeia os arquivos lidos (`read_targets`) (`coworker/readonly.py`, `SHELLS` / `_stages` / `_Spec`).

7. **Disjuntor do revisor com semântica de sequência** — após 5 negações seguidas (`_REVIEWER_TRIP`), a auto-aprovação pausa pelo resto do turno e as cartas voltam ao humano; comentário registra por que o acumulativo antigo rebaixava turnos longos demais (`coworker/engine.py`, `_REVIEWER_TRIP` / `_REVIEWER_PAUSED_TEXT`).

8. **Nudge de truncamento** — resposta cortada no limite de tokens de saída (`finish_reason=length`), sem chamada de ferramenta, não é resposta: o motor empurra o modelo a agir (no máximo `MAX_TRUNCATION_CONTINUATIONS` = 2 vezes) e depois encerra como `truncated`; um stub substitui o bloco de pensamento parcial sem assinatura, que o provedor rejeitaria ao reenviar (`coworker/engine.py`, `MAX_TRUNCATION_CONTINUATIONS` / `TRUNCATION_NUDGE` / `TRUNCATION_STUB`).

9. **Cache de prompt preservado contra o contexto volátil** — o bloco de contexto por turno (que carrega um relógio) vai como mensagem própria no fim, aberta por `EPHEMERAL_CONTEXT_OPEN` (`<system-context>`), para o ponto de quebra do cache ficar no último bloco estável (`coworker/engine.py`, `EPHEMERAL_CONTEXT_OPEN`).

10. **Roteador de provedores por prefixo** — `ProviderRouter` é o único cliente entregue às sessões; `ollama:llama3.3` despacha ao cliente Ollama, id sem prefixo ao padrão; clientes construídos sob demanda dos perfis de segredo, cacheados com `invalidate()` por mudança de config; prefixo do provedor padrão é removido na canonicalização, e dois pontos que não são provedor conhecido (ex. tag de versão do Ollama) não confundem o parser (`coworker/providers/router.py`, `ProviderRouter` / `canonical_model` / `_bare`).

11. **Memória com diretriz de quando lembrar e modo desligado honesto** — `_MEMORY_GUIDANCE` ensina escopo (global vs. workspace), viés conservador, tópicos sensíveis só com pergunta, dedupe via `memory_update`/`memory_forget`; quando desligada, injeta `_MEMORY_OFF_NOTICE` explícito ("pare de aprender, não de lembrar") porque sem ele o modelo fingia salvar via todo list — observado ao vivo e registrado em comentário (`coworker/agent.py`, `_MEMORY_GUIDANCE` / `_MEMORY_OFF_NOTICE`).

12. **Gateway de mensagens como roteador de entrada fino** — allowlist por plataforma antes de tudo; remetentes não autorizados são estacionados via `on_unauthorized` (não descartados) para permitir "permitir e entregar" em um passo; respostas de Inbox com token `[ow:<id>]` são consumidas pelo `reply_resolver` e não viram turno novo; cliques de botão recusados recebem feedback efêmero (Slack, `reject_interaction` com checagem de `response_url`); `supports_interactive` impede degradar um prompt de botões para texto sem resposta possível (`coworker/connectors/gateway.py`, `Gateway._on_inbound` / `deliver_interactive` / `supports_interactive`).

13. **Autoridade que sobrevive à sessão nunca é auto-aprovada** — ferramentas que deixam instruções ou tarefas para depois (`save_skill`, criar/atualizar/apagar tarefa agendada) têm piso: o revisor nunca as limpa, nem para restringir, porque julgar intenção é exatamente o que um piso evita; o efeito cai depois que quem autorizou saiu da sala (`coworker/permissions.py`, `PERSISTENT_AUTHORITY_TOOLS`).

14. **Portão de Origin no sidecar local** — o socket loopback não tem autenticação, então a API só aceita `Origin` de origens conhecidas (webview do Tauri, localhost); pedidos sem `Origin` (curl, clientes nativos) passam; o WebSocket tem tetos de frame (16 MiB), de mensagem e taxa por conexão (`coworker/server/app.py`, `_ALLOWED_ORIGIN_RE` / `_origin_allowed` / `_WS_MAX_FRAME_BYTES`).

15. **Ambiente do sandbox sem segredos e com caches redirecionados** — `clean_environment` descarta variáveis cujo nome casar com o regex de segredo e as próprias variáveis do openworker; caches de npm/pip/go/yarn são movidos para pasta temporária do sandbox; credenciais entram só como cópias com proxy de allowlist (`coworker/sandbox/providers/seatbelt.py`, `clean_environment` / `_CACHE_VARIABLES`).

## Mecanismos que valem para o zylos

- **Camadas de decisão com piso invariável.** Onde: `permissions.py` (`protected_paths`, `PERSISTENT_AUTHORITY_TOOLS`). Por quê: o zylos tem F14 e 37.4, mas o insight é estrutural — distinguir "regra de modo" de "piso" (não muda nunca, nem sob bypass), e definir pisos por *efeito adiado* (arquivo que executa depois), não só por risco imediato.
- **Concorrência por classe de risco no turno.** Onde: `engine.py` (docstring do `TurnEngine`). Por quê: latência sem ampliar superfície de escrita; cabe como regra do executor de chamadas no laço do agente.
- **Nudge de truncamento + estado "truncated" distinto.** Onde: `engine.py` (`MAX_TRUNCATION_CONTINUATIONS`). Por quê: reasoning consumindo todo o orçamento de saída é falha comum e silenciosa; hoje o zylos terminaria o turno como concluído.
- **Bloco efêmero separado para o cache de prompt.** Onde: `engine.py` (`EPHEMERAL_CONTEXT_OPEN`). Por quê: o 37.7 precisa exatamente disto — separar o que muda por turno do prefixo estável.
- **Resumo fim-de-turno como índice.** Onde: `engine.py` (`_summarizes_turn`). Por quê: transparência barata de "o que rodou sem perguntar" sem duplicar o livro de evidências (14.4/14.5).
- **Classificador read-only com contratos por flag e por shell.** Onde: `readonly.py` (`SHELLS`, `_stages`, `_Spec`). Por quê: reduz fadiga de aprovação em sessões de leitura sem abrir exfiltração; conecta ao 15.5/15.7 e ao `READONLY_SESSION` do motor.
- **Gateway de canais: estacionar, não descartar.** Onde: `connectors/gateway.py` (`Gateway._on_inbound`, `deliver_interactive`, `supports_interactive`). Por quê: o 15.8 e os canais ganham dois detalhes que faltam: remetente desconhecido vira item de "permitir e entregar", e plataforma sem botões não recebe pergunta que ninguém consegue responder.
- **Honestidade no modo desligado de memória.** Onde: `agent.py` (`_MEMORY_OFF_NOTICE`). Por quê: desligar aprendizado exige avisar o modelo, senão ele narra falsas gravações.
- **Portão de Origin e tetos de WebSocket no sidecar local.** Onde: `server/app.py` (`_origin_allowed`, `_WS_RATE_LIMIT_COUNT`). Por quê: o gateway do zylos (F18/F20) também escuta no loopback; CORS não cobre WebSocket, e a mesma checagem vale.

## O que já existe no plano do zylos

- Modos nomeados de permissão → **37.4** e **14.1**; egress e mascaramento → **14.3**/**35.7** (não duplicar: o openworker faz egress via sandbox de rede com proxy de allowlist, não por mascaramento).
- Outcomes duráveis (sempre-ferramenta, regras lembradas, expiração) → **15.5**, **15.6**, **15.7**; aprovação fora do cockpit → **15.8**; bypass por sessão → **34.15**.
- Sandbox nativo por SO → **17.10**–**17.12** e **32.5**; perfis de rede → **17.9**/**34.23** parcialmente; o detalhe que falta ao 17.8/17.12 é "site aprovado entra na lista do sandbox" (`ALWAYS_SITE`).
- Roteador por prefixo de modelo e cache de clientes → **28.1**–**28.6** (28A); cache de prompt com bloco efêmero → **37.7** (a mecânica do `EPHEMERAL_CONTEXT_OPEN` é o "como").
- Memória persistente com diretriz de escrita e dedupe → **22.5**, **32.6**, **34.20**; o aviso de modo desligado é um acréscimo ao 22.5, não item novo.
- Revisor automático → **32.2**; juiz por evidência → **32.3**. (O rascunho citava perguntas sim/não combinadas em código e compaction com validação de qualidade; esses arquivos não estavam entre os exibidos, então nada disso se sustenta nesta leitura.)
- Rastro/observabilidade → **14.4**–**14.6**, **23.9**; o `TURN_SUMMARY` como evento tipado cabe no **14.5** sem novo item.
- Resiliência de turno, cartão de status único → **34.10**.
- Segurança do servidor local (CORS, tetos de WS, CSP) → **18.6** e **26.4**; o portão de Origin é acréscimo ao 18.6, não item novo.

## O que construir no zylos (como e por quê)

O que segue não está no índice, mesmo com leitura generosa.

1. **Piso de arquivos protegidos como camada separada do modo.** Crate: `zylos-permissions` (ou `governanca.rs`), módulo `pisos.rs`. Passos: (a) tabela estática de caminhos do sistema que governam permissões (config, cofre, banco de aprovações) e de caminhos do projeto que executam depois (hooks de git, workflows de CI, `pytest.ini`, `.pre-commit-config.yaml`, `build.rs`, os próprios binários do zylos); (b) checagem antes da decisão de modo, em qualquer ferramenta de escrita; (c) teste que tenta auto-aprovar escrita em cada caminho e espera negação. Risco: a lista é específica de ecossistema — a do openworker é Python/Node/git; a do zylos precisa do lado cargo/rustc. ~2 dias.

2. **Classificador read-only de comandos por sessão.** Crate: módulo em `zylos-ferramentas::shell`, com specs declarativas por programa (flag aceita, tipo de valor, operandos). Passos: tokenizer consciente de aspas, pipeline em que cada estágio precisa classificar, versão PowerShell para Windows em primeiro lugar, nomes de arquivos lidos devolvidos para validação contra a raiz da sessão. Risco: manutenção da tabela de flags; mitigar começando com 10 programas (git, rg, ls/dir, cat/type, find-like, cargo em modo leitura). ~4 dias.

3. **Nudge de truncamento + estado `truncated`.** Crate: `zylos-agente` (laço do turno). Passos: no fim de resposta com `finish_reason=length` sem chamada de ferramenta, injetar mensagem curta de nudge (máx. 2), substituir bloco de raciocínio parcial por stub antes de reenviar, encerrar como `truncated` depois. Risco: baixo. ~1 dia.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.1 | P0 | 2 d | Piso de caminhos protegidos (sistema e "executam depois") acima de qualquer modo, inclusive bypass | Teste tenta escrever em cada caminho da tabela com bypass ligado; todos negados; lista revisada inclui hooks de git, workflows de CI e binários do zylos |
| F39.2 | P1 | 4 d | Classificador read-only por sessão com specs por programa, pipeline por estágio e PowerShell | Comando `git status && rg -n x` roda sem cartão; `find . -delete` e `curl` nunca classificam; cada aceito lista os arquivos lidos dentro da raiz |
| F39.3 | P1 | 1 d | Nudge de truncamento (máx. 2) e fim de turno como `truncated` | Teste com resposta cortada sem ação: turno não termina "concluído"; reasoning parcial nunca reenviado cru |

## Licença e riscos de reaproveitamento
MIT — reaproveitamento livre, inclusive como referência literal de desenho. O código é Python async; tudo vira desenho, não cópia. Riscos: (a) as listas de segurança (`_PROTECTED_IN_PROJECT`, specs do read-only) embutem anos de decisões de dono — portar a *estrutura*, refazer o *conteúdo* para o ecossistema Rust/Windows do zylos; (b) `_psl_private.py` é gerado da Public Suffix List sob MPL 2.0 — se a ideia vier, mantenha o dado gerado separado do código MIT; (c) o classificador read-only é conveniência eleita pelo usuário sobre o fluxo de aprovação, não sandbox — não substitui 17.10–17.12.

## Recomendação (uma linha)
Portar os três mecanismos acima (piso de caminhos, classificador read-only, nudge de truncamento) com prioridade ao piso de caminhos; o resto confirma o que o plano já cobre (15.5–15.8, 32.2, 37.7).

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

- Todas as âncoras citadas existem no código exibido: `ApprovalOutcome` (com `ALWAYS_SITE`, `READONLY_SESSION`, `ALWAYS_TRUST`, `THIS_RUN`, `SUPERSEDED`), `_summarizes_turn`/`_UNASKED_ORIGINS`/`_TURN_ENDINGS`, `MAX_TRUNCATION_CONTINUATIONS`/`TRUNCATION_STUB`/`EPHEMERAL_CONTEXT_OPEN`, `_REVIEWER_TRIP`/`_REVIEWER_PAUSED_TEXT` em `engine.py`.
- `permissions.py` confirma `protected_paths()` (incl. `coworker.db`), `_PROTECTED_IN_PROJECT` (hooks, workflows/actions, `.gitlab-ci.yml`, `pytest.ini`, `.envrc`, `tox.ini`, `.vscode/launch.json`, rc de npm/yarn, mise), `_split_commands`, `_is_prefix_eligible`, `_DANGEROUS_FLAGS`, `PERSISTENT_AUTHORITY_TOOLS` — item 4 e 13 íntegros.
- `readonly.py` (`SHELLS`, `_stages`, `_Spec`, `_has_unquoted_expansion`), `gateway.py` (`_on_inbound`, `deliver_interactive`, `supports_interactive`, `on_unauthorized`), `router.py` (`canonical_model`, `_bare`, `invalidate`), `server/app.py` (`_ALLOWED_ORIGIN_RE`, `_WS_MAX_FRAME_BYTES`, rate limit), `seatbelt.py` (`clean_environment`, `_CACHE_VARIABLES`) e `agent.py` (`_MEMORY_GUIDANCE`, `_MEMORY_OFF_NOTICE`) sustentam os itens 5, 6, 8, 10–12, 14 e 15.
- Ressalva 1: a concorrência por risco (item 1) e o `read_targets` do item 6 descansam só em docstring/comentário — a implementação não aparece no trecho exibido.
- Ressalva 2: a "cópia sincronizada" `_FIND_BAD` em `readonly.py` é afirmada pelo comentário de `permissions.py`, mas não é visível no trecho de `readonly.py` (truncado).
- Ressalva 3: o item 7 (semântica de sequência do disjuntor) mostra a constante e o texto, mas não o acumulador de streak em si.
- Mapeamento contra o índice do zylos é correto: 37.4, 14.1, 14.4/14.5, 15.5–15.8, 17.10–17.12, 28.1–28.6, 32.2, 34.10/34.15, 37.7, 18.6/26.4 existem; nada dos itens propostos F39.1–F39.3 duplica o índice; honestidade do modo de memória como acréscimo ao 22.5 está bem calibrado.
- Licenças corretas: MIT no repositório e MPL 2.0 declarado no cabeçalho de `_psl_private.py` — o risco citado é real e bem formulado.
- Prioridades parecem proporcionais: P0 só para o piso de caminhos, coerente com a natureza de "piso invariável" confirmada no código.

## Conferência automática das âncoras

17 caminhos citados; não encontrados na árvore: `.gitlab-ci.yml`, `.pre-commit-config.yaml`, `.vscode/launch.json`. 71 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
