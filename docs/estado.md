# Estado do zylos

Gerado de [`estado.toml`](estado.toml) por `cargo test -p zylos-exemplos --test estado`. Não edite à mão.

| Área | Estado | Observação | Próximo passo |
|---|---|---|---|
| Laço do agente | 🟢 estável | Ferramentas, limites de passos, tempo e custo, aprovação, plano, subagentes, compactação e modelo reserva | — |
| Execução durável | 🟢 estável | Checkpoint em SQLite a cada passo; testes de caos com kill -9 em 5 pontos sem efeito repetido | — |
| Ao vivo (AG-UI) | 🟢 estável | SSE com todos os tipos de evento, conferido com o cliente oficial do AG-UI | — |
| Ferramentas nativas | 🟢 estável | Arquivos, web, navegador, git/PR, memória, documentos, gráficos, Android | — |
| Execução de código | 🟢 estável | Docker, Podman, WSL, sandbox nativo do sistema ou WASM: sem Docker também executa | — |
| MCP | 🟢 estável | Cliente e servidor, por stdio e HTTP, com OAuth e aprovação de quem usa | — |
| Governança (egress e livro de evidências) | 🟢 estável | Toda chamada passa pelo egress e fica no livro de evidências, gravado em disco | — |
| Aprovação | 🟢 estável | Uma caixa só para o cockpit, a CLI, o Telegram e o app de mesa | — |
| Vários usuários (tenants) | 🟢 estável | Execuções, memória, documentos e cofre separados por tenant; toda rota pede a identidade | — |
| Rastro, custo e avaliação | 🟢 estável | Spans GenAI, OTLP, custos, datasets, A/B e otimizador de prompt | — |
| Rastreador de sites | 🟡 beta | BFS/DFS, robots, sitemap, cache e área logada com senha do cofre; sites que bloqueiam robôs ainda falham | F69 do [plano](PLANO-100.md) |
| Documentos (RAG) | 🟡 beta | Busca híbrida com modelo semântico local e reordenador; uns 6 s por consulta em processador sem AVX-512 (EPYC 7763, 22.9) | 74.11 do [plano](PLANO-100.md) |
| Fluxos visuais | 🟢 estável | Editor, versões, webhook, agenda, importação do langflow | — |
| Projetos e empresa de bots | 🟡 beta | Coordenador, conversas por tarefa, organograma, metas, orçamento e 31 personas; telas novas ainda em teste de uso | F31 do [plano](PLANO-100.md) |
| Canais | 🟡 beta | Telegram, Discord e WhatsApp nativos; os demais por webhook genérico | F25 do [plano](PLANO-100.md) |
| SOAR | 🟢 estável | Playbook é um fluxo com gatilho de incidente, com aprovação e egress | — |
| Evolução dos bots | 🟡 beta | Aprende com as execuções, propõe mudanças e desfaz; medição com modelo real em andamento | F33 do [plano](PLANO-100.md) |
| PRs cuidados pelo zylos | 🟡 beta | Fila em lotes, conflitos, CI e revisão por outro modelo; só junta com o sim de uma pessoa | F37 do [plano](PLANO-100.md) |
| Mods | 🟡 beta | Pacotes wasm com permissão, tela em JSON desenhada pelo cockpit | F41 do [plano](PLANO-100.md) |
| Jurídico | 🟡 beta | Prazos, citações, DJEN, peças e contratos em Word; parte espera conferência com casos reais | F66 do [plano](PLANO-100.md) |
| Sala de reunião | 🟡 beta | Vídeo, ata, legendas e cifra de ponta a ponta; falta uso com várias pessoas | F49 do [plano](PLANO-100.md) |
| Cockpit web | 🟡 beta | Todas as abas ligadas ao gateway; layout de celular e telas de projeto em andamento | F31 do [plano](PLANO-100.md) |
| App desktop | 🟡 beta | O mesmo cockpit com bandeja, notificações, atualização e controle do computador; instalador de macOS sem assinatura | F19 do [plano](PLANO-100.md) |
| Daemon | 🟢 estável | Serviço do sistema que levanta o gateway quando ele cai; F20 toda provada e auditada (evals/audits/f20-audit.md, 2027-01-01) | — |
| Imagem Docker | 🟢 estável | Sobe a API e o cockpit na mesma porta, com os dados num volume | — |
| Provedores locais | 🟢 estável | Ollama, LM Studio e outros achados sozinhos, sem chave | — |
| Agentes de código, ACP e A2A | 🟡 beta | Delega para Claude Code e Codex, ACP nas duas direções e A2A; falta conferir com cada editor | F27 do [plano](PLANO-100.md) |
| Celular | 🟠 experimental | Bots mexem num Android pela rede e aprovação pelo celular; o app próprio ainda não saiu | F29 do [plano](PLANO-100.md) |
| Motor local próprio | 🟠 experimental | Medições e formato prontos; ainda não substitui um provedor | F68 do [plano](PLANO-100.md) |
| Testes de app iOS | ⚪ adiado | Só Android | 29.G3 do [plano](PLANO-100.md) |
