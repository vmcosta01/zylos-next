---
name: revisar-diff
description: Revisa o próprio diff antes de terminar ou de fazer o commit
---
# Revisar o diff

Antes de responder "terminei" ou de chamar `git.commit`:

1. Veja o diff completo (`git.diff`, e `git.diff` com `preparado=true` se já preparou).
2. Para cada arquivo, pergunte: a mudança foi pedida? Sobrou código de depuração, arquivo
   temporário ou comentário velho?
3. Confira as regras do repositório (`AGENTS.md`/`CLAUDE.md`): estilo, cabeçalhos,
   CHANGELOG, testes para código novo.
4. Procure segredos (chaves, senhas, tokens) no diff. Se achar, tire antes do commit.
5. Rode os testes uma última vez.
