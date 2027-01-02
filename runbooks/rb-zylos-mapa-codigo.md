# Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-agente`, `crates/zylos-ferramentas`, `crates/zylos-grafo-codigo`, `crates/zylos-prs`, `crates/zylos-sandbox`, `apps/zylos-gateway`, `apps/zylos-cockpit`

## 1. O que é

Este runbook junta as partes do zylos que ajudam a entender e a mudar código sem ler tudo. O mapa de código mostra quem chama quem, com arquivo e linha. O LSP mostra erros logo depois de cada edição e responde "ir para a definição" e "quem usa isto". A revisão de código roda por níveis, com verificadores independentes. O modo programador lê as regras do repositório e roda testes antes de encerrar. O code mode deixa o modelo escrever um programa em JavaScript ou Python que chama as ferramentas, e só o resultado volta para o contexto.

O pacote não diz como ligar cada parte na tela. Por isso, este documento usa só comandos, rotas, variáveis e arquivos que o pacote lista. Quando falta um comando, o texto diz isso em vez de inventar.

## 2. Nível Júnior: passo a passo

### Antes de começar

1. Abra o terminal no Windows.
2. Rode `zylos-cli status`. Se o gateway não responder, pare e peça ajuda.
3. Rode `zylos-cli doutor` para ver executores de código, agentes de código externos e integridade dos bancos.
4. Se o`zylos-cli doutor` mostrar problema, pare e peça ajuda. Não continue editando código.

### Revisar um trecho antes de aprovar

1. No chat, no cockpit ou com `zylos-cli bot executar`, peça a revisão com o comando `/revisao`.
2. Para um nível maior, use `/revisao alto`. Para corrigir e comentar no PR, use `/revisao alto corrigir comentar`.
3. Leia o relatório. Ele vem do mais grave ao menos grave, com arquivo e linha.
4. Se o relatório pedir aprovação, aprove só depois de ler o diff.
5. Se o relatório não aparecer, pare e peça ajuda. O código não oferece um comando de terminal para `/revisao`.

### Ver o que uma edição mudou

1. Peça a edição ao bot.
2. Antes de aprovar, olhe o diff no passo da linha do tempo ou no cartão de aprovação.
3. O diff mostra o que foi tirado e o que foi posto, com três linhas de contexto.
4. Se o diff não aparecer, pare e peça ajuda.

### Usar o modo programador

1. Coloque as regras do projeto em `AGENTS.md` ou `CLAUDE.md` na raiz do repositório.
2. Em subpastas com regras próprias, coloque o arquivo na subpasta.
3. Peça a tarefa ao bot do modo programador.
4. O agente lê as regras da raiz no começo e as regras da subpasta junto do resultado da chamada.
5. Se o bot terminar sem rodar testes, pare e peça ajuda. O laço avisa até três vezes e depois encerra como falha com o motivo `sem_verificacao`.

### Usar o code mode

1. Peça ao bot uma tarefa que precise de várias chamadas de ferramentas.
2. O bot pode responder com `programa.executar` em vez de chamadas diretas.
3. O programa roda sem rede e sem chaves. Só o resultado volta para o contexto.
4. Se o programa pedir aprovação, aprove só depois de ler o que ele vai fazer.
5. Se o resultado não voltar, pare e peça ajuda.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos de terminal

| Comando | Para que serve |
|---|---|
| `zylos-cli status` | Check gateway and subsystem health |
| `zylos-cli doutor` | Diagnóstico desta máquina: executores de código, agentes de código externos e a integridade dos bancos do zylos |
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot: ele usa as ferramentas, e a CLI acompanha e pergunta quando ele pedir aprovação ou fizer uma pergunta |
| `zylos-cli bot decidir <EXECUCAO>` | Aprova ou recusa o que uma execução está esperando |
| `zylos-cli bot modo <EXECUCAO> <MODO>` | Troca o modo de permissão de uma execução parada esperando aprovação ou resposta |
| `zylos-cli bot responder <EXECUCAO> <RESPOSTA>` | Responde a pergunta que uma execução fez |
| `zylos-cli sandbox baixar-runtimes` | Baixa os runtimes WebAssembly (Python e JavaScript) agora, conferindo o hash |
| `zylos-cli sandbox preparar-wsl` | Windows: cria a distro WSL `zylos-sandbox` (Alpine, sem discos do Windows, sem interop) |
| `zylos-cli prs revisar` | Revisão local do diff `base...HEAD` da pasta atual pelos dois modelos (48.3); sai 2 quando o portão barra |
| `zylos-cli prs triagem` | O que cada PR aberto precisa agora, por prioridade (48.5) |
| `zylos-cli prs sim <NUMERO>` | Dá o sim para o PR entrar no master (vale só para o commit atual dele) |
| `zylos-cli prs vigiar <NUMERO>` | Só vigia um PR já aberto, sem dar sim |
| `zylos-cli prs enviar <NUMERO>` | Dá o sim e vigia o PR até o merge |
| `zylos-cli prs rodar` | Uma rodada da fila: CI, sim/regras, lotes, merge e conferência do master |
| `zylos-cli prs triar <PR> <ID> <DECISAO>` | O autor responde a um achado aberto: consertar, contestar, escalar ou recusar |
| `zylos-cli prs rejeitar --motivo <MOTIVO> <PR> <ID>` | Rejeita um achado aberto da revisão de código: vira lição e não volta igual |
| `zylos-cli prs licoes-semana` | Junta as lições da semana em `.zylos/revisao.toml` e abre um PR com elas |
| `zylos-cli prs jornada <NUMERO>` | Repete na sandbox os passos da jornada descritos no PR e guarda a prova |
| `zylos-cli prs metricas` | Tempo até o 1º comentário, tempo na fila e rodadas de revisão, por risco |
| `zylos-cli prs pre-push <REMOTO> [URL]` | Gancho pre-push: recusa push com caminho pessoal, id interno ou segredo |
| `zylos-cli prs instalar-guarda` | Instala o gancho pre-push da F54.2 no repositório da pasta atual |
| `zylos-cli prs preparar <URL>` | Clona o repositório na pasta da fila (uma vez) |
| `zylos-cli prs nao <NUMERO>` | Retira o sim de um PR |
| `zylos-cli prs estado` | Mostra sims, merges conferidos e gasto do dia |
| `zylos-cli rastros trajetorias` | As execuções concluídas como dados de ajuste fino |
| `zylos-cli rastros listar` | Execuções recentes |
| `zylos-cli rastros ver <ID>` | Os spans de uma execução |
| `zylos-cli rastros exportar <ID>` | O rastro no formato OTLP/HTTP JSON |
| `zylos-cli execucao listar` | Lista as execuções mais recentes |
| `zylos-cli execucao descrever <ID>` | Mostra os detalhes de uma execução pelo id |
| `zylos-cli task status <ID>` | Estado de uma execução do agente |
| `zylos-cli task cancel <ID>` | Cancela uma execução do agente |
| `zylos-cli task submit <SPEC_PATH>` | Envia um DAG (YAML/JSON) para /api/v1/orchestrate |
| `zylos-cli instrucoes ver [PASTA]` | Mostra o que o agente lê nesta pasta (ZYLOS.md, AGENTS.md, CLAUDE.md, regras) |
| `zylos-cli instrucoes pilha [PASTA]` | Mostra a pilha de instruções do começo: cada camada, o modo dela e se ficou ativa, escondida ou com uma seção trocada por outra |
| `zylos-cli instrucoes revisar [PASTA]` | Compara as regras do ZYLOS.md com a última versão vista e diz quais specs, planos e skills citam o que mudou |
| `zylos-cli instrucoes iniciar <BOT>` | Pede ao bot para ler o repositório da pasta fixa dele e escrever o primeiro ZYLOS.md |
| `zylos-cli lote dividir <ARQUIVO>` | Divide as tarefas do arquivo (.toml com `[[tarefa]]` ou .json) em ondas sem conflito |

### Ferramentas do agente

| Ferramenta | Para que serve |
|---|---|
| `codigo.mapa` | Mapa de símbolos (funções, tipos, classes) com arquivo e linha |
| `codigo.ligacoes` | Quem chama um símbolo e o que ele chama, com arquivo, linha, trecho e confiança. Com `ate`, mostra o caminho de chamadas de uma função até outra (85.10) |
| `codigo.impacto` | Raio de impacto de uma mudança, a partir de nomes de símbolos, de um diff ou de uma ref git |
| `codigo.empacotar_contexto` | Pacote de contexto de código que cabe num orçamento de tokens |
| `codigo.resumir` | Resume em uma linha cada arquivo ainda sem resumo, com o modelo barato do bot. Tem custo |
| `codigo.explicar` | Páginas que explicam o projeto, uma por parte, e a visita guiada. Tem custo |
| `codigo.diagnosticos` | Erros e avisos de um arquivo |
| `codigo.definicao` | Onde um símbolo foi definido |
| `codigo.referencias` | Quem usa um símbolo |
| `arquivos.escrever` | Escreve um arquivo |
| `arquivos.editar` | Edita um arquivo |
| `arquivos.editar_varios` | Várias trocas em vários arquivos, tudo ou nada |
| `arquivos.aplicar_patch` | Muda vários arquivos de uma vez, tudo ou nada |
| `arquivos.ler` | Lê um arquivo |
| `testes.rodar` | Roda os testes fora da sandbox |
| `testes.rodar_isolado` | Roda testes no contêiner sem rede, sem aprovação |
| `codigo.executar` | Executa código |
| `git.commit` | Faz commit |
| `git.ramo` | Cria ou troca de ramo |
| `git.enviar` | `git push` do ramo atual (nunca força) |
| `github.abrir_pr` | Abre o pull request do ramo atual |
| `github.comentar_pr` | Publica uma revisão no pull request do ramo atual |
| `programa.executar` | Roda um programa em JavaScript ou Python que chama as ferramentas |
| `programa.api` | Mostra as assinaturas de um namespace do programa |
| `programa.salvar` | Salva um programa como skill |
| `skills.listar` | Lista skills por nome e descrição |
| `skills.ler` | Lê as instruções de uma skill |
| `skills.copiar` | Copia a pasta de uma skill para o espaço de trabalho |
| `design.conferir` | Confere piso, reflexo e acabamento de uma página em HTML e CSS |
| `previa.abrir` | Sobe o servidor de desenvolvimento do app |
| `previa.conferir` | Confere a página sob pedido |
| `previa.fechar` | Para o servidor da prévia |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_BUSCA_SENTIDO` | `0` desliga a busca pelo sentido da pergunta e volta à busca por palavras |
| `ZYLOS_LSP` | `desligado` desliga tudo do LSP |
| `ZYLOS_LSP_APOS_EDITAR` | `desligado` desliga só a lista depois de gravar |
| `ZYLOS_LSP_ESPERA_EDICAO_S` | Padrão 20. Quanto a gravação espera pelos erros |
| `ZYLOS_LSP_RUST` | Troca o comando do servidor Rust |
| `ZYLOS_LSP_PYTHON` | Troca o comando do servidor Python |
| `ZYLOS_LSP_TYPESCRIPT` | Troca o comando do servidor TypeScript/JavaScript |
| `ZYLOS_LSP_GO` | Troca o comando do servidor Go |
| `ZYLOS_PREVIA_APOS_EDITAR` | Liga a conferência da prévia depois de cada edição |
| `ZYLOS_GITHUB_TOKEN` | Autentica no GitHub sem pôr a chave na linha de comando |
| `ZYLOS_GITHUB_API` | Endereço da API do GitHub |
| `ZYLOS_SKILLS_DIR` | Pastas de skills, separadas como no PATH |
| `ZYLOS_SKILLS_EXIGIR_ASSINATURA` | Exige assinatura das skills |
| `ZYLOS_SKILLS_HOSTS` | Hosts permitidos para skills |
| `ZYLOS_CHAVES_CONFIAVEIS` | Chaves confiáveis |
| `ZYLOS_DADOS` | Pasta de dados |
| `ZYLOS_PASTAS_APROVADAS` | Pastas aprovadas para o benchmark |
| `ZYLOS_BOT` | Bot usado no benchmark de code mode |
| `ZYLOS_BENCH_TAREFAS` | Quantas tarefas rodar no benchmark |
| `ZYLOS_BENCH_REPETICOES` | Repetições de cada tarefa no benchmark |
| `ZYLOS_BENCH_SAIDA` | Arquivo de saída do benchmark |
| `ZYLOS_BENCH_GRUPO` | Grupo de tarefas do benchmark |

### Rotas

| Rota | Para que serve |
|---|---|
| `GET /api/v1/execucoes` | Lista execuções no cockpit |
| `GET /api/v1/execucoes/:id` | Mostra os passos de uma execução |
| `POST /api/v1/execucoes/:id/bifurcar` | Bifurca a partir de um passo |
| `GET /trajetorias` | Execuções concluídas em formato de chat com ferramentas |
| `POST /api/v1/orchestrate` | Recebe um DAG de `task submit` |
| `/` | Rota da prévia |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O agente termina sem rodar testes | O bot tem `testes.rodar` e o laço avisou três vezes | Rode `testes.rodar` depois da última mudança |
| O teste passa mas nenhum teste rodou | O log mostra `0 passed; 0 failed` | Corrija o filtro ou o comando de teste |
| Erro de tipo não aparece depois da edição | O arquivo não está num projeto ou o servidor não está instalado | Instale o servidor da linguagem e confira `ZYLOS_LSP` |
| O LSP demora na primeira chamada | O servidor está indexando o projeto | Espere a indexação terminar |
| O programa não chama a ferramenta | A ferramenta pede aprovação humana | Use uma ferramenta sem aprovação ou aprove antes |
| O programa demora demais | O tempo do host com as ferramentas não conta no limite do programa | Use `tempo_total` para cortar tudo |
| O diff não aparece no cockpit | A edição não passou por `arquivos.escrever` ou `arquivos.editar` | Use uma dessas ferramentas |
| A regra da subpasta não foi lida | O agente ainda não mexeu num arquivo da subpasta | Peça uma edição num arquivo da subpasta |
| O mapa de código não mostra uma ligação | O símbolo não existe no código lido | Confira o nome do símbolo |
| Não aparece caminho entre duas funções | Uma chama a outra por reflexão, injeção ou configuração, que o texto do código não mostra | Peça `codigo.ligacoes` de cada uma e siga pela ligação que faltar |
| A busca de código avisa que só casou palavras | Muitos arquivos ainda sem resumo | Peça ao bot para usar `codigo.resumir`. O primeiro resumo de um projeto grande custa alguns dólares |
| A busca nunca usa o sentido da pergunta | O bot não tem `resumo` em `[modelos]`, ou `ZYLOS_BUSCA_SENTIDO=0` | Defina o modelo barato em `[modelos] resumo` |
| Uma página da explicação avisa que o código mudou | Um arquivo que ela cita mudou depois dela | Peça `codigo.explicar`: só as páginas velhas são refeitas, e as suas correções ficam |
| `codigo.explicar` diz que não mexeu numa página | O arquivo é da pessoa, ou perdeu o comentário `zylos:guia` do fim | Renomeie o arquivo e rode de novo |
| `codigo.explicar` diz que o modelo não explicou com prova | As frases vieram sem trecho que exista no código, ou foram reprovadas | Rode de novo ou troque o modelo de `[modelos] resumo` |
| Uma ligação saiu com confiança baixa | O nome se repete e o código não diz o tipo de quem recebe a chamada | Abra o trecho e confira. Um tipo escrito no `let` ou no parâmetro resolve |
| O raio de impacto não achou um arquivo | O diff não inclui a função mudada | Use o nome do símbolo ou uma ref git |
| A revisão não verifica achados | O nível é `baixo` | Use `/revisao alto` ou maior |
| O PR não entra no master | Falta o sim ou o diff mudou depois do sim | Rode `zylos-cli prs sim <NUMERO>` de novo |
| O push foi recusado | Caminho pessoal, id interno ou segredo no push | Corrija o conteúdo e rode `zylos-cli prs pre-push <REMOTO>` |
| A prévia quebrou depois da edição | Status ruim, tela de erro ou sem conexão | Corrija o erro e rode `previa.conferir` |

## 4. Nível Sênior: decisões, limites e riscos

O mapa de código usa árvore sintática (tree-sitter) para Rust, Python, TypeScript/TSX, JavaScript, Go, Java, C#, Kotlin e PHP. Cada ligação traz arquivo, linha, trecho e confiança. O pacote diz que a cobertura contra o rust-analyzer ficou entre 96,8% e 100% das referências em 12 sorteios de 30 funções. Ligações firmes são as que o código marca como certas.

O caminho entre duas funções é o mais curto só com ligações firmes. Se não houver, ele usa também as possíveis, e cada passo diz a sua confiança. O mapa guardado leva a marca do leitor que o fez: quando uma versão nova do zylos lê o código de outro jeito, o mapa é refeito sozinho.

O raio de impacto parte de nomes de símbolos, de um diff ou de uma ref git (`desde`). Ele lista quem é afetado, com a distância em chamadas. O pacote diz que, em 11 commits antigos que mudaram a assinatura de uma função usada em outro arquivo, o raio achou 11 de 11 arquivos afetados, com a meta de 90%.

O LSP usa um cliente próprio por stdio com rust-analyzer, pyright, typescript-language-server e gopls. Os erros entram no fim da resposta da ferramenta de escrita. Só acontece quando o arquivo está num projeto com `Cargo.toml`, `package.json`, `pyproject.toml` ou `go.mod` acima dele e o servidor está instalado. O servidor fica aberto por projeto e é reaproveitado entre chamadas.

A revisão `/revisao` troca o comando pelo roteiro antes de dar a tarefa ao bot. O nível escolhe quantos revisores e quanta verificação. De `alto` para cima, cada achado é conferido por um `verificador-achado` que não o produziu. `corrigir` aplica as correções dos confirmados e roda os testes. `comentar` publica a revisão no PR com `github.comentar_pr` e pede aprovação.

O modo programador lê `AGENTS.md` e `CLAUDE.md` da raiz no começo da execução, quando `[programador] regras = true`. As regras de subpasta entram junto do resultado da chamada, uma vez por arquivo de regras. O texto vem do repositório, então entra marcado: vale como orientação do projeto, nunca acima das instruções do sistema nem das permissões.

Os ganchos pré-commit rodam antes do `git.commit` com `codigo.executar`. Um gancho falha também por `codigo_saida` diferente de 0. O pacote não diz o nome de um comando de terminal para esses ganchos.

O code mode roda o programa no executor WASM, sem rede e sem chaves. No JavaScript, as chamadas no mesmo tique vão num lote só e o host roda em paralelo. No Python, o lote é `zylos.paralelo([...])`. Cada chamada de dentro passa por esquema, governança (egress), aprovação e livro de evidências. Ferramentas internas são recusadas. As que pedem aprovação ficam fora do programa.

O tempo que o host gasta com as ferramentas não conta no tempo-limite do programa. O `tempo_total` corta tudo, inclusive ferramenta lenta. O pacote diz que o limite de chamadas e o teto de saída existem, mas não fixa os números aqui.

O `programa.api` mostra só o que o programa pode chamar. As declarações tipadas são geradas dos esquemas JSON, por namespace, incluindo `mcp.<servidor>`. O modelo vê só a lista de namespaces na descrição de `programa.executar` e pede as assinaturas de um namespace com `programa.api`.

O `programa.salvar` pede aprovação, grava `SKILL.md` e `programa.js` ou `programa.py` na pasta de skills. Depois, `programa.executar {skill, entrada}` roda o programa salvo.

O `[codigo_modo]` no bot liga com `auto` quando há ferramentas nativas e provedor não local. O gateway liga `ProgramasWasm` em `execucoes_api.rs` com `tempo_s` de 1 a 300 e `max_chamadas` de 1 a 500. Se `programa.*` for negado, o modo desliga.

O `apply_patch` muda vários arquivos de uma vez, tudo ou nada. Primeiro tudo em memória. Depois grava em ordem, com `pontos::guardar_antes` antes de cada escrita. Se uma escrita falhar no meio, as anteriores são desfeitas.

O `arquivos.editar_varios` também é tudo ou nada. O pacote não diz o formato dele.

A varredura reversa do grafo parte do índice e confere se cada arquivo indexado ainda existe. Os que sumiram são comparados com os arquivos novos pelo conjunto de símbolos, para dizer "provavelmente virou X". Só acusa: nunca apaga nem reescreve o índice.

A atualização incremental do grafo só tira um símbolo quando ele some do texto. Texto cortado mantém a versão antiga. O pacote diz que isso evita esquecer função por engano.

A busca do `codigo.empacotar_contexto` também procura pelo sentido da pergunta quando o bot tem um modelo barato em `[modelos] resumo`. O modelo acrescenta palavras à pergunta, a busca olha também os resumos, e o modelo escolhe 5 dos 20 primeiros arquivos. Se ele falhar ou citar um arquivo fora da lista, vale a ordem da busca. Os resumos ficam na pasta `grafo` da pasta de dados, em `<projeto>-resumos.json`, e só o arquivo que muda é resumido de novo. O texto do arquivo sai pela mesma proteção das outras chamadas ao modelo. Medidas e custo em `evals/codigo/README.md`.

Em Rust, uma chamada como `x.abrir()` liga ao método do tipo de `x` quando o código o deixa claro: parâmetro, campo, `let` com tipo ou construtor. Quando o tipo não está claro e o nome se repete, a ligação sai com confiança baixa, que quer dizer possível.

O `codigo.empacotar_contexto` monta um pacote que cabe num orçamento de tokens. Quando não cabe tudo, degrada em níveis: corpo inteiro, só assinatura, só referência. Cada omissão leva um marcador que `arquivos.ler` resolve com caminho, `inicio_linha` e `max_linhas`.

O `design.conferir` confere piso, reflexo e acabamento em HTML e CSS, sem navegador. O resultado traz `passou` quando não há piso nem reflexo sem motivo. Serve de gancho `ao_concluir` com `bloquear`.

A prévia sobe o servidor de desenvolvimento em segundo plano, acha a URL local na saída e espera a página responder. Só endereços locais: a prévia nunca busca fora. Cada edição de arquivo confere a página sozinha.

As regras de sintaxe ficam em `.zylos/regras-sintaxe.toml` e rodam nos `.rs` mudados do PR, fora de código de teste. O arquivo lista chamadas de método e macros que viram achado.

As instruções de revisão por pasta ficam em `.zylos/revisao.toml`. Os guias `AGENTS.md`/`CLAUDE.md` das pastas dos arquivos mudados entram junto, da raiz para a pasta mais funda.

O manual de comportamentos liga cada comportamento do harness aos pontos do código e aos campos do estado da execução. O catálogo é escrito à mão em `docs/manual-zylos/comportamentos.toml`. O resto sai do grafo de chamadas. Âncora que sumiu aparece em `faltando`.

Risco: o pacote não diz como ligar o LSP, o code mode ou o modo programador na tela. Não invente um botão.

Risco: o pacote não diz o comando de terminal para `/revisao`. Use o chat, o cockpit ou `zylos-cli bot executar`.

Risco: o pacote não diz o nome do comando de terminal para `codigo.mapa`, `codigo.ligacoes`, `codigo.impacto`, `codigo.diagnosticos`, `codigo.definicao` ou `codigo.referencias`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `programa.executar`, `programa.api` ou `programa.salvar`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `testes.rodar_isolado`. É ferramenta do agente.

Risco: o pacote não diz o nome do comando de terminal para `design.conferir`, `previa.abrir`, `previa.conferir` ou `previa.fechar`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `skills.listar`, `skills.ler` ou `skills.copiar`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `arquivos.aplicar_patch` ou `arquivos.editar_varios`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `git.ramo`, `git.enviar`, `github.abrir_pr` ou `github.comentar_pr`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `codigo.executar` ou `git.commit`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `web.buscar` ou `web.ler`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `mcp.<servidor>`. São ferramentas do agente.

Risco: o pacote não diz o nome do comando de terminal para `loja.*`, `clima.agora` ou `cambio.cotacao`. São ferramentas falsas do benchmark.

Risco: o pacote não diz o nome do comando de terminal para `zylos.mcp`. É ferramenta do agente.

Risco: o pacote não diz o nome do comando de terminal para `mcp.github`. É ferramenta do agente.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.72 | Escolhe os símbolos mais relevantes para a pergunta, com arquivo e linha | `crates/zylos-grafo-codigo/src/ranking.rs` |
| F39.75 | Mapa de ligações do código: quem chama, impacto e pacote de contexto | `crates/zylos-ferramentas/src/grafo.rs` |
| F92.1 | Acha o código pelo sentido da pergunta | `crates/zylos-ferramentas/src/busca_sentido.rs`, `crates/zylos-grafo-codigo/src/sentido.rs` e `crates/zylos-agente/src/apoio.rs` |
| F92.4 | Explicação do projeto em páginas, com visita guiada | `crates/zylos-ferramentas/src/explicar.rs`, `crates/zylos-grafo-codigo/src/explicacao.rs` e `pagina.rs` |
| F92.5 | Quem usa cada método, sem confundir nomes iguais | `crates/zylos-grafo-codigo/src/tipos.rs`, `ling_rust.rs` e `resolver.rs` |
| 25.1i | ecc: AGENTS.md/CLAUDE.md lidos pelo agente de código, hooks pré-commit, skills de código; 10 tarefas | `crates/zylos-agente/src/regras.rs` e `[programador] regras` (raiz no prompt de sistema, subpasta junto do resultado, `regras_lidas`), `[programador] pre_commit` (ganchos antes do `git.commit` com `codigo.executar`; gancho falha também por `codigo_saida` ≠ 0), skills do repositório em `skills.*` |
| 25.1l | grok-build: diff revisável, testes no sandbox, laço testa-corrige, delegação; 7 de 10 bugs semeados | `crates/zylos-ferramentas/src/diff.rs` (diff unificado por maior subsequência comum, 3 linhas de contexto), `dados.diff` e `arquivos::previa` em `arquivos.escrever/editar`, `testes.rodar_isolado` em `codigo.rs` (testes no contêiner sem rede, sem aprovação), `unittest` quando falta `pytest` |
| 25.1n | hallmark, raven e demais: reler README e encaixar | READMEs relidos e encaixe em `docs/reverse-engineering/encaixe-25-1n-2026-12-02.md`. Hallmark: `zylos_ferramentas::design` (`design.conferir`, piso/reflexo/acabamento, `ignorar` com motivo só fora do piso, `passou` para gancho). Smithtune: `zylos_agente::trajetorias` (execuções boas viram exemplos de chat com ferramentas, divisão por hash com semente) |
| 30.1 | Ponte JSON-RPC no `executor_wasm` | `zylos-sandbox/src/programa/mod.rs` (`executar_programa`, `Ponte`, lote paralelo, relógio sem o tempo do host via `epoch_deadline_callback`, `tempo_total`, limite de chamadas, teto de saída); `executor_wasm::rodar_modulo_com`; testes `tests/programa.rs` (10) |
| 30.2 | Módulo `zylos` em JavaScript | `programa/preludio.js` (proxy `zylos.<ns>.<ferramenta>`, lote por tique, `ErroFerramenta` com a pilha do ponto da chamada, `zylos.paralelo`); testes `js_*` |
| 30.3 | Caminho único de chamada | `zylos-agente/src/programa.rs` (`PonteAgente`: internas recusadas → `precisa_aprovacao` → esquema → `governanca.antes` → `Registro::chamar`); passos filhos com `pai` e evidência via `governanca.depois` (`registrar_filhos`); testes `tests/programa.rs` (egress bloqueia segredo, livro com programa + 2 filhos, aprovação `nunca`) |
| 30.4 | Ferramenta `programa.executar` | `zylos-ferramentas/src/programa.rs` (`programa.executar`, `Programas`, `Atendente`, `RelatorioPrograma::para_modelo`), `codigo::ProgramasWasm`, `Agente::com_programas`; resultado com rede de dentro marcado como externo; teste `javascript_de_verdade_no_wasm` |
| 30.5 | Declarações tipadas e `programa.api` | `zylos-ferramentas/src/programa_api.rs` (esquema JSON → TypeScript e stub Python, por namespace; `mcp.<servidor>` incluso); `programa.api` no laço mostra só o que o programa pode chamar; testes `typescript`, `python`, `programa_api_mostra_so_o_que_o_programa_pode_chamar` |
| 30.6 | `[codigo_modo]` no bot | `zylos-pensar/src/bots.rs` (`SecaoCodigoModo`, `auto` liga com ferramentas nativas e provedor não local); gateway liga `ProgramasWasm` em `execucoes_api.rs` (`tempo_s` 1–300, `max_chamadas` 1–500, `programa.*` negado desliga); teste `codigo_modo` |
| 30.7 | Cockpit: programa e chamadas filhas | `linha_do_tempo.rs`: passo do programa mostra linguagem, número de chamadas e o código; filhos com "↳ … (no programa do passo N)"; teste `programa_e_chamadas_filhas` |
| 30.8 | Programa vira skill | `programa.salvar` (pede aprovação; grava `SKILL.md` + `programa.js`/`.py` na pasta de skills) e `programa.executar {skill, entrada}`; teste `salva_e_acha_o_programa` |
| 30.9 | Módulo `zylos` em Python | `programa/preludio.py` (`zylos.x.y(...)`, `.pedido()` + `zylos.paralelo`, `resultado`/`zylos.responder`, traceback só com `programa.py`); testes `python_*` |
| 30.10 | Benchmark e `docs/codigo-modo.md` | 🟡 `examples/11_codigo_modo.rs` (20 tarefas, direto × programa, medianas por grupo), `docs/codigo-modo.md`, seção 3 de `docs/benchmarks/README.md`, noturno roda 6 tarefas |
| 34.24 | (P1) Página como árvore de acessibilidade com refs (@e1), motor leve opcional e fase de exploração que gera o manual do app | 🟡 `zylos-browser/src/snapshot.rs` (refs `@eN` duráveis) + `navegador.retrato` e `ref` em clicar/digitar; testes `interactive_roles_ganham_ref`, `refs_duraveis_entre_snapshots`, `abre_preenche_e_le` com Chromium |
| 37.17 | `/revisao` com quatro níveis (revisores por lente, verificação independente de cada achado de `alto` para cima), `corrigir` e `comentar`; papéis embutidos `revisor-codigo` e `verificador-achado`; nova ferramenta `github.comentar_pr` | `cargo test -p zylos-gateway --test execucoes_api revisao_vira_o_roteiro_com_verificacao` |
| 37.18 | Inteligência de código (LSP): erros de tipo logo depois de cada edição, "ir para a definição" e "quem usa isto" | `crates/zylos-ferramentas/src/lsp/` (19 unitários), `crates/zylos-ferramentas/tests/lsp_real.rs` com rust-analyzer de verdade (pulado se ele não estiver instalado); docs em `docs/agente.md` e `docs/ferramentas.md` |
| 38.5 | Mapa de código com ligações (quem chama quem, com arquivo e linha) por árvore sintática (tree-sitter) | crate `zylos-grafo-codigo` (tree-sitter: Rust, Python, TypeScript/TSX, JavaScript, Go). Cada ligação traz arquivo, linha, trecho e confiança |
| 38.6 | Raio de impacto antes de editar, sobre o 38.5 | raio de impacto (`raio_por_simbolos`, `raio_por_linhas`, `linhas_do_diff`) |
| F39.73 | Respostas sobre código cabem no limite do turno: o contexto é empacotado com cortes marcados que o bot consegu | 🟡 — |
| F40.8 | Handbook do próprio zylos (grafo de chamadas via rust-analyzer + visão leitura/escrita de estado) | 🟡 testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC |
| 46.4 | `apply_patch` em vários arquivos que desfaz tudo se falhar | `zylos-ferramentas/src/patch.rs`; `patch::testes` (13), inclusive `dez_trechos_falha_no_quinto_volta_tudo` |
| 48.1 | Instruções de revisão por pasta (glob → texto) num arquivo do repositório, mais… | `crates/zylos-prs/src/instrucoes.rs` (`.zylos/revisao.toml`) |
| 48.2 | Aprendizados de revisão: quando a pessoa rejeita ou corrige um achado, guardar … | `crates/zylos-prs/src/triagem_autor.rs` (contestação aceita vira lição) |
| 48.4 | Regras de sintaxe (estilo ast-grep, em Rust) guardadas no repositório e rodadas… | `crates/zylos-prs/src/sintaxe.rs` (`.zylos/regras-sintaxe.toml`) |
| 56.15 | Regras de arquitetura (quem pode depender de quem) checadas no CI via `cargo me…` | `arquitetura.toml` + `examples/tests/arquitetura.rs` |
| 56.17 | Testes de teclado/acessibilidade por padrão (setas, tab, digitar para buscar) n… | `apps/zylos-cockpit/src/teclado.rs` |
| 63.20 | Varredura reversa do grafo de código | `zylos-grafo-codigo::reversa` (sumiu / mudou de nome); `Retrato` guardado por pasta; `codigo.ligacoes` avisa |
| 65.16 | Grafo de código não esquece função por engano. Na atualização, símbolo só sai se… | 🟡 `crates/zylos-grafo-codigo/src/lib.rs` (`atualizar`): símbolo só sai quando some do texto; texto cortado mantém a versão antiga |
| F39.47 | `codigo.simbolo`: definição, usos e testes de um símbolo numa chamada, sem LSP ligado | 🟡 `crates/zylos-grafo-codigo/src/simbolo.rs` |
| F39.63 | Mapa do código na memória: chama, depende de e teste de, presos ao commit, com resumo no começo da conversa | 🟡 `crates/zylos-fatos/src/codigo.rs` e `crates/zylos-ferramentas/src/mapa_codigo.rs` |
| F39.74 | Busca de código por relevância (o que importa e o que mudou), medida no noturno | 🟡 `crates/zylos-grafo-codigo/src/relevancia.rs` |
| 85.10 | Mapa do código com Java, C#, Kotlin e PHP, caminho entre duas funções e índice refeito quando o leitor muda | `crates/zylos-grafo-codigo/src/ling_classes.rs`, `crates/zylos-grafo-codigo/src/caminho.rs` e `versao_do_leitor`; ideia do spannercg (MIT) |
| 92.1 | Busca de código pelo sentido da pergunta, com resumo de cada arquivo | 🟡 `crates/zylos-grafo-codigo/src/sentido.rs`, `crates/zylos-ferramentas/src/busca_sentido.rs` (`codigo.empacotar_contexto`, `codigo.resumir`) |
| 92.4 | Explicação do projeto em páginas, só com frase que tem trecho no código | 🟡 `crates/zylos-ferramentas/src/explicar.rs` (`codigo.explicar`), `crates/zylos-grafo-codigo/src/explicacao.rs` |
| 92.5 | Quem usa cada função sem confundir nomes iguais, pelo tipo de quem recebe a chamada | `crates/zylos-grafo-codigo/src/tipos.rs` |

## Ver também

- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](rb-zylos-aprovacao-unica.md)
- [Runbook: controle do mouse, teclado e tela do PC (zylos)](rb-zylos-controle-computador.md)
- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](rb-zylos-executores-codigo.md)
- [Runbook: HTTP, OpenAPI, Composio, Google Workspace, bancos, canais (Telegram, Discord, WhatsApp), adaptadores (zylos)](rb-zylos-integracoes.md)
- [Runbook: memória, fatos, perfil, notas, sincronização (zylos)](rb-zylos-memoria-do-bot.md)
- [Runbook: respostas que as ferramentas devolvem ao bot (zylos)](rb-zylos-respostas-ferramentas.md)
