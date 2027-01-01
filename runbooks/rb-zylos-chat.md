# Runbook: conversa no cockpit e CLI (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `apps/zylos-cockpit`, `apps/zylos-gateway`, `apps/zylos-cli`, `crates/zylos-agente`, `crates/zylos-empresa`, `crates/zylos-live-comm`

## 1. O que é

Este runbook trata da conversa entre a pessoa e o bot no cockpit e na CLI. Ele cobre a fila de orientações, editar e refazer mensagens, anexos, reações, não lidas, avisos e mensagens de erro ao usuário, e o que acontece quando uma resposta é cortada.

O chat do cockpit usa o mesmo motor do agente. A pessoa manda uma mensagem, o bot responde usando ferramentas, limites e aprovação humana. A CLI acompanha a mesma execução e pergunta quando o bot pedir aprovação ou fizer uma pergunta.

## 2. Nível Júnior: passo a passo

### 2.1. Enviar uma mensagem no cockpit

1. Abra o cockpit e escolha o bot.
2. Escreva a mensagem na caixa de mensagem.
3. Se quiser ditar, aperte o botão do microfone e fale. Nada é enviado sozinho: confira o texto e mande.
4. Mande a mensagem. Se o bot pedir aprovação, decida na tela. Se ele fizer uma pergunta, responda.

### 2.2. Enviar uma mensagem enquanto o bot trabalha

1. Se o bot já está trabalhando, a mensagem entra na fila de orientações.
2. Ela chega ao bot antes do próximo passo, sem parar a execução.
3. Se quiser tirar uma orientação da fila antes de chegar ao bot, cancele-a.

### 2.3. Editar uma mensagem sua

1. Passe o mouse na sua mensagem e clique em "Editar".
2. Corrija o texto e salve.
3. A mensagem e tudo depois dela saem da tela e da conversa guardada, e o bot responde de novo.

### 2.4. Refazer a resposta do bot

1. Na última resposta do bot, clique em "Refazer".
2. A resposta nova usa o modelo e o raciocínio escolhidos agora.
3. Use as setas "‹ 1/2 ›" para comparar as versões. As versões ficam só na tela: ao recarregar, fica a última.

### 2.5. Usar comandos com barra

1. Digite `/ajuda` para ver os comandos que o chat entende.
2. Digite o comando, por exemplo `/modelo` para ver os modelos ou `/modelo nome` para trocar.
3. Para desligar a busca na web, digite `/web nao`. Para ligar de novo, digite `/web padrao`.

### 2.6. Conversa temporária

1. Clique no botão no topo do chat para abrir uma conversa temporária.
2. Ela não fica guardada, não lê nem grava a memória do bot e não ensina nada à evolução.
3. Desligar volta para a conversa guardada.

### 2.7. Usar a CLI

1. Para dar uma tarefa ao bot, rode `zylos-cli bot executar <NOME> <TAREFA>`.
2. A CLI acompanha e pergunta quando o bot pedir aprovação ou fizer uma pergunta.
3. Para aprovar ou recusar o que uma execução está esperando, rode `zylos-cli bot decidir <EXECUCAO>`.
4. Para ver o estado de uma execução, rode `zylos-cli task status <ID>`.

### 2.8. Usar uma tela ao vivo na conversa (85.8)

1. Peça ao bot no cockpit, por exemplo: "monte um painel com os prazos da semana, com filtro por área".
2. A tela aparece dentro da resposta, linha por linha, enquanto o bot escreve.
3. Mexa nos filtros e campos: a tela muda sem gastar outra resposta do modelo.
4. Um botão que só lê responde na hora. Um botão que altera algo abre a mesma aprovação de sempre: leia o que vai mudar e só então aprove.
5. Se aparecer o aviso "Parte desta tela está vazia porque pediu um dado que a ferramenta não devolveu", a tabela vazia não quer dizer que não há nada. Clique em "Pedir ao bot para corrigir", e ele escreve a tela de novo.
6. No Telegram e nos outros canais, a mesma tela chega em texto.

### 2.9. Quando parar e pedir ajuda

Pare e peça ajuda se:

- A mensagem não aparecer na tela depois de mandar.
- O bot não responder e a execução não mostrar progresso.
- A resposta vier cortada e o bot avisar que não terminou.
- Você não souber qual botão apertar para aprovar ou recusar.

## 3. Nível Pleno: comandos, variáveis e falhas

### 3.1. Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot e acompanha |
| `zylos-cli bot decidir <EXECUCAO>` | Aprova ou recusa o que a execução espera |
| `zylos-cli bot responder <EXECUCAO> <RESPOSTA>` | Responde a pergunta da execução |
| `zylos-cli bot perguntar <NOME> <PERGUNTA>` | Faz uma pergunta ao bot e imprime a resposta |
| `zylos-cli task status <ID>` | Estado de uma execução |
| `zylos-cli task cancel <ID>` | Cancela uma execução |
| `zylos-cli task submit <SPEC_PATH>` | Envia um DAG (YAML/JSON) para `/api/v1/orchestrate` |
| `zylos-cli canais vincular` | Gera um código para vincular o canal |
| `zylos-cli canais vinculos` | Lista as contas vinculadas |
| `zylos-cli canais desvincular <CANAL> <USUARIO>` | Desfaz um vínculo |
| `zylos-cli canais desvincular <CANAL> <USUARIO>` | Desfaz um vínculo (ex.: `desvincular telegram 123456`) |
| `zylos-cli problema` | Relatório de problema sem dados pessoais (nada é enviado) |
| `zylos-cli resumo` | "Meu mês": execuções, conversas, pico, temas, custo por bot e 2 sugestões |
| `zylos-cli logs` | Acompanha os eventos do gateway ao vivo (o mesmo fluxo do cockpit) |

### 3.2. Comandos com barra no chat

| Comando | Para que serve |
|---|---|
| `/ajuda` | Lista os comandos com barra que o chat entende |
| `/modelo` | Lista os modelos |
| `/modelo nome` | Troca o modelo |
| `/modelo padrao` | Volta ao modelo do bot |
| `/esforco nivel` ou `/raciocinio nivel` | Troca o nível de raciocínio |
| `/rapido` | Liga, desliga ou volta ao modo rápido do bot |
| `/web` | Liga ou desliga a busca na web |
| `/pesquisa` | Liga ou desliga a pesquisa profunda |
| `/conectores` | Liga ou desliga os conectores |
| `/estilo conciso` ou `/estilo explicativo` | Troca o estilo das respostas |
| `/estilo padrao` | Volta ao estilo padrão |
| `/lado pergunta` ou `/btw` | Pergunta lateral, sem entrar na conversa nem ser guardada |
| `/orientar texto` | Manda uma orientação para a execução em curso |
| `/contexto` e `/compactar [foco]` | Valem para a execução em andamento; sem uma, o chat explica |
| `/enviar [dias]` | Leva as mudanças até o merge e vigia o PR por um prazo (padrão 7 dias) |
| `/vigiar <número> [dias]` | Só vigia um PR já aberto |
| `/conselheiro <modelo> tarefa` | Roda a tarefa com esse modelo de conselheiro no lugar do conselheiro do bot |

### 3.3. Variáveis de ambiente

| Variável | Para que serve |
|---|---|
| `ZYLOS_TELEGRAM_TOKEN` | Token do bot do Telegram |
| `ZYLOS_TELEGRAM_BOT` | Nome do bot no zylos |
| `ZYLOS_TELEGRAM_CHATS` | Chats que podem falar com o bot |
| `ZYLOS_CANAIS_SEGREDO` | Segredo do webhook de canais |
| `ZYLOS_CANAIS_PREEMPCAO` | Liga ou desliga a preempção nos canais |
| `ZYLOS_CANAIS_WEBHOOK_SAIDA` | Saída do webhook de canais |
| `ZYLOS_TELEGRAM_API` | Endereço da API do Telegram |
| `ZYLOS_AVISOS_PRESENCA` | Desligar com `desligado` para os avisos irem direto |

### 3.4. Rotas relevantes

| Rota | Para que serve |
|---|---|
| `POST /api/v1/bots/:nome/executar` | Executa um bot com `modelo`, `raciocinio`, `interruptores`, `estilo`, `historico` e `temporaria` |
| `GET /api/v1/modelos` | Lista os modelos de todos os provedores |
| `GET /api/v1/comandos?bot=` | Lista os comandos com barra |
| `POST /api/v1/execucoes/:id/eventos/link` | Cria um link assinado para eventos de fora |
| `POST /api/v1/eventos/:token` | Recebe um evento de fora na execução |
| `GET /api/v1/execucoes/:id` | Detalhes da execução |
| `GET /api/v1/execucoes/:id/contexto` | Contexto usado e cache da última mensagem |
| `GET /api/v1/execucoes/:id/eventos` | Fluxo ao vivo da execução |
| `GET /api/v1/execucoes/:id/diff` | O que a última execução mudou |
| `POST /api/v1/presenca` | Avisa o gateway se a pessoa está presente |
| `GET /api/v1/nao_lidas` | Lista o que falta ler |
| `POST /api/v1/nao_lidas/:id/lida` | Marca uma resposta como lida |
| `GET /api/v1/resumo?meses=N` | Resumo do período |
| `GET /api/v1/custos` | Custos e placar de falsas conclusões |
| `POST /api/v1/canais/webhook/:bot` | Webhook de canais |
| `POST /api/v1/orchestrate` | Orquestrador de DAG |

### 3.5. Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A mensagem não aparece na tela | A execução ainda não começou ou o cockpit não reconectou | Recarregue o cockpit e confira se a execução está rodando |
| O bot não responde no Telegram | `ZYLOS_TELEGRAM_CHATS` não inclui o chat ou a conta não está vinculada | Confira `ZYLOS_TELEGRAM_CHATS` e vincule a conta com `zylos-cli canais vincular` |
| A resposta vem cortada | O limite de tokens de saída foi atingido | O bot avisa e tenta continuar de forma mais curta; se falhar, a execução falha com `motivo_fim = truncada` |
| A resposta que já apareceu some | A resposta foi rejeitada | O pedaço que já tinha aparecido é descartado e não fica na tela |
| A orientação não chegou ao bot | A execução já terminou | Mande a orientação antes do fim da execução |
| O aviso do Telegram não chega | A pessoa está presente no cockpit | Saia do cockpit ou aguarde; os avisos vão quando ela sai |
| A resposta não sai do não lido | A pessoa ainda não abriu a execução | Abra a execução ou marque como lida |
| O evento de fora não chegou | O link venceu ou passou de 200 eventos | Crie um novo link com `POST /api/v1/execucoes/:id/eventos/link` |
| O comando com barra não foi reconhecido | O arquivo `.md` não está em `<casa>/comandos/` ou em `bots/<bot>/comandos/` | Confira o nome do arquivo e a pasta |
| Falta uma peça na tela ao vivo | O bot escreveu uma linha com erro; só ela sai, o resto da tela continua | Peça ao bot para corrigir a tela |
| O botão da tela ao vivo é recusado | A ferramenta não está na lista do bot, ou a consulta tentou usar uma ferramenta que altera algo | Confira `[ferramentas]` e `[aprovacao]` no `bot.toml`; para alterar algo, a tela precisa de um botão, não de uma consulta |
| A conversa temporária guardou a conversa | O botão foi desligado | Ligue o botão no topo do chat antes de conversar |

## 4. Nível Sênior: decisões, limites e riscos

- A fila de orientações entra uma por passo por padrão (`UmPorVez`) ou todas de uma vez (`Todos`). A orientação entra antes do próximo passo, sem parar a execução.
- O link de eventos vale de 5 min a 24 h, aceita até 200 eventos por execução e tem corpo de até 16 KiB. Quando a execução termina, o link responde 410.
- A preempção nos canais cancela a geração em andamento quando chega uma mensagem nova. Ela pode ser desligada com `ZYLOS_CANAIS_PREEMPCAO`.
- Os interruptores `web` e `conectores` desligados somem para o modelo e são negados. Os subagentes herdam o que foi desligado. A pesquisa profunda precisa da web ligada.
- A edição de mensagem remove a mensagem e tudo depois dela da tela e da conversa guardada. O refazer usa o modelo e o raciocínio escolhidos agora e não reenvia os arquivos anexados.
- As versões do refazer ficam só na tela. Ao recarregar, fica a última versão.
- A conversa temporária não fica guardada, não lê nem grava a memória do bot e não ensina nada à evolução.
- A resposta cortada sem ferramenta não vale como resposta final. O modelo é avisado para continuar de forma mais curta até 2 vezes. Depois, a execução falha com `motivo_fim = truncada`.
- A resposta rejeitada some da tela: o pedaço que já tinha aparecido é descartado.
- A reconexão do painel ou do celular não perde eventos do que está rodando. O EventSource reconecta sozinho com `Last-Event-ID`; se o navegador desistir, reabre com `?desde=`.
- A presença segura os avisos do Telegram enquanto a aba está visível e com foco. Sem sinal há mais de 90 s, conta como ausente. O liberador olha a cada 5 s.
- A não lida fica até a pessoa abrir a execução, marcar pela rota ou pelo canal. O Telegram tenta de novo com intervalo crescente por até um dia.
- O histórico da conversa vai até 100 turnos e 400 000 caracteres. Conversa maior continua com as mensagens mais recentes que cabem.
- O placar de falsas conclusões é um piso: só conta as que o juiz de objetivo ou a verificação antes de encerrar pegaram. Uma falsa conclusão que nenhuma regra pegou não aparece.
- O resumo de execução sem modelo escolhe frases do que o modelo escreveu, sem gastar token. É determinístico: o mesmo texto dá sempre o mesmo resumo.
- O modo de resposta direto é opcional para chat e Telegram: ação primeiro, passos numerados, sem abertura nem despedida.
- O relatório de problema não envia nada sozinho. A pessoa lê e decide colar na issue.
- A tela ao vivo só chama ferramenta que o bot já pode usar, pela rota `POST /api/v1/bots/:nome/tela`, com a mesma pasta, o mesmo controle de saída e a mesma aprovação. Uma consulta da tela roda sozinha, por isso só aceita ferramenta que lê.
- A linguagem da tela é a openui 1.0 (MIT). O leitor é nosso, em Rust, e nada depende do servidor deles. O bot lê o guia com `interface.tela` antes da primeira tela da conversa.
- Depois do guia, o resultado de cada ferramenta que lê termina com "Numa Query chega assim:" e os nomes dos campos, sem os valores. Sem isso o bot adivinhava os nomes, porque só vê o texto da ferramenta, e a tela lê também os dados estruturados. Quando ele lê por um programa (`programa.executar`), a linha vem no fim do resultado do programa, com o nome de cada ferramenta; `programa.api` não leva essa linha, porque só mostra assinaturas.
- O aviso de campo que não veio mostra o caminho inteiro do que veio, como `dados.itens.caminho`. O botão "Pedir ao bot para corrigir" não manda esses nomes, que podem ser de terceiros.
- Campo que a resposta não tem vira aviso no alto da tela. Lista vazia, campo que só alguns itens têm e campo que a tela apenas testa (`q.erro ? a : b`) não geram aviso.
- Nas 10 telas de exemplo o texto gasta 16% menos tokens que o JSON (2113 contra 2525). O guia custa uns 750 tokens por conversa, então uma tela pequena e única não economiza. Para uma tabela ou um gráfico sozinho, `interface.tabela` e `grafico.criar` continuam melhores.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 32.11 | Comentar no artefato sem parar a execução | `apps/zylos-gateway/src/projetos_api.rs` |
| 35.10 | Preempção nos canais: mensagem nova cancela a geração em andamento | `apps/zylos-gateway/src/canais_api.rs` |
| 37.11 | Comandos com barra do usuário e `/ajuda` | `apps/zylos-gateway/src/comandos_api.rs` |
| 37.19 | Eventos de fora na execução: `/orientar` e link assinado | `apps/zylos-gateway/src/eventos_api.rs` |
| 37.22 | Barra de status no chat, `/estilo`, pergunta lateral `/lado` ou `/btw` | `apps/zylos-cockpit/src/components/barra_status.rs` |
| 37.26 | Editar mensagem e refazer resposta com versões navegáveis | `apps/zylos-cockpit/src/components/versoes.rs` |
| 37.27 | Interruptores por conversa: `/web`, `/pesquisa`, `/conectores` | `apps/zylos-gateway/src/interruptores.rs` |
| F39.3 | Quando a resposta é cortada, o bot avisa em vez de fingir que terminou | `crates/zylos-agente/tests/laco.rs` |
| F39.6 | Se uma resposta é rejeitada, o usuário nunca vê o pedaço que já tinha aparecido na tela | `apps/zylos-cockpit/src/components/execucao_ao_vivo.rs` |
| F39.12 | Mensagem enviada no meio de uma execução não se perde: ela entra na fila do turno atual | `crates/zylos-agente/src/fila.rs` |
| F39.78 | Reconectar o painel ou o celular não perde eventos do que está rodando | `apps/zylos-cockpit/src/components/execucao_ao_vivo.rs` |
| F40.13 | Métrica de primeira classe de falsa conclusão de tarefa no cockpit | `crates/zylos-agente/src/conclusao.rs` |
| 44.11 | Resumo "o que precisa de mim" em três listas | `crates/zylos-empresa/src/precisa_de_mim.rs` |
| 46.3 | Reconexão de sessão por cursor com aviso de lacuna | `crates/zylos-live-comm/src/event_bus.rs` |
| 47.7 | "Meu mês" no cockpit e `zylos-cli resumo --meses N` | `apps/zylos-gateway/src/meu_mes.rs` |
| 47.10 | Comandos curtos `/enviar` e `/vigiar` | `apps/zylos-gateway/src/atalhos_pr.rs` |
| 56.10 | Avisar só quando a pessoa está ausente (>90 s sem sinal do cockpit/desktop) | `apps/zylos-gateway/src/presenca.rs` |
| 57.6 | Relatório de problema pronto e sem dados pessoais | `apps/zylos-cli/src/problema.rs` |
| 61.3 | Resposta "não lida" em todos os canais | `apps/zylos-gateway/src/nao_lidas.rs` |
| 61.8 | Avisos que não incomodam: evento simples vira aviso pronto sem modelo | `crates/zylos-empresa/src/projeto.rs` |
| 62.5 | Atalhos por contexto no cockpit | `apps/zylos-cockpit/src/atalhos.rs` |
| 62.6 | Conversa longa sem travar e sem pular | `apps/zylos-cockpit/src/lista_virtual.rs` |
| 62.10 | Ouvintes que podem se descadastrar no meio do disparo sem pular ninguém | `crates/zylos-live-comm/src/event_bus.rs` |
| 63.23 | Resumo de execução sem modelo | `crates/zylos-agente/src/resumo_extrativo.rs` |
| 65.7 | Mensagem nunca vai duas vezes | `apps/zylos-gateway/src/canais_api.rs` |
| 65.18 | Modo de resposta direto | `crates/zylos-agente/src/modo_direto.rs` |
| C0 | avulso | `apps/zylos-gateway/src/orchestrate_api.rs` |
| C2 | F15 / F27.12 | `crates/zylos-agente/src/alvo_aprovado.rs` |
| C9 | F13.5 | `xtask/src/simulados.rs` |
| C11 | F32.7 / F20 | `crates/zylos-sandbox/src/canario.rs` |
| C14 | F22.7 | `crates/zylos-verification/src/citacao.rs` |
| C16 | F32.8 | `crates/zylos-ganchos/src/config.rs` |
| C18 | F25.1e | `crates/zylos-browser/src/gravador.rs` |
| C20 | F23.4 | `apps/zylos-desktop/src-tauri/src/computador/nonce_captura.rs` |
| C22 | F27.12 | `crates/zylos-ferramentas/src/trailer.rs` |
| 81.3 | Teste da conversa limpa (como usar: `runbooks/rb-zylos-bancada.md`) | `crates/zylos-bancada/src/captura.rs` |
| 85.8 | Telas ao vivo no chat: painel, filtros, formulário e botões ligados às ferramentas do bot | `crates/zylos-telas`, `apps/zylos-gateway/src/telas_api.rs`, `apps/zylos-cockpit/src/components/tela_viva.rs` |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 35.10, 47.7, 47.10, 61.8, 63.23, 65.18, C9, C11, C16, C18, C20, 81.3 e 85.8.

## Ver também

- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](rb-zylos-avaliacao-juizes.md)
- [Runbook: zylos-bancada (F68.1)](rb-zylos-bancada.md)
- [Runbook: Ganchos do laço do agente e modos de permissão](rb-zylos-ganchos-modos.md)
- [Runbook: Logins dos bots no navegador](rb-zylos-logins-dos-bots.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](rb-zylos-skills.md)
