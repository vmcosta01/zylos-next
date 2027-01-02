# Referência das ferramentas

Gerada a partir do registro (`cargo test -p zylos-gateway --test referencia_ferramentas`; com `ZYLOS_ATUALIZAR_DOCS=1` o teste reescreve este arquivo). Ative famílias no `[ferramentas] permitidas` do bot, por exemplo `["web.*", "arquivos.*"]`.

O efeito decide a aprovação: **escrita externa** e **irreversível** pedem aprovação humana por padrão, e as marcadas com **pede aprovação** também; `[aprovacao] sempre` e `nunca` no `bot.toml` mudam isso por ferramenta. Ferramentas de **rede** devolvem conteúdo marcado como não confiável. As marcadas com **sai (egress)** mandam os argumentos para fora: antes de rodar, o egress procura segredos, chaves de API e dados pessoais neles e bloqueia ou pede aprovação conforme o `[egress]` do bot.

Servidores MCP configurados entram como `mcp.<servidor>.<ferramenta>` e não aparecem aqui.

| Família | Ferramentas |
| --- | --- |
| [`agente`](#agente) | 2 |
| [`arquivos`](#arquivos) | 9 |
| [`arte`](#arte) | 1 |
| [`banco`](#banco) | 1 |
| [`blender`](#blender) | 2 |
| [`casa`](#casa) | 3 |
| [`codigo`](#codigo) | 18 |
| [`computador`](#computador) | 26 |
| [`contexto`](#contexto) | 3 |
| [`dados`](#dados) | 1 |
| [`design`](#design) | 1 |
| [`documentos`](#documentos) | 12 |
| [`estudo`](#estudo) | 6 |
| [`git`](#git) | 5 |
| [`github`](#github) | 3 |
| [`godot`](#godot) | 1 |
| [`google`](#google) | 1 |
| [`grafico`](#grafico) | 1 |
| [`gravacao`](#gravacao) | 2 |
| [`http`](#http) | 2 |
| [`humano`](#humano) | 4 |
| [`interface`](#interface) | 2 |
| [`loja`](#loja) | 2 |
| [`marca`](#marca) | 5 |
| [`matematica`](#matematica) | 1 |
| [`memoria`](#memoria) | 4 |
| [`meta`](#meta) | 8 |
| [`microsoft`](#microsoft) | 4 |
| [`midia`](#midia) | 2 |
| [`mobile`](#mobile) | 11 |
| [`multimodal`](#multimodal) | 8 |
| [`navegador`](#navegador) | 13 |
| [`newsletter`](#newsletter) | 3 |
| [`orquestrador`](#orquestrador) | 4 |
| [`planilha`](#planilha) | 7 |
| [`plano`](#plano) | 3 |
| [`previa`](#previa) | 3 |
| [`processo`](#processo) | 3 |
| [`relogio`](#relogio) | 1 |
| [`sculta`](#sculta) | 1 |
| [`servico`](#servico) | 1 |
| [`skills`](#skills) | 10 |
| [`spotify`](#spotify) | 3 |
| [`testes`](#testes) | 2 |
| [`video`](#video) | 3 |
| [`web`](#web) | 2 |
| [`wordpress`](#wordpress) | 3 |

## agente

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `agente.a2a` | rede, sai (egress), pede aprovação | `contexto`, `minutos`, `tarefa`*, `tarefa_id`, `url`* | Delega uma tarefa a um agente remoto pelo protocolo A2A (Agent2Agent): lê o cartão do agente na URL, manda a tarefa e devolve a resposta. A tarefa sai desta máquina. Se o agente pedir mais informação, chame de novo com `tarefa_id`. |
| `agente.delegar` | leitura | `briefing`, `depende_de`, `destino`, `escopo`, `herdar`, `isolar`, `material`, `max_custo_usd`, `max_passos`, `max_tokens`, `perfil`, `skill`, `tarefa`*, `verificar` | Passa uma parte do trabalho a um subagente, que começa com a conversa limpa ou, com `herdar: true`, com um resumo desta. O resumo traz o pedido original, o que você respondeu e as ferramentas que chamou. Só o resultado final volta. `depende_de` (lista de recibos `r-xxxxxxxx` de resultados desta execução) entrega ao subagente esses resultados e só um pedaço curto dos outros, com aviso do que ficou de fora. Escreva a tarefa completa, com todo o contexto que ele precisa. Várias delegações na mesma resposta rodam em paralelo. `perfil` é o nome do bot ou do agente declarado que faz o papel (pesquisador, revisor...); sem ele, uma cópia de você mesmo. `skill` faz o subagente seguir uma skill (as marcadas [subagente]). `isolar: true` dá ao subagente uma cópia própria do repositório (pasta e branch só dele): use para dividir uma mudança grande entre vários subagentes sem conflito; no fim o trabalho passa por uma quarentena (sem merge, sem link, sem mexer em configuração de build) e você recebe a branch para juntar com git merge. Com `isolar`, `escopo` (lista de pastas) limita onde ele pode mexer; fora dela o trabalho é recusado. Com `isolar`, `verificar` (só um corredor de testes: `cargo test ...`, `npm test`, `go test ./...`, `make test`, `pytest`, `python -m pytest`) pede o juiz imutável: se o dono o ligou, a entrega que só passa porque mexeu nos testes ou na configuração deles é recusada; se a verificação falhar mesmo com os arquivos do subagente, a entrega entra e você é avisado. `briefing` (estado_inicial, estado_alvo, arquivos que pode mudar e pronto_quando = um comando que sai com 0 quando está pronto, ex.: `cargo test --lib`) é conferido antes de começar e o pronto_quando roda de novo no fim. `material` (caminhos no seu espaço de trabalho) entrega arquivos grandes sem copiar o conteúdo na tarefa: o subagente recebe o tamanho, o tipo e como fatiar, e lê o que precisar. `max_custo_usd` e `max_tokens` apertam o teto do subagente. `destino = "acp:<agente>"` (ex.: acp:claude, acp:gemini, acp:hermes, acp:antigravity) entrega a tarefa, só leitura, a um agente ACP desta máquina. |

## arquivos

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `arquivos.aplicar` | escrita local, aprovação obrigatória | — | Aplica as mudanças pendentes da sobreposição ao disco. Só funciona quando [espaco] modo = "sobreposicao". Aprovação humana obrigatória (não pode ser desligada por [aprovacao] nunca). Devolve o resumo das mudanças antes de gravar. |
| `arquivos.aplicar_patch` | escrita local | `patch`* | Muda vários arquivos de uma vez no formato `*** Begin Patch` ... `*** End Patch` (`*** Add File:`, `*** Delete File:`, `*** Update File:` com trechos `@@` e linhas ' '/'-'/'+', `*** Move to:`). Tudo ou nada: se um trecho não bater ou uma escrita falhar, nenhum arquivo muda. |
| `arquivos.copiar` | escrita local | `destino`*, `origem`*, `transferencia` | Copia um arquivo ou pasta do espaço de trabalho sem nunca sobrescrever: prepara numa pasta .stage-<id>, confere o sha256 e publica só se o destino ainda não existe. Chamar de novo com o mesmo `transferencia` retoma de onde parou. |
| `arquivos.editar` | escrita local | `antigo`*, `caminho`*, `novo`*, `todas` | Troca um trecho exato de um arquivo por outro. O trecho precisa aparecer uma vez só, a não ser que todas = true. |
| `arquivos.editar_varios` | escrita local | `edicoes`* | Várias edições em um ou mais arquivos, tudo ou nada: se uma falhar, nenhum arquivo muda. Cada edição troca um trecho exato ('antigo' por 'novo') ou cria o arquivo com 'conteudo'. |
| `arquivos.escrever` | escrita local | `caminho`*, `conteudo`* | Cria ou substitui um arquivo de texto no espaço de trabalho (cria as pastas que faltarem). |
| `arquivos.ler` | leitura | `caminho`*, `inicio_linha`, `intencao`, `max_linhas` | Lê um arquivo de texto do espaço de trabalho, ou mostra uma imagem (PNG, JPEG, GIF ou WebP). Use inicio_linha e max_linhas para arquivos grandes. |
| `arquivos.listar` | leitura | `caminho`, `nome`, `recursivo` | Lista arquivos e pastas do espaço de trabalho. Com "nome", acha pelo nome em "caminho" e em todas as pastas dela, na hora mesmo numa pasta enorme. |
| `arquivos.procurar` | leitura | `caminho`, `padrao`*, `pular`, `regex` | Procura um texto (ou expressão regular) nos arquivos do espaço de trabalho e devolve caminho:linha: conteúdo. |

## arte

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `arte.criar` | escrita local | `caminho`*, `chamada`, `contato`, `formato`*, `html`, `imagem`, `marca`, `modelo`, `texto`, `titulo` | Cria uma arte pronta (post, story, banner, cartão, folheto, cartaz) no tamanho exato, com as cores, letras e logotipo da marca guardada. Confere texto cortado e contraste antes de gravar. Para um desenho próprio, passe html, com as variáveis var(--marca-...) e {{logotipo}}. |

## banco

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `banco.ler` | rede, sai (egress) | `ate`, `conta`, `de`, `o_que`* | Lê o banco da pessoa, sem nunca mover dinheiro: as contas e cartões com o saldo, o extrato de uma conta, ou o resumo do período com o gasto por categoria. Números de conta e documentos vêm mascarados; a pessoa vê os inteiros na tela. |

## blender

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `blender.compactar` | escrita local | `entrada`*, `para`*, `saida`*, `simplificar` | Deixa um arquivo .glb menor com o gltfpack desta máquina. Para `web`, comprime a malha. O Godot não abre malha comprimida: para `godot`, diminui o número de triângulos com `simplificar`. O arquivo original não muda. |
| `blender.criar` | escrita local | `altura`, `imagem`, `largura`, `modelo`, `partir_de`, `quatro_lados`, `roteiro`* | Cria peças e imagens 3D com o Blender desta máquina. Escreva antes um roteiro .py que só monta a cena com `bpy` (ela começa vazia, em metros, com Z para cima); a ferramenta exporta o modelo e faz a imagem. Sem câmera ou luz no roteiro, ela enquadra e ilumina sozinha. Com `modelo`, a resposta confere se cada peça saiu fechada e inteira e o que ficou fora do arquivo. Para alterar um modelo pronto, use `partir_de`. Erro volta com a linha do roteiro. Peça com medida: leia antes a skill `pecas-3d`. |

## casa

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `casa.acesso` | escrita externa, sai (egress), aprovação obrigatória | `acao`*, `entidade`*, `nome`* | Mexe no que pode abrir a casa: fechadura (trancar, destrancar, abrir), portão (abrir, fechar), alarme (armar, armar_em_casa, desarmar), cena (ligar), script e automação (executar), botão (apertar). A pessoa aprova cada uso. Alarme que pede código numérico não funciona por aqui. |
| `casa.acionar` | escrita externa, sai (egress) | `acao`*, `entidade`*, `nome`*, `valor` | Mexe num aparelho da casa: ligar, desligar, temperatura, tocar, pausar, volume, abrir e fechar cortina, limpar, parar, voltar. Fechadura, portão, alarme, cena, script, automação e botão vão por casa.acesso. |
| `casa.ler` | rede, sai (egress) | `busca`, `entidade`, `tipo` | Lê a casa no Home Assistant: a lista do que existe e o estado de cada coisa, ou os detalhes de uma entidade. |

## codigo

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `codigo.aplicar_delegacao` | escrita local, pede aprovação | `id`* | Aplica na pasta real o diff de uma delegação a um agente externo (`codigo.delegar_*`), pelo id que ela devolveu. É o segundo aceite: confira o diff antes. Falha sem mudar nada se a pasta mudou e o diff não encaixa. |
| `codigo.definicao` | leitura | `caminho`*, `coluna`*, `linha`* | Vai à definição do símbolo em uma posição do arquivo. |
| `codigo.delegar_acp` | escrita local, sai (egress), pede aprovação | `agente`*, `caminho`, `minutos`, `modelo`, `permissoes`, `retomar`, `tarefa`* | Entrega uma tarefa de código a um agente de código pelo ACP (Agent Client Protocol; disponíveis: claude, codex, gemini, hermes, antigravity; outros em ~/.zylos/agentes_acp.toml; os pedidos de permissão dele seguem as `permissoes` aprovadas nesta chamada) e devolve a resposta dele. Com permissão de edição, ele trabalha numa cópia (git worktree) do repositório e o resultado traz o diff com um id; nada muda na pasta real até `codigo.aplicar_delegacao` com esse id. Use `so_leitura` para perguntas sobre o código. `retomar` continua a sessão de uma delegação anterior. O ZYLOS.md da pasta e os fatos do bot vão junto com a tarefa. |
| `codigo.delegar_claude` | escrita local, sai (egress), pede aprovação | `caminho`, `minutos`, `modelo`, `permissoes`, `retomar`, `tarefa`* | Entrega uma tarefa de código ao Claude Code instalado nesta máquina e devolve a resposta dele. Com permissão de edição, ele trabalha numa cópia (git worktree) do repositório e o resultado traz o diff com um id; nada muda na pasta real até `codigo.aplicar_delegacao` com esse id. Use `so_leitura` para perguntas sobre o código. `retomar` continua a sessão de uma delegação anterior. O ZYLOS.md da pasta e os fatos do bot vão junto com a tarefa. |
| `codigo.delegar_codex` | escrita local, sai (egress), pede aprovação | `caminho`, `minutos`, `modelo`, `permissoes`, `retomar`, `tarefa`* | Entrega uma tarefa de código ao Codex CLI instalado nesta máquina e devolve a resposta dele. Com permissão de edição, ele trabalha numa cópia (git worktree) do repositório e o resultado traz o diff com um id; nada muda na pasta real até `codigo.aplicar_delegacao` com esse id. Use `so_leitura` para perguntas sobre o código. `retomar` continua a sessão de uma delegação anterior. O ZYLOS.md da pasta e os fatos do bot vão junto com a tarefa. |
| `codigo.diagnosticos` | leitura | `caminho`*, `espera_s` | Obtém erros e avisos do servidor de linguagem para um arquivo. |
| `codigo.empacotar_contexto` | leitura | `arquivos_recentes`, `caminho`, `orcamento_tokens`, `pergunta`* | Pacote de contexto de código que cabe num orçamento de tokens: os símbolos mais relevantes para a pergunta, com corpo inteiro, só assinatura ou só referência quando não cabem; cada omissão traz um marcador para arquivos.ler. |
| `codigo.executar` | escrita local | `codigo`*, `intencao`, `linguagem`*, `rede`, `servico`, `sessao`, `tempo_limite_s` | Executa código Python, JavaScript (Node) ou Bash isolado e sem rede. A pasta atual é o espaço de trabalho: leia e grave arquivos ali com caminhos relativos. Usa Docker ou Podman quando existem; senão o Python/Node instalados no computador dentro do sandbox do sistema (executor nativo, com pacotes como numpy); senão WebAssembly (Python só com a biblioteca padrão, JavaScript sem os módulos do Node, sem Bash). Devolve o executor usado, a saída, o código de saída e os arquivos criados. Tudo que o código abrir em segundo plano (nohup, &, Popen) morre quando a chamada termina: para um programa demorado, espere por ele na mesma chamada com tempo_limite_s maior. Com sessao, as variáveis (que dão para salvar) ficam entre chamadas da mesma sessão. No executor docker, o que for gravado em ~ (a pasta pessoal) fica para as próximas respostas desta conversa. Com rede=true, o código alcança só os hosts de `[http] hosts` do bot, por um proxy local: as chaves de `[http] segredos` aparecem no ambiente como marcadores e viram a chave real só a caminho desses hosts (sandbox nativo do Linux, macOS ou Windows). Mande um User-Agent próprio: alguns sites recusam o do urllib do Python. |
| `codigo.executar_comparado` | escrita local | `codigo`*, `linguagem`*, `original`*, `tempo_limite_s`, `tolerancia` | Prova se um código ficou mais rápido. Roda o `original` e o `codigo` novo, isolados como em codigo.executar, em 7 a 21 rodadas sorteadas, e exige a mesma saída. Use antes de dizer que algo ficou mais rápido. Os dois têm de imprimir o resultado (ou um resumo dele), porque só a saída é conferida, e levar pelo menos uns 10 ms, repetindo o trabalho se preciso. Não imprima tempos nem valores sorteados. Devolve o ganho provado ou por que não há prova. |
| `codigo.executar_wasm` | escrita local | `argumentos`, `argv`, `funcao`, `modulo`*, `tempo_limite_s` | Roda um módulo WebAssembly (.wasm) do espaço de trabalho, isolado e sem rede. Sem `funcao`, roda como programa WASI (argv opcional; o espaço é /work). Com `funcao`, chama a função exportada com argumentos numéricos e devolve o retorno. |
| `codigo.executar_wsl` | escrita externa, sai (egress) | `codigo`*, `intencao`, `linguagem`*, `rede`, `servico`, `sessao`, `tempo_limite_s` | Executa Python, Node ou Bash na distro WSL do zylos (Windows), com pacotes nativos (pip/npm instalados na distro), sem rede e sem acesso aos discos do Windows além do espaço de trabalho (/work). Use quando codigo.executar não tiver o que precisa. Pede aprovação: o isolamento é mais fraco que o de um contêiner. |
| `codigo.explicar` | escrita local | `caminho`, `destino`, `max_paginas` | Escreve páginas em Markdown que explicam o projeto para quem não programa: uma por parte do sistema e uma visita guiada com a ordem de leitura. Cada frase cita arquivo e linha. Refaz só a página que cita arquivo mudado e mantém o que a pessoa corrigiu à mão. Usa o modelo barato do bot, com custo; faz algumas por chamada e diz quantas faltam. |
| `codigo.impacto` | leitura | `caminho`, `desde`, `diff`, `limite`, `profundidade`, `simbolos` | Raio de impacto de uma mudança: quem chama o que mudou, direta ou indiretamente, com arquivo e linha. Passe uma fonte: 'simbolos' (nomes), 'diff' (texto de git diff) ou 'desde' (ref git, ex.: HEAD~1). |
| `codigo.ligacoes` | leitura | `ate`, `caminho`, `simbolo`*, `so_firmes` | Quem chama um símbolo e o que ele chama, com arquivo, linha e trecho de cada ligação. Aceita 'nome' ou 'Dono::nome'. Confiança alta/média é ligação firme; baixa é possível (nome repetido em vários lugares). Com 'ate', responde o caminho de chamadas de 'simbolo' até ela. |
| `codigo.mapa` | leitura | `caminho`, `consulta`, `max` | Mapa do código: funções, tipos e classes de cada arquivo, com a linha. Use antes de ler arquivos para achar onde mexer. 'consulta' filtra pelo nome do símbolo. |
| `codigo.referencias` | leitura | `caminho`*, `coluna`*, `incluir_declaracao`, `linha`* | Encontra referências ao símbolo em uma posição do arquivo. |
| `codigo.resumir` | leitura | `caminho`, `max_pedidos` | Prepara a busca de código pelo sentido da pergunta: o modelo barato do bot escreve uma linha sobre cada arquivo novo ou mudado, guardada fora do repositório. Tem custo. Faz uma parte por chamada e diz quantos faltam. |
| `codigo.simbolo` | leitura | `caminho`, `limite`, `profundidade`, `simbolo`* | Onde um símbolo é definido e o que quebra se ele mudar, numa chamada só: definição, quem usa e quais testes cobrem. |

## computador

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `computador.abrir_programa` | escrita local, pede aprovação | `espera`, `nome`* | Abre um programa do computador pelo nome (ex.: "notepad", "excel") e espera a janela dele. Só os programas que a pessoa liberou para este bot. Devolve um print. |
| `computador.abrir_site` | escrita externa, sai (egress) | `espera`, `url`* | Abre um endereço http ou https num navegador que a pessoa liberou para este bot. Cada endereço pede um sim. Devolve um print. |
| `computador.apagar_arquivo` | escrita local, aprovação obrigatória | `caminho`* | Manda um arquivo ou uma pasta do computador para a lixeira. Cada um pede um sim. |
| `computador.arrastar` | escrita local, pede aprovação | `ate`*, `de`*, `espera`*, `intencao`*, `print` | Arrasta com o botão esquerdo de "de" para "ate", nas coordenadas do último print. As duas pontas precisam estar em janelas liberadas. Devolve um print depois. |
| `computador.arrumar_janelas` | escrita local, pede aprovação | `desfazer`, `janelas` | Arruma as janelas de computador.listar_janelas pelo id: lado a lado, num canto, em outro monitor ou num tamanho. "lugar" é uma parte pronta da tela, ou use "parte", em % da tela (0 a 100). "monitor" começa em 1, que é o principal; sem ele, a janela fica no monitor em que está. Com "desfazer": true, devolve ao lugar de antes as que você arrumou nesta execução. |
| `computador.capturar_tela` | leitura, pede aprovação | `regiao` | Tira um print da tela principal (a imagem que o modelo vê) e diz a janela em foco. Traz junto a lista de botões, links e campos da janela, com o "elemento" de cada um para computador.clicar. As coordenadas de computador.clicar são as desta imagem. Com "regiao", devolve só aquele pedaço, na resolução real, para ler letras pequenas. |
| `computador.clicar` | escrita local, pede aprovação | `botao`, `duplo`, `elemento`, `espera`*, `intencao`*, `print`, `x`, `y` | Clica na tela. Use o "elemento" que veio com o print (ou de computador.ler_elementos) sempre que o alvo estiver na lista: acerta mesmo quando a leitura da imagem erra o lugar. Só sem ele use as coordenadas x e y da imagem de computador.capturar_tela. Para escrever números ou texto, digite em vez de clicar tecla por tecla, e confira na tela o que entrou. Devolve um print depois do clique e diz se a tela mudou (se não mudou, o clique pode não ter pegado). Diga em "espera" o que deve acontecer ("texto" é parte do título, em abre_janela e titulo_muda): se acontecer outra coisa, nada mais mexe na máquina até capturar a tela. Diga em "intencao" para que serve: enviar, pagar e apagar pedem um sim a cada vez. |
| `computador.colar` | escrita local, pede aprovação | `espera`, `print`, `texto`* | Cola um texto na janela em foco (nunca em campo de senha): mais rápido que computador.digitar para textos longos. Devolve um print. |
| `computador.copiar` | escrita local, pede aprovação | `print` | Copia o que está selecionado na janela em foco (Ctrl+C) e devolve o texto. Selecione antes. O que a pessoa já tinha copiado não aparece e volta no fim. |
| `computador.digitar` | escrita local, pede aprovação | `print`, `texto`* | Digita um texto na janela em foco (nunca em campo de senha), relê o campo e diz se saiu igual. Devolve um print depois. Vai letra por letra: para mais de uns 500 caracteres, prefira computador.colar. Ao renomear um arquivo cuja extensão não aparece na tela, digite só o nome: o Windows guarda a extensão, e "lista.txt" viraria "lista.txt.txt". Confira o nome no fim. |
| `computador.editar_arquivo` | escrita local, pede aprovação | `antes`*, `caminho`*, `depois`* | Troca, num arquivo de texto do computador, o trecho "antes" (que tem de aparecer uma vez só) por "depois". A versão antiga fica guardada ao lado. |
| `computador.escrever_arquivo` | escrita local, pede aprovação | `caminho`*, `do_espaco`, `texto` | Cria um arquivo no computador, em "caminho": com o "texto", ou copiando de "do_espaco" (caminho no espaço de trabalho). Nunca substitui um que já existe. |
| `computador.focar_janela` | escrita local, pede aprovação | `id`* | Traz para a frente uma janela de computador.listar_janelas, pelo id. |
| `computador.ler_arquivo` | leitura, pede aprovação | `caminho`* | Lê um arquivo de texto do computador (até 1 MB). Para PDF, Word, planilha ou imagem, use computador.trazer_arquivo. |
| `computador.ler_elementos` | leitura, pede aprovação | `cursor`, `janela` | Lê os botões, links e campos de uma janela (a em foco, ou "janela" com o id) pela acessibilidade do Windows. Cada um vem com um token que computador.clicar aceita em "elemento", sem depender de coordenadas. O valor dos campos não é lido. |
| `computador.ler_texto` | leitura, pede aprovação | `cursor`, `janela` | Lê o texto que se vê numa janela (a em foco, ou "janela" com o id), com o leitor do próprio Windows: serve para imagem, PDF escaneado e programa que ler_elementos não enxerga. Cada linha vem com um token que computador.clicar aceita em "elemento". Pode errar letras: confira número e nome importante na tela. |
| `computador.listar_janelas` | leitura, pede aprovação | — | Lista as janelas abertas dos aplicativos que este bot pode usar (id, aplicativo, título, posição e se está em foco). |
| `computador.listar_pasta` | leitura, pede aprovação | `caminho`* | Lista os arquivos e as pastas de "caminho", no computador da pessoa. |
| `computador.mover_arquivo` | escrita local, pede aprovação | `de`*, `para`* | Move ou renomeia um arquivo ou uma pasta do computador, sem substituir o que já existe. |
| `computador.pastas_liberadas` | leitura, pede aprovação | — | Lista as pastas do computador que a pessoa liberou para este bot e se dá para escrever nelas. Comece por aqui: as outras ferramentas de arquivo pedem o caminho completo. |
| `computador.procurar_arquivo` | leitura, pede aprovação | `caminho`*, `nome`* | Procura, dentro da pasta "caminho" do computador e das pastas dela, arquivos com um pedaço do "nome", sem diferença de maiúsculas e acentos. |
| `computador.quem_usa_arquivo` | leitura, pede aprovação | `caminho`* | Diz que programas estão com um arquivo (ou algo de uma pasta) do computador aberto: use quando o Windows não deixa mover, renomear ou apagar. Não fecha nenhum programa. |
| `computador.renomear_arquivos` | escrita local, pede aprovação | `pasta`*, `trocas`* | Renomeia vários arquivos de uma "pasta" do computador com um sim só: a pessoa vê a lista inteira de nomes antes. Mande o nome completo, com a extensão. Se um não puder mudar, nenhum muda, e nada é substituído. |
| `computador.rolar` | escrita local, pede aprovação | `direcao`*, `elemento`, `espera`, `print`, `quantidade`, `x`, `y` | Rola a janela no ponto (x, y) do último print ou no "elemento" de computador.ler_elementos. "direcao" é cima, baixo, esquerda ou direita; "quantidade" é o número de passos da roda (1 a 20, padrão 3). Devolve um print. |
| `computador.tecla` | escrita local, pede aprovação | `espera`, `intencao`*, `modificadores`, `print`, `tecla`* | Aperta uma tecla, com modificadores (ex.: tecla "s" com ["ctrl"] salva). Teclas: letras, números, enter, tab, esc, backspace, delete, espaco, cima, baixo, esquerda, direita, home, end, pageup, pagedown, f1 a f12. |
| `computador.trazer_arquivo` | leitura, pede aprovação | `caminho`* | Copia um arquivo do computador (até 20 MB) para a pasta do-computador/ do espaço de trabalho, onde as outras ferramentas leem. |

## contexto

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `contexto.buscar` | leitura | `consulta`*, `pagina` | Busca por palavras em tudo o que as ferramentas devolveram nesta execução, inclusive saídas que já saíram da conversa (<<ccr:...>> e textos arquivados). Devolve até 5 trechos literais com a origem e as linhas; peça a página seguinte com pagina. Use antes de rodar de novo uma ferramenta só para reler o que ela já mostrou. |
| `contexto.recuperar` | leitura | `a_partir_de`, `ate`, `busca`, `chave`*, `de`, `max_linhas` | Devolve trechos EXATOS de uma saída grande de ferramenta que foi guardada sem perda (aparece como <<ccr:CHAVE>> no resultado). Peça um intervalo de linhas (de, ate), uma busca por texto, ou a saída inteira em ordem com a_partir_de (byte; comece em 0 e siga o número que a resposta der). Use quando o resumo não bastar. |
| `contexto.recuperar_faixa` | leitura | `ate`, `chave`*, `de`, `termo` | Lê de volta, por chave, uma faixa de linhas (de, ate) ou as linhas com um termo, do conteúdo que a compactação tirou da conversa (aparece como [arquivado chave=...]). Limite de 4 pedidos e 12 mil caracteres por passo. |

## dados

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `dados.perguntar` | leitura | `arquivo`, `banco`, `max_linhas`, `pergunta`*, `sql`* | Responde uma pergunta sobre um arquivo de dados do espaço de trabalho (.sqlite, .sqlite3, .db, .csv ou .tsv) ou um banco Postgres configurado (`banco`) com UMA consulta SQL só de leitura que você escreve. CSV/TSV vira a tabela `dados`. Mostra a consulta e devolve `painel_html` para publicar com projeto.publicar_artefato. |

## design

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `design.conferir` | leitura | `caminho`, `ignorar` | Confere páginas HTML/CSS do espaço contra o piso de design e acessibilidade (contraste, foco, movimento, viewport, alt, rótulos) e os vícios de página gerada por IA (gradiente roxo-azul, caixa alta espaçada, transition: all, formulário que não envia). Devolve `passou` e os achados com arquivo e linha. |

## documentos

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `documentos.abrir` | leitura | `caminho`* | Abre um documento grande (PDF, DOCX, HTML, planilha, texto) sem trazer o conteúdo: mostra tamanho, quantas partes tem e as seções. Depois leia com documentos.ler. Para ler, contar ou somar o documento todo, vá direto a programa.executar, se existir: ali uma chamada só de documentos.ler, sem de nem ate, traz o texto inteiro. |
| `documentos.abrir_design` | leitura | `arquivo`* | Abre um arquivo do Photoshop (.psd, .psb) ou do InDesign (.indd, .idml) sem o programa: devolve as camadas, os textos e a imagem do conjunto, quando o arquivo a guarda. Não altera o arquivo. |
| `documentos.buscar` | leitura | `colecao`, `consulta`*, `enxugar`, `limite` | Busca nos documentos indexados (por palavras e por significado) e devolve os trechos mais relevantes, com o documento e a seção de cada um. Sem `colecao`, busca em todas. Cada trecho vem com uma marca (`[c-1a2b3c]`): ponha a marca no fim de cada frase que saiu dele, nunca invente marca. Se nenhum trecho responde, diga que não achou. |
| `documentos.criar_apresentacao` | escrita local | `arquivo`*, `slides`*, `tema`, `titulo` | Cria uma apresentação .pptx (PowerPoint, LibreOffice, Google) e devolve a imagem de cada slide para conferir. Cada slide leva título, tópicos e, se preciso, uma tabela, um gráfico ou uma imagem; com tópicos, ela fica na metade da direita. Avisa quando um texto não cabe: divida ou encurte, e chame de novo. |
| `documentos.importar` | escrita local | `caminho`*, `colecao` | Indexa um arquivo ou uma pasta do espaço de trabalho (Markdown, texto, HTML, PDF, Office novo e antigo, OpenDocument, Photoshop, InDesign) para buscar depois com documentos.buscar. |
| `documentos.ler` | leitura | `ate`, `caminho`*, `de` | Lê partes de um documento aberto. Chamado direto, vem até 11 mil caracteres por vez; dentro de um programa, vem tudo o que foi pedido, e sem de nem ate vem o documento inteiro como texto, numa chamada só. |
| `documentos.ler_excel` | leitura | `aba`, `caminho`*, `modo`, `so_valores` | Lê uma pasta de trabalho do Excel (.xlsx, .xls, .xlsb ou .ods) do espaço de trabalho. `modo`: folhas (padrão; abas, tamanhos, tabelas e quantos gráficos), json ou csv (as linhas de uma aba), formulas, notas (comentários das células) ou nomes (nomes definidos). `aba` escolhe a aba (sem ela, a ativa) e `so_valores` troca as fórmulas pelos resultados guardados no arquivo. |
| `documentos.ler_powerpoint` | leitura | `caminho`*, `modo` | Lê uma apresentação do PowerPoint (.pptx ou .ppt) do espaço de trabalho e devolve JSON. `modo`: padrao (cada slide com textos, tabelas, notas, dados dos gráficos e lista de imagens) ou notas (só as notas do apresentador). |
| `documentos.ler_word` | leitura | `caminho`*, `modo` | Lê um documento do Word (.docx, .doc, .rtf ou .odt) do espaço de trabalho e devolve JSON. `modo`: texto (padrão; parágrafos, tabelas, cabeçalhos e rodapés), estrutura (títulos, tabelas e contagens) ou estilos (estilos usados). |
| `documentos.procurar` | leitura | `caminho`*, `regex`, `texto`* | Procura texto no documento inteiro, linha por linha. Sem regex, ignora maiúsculas e acentos; com regex, usa expressão regular. |
| `documentos.tarjar_pdf` | escrita local | `aceitar_imagem_sem_leitura`, `areas`, `arquivo`*, `destino`, `termos` | Apaga nomes, números ou áreas de um PDF e grava uma cópia com tarja preta no lugar. O texto some do arquivo inteiro (páginas, imagens, marcadores, anexos, comentários, metadados, versões antigas); se sobrar em algum canto, nada é gravado. Cada termo vale com ou sem acento, ponto e espaço; mande também os apelidos e as formas curtas do nome. O original não muda. |
| `documentos.word_para_pdf` | escrita local | `arquivo`*, `destino`, `mostrar_alteracoes` | Faz o PDF de um documento de texto (.docx, .doc, .rtf ou .odt), sem precisar do Word. Diz quantas páginas saíram e que fontes faltavam no computador: com fonte trocada, as linhas e as páginas podem mudar de lugar. |

## estudo

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `estudo.abrir` | rede, sai (egress) | `fonte`*, `id`* | Começa o estudo de um repositório público: baixa o código para uma pasta isolada, sem executar nada, e mostra as partes e as fases conhecidas do plano. |
| `estudo.concluir` | escrita local | `assunto`*, `decisao`*, `id`*, `motivo`*, `trechos`* | Fecha um estudo com a decisão, o motivo e os trechos que a provam. O programa confere os trechos e diz se é "analisado" ou "triagem". |
| `estudo.fase_aprovada` | escrita local, aprovação obrigatória | `assunto`*, `id`*, `titulo`* | Anota uma fase do plano que a pessoa aprovou e devolve à fila os descartados do mesmo assunto que foram julgados sem ela. |
| `estudo.fila` | leitura | — | Repositórios descartados que voltaram para reestudo porque uma fase nova do mesmo assunto foi aprovada. |
| `estudo.ler` | escrita local | `arquivo`*, `id`*, `linha` | Lê um arquivo de um estudo aberto, a partir de uma linha. O programa anota o que foi lido. |
| `estudo.mapa` | leitura | `id`*, `parte` | Quanto já foi lido de cada parte de um estudo aberto; com `parte`, os arquivos dela. |

## git

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `git.commit` | escrita local | `arquivos`, `caminho`, `mensagem`* | Faz um commit no repositório git do espaço (cria o repositório se não existir). Sem 'arquivos', inclui todas as mudanças. |
| `git.diff` | leitura | `arquivos`, `caminho`, `preparado` | Mostra as mudanças (diff) do repositório git no espaço: as não preparadas, ou as preparadas para o commit com preparado=true. |
| `git.enviar` | escrita externa, sai (egress) | `caminho`, `remoto` | Envia (git push) o ramo atual para o remoto e o deixa como upstream. Nunca força. |
| `git.ramo` | escrita local | `caminho`, `nome`* | Cria o ramo (a partir do atual) ou troca para ele, se já existe. |
| `git.status` | leitura | `caminho` | Mostra o ramo e os arquivos mudados do repositório git no espaço de trabalho. |

## github

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `github.abrir_pr` | escrita externa, sai (egress) | `base`, `caminho`, `corpo`, `rascunho`, `titulo`* | Abre um pull request do ramo atual no repositório do 'origin' (GitHub). Envie o ramo antes com git.enviar. |
| `github.comentar_pr` | escrita externa, sai (egress) | `caminho`, `comentarios`, `corpo`*, `numero` | Publica uma revisão no pull request do ramo atual (ou no número dado): um resumo e, se quiser, comentários em linhas do diff. |
| `github.gh` | escrita externa, sai (egress) | `args`*, `caminho` | Roda a CLI gh do GitHub só no repositório da tarefa (o origin da pasta): api repos/<dono>/<repo>/..., issue, pr, run, workflow, release, label, repo view. Outro repositório, caminho absoluto, ../, pr merge e pr create (use github.abrir_pr) são recusados. Opção curta separada do valor: -R dono/repo. |

## godot

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `godot.rodar` | escrita local | `exportar`, `foto`, `jogadas`, `projeto`, `saida`, `segundos` | Roda um jogo do Godot desta máquina, sem janela, por alguns segundos, e devolve o que ele imprimiu e os erros com arquivo e linha. Com `jogadas`, aperta as teclas e confere o resultado: jogue antes de dizer que está pronto. Com `exportar`, gera também a versão pronta; com `foto`, mostra a tela no último instante (só no Windows). Escreva antes o projeto (project.godot, cenas .tscn e roteiros .gd). Para criar um jogo, leia antes a skill `jogos-godot`. |

## google

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `google.resultados` | rede, sai (egress) | `ate`, `conta`, `de`, `limite`, `por`, `servico`* | Lê os resultados da pessoa no Google: a busca (Search Console), o site (Analytics) e os anúncios (Google Ads). Só lê: não cria anúncio nem muda verba. Sem `conta`, lista as contas; sem datas, os últimos 28 dias até ontem. |

## grafico

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `grafico.criar` | leitura | `arquivo`, `csv`, `dados`, `serie`, `tipo`*, `titulo`, `x`*, `y`* | Cria um gráfico (barra, linha, area, dispersao ou pizza) que aparece no chat. Os dados vêm de 'dados' (lista de objetos), 'csv' (texto) ou 'arquivo' (CSV ou JSON do espaço de trabalho). 'x' e 'y' são nomes de coluna; 'y' deve ser numérica. |

## gravacao

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `gravacao.guia` | escrita local | `guia`*, `nomes`, `pasta`*, `pdf` | Faz do roteiro de uma gravação um guia passo a passo com prints, em Word e, se pedido, em PDF, para outra pessoa seguir sozinha. Cobre senhas, documentos e contatos nos prints e nos textos. Antes, rode gravacao.roteiro. Tudo é processado nesta máquina. |
| `gravacao.roteiro` | escrita local | `caminho`*, `saida`*, `titulo`* | Transforma a gravação de uma tarefa (pasta do `ensinar gravar`, vídeo ou áudio) num roteiro em Markdown com o que a pessoa disse, onde clicou e fotos da tela. É o primeiro passo para escrever uma skill a partir de uma gravação. Tudo é processado nesta máquina. |

## http

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `http.ler` | rede, sai (egress) | `cabecalhos`, `consulta`, `url`* | Faz um GET numa API HTTP e devolve status e corpo (JSON formatado). Para páginas para ler, prefira web.ler. Segredos vão por nome, nunca por valor: {"Authorization": "Bearer {{cofre:NOME}}"} (só para os hosts liberados no bot). |
| `http.requisitar` | escrita externa, sai (egress) | `cabecalhos`, `consulta`, `formulario`, `json`, `metodo`*, `texto`, `url`* | Chama uma API HTTP com qualquer método (POST, PUT, PATCH, DELETE...) e corpo JSON, formulário ou texto. Muda coisas fora daqui, por isso pede aprovação. Para só ler, use http.ler. Segredos por nome: {{cofre:NOME}}. |

## humano

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `humano.passar_controle` | leitura | `motivo`*, `onde`* | Passa o controle do navegador ou do computador para a pessoa (captcha, confirmação no banco, passo que só ela pode fazer) e espera ela devolver. |
| `humano.pedir_login` | leitura | `motivo`*, `servidor`*, `url` | Pede à pessoa para entrar (login) num servidor MCP ou site e avisar quando terminar. Use quando uma ferramenta falhar por falta de login. |
| `humano.pedir_segredo` | leitura | `motivo`*, `nome`* | Pede à pessoa um segredo (senha, chave de API, token). O valor vai direto para o cofre e você nunca vê; depois as ferramentas que usam esse nome já o recebem. Diga em `motivo` para que serve. |
| `humano.perguntar` | leitura | `campos`, `motivo`, `opcoes`, `pergunta`*, `recomendada`, `sem_volta` | Faz uma pergunta à pessoa que acompanha a execução e espera a resposta. Use só quando faltar uma informação ou decisão que você não consegue obter sozinho. Para uma decisão, dê 2 a 4 opções {rotulo, consequencia} e a `recomendada`: você segue nela sem esperar, a não ser que marque `sem_volta`. |

## interface

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `interface.tabela` | leitura | `arquivo`, `colunas`, `csv`, `dados`, `titulo` | Mostra linhas como uma tabela no chat. Use 'dados' (lista de objetos), 'csv' ou 'arquivo'; 'colunas' escolhe e ordena as colunas. |
| `interface.tela` | leitura | — | Mostra como escrever uma tela ao vivo na sua resposta: painel com números, tabelas, gráficos, filtros, formulário e botões que chamam as suas ferramentas. Leia uma vez antes da primeira tela da conversa. Para uma tabela ou um gráfico sozinho, use interface.tabela ou grafico.criar. |

## loja

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `loja.conferir` | leitura | `pasta`* | Confere a pasta de um jogo antes de publicar e devolve o resumo dos arquivos, que loja.publicar pede. Recusa atalhos, arquivos que não deviam sair, como chaves, e pasta sem jogo que abra. |
| `loja.publicar` | escrita externa, sai (egress), aprovação obrigatória | `destino`*, `loja`*, `pasta`*, `resumo`*, `versao`* | Publica um jogo no itch.io ou manda para a Steam. Use antes loja.conferir: a pessoa aprova cada versão, e só sobe o que bate com o resumo aprovado. |

## marca

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `marca.aplicar` | escrita local | `caminho`*, `nome` | Põe as cores e letras da marca, como variáveis CSS (--marca-primaria, --marca-letra-titulo...), num .html ou .css, ou troca as que já estão lá. |
| `marca.conferir` | leitura | `caminho`*, `nome` | Aponta cor e letra fora da marca num .html, .css, .svg ou .docx. |
| `marca.conferir_post` | leitura | `advocacia`, `corte`, `palavras_por_minuto`, `texto`*, `tipo`* | Confere a legenda ou o roteiro falado de um post do Instagram antes de mostrar à pessoa: primeira linha, hashtags, pedidos, tamanho, tempo de fala e abertura. Só avisa; não mede se o post vai dar certo. |
| `marca.guardar` | escrita local | `advocacia`, `assuntos_proibidos`, `cores`*, `escrita`, `exemplos`, `letra_texto`*, `letra_titulo`*, `logotipo`, `nome` | Guarda a marca da pessoa (cores, letras, logotipo e jeito de escrever), usada depois em artes, páginas e documentos. O mesmo nome substitui; sem logotipo, exemplos, assuntos_proibidos ou advocacia, fica o que já havia. |
| `marca.ler` | leitura | `nome` | Mostra a marca guardada: cores, letras, jeito de escrever e o CSS dela. Leia antes de escrever ou desenhar algo em nome da pessoa ou do escritório. |

## matematica

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `matematica.calcular` | leitura | `expressao`* | Calcula uma expressão numérica exata. Aceita + - * / % ^, parênteses, pi, e, e as funções sqrt, abs, ln, log10, exp, sin, cos, tan, floor, ceil, round, min, max. Use sempre que precisar de uma conta. |

## memoria

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `memoria.buscar` | leitura | `consulta`*, `em`, `etiqueta`, `incluir_arquivadas`, `limite` | Procura nos fatos guardados com memoria.lembrar, por palavras e por significado. Consulta vazia lista os mais recentes. Fatos sem uso há muito tempo ficam arquivados e só voltam com `incluir_arquivadas`. `em` (AAAA-MM-DD) responde o que estava guardado naquele dia, com o texto que valia. Cada fato vem com uma marca (`[c-1a2b3c]`): se a resposta usar o fato, ponha a marca no fim da frase; nunca invente marca. |
| `memoria.esquecer` | escrita local | `id`* | Apaga um fato guardado, pelo id que memoria.buscar mostra. |
| `memoria.lembrar` | escrita local | `chave`, `etiquetas`, `fontes`, `origem`, `substitui`, `texto`*, `vale_de`, `validade_horas` | Guarda um fato para lembrar em conversas futuras (preferências, decisões, nomes). Uma frase curta e autossuficiente por chamada. `origem` diz de onde veio: pessoa (a pessoa disse), fonte (documento, site, ferramenta), deduzido (você concluiu; é o padrão) ou resumo. Se o fato perde a validade, `validade_horas`: depois disso a busca o devolve com aviso de vencido. Repetir um fato já guardado conta mais uma prova. Quando o fato muda (ex.: o horário do deploy), use a mesma `chave` curta do assunto, ou `substitui` com o id do antigo: o antigo fica no histórico ("antes X, agora Y"). Num resumo, `fontes` lista os ids resumidos. Se o fato só passa a valer numa data, `vale_de` (AAAA-MM-DD). |
| `memoria.liberar` | leitura, pede aprovação | `ids`* | Usa lembranças que a busca reteve por serem de outro projeto ou canal. Sempre pede aprovação de uma pessoa antes, porque quem está nesta conversa pode não ter acesso a elas. |

## meta

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `meta.anuncios` | rede, sai (egress) | `busca`, `campanha`, `conta`, `o_que`*, `periodo` | Lê os anúncios da Meta: as contas de anúncio da pessoa, as campanhas de uma conta, os resultados de uma conta ou campanha, e os lugares para o público. |
| `meta.balanco` | rede, sai (egress) | `quantos` | Mostra quais posts da conta profissional do Instagram da pessoa passaram da mediana dela, com alcance, salvamentos e compartilhamentos. |
| `meta.criar_campanha` | escrita externa, sai (egress) | `categoria`*, `cidades`, `conta`*, `estados`, `idade_ate`, `idade_de`, `moeda`*, `nome`*, `objetivo`*, `paises`, `publicacao`*, `termina_em`, `verba_por_dia_centavos`* | Monta uma campanha que anuncia uma publicação da Página do Facebook. Ela nasce pausada e não gasta nada até meta.mudar_campanha ligar. |
| `meta.ler` | rede, sai (egress) | `depois`, `id`, `limite`, `o_que`*, `rede`* | Lê a conta profissional do Instagram ou a Página do Facebook da pessoa: dados da conta, publicações, comentários, conversas, mensagens e números. |
| `meta.mudar_campanha` | escrita externa, sai (egress), aprovação obrigatória | `acao`*, `campanha`*, `moeda`, `nome`*, `verba_por_dia_centavos` | Liga, pausa ou muda a verba de uma campanha da Meta. Cada uso espera o sim. Em ligar, informe a verba atual, lida antes em meta.anuncios; em verba, a nova. Pausar não pede verba. |
| `meta.publicar` | irreversível, sai (egress), aprovação obrigatória | `imagens`, `link`, `rede`*, `texto`*, `video` | Publica no Instagram (conta profissional) ou na Página do Facebook da pessoa. O Instagram exige imagem ou vídeo. A pessoa aprova cada publicação. |
| `meta.radar` | rede, sai (egress) | `contas`*, `por_conta` | Mostra os vídeos de outras contas profissionais do Instagram que passaram da mediana da própria conta. A pessoa diz as contas do nicho dela. Precisa da credencial da Página do Facebook. |
| `meta.responder` | irreversível, sai (egress), aprovação obrigatória | `id`*, `rede`*, `texto`*, `tipo`* | Responde um comentário ou uma mensagem que meta.ler trouxe. Mensagem só até 24 horas depois da última da pessoa. Cada resposta espera o sim. |

## microsoft

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `microsoft.apagar` | escrita externa, sai (egress), aprovação obrigatória | `id`*, `o_que`*, `titulo`* | Põe na lixeira um e-mail, um evento ou um arquivo do OneDrive da pessoa. Cada uso espera o sim. |
| `microsoft.enviar` | irreversível, sai (egress), aprovação obrigatória | `assunto`*, `cc`, `fim`, `id`, `inicio`, `lugar`, `o_que`*, `para`*, `texto`* | Envia um rascunho guardado ou cria um evento com convidados, que recebem o convite. Cada envio espera o sim. No rascunho, mande assunto, para, cc e texto iguais aos que microsoft.ler mostra: é o que a pessoa aprova. |
| `microsoft.guardar` | escrita externa, sai (egress) | `assunto`, `cc`, `fim`, `id`, `inicio`, `lugar`, `o_que`*, `para`, `texto` | Guarda na conta Microsoft da pessoa um rascunho de e-mail, o rascunho de uma resposta, um evento só dela ou uma tarefa. Ninguém recebe nada; evento com convidados é microsoft.enviar. |
| `microsoft.ler` | rede, sai (egress) | `ate`, `busca`, `de`, `id`, `o_que`* | Lê a conta Microsoft da pessoa: os e-mails, um e-mail inteiro, a agenda, a lista de arquivos do OneDrive, as listas de tarefas e as tarefas de uma lista. |

## midia

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `midia.criar` | irreversível, sai (egress), aprovação obrigatória | `cotacao`*, `nome` | Cria a imagem, o vídeo, a voz ou a música de uma cotação de midia.preco e guarda o arquivo na pasta midia do trabalho. É pago: a pessoa aprova cada criação. |
| `midia.preco` | rede, sai (egress) | `entrada`*, `modelo`*, `tipo`* | Diz o preço de criar uma imagem, um vídeo, uma voz ou uma música, sem criar nem cobrar nada. Devolve o id da cotação, que midia.criar usa. |

## mobile

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `mobile.abrir` | escrita local | `aparelho`, `app`, `limpar`, `reiniciar`, `url` | Abre um app pelo pacote (com.exemplo.app) ou uma URL / deep link. |
| `mobile.captura` | leitura | `aparelho`, `grade` | Tira uma foto da tela do celular. Com grade: true, ela vem dividida em células numeradas para tocar com mobile.tocar {celula}. |
| `mobile.deslizar` | escrita local | `aparelho`, `direcao`*, `elemento`, `id`, `texto`, `x`, `y` | Desliza o dedo: cima (a lista desce), baixo, esquerda ou direita. Com texto, id, elemento ou x e y, começa ali: use para rolar uma fileira ou lista que não está no meio da tela. painel_rapido abre o painel de cima (Wi-Fi, rotação, lanterna, Não perturbe). |
| `mobile.digitar` | escrita local, sai (egress) | `aparelho`, `elemento`, `enter`, `esperar_ver`, `id`, `limpar`, `texto`, `valor`*, `x`, `y` | Digita no campo em foco, ou toca antes no campo indicado (texto, id, elemento). Só ASCII. Para trocar o que já está escrito, use limpar: true. |
| `mobile.dispositivos` | leitura | — | Lista os Android ligados (emulador ou USB). |
| `mobile.explorar` | escrita local | `aparelho`, `evitar`, `max_acoes`, `max_telas`, `pacote` | Robô explorador sem modelo: percorre o app tocando em cada botão ainda não tocado e voltando, sem tocar no que parece perigoso (apagar, pagar, comprar, sair, enviar, ligar) nem em campos de texto. Devolve o mapa das telas; onde travar, mostra a tela para você decidir. |
| `mobile.fluxo` | escrita local, sai (egress) | `aparelho`, `caminho`, `fluxo`, `passos` | Junta passos previsíveis (abrir, tocar, digitar, voltar) numa chamada só, sem o modelo no meio: roda sem pensar entre os passos, para no primeiro erro e mostra a tela onde parou. Use para o que já sabe o caminho; para o que depende do que aparece, use mobile.tela e mobile.tocar. |
| `mobile.parear_wifi` | escrita externa, sai (egress) | `codigo`, `endereco`*, `endereco_pareamento` | Liga um celular de verdade por Wi-Fi (depuração por Wi-Fi do Android 11+): pareia com o código de 6 dígitos e conecta. Só rede local. |
| `mobile.tecla` | escrita local | `aparelho`, `tecla`* | Aperta uma tecla do sistema: voltar, inicio, enter, apagar, tab, menu, recentes ou KEYCODE_*. |
| `mobile.tela` | leitura | `aparelho`, `contendo` | Mostra a tela do celular: cada elemento com número, tipo, texto, id e centro. Use antes de tocar. |
| `mobile.tocar` | escrita local | `aparelho`, `celula`, `elemento`, `esperar`, `esperar_ver`, `id`, `segurar`, `texto`, `x`, `y` | Toca num elemento pelo texto, id, número (de mobile.tela), em x e y ou numa célula da grade. Com segurar: true é o toque longo, que seleciona itens de uma lista ou abre o menu deles. |

## multimodal

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `multimodal.edu_verificar` | leitura | `funcao`*, `pasta` | Verificações de projetos de vídeo educativo (HyperFrames) do Qwen-MM-Plugins: legendas, KaTeX, SVG, composições e cenas. Passe a pasta do projeto em `pasta`; devolve o código de saída e o relatório. |
| `multimodal.edu_verificar_render` | leitura | `funcao`*, `pasta`* | Verificações de vídeo educativo (HyperFrames) do Qwen-MM-Plugins que abrem cada cena no Chrome sem janela e medem o resultado: conteúdo cortado pelo quadro 1920x1080, texto coberto por caixas, curvas desenhadas como segmentos retos, circuito com fio solto e linha/curva que some do vídeo renderizado (compara a cena no Chrome com quadros do output.mp4 tirados pelo ffmpeg). Sem Chrome, só a checagem estática do circuito roda. Devolve o código de saída e o relatório. |
| `multimodal.legendas` | leitura | `funcao`* | Lê legendas SRT/VTT e intervalos de páginas como o Qwen-MM-Plugins. Além de `funcao`, passe os dados que ela pede (`?` = opcional): parse_srt(texto:string); parse_vtt(texto:string); parse_pages(pages:string, total:number). |
| `multimodal.mhs` | leitura | `funcao`* | Protocolo MHS do Qwen-MM-Plugins: normaliza resumo e metadados de dispositivo, confere leitura e escrita, monta blocos de conteúdo e segmenta. Além de `funcao`, passe os dados que ela pede (`?` = opcional): normalize_device_summary(adapter:string, raw:array\|object); normalize_meta(id:string, raw:object); check_read(capability:string, id:string, meta:object); check_write(capability:string, confirm:boolean, id:string, meta:object, params:object); command_accepted(payload:object, where:string); format_number(valor?:number); to_content_blocks(raw:array, where:string); parse_adapter(index:number, raw:object); segment(valor:string). |
| `multimodal.midia_info` | leitura | `caminho`*, `raw` | Rodando ffprobe para obter metadados de mídia, como o plugin media_info do Qwen-MM-Plugins. Passe o arquivo em `caminho`. |
| `multimodal.nifti` | leitura | `caminho`, `funcao`* | Lê imagens médicas NIfTI (.nii, .nii.gz) da pasta da execução: metadados do cabeçalho, fatias em PNG e estatísticas de intensidade, como o plugin nifti do Qwen-MM-Plugins. Passe o arquivo em `caminho`. Além de `funcao`, passe os dados que ela pede (`?` = opcional): render(limite_exato?:number, max_amostras?:number, opts?:object); resolve_slice_indices(axis_size:number, opts:object); sample_stride(shape:array); parse_volumes(total:number, volumes:string); resolve_intensity(estatisticas:object, opts:object, valores:array); intensity_text(config:object, slices:number, retornadas?:number); format_number(valor?:number). |
| `multimodal.utilidades` | leitura | `funcao`* | Utilitários de imagem, tempo e grounding portados do Qwen-MM-Plugins: redimensionamento inteligente, coordenadas normalizadas, FPS dinâmico, timestamps e caixas de grounding. Argumentos com os mesmos nomes da função Python original. Além de `funcao`, passe os dados que ela pede (`?` = opcional): smart_resize(height:number, max_pixels:number, min_pixels:number, width:number, factor?:number); norm_to_pixel(bbox:array, img_h:number, img_w:number); budget_to_pixels(budget:string, tipo:string); compute_dynamic_fps(default_fps:number, duration:number, max_frames:number, min_frames:number, native_fps:number); parse_time(valor?:number\|string); format_timestamp(max_seconds:number, seconds:number); parse_grounding(img_h:number, img_w:number, texto:string). |
| `multimodal.video_nota` | leitura | `funcao`* | Partes puras do omni-video2note do Qwen-MM-Plugins: escolhe os instantes de quadro a amostrar, compara quadros (hash, histograma, entropia) para descartar quase-duplicatas, limpa e normaliza a resposta JSON do modelo de vídeo, remove eventos repetidos e monta a nota final em Markdown. Argumentos com os mesmos nomes da função Python original. Além de `funcao`, passe os dados que ela pede (`?` = opcional): rate(value:boolean\|number\|string); bounded_time(duration:number, timestamp:number); uniform_anchor_times(count:number, duration:number); step_window(duration:number, end:number, start:number, padding?:number); sample_window_times(duration:number, end:number, limit:number, start:number, step:number); fine_sample_times(center:number, duration:number, limit:number, radius:number, step:number); candidate_times_r1(dense_step:number, duration:number, end:number, limit:number, padding:number, start:number); candidate_times_r2(center:number, duration:number, fine_step:number, limit:number, radius:number); hamming_distance(left:string, right:string); histogram_similarity(left:array, right:array\|object\|string); entropy(values:array); are_near_duplicates(left:object, right:object, hash_distance?:number, histogram_threshold?:number); has_cjk(text:string); section_labels(language:string); all_text(draft:object, extra?:string); plain_evidence(text:string); recover_json_object(text:string); json_payload(text:string); normalize_understanding(duration:number, language:string, raw:object); normalize_understanding_payload(raw:object\|string); normalize_schema_payload(raw:array\|number\|object\|string, schema:string); validar(raw:object, schema:string); build_document(duration:number, max_steps:number, raw:object, understanding:object); coerce_score(maximum:number, value:number\|string); clean_fact(value:string); unique_text(values:array); deduplicate_events(events:array). |

## navegador

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `navegador.abrir` | rede, sai (egress) | `url`* | Abre a URL num navegador de verdade (executa JavaScript) e devolve o texto da página em Markdown. Prefira web.ler para páginas simples. Se a pessoa deu ao bot o login do site, a página já abre com ele. |
| `navegador.captura` | leitura | — | Tira uma captura de tela da página aberta. |
| `navegador.clicar` | rede, sai (egress) | `ref`, `seletor`, `texto_visivel` | Clica num elemento da página aberta, pela ref @eN do retrato, por seletor CSS ou pelo texto visível. |
| `navegador.digitar` | escrita externa, sai (egress) | `enter`, `limpar`, `ref`, `seletor`, `texto`*, `texto_visivel` | Digita num campo da página aberta. Pede aprovação. enter=true aperta Enter no fim. |
| `navegador.explorar` | rede, sai (egress) | `max_telas`, `url`* | Percorre um site ou sistema web e devolve o manual dele: as telas, os campos e botões de cada uma e para onde levam. Só abre links do mesmo site; não clica em botão nem preenche nada. Use antes de trabalhar num sistema desconhecido. |
| `navegador.fechar` | leitura | — | Fecha a página aberta desta execução. |
| `navegador.guardar_roteiro` | escrita local | `descricao`*, `nome`* | Guarda com um nome o que você fez no site desde o último navegador.abrir, para repetir depois com navegador.seguir_roteiro. O que foi digitado não é guardado: vira campo. O mesmo nome substitui o anterior. |
| `navegador.ler` | rede, sai (egress) | — | Lê de novo a página aberta (depois de clicar ou digitar). |
| `navegador.preencher_codigo` | rede, sai (egress) | `ref`, `seletor`, `texto_visivel` | Preenche um campo com o código de verificação que o site acabou de mandar por e-mail. Procura no e-mail autorizado e pergunta à pessoa antes; você não vê o código. Use no lugar de ler o código no e-mail. |
| `navegador.retrato` | rede, sai (egress) | `so_interativos` | Retrato da página aberta como árvore de acessibilidade: cada botão, link e campo ganha uma ref @eN para clicar ou digitar. Gasta bem menos que navegador.ler; so_interativos=true encolhe mais. |
| `navegador.roteiros` | escrita local | `apagar` | Lista os roteiros de site guardados, com os campos de cada um, e o endereço oficial de sites comuns de comida, transporte, consultas e governo. Com apagar, apaga um roteiro. |
| `navegador.seguir_roteiro` | escrita externa, sai (egress) | `a_partir_de`, `campos`, `nome`* | Repete num site um roteiro guardado (veja navegador.roteiros), com os valores de campos. Para antes de comprar, marcar, assinar ou enviar, e também se a página mudou. |
| `navegador.tecla` | rede, sai (egress) | `tecla`* | Aperta uma tecla na página aberta. |

## newsletter

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `newsletter.enviar` | irreversível, sai (egress), aprovação obrigatória | `assunto`*, `campanha`*, `lista`*, `pessoas`* | Envia um rascunho do Brevo agora. A pessoa aprova cada envio, e o que ela aprova é conferido no serviço antes de disparar. |
| `newsletter.ler` | rede, sai (egress) | `campanha` | Lê as listas, os remetentes e as campanhas do Brevo. Com campanha, traz só os números dela: quantos receberam, abriram e clicaram. Nunca traz e-mail de contato. |
| `newsletter.montar` | escrita externa, sai (egress) | `arquivo`, `assunto`*, `html`, `lista`*, `previa`, `remetente`* | Cria um rascunho de campanha no Brevo, sem enviar. O conteúdo é o html ou um arquivo .html da pasta de trabalho: exatamente um dos dois. |

## orquestrador

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `orquestrador.herdr.agir` | escrita externa, sai (egress) | `acao`*, `agente`, `alvo`, `esperar`, `nome`, `pasta`, `segundos`, `texto` | Comanda o herdr (multiplexador de terminal que roda agentes de código em painéis): `abrir` (novo workspace com um agente numa pasta), `pedir` (manda um pedido e espera o agente terminar ou travar), `fechar`. Abre e fecha agentes e manda pedidos a eles; pede aprovação. O texto vai para um agente de código, que pode usar a rede. |
| `orquestrador.herdr.ver` | leitura | `acao`*, `alvo`, `linhas`, `segundos`, `workspace` | Olha o herdr (multiplexador de terminal que roda agentes de código em painéis) sem mudar nada: `status`, `agentes` (estado de cada um: idle, working, blocked, done), `paineis`, `ler` (a saída de um agente), `esperar` (até o agente ficar idle, done ou blocked). |
| `orquestrador.orca.agir` | escrita externa, sai (egress) | `acao`*, `agente`, `nome`, `repo`, `segundos`, `terminal`, `texto` | Comanda o Orca (app que roda agentes de código em paralelo, cada um numa worktree): `criar` (worktree nova com um agente e um pedido inicial), `enviar` (texto para um terminal), `fechar` (fecha um terminal). Abre e fecha agentes e manda pedidos a eles; pede aprovação. O texto vai para um agente de código, que pode usar a rede. |
| `orquestrador.orca.ver` | leitura | `acao`*, `segundos`, `terminal`, `worktree` | Olha o Orca (app que roda agentes de código em paralelo, cada um numa worktree) sem mudar nada: `status`, `worktrees`, `terminais`, `ler` (a saída de um terminal), `esperar` (até o terminal ficar parado). |

## planilha

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `planilha.criar` | escrita local | `abas`, `de_arquivo`, `nome`* | Cria uma planilha nova (vazia, com as abas pedidas, ou a partir de um .xlsx ou .csv do espaço de trabalho). Fórmulas usam os nomes em inglês do Excel (SUM, VLOOKUP, IF). |
| `planilha.desfazer` | escrita local | `confirmar`, `nome`*, `versao` | Desfaz a última mudança inteira (uma chamada de escrever/formatar/criar) ou, com `versao`, volta a uma versão guardada. Sem `versao` e sem `confirmar`, só lista as versões. |
| `planilha.escrever` | escrita local | `celulas`*, `nome`*, `novas_abas` | Escreve valores e fórmulas em lote (até 1000 células por chamada) e recalcula. Entrada como no teclado: '=...' é fórmula. Uma chamada = uma mudança que planilha.desfazer tira de uma vez. |
| `planilha.exportar` | escrita local | `aba`, `destino`*, `formato`*, `nome`* | Exporta para um arquivo do espaço de trabalho: xlsx (a planilha inteira) ou csv (uma aba, valores mostrados). |
| `planilha.formatar` | escrita local | `formato`*, `intervalo`*, `nome`* | Formata um intervalo: numero (moeda = R$, pct, data, numero, inteiro, texto ou código do Excel), negrito, italico, cor_texto/cor_fundo (#RRGGBB), alinhamento (left/center/right), quebrar_texto. |
| `planilha.grafico` | escrita local | `destino`, `intervalo`*, `nome`*, `tipo`*, `titulo` | Desenha um gráfico (barras, linhas, pizza ou dispersao) de um intervalo e grava como SVG no espaço de trabalho. Primeira coluna = rótulos (ou X na dispersão), demais = séries; primeira linha sem números = nomes das séries. |
| `planilha.ler` | leitura | `intervalo`*, `nome`* | Lê só o intervalo pedido (ex.: Resumo!A1:D20), até 2000 células: valor mostrado e fórmula de cada célula, mais a lista de abas. |

## plano

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `plano.apresentar` | leitura | `resumo`* | Só no modo plano: mostra o plano à pessoa e espera ela aprovar. Escreva antes os passos com plano.escrever; aqui vai um resumo curto, em português simples, do que vai mudar e por quê. Aprovado, você sai do modo plano e pode executar; recusado, você recebe o motivo e ajusta o plano. |
| `plano.atualizar` | leitura | `descricao`, `estado`*, `id`* | Muda o estado de um item do plano e, se quiser, a descrição. |
| `plano.escrever` | leitura | `itens`* | Escreve (ou reescreve) o plano da tarefa: uma lista curta de passos. Use no começo de tarefas com várias etapas e mantenha atualizado com plano.atualizar. |

## previa

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `previa.abrir` | escrita externa, sai (egress) | `caminho`, `espera_s`, `script`, `url` | Sobe o servidor de desenvolvimento do app (npm run dev/start ou trunk serve, descoberto pelos arquivos) em segundo plano, acha a URL local e confere a página. Depois disso, cada edição de arquivo confere a página sozinha e avisa se ela quebrou. |
| `previa.conferir` | leitura | `rota` | Confere a prévia do app agora (ou outra rota dela, como "/login"). |
| `previa.fechar` | leitura | — | Para o servidor de desenvolvimento da prévia e para de conferir depois das edições. |

## processo

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `processo.ler` | leitura | `esperar_s`, `id`*, `ultimas` | Lê a saída de um processo em segundo plano desta execução (as linhas novas, ou as últimas). Com esperar_s, espera o processo terminar por até esse tempo. |
| `processo.listar` | leitura | — | Lista os processos em segundo plano desta execução, com estado e últimas linhas. |
| `processo.parar` | leitura | `id`* | Para um processo em segundo plano desta execução. |

## relogio

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `relogio.agora` | leitura | `deslocamento_horas` | Data e hora atuais. Use antes de responder qualquer coisa que dependa de hoje. |

## sculta

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `sculta.criar` | escrita local | `imagem`, `modelo`, `roteiro`* | Cria peças 3D exatas com o Sculta desta máquina, em menos de um segundo: impressão 3D (.stl, .3mf) e engenharia (.step). Leia antes a skill `sculta`, que ensina a linguagem, e escreva um roteiro .sculta. A resposta confere medidas, volume e malha fechada. Para imagem realista, animação ou cenário, use blender.criar. |

## servico

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `servico.iniciar` | escrita local, aprovação obrigatória | `codigo`*, `espera_s`, `linguagem`*, `manter`, `porta`*, `tempo_limite_s` | Sobe um servidor (uma API, um banco) em Python, Node ou Bash que continua de pé entre os passos. Escuta só em 127.0.0.1, na porta pedida, sem internet e com o isolamento de codigo.executar. Volta quando ele responde. Para usar, chame codigo.executar com `servico` igual ao id devolvido e conecte em 127.0.0.1:porta. Veja a saída com processo.ler e pare com processo.parar. Pede aprovação e morre no fim da execução; `manter` só quando a pessoa pediu para ele continuar. |

## skills

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `skills.carta_de_despedida` | escrita local | `carta`*, `modelo_antigo`* | Guarda a carta de despedida do modelo (F47.4): de 10 a 16 skills no formato `=== skill: nome \| ganho: 1-5 \| descrição ===` + corpo, terminando em `=== fim ===`. Cada skill vira RASCUNHO e o índice por ganho também; nada fica ativo sem skills.publicar e aprovação humana. |
| `skills.copiar` | escrita local | `nome`* | Copia os arquivos de uma skill para skills/<nome>/ no espaço de trabalho, para rodar com codigo.executar. |
| `skills.copiar_aprovado` | escrita local, aprovação obrigatória | `nome`* | Como skills.copiar, para a skill de terceiros com scripts ou que a varredura mandou revisar. Sempre pede aprovação da pessoa. |
| `skills.da_entrevista` | escrita local | `descricao`*, `nome`*, `respostas`* | Transforma uma tarefa explicada pela pessoa num RASCUNHO de skill (F47.1). Faça as 8 perguntas da descrição de `respostas`, UMA POR VEZ, esperando cada resposta, e depois chame esta ferramenta com as respostas dela, sem inventar. O rascunho só vira skill com skills.publicar e aprovação humana. |
| `skills.ler` | leitura | `nome`* | Lê as instruções completas de uma skill e a lista dos seus arquivos. |
| `skills.listar` | leitura | `consulta` | Lista as skills disponíveis (procedimentos prontos), com nome e descrição. Filtre por palavras com consulta. |
| `skills.melhorar` | escrita local | `arquivos`, `descricao`*, `instrucoes`*, `nome`*, `padroes` | Propõe nova versão de uma skill existente como rascunho, guardando a versão anterior. Exige aprovação via skills.publicar. |
| `skills.plugin` | leitura | `entrada`, `nome` | Roda um plugin instalado pelo assimilador, isolado e sem rede. Sem `nome`, lista os instalados com exemplos de `entrada`. |
| `skills.propor` | escrita local | `arquivos`, `descricao`*, `instrucoes`*, `nome`*, `padroes` | Cria um RASCUNHO de skill (não publica). O rascunho fica isolado por inquilino e só vira skill após skills.publicar com aprovação humana. |
| `skills.publicar` | escrita local, aprovação obrigatória | `nome`* | Publica um rascunho criado por skills.propor/skills.melhorar, tornando-o visível em skills.listar. Aprovação humana obrigatória (não pode ser desligada por [aprovacao] nunca). |

## spotify

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `spotify.ler` | rede, sai (egress) | `busca`, `id`, `o_que`*, `tipo` | Lê o Spotify da pessoa: busca, os aparelhos, o que está tocando, as listas dela e as faixas de uma lista. |
| `spotify.lista` | escrita externa, sai (egress) | `id`, `nome`, `uris`* | Cria uma lista privada com o nome dado e põe as faixas, ou acrescenta as faixas a uma lista que já existe, pelo id. Mande nome ou id, um só. |
| `spotify.tocar` | escrita externa, sai (egress) | `acao`*, `aparelho`, `uris`, `volume` | Controla o que toca no Spotify. Tocar sem uris continua de onde parou; com uris, toca as faixas, ou um só álbum, artista ou lista. |

## testes

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `testes.rodar` | escrita externa, sai (egress) | `caminho`, `corredor`, `esperar_s`, `filtro`, `fundo`, `tempo_limite_s` | Roda os testes do projeto no espaço de trabalho (cargo, npm, pytest, go ou make, descoberto pelos arquivos). Devolve se passaram e o fim da saída. Se passar de esperar_s (padrão 120 s), continua em segundo plano: as linhas novas e o fim chegam sozinhos, e processo.ler / processo.parar acompanham. fundo=true volta na hora. |
| `testes.rodar_isolado` | escrita local | `caminho`, `corredor`, `filtro`, `tempo_limite_s` | Roda os testes do projeto isolado (contêiner sem rede, o espaço de trabalho em /work): pytest ou unittest, cargo, npm, go ou make, descoberto pelos arquivos. Devolve se passaram e o começo e o fim da saída. Use depois de cada correção. |

## video

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `video.editar` | escrita local | `altura`, `entradas`*, `fim`, `fixa`, `inicio`, `largura`, `legenda`, `misturar`, `operacao`*, `saida`*, `som` | Edita vídeo nesta máquina: corta, junta, legenda, troca o som ou muda o formato e o tamanho. Grava sempre um arquivo novo; o original não muda. |
| `video.info` | leitura | `caminho`* | Obtém metadados de um arquivo de vídeo local (duração, resolução, fps, codec, áudio). |
| `video.quadros` | leitura | `caminho`*, `fim`, `inicio`, `lado_max`, `momentos`, `quadros` | Extrai quadros de um vídeo em momentos específicos e retorna como imagens JPEG com marca de tempo. |

## web

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `web.buscar` | rede, sai (egress) | `consulta`*, `max_resultados` | Busca na web e devolve título, URL e trecho de cada resultado. Depois use web.ler nas URLs mais promissoras e cite as fontes. |
| `web.ler` | rede, sai (egress) | `pagina_inicial`, `url`* | Baixa uma página da web e devolve o conteúdo principal em Markdown, com os links numerados no fim. Abre sozinha o navegador quando a página depende de JavaScript e lê PDF (com texto) e DOCX. Use para ler uma URL que você já tem. |

## wordpress

| Ferramenta | Efeito | Argumentos | O que faz |
| --- | --- | --- | --- |
| `wordpress.guardar` | escrita externa, sai (egress) | `conteudo`, `descricao_da_imagem`, `id`, `imagem`, `resumo`, `tipo`*, `titulo` | Cria ou muda um rascunho no WordPress. Ao criar, título e conteúdo são obrigatórios. Com id, só muda o que ainda é rascunho; o que já está no ar ou agendado vai por wordpress.publicar. |
| `wordpress.ler` | rede, sai (egress) | `busca`, `id`, `tipo`* | Lê o site da pessoa no WordPress: lista publicações ou páginas, ou lê uma inteira pelo id. |
| `wordpress.publicar` | escrita externa, sai (egress), aprovação obrigatória | `conteudo`, `id`*, `quando`, `tipo`*, `titulo`* | Põe no ar ou agenda uma publicação ou página do WordPress. O título precisa ser exatamente o do site; a pessoa aprova cada vez. |

`*` obrigatório.
