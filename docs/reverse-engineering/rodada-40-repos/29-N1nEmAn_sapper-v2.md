## N1nEmAn/sapper-v2 (d6641ea, Python/Shell, MIT)
**O que é:** Harness multiagente de pentest autônomo ("Legião"): um comandante de IA despacha trabalhadores em painéis tmux, com grafo de fatos compartilhado, watchdog e base de conhecimento offline; venceu um CTF (80,18/100, 1 bilhão de tokens, modelos GLM-5.3/DeepSeek-Flash).
**Como funciona:**
- `lib/sapper.py` + `lib/kb.py`: grafo de fatos tipados (host, serviço, credencial, vulnerabilidade, flag) e "intenções" como unidades de trabalho, gravação atômica com trava.
- `docker/commander/SKILL.md` + `worker.sh`: doutrina do comandante (quadro → pensar → agir), camadas de modelo, comandos curtos spawn/kill/msg/peek/board.
- `docker/commander/watchdog.sh`: relança painéis com `--continue`, rodízio de chaves com espera e proteção contra tempestade, missão guardada em base64 para re-briefing após reinício.
**Ideias novas para o zylos:**
- Rodízio de chaves de API com espera e proteção contra tempestade (o Victor tem 3 chaves GhostCLI) — estende F28/delegar.
- Quadro único de fatos tipados compartilhado entre agentes paralelos — estende 34.3/F31.
- Re-briefing automático do agente após reinício a partir da missão gravada — estende 46.3.
- Já coberto: marcador de dado não confiável (32.1).
**Veredito:** garimpar.
