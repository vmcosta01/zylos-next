> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# temporalio/temporal — relatório espectro

## Veredito (uma frase)
Motor distribuído de orquestração durável em Go, maduro, que ao zylos serve como fonte de padrões (guarda de revisão, tombstone em deleção, concessão de capacidade não reembolsável, reconstrução de estado a partir do log), não como código assimilável.

## O que o repositório faz de verdade (lido no código)

1. API de persistência modela execução como `WorkflowExecutionInfo` com namespace, task queue, três timeouts separados (execução/rodada/tarefa) e campos de workflow task (versão, tentativa, event ids) — `api/persistence/v1/executions.pb.go`, `WorkflowExecutionInfo`.
2. `ShardInfo` tem `Owner`, `RangeId` e `StolenSinceRenew`: posse de shard com roubo/renovação explícita no modelo de dados — `api/persistence/v1/executions.pb.go`, `ShardInfo`.
3. HistoryService expõe mais de 60 RPCs de ciclo de vida completo: iniciar, sinalizar, cancelar, terminar, resetar (`ResetWorkflowExecution`), atualizar opções em voo (`UpdateWorkflowExecutionOptions`), query, DLQ e replicação — `api/historyservice/v1/service_grpc.pb.go`, constantes `HistoryService_*_FullMethodName`.
4. Updates de longa duração são RPCs de primeira classe: `UpdateWorkflowExecution` e `PollWorkflowExecutionUpdate` — mesmo arquivo.
5. `GrantEagerDispatch` no MatchingService: despacho eger inline na resposta que o worker já está fazendo (activity tasks do `RespondWorkflowTaskCompleted` e o primeiro workflow task do `StartWorkflowExecution`), com débito dos rate limiters por fairness key; o comentário diz que a concessão é permissão, não reserva reembolsável — `api/matchingservice/v1/service_grpc.pb.go`, comentário de `GrantEagerDispatch`.
6. Versionamento de workers com revisão: `WorkerDeploymentVersionData.RevisionNumber` (escritas com revisão menor são ignoradas contra escritas velhas) e `UpdateTime` para GC — `api/deployment/v1/message.pb.go`, `WorkerDeploymentVersionData`. Os campos de rampa (`RampPercentage`, `CurrentSinceTime`, `RampingSinceTime`) estão no tipo antigo `DeploymentVersionData`, marcado Deprecated — mesmo arquivo.
7. Deleção com tombstone: `Deleted` é mantido com o número de revisão; versões velhas são GCadas por `update_time`; o comentário do próprio código admite que o mecanismo não é seguro contra reativação e aponta o `forget_version` síncrono — `api/deployment/v1/message.pb.go`, `WorkerDeploymentVersionData`.
8. Existe um tipo `RoutingOptions` no pacote de requests/responses do HistoryService — `api/historyservice/v1/request_response.go-helpers.pb.go`, `RoutingOptions`. (O código mostrado não demonstra que ele é campo de `StartWorkflowExecutionRequest`; a ligação com o start não é verificável aqui.)
9. Helpers de Marshal/Unmarshal/Size/Equal gerados por plugin próprio (`protoc-gen-go-helpers`) para todos os tipos de request/response — `api/historyservice/v1/request_response.go-helpers.pb.go` e `api/matchingservice/v1/request_response.go-helpers.pb.go`.
10. Mocks gRPC completos gerados por mockgen a partir do código gerado — `api/historyservicemock/v1/service_grpc.pb.mock.go`, `MockHistoryServiceClient`.
11. AdminService tem reconstrução de estado a partir do histórico (`RebuildMutableState`, documentado como experimental) e importação de execução (`ImportWorkflowExecution`, também experimental) — `api/adminservice/v1/service_grpc.pb.go`, `AdminService_RebuildMutableState_FullMethodName`.
12. Detecção de go.mod novo em push, com tolerância a force push (comentário: não paginar RelEng por coisa inofensiva) e exclusão de fixtures de teste e vendor — `.github/scripts/notify-new-go-mod.sh`, fluxo principal.
13. CI tem workflows dedicados por nome: `govulncheck.yml`, `flaky-tests-report.yml`, `optimize-test-sharding.yml`, `ci-success-report.yml` (conteúdo dos workflows não foi mostrado; o que se verifica é a existência e o propósito declarado no nome) — `.github/workflows/`.
14. Preocupação de justiça embutida na API: a árvore contém os arquivos de enum `api/enums/v1/fairness_state.pb.go` e `api/enums/v1/flow_control.pb.go` (o conteúdo não foi mostrado; o que se verifica é a existência dos dois arquivos na árvore), e há RPCs `UpdateFairnessState` e `RecordWorkerHeartbeat` no MatchingService — `api/matchingservice/v1/service_grpc.pb.go`, constantes `MatchingService_UpdateFairnessState_FullMethodName` e `MatchingService_RecordWorkerHeartbeat_FullMethodName`.

## Mecanismos que valem para o zylos

**1. Número de revisão contra escritas atrasadas (monotonic revision guard).**
- Onde: `api/deployment/v1/message.pb.go`, `WorkerDeploymentVersionData.RevisionNumber` ("updates with lower revision number ... will be ignored to avoid stale writes").
- Por quê: o zylos tem estado distribuído leve (daemon + gateway + réplicas, F26.5). Update de config/cota/skill propagado async pode chegar velho. O padrão "só aplico se revisão > atual" cabe em uma linha de SQL e evita um bug real.

**2. Deleção é tombstone com revisão, não apagar.**
- Onde: mesmo arquivo, `WorkerDeploymentVersionData.Deleted` e comentário de GC.
- Por quê: complemento direto do mecanismo 1 — deleção imediata pode ser sobrescrita por escrita velha que chega depois. Vale para skills/plugins no F27A/32.9. O comentário honesto sobre o limite do desenho ("não seguro contra reativação") é disciplina em si.

**3. Concessão eger de capacidade (grant, não reserva).**
- Onde: `api/matchingservice/v1/service_grpc.pb.go`, comentário de `GrantEagerDispatch`.
- Por quê: o laço do agente (F14, F30 code mode) pode executar chamada filha inline na resposta do passo atual. O insight é debitável e não reembolsável: se o atalho não for usado, a capacidade volta pelo caminho normal. Simples e sem vazamento de cota.

**4. Reconstrução de estado a partir do log de eventos, como operação explícita.**
- Onde: `api/adminservice/v1/service_grpc.pb.go`, `RebuildMutableState` e `ImportWorkflowExecution` (ambos marcados experimental).
- Por quê: complemento diagnóstico do F34.2 (rastro vira teste) e do 18.8 (saúde detalhada): reconstituir o estado de uma execução "estranha" do rastro, sem tocar o banco.

**5. CI separado por preocupação: vulnerabilidades e flaky acumulado.**
- Onde: `.github/workflows/govulncheck.yml`, `.github/workflows/flaky-tests-report.yml`, `.github/scripts/notify-new-go-mod.sh` (notificação cirúrgica, com tolerância a force push).
- Por quê: reforça o F13.9 com duas ideias: auditoria de vulnerabilidades num workflow próprio, e flaky acumulado por run em vez de ruído invisível.

## O que já existe no plano do zylos

- **Posse de shard / lease**: 26.5 (lease de execução, réplicas em modo servidor) já cobre dono + roubo.
- **Timeouts em três níveis**: durabilidade já em zylos-task-durability; 34.10 (fila dura, resiliência de turno) cobre o essencial.
- **Reset/checkpoint**: 37.5 (checkpoints e voltar atrás) cobre; o rebuild-a-partir-do-log é refinamento diagnóstico do 34.2, não duplicado como rota de execução.
- **Idempotência/recibos**: 32.4 (ações externas idempotentes) e 35.1 (recibos HMAC) já cobrem o mecanismo central; extração automática por anotação não é necessária porque o zylos define esquemas em Rust, com chave explícita.
- **Versionamento de worker com rampa**: sem equivalente, mas o zylos não mantém frota de workers de longa vida; 20.6 (atualização coordenada) cobre o caso real. Não propor.
- **Auditoria de dependências**: 13.9 + 35.11 (quarentena de 72 h) já cobrem e vão além do govulncheck; só a parte de flaky acumulado não tem dono.
- **Rate limiting/fairness**: 16.7 (cotas por tenant) cobre por tenant; fairness intra-tenant por chave é parcial e não justifica item novo agora.
- **Motor de workflow distribuído em si**: não deveria existir no plano — F21/F31/F37.15 cobrem orquestração na escala do zylos.

## O que construir no zylos (como e por quê)

**a) Guarda de revisão monotônica com tombstone para estado propagado.** Módulo `crates/zylos-agente/src/revisao.rs` (ou dentro de `duravel.rs`): tabela `estado(nome, revisao, conteudo, deletado, atualizado_em)`; toda escrita async de config/cota/skill propagada entre processos usa `UPDATE ... WHERE revisao > ?`; deleção vira linha com `deletado=1` mantendo a revisão, com GC por tempo (padrão do `WorkerDeploymentVersionData`, incluindo a lição do `forget_version`: expor uma deleção síncrona separada). Inventariar hoje onde há escrita cega (cotas 16.7, políticas 32.8, skills 32.9); teste de corrida com escritas fora de ordem. Risco: baixo.

**b) Atalho eger de chamada com débito não reembolsável.** No caminho único de chamada (base do 30.3): chamada marcada `eager` executa inline na resposta do passo atual, debitando a cota na concessão. Flag no `Perfil` da ferramenta (14.2), débito no `rate_limit.rs`, caminho normal como fallback. Risco: dupla cobrança se o caminho normal também rodar — o teste de aceite é exatamente esse.

**c) Workflow de CI para flaky acumulado.** O F13.9 já tem deny/quarentena; falta o acumulador de testes flaky por run (padrão de `flaky-tests-report.yml`). Esforço pequeno, 1 dia.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.79 Guarda de revisão monotônica com tombstone em todo estado propagado async (cotas 16.7, políticas 32.8, skills 32.9), com deleção síncrona separada | P1 | 2 d | Config/cota/skill nunca "volta" para valor velho após edição; deleção não é ressuscitada por escrita velha | Teste de corrida: 3 escritas fora de ordem chegam; a mais velha é rejeitada; deleção + escrita velha não ressuscita a linha; GC remove o tombstone após o prazo |
| F39.80 Atalho eager de chamada filha com débito não reembolsável da cota | P2 | 3 d | Chamadas simples dentro de code mode/execução rodam inline, sem round-trip, com cota contada uma única vez | Benchmark do 30.10 com atalho ligado: latência menor e custo total idêntico; caso de atalho não usado cobra 1× e não 2× |
| F39.81 Acumulador de testes flaky no CI (artefato por run, histórico acumulado) | P1 | 1 d | Teste instável deixa de ser ruído invisível; aparece listado quando repete | Artefato de flaky lista o mesmo teste em 3 runs seguidos; sem interferir no resultado do run |
| F39.82 Rota "reconstruir estado a partir do rastro" (diagnóstico, tipo `RebuildMutableState`) | P2 | 3 d | Execução "estranha" pode ser reconstituída do log de eventos para depurar sem tocar o banco | `POST /execucoes/:id/reconstruir` devolve estado recomputado idêntico ao persistido em 10 execuções de fixture |

## Licença e riscos de reaproveitamento
MIT — sem obstáculo legal. Mas quase tudo é Go gerado de protobuf (`DO NOT EDIT`), em escala de datacenter com múltiplos storages: assimilar código é inviável e indesejado. Os mecanismos propostos são padrões de 20–50 linhas em Rust, derivados dos contratos e comentários, não cópias.

## Recomendação (uma linha)
Não assimilar o motor; roubar quatro padrões pequenos — guarda de revisão com tombstone, débito eager, acumulador de flaky e reconstrução a partir do rastro — total de ~9 dias.

## Conferência automática das âncoras

17 caminhos citados; todos encontrados na árvore do repositório. 33 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
