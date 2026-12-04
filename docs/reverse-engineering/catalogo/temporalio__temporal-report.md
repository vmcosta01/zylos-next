> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# temporalio/temporal — relatório espectro

## Veredito (uma frase)
Motor distribuído de orquestração durável em Go cujo núcleo novo (CHASM) mostrado no código é uma árvore de componentes tipada sobre estado persistido — fonte de padrões pequenos para o zylos (leitura offline de estado, dedup por request ID, transição especulativa não durável), não código assimilável.

## O que o repositório faz de verdade (lido no código)

1. O pacote `chasm` define um motor de componentes: a interface `Engine` expõe `StartExecution`, `UpdateWithStartExecution`, `UpdateComponent`, `ReadComponent`, `PollComponent`, `DeleteExecution` e `NotifyExecution` — `chasm/engine.go`, `Engine`.
2. Execuções têm políticas de reuso e conflito de identidade de negócio: `BusinessIDReusePolicy` (permitir duplicata, permitir só se falhou, rejeitar) e `BusinessIDConflictPolicy` (falhar, terminar a existente, usar a existente) — `chasm/engine.go`, `BusinessIDReusePolicy` e `BusinessIDConflictPolicy`.
3. Referências a componentes carregam um nível de consistência explícito: `RefConsistencyLevel` é uma escada de três degraus (`ExecutionLastUpdate`, `ComponentCreation`, `CurrentRun`) que controla contra qual transição versionada a velhice do estado é checada; o degrau mais fraco larga o run ID e exige reidentificar por request ID — `chasm/engine.go`, `RefConsistencyLevel` e o comentário do tipo.
4. Existe transição especulativa não durável: `WithSpeculative` aplica em memória e só persiste quando uma transição normal vier; o comentário lista exatamente o que a perde (evicção de cache, movimentação de shard, reinício) e nota que leitores podem ver estado que depois some — `chasm/engine.go`, `WithSpeculative` e o bloco de comentários.
5. Dedup de requisições é cidadão de primeira classe: `WithRequestID` faz retry rejeitar com `ErrRequestIDAlreadyUsed` em update, e o resultado de `UpdateWithStartExecution` traz `Deduplicated` — `chasm/engine.go`, `WithRequestID` e `UpdateWithStartExecutionResult`; `chasm/errors.go`, `ErrRequestIDAlreadyUsed`; os IDs aceitos ficam em nó reservado próprio do root — `chasm/constants.go`, `requestIDsNodeName`.
6. Deleção de execução é assíncrona por tarefa: `DeleteExecutionRequest` embute terminação e o comentário diz que a deleção real acontece via `DeleteExecutionTask` — `chasm/engine.go`, `DeleteExecutionRequest`.
7. Deleção de execução é assíncrona por tarefa: `DeleteExecutionRequest` embute `TerminateComponentRequest` e o comentário diz que a deleção real acontece após criar o `DeleteExecutionTask` — `chasm/engine.go`, `DeleteExecutionRequest`. Tarefa que executa com sucesso mas cujo validador ainda a considera válida é erro terminal (`IsTerminalTaskError`), mandada para DLQ em vez de retentar em loop — `chasm/errors.go`, `TaskNotInvalidatedError`.
8. Estado persistido pode ser reidratado offline, só leitura: `NewDetachedExecution` decodifica um registro `WorkflowMutableState` fora do serviço vivo; um backend de leitura entra em `panic` em qualquer método de escrita em vez de falhar quieto — `chasm/detached_tree.go`, `NewDetachedExecution` e `readOnlyNodeBackend.unsupported`.
9. O registro sem nós CHASM é tratado como caso legítimo (`ErrNoChasmNodes`) e o arquétipo é lido direto dos nós persistidos, sem registro prévio — `chasm/detached_tree.go`, `ErrNoChasmNodes` e `ExecutionArchetypeID`.
10. Componentes podem descrever o próprio estado como mensagem proto para leitores offline, com regras explícitas (só leitura, omitir tokens, tratar como API pública) — `chasm/describe.go`, `DescribableComponent`.
11. Campos efêmeros nunca são persistidos nem replicados e não podem ter tarefas — `chasm/component_field_option.go`, `ComponentFieldEphemeral`.
12. Ciclo de vida é um enum pequeno com estado `Paused` explícito, e acesso é por intenção (`OperationIntentProgress` rejeitado em execuções fechadas; `OperationIntentObserve` permitido) — `chasm/component.go`, `LifecycleState` e `OperationIntent`.
13. Terminação forçada é parte do contrato de componente raiz, com casos declarados (estado grande demais, failover forçado de namespace) — `chasm/component.go`, `TerminableComponent.Terminate`.
14. Contexto de execução expõe cabeçalho gRPC, links por request ID, metadados de usuário e contadores (`StateTransitionCount`, `ApproximateStateSize`, principal que iniciou/fechou) — `chasm/context.go`, `Context` e `ExecutionInfo`.
15. A árvore contém os arquivos `.github/scripts/notify-new-go-mod.sh`, `.github/workflows/govulncheck.yml`, `.github/workflows/flaky-tests-report.yml` e os enums `api/enums/v1/fairness_state.pb.go` e `api/enums/v1/flow_control.pb.go` — o que se verifica é a existência na árvore; o conteúdo não foi mostrado.

Nota de revisão: as afirmações do rascunho sobre símbolos específicos dos arquivos gerados de protobuf (`WorkflowExecutionInfo` com três timeouts, `ShardInfo.Owner/RangeId`, `GrantEagerDispatch`, `WorkerDeploymentVersionData.RevisionNumber`, `RebuildMutableState`, RPCs `UpdateFairnessState`/`RecordWorkerHeartbeat`) não puderam ser conferidas — o conteúdo desses arquivos não foi mostrado, só os nomes na árvore. Foram removidas da lista de fatos e das propostas; nenhum item depende delas.

## Mecanismos que valem para o zylos

**1. Reidratação offline só leitura com pânico em escrita.**
- O que é: carregar o estado persistido de uma execução fora do processo vivo, para descrever/depurar; qualquer tentativa de escrita nesse caminho entra em `panic` em vez de produzir resultado plausível errado.
- Onde: `chasm/detached_tree.go`, `NewDetachedExecution` e `readOnlyNodeBackend.unsupported`; `chasm/describe.go`, `DescribableComponent`.
- Por quê: o zylos já grava rastro e estado persistido; um leitor offline que descreve uma execução "estranha" sem abrir execução viva é diagnóstico direto (18.8, 34.2). A disciplina do pânico é a lição principal: o caminho de diagnóstico deve falhar alto, nunca parecer correto.

**2. Dedup por request ID com rejeição explícita.**
- O que é: o chamador fornece um ID; retry do mesmo update é rejeitado com erro tipado, e start-existing devolve a execução existente marcada `Deduplicated`.
- Onde: `chasm/engine.go`, `WithRequestID` e `UpdateWithStartExecutionResult.Deduplicated`; `chasm/errors.go`, `ErrRequestIDAlreadyUsed`; `chasm/constants.go`, `requestIDsNodeName`.
- Por quê: é a forma limpa de idempotência em estado interno, complementando as chaves de idempotência de ações externas já planejadas.

**3. Transição especulativa não durável, com contrato declarado.**
- O que é: aplicar mudança só em memória, persistindo-a só quando uma transição durável vier; o comentário do código enumera cada forma de perda e seus efeitos.
- Onde: `chasm/engine.go`, `WithSpeculative`; opção de componente que nunca persiste: `chasm/component_field_option.go`, `ComponentFieldEphemeral`.
- Por quê: o zylos tem rascunhos de turno, pré-visualizações e estados de UI que hoje correm o risco de fingir durabilidade; nomear "isto não sobrevive a reinício" no tipo é um padrão barato e evita bugs de expectativa.

**4. Erro terminal para tarefa que não invalida.**
- O que é: se uma tarefa rodou com sucesso mas o validador ainda diz que ela é válida, retentar dá loop — o código marca como terminal e manda para DLQ, com detalhes de localização.
- Onde: `chasm/errors.go`, `TaskNotInvalidatedError` e `IsTerminalTaskError`.
- Por quê: qualquer fila interna do zylos com validador pós-execução tem o mesmo risco de loop infinito.

## O que já existe no plano do zylos

- **Idempotência e dedup**: 32.4 (ações externas idempotentes, claim atômico) e 35.1 (recibos HMAC) cobrem o mecanismo central para efeitos externos; o padrão do Temporal complementa para estado interno, não duplica.
- **Posse de shard / lease e réplicas**: 26.5 cobre lease de execução e modo servidor; o motor distribuído em si não deve ser assimilado (F21, F31, 37.15 cobrem orquestração na escala do zylos).
- **Voltar atrás / estado no tempo**: 37.5 (checkpoints e voltar atrás) cobre o caso do usuário; transições versionadas do Temporal são o mesmo problema em outra escala.
- **Falha vira teste**: 34.2 cobre rastro com falha virando teste hermético; o mecanismo 1 é o lado diagnóstico complementar.
- **Saúde detalhada**: 18.8 cobre `/health` detalhado.
- **Auditoria de dependências e CI**: 13.9 e 35.11 (quarentena de 72 h) cobrem e vão além do `govulncheck.yml`; o `flaky-tests-report.yml` existe na árvore mas seu conteúdo não foi mostrado — não há base para propor o acumulador de flaky a partir do código.
- **Fila dura com resiliência de turno**: 34.10 cobre o essencial; DLQ interna do mecanismo 4 é refinamento, sem item próprio.
- **Estado efêmero de sessão / hibernação**: 34.13 (hibernação de sessões ociosas) cobre a gestão; a marcação tipada de "não durável" do mecanismo 3 é complemento de segurança.

## O que construir no zylos (como e por quê)

**a) Leitor offline de execução persistida (diagnóstico, só leitura).** Módulo `crates/zylos-agente/src/leitor_offline.rs` (ou função em `duravel.rs`): dado o ID de uma execução, carrega o estado persistido + rastro e produz uma descrição estruturada (estado do turno, chamadas pendentes, última transição), sem abrir execução viva e sem mutar nada; qualquer operação de escrita nesse tipo é compilada para `unimplemented!()`/pânico, como no `readOnlyNodeBackend`. Passos: 1) definir a struct `DescricaoExecucao`; 2) rota `GET /execucoes/:id/descricao` no gateway; 3) teste: 10 fixtures de execução, descrição idêntica ao estado persistido; teste de que escrita pelo leitor falha em compile time/runtime. Risco: baixo; cuidado com segredos no estado (mascarar como o `DescribableComponent` manda omitir tokens).

**b) Marca de "não durável" nos estados voláteis do agente.** Tipo `NaoDuravel<T>` em `crates/zylos-agente/src/duravel.rs`: rascunhos de turno, pré-visualizações e estado de UI passam por esse wrapper; o método de persistência nele é proibido, e o doc-comment lista as formas de perda (reinício, queda do daemon), imitando o contrato de `WithSpeculative`. Passos: 1) criar o wrapper; 2) migrar os dois ou três estados voláteis que hoje confundem durabilidade; 3) teste de caos do 13.8 confirma que nada marcado sobrevive ao `kill -9`. Risco: baixo.

**c) Dedup de updates internos por request ID.** Extensão de `duravel.rs`: updates repetidos contra a mesma execução com o mesmo `request_id` retornam `Deduplicated` em vez de reaplicar; IDs aceitos ficam numa tabela própria gravada junto com a transição (padrão do nó reservado). Complementa 32.4 (que cobre ações externas) sem duplicá-lo. Risco: baixo.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.101 Leitor offline de execução persistida (diagnóstico só leitura, rota `GET /execucoes/:id/descricao`, escrita proibida por tipo) | P1 | 2 d | Execução "estranha" pode ser inspecionada sem abrir execução viva nem tocar o banco; diagnóstico falha alto em vez de mentir | Descrição de 10 fixtures de execução idêntica ao estado persistido; tentativa de mutar via leitor falha; segredos mascarados na saída |
| F39.102 Tipo `NaoDuravel<T>` para estados voláteis, com contrato declarado de perda | P2 | 1 d | Pré-visualização e rascunho nunca "sobrevivem" por acidente a um reinício; comportamento documentado no tipo | Teste de caos 13.8: nada marcado `NaoDuravel` persiste após `kill -9`; compilar persistência pelo wrapper é erro |
| F39.103 Dedup de updates internos por request ID com resposta `Deduplicated` | P1 | 2 d | Retry do mesmo update não aplica duas vezes nem dá erro confuso ao usuário | Dois updates com mesmo `request_id`: o segundo devolve `Deduplicated` sem efeito; IDs velhos são GCados após o prazo |

## Licença e riscos de reaproveitamento
MIT — sem obstáculo legal. O código mostrado é Go idiomático de servidor em escala de datacenter (mocks gerados, reflexão sobre campos genéricos, persistência pluggable): assimilar é inviável e indesejado. Os padrões extraídos são contratos pequenos (leitor só leitura com pânico, wrapper não durável, dedup por request ID), reescrevíveis em Rust em poucas dezenas de linhas cada.

## Recomendação (uma linha)
Não assimilar o motor; roubar três contratos pequenos — leitor offline só leitura, marca de não durável e dedup por request ID — total de ~5 dias.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

- Todas as âncoras citadas existem e conferem contra o código: `chasm/engine.go` (Engine, BusinessIDReuse/ConflictPolicy, RefConsistencyLevel de 3 degraus, WithSpeculative, WithRequestID, `Deduplicated`, DeleteExecutionRequest), `chasm/errors.go` (ErrRequestIDAlreadyUsed, TaskNotInvalidatedError com IsTerminalTaskError), `chasm/constants.go` (requestIDsNodeName), `chasm/detached_tree.go` (NewDetachedExecution, readOnlyNodeBackend.unsupported, ErrNoChasmNodes, ExecutionArchetypeID), `chasm/describe.go`, `chasm/component_field_option.go`, `chasm/component.go` (Paused, OperationIntent, Terminate) — nenhuma âncora falsa.
- Ressalva 1: os itens 6 e 7 do relatório são quase idênticos (mesma afirmação sobre deleção assíncrona em `chasm/engine.go`), duplicação interna que deve ser fundida em um item.
- Ressalva 2: o relatório foi honesto ao marcar como não verificados os símbolos dos protobufs gerados (nota de revisão), e o item 15 só afirma existência na árvore — correto, os 5 arquivos estão na árvore mostrada; nada de conteúdo inventado.
- Ressalva 3: prioridade de F39.103 (dedup interno, P1, 2 d) é discutível, pois 32.4 e 35.1 já cobrem idempotência; o relatório argumenta complementaridade (estado interno vs. efeito externo), aceitável, mas P2 seria mais defensável.
- Checagem do índice do plano: 32.4, 35.1, 26.5, F21, F31, 37.15, 37.5, 34.2, 18.8, 13.9, 35.11, 34.10, 34.13 e 13.8 existem no índice; nenhum item proposto duplica entrada existente; F39.101–81 respeitam a regra de que itens novos começam em F39.
- Sobre o `flaky-tests-report.yml`, o relatório corretamente se abstém de propor acumulador de flaky sem conteúdo mostrado — sem base fabricada.
- Licença MIT compatível; escopo "contratos pequenos, não assimilar o motor" é proporcional ao que o código mostra.

## Conferência automática das âncoras

15 caminhos citados; todos encontrados na árvore do repositório. 51 símbolos citados; não achados nos arquivos lidos: `GrantEagerDispatch`, `WorkerDeploymentVersionData.RevisionNumber`, `RebuildMutableState`, `UpdateFairnessState`, `RecordWorkerHeartbeat`.
