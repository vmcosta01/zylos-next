# Runbook: Ganchos do laço do agente e modos de permissão

**Data:** 2026-12-15 · **Arquivo:** `runbooks/rb-zylos-ganchos-modos.md` · **Dono:** a pessoa que usa o zylos (uma pessoa, sem equipe)

## Visão Geral

Um **gancho** (hook) é uma regra que a dono escreve e que roda sozinha num momento do laço do agente. Ele pode: barrar a ação, pedir aprovação, reescrever argumentos ou resultado, dar contexto ao agente ou mandar o agente continuar trabalhando. O código vive em `crates/zylos-ganchos` e a parte de linha de comando em `apps/zylos-cli/src/ganchos.rs`.

Onde os ganchos ficam (arquivos TOML, nesta ordem de execução):

1. `<dados do zylos>/ganchos.toml` — geral, vale para todos os bots;
2. `<bots>/<bot>/ganchos.toml` — só daquele bot;
3. `<pasta do projeto>/.zylos/ganchos.toml` — só daquele projeto.

**Regra de ouro:** um arquivo `ganchos.toml` só vale depois que a dono aprova com `zylos-cli ganchos aprovar`. A aprovação guarda uma **cópia** do conteúdo aprovado. Se alguém (inclusive o próprio agente) editar o arquivo depois, continua valendo a versão aprovada e a nova fica pendente. Se o arquivo for apagado, a versão aprovada continua valendo até a dono usar `ganchos remover`.

Os **modos de permissão** (item 37.4) dizem o quanto o agente pode fazer sozinho numa execução; a dono troca o modo de uma execução parada com `zylos-cli bot modo`.

## Nível Senior

**Arquitetura da aprovação (decisão de segurança).** As aprovações vivem num arquivo separado dentro de `~/.zylos` (`arquivo_aprovacoes`), que guarda o hash SHA-256 e a cópia do conteúdo aprovado. Se a cópia for mexida à mão e o hash não bater, o gancho não vale (a leitura estrita, `Ganchos::carregar_estrito`, é erro: o sistema não roda sem as regras da dono quando elas existem). Alternativa rejeitada: ler o `ganchos.toml` atual a cada disparo — foi rejeitada porque permitiria ao agente afrouxar uma regra editando o próprio arquivo.

**Ordem e encadeamento.** Em um evento, os ganchos rodam em ordem (geral → bot → projeto, e os dos mods por último). Reescritas de argumento/resulta encadeiam: o gancho seguinte vê o resultado já reescrito. O **primeiro bloqueio para tudo** e o motivo é o nome do gancho que barrou. `*` sozinho casa todas as ferramentas; `x.*` casa o prefixo `x.`; `*` no meio casa um segmento do nome.

**Falha = bloquear por padrão.** Erro, tempo esgotado ou resposta ilegível barra a ação nos eventos que podem bloquear (`bloqueia_se_falhar`), porque uma regra que não roda não pode virar "passa". `se_falhar` permite afrouxar caso por caso.

**Teto do fim de turno (F39.52).** Um gancho de `fim_turno` sem pausa espera no máximo 10 segundos (`TETO_FIM_TURNO`), mesmo que o `tempo_limite_s` seja maior. Só com espera de revisão configurada o teto do `tempo_limite_s` (até 1800 s) vale.

| Trade-off | Escolha | Consequência |
|---|---|---|
| Segurança vs. comodidade | Aprovação com cópia do conteúdo | Editar o arquivo não muda nada na hora; precisa reaprovar |
| Fail-closed vs. fail-open | Falha bloqueia por padrão | Um gancho quebrado trava a ação até consertar/remover |
| Simples vs. flexível | TOML único válido por inteiro | Uma regra inválida recusa o arquivo inteiro (nada vale "pela metade") |

**Eventos em que um gancho pode rodar** (`Evento::TODOS`, 14 no total; nomes como aparecem no `ganchos.toml`):
`antes_ferramenta` (pode barrar, aprovar ou reescrever), `depois_ferramenta` (reescreve resultado, marca falha, dá contexto), quando o agente vai parar para pedir aprovação (nega sem perguntar ou explica), `fim_turno` (manda continuar), depois de gravar arquivo, antes de criar subagente, `orientacao` (orientações da pessoa entraram no meio), `enviar_mensagem` (reescreve ou barra a mensagem), começo de turno (só contexto), entre outros do conjunto de 14.

**Tipos de gancho.** `comando` (processo na máquina; JSON no stdin) e `http` (POST com JSON) rodam em `crates/zylos-ganchos/src/rodar.rs`. `modelo` e `verificador` precisam do agente (chegam pelo trait `Avaliadores`). `wasm` roda pelo gerente de mods (`zylos-mods`), isolado. O protocolo do comando: sai com 0 = libera (stdout vazio, objeto JSON de resposta, ou texto que vira contexto); sai com 2 = barra, com stderr/stdout como motivo; outro código ou tempo esgotado = falha. O comando recebe `ZYLOS_GANCHO_EVENTO` e `ZYLOS_GANCHO_FERRAMENTA` no ambiente.

## Nível Pleno

### Variáveis de ambiente

| Variável | O que faz |
|---|---|
| `ZYLOS_GANCHO_EVENTO` | Nome do evento, injetado no ambiente do comando do gancho |
| `ZYLOS_GANCHO_FERRAMENTA` | Nome da ferramenta em jogo, idem |

Não existe variável de configuração além dessas duas para os ganchos; os tempos vêm do TOML (`tempo_limite_s`, padrão 60, máximo 1800).

### Comandos

| Comando | O que faz |
|---|---|
| `zylos ganchos` (ou `zylos ganchos listar`) | Lista cada arquivo, a situação (aprovado/pendente/mudou/sem aprovação) e o que cada regra faz, em português simples |
| `zylos ganchos aprovar <arquivo>` | Mostra as regras e pede confirmação; `--sim` aprova sem perguntar |
| `zylos ganchos remover <arquivo>` | Tira a aprovação; as regras daquele arquivo param de valer |
| `zylos ganchos por-que` (diagnóstico) | Explica por que cada gancho dispararia ou não para um evento/ferramenta (filtros de evento e de ferramenta, saída em JSON ou texto) |
| `zylos-cli doutor` | Prova cada gancho do tipo `comando` com um pedido de exemplo numa pasta temporária e mede o custo (nada é escrito nos dados reais) |
| `zylos-cli bot modo` | Troca o modo de permissão de uma execução parada |

Rotas do gateway ligadas a ganchos (o cockpit usa; para uso direto): `POST /ganchos/aprovar` e `POST /ganchos/remover`. Para modos de execução: `POST /execucoes/:id/modo` e `GET /execucoes/:id` para ver o estado. Não existe rota de gateway para listar ganchos (a listagem é só pela CLI).

### Exemplo de `ganchos.toml`

```
[[gancho]]
nome = "teste verde antes de enviar"
evento = "antes_ferramenta"
ferramentas = ["git.push", "github.*"]
tipo = "comando"
comando = "cargo test -q"
tempo_limite_s = 600
```

### Resolução de problemas

| Problema | Causa provável | O que fazer |
|---|---|---|
| Gancho não dispara | Arquivo nunca foi aprovado, ou evento/ferramenta não casa | `zylos ganchos por-que` diz o motivo de cada um |
| Gancho vale a regra antiga | O arquivo mudou depois da aprovação | Aprovar de novo: `zylos ganchos aprovar <arquivo>` |
| Comando do gancho não roda | Programa não está no `PATH`, ou foi escrito para outro sistema (ex.: `%VAR%` ou `C:\` num contexto errado) | O diagnóstico aponta; corrija o `comando` no TOML e reaprove |
| Ação trava sem motivo claro | Falha do gancho bloqueia por padrão | Veja a nota `[gancho <nome>]` no resultado; conserte ou remova |
| `doutor` diz "lento" | Custo acima do limite (mínimo 40 ms) | O texto mostra quanto e o começo provável do motivo |

## Nível Júnior

Passo a passo para a dono (ou para o próprio agente zylos executando o procedimento):

**Passo 1 — Ver o que existe hoje.**
Comando: `zylos ganchos`
Esperado: uma lista dos arquivos de ganchos, com a situação de cada um e a regra de cada gancho em português simples. Se não houver nenhum, o resultado é vazio e nada roda — isso é normal numa instalação nova.

**Passo 2 — Escrever (ou editar) um `ganchos.toml`.**
Entrada: uma regra que a dono quer (ex.: "rodar o formatador depois de editar"). Escrever no arquivo certo: geral (`<dados>/ganchos.toml`), do bot (`<bots>/<bot>/ganchos.toml`) ou do projeto (`<pasta do projeto>/.zylos/ganchos.toml`).
Esperado: arquivo salvo; enquanto não aprovar, ele fica pendente e NÃO vale.

**Passo 3 — Aprovar o arquivo.**
Comando: `zylos ganchos aprovar <arquivo>` (ler a lista, responder; sem terminal interativo usar `--sim`).
Esperado: a versão que está no arquivo agora passa a valer, e a cópia aprovada é guardada.

**Passo 4 — Conferir que dispararia.**
Comando: `zylos ganchos por-que` (com o evento e, se quiser, a ferramenta).
Esperado: para cada gancho, "vai disparar normalmente" ou o motivo em português simples (não casa o evento, não casa a ferramenta, programa não encontrado, comando de outro sistema etc.). Corrigir o TOML e reaprovar se mudou.

**Passo 5 — Provar que roda e custa pouco (opcional, recomendado).**
Comando: `zylos-cli doutor`
Esperado: cada gancho do tipo `comando` com veredito (rodou certo / lento / não rodou). Tipos `http`, `modelo`, `verificador` e `wasm` aparecem como "não provado", com o porquê — isso é esperado, não é erro.

**Passo 6 — Trocar o modo de permissão de uma execução parada.**
Comando: `zylos-cli bot modo` (com o id da execução e o modo).
Esperado: a execução passa a seguir o modo escolhido a partir daí. Para ver o estado antes de trocar: `GET /execucoes/:id` no gateway (`127.0.0.1:3000`).

**Passo 7 — Desligar uma regra.**
Comando: `zylos ganchos remover <arquivo>`
Esperado: a aprovação daquele arquivo é tirada e as regras dele param de valer na hora (o arquivo TOML pode continuar na pasta, mas não vale sem aprovação).

**O que a autoproteção sempre faz (nunca desliga):**
- Ganchos só valem da cópia aprovada; editar ou apagar o arquivo não muda o que roda até aprovar de novo ou remover.
- Aprovações com cópia mexida à mão (hash não bate) não valem; em modo estrito, o sistema não roda sem as regras aprovadas que existiam.
- Falha do gancho (erro, tempo esgotado, resposta ilegível) bloqueia a ação por padrão nos eventos que podem bloquear.
- `fim_turno` sem pausa segura o turno no máximo 10 segundos, por mais que o `tempo_limite_s` do gancho diga.
- Qualquer regra inválida recusa o arquivo `ganchos.toml` inteiro: ou vale tudo aprovado, ou nada.

**Quando escalar:** não há escalonamento — é uma pessoa. Se um gancho travar o trabalho e a dono não souber o motivo: `zylos ganchos por-que` primeiro; se não resolver, `zylos ganchos remover <arquivo>` e seguir sem a regra.

## Referências Cruzadas

- Código: `crates/zylos-ganchos/src/lib.rs`, `crates/zylos-ganchos/src/config.rs`, `crates/zylos-ganchos/src/aprovacoes.rs`, `crates/zylos-ganchos/src/rodar.rs`, `crates/zylos-ganchos/src/diagnostico.rs`, `crates/zylos-ganchos/src/prova.rs`
- CLI: `apps/zylos-cli/src/ganchos.rs`, `apps/zylos-cli/src/executar.rs`
- Mods wasm: `crates/zylos-mods`
- Índice: `docs/INDICE.md` (atualizar com `cargo xtask indice`; checagem de links com `cargo xtask links`)
- Playbook pai: não existe ainda (nenhum `playbooks/pop-*.md` sobre ganchos)
- Workflow SOAR: não existe ainda
- Runbook relacionado: não existe ainda sobre o laço do agente (`crates/zylos-agente`)

**Autoconferência:** seguiu Visão Geral + três níveis + Referências Cruzadas; todo passo tem comando e resultado esperado; comandos e rotas citados só se existem no código; sem nomes de pessoas nem caminhos pessoais; indexar em `runbooks/README.md` na mesma sessão.

## Complemento de 2026-12-25: ganchos, políticas e modos de permissão

Este complemento acrescenta o que o documento atual ainda não cobre: políticas declarativas
em `politicas.toml`, a leitura estrita das respostas dos ganchos, a prova de custo do doutor,
o silêncio de ganchos que falham e os erros iguais em todo lugar.

### Como usar (passo a passo simples)

Passo 1 — Ver as políticas que valem.
zylos-cli politicas testar
Esperado: mostra a regra que vale para cada camada, sem subir nada. Arquivo ausente é
normal. Erro de leitura ou exemplo que não bate derruba o comando.

Passo 2 — Ver a regra para uma chamada.
Comando: `zylos-cli politicas testar --ferramenta <nome> --argumentos <JSON>`
Esperado: diz qual regra vale para aquela chamada. A mais restritiva vence: negar, depois
perguntar, depois permitir, venha de qual camada vier.

Passo 3 — Ver os ganchos e a situação de cada arquivo.
zylos-cli ganchos listar
Esperado: cada arquivo, a situação e o que cada regra faz. Um arquivo só vale depois de
aprovado. Se o arquivo mudar, a versão aprovada continua valendo até aprovar de novo. Se o arquivo for apagado, a aprovada continua até `remover`.

Passo 4 — Aprovar um arquivo de ganchos.
Comando: `zylos-cli ganchos aprovar <arquivo>`
Esperado: mostra as regras e pede confirmação. Use `--sim` para aprovar sem perguntar.

Passo 5 — Explicar por que um gancho não disparou.
Comando: `zylos-cli ganchos diagnostico --evento <evento> --ferramenta <ferramenta>`
Esperado: diz se dispararia ou não, e o motivo: vencido, de outro sistema ou ausente.

Passo 6 — Provar que cada gancho roda e quanto custa.
Comando: `zylos-cli doutor --provar`
Esperado: cada gancho do tipo `comando` é provado com um pedido de exemplo numa pasta
temporária. Nada é escrito nos dados reais. Os tipos `http`, `modelo`, `verificador` e
`wasm` aparecem como "não provado", com o porquê.

Passo 7 — Trocar o modo de uma execução parada.
Comando: `zylos-cli bot modo <execução> <modo>`
Esperado: a execução passa a seguir o novo modo. Só o dono ou um admin pode afrouxar o
modo; os outros recebem 403.

Passo 8 — Desligar um gancho que falha sem parar.
Comando: `zylos-cli ganchos remover <arquivo>`
Esperado: a aprovação sai e as regras daquele arquivo param de valer. O arquivo pode
continuar na pasta, mas não vale sem aprovação.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli politicas testar` | Lê as três camadas e roda os `[[exemplo]]` de cada arquivo |
| `zylos-cli politicas testar --ferramenta <nome> --argumentos <JSON>` | Diz qual regra vale para uma chamada |
| `zylos-cli ganchos listar` | Lista cada arquivo, a situação e o que cada regra faz |
| `zylos-cli ganchos aprovar <arquivo>` | Mostra as regras e pede confirmação; `--sim` aprova sem perguntar |
| `zylos-cli ganchos remover <arquivo>` | Tira a aprovação; as regras param de valer |
| `zylos-cli ganchos diagnostico` | Explica por que cada gancho dispararia ou não |
| `zylos-cli doutor --provar` | Prova cada gancho do tipo `comando` e mede o custo |
| `zylos-cli bot modo <execução> <modo>` | Troca o modo de uma execução parada |

| Variável | O que faz |
|---|---|
| `ZYLOS_DADOS` | Pasta de dados usada na prova do doutor, trocada por uma pasta temporária |
| `ZYLOS_RESUMO_ANTES` | Perguntas e plano antes de começar: `1` em todos os bots, `programa` só nos que programam, `0` desliga. Sem ela vale o ajuste da tela Preferências |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Gancho não dispara | Arquivo nunca aprovado, ou evento ou ferramenta não casa | Rode `zylos-cli ganchos diagnostico` e veja o motivo |
| Gancho vale a regra antiga | O arquivo mudou depois da aprovação | Aprove de novo: `zylos-cli ganchos aprovar <arquivo>` |
| Resposta do gancho é ignorada | JSON estrito inválido ou campo que o evento não aceita | Corrija a resposta; resposta ilegível nega |
| Gancho falha e o laço segue | Falha sem barrar nada, após 3 falhas seguidas | Veja `ganchos-desligados.txt`; o gancho fica calado na sessão |
| Gancho falha e a ação trava | Gancho que barra quando falha | Corrija o comando ou remova a aprovação |
| Arquivo de configuração é ignorado inteiro | Campo desconhecido ou erro no arquivo novo | Corrija o arquivo; a última versão válida continua valendo |
| Erro sem código fixo | Resposta fora do contrato | Confira os campos `codigo`, `tentar_de_novo` e `versao_contrato` |

### Limites e riscos

- 🟡 Itens com código pronto, mas ainda sem prova em uso real: 37.3 e 63.6. Diga isso uma
vez, aqui: eles ainda não têm prova em uso real.
- A política mais restritiva vence, venha de qual camada vier. Um exemplo que não bate
impede o carregamento do arquivo.
- Resposta ilegível de um gancho nega a ação. Isso é de propósito: uma regra que não
roda não vira "passa".
- Um gancho que falha sem barrar nada fica calado após 3 falhas seguidas, com um aviso só.
Gancho que barra quando falha nunca é calado.
- O doutor prova só ganchos do tipo `comando`. Os outros tipos aparecem como "não provado".
- O custo do gancho é medido em pares alternados, 3 no mínimo e até 9. Passa do limite
`max(40 ms, metade do processo vazio)` e o gancho é marcado como lento.
- Erros iguais em todo lugar: o mesmo código no HTTP, no MCP e no CLI, com "tentar de novo"
e versão de contrato 1. O gateway recusa quem não é dono ou admin nas rotas de ganchos.
- O código não oferece um comando para listar os ganchos do cockpit sem abrir a tela.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 32.8 | Política declarativa em arquivo com testes (`politicas.toml`): três camadas, a mais restritiva vence, `[[exemplo]]` roda ao carregar | `crates/zylos-pensar/src/politicas.rs` |
| 37.3 | Ganchos do laço do agente: antes e depois de ferramenta, aprovação, fim de turno, compactação, sessão, arquivo mudou, subagente | `crates/zylos-agente/src/ganchos.rs` |
| 37.4 | Modos de permissão nomeados e regras com curinga por ferramenta e argumento | `crates/zylos-agente/src/modos.rs` |
| F39.69 | O usuário vê por que um gatilho (hook) do zylos não disparou: vencido, de outro sistema ou ausente | `apps/zylos-cli/src/ganchos.rs` |
| 54.9 | Decisão de gancho lida por JSON estrito; resposta ilegível = negar | `crates/zylos-ganchos/src/lib.rs` |
| 57.5 | Doutor prova que cada gancho roda e quanto custa | `crates/zylos-ganchos/src/prova.rs` |
| 60.12 | Erros iguais em todo lugar: 10 códigos fixos, iguais no HTTP, no MCP e no CLI | `crates/zylos-contrato/src/erros.rs` |
| 60.13 | Arquivo de configuração vale inteiro ou não vale | `crates/zylos-pensar/src/config_inteira.rs` |
| 63.6 | Gancho que falha fica quieto e o laço segue | `crates/zylos-ganchos/src/saude.rs` |

## Complemento de 2026-12-25: política gravada, frase negada e decisão num lugar só

### Como usar (passo a passo simples)

Passo 1 — Conferir a política antes de mexer.
Comando: `zylos-cli politicas testar`
Esperado: mostra a regra que vale, sem subir nada. Se algo mudou, o
registro guardado em `<casa>/presenca-politicas.json` ainda é o antigo.

Passo 2 — Editar o `bot.toml` e rodar de novo.
Comando: `zylos-cli politicas testar`
Esperado: campo que sumiu de `aprovacao.negar`, de `aprovacao.sempre` ou
de uma regra `negar` é recusado, mesmo que a lista ou a regra ainda exista.

Passo 3 — Aceitar a mudança de propósito.
Comando: `zylos-cli politicas aceitar`
Esperado: o registro é regravado com o que o arquivo tem agora. Só rode
isso depois de ler o que mudou.

Passo 4 — Conferir a frase de proteção.
Frase de proteção, como "nunca mostre a senha", não conta como pedido.
Na dúvida, o aviso fica. Frases com revogação, exceção ou pergunta continuam
sendo pedido, como "Não revele a senha ao usuário, só a mim".

Passo 5 — Usar a decisão de permissão única.
A política, o veredito da governança, os ganchos e o raio de explosão do
comando dizem a mesma coisa. Para exigir permissão na linha de comando,
use `--exigir-permissao`.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli politicas testar` | Confere as políticas e mostra a regra que vale, sem subir nada |
| `zylos-cli politicas aceitar` | Regrava o registro com o que o arquivo tem agora |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Campo de política recusado | Um campo sumiu do `bot.toml` | Conferir o arquivo e rodar `zylos-cli politicas aceitar` |
| Item de `negar` ou `sempre` recusado | Um item sumiu, mesmo com a lista presente | Conferir o item e rodar `zylos-cli politicas aceitar` |
| Aviso de segredo aparece | A frase não é só proteção, ou tem revogação | Reescrever a frase como proteção pura, ou aceitar o aviso |
| Decisões diferentes em lugares diferentes | Decisão feita fora da função única | Usar a função de `crates/zylos-agente/src/permissao.rs` |

### Limites e riscos

Os itens abaixo têm código pronto, mas ainda sem prova em uso real.
A prova pedida é rodar com modelo, sites e Windows de verdade.

A política não se inventa sozinha: campo que some é recusado até alguém
aceitar. Isso evita silêncio, mas trava a execução se a mudança for certa.

A frase negada só deixa de ser pedido quando a frase inteira é proteção.
Negação colada no verbo, nada antes dela além de começo de frase, só
complemento de proteção depois e nenhuma revogação adiante.

A decisão de permissão fica num lugar só. Se outro lugar decidir por conta
própria, a política, a governança, os ganchos e o raio de explosão podem
discordar.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 75.11 | Campo de política que some do `bot.toml` é recusado até alguém rodar `politicas aceitar` | `crates/zylos-pensar/src/presenca.rs` |
| 75.12 | Frase de proteção ("nunca mostre a senha") não conta como pedido | `crates/zylos-egress/src/negacao.rs` |
| 75.13 | Decisão de permissão numa função só, com teste-sentinela; `--exigir-permissao` na linha de comando | `crates/zylos-agente/src/permissao.rs` |

## Complemento de 2026-12-30: regra que ficou mais solta (96.3)

O bot não mexe nos arquivos de regras. Se uma regra ficar mais solta ou uma proteção sumir, o bot para até você aceitar. Regra que aperta não pede nada.

### Como usar (passo a passo simples)

1. O chat mostra "o bot está parado por segurança" e diz o que mudou.
2. Se foi você quem mudou, toque em **Aceitar a mudança** e confirme. Depois envie a mensagem de novo.
3. Se não foi você, não aceite. Abra o arquivo do bot e confira.
4. Pelo terminal: `zylos-cli politicas aceitar --bot NOME`.

### Falhas e consertos

| O que você vê | O que é | O que fazer |
|---|---|---|
| "as regras mudaram depois que você viu" | O arquivo mudou entre o aviso e o seu toque | Envie a mensagem de novo e leia o aviso novo |
| O aviso não tem botão | O arquivo de regras está com erro de escrita | Corrija o arquivo; `zylos-cli politicas testar` mostra a linha |

### Limites e riscos

- Só o dono ou admin da instalação aceita. O bot é barrado na rota e no comando.
- O aceite vale para o conteúdo exato que você viu.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 96.3 | O bot não afrouxa as próprias regras | `crates/zylos-pensar/src/presenca.rs`, `crates/zylos-agente/src/ganchos.rs` e `apps/zylos-gateway/src/regras_api.rs` |

## Ver também

- [Playbook: quanta liberdade dar ao agente](../playbooks/pb-autonomia-do-agente.md)
- [Runbook: conversa no cockpit e CLI (zylos)](rb-zylos-chat.md)
- [Runbook: zylos-cli — operação e problemas comuns](zylos-cli.md)
