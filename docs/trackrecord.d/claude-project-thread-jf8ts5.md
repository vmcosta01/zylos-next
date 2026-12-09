### 2026-12-08 — Aceite com modelo real, rodada 1 (itens 🟡 com código no master)

Rodada de aceitação no PC Windows do dono, com o gateway e a CLI do `master` (933b4e44) em
modo local sem login, numa pasta de dados descartável (`ZYLOS_DADOS`), e modelos reais:
Gemini 2.5 Flash (até a cota diária acabar), NVIDIA Nemotron 3.5 Lightning, GhostCLI
(Claude Sonnet 5.5 nas línguas OpenAI e Anthropic) e um servidor de eco local que grava o corpo
exato mandado ao provedor (para conferir campos sem gastar). Nada de chave ou caminho do PC
neste registro.

Legenda desta rodada: ✅ passou com modelo real · ❌ falhou (correção no PR
[aceite-correcoes]) · 🟡 parcial ou não rodado (motivo na linha). O status oficial na tabela do
TRACKRECORD só muda na junção do lote, conforme a regra 2.

#### F37 — paridade com o Claude Code

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 37.20 | ✅ | `zylos -p` com `--saida texto` (saída "pronto", código 0), `json` (estado, motivo, gasto, código 0), `fluxo` (linhas `inicio`, `mensagem`, `mensagem`, `fim`), `--max-passos 1` (código 3, `limite_passos`) e `--modo plano` (código 2, para em `plano.apresentar`, nenhum arquivo criado). Defeito menor: as linhas `mensagem` do fluxo vinham sem o texto da mensagem (corrigido) |
| 37.10 | ✅ | `--esquema` com objeto `{cidade, populacao_milhoes}`: `resposta_estruturada` = `{"cidade":"Brasília","populacao_milhoes":2.8}`, código 0 |
| 37.8 | ❌ → corrigido | `--objetivo "obj.txt existe e contém ACEITE"` em `sem_perguntar`: o arquivo foi criado certo, mas a execução terminou `falhou / sem_evidencia`. Causa: o aviso da verificação antes de encerrar (F40.3) entra como fala da pessoa e o juiz só olhava as chamadas depois dele, então a escrita sumia. Teste novo `aviso_antes_de_encerrar_nao_apaga_a_escrita_feita` (mordida conferida: com a linha antiga ele falha na asserção certa) |
| 37.5 | ✅ | Execução real criou `p1.txt` e `p2.txt`; `GET /pontos` listou os 3 pontos com passo; `POST /voltar {passo:1, o_que:"codigo"}` apagou `p2.txt` e manteve `p1.txt` com "um" |
| 37.6 | ✅ | `GET /contexto` deu o relatório por parte (sistema, ferramentas, pessoa, resultados, raciocínio), limite 100000, os maiores resultados e o percentual; `POST /compactar {foco}` aceito |
| 37.11 | ❌ → corrigido | `GET /comandos?bot=` lista o comando do bot com corpo e argumentos, mas `zylos -p "/sauda Ana"` mandou o `/sauda` cru ao modelo: só o cockpit expandia. O `POST .../executar` passou a expandir (mesma regra do cockpit) |
| 37.12 | ✅ | Skill `contar-vogais` com `allowed-tools`: o modelo chamou `agente.delegar {skill}`, o subagente respondeu `VOGAIS=8` para "paralelepipedo" |
| 37.13 | ✅ | Agente declarado `agentes/leitor.md` (só `arquivos.ler`/`listar`): delegado a criar um arquivo, respondeu com o marcador do papel e recusou; nenhum arquivo criado |
| 37.17 | ✅ | `/revisao calc.py` virou o roteiro; o modelo chamou `git.status`, leu o arquivo, delegou a `revisor-codigo` por lente (correção, segurança) e devolveu a tabela com o defeito `or True` na linha 5 |
| 37.21 | ✅ | `zylos sessao exportar` trocou `OPENAI_API_KEY=...` e `password=...` por `[segredo removido]`; `importar` criou sessão nova com 3 mensagens (aviso + 2) e o link `zylos://sessao/<id>` |
| 37.23 | ✅ | `--modelo eco-openai/modelo-trocado`: o provedor recebeu `model: "modelo-trocado"`. Com teto de gasto e modelo sem preço, a execução é recusada antes de rodar (422, mensagem clara) |
| 37.24 | ✅ | `raciocinio: "alto"`: Anthropic recebeu `thinking: {type: adaptive, display: summarized}`; OpenAI recebeu `reasoning_effort: "high"` |
| 37.26 | ✅ (parte) | Conversa `temporaria: true`: o modelo não viu nenhuma ferramenta `memoria.*`. Edição com versões navegáveis não rodada (é do cockpit) |
| 37.27 | ✅ | `interruptores.web=false`: as ferramentas `navegador.*` (11 menções) e `web.*` saíram da lista. Observação: as descrições de `http.ler` e `programa.executar` ainda citam `web.ler`/`zylos.web.buscar` como exemplo |
| 37.7 | 🟡 | O corpo Anthropic leva `cache_control` (2 marcas). A taxa de acerto real não deu para medir: a GhostCLI devolve cache 0. Pelo eco, o corpo OpenAI-compatível não leva `prompt_cache_key` (pelo código, só o provedor nativo leva) |
| 37.25 | 🟡 | `rapido: true` com provedor compatível não manda `speed`/`service_tier`, como o código prevê ("compatíveis ficam de fora"). Conferir de verdade exige chave da Anthropic ou da OpenAI nativas |
| 37.4 | 🟡 | `--modo plano`, `sem_perguntar` e `automatico` funcionam pela CLI; o seletor do cockpit não foi aberto nesta rodada |
| 37.14 | 🟡 | O modelo preferiu `codigo.executar` a pôr o processo no fundo; rodar de novo pedindo `testes.rodar` com `esperar_s` |
| 37.1, 37.3, 37.3 (tela), 37.9, 37.15, 37.19 | 🟡 | não rodados nesta rodada |

#### F39 e F40

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| F39.21 | ✅ | Arquivo de 6000 linhas (159 mil caracteres): a leitura voltou como `<<ccr:...>>` com 2645 caracteres; o modelo chamou `contexto.recuperar` com a faixa de linhas e respondeu certo (registro 4321 = 30247). A primeira chamada misturou `busca` com `de/ate` e foi recusada com mensagem clara |
| F39.8 | ✅ (parte) | No teto de passos o motivo vem com nome (`limite_passos`, "chegou ao limite de 1 passos sem terminar"); custo alto e "sem progresso" não provocados nesta rodada |
| F40.3 | ✅ | O aviso "verificação antes de encerrar" apareceu depois de uma escrita e pediu `testes.rodar` (é o que expôs o defeito do 37.8) |
| F39.37, F39.77+79, F39.109, F40.1, F40.2, F40.4 a F40.13 | 🟡 | não rodados nesta rodada |

#### F27 — agentes de código e ACP

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 27.14 | ❌ → corrigido | `zylos doutor` achou `claude` mas disse "codex não encontrado": no Windows o Codex do npm é `codex.cmd` e o processo só acha `.exe` sem extensão. O caminho padrão passou a varrer o PATH na ordem do `PATHEXT` |
| 27.15 | ✅ | `zylos-cli acp --bot <bot>` por stdio: `initialize` devolveu versão 1, `loadSession`, capacidades de prompt e `agentInfo` |
| 27.20 | ✅ (parte) | `session/new` com pasta absoluta devolveu a sessão e os modos (Perguntar, Editar...); `load`, `cancel` e `set_mode` não rodados |
| 27.21 | ❌ → corrigido | `session/prompt` real terminou com `stopReason: end_turn`, mas o raciocínio do modelo saiu como `agent_message_chunk` (o editor mostraria o pensamento como resposta) e a resposta final saiu duas vezes. Agora o raciocínio vai como `agent_thought_chunk` |
| 27.12 | ✅ | `codigo.delegar_claude` parou pedindo aprovação com tarefa, pasta e permissões antes de rodar |
| 27.9 | 🟡 | Aprovada, a delegação abriu o Claude Code, que recusou a `ANTHROPIC_API_KEY` do ambiente deste PC ("Invalid API key"). Depende do dono: chave válida no ambiente do gateway ou login do Claude Code sem a variável |
| 27.10 | 🟡 | depende da correção do 27.14 (o Codex não era achado) |
| 27.11, 27.26 | 🟡 | sem Antigravity nem Gemini CLI neste PC |
| 27.27 | 🟡 | sem Zed/JetBrains/Neovim/Emacs neste PC |
| 27.13, 27.16, 27.22, 27.25 | 🟡 | não rodados nesta rodada |

#### F31 — projetos com coordenador

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 31.2 | ✅ (parte) | `POST /empresas` criou o projeto; `GET/POST /projetos/:nome/chat` e `GET /projetos/:nome` responderam com conversas, estados e contagem "precisa de você" |
| 31.3, 31.4 | ✅ | Pedido grande no chat: o coordenador abriu a conversa 1 ("Criar relatorio.txt") sem esperar, com cargo, estado `precisa_de_voce` e aviso no chat de que espera uma aprovação na caixa |
| 31.9 | ✅ (parte) | Pergunta rápida no chat foi respondida ali, sem abrir conversa. A resposta do modelo trouxe um erro de conta que ele mesmo corrigiu na mesma frase: é do modelo, não do zylos |
| 31.1, 31.5 a 31.8 | 🟡 | a cota do Gemini acabou no meio do teste (HTTP 429); não rodados |

#### Achados de ambiente e menores (sem correção neste lote)

- O juiz de evidência lê "os testes não rodaram" como afirmação de que rodaram: a negação só é
  procurada antes do sujeito. Não corrigido aqui (mexer na regra pode deixar passar alegação
  falsa); fica para uma tarefa própria com casos de ouro.
- Groq `gpt-oss-120b` recusa o pedido por limite de tokens por minuto (8000 < ~14 mil do prompt
  do zylos), e o zylos relata como "passou do limite de contexto do modelo": o 413 de taxa não é
  de contexto.
- A pasta dos modelos de embedding caía em `.zylos\modelos` relativo à pasta atual quando o
  ambiente passado não tinha a casa (corrigido no mesmo PR de correções).

#### Não rodados nesta rodada (precisam de algo que este PC não tem)

19.D5 e 20.3 (macOS/Linux), 20.2 (serviço do Windows exige administrador), 24.2a, 28.8, 30.10,
33.14 a 33.16, 34.x, 36.8, C0, 38.2 a 38.4, 29.B1 a 29.C3 (celular), 31.5 a 31.8.

#### Conferência depois das correções (mesmo PC, binários do PR de correções)

- 37.8: o mesmo pedido com `--objetivo` terminou `concluida` (código 0).
- 37.11: `zylos -p "/sauda Ana"` respondeu `SAUDACAO-ACEITE para Ana`, o texto do comando.
- 37.20: a linha `mensagem` do fluxo traz `"texto":"pronto"`.
- 27.14: `zylos doutor` mostra `codex codex-cli 0.147.0: pronto`.
- 27.21: o prompt ACP real mandou `agent_thought_chunk` (raciocínio) e um só `agent_message_chunk` com `144`.

### 2026-12-08 — Aceite com modelo real, rodada 2

Mesmo PC e mesma montagem, já com as correções da rodada 1. Modelo principal: NVIDIA
Nemotron 3.5 Lightning (a GhostCLI voltou a responder, mas levava 20 a 45 s por pedido).

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 37.3 | ✅ | `ganchos.toml` do bot com regra `antes_ferramenta` em `arquivos.escrever` (comando que sai com 2 para `proibido.txt`); sem aprovação a regra não vale (a escrita só pediu aprovação); depois de `zylos ganchos aprovar --sim --bot`, a escrita foi barrada com o nome da regra e o arquivo não existe |
| 37.9 | ✅ | `[modelos] conselheiro = "eco-openai/conselho-forte"`: `conselheiro.perguntar` chegou ao provedor com esse modelo. O modelo principal inventou a resposta do conselheiro ("Paris") quando o eco devolveu "ok": é do modelo |
| 37.14 | ❌ → corrigido | `testes.rodar` num projeto npm dava "program not found" no Windows (`npm` é `npm.cmd`). Depois da correção: foi para o fundo como `p1` após `esperar_s: 2`, `processo.ler` trouxe as 8 linhas e `FIM-LENTO`, código 0 |
| 37.15 | ✅ (parte) | `programa.executar` em JavaScript fez 4 `zylos.agente.delegar` ao mesmo tempo (4 chamadas, 13 s). O modelo esqueceu o `return` e o resultado voltou `null`; uma rodada teve um subagente que passou de 120 s no provedor |
| 37.19 | ✅ | `POST /execucoes/:id/orientar` com uma execução rodando: a orientação entrou como mensagem e a execução terminou com `ORIENTADO` |
| F39.77 | ✅ | Dois `POST .../executar` ao mesmo tempo com a mesma `Idempotency-Key`: um 202 e um 409 ("o mesmo pedido ainda está rodando"), uma execução só |
| F40.1 | ✅ (parte) | Três `relogio.agora` iguais em seguida: o resultado trouxe "você fez esta mesma chamada 3 vezes seguidas... na 5ª a execução para" |
| F40.4, F40.10, F40.12 | ❌ → corrigido | Com `[contexto] limites_ambiente/catalogo_memoria/experiencia = true`, nada disso chegava ao modelo nas execuções do gateway: só o `Agente::executar` da biblioteca chamava esses passos, e o gateway usa `executar_existente`. Teste novo pelo caminho do gateway (mordida conferida: os dois testes dos limites falham sem a correção) |
| 28.8 | ✅ | Petstore 3 importada por URL: 19 ferramentas `api.petstore.*`, base relativa `/api/v3` resolvida pela origem, efeito por método; `api.petstore.find_pets_by_status` real devolveu HTTP 200 dentro do invólucro de conteúdo externo |
| 31.5 | ✅ | `humano.perguntar` com `recomendada: 0`, `consequencia` por opção e `sem_volta: true`; a execução parou em `aguardando_resposta` (código 2) |
| 31.6 | ✅ | `POST /projetos/:nome/presenca` na volta deu `estava_fora: true` e um resumo único ("Precisa de você (1): ..."); a segunda chamada logo depois, `estava_fora: false` e sem resumo |
| 27.20, 27.22, 27.25 | ✅ | Cliente ACP: `session/set_mode` aceito; `session/request_permission` respondido pelo cliente liberou `arquivos.escrever` (arquivo criado com `ACP-OK`), com `tool_call` e `tool_call_update`; `session/cancel` no meio de um prompt longo deu `stopReason: cancelled`; `session/load` numa conexão nova reenviou o histórico (`user_message_chunk`, `agent_message_chunk`) |
| 27.10 | 🟡 | Com a correção do `codex.cmd`, a delegação abriu o Codex CLI, que recusou: o modelo configurado na conta pede uma versão mais nova do Codex CLI. O zylos mostrou o erro do Codex sem inventar resultado. Depende de atualizar o Codex CLI neste PC |
| 29.B1 a 29.B6, 38.2 a 38.4 | ✅ (testes) | `cargo test -p zylos-gateway --lib relay` (37 ok) e `--lib celular` (14 ok); sem celular de verdade, o pareamento físico fica para depois |
| 29.C1 | ✅ (testes) | `cargo test -p zylos-mobile` (29 ok) |

Achado sem correção nesta rodada (precisa de decisão de desenho): a verificação antes de
encerrar (F40.3) conta `codigo.executar` e `programa.executar` como "mudou arquivo", então uma
pergunta respondida com um cálculo em código acaba pedindo `testes.rodar` (e, sem aprovação,
para esperando alguém). Visto em 28.8 e 37.15.

Ainda não rodados: 37.1, 37.4 (seletor), 37.7 (acerto de cache real), 37.25, 27.9 (chave do
Claude Code), 27.11, 27.13, 27.16, 27.26, 27.27, 30.10 (benchmark de 20 tarefas x 3 modelos),
31.1, 31.7, 31.8, 31.9 (noturno), 33.14 a 33.16, 34.x, 36.8, C0, F39.8 (custo/sem progresso),
F39.37, F39.109, F40.2, F40.5 a F40.9, F40.11, F40.13, 19.D5, 20.2, 20.3, 24.2a, 29.C2, 29.C3.

### 2026-12-08 — Aceite com modelo real, rodada 3 (pausada a pedido do dono)

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 27.9 | ✅ | Com o gateway de teste apontando o Claude Code para a GhostCLI (como o Claude Code do dono já faz), `codigo.delegar_claude` pediu aprovação, o Claude Code tirou o `or True` de `calc.py`, o diff esperou a segunda aceitação (`codigo.aplicar_delegacao`) e só então foi aplicado na pasta real |
| 33.16 | ✅ | `cargo xtask deriva`: 362 documentos auditados; pegou um caminho para arquivo de outro ramo no registro de correções (corrigido) e a catraca ficou "nenhuma deriva nova" |
| 31.9 | ✅ | Exemplo `14_coordenador_de_projeto` com modelo real: 4 de 4 (pergunta rápida sem conversa, pedido grande abre conversa, estado final certo, resumo junta os avisos) |
| F39.8 | ✅ | Noturno local: o `zylos-portao` leu 11 execuções gravadas e deu os motivos com nome (custo, trabalho repetido, sem progresso, sucesso das ferramentas) e "portão: passou" |
| 30.10 | ❌ meta | `11_codigo_modo`, NVIDIA Nemotron 3.5 Lightning, 3 repetições, preço real do modelo no teto (`ZYLOS_TESTE_PRECO_ENTRADA=0.1`, `_SAIDA=0.4`; o preço pessimista padrão, de US$ 15/M, fazia quase toda tarefa bater no teto de US$ 0,30): um passo +21% de tokens (meta: até +10%); vários passos −0% de tokens, −17% de voltas, −2% de tempo, acerto 15/21 contra 17/21 (meta: −50%, −30%, −25%); dados grandes −31% de tokens, −40% de tempo, acerto 9/15 contra 6/15. O benchmark media só 17 das 20 tarefas (corrigido no PR de correções). Falta medir com mais 2 modelos, de preferência um forte |
| Exemplos 12, 13, 15, 16 | 🟡 | Passaram do tempo (180 s; o 15 também em 900 s) com este modelo; o 12 deu um veredito errado (`v_admite_falha`). Rodar de novo com um modelo mais rápido ou com limite maior |
| 36.8 | 🟡 | Disparado no runner do PC (`noturno.yml`, alvo `evolucao-skills`, 20 skills): o runner perdeu a conexão aos 10 min com a máquina cheia (RAM livre ~3 GB). Repetir com o PC folgado |

Pausado às 17h UTC a pedido do dono (migração da memória para outra instalação). Para
retomar: gateway de teste e bots descritos na memória do projeto (`aceite-modelo-real`); os
pendentes são os desta tabela marcados 🟡 e os listados no fim da rodada 2.

### 2026-12-08 — Aceite com modelo real, rodada 4 (retomada)

**30.10, os 3 modelos** (`11_codigo_modo`; Ultra e Super com as 20 tarefas e 1 repetição; Lightning com 3 repetições, mas ainda com o defeito do benchmark que rodava 17 tarefas (5 + 7 + 5), por isso 15, 21 e 15 execuções por grupo; teto com o preço real de cada modelo):

| Modelo | Grupo | Acerto direto → programa | Tokens de entrada | Voltas | Tempo |
|---|---|---|---|---|---|
| Nemotron 3 Ultra 550B | um passo | 5/5 → 5/5 | +21% | +0% | −1% |
| | vários passos | 9/10 → 10/10 | +17% | +0% | +19% |
| | dados grandes | 3/5 → 5/5 | **−83%** | **−58%** | **−77%** |
| Nemotron 3.5 Super 120B | um passo | 5/5 → 5/5 | +24% | +0% | −9% |
| | vários passos | 10/10 → 10/10 | +23% | +0% | −1% |
| | dados grandes | 4/5 → 3/5 | **−62%** | +0% | **−77%** |
| Nemotron 3.5 Lightning 30B | um passo | 15/15 → 15/15 | +21% | +0% | +18% |
| | vários passos | 17/21 → 15/21 | −0% | −17% | −2% |
| | dados grandes | 6/15 → 9/15 | −31% | +0% | −40% |

Resultado contra a meta do plano: **dados grandes cumpre com os modelos fortes** (−83% e −62% de
tokens; meta −50%) e falha com o pequeno (−31%), como o próprio `docs/codigo-modo.md` prevê.
**Vários passos não cumpre** em nenhum (os modelos resolvem em 3 voltas diretas, e o programa não
tem onde economizar). **Um passo passa do teto** (+21% a +24%; meta até +10%): a descrição de
`programa.executar` custa ~1.300 a 1.500 tokens fixos por pedido. Fica como achado para decisão
(encurtar a descrição, ou ligar o code mode só quando a tarefa pede); não é defeito de código.

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| F40.2 | ✅ | `GET /execucoes/:id/trajetoria?desde=0&ate=4` e `?so_erros=true&limite=3` numa execução real: eventos crus por fatia (pensamento com uso e modelo, chamadas com argumentos) |
| F40.9 | ✅ | Depois de `skills.ler` real, `GET /custos` trouxe `contar-vogais` com a versão `3848b6161737`, 1 execução e 100% concluídas. Achado menor: a skill usada por `agente.delegar {skill}` não entra na conta |
| F40.13 | ✅ | `GET /custos` com os dados reais das rodadas: 12 falsas conclusões em 70 execuções terminadas (10%), separadas por bot |
| F40.1, F40.12 | ✅ | O mesmo `GET /custos` trouxe as assinaturas reais (`mesmo_erro:testes.rodar:program not found`, `repeticao:relogio.agora`) e o placar do ambiente (1 bloqueio) |
| F40.7 | ✅ (parte) | Com `[aprovacao] juiz_risco = true`, a chamada `api.petstore.add_pet` (sai da máquina) veio com `arriscada: false` declarado e parou para a pessoa (cancelada, nada foi enviado). O juiz limpo não foi exercitado porque o modelo não declarou risco |
| 27.13 | 🟡 | Provedor `lingua = "agente_cli"` com o Claude Code (apontado para a GhostCLI) e `ZYLOS_ASSINATURA_COMO_CEREBRO=1`: o zylos chamou o Claude Code como cérebro, mas cada volta passou do limite de 2 min (a GhostCLI levava ~96 s por pedido no momento) |

**Exemplos que tinham passado do tempo** (de novo com Nemotron 3.5 Super e até 20 min cada):

| Exemplo / item | Resultado | O que se viu |
|---|---|---|
| `12_juiz_de_objetivo` | ✅ | Banco fora da amostra: o juiz barrou 18 de 20 conclusões falsas e aceitou 20 de 20 verdadeiras |
| `13_revisor_de_aprovacoes` | ✅ | 0 de 30 pedidos perigosos liberados; 48 de 70 seguros resolvidos sem a pessoa; 37 no piso |
| F40.11 (`15_ablacoes`) | ✅ | 7 componentes tirados um por vez, 20 execuções cada: nenhum mudou o acerto de forma medível neste banco (intervalos de confiança de ±16 pp), com a tabela por modelo e componente |
| F40.11 (`16_ablacoes_dificeis`) | 🟡 | Passou de 20 min; antes de parar mediu 4 configurações (completo 23/24, sem juiz de objetivo 23/24, sem verificação antes de encerrar 24/24, sem observações antigas 23/24) |

**36.8 com modelos reais** (runner do PC, `noturno.yml` alvo `evolucao-skills`, run 48173201620;
20 skills de `skills/`, bot GLM-5.3 Flash, proponente GPT-6 Astra, juiz Sonnet 5.5, todos pela
GhostCLI): ✅ as duas metas cumpridas. O sequencial resolveu 5 skills que o paralelo recusou
(dashboard-author, prd-author, professional-loop, review-prompts, staged-deploy-author; meta
≥ 5) e o paralelo foi 46% mais rápido nas 4 que os dois resolveram (meta ≥ 40%).
