## only-cli/oc (4d645bc, JavaScript/Node 20+, MIT)
**O que é:** CLI que transforma sites em interface de terminal compacta para agentes: `oc open <url>` devolve uma visão destilada com links numerados (~500 tokens) em vez de HTML.
**Como funciona:**
- `src/fetch.js`: HTTP imitando Chrome/Firefox, redirecionamentos checados contra SSRF, feeds Atom do Reddit no lugar de páginas com login.
- `src/distill.js` + `src/render.js`: HTML vira blocos numerados, conteúdo principal primeiro, orçamento de tokens cortando em fim de frase; "imprime inteiro se for até ~4x o alvo" para evitar segunda chamada.
- `src/sites.js` + `clis/*.json` + `src/sphinx.js`, `nodedocs.js`, `mkdocs.js`: atalhos por site e busca local em índices estáticos de documentação, com cache diário.
**Ideias novas para o zylos:**
- Busca em índices estáticos de docs (Sphinx/RDoc/MkDocs) com cache diário — estende 39.18/44.1.
- Veredito "página ilegível" por evidência (pouco texto vs HTML grande) — estende 34.6.
- Navegação por links numerados com orçamento de tokens — estende 25.2/44.8.
**Veredito:** garimpar.
