### 2026-12-30 — F49.11: o zylos fala com voz própria, em português do Brasil

- 🟡 Voz Faber (Piper, gravações CC0) rodando em Rust com o `tract`, sem Python e sem mandar o texto para fora. `zylos voz baixar|estado|falar`, `POST /api/v1/voz/falar`, resposta falada do painel e sala de reunião. `ZYLOS_FALA_URL` continua trocando a voz da sala; no painel, só se for desta máquina.
- Números, dinheiro, datas, horas, artigos e abreviações são lidos por extenso (tabela de casos em `voz/leitura.rs` e `voz/por_extenso.rs`).
- Medido na nuvem, com 4 núcleos e sem otimização de compilação: a voz carrega em ~2 s e faz 13 s de fala em 4,4 s. Sem ruído, o áudio é igual ao do programa original (diferença máxima de 1,1e-5 por amostra). Pelo gateway de verdade, a transcrição automática de "30/12, às 10h30min, e custa R$ 1,5" saiu certa.
- Falta: ouvir no Windows, com o `espeak-ng` instalado pela pessoa. Ele é GPL e fica como programa separado.
