# Catálogo — lote extra 04 (clonagem de sites)

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 2 · tempo do lote: 1 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [jcodesmore/ai-website-cloner-template](https://github.com/jcodesmore/ai-website-cloner-template) | analisar a fundo | Template Next.js praticamente vazio (página 'Clone target not yet built') cujo valor é só um prompt de skill em Markdown para clonar sites; não há código real de clonagem, e o zylos já cobre navegador/RAG/rotas no plano. |
| 2 | [mahanaicoach/ai-site-cloner](https://github.com/mahanaicoach/ai-site-cloner) | analisar a fundo | Não é uma biblioteca de clonagem de sites, mas um pipeline real de extração/QA de páginas em Playwright (coleta, cache de respostas em disco, diff de pixel e diff de propriedades computadas) que pode inspirar o navegador/rastreador do zylos; o núcleo 'clone' em si são apenas skills de prompt para outros agentes. |

## Detalhe por repositório

### jcodesmore/ai-website-cloner-template — analisar a fundo

- Código: 49 arquivos, 5 KB; linguagens: tsx 3 arq., mjs 2 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 34.6 (operações de leitura em sites no zylos-rastreador), 32.24 (página como árvore de acessibilidade) e F22/F23 já cobrem leitura e renderização de páginas de forma mais completa

✓ A página inicial é um placeholder que instrui rodar o comando /clone-website para começar, não um clonador — `src/app/page.tsx` · `Home`
✓ A 'capacidade' de clonar sites é só documentação de skill, sem implementação no repositório — `.agents/skills/clone-website/SKILL.md` · `clone-website`
✓ Comando de slash do Claude referenciando a mesma skill, ainda só como prompt — `.claude/commands/clone-website.md` · `clone-website`
✓ Único componente real é um Button genérico de UI (Base UI + cva), nada relacionado a clonagem — `src/components/ui/button.tsx` · `Button`
✓ Layout raiz é boilerplate padrão do Next.js com fontes Geist — `src/app/layout.tsx` · `RootLayout`
✓ Utilitário único de lib é o cn de classes Tailwind — `src/lib/utils.ts` · `cn`
✗ Guida de inspeção é referência em Markdown para o agente ler páginas-alvo, não código executável — `.agents/skills/clone-website/references/inspection-guide.md` · `inspection-guide`
✗ Docker/compose e CI apenas empacotam o template Next.js, sem lógica de clonagem — `docker-compose.yml` · `docker-compose`

### mahanaicoach/ai-site-cloner — analisar a fundo

- Código: 100 arquivos, 36 KB; linguagens: mjs 23 arq., tsx 4 arq., ts 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As técnicas de QA visual (diff de propriedades computadas alinhado por árvore, settle por condição, freeze de animações, cache de respostas em disco com TTL) seriam úteis para o zylos-rastreador (34.6) e para o navegador do desktop com captura de fluxo (35.9). As skills de prompt em si não servem: o zylos já tem seu próprio sistema de skills. Tudo é JavaScript/Node, exigiria reescrever em Rust.
- Já no plano: Parcialmente: 34.6 (operações de leitura de sites sem API no zylos-rastreador) e 35.9 (rotina por demonstração gravando fluxo no navegador); o diff de QA visual em si não é coberto

✓ Pipeline de extração de sites roda Playwright/Chromium em três viewports fixos (phone/ipad/pc) com um navegador compartilhado por processo para reduzir custo de launch — `scripts/lib.mjs` · `forEachViewport`
✓ Camada de cache de respostas HTTP (memória → disco → rede) com TTL, limite de tamanho e gravação atômica tmp+rename para extração determinística — `scripts/lib.mjs` · `enableResponseCache`
✓ Espera por estabilidade de layout por condição (scrollHeight estável por quietMs) em vez de sleep fixo, e instrumenta IntersectionObserver para detectar lazy-loading — `scripts/lib.mjs` · `settleLayout`
✓ Congela a página para determinismo antes de coletar valores computados — `scripts/compare.mjs` · `freezePage`
✓ Diff de propriedades computadas entre original e clone, alinhando as duas árvores DOM e ordenando diferenças por impacto visual (geometria > tipografia > cor), com filtro de ruído subpixel — `scripts/compare.mjs` · `diffTrees`
✓ Extração estruturada de seções da página por coletores que percorrem o DOM — `scripts/extract/collectors.mjs` · `walkSections`
✓ Skill de clonagem distribuída como prompt para múltiplos agentes de CLI (Claude, Codex, Gemini, Cursor etc.) sincronizada por script, não é código executável de clonagem — `scripts/sync-skills.mjs` · `sync-skills`
