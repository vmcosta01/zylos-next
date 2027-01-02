# Runbook: decisor em sombra (`crates/zylos-decisor`, F77.1-77.5, 77.7, 77.10 e 77.11)

## Para que serve

Um modelo pequeno ("decisor") observa seis pontos de decisão do zylos (roteador, juiz, detector de injeção, triagem de mensagens, triagem de PRs e risco de comando) e grava o que teria escolhido ao lado da escolha das regras. As regras continuam decidindo. Com os desfechos reais anotados, o portão compara o decisor com as regras (acerto e calibração) antes de qualquer troca. Detalhes em `docs/decisor.md`.

## Configuração

- `ZYLOS_DECISOR=sombra` no gateway liga a observação. Sem isso, nada roda e nada é gravado.
- `ZYLOS_DECISOR_BOT` escolhe o bot cujo cérebro responde (padrão `decisor`); o modelo é o do `bot.toml` dele. Os nomes mudam: `zylos-cli provedores modelos ghostcli` mostra os que o provedor oferece hoje; escolha um pequeno e barato.
- Registros: arquivos `decisor-AAAA-MM-DD.jsonl` na pasta de dados `decisor`. O estado de cada caso passa pela máscara de segredos e dados pessoais antes de sair da máquina.

## Comandos

- `zylos decisor portao`: placar por ponto (acerto, Brier, calibração) e veredito (poucos dados, manter, trocar, só opinião).
- `zylos-cli decisor casos`: os casos sem desfecho, do mais novo ao mais velho (`--ponto juiz`, `--todos`, `--limite 50`, `--json`).
- `zylos-cli decisor anotar <id> <opção>`: diz qual era a opção certa de um caso. Anotar de novo troca a resposta; id ou opção que não existe é recusado.
- `zylos decisor exportar`: grava treino, validação, manifesto e descartes para treinar o próximo decisor.
- `zylos-cli decisor exemplos criar --pasta P --pares 20 --modelos m1,m2`: pedidos para inventar situações em pares.
- `zylos-cli decisor exemplos rotular --pasta P --professores p1,p2,p3`: lê `P/respostas/criar-*.md` e grava os pedidos de nota.
- `zylos-cli decisor exemplos juntar --pasta P --saida S`: junta as notas e grava treino, validação, manifesto, descartadas e medidas.
- `zylos-cli decisor comparar --casos validacao.jsonl --atual a.jsonl --nova b.jsonl --modo quantizacao`: diz se a versão nova serve; termina com erro se não.
- `zylos-cli decisor noite`: uma noite do decisor (erros, exemplos novos, treino, troca). Desligado até existir `noite.toml`; para rodar toda noite, agende este comando no Agendador de Tarefas ou no cron.

As respostas dos modelos vão para `P/respostas/`, com o mesmo nome do pedido. Detalhes em `docs/decisor.md` (77.5).

## Problemas comuns

- **Nenhum arquivo aparece.** Confira `ZYLOS_DECISOR=sombra` e se o bot do decisor existe; sem cérebro o gateway segue sem a sombra.
- **Muitos casos com `erro`.** O modelo demorou mais de 60 s ou respondeu fora do formato. A sombra atende até 8 casos ao mesmo tempo e descarta o excesso quando a fila de 256 enche, sem atrasar o caminho principal.
- **`exemplos juntar` avisa que faltam respostas.** O caso com menos de dois professores sai. Refaça o pedido que falta e rode `juntar` de novo; ele relê tudo.
- **Muitos descartes `fora_do_pretendido`.** O modelo que inventou e os professores entendem o critério de modo diferente: leia `descartadas.json` e ajuste `criterio` em `exemplos_textos.rs`.
- **A noite diz "O treino parou depois de três falhas iguais".** Leia `noites/<rodada>/treino/treino.log`. Ela volta a treinar quando os exemplos ou a `receita` mudarem.
- **A noite diz "não entrou".** Algum ponto piorou ou nenhum provou ganho; o motivo está em `manha.md`. A versão que valia continua.
- **Voltar a uma versão anterior.** Ainda não há comando; a versão promovida não responde a nada antes da 77.8.
- **O portão diz "poucos dados".** Faltam desfechos anotados: são precisos ao menos 200 casos com desfecho por ponto. No ponto `juiz`, o pedido que foi até a pessoa se anota sozinho quando ela aprova ou nega; decisão por regra ou por prazo vencido não conta. Nos outros pontos, anote com `decisor anotar`.
- **Pontos de segurança.** Juiz, injeção e risco de comando nunca passam a ser decididos só pelo decisor: o veredito máximo ali é "só opinião".

## Complemento de 2026-12-25: decisor

### Como usar (passo a passo simples)

1. Ligue a observação no gateway com `ZYLOS_DECISOR=sombra`. A variável é lida ao iniciar o gateway.
2. Confira se o bot do decisor existe. O padrão é `decisor`.
3. Se quiser outro bot, use `ZYLOS_DECISOR_BOT`.
4. Deixe o zylos rodar. As regras continuam decidindo.
5. O decisor só registra o que teria escolhido.
6. Anote os desfechos reais: `zylos-cli decisor casos` mostra os que faltam e `zylos-cli decisor anotar <id> <opção>` grava. Os pedidos do juiz que a pessoa aprova ou nega já entram sozinhos.
7. Quando houver desfechos anotados, rode `zylos-cli decisor portao`.
8. Para treinar o próximo decisor, rode `zylos-cli decisor exportar`.

### Comandos, variáveis e falhas

| Comando | O que faz |
| --- | --- |
| `zylos-cli decisor portao` | Mostra o placar por ponto e o veredito. |
| `zylos-cli decisor casos` | Lista os casos que ainda não têm desfecho. |
| `zylos-cli decisor anotar <id> <opção>` | Grava a opção certa de um caso. |
| `zylos-cli decisor exportar` | Grava `treino.jsonl`, `validacao.jsonl` e `manifesto.json`. |

| Variável | O que faz |
| --- | --- |
| `ZYLOS_DECISOR=sombra` | Liga a observação no gateway. É lida ao iniciar o gateway. |
| `ZYLOS_DECISOR_BOT` | Escolhe o bot do decisor. O padrão é `decisor`. |

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| Nenhum arquivo aparece. | `ZYLOS_DECISOR=sombra` não está ligado ou o bot não existe. | Confira a variável e o bot. |
| Muitos casos com `erro`. | O modelo demorou mais de 60 s ou respondeu fora do formato. | Confira o bot e a GhostCLI. A sombra atende até 8 casos ao mesmo tempo e descarta o excesso quando a fila de 256 enche, sem atrasar o caminho principal. |
| O portão diz "poucos dados". | Faltam desfechos anotados. | Anote os desfechos reais com `zylos-cli decisor anotar`. |
| A fila enche. | A fila tem 256 lugares e até 8 casos ao mesmo tempo. | Deixe o excesso ser descartado sem atrasar o caminho principal. |

### Limites e riscos

- O desfecho automático só existe no ponto `juiz`, e só quando uma pessoa decidiu o pedido. O que o juiz negou sozinho fica sem desfecho até alguém anotar.
- O decisor não decide sozinho nos pontos de segurança.
- Juiz, injeção e risco de comando ficam só como opinião.
- O estado passa pela máscara de segredos antes de sair da máquina.
- O portão precisa de ao menos 200 casos com desfecho por ponto.
- Itens 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| 77.1 | Encaixe de "decisor" trocável em Rust: recebe o estado do caso e as opções e devolve probabilidades, sem bloqueio. Ligado nos 6 pontos. | `crates/zylos-decisor` |
| 77.2 | Primeiro decisor sem custo pela GhostCLI: Claude Opus 5.6 responde com as probabilidades. | `crates/zylos-decisor/src/chat.rs` e `apps/zylos-gateway/src/decisor_sombra.rs` |
| 77.3 | Guarda cada decisão real e o que aconteceu depois como dado de treino, anonimizado. | `crates/zylos-decisor/src/registro.rs` |
| 77.4 | Portão de avaliação: compara o decisor com as regras de hoje em acerto e calibração. | `crates/zylos-decisor/src/portao.rs` e `crates/zylos-evolucao/src/decisor.rs` |
| 77.5 | Exemplos inventados em pares contrafactuais, com alvos suaves dados por três modelos. | `crates/zylos-decisor/src/exemplos.rs` e `apps/zylos-cli/src/decisor_exemplos.rs` |
| 77.7 | Calibração e comparação de versões; falta quantizar o modelo de verdade. | `crates/zylos-decisor/src/previsao.rs` e `crates/zylos-evolucao/src/decisor_versoes.rs` |
| 77.10 | Noite do decisor; falta rodar com o treino de verdade. | `apps/zylos-cli/src/decisor_noite.rs` |
| 77.11 | Um decisor por ponto; faltam os adaptadores treinados. | `crates/zylos-decisor/src/especialistas.rs` |

## Ver também

- [Runbook: memória, fatos, perfil, notas, sincronização (zylos)](rb-zylos-memoria-do-bot.md)
- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](rb-zylos-modelos-e-gasto.md)
