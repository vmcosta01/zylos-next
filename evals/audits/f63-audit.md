# Auditoria isolada da F63 "Lições do CÓRTEX"

| Campo | Valor |
|---|---|
| Data | 2026-12-29 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `8b80f9f0` (lote 78) |
| Escopo | Só a tarefa 63.16, a única da fase cujo aceite pede auditoria isolada |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6; os confirmados que mudam o resultado foram repetidos com teste no `0e9413ce` (PR 660) |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo dos testes. Por isso respondeu "refutado em parte" em todos os itens, e boa parte do que levantou é "não veio o arquivo tal". O veredito que vale é o da coluna "Final" |
| Fora do escopo | As outras 23 tarefas da F63 |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 63.16 | REFUTADO EM PARTE | REFUTADO EM PARTE | `guardas.toml`, `xtask/src/guardas.rs` e `noturno.yml`; ver achados 1 e 2 |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência, só leitura.

## 3. Achados

1. **Média. 63.16 (defeito 278).** O plano pede que cada sabotagem deixe a suíte vermelha na asserção certa. Das 41 guardas de `guardas.toml`, só 8 dizem qual teste tem de falhar. Nas outras 33, qualquer teste vermelho conta como pega. **Aberto.**
2. **Média. 63.16 (defeito 278).** O plano pede portão vermelho quando uma sabotagem passa. No `noturno.yml`, a falha de `cargo xtask guardas --rodar` vira só um aviso, e a rodada segue verde. **Aberto.**

## 4. Becos

- A volta do arquivo original é provada por hash, também quando a rodada é interrompida.

## 5. Situação

O item 63.16 continua 🟡 até as 33 guardas dizerem o teste e o noturno reprovar com guarda morta.

Veredito: REPROVADO no item 63.16.
