# Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-agente`, `crates/zylos-pensar`, `crates/zylos-ferramentas`, `crates/zylos-evolucao`, `crates/zylos-ganchos`, `crates/zylos-prs`, `apps/zylos-gateway`, `apps/zylos-cli`, `apps/zylos-daemon`, `apps/zylos-desktop`

## 1. O que é

O zylos guarda o trabalho em camadas para poder voltar atrás sem refazer tudo. Antes de uma ferramenta mudar um arquivo, o gateway guarda como ele era. Cada execução fica gravada num banco local, com um checkpoint por passo, para retomar depois de uma queda. Ações externas, como enviar um e-mail, usam uma chave estável para não mandar o mesmo efeito duas vezes.

O laço do agente também tem regras de código para não travar nem prometer e não fazer. Ele confere se a entrega declarada existe antes de terminar, detecta repetições e erros seguidos, e espera pela hora de reset da cota do provedor em vez de martelar. Quando o gateway cai, o supervisor sobe de novo e o laço de melhoria retoma de onde parou.

## 2. Nível Júnior: passo a passo

### Voltar atrás nos arquivos

1. Abra o chat e use `/desfazer`. Isso volta os arquivos da última execução ao passo 0.
2. Se o chat não responder, pare e peça ajuda. Não rode outro comando por conta própria.

### Ver uma execução antiga

1. Rode `zylos-cli execucao listar`. Escolha o id da execução.
2. Rode `zylos-cli execucao descrever <ID>`. Isso mostra os detalhes sem abrir uma execução viva e sem tocar o banco.
3. Se o comando não mostrar nada, pare e peça ajuda.

### Exportar e importar uma conversa

1. Rode `zylos-cli sessao listar`. Escolha o id da sessão.
2. Rode `zylos-cli sessao exportar <ID>`. As chaves e senhas saem trocadas.
3. Para trazer de volta, rode `zylos-cli sessao importar <ARQUIVO>`. A sessão volta como a primeira do chat daquele bot.
4. Se o comando falhar, pare e peça ajuda.

### Ver laços de melhoria pausados

1. Rode `zylos-cli evolucao lacos`. Isso lista os laços pausados.
2. Eles retomam sozinhos na próxima volta, de onde pararam.
3. Se quiser descartar um, rode `zylos-cli evolucao lacos --descartar <DESCARTAR>`.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | Para que serve |
|---|---|
| `zylos-cli execucao listar` | Lista as execuções mais recentes |
| `zylos-cli execucao descrever <ID>` | Mostra os detalhes de uma execução pelo id |
| `zylos-cli sessao listar` | Lista as sessões guardadas no gateway |
| `zylos-cli sessao exportar <ID>` | Exporta a sessão num arquivo JSON, com segredos mascarados |
| `zylos-cli sessao importar <ARQUIVO>` | Importa um arquivo exportado como sessão nova no topo |
| `zylos-cli sessao renomear <ID> <NOME>` | Dá um nome à sessão |
| `zylos-cli sessao link <ID>` | Mostra o link que abre a sessão no app |
| `zylos-cli evolucao lacos` | Lista laços de melhoria pausados |
| `zylos-cli evolucao lacos --descartar <DESCARTAR>` | Descarta um laço pausado |
| `zylos-cli evolucao desfazer [COMMIT]` | Desfaz um commit, ou o que mudou sozinho hoje com `--hoje` |
| `zylos-cli status` | Confere o gateway e a saúde dos subsistemas |
| `zylos-cli servico estado` | Mostra se o serviço está instalado e rodando |

### Rotas do gateway

| Rota | Para que serve |
|---|---|
| `GET /api/v1/execucoes/:id/pontos` | Lista os arquivos mudados, em que passo, se foram criados e se dá para voltar |
| `POST /api/v1/execucoes/:id/voltar` | Volta ao passo pedido: `"o_que": "codigo"`, `"conversa"` ou `"tudo"` |
| `GET /api/v1/threads/:id/exportar` | Exporta a sessão num arquivo portátil |
| `POST /api/v1/threads/importar` | Abre um arquivo exportado como thread nova, no topo |
| `GET /api/v1/evolucao/lacos` | Lista os laços de melhoria pausados |
| `POST /api/v1/evolucao/lacos/:id/descartar` | Descarta um laço pausado |
| `GET /api/v1/health` | Saúde do gateway, usada pelo supervisor |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_EXECUCOES_DB` | Caminho do banco de execuções; `desligado` desliga a gravação |
| `ZYLOS_THREADS_DB` | Caminho do banco de threads; padrão `<pasta de dados>/threads.db` |
| `ZYLOS_PONTOS` | `desligado` desliga os checkpoints de arquivos |
| `ZYLOS_PACIENCIA_PROVEDOR_S` | Quanto uma execução espera um provedor fora do ar; padrão 1800 (30 min); `0` desliga toda a espera e ela falha na hora |
| `ZYLOS_PACIENCIA_COTA_S` | Quanto ela espera quando o provedor diz a hora de volta; padrão 21600 (6 h) |
| `ZYLOS_EVOLUCAO` | `desligado` não liga; `observar` só propõe; vazio ou `sozinho` liga no nível 1 |
| `ZYLOS_EVOLUCAO_LACO` | Liga o laço de melhoria ocioso |
| `ZYLOS_BRIEFING` | `1` exige briefing completo antes de delegar e confere o "pronto quando" no fim |
| `ZYLOS_SEM_REDE` | Aviso de versão atrasada olha as tags do git em vez da rede |

### Ferramentas relevantes

| Ferramenta | Para que serve |
|---|---|
| `arquivos.escrever` | Escreve um arquivo; o checkpoint guarda o estado anterior |
| `arquivos.editar` | Edita um arquivo; o checkpoint guarda o estado anterior |
| `arquivos.editar_varios` | Edita vários arquivos; o checkpoint guarda o estado anterior |
| `testes.rodar` | Roda os testes; precisa passar depois da última mudança |
| `sessao.iniciar` | Pega a trava, lê o progresso e escolhe a próxima funcionalidade |
| `sessao.marcar_pronta` | Só ela pode mudar o campo `passa` da lista de funcionalidades |
| `codigo.executar` | Roda um comando; o que ele muda não entra nos checkpoints |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Execução volta em `aguardando_aprovacao` com `resultado_desconhecido` | Queda entre a reivindicação e o resultado de uma ação externa | Confirme se o efeito aconteceu; a execução espera uma pessoa |
| O mesmo e-mail foi enviado duas vezes | Ação sem chave estável ou sem reivindicação atômica | Use a chave de execução, id da chamada, ferramenta e argumentos |
| O laço fica esperando o provedor | Provedor sobrecarregado (529, 503, 502), rede fora ou cota com hora de reset | Aguarde; a execução continua sozinha, e as que pararam pelo mesmo provedor voltam juntas, mesmo se o gateway cair no meio |
| A execução falha na hora com erro do provedor | Esperar não resolve: chave recusada, sem saldo, cota sem hora de reset ou modelo local desligado | Corrija a causa e mande de novo |
| O agente promete e não usa ferramenta | Resposta final sem ferramenta que termina prometendo agir | O laço devolve `[promessa sem ação]`; na 3ª, refaz a visão |
| O agente anda em círculo | Mesma impressão digital de volta aparece 5 vezes em 8 | O laço avisa uma vez por episódio |
| O agente repete o mesmo erro | 3 erros de ferramenta seguidos | O laço avisa para mudar de abordagem |
| A execução não termina | Entrega declarada ausente, vazia ou pasta vazia | Deixe a entrega pronta na pasta da execução |
| A execução falha com `sem_verificacao` | Mudou arquivos e não rodou `testes.rodar` verde depois | Rode `testes.rodar` depois da última mudança |
| A execução falha com `sem_entrega` | Depois de 2 avisos, a entrega ainda faltava | Deixe a entrega pronta e rode de novo |
| O gateway não sobe depois de uma queda | Supervisor ainda em espera de 1, 2, 4, 8, 16 ou 30 s | Aguarde; mais de 5 quedas em 10 minutos desiste |
| O laço de melhoria não roda | Gateway ocupado ou fora do teto diário | Aguarde a volta ociosa; o sub-teto é US$ 0,05 por laço |
| O relógio recuou e uma aprovação vencida voltou | Recibo com expiração confiando só no relógio | O sistema recusa ou confirma em vez de confiar no relógio |
| O fim do turno não termina | Gancho `fim_turno` esperando sem pausa | Sem pausa, o máximo é 10 s; com `pausa = true`, espera até o `tempo_limite_s` |
| O conserto não entra na fila | Erro não reproduzido 2 vezes antes e 2 vezes depois | Reproduza 2 vezes com o erro e 2 vezes sem o erro |

## 4. Nível Sênior: decisões, limites e riscos

### Checkpoints de arquivos

Os checkpoints ficam em `<pasta de dados>/pontos/<execução>/`, com `manifesto.jsonl` e `blobs/`. O limite é de 2 MiB por arquivo e 100 MiB por execução. Só as ferramentas de arquivo do zylos entram; o que um comando de terminal muda não entra, como no Claude Code. Arquivo que virou link simbólico ou saiu da pasta de trabalho não é tocado e aparece em `nao_restauraveis`.

### Execução durável

O banco SQLite usa modo WAL e guarda cada execução inteira, um checkpoint por passo e os eventos AG-UI para replay. Na subida, chamadas de leitura sem resultado rodam de novo. Chamadas com efeito consultam o livro de efeitos: a que não começou roda, a concluída devolve o resultado gravado, e a que ficou no meio só roda de novo se a ferramenta for idempotente; senão a execução para em `aguardando_aprovacao` com `resultado_desconhecido`. Execuções terminadas há mais de 30 dias são apagadas na subida.

### Espera pelo provedor

Quando as repetições do cérebro acabam, a execução continua `rodando`, com `esperando_provedor_ate` preenchido, e refaz a mesma chamada depois de 5, 10, 20 e 30 s, até a paciência acabar. A pessoa recebe um aviso por espera. Esse tempo fica em `gasto.segundos_esperando_provedor` e não conta no limite de tempo. A primeira resposta boa de qualquer execução acorda as outras paradas pelo mesmo provedor. Depois de um reinício, a paciência recomeça do zero e o aviso pode sair de novo.

Uma orientação mandada para um bot ocupado também espera em disco (tabela `orientacoes` de `execucoes.db`): se o gateway cair antes de ela entrar na conversa, volta para a fila com a execução. Se o disco recusar a gravação, o log avisa "orientação só na memória", e aí uma queda a perde.

### Entrega e verificação

A entrega declarada é conferida na pasta antes de concluir. Faltando, o modelo recebe uma nota e continua, até 2 avisos; depois disso a execução falha com `sem_entrega`. A verificação antes de encerrar exige `testes.rodar` verde depois da última mudança; depois de 3 avisos sem cumprir, a execução falha com `sem_verificacao`. `testes.rodar` que termina com código 0 mas sem nenhum teste rodado conta como falha.

### Laço que trava

As assinaturas de falha são lidas dos passos `ferramenta` sem chamar modelo: mesma chamada repetida, erros seguidos, mesmo erro várias vezes, argumentos repetidos fora de sequência e oscilação entre duas chamadas. A cada 3 erros seguidos, o modelo recebe um aviso. O círculo usa uma janela de 8 voltas e avisa quando a mesma impressão aparece 5 vezes. ID inventado encerra o turno após 4 erros de "não existe/não encontrado". Busca sem fato novo avisa na 2ª volta só de leitura e encerra na 4ª.

### Sessão longa

O repositório guarda em `.zylos/sessao/`: `funcionalidades.json`, `progresso.md` e `inicio.sh`. Só `sessao.marcar_pronta` pode mudar `passa`; as ferramentas `arquivos.*` não gravam o arquivo, e o `sessao.encerrar` recusa qualquer outra mudança comparando com o último commit. O `inicio.sh` é do projeto do usuário e o zylos não o executa sozinho.

### Troca de versão

A troca passa por duas renomeações e anota a fase em `atualizacao/troca.json`. Se o processo morrer no meio, a próxima subida deixa o binário anterior ou o novo inteiro, nunca nenhum. A conferência de somas recusa link simbólico.

### Limites do supervisor

O supervisor espera `GET /api/v1/health` responder e grava `<pasta de dados>/gateway.json`. Cada queda espera 1, 2, 4, 8, 16 ou 30 s antes de subir de novo. Mais de 5 quedas em 10 minutos faz o supervisor desistir e ficar `Falhou`, com a frase no log.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.77 | A chave de operação impede duas execuções ou dois turnos repetidos | `apps/zylos-gateway/src/operacoes.rs` |
| F39.79 | Aviso que diz qual comando é seguro repetir quando a rede falha: ainda falta | — |
| 34.10 | Resiliência de turno: espera até o reset da cota, cartão de status único no cockpit, fila durável com veto terminal, retomada em lote | `zylos-pensar/src/espera.rs`, `cerebro.rs`, `zylos-agente/src/paciencia.rs` |
| 34.19 | Protocolo de sessão longa: lista de funcionalidades em JSON, arquivo de progresso e teste de sanidade antes de cada sessão | `zylos-agente/src/sessao_longa.rs` |
| 32.4 | Ações externas idempotentes: chave estável, claim atômico e `resultado_desconhecido` | `zylos-agente/src/duravel.rs`, `zylos-agente/src/efeitos.rs`, `zylos-ferramentas/src/idempotencia.rs` |
| 36.9 | Retomada do laço depois de queda: checkpoint por rodada, laço ligado na volta ociosa | `zylos-evolucao/src/laco.rs`, `zylos-evolucao/src/retomada.rs`, `apps/zylos-gateway/src/evolucao_api.rs` |
| 37.5 | Checkpoints dos arquivos mudados pelas ferramentas, `GET /pontos`, `POST /voltar`, `/desfazer` no chat | `zylos-ferramentas/src/pontos.rs`, `apps/zylos-gateway/src/execucoes_api.rs` |
| 37.21 | Sessões portáteis: exportar e importar, link `zylos://sessao/<id>` | `apps/zylos-cli/src/sessao.rs`, `apps/zylos-gateway/src/threads_api.rs`, `apps/zylos-desktop/src-tauri/src/deep_link.rs` |
| 38.9 | Entrega declarada no início; a tarefa só termina quando ela existe | `crates/zylos-agente/src/entrega.rs` |
| F39.49 | Recibos, expirações e agenda sobrevivem a rollback de relógio | `zylos-ganchos` |
| F39.52 | Fim de turno nunca prende o agente | `zylos-ganchos` |
| F39.104 | Uma execução "estranha" pode ser inspecionada sem abrir execução viva nem tocar o banco | `apps/zylos-cli/src/execucao.rs` |
| F40.1 | Detecção de assinaturas de falha no laço | `zylos-agente/src/assinaturas.rs` |
| 54.16 | Reproduzir o erro 2 vezes pela interface real antes do conserto e 2 vezes sem o erro depois | `zylos-prs::reproducao` |
| 56.16 | Pacote de reforços do laço: ID inventado encerra o turno, busca sem fato novo e promessa sem ação | `zylos-agente/src/reforcos.rs` |
| 57.3 | Troca de versão que sobrevive a queda no meio | `apps/zylos-daemon/src/troca.rs`, `apps/zylos-cli/src/versao.rs` |
| 61.1 | Se o bot mexeu em arquivos, a condição de término inclui build e testes verdes | `zylos-ferramentas/src/programador.rs`, `zylos-agente/src/pre_parada.rs` |
| 61.2 | "Promete e não faz": 3 respostas seguidas dizendo "vou fazer" sem ferramenta | `zylos-agente/src/reforcos.rs` |
| 63.22 | Agente andando em círculo: 5 iguais em 8 voltas geram um aviso por episódio | `zylos-agente::circulo` |
| 75.1 | Nunca comprimir saída de comando que falhou | `zylos-agente/src/saida_comando.rs` |
| 79.3 | Reação do laço do agente a falha do modelo | `crates/zylos-pensar/src/falhas.rs`, `crates/zylos-agente/src/cerebro.rs` |

## Complemento de 2026-12-25: gravação segura, dono único, resposta atrasada, travado ou ocupado

### Como usar (passo a passo simples)

1. Deixe o gateway rodando. Não mude nada no terminal.
2. Se uma execução parar sem anotar uma ação externa, só a pessoa destrava.
3. Para destravar, use o servidor, o terminal, o Telegram, o Discord ou o WhatsApp.
4. Se uma resposta chegar depois que o pedido já passou, ela é recusada.
5. Se uma conversa ficar parada com alguém esperando resposta, o detector de conversa parada pode cutucar, com carência e intervalo mínimo.
6. Se o terminal mostrar "ocupado" ou "ocioso", o estado só muda com 3 confirmações seguidas ou com o teto de 700 ms.
7. Se uma tarefa já encerrou ou foi cancelada, não mande nada novo para ela.
8. Se um subagente parar no limite, ele devolve o parcial marcado como não verificado.
9. Se o servidor fechar no meio de uma execução, ao reabrir o plano de volta sai só do diário.
10. Se a gravação falhar, confira se a linha cortada virou `truncada`.

### Comandos, variáveis e falhas

| Comando | Para que serve |
|---|---|
| `zylos-cli execucao listar` | Lista as execuções |
| `zylos-cli execucao descrever <ID>` | Mostra os detalhes de uma execução |
| `zylos-cli status` | Confere o estado do gateway e dos subsistemas |

| Variável | Para que serve |
|---|---|
| `ZYLOS_EXECUCOES_DB` | Caminho do banco de execuções |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Execução parou sem anotar ação externa | Falha ao gravar a ação no mundo externo | Só a pessoa destrava |
| Resposta chegou e foi recusada | Pedido já passou; fase ou id do pedido não confere | A resposta é recusada |
| Conversa parada com alguém esperando | Ninguém postou há tempo suficiente | O detector de conversa parada pode cutucar, com carência e intervalo mínimo |
| Terminal pisca entre ocupado e ocioso | Estado bruto da cauda muda sem confirmação | O estado só muda com 3 confirmações seguidas ou com o teto de 700 ms |
| Tarefa encerrada mudou de estado | Entrada chegou depois do encerramento | Execução encerrada não muda mais de estado |
| Subagente parou no limite | Limite atingido antes de concluir | Devolve o parcial marcado como não verificado |
| Linha cortada na gravação | Queda no meio da gravação | A linha vira `truncada`; um anexo incerto para |

### Limites e riscos

- A gravação segura grava a pasta também no disco depois da troca do arquivo.
- Sem conseguir anotar uma ação externa, a execução para e só a pessoa destrava.
- Cada execução tem um dono, conferido a cada gravação.
- Ao reabrir, o plano de volta sai só do diário e não repete a mesma recuperação.
- Resposta a pedido que já passou é recusada, inclusive em botão antigo do Discord e do WhatsApp.
- O detector de conversa parada usa carência e intervalo mínimo.
- O estado do terminal só muda com 3 confirmações seguidas ou com o teto de 700 ms.
- Execução encerrada não muda mais de estado.
- Subagente que para no limite devolve o parcial marcado como não verificado.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 72.1 | Gravação que sobrevive a queda de energia | `crates/zylos-egress/src/jsonl.rs` e `crates/zylos-pensar/src/escrita_segura.rs` |
| 72.2 | Parar se não deu para anotar | `crates/zylos-agente/src/lib.rs` |
| 72.5 | Um dono por execução + plano de volta | `crates/zylos-agente/src/duravel.rs` |
| 72.14 | Resposta atrasada não entra | `apps/zylos-gateway/src/execucoes_api.rs`, `canais_nativos.rs` e `canais_api.rs` |
| 75.5 | Detector de agente travado | `crates/zylos-empresa/src/estagnacao.rs` |
| 75.6 | "Ocupado" e "ocioso" sem piscar | `crates/zylos-terminais/src/firme.rs` |
| 75.8 | Fechamento limpo de tarefa | `crates/zylos-agente/src/lib.rs` |

## Ver também

- [POP — conversa parou, cortou ou repete (Procedimento Operacional Padrão)](../playbooks/pop-conversa-parada.md)
- [Runbook: Orquestração de Workflows Multi-Agente (Cerebelo)](cerebelo-orchestration.md)
- [Runbook: conversa no cockpit e CLI (zylos)](rb-zylos-chat.md)
- [RB: caderno de lições da construção (`zylos-licoes`, 90.3)](rb-zylos-licoes.md)
- [Runbook: memória, fatos, perfil, notas, sincronização (zylos)](rb-zylos-memoria-do-bot.md)
- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](rb-zylos-modelos-e-gasto.md)
- [Runbook: o zylos não perde trabalho (`crates/zylos-posse`, F39.15, F39.20, F39.31, F39.38, F39.42, F39.43, F39.51, F39.105 e 34.17)](rb-zylos-nao-perder-trabalho.md)
- [Runbook: pontes para programas sem API (`crates/zylos-ponte` e `crates/zylos-bancos-locais`, F73)](rb-zylos-ponte.md)
- [Runbook: a porta do GitHub (rb-zylos-porta-github)](rb-zylos-porta-github.md)
- [Runbook: especificar antes de programar (zylos)](rb-zylos-spec.md)
- [Runbook: terminais vivos (`crates/zylos-terminais`, F32.13)](rb-zylos-terminais.md)
