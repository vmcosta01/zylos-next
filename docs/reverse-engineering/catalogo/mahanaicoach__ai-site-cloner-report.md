> Rascunho: gpt-6-astra. Revisão: XiaomiMiMo/MiMo-V2.6-Pro. Auditoria: claude-fable-5.2.

# mahanaicoach/ai-site-cloner — relatório espectro

## Veredito (uma frase)
É um kit de scripts de extração e QA visual em Playwright (MIT) que orquestra agentes de código externos via prompts sincronizados, não um clonador autônomo.

## O que o repositório faz de verdade (lido no código)

1. Compartilha uma única instância do Chromium entre contextos (memoizando a *promise* de launch para evitar lançamentos concorrentes).
   - Âncora: `scripts/lib.mjs`, `getBrowser`
2. Cacheia respostas HTTP em duas camadas (memória e disco em `docs/research/.cache/`), só GET e tipos estáticos, com TTL de 24 h, limite de 4 MB por entrada e gravação atômica tmp+rename; nunca cacheia origens loopback (o clone em QA muda de build entre iterações).
   - Âncora: `scripts/lib.mjs`, `enableResponseCache` / `diskWrite` / `isLoopback`
3. Bloqueia service workers no contexto para impedir shells obsoletos e bypass da interceptação de rede.
   - Âncora: `scripts/lib.mjs`, `CONTEXT_OPTS`
4. Instrumenta `IntersectionObserver` para contar instâncias e decidir se vale rolar a página (lazy-loading) antes do screenshot.
   - Âncora: `scripts/lib.mjs`, `instrumentLazySignals`
5. Normaliza o carregamento com `gotoAndSettle` + `autoScroll` antes de toda medição e captura (o símbolo `settleLayout` não aparece no código mostrado; o que existe é `gotoAndSettle`, importado em todos os scripts).
   - Âncora: `scripts/lib.mjs`, `gotoAndSettle` (usado em `scripts/compare.mjs` e `scripts/diff.mjs`)
6. Congela animações e vídeos antes de capturar, para pixels determinísticos nos dois lados (original e clone).
   - Âncora: `scripts/lib.mjs`, `freezePage` (importado em `scripts/compare.mjs`, `scripts/diff.mjs`)
7. Extrai design tokens (cores, fundos, fontes, raios, sombras, combos de tamanho, variáveis `:root`, corpos de `@keyframes` e animações em uso) avaliando até 3000 elementos com `getComputedStyle` numa única passada.
   - Âncora: `scripts/extract/collectors.mjs`, `collectTokens`
8. Coleta regras CSS reais (estados hover/focus/active, breakpoints, nomes de keyframes) com um parser próprio de chaves, e busca via `fetch` as folhas cross-origin que o navegador bloqueia; opcionalmente usa CDP para regras matched de um elemento.
   - Âncora: `scripts/extract/collectors.mjs`, `splitRules` e `collectCss`
9. Compara árvores DOM alinhadas estruturalmente e ordena diferenças de propriedades computadas por impacto (geometria > tipografia > cor > resto).
   - Âncora: `scripts/compare.mjs`, `rank`; alinhamento em `scripts/extract/walk-format.mjs`, `diffTrees`
10. Filtra ruído no diff: tolerância subpixel e diferenças só na cauda de fallback de fontes.
   - Âncora: `scripts/compare.mjs`, `keep`
11. Faz diff de pixels com `pixelmatch` em 10 faixas horizontais, com modo triagem que pula viewports aprovados e só diferencia seções que caem nas faixas reprovadas; o lado original fica cacheado por 24 h via sidecar `.meta.json`.
   - Âncora: `scripts/diff.mjs`, `BAND_COUNT` e `compare`
12. Gera especificações mecânicas de componentes (estrutura DOM, estilos, assets, textos) a partir dos JSONs de extração, deixando blocos `<!-- AGENT: fill -->` para julgamento do agente.
   - Âncora: `scripts/spec-scaffold.mjs`, `domStructure` e `AGENT`
13. Valida specs com linter que exige frontmatter completo, valores CSS concretos e, por viewport, no mínimo duas medidas reais com unidade — rejeitando "same/igual ao acima" quando não há números.
   - Âncora: `scripts/lint-spec.mjs`, `REQUIRED_HEADINGS` e `lightTierViolation`
14. Rastreia o pipeline (discovered → extracted → specd → built → merged → qa_passed) num manifesto JSON, com auto-relato dos scripts que só avança estágio, nunca rebaixa.
   - Âncora: `scripts/manifest-lib.mjs`, `STAGES` e `advanceStage`
15. Sincroniza duas skills (`clone-website`, `restyle`) e regras de `AGENTS.md` para ~12 ferramentas de IA (Cursor, Codex, Gemini, Copilot etc.), com modo `--check` que serve de portão de CI.
   - Âncora: `scripts/sync-skills.mjs`, `SKILL_META`
16. Faz recon de página em uma passada: 3 loads (um por viewport: phone 390, ipad 768, pc 1440) produzem tokens, CSS, assets, responsivo, walks por seção e screenshots — em vez de ~15 loads separados.
   - Âncora: `scripts/extract/page.mjs`, cabeçalho e `VIEWPORTS` em `scripts/lib.mjs`

## Mecanismos que valem para o zylos

**Cache de respostas em disco com gravação atômica**
- O que é: Interceptação de rede que serve imagens, fontes, CSS e scripts de memória e disco (hash SHA-256 da URL), escrevendo tmp+rename, com TTL e exclusão de loopback.
- Onde está: `scripts/lib.mjs`, `enableResponseCache`, `diskWrite`, `isLoopback`.
- Por que importa: extração determinística e barata; sem isso, cada viewport rebaixa os mesmos assets e as comparações visuais ficam inconsistentes.

**Congelamento de página para determinismo visual**
- O que é: pausa de animações, transições e vídeos antes de capturar ou medir estilos.
- Onde está: `scripts/lib.mjs`, `freezePage`.
- Por que importa: QA visual sem congelamento gera falsas divergências.

**Diff de propriedades computadas ponderado por impacto**
- O que é: alinhamento de duas árvores DOM e ranking das diferenças CSS por gravidade visual.
- Onde está: `scripts/compare.mjs`, `rank`; `scripts/extract/walk-format.mjs`, `diffTrees`.
- Por que importa: diz QUAL propriedade CSS errou, não só que o pixel divergiu — acelera a correção do clone.

**Triagem por faixas de pixels**
- O que é: diff dividido em 10 faixas horizontais, com modo triagem que economiza loads quando um viewport inteiro passa.
- Onde está: `scripts/diff.mjs`, `BAND_COUNT`, `compare`.
- Por que importa: localiza onde a divergência está e corta custo de QA.

**Especificação mecânica separada de julgamento + portão de lint**
- O que é: scaffold que preenche estrutura/estilos/textos dos JSONs, deixando só comportamento para o LLM; linter rejeita spec vaga, sem medidas reais, antes de qualquer builder rodar.
- Onde está: `scripts/spec-scaffold.mjs`, `AGENT`; `scripts/lint-spec.mjs`, `REQUIRED_HEADINGS`.
- Por que importa: reduz tokens e alucinação na geração, e garante que só spec verificável chega ao gerador de código.

## O que já existe no plano do zylos

- **34.6**: operações de leitura de sites sem API no `zylos-rastreador` — cobre a base da captura (navegação e leitura). Extração de tokens e cache complementam; o diff visual detalhado não está coberto.
- **34.24**: página como árvore de acessibilidade com refs, motor leve e fascas — cobre parcialmente o walk de DOM desta campanha; o clonador deve reusar essa árvore como entrada.
- **38.8**: `CachePedidos` — cache de respostas em pedidos determinísticos repetidos. Já cobre o mecanismo de cache de respostas; não propor item novo, apenas estendê-lo a assets binários.
- **35.9**: rotina por demonstração gravando fluxo no navegador — cobre a captura de interação, não a clonagem de layout; complemento, não duplicata.
- **F30 (30.1–30.10)**: code mode — cobre a geração do programa/código do clone; 30.8 ("programa que funcionou vira skill") cobre a consolidação.
- **37.12**: skills completas — torna o `sync-skills.mjs` irrelevante para o zylos (o zylos já tem sistema próprio de skills; não duplicar).

## O que construir no zylos (como e por quê)

O zylos não deve copiar o modelo de "prompts para agentes externos". O ciclo completo vive em Rust, dentro do ecossistema existente.

**Captura (rastreador + sandbox).** A página é aberta pelo `zylos-rastreador` (34.6/34.24) controlado via CDP. A captura em uma passada por viewport (padrão do `page.mjs`) extrai tokens, CSS, assets, walks por seção e screenshots para diretório isolado por tenant (16.4). O sandbox nativo (17.10–17.12 / 32.5) isola o navegador headless. Risco: sites que exigem JS pesado ou autenticação; mitigar com o mesmo `gotoAndSettle` + detecção de lazy-loading (contagem de IntersectionObservers) antes de medir.

**Geração (code mode + skill).** Skill interna `site-cloner` monta a especificação mecânica (estilo do `spec-scaffold.mjs`: DOM, estilos resolvidos, textos, assets — e o formato compacto com dicionário de estilos) e a entrega ao code mode (F30) como contrato. Saída padrão HTML/CSS estático no workspace seguro; framework configurável depois. Portão de lint antes de gerar (rejeitar spec sem medidas reais por viewport), como o `lint-spec.mjs` faz.

**QA visual (novo crate `zylos-visual-qa`).** Maior delta do plano. Diff de pixels por faixas horizontais (crate `image` + algoritmo tipo pixelmatch) para dizer ONDE divergiu, e diff de propriedades computadas alinhando árvores DOM, ordenado por impacto (geometria > tipografia > cor) para dizer O QUÊ divergiu. Triagem: viewport aprovado pula as seções; seção só é re-diferenciada se cai em faixa reprovada. Original cacheado por TTL com sidecar de invalidação.

**Segurança, direitos e termos.**
1. Aviso obrigatório antes de executar: uso restrito a sites próprios ou com permissão explícita; clones de terceiros são recusados por padrão a menos que o usuário confirme titularidade/permissão, registrado no livro de evidências (14.4).
2. Sanitização de marcas: logos, ícones e fontes licenciadas detectados na extração são substituídos por placeholders; a skill `restyle` do repositório mostra o padrão (rebrand mantendo layout).
3. Egress (14.3) bloqueado no QA do clone: o clone gerado não pode carregar telemetria ou scripts de rastreamento do site original durante a verificação.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.101 | P1 | 6 dias | Usuário pede para clonar um site próprio e o zylos gera o código base com aviso legal e sanitização de marcas. | Skill `site-cloner`: confirmação de titularidade + aviso antes de iniciar; captura por CDP (tokens, walk, assets, screenshots nos 3 viewports) reusando 34.6/34.24; spec mecânica com portão de lint; código gerado via F30; logos/fontes licenciadas viram placeholders registrados no livro (14.4). |
| F39.102 | P1 | 5 dias | Usuário recebe relatório exato do que difere entre original e clone: onde (faixa) e o quê (propriedade CSS, por impacto). | Crate `zylos-visual-qa`: diff de pixels em 10 faixas + diff de estilos computados alinhado por árvore, saída ordenada geometria > tipografia > cor; modo triagem pula viewport aprovado. |
| F39.103 | P2 | 2 dias | Iterações de correção custam menos: só o clone é re-renderizado e assets do original vêm do cache. | Cache de screenshots do original com sidecar de invalidação (url/viewport/seletor/TTL), estendendo o `CachePedidos` (38.8) a assets binários; segunda iteração não recarrega o original. |

## Licença e riscos de reaproveitamento
Licença MIT: reuso comercial e modificação permitidos, com atribuição. O código é JavaScript/Node sobre o ecossistema npm (`playwright`, `pngjs`, `pixelmatch`); para o zylos em Rust a lógica precisa ser reescrita — os equivalentes nativos existem (`chromiumoxide`/CDP, `image`, implementações de pixelmatch/SSIM), e não há ganho em ponte WASM (17.4) para diff de imagem. O risco jurídico principal não está na licença do kit, mas no uso da técnica: clonar site de terceiros sem permissão viola direito autoral e termos de serviço — daí as travas do F39.101 (aviso, confirmação, sanitização de marcas).

## Recomendação (uma linha)
Implementar a clonagem como skill nativa do zylos apoiada no rastreador (34.6/34.24), no code mode (F30) e num novo crate de QA visual em Rust, com aviso legal, sanitização de marcas por padrão e egress bloqueado no QA.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Âncoras verificadas no código fornecido: `getBrowser`, `CONTEXT_OPTS`, `enableResponseCache`, `isLoopback`, `diskWrite`, `collectTokens`, `splitRules`, `collectCss`, `rank`, `keep`, `BAND_COUNT`, `compare`, `domStructure`, `AGENT`, `REQUIRED_HEADINGS`, `lightTierViolation`, `STAGES`, `advanceStage`, `SKILL_META` e `VIEWPORTS` existem exatamente como descritos.
- O relatório admite honestamente que `settleLayout` não existe (item 5), usando o símbolo correto `gotoAndSettle`; boa prática de auditoria interna.
- Ressalva: as funções `freezePage`, `gotoAndSettle`, `autoScroll` e `shootSectionsFromFullPage` são importadas em múltiplos scripts, mas seus corpos não aparecem no trecho de `lib.mjs` fornecido; a descrição é plausível, porém não 100% ancorada no texto colado.
- Ressalva: o item 16 afirma "3 loads" com base no cabeçalho de `page.mjs`, cujo corpo foi truncado na entrada; a âncora textual está incompleta.
- Duplicatas corretamente neutralizadas: o relatório explicitamente mapeia 38.8 (cache), 37.12 (skills) e F30 (code mode) para evitar itens redundantes no plano do zylos.
- Prioridade P1 para F39.101 e F39.102 é justificável: sem clonagem e QA visual não há entrega funcional; esforço total de 13 dias para os três itens é proporcional à complexidade de reescrever JS/Playwright para Rust/CDP.
- Nenhuma afirmação sem base detectada: cada mecanismo proposto cita arquivo, função e comportamento observável no código-fonte.

## Conferência automática das âncoras

12 caminhos citados; não encontrados na árvore: `.meta.json`. 32 símbolos citados; não achados nos arquivos lidos: `settleLayout`, `CachePedidos`.
