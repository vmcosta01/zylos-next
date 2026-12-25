### 2026-12-25 — F87 (plano): extensão do zylos no Chrome e no Edge

- ✅ 7 extensões abertas lidas no código e regras atuais do Chrome e do Edge conferidas na documentação; teste em Chromium 159 com extensão descartável.
- ✅ Proposta escrita por Opus 5.6 e revisada por Fable 5.2 via GhostCLI, a partir de uma versão resumida; critérios, travas e prazos corrigidos.
- ✅ Texto final do plano revisado por Fable 5.2 via GhostCLI: somas conferidas; dois aceites completados (87.3 e 87.5); os demais apontamentos já estavam nas regras da fase ou não eram defeito.
- 32.14 (cookies importados) segue no plano ao lado da F87, com a pessoa escolhendo os sites (decisão do Victor em 2026-12-25).
- Aprovada pelo Victor em 2026-12-25 (9 itens, as duas etapas e a exceção do JavaScript). Plano em `docs/PLANO-100.md` (F87).

**Para a fila de merge:** no título do TRACKRECORD, F13 a F87; no resumo e no total, mais 9 tarefas não começadas. Na regra 7, "Tudo em Rust", acrescentar à exceção (b): "e a que o navegador exige para iniciar a extensão da F87: até 150 linhas escritas à mão, mais o arquivo de ligação gerado". Na tabela de fases, depois da F86:

| Fase | Tarefas | ✅ | 🟡 | ⬜ | Status | PR |
|---|---|---|---|---|---|---|
| F87 Extensão no navegador | 9 | 0 | 0 | 9 | ⬜ | (plano) |

Seção nova, depois da F86, com o título "F87 — Extensão no navegador":

Aprovada pelo Victor em 2026-12-25 (9 itens). Plano: `docs/PLANO-100.md`, seção F87. Análise: `docs/reverse-engineering/extensao-navegador-2026-12-25.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 87.1 | Ligação segura. Programa pequeno em Rust entre a extensão e o zylos, pelo canal… | ⬜ | — | — | — |
| 87.2 | Painel ao lado da página. A mesma conversa do zylos, com os mesmos bots e proje… | ⬜ | — | — | — |
| 87.3 | Ler a aba com permissão. Lista de sites, bloqueados de fábrica, retirada de cam… | ⬜ | — | — | — |
| 87.4 | Perguntar e comparar. Página, trecho selecionado ou até 5 abas escolhidas pela … | ⬜ | — | — | — |
| 87.5 | Guardar no projeto. Página, trecho ou PDF, com origem, data e impressão digital… | ⬜ | — | — | — |
| 87.6 | Ataques de leitura e manual. Páginas armadilhadas, instalação, atualização, rem… | ⬜ | — | — | — |
| 87.7 | Preencher com conferência. Lista do que muda, sim da pessoa, preenchimento, rel… | ⬜ | — | — | — |
| 87.8 | Clicar passo a passo. Navega e clica no que a pessoa liberou, e pede o sim da p… | ⬜ | — | — | — |
| 87.9 | Ataques de ação. Aprovação forjada, página que muda depois do sim, botão disfar… | ⬜ | — | — | — |
