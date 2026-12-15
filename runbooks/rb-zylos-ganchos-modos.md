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
