> Rascunho: gpt-6-astra. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# jcodesmore/ai-website-cloner-template — relatório espectro

## Veredito
O repositório não contém código de clonagem; é um template Next.js vazio cujo valor real reside exclusivamente nos guias em Markdown que instruem um agente externo a reconstruir sites visualmente.

## O que o repositório faz de verdade (lido no código)

1. A página inicial exibe texto estático pedindo para rodar `/clone-website`. (`src/app/page.tsx`, `Home`)
2. A lógica de clonagem existe apenas como prompt de instrução em Markdown, sem função executável. (`.agents/skills/clone-website/SKILL.md`, `clone-website`)
3. Um comando de barra do Claude lê a skill e repassa as URLs fornecidas pelo usuário. (`.claude/commands/clone-website.md`, `clone-website`)
4. O guia de inspeção detalha como extrair CSS, fontes, imagens e estados da página via DOM. (`.agents/skills/clone-website/references/inspection-guide.md`, `Inspect a source page`)
5. Existe um guia secundário focado em páginas geradas pelo Framer e animações complexas. (`.agents/skills/clone-website/references/framer-and-motion.md`, `framer-and-motion.md`)
6. O único componente de interface real é um botão genérico construído com Base UI e `class-variance-authority`. (`src/components/ui/button.tsx`, `Button`)
7. O layout raiz é o boilerplate padrão do Next.js App Router carregando as fontes Geist. (`src/app/layout.tsx`, `RootLayout`)
8. A única utility function é `cn`, que combina classes CSS via `clsx` e `tailwind-merge`. (`src/lib/utils.ts`, `cn`)
9. O arquivo `docker-compose.yml` define serviços de produção e desenvolvimento apenas para empacotar o template Next.js. (`docker-compose.yml`, `app`)
10. O healthcheck do container de produção usa um script Node inline com `fetch` porque a imagem base não possui `curl` ou `wget`. (`docker-compose.yml`, `healthcheck`)
11. O ESLint estende as configurações padrão do Next.js para TypeScript e Core Web Vitals. (`eslint.config.mjs`, `eslintConfig`)
12. Os metadados da página definem o título como "Website Clone" e a descrição como "Pixel-perfect website clone". (`src/app/layout.tsx`, `metadata`)

## Mecanismos que valem para o zylos

**Prompt de extração estruturada (Inspection Guide)**
O que é: Uma lista de verificação rigorosa sobre quais propriedades CSS medir (`getBoundingClientRect()`, computed font, `letterSpacing`, etc.), como baixar assets reais e como mapear estados de interação antes de escrever código.
Onde está no código: `.agents/skills/clone-website/references/inspection-guide.md`
Por que importa para o zylos: O zylos já possui navegador e rastreador, mas este guia serve como roteiro de sistema (system prompt) para direcionar o LLM a coletar evidências visuais precisas em vez de alucinar estilos.

**Fluxo de comparação visual iterativa**
O que é: A instrução de abrir a fonte e a cópia local na mesma viewport, rolagem e estado, corrigindo primeiro geometria, depois tipografia e por fim espaçamento.
Onde está no código: `.agents/skills/clone-website/SKILL.md` (seção 4, `Compare, repair, repeat`)
Por que importa para o zylos: Define uma heurística de correção que pode ser automatizada no zylos usando diffs de screenshots renderizados pelo sandbox.

**Isolamento de rotas e assets por origem**
O que é: A regra de usar pastas separadas (`src/components/sites/<site>/`) e escapar segmentos de URL que conflitam com o framework.
Onde está no código: `.agents/skills/clone-website/SKILL.md` (seção 1, `Map the work`)
Por que importa para o zylos: Previne colisões quando o agente clona múltiplas páginas, algo que o code mode do zylos precisará gerenciar ao gerar arquivos.

## O que já existe no plano do zylos

- **34.6**: Operações de leitura aprendidas para sites sem API no `zylos-rastreador`. Cobre a extração de dados, mas não a reconstrução visual.
- **32.24**: Página como árvore de acessibilidade. Útil para entender a estrutura DOM, mas insuficiente para fidelidade pixel-perfect (CSS/Canvas).
- **F25**: Navegador embutido e crawl. Fornece a infraestrutura de rede e renderização necessária para capturar a página original.
- **F30**: Code mode. Capacidade de gerar programas/arquivos completos em vez de chamar ferramentas passo a passo. Essencial para gerar o código final.
- **F17 / 32.5**: Sandbox. Onde o código gerado será compilado e renderizado para comparação segura.
- **37.12**: Skills completas. O formato de carregamento de skills do zylos pode absorver o Markdown deste repositório diretamente.
- **16.4**: Arquivos por tenant. Garante o isolamento de workspace mencionado no rascunho.
- **14.1 / 14.3**: Governança e egress. Cobrem a verificação de `robots.txt` e bloqueios de rede exigidos para segurança legal.

Nenhum mecanismo proposto no rascunho estava duplicado fora dos itens acima. Todos os conceitos de captura, geração e verificação foram cruzados e confirmados como complementares às fases existentes.

## O que construir no zylos (como e por quê)

O repositório analisado delega todo o trabalho pesado ao modelo de linguagem. Para entregar isso em Rust com segurança, o zylos precisa de um pipeline automatizado que substitua o "agente lendo prompts" por ferramentas determinísticas apoiadas por IA.

**Crate provável:** `zylos-cloner` (módulo dentro de `zylos-ferramentas` ou crate independente).

**Passos técnicos:**
1. **Captura:** Usar o navegador do F25 para carregar a URL alvo. Extrair a árvore de acessibilidade (32.24), fazer dump dos estilos computados via CDP (Chrome DevTools Protocol) e baixar todos os assets (imagens, fontes, SVGs) para o workspace do tenant (16.4).
2. **Geração (Code Mode):** Alimentar o LLM com o dump estruturado e o prompt do `inspection-guide.md` (adaptado). Pedir a geração de componentes Leptos (para o cockpit) ou HTML/Tailwind estático via F30.
3. **Verificação Visual:** Renderizar o código gerado dentro do sandbox (F17/32.5). Tirar screenshots da fonte e da cópia. Usar uma biblioteca Rust de diff de imagens (ex: crate `image` + métrica SSIM) para calcular a divergência em pixels. Se a divergência passar de um limite, injetar o diff de volta no LLM para correção iterativa.

**Segurança, Direitos e Termos de Uso:**
- **Aviso obrigatório:** A ferramenta deve emitir um aviso claro de que a clonagem destina-se exclusivamente a sites de propriedade do usuário ou com permissão explícita.
- **Bloqueio de marcas:** Por padrão, o pipeline deve ofuscar ou remover logotipos e marcas registradas de terceiros detectados nos assets baixados, substituindo-os por placeholders geométricos.
- **Respeito a robôs:** Antes de iniciar, o `zylos-cloner` deve ler o `robots.txt` (via egress/governança 14.3) e abortar se houver proibição expressa de scraping/cópia.
- **Isolamento:** Todo o tráfego de saída e os arquivos gerados devem ficar restritos ao sandbox do tenant (16.4), evitando vazamento de conteúdo protegido por direitos autorais para o sistema hospedeiro.

**Riscos:** Modelos de linguagem frequentemente falham em replicar layouts CSS complexos (Grid/Flexbox aninhados) perfeitamente na primeira tentativa. O loop de verificação visual é caro em tokens e tempo de processamento.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
| F39.98 | P1 | 5 dias | Usuário pede para clonar um site próprio e o zylos baixa assets, gera o código base e abre o preview localmente. | Comando `zylos clonar <url>` gera pasta com HTML/CSS ou componentes no workspace (16.4), validado por build bem-sucedido no sandbox (F17). |
| F39.99 | P1 | 3 dias | O usuário tem garantia de que a cópia não viola marcas de terceiros acidentalmente e sabe que só deve usar em sites próprios. | Ferramenta exibe aviso de termos de uso antes de rodar; pipeline de assets substitui imagens identificadas como logos por placeholders por padrão. |
| F39.100 | P2 | 4 dias | O código gerado é ajustado automaticamente até ficar visualmente idêntico ao original, sem intervenção manual. | Módulo de diff de imagens no sandbox compara renderização da fonte vs cópia; loop automático corrige desvios > 5% de SSIM em até 3 tentativas. |

## Licença e riscos de reaproveitamento

Licença MIT. Não há código executável para copiar, apenas textos em Markdown.
O risco de reaproveitar os textos como prompts é baixo. O maior risco reside na natureza da funcionalidade: clonar sites envolve altíssimo risco legal (violação de direitos autorais, infração de termos de serviço, phishing). O zylos deve implementar travas de governança (14.1, 14.3) rigorosas para impedir que esta ferramenta seja usada contra domínios não autorizados.

## Recomendação
Ignore o código do template (é inútil), extraia os textos do `SKILL.md` e `inspection-guide.md` para usar como prompts de sistema no code mode do zylos (F30), e construa o pipeline de captura e diff visual em Rust.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Item 10: o relatório afirma que a imagem base não possui `curl` ou `wget`, mas o serviço `dev` no mesmo `docker-compose.yml` usa `wget` no healthcheck; a limitação aplica-se apenas à imagem de produção (`Dockerfile` target `runner`).
- Prioridade P1 para F39.98 e F39.99 é exagerada: clonagem visual é um caso de nicho com alto risco legal, não uma funcionalidade central do zylos comparada a MCP, ACP ou code mode genérico (F27/F30). Deveria ser P2 ou P3.
- O esforço de 5 dias para F39.98 subestima a complexidade de extrair estilos computados via CDP e baixar assets completos em Rust; o plano não detalha dependências de crates como `headless_chrome`.
- A métrica "desvios > 5% de SSIM" em F39.100 carece de base técnica: SSIM varia de -1 a 1, e 5% não é um limiar padrão documentado para fidelidade pixel-perfect.
- O relatório ignora que o repositório contém `components.json`, `postcss.config.mjs` e `next.config.ts`, sugerindo configuração de shadcn/ui além do botão isolado mencionado no item 6.
- A recomendação de usar SKILL.md diretamente como prompt de sistema (item 37.12) não avalia se o formato YAML frontmatter + Markdown será compatível com o carregador de skills do zylos sem adaptação.

## Conferência automática das âncoras

10 caminhos citados; todos encontrados na árvore do repositório. 15 símbolos citados; não achados nos arquivos lidos: `robots.txt`.
