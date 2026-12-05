# HANDOFF F23 — Cockpit sem casca

> **Status:** 9 de 9 tarefas ✅ no [#88](https://github.com/vmcosta01/zylos-next/pull/88) (mesclado). Auditorias
> isoladas [f23-audit.md](../../evals/audits/f23-audit.md) e [f23-audit-v2.md](../../evals/audits/f23-audit-v2.md).

**Data:** 2026-12-03 · **Plano:** [PLANO-100, F23](../PLANO-100.md) · **Registro:** [TRACKRECORD.md](../TRACKRECORD.md)

## 1. Contexto Aprovado

- **23.1:** inventário das abas pelo teste de navegador (`--inventario`) em [cockpit-abas.md](../cockpit-abas.md).
- **23.2:** Personalidades (`/personalities`, registro em disco) e Skills instaladas (`/skills/instaladas`)
  reais; o painel de benchmark falso saiu.
- **23.3:** 7 áreas (Conversar, Agentes, Trabalho, Conhecimento, Qualidade, Governança, Sistema); 6 abas
  experimentais só no "Modo avançado".
- **23.4:** crate `zylos-cockpit-navegador` (WebDriver no chromedriver) abre cada aba contra o gateway real e
  falha com erro de console ou requisição 4xx/5xx; job `navegador` no CI.
- **23.5:** Metas, Tarefas e DAG do Swarm com dados reais; laços de consulta param ao fechar a aba.
- **23.6:** axe-core (WCAG 2.1 A/AA) em cada aba; jornada de aprovação só pelo teclado.
- **23.7:** tempo até interativo com CPU 4x mais lenta e rede de 20 Mbit/s; limite de 3 s.
- **23.8:** i18n por `t!`/`tf!` (esquecer o inglês não compila), cerca de 1.100 textos.
- **23.9:** rastro visual em cascata com bifurcar e comparar execuções.

## 2. Artefatos Gerados

`apps/zylos-cockpit/navegador/`, `docs/cockpit-abas.md`, `components/{rastro_visual,vivo}.rs`, painéis reescritos
de Personalidades, Skills, Metas e Tarefas; testes `personalities_api`, `goals_api`, `rastro_visual`.

## 3. Pendências

- Abertura fria fica entre 1,3 e 1,5 s; com limite de 1 s a linha `abertura` falha. O teto aceito hoje é 3 s.
- Esta fase já teve auditoria dupla isolada; ficou fora da auditoria de 2026-12-03.

## 4. Como continuar

Aba nova precisa passar no `zylos-cockpit-navegador` (console limpo, rotas 2xx, axe) e usar `t!` em todo texto.
