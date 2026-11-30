# Estado do zylos

Gerado de [`estado.toml`](estado.toml) por `cargo test -p zylos-exemplos --test estado`. Não edite à mão.

| Área | Estado | Observação | Próximo passo |
|---|---|---|---|
| Laço do agente | 🟢 estável | Ferramentas, limites de passos/tempo/custo, aprovação, plano, subagentes, compactação, modelo reserva | — |
| Execução durável | 🟢 estável | Checkpoint em SQLite a cada passo; testes de caos com kill -9 em 5 pontos sem efeito repetido | — |
| Ao vivo (AG-UI) | 🟡 beta | SSE com todos os tipos de evento; nunca testado com o cliente CopilotKit oficial | F25 do [plano](PLANO-100.md) |
| Ferramentas nativas | 🟢 estável | Arquivos, web, navegador, git/PR, memória, documentos, gráficos, Android | — |
| Execução de código | 🟡 beta | Só com Docker; sem Docker (Windows comum) não executa código | F17 do [plano](PLANO-100.md) |
| MCP | 🟡 beta | Cliente stdio e HTTP completo; servidor só por HTTP e só com ferramentas sem aprovação | F27 do [plano](PLANO-100.md) |
| Governança (egress e livro de evidências) | 🟠 experimental | Os crates existem, mas o laço do agente não passa pelo egress e o livro fica em memória | F14 do [plano](PLANO-100.md) |
| Aprovação | 🟡 beta | Funciona no cockpit, na CLI e no Telegram; três tipos de pedido diferentes no código | F15 do [plano](PLANO-100.md) |
| Vários usuários (tenants) | 🟠 experimental | Login por JWT existe, mas execuções não são isoladas por tenant | F16 do [plano](PLANO-100.md) |
| Rastro, custo e avaliação | 🟡 beta | Spans GenAI, OTLP, custos, datasets e A/B; sem otimizador de prompt | F25 do [plano](PLANO-100.md) |
| Rastreador de sites | 🟡 beta | BFS/DFS, robots, sitemap, cache; sem login, sem XPath; benchmark em corpus sintético | F25 do [plano](PLANO-100.md) |
| Documentos (RAG) | 🟡 beta | Busca híbrida; embeddings locais são por trigramas, não semânticos | F22 do [plano](PLANO-100.md) |
| Fluxos visuais | 🟢 estável | Editor, versões, webhook, agenda, importação do langflow | — |
| Empresa de bots | 🟡 beta | Organograma, metas, orçamento, 31 personas | F25 do [plano](PLANO-100.md) |
| Canais | 🟡 beta | Telegram nativo; os demais só por webhook genérico | F25 do [plano](PLANO-100.md) |
| SOAR | 🟠 experimental | Condições não avaliadas, webhook descartado, painel com dados inventados | F21 do [plano](PLANO-100.md) |
| Cockpit web | 🟡 beta | 41 abas; algumas são casca (Skills, Personalidades, SOAR) | F23 do [plano](PLANO-100.md) |
| App desktop | 🟠 experimental | Protótipo separado do cockpit, sem bandeja nem atualização | F19 do [plano](PLANO-100.md) |
| Daemon | 🟠 experimental | Não supervisiona nada ainda | F20 do [plano](PLANO-100.md) |
| Imagem Docker | 🟡 beta | Sobe a API; ainda não serve o cockpit | F18 do [plano](PLANO-100.md) |
| Provedores locais | 🟡 beta | Ollama e LM Studio só em localhost e exigindo uma chave qualquer | F28 do [plano](PLANO-100.md) |
| Agentes de código, ACP e A2A | ⚪ adiado | Não existe delegação a Claude Code/Codex, nem ACP, nem A2A | F27 do [plano](PLANO-100.md) |
| Testes de app iOS | ⚪ adiado | Só Android | F25 do [plano](PLANO-100.md) |
