# Runbook: checagens automáticas do CI pelo `cargo xtask`

Data: 2026-12-15. Mantido para o zylos-next, sistema pessoal de uma pessoa que não programa, rodando no PC Windows dela. Este runbook explica cada checagem automática que o `cargo xtask` faz no CI: o que ela confere, por que pode ficar vermelha e o comando exato para corrigir.

## Visão Geral

O CI roda `cargo test --workspace`. Dentro dele, os testes do próprio `xtask` (`cargo test -p xtask`) executam duas checagens que pegam problema antes de qualquer pessoa olhar: links quebrados (`links`) e deriva entre documento e código (`deriva`). Outras checagens (`olhar`, `aneis`, `manifesto`) rodam como comandos do `cargo xtask` nos workflows do repositório (`.github/workflows/`, por exemplo `ci.yml` e `revisao.yml`).

Quando uma checagem fica vermelha, o próprio comando imprime na tela o que está errado e, em quase todos os casos, o comando exato para arrumar. O procedimento abaixo diz o que fazer em cada situação, na ordem.

## Nível Senior

As decisões por trás das checagens:

- **olhar (F58.3)**: todo arquivo de superfície mudado num PR precisa estar explicado, em linguagem simples, no bloco de pontos para olhar do corpo do PR. O corpo do PR é lido de um arquivo (o CI grava o texto lá, nunca é interpolado no shell) e a conferência vive em `zylos_prs::olhar::conferir`.
- **aneis (F58.6)**: os crates do anel 0 (sandbox, aprovação, escudo, risco de comando, egress, armadilhas de repositório) guardam o resto do sistema. O comando anda pelo grafo de dependências a partir de `cargo metadata --locked` e barra: crate do workspace fora do anel e fora da lista aceita, dependência vinda de git, proc-macro ou `build.rs` novo fora da lista aceita.
- **manifesto (F58.7)**: arquivos críticos (`Cargo.lock`, workflows, `deny.toml`, `quarentena.toml`, `aneis.toml`, `AGENTS.md`, `CODEOWNERS`, guardas de autoproteção dos ganchos) têm SHA-256 num manifesto. Mudança sem atualizar o manifesto fica visível no diff. Workflow com job `self-hosted` só pode usar ação do GitHub presa por SHA de 40 dígitos.
- **deriva (F33, 33.16)**: documento que cita arquivo, pacote, binário, comando do xtask ou referência que não existe é erro de deriva. A catraca compara contra a linha de base `docs/deriva/base.txt`: só deriva NOVA deixa o CI vermelho. A lista de base só diminui.
- **links**: link relativo quebrado em qualquer `.md` do repositório. Blocos de código e links externos ficam de fora.

Trade-off aceito: a base de deriva e as listas aceitas de `aneis.toml` podem ser regravadas de propósito (`--base`), então a responsabilidade de não "aceitar tudo" é de quem roda o comando, não da ferramenta.

## Nível Pleno

Comandos e variáveis relevantes (todos existem no código):

| Comando | O que faz |
| --- | --- |
| `cargo xtask --help` | lista todos os comandos do xtask |
| `cargo xtask cobertura` | confere se todo pacote de `crates/` e `apps/` tem documento de operação (exceções com motivo em `docs/deriva/sem-runbook.txt`); `--base` regrava a lista |
| `cargo xtask olhar --corpo ARQ --base REF` | confere o bloco de pontos para olhar do PR |
| `cargo xtask aneis` | confere os anéis de confiança |
| `cargo xtask aneis --base` | regrava as listas aceitas de `aneis.toml` |
| `cargo xtask manifesto` | confere o manifesto SHA-256 |
| `cargo xtask links` | confere links relativos quebrados |
| `cargo xtask indice` | regera `docs/INDICE.md` |
| `cargo xtask deriva` | catraca de deriva |
| `cargo xtask deriva --base` | regrava `docs/deriva/base.txt` |
| `cargo xtask deriva --relatorio ARQ --json ARQ` | grava relatório em markdown e JSON |
| `cargo test -p xtask` | roda links e deriva como teste |

Checklist de triagem quando o CI fica vermelho:
1. Ler a mensagem de erro do job; cada checagem imprime o motivo e o comando de correção.
2. Corrigir o documento ou o código (preferido), nunca só regravar a base.
3. Rodar `cargo test -p xtask` localmente antes de abrir o PR.
4. Conferir `cargo xtask indice` depois de criar ou mover documento.

## Nível Júnior

Cada problema vermelho e o que fazer, passo a passo. Entrada: o CI falhou. Saída esperada: `cargo test -p xtask` passando e o CI verde.

### 1. `cargo xtask olhar` vermelho

- **O que confere**: todo arquivo de superfície mudado (`git diff --name-only BASE...HEAD`) está no bloco de pontos para olhar do corpo do PR, com explicação em linguagem simples.
- **Por que fica vermelho**: arquivo mudado sem estar no bloco, ou explicação vazia demais.
- **Como corrigir**:
1. O comando imprime o modelo de bloco pronto para colar no PR.
2. Cole o modelo no corpo do PR e escreva cada linha em linguagem simples.
3. Conferir de novo: `cargo xtask olhar --corpo corpo-pr.txt --base master`.
- **Espera ver**: `olhar: ok (N arquivo(s) mudados)`.
- Gate: se não souber explicar uma mudança, não aceite o PR; pergunte ao agente zylos o que ele fez antes de aprovar.

### 2. `cargo xtask aneis` vermelho

- **O que confere**: o grafo de dependências a partir dos crates do anel 0, dependências de git, proc-macro e `build.rs` novos.
- **Por que fica vermelho**:
- um crate do workspace entrou no grafo fora da lista aceita;
- alguma dependência veio de git (erro que nem `--base` resolve);
- proc-macro ou `build.rs` novo fora da lista aceita.
- **Como corrigir**:
1. Se a dependência veio de git: trocar para versão do crates.io ou remover; `--base` NÃO resolve isso.
2. Se a mudança é de propósito (proc-macro ou `build.rs` novo aceito): rodar `cargo xtask aneis --base`.
3. Conferir de novo: `cargo xtask aneis`.
- **Espera ver**: o comando termina sem erro.
- Gate: `--base` só depois de entender por que a dependência é necessária; se tiver dúvida, parar e perguntar ao agente zylos.

### 3. `cargo xtask manifesto` vermelho

- **O que confere**: o SHA-256 dos arquivos críticos e, nos workflows com job no PC (`self-hosted`), se toda ação de fora está presa por SHA de 40 dígitos.
- **Por que fica vermelho**: arquivo crítico mudou sem o manifesto mudar junto; ou workflow novo/editado com ação solta.
- **Como corrigir**:
1. Olhar o diff do manifesto: ele mostra exatamente qual arquivo mudou.
2. Se a mudança é de propósito, atualizar o hash do arquivo no manifesto junto com a mudança no PR e explicar no bloco de pontos para olhar (F58.3).
3. Se a ação do GitHub não está presa por SHA, trocar a referência para o SHA de 40 dígitos.
- **Espera ver**: o comando termina sem erro e o diff do manifesto está explicado no PR.

### 4. `cargo xtask links` vermelho (ou teste `cargo test -p xtask` vermelho em link)

- **O que confere**: nenhum link relativo de um `.md` aponta para arquivo que não existe.
- **Por que fica vermelho**: arquivo renomeado, movido ou apagado, ou link escrito errado.
- **Como corrigir**:
1. O teste imprime o arquivo e a linha do link quebrado.
2. Arrumar o link (ou recriar o arquivo).
3. Conferir de novo: `cargo test -p xtask`.
- **Espera ver**: teste passa. Na dúvida sobre o caminho, citar o arquivo em crases sem link.

### 5. `cargo xtask indice` (não fica vermelho, mas precisa rodar)

- **O que confere**: `docs/INDICE.md` reflete os documentos do repositório.
- **Quando rodar**: depois de criar, mover ou renomear documento.
- **Comando**: `cargo xtask indice`.
- **Espera ver**: `docs/INDICE.md` atualizado; incluir essa mudança no PR.

### 6. `cargo xtask deriva` vermelho

- **O que confere**: documento novo ou editado não cita arquivo, pacote, binário, comando do xtask ou referência que não existe (catraca contra `docs/deriva/base.txt`).
- **Por que fica vermelho**: documento citou algo que não existe no código, ou o código mudou de nome e o documento ficou para trás.
- **Como corrigir**:
1. Ler o erro: ele mostra `documento:linha`, o tipo e a referência quebrada.
2. Corrigir o documento (preferido) ou corrigir o código (se o documento está certo).
3. Só se a deriva for de propósito: `cargo xtask deriva --base` (a lista só diminui).
4. Para relatório completo: `cargo xtask deriva --relatorio deriva.md --json deriva.json`.
5. Conferir de novo: `cargo xtask deriva`.
- **Espera ver**: `catraca ok: nenhuma deriva nova`.
- Gate: antes de rodar `--base`, tentar resolver corrigindo o documento; a base aceita apenas deriva conhecida e explicada.

### 7. Rodar tudo de uma vez, localmente

1. Entrada: mudanças prontas no PC. Comando: `cargo test -p xtask`.
2. Saída esperada: todos os testes passam (links e deriva são dois deles).
3. Se algum falhar, voltar ao passo correspondente acima.

## Referências Cruzadas

- Código: `xtask/src/olhar.rs`, `xtask/src/aneis.rs`, `xtask/src/manifesto.rs`, `xtask/src/docs.rs`, `xtask/src/deriva.rs`, `crates/zylos-prs/`, `crates/zylos-documentos/`.
- Configurações citadas: `aneis.toml`, `quarentena.toml`, `deny.toml`, `AGENTS.md`, `docs/deriva/base.txt`, `docs/INDICE.md`, `.github/workflows/ci.yml`, `.github/workflows/revisao.yml`.
- Runbook pai deste tema: [runbooks/rb-zylos-ci-release.md](rb-zylos-ci-release.md). Documentos: [runbooks/rb-zylos-documentos.md](rb-zylos-documentos.md), [runbooks/rb-zylos-prs.md](rb-zylos-prs.md).
- Playbook pai: [arquivo/operacao/playbooks/onboarding-devs.md](../arquivo/operacao/playbooks/onboarding-devs.md). POP relacionado: [playbooks/pop-prs-fila-vermelha.md](../playbooks/pop-prs-fila-vermelha.md).
- SOAR: orquestração de incidentes de CI em [playbooks/soar-workflows.md](../playbooks/soar-workflows.md).
- Runbook companion em `.runbook.yaml`: não existe ainda.
