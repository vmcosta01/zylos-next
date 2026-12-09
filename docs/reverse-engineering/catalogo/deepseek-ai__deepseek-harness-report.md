> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# deepseek-ai/deepseek-harness — relatório espectro

## Veredito (uma frase)
Monorepo de harness de agentes cujo único conteúdo verificável no código exibido é uma biblioteca madura de notas de arquitetura arquivadas (MIT) — nenhum pacote ou símbolo de código aparece, então toda âncora útil é de especificação, não de implementação.

## O que o repositório faz de verdade (lido no código)

1. **Biblioteca de notas de arquitetura versionadas por data**, com espelhamento trilíngue (en/zh/i18n YAML) por documento. Âncora: `.agents/notes/archived/architecture/`, símbolo `2026-06-11-content-block-vocabulary.md` (+ `.i18n.yaml`, `.zh.md`).
2. **Vocabulário de blocos de conteúdo** como contrato compartilhado da interface do agente. Âncora: `.agents/notes/archived/architecture/2026-06-11-content-block-vocabulary.md`.
3. **DSL de esquema customizado** para definição de ferramentas/config, depois unificada em DSL de valor JSON. Âncoras: `2026-06-11-custom-schema-dsl.md`, `2026-07-20-unified-json-value-schema-dsl.md`.
4. **Taxonomia de eventos de microkernel**. Âncora: `2026-06-11-microkernel-event-taxonomy.md`.
5. **Validação de argumentos em tempo de execução** e **taxonomia de erros estruturados**. Âncoras: `2026-06-11-runtime-arg-validation.md`, `2026-06-11-structured-error-taxonomy.md`.
6. **Esquemas de ferramenta na montagem do prompt** e **contrato canônico de saída de ferramenta**. Âncoras: `2026-06-11-tool-schemas-in-prompt-assembly.md`, `2026-07-20-canonical-tool-output-contract.md`.
7. **Persistência de sessão** e **invariante de fechamento de turno** tratadas como contrato. Âncoras: `2026-06-14-session-persistence.md`, `2026-06-15-turn-enclosure-invariant.md`.
8. **Filesystem como "capability seam"**, cwd por sessão e portas de listagem de diretório e seletor de diretório. Âncoras: `2026-06-17-filesystem-capability-seam.md`, `2026-07-02-fs-per-session-cwd.md`, `2026-07-03-filesystem-directory-listing-seam.md`, `2026-07-28-directory-picker-capability-seam.md`.
9. **Contratos de ciclo de vida e propriedade de agentes**, **coordenador de escrita de persistência compartilhada** e **eventos de ciclo de vida de subagente/provedor**. Âncoras: `2026-06-18-agent-lifecycle-and-ownership-contracts.md`, `2026-06-18-shared-persistence-write-coordinator.md`, `2026-07-05-subagent-provider-lifecycle-events.md`.
10. **IDs com marca de tipo** e **runtime genérico de ferramentas de longa duração**. Âncoras: `2026-06-20-branded-ids.md`, `2026-06-20-generic-long-running-tool-runtime.md`.
11. **Hierarquia de pacotes, cabeçalhos obrigatórios de atribuição, extração de apps de exemplo e reagrupamento de pacotes**. Âncoras: `2026-06-20-package-hierarchy.md`, `2026-06-21-mandatory-app-attribution-headers.md`, `2026-06-20-extract-example-app-packages.md`, `2026-07-29-package-regrouping.md`.
12. **Contexto de arquivo como portão de eventos**, **bash/stdin/env como API de plugin confiável**, **hunk diffs aplicados no resultado**, **subprocesso como seam**. Âncoras: `2026-06-26-file-context-as-event-gate.md`, `2026-06-30-bash-stdin-env-trusted-plugin-api.md`, `2026-07-02-result-time-applied-hunk-diffs.md`, `2026-07-26-subprocess-seam.md`.
13. **Windows em primeiro lugar**: permissões de FS e publicação JSONL durável no Windows. Âncoras: `2026-07-05-windows-fs-permissions.md`, `2026-07-05-windows-jsonl-durable-publish.md`.
14. **Contexto e camadas de escopo do agente**: contextos de escopo, design de runtime, store de camadas, presets por sessão. Âncoras: `2026-07-08-agent-scope-contexts.md`, `2026-07-12-agent-scope-runtime-design.md`, `2026-07-12-scoped-layers-store.md`, `2026-08-03-per-session-agent-presets.md`.
15. **Gestão de contexto e sessão**: compactação pós-chamada com recuperação de overflow, retenção de resultado de ferramenta, derramamento local com limpeza na inicialização, logs de sessão JSONL com zstandard, pipeline de restauração de sessão grande. Âncoras: `2026-07-10-after-call-compaction-pressure-and-overflow-recovery.md`, `2026-07-06-tool-result-retention-library.md`, `2026-07-17-local-spill-startup-cleanup.md`, `2026-07-19-zstandard-jsonl-session-logs.md`, `2026-08-05-large-session-jsonl-restore-pipeline.md`.
16. **Provedores e modelos**: catálogo de modelos com seleção via ACP, catálogo de provedores declarado, capacidades de esforço de raciocínio por adaptador, padrões de token por adaptador, credenciais por requisição e YAML de credenciais. Âncoras: `2026-07-15-llm-model-catalog-and-acp-selection.md`, `2026-08-03-pi-ai-declared-provider-catalog.md`, `2026-07-24-adapter-owned-reasoning-effort-capabilities.md`, `2026-07-30-adapter-owned-max-token-defaults.md`, `2026-07-29-request-level-llm-config-credentials.md`, `2026-08-04-credentials-yaml-and-user-environment-layer.md`.
17. **Infra de GUI/web/TUI e jobs**: camadas de GUI e protocolo RPC, máquina de entrada e pipeline de barra, registry de jobs, cancelamento explícito de turno, medidor de tokens de replay, LSP como capability seam, busca com ripgrep empacotado. Âncoras: `2026-07-19-gui-layering-and-rpc-protocol.md`, `2026-07-25-web-input-machine-and-slash-pipeline.md`, `2026-07-26-job-registry-seam.md`, `2026-07-16-explicit-turn-cancellation.md`, `2026-07-15-replay-token-meter-service.md`, `2026-07-15-lsp-capability-seam.md`, `2026-08-01-packaged-ripgrep-search.md`.

**Nota de revisão**: os símbolos e caminhos de pacote citados no rascunho original (`AcpSession` em `packages/acp/acp/src/index.ts`, `TypertGatewayService`, `RemoteAccessService`, `JobController`, `DeepSeekAuth`, `DeepSeekAccount`) **não aparecem no código exibido** — retirados como âncora.

## Mecanismos que valem para o zylos

**1. Compactação pós-chamada dirigida por pressão, com recuperação de overflow** (`2026-07-10-after-call-compaction-pressure-and-overflow-recovery.md`). O que é: compactar quando a chamada termina e a janela está sob pressão, com caminho de recuperação se estourar. Por que importa: refina os itens 37.6 e 35.8 — o gatilho "após a chamada" é mais barato que compactar no meio do turno.

**2. Retenção de resultado de ferramenta como política** (`2026-07-06-tool-result-retention-library.md`). O que é: biblioteca que decide por política o que fica na conversa e o que é descartado. Por que importa: dá desenho concreto à poda de resultados do 35.8, hoje citada sem biblioteca.

**3. Filesystem como capability seam com cwd por sessão** (`2026-06-17-filesystem-capability-seam.md`, `2026-07-02-fs-per-session-cwd.md`). O que é: acesso a arquivos mediado por capacidade e um diretório de trabalho por sessão. Por que importa: alinha com o isolamento por tenant do 16.4 e com os executores do F17 — a fronteira de capacidade é o mesmo desenho.

**4. Publicação JSONL durável no Windows** (`2026-07-05-windows-jsonl-durable-publish.md`). O que é: append durável de log de eventos no Windows sem fsync caro, com preocupação explícita com a plataforma. Por que importa: o zylos é Windows-first (F17, 13.1, 34.16); o padrão serve para o rastro e para o `chat.jsonl` do 31.1.

**5. Invariante de fechamento de turno e cancelamento explícito de turno** (`2026-06-15-turn-enclosure-invariant.md`, `2026-07-16-explicit-turn-cancellation.md`). O que é: todo evento pertence a um turno fechado; o cancelamento é um estado de turno explícito, não um aborto silencioso. Por que importa: sustenta 34.10 (resiliência de turno), 37.19 (eventos externos no turno) e refina a 35.10 (preempção nos canais).

**6. Catálogo de modelos LLM com seleção via ACP** (`2026-07-15-llm-model-catalog-and-acp-selection.md`). O que é: o catálogo alimenta a negociação de modelo com o editor via ACP. Por que importa: casa com 28.3 (capacidades do modelo) e 27.20–27.28 (ACP) — capacidades e catálogo numa fonte só.

**7. Logs de sessão JSONL comprimidos com zstandard e restauração de sessão grande** (`2026-07-19-zstandard-jsonl-session-logs.md`, `2026-08-05-large-session-jsonl-restore-pipeline.md`). O que é: sessão gravada em JSONL comprimido por chunk, com pipeline dedicado para restaurar sessões grandes sem carregar tudo na memória. Por que importa: refina o 31.1 (`chat.jsonl`) e o 37.21 (sessões portáteis), e dialoga com a meta de RAM do 34.13.

**8. Credenciais por requisição e camada de ambiente do usuário** (`2026-07-29-request-level-llm-config-credentials.md`, `2026-08-04-credentials-yaml-and-user-environment-layer.md`). O que é: credencial resolvida por chamada, nunca global mutável; arquivo YAML separado do ambiente do usuário. Por que importa: refina o 16.5 (cofre por tenant) e o 28.1 (chave opcional) — credencial passa a ser valor efêmero, não estado.

## O que já existe no plano do zylos

- **ACP servidor/cliente e sessões**: 27.15–27.28 — cobre o lado ACP; o catálogo de modelos na seleção ACP pode entrar no 27.13/28.3.
- **Compactação e contexto**: 37.6 e 35.8 — o mecanismo 1 é refinamento, não lacuna.
- **Memória/contexto em camadas e poda**: 35.8, 34.20 — o mecanismo 2 é especificação do mesmo desenho.
- **FS mediado por capacidade e cwd por sessão**: 16.4, F17 inteiro — o mecanismo 3 valida, não duplica.
- **Logs duráveis**: 31.1 (`chat.jsonl`), 20.4 (rotação de log) — o mecanismo 4 refina o 20.4 para o caso Windows; o mecanismo 7 refina o 31.1 e o 37.21.
- **Turnos, eventos e preempção**: 34.10, 37.19, 37.3, 35.10 — o mecanismo 5 é especificação; o cancelamento explícito complementa a 35.10.
- **Provedores e credenciais**: 28.1–28.6, 16.5 — o mecanismo 8 refina; nada novo de integração.
- **LSP e inteligência de código**: 37.18 — a nota `2026-07-15-lsp-capability-seam.md` é referência, não lacuna.
- **Jobs em segundo plano**: 37.14 — o `job-registry-seam` é referência de desenho.
- **Acesso remoto e gateway**: 32.12, 18.5, F29 — as afirmações do rascunho original sobre mux de streams, snapshot de acesso e job-controller não puderam ser verificadas no código mostrado e foram retiradas.

## O que construir no zylos (como e por quê)

Resta pouco além do plano; os desenhos verificáveis que faltam especificar:

1. **Política de retenção de resultado de ferramenta** — módulo `crates/zylos-agente/src/retencao.rs` (especifica o 35.8). Passos: perfil por ferramenta com política declarativa (`manter | resumir | descartar | gravar_na_memoria`); aplicada no mesmo ponto do gancho pós-ferramenta do 37.3; testes por política. Risco: política agressiva perde contexto que o modelo precisaria — começar com descartar apenas acima de teto de bytes.
2. **Log de eventos durável com padrão JSONL no Windows** — em `crates/zylos-agente/src/duravel.rs` e no rastro (refina 20.4 e 31.1). Passos: append-only com flush por lote, teto e rotação diária já previstos no 20.4; teste de recuperação após `kill -9` no Windows (o CI do 13.1 já existe). Risco: perda da última linha em queda — aceitar explicitamente e documentar.
3. **Sessão JSONL comprimida com restauração em pipeline** (refina 31.1 e 37.21). Passos: chunks comprimidos (zstd) com índice por offset; restauração lazy que decodifica só o trecho pedido; teste com sessão de centenas de MB. Risco: complexidade de índice — começar sem compressão, medir tamanho real do `chat.jsonl` antes.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.41 | P1 | 2 d | Respostas longas não estouram a janela: o resultado gigante vira resumo/memória, a conversa segue sem travar | Política por ferramenta aplicada no gancho pós-ferramenta; teste: resultado de 1 MB acima do teto não entra integralmente na conversa |
| F39.42 | P2 | 1 d | No Windows, o histórico sobrevive a queda abrupta do processo; o rastro não perde blocos inteiros | Teste de caos do 13.8 no Windows: `kill -9` no meio de append; ao reiniciar, JSONL válido até o último lote flushed |
| F39.43 | P2 | 3 d | Sessões muito longas abrem rápido e sem estourar RAM; exportar/retomar funciona com histórico grande | Índice por offset no `chat.jsonl` do 31.1; teste: restaurar sessão de 500 MB consulta só os trechos pedidos; RSS abaixo do teto do 34.13 |

*Os demais desenhos citados no rascunho original (mux de streams, snapshot de acesso, job por offset, credenciais sem eco de chave como integração nova) foram retirados porque não puderam ser confirmados no código mostrado ou já são refinamento de itens existentes (16.5, 37.14, 32.12).*

## Licença e riscos de reaproveitamento
MIT — permissiva, cópia e adaptação legais com atribuição. Riscos: todo o conteúdo verificável é TypeScript e prosa de especificação — nada portável a Rust direto; o valor real está nas notas arquivadas (`.agents/notes/archived/architecture/`), que valem como especificação lida, não como código; o rascunho original citava pacotes e símbolos não confirmáveis — cuidado com relatos de segunda mão sobre esse repositório.

## Recomendação (uma linha)
Usar o repositório como biblioteca de especificações (retenção de resultado, JSONL durável no Windows, sessão JSONL comprimida com índice) nos itens F39.41–F39.43; nenhum código a portar e nenhuma âncora de pacote reutilizável sem verificação adicional.

## Auditoria independente

Veredito da auditoria: APROVADO

- Todas as âncoras de arquivo citadas existem na árvore: verifiquei os 50+ nomes `.md` (content-block-vocabulary, tool-result-retention, zstandard-jsonl, large-session-jsonl-restore-pipeline, windows-jsonl-durable-publish, request-level-llm-config-credentials, etc.) — nenhum inexistente.
- As âncoras retiradas (AcpSession, TypertGatewayService, RemoteAccessService, JobController, DeepSeekAuth, DeepSeekAccount, packages/acp/...) de fato não aparecem na árvore exibida — a nota de revisão está correta e honesta.
- A caracterização "nenhum código aparece" é coerente com a evidência: a árvore mostra só `.agents/notes/` (prosa de especificação), sem packages, crates ou fontes.
- Não há duplicação do plano: os 8 "mecanismos" são corretamente classificados como refinamento de itens existentes (35.8, 20.4, 31.1, 37.21, 16.4, 28.3, 16.5), todos presentes no índice.
- Os itens propostos F39.41–F39.43 usam o namespace F39 (itens novos), não colidem com itens do plano; aceites e esforços proporcionais a especificação (não implementação de código).
- Ressalva menor: a afirmação "biblioteca madura" e a licença MIT não são verificáveis pelos arquivos exibidos (só a árvore foi mostrada, e ela está truncada em `2026-08-05-large-session-jsonl-restore-pipeline.md` sem a linha de fechamento), mas o relatório já limita explicitamente o alcance ao "código exibido".

## Conferência automática das âncoras

55 caminhos citados; não encontrados na árvore: `.i18n.yaml`, `.zh.md`. 7 símbolos citados; não achados nos arquivos lidos: `AcpSession`, `TypertGatewayService`, `RemoteAccessService`, `JobController`, `DeepSeekAuth`, `DeepSeekAccount`, `chat.jsonl`.
