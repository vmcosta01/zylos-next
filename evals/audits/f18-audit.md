# Auditoria isolada da F18 "Estado persistente"

| Campo | Valor |
|---|---|
| Data | 2026-12-24 e 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu. Duas passadas: a primeira levantou os achados, a segunda deu a tabela por tarefa |
| Código lido | master `e0896b3d` com o lote 70 (`56aed08a`) e os PRs abertos em 24/12 |
| Escopo | Tarefas 18.1 a 18.8: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. Não houve mutação nem execução com modelo real. O auditor só viu os arquivos anexados |

## 1. Veredito por tarefa

"Auditor" é o veredito da tabela do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 18.1 | NÃO-REFUTADO | NÃO-REFUTADO | `dados.rs::caminho_em` usa `casa_zylos`; a mudança dos bancos antigos roda na subida |
| 18.2 | NÃO-REFUTADO | NÃO-REFUTADO | `dados.rs::abrir_bancos` abre tudo em arquivo |
| 18.3 | NÃO-CONFERÍVEL | NÃO-REFUTADO | os testes de `zylos-migracoes` passaram (seção 2) |
| 18.4 | NÃO-REFUTADO | NÃO-REFUTADO | `backup.rs::fazer` usa `VACUUM INTO`; `restaurar` recusa versão mais nova. Ver achado 1 |
| 18.5 | NÃO-REFUTADO | NÃO-REFUTADO | `cockpit_servido.rs::pasta_do_ambiente` |
| 18.6 | NÃO-REFUTADO | NÃO-REFUTADO | `cockpit_servido.rs::csp_para` gera a CSP com `sha256` |
| 18.7 | NÃO-REFUTADO | NÃO-REFUTADO | `encerramento.rs::checkpoint_dos_bancos`; ver achado 2 |
| 18.8 | NÃO-CONFERÍVEL | NÃO-CONFERÍVEL | `saude.rs` não estava no anexo |

## 2. Comandos rodados

No master `e0896b3d`, com `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`:

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-migracoes` | 12 passaram, 0 falhas |

## 3. Achados

1. **Média. 18.4 e 63.11.** A cópia automática existe, mas nasce desligada e só liga pela variável `ZYLOS_BACKUP_A_CADA_HORAS`. Nenhuma tela ou comando da CLI liga ou avisa. A cópia manual e a de antes de atualizar funcionam.
2. **Baixa. 18.7.** O checkpoint ao desligar só cobre os bancos na raiz da pasta de dados.

## 4. Becos

- A CSP ser sobrescrita por outra camada: descartado, a função usada não troca um valor já posto.

## 5. Situação

Nenhum achado alto. Não conferíveis nesta rodada: 18.8. 

Veredito: APROVADO COM RESSALVAS; os achados médios viram conserto.
