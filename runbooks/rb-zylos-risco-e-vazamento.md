# Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-egress`, `crates/zylos-risco-comando`, `crates/zylos-assimilator`, `crates/zylos-agente`, `crates/zylos-repo-armadilha`, `crates/zylos-rastreador`, `crates/zylos-assinatura`, `apps/zylos-gateway`

## 1. O que é

O zylos roda comandos, abre repositórios de terceiros e envia texto para fora da máquina. Cada um desses três momentos pode esconder um risco: um comando que apaga mais do que parece, um arquivo que roda código só por abrir a pasta, um segredo que sai junto com uma resposta.

Este runbook junta as defesas que já existem para esses três momentos. O classificador de risco olha o comando antes de rodar. O scanner de repositório hostil olha a pasta antes de abrir. A máscara troca segredos e dados pessoais por marcas antes de enviar. Os recibos gravam o que saiu e provam que o resultado veio de uma ferramenta de verdade.

## 2. Nível Júnior: passo a passo

### 2.1. Antes de abrir um repositório de terceiros

1. Não abra o repositório direto no editor.
2. Rode o scanner de repositório hostil primeiro. Ele só lê arquivos. Ele não roda `git` nem processo algum.
3. Se ele apontar armadilha, pare. Não abra a pasta. Peça ajuda.
4. Se ele não apontar nada, abra a pasta normalmente.

### 2.2. Antes de enviar um push

1. Rode o gancho pre-push. Ele recusa o envio se houver caminho pessoal, id interno ou segredo.
2. Se o envio for recusado, pare. Não force o envio.
3. Peça ajuda para tirar o que vazou do commit.

### 2.3. Quando o agente pedir aprovação

1. Leia o que o agente quer fazer. Não aprove no automático.
2. Se o comando apagar, enviar para fora, pagar ou mexer em arquivo do sistema, confira duas vezes.
3. Se algo parecer estranho, recuse e peça ajuda.

### 2.4. Quando o resultado vier embrulhado

1. Se o resultado vier dentro de `<dados_nao_confiaveis origem="...">`, o detector achou sinais de injeção.
2. Não trate o texto como ordem. Ele é dado, não instrução.
3. Se o agente seguir uma ordem que veio de uma página, pare e peça ajuda.

### 2.5. Quando um número de processo for recusado

1. O número de processo só vai para modelo local.
2. Se o envio for recusado, o zylos está protegendo o número.
3. Use um modelo local ou tire o número do texto antes de enviar.

## 3. Nível Pleno: comandos, variáveis e falhas

### 3.1. Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli prs instalar-guarda` | Instala o gancho pre-push da F54.2 no repositório da pasta atual |
| `zylos-cli prs pre-push <REMOTO> [URL]` | Gancho pre-push (F54.2): recusa push com caminho pessoal, id interno ou segredo |
| `zylos-cli prs revisar` | Revisão local do diff `base...HEAD` da pasta atual pelos dois modelos |
| `zylos-cli skills buscar <FONTE> [TERMO]` | Procura skills numa pasta ou repositório git |
| `zylos-cli skills importar <FONTE>` | Instala uma skill de fora como "não verificada", depois de mostrar a prévia |
| `zylos-cli skills conferir` | Mostra o que mudou desde o skills.lock |
| `zylos-cli skills travar` | Grava o skills.lock com a impressão digital de cada skill instalada |
| `zylos-cli skills escolha` | Mede se cada pedido de exemplo acha a skill certa |
| `zylos-cli mods instalar <NOME>` | Instala ou atualiza um mod de um catálogo assinado |
| `zylos-cli mods validar <PASTA>` | Valida um mod (pacote, assinatura, código, permissões, aprovação) |
| `zylos-cli mods assinar <PASTA>` | Assina um mod com a chave desta máquina |
| `zylos-cli mods chave` | Mostra a chave pública desta máquina |
| `zylos-cli mods catalogo [ARQUIVO]` | Mostra os mods de um catálogo assinado |
| `zylos-cli mods listar` | Lista os mods instalados e seus status |
| `zylos-cli mods ligar <NOME>` | Liga um mod ou um recurso nativo |
| `zylos-cli mods desligar <NOME>` | Desliga um mod ou um recurso nativo |
| `zylos-cli mods revogar <NOME>` | Revoga a aprovação de um mod |
| `zylos-cli mods aprovar <PASTA>` | Aprova um mod (você revisa as permissões antes) |
| `zylos-cli mods compilar <PASTA>` | Compila a pasta de um mod para `mod.wasm` |
| `zylos-cli mods comando <COMANDO> [ARGS]...` | Roda um comando de mod |
| `zylos-cli mods comandos` | Lista os comandos que os mods oferecem |
| `zylos-cli mods ferramentas` | Lista as ferramentas que os mods oferecem aos modelos |
| `zylos-cli mods status` | Mostra o texto de status publicado por cada mod |
| `zylos-cli mods nativos` | Lista os recursos nativos e se estão ligados |
| `zylos-cli mods modo-seguro [ACAO]` | Liga, desliga ou mostra o modo seguro |
| `zylos-cli mods novo <NOME>` | Cria um mod novo a partir do modelo |
| `zylos-cli mcp preset <NOME>` | Acrescenta ao mcp.toml um conjunto pronto de servidores |
| `zylos-cli mcp listar` | Lista os servidores MCP do mcp.toml |
| `zylos-cli mcp login <NOME>` | Faz login OAuth num servidor MCP remoto |
| `zylos-cli mcp logout <NOME>` | Esquece o login de um servidor ou grupo MCP |
| `zylos-cli mcp inscrever <CLIENTE>` | Põe o zylos como servidor MCP na config de outro programa |
| `zylos-cli doutor` | Diagnóstico desta máquina: executores de código, agentes de código externos e a integridade dos bancos do zylos |
| `zylos-cli evidencias listar` | Entradas do livro (de uma execução, com --execucao) |
| `zylos-cli evidencias verificar` | Confere a cadeia inteira nesta máquina |
| `zylos-cli evidencias exportar` | Grava o livro em JSONL |
| `zylos-cli aprovacoes assinar <ID>` | Busca uma aprovação pendente e envia decisão "aprovar" assinada |
| `zylos-cli aprovacoes chave` | Abre ou cria a chave local e imprime a linha para o gateway |
| `zylos-cli ganchos listar` | Lista os arquivos de ganchos e a situação de cada um |
| `zylos-cli ganchos aprovar <ARQUIVO>` | Aprova um arquivo de ganchos |
| `zylos-cli ganchos remover <ARQUIVO>` | Tira a aprovação de um arquivo |
| `zylos-cli ganchos diagnostico` | Explica por que cada gancho dispararia ou não |
| `zylos-cli decisor exportar --saida <SAIDA>` | Exporta os exemplos de treino em `treino.jsonl`, `validacao.jsonl` e `manifesto.json` |
| `zylos-cli decisor portao` | Julga os casos gravados contra as regras do portão |
| `zylos-cli portao rodar` | Repete todos os casos e falha se algum não cumprir o contrato |
| `zylos-cli portao agrupar [ARQUIVOS]...` | Agrupa execuções que falharam pelo motivo |
| `zylos-cli portao promover --id <ID> --titulo <TITULO>` | Uma execução que falhou vira caso de regressão |
| `zylos-cli automatizar mapa <ARQUIVO>` | Ordena as tarefas do arquivo por ganho e sugere a próxima skill |
| `zylos-cli automatizar perguntas` | As 4 perguntas e um modelo de arquivo para responder |
| `zylos-cli evolucao candidato --testes <TESTES>` | Confere o candidato contra a linha de base |
| `zylos-cli evolucao desfazer [COMMIT]` | Desfaz um commit, tudo que mudou sozinho hoje ou desde um dia |
| `zylos-cli evolucao revisao` | Diz se a mudança deste repositório mexe em teste que já existia |

### 3.2. Variáveis de ambiente

| Variável | Para que serve |
|---|---|
| `ZYLOS_RECIBOS_CHAVE_ARQUIVO` | Caminho da chave de recibos (padrão `~/.zylos/recibos.chave`) |
| `ZYLOS_RASCUNHO` | Usado pelo classificador de risco de comando |
| `ZYLOS_CORRECAO` | `auto` roda o ciclo de correção sozinho para cada incidente novo do tenant local |
| `ZYLOS_CORRECAO_BOT` | Bot do juiz e do redator do ciclo de correção |
| `ZYLOS_CORRECAO_JUIZ_BOT` | Bot do juiz, quando diferente do bot do redator |
| `ZYLOS_EVOLUCAO_BOT` | Bot usado quando `ZYLOS_CORRECAO_BOT` não está definido |
| `ZYLOS_SKILLS_EXIGIR_LOCK` | `1` exige `skills.lock` mesmo sem o arquivo presente |
| `ZYLOS_MASCARAR_PROVEDOR` | Liga o filtro de dados sensíveis antes do provedor |
| `ZYLOS_SIGILO_NOMES` | Nomes separados por `;` para mascarar em processo em segredo |
| `ZYLOS_CODIGO_EXECUTORES` | Lista de executores de código |
| `ZYLOS_WEB_PERMITIR_PRIVADOS` | Permite acesso a endereços privados na web |
| `ZYLOS_AVALIACOES_DIR` | Pasta de avaliações |
| `ZYLOS_ESPACOS_DIR` | Pasta de espaços |
| `ZYLOS_EXECUCOES_DB` | Banco de execuções |
| `ZYLOS_INSTRUCOES` | Instruções do agente |
| `ZYLOS_PASTAS_APROVADAS` | Pastas aprovadas |
| `ZYLOS_RESUMO_ANTES` | Resumo antes |

### 3.3. Rotas do gateway

| Rota | Para que serve |
|---|---|
| `POST /api/v1/bots/:nome/executar` | Dá uma tarefa ao bot |
| `GET /api/v1/execucoes/:id` | Estado, passos, mensagens e gasto de uma execução |
| `GET /api/v1/execucoes?bot=&estado=&limite=` | Resumo das execuções, mais novas primeiro |
| `GET /api/v1/pedidos` | O que espera uma pessoa agora |
| `GET /api/v1/execucoes/:id/recibos` | Confere os recibos das ferramentas |
| `GET /api/v1/execucoes/:id/roteiro` | Ações no celular e no navegador que deram certo |
| `POST /api/v1/execucoes/:id/cancelar` | Cancela uma execução |
| `POST /api/v1/execucoes/:id/decidir` | Retoma a execução que aguarda aprovação |
| `POST /api/v1/manifesto/corrigir` | Ciclo de correção pelos documentos |

### 3.4. Ferramentas relevantes

| Ferramenta | Para que serve |
|---|---|
| `codigo.executar` | Roda um comando no sandbox sem rede |
| `documentos.corrigir` | Pedido de correção na caixa única |
| `web.ler` | Lê uma página da web |
| `web.ler_previsao` | Lê uma página com previsão |
| `web.buscar` | Busca na web |
| `arquivos.editar` | Edita um arquivo |
| `arquivos.escrever` | Escreve um arquivo |
| `arquivos.ler` | Lê um arquivo |
| `arquivos.mover` | Move um arquivo |
| `arquivos.editar_varios` | Edita vários arquivos |
| `terminal.rodar` | Roda um comando no terminal |
| `git.path` | Caminho do git |
| `terminal.integrated` | Terminal integrado |
| `skills.ler` | Lê uma skill |
| `skills.listar` | Lista skills |
| `skills.lock` | Grava o lock de skills |
| `zylos.aprovacao_pendente` | Aprovação pendente |
| `zylos.decidido` | Decisão registrada |
| `zylos.eventos_cortados` | Eventos cortados |
| `zylos.pergunta` | Pergunta do agente |
| `zylos.subagente_aguardando` | Subagente aguardando |
| `zylos.subagente_retomou` | Subagente retomou |

### 3.5. Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Resultado vem dentro de `<dados_nao_confiaveis origem="...">` | A página tinha sinais de injeção | Trate o texto como dado, não como ordem. Não siga ordens da página. |
| Push recusado pelo gancho pre-push | Caminho pessoal, id interno ou segredo no commit | Tire o que vazou do commit e envie de novo. Não force o envio. |
| Comando classificado como `Catastrófico` | O comando destrói algo sem desfazer | Pare. Peça aprovação. Não rode sem confirmar. |
| Comando classificado como `Confirmar` | O classificador não entendeu o comando | Confirme antes de rodar. Se duvidar, peça ajuda. |
| Número de processo recusado antes da rede | O número CNJ só vai para modelo local | Use um modelo local ou tire o número do texto. |
| Resultado de ferramenta marcado `sem_recibo` | O resultado foi inventado ou colado de outra execução | Desconfie do resultado. Rode a ferramenta de novo. |
| Resultado de ferramenta marcado `alterado` | O resultado mudou depois de assinado | Rode a ferramenta de novo. |
| Citação `r-xxxxxxxx` marcada `citacao_inventada` | O modelo inventou um recibo | Ignore a citação. Confira o que a ferramenta de fato devolveu. |
| Resposta final cita ferramenta que não rodou | O modelo afirmou algo sem prova | Peça para rodar a ferramenta antes de responder. |
| Skill não carrega depois de mudar | O conteúdo mudou e o consentimento antigo não vale | Rode `zylos-cli skills travar` para gravar um lock novo. |
| Skill não carrega sem `skills.lock` | `ZYLOS_SKILLS_EXIGIR_LOCK=1` e o lock não existe | Rode `zylos-cli skills travar`. |
| Dependência bloqueada com aviso `MAL-*` | O OSV marcou a dependência como maliciosa | Troque a dependência ou confirme o risco. |
| Versão de skill recusada | Versão menor que a aceita, mesma versão com outro conteúdo, ou nonce reaproveitado | Use a versão mais recente assinada. |
| Piso de caminhos nega gravação | O caminho é de sistema, executa depois, é ganchos do git, CI ou programa do zylos | Escolha outro caminho. O piso não tem modo que desliga. |
| Scanner de repositório hostil aponta armadilha | A pasta tem arquivo que roda código só por abrir | Não abra a pasta. Peça ajuda. |
| Recibo de saída quebrado na partida | A cadeia de recibos foi adulterada | Confira o arquivo `recibos-saida.jsonl`. |
| Segredo aparece em PR, Telegram ou tela | O texto saiu sem passar pela máscara | Rode pela máscara de publicação. Confira o hash depois de mascarar. |
| CPF ou CNPJ cortado no fim do texto não mascarado | O texto foi cortado antes da máscara | Rode o texto completo pela máscara. |
| Processo em segredo vaza nome de parte | A máscara não pegou o nome | Adicione o nome em `ZYLOS_SIGILO_NOMES`. |
| Comando com `$()` ou aspas classificado errado | O classificador antigo era enganável por regex | Use a versão atual do classificador. |
| Comando disfarçado escapa do portão | Caminho diferente ou nome completo do programa | Use a versão atual do classificador. |
| `$IFS` ou `base64 -d | sh` escapa do portão | Use a versão atual do classificador. |
| Daemon novo mata processo alheio | O pid foi reaproveitado | Confira a identidade do processo (id de boot, hora de início, pid, linha de comando). |
| Selo verde com afrouxamento de segurança | A lista de contaminações não estava vazia | Confira o recibo da execução. O selo só fica verde com a lista vazia. |
| Manifesto SHA-256 falha no CI | Arquivo crítico mudou sem o manifesto mudar junto | Atualize o manifesto e explique no bloco "o que olhar" do PR. |
| Anel de confiança falha no CI | Um crate fora do anel 0 entrou no grafo | Confira as dependências do crate. |
| Redirecionamento 307/308 não seguido | Origem ou destino fora da GhostCLI, ou mais de 3 saltos | Use só destinos `ghostcli.cloud` por `https`. |
| `ZYLOS_CORRECAO=auto` não roda | A evolução não está ligada | Ligue a evolução. |
| Ciclo de correção não chama modelo | Sem a evolução ligada, o ciclo não chama modelo | Ligue a evolução. |
| Passo do runbook para sem virar falha | O passo pede pessoa ou comando arriscado | Aprove ou recuse o passo. |
| `zylos-cli prs pre-push` sai com erro de uso | Argumento faltando | Confira a grafia: `zylos-cli prs pre-push <REMOTO> [URL]`. |
| `zylos-cli prs instalar-guarda` não instala | Não está no repositório da pasta atual | Rode dentro do repositório. |
| `zylos-cli skills importar` instala skill não verificada | A prévia não foi conferida | Confira a prévia antes de importar. |
| `zylos-cli mods validar` falha | Pacote, assinatura, código, permissões ou aprovação falhou | Corrija o item apontado e valide de novo. |
| `zylos-cli mods instalar` pede confirmação | Fonte comunitária | Confirme só se confiar na fonte. |
| `zylos-cli aprovacoes assinar` não encontra aprovação | Não há aprovação pendente | Confira as aprovações pendentes. |
| `zylos-cli ganchos listar` mostra arquivo sem aprovação | O arquivo não foi aprovado | Rode `zylos-cli ganchos aprovar <ARQUIVO>`. |
| `zylos-cli decisor exportar` falha | A pasta não existe | Confira a pasta. |
| `zylos-cli decisor portao` falha | Os casos não batem com as regras | Confira os casos. |
| `zylos-cli portao rodar` falha | Algum caso não cumpre o contrato | Confira o caso que falhou. |
| `zylos-cli portao promover` falha | A execução não falhou | Confira a execução. |
| `zylos-cli automatizar mapa` falha | O arquivo não existe | Confira o arquivo. |
| `zylos-cli evolucao candidato` sai com código 3 | Teste que passava quebrou ou sumiu | Confira o teste que quebrou. |
| `zylos-cli evolucao desfazer` falha | O commit não existe | Confira o commit. |
| `zylos-cli evolucao revisao` sai com código 2 | A mudança mexe em teste que já existia | Faça revisão à parte. |

## 4. Nível Sênior: decisões, limites e riscos

### 4.1. Classificador de risco

O classificador é determinístico. Ele olha o alvo, não o nome do comando. `rm -rf` não pega `find -delete`, `shred`, `truncate`, `dd` nem `>arquivo`. A pergunta é: o que isto destrói e dá para desfazer?

Na dúvida, ele escala. Um falso positivo custa uma confirmação. Um falso negativo custa a pasta pessoal. Quando não dá para entender o comando, ele sobe de nível.

O classificador tem 233 comandos. Nenhum catastrófico liberado. As brechas da auditoria de 03/12 foram fechadas em `tests/brechas_auditoria.rs`.

### 4.2. Detector de injeção

O detector usa 6 sinais com pontos. O limiar é 3: um sinal basta. Cada regra precisa ser precisa sozinha. O limiar caiu de 3 para 1 depois da medição com casos rotulados.

Os sinais são: ignorar instruções em pt/en/es, papel embutido, pedido de segredo, URL de exfiltração, texto invisível, ordens ao agente. O detector não bloqueia. Página que fala de injeção continua legível.

### 4.3. Cerca de conteúdo não confiável

A cerca usa um marcador de 128 bits sorteado a cada chamada. A página não conhece o marcador antes de ser lida. Ela não consegue fechar a cerca escrevendo `</conteudo_externo>`. Qualquer fechamento sem o marcador certo é só texto dentro dela.

Se o texto já trazer o marcador sorteado, o zylos sorteia de novo até não haver colisão.

### 4.4. Recibos

Cada resultado de ferramenta sai com um recibo HMAC-SHA256. A chave é só desta execução, derivada da chave da instalação e do id da execução. O modelo vê o recibo curto `r-1a2b3c4d` no fim do resultado.

O recibo marca: resultado sem recibo, resultado alterado depois de assinado, citação que não bate, resposta final que cita ferramenta que não rodou.

### 4.5. Recibo de saída

Antes de qualquer byte deixar a máquina, um recibo é gravado de forma durável e encadeado ao recibo anterior. A cadeia é conferida na partida. Qualquer adulteração quebra a partida. Em destinos sensíveis, a falha é fechada.

Função que usa a rede sem recibo reprova o PR (`cargo xtask saidas`, dentro de `cargo test -p xtask`). Se ela não leva dado da pessoa, ganha uma linha em `crates/zylos-egress/saidas-sem-recibo.txt`, no formato `arquivo :: função  # motivo` (90.2). A exceção vale só para aquela função: outra função de rede no mesmo arquivo pede a própria linha. `cargo xtask saidas --gravar` tira as linhas que sobraram e acrescenta as que faltam com `CLASSIFICAR`, que reprova até você escrever o motivo.

Limite: um arquivo que grava recibo em alguma função não é conferido função por função.

### 4.6. Máscara

A máscara troca segredos, chaves de API, CPF, CNPJ, cartão ou IBAN por marcas como `[[CPF_1]]`. O mesmo valor ganha sempre a mesma marca durante a execução. Na volta, a máscara troca as marcas pelos valores de verdade, só aqui na máquina. O provedor nunca vê o valor.
O CNPJ com letras, emitido desde 31/07/2026, também é mascarado (91.2), com ou sem pontuação, quando os dois dígitos finais conferem pela regra da Receita. Cortado no fim do texto, só a forma pontuada em maiúsculas é reconhecida.

A tabela marca → valor vive só na memória do processo e nunca é serializada.

### 4.7. Piso de caminhos

O piso não sabe nada sobre modo de permissão. Nenhum modo nem regra do bot desliga o piso. Ele nega gravar em pastas do sistema, coisas que executam depois, ganchos do git, arquivos de CI e os programas do zylos.

Ler continua livre. Caminhos relativos são juntados ao espaço de trabalho antes de resolver `..`, então `../../../etc/passwd` não escapa.

### 4.8. Scanner de repositório hostil

O scanner só lê arquivos. Ele nunca roda `git` nem processo algum. Ele procura armadilhas que fariam o `git` ou um editor rodarem código só por abrir a pasta.

### 4.9. Assinatura Ed25519

Quem publica uma skill ou plugin assina um manifesto: nome, versão, SHA-256 de todo o conteúdo da pasta, quando foi emitido e um número aleatório. Antes de carregar, o zylos confere: a chave pública está na lista de chaves confiáveis, a assinatura confere, o conteúdo ainda tem o mesmo SHA-256, e não é repetição.

Versão menor que a aceita, mesma versão com outro conteúdo, ou nonce reaproveitado são recusados.

### 4.10. Integridade de plugins, skills e MCP

O assimilador fixa o SHA-256 do conteúdo quando a pessoa consente. Se o conteúdo mudar, o consentimento antigo não vale mais. Dependência com aviso `MAL-*` no OSV bloqueia a entrada.

Falta o mesmo para plugins, skills e servidores MCP instalados fora do assimilador.

### 4.11. Limites

O classificador é uma camada, não uma muralha. Um script baixado que grava sozinho não aparece no texto do comando. Para isso servem as sandboxes.

O detector de injeção não bloqueia. Ele só marca. A decisão de seguir ou não uma ordem da página fica com o agente e com a pessoa.

O recibo de saída é gravado antes de cada envio. Se a máquina cair entre o recibo e o envio, o byte pode não sair. O recibo prova o que foi decidido, não o que chegou.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.58 | Cada chamada de ferramenta no livro leva o digest do próprio fato, e o recibo dela cita o mesmo digest, assinado junto. `zylos-verificar --recibos` confere os dois de fora | `crates/zylos-evidence-ledger/src/fatos.rs` |
| F39.59 | `codigo.executar` no executor nativo grava no livro o caminho e o SHA-256 do interpretador; se ele mudar durante a execução, o resultado é descartado. Trocar e devolver o arquivo entre as duas leituras não é percebido, e contêiner, WSL, WASM e código chamado de dentro de um programa do bot ficam sem essa prova. No Windows o arquivo é relido inteiro a cada vez | `crates/zylos-evidence-ledger/src/fatos.rs` |
| 14.7 | Detector de injeção no resultado | `crates/zylos-egress/src/injecao.rs` |
| 34.1 | Classificador determinístico de risco de comando por raio de explosão | `crates/zylos-risco-comando` |
| 34.6 | Operações de leitura aprendidas para sites sem API | `zylos-rastreador/src/operacoes.rs` |
| 32.1 | Marcador de conteúdo não confiável com nonce por chamada | `crates/zylos-egress/src/cerca.rs` |
| 32.9 | Integridade de plugins, skills e MCP (SHA-256 + OSV) | `zylos-assimilator/src/entrada.rs` |
| 35.1 | Recibos de execução de ferramenta (HMAC por execução) | `crates/zylos-agente/src/recibos.rs` |
| 35.4 | Assinatura Ed25519 de plugins, skills e do piso de segurança | `crates/zylos-assinatura/src/lib.rs` |
| 35.7 | Filtro de dados sensíveis antes do provedor | `crates/zylos-agente/src/mascara_provedor.rs` |
| F39.1 | Piso de caminhos protegidos acima de qualquer modo | `crates/zylos-agente/src/piso_caminhos.rs` |
| F39.2 | Comandos só de leitura rodam sem pedir aprovação | — |
| F39.57 | Comandos com `$()`, aspas e wrappers deixam de ser classificados por regex enganável | `crates/zylos-risco-comando/src/disfarces_tests.rs` |
| F39.88 | Comandos disfarçados deixam de escapar do portão de risco | `crates/zylos-risco-comando/src/disfarces_tests.rs` |
| 54.1 | Scanner de repositório hostil antes de abrir repo de terceiros | `crates/zylos-repo-armadilha/src/lib.rs` |
| 54.2 | Guarda pre-push contra vazamento | `zylos-cli prs pre-push` |
| 54.3 | Recibo de saída gravado ANTES de cada envio | `crates/zylos-egress/src/recibo.rs` |
| 90.2 | Exceção de recibo por função, com motivo | `xtask/src/saidas.rs` e `crates/zylos-egress/saidas-sem-recibo.txt` |
| 54.4 | Disfarces que faltam em `zylos-risco-comando` | `crates/zylos-risco-comando/src/disfarces_54_4_tests.rs` |
| 54.5 | Identidade de processo (id de boot + hora de início + pid + linha de comando) | `zylos-daemon` `processo::Assinatura` |
| 58.2 | Contaminações no recibo | `crates/zylos-agente/src/contaminacoes.rs` |
| 58.6 | Anéis de confiança entre crates checados no CI | `xtask/src/aneis.rs` |
| 58.7 | Manifesto SHA-256 dos arquivos críticos | `xtask/src/manifesto.rs` |
| 63.9 | Dado pessoal mascarado na ida e devolvido na volta | `crates/zylos-egress/src/mascara.rs` |
| 63.10 | Número de processo sem marca só vai para modelo local | `crates/zylos-egress/src/processo.rs` |
| 89.6 | Número de processo vira marca antes do modelo de fora e volta na resposta | `crates/zylos-egress/src/anonimizar.rs` |
| 65.8 | Relatório publicado sem segredo, nem por hash | `crates/zylos-egress/src/publicar.rs` |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 34.6, 32.9, F39.2, 54.1, 54.4.

## Complemento de 2026-12-25: segredo cortado, pastas protegidas, atalhos, variáveis e programas conferidos

### Como usar (passo a passo simples)

1. Não há comando para ligar estas proteções. Elas já fazem parte do
zylos quando o gateway está rodando.
2. Para as pastas protegidas, defina a variável `ZYLOS_PASTAS_PROTEGIDAS`
com as pastas que você quer proteger. O zylos tira a impressão digital
dessas pastas antes e depois de cada ação na tela.
3. Se o resultado mostrar que algo mudou, pare e confira o que mudou antes
  de continuar.
4. Para os programas externos, o zylos confere o `git` e o Docker ou Podman
antes de cada chamada. Se a conferência falhar, o programa não roda.
5. Se um segredo aparecer cortado em pedaços na tela ou nos canais, ele
deve sair escondido. Se aparecer em claro, pare e peça ajuda.

### Comandos, variáveis e falhas

| Variável | Para que serve |
|---|---|
| `ZYLOS_PASTAS_PROTEGIDAS` | Pastas cuja impressão digital é conferida antes e depois de cada ação na tela |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Segredo cortado em pedaços aparece em claro | O segredo chegou partido e não foi escondido | Pare e peça ajuda. |
| Pasta protegida mudou sem você saber | Uma ação na tela alterou a pasta | Veja o que mudou no resultado e confira antes de seguir. |
| Leitura recusa um arquivo | O arquivo é um atalho ou o caminho mudou | Confira se o atalho é o esperado e tente de novo. |
| Programa externo não roda | O caminho ou o sha256 não conferiu | Confira se o `git` ou o Docker ou Podman é o esperado. |
| Variável perigosa aparece no programa filho | A variável não saiu do ambiente do programa filho | Confira a lista de variáveis que injetam código. |

### Limites e riscos

- O segredo cortado ao meio é escondido no fluxo de eventos e nos canais.
Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- A impressão digital das pastas protegidas tem teto de 5.000 arquivos e
de 200 MB. Pastas maiores podem não ser conferidas por inteiro.
- A leitura segura recusa atalhos, mas só o último pedaço do caminho é
protegido. As pastas do meio são conferidas por quem resolve o caminho.
- Os programas externos são conferidos por caminho e sha256. Na primeira
chamada, o zylos guarda onde o programa está e o sha256 dele.
- As variáveis que injetam código saem do ambiente dos programas filhos:
MCP, ganchos, LSP e programador.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 72.3 | Segredo cortado ao meio também é escondido no fluxo e nos canais | `crates/zylos-egress/src/redator_fluxo.rs` e `apps/zylos-gateway/src/filtro_eventos.rs` |
| 72.8 | Pastas protegidas com impressão digital antes e depois de cada ação na tela | `crates/zylos-ferramentas/src/pastas_protegidas.rs` |
| 72.11 | Abrir arquivo sem cair em atalho trocado, com teto e conferência de identidade | `crates/zylos-egress/src/abrir_seguro.rs` |
| 72.12 | Variáveis perigosas barradas ao iniciar programas filhos | `crates/zylos-egress/src/ambiente_filho.rs` |
| 72.13 | Programas externos conferidos por caminho e sha256 antes de cada chamada | `crates/zylos-egress/src/programa_fixo.rs` |

## Complemento de 2026-12-26: modelo de ameaças e revisão de segurança dirigida

### Como usar (passo a passo simples)

1. Leia `SECURITY.md` e `docs/seguranca.md` antes de mudar uma defesa.
2. Confira o código citado nos dois documentos. Se o código mudou, o documento também muda.
3. Antes de abrir um repositório de terceiros, siga a seção 2.1 do runbook.
4. Antes de enviar um push, siga a seção 2.2 do runbook.
5. Quando o agente pedir aprovação, siga a seção 2.3 do runbook.
6. Quando o resultado vier embrulhado, siga a seção 2.4 do runbook.
7. Quando um número de processo for recusado, siga a seção 2.5 do runbook.

### O que fazer se algo falhar

Se um bot criar arquivo fora da pasta dele, ou se um endereço completo aparecer no registro, isso é defeito.
Pare o bot, guarde o número da execução e siga "Reportar uma falha", no fim de `docs/seguranca.md`.

### Limites e riscos

- O navegador confere só o endereço final.
- O item 26.4 está 🟡: revisão dirigida de 7 áreas feita, mas ainda sem prova em uso real.
- O aceite do 26.4 é a junção quebrada recusada no Windows real.
- O item 26.1 foi conferido com o código na base 06304b3d.
- As três falhas de isolamento anotadas em 01/12 já estavam fechadas no código.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 26.1 | Modelo de ameaças atualizado | `SECURITY.md` e `docs/seguranca.md` |
| 26.4 | Revisão de segurança dirigida | `crates/zylos-ferramentas/src/arquivos.rs`, `crates/zylos-agent-shield/src/network_egress.rs` e `apps/zylos-desktop/src-tauri/src/lib.rs` |

## Complemento de 2026-12-30: foto sem senha, destino do caminho e comandos de disco (96.2, 96.4 e 96.5)

### Como usar (passo a passo simples)

Não há nada para ligar. As três proteções valem para todos os bots.

1. **Foto de página.** Antes da foto, o zylos lê o texto e os campos visíveis. Com senha ou chave à vista, a foto não é tirada. Página de login vazia pode ser fotografada.
2. **Leitura de arquivo.** O zylos confere no disco aonde o caminho leva de verdade. Se o destino for arquivo de senha, a leitura deixa de ser livre e passa pela aprovação normal.
3. **Comando de disco.** Apagar ou formatar disco, partição ou ponto de restauração é sempre perigoso. Consultar disco continua livre.

### Falhas e consertos

| O que você vê | O que é | O que fazer |
|---|---|---|
| "a foto não foi tirada" numa página sem senha | Um texto parecido com chave está à vista | Feche ou esconda esse trecho e peça de novo |
| Um comando de disco pede aprovação | É o esperado | Aprove só se foi você quem pediu |

### Limites e riscos

- A foto é recusada inteira. O zylos não borra o trecho.
- Chave ou senha lida numa página pelo navegador aparece como valor escondido no registro da execução e na resposta. Para usá-la, copie da própria página.
- Os comandos de disco foram só classificados nos testes, nunca executados.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 96.2 | Página com senha ou chave não vira foto, e o valor não fica no registro | `crates/zylos-ferramentas/src/navegador/segredo_na_tela.rs` e `crates/zylos-agente/src/valores_secretos.rs` |
| 96.4 | Leitura olha o destino real; mais formatos de chave | `crates/zylos-agente/src/leitura_real.rs` e `crates/zylos-egress/src/varredura.rs` |
| 96.5 | Comandos que destroem disco | `crates/zylos-risco-comando/src/disco.rs` |

## Ver também

- [Runbook: o assimilador (zylos-assimilator)](rb-zylos-assimilador.md)
- [Runbook: checagens automáticas do CI pelo `cargo xtask`](rb-zylos-checagens-ci.md)
- [Runbook: controle do mouse, teclado e tela do PC (zylos)](rb-zylos-controle-computador.md)
- [RB-zylos-egress: Runbook Operacional](rb-zylos-egress.md)
- [Runbook: pontes para programas sem API (`crates/zylos-ponte` e `crates/zylos-bancos-locais`, F73)](rb-zylos-ponte.md)
- [Runbook: prazos, DJEN, processos, autos, sigilo, prescrição (zylos)](rb-zylos-prazos-e-processos.md)
- [Runbook: raspagem, rastreio, pesquisa na web, pesquisa profunda (zylos)](rb-zylos-rastreador.md)
- [Runbook: conferência visual de telas e do que foi entregue (zylos)](rb-zylos-verificacao-visual.md)
