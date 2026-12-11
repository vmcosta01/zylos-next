## NVlabs/nanolize (bd92bc6, Python 3.11+, Apache-2.0)
**O que é:** Ferramenta da NVIDIA que comanda agentes de código (Codex, Claude Code, Pi) para reescrever um repositório inteiro numa versão "nano" (~metade dos tokens), mantendo o comportamento provado por testes congelados do original.
**Como funciona:**
- `src/nanolize/skills/nanolize/SKILL.md` + `strategies/controller.py`: job em 6 etapas; o controlador planeja capacidades (manifesto + índice de estrutura), congela a linha de base e manda autores reescreverem em worktrees isolados.
- `src/nanolize/capability_verification.py` + `baseline_guard.py`: cada candidato é conferido contra a linha de base com impressão digital da árvore, interpretadores e binários; até 6 reparos automáticos.
- `src/nanolize/suggest.py` + `job_tools/joins.py`: regra de parada que sugere manter certos arquivos (`carry=`) quando a reescrita falha repetidamente; checa imports entre arquivos mantidos e reescritos.
**Ideias novas para o zylos:**
- Linha de base congelada com impressão digital do ambiente antes de qualquer reescrita grande — estende 34.2/36.6 e o assimilador (F33-B).
- Regra de parada que sugere "manter este arquivo como está" após falhas repetidas — estende 36.8/43.16.
- Checagem de imports quebrados entre código mantido e reescrito — estende 38.6.
- Útil também para o `/simplificar` e a conversão Python→Rust (39.109).
**Veredito:** analisar a fundo (método direto para o assimilador e o simplificador).
