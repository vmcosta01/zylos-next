# O que o Claude Code faz e o zylos ainda não faz (2026-12-03)

Pedido do Victor (03/12): colocar no plano o zylos cuidando dos próprios PRs de ponta a ponta e
levantar, a fundo, as funcionalidades do Claude Code (CLI, desktop, web e SDK de agentes) que
faltam no zylos. Resultado: a fase **F37**, com 22 itens, aprovada pelo Victor em 2026-12-03.

## Como foi feito

1. **Fonte:** a documentação oficial atual em `code.claude.com/docs` (índice `llms.txt`), 66
   páginas baixadas em 03/12: hooks, MCP, skills, subagentes, agent view, agent teams, workflows,
   worktrees, permissões e modos, sandbox, checkpoints, sessões, rotinas, /ship, PR Steward,
   Approvals, code review, statusline, OpenTelemetry, SDK, code mode, advisor, /goal, channels e
   outras. Nada veio da memória do modelo.
2. **Leitura em massa na GhostCLI** (GLM-5.3-Flash): 7 lotes de páginas viraram uma lista de cerca
   de 450 mecanismos, condensada em 70 funcionalidades distintas (grupos A a H abaixo).
3. **Conferência contra o zylos:** cada funcionalidade foi cruzada com o código do `master`
   (crates, ferramentas nativas, CLI), com o `PLANO-100` (F13 a F35) e com os 22 PRs abertos
   (inclusive #93, #106, #107, #110, #123, #128, #133) e os lotes 6 a 10 da F31. A classificação
   foi feita na GhostCLI e os pontos duvidosos conferidos no código.
4. Os modelos GPTAstra e Sonnet na GhostCLI deram tempo esgotado (HTTP 524) com a entrada grande
   nesta manhã; por isso o cruzamento ficou com o GLM-5.3-Flash e a revisão com o Opus 5.5 (8 apontamentos, todos
   tratados: esforço do 37.1 e do 37.15 maior, regras de segurança do 37.1, LSP mais cedo e três
   itens que o zylos já tem ou já tem planejados).

## O que o zylos já tem (não entra na F37)

| Claude Code | No zylos |
|---|---|
| Subagentes (Agent) | `zylos-agente::subagentes` + `agente.delegar` |
| Mensagens entre sessões | 34.3 `agentes.listar` / `agentes.mensagem` (#107) |
| Equipes com chefe e tarefas | `zylos-empresa` (cargos, quadro, gastos) e coordenador F31 |
| Code Mode | F30 `programa.executar` em JS e Python (#87, #114) |
| Sandbox do shell por SO | 17.10 a 17.12 (AppContainer, Landlock+seccomp, Seatbelt) (#96) |
| Auto mode (revisor automático de aprovações) | 32.2 com pisos fixos |
| Regras de aprovação com escopo | `zylos-approval::regras` (15.5) |
| Proteção de caminhos e comandos perigosos | `zylos-risco-comando` (34.1, #130) |
| Detector de injeção no resultado | 14.7 `zylos-egress::injecao` |
| Memória automática | `zylos-evolucao::memoria` e #133 |
| Skills | `zylos-skills`, `skills.*`, skills geradas (30.8) |
| Zylos como servidor MCP | `zylos-mcp-servidor` com OAuth (#89) |
| Cliente MCP básico (stdio e HTTP) | `zylos-ferramentas::mcp` |
| Juiz de objetivo | `objetivo.rs` + 32.3 |
| Navegador, computador e celular | `zylos-browser`, `computador.*`, `mobile.*`, F29 |
| Custo e tetos | `zylos-cli custo`, cotas 16.7, 35.2 gasto aprovado |
| Rastros e OpenTelemetry | `rastro.rs`, exportação OTLP (#85) |
| Bifurcar execução | `POST /execucoes/:id/bifurcar` |
| Ferramentas sob demanda (tool search) | planejado em 34.21; é pré-requisito de 37.12 e 37.16 |
| Agendamento e gatilhos (/loop, cron, rotinas) | `zylos-fluxos::agenda`, `acordar_em` (#93), gatilhos cron/GitHub/webhook 34.12 (#123) |
| `/doctor` e configuração em camadas | `zylos-cli doutor` (17.8); política declarativa planejada em 32.8 |
| Investigador de CI vermelho e `@zylos` no GitHub | 34.5 (#123) |
| Modelo forte planeja, barato executa | 34.22 (#123) |
| Contexto em 3 camadas | 35.8; preempção de mensagens 35.10 |
| Painel de agentes com worktree e rewind | 32.10; lotes 6 a 10 da F31 (worktree e "voltar a um passo" por conversa) |

## F37 — Paridade com o Claude Code (22 itens, aprovada em 2026-12-03)

Prioridade: **P0** muda o dia a dia do Victor e destrava outros itens; **P1** traz o zylos ao nível
do Claude Code; **P2** é acabamento. Esforço em dias de trabalho de uma thread. Tudo em Rust.

| Item | Prio | O que entra | Por quê | Base que reaproveita | Esforço |
|---|---|---|---|---|---|
| 37.1 | P0 | **O zylos cuida dos próprios PRs de ponta a ponta**: commits em branch próprio, PR em rascunho, fila de merge serial ou em lotes (lote verde entra inteiro; lote vermelho é dividido ao meio até achar o PR culpado), resolução de conflito entre PRs (rebase ou merge do master, conflito real vai para revisão), vigia de CI que reroda falha passageira e conserta falha real, aviso no Telegram/cockpit. Merge só com o sim do Victor ou dentro de uma regra que ele aprovar (ex.: só docs). | Hoje uma thread do Claude faz isso à mão ("Organizar fila de merge dos PRs"). Com 20+ PRs abertos, é o gargalo do projeto. | `git.*`, `github.abrir_pr`, 34.5 (CI vermelho), F33 trilha D (PR do próprio código, US$ 2/dia), worktrees da F31 | 10 a 14 |
| 37.2 | P0 | **Instruções de projeto em arquivo**: `ZYLOS.md` (e também lê `AGENTS.md` e `CLAUDE.md`) por pasta, carregado do mais geral ao mais específico; subpasta carrega só quando o agente mexe nela; `@arquivo` importa; regras por caminho (`.zylos/regras/*.md` com `caminhos:`); comando que gera o primeiro arquivo lendo o repositório. | É o jeito mais barato de o agente seguir as regras de cada repositório sem repetir no prompt. Hoje o zylos não lê nenhum desses arquivos. | `zylos-skills`, memória F33 | 3 a 4 |
| 37.3 | P0 | **Ganchos do laço do agente**: eventos antes e depois de cada ferramenta, ao pedir aprovação, ao terminar o turno, antes e depois de compactar, início e fim de sessão, arquivo mudou, subagente começou ou terminou. Tipos: comando, HTTP, pergunta a um modelo e subagente verificador. Um gancho pode bloquear, reescrever argumentos ou resultado, acrescentar contexto ou manter o agente trabalhando. Configurado por bot e por projeto, com aprovação na instalação. | Deixa o Victor (e o próprio zylos) impor regras que não podem falhar, como "rodar o formatador depois de editar" ou "nunca enviar para fora sem teste verde", sem mexer no código. | trait de governança F14, gatilhos 34.12 (#123) e #133 | 5 a 7 |
| 37.4 | P0 | **Modos de permissão nomeados e modo plano**: manual, aceitar edições, plano (pesquisa e propõe sem mexer; aprovar o plano libera a execução), automático (revisor 32.2) e sem perguntar (CI, nega o que pediria). Troca no chat, no cockpit e na CLI. Regras com curinga por ferramenta e argumento (`git.*`, `arquivos.escrever(caminho: docs/**)`). | Hoje a aprovação é por ferramenta e por bot; falta o "primeiro me mostra o plano" e um modo seguro para CI. | `zylos-approval`, 32.2, `plano.escrever` | 4 a 5 |
| 37.5 | P1 | **Checkpoints e voltar atrás em qualquer execução**: foto automática dos arquivos a cada mensagem do Victor; voltar o código, a conversa ou os dois; "resumir daqui para trás". | O lote 8b da F31 faz isso só nas conversas de projeto; o resto do zylos não tem. | F31 lote 8b, 32.10 | 3 a 4 |
| 37.6 | P1 | **Ver e controlar o contexto**: `/contexto` mostra o que ocupa a janela por categoria; `/compactar` com foco ("guarde as decisões de API"); compactação quando a conversa fica parada. | Corta tokens e explica por que o agente "esqueceu" algo. | `compactar_se_preciso`, 35.8 | 2 a 3 |
| 37.7 | P1 | **Cache de prompt de verdade** nos provedores que cobram menos por cache (Anthropic, OpenAI, GhostCLI): camadas estáveis primeiro, tempo de vida configurável, taxa de acerto no relatório de custo e aviso quando uma troca de modelo derruba o cache. | Economia direta de 50 a 90% na parte repetida do prompt. | `zylos-pensar`, `zylos-analytics` | 2 a 3 |
| 37.8 | P1 | **Objetivo com condição de término** (`/objetivo`): um avaliador barato confere a cada turno se a condição foi cumprida ou provou ser impossível; avisos periódicos em trabalho longo. | Permite deixar o agente trabalhando até terminar de verdade, sem "acho que acabei". | `objetivo.rs`, 32.3 | 2 |
| 37.9 | P1 | **Conselheiro**: o modelo que executa consulta um modelo mais forte só nos momentos difíceis (antes de um plano, depois de 2 falhas seguidas). | Qualidade perto do modelo forte com custo perto do barato. | 34.22 (#123), roteador | 2 |
| 37.10 | P1 | **Resposta em formato garantido**: a execução recebe um esquema JSON e o zylos valida e pede de novo se a resposta vier fora do formato. Na API, na CLI e nos fluxos. | Fluxos e integrações quebram quando o modelo devolve texto solto. | `zylos-ferramentas` (já valida argumentos) | 2 |
| 37.11 | P1 | **Comandos com barra do usuário**: arquivo `.md` vira `/comando` com argumentos; embutidos que faltam: `/revisar`, `/simplificar`, `/verificar`, `/compactar`, `/voltar`, `/bifurcar`, `/custo` no chat. | O Victor cria atalhos para o que repete sem pedir código novo. | `comandos.rs` do cockpit (#125) | 3 |
| 37.12 | P1 | **Skills completas**: só a descrição fica no contexto e o corpo carrega quando usado; cabeçalho com ferramentas permitidas, modelo, esforço e "rodar como subagente"; saída de comando injetada no texto; recarga sem reiniciar. | Mais skills sem pesar no contexto, e skills que rodam isoladas. | `zylos-skills` | 3 |
| 37.13 | P1 | **Subagentes declarados em arquivo** (`.zylos/agentes/*.md`): ferramentas, modelo, memória própria que persiste, isolamento em worktree, limite de profundidade e de simultâneos, retomar um subagente que já terminou. | Hoje o subagente é montado na hora pelo bot; não dá para ter um "revisor de segurança" fixo e reaproveitável. | `subagentes.rs`, worktree da F31 | 4 |
| 37.14 | P1 | **Trabalho em segundo plano visível**: lista de tarefas e subagentes rodando, espiar e responder sem entrar, parar um item; ferramenta Monitor (cada linha de um processo longo chega ao agente); comando longo vai para o fundo sozinho. | O Victor vê o que está rodando e o agente não fica preso esperando um build. | `Delegador::iniciar`, 32.10 | 4 a 5 |
| 37.15 | P1 | **Fluxos de muitos agentes re-executáveis**: o agente escreve um roteiro (code mode) que distribui o trabalho para dezenas de subagentes e cruza os resultados; o roteiro fica salvo e roda de novo. Inclui "dividir uma mudança grande em partes, cada uma num worktree". | Auditorias e migrações grandes em uma tacada, com verificação cruzada. | F30, `zylos-swarm-orchestrator`, `zylos-panel` | 7 a 8 |
| 37.16 | P1 | **Cliente MCP completo**: login OAuth, servidor pedindo dados ao usuário (elicitation), recursos com `@`, prompts do servidor como comandos, tarefas longas, lista de ferramentas que muda sem reconectar, escopo por projeto e por usuário. | Conectar qualquer serviço MCP moderno; hoje só funciona com chave fixa no cabeçalho. | `zylos-ferramentas::mcp` | 4 a 5 |
| 37.17 | P1 | **Revisão de código sob pedido**: `/revisar` com nível de esforço, opção de corrigir e de comentar no PR; revisão profunda com vários revisores e verificação independente de cada achado. | É o que mais pega defeito antes do merge; liga com 37.1. | `revisor`, `zylos-panel`, juízes | 4 |
| 37.18 | P1 | **Inteligência de código (LSP)**: o agente vê os erros de tipo logo depois de cada edição e tem ferramentas de "ir para definição" e "quem usa isto" (rust-analyzer e outros). | Menos ciclos de compilar e errar; edição mais certeira em repositório grande. | `codigo.mapa` | 5 |
| 37.19 | P2 | **Eventos de fora entrando na execução em andamento**: resultado de CI, webhook ou mensagem do Telegram chega ao agente que está trabalhando, e pedidos de aprovação podem ser respondidos pelo chat. | O agente reage a "o CI quebrou" sem alguém avisar. | `zylos-channels`, 34.12 | 3 |
| 37.20 | P2 | **Modo sem tela e SDK de biblioteca**: `zylos -p "pedido"` com saída JSON ou em fluxo, esquema (37.10), teto em dólar e em passos, códigos de saída fixos; crate de biblioteca com sessões, ganchos e aprovação por código. | Usar o zylos dentro de scripts, CI e outros programas Rust. | `zylos-cli`, `zylos-agente` | 4 |
| 37.21 | P2 | **Sessões portáteis**: dar nome, exportar a conversa, retomar em outra máquina, link que abre o zylos já com o pedido e a pasta (`zylos://`). | Começar no PC e continuar no celular ou em outro computador. | execuções duráveis, 31.8 | 3 |
| 37.22 | P2 | **Acabamento de interface**: barra de status (modelo, contexto usado, custo, cache, git, PR), estilos de resposta (conciso, explicativo), resumo ao voltar, pergunta lateral sem sujar a conversa, ditado por voz, revisão de diff com comentário por linha e prévia do app com verificação automática no desktop. | Conforto de uso no nível do app do Claude Code. | cockpit #125, desktop F19 | 6 a 8 |

**Total:** cerca de 90 a 108 dias de thread, em blocos independentes.

**Ordem sugerida:** 37.1 primeiro (o próprio projeto ganha velocidade) e, em paralelo, 37.2, 37.3 e
37.4; o 37.18 (LSP) logo em seguida, porque erro de tipo visto na hora reduz PR quebrado na fila; depois 37.5 a 37.17 junto das fases a que se ligam (37.5 e 37.14 com a 32.10, 37.7 com a
F25, 37.9 com a 34.22); os P2 por último.

**Fora da F37 (de propósito):** plugins com loja (o zylos já tem plugins WASM assinados; loja
pública só faz sentido se houver outros usuários), mods de interface de terceiros, painel de
analytics de organização, gateways corporativos e conformidade HIPAA, pois o zylos é de uso pessoal.

## 37.1 em detalhe: o zylos cuidando dos próprios PRs

**O que acontece, do ponto de vista do Victor**

1. Uma tarefa (da trilha D da F33, de um bot de código ou de um pedido dele) termina com commits
   num branch próprio e um PR em rascunho, com explicação em português simples e o resultado dos
   testes.
2. O zylos marca o PR como pronto quando os testes passam e o coloca na fila.
3. **Fila:** o zylos junta os PRs prontos em lotes. Testa o lote inteiro em cima do master. Se o
   lote passa, faz o merge de todos (na ordem). Se falha, divide ao meio e testa cada metade, até
   achar o PR que quebra; esse volta para o autor com o motivo, e os outros seguem.
4. **Conflitos:** quando dois PRs mexem no mesmo arquivo, o zylos atualiza o mais novo com o
   master. Conflito simples (registro em lista, TRACKRECORD) ele resolve e mostra o diff; conflito
   de lógica vira tarefa para um revisor de outro modelo, e nada entra sem teste verde.
5. **CI:** falha passageira (rede, fila cancelada) é rodada de novo uma vez; falha real vai para o
   investigador de CI vermelho (34.5), que propõe a correção no mesmo PR.
6. **Merge:** só com o sim do Victor no Telegram ou no cockpit, ou automático dentro de uma regra
   que ele aprovar antes (por exemplo "PRs só de documentação" ou "PRs da trilha D até 50 linhas").
7. Depois do merge: apaga o branch, avisa os PRs que ficaram em conflito e confere se o master
   continua verde; se ficou vermelho, abre a reversão automaticamente.

**Limites:** teto de gasto da trilha D (US$ 2/dia) vale aqui; no máximo N PRs abertos por autor;
o zylos nunca força push em branch de outra pessoa, nunca pula teste e nunca aprova o próprio PR
com o mesmo modelo que o escreveu.

**Segurança (o repositório é público):** a fila só testa PRs cujos commits vêm do próprio
zylos ou do Victor; PR de fork nunca roda no runner do PC (regra já em vigor). Cada lote roda
num sandbox sem os segredos de produção, e os logs passam pelo filtro de segredos antes de
irem para o PR. A regra de merge automático confere o diff de verdade: qualquer arquivo fora
dos caminhos permitidos (por exemplo fora de `docs/`) tira o PR da regra e volta a pedir o sim
do Victor; mudanças em workflows, permissões, cofre e limites de gasto nunca entram sozinhas.

**Prova de pronto:** 10 PRs de teste num repositório de exemplo, 2 com conflito e 1 que quebra o
CI: o zylos entrega 9 no master em lotes, isola o quebrado pela divisão ao meio e resolve os 2
conflitos, sem nenhum merge sem aprovação.

## Complemento aprovado em 2026-12-03: modelo, raciocínio e controles do chat

O Victor perguntou pela troca de modelo, pela escolha de modo e pelos outros controles do app do Claude. No `master`, cada bot tem o modelo fixo no `bot.toml` e uma lista de reservas (`[modelos] reserva`); o chat tem alguns comandos com barra (#125); não há troca de modelo no meio da conversa, nível de esforço, modo rápido, editar e refazer, nem interruptores por conversa. A escolha de modo já é o 37.4, que ganha o botão no chat.

| Item | Prio | O que entra | Esforço |
|---|---|---|---|
| 37.23 | P1 | Seletor de modelo e de esforço no chat, `/modelo` e `/esforco`, lista única dos modelos de todos os provedores, aviso de custo e de cache perdido | 3 |
| 37.24 | P1 | Níveis de raciocínio traduzidos por provedor (thinking da Anthropic, reasoning_effort da OpenAI e equivalentes) e raciocínio visível dobrado no chat | 3 |
| 37.25 | P2 | Modo rápido ou de prioridade quando o provedor oferece | 1 a 2 |
| 37.26 | P1 | Editar mensagem enviada e refazer a resposta com versões, inclusive com outro modelo; conversa temporária sem memória | 4 |
| 37.27 | P2 | Interruptores por conversa: busca na web, pesquisa profunda, conectores | 3 |
