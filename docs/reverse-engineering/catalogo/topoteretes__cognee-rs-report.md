> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# topoteretes/cognee-rs — relatório espectro

## Veredito (uma frase)
É um produto Rust cujo valor verificável está na engenharia de distribuição e de C API (piso de glibc no artefato, contratos de caminho, guard de cache do ONNX Runtime, higiene de smoke tests), mais um grafo de código determinístico — e não em mecânicas de domínio, que quase não aparecem no código mostrado.

## O que o repositório faz de verdade (lido no código)

1. **Motor de pipelines exposto via C API**: tarefas sync/async/stream/batch (8 variantes de construtor), retry com atraso constante ou exponencial, batch size, concorrência e deduplicação incremental por função de data-ID configurável. Âncora: `capi/include/cognee.h`, símbolo `cg_pipeline_set_data_id_fn`.
2. **Camada SDK sobre o motor, com contrato documentado no header**: handle `CgSdk` thread-safe via `Arc<HandleState>`, callback sempre deferido (nunca dentro da chamada iniciadora), códigos de erro por tier (SDK usa só 0, 1, 3, 10 e 11–18), waiter síncrono de uso único com regras explícitas de destruição segura. Há um hook de bootstrap de usuário previsto (`CG_ERR_USER_BOOTSTRAP`); os detalhes de `handle.rs` não vieram no dump. Âncora: `capi/include/cognee_sdk.h`, símbolo `CgSdkWaiter`.
3. **Contrato de ABI versionado**: `(major<<16)|minor` com histórico por fase (minor 6 hoje) e checagem em runtime da paridade header↔binário documentada no próprio header. Âncora: `capi/include/cognee_sdk.h`, símbolo `cg_api_version`.
4. **Verificação de sincronia de headers**: script que extrai todo `pub extern "C" fn` do fonte e confere contra declarações em `cognee.h` e `cognee_sdk.h`, com allowlist comentada e tratamento de CRLF. Escopo honesto: só nível de nome, não assinatura. Âncora: `capi/scripts/check_header_sync.sh`, símbolo `MISSING`.
5. **Piso de glibc verificado no artefato**: lê símbolos versionados (`GLIBC_*`, `GLIBCXX_*`, `CXXABI_*`, `GCC_*`) via objdump/readelf e falha se o binário exceder o piso; trata versões fracas via `VER_FLG_WEAK` (símbolo fraco não basta), com justificativa histórica e self-test (`ci/assert-glibc-floor.test.sh`). Âncora: `ci/assert-glibc-floor.sh`, símbolo `version_gt`.
6. **Contratos de layout de release como asserções estáticas**: valida caminhos dos workflows de prebuild (raiz do workspace via `cargo metadata`, `Cross.toml` na raiz, dockerfiles resolvíveis, membros reais do `-p`, `working-directory`, variáveis de volume) em milissegundos, porque esses workflows só rodam em tags. Âncora: `ci/assert-bindings-layout.sh`, símbolo `WORKFLOWS`.
7. **Defesa contra cache de ONNX Runtime corrompido**: guard que remove diretórios `dfbin` vazios (ort-sys só testa existência, nunca conteúdo) antes de o cache ser persistido, com relato do incidente real; mais prefetch espelhado (`ci/ort/prefetch.sh`) e lock de versão (`ci/ort/runtime.lock`). Âncora: `ci/ort/ensure-cache-usable.sh`.
8. **Higiene de smoke tests**: cada execução usa `mkdtemp` próprio com trap de limpeza, proibição de `/tmp` fixo nos exemplos C, e verificação de que nada ficou para trás nem tocou caminhos legados compartilhados (fingerprint antes/depois). Âncora: `capi/scripts/check.sh`, símbolo `assert_smokes_left_nothing`.
9. **Chunking como crate própria, competente em wasm**: hierarquia palavra → frase → parágrafo com chunks zero-copy por offset de bytes; chunkers plugáveis (texto, overlap, recursivo/langchain, CSV, lista JSON) com `chunker_id`; contadores de token plugáveis (`WordCounter`, HuggingFace, TikToken) com modo de contagem configurável; núcleo puro disponível em wasm32, pipeline de I/O excluído lá. Âncora: `crates/chunking/src/lib.rs`, símbolo `TokenCounterKind`; exemplo de medição em `crates/chunking/examples/measure_token_overcount.rs`.
10. **Grafo de código determinístico**: porta do `code_graph` do cognee Python; roda `enola --generate` (binário externo) sobre o repositório, parseia o snapshot, mapeia fatos em 15 tipos de nó, resolve arestas tipadas e escreve no grafo; sem LLM e sem embedding por padrão (índice vetorial opcional); saída byte-idêntica ao Python, provada por golden tests. Âncora: `crates/code-graph/src/lib.rs`, símbolo `load_code_graph`.
11. **CLI completa com cuidado de binário instalado**: `--version`/`--help` respondem antes de qualquer config ou log (probe barata de binário instalado); modo estrito que rejeita chave desconhecida de configuração (com `config unset` para reparar); teardown que libera conexões no runtime dono. Âncora: `crates/cli/src/main.rs`, símbolo `short_circuit_version_or_help`.
12. **Telemetria como produto, opt-out e idempotente**: ligada por padrão, desligável por env ou por chamada, com descarte de eventos não enviados; init OTLP que não instala nada sem configuração e não toca o ambiente. Âncora: `capi/include/cognee.h`, símbolo `cognee_set_telemetry_enabled`.
13. **Testes de comportamento no nível de bindings**: suíte cobre backend de grafo registrado, cognify com opções, delete suave, prune de grafo legado, dono de sessão no recall, melhoria em segundo plano, handle close e contagem de token anulável. Âncoras: `crates/bindings-common/tests/graph_backend_registry.rs`, `crates/bindings-common/tests/delete_data_soft.rs`, `crates/bindings-common/tests/token_count_nullable.rs`.
14. **Distribuição multiplataforma séria**: xcframework iOS (device + simulador) com features explícitas e modulemap comprometido, tarball de release C por plataforma com detecção de Windows, dockerfiles cross aarch64/x86_64, e diretórios de bindings TS/Java/Python na árvore. Âncora: `capi/scripts/build_xcframework.sh`, símbolo `CARGO_FLAGS`.

## Mecanismos que valem para o zylos

- **Guard de cache do ONNX Runtime** (`ci/ort/ensure-cache-usable.sh`): o zylos usa ONNX no F22.1; o modo de falha "cache esqueleto → link quebra muitos minutos depois, e o cache ruim se perpetua" é genérico de caches de binários de build. Copiar o guard é barato.
- **Disciplina de verificação de distribuição** (`ci/assert-glibc-floor.sh`, `capi/scripts/check_header_sync.sh`, `ci/assert-bindings-layout.sh`): "piso de ABI no artefato", "exportado = declarado" e "contrato de caminhos como asserção estática" aplicam-se aos binários do daemon/desktop do zylos com custo quase zero.
- **Chunking como crate isolada com avaliação executável** (`crates/chunking/src/lib.rs`, `examples/measure_token_overcount.rs`): separar fatiamento em crate pura (testável em wasm) e medir sobrecontagem de tokens como exemplo é padrão de organização e de avaliação para o F22.4.
- **Grafo de código determinístico com golden tests** (`crates/code-graph/src/lib.rs`): indexar repositório em tipos de nós/arestas sem LLM, com saída byte-idêntica provada por golden tests. Atenção: depende de binário externo (`enola`) e é uma porta de paridade do cognee Python, não um design original.
- **Higiene de smoke tests e binário instalado** (`capi/scripts/check.sh`, `crates/cli/src/main.rs`): `mkdtemp` com trap, proibição de `/tmp` fixo, fingerprint de caminhos legados, e `--version` que funciona mesmo com config quebrada — tudo aplicável ao `zylos-cli doutor` e às suítes E2E.

## O que já existe no plano do zylos

- Chunking estruturado por estrutura: **22.4**. Não duplicar; o padrão "chunking como crate" é só organização, e os contadores de token plugáveis complementam o 22.6 (avaliação).
- Embeddings ONNX e índice vetorial: **22.1, 22.2, 22.3, 22.8**.
- Curador de memória/skills versionadas: **32.6** e **34.20** (três camadas).
- Programa que funcionou vira skill: **30.8**.
- Inteligência de código: **37.18** (LSP) cobre a intenção; e a rodada **F38** já em curso inclui um repositório "codegraph" — um grafo de código determinístico é assunto dessa rodada, não item novo desta campanha.
- Qualidade de release/CI: **13.9**, **26.2**, **26.6** (SBOM/proveniência) cobrem parte da disciplina de verificação.
- Quarentena de dependências: **35.11** cobre parte do espírito do guard de cache, mas não o caso específico do cache de binários do ONNX Runtime.
- Testes que falham com simulação: **13.5** cobre parte do "teste que prova que rodou"; **23.4** cobre teste de navegador por aba.

## O que construir no zylos (como e por quê)

1. **Guard de cache de binários no CI do F22**: script de shell, milissegundos, que valida o diretório de binários do `fastembed`/onnx antes de reusar cache e remove diretórios vazios antes que sejam persistidos (o modo de falha do ort-sys é genérico para caches de binários de build). Risco: baixo.
2. **Piso de ABI verificado nos artefatos do desktop/daemon**: asserção de símbolos versionados nos binários ELF do F19/F20 contra um arquivo de piso por alvo, com self-test; no Windows, piso de DLL exige abordagem distinta (`dumpbin`/lista de imports), a tratar à parte. Risco: baixo, ROI alto contra "quebrou no usuário".
3. **Testes que provam que rodaram**: contagem mínima de casos nomeados no log das suítes E2E (complementa 13.5 e 23.4), evitando "verde" com zero testes por filtro/feature; e higiene de smoke tests (temp dir com trap, proibição de caminhos fixos) nas suítes locais. Risco: baixo.

O grafo de código determinístico **não** é item novo aqui: já é tema da rodada F38 (codegraph) e complementa o 37.18; do cognee-rs vale registrar como referência o padrão de golden tests de saída byte-idêntica — e o risco do dependência de binário externo (`enola`).

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.68 | P1 | 1 | Menos falha intermitente de build/instalação local do RAG ONNX | CI falha se o diretório de cache de binários do ONNX/fastembed estiver sem arquivos; teste com cache esqueleto semeado |
| F39.69 | P2 | 2 | Binários do desktop/daemon não quebram em Linux antigo | CI rejeita binário ELF que importe glibc/libstdc++/libgcc acima do piso declarado em arquivo de piso por alvo |
| F39.70 | P2 | 1 | Suítes verdes passam a significar que testes rodaram; smokes não sujam a máquina | Script falha se o log da suíte E2E tiver menos que o mínimo de casos nomeados; suíte local não deixa arquivos em temp nem toca caminhos fixos |

Nenhum outro item novo: o resto já está no plano (22.4, 22.1–22.8, 37.18, 13.5, 13.9, 26.2, 26.6, 35.11) ou é tema da rodada F38.

## Licença e riscos de reaproveitamento
A árvore mostra `LICENSE-MIT` e `LICENSE-APACHE` na raiz e repetidos em `capi/` — dupla licença MIT/Apache-2.0, compatível com o zylos (o rótulo "sem licença" da triagem está desatualizado). Riscos: (a) o dump é parcial — o conteúdo de `crates/bindings-common/src/handle.rs`, `capi/cognee-capi/src/sdk.rs` e `capi/scripts/test.sh` não veio; afirmações sobre hooks de extensão (`DefaultUserBootstrap`) e sobre contagem mínima de casos nos testes Rust não foram verificadas e precisam de confirmação no garimpo; (b) o repo é um produto inteiro com paridade byte-a-byte com o cognee Python: copiar padrões e arquivos pequenos (guard de cache, scripts de verificação), nunca integrar como dependência; (c) o grafo de código depende do binário externo `enola` — não portar essa dependência; (d) os scripts de CI são bash com binutils/Linux — portar para Windows exige abordagem distinta.

## Recomendação (uma linha)
Absorver os três padrões verificáveis (guard de cache de binários, piso de glibc no artefato, testes que provam que rodaram) como itens F39 e usar `crates/chunking` e `crates/code-graph` como referências de garimpo — sem integrar o cognee-rs como dependência.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Todas as âncoras checadas existem na árvore e nos arquivos: `cg_pipeline_set_data_id_fn` (cognee.h), `CgSdkWaiter`/`cg_api_version` (cognee_sdk.h), `MISSING`, `version_gt`, `WORKFLOWS`, `assert_smokes_left_nothing`, `TokenCounterKind`, `load_code_graph`, `short_circuit_version_or_help`, `cognee_set_telemetry_enabled`, `CARGO_FLAGS` — nenhuma âncora inventada.
- As 8 variantes de construtor de task contam corretas no header; "minor 6" e "15 tipos de nó" batem com `cognee_sdk.h` e `code-graph/src/lib.rs`.
- Escopo do `check_header_sync.sh` ("só nome, não assinatura") é declarado no próprio script — a honestidade do relatório confere.
- Ressalva 1: o dump não incluiu `handle.rs`, `sdk.rs` nem `ci/ort/prefetch.sh`/`runtime.lock` (só constam na árvore); as afirmações sobre `CG_ERR_USER_BOOTSTRAP`/bootstrap e sobre o par prefetch/lock são inferências da árvore, não do conteúdo — o relatório admite isso, mas o aceite deveria condicionar à confirmação no garimpo.
- Ressalva 2: a proposta "contagem mínima de casos nomeados nos testes Rust" apoiada em `crates/cli/tests/` não está demonstrada nos arquivos mostrados; só a higiene de smoke tests C é verificável em `check.sh`.
- Ressalva 3: o cabeçalho do dump diz "licença detectada: sem arquivo de licença", mas `LICENSE-MIT`/`LICENSE-APACHE` (raiz e `capi/`) estão na árvore — a correção do relatório é plausível, porém baseada na árvore, não na detecção da triagem.
- Não encontrei duplicação com o índice do plano: 22.4, 22.1–22.8, 32.6, 34.20, 30.8, 37.18, 13.5, 13.9, 26.2, 26.6, 35.11 e a rodada F38 (codegraph) existem no índice e os três itens F39 propostos não colidem com eles.
- Prioridade P1 do guard de cache é defensável, mas o elo "fastembed usa cache no formato dfbin do ort-sys" não está provado no material — aceite deveria validar o modo de falha real no zylos antes de priorizar.

## Conferência automática das âncoras

21 caminhos citados; todos encontrados na árvore do repositório. 23 símbolos citados; todos achados nos arquivos lidos.
