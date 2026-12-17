<!-- modelo: claude-fable-5.2 -->
## 1) O que esse código faz de verdade

- `quant/s3/run_fq_r9.sh`: copia `fq-A.gguf`, roda `s3/mk_fq_phone.py` com `OVR=router-e256,d4-hc,d-qkv-iq4` para injetar o trunk do build de telefone, e `nvq_to_fq.py` para os experts. Ou seja: **fabrica um GGUF Q8_0 "fake-quant"**, porque llama.cpp não lê o formato nativo do engine. Todas as notas de qualidade são de um *proxy*, não do modelo real.
- `run_kld_ho2.sh`: pontua um segundo holdout (código/docs/prosa escritos depois do treino).
- `engine/gate/srv_gate.sh A B` e `cfg_gate.sh`: empurram config, reiniciam o servidor LAN, esquentam com `hi.json`, rodam 8 prompts × 256 tokens por HTTP real, ordem A-B-A-B, descarte acima de 46 °C, deixa A vivo.
- §7 é infraestrutura de telefone (kernel, hugepages, Magisk) — não é algoritmo.

## 2) Quantização / métricas
- **Não há descrição de algoritmo.** Só tags de alocação por peça (`d-qkv-iq4` → QKV em IQ4; `d4-hc`). Sem calibração, Hessiana, GPTQ/AWQ ou ptb visíveis aqui — provavelmente estavam na parte 1.
- Métricas: PPL, KLD contra o modelo cheio, **same-top-token** (bar ≥ 80%, rebaixado de 88% para comprar velocidade), holdout separado com regra "≤ 1 ponto abaixo do build vivo".
- Formato: GGUF Q8_0 como invólucro; formato nativo é privado.

## 3) CPU vs GPU

100% CPU. Adreno 620 OpenCL foi **mais lento** (8,97 vs 9,46 tok/s); Hexagon 696 também. No seu alvo isso se inverte completamente.
## 4) Números úteis

- 176,8 ms @ N=1 vs 540,8 ms @ N=8 → bandwidth-bound em batch 1, compute-bound a partir de N≈4.
- ~1,8 GB lidos por token a ~15 GB/s práticos → teto ~8 tok/s; medido 8,76.- `--nvq-hot` 192/256 ≈ 6,5 GB; passo de 16 experts/camada ≈ 0,54 GB; 2,3% dos picks caem em expert frio = 7,3 leituras/token; faults 0,5–1,3/token.
- Hugepages: load 15 s vs 63 s. `read_ahead_kb=32`. Streaming puro de flash: 5–6 tok/s.

## 5) Para o zylos

**Copiar:** a *física* do tiering (medir GB/token e banda real — DDR5 5200 dual channel ≠ 15 GB/s; aí a divisão RAM/SSD vira aritmética); o protocolo A/B/A/B com resfriamento e corte térmico (no seu caso, throttle da 3050 e térmico do NVMe); holdout separado + same-top-token + regra de ship ("só melhora se não piorar nada"); prefetch pequeno quando o acesso é espalhado; medir *cold experts/token* como knob; e drafting até N≈4+ para sair do regime bandwidth-bound.

**Não copiar:** o fake-quant Q8_0 (você roda llama.cpp/vLLM direto e mede no modelo real — o proxy só adiciona viés); hugepages 1 GB, kernel custom, Magisk, `thermal_zone93`, `--cpus 7,6,0,1`, flags `-march=armv8.2-a` (tudo ARM/Android); os valores absolutos de tok/s e PPL/KLD (outro modelo, outro formato); a premissa "GPU é mais lenta" — no PC a 3050 de 6 GB é para o trunk/denso, RAM para experts quentes, SSD só para o frio.

Sobre "quantizar e melhorar depois": este trecho não ensina a produzir nada — só a **rejeitar** resultados.

— claude-fable-5.2 via GhostCLI · entrada 2700 / saída 3904 tokens
