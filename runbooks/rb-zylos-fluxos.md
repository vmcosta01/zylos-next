# Runbook: fluxos, gatilhos, rotinas, etapas com contrato, execução em leque (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-fluxos`, `crates/zylos-grafo`, `crates/zylos-agente`, `apps/zylos-gateway`, `apps/zylos-cli`

## 1. O que é

Fluxos são trabalhos feitos por blocos ligados entre si. O editor visual guarda o fluxo em texto versionável, e o gateway executa os blocos na ordem das ligações. Um fluxo pode ser agendado, chamado por outro fluxo, importado de um arquivo do langflow ou rodado como API.

Gatilhos são regras em `.zylos/gatilhos.toml`. Elas dizem que bot roda, com que pedido, quando um arquivo muda, quando um evento do GitHub chega, quando o relógio marca um horário, quando um webhook chega, quando um processo termina ou escreve, ou quando um bot termina. Rotinas por demonstração gravam o que a pessoa faz no navegador e viram uma skill que o zylos repete sozinho.

Grafos são fluxos com estado comum. Nós leem e escrevem o mesmo estado, e um checkpoint é gravado depois de cada superpasso. Isso permite voltar a um checkpoint antigo, editar o estado e seguir dali num ramo novo. Etapas com contrato usam um `CONTEXT.md` curto para dizer o que entra, o que não carregar, o que fazer e o que sai. A execução em leque divide um trabalho grande entre subagentes que rodam ao mesmo tempo.

## 2. Nível Júnior: passo a passo

### Fluxo visual

1. Abra o cockpit web e vá à tela de fluxos.
2. Monte o fluxo com blocos e ligações. Use blocos de entrada, agente, ferramenta, condição e saída.
3. Salve o fluxo. O zylos guarda uma versão nova a cada gravação.
4. Rode o fluxo. Se algo falhar, pare e peça ajuda. Não mude o fluxo no meio da execução.

### Gatilho por arquivo

1. Em Preferências, abra **Gatilhos** e clique em **Novo gatilho** na pasta do projeto.
2. Escolha "Quando um arquivo mudar", os arquivos, o bot e o pedido, e salve.
3. Mude um arquivo que combine com a regra. O bot recebe o pedido com o nome do arquivo em menos de 2 segundos.
4. Se o bot não rodar, veja no cartão a hora da última vez e o aviso amarelo, se houver, e peça ajuda.

A tela grava em `.zylos/gatilhos.toml`, na pasta do projeto. Quem preferir pode editar esse arquivo à mão: os comentários dele são mantidos pela tela.

### Gatilho do GitHub

1. Em Preferências › Gatilhos, abra **Ligar o GitHub** e siga os quatro passos com o segredo que aparece ali.
2. Crie um gatilho "Quando algo acontecer no GitHub".
3. Se o GitHub mostrar `401` na entrega, o segredo está diferente. Copie-o de novo da tela.

### Rotina por demonstração

1. Rode `zylos-cli rotina gravar <NOME> <URL>`.
2. Faça o fluxo no navegador que abre.
3. Aperte Enter no terminal. A skill fica salva sem senhas.
4. Para repetir, rode `zylos-cli rotina repetir <NOME>`.
5. Se a repetição falhar, pare e peça ajuda. Não digite senhas de novo no terminal.

### Objetivo com condição

1. No chat, digite `/objetivo` seguido da condição. Exemplo: `/objetivo todos os testes de zylos-agente passam`.
2. O agente trabalha até a condição ser cumprida.
3. Se a execução terminar como falha, leia o motivo e peça ajuda. Não rode o comando de novo sem ler o motivo.

### Itens com código pronto, mas sem prova em uso real

Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. São: 34.12, 35.9, 47.2, 47.3, 59.6.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli rotina gravar <NOME> <URL>` | Abre o navegador, grava o que você fizer e salva como skill |
| `zylos-cli rotina repetir <NOME>` | Repete uma rotina gravada, sem ninguém |
| `zylos-cli rotina conector <ROTINA> <CONECTOR>` | Chama um conector gravado com a rotina, sem navegador |
| `zylos-cli rotina mod <ROTINA>` | Empacota os conectores aprovados da rotina como mod |
| `zylos-cli automatizar perguntas` | As 4 perguntas (0, 1 ou 2 cada) e um modelo de arquivo para responder |
| `zylos-cli automatizar mapa <ARQUIVO>` | Ordena as tarefas do arquivo por ganho e sugere a próxima skill |
| `zylos-cli lote dividir <ARQUIVO>` | Divide as tarefas do arquivo em ondas sem conflito |
| `zylos-cli task submit <SPEC_PATH>` | Envia um DAG (YAML/JSON) para `/api/v1/orchestrate` |
| `zylos-cli task status <ID>` | Estado de uma execução do agente |
| `zylos-cli task cancel <ID>` | Cancela uma execução do agente |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_FLUXOS_DIR` | Pasta dos fluxos. Padrão: `~/.zylos/fluxos` |
| `ZYLOS_GATILHOS_DIR` | Pasta dos dados dos gatilhos, onde fica o segredo |
| `ZYLOS_PASTAS_APROVADAS` | Pastas aprovadas onde o gateway lê `.zylos/gatilhos.toml` |
| `ZYLOS_SEGREDO_<NOME>` | Segredo de uma rotina, com o nome em maiúsculas, nunca no arquivo |

### Rotas de fluxos

| Rota | Para que serve |
|---|---|
| `GET /api/v1/fluxos` | Lista os fluxos |
| `POST /api/v1/fluxos` | Grava um fluxo |
| `GET /api/v1/fluxos/:id` | Mostra um fluxo |
| `PUT /api/v1/fluxos/:id` | Atualiza um fluxo |
| `DELETE /api/v1/fluxos/:id` | Apaga um fluxo |
| `GET /api/v1/fluxos/:id/versoes` | Lista as versões do fluxo |
| `POST /api/v1/fluxos/:id/executar` | Executa o fluxo. Aceita `entradas`, `esperar` e `passo_a_passo` |
| `GET /api/v1/fluxos/:id/execucoes` | Lista as execuções do fluxo |
| `GET /api/v1/fluxos/:id/execucoes/:eid` | Mostra uma execução |
| `GET /api/v1/fluxos/:id/execucoes/:eid/eventos` | Eventos da execução em tempo real (SSE) |
| `POST /api/v1/fluxos/:id/execucoes/:eid/cancelar` | Cancela a execução |
| `POST /api/v1/fluxos/:id/execucoes/:eid/continuar` | Libera um nó no passo a passo |
| `GET /api/v1/fluxos/:id/exportar?formato=toml\|json` | Exporta o fluxo |
| `POST /api/v1/fluxos/importar` | Importa um fluxo |
| `POST /api/v1/fluxos/:id/gatilho/:segredo` | Webhook do fluxo |
| `GET /api/v1/fluxos/esquemas` | Esquemas dos blocos |
| `POST /api/v1/fluxos/validar` | Valida um fluxo |
| `GET /api/v1/fluxos/ferramentas` | Ferramentas do registro como blocos prontos |
| `GET /api/v1/fluxos/:id/api` | O fluxo como API, com exemplos em curl |

### Rotas de grafos

| Rota | Para que serve |
|---|---|
| `POST /api/v1/grafos` | Cria um grafo |
| `GET /api/v1/grafos` | Lista os grafos |
| `GET /api/v1/grafos/:id` | Mostra um grafo |
| `PUT /api/v1/grafos/:id` | Atualiza um grafo |
| `DELETE /api/v1/grafos/:id` | Apaga um grafo |
| `POST /api/v1/grafos/:id/threads` | Roda uma thread em segundo plano |
| `GET /api/v1/grafos/:id/threads` | Lista as threads |
| `GET /api/v1/grafos/:id/threads/:t` | Mostra o checkpoint atual e se está rodando |
| `GET /api/v1/grafos/:id/threads/:t/eventos` | Eventos da thread em tempo real (SSE) |
| `POST /api/v1/grafos/:id/threads/:t/cancelar` | Cancela a thread |
| `GET /api/v1/grafos/:id/threads/:t/historico` | Checkpoints, do mais novo ao mais antigo |
| `POST /api/v1/grafos/:id/threads/:t/estado` | Edita o estado e cria um checkpoint filho |
| `POST /api/v1/grafos/:id/threads/:t/retomar` | Segue do mais recente ou de um checkpoint antigo |
| `GET /api/v1/grafos-memoria` | Memória de longo prazo, com busca por consulta |
| `PUT /api/v1/grafos-memoria` | Grava um item na memória de longo prazo |
| `DELETE /api/v1/grafos-memoria` | Apaga um item da memória de longo prazo |

### Rotas de gatilhos

| Rota | Para que serve |
|---|---|
| `GET /api/v1/gatilhos` | Lista os gatilhos de cada pasta, com a próxima hora, a última vez e os segredos |
| `PUT /api/v1/gatilhos` | Cria ou muda um gatilho; `409` se o arquivo mudou desde a leitura |
| `DELETE /api/v1/gatilhos` | Apaga um gatilho |
| `POST /api/v1/gatilhos/webhook/:id/:segredo` | Webhook de um gatilho |
| `POST /api/v1/gatilhos/github` | Evento do GitHub; sem a assinatura certa em `X-Hub-Signature-256`, `401` |

### Rotas de orquestração

| Rota | Para que serve |
|---|---|
| `POST /api/v1/orchestrate` | Roda um DAG com nós `agente`, `ferramenta` e `condicao` |

### Ferramentas

| Ferramenta | Para que serve |
|---|---|
| `agente.delegar` | Abre um subagente de dentro de `programa.executar` |
| `programa.executar` | Roda um programa que pode delegar |
| `programa.salvar` | Salva um programa para repetir o fluxo |
| `testes.rodar` | Roda os testes depois de mudar arquivos |
| `arquivos.escrever` | Escreve um arquivo |
| `arquivos.editar` | Edita um arquivo |
| `arquivos.editar_varios` | Edita vários arquivos |
| `arquivos.ler` | Lê um arquivo |
| `web.buscar` | Busca na web |
| `web.ler` | Lê uma página da web |
| `documentos.buscar` | Busca em documentos |
| `matematica.calcular` | Calcula uma expressão |
| `relogio.agora` | Dá a hora atual |
| `processo.ler` | Lê a saída de um processo em segundo plano |
| `processo.parar` | Para um processo em segundo plano |
| `processo.listar` | Lista os processos em segundo plano |
| `memoria.lembrar` | Grava uma lembrança |
| `git.commit` | Faz um commit |
| `codigo.executar` | Roda código |
| `codigo.executar_wasm` | Roda código WebAssembly |
| `codigo.executar_wsl` | Roda código no WSL |
| `skills.copiar` | Copia uma skill |
| `contexto.recuperar` | Traz o resto de um resultado compactado |
| `soar.revogar_segredo` | Revoga um segredo |
| `web.rastrear` | Rastreia um site |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O gatilho de arquivo não dispara | A pasta não está em `ZYLOS_PASTAS_APROVADAS` | Adicione a pasta e rode de novo |
| O gatilho de arquivo dispara uma vez só | A pasta vigiada foi apagada e a vigia morreu | Recrie a pasta; o gateway cria outra vigia |
| O gatilho de arquivo dispara várias vezes | O sistema não deixou vigiar e voltou à varredura | Veja o aviso em `problemas` no cockpit |
| O webhook não acorda o bot | O segredo está errado | Confira o segredo em `GET /api/v1/gatilhos` |
| O bot acorda duas vezes no mesmo evento | O gatilho disparou mais de uma vez | Espere o próximo evento e confira se o bot rodou duas vezes |
| O fluxo importado do langflow perdeu blocos | O componente não tem equivalente no zylos | Veja o aviso do importador e complete o bloco à mão |
| O fluxo importado roda sem ajuste, mas um bot não existe | O importador cria os bots `lf-*` com `provedor = "padrao"` | Confira se o provedor padrão está configurado |
| A etapa seguinte não segue | O portão leu `fail` no `check.md` | Corrija a etapa e rode de novo |
| A etapa seguinte segue mesmo com erro | O `check.md` é velho | Apague o `check.md` e rode de novo |
| A saída da etapa foi apagada | A saída foi regravada por cima da edição da pessoa | Confira o hash em `.zylos/saidas.sha256` |
| O agente encerra sem testar | A regra de verificação não está ligada no bot | Confira `testar = true` no `bot.toml` |
| O agente encerra com `sem_verificacao` | Três avisos sem rodar `testes.rodar` depois da última mudança | Rode `testes.rodar` e tente de novo |
| O agente encerra com `objetivo_nao_cumprido` | Doze voltas sem cumprir a condição | Reescreva a condição e rode de novo |
| O agente encerra com `objetivo_impossivel` | O avaliador provou que a condição é impossível | Leia o motivo e ajuste a condição |
| O subagente não aparece no pai | O subagente não concluiu | Use `Promise.allSettled` no programa |
| O subagente roda, mas o pai não vê o custo | O custo entra no pai num passo filho do programa | Confira o rastro da execução do pai |
| O subagente isolado não roda | A pasta do pai não é a raiz de um repositório git com ao menos um commit | Faça um commit na pasta do pai e rode de novo |
| O lote roda tarefas que se cruzam | O divisor previu arquivos diferentes dos reais | Rode `zylos-cli lote dividir <ARQUIVO>` de novo e confira as ondas |
| O grafo não avança | Um nó não devolveu atualização | Confira o nó e rode de novo |
| O grafo perdeu o estado | A thread caiu antes do checkpoint | Retome de `GET /api/v1/grafos/:id/threads/:t/historico` |
| O grafo roda mais de uma vez | A thread foi retomada de um checkpoint antigo | Use `POST /api/v1/grafos/:id/threads/:t/retomar` com o checkpoint certo |
| O fluxo de rotina não repete | O segredo não está em `ZYLOS_SEGREDO_<NOME>` | Defina a variável e rode de novo |
| O conector não roda sem navegador | O conector não foi aprovado | Rode `zylos-cli rotina conector <ROTINA> <CONECTOR> --verificar` e depois `--aprovar QUEM` |

## 4. Nível Sênior: decisões, limites e riscos

Fluxos visuais são guardados em `ZYLOS_FLUXOS_DIR`, com uma pasta por fluxo e um arquivo por versão. O limite de execuções guardadas é 200. O segredo do webhook fica em `<id>/segredo`, fora do repositório.

Grafos rodam em superpassos. Os nós ativos rodam ao mesmo tempo sobre o mesmo estado, e as atualizações são juntadas pelos redutores. O limite de passos é 200. Um grafo pode ser subgrafo de outro. O time-travel cria um ramo novo sem apagar o antigo.

Gatilhos disparam no máximo uma vez por evento. O intervalo de varredura é 5 segundos, e a pausa mínima entre disparos é 30 segundos. O limite de arquivos vigiados é 20.000. Tudo que vem de fora entra no pedido embrulhado em `<dado>`, para não virar instrução.

A execução em leque abre até 50 subagentes por programa, com no máximo 4 ao mesmo tempo. Cada filha recebe no máximo um quarto do orçamento que sobrava no pai. O custo de cada filha entra no pai. Com `isolar: true`, cada subagente trabalha num repositório git separado, em `.zylos/worktrees/<nome>`, numa branch `zylos/<nome>`. O limite de worktrees é 2000.

O contrato de etapa tem teto padrão de 8.000 tokens. Ao estourar, a ação é `avisar` ou `bloquear`. A saída de cada etapa é gravada em `output/` e só é regravada se ainda for a do zylos, pelo hash em `.zylos/saidas.sha256`.

O portão lê `check.md` na pasta do fluxo. A primeira linha é `pass` ou `fail: motivo`. O portão recusa checagem velha.

O avaliador do objetivo roda no modelo barato do bot, ou no principal quando não há. Se ele cair ou responder algo ilegível, conta como `falta`. O limite de voltas é 12.

A verificação antes de encerrar roda depois dos ganchos de `fim_turno` e antes do juiz de objetivo. O limite de avisos é 3. O limite de arquivos editados é 200. O limite de varredura é 20.000.

O vigia de arquivos usa uma janela fixa de 75 ms. Criar e apagar o mesmo arquivo dentro da janela se anulam. Apagar e criar de novo vira "alterado". Apagar uma pasta engole os avisos dos arquivos de dentro.

O roteador de fluxos decide pela primeira palavra, depois pelas palavras da mensagem, depois pelo tipo dos anexos. O padrão é ideia. Execução escolhida por palavra pede confirmação.

O divisor de lote prevê arquivos por arquivos e símbolos citados, com raio de impacto de profundidade 2 e limite de 300. Tarefa sem previsão roda sozinha no fim.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 25.1b | langflow: blocos automáticos do registro, passo a passo, playground, fluxo como API; importar 10 fluxos e rodar 8 | `crates/zylos-fluxos/src/langflow.rs` |
| 25.1c | langgraph: API de grafo explícita, time-travel na UI, store de longo prazo, streaming de estado; 5 exemplos oficiais | `crates/zylos-grafo` |
| 34.12 | Gatilhos por evento em `.zylos/gatilhos.toml` (arquivo, GitHub, horário, webhook com safe wrap, bot terminou) | `zylos-fluxos/src/gatilhos.rs` |
| 32.7 | Bot agenda a si mesmo e acorda com o contexto (`projeto.acordar_em`) | `crates/zylos-evolucao/src/pesquisador.rs` |
| 35.9 | Rotina por demonstração: gravar o fluxo no navegador (segredos mascarados) e virar skill | `apps/zylos-cli/src/rotina.rs` |
| 37.8 | `/objetivo` com condição de término e avaliador (`cumprida`/`falta`/`impossivel`, 12 voltas) | `crates/zylos-agente/src/condicao.rs` |
| 37.15 | Fluxos em leque que se repetem: `zylos.agente.delegar` de dentro de `programa.executar` (até 4 ao mesmo tempo, 50 por programa, orçamento do pai repartido, custo de cada filha no pai; salvo com `programa.salvar` para repetir) e `agente.delegar {isolar: true}` com `git worktree` própria por subagente (branch `zylos/<nome>`, commit no fim, apagada se nada mudou) | `crates/zylos-agente/src/worktree.rs` |
| F40.3 | Hooks pré-parada determinísticos sobre o mecanismo do 37.3 (bloquear `finish` com diff vazio; compilar+testar) | `crates/zylos-agente/src/pre_parada.rs` |
| 45.1 | Contrato de etapa `CONTEXT.md` (entradas com caminho exato, processo, saídas, checagem) | `crates/zylos-agente/src/contrato.rs` |
| 45.2 | "Não carregue isto": exclusões do contrato aplicadas pelo carregador, não só pelo prompt | `crates/zylos-agente/src/ganchos.rs` |
| 45.3 | Bloco "portão" em `zylos-fluxos`: a etapa grava `check.md` com primeira linha `pass` ou `fail: motivo` | `crates/zylos-fluxos/src/portao.rs` |
| 45.4 | Saída de cada etapa gravada como arquivo editável em `output/`; a etapa seguinte lê a edição | `apps/zylos-gateway/src/orchestrate_api.rs` |
| 45.8 | Teto de contexto por etapa declarado no contrato (~8 mil tokens); estouro registrado | `crates/zylos-agente/src/contrato.rs` |
| 47.2 | Mapa do que automatizar: rubrica de 4 perguntas (repete? tem regra? é digital?...) | `crates/zylos-skills/src/automatizar.rs` |
| 47.3 | Divisor de lote sem conflito: antes de rodar N tarefas em paralelo (projeto F31) | `crates/zylos-grafo-codigo/src/lote.rs` |
| 49.2 | Agenda com fuso horário (`zylos-fluxos` agenda e gatilhos deixam `NaiveDateTime`) | `crates/zylos-fluxos/src/gatilhos.rs` |
| 50.11 | Roteador de fluxos (ideia, rascunho, revisão, execução); texto dentro de documento não vira comando | `crates/zylos-agente/src/rota_fluxo.rs` |
| 59.6 | Vigia de arquivos para os gatilhos (34.12): crate `notify`, janela fixa de 75 ms | `crates/zylos-fluxos/src/vigia.rs` |
| 60.11 | Fluxos: chamar outro fluxo, encaixes e condição bem explicada. Um fluxo pode chamar outro | `crates/zylos-fluxos/src/lib.rs` |
| 78.13 | Acordar o bot quando um comando demorado avisa: dois gatilhos novos em `crates/zylos-fluxos/src/gatilhos.rs` | `crates/zylos-fluxos/src/gatilhos.rs` |

## Complemento de 2026-12-25: reaproveitar etapas de um fluxo com segurança

Este complemento explica como o zylos decide se uma etapa já feita pode ser
reusada. A ideia é simples: só reaproveita quando nada do que alimenta a
etapa mudou. Se algo mudou, a etapa roda de novo.

### Como usar (passo a passo simples)

1. Monte o fluxo no cockpit web, na tela de fluxos, com blocos e ligações.
2. Salve o fluxo. O zylos guarda uma versão nova a cada gravação.
3. Rode o fluxo com `POST /api/v1/fluxos/:id/executar`.
4. Para rodar de novo sem mudar nada, use o mesmo comando. As etapas que
  não mudaram são reaproveitadas.
5. Se mudar só uma etapa, só ela e as etapas que dependem dela rodam de
  novo. As etapas independentes ficam como estavam.
6. Se mudar a entrada de uma etapa, as etapas que dependem dessa entrada
  também rodam de novo.
7. Se algo falhar, pare e peça ajuda. Não mude o fluxo no meio da execução.

### Comandos, variáveis e falhas

| Comando ou rota | Para que serve |
|---|---|
| `POST /api/v1/fluxos/:id/executar` | Executa o fluxo. Aceita `entradas`, `esperar` e `passo_a_passo` |
| `POST /api/v1/orchestrate` | Roda um DAG com nós `agente`, `ferramenta` e `condicao` |
| `zylos-cli task submit <SPEC_PATH>` | Envia um DAG (YAML/JSON) para `/api/v1/orchestrate` |
| `zylos-cli task status <ID>` | Estado de uma execução do agente |
| `zylos-cli task cancel <ID>` | Cancela uma execução do agente |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A etapa rodou de novo sem motivo | A entrada da etapa mudou | Confira a entrada e rode de novo |
| Uma etapa não rodou de novo | A entrada da etapa não mudou | Deixe o zylos reaproveitar a saída |
| Uma etapa rodou junto com outras | As etapas não dependem umas das outras | Deixe rodar em paralelo |
| A etapa seguinte viu outra saída | A etapa não marcou a saída autoritativa | Confira a saída marcada no nó |

### Limites e riscos

- O reuso depende da entrada de verdade da etapa, não do nome dela.
- Entradas diferentes não se confundem, mesmo com o mesmo nome.
- Só a saída marcada como autoritativa vai para quem vem depois.
- O estado de cada nó fica em três classes, e a invalidação segue a
 descendência: mudar uma etapa só refaz quem depende dela.
- Nós sem dependência entre si rodam em paralelo.
- Os itens 71.35, 71.36, 71.37, 71.38 e 71.40 têm código pronto, mas ainda sem prova em uso
 real. A prova pedida é rodar com modelo real no PC, com a chave do item ligada.
- O reuso liga com `reuse: true` na raiz do YAML mandado por `zylos-cli task submit`. Não há
 comando para forçar o reuso de uma etapa.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 71.35 | Identidade de execução do nó, calculada pelas entradas de verdade | `apps/zylos-gateway/src/linhagem_nos.rs` |
| 71.36 | Saída canônica por nó: marca qual artefato é o autoritativo | `crates/zylos-empresa/src/projeto.rs` |
| 71.37 | Estado local do nó em três classes | `apps/zylos-gateway/src/linhagem_nos.rs` |
| 71.38 | Invalidação por descendência e ramos em paralelo | `apps/zylos-gateway/src/orchestrate_api.rs` |
| 71.40 | Dependência por entrada real, não por nome | `apps/zylos-gateway/src/linhagem_nos.rs` |
| 71.41 | Regra de uso do material do paper, registrada em `DECISIONS.md` | `DECISIONS.md` |

## Ver também

- [POP — Fluxo ou rotina falhou (Procedimento Operacional Padrão)](../playbooks/pop-fluxo-falhou.md)
- [Runbook: projetos com coordenador (zylos)](rb-zylos-projetos.md)
- [Runbook — zylos-gateway](zylos-gateway.md)
