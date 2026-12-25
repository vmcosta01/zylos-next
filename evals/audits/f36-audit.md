# Auditoria isolada da F36 "Laço de melhoria"

| Campo | Valor |
|---|---|
| Data | 2026-12-24 e 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu. Duas passadas: a primeira levantou os achados, a segunda deu a tabela por tarefa |
| Código lido | master `e0896b3d` com o lote 70 (`56aed08a`) e os PRs abertos em 24/12 |
| Escopo | Tarefas 36.1 a 36.9: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. Não houve mutação nem execução com modelo real. O auditor só viu os arquivos anexados |

## 1. Veredito por tarefa

"Auditor" é o veredito da tabela do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 36.1 | NÃO-REFUTADO | REFUTADO EM PARTE | `seletor.rs::anonimizar` e `selecionar` fazem o que dizem; ver achado 1 |
| 36.2 | NÃO-REFUTADO | NÃO-REFUTADO | juiz fora do ar vira `Indecisivo` em `portao.rs` |
| 36.3 | NÃO-REFUTADO | REFUTADO EM PARTE | `tripwire_gabarito` e a recusa de `Execucao::Direto`; ver achado 2 |
| 36.4 | NÃO-CONFERÍVEL | NÃO-REFUTADO | `laco.rs` lê e grava as lições; os testes do crate passaram (seção 2) |
| 36.5 | NÃO-REFUTADO | NÃO-REFUTADO | `orcamento.rs::OrcamentoLaco` |
| 36.6 | NÃO-REFUTADO | NÃO-REFUTADO | `contabilidade.rs::conferir` |
| 36.7 | NÃO-REFUTADO | REFUTADO EM PARTE | `superficie.rs::validar`; ver achado 1 |
| 36.8 | NÃO-REFUTADO | REFUTADO EM PARTE | `bench_modos.rs` mede os dois modos; ver achado 1 |
| 36.9 | NÃO-CONFERÍVEL | NÃO-REFUTADO | `laco.rs` chama `retomada::retomar`; os testes do crate passaram (seção 2) |

## 2. Comandos rodados

No master `e0896b3d`, com `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`:

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-evolucao` | 367 passaram, 0 falhas |

## 3. Achados

1. **Média. 36.1, 36.7 e 36.8.** `seletor.rs`, `superficie.rs` e `modo_por_dominio` têm código e testes, mas nada no programa os chama. O laço de melhoria roda sem o seletor cego, sem a superfície declarada e sem escolher o modo pelo domínio.
2. **Baixa. 36.3.** `isolamento::limpar_ambiente` só é chamada em teste. O registro já avisa que nenhum avaliador do crate cria processo.

## 4. Becos

- "A ordem não é embaralhada": descartado, ordenar pelo hash com semente embaralha de forma repetível.

## 5. Situação

Nenhum achado alto. Refutadas em parte: 36.1, 36.3, 36.7, 36.8. 

Veredito: APROVADO COM RESSALVAS; os achados médios viram conserto.
