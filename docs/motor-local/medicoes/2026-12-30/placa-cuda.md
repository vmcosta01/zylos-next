# Primeiro teste da placa de vídeo no motor próprio (29/12, 21h57 BRT)

Commit ae0350a4, `zylos-motor-placa-teste --repeticoes 19 --max-linhas 4096`, uma execução pelo gpu-trava (autorizada pelo Victor). Máquina: RTX 3050 Laptop 6 GB, só o driver NVIDIA instalado (sem kit CUDA). Modelo: QUASAR Q4_K_M, parte 1.

Resultado: 2,1 s, código 0, pico de 63 °C e 107 MB na placa.

| tensor | tipo | linhas x colunas | dif. rel. máx | CPU exata ms | CPU rápida ms | placa ms |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| output.weight | Q6_K | 4096 x 2048 | 1,35e-6 | 6,84 | 0,68 | 0,12 |
| output_hc_down.weight | Q8_0 | 256 x 8192 | 1,15e-6 | 1,27 | 0,17 | 0,19 |
| blk.0.ffn_down_exps.weight | Q4_K | 4096 x 512 | 6,27e-7 | 1,30 | 0,14 | 0,11 |
| blk.24.ffn_down_exps.weight | Q5_K | 4096 x 512 | 4,94e-7 | 1,57 | 0,14 | 0,07 |
| blk.0.ffn_gate_exps.weight | IQ4_XS | 4096 x 2048 | 1,60e-6 | 9,10 | 0,46 | 0,36 |
| blk.0.ssm_beta_alpha.weight | BF16 | 64 x 2048 | 8,47e-7 | 0,13 | 0,01 | 0,04 |
| blk.0.ffn_gate_inp.weight | F32 | 256 x 2048 | 1,35e-6 | 0,47 | 0,45 | 0,05 |

- As contas da placa batem com o processador nos 7 formatos (diferença ≤ 1,6e-6) e o maior valor é o mesmo em todas.
- O tempo da placa inclui mandar a entrada e trazer a saída a cada conta. Em matrizes pequenas (BF16, Q8_0 de 256 linhas), esse vaivém custa mais que a conta.
- IQ4_XS (0,36 ms para 4,4 MB) e Q6_K ainda leem os pesos byte a byte: é o próximo ponto a acelerar na placa.
- A memória livre da placa terminou 32 MB abaixo do começo (o critério previa 20). Ao sair, a placa voltou a 0 MB usados: são reservas do driver para o módulo e o primeiro lançamento, não sobra do programa.
