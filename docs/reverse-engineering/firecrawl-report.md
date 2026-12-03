# Relatório de engenharia reversa por leitura: firecrawl/firecrawl
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | firecrawl/firecrawl |
| Commit | 6e271214211ef7a9f248f64326ee169475955d79 |
| Data | 2026-12-01T22:47:06-08:00 |
| Licença | AGPL-3.0 (`LICENSE:1`) |
| Linguagens | ts: 505, py: 202, java: 115, php: 100, rs: 68, cs: 52, rb: 41, go: 28 |
| Arquivos versionados | 1547 |

O repositório não é trivial. Contém 1547 arquivos distribuídos em múltiplas aplicações (`apps/` com 1306 arquivos) e SDKs multilinguagem (`examples/` com 154). A confirmação da licença AGPL-3.0 está explícita em `LICENSE:1` e reforçada em `apps/local/Cargo.toml:6`. O que a rodada esperava (AGPL-3.0, busca, raspagem, agente de coleta) é integralmente confirmado pelo código.

## 2. Propósito e público

O README diz que o propósito é ser "Knowledge infrastructure to make your agents smarter" (`README.md:77`), conectando agentes à web para buscar, ler e interagir com páginas, além de acessar provedores de dados via Alexandria (`README.md:77`). O código faz exatamente isso através de três modos de operação documentados no próprio binário CLI: raspagem local (`Scrape`, `apps/local/src/main.rs:44`), rastreamento (`Crawl`, `apps/local/src/main.rs:71`), mapeamento de URLs (`Map`, `apps/local/src/main.rs:102`), busca na nuvem (`Search`, `apps/local/src/main.rs:111`), execução de provedores de dados (`Data`, `apps/local/src/main.rs:124`) e servidor MCP para agentes de IA (`Mcp`, `apps/local/src/main.rs:138`). O público-alvo são desenvolvedores de agentes de IA e pipelines de extração de dados.

## 3. Arquitetura e stack

A arquitetura é híbrida, dividida entre um motor local escrito em Rust e uma API de nuvem/orquestração escrita em TypeScript/Node.js.

**Motor Local (Rust):**
*   **Binário:** `firecrawl-local` (`apps/local/src/main.rs:24`).
*   **Alocador:** `mimalloc` substitui o alocador padrão devido ao alto volume de alocações/liberações no processamento de DOM (`apps/local/src/main.rs:19-20`).
*   **Runtime Assíncrono:** `tokio` com pool multi-thread limitado ao número de núcleos físicos para evitar desperdício de memória em heaps de threads bloqueantes (`apps/local/src/main.rs:249-251`).
*   **HTTP Client:** `reqwest` com resolução DNS customizada (`GuardedResolver`) para aplicar políticas de rede antes da conexão (`apps/local/src/fetch.rs:126-150`).
*   **Browser Automation:** `chromiumoxide` para renderização JavaScript headless, controlando instâncias locais do Chrome/Chromium sem baixar binários (`apps/local/src/browser.rs:13-19`).
*   **Parsing HTML:** `kuchikiki` (fork speedreader) para manipulação de DOM e limpeza (`apps/api/native/crates/firecrawl-core/src/html.rs:15`).
*   **Core Compartilhado:** `firecrawl-core` (`apps/api/native/crates/firecrawl-core/src/lib.rs:1`), uma crate Rust usada tanto pelo binário local quanto exportada via NAPI para o backend Node.js.

**Backend Cloud/API (TypeScript):**
*   **Framework:** Axum é usado no lado Rust para servir a API local (`apps/local/Cargo.toml:40`), enquanto o backend cloud usa Express/Fastify implícito pelos controllers (`apps/api/src/controllers/v2/types`).
*   **Filas e Workers:** Sistema de filas customizado sobre FoundationDB (`NuQ FDB`, `apps/api/src/services/worker/nuq-fdb/queue.ts:1`) e workers dedicados (`apps/api/src/services/worker/scrape-worker.ts:1`).
*   **Engines de Scrape:** Padrão Strategy/Fallback onde múltiplos motores (fetch, playwright, pdf, document, wikipedia) são avaliados por pontuação de suporte a features (`apps/api/src/scraper/scrapeURL/engines/index.ts:238-279`).

## 4. Funcionalidades principais

### 4.1. Raspagem (Scrape) e Limpeza de HTML
O que faz: Extrai conteúdo de uma URL e converte para Markdown limpo, removendo navegação, rodapés e anúncios.
Onde: `apps/local/src/scrape.rs:342` (orquestação), `apps/api/native/crates/firecrawl-core/src/html.rs:405` (limpeza).
Como funciona: O motor tenta primeiro um fetch HTTP simples. Se o conteúdo parecer uma shell vazia de JS ou se screenshot/wait for for solicitado, aciona o browser (`apps/local/src/scrape.rs:356-362`). A limpeza de HTML usa uma lista de exclusão de 50 seletores CSS (como `header`, `.ad`, `[aria-label="Cookie consent" i]`) e remove nós do DOM parsed pelo kuchikiki (`apps/api/native/crates/firecrawl-core/src/html.rs:310-361`).

### 4.2. Rastreamento (Crawl) e Respeito a robots.txt
O que faz: Segue links a partir de uma URL semente respeitando limites de profundidade e escopo.
Onde: `apps/local/src/crawl.rs:301`.
Como funciona: Mantém uma fronteira BFS (`VecDeque`) e um conjunto de visitados (`HashSet`). Antes de enfileirar, verifica permissões via crate `texting_robots` usando o User-Agent `FirecrawlLocal` (`apps/local/src/crawl.rs:24`, `apps/local/src/crawl.rs:244`). Suporta delay de crawl imposto pelo robots.txt (`apps/local/src/crawl.rs:335`).

### 4.3. Renderização Browser e Network Guard Proxy
O que faz: Renderiza páginas JS pesadas isolando a rede do Chrome.
Onde: `apps/local/src/browser.rs:268`, `apps/local/src/netguard.rs:32`.
Como funciona: O Chrome não faz suas próprias conexões diretas. Ele é forçado a usar um proxy SOCKS5 loopback implementado manualmente em Rust (`apps/local/src/netguard.rs:176`). Cada solicitação do Chrome passa por este proxy, que aplica a mesma política de rede (`NetworkPolicy`) do fetcher HTTP, bloqueando metadados de nuvem e redes privadas (`apps/local/src/netguard.rs:99-140`). O assentamento da página é medido interceptando eventos CDP (`EventRequestWillBeSent`, `EventLoadingFinished`) e injetando um script que rastreia `fetch` e `XMLHttpRequest` nativos (`apps/local/src/browser.rs:28-67`).

### 4.4. Extração de Documentos (PDF, DOCX)
O que faz: Converte documentos binários para Markdown.
Onde: `apps/api/native/crates/firecrawl-core/src/parsers/document.rs:50`.
Como funciona: Usa a crate `anydoc` para detecção de formato e conversão base. Para DOCX, possui lógica customizada que abre o ZIP, lê os relacionamentos XML, extrai cabeçalhos e rodapés repetidos e os concatena ao corpo principal, aplicando limites estritos de profundidade XML (256) e tamanho de partes (128MB) para evitar estouros de pilha e bombas de descompressão (`apps/api/native/crates/firecrawl-core/src/parsers/document.rs:9-15`, `apps/api/native/crates/firecrawl-core/src/parsers/document.rs:63`).

### 4.5. Servidor MCP (Model Context Protocol)
O que faz: Expõe as capacidades do Firecrawl como ferramentas para agentes de IA.
Onde: `apps/local/src/main.rs:138`, `apps/local/src/main.rs:181`.
Como funciona: Não implementa o protocolo MCP diretamente em Rust. Em vez disso, levanta a API HTTP local em uma porta efêmera loopback (`apps/local/src/main.rs:175`), configura as variáveis de ambiente e executa o pacote npm `firecrawl-mcp` via `npx`, conectando o stdin/stdout do processo pai ao filho (`apps/local/src/main.rs:211-217`).

### 4.6. Fila de Jobs Cloud (NuQ FDB)
O que faz: Orquestra milhões de scrapes concorrentes na nuvem.
Onde: `apps/api/src/services/worker/nuq-fdb/queue.ts:290`.
Como funciona: Implementa uma fila transacional sobre FoundationDB. Os payloads dos jobs são divididos em chunks de 90KB para não estourar o limite de transação de 10MB do FDB (`apps/api/src/services/worker/nuq-fdb/queue.ts:67-74`). Possui controle de concorrência por time e por chave de API, com sistema de backlog e timeout (`apps/api/src/services/worker/nuq-fdb/queue.ts:155-162`).

## 5. Modelo de extensão / integrações / APIs expostas

*   **API HTTP v2:** Exposta via Axum no modo `serve` (`apps/local/src/main.rs:173`). Autenticada por Bearer Token opcional configurado via flag `--token` ou variável `FIRECRAWL_LOCAL_TOKEN` (`apps/local/src/main.rs:159`).
*   **SDK Rust:** Cliente oficial em `apps/rust-sdk/src/client.rs:34`. Suporta modo cloud e self-hosted, normalizando URLs e fixando paginação à origem da API para evitar vazamento de credenciais (`apps/rust-sdk/src/client.rs:200-219`).
*   **Hooks de Serviço (Cloud):** O backend TS possui um sistema de hooks instaláveis (`installedService()?.hooks`) que interceptam eventos como `crawl.links` (`apps/api/src/services/worker/scrape-worker.ts:252`) e `crawl.finished` (`apps/api/src/services/worker/crawl-logic.ts:308`).
*   **Webhooks:** Notificações HTTP externas disparadas ao fim de crawls/batch scrapes (`apps/api/src/services/worker/crawl-logic.ts:245-273`).

## 6. Estado, persistência, memória

*   **Memória:** O binário local usa `mimalloc` (`apps/local/src/main.rs:20`) e possui um loop de manutenção que devolve memória livre ao SO quando o motor fica ocioso por 2 segundos (`apps/local/src/scrape.rs:293-301`).
*   **Persistência Local:** O crawl local não tem banco de dados; usa estruturas em memória (`VecDeque` para fronteira, `HashSet` para visitados, `apps/local/src/crawl.rs:1-2`). O resultado pode ser escrito em disco como arquivos Markdown (`apps/local/src/main.rs:92`).
*   **Persistência Cloud:** State de crawls armazenado em Redis (`apps/api/src/services/worker/scrape-worker.ts:14`) e filas duráveis em FoundationDB (`apps/api/src/services/worker/nuq-fdb/queue.ts:1`).
*   **Browser Profile:** Perfis de Chrome efêmeros criados em diretórios temporários do SO com UUIDs únicos, destruídos após o uso (`apps/local/src/browser.rs:285-288`).

## 7. Segurança

*   **SSRF e DNS Rebinding:** Proteção rigorosa em duas camadas. Primeiro, na URL (`apps/local/src/guard.rs:183`). Segundo, nos IPs resolvidos pelo DNS, impedindo que hostnames públicos resolvam para IPs privados (`apps/local/src/guard.rs:117-129`). Endereços de metadados de nuvem (AWS/GCP/Alibaba `100.100.100.200`) são bloqueados incondicionalmente, mesmo em modo `AllowPrivate` (`apps/local/src/guard.rs:34-38`, `apps/local/src/guard.rs:183`).
*   **Proxy de Rede do Browser:** O Chrome é isolado via proxy SOCKS5 loopback customizado que aplica as mesmas regras de SSRF a cada sub-requisição, WebSocket e redirecionamento feito pela página (`apps/local/src/netguard.rs:1-7`). Comandos UDP do SOCKS5 são explicitamente rejeitados (`apps/local/src/netguard.rs:191-192`).
*   **Prompt Injection Guard:** Na nuvem, o conteúdo raspado é fatiado em chunks de 32.000 caracteres com sobreposição de 2.000 e enviado para um modelo LLM classificador (`gpt-4o-mini`) antes de ser entregue ao agente final. Tags XML randomizadas por requisição evitam spoofing de fechamento de tag pela página maliciosa (`apps/api/src/scraper/scrapeURL/lib/promptInjectionGuard.ts:14`, `apps/api/src/scraper/scrapeURL/lib/promptInjectionGuard.ts:109`). Falhas no guard resultam em fail-open deliberado para não derrubar o pipeline (`apps/api/src/scraper/scrapeURL/lib/promptInjectionGuard.ts:182-188`).
*   **Zero Data Retention (ZDR):** Telemetria OpenTelemetry customizada que suprime spans e logs contendo dados sensíveis se o contexto ZDR estiver ativo (`apps/api/native/crates/firecrawl-core/src/telemetry/mod.rs:1-4`).
*   **Limites de Parsing:** Profundidade máxima de 256 para parsing XML de DOCX previne stack overflow abortivo (`apps/api/native/crates/firecrawl-core/src/parsers/document.rs:13-15`).
*   **Token de API:** No modo `serve`, se o host não for loopback, o token Bearer torna-se obrigatório (`apps/local/src/main.rs:173`).

## 8. Build, testes, CI

*   **Build Rust:** Perfil release altamente otimizado com LTO "fat", codegen-units=1, strip=true e opt-level=3 (`apps/local/Cargo.toml:59-63`). Scripts de vendoring copiam o core nativo para publicação no crates.io (`apps/local/src/lib.rs:6-7`).
*   **Testes Unitários:** Presentes inline nos módulos Rust. Testes extensivos para o guard de rede cobrindo IPv4, IPv6, NAT64, Alibaba metadata, recusa de nomes locais e não vazamento de endereços IP nas mensagens de erro (`apps/local/src/guard.rs:177-252`, `apps/local/src/netguard.rs:248-385`). Testes de decodificação de charset e fallback UTF-8 (`apps/local/src/fetch.rs:296-327`). Testes de parser de DOCX contra bombas de profundidade XML (`apps/api/native/crates/firecrawl-core/src/parsers/document.rs:309-421`).
*   **CI:** Diretório `.github` contém 55 arquivos, indicando pipelines complexos [NÃO-VERIFICADO no conteúdo exato dos workflows].

## 9. Pontos de atenção e riscos

*   **Licença AGPL-3.0:** Confirmada em `LICENSE:1` e `apps/local/Cargo.toml:6`. Qualquer uso em software de rede exige abertura do código-fonte derivado. Para o zylos, **apenas ideias podem ser extraídas**, nenhuma cópia de código.
*   **Fail-Open no Prompt Injection Guard:** O guard de injeção de prompt na nuvem falha abertamente (`apps/api/src/scraper/scrapeURL/lib/promptInjectionGuard.ts:182-188`). Se o serviço LLM cair, o conteúdo potencialmente malicioso flui direto para o agente.
*   **Dependência de Binário Externo (Chrome):** O motor local depende da presença de um Chrome/Chromium instalado no sistema operacional (`apps/local/src/browser.rs:227-266`). Se ausente, páginas JS retornam conteúdo incompleto com um aviso, mas não falham fatalmente.
*   **Complexidade de Filas Cloud:** A implementação NuQ FDB (`apps/api/src/services/worker/nuq-fdb/queue.ts:1`) é densa e acoplada aos limites transacionais do FoundationDB, representando alto risco de manutenção fora do ecossistema original.

## 10. Escopo da leitura

*   **Lido:** Motor local Rust completo (`apps/local/src/*` incluindo main, scrape, crawl, fetch, browser, netguard, guard), core nativo compartilhado (`apps/api/native/crates/firecrawl-core/src/*` incluindo crawler, html, parsers, telemetry, types), client SDK Rust (`apps/rust-sdk/src/client.rs`), orquestração de workers Cloud (`apps/api/src/services/worker/*`), engines de scrape Cloud (`apps/api/src/scraper/scrapeURL/*`), prompt injection guard, limitadores de concorrência, LICENSE e README.
*   **Fora do escopo:** Código dos SDKs Python, Java, PHP, Go, C#, Ruby presentes em `examples/`. Aplicativos web frontend. Configurações Docker/Kubernetes detalhadas dentro dos 1306 arquivos de `apps/` não fornecidos na evidência.

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

**O que o zylos já tem na área:**
O zylos possui infraestrutura robusta e superior em vários aspectos. O `zylos-rastreador` (`crates/zylos-rastreador`) já implementa extração de Markdown, BM25, respeito a `robots.txt` e limites de domínio. O `zylos-browser-persistent` (`crates/zylos-browser-persistent/src/lib.rs:145`) gerencia sessões de browser persistentes com isolamento via `BrowserSessionManager`. [corrigido 02/12] O `zylos-search-mcp` fornece busca paralela com deduplicação. O `zylos-agent-shield` e `zylos-egress` lidam com segurança de saída e PII. O `zylos-rag` cuida de chunking e embeddings. As buscas textuais confirmam que o zylos *não* possui strings literais copiadas do Firecrawl (ex: `scrape_url`, `prompt_injection_guard`, `netguard` retornaram SEM OCORRÊNCIAS).

**O que construir (Ideias extraídas sob conformidade AGPL-3.0):**

1.  **Guardião de Rede via Proxy SOCKS5 Loopback (Para 34.1 / 34.23):**
    *   *Como:* Implementar um proxy SOCKS5 em Rust (usando `tokio::net::TcpListener`) que intercepte todas as conexões do browser gerenciado pelo `zylos-browser` (crates/zylos-browser/src/context.rs:59) ou `zylos-browser-persistent` (crates/zylos-browser-persistent/src/lib.rs:145). O proxy deve resolver DNS [corrigido 02/12] e aplicar a política de bloqueio de SSRF/IPs privados *antes* de estabelecer o túnel TCP, descartando comandos UDP.
    *   *Por quê:* O Firecrawl provou que verificar apenas a URL inicial é insuficiente (`apps/local/src/netguard.rs:1-7`). Páginas maliciosas podem redirecionar o browser ou carregar scripts que atacam a rede interna. O zylos precisa dessa garantia de sandbox de rede para o item 34.23 (sandbox persistente).
2.  **Classificador de Prompt Injection Baseado em Regras + LLM (Para 34.6 / NOVO: Portão Anti-Injeção de Leitura):**
    *   *Como:* Criar um módulo no `zylos-rastreador` ou `zylos-agent-shield` que, após extrair o Markdown, passe o texto por um filtro heurístico rápido (busca por comandos imperativos disfarçados, tags XML suspeitas) e, se necessário, envie chunks com sobreposição para um modelo barato (via `zylos-pensar`) pedindo classificação estruturada (JSON Schema).
    *   *Por quê:* Agentes que leem a web estão sujeitos a injeções indiretas. A abordagem de chunking com sobreposição do Firecrawl (`apps/api/src/scraper/scrapeURL/lib/promptInjectionGuard.ts:19-33`) evita que injeções cortadas nas bordas passem despercebidas. Diferente do Firecrawl, o zylos deve implementar fail-closed ou quarentena, não fail-open.
3.  **Extração Defensiva de Documentos OOXML (Para 34.6):**
    *   *Como:* Integrar leitura de DOCX/PDF no `zylos-rastreador` usando orçamentação estrita de bytes e limites de profundidade de árvore XML (max 256) antes de invocar qualquer parser recursivo.
    *   *Por quê:* Prevenir bombas de descompressão e stack overflows ao processar uploads ou links diretos para documentos corporativos, técnica validada no core do Firecrawl (`apps/api/native/crates/firecrawl-core/src/parsers/document.rs:9-15`).
4.  **Benchmark de 50 Páginas (Para 25.1a / 34.6):**
    *   *Como:* Utilizar o motor de rastreamento do `zylos-rastreador` configurado com limite de 50 páginas, comparando a qualidade do Markdown gerado (limpeza de boilerplate) contra a saída do `firecrawl-local` em modo benchmark.
    *   *Por quê:* A rodada propôs incluir o Firecrawl no benchmark de 50 páginas. Como não podemos executar o código deles, o benchmark será funcional: usar o zylos para raspar o mesmo corpus de 50 páginas e comparar métricas de ruído vs sinal.

**Vereditos Finais:**

*   **Item 34.6 (Leitura aprendida de sites):** SÓ IDEIA. Adotar a estratégia de chunking com sobreposição para detecção de anomalias/injeção durante a leitura, e o proxy SOCKS5 para blindagem de rede do browser, implementando ambos do zero em Rust no ecossistema zylos. Benchmark de 50 páginas aprovado para validar a qualidade do `zylos-rastreador`.
*   **Item 34.1 (Risco de comando):** SÓ IDEIA. A arquitetura `GuardProxy` (`apps/local/src/netguard.rs:25`) é a referência exata de como mitigar risco de comandos de rede emitidos por contextos não confiáveis (browser).
*   **Item 34.23 (Sandbox persistente):** SÓ IDEIA. Isolar a rede do browser via proxy loopback interno complementa o isolamento de filesystem já existente no zylos.
*   **Busca/Raspagem Geral:** JÁ COBERTO. O `zylos-rastreador` e `zylos-search-mcp` já fornecem a base de busca e extração.
*   **Agente de Coleta/Interact:** FORA DO ESCOPO. O Firecrawl delega interação complexa para a nuvem ou para o pacote MCP externo via `npx`; o zylos gerencia agentes nativamente via `zylos-agente` e `zylos-swarm-orchestrator`.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 87 |
| Corretas de primeira | 86 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
