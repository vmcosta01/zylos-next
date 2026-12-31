# Motor do Qwen4 com o modelo real no PC, 29/12 (d631789e, Q4_K_M, só processador)
Compilação 38,7 s. exe sha256 ac347875…3e3. PC com 23,7 GB, ~10,3 a 10,6 livres antes.
- `--cache-mb 4096`: abriu em 3,4 s (2,61 GB); durante o pedido A chegou a 5,41 GB e a livre a 3,97 GB, encerrado pela trava de 4 GB. Projeção com cache cheio ~6,7 GB.
- `--cache-mb 2048` (desvio do roteiro): abriu em 2,1 s; 2,61 GB ao abrir (privada 2,67), 4,68 no fim (4,69); menor livre 4,50 GB; /health ok.
  - A1 88,6 s: leitura 26 tokens em 69,8 s (0,372/s), escrita 8 em 18,8 s (0,425/s), stop. "A capital do Brasil é Brasília."
  - A2 88,7 s: 69,9 s e 18,9 s; logprobs idênticos bit a bit. Prefixo NÃO reaproveitado (prompt_n 26 de novo).
  - C 246,5 s: leitura 27 em 76,4 s (0,354/s), escrita 64 em 170,2 s (0,376/s), length. Texto coerente, parou antes do código.
  - Logprobs de A (escolhido | 2º | 3º): "A" -0,017 | "Atual" -5,132 | "Br" -5,224; " capital" -0,001 | " cidade" -7,580 | " atual" -9,134; " do" -0,001 | " federal" -7,739 | " atual" -8,469; " Brasil" -0,001 | " atual" -7,500 | "Brasil" -8,905; " é" -0,001 | "," -7,195 | " desde" -7,478; " Brasília" -0,001 | " a" -7,552 | "Br" -9,787; "." -0,404 | "," -1,104 | " desde" -7,483.
  - Processador do PC inteiro 25 a 30% em média; desempenho 139% médio, 80% mínimo; temperatura sem leitura (acesso negado).
- Gabarito: llama-server b13494 CPU, `-c 4096 -np 1 --cache-ram 0 -t 8`: livre de 10,57 para 1,97 GB em ~2 s, encerrado antes de abrir; avisou que o modelo não cabe na memória. SEM GABARITO: resposta certa não prova igualdade numérica.
- llama-bench não rodou (mesma família de programa, arquivo de 23,8 GB).

Pedido C, id e logprob dos 64 tokens escolhidos (--cache-mb 2048, temperatura 0):
29220 -1.189; 198463 -0.408; 10293 -0.060; 60639 -0.000; 945 -0.034; 32671 -0.000; 1649 -0.000; 55822 -0.016; 2556 -0.005; 67075 -0.169; 401 -0.001; 4297 -0.000; 72882 -0.020; 318 -0.260; 576 -0.718; 945 -0.049; 32671 -0.000; 32592 -0.363; 10271 -0.000; 401 -0.310; 15511 -0.447; 1510 -0.524; 5 -0.000; 58 -0.001; 72 -0.001; 18 -0.000; 17 -0.000; 60 -0.000; 63 -0.036; 5724 -0.458; 4283 -0.694; 681 -0.017; 184411 -0.769; 176805 -0.558; 155766 -0.013; 37513 -0.000; 13 -0.326; 357 -0.202; 9578 -0.467; 850 -0.290; 32483 -0.000; 46887 -0.000; 378 -0.546; 186592 -0.182; 3825 -0.262; 61821 -0.238; 2556 -0.645; 5199 -0.042; 17702 -0.000; 2899 -1.083; 193133 -0.021; 189577 -0.000; 13 -0.144; 271 -0.001; 32 -0.001; 44749 -0.007; 15012 -0.642; 4297 -0.751; 76851 -0.001; 53551 -0.064; 378 -0.473; 31289 -0.081; 2055 -0.002; 401 -0.745

## Gabarito (llama-server b13494, só CPU)
Não coube no PC: com `-c 512 --no-warmup` e mmap, a memória disponível caiu de 11,6 para 2,6 GB antes de terminar de abrir (o arquivo mapeado conta como em uso). A comparação numérica fica para uma máquina com mais memória, usando os ids e logprobs acima.
