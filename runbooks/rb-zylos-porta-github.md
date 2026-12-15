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
