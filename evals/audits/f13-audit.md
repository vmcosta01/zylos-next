# Auditoria isolada da F13 "Fundação contínua"

| Campo | Valor |
|---|---|
| Data | 2026-12-24 e 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu. Duas passadas: a primeira levantou os achados, a segunda deu a tabela por tarefa |
| Código lido | master `e0896b3d` com o lote 70 (`56aed08a`) e os PRs abertos em 24/12 |
| Escopo | Tarefas 13.1 a 13.11: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. Não houve mutação nem execução com modelo real. O auditor só viu os arquivos anexados |

## 1. Veredito por tarefa

"Auditor" é o veredito da tabela do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 13.1 | NÃO-REFUTADO | NÃO-REFUTADO | `ci.yml::test-windows` roda os testes dos crates com `--no-fail-fast` |
| 13.2 | NÃO-REFUTADO | REFUTADO EM PARTE | `testes.rs::pode_usar_docker` pula com mensagem; ver achado 1 |
| 13.3 | NÃO-REFUTADO | NÃO-REFUTADO | `ci.yml::test-docker` usa `ZYLOS_EXIGIR_DOCKER=1` e prova a falha com `DOCKER_HOST` inválido |
| 13.4 | NÃO-REFUTADO | NÃO-REFUTADO | os exemplos existem e afirmam resultado; ver achado 3 |
| 13.5 | NÃO-REFUTADO | NÃO-REFUTADO | `regras.rs::sem_simulacao_escondida` |
| 13.6 | NÃO-REFUTADO | NÃO-REFUTADO | `estado.rs::readme_e_estado_md_batem_com_o_toml` |
| 13.7 | NÃO-REFUTADO | REFUTADO EM PARTE | o noturno existe, tem teto de custo e artefato; ver achado 2 |
| 13.8 | NÃO-REFUTADO | NÃO-REFUTADO | `caos.rs::caos_durante_a_chamada_ao_modelo` mata o processo e confere efeito único |
| 13.9 | NÃO-REFUTADO | NÃO-REFUTADO | `ci.yml::security-audit` roda `cargo deny` |
| 13.10 | NÃO-REFUTADO | NÃO-REFUTADO | `xtask/src/icones.rs` e `capturas.rs` no lugar dos scripts |
| 13.11 | NÃO-REFUTADO | NÃO-REFUTADO | `deny.toml` sem a exceção antiga |

## 2. Comandos rodados

Nenhum teste foi rodado nesta auditoria; os resultados citados no registro são do CI e não foram repetidos.

## 3. Achados

1. **Baixa. 13.2.** Só existe `exige_docker!`. O equivalente para cgroups não existe, e `test_create_limiter_auto_fallback` (`crates/zylos-agent-shield/src/resource_limiter.rs`) não avisa quando o ambiente não permite.
2. **Baixa. 13.7.** O registro diz 03:00, OpenAI e Anthropic. O `noturno.yml` roda às 22:23 UTC, com a chave da GhostCLI. O texto do registro ficou velho; o comportamento é o desejado hoje.
3. **Baixa. 13.4.** O exemplo 01, com modelo real, não confere se a resposta está certa, só que houve resposta.

## 4. Becos

Nenhuma suspeita descartada.

## 5. Situação

Só achados baixos. Refutadas em parte: 13.2, 13.7. 

Veredito: APROVADO COM RESSALVAS.
