# zylos-assimilator

F33 trilha B: assimilador. Grava o comportamento de uma skill de fora, compara com o porte em Rust e só aprova o que bate 100% (item 34.4)

## O que tem dentro

- `diff`: Comparação entre o que foi gravado e o que o porte fez.
- `effects`: Efeitos colaterais e os dublês locais que os capturam.
- `entrada`: Entrada segura do código de fora (33.9, com a parte do 32.9 que o assimilador usa).
- `forca`: Prova com a força certa: cada comportamento exige um nível de prova, e só evidência de nível igual ou maior conta.
- `fuzz`: Entradas novas a partir das dadas, com semente fixa (a mesma semente gera as mesmas entradas em qualquer máquina, então o `heldout` pode ser refeito para auditoria).
- `gate`: O portão: a definição de pronto de um porte.
- `inventario`: Inventário de arquivos por conteúdo: renomear e mover não viram "sumiu + novo" quando o conteúdo (ou quase todo ele) continua o mesmo.
- `original`: Como rodar o original para gravar o comportamento dele.
- `porte`: O porte e o mundo que ele enxerga.
- `porte_wasm`: O porte como plugin `wasm32-wasip2` (F33.10).
- `record`: Gravação do comportamento do original.
- `rules`: Regras persistentes do porte de uma skill.
- `selftest`: Self-test do portão: planta portes errados e confere que todos são recusados.
- `valor`: Utilidades de valor JSON: forma canônica, impressão digital FNV-1a e igualdade tolerante a `1` contra `1.0` (Python e Rust escrevem números de jeitos diferentes).

## Testar

```sh
cargo test -p zylos-assimilator
```

## Documentos

- [Runbook: o assimilador (zylos-assimilator)](../../runbooks/rb-zylos-assimilador.md)
- [Runbook: modelo local e motor próprio, medições na placa (zylos)](../../runbooks/rb-zylos-motor-local.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](../../runbooks/rb-zylos-risco-e-vazamento.md)
- [Runbook: Fases 4–7B — Sandbox, Skills, Search e Verificação (padrões CORTEX)](../../runbooks/fase4-7b-sandbox-skills-cortex.md)
