# Task Board — Zylos-Next

Fonte de verdade: [docs/PLANO.md](docs/PLANO.md). Atualize este quadro ao fim de cada PR.

## Em andamento
- **F0 Higiene e fundação**: README verdadeiro, histórico arquivado, simulados marcados, aprovação única, CI estrito.

## Próximas (ordem do caminho crítico)
- **F1** Laço de agente com chamada de ferramentas (`zylos-pensar` conversa + `zylos-agente` + `/api/v1/execucoes`)
- **F2** Ferramentas reais (`zylos-ferramentas`: web, busca, arquivos, código, MCP, integrações)
- **F3** Agente ao vivo no cockpit (AG-UI)
- **F4** Execução durável (checkpoint, pausa, retomada)
- **F5** Rastro, custo e avaliação

## Depois do F4 (podem correr em paralelo)
- F6 Planejador e subagentes · F7 Crawler · F8 Editor de fluxos · F9 Empresa de agentes · F10 Memória com embeddings · F11 Extensões · F12 Release v1.0

## Pendências antigas, encaixadas no plano
- E2E, benchmark, release notes e tag v1.0.0 → F12 (a tag só depois do F4)
- Sprint 6.2 do cockpit: streaming → F3; SSR, PWA e i18n → F12

## Concluídas (histórico)
- Fases 0 a 7C da numeração antiga: ver `docs/historico/`.
