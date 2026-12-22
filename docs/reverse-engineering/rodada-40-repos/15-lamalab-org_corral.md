## lamalab-org/corral (06c23af, Python, MIT)
**O que é:** Framework de benchmark de agentes em tarefas científicas (materiais, química, simulação) com ambientes, agentes e métricas padronizados (pass@k, pass^k, IRT).
**Como funciona:**
- `src/corral/core/commit.py` + `state.py`: ledger de commits imutáveis em SQLite; o estado é uma projeção reconstruída do ledger; workspace endereçado por conteúdo (sha256).
- `src/corral/runtime/permissions.py`: código do agente roda num worker restrito (fork, chroot, troca de UID ou Docker); `service_channel.py` faz RPC da jaula ao controlador que guarda os segredos.
- `evaluation/scorer.py`: a nota só lê o resultado gravado; a avaliação nunca roda código do agente no host.
**Ideias novas para o zylos:**
- Estado de execução como projeção de um ledger endereçado por conteúdo (parent_hash) — estende F14.4/35.1.
- Avaliação separada da execução, lendo só o gravado — estende 45.3/34.2.
- Aviso de "você está sendo avaliado" configurável e gravado, para medir o efeito (ablação) — novo, estende 32.3/F36.
- Métricas pass^k e IRT nos benchmarks — estende F25/F26.
**Veredito:** garimpar.
