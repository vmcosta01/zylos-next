> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# hmbown/codewhale — relatório espectro

## Veredito (uma frase)
Repositório Rust sério e denso (protocolo tipado do app-server com catálogo de capacidades versionado, idempotência durável por `operation_key`, envelope de eventos com `seq`/replay por SSE, CLI de conta com confiança zero em resposta remota) que implementa com testes o que o plano do zylos em vários pontos só planeja.

## O que o repositório faz de verdade (lido no código)

1. **Catálogo de capacidades versionado anunciado ao cliente.** `RuntimeCapabilities` é um mapa de dezenas de flags booleanas documentadas uma a uma, servido por `GET /v1/runtime/info`. Cada flag diz exatamente o que o runtime faz (`thread_scoped_git_writes`, `event_stream_resume`, `skill_lifecycle`...). Os `#[serde(default)]` garantem que cliente novo contra servidor velho degrada com graça; na serialização todos os campos são obrigatórios, para o cliente poder confiar na forma. Há ainda uma segunda struct de flags experimentais com a mesma regra. — `crates/app-server-protocol/src/runtime.rs`, `RuntimeCapabilities`.

2. **Envelope de eventos tipado com numeração durável.** `RuntimeEventEnvelope` carrega `schema_version`, `seq: u64`, `event`, `kind`, `thread_id`, `turn_id`, `item_id`, `timestamp` e payload; a flag `event_stream_resume` documenta que o `seq` vira o `id:` do SSE e a reconexão usa o header `Last-Event-ID`, sem cursor na query string. — `crates/app-server-protocol/src/runtime.rs`, `RuntimeEventEnvelope`.

3. **Idempotência durável por chave de operação.** Flags dedicadas: `turn_operation_idempotency` (turno criado com `operation_key` durável e thread-scoped; retry exato devolve o turno original), `turn_operation_lookup` (consulta somente leitura do turno aceito por chave), `thread_create_idempotency` e `thread_fleet_member_durable_operations_v1` (início de membro durável por `(store, thread, operation_key)`). Automação também honra `expected_revision` com 409 `revision_conflict` e `Idempotency-Key` persistido limitado. — `crates/app-server-protocol/src/runtime.rs`, `RuntimeCapabilities`.

4. **Escopo de trabalho por thread: git, arquivos, snapshots, terminais e worktrees.** As flags `thread_scoped_git_writes`, `thread_scoped_file_writes`, `thread_scoped_snapshots`, `thread_scoped_terminals` e `worktrees` descrevem operações git (stage/commit/push/branch) que aceitam `?thread_id=` e agem só no workspace daquele thread, com regras de confinamento e revisão iguais às do workspace. Consentimento explícito de shell por thread (`thread_shell_consent`) é checado contra política carregada e não pode ampliar a conversa durante turno ativo. — `crates/app-server-protocol/src/runtime.rs`, `RuntimeCapabilities`.

5. **Protocolo JSON-RPC completo do app-server com contrato fixado.** Enum `ClientRequestMethod` com 44 métodos (`thread/start`, `thread/fork`, `turn/steer`, `fs/readFile`, `skills/list`...), códigos de erro próprios (`CAPABILITY_UNSUPPORTED = -32020`), versão de contrato (`CONTRACT_NAME = "codewhale-codex-app-server-v2"`) e rastreio do upstream (`CODEX_PROTOCOL_TAG = "rust-v0.166.0"`). Testes de contrato usam snapshots JSON pinados (`tests/pinned/InitializeResponse.json` é um JSON Schema draft-07 gerado). — `crates/app-server-protocol/src/methods.rs`, `ClientRequestMethod`; `crates/app-server-protocol/tests/pinned/InitializeResponse.json`.

6. **Codegen de esquemas a partir dos tipos Rust.** Bins `contract.rs` e `export.rs` geram `schema/json/runtime.schema.json` e `schema/typescript/runtime.d.ts` (presentes na árvore); a feature `schema` (schemars) é derivada nos tipos, com truque fino como `optional_string_schema` para alternar entre modo de serialização e esquema completo. — `crates/app-server-protocol/src/bin/export.rs`, `export`; `crates/app-server-protocol/src/runtime.rs`, `optional_string_schema`.

7. **Refusações de capacidade tipadas.** `CapabilityRefusal` com códigos (`NoAcp`, `BelowMinVersion`, `ExecutorNotSupported`, `SteerNotSupported`...) embutida em erro (`codewhaleRefusal`), para o cliente saber por que uma capacidade não está disponível. — `crates/app-server-protocol/src/v2.rs`, `CapabilityRefusal`.

8. **CLI de conta que trata resposta remota como não confiável.** `crates/account-cli/src/work.rs`: texto remoto só entra no terminal por `printable`; IDs são revalidados antes de entrar em URL (`validate_work_uuid`, `validate_github_repo`); link de draft-PR só é mostrado se for exatamente uma URL de pull request do GitHub e apontar para o repositório citado (`github_pull_request_url`); resposta 2xx com corpo ilegível é reportada como resultado desconhecido com o comando seguro para reexecutar, nunca como sucesso ou falha. — `crates/account-cli/src/work.rs`, `parse_reply`.

9. **Retry seguro por `operation_key`/`message_id` em toda mutação do CLI.** Comandos `agents create`, `projects create`, `agents send` (variante `Send` do `CloudAgentsCommand`) e `work` exigem `--operation-key`/`--message-id`; ao perder a resposta, reexecutar com a mesma chave nunca cria o segundo recurso; o Work confirma o digest SHA-256 do contexto de tarefa na resposta e rejeita Work devolvido para outro agente. — `crates/account-cli/src/lib.rs`, `CloudCommand` (`CloudAgentsCommand::Send`); `crates/account-cli/src/work.rs`, `assign`.

10. **Consentimento de compute fora do argv.** O token de confirmação de lançamento de compute é lido de um pipe (`read_confirmation`), com limite de bytes e um único terminador de linha — prova de consentimento assinada nunca vai em argv, que é visível no processo. — `crates/account-cli/src/work.rs`, `read_confirmation`.

11. **Workflows declarativos com portões por papel.** `.codewhale/workflows/stopship.workflow.js`: cadeia explore → implement → reviewer → test → release_lead, cada portão com `on_fail: block`, `max_retries: 0`, `artifact_kind` e `require_explicit_verdict`; prompts obrigam veredito na primeira linha e citação `path: símbolo` como evidência. — `.codewhale/workflows/stopship.workflow.js`, `gates`.

12. **Best-of-n com worktree isolado e avaliação dona do runtime.** `operate_best_of_n.workflow.js`: n candidatos (2–16) em worktrees independentes com `writeAuthority: "worktree_write"`, proibição de ver outros candidatos; `self_verdict` do candidato é "informacional" e só `task.verifyCandidate` do host (evaluate + replay limpo) passa portão duro; promoção é `proposal_only` com revisão humana explícita. — `.codewhale/workflows/operate_best_of_n.workflow.js`, `task.verifyCandidate`.

13. **Autoria de workflow baixada para IR tipada sem executar JS.** `issue_audit.workflow.js` declara que o JS declarativo é compilado para IR de Workflow tipada, não interpretado em runtime — superfície de execução mínima. — `.codewhale/workflows/issue_audit.workflow.js`, `workflow`.

14. **Auditoria de leitura paralela com síntese tolerante a falha.** Scouts paralelos (crates, `unsafe`, `unwrap`) e sintetizador `type: "review"` explicitamente read-only, com comentário no código explicando que `type: "general"` seria write-capable e reivindicaria a raiz do workspace; o scout paralelo (`operate_parallel_scout.workflow.js`) filtra slots nulos e relata quais falharam. — `.codewhale/workflows/operate_read_audit.workflow.js`, `parallel`.

## Mecanismos que valem para o zylos

**1. Catálogo de capacidades versionado (`RuntimeCapabilities`).**
- Onde: `crates/app-server-protocol/src/runtime.rs`, `RuntimeCapabilities`.
- O que é: um único struct serializável que o runtime anuncia e o cliente usa para decidir o que chamar; campos novos são aditivos com `#[serde(default)]` na leitura e obrigatórios na escrita.
- Por que importa: o zylos tem gateway + cockpit Leptos + desktop + CLI; hoje cada cliente adivinha. Um `GET /v1/runtime/info` tipado mata o bug de "aba que depende de rota que não existe" (o problema das 41 abas do F23).

**2. Idempotência durável por `operation_key`.**
- Onde: `crates/app-server-protocol/src/runtime.rs` (`turn_operation_idempotency`, `turn_operation_lookup`, `automation_mutation_preconditions`); `crates/account-cli/src/work.rs` (`assign`, mensagem "re-run with the same --message-id").
- O que é: toda mutação aceita uma chave estável; retry exato devolve o recurso original; a mensagem de erro de rede instrui o comando seguro.
- Por que importa: o zylos já tem lease de execução (26.5), mas não idempotência de criação de thread/turno no gateway. Isso elimina a classe inteira de "duplo clique criou duas execuções".

**3. Envelope de eventos com `seq` e replay por `Last-Event-ID`.**
- Onde: `crates/app-server-protocol/src/runtime.rs`, `RuntimeEventEnvelope` + flag `event_stream_resume`.
- O que é: journal durável com sequência por thread; o `seq` vira `id:` do SSE e o navegador reconecta sem cursor na query string.
- Por que importa: cobre diretamente o F18 (cockpit servido pelo gateway com estado persistente); reconexão de SSE do cockpit hoje perderia eventos.

**4. Trabalho confinado por thread com worktrees e consentimento de shell.**
- Onde: `crates/app-server-protocol/src/runtime.rs` (`thread_scoped_git_writes`, `thread_scoped_terminals`, `thread_shell_consent`, `worktrees`).
- O que é: git, arquivos, snapshots, terminais e worktrees todos aceitam escopo de thread; opt-in de shell é verificado contra política e não pode ser ampliado durante um turno ativo.
- Por que importa: dialoga com o 37.15 (divisão de mudança em worktrees) e o 32.10 (painel de agentes paralelos com worktree); a regra "consentimento não se amplia em turno ativo" é uma trava de segurança que o F15 não tem.

**5. Cliente de controle-plano com confiança zero (`account-cli/src/work.rs`).**
- Onde: `crates/account-cli/src/work.rs`, `printable`, `github_pull_request_url`, `parse_reply`, `read_confirmation`.
- O que é: sanitização de todo texto remoto, validação de IDs antes de URL, resultado desconhecido em vez de falha/sucesso, consentimento fora do argv.
- Por que importa: modelo exato para o CLI e o relay do celular do zylos (38.2/38.4); o conceito de "resultado desconhecido" é o que falta no 32.4 do plano para ações externas.

**6. Portões por papel com evidência `path: símbolo` obrigatória.**
- Onde: `.codewhale/workflows/stopship.workflow.js`, `gates`; `task.verifyCandidate` no best-of-n.
- O que é: cadeia de papéis onde cada portão exige veredito explícito + citação concreta de código; o veredito do candidato nunca passa portão, só a avaliação dona do runtime (com replay limpo).
- Por que importa: é a versão operada do 36.1/36.3 (seletor cego, avaliador só pelo sandbox) e do 32.3 (juiz por evidência); o formato "matriz de evidências que sobrevive à compactação do handoff" é diretamente reaproveitável no coordenador do F31.

## O que já existe no plano do zylos

- **ACP/MCP como agente e cliente com testes de conformidade** → F27 (27.15–27.28) já cobre; o codewhale serve como referência de contrato pinado, não como item novo.
- **Aprovações, regras lembradas, expiração** → F15 (15.1–15.9) e 35.3 cobrem a superfície de aprovação; o `approval_remember_workspace` do codewhale equivale ao 15.5.
- **Memória nativa** → F22; o endpoint `GET /v1/memory` do codewhale é só inspeção, nada além do plano.
- **Assinatura Ed25519 com anti-replay** → 35.4 já cobre (o fleet/fatos do codewhale reforça o desenho, mas o item existe).
- **Sandbox, executores, WASM** → F17; nada de novo.
- **Revisão com evidência e replay limpo** → 36.1–36.8 (F36) e 32.3 já cobrem o portão por evidência e a avaliação dona do runtime; o workflow best-of-n é confirmação, não lacuna.
- **Trabalho em segundo plano e fila durável** → 37.14 e 34.10 cobrem durabilidade de turno/trabalho em nível de execução.

## O que construir no zylos (como e por quê)

**A. Catálogo de capacidades versionado no gateway.**
- Como: crate `zylos-capacidades` (ou módulo em `apps/zylos-gateway/src/capacidades.rs`). Um struct `Capacidades` com `#[serde(default)]` em toda flag, rota `GET /api/v1/capacidades`, e o cockpit consultando na inicialização para mostrar/ocultar abas (cai junto no 23.3). Codegen de TypeScript é opcional — começar só com Rust.
- Passos: (1) inventariar as rotas reais do gateway e classificar por flag; (2) publicar o struct com teste que falha se uma rota existe sem flag; (3) cockpit consome e remove os `if (rota) else placeholder`.
- Riscos: catálogo mentir (rota existe mas flag errada) — o teste de paridade rota↔flag é o que evita; drift entre gateway e desktop.
- Por quê: mata a classe de "casca" detectada pelo 13.5/23.5 na origem, não por grep.

**B. Idempotência durável por `operation_key` no gateway.**
- Como: tabela `operacoes(id TEXT PK, tenant_id, tipo, recurso_id, criado_em)`; `POST /execucoes`, criação de thread e início de turno aceitam `operation_key`; retry com a mesma chave devolve o recurso original (200, não 409). Lookup de somente leitura `GET /operacoes/:chave` para o cliente decidir.
- Passos: (1) migrar schema (18.3); (2) aplicar primeiro em criação de execução (o caso de maior custo quando duplica); (3) mensagem de erro de rede instrui "reexecute com a mesma chave" (padrão do `work.rs`).
- Riscos: chaves geradas mal (cliente aleatório a cada retry vence o propósito) — exigir chave estável no SDK/CLI do zylos; limpeza de chaves antigas.
- Por quê: 32.4 cobre idempotência de ações *externas*; falta a de *criação de recursos* no gateway.

**C. Envelope de eventos com `seq` e replay SSE por `Last-Event-ID`.**
- Como: no `agui_api.rs`/`execucoes_api.rs` (16.9 já filtra por tenant). Escrever cada evento com `seq` durável por execução, emitir como `id:` do SSE, e no reconect (header `Last-Event-ID`) replays do journal a partir dali.
- Passos: (1) journal de eventos persistido por execução com `seq` monotônico; (2) rota de eventos aceita `Last-Event-ID`; (3) teste de desconexão forçada no meio de um turno que reconecta sem perder evento.
- Riscos: journal grande — poda por execução arquivada; reordenar eventos de provedores que já chegam fora de ordem.
- Por quê: é pré-condição do F18 (cockpit servido pelo gateway) e do 37.5 (checkpoints); hoje reconexão perde janela de eventos.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.79 | P1 | 3 d | Abas do cockpit deixam de ser casca: o que o servidor não tem nem aparece | Teste de paridade falha se rota existe sem flag; cockpit oculta 3 abas sem rota |
| F39.80 | P1 | 4 d | Duplo clique/retry de rede nunca cria duas execuções ou dois turnos | Retry com mesma `operation_key` devolve o mesmo recurso; sem chave, 400 |
| F39.81 | P1 | 3 d | Reconexão do cockpit/celular não perde evento de execução | Teste de queda no meio de turno reconecta por `Last-Event-ID` sem perda |
| F39.82 | P2 | 2 d | Cliente CLI/retry seguro: erro de rede diz o comando seguro para reexecutar | Em 10 falhas de rede simuladas, 0 duplica e todas dizem o comando com a chave |

## Licença e riscos de reaproveitamento
MIT — uso livre com atribuição; `crates/app-server-protocol` tem dupla Apache-2.0/MIT e NOTICE (deriva do upstream Codex, tag `rust-v0.166.0`), o que exige manter o aviso se trechos do protocolo forem copiados. Risco maior não é legal, é de acoplamento: o `RuntimeCapabilities` do codewhale está fundido ao modelo de dados deles (threads, fleets, worktrees); para o zylos vale o *padrão* (struct de flags com defaults, teste de paridade, codegen), não o tipo pronto. Os workflows JS são fixtures de demonstração, não biblioteca.

## Recomendação (uma linha)
Reaproveitar como referência de desenho os três mecanismos que o plano do zylos não tem — catálogo de capacidades com teste de paridade, idempotência por `operation_key` no gateway e replay SSE por `Last-Event-ID` — e tratar o resto (ACP, aprovações, Ed25519, portões por evidência) como confirmação de que o que já está no F15/F27/F35/F36 está no caminho certo.

## Conferência automática das âncoras

20 caminhos citados; todos encontrados na árvore do repositório. 61 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
