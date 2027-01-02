# zylos-gabarito

Gabarito do Qwen4-35B-A3B (F81.1): contas lentas e simples em f32 para conferir o motor próprio camada por camada.

## O que tem dentro

- `atencao`
- `especialistas`
- `fusao_ple`
- `gdn`: Gated DeltaNet (atenção linear) do Qwen4, um token por vez (F81.1, tarefa 3).
- `hiperconexoes`
- `indexador`: Lightning Indexer da atenção QSA do Qwen4 (loopy `run_qsa` e `QsaLayerCache::push`).
- `miniatura`: Miniatura: modelo pequeno com pesos aleatórios montado com as peças do gabarito, na ordem do Qwen4 (loopy `forward_token_with_ple`), e comparador de camadas.
- `ngramas`: Hash de n-gramas da tabela Engram/PLE do Qwen4 (F81.1, tarefa 6a), conforme a especificação do loopy (MIT/Apache): contexto de até 3 tokens cortado no EOS, mistura por multiplicação e XOR em u64 com wrapping, 8 linhas para 2-gramas e 8 para 3-gramas.
- `operacoes`

## Testar

```sh
cargo test -p zylos-gabarito
```

## Documentos

- [Runbook: modelo local e motor próprio, medições na placa (zylos)](../../runbooks/rb-zylos-motor-local.md)
