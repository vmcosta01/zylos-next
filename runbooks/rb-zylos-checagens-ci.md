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
| `cargo xtask soltas` | acusa função ou constante pública que o programa não usa (F90, 90.1) |
| `cargo xtask soltas --base` | tira de `docs/deriva/pecas-soltas.txt` o que foi resolvido; nunca acrescenta |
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

### 7. `cargo xtask soltas` vermelho

A mensagem diz arquivo, linha e nome da peça pública que só aparece na própria definição, em teste ou em `examples/`.

1. Se a peça devia funcionar, ligue: chame-a no programa.
2. Se sobrou, apague.
3. Se é de propósito, escreva na linha acima dela `// peça solta: motivo`.
4. "Linha nova" em `docs/deriva/pecas-soltas.txt`: tire a linha e faça um dos três passos acima. A lista só encolhe.
5. Aviso de linha que já não é solta: rode `cargo xtask soltas --base` e envie a lista menor.

A checagem não resolve tipos. Na dúvida, o nome conta como usado: uma peça solta pode passar se outra, de mesmo nome, for chamada como método. Função usada só por outra peça solta também passa, e aparece quando a primeira sai.

### 8. Rodar tudo de uma vez, localmente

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

## Complemento de 2026-12-25: checagens do CI e do xtask

### Como usar (passo a passo simples)
1. Abra o terminal na pasta do repositório.
2. Rode `cargo test -p xtask` para conferir links e deriva.
3. Rode `cargo xtask --help` para ver todos os comandos do xtask.
4. Se um teste falhar, leia a mensagem e corrija o documento ou o código.
5. Rode `cargo xtask quarentena` para conferir dependências novas.
6. Rode `cargo xtask guardas` para conferir o catálogo de guardas.
7. Rode `cargo xtask trackrecord` para conferir o resumo do TRACKRECORD.
8. Rode `cargo xtask orcamento` para medir o gateway e o daemon.
9. Rode `cargo xtask casos --desde master` para ver os casos ao vivo afetados pelo diff.
10. Rode `cargo xtask indice` depois de criar ou mover um documento.

### Comandos, variáveis e falhas

| Comando | O que faz |
| --- | --- |
| `cargo test -p xtask` | roda links e deriva como teste |
| `cargo xtask --help` | lista todos os comandos do xtask |
| `cargo xtask guardas --rodar` | aplica cada mutação e roda os testes do crate |
| `cargo xtask guardas` | confere o catálogo de guardas |
| `cargo xtask guardas --rodar` | aplica cada mutação e roda os testes do crate |
| `cargo xtask trackrecord` | confere as tabelas do TRACKRECORD |
| `cargo xtask trackrecord --gerar` | regrava o resumo a partir das linhas |
| `cargo xtask orcamento` | mede o gateway e o daemon de fora do processo |
| `cargo xtask casos --desde master` | lista os casos ao vivo tocados pelo diff |
| `cargo xtask indice` | regera `docs/INDICE.md` |

| Variável | Onde aparece | O que faz |
| --- | --- | --- |
| `ZYLOS_EXIGIR_DOCKER=1` | job `test-docker` | falta do Docker vira falha |
| `ZYLOS_ATUALIZAR_DOCS=1` | `examples/tests/estado.rs` | regrava README e `docs/estado.md` |
| `ZYLOS_CAOS_REPETICOES` | `apps/zylos-gateway/tests/caos.rs` | repete cada cenário; padrão 2, CI usa 10 |
| `ZYLOS_TETO_CUSTO_USD` | `.github/workflows/noturno.yml` | teto de custo por execução noturna |
| `ZYLOS_BOT` | `examples/` | modelo real nos exemplos |

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| Teste de Docker pula sem mensagem | `ZYLOS_EXIGIR_DOCKER` não está ligado | ligar `ZYLOS_EXIGIR_DOCKER=1` no job `test-docker` |
| `cargo test -p zylos-exemplos --test estado` falha | README ou `docs/estado.md` diferente de `docs/estado.toml` | rodar `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-exemplos --test estado` |
| `cargo xtask trackrecord` falha | linha quebrada, status fora da lista ou resumo diferente da soma | corrigir a linha ou rodar `cargo xtask trackrecord --gerar` |
| `cargo xtask guardas` falha | trecho `antes` não existe uma vez só no arquivo | corrigir o catálogo em `guardas.toml` |
| `cargo xtask orcamento` falha | métrica passou de alvo × (1 + margem) ou não foi medida | conferir `docs/orcamentos.toml` e rodar de novo |
| `cargo xtask quarentena` falha | dependência nova com menos de 72 h sem exceção | esperar ou registrar exceção em `quarentena.toml` |

### Limites e riscos
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- O código não oferece um comando para isso: ligar ou desligar o job `test-windows` à mão.
- O código não oferece um comando para isso: rodar o job `caos` com outro número de repetições fora de `ZYLOS_CAOS_REPETICOES`.
- O orçamento noturno mede com binários de release e pode repetir a rodada se a máquina já estiver ocupada.
- A quarentena só confere o que mudou em relação ao `Cargo.lock` de base.
- A lista de base do trackrecord só encolhe; achado novo ou exceção vencida falha.

### Itens cobertos

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| 90.1 | Trava de peça que ninguém usa | `xtask/src/soltas.rs` |
| C7 | Coberto pelo catálogo de guardas do repositório | `xtask/src/guardas.rs` |
| C8 | Três guardas novas no catálogo, conferidas a cada mudança | `xtask/src/guardas.rs` |
| F39.28 | Servidor de modelo falso: os testes do gateway rodam sem GPU e em qualquer máquina | `crates/zylos-modelo-falso/src/lib.rs` |
| 13.1 | Job de CI no Windows com 7 crates e `--no-fail-fast` | `.github/workflows/ci.yml` |
| 13.2 | Testes dependentes de ambiente pulam com mensagem | `crates/zylos-sandbox/src/testes.rs` |
| 13.3 | Job Linux com Docker de verdade | `.github/workflows/ci.yml` |
| 13.4 | Pasta `examples/` que compila com 8 exemplos | `examples/` |
| 13.5 | Detector de simulação | `examples/tests/regras.rs` |
| 13.6 | README "o que funciona / o que é experimental" | `docs/estado.toml` |
| 13.7 | Testes ao vivo noturnos | `.github/workflows/noturno.yml` |
| 13.8 | Testes de caos com `kill -9` | `apps/zylos-gateway/tests/caos.rs` |
| 13.9 | `cargo deny` e auditoria de dependências | `deny.toml` |
| 13.10 | Regra "tudo em Rust" | `examples/tests/regras.rs` |
| 13.11 | Migrar `sqlx` 0.8 → 0.9 e `rusqlite` → 0.41+ | `deny.toml` |
| 19.F1 | Desktop no CI | `.github/workflows/ci.yml` |
| 19.F2 | E2E do app instalado | `apps/zylos-desktop/e2e` |
| 19.F3 | Teste de atualização | `apps/zylos-desktop/e2e` |
| 19.F4 | Teste de queda | `apps/zylos-desktop/e2e` |
| 19.F5 | Medidas | `apps/zylos-desktop/e2e` |
| 35.11 | Quarentena de dependências novas (menos de 72 h) no CI | `quarentena.toml` |
| F39.80 | Bugs da interface de linha de comando deixam de voltar em silêncio | `xtask/src/trackrecord.rs` |
| 57.16 | Teste escolhido pelo que mudou | `.github/workflows/noturno.yml` |
| 58.8 | Mutação das guardas no CI noturno | `guardas.toml` |
| 58.12 | Auditoria do unsafe | `.github/workflows/noturno.yml` |
| 59.1 | TRACKRECORD que se confere sozinho | `xtask/src/trackrecord.rs` |
| 59.2 | Orçamento de desempenho que reprova | `xtask/src/orcamento.rs` |
| 59.4 | Lints de segurança no workspace inteiro | `Cargo.toml` |
| 61.13 | Orçamento de bytes por rota no CI | `apps/zylos-gateway/tests/execucoes_api.rs` |
| 62.2 | CI que roda só o que mudou | `.github/workflows/ci.yml` |
| 62.3 | Cache e ações do CI mais seguros | `.github/workflows/*.yml` |
| 62.11 | Documentação que roda | `examples/tests/guias.rs` |

## Complemento de 2026-12-25: teste que varre o código atrás de leitura indevida

### Como usar (passo a passo simples)
1. Rode `cargo xtask leituras` no terminal.
2. Se o comando terminar sem erro, não há leitura nova fora do ponto oficial.
3. Se ele reprovar, abra o arquivo citado no erro e veja a leitura nova.
4. Corrija o código para ler ambiente ou pasta pessoal só no ponto oficial.
5. Rode `cargo xtask leituras` de novo para confirmar.

### Comandos, variáveis e falhas
| Comando | O que faz |
| --- | --- |
| `cargo xtask leituras` | Varre o código e reprova leitura nova de variável de ambiente fora do ponto oficial. |

| Arquivo | O que guarda |
| --- | --- |
| `.github/leituras.txt` | As leituras antigas aceitas. |
| `xtask/src/leituras.rs` | O código do teste. |

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| `cargo xtask leituras` reprova | Leitura nova de variável de ambiente fora do ponto oficial. | Mover a leitura para o ponto oficial e rodar de novo. |
| Leitura antiga aparece como nova | A leitura já existia e não está em `.github/leituras.txt`. | Conferir se a leitura é a mesma de antes e corrigir o código ou a lista. |

### Limites e riscos
O item 75.14 tem código pronto, mas ainda sem prova em uso real.
O teste só reprova leitura nova; as antigas ficam em `.github/leituras.txt`.
O código não oferece um comando para aprovar uma leitura nova sem mudar o código.

### Itens cobertos
| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| 75.14 | Teste que varre o código: reprova leitura de variável de ambiente fora do ponto oficial; as antigas estão em `.github/leituras.txt`. | `xtask/src/leituras.rs` |

## Complemento de 2026-12-26: documentação, telas e testes que rodaram mesmo

### Como usar (passo a passo simples)
1. Mudou uma tela da CLI? Rode `ZYLOS_GRAVAR_TELAS=1 cargo test -p zylos-cli --test telas` e leve a imagem e `goldens.lock` no mesmo pedido de mudança.
2. Fechou ou quebrou uma área? Acerte `docs/estado.toml` e rode `cargo xtask estado`.
3. Há novidade para contar? Escreva só em `docs/NOVIDADES.md` e rode `cargo xtask novidades`: o README e o guia de primeiro uso são preenchidos sozinhos.
4. Tirou testes de propósito? Baixe o mínimo em `docs/testes-minimos.toml` no mesmo pedido e diga por quê.

### Comandos, variáveis e falhas
| Comando | O que faz |
| --- | --- |
| `cargo xtask estado` | Confere se cada área "estável" tem código e teste que existem e fase fechada no TRACKRECORD. |
| `cargo xtask novidades [--conferir]` | Copia as novidades mais novas para os documentos marcados, ou só confere. |
| `cargo xtask rodaram --log <ARQUIVO> [--sobras <PASTA>]` | Lê o log do `cargo test` e reprova suíte sumida, suíte que encolheu e lixo demais na pasta temporária. |
| `cargo xtask piso-elf --alvo <servidor ou desktop> <BINÁRIOS>` | Confere a versão de glibc, GLIBCXX e GCC que o programa pede contra `deploy/piso-linux.toml`. |

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| `suíte X: não aparece no log` | A suíte foi apagada, renomeada ou perdida numa junção | Traga a suíte de volta ou atualize o nome em `docs/testes-minimos.toml` |
| `pasta ... tem N sobras` | Um teste cria pasta temporária e não apaga | Use `tempfile::tempdir()` no teste que aparece na lista |
| `piso-elf` reprova na release | A máquina que compila ficou mais nova que o piso prometido | Compile numa imagem mais antiga; só suba o piso se a decisão for deixar de atender aquele Linux |
| Conflito de git em `goldens.lock` | Dois pedidos mudaram a mesma tela | Junte os dois, regrave as telas e confira a imagem |

### Limites e riscos
- O log diz quantos testes passaram, não se um teste pulou a si mesmo por falta de Docker.
- O piso do Linux é o da máquina que gera a release; os números estão em `deploy/piso-linux.toml`.

### Itens cobertos
| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| F39.36 | Novidade escrita num lugar aparece no README e no guia | `xtask/src/novidades.rs` |
| F39.66 | A release reprova programa que não abriria no Linux prometido | `xtask/src/piso_elf.rs` |
| F39.67 | A CI prova que as suítes rodaram e que não sobrou lixo | `xtask/src/rodaram.rs`, `xtask/src/temporarios.rs` |
| F39.82 | Duas mudanças na mesma tela brigam no git, antes da CI | `apps/zylos-cli/tests/telas.rs`, `tests/telas/goldens.lock` |
| F39.90 | A lista do que funciona é conferida contra o código | `xtask/src/estado_real.rs` |

## Complemento de 2026-12-26: fuzzing, testes de propriedade, lista de componentes e prova de origem

### Como usar (passo a passo simples)

1. O fuzzing roda na nuvem, no job `fuzz` de `.github/workflows/noturno.yml`. Não há comando de terminal para rodar os 6 alvos de `fuzz/fuzz_targets/` no PC.
2. Os testes de propriedade rodam com os testes do pacote. Para conferir o pacote de máscara, use `cargo test -p zylos-egress`. Para conferir o pacote de migrações, use `cargo test -p zylos-migracoes`.
3. Para conferir a lista de componentes e a prova de origem, espere a próxima tag. Depois da tag, rode `gh attestation verify`.
4. Se o `gh attestation verify` passar, a prova de origem está conferida para aquela tag.

### Comandos, variáveis e falhas

| Comando | O que faz |
| --- | --- |
| `cargo test -p zylos-egress` | Roda os testes do pacote de máscara, incluindo `crates/zylos-egress/tests/mascara_propriedades.rs`. |
| `cargo test -p zylos-migracoes` | Roda os testes do pacote de migrações, incluindo `crates/zylos-migracoes/tests/propriedades.rs`. |
| `gh attestation verify` | Confere a prova de origem da próxima tag. |

| Arquivo | O que guarda |
| --- | --- |
| `fuzz/fuzz_targets/` | Os 6 alvos de fuzzing. |
| `.github/workflows/noturno.yml` | O job `fuzz` que roda os alvos na nuvem. |
| `.github/workflows/release.yml` | O SBOM CycloneDX e a prova de origem. |
| `crates/zylos-egress/src/mascara.rs` | A máscara de dados sensíveis antes do provedor. |
| `crates/zylos-egress/src/varredura.rs` | A varredura dos argumentos de uma chamada de ferramenta. |
| `crates/zylos-egress/tests/mascara_propriedades.rs` | Os testes de propriedade da máscara. |
| `crates/zylos-migracoes/tests/propriedades.rs` | Os testes de propriedade das migrações. |
| `apps/zylos-desktop/src-tauri/src/logs.rs` | Os logs do desktop e do gateway embutido e o mascaramento ao mostrar ou exportar. |

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| A marca não volta com `[` encostado | Defeito em `crates/zylos-egress/src/mascara.rs`, já corrigido com teste | Conferir o teste de `crates/zylos-egress/tests/mascara_propriedades.rs` |
| Segredo sobreposto deixa o final à mostra | Segredos sobrepostos na varredura, já corrigidos em `crates/zylos-egress/src/varredura.rs` | Conferir o teste de `crates/zylos-egress/tests/mascara_propriedades.rs` |
| Palavra comum ou de código ao lado de "senha" é escondida | Regra de máscara antiga, já corrigida | Conferir o teste de `crates/zylos-egress/tests/mascara_propriedades.rs` |
| `gh attestation verify` não passa | A próxima tag ainda não saiu ou a prova de origem ainda não foi gerada | Esperar a próxima tag e rodar de novo |

### Limites e riscos

- Os 6 alvos de fuzzing rodaram de 75 a 80 s cada na nuvem. Isso não é prova de que uma noite real com os 6 alvos verdes já aconteceu.
- Os testes de propriedade dizem que, para qualquer texto, a máscara nunca deixa um segredo conhecido sair, e texto sem segredo sai igual. Para migrações, dizem que o caminho até a última versão não muda o resultado e que uma falha no meio deixa o banco inteiro na versão anterior.
- O SBOM foi testado na nuvem: 906 componentes no gateway. Isso não é prova de que a próxima tag já passou em `gh attestation verify`.
- A tabela marca → valor vive só na memória do processo e nunca é serializada. O provedor nunca vê o valor.
- A varredura nunca devolve o texto achado. Ela devolve só o tipo e o caminho JSON onde está.
- Os segredos conhecidos entram só como hash SHA-256 com o tamanho. O detector nunca guarda o texto puro.
- Os logs do desktop e do gateway embutido são um arquivo por dia, na pasta de logs dos dados do app. Passou de 10 MB no mesmo dia, abre `...-2026-11-30.1.log`, `.2.log` e assim por diante. Arquivos com mais de 7 dias são apagados na partida e na virada do dia. As datas são UTC.

### Itens cobertos

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| 26.2 | Fuzzing com 6 alvos e job `fuzz` em `.github/workflows/noturno.yml`; acharam um defeito em `crates/zylos-egress/src/mascara.rs`, corrigido com teste. 🟡 Código pronto, mas ainda sem prova em uso real: falta uma noite real com os 6 alvos verdes. | `fuzz/fuzz_targets/` e `.github/workflows/noturno.yml` |
| 26.3 | Testes de propriedade com proptest em `crates/zylos-egress/tests/mascara_propriedades.rs`, `apps/zylos-desktop/src-tauri/src/logs.rs` e `crates/zylos-migracoes/tests/propriedades.rs`; segredos sobrepostos corrigidos em `crates/zylos-egress/src/varredura.rs`. | `crates/zylos-egress/tests/mascara_propriedades.rs`, `apps/zylos-desktop/src-tauri/src/logs.rs`, `crates/zylos-migracoes/tests/propriedades.rs` e `crates/zylos-egress/src/varredura.rs` |
| 26.6 | SBOM CycloneDX e prova de origem em `.github/workflows/release.yml`; SBOM testado na nuvem: 906 componentes no gateway. 🟡 Código pronto, mas ainda sem prova em uso real: falta a próxima tag com `gh attestation verify` passando. | `.github/workflows/release.yml` |

## Ver também

- [SOAR: Test-Run (Dry-Run) de Runbooks](../docs/soar/test-run-documentation.md)
- [POT — WASM Dependency Audit (Otimização de Tamanho)](../playbooks/pot-wasm-dependency-audit.md)
- [Runbook: caçador de falhas, laço noturno, zylos que melhora o próprio código (zylos)](rb-zylos-cacador-noturno.md)
- [Runbook: confiança verificável — provas e contratos (F58)](rb-zylos-provado.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](rb-zylos-risco-e-vazamento.md)
- [Runbook — zylos-goals (Sistema de Metas e OKRs)](zylos-goals.md)
