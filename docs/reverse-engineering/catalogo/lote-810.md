# Catálogo — lote 810

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 49 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [sjtu-ipads/phoenixos-criu](https://github.com/sjtu-ipads/phoenixos-criu) | garimpar | É o CRIU real (checkpoint/restore de processos em C): mecanismo concreto e maduro que poderia embasar a hibernação de sessões/sandbox persistente do plano, mas é Linux-only e em C, então só como processo externo/ferramenta, não código a assimilar. |
| 2 | [community/.github](https://github.com/community/.github) | descartar | Sem código real: é apenas um perfil de comunidade com um workflow de fechamento automático de PRs, nada reaproveitável ao projeto Rust do zylos. |
| 3 | [community/code-quality](https://github.com/community/code-quality) | descartar | Não há código algum: apenas um index.html de 0 KB, sem licença, sem lógica avaliável. |
| 4 | [community/code-security](https://github.com/community/code-security) | descartar | Não há código real: apenas um index.html sem bytes de código nem símbolos identificáveis. |
| 5 | [community/community](https://github.com/community/community) | descartar | Repositório de automação de discussões/incidentes do GitHub em Ruby/Python (labelers, templates, closures), sem nada reaproveitável para um gateway de agentes em Rust. |
| 6 | [community/copilot](https://github.com/community/copilot) | descartar | Não há código real: o repositório contém apenas um index.html vazio (0 KB, nenhuma linguagem detectada, sem licença). |
| 7 | [community/ghas](https://github.com/community/ghas) | descartar | Repositório sem nenhum código real: apenas um index.html vazio, sem linguagem, sem licença e sem mecanismo aproveitável. |
| 8 | [community/github-enterprise](https://github.com/community/github-enterprise) | descartar | Não há nenhum código real: apenas README.md e index.html, zero bytes de código, sem licença. |
| 9 | [community/secret-protection](https://github.com/community/secret-protection) | descartar | Não há código real: apenas um index.html, zero bytes de código e nenhuma licença. |
| 10 | [lm-kit/lm-kit-net-aws](https://github.com/lm-kit/lm-kit-net-aws) | descartar | Projeto C# de uma classe só (embedder Bedrock para LMKit, ecossistema .NET), sem qualquer relação com a stack Rust do zylos e sem mecanismo reaproveitável que o plano não cubra. |
| 11 | [lm-kit/lm-kit-net-data-connectors](https://github.com/lm-kit/lm-kit-net-data-connectors) | descartar | Código real, mas em C# (.NET) e apenas duas implementações de IVectorStore para pgvector e Qdrant, sem relação com o ecossistema Rust do zylos nem mecanismo que o plano não cubra. |
| 12 | [lm-kit/lm-kit-net-extensions-ai](https://github.com/lm-kit/lm-kit-net-extensions-ai) | descartar | Adaptadores C# entre LMKit e Microsoft.Extensions.AI (IChatClient/IEmbeddingGenerator), ecossistema .NET sem relação com o Rust do zylos e sem mecanismo que o plano não cubra. |
| 13 | [lm-kit/lm-kit-net-samples](https://github.com/lm-kit/lm-kit-net-samples) | descartar | Coleção de exemplos/tutorial em C# para o SDK comercial LM-Kit.NET (padrões ReAct, skills SKILL.md, memória persistente e orquestração supervisor), sem mecânica própria reaproveitável em Rust pelo zylos. |
| 14 | [lm-kit/lm-kit-net-semantic-kernel](https://github.com/lm-kit/lm-kit-net-semantic-kernel) | descartar | Integração C#/Semantic Kernel fino a um SDK proprietário (LMKit.NET), sem mecanismo reaproveitável em Rust para o zylos. |
| 15 | [lm-kit/lm-kit-releases](https://github.com/lm-kit/lm-kit-releases) | descartar | Repositório sem nenhum código real: apenas LICENSE.md, README.md, SECURITY.md e um RELEASES.md, com zero bytes de código — é uma página de distribuição de binários, não uma base aproveitável. |
| 16 | [lm-kit/lynxtranscribe](https://github.com/lm-kit/lynxtranscribe) | descartar | App .NET MAUI de transcrição de áudio (UI, gravação, player, exportação), sem relação com agentes de IA em Rust nem mecanismo reaproveitável ao zylos. |
| 17 | [polymarket/agent-skills](https://github.com/polymarket/agent-skills) | descartar | São só 9 arquivos Markdown de documentação/tutorial, sem nenhum arquivo de código (0 bytes de código, nenhum trecho, nenhum símbolo) e sem licença; nada de mecanismo reaproveitável. |
| 18 | [polymarket/builder-relayer-client](https://github.com/polymarket/builder-relayer-client) | descartar | SDK cliente TypeScript para relayer de transações EVM da Polymarket (Safe/proxy/deposit wallet), sem relação com agentes de IA nem mecanismo reaproveitável ao zylos. |
| 19 | [polymarket/builder-signing-sdk](https://github.com/polymarket/builder-signing-sdk) | descartar | SDK TypeScript pequeno e específico do Polymarket (assinatura HMAC de cabeçalhos de builder); nada reaproveitável para o zylos e domínio alheio ao projeto. |
| 20 | [polymarket/clob-client-v2](https://github.com/polymarket/clob-client-v2) | descartar | Cliente TypeScript dedicado à bolsa Polymarket (assinatura EIP-712 de ordens, HMAC L2, taxas); domínio financeiro específico sem mecanismo reaproveitável para o zylos. |
| 21 | [polymarket/clob-order-utils](https://github.com/polymarket/clob-order-utils) | descartar | Biblioteca TypeScript pequena e específica para assinar ordens EIP-712 da bolsa CTF da Polymarket; sem licença e sem relação com agentes de IA, nada mecanicamente reaproveitável ao zylos. |
| 22 | [polymarket/contract-security](https://github.com/polymarket/contract-security) | descartar | Não há código algum: só PDFs e um MD de relatórios de auditoria de contratos Solidity da Polymarket, nada reaproveitável ao zylos. |
| 23 | [polymarket/ctf-exchange-v2](https://github.com/polymarket/ctf-exchange-v2) | descartar | Exchange descentralizado Solidity para mercado de predições (Foundry/EVM), sem relação com agentes de IA em Rust nem mecanismo reaproveitável ao zylos. |
| 24 | [polymarket/exchange-fee-module](https://github.com/polymarket/exchange-fee-module) | descartar | Módulo Solidity de cobrança de taxas de exchange de previsões (Polymarket), sem relação com agentes de IA em Rust e sem licença definida. |
| 25 | [polymarket/go-order-utils](https://github.com/polymarket/go-order-utils) | descartar | Código Go real, mas é utilitário específico de assinatura de ordens EIP-712 da Polymarket, sem mecanismo reaproveitável para o zylos. |
| 26 | [polymarket/neg-risk-ctf-adapter](https://github.com/polymarket/neg-risk-ctf-adapter) | descartar | Contratos Solidity de mercado de previsão da Polymarket, sem nenhum trecho de código real no resumo e sem licença; nada reaproveitável para o zylos em Rust. |
| 27 | [polymarket/poly-market-maker](https://github.com/polymarket/poly-market-maker) | descartar | É um market maker Python para o CLOB da Polymarket (código real e testado), mas nada disso toca agentes de IA, gateway de modelos, sandbox, MCP ou qualquer superfície reaproveitável pelo zylos. |
| 28 | [polymarket/polylend](https://github.com/polymarket/polylend) | descartar | Contratos Solidity de empréstimo sobre resultados do Polymarket (Foundry), sem licença e sem qualquer relação com agentes de IA em Rust; nada reaproveitável ao zylos. |
| 29 | [polymarket/polymarket-cli](https://github.com/polymarket/polymarket-cli) | descartar | CLI Rust competente mas 100% voltada a Polymarket/trading on-chain, sem nenhum mecanismo reaproveitável para agentes de IA e nada do domínio do zylos. |
| 30 | [polymarket/polymarket-liq-mining](https://github.com/polymarket/polymarket-liq-mining) | descartar | Código TypeScript/Solidity de distribuição Merkle de recompensas DeFi da Polymarket, sem relação com agentes de IA em Rust e sem licença na raiz |
| 31 | [polymarket/polymarket-sdk](https://github.com/polymarket/polymarket-sdk) | descartar | SDK TypeScript para operações em mercado de previsões on-chain (Polymarket): codifica transações Ethereum via viem (compra/venda, split/merge/redeem de ConditionalTokens, negRisk, proxy wallet), sem qualquer relação com agentes de IA, gateway, MCP ou coordenação do zylos. |
| 32 | [polymarket/polymarket-subgraph](https://github.com/polymarket/polymarket-subgraph) | descartar | Subgraphs do The Graph para indexar eventos da Polymarket em TypeScript/AssemblyScript — nada tem a ver com agentes de IA, gateway de modelos, ferramentas ou qualquer componente do zylos. |
| 33 | [polymarket/polymarket-us-python](https://github.com/polymarket/polymarket-us-python) | descartar | SDK Python de cliente HTTP/WebSocket da API da Polymarket US (apostas de previsão), sem nenhum mecanismo de agente, governança, memória ou coordenação que interesse ao zylos. |
| 34 | [polymarket/polymarket-us-typescript](https://github.com/polymarket/polymarket-us-typescript) | descartar | SDK TypeScript de API de mercado de previsões (Polymarket US), sem nenhum mecanismo aplicável ao núcleo Rust do zylos (agentes, gateway, MCP, RAG, SOAR). |
| 35 | [polymarket/polymarket-v2-external](https://github.com/polymarket/polymarket-v2-external) | descartar | É um repositório de contratos Solidity de casa de previsões (Foundry + Certora + scripts bash de CI), sem nenhum componente Rust de agente de IA; nada é reaproveitável ao zylos. |
| 36 | [polymarket/py-builder-relayer-client](https://github.com/polymarket/py-builder-relayer-client) | descartar | Cliente Python de relayer de transações EVM da Polymarket (Safe/proxy/deposit wallet) — código real, mas domínio blockchain sem nenhum mecanismo aproveitável para agentes de IA e sem arquivo de licença. |
| 37 | [polymarket/py-clob-client-v2](https://github.com/polymarket/py-clob-client-v2) | descartar | Cliente Python do CLOB da Polymarket: código real e testado, mas domínio (trading em exchange de previsão, EIP-712, HMAC de API de bolsa) não tem mecanismo reaproveitável para o zylos e o plano já cobre o que poderia interessar (HMAC/recibos 35.1, assinatura 35.4). |
| 38 | [polymarket/py-merge-split-positions](https://github.com/polymarket/py-merge-split-positions) | descartar | Script Python de ~5 KB que chama splitPosition/mergePositions na Polygon via web3; domínio de previsões on-chain, sem relação com agentes de IA e sem licença. |
| 39 | [polymarket/python-order-utils](https://github.com/polymarket/python-order-utils) | descartar | Biblioteca Python específica de assinatura de ordens EIP-712 da Polymarket, sem qualquer mecanismo reaproveitável para agentes de IA em Rust do zylos. |
| 40 | [polymarket/real-time-data-client](https://github.com/polymarket/real-time-data-client) | descartar | Cliente TypeScript minúsculo (3 arquivos) que só envolve WebSocket com ping/reconnect/subscribe para o serviço de dados do Polymarket; nada aproveitável em Rust para o zylos. |
| 41 | [polymarket/rs-clob-client-v2](https://github.com/polymarket/rs-clob-client-v2) | descartar | SDK de trading Polymarket (CLOB/bridge/CTF/gamma/RTDS) com código real e bem testado, mas domínio financeiro sem relação com agentes de IA; nada do plano cobre nem precisa disso. |
| 42 | [polymarket/ts-sdk](https://github.com/polymarket/ts-sdk) | descartar | SDK TypeScript de trading na Polymarket (apostas/perps): só bindings, actions HTTP e tipagem de API, sem mecanismo reaproveitável para o zylos. |
| 43 | [polymarket/uma-ctf-adapter](https://github.com/polymarket/uma-ctf-adapter) | descartar | Contratos Solidity (Foundry) de oráculo UMA/CTF para mercados de previsão Polymarket; nada de agentes, ferramentas ou infraestrutura reutilizável pelo zylos. |
| 44 | [polymarket/uma-sports-oracle](https://github.com/polymarket/uma-sports-oracle) | descartar | Oráculo Solidity para resolução de apostas esportivas via UMA (Foundry), domínio e stack sem qualquer relação com o plano Rust do zylos. |
| 45 | [sjtu-ipads/ascend-embody-web](https://github.com/sjtu-ipads/ascend-embody-web) | descartar | É apenas um site institucional estático de divulgação de laboratório (JS de animações/carrossel), sem nada reaproveitável para o zylos. |
| 46 | [sjtu-ipads/coremu-qemu](https://github.com/sjtu-ipads/coremu-qemu) | descartar | Fork antigo do QEMU em C (CoreMu) para gravação/replay determinístico de emulação multicore; nada em Rust ou relacionado a agentes de IA, e os trechos mostrados são código genérico do QEMU, sem mecanismo aproveitável pelo plano. |
| 47 | [sjtu-ipads/desiccant-artifacts](https://github.com/sjtu-ipads/desiccant-artifacts) | descartar | Artefato acadêmico em Java/C/Node para reativar memória de runtimes serverless no OpenWhisk (paper de SOSP), sem nada em Rust nem relacionado a agentes de IA; nada do plano é coberto ou afetado. |
| 48 | [sjtu-ipads/htll](https://github.com/sjtu-ipads/htll) | descartar | Pesquisa de mutex pthread em C via LD_PRELOAD (HTLL) para latência em Linux; nada relacionado a agentes de IA em Rust. |
| 49 | [sjtu-ipads/phoenixos-assets](https://github.com/sjtu-ipads/phoenixos-assets) | descartar | Não há código nenhum: a árvore contém apenas um readme.md, sem nenhum arquivo de código, símbolo ou licença — nada a julgar além de documentação. |
| 50 | [sjtu-ipads/wetune](https://github.com/sjtu-ipads/wetune) | descartar | O resumo do código está vazio (0 arquivos, 0 KB, sem licença): não há código real para julgar. |

## Detalhe por repositório

### sjtu-ipads/phoenixos-criu — garimpar

- Código: 2139 arquivos, 105 KB; linguagens: h 415 arq., c 215 arq., sh 17 arq., py 15 arq.; licença detectada: LGPL (modelo: LGPL-2.1 (biblioteca lib/c marcada LGPL no cabecalho; projeto CRIU sob GPL/LGPL misto — verificar COPYING antes de vincular))
- Serve ao zylos: O CRIU poderia, teoricamente, implementar os itens 34.13 (hibernacao de sessoes ociosas) e 34.23 (sandbox persistente entre turnos) congelando e restaurando o processo do executor real com estado de memoria intacto, chamado como binario externo via a biblioteca C ou Python como referencia de protocolo. Nao ha como reutilizar o codigo C diretamente no zylos (Rust, com Windows em primeiro lugar), e o Linux ja tem Landlock/seccomp no 17.11; util apenas como processo auxiliar opcional no Linux e como referencia de design de checkpoint/restore.
- Já no plano: parcialmente: 34.13 (hibernação de sessões ociosas), 34.23 (sandbox persistente entre turnos) e 17.11 (sandbox nativo no Linux); nada do plano cobre checkpoint/restore de processo com CRIU em si

✓ Biblioteca cliente C que fala RPC com o daemon do CRIU via socket Unix, fd ou binário, com dump/pre_dump/restore de processos — `lib/c/criu.c` · `criu_init_opts`
✓ Cabecalho da biblioteca expoe dump/restore com opcoes de TCP estabelecido, cgroups, LSM e pre-dump iterativo — `lib/c/criu.h` · `criu_dump_iters`
✓ Cliente Python que executa o binario criu em modo swrk via socketpair e fork/exec para dump e restore — `lib/pycriu/criu.py` · `_criu_comm_bin`
✓ Parser/conversor de imagens do CRIU entre formato binario protobuf e JSON, com exploradores de ps/fds/mems/rss — `crit/crit/__main__.py` · `explore_fds`
✓ Compel: ferramenta que gera e infecta binaries PIE por arquitetura (x86, aarch64, riscv64, ppc64, s390, mips, loongarch64) para injetar parasite no processo alvo — `compel/src/main.c` · `piegen`
✓ Formato de imagens documentado no codigo: MAGIC + entradas com payload protobuf e blob extra — `lib/pycriu/images/images.py` · `entry_handler`
✓ Utilitario de benchmark de logging binario com decode diferido (flog), parte do ecossistema de ferramentas do CRIU — `flog/src/main.c` · `flog_decode_all`

### community/.github — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem bytes de código e sem arquivo de licença; nenhum trecho de código disponível — `profile/README.md` · `não há símbolos (nenhum código no trecho)`
✗ Workflow YAML de automação de GitHub, não código Rust — `.github/workflows/auto-close-pr.yml` · `não há símbolos (nenhum código no trecho)`
✗ Template de workflow para organizações (metadados JSON de workflow-templates) — `workflow-templates/auto-close-pr.properties.json` · `não há símbolos (nenhum código no trecho)`
✗ Template de workflow duplicado para novas organizações — `workflow-templates/auto-close-pr.yml` · `não há símbolos (nenhum código no trecho)`

### community/code-quality — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém um único arquivo, index.html, sem nenhum byte de código em nenhuma linguagem — `index.html` · `(nenhum símbolo — nenhum arquivo de código encontrado)`
✗ Não há arquivo de licença, segundo o cabeçalho do resumo — `index.html` · `(não aplicável)`

### community/code-security — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém um único arquivo, index.html, sem linguagens de código detectadas — `index.html` · `index.html`
✗ O resumo declara 'nenhum arquivo de código encontrado' nos trechos centrais — `index.html` · `index.html`
✗ Sem licença no repositório (sem arquivo de licença) — `index.html` · `index.html`

### community/community — descartar

- Código: 76 arquivos, 21 KB; linguagens: rb 8 arq., py 7 arq.; licença detectada: LICENSE: Attribution 4.0 International  (modelo: CC-BY-4.0 (Attribution 4.0 International, em LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente GraphQL com paginação automática por cursor e leitura de rateLimit via Faraday — `.github/lib/github.rb` · `mutate`
✓ Cria discussion de incidente em categoria fixa e aplica rótulo de incidente — `.github/lib/discussions.rb` · `create_incident_discussion`
✓ Marca um comentário como resposta oficial da discussão via mutation markDiscussionCommentAsAnswer — `.github/lib/discussions.rb` · `mark_comment_as_answer`
✓ Verifica se o bot já comentou numa discussão rotulada Product Feedback/Bug antes de comentar de novo — `.github/lib/discussions.rb` · `should_comment?`
✓ Category é um Struct que lista categorias de discussão do repositório via discussionCategories — `.github/lib/categories.rb` · `Category`
✗ Struct Discussion encapsula GraphQL do GitHub: buscar discussões antigas sem resposta, comentar, rotular e fechar como desatualizadas — `.github/lib/discussions.rb` · `Discussion.to_be_closed`
✗ Script Python que rotula discussões por área de funcionalidade citada no corpo — `.github/workflows/scripts/feature_topic_area_labeler.py` · `feature_topic_area_labeler`

### community/copilot — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, index.html, sem nenhum código de programação detectado — `index.html` · `inexistente`
✗ O resumo não encontrou nenhum arquivo de código central para extrair trechos — `index.html` · `inexistente`
✗ Tamanho total do repositório é 0 KB, indicando arquivo vazio ou só markup sem conteúdo útil — `index.html` · `inexistente`
✗ Não há arquivo de licença no repositório — `index.html` · `inexistente`
✗ Nada no repositório implementa gateway de modelos, agentes, MCP, RAG ou qualquer mecanismo do zylos — `index.html` · `inexistente`

### community/ghas — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém um único arquivo index.html, sem qualquer outro arquivo de código — `index.html` · `index.html`
✗ Nenhum arquivo de código encontrado nos trechos centrais (0 bytes de código, nenhuma linguagem detectada) — `index.html` · `index.html`

### community/github-enterprise — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém apenas dois arquivos, README.md e index.html, com 0 KB de conteúdo — `README.md` · `README.md`
✗ A árvore não tem nenhum arquivo Rust, fonte ou de configuração de projeto — `index.html` · `index.html`
✗ Nenhuma linguagem de programação detectada (bytes de código: nenhuma) — `index.html` · `index.html`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ Os trechos dos arquivos centrais estão vazios: nenhum arquivo de código encontrado — `index.html` · `index.html`

### community/secret-protection — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore do repositório contém um único arquivo, index.html, sem nenhum código em outra linguagem — `index.html` · `index.html`
✗ Resumo indica 'nenhum arquivo de código encontrado' nos trechos centrais, ou seja, não há funções nem estruturas para inspecionar — `index.html` · `index.html`
✗ Tamanho total do repositório é 0 KB de código, 1 arquivo — `index.html` · `index.html`
✗ Sem arquivo de licença identificado — `index.html` · `index.html`

### lm-kit/lm-kit-net-aws — descartar

- Código: 6 arquivos, 11 KB; linguagens: cs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (F22 já cobre embeddings locais ONNX e busca híbrida; provedores remotos de embeddings como Bedrock não fazem parte do escopo)

✓ Único arquivo de código é um embedder de embeddings via Amazon Bedrock, suportando as famílias Titan (um texto por chamada) e Cohere (batch, com input_type para query vs documento) — `Embeddings/BedrockEmbedder.cs` · `BedrockEmbedder`
✓ Distingue consulta de passagem ao usar a interface de query, marcando input_type como search_query/search_document — `Embeddings/BedrockEmbedder.cs` · `GetQueryEmbeddingsAsync`
✓ Chama o Bedrock via InvokeModel serializando JSON e lendo o vetor do campo embedding — `Embeddings/BedrockEmbedder.cs` · `InvokeAsync`
✓ Infere a família do modelo pelo id (cohere / titan-embed) e falha se não reconhecer — `Embeddings/BedrockEmbedder.cs` · `InferFamily`
✓ Implementa a abstração IEmbedder do LMKit, isto é, é acoplado ao ecossistema LMKit/.NET, não Rust — `Embeddings/BedrockEmbedder.cs` · `EmbedderBase`
✓ Projeto é empacotado como biblioteca C# própria (csproj), não crate Rust — `LM-Kit.NET.Integrations.Aws.csproj` · `LM-Kit.NET.Integrations.Aws`

### lm-kit/lm-kit-net-data-connectors — descartar

- Código: 13 arquivos, 100 KB; linguagens: cs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: sim: F22 (22.1-22.3 cobre embeddings locais ONNX, índice com sqlite-vec e busca híbrida BM25+vetor em Rust)

✓ Implementa um IVectorStore sobre PostgreSQL com a extensão pgvector, com tabelas id text, embedding vector(N) e metadata jsonb — `PgVector/PgVectorEmbeddingStore.cs` · `PgVectorEmbeddingStore`
✓ Cria coleção executando CREATE EXTENSION IF NOT EXISTS vector e CREATE TABLE com coluna vector(N) — `PgVector/PgVectorEmbeddingStore.cs` · `CreateCollectionAsync`
✓ Garante que o banco alvo exista conectando ao banco de manutenção e emitindo CREATE DATABASE, tratando erro 42P04 como sucesso — `PgVector/PgVectorEmbeddingStore.cs` · `EnsureDatabaseExistsAsync`
✓ Busca por similaridade usa o operador de distância cosseno <=> e retorna 1 menos a distância como score — `PgVector/PgVectorEmbeddingStore.cs` · `SearchSimilarVectorsAsync`
✓ Implementa IVectorStore sobre Qdrant via cliente gRPC com distância cosseno e índices de payload — `Qdrant/QdrantEmbeddingStore.cs` · `QdrantEmbeddingStore`
✓ Mantém campos sombra tipados (número, data ISO 8601, booleano) com prefixo lmkit_typed_ para traduzir filtros de metadados em condições nativas do Qdrant — `Qdrant/QdrantEmbeddingStore.cs` · `ShadowPrefix`
✓ Cria índices de payload Float e Bool para os campos sombra junto do campo Keyword original — `Qdrant/QdrantEmbeddingStore.cs` · `CreatePayloadIndexAsync`
✓ Suporta canal gRPC seguro com thumbprint de certificado SHA-256 e chave de API — `Qdrant/QdrantEmbeddingStore.cs` · `QdrantEmbeddingStore`

### lm-kit/lm-kit-net-extensions-ai — descartar

- Código: 12 arquivos, 25 KB; linguagens: cs 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o equivalente conceitual — camada de provedores e embeddings locais — já está nas fases 22.1 e 28A, com código Rust próprio)

✓ Implementa IChatClient da Microsoft.Extensions.AI sobre o motor local do LMKit, com streaming via fila e semáforo — `ChatClient/LMKitChatClient.cs` · `LMKitChatClient`
✓ Mapeia ChatToolMode (Auto/None/RequireAny) para o ToolPolicy do LMKit, inclusive ferramenta específica obrigatória — `ChatClient/LMKitChatClient.cs` · `ApplyToolMode`
✓ Adapta AIFunction para a interface ITool do LMKit registrando no registry de ferramentas da conversa — `ChatClient/LMKitChatClient.cs` · `AIToolAdapter`
✓ Usa gramática JSON predefinida como ResponseFormat quando não há ferramentas (mutuamente exclusivas no LMKit) — `ChatClient/LMKitChatClient.cs` · `ApplyOptions`
✓ Envolve IEmbeddingGenerator externo (OpenAI, Ollama etc.) como IEmbedder para o RagEngine do LMKit, aprendendo a dimensão na primeira chamada — `Embeddings/ExtensionsAIEmbedder.cs` · `ExtensionsAIEmbedder`
✓ Expõe o Embedder do LMKit como IEmbeddingGenerator da Microsoft.Extensions.AI — `Embeddings/LMKitEmbeddingGenerator.cs` · `LMKitEmbeddingGenerator`
✓ Registro em DI via IServiceCollection dos clientes de chat e embeddings — `Extensions/ServiceCollectionExtensions.cs` · `ServiceCollectionExtensions`

### lm-kit/lm-kit-net-samples — descartar

- Código: 398 arquivos, 84 KB; linguagens: cs 131 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com LM-Kit.NET.LICENSE.md indicando SDK comercial proprietário por baixo dos exemplos))
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.5) já cobre memória/RAG local; 34.20 cobre memória em camadas com decaimento; 37.12 cobre skills SKILL.md com carregamento progressivo; 37.13 e F31/34.22 cobrem delegação e coordenação supervisor-especialistas

✓ Memória de agente persistente com extração automática via LLM, capacidade máxima, política de eviction e decaimento temporal configurados no código — `console_net/ai-agents/agent-memory/persistent_memory_assistant/Program.cs` · `AgentMemory`
✓ Memória serializada em arquivo binário e recarregada entre sessões, com eventos de recall, armazenamento por coleção/sectionIdentifier — `console_net/ai-agents/agent-memory/multi_turn_chat_with_agent_memory/MemoryBuilder.cs` · `SaveInformationAsync`
✓ Sistema de skills carregado de pasta com arquivos SKILL.md, com dois modos de ativação: manual por slash command ou model-driven via ferramenta SkillTool — `console_net/ai-agents/agent-skills/skill_based_assistant/Program.cs` · `SkillRegistry`
✓ Templates prontos de agente (Chat, Writer, Analyst, ReAct) comparados com o mesmo prompt, reportando status, número de inferências e duração — `console_net/ai-agents/agent-templates/agent_templates_showcase/Program.cs` · `AgentTemplates`
✓ Agente de pesquisa com planejamento ReAct, registro de ferramentas (busca web e anotações) e limite de iterações — `console_net/ai-agents/agent-reasoning/research_assistant/Program.cs` · `PlanningStrategy`
✓ Orquestração supervisor-especialistas (classificador, extrator etc.) para triagem de e-mails, com namespace de streaming de orquestração — `console_net/ai-agents/delegation/email_triage_agent/Program.cs` · `Program`
✓ Conversa multi-turno com propriedade Memory plugada e evento de recall, exibindo taxa de tokens e uso de contexto por resposta — `console_net/ai-agents/agent-memory/multi_turn_chat_with_agent_memory/Program.cs` · `MultiTurnConversation`

### lm-kit/lm-kit-net-semantic-kernel — descartar

- Código: 12 arquivos, 36 KB; linguagens: cs 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Registradores de DI que apenas fazem AddSingleton das implementações LMKit nas interfaces do Semantic Kernel (chat, geração de texto, embeddings) — `KernelBuilderExtension.cs` · `KernelBuilderExtension`
✓ Ponte de configurações que serializa PromptExecutionSettings para JSON e mapeia propriedades (TEMPERATURE, TOP_P, MAX_TOKENS etc.) em maiúsculas — `LMKitPromptExecutionSettings.cs` · `LMKitPromptExecutionSettings`
✓ Serviço de chat que empacota LMKit.TextGeneration.MultiTurnConversation e converte ChatHistory para o formato próprio do LMKit — `ChatCompletion/LMKitChatCompletion.cs` · `LMKitChatCompletion`
✓ Streaming simulado via fila ConcurrentQueue + SemaphoreSlim alimentada por evento AfterTextCompletion em Task.Run de segundo plano — `ChatCompletion/LMKitChatCompletion.cs` · `AfterTextCompletion`
✓ Serviço de embeddings que delega a Embedder do LMKit e devolve GeneratedEmbeddings<Embedding<float>> do Microsoft.Extensions.AI — `Embeddings/LMKitTextEmbeddingGeneration.cs` · `LMKitTextEmbeddingGeneration`
✓ Serviço de geração de texto com SingleTurnConversation e SystemPrompt do LMKit, sem tool calling — `TextGeneration/LMKitTextGenerationService.cs` · `LMKitTextGeneration`
✗ Repositório pequeno (12 arquivos, 5 .cs), sem testes, sem código Rust, dependente do SDK LMKit.Model.LM — `LM-Kit.NET.Integrations.SemanticKernel.csproj` · `LM-Kit.NET.Integrations.SemanticKernel`

### lm-kit/lm-kit-releases — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.md: # License  (modelo: LICENSE.md proprietária (sem fonte no repositório para aplicar))
- Serve ao zylos: nada
- Já no plano: não

✓ Licença própria em arquivo dedicado, não uma licença de código-fonte padrão aplicável a uma base Rust — `LICENSE.md` · `License`
✗ Árvore total tem só 4 arquivos e nenhum com código; linguagens reportadas como 'nenhuma' (0 bytes de código) — `README.md` · `README`
✗ Único subdiretório contém apenas notas de release, sem fonte — `one/RELEASES.md` · `RELEASES`
✗ Política de segurança típica de projeto distribuído, sem código associado — `SECURITY.md` · `SECURITY`
✗ Não há Cargo.toml, crates, funções ou structs em nenhum trecho — nada a reaproveitar mecanicamente — `README.md` · `README`

### lm-kit/lynxtranscribe — descartar

- Código: 99 arquivos, 169 KB; linguagens: cs 46 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ App MAUI multiplataforma cujo núcleo de transcrição depende da biblioteca fechada LMKit.Speech, não de implementação própria — `MainPage.AudioPlayback.cs` · `LMKit.Speech`
✓ Gravação de áudio com contagem regressiva e seleção de microfone, apenas Windows e MacCatalyst — `MainPage.Recording.cs` · `StartRecordingWithCountdown`
✓ Reprodução de áudio com seek, volume e sincronia de waveform — `MainPage.AudioPlayback.cs` · `SeekRelative`
✓ Exportação de transcrição em TXT, DOCX, RTF, SRT e VTT — `MainPage.Export.cs` · `ExportAsSrt`
✓ Busca dentro da transcrição com destaque e navegação entre correspondências — `MainPage.Search.cs` · `PerformSearch`
✓ Histórico de transcrições agrupado por data com cache de itens de UI — `MainPage.History.cs` · `RefreshHistoryList`
✓ Registro de transcrição com segmentos e formatação para texto simples — `Models/TranscriptionRecord.cs` · `TranscriptionRecord`
✓ Serviço de configurações persistidas do aplicativo — `Services/AppSettingsService.cs` · `AppSettingsService`

### polymarket/agent-skills — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem apenas 9 arquivos .md e nenhum código em nenhuma linguagem (bytes de código: nenhuma) — `README.md` · `README.md`
✓ Não há arquivo de licença — `README.md` · `README.md`
✗ Não há trechos de código em nenhum arquivo central — a seção de trechos informa 'nenhum arquivo de código encontrado' — `SKILL.md` · `SKILL.md`
✗ Conteúdo é documentação de habilidades para agentes focadas na API da Polymarket (mercados de previsão, não relacionadas às áreas do zylos) — `market-data.md` · `market-data.md`

### polymarket/builder-relayer-client — descartar

- Código: 49 arquivos, 27 KB; linguagens: ts 26 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente RelayClient que envia transações meta (Safe e proxy) a um relayer via HTTP, com nonce e payload obtidos do servidor — `src/client.ts` · `RelayClient`
✓ Wrappers de ABI de contratos Safe, SafeFactory, proxy factory, multisend e deposit wallet — `src/abis/index.ts` · `safeFactory`
✓ Endereços de contratos fixos por chainId (137 Polygon e 80002 Amoy) com validação de config — `src/config/index.ts` · `getContractConfig`
✓ Cliente HTTP fino sobre axios que serializa erros como JSON e joga console.error — `src/http-helpers/index.ts` · `HttpClient`
✓ Divisão e empacotamento de assinatura EVM (r, s, v) para uso em chamadas de contrato — `src/utils/index.ts` · `splitAndPackSig`
✓ Resposta de transação com polling até estado mined/confirmed (máx. 100 polls) — `src/response/index.ts` · `ClientRelayerTransactionResponse`
✓ Exemplos de uso em TypeScript: aprovar, deploy, redeem, poll — `examples/approve.ts` · `approve`
✗ Builders que montam requisições de transação assinadas para Safe, proxy e deposit wallet — `src/builder/index.ts` · `buildSafeTransactionRequest`

### polymarket/builder-signing-sdk — descartar

- Código: 21 arquivos, 8 KB; linguagens: ts 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Assina requisições HMAC-SHA256 com segredo em base64 e codificação base64url do resultado — `src/signing/hmac.ts` · `buildHmacSignature`
✓ Monta cabeçalhos POLY_BUILDER_* (key, passphrase, signature, timestamp) a partir de credenciais locais — `src/signer.ts` · `BuilderSigner`
✓ Suporta assinador remoto via POST HTTP com token Bearer além do modo local — `src/config.ts` · `BuilderConfig`
✓ Define os tipos do protocolo: credenciais de builder, payload de cabeçalho e enum de modo (LOCAL/REMOTE/UNAVAILABLE) — `src/types.ts` · `BuilderHeaderPayload`
✓ Helper HTTP mínimo que só encapsula axios para POST usado no assinador remoto — `src/http-helpers/index.ts` · `post`
✓ Tem testes unitários do signer, do HMAC e da config com vitest — `tests/hmac.test.ts` · `buildHmacSignature`
✗ CI e release via workflows do GitHub, sem arquivo de licença no repositório — `.github/workflows/ci.yaml`

### polymarket/clob-client-v2 — descartar

- Código: 150 arquivos, 60 KB; linguagens: ts 53 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente CLOB autenticado em dois níveis: L1 assina cabeçalhos com EIP-712 e L2 com HMAC das credenciais de API — `src/headers/index.ts` · `createL2Headers`
✓ Classe central com dezenas de endpoints REST do mercado (orderbook, preços, trades, cancelamentos) via axios — `src/client.ts` · `ClobClient`
✓ Cálculo de taxas de plataforma com deslizamento e ajuste do valor de compra ao saldo USDC — `src/fees/index.ts` · `adjustBuyAmountForFees`
✓ Camada HTTP com retentativa de erros transientes (5xx, ECONNABORTED, ETIMEDOUT) e um sleep de 30 ms — `src/http-helpers/index.ts` · `isTransientAxiosError`
✓ Construção de ordens de exchange v1/v2 com ABIs e typed data EIP-712 do contrato de troca — `src/order-utils/index.ts` · `exchangeOrderBuilderV2`
✓ Cache de deduplicação de pedidos de info de mercado por conditionID (uma requisição compartilhada entre chamadas concorrentes) — `src/client.ts` · `getClobMarketInfo`
✓ Resolução de trade com polling: terminal quando tem hash de transação ou status FAILED, com timeout de 30 s — `src/client.ts` · `isTradeResolved`
✓ Endereços fixos de contratos por chain (Polygon 137 e Amoy 80002) em configuração estática — `src/config.ts` · `getContractConfig`

### polymarket/clob-order-utils — descartar

- Código: 26 arquivos, 12 KB; linguagens: ts 9 arq., cjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Builder que monta e assina ordens EIP-712 para o contrato Polymarket CTF Exchange — `src/exchange.order.builder.ts` · `ExchangeOrderBuilder`
✓ Constantes de protocolo e estrutura de tipos EIP-712 da ordem — `src/exchange.order.const.ts` · `ORDER_STRUCTURE`
✓ Tipos de assinatura suportados (EOA, proxy Polymarket, Gnosis Safe) — `src/model/signature-types.model.ts` · `SignatureType`
✓ Interfaces que descrevem a ordem assinada (maker, taker, tokenId, taxas, expiração) — `src/model/order.model.ts` · `OrderData`
✓ Tipagem dos dados EIP-712 usados na assinatura — `src/model/eip712.model.ts` · `EIP712TypedData`
✓ Hash do typed data via viem para gerar o hash da ordem — `src/exchange.order.builder.ts` · `buildOrderHash`
✓ Testes unitários do builder e dos utilitários — `tests/src/exchange.order.builder.test.ts` · `buildSignedOrder`
✗ ABI do contrato de câmbio embutida como JSON — `src/abi/Exchange.json` · `EXCHANGE_ABI`

### polymarket/contract-security — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código; 0 bytes em qualquer linguagem, só PDFs de auditoria e um relatório em Markdown — `audit-reports/v1-contracts/AuditReport-ConditionalTokens.md` · `ConditionalTokens`
✓ Relatórios de auditoria de carteiras de depósito (Cantina, Certora, Zellic), sem código-fonte dos contratos auditados — `audit-reports/deposit-wallet/DepositWallet - Certora - March 2026.pdf` · `DepositWallet`
✓ Relatórios do módulo combinatório do Polymarket V2 de três firmas (Cantina, Certora, Quantstamp) — `audit-reports/polymarket-v2/Combinatorial Module - Certora - May 2026.pdf` · `Combinatorial`
✗ Relatórios do subsistema de oráculos, apenas documentação de terceiros — `audit-reports/polymarket-v2/Oracle Subsystem - Cantina - July 2026.pdf` · `Oracle`
✗ Relatórios da exchange de perpétuos incluindo análise de assinaturas de saque EIP-7702 — `audit-reports/perps/Perps Exchange - Quantstamp - April 2026.pdf` · `Perps`
✗ Relatórios de contratos v1 históricos de 2020 (conditional tokens, CTF exchange, adapters neg-risk) — `audit-reports/v1-contracts/cs_ctf_exchange.pdf` · `ctf_exchange`
✗ Sem arquivo de licença no repositório — `README.md` · `README`

### polymarket/ctf-exchange-v2 — descartar

- Código: 105 arquivos, 2 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Contrato principal da exchange que casa ordens de compra e venda via herança de mixins de negociação — `src/exchange/CTFExchange.sol` · `CTFExchange`
✓ Mixin que implementa o casamento de ordens (match orders) da exchange — `src/exchange/mixins/Trading.sol` · `Trading`
✓ Assinatura de implantação com forge script recebe endereços de admin, colateral e fábricas de proxy via variáveis de ambiente — `src/scripts/ExchangeDeployment.s.sol` · `ExchangeDeployment`
✓ Adapter que conecta a exchange ao framework ConditionalTokens para colateral — `src/adapters/CtfCollateralAdapter.sol` · `CtfCollateralAdapter`
✓ Mixin de verificação de assinaturas de ordens (ERC-1271 testado em src/test/ERC1271Signature.t.sol) — `src/exchange/mixins/Signatures.sol` · `Signatures`
✓ Mixin de taxas cobradas nas negociações, com interface IFees dedicada — `src/exchange/mixins/Fees.sol` · `Fees`
✓ Mixin de pausa do sistema controlado por admin, com interface IPausable — `src/exchange/mixins/Pausable.sol` · `Pausable`
✓ Testes Foundry do casamento de ordens com setups de desenvolvimento e mocks de USDC e Safe/Proxy factories — `src/test/MatchOrders.t.sol` · `MatchOrders`

### polymarket/exchange-fee-module — descartar

- Código: 39 arquivos, 1 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ FeeModule em Solidity que cobra taxa sobre operações de exchange, com módulo variante para neg-risk — `src/FeeModule.sol` · `FeeModule`
✓ Contrato Collector que recebe as taxas, com endereço de admin e do FeeModule — `src/Collector.sol` · `Collector`
✓ Variante para o exchange NegRisk CTF, com adapter e ConditionalTokens — `src/NegRiskFeeModule.sol` · `NegRiskFeeModule`
✓ Biblioteca de cálculo de taxas auxiliar — `src/libraries/CalculatorHelper.sol` · `CalculatorHelper`
✓ Mixin de autorização admin via interface IAuth — `src/mixins/Auth.sol` · `Auth`
✓ Helper de transferências de tokens — `src/libraries/TransferHelper.sol` · `TransferHelper`
✓ Scripts de deploy via Foundry (forge script) com chave privada do .env — `scripts/deploy_fee_module.sh` · `DeployFeeModule`
✓ Suíte de testes Foundry do FeeModule — `src/test/FeeModule.t.sol` · `FeeModuleTestHelper`

### polymarket/go-order-utils — descartar

- Código: 36 arquivos, 12 KB; linguagens: go 20 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (LICENSE ausente))
- Serve ao zylos: nada
- Já no plano: não

✓ Constrói e assina ordens com chave privada ECDSA e valida a assinatura antes de retornar o SignedOrder — `pkg/builder/exchange_order_builder_impl.go` · `BuildSignedOrder`
✓ Gera o hash da ordem via separador de domínio EIP-712 e estrutura tipada do pedido — `pkg/builder/exchange_order_builder_impl.go` · `BuildOrderHash`
✓ Define o typehash e a estrutura de campos da ordem do CTF Exchange (salt, maker, tokenId, feeRateBps etc.) — `pkg/builder/constants.go` · `_ORDER_STRUCTURE`
✓ Implementa o domain separator EIP-712 e o hash de dados tipados com Keccak256 — `pkg/eip712/eip712.go` · `BuildEIP712DomainSeparator`
✓ Empacota valores ABI tipados para codificação EIP-712 — `pkg/eip712/encode.go` · `Encode`
✓ Endereços fixos dos contratos da Polymarket nas chains 137 (Polygon) e 80002 (Amoy) — `pkg/config/config.go` · `GetContracts`
✓ Gera salt aleatório usado como nonce de ordem — `pkg/utils/salt.go` · `GenerateRandomSalt`
✓ Interface de builder com mocks gerados por mockery — `pkg/builder/exchange_order_builder.go` · `ExchangeOrderBuilder`

### polymarket/neg-risk-ctf-adapter — descartar

- Código: 86 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Adaptador de mercados de múltiplos resultados com negativo de risco sobre o CTF (Conditional Tokens) e oracle UMA, domínio sem relação com agentes de IA — `src/NegRiskAdapter.sol` · `NegRiskAdapter`
✓ Contratos de exchange e operador de ordens da Polymarket, infraestrutura de corretagem on-chain — `src/NegRiskCtfExchange.sol` · `NegRiskCtfExchange`
✗ O resumo não traz nenhum trecho de código-fonte (seção 'trechos dos arquivos centrais' vazia) e contabiliza zero bytes de código em nenhuma linguagem — `README.md`
✗ Projeto em Solidity com Foundry (foundry.toml, foundry.lock, remappings.txt), não Rust; nada compilável pelo workspace do zylos — `foundry.toml`
✗ Módulos de dados de mercado e autenticação admin via scripts Solidity, não um serviço executável pelo zylos — `src/modules/MarketDataManager.sol` · `MarketDataManager`
✗ Sem arquivo de licença na árvore inteira (86 arquivos), impedindo qualquer reuso de código — `README.md`
✗ Cobertura de testes é Foundry/invariantes on-chain, não aplicável ao pipeline de testes Rust do zylos — `src/test/NegRiskAdapter/NegRiskAdapter.invariant.t.sol` · `NegRiskAdapterSetUp`

### polymarket/poly-market-maker — descartar

- Código: 67 arquivos, 40 KB; linguagens: py 24 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Keeper de market making que roda ciclo startup/sincronização/desligamento com timers e encerramento gracioso por SIGINT/SIGTERM — `poly_market_maker/lifecycle.py` · `Lifecycle`
✓ Coordenador que consulta ordens e saldos, cancela ordens fora das bandas e recoloca via API CLOB — `poly_market_maker/app.py` · `OrderBookManager`
✓ Cliente da API CLOB que deriva/cria credenciais L2, obtém preço do midpoint, cria e cancela ordens — `poly_market_maker/clob_api.py` · `ClobClient`
✓ Interação on-chain direta com web3: consulta saldos ERC20/ERC1155 e aprova gastos máximos nos contratos de exchange — `poly_market_maker/contracts.py` · `max_approve_erc1155`
✓ Cálculo do token id de posição condicional via keccak e curva elíptica (ETH condition/CT helpers) — `poly_market_maker/ct_helpers.py` · `get_position_id`
✓ Métricas Prometheus embutidas (servidor HTTP de métricas e latências das chamadas CLOB) — `poly_market_maker/app.py` · `start_http_server`
✓ Gerenciador de preço de gás com três estratégias (fixo, gas station, RPC) — `poly_market_maker/gas.py` · `GasStation`
✗ Estratégias de precificação configuráveis (AMM e bandas) plugadas via StrategyManager — `poly_market_maker/strategies/bands_strategy.py` · `StrategyManager`

### polymarket/polylend — descartar

- Código: 27 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Lógica principal de mercado de empréstimos implementada em um único contrato Solidity, não em Rust — `src/PolyLend.sol` · `PolyLend`
✓ Cálculo de juros separado em biblioteca Solid própria — `src/InterestLib.sol` · `InterestLib`
✓ Integração com o CTF da Gnosis para posições condicionais via interface — `src/interfaces/IConditionalTokens.sol` · `IConditionalTokens`
✓ Testes de oferta/aceite escritos em Solidity (Foundry), sem testes de infraestrutura ou agentes — `src/test/Offer.t.sol` · `PolyLendTestHelper`
✓ Testes de cancelamento de oferta como parte da suíte Foundry — `src/test/CancelOffer.t.sol` · `PolyLendTestHelper`
✓ Contrato recebe tokens ERC-1155 (posições do mercado), mecanismo on-chain — `src/ERC1155TokenReceiver.sol` · `ERC1155TokenReceiver`
✓ CI é apenas `forge test`, nenhuma ferramenta que interesse ao zylos — `.github/workflows/test.yml` · `test`
✓ Artefato compilado do ConditionalTokens apenas como dependência de deploy/teste — `artifacts/ConditionalTokens.json` · `ConditionalTokens`

### polymarket/polymarket-cli — descartar

- Código: 49 arquivos, 36 KB; linguagens: rs 38 arq., sh 2 arq., rb 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos clap para mercados, eventos, CLOB, CTF, bridge e wallet, delegando a um SDK externo de Polymarket — `src/main.rs` · `Commands`
✓ Autenticação L2 no CLOB da Polymarket com assinatura EOA/proxy/Gnosis Safe — `src/auth.rs` · `authenticate_with_signer`
✓ Resolução de chave privada com prioridade flag > variável de ambiente > arquivo de config, gravando chave privada em JSON no diretório home — `src/config.rs` · `save_wallet`
✓ Envio de transações on-chain na Polygon, incluindo chamadas via Proxy Wallet Factory — `src/commands/mod.rs` · `send_call`
✓ Verificação e concessão de approvals ERC20/ERC1155 para os contratos de exchange da Polymarket — `src/commands/approve.rs` · `approval_targets`
✓ Shell interativo com rustyline que re-parseia a linha como argumentos do próprio CLI — `src/shell.rs` · `run_shell`
✓ Camada de saída com tabela (tabled) e JSON, com formatação de decimais e truncamento — `src/output/mod.rs` · `print_json`
✗ Testes de integração de CLI e workflows de CI/release no GitHub Actions — `tests/cli_integration.rs` · `tests`

### polymarket/polymarket-liq-mining — descartar

- Código: 372 arquivos, 13 KB; linguagens: ts 51 arq., js 7 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas merkle-distributor/LICENSE local, não especificada no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Distribuidor Merkle em Solidity que paga recompensas por época via proof de saldo — `merkle-distributor/contracts/MerkleDistributor.sol` · `MerkleDistributor`
✓ Árvore de saldo com prova de Merkle sobre (índice, conta, valor) usando keccak256 — `merkle-distributor/src/balance-tree.ts` · `BalanceTree`
✓ Leitura da raiz Merkle de arquivos epoch{N}-token{S}-merkle-info.json para o deploy — `merkle-distributor/src/merkle-root-helpers.ts` · `getMerkleRoot`
✓ Deploy dos distribuidores USDC e UMA na Polygon com raiz gerada do snapshot — `merkle-distributor/deploy/MerkleDistributor.ts` · `deploy`
✓ Configuração Hardhat com redes EVM (matic, arbitrum, bsc etc.) e compilador Solidity 0.6.9 — `merkle-distributor/hardhat.config.ts` · `HardhatUserConfig`
✓ SDK TypeScript para consultar e resgatar claims do distribuidor — `sdk/src/distributorSdk.ts` · `DistributorSdk`
✓ Conversão de snapshot em CSV com chave de ordenação por amount — `snapshots/snapshot_to_csv.py` · `main`
✗ Script de estimativa de mining de liquidez sobre snapshots de LP/volume — `snapshots/scripts/run-liq-mining-estimate.ts` · `run-liq-mining-estimate`

### polymarket/polymarket-sdk — descartar

- Código: 55 arquivos, 15 KB; linguagens: ts 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada que só reexporta módulos de mercados, conditional tokens, dívida, MATIC, negRisk e proxy wallet — `src/index.ts` · `negRiskOperations`
✓ Funções que montam transações de compra e venda de resultados de mercado codificando ABI com viem — `src/markets/index.ts` · `buyMarketOutcome`
✓ Operações do NegRiskAdapter (converter e resgatar posições) que retornam objetos Transaction com calldata codificada — `src/negRisk/index.ts` · `convertPositions`
✓ Cálculo determinístico do endereço de proxy wallet do usuário via CREATE2 com bytecode embutido — `src/proxyWallet.ts` · `getProxyWalletAddress`
✓ Inicialização de adaptadores UMA CTF (e versão negRisk) codificando a chamada initialize com ancillaryData, recompensa e proposalBond — `src/adapter/initialize.ts` · `negRiskInitialize`
✓ Fusão de posições em ConditionalTokens com partition derivada do número de resultados — `src/conditionalTokens/merge.ts` · `mergePositions`
✓ Resgate de posições de ConditionalTokens gerando transação com encodeFunctionData — `src/conditionalTokens/redeem.ts` · `redeemPositions`
✓ Utilitários de aprovação ERC20/ERC1155 e transferências de tokens/ETH — `src/utils/index.ts` · `erc20ApprovalTransaction`

### polymarket/polymarket-subgraph — descartar

- Código: 118 arquivos, 13 KB; linguagens: ts 54 arq., js 2 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Mapeadores de eventos de blockchain que gravam entidades (Split, Merge, Redemption) num store de subgraph — `activity-subgraph/src/ConditionalTokensMapping.ts` · `handlePositionSplit`
✓ Utilitários de computação de IDs de posição/condição do CTF (token condicional) — `common/utils/getPositionId.ts` · `getPositionId`
✓ Cálculo de endereço CREATE2 via keccak256 para proxies de carteira — `common/utils/computeCreate2Address.ts` · `computeCreate2Address`
✓ Geração de arquivos de subgraph por rede com Handlebars a partir de networks.yaml — `templatify.ts` · `Handlebars.compile`
✓ Mapeador do adaptador NegRisk que registra conversões e contagem de perguntas por mercado — `activity-subgraph/src/NegRiskAdapterMapping.ts` · `handlePositionsConverted`
✓ Criação de entidade FixedProductMarketMaker ao evento de criação de mercado — `activity-subgraph/src/FixedProductMarketMakerFactoryMapping.ts` · `handleFixedProductMarketMakerCreation`
✓ Testes unitários de utilitários matemáticos e de IDs com matchstick — `tests/computePositionId.test.ts` · `computePositionId`

### polymarket/polymarket-us-python — descartar

- Código: 77 arquivos, 33 KB; linguagens: py 35 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente sync e async do estilo SDK que empacota recursos da API (events, markets, orders, portfolio, rfqs, sports) sobre httpx — `polymarket_us/client.py` · `PolymarketUS`
✓ Retry com backoff exponencial e jitter que só repete métodos idempotentes e nunca pedidos POST (sem chave de idempotência) — `polymarket_us/_retry.py` · `can_retry_method`
✓ Autenticação Ed25519 assinando timestamp+method+path e gerando cabeçalhos X-PM-Access-Key/X-PM-Timestamp/X-PM-Signature — `polymarket_us/auth.py` · `create_auth_headers`
✓ Erros tipados por status HTTP com request_id/correlation id para rastreabilidade server-side — `polymarket_us/errors.py` · `APIStatusError`
✓ Fábricas de WebSocket para fluxo privado (ordens, posições, saldos) e de mercados — `polymarket_us/async_client.py` · `_AsyncWebSocketFactory`
✓ Script de CI que valida por SHA-256 os artefatos já publicados no PyPI antes de republicar — `.github/scripts/check_pypi_artifacts.py` · `validate_uploaded_artifact`
✗ Suíte de testes com contratos de snapshot de ordens e callbacks privados gravados em fixtures JSON — `tests/test_order_snapshot_contract.py` · `test_order_snapshot`

### polymarket/polymarket-us-typescript — descartar

- Código: 71 arquivos, 12 KB; linguagens: ts 33 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP com dois endpoints-base (gateway público e API autenticada) e timeout via AbortController — `src/client.ts` · `PolymarketUS`
✓ Autenticação por assinatura Ed25519 de timestamp+método+caminho nos cabeçalhos X-PM-* — `src/auth.ts` · `createAuthHeaders`
✓ Dois clientes WebSocket (dados de mercado e canal privado) com erros contextuais — `src/websocket/index.ts` · `MarketsWebSocket`
✓ Hierarquia de erros tipados por status HTTP (400/401/404/429/5xx) — `src/error.ts` · `RateLimitError`
✓ Testes de contrato de snapshot de ordens e callbacks privados/RFQ — `tests/order-snapshot-contract.test.ts` · `OrderSnapshot`
✗ Recursos REST de mercados, eventos, ordens, portfólio, conta, séries, esportes e busca — `src/resources/index.ts` · `APIResource`

### polymarket/polymarket-v2-external — descartar

- Código: 488 arquivos, 23 KB; linguagens: sh 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de CI que reconstrói com perfil de deployment e verifica o tamanho do bytecode de produção contra o limite de 32 KB do PIP-30 da Polygon, lendo deployedBytecode dos artefatos do forge — `bash/check-contract-sizes.sh` · `SIZE_LIMIT`
✓ Script que compara o storage-layout de 12 contratos (PositionManager, Exchange, CollateralToken etc.) contra baselines versionadas em .storage-layouts/ — `bash/check-storage-layout.sh` · `filter_layout`
✓ Verificador de disciplina de tipos que proíbe chamadas diretas de ConditionId.wrap/EventId.wrap em código de produção e imports com alias, para impedir bypass de checagem de canonicalidade — `bash/check-wrap-discipline.sh` · `ALLOWED`
✓ Script de cobertura com exclusões de caminhos de teste/mocks e guardas contra formato mudado do forge coverage e contra zero arquivos checados — `bash/check-coverage.sh` · `LINE_THRESHOLD`
✓ Orquestração de verificação formal que submete cada conf de access-control como job separado no servidor da Certora com certoraRun — `certora/scripts/run-accesscontrol-all.sh` · `CONFS`
✓ Script que lança regras de equivalência de payout combinatorial, isolando os dois casos pesados (valueEq_no_1Leg, valueEq_no_2Legs_oneScaled) em jobs próprios — `certora/scripts/run-eq-combinatorial-payout-grouped.sh` · `ISOLATED`
✗ Pipeline de patches git apply que aplica munges nos contratos antes das specs de verificação formal — `certora/scripts/patch.sh` · `patch.sh`

### polymarket/py-builder-relayer-client — descartar

- Código: 57 arquivos, 31 KB; linguagens: py 29 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (setup.py declara classificador MIT, mas não há LICENSE no repositório))
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente RelayClient que submete transações ao relayer da Polymarket via endpoints HTTP — `py_builder_relayer_client/client.py` · `RelayClient`
✓ Assinatura EIP-712/EIP-191 com chave privada usando eth-account — `py_builder_relayer_client/signer.py` · `Signer`
✓ Configuração hardcoded de endereços de contrato para as chains 137 e 80002 — `py_builder_relayer_client/config.py` · `ContractConfig`
✓ Estimativa de gas via chamada JSON-RPC eth_estimateGas com fallback de 500k — `py_builder_relayer_client/gas.py` · `estimate_gas`
✓ Modelos de dados para transações Safe, proxy e deposit wallet com serialização to_dict — `py_builder_relayer_client/models.py` · `SafeTransaction`
✓ Enquete de estado de transação até estado terminal (mined/confirmed) com limite de tentativas — `py_builder_relayer_client/response.py` · `poll_until_state`
✓ Exceções tipadas de cliente e API que extraem mensagem do corpo da resposta HTTP — `py_builder_relayer_client/exceptions.py` · `RelayerApiException`
✗ Testes unitários reais de builder, encode e modelo — `tests/builder/test_safe.py` · `test_safe`

### polymarket/py-clob-client-v2 — descartar

- Código: 131 arquivos, 69 KB; linguagens: py 41 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: parcial: 35.1 (HMAC/recibos) e 35.4 (assinatura com anti-replay) já cobrem os mecanismos análogos; nada além

✓ Cliente de CLOB com modos de autenticação L0/L1/L2, signer de carteira e cache de parâmetros de mercado (tick size, neg risk, fees) — `py_clob_client_v2/client.py` · `ClobClient`
✓ Construtor de headers assinados de nível 2 a partir de creds e RequestArgs — `py_clob_client_v2/headers/headers.py` · `create_level_2_headers`
✓ Assinatura EIP-712 de ordens com configuração de contratos por chain_id (Polygon 137 e Amoy 80002) — `py_clob_client_v2/config.py` · `get_contract_config`
✓ Tipos de dados de ordem V1/V2 com validação de exatamente um entre token_id e position_id — `py_clob_client_v2/clob_types.py` · `OrderArgsV2`
✓ Autenticação HMAC dos endpoints da API — `py_clob_client_v2/signing/hmac.py` · `hmac`
✓ Clientes HTTP get/post/delete com retry_on_error sobre httpx — `py_clob_client_v2/http_helpers/helpers.py` · `post`
✓ Sistema de exceções próprias carregando status_code e mensagem da resposta — `py_clob_client_v2/exceptions.py` · `PolyApiException`
✓ Subcliente de RFQ (request/quote) acoplado ao cliente principal — `py_clob_client_v2/rfq/rfq_client.py` · `RfqClient`

### polymarket/py-merge-split-positions — descartar

- Código: 6 arquivos, 5 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que assina e envia transações de split e merge de posições via Web3 com chave privada em variável de ambiente — `merge-split.py` · `main`
✓ Assina transação com chave privada lida de PK no .env e envia raw transaction esperando recibo de 600s — `merge-split.py` · `split_position`
✓ Função de merge que constrói transação para o adapter neg-risk ou tokens condicionais conforme flag — `merge-split.py` · `merge_positions`
✓ Configuração de endereços de contrato fixa só para as chains 137 (Polygon) e 80002 (Amoy) — `merge-split.py` · `get_contract_config`
✓ Dataclass simples com endereços de contratos — `merge-split.py` · `ContractConfig`
✓ ABI mínimas inline de NegRiskAdapter e ConditionalTokens — `merge-split.py` · `NegRiskAdapterABI`

### polymarket/python-order-utils — descartar

- Código: 29 arquivos, 11 KB; linguagens: py 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Assina hashes de structs EIP-712 com chave privada usando eth-account — `py_order_utils/signer.py` · `Signer`
✓ Constrói domain separator EIP-712 (nome 'Polymarket CTF Exchange', chainId, verifyingContract) e hash de ordem com keccak — `py_order_utils/builders/base_builder.py` · `BaseBuilder`
✓ Valida entradas de ordem (maker, tokenId, montantes, side BUY/SELL, tipos de assinatura EOA/POLY_PROXY/POLY_GNOSIS_SAFE) e monta a ordem assinada — `py_order_utils/builders/order_builder.py` · `OrderBuilder`
✓ Define a struct EIP-712 Order com campos salt, maker, signer, taker, tokenId, makerAmount, takerAmount, expiration, nonce, feeRateBps, side, signatureType — `py_order_utils/model/order.py` · `Order`
✓ Dataclass de entrada para geração de ordens com valores padrão (taker=zero address, expiration='0') — `py_order_utils/model/order.py` · `OrderData`
✓ Tipos de assinatura suportados: EOA=0, POLY_PROXY=1, POLY_GNOSIS_SAFE=2 — `py_order_utils/model/signatures.py` · `EOA`
✓ Utilidades de normalização de endereço (checksum) e prefixo 0x, com gerador de sal pseudoaleatório baseado em timestamp — `py_order_utils/utils.py` · `normalize_address`

### polymarket/real-time-data-client — descartar

- Código: 21 arquivos, 10 KB; linguagens: ts 3 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe única que abre conexão WebSocket para wss://ws-live-data.polymarket.com com callbacks de connect/message/status — `src/client.ts` · `RealTimeDataClient`
✓ Envia mensagem de subscribe/unsubscribe JSON com topic, type e filtros opcionais — `src/client.ts` · `subscribe`
✓ Ping periódico para manter a conexão viva, reagendado no pong — `src/client.ts` · `ping`
✓ Reconexão automática em erro e fechamento controlada por flag — `src/client.ts` · `autoReconnect`
✓ Tipos de autenticação por credenciais CLOB (key/secret/passphrase) e Gamma (address) dentro da assinatura — `src/model.ts` · `ClobApiKeyCreds`
✓ Modelo de mensagem recebida com topic, type, timestamp, payload e connection_id — `src/model.ts` · `Message`
✓ Exemplo mínimo de uso do cliente — `examples/quick-connection.ts` · `RealTimeDataClient`

### polymarket/rs-clob-client-v2 — descartar

- Código: 130 arquivos, 33 KB; linguagens: rs 55 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP assíncrono genérico com deserialização tolerante a avisos e erro tipado por status — `src/lib.rs` · `request`
✓ Derivação determinística de endereços de carteira via CREATE2 (proxy EIP-1167 e Gnosis Safe) — `src/lib.rs` · `derive_proxy_wallet`
✓ Configuração estática de contratos por chain (Polygon 137 e Amoy 80002) com phf_map — `src/lib.rs` · `contract_config`
✓ Construtor de ordens assinadas para o exchange CTF, com seleção de Exchange V3 via position_id — `src/clob/mod.rs` · `OrderBuilder`
✓ Infraestrutura WebSocket genérica com heartbeat e reconexão via strategy pattern — `src/ws/mod.rs` · `ConnectionManager`
✓ Streaming RTDS de preços cripto (Binance/Chainlink) e comentários por assinatura — `src/rtds/mod.rs` · `subscribe_crypto_prices`
✓ Conversão de tipos de request em query string com cursor de paginação — `src/lib.rs` · `ToQueryParams`

### polymarket/ts-sdk — descartar

- Código: 430 arquivos, 10 KB; linguagens: ts 229 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente composto por decorators que espalham grupos de ações sobre o client público/seguro — `packages/client/src/decorators/index.ts` · `allActions`
✓ Exporta clientes públicos e seguros com criação de cliente seguro — `packages/client/src/index.ts` · `createSecureClient`
✓ Tipos de trading CLOB (ordem, assinatura, status de post) reexportados dos bindings — `packages/client/src/index.ts` · `OrderSide`
✓ Módulo de rate limit com buckets e atualizações expostos no cliente — `packages/client/src/index.ts` · `RateLimitBucket`
✓ Ações de session keys como grupo de decorators do client seguro — `packages/client/src/decorators/index.ts` · `sessionKeyActions`
✓ API de perps experimental com tipos de depósito, liquidação e margem — `packages/client/src/index.ts` · `PerpsDepositStatus`
✓ Cliente de serviço experimental para a UI do polymarket.com, explicitamente fora de uso externo — `packages/client/src/index.ts` · `ServiceClientRequestError`

### polymarket/uma-ctf-adapter — descartar

- Código: 48 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Contrato principal que adapta o OptimisticOracleV2 da UMA ao ConditionalTokens para resolução de mercados — `src/UmaCtfAdapter.sol` · `UmaCtfAdapter`
✓ Helper para calcular payouts dos tokens de resultado a partir de dados ancilares — `src/libraries/PayoutHelperLib.sol` · `PayoutHelperLib`
✓ Mixin de controle de acesso com whitelist de endereços — `src/mixins/Auth.sol` · `Auth`
✓ Mixin de quadro de avisos on-chain (bulletin board) — `src/mixins/BulletinBoard.sol` · `BulletinBoard`
✓ Biblioteca para manipular dados ancilares (anexar/ler) — `src/libraries/AncillaryDataLib.sol` · `AncillaryDataLib`
✓ Script de deploy via forge com endereços de admin, CTF, Finder e OptimisticOracle vindos de .env — `deploy/scripts/deploy_adapter.sh` · `deployAdapter`
✗ Suite de testes Foundry do adapter com stub de oráculo — `src/test/UmaCtfAdapter.t.sol` · `OracleStub`

### polymarket/uma-sports-oracle — descartar

- Código: 44 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (nenhuma licença declarada no repositório))
- Serve ao zylos: nada
- Já no plano: não

✓ Contrato principal do oráculo esportivo, que resolve mercados via OptimisticOracleV2 — `src/UmaSportsOracle.sol` · `UmaSportsOracle`
✓ Adaptador para ConditionalTokens (CTF) com decodificação de placar e cálculo de payout — `src/libraries/PayoutLib.sol` · `PayoutLib`
✓ Decodificador de dados auxiliares do oráculo UMA (ancillary data) — `src/libraries/AncillaryDataLib.sol` · `AncillaryDataLib`
✓ Controle de acesso próprio (módulo Auth) com interface dedicada — `src/modules/Auth.sol` · `Auth`
✓ Deploy via script Foundry passando CTF, OptimisticOracleV2 e whitelist de endereços — `script/deploy.sh` · `Deploy`
✓ Suite de testes Foundry com mocks do Voting, Finder e Store da UMA — `src/test/UmaSportsOracle.t.sol` · `OracleSetup`
✗ Repositório sem arquivo de licença e sem código Rust ou executável de agente; é um projeto Solidity autônomo — `foundry.toml` · `forge`

### sjtu-ipads/ascend-embody-web — descartar

- Código: 47 arquivos, 8 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Site estático com rolagem suave para âncoras, sem lógica de aplicação — `main.js` · `animateValue`
✓ Animações de scroll com IntersectionObserver apenas para efeito visual — `main.js` · `IntersectionObserver`
✓ Carrossel de vídeos de simulação com autoplay e pausa em hover — `main.js` · `showSlide`
✓ Efeito visual de 'ripple' em cards injetado via CSS dinâmico — `main.js` · `ripple`
✓ Alternância de abas legadas na seção de simulação — `main.js` · `sim-tab`
✗ Página única com Vite, sem backend, testes ou build de aplicação — `vite.config.js` · `vite.config.js`
✗ Conteúdo é midia e comparativos de benchmarks de hardware, não código de agentes — `data/pi0准确度对比.txt` · `pi0准确度对比`

### sjtu-ipads/coremu-qemu — descartar

- Código: 1457 arquivos, 276 KB; linguagens: c 662 arq., h 457 arq., sh 4 arq., py 2 arq.; licença detectada: LGPL (modelo: LGPL (QEMU: GPLv2 para partes específicas, COPYING e COPYING.LIB presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ Registrador de comandos de CLI genérico em C, com tabela global de comandos e loop de REPL; código herdado do xfsprogs/libxcmd, não do CoreMu — `cmd.c` · `add_command`
✓ Struct que define comandos da CLI (nome, altname, função, limites de argumentos) — infraestrutura de shell interativo do qemu-io, sem relação com agentes — `cmd.h` · `cmdinfo_t`
✓ Loop principal de emulação de CPU em user-mode Linux do QEMU (syscall int $0x80, sinais, exclusão mútua entre vCPUs) — código do QEMU upstream, não mecanismo próprio do repositório — `linux-user/main.c` · `cpu_loop`
✓ Emulação de disco IDE com tabela identify ATA e SMART — código de dispositivo legado do QEMU — `hw/ide/core.c` · `ide_identify`
✓ User-mode emulation para BSD com cpu_exec_start/end tornados no-op (não threadsafe) — código antigo do QEMU — `bsd-user/main.c` · `fork_end`
✗ A única parte aparentemente específica do CoreMu são arquivos cm-*.c (cm-init.c, cm-intr.c, cm-loop.c, cm-tbinval.c), mas nenhum deles aparece nos trechos de código fornecidos, então não há evidência do mecanismo de replay determinístico — `cm-init.c` · `—`

### sjtu-ipads/desiccant-artifacts — descartar

- Código: 84450 arquivos, 29 KB; linguagens: java 17440 arq., h 3388 arq., c 2004 arq., cpp 1673 arq., hpp 1223 arq.; licença detectada: GPL (modelo: GPL (LICENSE/LICENSE.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicações de benchmark do OpenWhisk em Java (funções FaaS como hash de arquivo e busca de hotel) são o corpo principal do repositório — `application/java/file-hash/src/main/java/org/ipads/HashFile.java` · `HashFile`
✓ Funções Java que compõem pipelines de imagem no OpenWhisk — `application/java/image-pipeline/thumbnail/src/main/java/org/ipads/Thumbnail.java` · `Thumbnail`
✓ Aplicações Node.js serverless (skill Alexa, smarthome) usadas nos experimentos — `application/nodejs/alexa/src/fact/index.js` · `handler`
✓ Server C de medição que consulta pmap de um PID para medir memória física dos runtimes — `pmap-server-c/server.c` · `handle_request`
✓ CLI vendida do Apache OpenWhisk (Go) usada para implantar/invocar as actions — `openwhisk-cli/main.go` · `main`
✓ Scripts de experimento que alternam vanilla/eager/desiccant e medem pmap após invocações — `exp/fig12/run.sh` · `run_single_app`
✓ Função Java usada como gatilho de reclaim/removal no mecanismo 'desiccant' — `application/java/time/src/main/java/org/ipads/NTPFunction.java` · `NTPFunction`
✓ Benchmark vendido do Node.js 14.20 (código upstream) incluído como parte dos runtimes modificados — `node-14.20/benchmark/run.js` · `recursive`

### sjtu-ipads/htll — descartar

- Código: 35 arquivos, 57 KB; linguagens: h 12 arq., sh 6 arq., c 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa um mutex pthread substituto com spin adaptativo e futex, com ajuste do tempo de espera por segmento medido — `src/htll.c` · `htll_mutex_lock`
✓ Reordena janela de espera por segmento aninhado por thread com ajuste de wait_time baseado na latência exigida — `src/htll.c` · `segment_end`
✓ Interpõe pthread_mutex_* e pthread_cond_* via dlsym RTLD_NEXT com tabela hash de ponteiro de mutex para implementação — `src/interpose.c` · `hash_put`
✓ Fornece políticas de espera genéricas (spin, spin-then-park, park) sobre futex para os algoritmos de lock — `src/waiting_policy.h` · `waiting_policy_sleep`
✓ Envolve locks POSIX como linha de base e traz macros REAL/LOAD_FUNC para interposição de símbolos pthread — `src/pthreadinterpose.c` · `pthread_interpose_mutex_lock`
✓ Utilitários de detecção de tipo de núcleo (big/LITTLE) e alocação alinhada a cache — `src/utils.c` · `is_big_core`
✓ Script para pré-carregar a biblioteca do lock via LD_PRELOAD em aplicativos arbitrários — `libhtll_original.sh` · `LD_PRELOAD`

### sjtu-ipads/phoenixos-assets — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore inteira do repositório tem um único arquivo (readme.md) e 0 bytes de código em qualquer linguagem; o trecho de arquivos centrais está vazio ('nenhum arquivo de código encontrado'). — `readme.md` · `(nenhum símbolo — o trecho do arquivo está vazio)`

### sjtu-ipads/wetune — descartar

- Código: 0 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

