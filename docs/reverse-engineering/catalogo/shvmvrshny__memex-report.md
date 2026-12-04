> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# shvmvrshny/memex — relatório espectro

## Veredito (uma frase)
Código Go real e bem testado que implementa um servidor de memória tipada em camadas (identidade/pin/semântica/arquitetura), mineração de transcritos, grafo de fatos temporais em SQLite e indexação de código via AST — mecanismos concretos que o plano do zylos cobre só parcialmente (22.x, 34.20, 32.6, 37.3, 37.18).

## O que o repositório faz de verdade (lido no código)
1. Servidor HTTP com rotas de memória (salvar, buscar, listar, apagar, similares, expandir, pin), rotas de fatos (registrar, consultar, expirar, histórico, estatísticas, arquitetura), rotas de rastro (evento, stop, sessões, projetos, checkpoint), `/summarize`, `/mine/transcript` e arquivos estáticos de UI em `/ui/` — `internal/server.go`, `RunServe`.
2. Classificador determinístico de memórias em 9 tipos (decision, preference, event, discovery, advice, problem, context, procedure, rationale) por regex, score por marcadores, bônus por tamanho, confiança = score/3 com piso de 0.3, e desambiguação problema→descoberta por marcadores de resolução e por sentimento positivo (só se já houver marcador de descoberta) — `internal/classifier.go`, `Classifier`.
3. Grafo de fatos temporal em SQLite (WAL, `MaxOpenConns(1)`): triplos sujeito→predicado→objeto com `valid_from`/`valid_until`, idempotência por triplo ativo com mesmo escopo (arquivo+commit comparados com `IFNULL`), modo singular que fecha o fato anterior do mesmo sujeito+predicado, consulta ponto-no-tempo (`as_of`) e histórico — `internal/kg.go`, `NewKnowledgeGraph` / `RecordFactScoped`.
4. Expiração de fatos em escopo: por ID, por arquivo, por prefixo de caminho e por par arquivo+commit; o fato nunca é apagado, só recebe `valid_until` — `internal/kg.go`, `ExpireFact` / `ExpireFactsByScope` / `ExpireActiveFactsByFile` / `ExpireActiveFactsByPrefix`.
5. Indexador de código que extrai fatos estruturais do AST Go: `contains`, `calls`, `calls_unresolved` (com motivo em `meta_json`: ident não resolvido, seletor dinâmico, expressão não suportada), `depends_on` (imports), `test_of` (arquivo `_test.go` → arquivo de produção, verificado por `os.Stat`), todos ancorados em arquivo e commit, com dedupe — `internal/code_indexer.go`, `CodeIndexer.ExtractFactsForFiles`.
6. Busca "expand" que caminha no grafo a partir de uma entidade (depth 1–3, fanout 1–50, teto de vizinhos 1–500, allowlist de predicados), monta consulta expandida, dispara enriquecimento preguiçoso dos nós de função e funde com memórias fixadas, ordenando por importância — `internal/handlers.go`, `ExpandSearch` / `expandNeighbors`.
7. Enriquecimento assíncrono de nós de código: resolve o arquivo pelo grafo, extrai o corpo da função via AST, pede ao LLM um resumo orientado a recuperação ("o que faz, quando usar, padrões"), cacheia por tag `commit:` com tags `pattern:` e deduplica chamadas em voo via `sync.Map` — `internal/enricher.go`, `Enricher.EnrichAsync`.
8. Mineração de transcritos JSONL disparada pelo endpoint `/mine/transcript` (assíncrona, 202) e pelo CLI `memex mine` (que só faz POST ao servidor); fixtures de teste cobrem decisão, descoberta com resolução, loop de debug ruidoso, procedimento multietapa e sessão duplicada — `internal/handlers.go`, `MineTranscript`; `internal/mine_cmd.go`, `RunMine`; testes em `internal/miner_test.go` e `internal/transcript_fixture_test.go`.
9. Servidor MCP embutido no binário com 13 ferramentas (6 de memória, 5 de grafo, pin, `digest_session`) e um protocolo em texto (`memexProtocol`) que instrui deduplicação antes de salvar, escolha de tipo e quando usar grafo vs. vetor — `internal/mcp.go`, `RunMCP`.
10. Hooks de sessão (session-start/stop, pre/post-tool-use) que carregam contexto em camadas: identidade do disco (L0), fixadas com importância ≥ 0.9 (L1), semânticas top 5 reordenadas por `sortByTypePriority` (preference/decision primeiro, L2) e arquitetura do grafo (L3), num bloco `<memex-memory>` — `internal/hook.go`, `hookSessionStart` / `buildMemoryContext`.
11. Rastreio de eventos por sessão com duração emparelhando pre/post tool-use por `tool_use_id` via arquivos em `/tmp`, índice de turno por sessão, e o session-stop dispara mineração do transcritoo com timeout de 2 s silencioso — `internal/hook.go`, `hookPreToolUse` / `hookPostToolUse` / `hookSessionStop`.
12. Resumo de checkpoint em formato compacto ("caveman") com contagem de uso de ferramentas; os campos done/decided/next ficam como marcadores a preencher — `internal/distill.go`, `Distill`.
13. Vetorização local via Ollama (`nomic-embed-text`, 768 dimensões, cosine) com fallback para listagem quando o embedding falha; ranking sem vetor por 0.6·importância + 0.4·recência com boost de tag +0.15 — `internal/qdrant.go`, `QdrantStore.SearchMemories` / `ListMemories`.
14. Suporte a dois hosts de hook (Claude Code e Cursor, detectado por `CURSOR_PLUGIN_ROOT`) com formatos de saída diferentes — `internal/hook.go`, `outputContext` / `isCursor`.
15. Cobertura de testes ampla: contrato de store, corrida, concorrência do grafo, limiar de duplicata, golden files dos hooks, casos de ambiguidade do classificador — `internal/store_contract_test.go`, `internal/kg_concurrency_test.go`, `internal/duplicate_threshold_test.go`, `internal/hook_golden_test.go`, `internal/classifier_ambiguity_test.go`.

## Mecanismos que valem para o zylos
- **Classificador de memória tipado** (`internal/classifier.go`, `Classifier`): estrutura a memória sem LLM, com confiança calibrada e regra problema resolvido → descoberta. Importa porque tipo permite priorizar e filtrar na injeção de contexto (como `sortByTypePriority` faz com preference/decision primeiro).
- **Grafo de fatos temporais com expiração** (`internal/kg.go`, `RecordFactScoped` / `ExpireFactsByScope`): fatos versionados por validade, nunca apagados, consultáveis no passado e expiráveis por escopo de código. Importa porque o zylos precisa saber "o que era verdade quando" e expirar quando o código muda.
- **Fatos de código via AST** (`internal/code_indexer.go`, `CodeIndexer`): extração determinística e barata de chamadas, dependências e relação teste-de, ancorada em commit, com chamadas não resolvidas marcadas e motivadas em vez de descartadas. Complementa a inteligência de código via LSP (37.18).
- **Busca expandida pelo grafo** (`internal/handlers.go`, `ExpandSearch`): o grafo define a vizinhança que expande a consulta antes da busca semântica. Importa para o RAG do zylos (22.3) como acréscimo à fundição RRF.
- **Contexto de sessão em camadas no session-start** (`internal/hook.go`, `hookSessionStart`): identidade + fixadas + semântica + arquitetura num bloco único com prioridade por tipo. Padrão concreto para 34.20/35.8 e para os ganchos do 37.3.
- **Mineração de transcritos de sessão** (`internal/miner.go`, `MineTranscript` em `internal/handlers.go`): transforma sessão passada em memórias tipadas; é o insumo exato do curador de memória (32.6).
- **Protocolo de memória para o agente** (`internal/mcp.go`, `memexProtocol`): texto instruído (checar similares antes de salvar, escolher tipo, quando usar grafo vs. vetor) que governa o comportamento sem código. Padrão barato para o MCP do zylos (27.5).
- **Enriquecimento assíncrono com cache por commit** (`internal/enricher.go`, `EnrichAsync`): resumo de função voltado a recuperação, gerado sob demanda e deduplicado em voo. Padrão lazy para a memória de código do zylos.
- **Dedupe de memórias antes de salvar** (`internal/mcp.go`, `find_similar`; `internal/duplicate_threshold_test.go`): memória que não acumula redundância; importa para a saúde de longo prazo.

## O que já existe no plano do zylos
- Embeddings locais e índice vetorial: **22.1, 22.2** (Ollama/ONNX e sqlite-vec; o Qdrant do memex não precisa ser replicado).
- Busca híbrida e fundição: **22.3** (BM25+vetor com RRF; a expansão por grafo é acréscimo, não duplicata).
- Contexto em camadas e memória de três camadas: **34.20** e **35.8** — as camadas do memex são variante concreta do mesmo desenho.
- Curador de memória e aprendizado em segundo plano: **32.6** — a mineração de transcritos alimenta isto, mas o item já existe.
- Ganchos do laço do agente: **37.3** — os hooks do memex são equivalentes.
- Inteligência de código via LSP: **37.18** — cobre erros/definição/referências por sessão; o grafo de fatos AST é estrutural e histórico, não duplicado.
- Checkpoint/resumo ao voltar: **37.6** e **22.7** cobrem compactação e citações; o formato "caveman" é detalhe de prompt.
- Servidor MCP com recursos e protocolo de uso: **27.1–27.5**.
- Instruções de projeto em arquivo: **37.2**.
- Assinatura/integridade (não confundir com fatos versionados): **35.4** e **32.9** tratam de assinatura Ed25519 e SHA-256 de plugins/skills, não do grafo temporal.

## O que construir no zylos (como e por quê)
Só o que não está no índice:
1. **Taxonomia tipada de memórias** — módulo `crates/zylos-rag/src/tipos.rs` (ou dentro de `crates/zylos-ferramentas/src/memoria.rs`): enum de tipos (decisão, preferência, descoberta, procedimento, problema, justificativa...), classificador determinístico por regex/palavras-chave com confiança e piso mínimo, e regra de desambiguação (problema resolvido → descoberta). Passos: definir enum e marcadores (pt-BR e inglês), testes de casos ambíguos, plugar na gravação (22.5) e na injeção de contexto (34.20) com prioridade por tipo. Riscos: marcadores em regex são frágeis e anglófonos; refinar com LLM só nos casos de baixa confiança.
2. **Grafo de fatos temporais com expiração** — módulo `crates/zylos-rag/src/fatos.rs` sobre SQLite (F18): tabela de triplos com `valido_de`/`valido_ate`, inserção idempotente por triplo ativo e escopo, modo singular, consulta `as_of`, expiração por ID/arquivo/prefixo/arquivo+commit. Passos: esquema + consultas ponto-no-tempo, teste de concorrência, expiração ligada a eventos de mudança de código. Riscos: definir a política de quem grava e quem expira; crescimento sem poda.
3. **Indexador de código que gera fatos estruturais** — módulo em `crates/zylos-ferramentas` usando `syn` para Rust: fatos `chama`, `depende_de`, `teste_de`, ancorados em caminho+commit, alimentando o grafo do item 2. Complementa 37.18 (LSP é por sessão; isto é histórico). Riscos: resolução de chamadas em Rust é mais trabalhosa que em Go (macros, traits); começar só com resolução direta e marcar o resto como não resolvido, como o memex faz.
4. **Busca expandida pelo grafo** — extensão do `zylos-rag` (22.3): antes da busca, caminhar 1–2 níveis no grafo de fatos a partir de entidades da consulta e expandir o texto. Risco: explosão de vizinhos; limitar fanout e allowlist de predicados.

Dependências: 1 e 2 são a base; 3 depende de 2; 4 depende de 2.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.64 | P1 | 3 d | O agente lembra "por que" e "qual tipo" de cada memória: preferências e decisões voltam primeiro no contexto, descobertas não viram bugs repetidos | Classificador com ≥ 90% de acerto num conjunto de 100 frases de teste (pt-BR e en), incluindo os casos ambíguos problema→descoberta; memória gravada sempre carrega tipo e confiança |
| F39.65 | P1 | 4 d | Perguntas "o que era verdade quando" têm resposta; fatos antigos saem do contexto sozinhos | Grafo de fatos em SQLite com consulta `as_of` testada, inserção idempotente (mesmo triplo ativo não duplica) e expiração por escopo arquivo+commit; teste de concorrência passa |
| F39.66 | P2 | 5 d | O agente conhece a estrutura do código do projeto de memória (quem chama o quê, o que depende de quê) sem rodar LSP | Índice gera fatos `chama`/`depende_de`/`teste_de` ancorados em commit para um repositório de exemplo; consulta no grafo retorna vizinhança correta; fatos expiram quando o commit muda |
| F39.67 | P2 | 2 d | Buscas de memória retornam o que importa, não só o mais parecido por cosseno | Busca do RAG expande a consulta com vizinhos do grafo (fanout limitado, allowlist de predicados); avaliação nas 200 perguntas do 22.6 sobe ou empata sem custo extra de tokens |

## Licença e riscos de reaproveitamento
- **Sem arquivo de licença** no repositório: não é possível copiar código; usar apenas como referência de desenho e reimplementar em Rust do zero. O classificador e o esquema do grafo são ideias simples, reimplementáveis sem risco.
- Dependências do memex (Qdrant, Ollama, mcp-go) não se aplicam; o zylos usa SQLite + ONNX, já no plano (18.x, 22.1).
- Riscos de reuso conceitual: marcadores de classificação em inglês (adaptar a pt-BR); resolução de chamadas via AST em Rust é mais difícil que em Go; o formato "caveman" do checkpoint é detalhe de prompt, não de código.

## Recomendação (uma linha)
Aproveitar, sem copiar código (sem licença), os desenhos de taxonomia tipada de memória (F39.64) e grafo de fatos temporais com expiração (F39.65) — os dois mecanismos concretos e testados do memex que o plano do zylos ainda não cobre.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

- Âncoras verificadas no código: todas as citações de arquivos/símbolos existem (server.go com as rotas listadas, classifier.go, kg.go, code_indexer.go, handlers.go ExpandSearch, enricher.go, mcp.go com 13 ferramentas = 6+5+1+1, hook.go, distill.go, qdrant.go).
- Detalhes conferidos: 768 dims/cosine, fallback ListMemories, score 0.6/0.4 com boost +0.15, clamps depth 1–3 / fanout 1–50 / vizinhos 1–500, idempotência com IFNULL, expiração por escopo, timeout de 2 s no session-stop, dedupe de enriquecimento via sync.Map — tudo bate com o código.
- Ressalva 1: item 2 diz "confiança ... com piso de 0.3" — no código, abaixo de 0.3 o Classify retorna tipo vazio (limiar de rejeição), não um piso aplicado ao valor retornado.
- Ressalva 2: F39.64 promete "≥ 90% de acerto" para um classificador por regex; o próprio relatório admite que marcadores são frágeis — o aceite é ambicioso e sem baseline medido.
- Ressalva 3: a tabela de testes citados (store_contract_test.go, kg_concurrency_test.go etc.) só confirma existência dos arquivos pela árvore, não o conteúdo; "cobertura ampla" é afirmação não verificável com o que foi mostrado.
- Duplicação com o plano: bem controlada — 22.x, 34.20, 35.8, 32.6, 37.3, 37.18, 27.5, 37.6, 35.4/32.9 estão corretamente marcados como já cobertos; os itens F39.64–64 (taxonomia tipada, grafo temporal, fatos AST, busca expandida) não têm equivalente no índice.
- Prioridade: P1 para F39.64/F39.65 é defensável (mecanismos ausentes e base para F39.66/64); dependências entre itens estão corretas (3 e 4 dependem de 2).
- Licença: confirmação coerente — sem arquivo de licença na árvore, e a recomendação de não copiar código é a correta.

## Conferência automática das âncoras

20 caminhos citados; não encontrados na árvore: `_test.go`. 47 símbolos citados; todos achados nos arquivos lidos.
