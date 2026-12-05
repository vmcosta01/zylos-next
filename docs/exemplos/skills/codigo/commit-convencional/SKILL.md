---
name: commit-convencional
description: Escreve mensagens de commit no padrão Conventional Commits
---
# Commit convencional

Formato: `tipo(escopo opcional): descrição curta no imperativo`.

- `feat`: funcionalidade nova. `fix`: correção. `docs`, `refactor`, `test`, `chore`.
- Descrição com até 72 caracteres, sem ponto final.
- Mudança que quebra compatibilidade: `feat!:` ou a linha `BREAKING CHANGE:` no corpo.
- Um commit por assunto: se o diff mistura correção e refatoração, faça dois.

Exemplos: `fix(div): recusa divisão por zero`, `test(ops): cobre triplo com negativos`.
