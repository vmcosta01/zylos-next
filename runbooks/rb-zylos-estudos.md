# RB: estudo de repositório que diz quanto leu (`zylos-estudos`, 90.4)

Um bot estuda o código de um repositório público e o programa conta o que ele leu. O estudo só se
chama "analisado" quando cada parte citada teve 80% dos bytes de código lidos e toda parte do
repositório teve ao menos um arquivo lido inteiro. Abaixo disso, sai como "triagem".

| Peça | Onde | O que faz |
|---|---|---|
| Mapa, rastro e veredito | `crates/zylos-estudos/src/` | lista o código, soma os bytes entregues e confere os trechos |
| Ferramentas `estudo.*` | `crates/zylos-ferramentas/src/estudos.rs` | abrir, ler, concluir, ver a fila e avisar de fase aprovada |
| Bot pronto | `crates/zylos-empresa/bots-prontos/estudioso-repositorios/` | faz o estudo de ponta a ponta |
| Estudos guardados | `~/.zylos/estudos/<tenant>/<id>.json` | veredito, conta por parte, versão e fases vistas |
| Em andamento | `~/.zylos/estudos/<tenant>/abertos/<id>/` | cópia do código e o que já foi lido |

Nada do repositório é executado: o clone passa pela verificação de armadilhas e só os arquivos de
código são copiados. Vale o teto de tamanho de `ZYLOS_SKILLS_CLONE_MAX_MB` (200 MB).

## Fase nova aprovada

`estudo.fase_aprovada` pede o sim da pessoa, anota a fase e devolve à fila os estudos descartados do
mesmo assunto que não a conheciam. `estudo.fila` mostra quais. Refazer o estudo com o mesmo nome
tira ele da fila. A lista de assuntos é fechada (`Assunto`, em `crates/zylos-estudos/src/arquivo.rs`).

## Problemas

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| Leu tudo e saiu "triagem" | arquivo com mais de 2 MB ou que não é texto conta como não lido, ou uma parte ficou sem arquivo inteiro | veja `estudo.mapa`; a resposta de `estudo.concluir` diz o que falta |
| Trecho recusado | a linha não foi lida ou o texto não é o daquela linha | releia com `estudo.ler` e cite a linha certa |
| "já existe um estudo aberto com outro endereço" | o nome foi usado para outro repositório | use outro nome ou apague a pasta em `abertos` |
| O bot não vê o trecho inteiro | `ZYLOS_RETENCAO` ou o limite de resultado do bot corta abaixo de 12.000 caracteres | tire o corte de `estudo.ler`: o que é cortado contaria como lido |

## Ver também

- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](rb-zylos-skills.md)
