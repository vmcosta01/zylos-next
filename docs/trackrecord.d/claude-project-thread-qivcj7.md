### 2026-12-31 — F81.2, F81.3 e F81.5: o alarme de piora no Qwen4 de verdade

- ✅ 81.2: limites recalibrados com o Qwen4-35B-A3B real (llama.cpp b13494, nuvem, 20 perguntas). Os do nvguard reprovavam à toa mudanças sem piora (blocos de leitura de 16, memória em 8 bits). `alarme_lote.rs` agora julga o conjunto: reabrir, blocos de 16 e 48 e memória em 8 bits passam; pesos a 3 e a 2 bits reprovam. Números em `docs/motor-local/alarme-qwen4-real.md`.
- ✅ 81.3: com o Qwen4 real, 20 perguntas repetidas deram a mesma resposta nas nove capturas.
- 🟡 81.5: variação do rascunho medida no Qwen4 atual, 8,0 pontos por pergunta, no lugar dos 4,5 do Google. aceite: repetir depois da AES e medir o ganho de velocidade no PC.
