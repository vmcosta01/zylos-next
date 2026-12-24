# F81.1: gabarito do Qwen4 em Rust (Fase 1 do plano)

O crate `crates/zylos-gabarito` traz as contas lentas e simples do Qwen4-35B-A3B, em f32, para conferir o motor próprio. É a segunda referência de paridade, ao lado do loopy.

**Como é feito:** uma tarefa por pedido à GhostCLI. GPTAstra escreve e outro modelo revisa a especificação e a qualidade antes da tarefa seguinte. A especificação vem do `config.json` oficial (`docs/motor-local/fase0-conta-memoria.md`) e das fontes conferidas (loopy MIT/Apache, qvac-grid Apache, LiteRT Apache).

| # | Tarefa | Estado |
| --- | --- | --- |
| 1 | `operacoes.rs`: sigmoid, silu, softplus, RMSNorm (e a variante 1+w), L2, softmax, matvec, maior diferença | feito |
| 2 | `especialistas.rs`: roteador (softmax sobre 256 → 8 maiores, empate no menor índice, renormalização por max(soma, 2^-14)), SwiGLU e especialista compartilhado com portão sigmoid | feito |
| 3 | `gdn.rs`: Gated DeltaNet com convolução curta de tamanho 4, g = -exp(A_log)·softplus(a+dt_bias), β = sigmoid(b), L2 em q e k, regra delta com estado 128×128 por cabeça, saída RMSNorm·σ(z) e mapa de cabeças V→K dependente do layout (GGUF h%16, safetensors h/2), com teste que falha se o layout for trocado | feito |
| 4 | `atencao.rs`: atenção cheia GQA (16/2 cabeças, dimensão 256), RoPE parcial de 25% e portão de saída sigmoid; indexador QSA (orçamento 2048, compressão 4; até 2051 tokens é denso) | feito |
| 5 | `hiperconexoes.rs`: 4 fluxos (pré: RMSNorm agrupada 1+w, portão sigmoid por fluxo e média; pós: res += 2σ(inject)·saída) | feito |
| 6 | `ngramas.rs`: hash da tabela (u64 mul/xor → i64 → resto com sinal; EOS reinicia; histórico atualizado depois da busca), portão σ(sgn·√\|dot\|) e convolução de dilatação 3, só na camada de índice 1 (a 2ª) | feito |
| 7 | `miniatura.rs`: Qwen4 em miniatura com pesos sorteados (semente fixa), passada completa e comparador que aponta a primeira camada diferente | feito |
| 8 | Teste de aceite: cada peça bate com diferença ≤ 0,001; os especialistas passam no teste separado; um erro posto de propósito é apontado na camada certa | feito: `tests/aceite_loopy.rs` compara a miniatura com a referência em CPU do loopy no mini-Qwen4 sintético (24 tokens, QSA densa e esparsa, PLE, MoE): maior diferença 0,0000022; erro plantado no MoE da camada 2 é apontado na marca 5 |
