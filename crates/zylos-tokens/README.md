# zylos-tokens

Contador de tokens comum do zylos (F74.1): o tokenizador real do modelo de busca, quando há, e a queda explícita e medida para caracteres.

## O que tem dentro

- `fidelidade`: Fidelidade da compactação (F39.24): quanto do conteúdo original sobreviveu ao resumo, com métricas no estilo do LLMLingua (variation_rate, matching_rate, alignment_gap), em Rust puro.

## Testar

```sh
cargo test -p zylos-tokens
```

## Documentos

- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](../../runbooks/rb-zylos-memoria-semantica.md)
- [Runbook: janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens (zylos)](../../runbooks/rb-zylos-contexto.md)
