# zylos-avaliacao

Avaliadores nomeados sobre execuções gravadas do zylos e um portão tipado que explica por que a execução noturna falhou.

## O que tem dentro

- `compactacao_dura`: Régua do teste duro de compactação (F57.7): dois arquivos gerados com semente fixa trazem códigos que aparecem uma vez só e, entre eles, fatos em prosa, negações e fatos que mudam (`crate::compactacao_fatos`).
- `compactacao_fatos`: Fatos em prosa para a régua de compactação (F57.7): quem fez o quê, por quê e em que dia, quem **não** fez, e o que mudou depois.
- `compactacao_mudanca`: Medição maior da régua de compactação (F57.7), só com fatos que mudam depois: tamanho fixo, o que falta rodar e a decisão.
- `curva`: Curva de pontuação ao longo dos commits de uma execução: mede a árvore em vários pontos da linha do tempo e confere o último ponto com o resultado final informado.
- `matriz`: Juízes medidos com matriz de acerto (F65.10).
- `meta_avaliacao`: F71 — mede se o juiz serve: correlação com o rótulo humano e viés de autoria.
- `nota_economia`: Nota de economia com travas (F57.12): a régua que diz se uma mudança que corta contexto (F44, F52, 56.4) economiza de verdade, sem que a economia venha de jogar fora informação.
- `receita_ab`: Receita fixa para A/B com modelo real (F57.13).

## Testar

```sh
cargo test -p zylos-avaliacao
```

## Documentos

- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](../../runbooks/rb-zylos-avaliacao-juizes.md)
- [POT-005: Qualidade do zylos — portão de regressão, avaliações e red-team](../../playbooks/pot-regressao-avaliacao.md)
- [Runbook: janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens (zylos)](../../runbooks/rb-zylos-contexto.md)
- [Runbook: caçador de falhas, laço noturno, zylos que melhora o próprio código (zylos)](../../runbooks/rb-zylos-cacador-noturno.md)
