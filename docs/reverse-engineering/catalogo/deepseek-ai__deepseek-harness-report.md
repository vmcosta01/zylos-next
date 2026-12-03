> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# deepseek-ai/deepseek-harness — relatório espectro

## Veredito (uma frase)
Monorepo de harness de agentes em TypeScript (MIT) cujo conteúdo verificável no código mostrado é uma biblioteca madura de notas de arquitetura arquivadas — os pacotes citados no rascunho não aparecem no código exibido e não podem ser confirmados como âncoras.

## O que o repositório faz de verdade (lido no código)

1. **Biblioteca de notas de arquitetura versionadas por data**, com espelhamento trilíngue (en/zh/i18n YAML) por documento. Âncora: `.agents/notes/archived/architecture/`, símbolo `2026-06-11-content-block-vocabulary.md` (+ `.i18n.yaml`, `.zh.md`).
2. **Vocabulário de blocos de conteúdo** como contrato compartilhado da interface do agente. Âncora: `.agents/notes/archived/architecture/2026-06-11-content-block-vocabulary.md`.
3. **DSL de esquema customizado** para definição de ferramentas/config. Âncora: `.agents/notes/archived/architecture/2026-06-11-custom-schema-dsl.md`.
4. **Taxonomia de eventos de microkernel**. Âncora: `.agents/notes/archived/architecture/2026-06-11-microkernel-event-taxonomy.md`.
5. **Validação de argumentos em tempo de execução** como nota própria. Âncora: `.agents/notes/archived/architecture/2026-06-11-runtime-arg-validation.md`.
6. **Taxonomia de erros estruturados**. Âncora: `.agents/notes/archived/architecture/2026-06-11-structured-error-taxonomy.md`.
7. **Esquemas de ferramenta na montagem do prompt**. Âncora: `.agents/notes/archived/architecture/2026-06-11-tool-schemas-in-prompt-assembly.md`.
8. **Persistência de sessão documentada**. Âncora: `.agents/notes/archived/architecture/2026-06-14-session-persistence.md`.
9. **Invariante de fechamento de turno** tratada como contrato. Âncora: `.agents/notes/archived/architecture/2026-06-15-turn-enclosure-invariant.md`.
10. **Filesystem como "capability seam"** e cwd por sessão. Âncoras: `2026-06-17-filesystem-capability-seam.md`, `2026-07-02-fs-per-session-cwd.md`.
11. **Contratos de ciclo de vida e propriedade de agentes** e **coordenador de escrita de persistência compartilhada**. Âncoras: `2026-06-18-agent-lifecycle-and-ownership-contracts.md`, `2026-06-18-shared-persistence-write-coordinator.md`.
12. **IDs com marca de tipo** e **runtime genérico de ferramentas de longa duração**. Âncoras: `2026-06-20-branded-ids.md`, `2026-06-20-generic-long-running-tool-runtime.md`.
13. **Hierarquia de pacotes, cabeçalhos obrigatórios de atribuição e extração de apps de exemplo**. Âncoras: `2026-06-20-package-hierarchy.md`, `2026-06-21-mandatory-app-attribution-headers.md`, `2026-06-20-extract-example-app-packages.md`.
14. **Contexto de arquivo como portão de eventos**, **bash/stdin/env como API de plugin confiável**, **portas de listagem de diretório**, **hunk diffs aplicados no resultado**. Âncoras: `2026-06-26-file-context-as-event-gate.md`, `2026-06-30-bash-stdin-env-trusted-plugin-api.md`, `2026-07-03-filesystem-directory-listing-seam.md`, `2026-07-02-result-time-applied-hunk-diffs.md`.
15. **Windows em primeiro lugar**: permissões de FS e publicação JSONL durável no Windows; eventos de ciclo de vida de subagente; contextos de escopo de agente e store de camadas; compactação pós-chamada com recuperação de overflow; retenção de resultado de ferramenta; catálogo de modelos LLM com seleção via ACP. Âncoras: `2026-07-05-windows-fs-permissions.md`, `2026-07-05-windows-jsonl-durable-publish.md`, `2026-07-05-subagent-provider-lifecycle-events.md`, `2026-07-08-agent-scope-contexts.md`, `2026-07-12-agent-scope-runtime-design.md`, `2026-07-12-scoped-layers-store.md`, `2026-07-10-after-call-compaction-pressure-and-overflow-recovery.md`, `2026-07-06-tool-result-retention-library.md`, `2026-07-15-llm-model-catalog-and-acp-selection.md`.

**Nota de revisão**: os símbolos e caminhos de pacote citados no rascunho (`AcpSession` em `packages/acp/acp/src/index.ts`, `TypertGatewayService`, `RemoteAccessService`, `JobController`, `DeepSeekAuth`, `DeepSeekAccount`) **não aparecem no código exibido** — nenhum foram sustentados como âncora.

## Mecanismos que valem para o zylos

**1. Compactação pós-chamada dirigida por pressão, com recuperação de overflow** (`2026-07-10-after-call-compaction-pressure-and-overflow-recovery.md`). O que é: compactar quando a chamada termina e a janela está sob pressão, com caminho de recuperação se estourar. Por que importa: refina diretamente os itens 37.6 e 35.8 do plano — o gatilho "após a chamada" é mais barato que compactar no meio do turno.

**2. Retenção de resultado de ferramenta como política** (`2026-07-06-tool-result-retention-library.md`). O que é: biblioteca que decide por política o que fica na conversa e o que é descartado. Por que importa: dá desenho concreto à poda de resultados do 35.8, hoje citada sem biblioteca.

**3. Filesystem como capability seam com cwd por sessão** (`2026-06-17-filesystem-capability-seam.md`, `2026-07-02-fs-per-session-cwd.md`). O que é: acesso a arquivos mediado por capacidade e um diretório de trabalho por sessão. Por que importa: alinha com o isolamento por tenant do 16.4 e com os executores do F17 — a fronteira de capacidade é o mesmo desenho.

**4. Publicação JSONL durável no Windows** (`2026-07-05-windows-jsonl-durable-publish.md`). O que é: append durável de log de eventos no Windows sem fsync caro, com preocupação explícita com a plataforma. Por que importa: o zylos é Windows-first (F17, 13.1, 34.16); o padrão serve para o rastro e para `chat.jsonl` do 31.1.

**5. Invariante de fechamento de turno** (`2026-06-15-turn-enclosure-invariant.md`). O que é: o turno é contrato — todo evento pertence a um turno fechado. Por que importa: sustenta 34.10 (resiliência de turno) e 37.19 (eventos externos entrando no turno).

**6. Catálogo de modelos LLM com seleção via ACP** (`2026-07-15-llm-model-catalog-and-acp-selection.md`). O que é: o catálogo alimenta a negociação de modelo com o editor via ACP. Por que importa: casa com 28.3 (capacidades do modelo) e 27.20–27.28 (ACP) — capacidades e catálogo numa fonte só.

## O que já existe no plano do zylos

- **ACP servidor/cliente e sessões**: 27.15–27.28 — cobre o lado ACP; o catálogo de modelos na seleção ACP pode entrar no 27.13/28.3.
- **Compactação e contexto**: 37.6 e 35.8 — o mecanismo 1 é refinamento, não lacuna.
- **Memória/contexto em camadas e poda**: 35.8, 34.20 — o mecanismo 2 é especificação do mesmo desenho.
- **FS mediado por capacidade e cwd por sessão**: 16.4, F17 inteiro — o mecanismo 3 valida, não duplica.
- **Logs duráveis**: 31.1 (`chat.jsonl`), 20.4 (rotação de log) — o mecanismo 4 refina o 20.4 para o caso Windows.
- **Turnos e eventos**: 34.10, 37.19, 37.3 — o mecanismo 5 é especificação.
- **Acesso remoto e gateway**: 32.12, 18.5, F29 — as afirmações do rascunho sobre mux de streams, snapshot de acesso e job-controller não puderam ser verificadas no código mostrado e foram retiradas.

## O que construir no zylos (como e por quê)

Resta pouco além do plano; os desenhos verificáveis que faltam especificar:

1. **Política de retenção de resultado de ferramenta** — módulo `crates/zylos-agente/src/retencao.rs` (especifica o 35.8). Passos: perfil por ferramenta com política declarativa (`manter | resumir | descartar | gravar_na_memoria`); aplicada no mesmo ponto do gancho pós-ferramenta do 37.3; testes por política. Risco: política agressiva perde contexto que o modelo precisaria — começar com descartar apenas acima de teto de bytes.
2. **Log de eventos durável com padrão JSONL no Windows** — em `crates/zylos-agente/src/duravel.rs` e no rastro (refina 20.4 e 31.1). Passos: append-only com flush por lote, teto e rotação diária já previstos no 20.4; teste de recuperação após `kill -9` no Windows (o CI do 13.1 já existe). Risco: perda da última linha em queda — aceitar explicitamente e documentar.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.44 | P1 | 2 d | Respostas longas não estouram a janela: o resultado gigante vira resumo/memória, a conversa segue sem travar | Política por ferramenta aplicada no gancho pós-ferramenta; teste: resultado de 1 MB acima do teto não entra integralmente na conversa |
| F39.45 | P2 | 1 d | No Windows, o histórico sobrevive a queda abrupta do processo; o rastro não perde blocos inteiros | Teste de caos do 13.8 no Windows: `kill -9` no meio de append; ao reiniciar, JSONL válido até o último lote flushed |

*Os demais desenhos citados (mux de streams, snapshot de acesso, job por offset, credenciais sem eco de chave) foram retirados porque não puderam ser confirmados no código mostrado; se os pacotes forem exibidos, podem reentrar como itens.*

## Licença e riscos de reaproveitamento
MIT — permissiva, cópia e adaptação legais com atribuição. Riscos: todo o conteúdo verificável é TypeScript e prosa de especificação — nada portável a Rust direto; o valor real está nas notas arquivadas (`.agents/notes/archived/architecture/`), que valem como especificação lida, não como código; o rascunho original citava pacotes e símbolos não confirmáveis — cuidado com relatos de segunda mão sobre esse repositório.

## Recomendação (uma linha)
Usar o repositório como biblioteca de especificações (retenção de resultado, JSONL durável no Windows, invariante de turno) nos itens F39.44–F39.45; nenhum código a portar e nenhuma âncora de pacote reutilizável sem verificação adicional.

## Conferência automática das âncoras

35 caminhos citados; não encontrados na árvore: `.i18n.yaml`, `.zh.md`. 7 símbolos citados; não achados nos arquivos lidos: `AcpSession`, `TypertGatewayService`, `RemoteAccessService`, `JobController`, `DeepSeekAuth`, `DeepSeekAccount`, `chat.jsonl`.
