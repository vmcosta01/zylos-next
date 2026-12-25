# Auditoria isolada da F14 "Governança no laço"

| Campo | Valor |
|---|---|
| Data | 2026-12-24 e 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu. Duas passadas: a primeira levantou os achados, a segunda deu a tabela por tarefa |
| Código lido | master `e0896b3d` com o lote 70 (`56aed08a`) e os PRs abertos em 24/12 |
| Escopo | Tarefas 14.1 a 14.10: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. Não houve mutação nem execução com modelo real. O auditor só viu os arquivos anexados |

## 1. Veredito por tarefa

"Auditor" é o veredito da tabela do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 14.1 | NÃO-REFUTADO | NÃO-REFUTADO | `governanca.rs::GovernancaEgress::decidir`; o laço não estava no anexo |
| 14.2 | NÃO-REFUTADO | NÃO-REFUTADO | `lib.rs::Perfil::novo` define o envio para fora por efeito |
| 14.3 | NÃO-REFUTADO | NÃO-REFUTADO | `varredura.rs::varrer`; o nome `check_json` do plano mudou, a função é a mesma |
| 14.4 | NÃO-REFUTADO | REFUTADO EM PARTE | `livro.rs::LivroGateway::do_ambiente` usa arquivo e cofre; ver achado 2 |
| 14.5 | NÃO-REFUTADO | REFUTADO EM PARTE | grava só hashes, sem texto puro; ver achado 1 |
| 14.6 | NÃO-REFUTADO | REFUTADO EM PARTE | `rastro.rs::spans` leva o hash da evidência; ver achado 3 |
| 14.7 | NÃO-REFUTADO | NÃO-REFUTADO | `injecao.rs::avaliar`; o envoltório no laço não estava no anexo |
| 14.8 | NÃO-REFUTADO | NÃO-REFUTADO | `evidence_api.rs::create_evidence_router`; ver achado 4 |
| 14.9 | NÃO-REFUTADO | NÃO-REFUTADO | `main.rs::Commands::Evidencias` |
| 14.10 | NÃO-CONFERÍVEL | NÃO-REFUTADO | os testes de `zylos-independent-verifier` passaram (seção 2) |

## 2. Comandos rodados

No master `e0896b3d`, com `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`:

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-independent-verifier` | 22 passaram, 0 falhas |

## 3. Achados

1. **Média. 14.5.** Toda entrada do livro nasce com `dono: None` (`crates/zylos-agente/src/governanca.rs`). O livro prova o que foi feito, mas não por ordem de quem.
2. **Média. 14.4.** `LivroGateway::rotacionar` (`apps/zylos-gateway/src/livro.rs`) só é chamado em teste. Não há rota nem comando para trocar a chave do livro.
3. **Média. 14.6.** `redigir` tira segredos e chaves de API, mas não CPF, cartão nem e-mail. Com um coletor externo configurado, esses dados vão em `zylos.argumentos`. Sem coletor, nada sai.
4. **Baixa. 14.8.** A rota que verifica o livro carrega todas as entradas na memória.

## 4. Becos

- Argumentos de ferramentas locais não passam pela conferência de saída: é por desenho, só o que vai para fora passa.

## 5. Situação

Nenhum achado alto. Refutadas em parte: 14.4, 14.5, 14.6. 

Veredito: APROVADO COM RESSALVAS; os achados médios viram conserto.
