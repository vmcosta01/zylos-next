# Notas de leitura do portão e do laço (71.27)

O que o portão de avaliação e o laço de melhoria fazem no master `8b80f9f0`, já com o PR #660. Cada afirmação diz o
arquivo e a função. Os caminhos sem pasta são de `crates/zylos-evolucao/src/`.

A ordem pedida pelo item original, notas revisadas por outra pessoa antes de mexer no código, não
foi cumprida: a primeira versão destas notas saiu junto com a mudança da F71.

## 1. Como um candidato é medido

- Cada caso roda até `k` vezes (padrão 3) e só passa se passar em todas; na primeira falha o caso
  para. `portao.rs`, `placar` e `Regras::default`.
- Uma rodada que passou de forma suspeita (`contaminada`) conta como falha e aparece à parte.
  `portao.rs`, `Placar::somar`.
- Caso em que o juiz falha sai da conta e guarda o motivo. `portao.rs`, `Placar::indisponivel`.
- O conjunto vazio é a mesma medida sem o texto da skill. `portao.rs`, `placar_vazio`; no avaliador
  com modelo, `proponente.rs`, `AvaliadorModelo::rodar_vazio`. Se nenhum caso foi medido, o portão
  segue sem ele e o log avisa: `portao.rs`, `medir_vazio`.

## 2. O que faz o portão recusar

Tudo em `portao.rs`, `decidir_com_vazio`, nesta ordem. `decidir` é a mesma função sem o conjunto
vazio.

1. O juiz tem o mesmo nome de quem propôs.
2. A mesma edição (superfície, módulo e texto, em `chave`) já foi recusada.
3. O grupo de falhas alvo tem menos casos que o mínimo (padrão 2).
4. A edição passa do teto de linhas da rodada, que cai ao longo das rodadas (`teto_de_edicoes`).
5. O texto cita um caso de avaliação ou traz regra feita para ele (`critico`).
6. Proposta e avaliação gastam mais tokens que o teto (padrão 60.000).
7. Alguma rodada disse "pronto" sem prova.
8. A base e o candidato foram medidos em conjuntos de tarefas diferentes.
9. Um caso que passava deixou de passar. Conta também o caso em que o juiz só falhou com o
   candidato.
10. O ganho, taxa nova menos taxa atual nos casos comuns, não passa da banda de ruído (padrão
    0,017).
11. Com o conjunto vazio medido, a taxa nova não é maior que a dele; empate recusa.

Entre os passos 8 e 9, se o juiz falhou em mais da metade dos casos, o resultado é indecisivo, e
não recusado. O indecisivo não entra na lista de recusados nem gasta a paciência: `portao.rs`,
`Laco::registrar`.

## 3. O que o laço faz em volta

- Retoma do ponto salvo se os casos são os mesmos, e mede o conjunto vazio uma vez, só com a regra
  ligada e sem medida guardada. `laco.rs`, `rodar_laco`.
- Com a regra do vazio ligada, para antes de propor se a base conhecida já passa em todos os casos.
  `laco.rs`, `rodadas`.
- Esconde do avaliador o nome e a autoria dos candidatos. `laco.rs`, `as_cegas`.
- No modo paralelo, todos enfrentam a mesma base e só o de maior ganho é adotado. No sequencial, cada
  aceito vira a base do próximo. `modos.rs`, `rodar_paralelo` e `rodar_sequencial`.
- Para depois de 3 rodadas seguidas sem ganho ou no fim das rodadas (`portao.rs`,
  `Laco::deve_parar`), ou quando o dinheiro do laço acaba (`laco.rs`, `rodadas`).
- O laço só avisa quem o chamou do texto adotado (`adotar`). Quem propõe a gravação da skill é o
  gateway, no fim: `apps/zylos-gateway/src/evolucao_api.rs`, depois de `rodar_laco`.
- A regra do vazio vem desligada; `ZYLOS_PORTAO_VAZIO=1` liga. `portao.rs`,
  `Regras::vazio_do_ambiente`.

## 4. O que ainda falta

- O laço não desfaz sozinho uma mudança que piorou depois de gravada. Desfazer é um `git revert` à
  parte: `conhecimento.rs`, `desfazer`.
- Um avaliador que não sabe medir sem a skill (o padrão de `Avaliador::rodar_vazio`, em `portao.rs`)
  deixa a regra do vazio sem efeito.
- A fidelidade mínima só vale em `portao.rs`, `avaliar`. O laço decide por `modos.rs`, que não passa por ela. O teste
  anti-sorte (F44.12), ligado por `ZYLOS_ANTI_SORTE=1`, vale nos dois: `rodar_paralelo` e `rodar_sequencial`, em
  `modos.rs`, chamam `portao.rs`, `conferir_sorte`. Sem nenhum caso separado, ele não julga: `portao.rs`, `sem_sorte`.
