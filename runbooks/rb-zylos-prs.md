# Runbook — o zylos cuidando dos próprios PRs (fila de merge)

## Visão Geral

Este runbook explica como o zylos abre, acompanha e faz o merge dos próprios PRs no GitHub, sem equipe de plantão: uma pessoa (o Victor) que não programa decide só os "sim" e olha os relatórios. A fila de merge vive no crate `crates/zylos-prs` e a CLI no `apps/zylos-cli/src/prs.rs`. Uma rodada da fila: confere o master, vigia o CI, separa quem pode entrar (sim ou regra aprovada), testa em lotes, faz o merge na ordem e avisa o que ficou para trás. Tudo em um clone dedicado em `<dados>/prs/repo`, nunca na pasta de trabalho da pessoa.

- Entrada: PRs abertos pelo próprio zylos ou pelo Victor (nunca de fork), contra o master.
- Saída: merges no master, relatório da rodada, avisos (Telegram ou cockpit) e PR de carimbo com CHANGELOG/TRACKRECORD.
- Configuração: `<dados>/prs/config.json` (veja `docs/fila-de-prs.md` para o modelo). Estado: `<dados>/prs/estado.json`. Token: `ZYLOS_GITHUB_TOKEN` (ou `GITHUB_TOKEN`).

**Componentes**: `crates/zylos-prs/src/ciclo.rs` (rodada completa), `crates/zylos-prs/src/fila.rs` (lotes com divisão ao meio), `crates/zylos-prs/src/ci.rs` (vigia de CI), `crates/zylos-prs/src/estado.rs` (sims e gasto do dia), `crates/zylos-prs/src/git.rs` (clone e worktree da fila), `crates/zylos-prs/src/carimbo.rs` (PR de carimbo), `crates/zylos-prs/src/conflitos.rs` (conflitos simples), `apps/zylos-cli/src/prs.rs` (subcomandos `zylos prs`).

## Nível Senior

Decisões de arquitetura e por quê:

- **Trem de lotes**: o lote inteiro (padrão: 5 PRs) é testado em cima do master. Verde: todos entram na ordem. Vermelho: o lote é dividido ao meio até achar o PR culpado, que volta para o autor com o motivo; os outros seguem.
- **Carimbo separado**: os PRs não mexem em `CHANGELOG.md` nem em `docs/TRACKRECORD.md`; cada PR escreve `docs/trackrecord.d/<número>.md` e a fila abre UM PR de carimbo depois de cada lote, que junta os registros e acrescenta linhas na seção `## [Não lançado]` do CHANGELOG. Isso evita que dois PRs briguem pelo fim do mesmo arquivo.
- **Regra da árvore (54.11)**: commit novo que só mexe em arquivos de carimbo reaproveita o verde do commit anterior, sem esperar CI novo.
- **Congelamento (54.14)**: se o master fica vermelho por falha real (não passageira nem da máquina do CI), a fila congela e abre a reversão (que também precisa do sim). Quando o master volta ao verde, a fila destrava.
- **Falha de CI**: passageira (rede, runner perdido) roda de novo UMA vez; real vai para o investigador de CI vermelho (34.5); problema da máquina do CI não é culpa do código. Verde com zero testes rodados é falha ZERO-RUN (54.13).
- **Testes instáveis (54.12)**: um lote vermelho ganha exatamente uma nova tentativa só dos testes que falharam; passou, eram instáveis. Falhou de novo, os mesmos testes rodam em cada prefixo do lote e o primeiro prefixo vermelho aponta o culpado.
- **Prova do teste (85.7)**: num PR de conserto do próprio zylos (`fix/...` ou título de conserto), a fila roda só os testes novos duas vezes na pasta dela: com o conserto têm de passar; com o código de antes e os testes do PR, têm de falhar. Teste que passa sem o conserto, ou conserto sem teste novo, é recusado. Prova que não rodou (não compilou, estourou o tempo, comando ausente) conta como configuração errada e também barra. A pasta da fila volta ao commit do PR no fim, mesmo quando o teste é interrompido. A decisão fica em `crates/zylos-prs/src/prova_do_teste.rs`.
- **Conflitos**: arquivo-lista em que cada PR só acrescenta linhas (CHANGELOG, trackrecord, índices) é resolvido sozinho juntando as linhas; conflito de código ou de lógica vai para revisão/comentário, nunca é resolvido sem pessoa.
- **Sim preso ao commit**: o "sim" do Victor vale só para o commit que ele viu; push novo de outra pessoa invalida o sim. Se o próprio zylos atualiza o ramo (merge do master e conflito simples), o sim é transferido para o commit novo.
- **Custo**: investigador e revisor de conflito gastam de um teto por dia (padrão: US$ 2) registrado no estado.
- **Segurança**: só PRs do zylos ou do Victor no mesmo repositório (nunca fork); o teste do lote roda com pasta pessoal isolada e sem segredos no ambiente; todo texto que sai é mascarado (`seguranca::mascarar`); nada força push.
- Alternativa rejeitada: merge um a um sem lote — gastaria uma rodada de CI por PR; o lote com divisão ao meio acha o culpado com poucos testes.

## Nível Pleno

Subcomandos do `zylos prs` (todos existentes em `apps/zylos-cli/src/prs.rs`):

| Subcomando | O que faz |
|---|---|
| `zylos prs preparar --url https://...` | Clona o repositório na pasta da fila (uma vez), em `<dados>/prs/repo`. |
| `zylos prs rodar` | Uma rodada da fila: CI, sim/regras, lotes, merge e conferência do master. |
| `zylos prs rodar --simular` | Só mostra o que faria: sem merge, push, comentário nem rerun. |
| `zylos prs sim <numero>` | Dá o sim do Victor para o PR entrar no master, preso ao commit atual dele. |
| `zylos prs nao <numero>` | Retira o sim de um PR. |
| `zylos prs estado` | Mostra sims, merges conferidos e gasto do dia. |
| `zylos prs pre-push <remoto> <url>` | Gancho pre-push (F54.2): recusa push com caminho pessoal, id interno ou segredo. |
| `zylos prs instalar-guarda` | Instala o gancho pre-push da F54.2 no repositório da pasta atual. |

Variáveis de ambiente:

| Variável | Papel |
|---|---|
| `ZYLOS_GITHUB_TOKEN` | Token do GitHub da fila (aceita `GITHUB_TOKEN` como alternativa). |
| `ZYLOS_PRS_INTERVALO_MIN` | Intervalo entre rodadas automáticas da fila. |
| `ZYLOS_PRS_BASE` | Configuração base da fila. |
| `ZYLOS_PRS_SEGREDO_JANELA` | Segredo da janela de "sim automático" dos PRs. |
| `ZYLOS_PR_INTERVALO_MIN` | Intervalo do cuidador de PRs. |

Rotas do gateway para acompanhar de fora:

- `POST /prs/rodar` — dispara uma rodada.
- `GET /prs/estado` — estado atual da fila.
- `POST /prs/:numero/pedir` — pedir o sim para um PR.
- `POST /prs/:numero/sim-janela` — aprovar pela janela de sim.
- `POST /prs/:numero/nao` — negar um PR.

Configuração mínima do `<dados>/prs/config.json`: `repositorio` (`dono/nome`), `comando_teste` (ex.: `["cargo", "test", "--workspace"]`), `login_zylos` e `logins_victor`. Opcionais: `api`, `tempo_limite_min`, os campos da fila (`principal`, regras de merge aprovadas, limite de PRs abertos, teto de gasto, `higiene_aceitos`, `exigir_prova_do_teste`, que já vem ligado).

Solução de problemas:

| Sintoma | O que olhar |
|---|---|
| "sem configuração em...prs/config.json" | Faltou criar o arquivo; veja `docs/fila-de-prs.md`. |
| "repositorio deve ser dono/nome" | `repositorio` mal escrito no `config.json`. |
| Fila congelada no relatório | Master vermelho por falha real; a fila abre a reversão e espera o verde. |
| Sim não vale mais | Chegou push novo de outra pessoa; dar o sim de novo para o commit atual. |
| "os testes novos passam mesmo sem o conserto" (85.7) | O teste não pega o defeito. Mude o teste até ele falhar no código de antes e envie um commit novo. |
| "sem o conserto, os testes não chegaram a rodar" (85.7) | O teste usa algo que só existe no conserto, então não compila no código de antes. Escreva-o pela porta que já existia. A fila tenta de novo no dia seguinte ou no próximo commit. |
| PR barrado por higiene do diff | O PR mexe em `rust-toolchain.toml`, `.cargo/` ou cria `build.rs` fora dos caminhos em `higiene_aceitos`. |

## Nível Júnior

Passo a passo para o Victor (ou para o próprio agente zylos executando o procedimento). Cada passo diz entrada, comando e saída esperada.

**Gate 0 — primeira configuração (uma vez):**

1. Guarde o token do GitHub na variável `ZYLOS_GITHUB_TOKEN` (entrada: token pessoal; saída: variável no ambiente).
2. Crie `<dados>/prs/config.json` com `repositorio`, `comando_teste`, `login_zylos`, `logins_victor` (entrada: os dados; saída: arquivo criado).
3. Clone o repositório na fila:
`zylos prs preparar --url https://github.com/dono/nome`
Espera-se: mensagem de clone concluído e pasta `<dados>/prs/repo` criada.
4. No clone de trabalho, instale o gancho pre-push:
`zylos prs instalar-guarda`
Espera-se: mensagem de instalação; a partir daí `zylos prs pre-push` roda sozinho a cada push e recusa caminho pessoal, id interno ou segredo.

**Gate 1 — rodada manual (quando quiser ver a fila trabalhar):**

5. Rode sem efeito primeiro:
`zylos prs rodar --simular`
Espera-se: relatório em português dizendo o que a fila faria (merges, avisos, carimbo), sem mudar nada.
6. Se o relatório está de acordo, rode de verdade:
`zylos prs rodar`
Espera-se: relatório com os merges feitos (ou o motivo de cada PR ter ficado de fora) e o número do PR de carimbo, se aberto.

**Gate 2 — dar ou tirar o sim (decisão humana):**

7. Veja quem está esperando:
`zylos prs estado`
Espera-se: lista de sims dados, merges conferidos e o gasto do dia em dólares.
8. Para liberar um PR verde (o argumento é o número do PR):
`zylos prs sim <numero>`
Espera-se: confirmação de que o sim ficou preso ao commit atual do PR.
9. Para recusar (o argumento também é o número do PR):
`zylos prs nao <numero>`
Espera-se: sim retirado; o PR não entra até um novo `zylos prs sim <numero>`.

**Gate 3 — o que a fila faz sozinha (não mexer):**

10. A fila congelou? O relatório diz "congelada" porque o master ficou vermelho de verdade. Espera: a fila já abriu a reversão, que precisa do seu sim; quando o master volta ao verde, o relatório avisa que destravou.
11. Trem vermelho? A fila divide o lote ao meio, roda uma nova tentativa dos testes falhos e aponta o PR culpado; o culpado volta para o autor com o motivo e os outros entram.
12. Conflito de lista (CHANGELOG, trackrecord)? Resolvido sozinho juntando as linhas. Conflito de código? Ninguém resolve sem pessoa: o PR recebe comentário explicando (nunca resolve nem envia nada).
13. Falha passageira de CI? Roda de novo uma vez sozinha. Segunda falha: vai para o investigador e é avisada.
14. Cada lote que entra gera um PR de carimbo (junta `docs/trackrecord.d/<n>.md` no TRACKRECORD e as linhas no CHANGELOG). Esse PR é como os outros: precisa do verde e do sim/regra para o merge.

**Escalonamento**: qualquer coisa que o relatório não explica, rode `zylos prs rodar --simular` de novo e leia o motivo citado; persistindo, veja o estado do CI no PR no GitHub. Não existe comando de depuração além destes ainda.

## Referências Cruzadas

- Código: `crates/zylos-prs/src/ciclo.rs`, `crates/zylos-prs/src/fila.rs`, `crates/zylos-prs/src/ci.rs`, `crates/zylos-prs/src/estado.rs`, `crates/zylos-prs/src/git.rs`, `crates/zylos-prs/src/carimbo.rs`, `crates/zylos-prs/src/conflitos.rs`, `crates/zylos-prs/src/seguranca.rs`, `apps/zylos-cli/src/prs.rs`.
- Modelo de configuração: `docs/fila-de-prs.md`.
- Índice geral: `docs/INDICE.md` (atualizar com `cargo xtask indice`).
- Não existe playbook pai nem workflow SOAR correspondente a este runbook ainda; quando existirem, ligue-os aqui e no `runbooks/README.md`.
