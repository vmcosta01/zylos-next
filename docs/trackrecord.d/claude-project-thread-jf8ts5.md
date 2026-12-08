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
| 37.11 | ❌ → corrigido | `GET /comandos?bot=` lista o comando do bot com corpo e argumentos, mas `zylos -p "/sauda Victor"` mandou o `/sauda` cru ao modelo: só o cockpit expandia. O `POST .../executar` passou a expandir (mesma regra do cockpit) |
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
| 31.9 | ✅ (parte) | Pergunta rápida no chat foi respondida ali, sem abrir conversa. A resposta do modelo veio com um erro de conta no texto ("7 vezes 8 é 72", depois corrigido na mesma frase): é do modelo, não do zylos |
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
- 37.11: `zylos -p "/sauda Victor"` respondeu `SAUDACAO-ACEITE para Victor`, o texto do comando.
- 37.20: a linha `mensagem` do fluxo traz `"texto":"pronto"`.
- 27.14: `zylos doutor` mostra `codex codex-cli 0.147.0: pronto`.
- 27.21: o prompt ACP real mandou `agent_thought_chunk` (raciocínio) e um só `agent_message_chunk` com `144`.
