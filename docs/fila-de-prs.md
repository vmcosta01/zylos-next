# Fila de PRs do zylos (37.1)

O zylos cuida dos próprios pull requests: tira do rascunho quando o CI fica verde, junta os
prontos em lotes, testa cada lote em cima do master, faz o merge na ordem e avisa o que ficou
para trás. **Nada entra no master sem o sim do Victor ou sem uma regra que ele aprovou antes.**

Código: `crates/zylos-prs`. Comando: `zylos prs`.

## O que acontece numa rodada

1. **Confere o master.** Para cada merge feito pela fila, olha o CI do commit no master. Falha
   passageira é rodada de novo uma vez; falha real faz o zylos abrir um PR de **reversão**
   (que também só entra com o sim).
2. **Quem pode entrar.** Só PRs abertos pelo login do zylos ou pelo Victor, com commits só
   deles, no mesmo repositório (nunca fork) e apontando para o master.
3. **Vigia de CI.** CI rodando: espera. Vermelho por motivo passageiro (rede, fila cancelada,
   runner perdido, tempo esgotado): roda de novo uma vez. Vermelho de verdade (compilação,
   teste, clippy, formatação): o investigador comenta no PR com o motivo e o fim do log, sem
   segredos. O teto de gasto do dia (US$ 2, o mesmo da trilha D) vale para investigações que
   usam modelo. No gateway, o investigador é o do F34.5 (`ci_repair`): diz se é erro de
   código ou instabilidade, onde está (`arquivo:linha`) e o que fazer, sem modelo e sem custo.
   A CLI continua com o investigador básico.
   PR de conserto do próprio zylos ainda precisa da **prova do teste** (85.7): o teste novo falha
   sem o conserto e passa com ele. Prova que não rodou barra o PR, como a recusada.
4. **Rascunho.** PR do zylos com CI verde sai do rascunho sozinho. PR do Victor em rascunho
   fica como está.
5. **Sim ou regra.** O PR entra no lote se tem o sim do Victor **para o commit atual** (um commit
   novo de outra pessoa anula o sim) ou se passa numa regra aprovada. Sem nenhum dos dois, o
   zylos avisa uma vez por commit, em português, o que o PR muda e por que precisa do sim.
6. **Lotes.** Até 5 PRs por lote, do mais antigo para o mais novo. O lote é montado em cima do
   master numa pasta separada e o teste roda sem as chaves no ambiente. Verde: todos entram.
   Vermelho: divide ao meio e testa cada metade (sempre em cima do que já foi aprovado) até
   achar o PR que quebra; ele recebe um comentário com o motivo e não é testado de novo até
   chegar um commit novo. Os outros seguem.
7. **Conflitos.** Conflito em arquivo de lista (CHANGELOG, `docs/trackrecord.d/`, índices de
   docs, `.gitignore`) é resolvido juntando as linhas dos dois lados. Qualquer outro conflito
   (código, ou um lado que mudou linha existente) tira o PR do lote e pede revisão.
8. **Merge.** Squash, na ordem testada, só se o master não mudou durante o teste. Se um PR não
   junta direto porque outro do lote mexeu no mesmo arquivo de lista, o zylos faz merge do
   master no ramo do PR (nunca rebase nem push forçado), o sim passa para esse commit e o merge
   é refeito. Depois apaga o ramo.

## As regras do documento de conceitos, impostas pelo programa

Num repositório cujo master tem `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`, o PR de um bot (aberto com o
login do zylos, ou com a linha `Execucao:` que o programa põe nos commits dos bots) só anda se cumprir o que o documento manda. O bot não precisa lembrar: quem confere é o programa.

| O que se exige | Onde é barrado |
|---|---|
| Não enviar direto para o ramo principal | `git.enviar` recusa (em qualquer repositório) |
| Compilar e testar antes de publicar | `git.enviar` e `github.abrir_pr` não executam enquanto a última mudança não tem teste rodado (em qualquer repositório, quando o bot tem `testes.rodar` e há o que testar) |
| Nenhuma chave nos commits | `git.enviar` recusa e a fila deixa o PR fora (em qualquer repositório). Caminho pessoal, e-mail e id interno barram quando o repositório é público |
| Bloco "o que o Victor precisa olhar" no corpo | `github.abrir_pr` escreve o bloco; a fila deixa fora o PR sem ele |
| Registro novo em `docs/trackrecord.d/` | `github.abrir_pr` recusa; a fila deixa o PR fora |
| Revisão por outro modelo | a fila revisa todo PR de bot, também o que precisa do sim. Se um revisor é o modelo que escreveu (linha `Modelo:` do commit), o PR é bloqueado. Sem `revisao_codigo` configurado, nada entra por regra, e o pedido do sim diz que ninguém revisou |
| Código novo em Rust | a fila pede o sim e diz o motivo |
| Resumo aprovado antes de tarefa grande | o bot que programa começa no modo plano e não muda nada até a pessoa aprovar (em Preferências > Ajustes automáticos dá para valer em todos os bots ou desligar; `ZYLOS_RESUMO_ANTES`, com `1` ou `0`, manda por cima da tela; "teste rápido" na tarefa passa direto) |
| Plano escrito em toda tarefa de programação | o bot que programa não grava arquivo antes de `plano.tarefa` (o que muda, os arquivos e como provar), que outro modelo confere; arquivo fora do plano é recusado ao gravar e ao abrir o PR. Na terceira recusa do outro modelo quem decide é a pessoa. Sem outro modelo configurado o plano vale, e a fila pede o sim (`ZYLOS_REGRAS_TAREFA=0` desliga esta e as duas linhas seguintes no bot) |
| Simplificação antes do PR | `github.abrir_pr` recusa enquanto o `simplificador-codigo` não rodar depois da última mudança. Só documento não precisa; bot que não pode chamar o simplificador abre, e a fila pede o sim |
| Uma conversa nova por tarefa | depois de abrir um PR, a mesma conversa não cria outro ramo nem abre outro PR (continuar o mesmo pode). A fila pede o sim quando a mesma `Execucao:` aparece em dois PRs. Subagente não abre PR |
| Fase só fecha com auditoria | o CI recusa (`cargo xtask trackrecord`); PR de bot que acrescenta exceção em `docs/deriva/trackrecord-base.txt` pede o sim |
| Saber que modelo escreveu | sem a linha `Modelo:` nos commits, a fila pede o sim e diz o motivo |

O sim dado antes de a pessoa saber que não houve revisão, ou que ela bloqueou, não vale; o que vem
depois do aviso vale. PRs do Victor e as reversões abertas pela fila não passam por esta tabela.

## Regras de merge sem perguntar

Ficam em `regras` na configuração. Exemplo "só documentação, até 50 linhas":

```json
{ "nome": "só documentação", "caminhos": ["docs/**"], "max_linhas": 50, "origens": [],
  "aprovada_em": "2026-12-03" }
```

A regra confere cada arquivo do diff (e o nome antigo dos renomeados). Um arquivo fora dos
caminhos tira o PR da regra. Nunca entram sem o sim, mesmo com uma regra `**`:
`.github/**`, ``Cargo.toml`, `Cargo.lock`, `deny.toml` e `rust-toolchain.toml` (em qualquer pasta), `.cargo/`, `scripts/**`,
`*.sh`, `*.ps1`, `*.bat`, `*.cmd`, `build.rs`, o próprio `crates/zylos-prs/**`, e qualquer
caminho com cofre, vault, aprovação, permissão, orçamento, limites, segredo ou secret.

## Configuração

`<pasta de dados>/prs/config.json` (pasta de dados = `ZYLOS_DADOS` ou `~/.zylos`):

```json
{
  "repositorio": "dono/nome",
  "comando_teste": ["cargo", "test", "--workspace"],
  "tempo_limite_min": 60,
  "principal": "master",
  "login_zylos": "login-do-zylos",
  "logins_victor": ["login-do-victor"],
  "regras": [],
  "tamanho_lote": 5,
  "max_testes": 24,
  "max_prs_por_autor": 3,
  "teto_dia_usd": 2.0,
  "exigir_prova_do_teste": true
}
```

O `git push` não recebe o token do zylos: usa o login do GitHub que o git do computador já tem. Sem esse login, o envio do ramo falha.

O token do GitHub vem de `ZYLOS_PRS_GITHUB_TOKEN` e nunca vai para arquivo. O gateway lê essa
variável uma vez, ao subir, e a apaga do ambiente: só a fila, a trilha D e a porta do GitHub usam
o acesso, e as ferramentas dos agentes não o veem. Sem ela, vale `ZYLOS_GITHUB_TOKEN` (ou
`GITHUB_TOKEN`), que também é o das ferramentas `github.*` dos agentes.

## Comandos

| Comando | O que faz |
|---|---|
| `zylos prs preparar <url>` | Clona o repositório na pasta da fila (uma vez). |
| `zylos prs rodar --simular` | Mostra o que faria, sem merge, push, comentário nem rerun. |
| `zylos prs rodar` | Uma rodada de verdade. Com `--jornadas`, repete depois a jornada (48.6) dos PRs prontos que ainda não têm prova no commit atual. |
| `zylos prs sim <n>` | Dá o sim para o PR no commit atual dele. |
| `zylos prs nao <n>` | Retira o sim. |
| `zylos prs conceder <prefixo>... --horas <n>` | Permite publicar só em ramos com esses prefixos, por 1 a 720 horas (padrão 24). |
| `zylos prs concessoes` | Mostra as permissões e se cada uma está valendo, vencida ou revogada. `--desligar` volta a publicar sem prazo. |
| `zylos prs revogar <id>` | Tira a permissão na hora. |
| `zylos prs estado` | Sims, merges conferidos e gasto do dia. |
| `zylos prs jornada <n>` | Repete na sandbox os passos da jornada descritos no PR e comenta a prova (48.6); sai 2 se um passo falha. `--sem-comentar` só grava e mostra; `--tempo` limita cada passo (padrão 600 s). |

## Permissão de publicar com prazo (46.9)

De fábrica a fila publica os ramos dela sem prazo. O primeiro `zylos prs conceder zylos/ --horas 24`
liga a exigência (`<pasta de dados>/prs/concessoes.json`), e daí em diante:

- criar ramo, atualizar o ramo de um PR com o master e abrir a reversão só acontecem em ramo com
  um dos prefixos e dentro do prazo. As reversões usam `zylos/reverte-...`: sem permissão para
  `zylos/`, a fila não abre a reversão quando o master fica vermelho;
- o merge de vários PRs num envio só fica desligado, e cada PR aprovado entra um a um pelo GitHub.
  O merge em si segue dependendo do sim ou da regra, não desta permissão;
- arquivo estragado barra os envios, em vez de liberar.

Depois de `revogar`, ou quando o prazo vence, a exigência continua ligada. Para voltar ao jeito de
fábrica, use `zylos prs concessoes --desligar`.

## Jornada do PR (48.6)

O corpo do PR pode descrever, em passos, como provar que a mudança funciona:

```text
<!-- zylos:jornada -->
### Jornada para conferir
- `./meu-app ola` → `Olá`
- `test -f saida.txt`
- `./meu-app --quebrar` ✗ → `erro:`
<!-- /zylos:jornada -->
```

Cada passo é uma linha de lista com o comando entre crases. `→` seguido de um trecho entre
crases é o texto que a saída precisa conter; `✗` (ou `(falha)`) diz que o comando deve falhar
(código diferente de 0). Até 20 passos. `zylos prs jornada <n>` busca o commit do PR numa
worktree própria (`<dados>/prs/jornadas/<n>`, conferida contra armadilhas antes de rodar), roda
cada passo como Bash na sandbox da escada de executores (`ZYLOS_CODIGO_EXECUTORES`; no nativo,
sem rede e com a pasta do PR como pasta de trabalho), para no primeiro que falha e grava a
prova em `<dados>/prs/jornadas/<n>-<commit>.md`: cada passo com ✅ ou ❌, o motivo, o código de
saída e o fim da saída. `zylos prs rodar --jornadas` faz isso sozinho para os PRs prontos, uma vez por commit. Ainda não tira foto da tela.

## Prova de pronto

`crates/zylos-prs/tests/prova_pronto.rs`: 10 PRs num repositório de exemplo, 2 com conflito de
lista e 1 que quebra o teste. A fila entrega 9 no master (8 na primeira rodada e o último
depois do sim), isola o quebrado em 5 testes pelo trem vermelho (54.12), resolve os 2 conflitos
atualizando os ramos e não faz nenhum merge sem aprovação.

## Rodada automática e botões (gateway)

Com `<pasta de dados>/prs/config.json` presente, o gateway liga a fila:

- `ZYLOS_PRS_INTERVALO_MIN=30` (mínimo 5) faz uma rodada a cada 30 minutos. Sem a variável,
  a fila só roda quando alguém pede.
- O pedido de sim chega no Telegram com os botões **Pode entrar** e **Agora não**. Só vai
  para os chats listados em `ZYLOS_TELEGRAM_CHATS` (com `*` não vai, porque não há lista de
  quem pode aprovar). O botão leva o commit: se o PR recebeu um commit novo depois do pedido,
  o sim não vale e chega um pedido novo.
- Rotas: `GET /prs/metricas` (51.6: medianas da fila por risco e os PRs que pedem atenção),
  `GET /prs/estado` (inclui `pedidos`, os PRs verdes esperando o sim),
  `POST /prs/rodar` (`{"simular": true}` só mostra), `POST /prs/<n>/nao` e
  `POST /prs/<n>/pedir` (manda de novo o pedido com os botões no Telegram; não aprova).
- O único sim por HTTP é `POST /prs/<n>/sim-janela`, que exige o segredo do cabeçalho
  `x-zylos-janela`. Sem ele, um agente com acesso ao gateway poderia aprovar o próprio PR.
  No app de desktop, o botão Aprovar abre uma janela de confirmação do sistema; só o app tem
  o segredo que a rota sim-janela exige (novo a cada partida, passado ao gateway embutido e
  apagado do ambiente dele). Fora isso, o sim vem da CLI ou do botão no Telegram.
- Simular não muda nada: nem o estado, nem avisos, nem comentários.
- A janela mostra título e commit lidos do gateway (nunca da página), abre uma por vez e
  espera 5 s entre uma e outra. "Pedir no Telegram" aceita um pedido por PR a cada minuto.

### Limite da janela do desktop

O segredo da janela fica na memória do app de desktop e do gateway. Um processo que rode
com o mesmo usuário do Windows poderia lê-lo de lá e aprovar sem a janela. Apagar a variável
do ambiente impede só a herança pelos processos filhos. A proteção completa vem com os
agentes isolados do PC (17.10). O botão do Telegram não depende disso: ele roda em outro
aparelho.

## Revisor de conflito

Quando um PR tem conflito de lógica (no teste do lote ou na hora do merge), a fila lê os trechos
em conflito sem mexer na pasta da fila (`git merge-tree --write-tree`, git 2.38 ou mais novo) e
pede a um modelo, diferente do que escreveu o PR, uma explicação: o que o master mudou, o que o
PR mudou e uma sugestão de junção. A explicação vai no comentário do conflito. O revisor **nunca
resolve nem envia nada**; a decisão é sempre humana.

- Opcional: sem `"revisor"` na configuração, o comentário sai sem explicação.
- Cada explicação entra no gasto do dia; com o teto (`teto_dia_usd`) gasto, o comentário diz
  que a explicação fica para outro dia.
- O mesmo conflito no mesmo commit é explicado uma vez só. Ao simular, o revisor não é chamado.
- A chave vem da variável de ambiente indicada, nunca do arquivo, e é mascarada na resposta e
  nos erros. Se a variável faltar, o revisor fica desligado e o motivo aparece no relatório.

No `config.json` (API compatível com OpenAI, terminando em `/v1`):

```json
"revisor": {
  "api": "https://provedor.exemplo/v1",
  "modelo": "nome-do-modelo-revisor",
  "variavel_chave": "ZYLOS_REVISOR_CHAVE",
  "custo_por_revisao_usd": 0.05
}
```

## Revisão de código por dois modelos (F58, F50)

Com `"revisao_codigo"` na configuração, cada PR que entraria por regra (e todo PR de bot, onde há o
documento de conceitos) passa antes por dois
revisores de modelos diferentes (autor e auditor), às cegas: só o diff, sem a conversa de quem
escreveu (um teste planta um marcador na conversa e prova que ele não chega ao revisor, 50.9).

```json
"revisao_codigo": {
  "api": "https://provedor.exemplo/v1",
  "variavel_chave": "ZYLOS_REVISAO_CHAVE",
  "modelo_autor": "modelo-a",
  "modelo_auditor": "modelo-b",
  "custo_por_revisao_usd": 0.10,
  "copias": 2,
  "lente_autor": "compreensao",
  "lente_auditor": "critico"
}
```

- **Gravidade (50.1):** cada achado é bloqueador, maior ou detalhe; só detalhe aprova. Elogio ou
  desculpa sem achado é descartado, e o elogio dentro de um achado sai do texto (50.10).
- **Duas rodadas limpas (50.4):** o PR só entra depois de duas rodadas seguidas sem nada que
  bloqueie. Se o teto do dia não cobrir a segunda, ela fica para quando houver saldo.
- **Revisão cega (58.9):** o revisor recebe o título e o diff, nunca a defesa do autor. Uma escolha
  que parece erro deve ser explicada num comentário do próprio código, que ele lê.
- **Rascunho do próprio zylos (D.10):** o PR de uma melhoria que o zylos abriu (linha
  `Melhoria: <id>` no corpo) só sai de rascunho com três revisões limpas do commit atual, de duas
  famílias de modelo, ou com o seu sim. A terceira usa `"modelo_terceiro"`; sem ele, o rascunho
  espera o sim.
- **Cópias (50.7):** `"copias": 2` pede duas revisões independentes de cada papel e junta os
  achados (cada cópia custa uma revisão; o teto do dia precisa cobrir as duas, senão o papel é
  pulado sem gastar). Uma cópia que não revisou não deixa a outra aprovar sozinha.
- **Lentes (50.5):** `lente_autor` e `lente_auditor` escolhem onde o revisor olha: `zoom_out`,
  `compreensao`, `critico`, `prontidao`, `codigo`, `estrutura`, `estilo` (só detalhe) ou
  `triz` (nunca bloqueia). Os textos ficam em `crates/zylos-prs/lentes/`.
- **Triagem do autor (50.3):** `zylos prs triar <pr> <id> consertar|contestar|escalar|recusar
  --motivo "..."`. Contestação aceita (a próxima rodada com os dois revisores não repete o
  achado) vira lição; perdida avisa o Victor. Escalar e recusar deixam o achado bloqueando.
- **Laço com parada (50.4):** na 5ª rodada sem 2 limpas seguidas, ou quando um achado novo cai
  em cima de um conserto, o Victor é avisado.

## Trem (F54)

- **Verde de verdade (54.13):** vale só a tentativa mais nova de cada check; verde com zero
  testes rodados é **ZERO-RUN** e bloqueia; falha da máquina do CI (comando sumido, disco
  cheio, 429) não culpa o PR.
- **Master vermelho congela (54.14):** lote e merges esperam até o master voltar ao verde;
  aviso uma vez por commit e outro na volta.
- **Regra da árvore (54.11):** commit novo que só mexe em `CHANGELOG.md`, `docs/TRACKRECORD.md`
  ou `docs/trackrecord.d/` (lista em `arquivos_carimbo`) reaproveita o verde anterior. O sim
  continua preso ao commit.
- **Carimbo na hora do merge (54.11):** depois de um lote, a fila abre o PR
  `zylos/carimbo/<commit>` que junta os `docs/trackrecord.d/<n>.md` no TRACKRECORD (apagando os
  copiados) e põe `- #n título` em `## [Não lançado]` do CHANGELOG. Ele passa pela fila como
  qualquer PR (precisa do sim). Se ele não sair (permissão vencida, forja fora do ar), os PRs ficam
  em `sem_carimbo` no estado e a rodada seguinte tenta de novo. `"carimbar_no_merge": false` desliga.
- **CI que não começa (79.2):** check que passa de 120 minutos na fila sem nenhuma máquina
  pegá-lo é cancelado e rodado de novo uma vez; se a fila vencer outra vez, vira aviso
  ("não é teste reprovado, é falta de máquina") e nada entra. Muda com
  `"prazo_ci_fila_min"`; 0 desliga.
- **Issues (57.15):** com `"cuidar_issues": true`, a cada commit novo do master a fila aponta a
  issue repetida, avisa a que foi corrigida (`fix: #N`) e a fecha quando a correção sai numa
  versão. Um comentário só, editado no lugar; se o dono falou depois, ela não mexe. Desligado por
  padrão, porque fala e fecha em público.
- **Trem vermelho (54.12):** com os nomes dos testes que falharam, uma nova tentativa só com
  eles; passou = instável (vai para `instaveis` no estado); falhou de novo = prefixos do lote
  apontam o culpado. Uma vez por dia o pior instável é avisado e, com 2 falhas ou mais, entra
  na lista da trilha D como conserto pequeno.

## Ainda não ligado (próximos lotes)

- Botão de sim no cockpit (precisa de confirmação de que é o Victor, não um agente).
- Investigador com modelo (34.5, PR #123) no lugar do investigador básico, e correção proposta
  no próprio PR.
- Teste do lote dentro do sandbox (17.10 a 17.12) em vez de só sem segredos no ambiente.
