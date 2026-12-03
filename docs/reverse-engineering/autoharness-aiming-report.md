# Relatório de engenharia reversa por leitura: aiming-lab/AutoHarness
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação
| Campo | Valor |
| :--- | :--- |
| Repo | aiming-lab/AutoHarness |
| Commit e data | 3561e468f9ca9f9bf282512e695bd32e4e90fef4 (2026-04-02) |
| Licença | MIT (`LICENSE:1`), mas com divergência de copyright: "AgentLint Contributors" (`LICENSE:3`) vs "AutoHarness" (`README.md:5`) |
| Linguagens | Python (133), Markdown (45), TypeScript (19), YAML (7), JSON (6) |
| Arquivos versionados | 240 |

## 2. Propósito e público
O README diz: "Automated Harness Engineering for AI Agents", focado no gap entre "demo-ready" e produção (`README.md:45`).
O código faz: Middleware de governança comportamental para chamadas de ferramentas de LLM. Intercepta clientes OpenAI e Anthropic (`autoharness/wrap.py:1-20`) para impor regras de segurança, limite de custo e saneamento de output antes e depois da execução real da ferramenta.

## 3. Arquitetura e stack
Python 3.10+, Pydantic v2, PyYAML, Click, Rich (`pyproject.toml:45-50`).
A arquitetura central é o `ToolGovernancePipeline` (`autoharness/core/pipeline.py:74`), que opera em três modos configuráveis via YAML: Core (6 passos), Standard (8 passos) e Enhanced (14 passos) (`autoharness/core/pipeline.py:7-26`). O fluxo orquestra `TurnGovernor`, `RiskClassifier`, `HookRegistry`, `PermissionEngine`, `SessionTrustState` e `AuditEngine` (`autoharness/core/pipeline.py:1-6`).

## 4. Funcionalidades principais
*   **Constitution Engine**: Carrega, valida e funde configurações YAML em cascata (usuário, projeto, local) (`autoharness/core/constitution.py:286-308`).
*   **Pipeline de Governança**: Avalia `ToolCall` contra risco, hooks e permissões, retornando `ToolResult` com status success, blocked ou error (`autoharness/core/pipeline.py:167-189`).
*   **Risk Classifier**: Classificação determinística via regex para bash, secrets e paths, com latência alvo <5ms (`autoharness/core/risk.py:97-141`).
*   **Permission Engine**: Modelo de 3 níveis (ferramenta, caminho, operação) com proteção contra TOCTOU e path traversal (`autoharness/core/permissions.py:286-313`).
*   **Turn Governor**: Limita iterações por turno, detecta espirais de negações consecutivas e bloqueia baseado em risco cumulativo (`autoharness/core/turn_governor.py:73-121`).
*   **Auto-Compact**: Resumo de contexto via LLM com circuit breaker para falhas consecutivas (`autoharness/context/autocompact.py:66-103`).
*   **Cost Tracker**: Atribuição de custo em dólares por tool, agent e workflow baseada em tabelas de pricing hardcoded (`autoharness/observability/cost_attribution.py:265-277`).

## 5. Modelo de extensão / integrações / APIs expostas
*   **Hook I/O Protocol**: `ShellHook` executa comandos externos passando JSON no stdin e lendo stdout, compatível com o protocolo do Claude Code (`autoharness/core/hooks.py:231-250`).
*   **Client Wrapping**: `AutoHarness.wrap()` intercepta `.create()` e `.stream()` de clientes oficiais, injetando addendums no system prompt e bloqueando tool_use blocks (`autoharness/wrap.py:215-241`).
*   **Validação de Output**: `OutputValidator` com retentativa automática (REASK) baseada em schemas Pydantic (`autoharness/validation/output.py:66-84`).
*   **Validation Rails**: Pipeline de 3 estágios (input, execution, output) com decoradores para bloqueio de prompt injection e redação de PII (`autoharness/validation/rails.py:122-141`).

## 6. Estado, persistência, memória
*   **Sessões**: Salvas em Markdown com frontmatter YAML em `~/.autoharness/sessions/` (`autoharness/session/persistence.py:5`).
*   **Traces**: JSON por chamada de ferramenta armazenado em `.autoharness/traces/{session_id}/` para diagnóstico (`autoharness/session/trace_store.py:33-59`).
*   **Audit**: JSONL append-only com hash SHA-256 dos inputs para garantir integridade sem expor dados sensíveis (`autoharness/core/audit.py:257-265`).

## 7. Segurança
*   **Trust Gate**: Bloqueia execução de hooks de projetos não confiáveis via arquivo `trusted_workspaces.json` (`autoharness/core/trust_gate.py:14`).
*   **PII/Secrets**: Regex compilado em hooks de output e risk classifier para detectar emails, SSN, chaves AWS e OpenAI (`autoharness/core/hooks.py:136-144`, `autoharness/validation/rails.py:400-427`).
*   **TOCTOU**: Detecção de vetores de ataque Time-of-Check to Time-of-Use em paths (`autoharness/core/permissions.py:298-304`).
*   **Risco de Injeção**: `ShellHook` executa `subprocess.run` com `shell=True` (`autoharness/core/hooks.py:278-285`), o que é vetorialmente perigoso se o `command` do hook for construído dinamicamente sem sanitização.

## 8. Build, testes, CI
*   Build via Hatchling (`pyproject.toml:1-3`).
*   Testes com Pytest e `pytest-asyncio` (`pyproject.toml:61-67`).
*   Cobertura de testes inclui pipeline de governança, permissões, risk classifier e agent loop (`tests/test_pipeline.py`, `tests/test_permissions.py`, `tests/test_risk.py`, `tests/test_agent_loop.py`).
*   CI [NÃO-VERIFICADO] (pasta `action/` existe, mas conteúdo de workflow não lido).

## 9. Pontos de atenção e riscos
*   **Licença**: MIT, mas o copyright diz "AgentLint Contributors" (`LICENSE:3`), indicando fork ou renomeação de projeto sem limpeza de metadados.
*   **Shell=True**: O uso de `shell=True` no `ShellHook` (`autoharness/core/hooks.py:280`) é um risco de injeção de shell se a constituição for manipulada por atacante.
*   **Pricing Hardcoded**: A tabela de preços de modelos (`autoharness/observability/cost_attribution.py:35-98`) ficará obsoleta rapidamente, exigindo manutenção manual.
*   **Regex de Risco**: Classificação de risco puramente baseada em regex (`autoharness/core/risk.py`) é suscetível a falsos positivos e evasão por ofuscação de comandos bash.

## 10. Escopo da leitura
*   **Lido**: `autoharness/core/`, `autoharness/context/`, `autoharness/session/`, `autoharness/tools/`, `autoharness/validation/`, `autoharness/observability/`, `tests/`, `pyproject.toml`, `LICENSE`, `README.md`.
*   **Fora**: `packages/`, `docs/`, `examples/`, `action/`, `images/`.

## 11. Para o zylos-next (F34)
*   **O que construir**: Nada. O repositório é um framework monolítico de governança de ferramentas (Harness) em Python.
*   **Como o zylos já tem**: O zylos já fragmentou essas responsabilidades em crates Rust especializados e tipados:
    *   *Contexto/Compactação*: `autoharness/context/autocompact.py` vs `zylos-memory-system` e `zylos-rag`.
    *   *Ferramentas/Risco*: `autoharness/core/risk.py` e `permissions.py` vs `zylos-ferramentas` (Perfil/Efeito) e `zylos-agent-shield` (OutputSanitizer).
    *   *Custo*: `autoharness/observability/cost_attribution.py` vs `zylos-analytics`.
    *   *Aprovação/HITL*: `autoharness/core/pipeline.py` (ask) vs `zylos-approval`.
    *   *Persistência*: `autoharness/session/persistence.py` vs `zylos-channels` e `zylos-bot-system`.
*   **Veredito final**: JÁ COBERTO. A rodada F34 antecipou corretamente que "Governança de agente" já estava coberta. O monólito Python do AutoHarness implementa exatamente o que o zylos já possui em `zylos-agent-shield`, `zylos-ferramentas`, `zylos-approval` e `zylos-analytics`, com a vantagem do zylos ter isolamento de memória, tipagem forte e arquitetura de crates. Não há nada no AutoHarness que justifique adoção (34.1, 34.4, 34.18) ou portabilidade.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 33 |
| Corretas de primeira | 33 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
