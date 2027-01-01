# Runbook: o assimilador (zylos-assimilator)

Data: 2026-12-15. Sistema: zylos-next, uso pessoal de UMA pessoa, no PC Windows dela. Gateway local em `127.0.0.1:3000`.

## Visão Geral

O assimilador traz uma skill, CLI ou script de outro repositório (por exemplo, um script Python) para dentro do zylos como código Rust ou plugin WebAssembly, **sem confiar no porte**: primeiro ele grava o comportamento do original de fora, depois compara o porte com a gravação e só aprova o que bate 100%.

As cinco etapas, na ordem:

1. **Entrada** (`crates/zylos-assimilator/src/entrada.rs`): lê a pasta do código de fora sem executar nada, calcula o SHA-256 do conteúdo, lista as dependências e bloqueia qualquer uma com aviso `MAL-*` no OSV (pacote malicioso). O consentimento da pessoa fica fixado em `origem.sha256` na pasta da skill; se o conteúdo mudar, é preciso consentir de novo.
2. **Gravação** (`crates/zylos-assimilator/src/record.rs`): roda o original com entradas dadas e entradas geradas por fuzz (`crates/zylos-assimilator/src/fuzz.rs`). Cada entrada roda duas vezes; se as duas respostas diferem, o caso é instável e fica fora. Os casos visíveis vão para `recording.json` e os de fuzz para `heldout.json` (quem porta nunca vê o heldout). Chamadas HTTP e e-mail são capturadas por dublês locais (`crates/zylos-assimilator/src/effects.rs`, `SinkHttp` e `SinkSmtp` em `127.0.0.1:0`).
3. **Diff** (`crates/zylos-assimilator/src/diff.rs`): roda o porte (`crates/zylos-assimilator/src/porte.rs`) contra todos os casos e lista cada diferença. O porte só fala com o mundo pelo `Ambiente`: rodar processo ou ler a gravação é violação.
4. **Portão** (`crates/zylos-assimilator/src/gate.rs`): exige 100% dos casos gravados e dos de fuzz, os mesmos efeitos, nenhum processo e nenhuma leitura da gravação.
5. **Self-test** (`crates/zylos-assimilator/src/selftest.rs`): planta 5 portes errados e confere que o portão recusa todos; se algum passa, a gravação é fraca demais.

Regras persistentes ficam em `RULES.md`, diferenças aceitas com motivo em `known-diffs.jsonl` e uma linha por rodada do portão em `audit.jsonl` (`crates/zylos-assimilator/src/rules.rs`).

O porte final pode ser um plugin `wasm32-wasip2` carregado pelo wasmtime do `zylos-sandbox` (`crates/zylos-assimilator/src/porte_wasm.rs`, depende da feature `wasm`).

## Nível Senior

**Decisões de arquitetura:**

- O original roda num processo de fora (`ComandoOriginal`, `crates/zylos-assimilator/src/original.rs`) numa pasta temporária vazia, com o ambiente limpo, tempo limite e os dublês apontados pelas variáveis `ZYLOS_HTTP_DUBLE` e `ZYLOS_SMTP_DUBLE`. Entrada vai em JSON pelo stdin; saída 0 com JSON no stdout é sucesso; erro sai da última linha do stderr no formato `TipoDoErro: mensagem`.
- O fuzz usa semente fixa (splitmix64, `crates/zylos-assimilator/src/valor.rs`): a mesma semente gera as mesmas entradas em qualquer máquina, então o `heldout.json` pode ser refeito para auditoria.
- A igualdade de valores tolera `1` contra `1.0`, porque Python e Rust escrevem números de jeitos diferentes.
- A impressão digital FNV-1a da gravação cobre `recording.json`, `heldout.json` e as regras HTTP; edição à mão é pega pelo portão (`Recording::integra`).
- Porte aprovado entra no núcleo por PR, e o orçamento/diário da evolução não se aplica aqui: o assimilador é um fluxo manual guiado pelo agente.

**Licença e crédito (obrigatório antes de tudo):**

- Antes de gravar qualquer coisa, confira a licença do repositório de origem. Exemplos já assimilados: Qwen-MM-Plugins (QwenLM, Apache-2.0), `rust-anything` (MIT/Apache-2.0), skills do Hermes Agent (MIT). Licenças aceitas para copiar/portar: MIT, Apache-2.0, BSD. GPL e sem licença: não assimilar, só aprender com a ideia e escrever código do zero.
- Toda skill assimilada cita a origem: o nome do repositório, a licença e a data, na cabeça do arquivo porteado e no cartão de aprovação.
- A origem fica registrada no `origem.sha256` da pasta da skill (SHA-256 do conteúdo consentido).

**Segurança:**

- A pasta do código de fora é lida sem executar nada antes do consentimento (`entrada::inspecionar`). Arquivos maiores que 2 MB não entram (`MAX_ARQUIVO`).
- Sinais de risco listados na inspeção: `processo`, `rede`, `eval`, `email`. Rede e e-mail são permitidos só durante a gravação, e vão para os dublês locais, nunca para a internet de verdade.
- Dependência com aviso `MAL-*` no OSV bloqueia a entrada. Outros avisos de vulnerabilidade não bloqueiam, mas vão para o cartão de aprovação.
- O porte WASM não tem pasta, rede nem processo: só os efeitos `http` e `email` do WIT, repassados ao `Ambiente`.

## Nível Pleno

**Comandos de build e teste (todos existem no código):**

| O que | Comando | Esperado |
|---|---|---|
| Testes do crate | `cargo test -p zylos-assimilator` | todos passam |
| Testes com o porte WASM | `cargo test -p zylos-assimilator --features wasm` | todos passam |
| Self-test embutido | roda dentro dos testes (`selftest_padrao`) | as 5 plantas recusadas e o oráculo aprovado |

**Gravação de um original (exemplos que existem):**

- `cargo run -p zylos-assimilator --example gravar_hermes_docx` — grava em `crates/zylos-assimilator/tests/fixtures/hermes_docx_read/gravacao/`. Precisa de `python3` com `python-docx`.
- `cargo run -p zylos-assimilator --example gravar_hermes_xlsx` — precisa de `openpyxl`.
- `cargo run -p zylos-assimilator --example gravar_hermes_xlsx_read`
- `cargo run -p zylos-assimilator --example gravar_hermes_pptx` — precisa de `python-pptx`.
- `cargo run -p zylos-assimilator --example gravar_qwen_mm_shared` — precisa de `pydantic`.
- Outros exemplos `gravar_qwen_mm_*` (`core`, `edu`, `edu2`, `edu3`, `edu_curves`, `edu_render`, `mhs`, `nifti`, `nifti_leitor`, `video2note`).

Saída esperada de qualquer exemplo de gravação, uma linha:

`N casos, N de fuzz, N instáveis, fingerprint <16 hex> → <pasta da gravação>`

**Portão contra um plugin WASM:**

`cargo run -p zylos-assimilator --features wasm --example portao_json -- GRAVACAO PLUGIN.wasm`

Imprime as diferenças em JSON (uma por linha) e no stderr o resumo de uma linha do `GateResult` (que é o mesmo texto que vai para o cartão de aprovação). Casos `Fuzz` nunca vão para quem porta; deles só sai o resumo por função.

**Rotas do gateway que já existem para skills assimiladas:**

| Rota | Método | O que faz |
|---|---|---|
| `/skills/:nome/assimilate` | POST | inicia o fluxo de assimilação da skill |
| `/skills/:nome/assimilate/porte` | POST | envia/roda o porte contra a gravação |
| `/skills/:nome/assimilate/instalar` | POST | instala a skill assimilada e aprovada |
| `/skills/:nome/assimilate/promover` | POST | prepara a promoção ao núcleo: recebe o código-fonte do porte, roda o portão e pede aprovação |
| `/skills/:nome/assimilate/promover/abrir` | POST | com o pedido aprovado, abre o PR em rascunho |
| `/skills/instaladas` | GET | lista as skills instaladas |

**Arquivos na pasta da skill depois do fluxo:**

| Arquivo | Papel |
|---|---|
| `origem.sha256` | consentimento fixado (SHA-256 do conteúdo de fora) |
| `recording.json` | casos visíveis, entregues a quem porta |
| `heldout.json` | casos de fuzz, só o portão lê |
| `RULES.md` | regras que todo porte futuro precisa respeitar |
| `known-diffs.jsonl` | diferenças aceitas de propósito, cada uma com motivo obrigatório |
| `audit.jsonl` | uma linha por rodada do portão |

## Nível Júnior

Estes passos são para a pessoa dona do zylos guiada pelo agente, ou para o próprio agente executar. Cada passo diz o que fazer, o comando e o que se espera ver.

**Passo 1 — Escolher e checar a licença.**
Entrada: um repositório ou script de fora que você quer no zylos.
O que fazer: abra o repositório de origem e leia o arquivo de licença. Sem licença clara, ou licença GPL: pare aqui, não assimile.
Saída: licença identificada (por exemplo, MIT ou Apache-2.0) anotada junto do nome do repositório. Se a licença não permitir, o passo termina com "não assimilar".

**Passo 2 — Colocar o código de fora numa pasta de skill.**
Entrada: os arquivos do original (script, CLI).
O que fazer: copie os arquivos para a pasta da skill em `ZYLOS_SKILLS_DIR` (variável de ambiente que existe; o caminho de fora não entra no repositório). Nada é executado ainda.
Saída: pasta com os arquivos, ainda sem `origem.sha256`.

**Passo 3 — Consentir a entrada.**
Entrada: a pasta do passo 2.
O que fazer: o agente roda a inspeção do `entrada.rs` (pela rota `POST /skills/:nome/assimilate` do gateway), que lista os arquivos com SHA-256, as dependências e os sinais de risco. Você lê a lista e consente; o `origem.sha256` é fixado.
O que esperar: nenhuma dependência com aviso `MAL-*` (isso bloqueia e o fluxo para). Se o conteúdo mudar depois, o consentimento antigo não vale e este passo se repete.
Saída: `origem.sha256` criado na pasta da skill.

**Passo 4 — Escrever o exemplo de gravação.**
Entrada: o contrato da skill (campos de entrada, modos, erros esperados).
O que fazer: crie um exemplo em `crates/zylos-assimilator/examples/` no molde de `gravar_hermes_xlsx.rs`: um `ComandoOriginal` apontando para o interpretador e o script, uma lista de entradas JSON cobrindo casos válidos e casos de erro, e `OpcoesGravacao` com a quantidade de fuzz.
Gate de decisão: antes de rodar, confira que as entradas cobrem ao menos um caso que termina em erro — sem isso o portão não consegue ver um tipo de erro trocado (`GateOpts::exigir_caso_de_erro`).
Saída: exemplo novo compilando.

**Passo 5 — Gravar o comportamento.**
Entrada: o exemplo do passo 4 e o ambiente do original (por exemplo, `python3` com a biblioteca certa).
O que fazer: rode, por exemplo:
  `cargo run -p zylos-assimilator --example gravar_hermes_xlsx`
O que esperar: uma linha `N casos, N de fuzz, N instáveis, fingerprint... → ...`. Casos instáveis (hora, número aleatório, ordem de dicionário) ficam de fora com aviso.
Se pela rota do gateway vier `422` dizendo que todos os casos deram erro, nada foi guardado: confira `args` e se `arquivos` traz o script e o que ele importa. Cada arquivo roda na mesma subpasta que tem na skill (por exemplo, um conta.py dentro de scripts continua em scripts).
Saída: `recording.json` e `heldout.json` na pasta da gravação.

**Passo 6 — Fazer o porte.**
Entrada: `recording.json`, os casos visíveis e as regras de `RULES.md` (se já existirem).
O que fazer: peça ao agente (ou escreva) o porte em Rust ou o plugin `wasm32-wasip2`. O porte roda com as respostas HTTP/e-mail vindas do `Ambiente`, igual ao original; nunca pode rodar processo nem ler a gravação.
Saída: código do porte (crate ou `.wasm`).

**Passo 7 — Rodar o portão.**
Entrada: a gravação e o porte do passo 6.
O que fazer: para um plugin, rode:
  `cargo run -p zylos-assimilator --features wasm --example portao_json -- GRAVACAO PLUGIN.wasm`
O que esperar: o resumo de uma linha no stderr. Aprovado só se 100% dos casos batem, sem violações. Qualquer diferença aparece em JSON com o caso, a entrada, o esperado e o obtido.
Gate de decisão:
- Aprovado → vá ao passo 8.
- Diferença real de comportamento → conserte o porte e repita o passo 7 (nunca aceite diferença sem motivo).
- Diferença aceitável e explicável (por exemplo, mensagem de erro que cita o caminho temporário) → registre em `known-diffs.jsonl` com motivo obrigatório via `Regras::aceitar_diferenca` e repita o passo 7. Diferença aceita sem motivo é recusada pelo código.
Saída: `GateResult` aprovado e uma linha nova em `audit.jsonl`.

**Passo 8 — Self-test e instalação.**
Entrada: gravação aprovada.
O que fazer: rode `cargo test -p zylos-assimilator` (com `--features wasm` se o porte for plugin). O self-test planta 5 portes errados; se algum é aprovado, a gravação é fraca demais e nenhum porte desta skill deve ser promovido — volte ao passo 4 e cubra mais casos.
Depois, instale pela rota `POST /skills/:nome/assimilate/instalar` e confirme com `GET /skills/instaladas`.
Saída: skill instalada, com a origem (repositório e licença) citada na documentação da skill.

**Se algo der errado:**

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `entrada recusada: MAL-*` | dependência maliciosa no OSV | não assimilar; procurar alternativa |
| `precisa de consentimento` de novo | conteúdo da pasta mudou | refazer o passo 3 |
| portão recusa tudo, inclusive o oráculo | gravação fraca (sem caso de erro ou sem fuzz) | melhorar o exemplo de gravação |
| casos instáveis demais | original usa hora, aleatório ou ordem de dicionário | isolar a parte determinística antes de gravar |
| `PluginTrap` no diff | o plugin WASM fez uma armadilha (acesso proibido) | consertar o plugin, não a gravação |

**Passo 9 — Promover ao núcleo (opcional).**
Entrada: o plugin já instalado e a pasta do código-fonte dele, com `Cargo.toml`, `Cargo.lock` e `src/lib.rs`.
O que fazer: no painel do assimilador, escolha essa pasta no passo 5 da tela, aprove o pedido e clique em "6. Abrir o PR aprovado".
O que esperar: um PR em rascunho. O CI recompila o plugin e repete o portão. Repetir o passo com o mesmo código, o mesmo plugin instalado e a mesma gravação devolve o PR já aberto, mesmo que ele esteja fechado. Se a tela disser que o pacote tem dado que não pode ir para o repositório, tire o dado; quando for caminho do computador dentro do `.wasm`, compile de novo com `--remap-path-prefix`, instale e recomece este passo.
Saída: plugin embutido no programa depois que o PR entrar.

## Referências Cruzadas

- Código: `crates/zylos-assimilator/` (módulos `entrada`, `record`, `fuzz`, `diff`, `gate`, `selftest`, `rules`, `effects`, `original`, `porte`, `porte_wasm`, `valor`); exemplos em `crates/zylos-assimilator/examples/`; plugin via `crates/zylos-sandbox/`.
- Playbook pai: `playbooks/pop-repo-hostil-e-comandos.md` (checar repositório de terceiros antes de abrir; use junto do `crates/zylos-repo-armadilha/`).
- Runbook relacionado: `runbooks/rb-zylos-executores-codigo.md` (onde código de fora pode rodar) e `runbooks/rb-zylos-egress.md` (o que pode sair para fora).
- SOAR: não existe workflow SOAR específico do assimilador ainda; o índice fica em `docs/soar/SOAR_ARCHITECTURE.md`.
- Índice: este runbook entra em `runbooks/README.md` e em `docs/INDICE.md` (`cargo xtask indice`; checagem de links por `cargo xtask links`, também rodada por `cargo test -p xtask`).
- Manifesto: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` (famílias de documentos) e `AGENTS.md` (gatilhos).

## Complemento de 2026-12-25: portar código de terceiros para Rust

### Como usar (passo a passo simples)

1. Escolha o código de fora e confira a licença. Sem licença clara, ou com licença GPL, não assimile.
2. Coloque os arquivos numa pasta de skill. Nada é executado ainda.
3. Peça ao agente para inspecionar a pasta. Ele lê sem executar, calcula o SHA-256 de cada arquivo e lista dependências e sinais de risco.
4. Leia a lista e consente. O SHA-256 fica fixado em `origem.sha256`. Se o conteúdo mudar, consente de novo.
5. Grave o comportamento do original com entradas dadas e entradas geradas. Chamadas de HTTP e e-mail vão para dublês locais.
6. Faça o porte em Rust ou como plugin `wasm32-wasip2`. O porte só pode usar HTTP e e-mail pelos dublês. Ele não pode rodar processo nem ler a gravação.
7. Rode o portão. Aprovado só com 100% dos casos batendo, sem processo e sem leitura da gravação.
8. Rode o self-test. Ele planta 5 portes errados. Se algum passar, a gravação é fraca demais. Volte ao passo 5 e cubra mais casos.
9. Se o portão aprovar, instale pela rota `POST /skills/:nome/assimilate/instalar` e confirme com `GET /skills/instaladas`.

### Comandos, variáveis e falhas

| O que | Comando | Esperado |
|---|---|---|
| Testes do assimilador | `cargo test -p zylos-assimilator` | todos passam |
| Testes com porte WASM | `cargo test -p zylos-assimilator --features wasm` | todos passam |
| Gravar um original | `cargo run -p zylos-assimilator --example gravar_hermes_xlsx` | uma linha com casos, fuzz, instáveis e fingerprint |
| Portão contra plugin | `cargo run -p zylos-assimilator --features wasm --example portao_json -- GRAVACAO PLUGIN.wasm` | resumo de uma linha no stderr |
| Conferir tabela de portes | `cargo xtask origem` | confere os `PORTE.toml` |
| Conferir uma mudança da origem | `cargo xtask origem --diff ARQ` | diz que parte portada a mudança afeta |

| Variável ou limite | Valor | O que significa |
|---|---|---|
`ZYLOS_SKILLS_DIR` | pasta de skills | pasta de skills (a gravação vai para `<ZYLOS_SKILLS_DIR>/assimilador/<nome>/`)
| `MAX_ENTRADAS` | 200 | limite de entradas |
| `MAX_FUZZ` | 200 | limite de casos de fuzz |
| `MAX_WASM` | 16 * 1024 * 1024 | limite do plugin em bytes |
| `MAX_ARQUIVO` | 2 * 1024 * 1024 | arquivo maior que isso não entra |
`origem.sha256` | SHA-256 do conjunto | consentimento fixado; mudou o conteúdo, vale de novo

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `entrada recusada: MAL-*` | dependência com aviso `MAL-*` no OSV | não assimilar; procurar alternativa |
| `precisa de consentimento` de novo | conteúdo da pasta mudou | refazer a inspeção e consentir de novo |
| portão recusa tudo, inclusive o oráculo | gravação fraca, sem caso de erro ou sem fuzz | melhorar a gravação |
| casos instáveis demais | original usa hora, aleatório ou ordem de dicionário | isolar a parte determinística antes de gravar |
| `PluginTrap` no diff | o plugin WASM fez uma armadilha | consertar o plugin, não a gravação |
| porte roda processo ou lê a gravação | violação do `Ambiente` | tirar o processo e a leitura do porte |

### Limites e riscos

- O portão exige 100% dos casos gravados e dos casos de fuzz. Diferença aceitável vai para `known-diffs.jsonl` com motivo obrigatório.
- Os casos de fuzz ficam escondidos de quem porta. Eles só saem no resumo por função.
- O plugin WASM não tem pasta, rede nem processo. Só os efeitos `http` e `email` do WIT.
- A entrada lê a pasta sem executar nada. Arquivos maiores que 2 MB não entram.
- Dependência com aviso `MAL-*` no OSV bloqueia a entrada. Outros avisos não bloqueiam, mas vão para o cartão de aprovação.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 34.4 | Portão diferencial do assimilador: gravar o comportamento do original, diff, fuzz e autoteste com portes errados | ✅ | `crates/zylos-assimilator/src/gate.rs`, `crates/zylos-assimilator/src/selftest.rs` |
| 33.9 | Assimilador: entrada segura e gravação no sandbox: SHA-256 do pacote, consentimento preso ao conteúdo, dependência com aviso `MAL-*` no OSV bloqueia; `original` grava o comportamento com dublês de HTTP e SMTP | 🟡 | `crates/zylos-assimilator/tests/ponta_a_ponta.rs` |
| 33.10 | Porte para plugin Rust/WASM (WIT) no `zylos-sandbox`: mundo WIT `zylos:skill/skill`; `PluginSkill` no wasmtime com combustível, 128 MB e WASI sem rede; `cargo xtask plugins` | 🟡 | `crates/zylos-assimilator/tests/plugin_wasm.rs` |
| 33.11 | Testes diferenciais e self-test de portes errados: `zylos_assimilator::gate` e `selftest` comparam original e porte com fuzz escondido; recusa porte que roda processo ou lê a gravação; 5 portes errados plantados são recusados | 🟡 | `crates/zylos-assimilator/tests/hermes_lote1.rs`, `crates/zylos-assimilator/tests/hermes_lote2.rs`, `crates/zylos-assimilator/tests/qwen_mm_*.rs` |
| 56.5 | Linha de base congelada antes de reescritas grandes: linha_base + teste real no PC | `crates/zylos-evolucao/src/linha_base.rs` |
| 59.8 | Lógica de Windows testada no Linux: regras que dependem do sistema sem chamá-lo | `crates/zylos-egress/src/sistema.rs` |
| 59.9 | Tabela de portes do assimilador: por plugin portado, cada arquivo da origem e o que foi feito com ele | `xtask/src/origem.rs` |

## Complemento de 2026-12-25: licença, diferença e prova no assimilador

Este complemento cobre só três pontos do assimilador: a regra de licença
antes de copiar, o caminho `diff` e a força da prova. O resto do fluxo
já está no documento atual.

### Como usar (passo a passo simples)

1. Antes de copiar qualquer trecho, leia o arquivo `LICENSE` do repositório
   de origem. Se não houver licença clara, pare e não copie.
Se a licença for MIT, Apache-2.0 ou BSD, pode copiar. Se for GPL ou sem
licença, não copie: aprenda com a ideia e escreva o código do zero.
3. Se for copiar, cite a origem no cabeçalho do arquivo: nome do
   repositório, licença e data.
4. Para conferir o `diff`, rode os testes do crate:
`cargo test -p zylos-assimilator`
5. Para provar o `diff` com modelo de verdade, rode os testes do crate
com a chave do item ligada. O código não oferece um comando só para
isso.
6. Para a prova com a força certa, rode o portão do assimilador com
modelo, sites e Windows de verdade. O código não oferece um comando
só para isso.

### Comandos, variáveis e falhas

| O que | Comando |
|---|---|
| Testes do crate | `cargo test -p zylos-assimilator` |
| Testes com o porte WASM | `cargo test -p zylos-assimilator --features wasm` |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O `diff` não roda com modelo de verdade | A prova foi feita só com modelo falso | Rode os testes do crate com a chave do item ligada |
| A prova não cobre renomear ou mover arquivos | A comparação ainda não foi provada com modelo, sites e Windows de verdade | Rode o portão com modelo, sites e Windows de verdade |
| A licença não está clara | O repositório não declara licença de conteúdo | Não copie; aprenda com a ideia e escreva do zero |

### Limites e riscos

- Os itens 🟡 têm código pronto, mas ainda sem prova em uso real.
- O `diff` foi provado com modelo falso. Falta a prova com modelo real.
- O livro de provas ainda não foi provado com sites e Windows de verdade.
- O artigo 2605.06365 não declara licença de conteúdo.
- Nenhum trecho de código, prompt ou texto foi copiado.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 71.12 | Regra de licença antes de copiar: beads e rlm são MIT, o artigo 2605.06365 não declara licença de conteúdo, e nenhum trecho de código, prompt ou texto foi copiado | `DECISIONS.md` (ADR-064) |
| 71.42 | O portão compara sempre todos os casos, porque um porte novo pode quebrar um caso que batia. Cinco portes guardados levaram de 0,2 a 1,5 s cada, sem otimização | `crates/zylos-assimilator/src/diff.rs` |
| 75.17 | Prova com a força certa no assimilador: livro de provas com a força exigida e comparação de arquivos que aguenta renomear e mover | `crates/zylos-assimilator/src/diff.rs` |

## Ver também

- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](rb-zylos-executores-codigo.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](rb-zylos-risco-e-vazamento.md)
