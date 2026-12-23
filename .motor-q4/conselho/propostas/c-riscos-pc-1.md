<!-- modelo: gpt-6-astra -->
# Riscos do PC — o nosso Qwen4-35B-A3B a ~4 bits

## 1. O que fazer

O risco maior não é velocidade: é **não caber**. 56,8 B × 4 bits ≈ 28,4 GB de pesos, contra 23,7 GB de RAM e 6 GB de VRAM. A tabela Engram sozinha é ~20 B (~10 GB a 4 bits, 11,52 GB em IQ4_NL). Portanto:

1. **Corpo em RAM, Engram no SSD.** Backbone quantizado em RAM; tabela PLE só na camada 2, lida sob demanda do NVMe com cache das linhas mais usadas. Nenhum artefato publicado cabe inteiro — o menor, IQ2_XXS de 13,7 GB, ainda exige 11,52 GB de PLE em disco.
2. **GPU por trava, um processo por vez.** RTX 3050 Laptop 6 GB (sm_86) com histórico de tela azul: só entra via trava, com folga de 512 MB (81.4) e conferência pós-carregamento. Se a trava falhar, o motor cai para CPU sem travar.
3. **Motor em Rust puro, AVX2.** Sem AVX-512/AMX no i5-13420H. Precisão mista: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Rascunho MTP só liga se a medição no PC confirmar (81.5).
4. **F81 primeiro:** 81.1 (gabarito Rust, segunda referência ao lado do loopy) antes de qualquer otimização; 81.2/81.3 como alarmes; 81.4/81.8 junto com o motor; 81.5/81.6/81.7 só se a medição mostrar ganho.

## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0): destilação + escolha de corte por grupo de 128 pesos. Falta estender ao MoE (especialistas e roteador não estão cobertos).
- **LiteRT do Google** (Apache 2.0, `bb5f52c3`): referências de conferência do Qwen4 (`trtllm/*_reference.h`, `ple_tail.h`), `moe_placement.h` (81.4), `nvguard.toml` (81.5), `auto_quant` (81.6), `persistent_weight_cache.cc` (81.8). Não colocar o LiteRT dentro do zylos — é C++, e no Windows a parte Rust não usa a placa NVIDIA.- **llama.cpp / GGUF**: caminho de referência para o formato e a tabela separada via `--ple`.
- **SelfForge**: laço de portões (60 tarefas + 240 de regressão). **SDS** e **AES** (Swift-Qwen4): ensinar sem esquecer e pensar menos.

## 3. Número esperado e contra qual variante

**Contra o candidato prioritário `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; **sem benchmarks no cartão**).
Esperado: **1–5 tok/s em CPU** no PC real (não em B200/H100), com pico de RAM ≤ 23,7 GB e VRAM ≤ 6 GB com folga. Vencemos se publicarmos números medidos no PC que ele não tem: KLD/PPL por camada, aceitação do rascunho (81.5), tok/s, e portões de qualidade. Ganho de velocidade só conta se a medição no PC confirmar — os números do Google são ponto de partida, não promessa.

## 4. Principal risco
**O Engram no SSD travar a leitura** (latência de página/PCIe ~1 ms por fetch) e a **tela azul da placa** se a trava falhar. Se a tabela não couber em cache, cada token paga o SSD; se a GPU for usada por dois processos, o sistema cai. Mitigação: cache de linhas quentes, trava única, e fallback CPU automático.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **81.1** — motor e gabarito rodam a mesma entrada; erro posto de propósito deve ser apontado na camada certa, dentro do erro máximo definido antes (0,001). **81.2** — duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito é reprovada. **81.3** — mesma pergunta em duas conversas seguidas dá a mesma resposta. **81.4** — uso real de VRAM no máximo 10% diferente do previsto. **81.5** — 20 perguntas repetidas não disparam alarme; piora de 10 pontos posta de propósito dispara. **81.8** — interromper a gravação em vários pontos sempre deixa um arquivo inteiro.

## 6. O que roda em cada faixa

- **(A) 8 GB de RAM sem placa:** só backbone sem PLE, quantização mais agressiva (IQ2/IQ3), contexto curto, sem KV q8_0. Engram no SSD, leitura lenta.
- **(B) 16 GB sem placa ou placa pequena:** backbone em RAM, Engram no SSD, GPU só se houver trava e folga. KV q8_0 limitado.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Corpo em RAM, Engram no SSD, especialistas quentes na placa via trava, 81.4/81.5/81.6/81.8 ativos.
- **(D) 32–64 GB, placa de 12–24 GB:** corpo + parte da tabela em RAM/VRAM, KV maior, rascunho MTP mais agressivo, busca de bits por parte (81.6) com mais folga.
## Professores GhostCLI e como vencer o Fable-5

- **Opus 5.6 / Fable 5.2:** geram traços de código e raciocínio; Opus julga e decide promoção de checkpoints.
- **Sonnet 5.5:** revisa e corrige saídas, destilação on-policy (aluno gera, professor corrige), triagem de regressão.- **GPT-6 Astra:** juiz independente, raciocínio e matemática, avaliação de português.- **Nemotron 3.5 Super 120B:** juiz de larga escala em lote.

Vencemos o candidato porque: nossos próprios traços via GhostCLI (não só `fable-5-coding-and-debugging-traces`), vários professores (não só Fable 5), português como portão, mais tensores treinados (também roteadores e tabela Engram, não só atenção + GatedDeltaNet + especialista compartilhado) e avaliação publicada. Medimos: KLD/PPL por camada, aceitação do rascunho, tok/s no PC real, pico de RAM/VRAM e estabilidade (100 edições sem arquivo corrompido, 24/24 testes de stop/loop, zero tela azul em sessão longa).

**Discordância com o dossie:** o dossie trata "cabe em 23,7 GB" como possível com offload; a aritmética (28,4 GB de pesos) mostra que só o backbone cabe, e o Engram é obrigatório no SSD — não é opção, é o desenho.

— gpt-6.3-astra via GhostCLI · entrada 10152 / saída 1678 tokens
