### 2027-01-01 — F100: o zylos cuida de si mesmo (5 itens)

Agente de AIOps aprovado pelo Victor em 2027-01-01. Plano: `docs/PLANO-100.md`, seção F100. Tudo abaixo rodou na nuvem, em Linux.

- 🟡 100.1 medidas em qualquer sistema (`crates/zylos-sentinel/src/sonda.rs`): processador e memória pelo `sysinfo`, no lugar do `/proc`, que só existe no Linux. aceite: as cinco medidas no PC com Windows.
- 🟡 100.2 registros do próprio zylos (`apps/zylos-gateway/src/avisos.rs`): 500 linhas e 2 MiB no máximo, com chave mascarada. aceite: o arquivo visto no PC.
- 🟡 100.3 causa e aviso (`apps/zylos-gateway/src/aiops.rs`, `playbooks/soar/zylos-doente.json`): do incidente ao aviso num Telegram falso, em `apps/zylos-gateway/tests/soar_api.rs`. aceite: um problema provocado no PC chega ao Telegram de verdade com a causa certa.
- 🟡 100.4 reiniciar com o sim (`apps/zylos-gateway/src/encerramento.rs`): o gateway real propôs, esperou o sim e saiu com o código 6. Antes, reinício aprovado só virava registro. aceite: o app e o daemon levantam o zylos de novo no Windows, com as tarefas em andamento retomadas.
- 🟡 100.5 documentos ligados e completos (`xtask/src/docs.rs`): `cargo xtask links` reprova documento solto, link sem volta e pacote sem README. aceite: CI verde com a cobrança ligada.
