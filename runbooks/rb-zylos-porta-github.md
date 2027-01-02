# Runbook: a porta do GitHub (rb-zylos-porta-github)

Data: 2026-12-15

## Visão Geral

A porta do GitHub faz o zylos ler issues e comentários dos seus repositórios no GitHub e responder. Quando um comentário chama o `@zylos` e foi escrito por uma pessoa autorizada, o pedido vira tarefa do coordenador do projeto e a resposta aparece só na própria issue ou PR. Texto citado ou encaminhado nunca é pedido (nada de "olha o que o outro escreveu"). Cada decisão fica registrada com o motivo.

O código vive em `apps/zylos-gateway/src/porta_github.rs`, com apoio de `crates/zylos-prs` (módulos `pedido` e `quem_pode`). A porta é chamada pelo pulso de 20 segundos do gateway (`relogio`), então não precisa de nada além do gateway rodando.

## Nível Senior

- **Decisão de arquitetura:** a porta não usa webhook. O gateway consulta o GitHub a cada `intervalo_s` (mínimo 20 segundos). Isso evita expor o PC para a internet; o preço é um atraso de até `intervalo_s` para ver um comentário novo.
- **Resposta única:** cada evento tem um id fixo (`issue:<id>` ou `comentario:<id>`) guardado em `<dados>/porta-github/estado.json`. A resposta leva um marcador escondido que é procurado no fio antes de responder, então nada é respondido duas vezes, nem depois de reiniciar o gateway.
- **Autorização:** só comentário de pessoa autorizada em `<dados>/quem-pode.toml` vira tarefa. Arquivo ausente significa que ninguém pede nada; arquivo inválido significa que a rodada não acontece (o sistema para, não dá erro barulhento).
- **Registro de decisões:** cada decisão vai com o motivo para `<dados>/porta-github/decisoes.jsonl`. Se uma linha não pôde ser gravada, ela volta na rodada seguinte — nenhum evento fica visto sem a decisão no registro.
- **Falha de rede:** respostas que não chegaram à issue são tentadas de novo a cada rodada. Não há fila de reenvio manual; o próprio gateway resolve.
- **Pasta de dados:** os arquivos da porta ficam na pasta de dados do gateway, apontada pela variável de ambiente `ZYLOS_DADOS`. Os arquivos usados são `<dados>/porta-github.toml`, `<dados>/quem-pode.toml`, `<dados>/porta-github/estado.json` e `<dados>/porta-github/decisoes.jsonl`. O caminho padrão quando `ZYLOS_DADOS` não está definida não está confirmado nos fatos — confira o valor no seu ambiente.
- **O que não existe ainda:** não há rota HTTP no gateway para ligar ou desligar a porta, nem subcomando da CLI dedicado a ela. Tudo é feito por arquivos de configuração e reinício do gateway.

## Nível Pleno

**Arquivos de configuração** (na pasta de dados definida por `ZYLOS_DADOS`):

`porta-github.toml`:

```toml
intervalo_s = 60 # mínimo 20
[[repo]]
nome = "dono/repo"
projeto = "zylos" # projeto cujo coordenador recebe as tarefas
tenant = "local" # opcional
```

`quem-pode.toml`: lista das pessoas autorizadas a pedir algo ao zylos (formato do módulo `quem_pode` em `crates/zylos-prs`).

**Variáveis de ambiente:** a porta lê as credenciais do GitHub pelo ambiente, via `zylos_ferramentas::repositorio::OpcoesGithub::do_ambiente`. Use a variável `ZYLOS_GITHUB_TOKEN` para o token de acesso e `ZYLOS_DADOS` para apontar a pasta de dados.

| Variável | Para quê |
|---|---|
| `ZYLOS_GITHUB_TOKEN` | token usado para consultar e responder no GitHub |
| `ZYLOS_DADOS` | pasta de dados onde ficam `porta-github.toml`, `quem-pode.toml`, `porta-github/estado.json` e `porta-github/decisoes.jsonl` |

**Checklist de operação:**

| Verificação | Como | Esperado |
|---|---|---|
| Gateway no ar | abrir `GET /api/v1/health` no gateway (127.0.0.1:3000) | resposta de saúde |
| Configuração presente | conferir `porta-github.toml` e `quem-pode.toml` na pasta de dados | arquivos existem e são válidos |
| Estado da porta | abrir `porta-github/estado.json` | ids dos eventos já vistos |
| Decisões registradas | abrir `porta-github/decisoes.jsonl` | uma linha JSON por decisão, com motivo |

**Problemas comuns:**

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| Comentário não vira tarefa | pessoa não está em `quem-pode.toml` | acrescentar a pessoa no arquivo |
| Rodada não acontece | `porta-github.toml` inválido | corrigir o TOML; arquivo inválido para tudo por segurança |
| Resposta não aparece na issue | rede caiu na hora de postar | nada a fazer: a rodada seguinte tenta de novo |
| Respondendo duas vezes | estado perdido | conferir `estado.json`; o marcador escondido no fio também protege |

## Nível Júnior

Passo a passo para você mesma (ou para o próprio zylos executar). Cada passo diz o que fazer, o comando e o que esperar.

### Passo 1 — Criar o arquivo de permissão

- **Entrada:** nomes de usuário do GitHub autorizados (você).
- **O que fazer:** criar o arquivo `quem-pode.toml` na pasta de dados (`%ZYLOS_DADOS%\quem-pode.toml`) com a lista de quem pode pedir algo. Sem esse arquivo, ninguém consegue pedir nada — é o comportamento seguro de fábrica.
- **Saída esperada:** arquivo existe e contém pelo menos o seu usuário do GitHub.

### Passo 2 — Criar a configuração da porta

- **Entrada:** o repositório que o zylos deve vigiar e o nome do projeto correspondente.
- **O que fazer:** criar `%ZYLOS_DADOS%\porta-github.toml` com o conteúdo do exemplo acima (seção Nível Pleno). `intervalo_s` de 60 é um bom começo. O valor de `projeto` deve ser o nome de um projeto que já existe no zylos (o mesmo que aparece nas rotas `/projetos/:nome/...` do gateway); não há comando de CLI para listar projetos — confira pelo cockpit web.
- **Saída esperada:** arquivo existe; `projeto` aponta para um projeto que existe no zylos.

### Passo 3 — Colocar o token do GitHub

- **Entrada:** token de acesso pessoal do GitHub (permissão de ler issues e comentar).
- **O que fazer:** definir a variável `ZYLOS_GITHUB_TOKEN` no ambiente antes de subir o gateway.
- **Saída esperada:** a variável está definida na sessão (verifique com `echo %ZYLOS_GITHUB_TOKEN%` no Windows ou `echo $ZYLOS_GITHUB_TOKEN` no Linux).

### Passo 4 — Reiniciar o gateway

- **Entrada:** configuração dos passos 1 a 3 no lugar.
- **O que fazer:** parar e subir o gateway com os scripts do repositório: rode `zylos-stop.sh` e depois `zylos-start.sh` (na pasta `scripts/`). O daemon também mantém o gateway vivo, então parar o serviço dele encerra o gateway com segurança.
- **Saída esperada:** o gateway volta a responder em `127.0.0.1:3000` (confira `GET /api/v1/health`). O pulso de 20 segundos passa a rodar a porta a cada `intervalo_s`.

### Passo 5 — Conferir que a porta funciona

- **Entrada:** repositório configurado.
- **O que fazer:** comente numa issue do repositório citando `@zylos` com um pedido simples, usando a conta que está em `quem-pode.toml`. Espere pelo menos `intervalo_s` mais um pouco.
- **Saída esperada:** uma tarefa nova aparece no quadro do projeto, e a resposta do zylos aparece como comentário na mesma issue (só um comentário, mesmo que espere mais tempo).

### Passo 6 — Conferir o registro de decisões

- **Entrada:** o teste do passo 5.
- **O que fazer:** abrir `%ZYLOS_DADOS%\porta-github\decisoes.jsonl`.
- **Saída esperada:** uma linha JSON por evento processado, com o motivo da decisão (aceito ou recusado).

### Passo 7 — Desligar a porta

- **Entrada:** desejo de parar a porta sem apagar nada.
- **O que fazer:** renomear ou mover o arquivo `porta-github.toml` para fora da pasta de dados e reiniciar o gateway (rode `zylos-stop.sh` e depois `zylos-start.sh`). Sem arquivo de configuração, a porta não consulta nada.
- **Saída esperada:** o zylos para de consultar o GitHub. O `estado.json` e o `decisoes.jsonl` ficam guardados para quando voltar.

### Gate de decisão

- **Quando:** entre o passo 5 e o passo 6.
- **Critério:** só siga se a resposta apareceu uma única vez na issue e o quadro do projeto tem a tarefa nova. Se não, revise os passos 1 a 4 antes de continuar.

## Referências Cruzadas

- Código da porta: `apps/zylos-gateway/src/porta_github.rs` (função `relogio`, chamada pelo pulso de 20 s do gateway).
- Autorização e pedidos: `crates/zylos-prs/src/quem_pode.rs` e `crates/zylos-prs/src/pedido.rs`.
- Credenciais GitHub no ambiente: `crates/zylos-ferramentas` (módulo `repositorio`, `OpcoesGithub::do_ambiente`).
- Scripts de reinício: `scripts/zylos-start.sh` e `scripts/zylos-stop.sh`.
- Runbook do crate de PRs: `runbooks/rb-zylos-prs.md`.
- Índice geral dos documentos: `docs/INDICE.md` (rodar `cargo xtask indice` depois de criar este runbook).
- Não há playbook pai nem workflow SOAR correspondente a esta porta até agora.

Complemento de 2026-12-25: pedidos vindos do GitHub

### Como usar (passo a passo simples)

1. Abra o arquivo `quem-pode.toml` na pasta de dados.
2. Escreva uma regra para o repositório, como no exemplo abaixo.
3. Abra o arquivo `porta-github.toml` na pasta de dados.
4. Escreva o repositório, o projeto e o intervalo, como no exemplo abaixo.
5. Defina a variável `ZYLOS_GITHUB_TOKEN` antes de subir o gateway (ela é lida ao iniciar).
6. Suba o gateway e espere o pulso de 20 segundos rodar a porta a cada `intervalo_s`.
7. Comente numa issue ou PR com `@zylos` e um pedido simples.
8. Espere pelo menos `intervalo_s` e confira a tarefa no projeto.

```toml
[[regra]]
lugar = "github:dono/repo"
pessoa = "login"
nivel = "explicito"
```

```toml
intervalo_s = 60
[[repo]]
nome = "dono/repo"
projeto = "zylos"
tenant = "local"
```

### Comandos, variáveis e falhas

| Item | O que fazer |
|---|---|
| `quem-pode.toml` | lista quem pode pedir, por lugar |
| `porta-github.toml` | lista os repositórios vigiados e o projeto de cada um |
| `ZYLOS_GITHUB_TOKEN` | token usado para consultar e responder no GitHub |
| `ZYLOS_DADOS` | pasta de dados onde ficam os arquivos da porta |
| `github.gh` | ferramenta presa ao repositório da tarefa |
| `GET /projetos/:nome/precisa-de-mim` | tela única do que precisa de você |
| `GET /projetos/:nome/eventos` | eventos ao vivo do projeto |
| `zylos-cli status` | confere o gateway e os subsistemas |
| `zylos-cli prs triagem` | mostra o que cada PR aberto precisa agora |
| `zylos-cli prs rodar` | roda uma rodada da fila de PRs |
| `zylos-cli prs sim <NUMERO>` | dá o sim para um PR entrar no master |
| `zylos-cli prs nao <NUMERO>` | retira o sim de um PR |
| `zylos-cli prs vigiar <NUMERO>` | vigia um PR já aberto, sem dar sim |
| `zylos-cli prs metricas` | tempo até o 1º comentário e tempo na fila |
| `zylos-cli soar list-playbooks` | lista os playbooks SOAR |
| `zylos-cli soar submit-event <EVENT_PATH>` | envia um evento SOAR de um arquivo |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Comentário não vira tarefa | pessoa não está em `quem-pode.toml` | acrescentar a pessoa no arquivo |
| Rodada não acontece | `porta-github.toml` inválido | corrigir o TOML |
| Resposta não aparece na issue | rede caiu na hora de postar | esperar a rodada seguinte |
| Respondendo duas vezes | estado perdido | conferir `porta-github/estado.json` |
| Pedido citado não vira tarefa | texto citado ou encaminhado | escrever o pedido no próprio texto |
| Tarefa para ao retomar | regra de quem pode pedir mudou | conferir `quem-pode.toml` |
| Triagem travada | travou na triagem | volta para a fila até 2 vezes |
| Sem saldo no modelo | modelo sem saldo | conferir o cartão de espera |

### Limites e riscos

- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- A porta não usa webhook. O gateway consulta o GitHub a cada `intervalo_s`.
- O atraso para ver um comentário novo é de até `intervalo_s`.
- Sem `quem-pode.toml`, ninguém pede nada.
- Arquivo inválido para a rodada por segurança.
- Robôs e CI nunca autorizam, mesmo listados.
- Texto citado ou encaminhado nunca é pedido.
- Imagem só vale se veio na própria mensagem.
- A ferramenta `github.gh` recusa outro repositório, caminho absoluto e `../`.
- O zylos comenta pouco e só fecha issue quando a correção chegou.
- A triagem volta para a fila até 2 vezes e depois vira "não atendido".
- Uma vaga de agente fica livre para mensagem de pessoa.
- O código não oferece um comando para ligar ou desligar a porta.
- O código não oferece um comando para listar projetos.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 34.5 | Investigador de CI vermelho e modo GitHub | `apps/zylos-gateway/src/ci_repair.rs` |
| 43.1 | Pedidos vindos do GitHub | `apps/zylos-gateway/src/porta_github.rs` |
| 43.2 | Lista de quem pode pedir, por lugar | `crates/zylos-prs/src/quem_pode.rs` |
| 43.3 | Texto citado ou encaminhado não vale como pedido | `crates/zylos-prs/src/pedido.rs` |
| 43.4 | Credenciais isoladas para o agente | `crates/zylos-ferramentas/src/gh.rs` |
| 43.5 | Modo desligado, observar ou automático | `crates/zylos-prs/src/quem_pode.rs` |
| 43.6 | Cada tarefa guarda a regra que a autorizou | `apps/zylos-gateway/src/porta_github.rs` |
| 43.7 | Uma vaga de agente sempre livre para mensagem de pessoa | `apps/zylos-gateway/src/cotas.rs` |
| 43.8 | Nota de retomada injetada na retomada | `crates/zylos-agente/src/duravel.rs` |
| 43.9 | Prazo na triagem de pedidos | `apps/zylos-gateway/src/coordenador.rs` |
| 43.10 | Motivo da parada por tarefa | `crates/zylos-empresa/src/projeto.rs` |
| 43.11 | Tela única "o que precisa de você" | `apps/zylos-cockpit/src/components/projetos_panel.rs` |
| 43.12 | Avisos agrupados por assunto | `crates/zylos-empresa/src/projeto.rs` |
| 43.13 | Detector de "sem saldo no modelo" | `crates/zylos-pensar/src/espera.rs` |
| 57.15 | O zylos comenta pouco e só fecha issue quando a correção chegou | `crates/zylos-prs/src/conversa.rs` |

## Ver também

- [Runbook: projetos com coordenador (zylos)](rb-zylos-projetos.md)
- [Runbook: respostas que as ferramentas devolvem ao bot (zylos)](rb-zylos-respostas-ferramentas.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
