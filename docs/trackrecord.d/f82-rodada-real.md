### 2026-12-25 — F82.1: achados da rodada real de prazos

- ✅ Réu preso ou acusação no teor traz a conta criminal, mesmo com a classe "OUTROS" (antes só saía a data civil, depois da certa).
- ✅ Prazo dado a Município, Estado ou departamento sai como "Prazo dado a outro", também quando é o único; citação avisa de quem é o prazo.
- ✅ Lista de anexos do PJe não sugere peça; o prazo do próprio edital não vira conta.
- Evidência: textos inventados em `tests/intimacoes.rs`, que falhavam e passam; rodada real no PC com 21 intimações.
