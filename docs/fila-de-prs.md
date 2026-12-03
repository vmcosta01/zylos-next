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
   usam modelo.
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
  "teto_dia_usd": 2.0
}
```

O token do GitHub vem de `ZYLOS_GITHUB_TOKEN` (ou `GITHUB_TOKEN`) e nunca vai para arquivo.

## Comandos

| Comando | O que faz |
|---|---|
| `zylos prs preparar <url>` | Clona o repositório na pasta da fila (uma vez). |
| `zylos prs rodar --simular` | Mostra o que faria, sem merge, push, comentário nem rerun. |
| `zylos prs rodar` | Uma rodada de verdade. |
| `zylos prs sim <n>` | Dá o sim para o PR no commit atual dele. |
| `zylos prs nao <n>` | Retira o sim. |
| `zylos prs estado` | Sims, merges conferidos e gasto do dia. |

## Prova de pronto

`crates/zylos-prs/tests/prova_pronto.rs`: 10 PRs num repositório de exemplo, 2 com conflito de
lista e 1 que quebra o teste. A fila entrega 9 no master (8 na primeira rodada e o último
depois do sim), isola o quebrado em 6 testes pela divisão ao meio, resolve os 2 conflitos
atualizando os ramos e não faz nenhum merge sem aprovação.

## Rodada automática e botões (gateway)

Com `<pasta de dados>/prs/config.json` presente, o gateway liga a fila:

- `ZYLOS_PRS_INTERVALO_MIN=30` (mínimo 5) faz uma rodada a cada 30 minutos. Sem a variável,
  a fila só roda quando alguém pede.
- O pedido de sim chega no Telegram com os botões **Pode entrar** e **Agora não**. Só vai
  para os chats listados em `ZYLOS_TELEGRAM_CHATS` (com `*` não vai, porque não há lista de
  quem pode aprovar). O botão leva o commit: se o PR recebeu um commit novo depois do pedido,
  o sim não vale e chega um pedido novo.
- Rotas: `GET /prs/estado`, `POST /prs/rodar` (`{"simular": true}` só mostra) e
  `POST /prs/<n>/nao`. **Não existe rota HTTP para dar o sim**, de propósito: um agente com
  acesso ao gateway poderia aprovar o próprio PR. O sim vem da CLI ou do botão no Telegram.
- Simular não muda nada: nem o estado, nem avisos, nem comentários.

## Ainda não ligado (próximos lotes)

- Botão de sim no cockpit (precisa de confirmação de que é o Victor, não um agente).
- Investigador com modelo (34.5, PR #123) no lugar do investigador básico, e correção proposta
  no próprio PR.
- Conflito de lógica indo para um revisor de outro modelo.
- Teste do lote dentro do sandbox (17.10 a 17.12) em vez de só sem segredos no ambiente.
