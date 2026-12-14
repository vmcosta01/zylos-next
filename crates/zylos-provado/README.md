# zylos-provado

Decisões pequenas do zylos com **prova formal** pelo [google/anneal](https://github.com/google/anneal) (F58.14, piloto).

| Função | Quem usa | O que decide |
|---|---|---|
| `classe_da_mudanca` | `zylos_prs::eco::classe` | se um diff afrouxa, aperta, refatora ou só cria testes (F58.11) |
| `parecidos` | `zylos_prs::achados` | se dois achados de revisão são o mesmo (Jaccard ≥ 60%, F58.13) |
| `perto_do_fim_dos_passos` | `zylos_agente::aviso_de_fechamento` | se faltam 2 passos ou menos (F39.14) |

O que a prova garante (`provas/Spec.lean`, conferida pelo kernel do Lean):

1. As três funções terminam sem falha (sem pânico, sem comportamento indefinido) para **qualquer** entrada.
2. Elas devolvem exatamente o valor de cada linha das tabelas de casos.

Limites do piloto: o anneal 0.2 é alfa e só captura crate sem dependências, com inteiros e `bool`. Por isso a classe volta como código `u8` (o enum fica em `zylos-prs`) e as condições ficam uma por `if` (o provador automático não fecha `||` de 3 termos).

## Como roda

- **Todo PR:** `cargo xtask provas --base <ref>` falha se a especificação ficou mais fraca (caso tirado ou trocado, `safety`/`property` mudados, função tirada de `request.json`). Acrescentar casos pode.
- **Toda noite:** job `anneal` de `.github/workflows/noturno.yml` instala o `cargo-anneal`, prova `provas/` e compara com a versão anterior (`inspect --diff --no-regressions`). O recibo vai como artefato.
- **À mão (Linux, usuário sem root):** `cd provas && cargo anneal verify --request request.json`.

Mudou uma regra daqui? A prova fica vermelha até a especificação acompanhar.
