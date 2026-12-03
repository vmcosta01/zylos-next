# Relatório de engenharia reversa por leitura: 0xranx/OpenContext
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação
* **Repo:** 0xranx/OpenContext
* **Commit e data:** 0649e7134346f6f5038a9b29cc5c824ae6a54f3f (2026-06-16)
* **Licença:** MIT (`LICENSE:1`), mas `package.json:40` declara `Apache-2.0`. Conflito de metadados.
* **Linguagens:** Rust (28), JavaScript (81), JSX (41), JSON (20).
* **Arquivos versionados:** 242.
* **Trivialidade:** Não é trivial. Contém core Rust, bindings NAPI, app Tauri, servidor MCP e CLI Node. A rodada esperava "Memória persistente com GUI reaproveitando a CLI". O código confirma: o core Rust é compartilhado entre o binário Tauri (GUI) e os bindings NAPI usados pela CLI Node e pelo servidor MCP.

## 2. Propósito e público
O README diz: "Give your AI assistant a persistent memory", "Bring your own coding agent".
O código faz: Store de documentos Markdown locais com indexação vetorial e busca híbrida, exposto via Model Context Protocol (MCP) e CLI para agentes externos (Cursor, Claude Code, Codex). O público são desenvolvedores que querem contexto compartilhado entre sessões de IA sem depender de nuvem proprietária.

## 3. Arquitetura e stack
* **Core:** Rust (`crates/opencontext-core`), usa `rusqlite` para metadados, `lancedb` para vetores, `pulldown-cmark` para parsing.
* **Bindings:** NAPI-RS (`crates/opencontext-node`) para expor o core ao Node.js.
* **Desktop:** Tauri (`src-tauri`) com frontend React/JSX.
* **CLI/MCP:** Node.js (`bin/oc.js`, `src/mcp/server.js`).
* **Persistência:** SQLite para grafo de pastas/docs, LanceDB para embeddings, sistema de arquivos para o conteúdo real.

## 4. Funcionalidades principais
* **Gestão de Contexto:** Criação e renomeação de pastas e docs com cascata de atualizações no SQLite (`crates/opencontext-core/src/lib.rs:300`).
* **Busca Híbrida:** Fusão RRF (Reciprocal Rank Fusion) entre busca vetorial e BM25 (`crates/opencontext-core/src/search/searcher.rs:334`, `crates/opencontext-core/src/search/searcher.rs:140`).
* **Chunking Semântico:** Respeita headings Markdown e limites de caracteres, suportando CJK (`crates/opencontext-core/src/search/chunker.rs:36`).
* **Sincronização de Índice:** Barramento de eventos `tokio::sync::broadcast` atualiza o índice vetorial em lotes a cada 5 minutos (`crates/opencontext-core/src/search/index_sync.rs:47`, `crates/opencontext-core/src/search/index_sync.rs:54`).
* **RPC de Agentes:** Gerenciamento de processos filhos para Codex/Claude/OpenCode via Tauri (`src-tauri/src/agent_rpc.rs:11`).

## 5. Modelo de extensão / integrações / APIs expostas
* **MCP Server:** Ferramentas `oc_search`, `oc_manifest`, `oc_resolve` via stdio (`src/mcp/server.js:29`).
* **Slash Commands:** Geração de artefatos para Cursor/Claude/Codex no comando `oc init` (`bin/oc.js:277`).
* **Event Bus:** Interno, não exposto para plugins externos, apenas para sincronização de índice (`crates/opencontext-core/src/events.rs:58`).

## 6. Estado, persistência, memória
* Metadados (pastas, docs, `stable_id` UUID) em SQLite (`crates/opencontext-core/src/lib.rs:135`).
* Vetores de embedding em LanceDB (`crates/opencontext-core/src/search/vector_store.rs:46`).
* Configuração de API e modelos em `config.json` ou `config.toml` (`crates/opencontext-core/src/search/config.rs:200`).
* Conteúdo real persistido em sistema de arquivos (`contexts/`).

## 7. Segurança
* Chaves de API lidas de variáveis de ambiente ou arquivo local, mascaradas na UI (`src-tauri/src/commands/context.rs:306`).
* Tauri restringe spawn de shell para `bash`, `sh`, `cmd`, `powershell` via capabilities (`src-tauri/capabilities/default.json:14`).
* Sem sanitização profunda de input SQL além de `rusqlite` params. [NÃO-VERIFICADO] se há validação de path traversal fora do `normalize_folder_path`.

## 8. Build, testes, CI
* Testes Node nativos com `node --test` (`tests/native/store-native.test.js:57`).
* Testes Rust unitários no core (`crates/opencontext-core/src/tests.rs:4`).
* Build Tauri via `tauri build` (`package.json:27`).
* Scripts de hook no `prepare` (`package.json:11`).

## 9. Pontos de atenção e riscos
* **Licença:** Conflito entre o arquivo `LICENSE` (MIT) e o `package.json` (Apache-2.0). Risco de compliance para empacotamento.
* **Dependência de API:** Exige API externa (OpenAI/DashScope) para embeddings, sem fallback local offline no core Rust (`crates/opencontext-core/src/search/embedding.rs:61`).
* **Custo de Sincronização:** Index Sync rodando em background a cada 5 minutos pode causar picos de uso de API e latência se houver muitas alterações (`crates/opencontext-core/src/search/index_sync.rs:54`).

## 10. Escopo da leitura
* **Lido:** `LICENSE`, `README.md`, `package.json`, `crates/opencontext-core/src/**/*.rs`, `crates/opencontext-node/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/src/commands/*.rs`, `src-tauri/src/agent_rpc.rs`, `src/core/*.js`, `src/mcp/server.js`, `bin/oc.js`, `tests/**/*.js`.
* **Fora:** Frontend React/JSX detalhado, scripts de CI (.github), bins nativos pré-compilados.

## 11. Para o zylos-next (F34)
* **O que construir:** Nada.
* **Como (em Rust):** N/A.
* **Por quê:** O repositório é um gerenciador de contexto local com RAG básico e MCP. O zylos já possui `zylos-memory-system` (ContextGraph, VectorStore, 4-Scope Isolation) e `zylos-rag` (Chunker, Embeddings). A GUI é coberta pelo `zylos-cockpit` e a CLI pelo `zylos-cli`. A integração MCP já existe em `zylos-hermes-adapter`.
* **O que o zylos já tem:** `crates/zylos-memory-system` (VectorStore, SQLite WAL, isolamento Global/Team/Agent/Task), `crates/zylos-rag` (pedacos, Embeddings), `apps/zylos-cli`.
* **Veredito final:** JÁ COBERTO, o zylos-memory-system e zylos-rag já implementam memória persistente, busca vetorial e chunking com isolamento de escopo e grafos de contexto superiores à abordagem plana de pastas do OpenContext.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 23 |
| Corretas de primeira | 23 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
