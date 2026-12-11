## walidboulanouar/loop-engineering (ca102b1, Bash/Markdown, MIT)
**O que é:** Guia + skill (18 scripts bash) para comandar uma frota de agentes Claude Code dentro do terminal cmux, com planos em git e aviso de término sem polling.
**Como funciona:**
- `skill/scripts/send-prompt.sh`, `fleet-scan.sh`: envio verificado (confere estado, confirma o spinner); classifica WORKING/BLOCKED/IDLE.
- `skill/scripts/get-chat.sh`, `revive.sh`: a verdade vem dos transcritos JSONL, nunca da tela; ressuscita sessões mortas com `claude --resume`.
- `examples/WORKER-PROTOCOL.md`: o worker termina com "WORKER-DONE" que acorda o orquestrador; pasta `plans/X/{PLAN,RESULT,REVIEW}.md` como contrato; revisão por outro worker.
**Ideias novas para o zylos:**
- Ler transcritos em vez da tela ao controlar CLIs de agentes externos — estende F27B.
- Já coberto: revisão por outro modelo (42.5/50.5), contrato em arquivo (45.1).
**Veredito:** garimpar (fraco).
