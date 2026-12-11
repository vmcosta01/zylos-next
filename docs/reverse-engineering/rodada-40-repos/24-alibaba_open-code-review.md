## alibaba/open-code-review (6bb0753, Go, Apache-2.0)
**O que é:** CLI (`ocr`) de revisão de código por IA com pipeline determinístico: filtra arquivos, agrupa por semântica e roda um subagente por grupo.
**Como funciona:**
- `internal/agent/selection.go` (`whyExcluded`) + `internal/model/preview.go`: filtro de 6 portas (binário, segredo, exclusão do usuário, extensão, caminho padrão, gitignore) com `--preview` explicando cada exclusão.
- `internal/agent/grouping.go`: uma chamada agrupa arquivos (máx. 10 por grupo); cada grupo vira subagente; rodadas por `--effort`; compressão de contexto em 3 zonas (`internal/llmloop/`: 60% assíncrona, 80% síncrona).
- `internal/session/persist.go`: sessão JSONL só-acréscimo com trava para `--resume`; filtro pós-LLM dos comentários; saída NDJSON para agentes (`--audience agent`).
**Ideias novas para o zylos:**
- Filtro de arquivos com motivo de exclusão visível (`--preview`) — estende 48.1/50.1.
- Agrupar arquivos do diff por assunto e revisar cada grupo com um subagente — estende F50.
- Compressão em 3 zonas (assíncrona a 60%, obrigatória a 80%) — estende 44.5/35.8.
- Recuperar JSON de ferramenta com lixo no fim (`internal/reviewtask/tool_args_json.go`) — estende 35.1.
**Veredito:** garimpar.
