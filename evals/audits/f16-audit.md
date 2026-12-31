# Auditoria isolada da F16 "Isolamento por tenant"

| Campo | Valor |
|---|---|
| Data | 2026-12-24 e 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu. Duas passadas: a primeira levantou os achados, a segunda deu a tabela por tarefa |
| Código lido | master `e0896b3d` com o lote 70 (`56aed08a`) e os PRs abertos em 24/12 |
| Escopo | Tarefas 16.1 a 16.11: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. Não houve mutação nem execução com modelo real. O auditor só viu os arquivos anexados |

## 1. Veredito por tarefa

"Auditor" é o veredito da tabela do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 16.1 | NÃO-CONFERÍVEL | NÃO-REFUTADO | `duravel.rs` abre a fixture `tests/fixtures/execucoes_v1.db` |
| 16.2 | NÃO-REFUTADO | NÃO-REFUTADO | `identidade.rs::Identidade`; `rotas_com_identidade.rs` varre os handlers |
| 16.3 | REFUTADO EM PARTE | NÃO-REFUTADO | ver becos; ver achado 1 |
| 16.4 | NÃO-CONFERÍVEL | NÃO-REFUTADO | `arquivos.rs::resolver` prende o caminho na raiz; `espacos_do_tenant` não foi lido |
| 16.5 | NÃO-REFUTADO | NÃO-REFUTADO | `cofre_tenant.rs::Cofres::abrir` deriva a senha por tenant |
| 16.6 | NÃO-REFUTADO | NÃO-REFUTADO | `tokens_pessoais.rs::criar` guarda só o hash |
| 16.7 | NÃO-REFUTADO | NÃO-REFUTADO | `cotas.rs::conferir` por tenant |
| 16.8 | NÃO-REFUTADO | REFUTADO EM PARTE | `acesso.rs::AcessoStore::registrar`; ver achado 2 |
| 16.9 | NÃO-REFUTADO | NÃO-REFUTADO | `agui_api.rs::get_eventos` devolve 404 para outro tenant |
| 16.10 | REFUTADO EM PARTE | NÃO-REFUTADO | ver becos |
| 16.11 | NÃO-CONFERÍVEL | NÃO-CONFERÍVEL | os tetos aparecem no código; o corte de streams não foi lido |

## 2. Comandos rodados

Nenhum teste foi rodado nesta auditoria; os resultados citados no registro são do CI e não foram repetidos.

## 3. Achados

1. **Baixa. 16.3.** Dentro do mesmo tenant, quem só pode ler vê o segredo do webhook de um fluxo (`fluxos_api.rs::get_api`). As execuções de fluxo não guardam dono, então a restrição por dono não vale para elas.
2. **Baixa. 16.8.** Em `auditoria.rs::loja`, se o banco da auditoria não abrir na primeira vez, fica sem auditoria até reiniciar (`OnceCell` guarda o `None`).

## 4. Becos

- Listas de empresas e coleções sem filtro de dono: é por desenho, a lista é do tenant (`do_tenant(&quem.tenant)`) e o registro diz que o leitor do mesmo tenant vê.
- O gatilho de fluxo roda com a identidade do token e a agenda, com a do dono: caminhos diferentes por desenho.
- Corrida ao gravar cotas: descartada, a trava de escrita dura a operação inteira.

## 5. Situação

Só achados baixos. Refutadas em parte: 16.8. Não conferíveis nesta rodada: 16.11. 

Veredito: APROVADO COM RESSALVAS.
