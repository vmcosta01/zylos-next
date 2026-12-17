<!-- modelo: claude-opus-5-5 -->
## Veredito rápido
Este arquivo **não contém lógica de quantização**. É um orquestrador de estágios (CLI + idempotência). Então os tópicos 2 e 4 ficam quase vazios — e não vou inventar conteúdo.

**1) O que faz de verdade**
- `STAGES`: dicionário que liga nome de estágio → (módulo, função): `assets`, `text`, `baseline`→`score.run_baseline`, `init`, `features`, `train`, `score`.
- `main()`: argparse (`--root`, `--stage`, `--smoke`), instancia `settings.Settings()` (ou `.smoke()` para "toy size"), abre `common.Status(root)`, e para cada estágio faz `importlib.import_module(f"{__package__}.{module}")` + `getattr(...)(root, s, status)`.
- `_marker()`/`_done()`: idempotência via `ROOT/done/<stage>.json`; exceção para `features`, cujo marcador fica em `s.features_dir` e ainda confere `["root"] == str(root)`, invalidando marcador velho.
- Erros: captura `BaseException`, grava `status.end("failed", ...)` e re-levant. Sucesso grava marcador com `stage/root/smoke/seconds` e chama `settings.COMMIT()`. Retorna 0 só com tudo feito.**2) Quantização/calibração/bits/arquivo/KL/velocidade**
Nada. Não há um único parâmetro de bits, escala, grupo, entropia, KL, holdout ou tokens/s. Só se infere (hipótese, **não** evidência) que o trabalho real está em `init`/`features`/`train`/`score` — e que `features` + `train` + `baseline`/`score` sugere extração de features e avaliação comparativa antes/depois. Isso é chute; precisaria ler os outros módulos.**3) CPU vs GPU**
Nenhuma distinção. Este código é puro I/O de metadados e controle de fluxo. Não há orçamento de memória, offload, paginação de SSD nem política de prioridade de threads.

**4) Números concretos**Praticamente nenhum: só `--smoke` ("toy size"), duração em segundos (`{:.0f}`) e exit code 0. Nenhuma dimensão de modelo, bits por tensor, throughput ou RAM/VRAM.
**5) Para o zylos***Vale copiar (a ideia, não o Python):*
- **Estágios com marcador + retomada**: um JSON por etapa com duração e resultado; se existe e confere, pula. Crucial no seu caso — cada corrida parcial já tocou NVMe+RAM, e recomeçar do zero é caro.
- **Marcador com fingerprint do alvo** (o truque de checar `root`): no seu caso, gravar hash do modelo/params no marcador, para não reaproveitar features de outro modelo ou de outra config de bits.
- **`--smoke`**: modo toy (modelo minúsculo, poucos tokens) para testar o pipeline inteiro em minutos antes de gastar horas.
- **Falhar com status persistido**, não com stacktrace perdido.

*Não serve:*
- `importlib`/duck typing dinâmico — em Rust você quer enum + match exhaustivo e tipos.
- Premissa de container/volume persistente ("fresh container", `COMMIT()`), ausente no seu cenário.
- E o mais importante: **falta exatamente o que é o seu problema** — orçamento de memória, chunking de camadas, streaming do NVMe, e limitar CPU/I/O para o Windows 11 não travar (prioridade baixa de processo, teto de threads, teto de bytes em voo). Aqui isso não existe em lugar nenhum.

Se quiser, mande `features.py`, `train.py` e `score.py` — é onde estaria a quantização de verdade.

— claude-opus-5-5 via GhostCLI · entrada 1042 / saída 1848 tokens
