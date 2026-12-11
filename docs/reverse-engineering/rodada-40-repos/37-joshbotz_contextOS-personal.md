## joshbotz/contextOS-personal (ba37e13, Markdown/Python, MIT)
**O que é:** Modelo de repositório "SO pessoal" para Claude Code: contexto pessoal persistente (`CLAUDE.md` + `my-context.md`), onboarding por gancho, skills de prompt.
**Como funciona:** `.claude/hooks/check-first-run.sh` (gancho SessionStart dispara onboarding se falta contexto), `skills/onboarding.md` (7 passos geram os arquivos), `CLAUDE.md` (tabela tarefa → arquivo, comandos `/plan`, `/draft`, `/review`, `/verify`).
**Ideias novas para o zylos:**
- Onboarding disparado por gancho quando falta o perfil do usuário — estende 37.3.
- `/verify` como checklist executável da instalação — estende 13.6.
**Veredito:** descartar (template de documentação; ideias pequenas).
