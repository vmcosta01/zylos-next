# Auditoria isolada da F58 "Confiança verificável"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu. A primeira resposta do 58.10 veio travada, repetindo uma frase, e o pedido foi refeito |
| Código lido | master `8de42c5f` (lote 83) |
| Escopo | Tarefas 58.1 a 58.15: linhas do TRACKRECORD (como alegação) e trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6; o do 58.5 foi repetido com o zylos ligado |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo de todos os testes. Por isso quase tudo voltou "refutado em parte", e boa parte é "não veio o arquivo tal". O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 58.1 | REFUTADO EM PARTE | NÃO-REFUTADO | O nome é comparado em minúsculas, então `AGENTS.override.md` é pego; o rustup só lê `rust-toolchain` e `rust-toolchain.toml` |
| 58.2 | REFUTADO EM PARTE | NÃO-REFUTADO | Revisor automático conta como aprovação sem pessoa, e o juiz de risco usa o modelo do agente: as duas regras estão escritas em `contaminacoes.rs` |
| 58.3 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Dependência nova muda o `Cargo.lock`, que obriga a mudar `.github/manifesto.sha256`, que é superfície. O CI confere se a explicação existe, e não se ela é boa |
| 58.4 | REFUTADO EM PARTE | NÃO-REFUTADO | `worktree.rs` busca para a quarentena, audita e só depois cria o ramo |
| 58.5 | REFUTADO EM PARTE | REFUTADO EM PARTE | Ver achado 1. O histórico de mensagens, também apontado, passa por `tela::limpar` |
| 58.6 | REFUTADO EM PARTE | NÃO-REFUTADO | O erro é mostrado e reprova; parar de descer atrás dele não deixa nada passar |
| 58.7 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | A conferência vale para o arquivo inteiro que cita `self-hosted`. Ver achado 2 |
| 58.8 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Guarda marcada como redundante traz o motivo escrito no catálogo, mas a mutação não prova esse motivo |
| 58.9 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Silêncio não fecha achado. Se o revisor repetir o mesmo achado com gravidade menor na mesma rodada, ele deixa de barrar |
| 58.10 | NÃO-REFUTADO | NÃO-REFUTADO | O auditor tentou marcas parecidas, lista de números e "Mitiga" com "Corrige" no mesmo PR, e tudo foi pego. O passo roda no CI (`xtask travas`) |
| 58.11 | REFUTADO | NÃO-REFUTADO, com ressalva | Fonte que é o próprio arquivo mudado é recusada também só pelo nome. A classificação conta asserts: trocar um forte por um fraco, um por um, não é pego |
| 58.12 | REFUTADO EM PARTE | NÃO-REFUTADO | `GoalStore` usa `Mutex`; a regra do `unsafe` está no workspace, e só os plugins em WASM, que são de fora dele, não a herdam; o Miri rodou verde |
| 58.13 | REFUTADO | NÃO-REFUTADO | Revisão terminada e sem achados é aprovação, como pedido; texto vazio, cortado ou ilegível não conta. Bloqueador sem prova continua barrando, como "maior" |
| 58.14 | REFUTADO EM PARTE | NÃO-REFUTADO | Linha da base que some é apontada, mesmo que outra apareça duas vezes |
| 58.15 | REFUTADO EM PARTE | NÃO-REFUTADO | O hash dos arquivos do defensor, antes e depois de cada fase, está em `zylos-redteam/src/lib.rs`, que o auditor não viu |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência, o gateway do lote 83 ligado a um modelo por roteiro, pedindo a gravação de um arquivo com caractere de direção no nome (achado 1).

## 3. Achados

1. **Média. 58.5.** O pedido de aprovação leva os argumentos da ferramenta sem passar por `tela::limpar`. Os escapes de terminal saem escapados pelo JSON, mas os caracteres de direção (U+202E) chegam inteiros ao cockpit, e o nome de um arquivo pode aparecer trocado para quem aprova. Vale também para os argumentos da chamada, a prévia e as perguntas em `agui.rs`. Conserto escrito e repetido com o zylos ligado: a API, a caixa de aprovações, os eventos e a tela mostram o caractere marcado, e o arquivo sai com o nome original. Ainda fora do master.
2. **Baixa. 58.7.** `manifesto.rs` só olha workflows `.yml`; um `.yaml` ficaria de fora do manifesto e da regra de prender ações por SHA. Hoje não existe nenhum. Aberto.

## 4. Becos

- 58.4: a pasta vazia de ganchos tem nome aleatório por processo.
- 58.9: sem a base lida, a chave do veredito fica com esse campo vazio; não achei o caso em que isso libera um PR.

## 5. Situação

O item 58.12, que só esperava esta auditoria, passa. O 58.5 depende de o conserto do achado 1 entrar.

Veredito: APROVADO COM RESSALVAS.
