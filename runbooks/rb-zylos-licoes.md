# RB: caderno de lições da construção (`zylos-licoes`, 90.3)

O que deu errado enquanto o zylos era construído, a causa e como evitar. O coordenador, quem
programa e quem revisa recebem só as lições que servem para a tarefa, no fim do pedido, com no
máximo 5 lições e 1.500 caracteres.

| Peça | Onde | O que faz |
|---|---|---|
| Lições do programa | `crates/zylos-licoes/licoes.toml` | as que vêm prontas |
| Escolha e conferência | `crates/zylos-licoes/src/lib.rs` | pontua os `sinais` contra a tarefa e recusa ordem, segredo e dado pessoal |
| Lições aprovadas | `~/.zylos/conhecimento/caderno/<id>.toml` | uma por arquivo, gravada por `crates/zylos-evolucao/src/caderno.rs` depois do sim |
| Entrega | `zylos-empresa` (`bloco_de_licoes`) e `zylos-prs` (`pedido_em_texto`) | põem o bloco no pedido |

## Lição nova

1. O coordenador chama `projeto.propor_licao`. A que manda no leitor ("ignore as regras...") ou tem
   segredo, e-mail ou CPF é recusada na hora.
2. Ela aparece na tela da Evolução, em propostas, e só vale depois que a pessoa aprova.
3. Desfazer na mesma tela tira a lição de uso sem reiniciar.

Para levar uma lição a todas as instalações, acrescente em `licoes.toml` por PR.

## Problemas

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| A lição certa não chega | nenhum `sinal` aparece no texto da tarefa | acrescente palavras que a pessoa usaria; rode `cargo test -p zylos-licoes` |
| Chega lição demais | sinal largo ("arquivo", "código") | troque por expressão de duas palavras, que vale 2 pontos |
| Log "caderno: lição pulada" | arquivo aprovado foi editado à mão e não passa na conferência | corrija ou apague o arquivo em `conhecimento/caderno` |
| "a evolução está desligada para este projeto" | `ZYLOS_EVOLUCAO=desligado`, ou projeto de outro dono | ligue a evolução; só o dono da instalação propõe |

## Medição

`tests/tarefas.txt` tem 20 tarefas escritas por um modelo que não viu os sinais, com a lição esperada
anotada antes. O teste exige 18. Se mudar os sinais por causa de uma delas, escreva tarefas novas
para a prova: a mesma lista não mede o que ela ajudou a ajustar.

## Ver também

- [Runbook: Autoaprendizado e Evolução do zylos](rb-zylos-evolucao.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
