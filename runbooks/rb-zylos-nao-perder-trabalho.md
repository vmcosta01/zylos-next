# Runbook: o zylos não perde trabalho (`crates/zylos-posse`, F39.15, F39.20, F39.31, F39.38, F39.42, F39.43, F39.51, F39.105 e 34.17)

## Para que serve

Nove proteções contra perder arquivo, conversa ou resposta quando algo cai no meio.

| Item | O que protege | Onde está |
| --- | --- | --- |
| F39.15 | O primeiro pedido a um modelo já respeita os limites dele, sem consultar a rede. | `crates/zylos-pensar/src/ficha_modelo.rs` |
| F39.20 | Uma parte do "cérebro" que falha sai sozinha; a conversa segue sem ela. A busca (`memoria`) e a gravação na memória (`gravacao_memoria`) aparecem separadas. Com o modelo de busca lento, a lembrança é gravada na hora e só o vetor termina depois; a busca por significado que passa de 8 s segue só com as palavras. | `crates/zylos-agente/src/degradacao.rs` |
| F39.31 | Uma pasta de trabalho só é apagada por quem a criou. | `crates/zylos-posse/src/dono.rs` |
| F39.38 | Duas tarefas ao mesmo tempo não continuam a mesma sessão do Claude Code ou do Codex. | `crates/zylos-ferramentas/src/agentes_externos/sessoes.rs` |
| F39.42 | Uma queda no meio da gravação não estraga as linhas seguintes do histórico. | `crates/zylos-egress/src/jsonl.rs` |
| F39.43 | Uma conversa de projeto muito longa abre lendo só as últimas 200 mensagens. | `crates/zylos-empresa/src/indice_chat.rs` |
| F39.51 | Restaurar backup, desinstalar e curar banco guardam o que havia antes. | `crates/zylos-posse/src/troca.rs` |
| F39.105 | A prévia de um pedido de aprovação não vai para o disco, nem no evento da tela; é refeita ao religar. As que versões antigas gravaram saem na primeira abertura do banco. | `crates/zylos-agente/src/nao_duravel.rs` |
| 34.17 | Um envio de arquivo que caiu continua de onde parou. O nome pode ter espaço e acento. | `apps/zylos-gateway/src/tus_api.rs` |

## Comandos e variáveis

| Comando ou variável | O que faz |
| --- | --- |
| `zylos-cli doutor` | Mostra a linha "cérebro", com a parte que caiu, o motivo e desde quando. |
| `zylos-gateway dados restaurar <arquivo.zip>` | Só conta o que faria, com cada pasta que trocaria, e sai com erro. Nada muda. |
| `zylos-gateway dados restaurar <arquivo.zip> --sim` | Restaura. Recusa se o gateway estiver no ar. No Windows, "a pasta de dados está em uso" quer dizer que algum programa ainda a segura: feche o zylos e repita. A pasta anterior fica em `<pasta>.antes-<data>`, e os bots que estavam fora dela, em `bots.antes-<data>`. |
| `zylos-cli desinstalar --sim --apagar-dados` | Renomeia a pasta de dados para `<pasta>.apagada-<data>`. |
| `zylos-cli desinstalar --sim --apagar-dados --sem-copia` | Apaga a pasta de dados de vez. |
| `ZYLOS_TUS_MAX_MB` | Maior arquivo do envio retomável (padrão 4096). |
| `ZYLOS_ARQUIVOS_MAX_MB_POR_TENANT` | Cota de arquivos (padrão 1024). O que falta chegar dos envios abertos já conta. |

## Problemas comuns

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| Sobrou uma pasta em `.zylos/worktrees` e o log diz "sem marca de dono". | A pasta foi criada antes desta versão ou por outro programa. | Confira se há trabalho nela e apague à mão. |
| Apareceu uma pasta `<nome>.guardada-<data>`. | A fila de PRs achou no lugar dela uma pasta que não era sua, e a pôs de lado. | Confira o conteúdo e apague à mão se não servir. |
| "a sessão … já está sendo usada por outra conversa". | Outra tarefa está continuando a mesma sessão do agente externo. | Espere a outra terminar ou comece uma sessão nova. |
| O doutor mostra uma parte do cérebro caída. | A parte falhou ou passou do prazo no último uso. Ela sai da lista quando voltar a funcionar. | Se persistir, veja o log do gateway pelo nome da parte. |
| O envio responde 409. | O `Upload-Offset` não é o que já chegou, ou já existe um arquivo com o nome. | Pergunte com `HEAD` e continue dali, ou mude o nome. |
| O envio responde 404 depois de um dia. | Envio parado há mais de 24 h é apagado. | Comece de novo. |
| O modelo recusa o pedido por excesso de `max_tokens`. | O modelo não tem ficha, ou é servido por um intermediário com limites próprios. | Ponha `max_saida` na ficha do provedor. |

## Limites

- A ficha embutida vale só para Anthropic, OpenAI e DeepSeek no endereço oficial. Foi conferida em 25/12/2026.
- A trava de sessão vale dentro de um processo do gateway.
- As pastas `.antes-`, `.apagada-` e `.guardada-` não são apagadas sozinhas.
- O envio retomável está no gateway; o aplicativo do celular ainda não o usa.

## Ver também

- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](rb-zylos-skills.md)
