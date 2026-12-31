# 4ª medida no PC (11e43fa9), 29/12 à noite, parte A, sem nada ao lado
- A1: 1min10, offline.
- A2: RAM: 18.9 GB/s com 1 núcleo, 38.9 GB/s com 12 | por palavra: 2.86 GB (2.28 de toda palavra, 0.57 de especialistas) | teto só com a RAM: 13.6 palavras/s | teto com os pesos de toda palavra na placa: 67.9 | a 3.9 palavras/s, o motor usa 29% da banda.
- A3 (--cache-mb 2048): abriu em 2,8 s. A 6,2 s; leitura 8,632/s; escrita 4,110/s; CPU 42%; "A capital do Brasil é Brasília." C 20,4 s; leitura 11,183/s; escrita 3,757/s; CPU 41%; começa com "# Função para Somar os Números de um Vetor em Rust". Menor livre 8,80 GB.
- A4 (auto, folga 5120): "cache automático: 7299 MB agora". C 22,0 s; leitura 9,918/s; escrita 3,532/s; CPU 47%. Livre: 14,44 antes, 12,00 ao abrir, 5,55 em 6 s de pedido.
  Memória extra pedida -> livre (GB): 256->4,66; 512->4,70; 768->4,78; 1024->4,81; 1280->4,78 (C acabou aqui); 1536->5,07; 1792->4,83; 2048->4,91; solta: 6,25.
  O cache cedeu, mas a folga de 5120 MB não foi respeitada (mínimo 4,69 GB na vigia, 4,66 na rampa). Só 1280 MB foram pedidos com C andando. Com 7,3 GB o cache não acelerou contra 2 GB.

# Parte B, com placa (gpu-trava, vigia de 85 °C)
Desvio: B3 rodou com --placa-folga-mb 512, e não 2879 (o script não leu "5159 MB livres" e caiu no piso). Ficou dentro da autorização: 1947 MB de pesos, mínimo 3975 MB livres.
- B1: 28 s, offline.
- B2: 1,6 s, código 0, pico 59 °C. 5159 livres; depois do 1º lançamento 5127 (reserva do driver: 32 MB); no fim 5127 (0 a menos). Os 32 MB eram do driver.
```
tensor | tipo | linhas x colunas | dif. rel. máx | CPU exata ms | CPU rápida ms | placa ms
output.weight | Q6K | 4096 x 2048 | 1.35e-6 | 7.85 | 0.54 | 0.16
output_hc_down.weight | Q8_0 | 256 x 8192 | 1.15e-6 | 1.27 | 0.15 | 0.20
blk.0.ffn_down_exps.weight | Q4K | 4096 x 512 | 6.27e-7 | 1.31 | 0.13 | 0.06
blk.24.ffn_down_exps.weight | Q5K | 4096 x 512 | 4.94e-7 | 1.61 | 0.14 | 0.11
blk.0.ffn_gate_exps.weight | Iq4Xs | 4096 x 2048 | 1.60e-6 | 9.22 | 0.42 | 0.33
blk.0.ssm_beta_alpha.weight | Bf16 | 64 x 2048 | 8.47e-7 | 0.12 | 0.01 | 0.04
blk.0.ffn_gate_inp.weight | F32 | 256 x 2048 | 1.35e-6 | 0.44 | 0.44 | 0.06
```
- B3 contra A3:

| | A leitura | A escrita | A total | C leitura | C escrita | C total | CPU A/C | livre mín. |
|---|---|---|---|---|---|---|---|---|
| processador | 8,632/s | 4,110/s | 6,2 s | 11,183/s | 3,757/s | 20,4 s | 42/41% | 8,80 GB |
| com placa | 6,637/s | 4,344/s | 7,4 s | 6,578/s | 3,558/s | 23,8 s | 45/32% | 8,82 GB |

"placa: 304 matrizes, 1947 MB; 190 ficaram na CPU". Sem erro do driver, pico 62 °C, máx. 2027 MB usados, ao encerrar 0. C parecido com o do processador, não igual. Uma rodada só.
