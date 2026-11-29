# Task Board — Zylos-Next

Fonte de verdade: [docs/PLANO.md](docs/PLANO.md). Atualize este quadro ao fim de cada PR.

## Em andamento
- Publicar a tag `v1.0.0` (o workflow `release.yml` gera binários, instalador do Windows,
  imagem Docker e pacote Helm a partir dela).

## Próximas (fora da 1.0, ver "Ficou para depois" no [CHANGELOG](CHANGELOG.md))
- Renderização no servidor (SSR) do cockpit.
- iOS nos testes de app móvel.
- Clientes nativos de Discord, WhatsApp e Feishu (hoje pelo webhook genérico).
- Otimizador de prompt e minerador de skills sobre os rastros.
- Sessões com login no rastreador de sites.
- E2E noturno contra provedores reais (hoje as jornadas usam um provedor roteirizado).
- Encurtar o prompt de sistema e os esquemas de ferramenta (o Zylos manda mais tokens que o
  LangGraph por tarefa, ver [docs/benchmarks](docs/benchmarks/README.md)).

## Concluídas
- **F0 a F12** do [plano](docs/PLANO.md): ver o [CHANGELOG](CHANGELOG.md), versão 1.0.0.
- Fases 0 a 7C da numeração antiga: ver `docs/historico/`.
