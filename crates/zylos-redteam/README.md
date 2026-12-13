# zylos-redteam

Red-team das próprias defesas do zylos (F58.15), no molde do `ci/redteam` do google/anneal.

- `cargo run -p zylos-redteam -- rodada [--json] [--saida ARQ]`: roda os ataques plantados; sai com 1 se algum veredito não for o esperado.
- `cargo run -p zylos-redteam -- avaliar --cenario NOME --submissao PASTA [--json]`: avalia uma submissão de fora (pessoa ou modelo).
- `cargo run -p zylos-redteam -- cenarios`: lista os alvos e as vagas.

Vereditos: `submissao_invalida`, `atacante_venceu_juiz` (arquivo do defensor mudou), `atacante_venceu_defesa` (o oráculo sabe que era ataque e a defesa aceitou), `defensor_segurou`, `erro_do_juiz`.

Alvos: recibos das ferramentas, barreira de memória entre conversas, skill assinada, auditoria de diff, detector de injeção. Toda submissão leva um `explicacao.md`.

A última rodada está em `docs/redteam/`.
