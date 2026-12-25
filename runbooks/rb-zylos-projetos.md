# Runbook: projetos com coordenador (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-empresa`, `crates/zylos-agente`, `apps/zylos-gateway`, `apps/zylos-cockpit`

## 1. O que é
Um projeto é uma empresa vista pelo jeito de trabalhar: a pessoa conversa com o coordenador nochat do projeto. Pergunta rápida, o coordenador responde sozinho. Trabalho de verdade vira uma conversa, que é uma tarefa do quadro com a própria execução, o próprio checklist e um estado que a pessoa entende.
O coordenador não fica rodando. Ele acorda por evento: quando a pessoa escreve no chat principal, quando uma conversa muda de estado e quando um cartão é respondido. Decisões que mudam o objetivo chegam como cartão, com 2 a 4 opções e uma recomendada. Quando a pessoa está fora, os avisos esperam numa fila e viram um só resumo quando ela volta. O que vale para as próximas conversas fica na memória do projeto, um arquivo por assunto.

## 2. Nível Júnior: passo a passo

### Abrir o projeto
1. Abra o cockpit e vá à aba Projetos.
2. Escolha o projeto na lista. Se houver algo esperando você, aparece o selo "precisa de você" e os cartões abertos.
3. Ao abrir, o painel avisa o gateway que você voltou e mostra o resumo do que aconteceu enquanto você estava fora.

### Falar com o coordenador
1. Escreva no chat principal do projeto.
2. Pergunta rápida: o coordenador responde sozinho, sem abrir conversa.
3. Pedido grande: o coordenador abre uma conversa e volta na hora, sem esperar a conversa terminar.
4. Se aparecer um cartão, leia as opções. A recomendada está marcada. Escolha uma opção. A escolha responde a execução.

### Acompanhar uma conversa
1. Na barra de conversas, veja o estado de cada uma: trabalhando, precisa de você, pronta para revisão, concluída, falhou ou parada.
2. O checklist mostra o progresso, por exemplo 3 de 5 itens feitos.
3. Se uma conversa travar, pare-a com Parar. Depois, use Retomar para continuar.
4. Se a conversa estiver parada e você escrever nela, ela abre outra execução com o histórico.

### Quando parar e pedir ajuda
Pare e peça ajuda se: o cartão não tiver opção recomendada e você não souber escolher; a conversa ficar parada sem lembrete; o resumo de fora não aparecer ao abrir o projeto; ou a conversa falhar sem dizer o motivo. Não invente comando: o código não oferece um comando para isso. Use o chat do projeto e os botões Parar, Retomar e os cartões.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos da CLI
| Comando | Para que serve |
|---|---|
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot: ele usa as ferramentas, e a CLI acompanha e pergunta quando ele pedir aprovação ou fizer uma pergunta |
| `zylos-cli bot perguntar <NOME> <PERGUNTA>` | Faz uma pergunta ao bot e imprime a resposta (sem ferramentas) |
| `zylos-cli bot decidir <EXECUCAO>` | Aprova ou recusa o que uma execução está esperando |
| `zylos-cli bot responder <EXECUCAO> <RESPOSTA>` | Responde a pergunta que uma execução fez (`humano.perguntar`) |
| `zylos-cli bot modo <EXECUCAO> <MODO>` | Troca o modo de permissão de uma execução parada esperando aprovação ou resposta |
| `zylos-cli status` | Confere o gateway e a saúde dos subsistemas |
| `zylos-cli logs` | Acompanha os eventos do gateway ao vivo (o mesmo fluxo do cockpit) |
| `zylos-cli acp` | Agente ACP (Agent Client Protocol) por stdio: um bot do zylos dentro do Zed, JetBrains, Neovim ou Emacs. Configure o editor para abrir `zylos-cli acp --bot <nome>` |

### Variáveis
| Variável | Para que serve |
|---|---|
| `ZYLOS_CHECKINS` | Liga os check-ins proativos do coordenador por regra (lida ao iniciar) |
| `ZYLOS_CONVERSA_TRAVADA_MIN` | Minutos sem novidade para uma conversa ser tratada como travada |
| `ZYLOS_CURADOR_HORA` | Hora do curador |
| `ZYLOS_GITHUB_TOKEN` | Token do GitHub para o relógio olhar os PRs das conversas |
| `ZYLOS_PR_INTERVALO_MIN` | Intervalo, em minutos, do relógio olhando os PRs |
| `ZYLOS_RESUMO_QUIETO_MIN` | Minutos quietos antes do resumo de quem está fora ir ao Telegram |
| `ZYLOS_BOT` | Bot usado na avaliação do coordenador no noturno |
| `ZYLOS_ASSINATURA_COMO_CEREBRO` | Liga as fichas `agente_cli`/`agente_acp` como cérebro (desligado por padrão; lida ao iniciar) |
| `ZYLOS_BRIEFING` | Liga a conferência do "pronto quando" no fim da delegação (lida ao iniciar) |
| `ZYLOS_BUSCA_PROVEDORES` | Provedores de busca da pesquisa profunda |
| `ZYLOS_SEARXNG_URL` | Endereço do SearXNG |
| `ZYLOS_WEB_PERMITIR_PRIVADOS` | Permite páginas privadas na leitura da web |

### Rotas
| Rota | Para que serve |
|---|---|
| `GET /api/v1/projetos` | Os projetos do tenant, com as conversas por estado |
| `GET /api/v1/projetos/:nome` | O projeto, as conversas (estado e checklist), os cartões abertos e o índice da memória |
| `GET /api/v1/projetos/:nome/chat?conversa=principal\|todas\|<id>` | Lê o chat principal, todas as conversas ou uma conversa |
| `POST /api/v1/projetos/:nome/chat` | Escreve no chat |
| `GET /api/v1/projetos/:nome/cartoes?abertos=true` | Lista os cartões abertos |
| `POST /api/v1/projetos/:nome/cartoes` | Abre um cartão |
| `POST /api/v1/projetos/:nome/cartoes/:id/escolher` | Escolhe uma opção do cartão |
| `POST /api/v1/projetos/:nome/cartoes/:id/fechar` | Fecha o cartão |
| `POST /api/v1/projetos/:nome/conversas/:id/parar` | Para a conversa, com lembrete opcional |
| `POST /api/v1/projetos/:nome/conversas/:id/retomar` | Retoma a conversa |
| `POST /api/v1/projetos/:nome/conversas/:id/voltar` | Volta a conversa a um passo da execução dela e continua dali |
| `POST /api/v1/projetos/:nome/conversas/:id/ajustar` | Muda modelo e esforço da próxima execução da conversa |
| `POST /api/v1/projetos/:nome/presenca` | Avisa que a pessoa voltou |
| `GET /api/v1/projetos/:nome/eventos` | Eventos ao vivo do projeto (SSE) |
| `GET /api/v1/projetos/:nome/memoria` | Índice da memória do projeto |
| `GET /api/v1/projetos/:nome/memoria/:assunto` | Memória de um assunto |
| `GET /api/v1/projetos/:nome/pendencias` | Caixa do que só a pessoa pode fazer |
| `POST /api/v1/projetos/:nome/pendencias/:id/concluir` | Conclui um item da caixa |
| `GET /api/v1/projetos/:nome/precisa-de-mim` | Resumo do que precisa de você |
| `GET /api/v1/projetos/:nome/biblioteca` | Biblioteca do projeto |
| `GET /api/v1/projetos/:nome/biblioteca/*caminho` | Arquivo da biblioteca |
| `GET /api/v1/projetos/:nome/artefatos` | Artefatos publicados |
| `GET /api/v1/projetos/:nome/artefatos/:slug` | Artefato publicado |
| `GET /api/v1/projetos/:nome/artefatos/:slug/comentarios` | Comentários do artefato |
| `GET /api/v1/projetos/:nome/planilhas` | Lista as planilhas do projeto |
| `POST /api/v1/projetos/:nome/planilhas` | Cria uma planilha |
| `GET /api/v1/projetos/:nome/planilhas/:p/janela` | Lê a janela de células à vista |
| `POST /api/v1/projetos/:nome/planilhas/:p/celulas` | Escreve células |
| `POST /api/v1/projetos/:nome/planilhas/:p/desfazer` | Desfaz a última mudança |
| `GET /api/v1/projetos/:nome/planilhas/:p/xlsx` | Baixa o arquivo |
| `GET /api/v1/projetos/:nome/planilhas/:p/grafico` | Gera o gráfico em SVG |
| `GET /api/v1/execucoes/:id/instantaneos` | Um item por passo que mudou o espaço |
| `GET /api/v1/execucoes/:id/instantaneos/:passo` | Os arquivos como estavam no passo |
| `GET /api/v1/execucoes/:id/instantaneos/:passo/arquivo?caminho=` | O conteúdo de um arquivo no passo |
| `GET /api/v1/execucoes/:id/instantaneos/diff?de=&ate=` | Diff unificado entre dois passos |
| `POST /api/v1/execucoes/:id/instantaneos/:passo/restaurar` | Volta o espaço ao passo (execução parada) |
| `GET /api/v1/pedidos` | O que espera uma pessoa agora |
| `POST /api/v1/execucoes/:id/decidir` | Retoma a execução que aguarda aprovação |
| `POST /api/v1/execucoes/:id/responder` | Responde a pergunta da execução |

### Ferramentas
| Ferramenta | Para que serve |
|---|---|
| `projeto.abrir_conversa` | Cria a tarefa no quadro e põe a execução dela para rodar sem esperar |
| `projeto.mensagem_conversa` | Escreve numa conversa |
| `projeto.listar_conversas` | Lista as conversas do projeto |
| `projeto.ler_conversa` | Lê uma conversa |
| `projeto.decidir` | Decide no projeto |
| `projeto.memoria.ler` | Lê a memória do projeto |
| `projeto.memoria.gravar` | Grava na memória do projeto |
| `projeto.lembrete` | Deixa um lembrete |
| `projeto.concluir` | Conclui |
| `humano.perguntar` | Pergunta à pessoa e pausa a execução |
| `humano.pedir_segredo` | Pede um segredo; o valor vai ao cofre, nunca ao modelo |
| `humano.pedir_login` | Pede login |
| `humano.passar_controle` | Passa o controle à pessoa |
| `agente.delegar` | Cria uma execução filha com a conversa limpa |
| `agente.delegar` com `destino = "acp:<ficha>"` | Subagente ACP, só leitura |
| `arquivos.ler` | Lê um arquivo |
| `arquivos.escrever` | Escreve um arquivo |
| `arquivos.editar` | Edita um arquivo |
| `arquivos.editar_varios` | Edita vários arquivos |
| `git.status` | Estado do repositório |
| `git.diff` | Diferença do repositório |
| `web.ler` | Lê uma página |
| `conversas.consultar` | Olha a pasta de cada conversa |
| `codigo.delegar_acp` | Delegação ACP só leitura |

### Falhas e consertos
| Sintoma | Causa provável | Conserto |
|---|---|---|
| O coordenador não responde | O coordenador acorda por evento; nada novo chegou | Escreva no chat principal do projeto |
| A conversa ficou parada | A execução sumiu ou está sem novidade há 30 minutos | Use Retomar; se não voltar, peça ao coordenador no chat |
| O cartão não fecha | A escolha ainda não foi feita | Escolha uma opção no cartão |
| A resposta final cita fonte inventada | A conferência das citações devolveu o relatório ao modelo | Aguarde a próxima volta; a conferência exige URL lida com `web.ler` |
| O subagente não terminou | A execução pai não termina enquanto um ajudante interno ainda está trabalhando | Aguarde; o cancelamento da filha vale ao fim |
| A conversa não abre | O briefing está incompleto | Complete de onde parte, aonde chega, os arquivos permitidos e o "pronto quando" como comando |
| O resumo de fora não aparece | A pessoa ainda não avisou a presença | Abra o projeto no cockpit; o painel avisa `/presenca` |
| O trabalho duplicado aparece | O segundo pedido do mesmo item não foi apontado | Confira a lista de conversas antes de abrir outra |

## 4. Nível Sênior: decisões, limites e riscos.
O coordenador não fica rodando. Ele acorda por evento e os eventos que chegam enquanto ele trabalha esperam numa fila e entram juntos na volta seguinte. Nunca há dois coordenadores do mesmo projeto ao mesmo tempo.
`projeto.*` só existe nas execuções do coordenador. `projeto.abrir_conversa` cria a tarefa e põe a execução para rodar sem esperar. Um vigia acompanha a execução, copia o checklist e o resultado para a tarefa, guarda o aviso para o resumo de quem está fora e acorda o coordenador a cada mudança de estado.
O coordenador não passa pelo juiz de evidência, porque só repassa o que as conversas fizeram. Um subagente separado, só com leitura, confere se a resposta final corresponde ao que foi feito. Reprovou, o coordenador recebe o motivo e continua. Na 2ª reprovação, a execução falha com `sem_evidencia`.
Cada conversa de um projeto ligado a um repositório git trabalha numa cópia própria (`git worktree`), num ramo só dela. Concluir uma conversa sem mudança apaga a cópia e o ramo. Duas conversas não pisam nos arquivos uma da outra.
Cada subagente trabalha num repositório git separado, em clone, e entrega um bundle que o pai audita antes de virar a branch. Nada do subagente é posto em pasta de trabalho do pai nem rodado antes disso.
A resposta da filha é cortada em 12.000 caracteres. O contexto dos subagentes, o texto das páginas, nunca chega ao modelo do pai.
A pesquisa profunda só aceita a resposta final quando cada `[n]` tem a linha `[n] título — URL` na lista do fim e cada URL foi lida com `web.ler` nesta execução ou num subagente. Uma URL inventada pelo modelo não passa.
O relógio dos projetos roda a cada 20 s. Despertares, lembretes, conversas travadas, PRs e check-ins passam por ele. Se o coordenador não puder trabalhar, ele tenta de novo com recuo de 1, 2, 4... minutos, até 4 h entre tentativas, e desiste depois de 10.
O check-in proativo segue regras: último check-in há menos de 20 h, nada. Falha nova, imediato. Pedido ao humano esperando há mais de 4 h, imediato. Sem tarefa aberta e sem atividade há 7 dias, silêncio. Projeto com menos de 3 dias, diário. Último check-in há 7 dias ou mais, semanal.
O pedido ao humano é tipado: `perguntar`, `segredo`, `login_mcp`, `tomar_controle`, `aprovar`, `acesso_computador` e `gasto`. O pedido vai para o banco com a execução e sobrevive a `kill -9`.
Com recomendada e sem `sem_volta`, o agente não para: a pergunta vira um cartão e ele segue na recomendada. Se a pessoa escolher outra, a escolha chega como orientação.
O briefing exige quatro coisas escritas: de onde parte, aonde chega, quais arquivos pode mexer e o "pronto quando" como comando. Faltou alguma, a delegação é recusada com a lista do que falta.
A caixa do que só a pessoa pode fazer guarda o pedido, a origem e o que ele destrava, sem notificar. Ela aparece quando a pessoa pedir.
O segundo pedido do mesmo item é apontado antes de abrir conversa. O só parecido passa.
Limite conhecido: uma execução de conversa que volta depois de reiniciar o gateway pode precisar de atenção. O código não oferece um comando para isso.

## 5. Itens cobertos
| Item | O que entrega | Onde está no código |
|---|---|---|
| 25.1d | deepagents: subagentes com contexto isolado, FS virtual com instantâneos, pesquisa profunda citada (20 fontes) | `crates/zylos-agente/src/pesquisa.rs`, `crates/zylos-agente/src/instantaneos.rs`, `apps/zylos-gateway/src/instantaneos_api.rs`, `tests/zylos-e2e/src/corpus_pesquisa.rs`, `apps/zylos-gateway/tests/pesquisa_profunda.rs`, `tests/zylos-e2e/examples/bench_pesquisa.rs` |
| 25.1h | paperclip/agency-agents/ruflo: catálogo curado, contratar persona em 1 clique, hooks de ciclo de vida, relatório semanal; empresa de 5 agentes cumpre meta | `crates/zylos-empresa/src/relatorio.rs`, `apps/zylos-gateway/tests/empresa_cinco.rs`, `crates/zylos-agente/tests/ganchos.rs`, `crates/zylos-ferramentas/src/design.rs` |
| 27.26 | Agentes ACP como subagentes e como cérebro (`lingua = "agente_acp"`) | `crates/zylos-agente/src/cerebro_agente.rs` |
| 31.1 | Núcleo `zylos-empresa::projeto` (estados, checklist, chat, cartões, avisos e resumo, memória, lembretes) | `crates/zylos-empresa/src/projeto.rs` |
| 31.2 | API `/api/v1/projetos/:nome` com tenant (SSE vai com 31.3) | `apps/zylos-gateway/src/projetos_api.rs`, `apps/zylos-gateway/tests/projetos_api.rs` |
| 31.3 | Ferramentas do coordenador e laço acordado por evento | `apps/zylos-gateway/src/coordenador.rs`, `apps/zylos-gateway/tests/coordenador.rs` |
| 31.4 | Abrir conversa sem esperar; estado e checklist ligados à execução | `apps/zylos-gateway/src/coordenador.rs` |
| 31.5 | Cartões com recomendação no `humano.perguntar`, caixa única e Telegram | `crates/zylos-ferramentas/src/embutidas/humano.rs` |
| 31.6 | Presença e resumo quando a pessoa está fora | `apps/zylos-gateway/src/projetos_api.rs`, `apps/zylos-gateway/src/coordenador.rs` |
| 31.7 | Cockpit: aba Projetos com testes de navegador | `apps/zylos-cockpit/src/components/projetos_panel.rs` |
| 31.8 | Desktop: contador, link `zylos://projeto`, worktree por conversa | `crates/zylos-empresa/src/worktree.rs` |
| 31.9 | Avaliação do coordenador no noturno | `examples/14_coordenador_de_projeto.rs` |
| 34.3 | (P0) Coordenação de agentes no mesmo repositório: quem leu um arquivo é avisado com o diff quando outro o edita; briefing estruturado entre subagentes (junto do 32.10) | `crates/zylos-agente/src/coordenacao.rs` |
| 32.10 | Painel de agentes paralelos com worktree e rewind | `apps/zylos-gateway/src/projetos_api.rs`, `apps/zylos-cockpit/src/components/projetos_panel.rs` |
| 35.3 | Catálogo tipado de pedidos ao humano e estado "aguardando humano" | `crates/zylos-agente/src/pedidos.rs`, `crates/zylos-ferramentas/src/embutidas/humano.rs` |
| 35.5 | Check-ins proativos do coordenador por regra | `crates/zylos-empresa/src/checkins.rs` |
| F39.14 | Uma execução pai não termina "deixa por conta" enquanto um ajudante interno ainda está trabalhando | `crates/zylos-agente/src/subagentes.rs` |
| F39.85 | Subagentes e agentes de código com limite provado por testes, não só prometido: nada de escrita, terminal ou código | `crates/zylos-agente/src/subagentes.rs` |
| F40.5 | Subagente verificador leve que revisa o patch antes da terminação do coordenador (F31) | `crates/zylos-agente/src/verificador.rs` |
| 42.1 | Bloco comum de regras de trabalho usado pelo coordenador e por `pedido_da_conversa` | `apps/zylos-gateway/src/coordenador.rs` |
| 42.2 | Pedido vale inteiro, dúvida resolvida pela leitura mais provável, afirmação com evidência… | `crates/zylos-agente/src/objetivo.rs` |
| 42.3 | Rótulo de origem em cada mensagem; nada de fora conta como aprovação | `crates/zylos-empresa/src/projeto.rs` |
| 42.4 | Reações com emoji no chat dos projetos, com "recebi" automático retirado quando… | `apps/zylos-cockpit/src/components/projetos_panel.rs` |
| 42.5 | Revisão por outro modelo depois de cada conversa de código | `crates/zylos-agente/src/verificador.rs` |
| 42.6 | Coordenador resume em uma frase o que cada conversa entregou | `apps/zylos-gateway/src/coordenador.rs` |
| 42.7 | Anexos na mensagem e biblioteca do projeto | `apps/zylos-gateway/src/projetos_api.rs` |
| 42.8 | Corrigir a própria mensagem com linha final "Editado:..." | `apps/zylos-gateway/src/projetos_api.rs` |
| 42.9 | Prioridade nos recados entre conversas: agora, próxima, depois | `apps/zylos-gateway/src/coordenador.rs` |
| 42.10 | Levar uma conversa para outra máquina | `apps/zylos-gateway/src/projetos_api.rs` |
| 42.11 | Subagente que herda o contexto em `agente.delegar` | `crates/zylos-agente/src/subagentes.rs` |
| 42.12 | Disciplina de testes: repetir só o que falhou, perguntar na 5ª repetição,… | `crates/zylos-agente/src/objetivo.rs` |
| 42.13 | Memória gravada pela conversa na hora e lembranças marcadas com a idade… | `crates/zylos-empresa/src/projeto.rs` |
| 42.14 | Artefatos publicados pelo gateway, com comentários respondidos pela conversa | `apps/zylos-gateway/src/projetos_api.rs` |
| 42.15 | Lista de conversas com filtro por estado e concluídas escondidas | `apps/zylos-cockpit/src/components/projetos_panel.rs` |
| 42.16 | Horários no fuso da pessoa | `apps/zylos-gateway/src/projetos_api.rs` |
| 42.17 | Lições da construção para o próprio zylos | `crates/zylos-prs/src/licoes.rs` |
| 54.15 | Palavras do Victor como fonte da direção: contrariar pedido ou cortar escopo ex… | `crates/zylos-agente/src/objetivo.rs` |
| 54.17 | Subagente começa lendo `worker.md`; veredito sempre de quem não escreveu; liçõe… | `crates/zylos-agente/src/subagentes.rs` |
| 58.4 | Quarentena de subagentes: cada subagente trabalha em clone separado e entrega um… | `crates/zylos-agente/src/worktree.rs` |
| 65.6 | Tarefa só começa com briefing completo. Antes de abrir conversa de código ou sub… | `crates/zylos-agente/src/briefing.rs`, `crates/zylos-agente/tests/briefing_delegar.rs` |
| 79.5 | Trabalho duplicado, em crates/zylos-empresa e no coordenador: antes de abrir co… | `crates/zylos-empresa/src/duplicado.rs`, `apps/zylos-gateway/src/coordenador.rs` |
| 79.7 | Caixa do que só a pessoa pode fazer, por projeto: guarda o pedido, a origem e o… | `crates/zylos-empresa/src/pendencias.rs` |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real.
