# Auditoria 1: índice, checagem de links e skills documentais

- **Data:** 01/12/2026
- **Auditor:** gpt-6-astra via GhostCLI (família diferente do gerador), contexto zero, prompt neutro ("tente refutar, derive as alegações você mesmo")
- **Entrada:** diff do branch `claude/project-thread-ncclza` sem o índice gerado e sem os `SKILL.md`, o início do índice, duas skills portadas e o original de uma delas
- **Veredito:** CHANGES_REQUIRED

## Achados e destino

| # | Severidade | Achado | Destino |
|---|-----------|--------|---------|
| 1 | crítico | `sem_codigo` não trata cerca de 4 crases (```` com ``` dentro) | **Corrigido:** a cerca guarda caractere e tamanho e só fecha com linha da mesma cerca de tamanho igual ou maior (CommonMark). Teste `cerca_com_linguagem_e_cerca_longa`. A parte sobre info-string (```rust) não procede: a abertura com linguagem já era tratada |
| 2 | crítico | Destinos novos (`monitoring-observability.runbook.yaml`, `soar-sentinel-auto-remediation.md`, `hitl-approval.runbook.yaml`) não existiriam | **Refutado:** os três arquivos existem no `master`; `cargo xtask links` dá "nenhum link relativo quebrado em 464 arquivos" |
| 3 | aviso | Rótulo do link diz `.md` e o destino é `.yaml` | **Corrigido** em `playbooks/aiops-anomaly-response.md`, `runbooks/sentinel-aiops.md` e `arquivo/operacao/runbooks/resolver-conflicts.md` |
| 4 | aviso | Número mágico `>= 28` no teste das skills | Mantido de propósito: é o piso que pega a tabela do `AGENTS.md` mudar de formato e o parser devolver menos nomes; a lista real é comparada nome a nome |
| 5 | aviso | Parser da tabela do `AGENTS.md` depende da coluna 2 | Mantido: se a coluna mudar, o piso do achado 4 falha com a lista achada na mensagem |
| 6 | menor | Caminho absoluto `C:/Users/...` no handoff F8→F9 | **Corrigido:** o link novo cita a pasta sem o caminho absoluto |
| 7 | menor | `crate::raiz()` e `crate::chave()` podem não existir | **Refutado:** existem em `xtask/src/main.rs`; `cargo clippy -p xtask -- -D warnings` limpo |
| 8 | menor | `indice --conferir` pode oscilar entre sistemas | Não roda no CI (de propósito, para não travar PRs paralelos); a ordenação é por bytes do caminho, igual em qualquer sistema |
| 9 | aviso | Documento fora das pastas conhecidas cai em "Outros documentos" | Comportamento desejado: aparece no índice em vez de sumir. Hoje a seção está vazia |
| 10 | menor | Fallback para "Outros" sem aviso | Igual ao 9 |
