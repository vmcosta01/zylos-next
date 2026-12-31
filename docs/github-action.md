# zylos no GitHub Actions

A Action fica em `integracoes/github-action` e serve a qualquer repositório. Ela liga o zylos
dentro do próprio GitHub, sem servidor e sem webhook, e atende dois casos:

- **alguém escreve `@zylos` numa issue ou num PR**: o zylos responde num comentário que mostra o
  andamento e, se você deixar, envia a mudança;
- **o CI fica vermelho num PR**: ele comenta a causa provável e, se você deixar, envia a correção
  ao ramo do PR.

Só quem pode escrever no repositório é atendido. O zylos não roda os testes: quem confere a
correção é o CI.

## Como ligar

1. Em **Settings › Secrets and variables › Actions**, crie o segredo `ZYLOS_CHAVE` com a chave do
   provedor do modelo.
2. Na pasta de workflows do seu repositório, crie o arquivo `zylos.yml` com o exemplo abaixo e ponha o nome do seu CI em
   `workflows`.
3. Escreva `@zylos explique este PR` num comentário.

```yaml
name: zylos

on:
  issues:
    types: [opened]
  issue_comment:
    types: [created]
  pull_request_review_comment:
    types: [created]
  workflow_run:
    workflows: ["CI"]
    types: [completed]

permissions:
  contents: write
  issues: write
  pull-requests: write
  actions: read
  checks: read
  statuses: read

concurrency:
  group: zylos-${{ github.event.issue.number || github.event.pull_request.number || github.event.workflow_run.head_branch }}
  cancel-in-progress: false

jobs:
  atender:
    if: >-
      contains(github.event.comment.body || github.event.issue.body, '@zylos') ||
      (github.event_name == 'workflow_run' &&
       contains(fromJSON('["failure", "timed_out"]'), github.event.workflow_run.conclusion))
    runs-on: ubuntu-latest
    timeout-minutes: 30
    steps:
      - uses: actions/checkout@v5
        with:
          persist-credentials: false
      - id: zylos
        uses: vmcosta01/zylos-next/integracoes/github-action@master
        with:
          provedor: anthropic
          modelo: claude-sonnet-5-6
          chave: ${{ secrets.ZYLOS_CHAVE }}
          corrigir: "sim"
      - run: echo "$RESULTADO"
        env:
          RESULTADO: ${{ steps.zylos.outputs.json }}
```

O `persist-credentials: false` é obrigatório: sem ele o checkout guarda o token do GitHub numa
pasta que o bot lê, e a Action se recusa a continuar. Em produção, troque `@master` pelo commit
que você conferiu.

## Entradas

| Entrada | Padrão | Para que serve |
|---|---|---|
| `provedor` | obrigatória | `anthropic`, `openai`, `openrouter`, `groq`, `mistral`, `gemini`, `together` ou `proprio` |
| `endereco` | vazio | Só com `provedor: proprio`: o endereço de uma API compatível com a da OpenAI |
| `chave` | obrigatória | A chave do provedor, vinda de um segredo |
| `modelo` | obrigatória | O nome do modelo, como o provedor o chama |
| `corrigir` | `nao` | `sim` deixa o zylos mudar arquivos e enviar, tanto a pedido quanto no CI vermelho |
| `gatilho` | `@zylos` | A palavra que chama o zylos; mude também no `if` do exemplo |
| `bot` e `pasta-bots` | vazio | Usam um bot seu, da pasta `pasta-bots/bot` do repositório, no lugar do que vem pronto |
| `max-usd`, `max-passos`, `max-segundos` | `1`, `40`, `900` | Os tetos de cada pedido |
| `versao` | a mais nova | A tag do zylos a baixar; a soma SHA-256 do release é conferida |
| `binarios` | vazio | Uma pasta com `zylos-gateway` e `zylos-cli` prontos, fora do checkout |
| `token` | o do workflow | Quem comenta e envia |

## Saídas

`resultado` (`ignorado`, `respondido`, `corrigido`, `diagnosticado` ou `falhou`), `resposta`,
`commit`, `gasto_usd` e `json`, com os quatro juntos.

## O que ele nunca faz

- **Mudar `.github/` ou `.zylos/`**, enviar algo que pareça um segredo ou forçar o envio.
- **Mexer em PR de fork**: responde pelo diff, sem trazer o código para o disco.
- **Corrigir a própria correção**: se o CI continua vermelho depois dela, ele só explica.
- **Entregar o token do GitHub ao bot**: quem envia é o comando `zylos-cli github atender`, e ele
  desiste se a pasta `.git` mudou durante o trabalho do bot.

O bot que vem pronto só lê e edita arquivos do checkout. Se você usar um bot seu (`bot` e
`pasta-bots`), não dê a ele ferramentas de terminal ou de código: um programa que ele rodasse
alcançaria a chave e o token na memória do job.

## O que costuma confundir

- **O CI não roda sozinho depois da correção.** O GitHub não dispara workflows por envios feitos
  com o token do próprio workflow. Para disparar, passe em `token` o de um GitHub App ou um token
  pessoal restrito a este repositório.
- **"o PR não foi aberto"** num pedido feito em issue: ligue, em Settings › Actions › General,
  *Allow GitHub Actions to create and approve pull requests*. A mudança já está no ramo
  `zylos/issue-N`.
- **"esta versão do zylos ainda não tem o modo GitHub"**: o release baixado é anterior a este
  recurso. Use um mais novo ou a entrada `binarios`.
- A Action só roda em Linux x86_64.

O teste `apps/zylos-cli/tests/github_acao.rs` roda os mesmos scripts com o GitHub e o modelo
falsos.
