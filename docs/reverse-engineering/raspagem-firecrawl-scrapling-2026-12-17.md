# Firecrawl x Browser Use x Scrapling (x agent-browser da Vercel) — pelo código, 2026-12-17

Código baixado do GitHub em 17/12 (último commit de cada um entre 13 e 17/12). Leitura feita pela GhostCLI (GPTAstra), revisão do rascunho pelo Opus (GhostCLI); licenças e variáveis do MCP conferidas direto nos arquivos LICENSE e no código.

## São ferramentas de tipos diferentes
| | Firecrawl | Browser Use | Scrapling | agent-browser (Vercel) |
|---|---|---|---|---|
| O que é | API de raspagem: URL → markdown, busca, crawl, extração com LLM | Agente que dirige o navegador (o LLM escreve Python que fala CDP) | Biblioteca local de raspagem com anti-bloqueio + servidor MCP | CLI em Rust que dá ao agente o navegador (CDP e WebDriver BiDi) |
| Licença | AGPL-3.0 | MIT | BSD-3 | Apache-2.0 |
| Roda onde | MCP só repassa para a API (nuvem api.firecrawl.dev ou FIRECRAWL_API_URL própria) | Padrão: navegador e modelo na nuvem deles (BROWSER_USE_API_KEY); dá para usar local | 100% local, nenhum serviço pago no código | 100% local |
| Anti-bloqueio | Na nuvem, motor fechado "fire-engine" (chrome-cdp, proxies). Auto-hospedado só tem fetch + Playwright + proxy simples, sem stealth nem captcha (engines: document, fetch, pdf, playwright, wikipedia) | Captcha e proxy só no navegador da nuvem deles | Impersonação TLS real (curl_cffi), Chromium furtivo (Patchright), tenta resolver o desafio Cloudflare (até 3 tentativas, sem garantia), rotação de proxy, opções (desligadas por padrão) de bloquear WebRTC e embaralhar canvas | Não é o foco |
| Markdown p/ LLM | Sim (forte), PDF/DOCX, screenshot, JSON por schema | Não (é agente) | Sim (text/html/markdown/snapshot), busca dentro do snapshot ±3 linhas, paginação | Snapshot de acessibilidade com refs e1… |
| Busca na web | Sim (search) | Sim (simples) | Não | Não |
| Custo | Sem chave: scrape e search grátis com limite por IP; resto pede chave/créditos | Uma chamada de LLM por passo + navegador/proxy da nuvem cobrados | Grátis (só máquina) | Grátis |

## Resposta curta
Não dá para dizer "pior": fazem coisas diferentes.
- Para ler páginas comuns e buscar: Firecrawl é o mais prático e dá o melhor markdown. Ponto fraco: tudo passa pela nuvem deles (URLs e conteúdos vão para terceiros) e o anti-bloqueio forte é fechado/pago.
- Para sites que bloqueiam robôs (Cloudflare etc.): Scrapling é melhor e é local e grátis.
- Para clicar, logar, preencher: Browser Use ou agent-browser. Browser Use é caro em tokens e puxa para a nuvem deles; agent-browser é local, em Rust.
- "Browser Use" não é da Vercel; o da Vercel é o agent-browser.

## Para o Claude do PC (MCP)
Manter o Firecrawl para busca + leitura rápida; somar o servidor MCP do Scrapling para sites protegidos (exige Python e baixar o Chromium). Browser Use dispensável: o Claude já tem navegador embutido / Claude in Chrome.

## Para o zylos (o que tem, pelo código)
- web.ler: reqwest, anti-SSRF, robots, 5 MB, markdown próprio. Não renderiza JS, não lê PDF.
- web.buscar: SearXNG (padrão), Brave, Tavily, Exa em paralelo com dedup.
- web.rastrear: robots, sitemap, BFS/DFS/melhor-primeiro (BM25), retomada, até 5000 págs, extração com LLM por JSON Schema ou seletores.
- navegador.*: CDP próprio em Rust, árvore de acessibilidade com refs (mesma ideia do agent-browser), perfis persistentes, takeover com aprovação.
- Anti-bloqueio: nenhum (UA "zylos/x.y", sem impersonação TLS, stealth ou proxy).

### O que deveria ter (ideias, em Rust)
1. Cascata no web.ler: reqwest → se `precisa_js` → o navegador CDP próprio (ideia do Firecrawl). 
2. PDF/DOCX no web.ler.
3. Modo "furtivo" opcional: cliente HTTP com impersonação de navegador (crate wreq, Rust), flags de stealth no Chromium, rotação de proxy, detecção de desafio Cloudflare (ideias do Scrapling, BSD).
4. Seletores que se re-encontram quando o site muda (adaptive do Scrapling, guardado em SQLite).
5. Saída econômica no MCP: buscar dentro do retrato ±3 linhas, paginação com cursor (Scrapling).
Firecrawl é AGPL: só ideias, nada de código.
