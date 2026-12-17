<!-- modelo: claude-opus-5-5 -->
## Veredito rápido
É só infraestrutura: `pool.c` é um pool de threads persistente. **Não há nada de quantização, calibração, alocação de bits, formato de arquivo nem métricas de qualidade aqui.** Se o seu interesse for o método do modelo, este arquivo é irrelevante; interest só a parte de agendamento de CPU.

**(1) O que faz de verdade**
- `pool_init`/`pin`: cria N workers `pthread`, cada um com `sched_setaffinity` para uma CPU da lista; pula CPUs isoladas via `cpu_isolated` (lê `/sys/devices/system/cpu/cpuN/isolate`, mecanismo do `core_ctl` da Qualcomm).
- `work(tid)`: cada thread pega unidade com `atomic_fetch_add(&next_unit)` até `cur_n`. O comentário diz "work stealing", mas **não é**: é um único contador atômico compartilhado (dynamic scheduling), sem deques por thread nem roubo.
- `worker`: spin com `cpu_relax()` (`pause`/`yield`) e depois recua para `nanosleep(200 µs)`. `xworker`: workers extras que só acordam em `wgen` (rodadas "wide" = prefill).
- `pool_run`: bumpa `gen`, o chamador também trabalha (`work(0)`) e gira em `done_threads` até todos terminarem. Sem mutex → uso reentrante/concorrente corrompe estado.

**(2) Quantização:** nada. Zero calibração, zero KL/holdout, zero formato de arquivo. Velocidade: só latência de despertar.
**(3) CPU vs GPU:** 100% CPU. Nada de CUDA, mmap, VRAM, streaming de SSD ou paginação de pesos.

**(4) Números concretos:** máx 64 threads/CPU (`cpu_of[64]`, `nth+nex<64`); spin 200000 iterações vs 20000 nos extras; sleep 200 000 ns; wide só se `n_units >= 2*(nth+nex)`; caminho de sysfs de 96 bytes.**(5) Para o zylos**
*Copiar (ideia, não o código):*- **Dois níveis de pool**: um núcleo pequeno e sempre "quente" para decode, e um segundo grupo que só acorda em prefill/quantização. No 13420H (4 P + 4 E) isso mapeia direto: decode nos P-cores, pré-processamento/quantização nos E-cores.
- **Spin → sleep híbrido** é a forma correta de não queimar 8 threads em idle (seu "sem travar o PC"), mas em Windows deixe folga: 8 workers girando num CPU de 8 threads mata a UI e o driver da GPU. Use menos threads que núcleos e `THREAD_MODE_BACKGROUND`/priority baixa no grupo extra.
- **Ignorar CPUs offline/isoladas** antes de fixar afinidade (no Windows: affinity mask + processor groups).
- **Contador atômico único** é bom para MoE, onde o custo por unidade varia muito e você quer balanceamento dinâmico, não estático.
*Não serve:* a promessa de "work stealing" (não existe, não conte com ela);假设 de big.LITTLE/Qualcomm; nada em C++-pthread quando zylos é Rust (use rayon/`std::thread` + `AtomicUsize`, mesma forma); e, mais importante, **não há um grama do que você precisa**: offload SSD→RAM→VRAM, estimativa de bits por tensor, calibração e avaliação de qualidade. Procure no repositório em `quant*`, `calib*`, `offload*`, `kv*`, `eval*` — não aqui.

— claude-opus-5-5 via GhostCLI · entrada 1702 / saída 2258 tokens
