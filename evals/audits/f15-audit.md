# Auditoria isolada da F15 "Aprovações"

| Campo | Valor |
|---|---|
| Data | 2026-12-24 e 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu. Duas passadas: a primeira levantou os achados, a segunda deu a tabela por tarefa |
| Código lido | master `e0896b3d` com o lote 70 (`56aed08a`) e os PRs abertos em 24/12 |
| Escopo | Tarefas 15.1 a 15.9: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. Não houve mutação nem execução com modelo real. O auditor só viu os arquivos anexados |

## 1. Veredito por tarefa

"Auditor" é o veredito da tabela do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 15.1 | NÃO-REFUTADO | REFUTADO EM PARTE | o tipo tem todos os campos; ver achado 1 |
| 15.2 | NÃO-CONFERÍVEL | REFUTADO EM PARTE | `hash_equivalencia` é usada; ver achado 2 |
| 15.3 | NÃO-REFUTADO | NÃO-REFUTADO | `live-comm/src/approval.rs` usa o tipo canônico |
| 15.4 | NÃO-REFUTADO | NÃO-REFUTADO | `approvals_api.rs::create_approvals_router` tem `/aprovacoes` e os nomes antigos |
| 15.5 | NÃO-CONFERÍVEL | NÃO-REFUTADO | `regras.rs::alvo_cobre`; os testes do crate passaram (seção 2) |
| 15.6 | NÃO-CONFERÍVEL | NÃO-CONFERÍVEL | `bots.rs::SecaoAprovacao` tem o prazo; o vigia e o lembrete não foram lidos |
| 15.7 | NÃO-CONFERÍVEL | NÃO-REFUTADO | `listar_grupos` e `decidir_grupo`; os testes do crate passaram (seção 2) |
| 15.8 | NÃO-REFUTADO | NÃO-REFUTADO | `vinculos.rs::codigo` e `link_assinado.rs::assinar` |
| 15.9 | NÃO-CONFERÍVEL | NÃO-REFUTADO | o crate `zylos-task-durability` não existe mais no workspace |

## 2. Comandos rodados

No master `e0896b3d`, com `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`:

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-approval` | 54 passaram, 0 falhas |

## 3. Achados

1. **Média. 15.1.** Quando um bot abre um pedido de aprovação, `motivos`, `nivel` e `canal_origem` ficam vazios. Só `catalogo_operacoes.rs` preenche motivos e canal. A pessoa decide sem ver por que o zylos perguntou.
2. **Média. 15.2.** `politica::decidir`, `Nivel`, `RegraDeNivel`, `resultado_http` e `erro_permanente` só são usados nos testes do próprio arquivo.

## 4. Becos

- Falsificar `decidido_por` pelo corpo do pedido: descartado, `api_auth.rs` sobrescreve o valor e há teste.

## 5. Situação

Nenhum achado alto. Refutadas em parte: 15.1, 15.2. Não conferíveis nesta rodada: 15.6. 

Veredito: APROVADO COM RESSALVAS; os achados médios viram conserto.
