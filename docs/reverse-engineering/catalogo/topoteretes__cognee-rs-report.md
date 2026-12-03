> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# topoteretes/cognee-rs — relatório espectro

## Veredito (uma frase)
É um produto Rust de bindings C/FFI maduro e excepcionalmente bem engenhado (CI de verificação de artefato, contratos de ABI, smoke tests com higiene real), cujos padrões verificáveis valem mais para o zylos do que o código de domínio — pois o dump mostra quase só a camada capi/bindings, não o motor.

## O que o repositório faz de verdade (lido no código)

1. **Motor de pipelines exposto via C API**: tarefas sync/async/stream/batch, retry com atraso constante ou exponencial, batch, concorrência e deduplicação incremental por função de data-ID configurável. Âncora: `capi/include/cognee.h`, símbolo `cg_pipeline_set_data_id_fn`.
2. **Camada SDK sobre o motor**: handle `CgSdk` thread-safe (`Arc<HandleState>`), aquecimento lazy, bridge síncrono de uso único (`CgSdkWaiter`) com regras documentadas (callback sempre deferido, códigos de erro por tier, destruição segura mesmo com callback em voo). Âncora: `capi/cognee-capi/src/sdk.rs`, símbolo `CgSdkWaiter`.
3. **Contrato de ABI versionado**: `(major<<16)|minor` com histórico por fase (minor 6 hoje) e checagem em runtime da paridade header↔binário documentada no header. Âncora: `capi/cognee-capi/src/sdk.rs`, símbolo `cg_api_version`.
4. **Verificação de sincronia de headers**: script que extrai todo `pub extern "C" fn` do fonte e confere contra declarações nos headers, com allowlist comentada e tratamento de CRLF. Escopo honesto: só nível de nome, não assinatura. Âncora: `capi/scripts/check_header_sync.sh`, símbolo `MISSING`.
5. **Estado de handle compartilhado entre bindings**: `HandleState` com overlay de configuração em 3 níveis (defaults < env < json), cache de serviços invalidado por versão de config, teardown explícito que converte use-after-close em erro claro em vez de reabrir o banco. Âncora: `crates/bindings-common/src/handle.rs`, símbolo `HandleState`.
6. **Costuras de extensão sem quebrar o OSS**: traits `DefaultUserBootstrap` e `ReadableDatasets` como hooks opcionais de builder — o OSS nunca fornece impl; build downstream com ACL real anexa a implementação. Âncora: `crates/bindings-common/src/handle.rs`, símbolo `DefaultUserBootstrap`.
7. **Piso de glibc verificado no artefato**: script que lê símbolos versionados (`GLIBC_*`, `GLIBCXX_*`, `CXXABI_*`, `GCC_*`) via objdump/readelf e falha se o binário exceder o piso; trata corretamente versões fracas via `VER_FLG_WEAK` (símbolo fraco não basta), com justificativa histórica e self-test. Âncora: `ci/assert-glibc-floor.sh`, símbolo `version_gt`.
8. **Contratos de layout de release como asserções estáticas**: script que valida caminhos de workflow de prebuild (workspace root via `cargo metadata`, `Cross.toml` na raiz, dockerfiles resolvíveis, membros reais do `-p`, working-directory) em milissegundos, porque esses workflows só rodam em tags. Âncora: `ci/assert-bindings-layout.sh`, símbolo `WORKFLOWS`.
9. **Defesa contra cache de ONNX Runtime corrompido**: guard que remove diretórios `dfbin` vazios (ort-sys só testa existência, nunca conteúdo) antes do restore do cache, evitando falha de link muitos minutos depois; mais prefetch espelhado dos binários com extração em staging antes do move. Âncoras: `ci/ort/ensure-cache-usable.sh` e `ci/ort/prefetch.sh`.
10. **Testes que provam que rodaram**: suíte Rust do capi exige contagem mínima (8 casos) e testes nomeados no log, incluindo duas regressões de use-after-free do waiter. Âncora: `capi/scripts/test.sh`, símbolo `assert_pg_suite_ran`.
11. **Chunking como crate próprio**: `crates/chunking/` existe com `src/chunk_by_paragraph.rs` e exemplo de medição de sobrecontagem de tokens (`crates/chunking/examples/measure_token_overcount.rs`). Os símbolos internos além disso não vieram no dump. Âncora: `crates/chunking/src/chunk_by_paragraph.rs`.
12. **Testes de comportamento no nível de bindings**: suíte cobre backend de grafo registrado, cognify com opções, delete suave, prune de grafo legado, dono de sessão no recall, melhoria em segundo plano e contagem de token anulável. Âncoras: `crates/bindings-common/tests/graph_backend_registry.rs`, `crates/bindings-common/tests/improve_background.rs`, `crates/bindings-common/tests/token_count_nullable.rs`.
13. **Distribuição multiplataforma séria**: xcframework iOS (device+simulador) com features esbeltas e flags documentadas, tarball de release C por plataforma com deteção de Windows, builds cross aarch64/x86_64, bindings TS/Java/Python. Âncora: `capi/scripts/build_xcframework.sh`, símbolo `CARGO_FLAGS`.
14. **Higiene de smoke tests**: cada execução usa `mkdtemp` próprio com trap de limpeza, proibição de `/tmp` fixo nos exemplos, e verificação de que nada foi deixado para trás nem tocou caminhos legados compartilhados (fingerprint antes/depois). Âncora: `capi/scripts/check.sh`, símbolo `assert_smokes_left_nothing`.

## Mecanismos que valem para o zylos

- **Chunking como crate isolada** (`crates/chunking/src/chunk_by_paragraph.rs`, `crates/chunking/examples/measure_token_overcount.rs`): separar fatiamento em crate própria e medir sobrecontagem de tokens como exemplo executável é um padrão de organização e de avaliação. Importa porque o item 22.4 do plano já quer fatiamento por estrutura; a ideia do exemplo serve como método de avaliação.
- **Guard de cache do ORT** (`ci/ort/ensure-cache-usable.sh`): o zylos usa ONNX no F22.1; a falha "cache esqueleto → link quebra muito depois" vai acontecer lá também. Copiar o guard (e o padrão de prefetch espelhado) é barato e evita dias de CI intermitente.
- **Disciplina de verificação de distribuição** (`ci/assert-glibc-floor.sh`, `capi/scripts/check_header_sync.sh`, `capi/scripts/test.sh`): os padrões "piso de ABI no artefato", "símbolos exportados = declarados" e "teste que prova que rodou" são aplicáveis aos binários do daemon/desktop do zylos com custo quase zero.
- **Hooks opcionais em vez de forks** (`crates/bindings-common/src/handle.rs`, `DefaultUserBootstrap`/`ReadableDatasets`): trait no OSS + builder, impl só no build downstream. Padrão útil para o zylos separar núcleo de features pagas/enterprise sem fork.

## O que já existe no plano do zylos

- Chunking estruturado por hierarquia: **22.4** (fatiamento por estrutura). Não duplicar; o padrão "chunking como crate" é só organização.
- Embeddings ONNX e índice vetorial: **22.1, 22.2, 22.3, 22.8**.
- Curador de memória/skills versionadas: **32.6** e **34.20** (três camadas).
- Programa que funcionou vira skill: **30.8**.
- Mapa do repositório para o code mode: **37.18** (inteligência de código via LSP) cobre a intenção de enxergar estrutura do código; um grafo determinístico sem LLM complementa, mas não é duplicata.
- Qualidade de release/CI: **13.9**, **26.6** (SBOM/proveniência) e **26.2** cobrem parte da disciplina de verificação.
- Quarentena de dependências: **35.11** cobre o espírito do guard de cache parcialmente, mas não o caso específico do ONNX Runtime.
- Testes que falham com simulação: **13.5** (detector de simulados) cobre parte do "teste que prova que rodou", mas não o caso de contagem mínima de casos em suíte E2E.

## O que construir no zylos (como e por quê)

1. **Guard de cache do ONNX Runtime no CI do F22**: script de milissegundos (shell) que valida o diretório de binários baixados do `fastembed`/ort antes de reusar cache, removendo diretórios vazios antes que sejam persistidos. Risco: baixo; é defesa de cache pura, sem mudança de runtime.
2. **Grafo de código determinístico do repositório**: módulo `zylos-codigo-grafo` (em `crates/`) que indexa o repositório em tipos de nós/arestas sem LLM, alimentando o code mode (F30) e o coordenador (F31) como complemento ao LSP do 37.18. Passos: parser leve por linguagem → snapshot → grafo → consulta via ferramenta. Riscos: paridade entre linguagens, custo de reindexação (mitigável com hash de arquivo, como o 22.8).
3. **Piso de ABI verificado nos artefatos do desktop/daemon**: asserção de símbolos versionados nos binários do F19/F20 para Linux/macOS; no Windows, piso de DLL exige abordagem distinta (`dumpbin`/lista de imports), que é um risco a tratar à parte. Risco: baixo, ROI alto contra "quebrou no usuário".
4. **Testes que provam que rodaram**: adotar contagem mínima + testes nomeados no log nas suítes E2E do zylos (complementa 13.5 e 23.4) — evita "verde" com zero testes por filtro/feature.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.64 | P1 | 1 | Menos falha intermitente de build/instalação local do RAG ONNX | CI falha se o diretório de cache do ORT/fastembed estiver sem binários; teste com cache esqueleto semeado |
| F39.65 | P1 | 4 | Code mode e coordenador enxergam mapa estrutural do repo sem custo de LLM | Ferramenta consulta nós/arestas do repo em <1 s em repo de 10 mil arquivos; reindexa só arquivos com hash alterado |
| F39.66 | P2 | 2 | Binários do desktop/daemon não quebram em Linux antigo | CI rejeita binário ELF que importe glibc/libstdc++ acima do piso declarado |
| F39.67 | P2 | 1 | Suítes verdes passam a significar que testes rodaram | Script falha se o log da suíte E2E tiver menos que o mínimo de casos nomeados |

## Licença e riscos de reaproveitamento
Dupla licença MIT/Apache-2.0 confirmada na raiz e em `capi/` (`LICENSE-MIT`, `LICENSE-APACHE`) — compatível com o zylos. Riscos: (a) o dump é majoritariamente a camada FFI/bindings; partes citadas pela triagem (`code-graph`, `cognify`, `cli`) nem aparecem na árvore mostrada e não foram verificadas — qualquer mecanismo dessas crates precisa de confirmação no garimpo antes de virar item de plano; (b) o repo é um produto inteiro, não uma crate solta: copiar padrões e arquivos pequenos (guard de cache, scripts de verificação, padrão de hooks opcionais), nunca depender como dependência de upstream; (c) os scripts de CI são bash com dependências de binutils/Linux — portar para Windows exige abordagem distinta (item F39.66 já assume isso).

## Recomendação (uma linha)
Absorver os padrões verificáveis (guard de cache do ORT, piso de glibc no artefato, testes que provam que rodaram, hooks opcionais) nos itens F39.64–F39.67 e garimpar `crates/chunking` e o grafo de código como referências; não integrar o cognee-rs como dependência.

## Conferência automática das âncoras

18 caminhos citados; todos encontrados na árvore do repositório. 16 símbolos citados; todos achados nos arquivos lidos.
