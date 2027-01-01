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
| 63.16 (29/12, lote 78) | REFUTADO EM PARTE | REFUTADO EM PARTE | `guardas.toml`, `xtask/src/guardas.rs` e `noturno.yml`; ver achados 1 e 2 |
| 63.16 (01/01, lote 83) | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Defeito 278 consertado; ver a seção 6 |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência, só leitura.

## 3. Achados

1. **Média. 63.16 (defeito 278).** O plano pede que cada sabotagem deixe a suíte vermelha na asserção certa. Das 41 guardas de `guardas.toml`, só 8 dizem qual teste tem de falhar. Nas outras 33, qualquer teste vermelho conta como pega. **Aberto.**
2. **Média. 63.16 (defeito 278).** O plano pede portão vermelho quando uma sabotagem passa. No `noturno.yml`, a falha de `cargo xtask guardas --rodar` vira só um aviso, e a rodada segue verde. **Aberto.**

## 4. Becos

- A volta do arquivo original é provada por hash, também quando a rodada é interrompida.

## 5. Situação

Em 29/12 o item ficou 🟡, e o veredito foi REPROVADO. A segunda passada está na seção 6.

## 6. Segunda passada, 2027-01-01

O conserto do defeito 278 (`7031ed26`) está no master. O Fable 5.2 leu de novo o `8de42c5f`, numa conversa nova, e o Opus 5.6 conferiu no código e na rodada da madrugada.

- **Achado 1 consertado.** Das 46 guardas de hoje, 44 dizem qual teste tem de falhar. As outras 2 são marcadas como redundantes, com o motivo.
- **Achado 2 consertado.** Uma guarda morta deixa o serviço do `noturno.yml` vermelho.
- **Rodada de verdade.** No noturno de 31/12 (rodada 52889395182, com o conserto), 39 de 41 sabotagens foram pegas e 2 eram redundantes. As 5 guardas mais novas ainda não tinham entrado.
- **Baixa, fica como limite.** A conferência acha o teste pelo nome dentro do crate; dois testes com o mesmo nome em módulos diferentes não são separados.

O item 63.16 passa.

Veredito: APROVADO COM RESSALVAS.
