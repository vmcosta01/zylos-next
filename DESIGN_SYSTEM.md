Atualizado em 2026-12-01 · base 69c6add; F16 e 13.7 atualizados em 82a7f56

# DESIGN_SYSTEM — Zylos-Next (cockpit Leptos, também usado dentro do app desktop)

Conceito #3 do [manifesto](./docs/CONCEITOS-DESENVOLVIMENTO-IA.md). Este é o contrato visual de **hoje**, tirado do CSS
real. A fonte única de tokens (ADR-008) é
[`apps/zylos-cockpit/styles/design-tokens.css`](./apps/zylos-cockpit/styles/design-tokens.css). O `index.html`
embute, nesta ordem: `design-tokens.css`, `fonts/phosphor.css`, `styles/panels-base.css`, `styles/base.css`. O app
desktop (Tauri v2) carrega o mesmo `dist/` do cockpit (TRACKRECORD 19.A1), então não tem tema próprio. Exceção: a
barra do modo assistido (`apps/zylos-cockpit/barra.html`, §5.7).

**O que mudou desde 2026-11-05.** A versão antiga trazia um tema escuro fixo em hex (`--bg-primary #0A0E1A`,
`--accent-blue #3B82F6`), fonte Inter/JetBrains Mono e componentes `<Button variant>`, `<Card>` e `<Badge>` em Leptos.
**Nada disso existe no código.** O visual atual segue a
[DESIGN_SYSTEM_v2.1](./docs/cockpit-v2-redesign/DESIGN_SYSTEM_v2.1.md) (OKLCH, claro por padrão, Geist, Phosphor), que
é a justificativa de design. A [v2.0](./docs/cockpit-v2-redesign/DESIGN_SYSTEM.md) fica como histórico. Este arquivo
não repete a v2.1: ele lista o que está no CSS e onde o código diverge.

---

## 1. Tabela de tokens (de `design-tokens.css`)

### 1.1 Cores base (OKLCH). Claro é o padrão; escuro vem de `prefers-color-scheme: dark` ou de `[data-theme="dark"]`

| Token | Claro | Escuro | Uso |
|---|---|---|---|
| `--paper` | `oklch(98.6% 0.004 260)` | `oklch(17% 0.012 260)` | Fundo da página |
| `--surface` | `oklch(99.6% 0.002 260)` | `oklch(21% 0.014 260)` | Cartões, painéis |
| `--sunken` | `oklch(96.2% 0.006 260)` | `oklch(14.5% 0.01 260)` | Áreas rebaixadas, hover |
| `--ink` | `oklch(23% 0.02 260)` | `oklch(95% 0.008 260)` | Texto principal; **ação primária é tinta** |
| `--ink-2` | `oklch(44% 0.02 260)` | `oklch(74% 0.015 260)` | Texto secundário |
| `--ink-3` | `oklch(50% 0.02 260)` | `oklch(66% 0.015 260)` | Texto terciário, inativo |
| `--border` | `oklch(90% 0.008 260)` | `oklch(30% 0.015 260)` | Bordas |
| `--border-strong` | `oklch(62% 0.015 260)` | `oklch(55% 0.02 260)` | Bordas de controle |
| `--signal` | `oklch(54% 0.19 38)` | `oklch(72% 0.17 45)` | Destaque quente: **só para o que pede ação humana** |
| `--signal-bg` / `--on-signal` | `oklch(96% 0.03 50)` / `oklch(99% 0.005 50)` | `oklch(26% 0.05 45)` / `oklch(17% 0.012 260)` | Fundo e texto sobre o sinal |
| `--ok` | `oklch(48% 0.13 155)` | `oklch(74% 0.15 155)` | Sucesso |
| `--err` | `oklch(50% 0.2 27)` | `oklch(72% 0.17 25)` | Erro |
| `--outline-image` | `oklch(0 0 0 / 0.1)` | `oklch(1 0 0 / 0.1)` | Contorno de imagem |
| `--vnc-surface`, `--vnc-scrim`, `--vnc-on-scrim`, `--scrim`, `--scrim-strong` | `oklch(12% 0.01 260)` com alfa 0.8, 0.5 e 0.7 (`--vnc-on-scrim` é `oklch(98% …)`) | iguais | Camadas sobre o computador e fundo de modal |

Contrastes declarados no próprio arquivo (WCAG): ink/paper 16,2 · ink-2 7,5 · ink-3 5,8 · signal/paper 5,3 ·
border-strong/paper 3,5. O cálculo está no comentário do CSS e não foi refeito aqui ([VERIFICAR] para o tema escuro).

### 1.2 Aliases semânticos (nomes legados mantidos para não quebrar componentes)

| Token | Valor | Uso |
|---|---|---|
| `--color-bg-primary` / `-secondary` / `-tertiary` | `--paper` / `--surface` / `--sunken` | Fundos |
| `--color-bg-translucent` | `color-mix(in oklch, var(--paper) 78%, transparent)` | Cabeçalho e barra lateral translúcidos |
| `--color-text-primary` / `-secondary` / `-tertiary` | `--ink` / `--ink-2` / `--ink-3` | Texto |
| `--color-border-default` / `-strong` | `--border` / `--border-strong` | Bordas |
| `--color-accent-primary` / `--color-accent-hover` / `--color-on-accent` | `--ink` / `--ink-2` / `--paper` | Ação primária |
| `--color-status-success` / `-warning` / `-error` / `-info` / `-idle` | `--ok` / `--signal` / `--err` / `--ink-2` / `--ink-3` | Estados |
| `--accent-blue` / `--accent-red` | `--ink-2` / `--err` | Aliases legados |

### 1.3 Paletas de dados (hex, fixas nos dois temas)

| Grupo | Tokens | Uso |
|---|---|---|
| Nós da topologia | `--node-agent #3b82f6`, `--node-orchestrator #f59e0b`, `--node-gateway #10b981`, `--node-online #22c55e`, `--node-degraded #eab308`, `--node-offline #ef4444` | Swarm Topology |
| Gráficos | `--chart-1` a `--chart-10` (`#4f8cff` … `#64748b`) | Analytics |
| Pares CRDT | `--peer-1` a `--peer-8` (`#e6194b` … `#d6336c`) | Collab |
| Papéis de agente | `--role-*` | **Não estão definidos:** ver §6, item 1 |

### 1.4 Tipografia

| Token | Valor | Uso |
|---|---|---|
| `--font-family-sans` | `'Geist', ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif` | Texto (Geist auto-hospedada em `/fonts/geist.woff2`, pesos 100 a 900, `font-display: swap`) |
| `--font-family-mono` | `'Geist Mono', ui-monospace, 'Fira Code', 'Consolas', monospace` | Código |
| `--text-xs` … `--text-3xl` | 0.75 · 0.875 · 1 · 1.125 · 1.25 · 1.5 · 1.875 rem | Escala |
| `--leading-tight` / `-normal` / `-relaxed` | 1.25 / 1.5 / 1.75 | Entrelinha |

Ícones: Phosphor em subconjunto (`fonts/phosphor.css`), gerado por `cargo xtask icones` a partir de
`apps/zylos-cockpit/icones/lista.txt` (v2.1 §11).

### 1.5 Espaçamento (grade de 4 px)

| Token | Valor |
|---|---|
| `--space-1` · `-2` · `-3` · `-4` · `-5` | 0.25 · 0.5 · 0.75 · 1 · 1.25 rem |
| `--space-6` · `-8` · `-10` · `-12` · `-16` | 1.5 · 2 · 2.5 · 3 · 4 rem |

### 1.6 Sombras

| Token | Claro | Escuro |
|---|---|---|
| `--shadow-sm` | `0 1px 2px oklch(20% 0.02 260 / 0.08)` | `0 1px 2px oklch(0% 0 0 / 0.3)` |
| `--shadow-md` | `0 4px 6px … / 0.08` | `0 4px 6px … / 0.3` |
| `--shadow-lg` | `0 10px 15px … / 0.1` | `0 10px 15px … / 0.4` |
| `--shadow-xl` | `0 20px 25px … / 0.14` | `0 20px 25px … / 0.5` |
| `--shadow-glow-blue` | `none` (desligado; mantido porque o `:hover` de `.cta-*` o referencia) | igual |

### 1.7 Raios

| Token | Valor |
|---|---|
| `--radius-sm` / `-md` / `-lg` / `-xl` / `-full` | 4px / 8px / 12px / 16px / 9999px |

### 1.8 Breakpoints

| Token | Valor |
|---|---|
| `--bp-sm` / `-md` / `-lg` / `-xl` / `-2xl` | 640 / 768 / 1024 / 1280 / 1536 px |

CSS não aceita `var()` dentro de `@media`. Por isso as media queries usam números fixos: `640px`, `720px`, `767px`, `768px`,
`900px`, `1023px` e `1100px` (`base.css`), mais `768px` (`panels-base.css`). O único uso dos tokens é
`max-width: var(--bp-xl)` (`base.css:268`). No celular, abaixo de `max-width: 767px`, `.header-tabs` some e
aparece `.bottom-tabs` (`base.css:1437`).

### 1.9 Layout, movimento, materiais e camadas

| Token | Valor |
|---|---|
| `--sidebar-width` / `--sidebar-collapsed-width` / `--header-height` / `--context-panel-width` | 240px / 56px / 48px / 320px |
| `--transition-fast` / `-base` / `-slow` | 100 / 200 / 300 ms `ease-out` |
| `--spring-ui-damping` / `-response`, `--spring-gesture-damping` / `-response` | 1.0 / 0.35s, 0.8 / 0.4s (consumidos por `src/spring.rs`) |
| `--blur-header`, `--blur-sidebar`, `--blur-overlay` | `blur(20px) saturate(180%)`, idem, `blur(40px) saturate(180%)` |
| `--z-sidebar` · `header` · `dropdown` · `overlay` · `modal` · `toast` · `command-palette` | 90 · 100 · 200 · 500 · 1000 · 1100 · 1200 |

### 1.10 Tema

`ThemeContext` (`components/theme_toggle.rs`) põe `data-theme` no `<html>`. Um script inline no `index.html` aplica o
tema salvo antes da primeira pintura (v2.1 §11). Sem escolha, vale `prefers-color-scheme`.

---

## 2. Classes base (o que os componentes usam de verdade)

Não há componentes Leptos genéricos de botão, cartão ou selo: os painéis usam estas classes de `base.css`.

| Classe | Definição (resumo) | Onde aparece |
|---|---|---|
| `.btn` / `.btn-primary` | 40px de altura mínima, borda `--color-border-strong`, fundo `--color-bg-secondary`; primário com fundo `--color-accent-primary` | Painéis em geral |
| `.cta-primary` / `.cta-retry` / `.cta-secondary` | Raio `--radius-md`, `--shadow-sm`; hover `brightness(1.1)`; active `scale(0.98)` | Estado vazio do shell, "tentar de novo", cartão de aprovação |
| `.metric-card` / `.agent-card` | Fundo `--color-bg-secondary`, borda, `--shadow-md`; hover em `--color-bg-tertiary` | Barra de métricas, agentes |
| `.skeleton-grid` / `.skeleton-card` | Cartão de 110px com a animação `zpulse` de 1,4 s | **Loading** |
| `.empty-state` | Borda tracejada, `--space-8`, texto `--color-text-secondary` | **Empty** |
| `.error-banner` | Borda `--color-status-error` com 4px à esquerda | **Error** |
| `.toast-*` | Borda e ícone por variante (`success`, `error`, `warning`, `info`) | Toasts |
| `.inline-approval-card` (`.pending`, `.resolving`, `.error`) | Cartão de aprovação | Chat, Inbox, Aprovações |
| `.muted` | Texto secundário | Vazios e erros leves |

## 3. Estados obrigatórios por componente

| Componente | Loading | Empty | Error | Success | Validation | Disabled |
|---|---|---|---|---|---|---|
| Botão (`.btn`, `.cta-*`, `.chat-send-btn`) | **GAP**: não há spinner no botão; o padrão é desabilitar (`ocupado`) | n/a | **GAP** (o erro vai para o texto ao lado) | n/a | n/a | Só `.chat-send-btn:disabled` (opacidade 0.5, `not-allowed`) e `.approval-actions button[disabled]` têm estilo. **GAP:** `.btn:disabled` sem estilo próprio |
| Cartão de aprovação (`hitl_approval_panel.rs`) | `.resolving` enquanto decide | n/a | `.error` + "Falha ao resolver: …" | Sai da lista e vira recibo | **GAP** (motivo opcional) | "Sempre permitir" desabilitado para risco alto, com `title` "Indisponível para risco alto" |
| Área de painel | `.skeleton-card` | `.empty-state` / `<EmptyState>` (`components/empty_state.rs`) | `.error-banner` + `.cta-retry` | Conteúdo | — | — |
| Campo (`.tab-panel input/textarea/select`, `.input`) | n/a | `::placeholder` em `--color-text-tertiary` | **GAP**: nenhum `aria-invalid` nem estilo de erro inline no CSS | n/a | **GAP** | `.chat-textarea:disabled` (opacidade 0.5) |
| Toast (`toast_container.rs`) | n/a | n/a | `toast-error`, **sem** auto-dismiss | `toast-success`, some em 5 s | n/a | n/a |
| Toast aviso / info | — | — | `toast-warning`: manual | `toast-info`: 5 s | — | — |
| Host de painel sob demanda (`extra_host.rs`) | Esqueleto | n/a | Erro + "Tentar novamente" | Painel montado | n/a | n/a |

Matriz de estados por tela: [APP_FLOW.md](./APP_FLOW.md) §3 a §5.

## 4. Regras de uso

1. **Só tokens.** ADR-008 proíbe cor ou valor fixo fora de `design-tokens.css`. Exceções: `barra.html` (página isolada
   sem acesso aos tokens) e as divergências do §6.
2. **O sinal quente é raro.** `--signal` / `--color-status-warning` marca o que pede uma pessoa (aprovação pendente,
   contador do Inbox). A ação primária é tinta (`--ink`), não cor.
3. **Rótulo em todo controle.** `aria-label` em botões só com ícone; ícones `aria-hidden="true"`.
4. **Erro sem stack.** Texto de erro passa por `ui_error::report` (frase curta; o detalhe vai para o console).

## 5. Componentes críticos (como estão)

1. **Cabeçalho translúcido** (`translucent_header.rs`): `--blur-header` e `--color-bg-translucent`; abas Chat, Inbox e
   Activity com `role="tablist"`; contador do Inbox com `aria-label="N pendentes"`.
2. **Barra lateral** (`collapsible_sidebar.rs`): 6 grupos recolhíveis e Rail de Spaces.
3. **Cartão de aprovação:** Recusar (`cta-secondary`), Permitir uma vez (`cta-primary`), Sempre permitir (confirmação
   `role="alertdialog"`). Nível de risco derivado da categoria (`Risk::from_category`, com testes).
4. **Chat:** bolhas `.message.user` / `.message.agent`, `.typing-indicator` (desligado em `prefers-reduced-motion`),
   fontes F22 no fim da resposta.
5. **Computador inline** (`inline_computer.rs`, `vnc_canvas.rs`): camadas `--vnc-*`.
6. **Paleta** (`command_palette.rs`): sem animação (v2.1), `--z-command-palette`.
7. **Barra do modo assistido** (`barra.html`, 19.G2): fundo `#b42318`, texto branco, ponto piscando (parado com
   `prefers-reduced-motion`), `role="status"`. Usa hex próprio porque é uma janela separada do desktop.

## 6. Divergências encontradas no código (corrigir; não estão consertadas)

1. **`--role-*` não estão definidos.** Em `design-tokens.css` a linha `/* ── Agent Role Colors-engineering: #3b82f6;`
   abre um comentário que só fecha em `/* ── Topology Node Colors ── */`. Os 20 tokens `--role-security` …
   `--role-custom` ficam dentro do comentário, e `--role-engineering` nem tem declaração. `agent_avatars.rs` pede
   `--role-*` (22 referências), então essas cores não chegam ao navegador.
2. **Tokens usados que não existem.** Comparando os `var(--…)` usados em `src/`, `styles/` e `index.html` com os
   declarados: `--accent`, `--bg`, `--bg-2`, `--card`, `--color-border`, `--color-error`, `--color-info`,
   `--color-success`, `--color-surface-2`, `--color-warning`, `--foreground`, `--muted`, `--muted-foreground`,
   `--status-error`, `--surface-2`, `--text`, `--text-secondary` (nenhuma declaração `--nome:` em `styles/`, `src/` ou
`index.html`; `--tone` é local e está definido em `.triage-section*`). Exemplos:
   `chat_panel.rs` usa `var(--status-error)` e `var(--text-secondary)`.
3. **Cores fixas em `base.css`** (linhas ~2103 a 2177): fluxos, kanban, orçamento e `.error-text` usam hex de tema escuro
   como fallback (`#15171c`, `#7aa2f7`, `#f7768e` …) de tokens que não existem. No tema claro, a tela de fluxos
   (`.fluxo-tela`) fica com fundo escuro.
4. **Classes sem CSS:** `.alert` e `.alert-error` (usadas em `documentos_panel.rs`) não estão definidas em nenhum
   arquivo de `styles/`.
5. **`.btn:disabled`** não tem estilo (§3).

Isso entra no escopo do F23 (cockpit sem casca, **planejado**). A auditoria de acessibilidade com axe-core é o F23.6.

## 7. Acessibilidade

| Item | Onde | Estado |
|---|---|---|
| Foco visível | `:focus-visible { outline: 2px solid var(--color-accent-primary) }` (`base.css:57`) e variantes por componente | ✓ |
| Movimento reduzido | `@media (prefers-reduced-motion: reduce)` zera animações e transições (`base.css:543`) | ✓ |
| Transparência reduzida | Cabeçalho e barra lateral sem `backdrop-filter` (`base.css:551`) | ✓ |
| Mais contraste | `prefers-contrast: more` reforça borda e texto secundário (`base.css:559`) | ✓ |
| Skip-link, landmarks, `aria-live` | `app.rs`, `translucent_header.rs` | ✓ |
| Lighthouse Accessibility | 100 no celular e no computador (medido em 2026-11-21; [PERFORMANCE_WASM.md](./docs/cockpit-v2-redesign/PERFORMANCE_WASM.md)) | medição manual; não roda no CI |
| Teste automático por aba (axe-core) | F23.6 | **(planejado)** |
| i18n | `src/i18n.rs` pt-BR e en-US; teste de chave faltando é F23.8 | parcial |

## Referências

- [APP_FLOW.md](./APP_FLOW.md) · [TESTING.md](./TESTING.md) · [PRD.md](./PRD.md)
- [docs/cockpit-v2-redesign/DESIGN_SYSTEM_v2.1.md](./docs/cockpit-v2-redesign/DESIGN_SYSTEM_v2.1.md) (justificativa e decisões D1 a D5) · [DESIGN_SYSTEM.md v2.0](./docs/cockpit-v2-redesign/DESIGN_SYSTEM.md) (histórico) · [mockup-v2.1.html](./docs/cockpit-v2-redesign/mockup-v2.1.html)
- Fonte dos tokens: [`apps/zylos-cockpit/styles/design-tokens.css`](./apps/zylos-cockpit/styles/design-tokens.css)
