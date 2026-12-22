## keyuraghao/corral (4fe246e, Python, MIT)
**O que é:** Controlador de workers descartáveis multi-SO: distribui jobs para executores local/docker/VM/agente, com CLI, servidor MCP e painel.
**Como funciona:**
- `src/corral/core/protocol.py`: WebSocket JSON tipado; o worker disca para dentro (atravessa NAT).
- `src/corral/core/controller.py`: distribui por seletores de nó, persistência SQLite com replay no reinício.
- `src/corral/core/vm.py`: executor de VM (virsh/VirtualBox) que reverte snapshot antes de cada job.
**Ideias novas para o zylos:**
- Reverter snapshot de VM/WSL antes de cada execução — estende F17/32.5.
- Workers que discam para o controlador (útil para PCs extras atrás de NAT) — estende F20.1.
**Veredito:** garimpar (fraco).
