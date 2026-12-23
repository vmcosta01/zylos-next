<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-sonnet-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-sonnet-5-5):
VEREDITO: ERRO_GRAVE
- Faltou a faixa (A) e (B) com o que roda de fato: a resposta diz "não roda" / "ainda apertado", mas o pedido exigia dizer o que roda em cada faixa; não propõe modelo menor nem variante que caiba em 8/16 GB.
- Inventou "loopy" como segunda referência de paridade em 81.1 — o material fala em "um projeto quenão chegou a bater os resultados do original", sem nome loopy.- Troca de fonte: atribui a QUASAR "83% de aceitação, 3,46 tokens por passo" como se fosse do QUASAR-QAT; no material isso é do item 6 da seção 3 do qwen4-proprio, sem fonte QUASAR explícita — e a resposta usa 0,80–0,84 de g020a sem distinguir.
- Erro de número: diz "arquivo ≤10% maior que 4 bits plano após 81.6" — o material diz "arquivo no máximo 10% maior" em relação à receita de 4 bits por igual, não "4 bits plano"; e mistura com o critério de 81.6 que é "muda menos as respostas do que a de 4 bits por igual".- Conclusão não sustentada: "MTP é nosso primeiro rascunho, não o fim; vamos melhorá-lo com SoloSpec, n-gram da camada 2 e destilação própria" — o material não liga SoloSpec nem n-gram da camada 2 ao MTP; SoloSpec é adaptadores LoRA por passada, n-gram é Engram/PLE da camada 2.
- Faltou cumprir o requisito de dizer como cada professor entra em gerar/destilar/julgar/revisar com métrica de estado da arte por professor: só lista papéis genéricos, sem o que medir para provar SOTA por modelo.
- Erro: "n-gram da camada 2 como fallback barato" — o material de n-gram é cache de tokens recentes (MNN), não a tabela Engram da camada 2; confunde os dois.
- Não respondeu "de quem copiar" para o rascunho em si: cita QUASAR/SDS/AES/SelfForge/LiteRT, mas não cita EAGLE/DFlash2/ANPD como fontes de cópia com licença, só como comparação.
- Número inventado: "velocidade baixa (~9–13 tok/s com MTP em CPU similar, medido em i5-8400)" — o material dá 8,92 → 12,64 tok/s no i5-8400, não 9–13 como faixa genérica para 8 GB.
- Faltou o item 81.7 na ordem/proposta principal: menciona só 81.1–81.6 e 81.8, sem o ganho de leitura de 8 mil palavras ≥15% e sem o limite de 256 palavras na CPU.

— claude-sonnet-5-5 via GhostCLI · entrada 12614 / saída 643 tokens

--- PROPOSTA ---
**Proposta de rascunho — transformar nosso Qwen4-35B-A3B em estado da arte**

**(1) O que fazer**

Pegar o Qwen4-35B-A3B oficial (35 B totais, 3 B ativos por token, 40 camadas: 30 Gated DeltaNet recorrentes e 10 atenção esparsa com janela de 2.048 tokens, 256 especialistas por camada com 8 ativos + 1 compartilhado, tabela Engram ~20,5 B na camada 2, cabeça MTP de 1 camada ~2 B) e transformá-lo em nosso próprio modelo em 4 bits, rodando em nosso motor Rust (zylos). Não embarcar o LiteRT direto: é C++ e não atende bem Windows + RTX 3050 de 6 GB.

Ordem de trabalho:
- **81.1:** gabarito lento em Rust do Qwen4, segunda referência de paridade ao lado do loopy, para conferir camada por camada.
- **81.2 e 81.3:** alarmes de regressão (32 próximas palavras, repetição, memória, conversa limpa).
- **Etapa A (QUASAR, Apache-2.0):** comprimir para 4 bits com destilação, estendendo a especialistas e roteador MoE (o código público não cobre MoE). Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; especialistas em 4 bits ou menos; rotação Hadamard opcional.
- **Etapas B (SDS) e C (AES) juntas:** treino on-policy com freio e reforço por tamanho (resposta curta como régua), com dados gerados pelos professores GhostCLI.
- **Etapa D (SelfForge):** laço noturno com portões (60 tarefas + 240 de regressão); promoção só se passar.
- **Rascunho:** cabeça MTP nativa como primeiro rascunhador (SoloSpec), n-gram da camada 2 como fallback barato, planejador **81.4** para colocar grupos de especialistas na RTX 3050 com folga de 512 MB; busca automática de bits **81.6** (começa em 4 bits, devolve 8 só em partes frágeis); arquivo que não se estraga **81.8** (gravação provisória + troca atômica).

**(2) De quem copiar (repositório/artigo, licença)**

- **QUASAR-QAT** (arXiv 2608.13966, Apache-2.0) para compressão 4 bits.
- **SDS** (arXiv 2608.07935) e **AES** (arXiv 2611.11901) para treino e controle de raciocínio.
- **SelfForge** (ficha) para laço com portões.
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; dados CC-BY-4.0) como espelho de LoRA rank 32, mas vamos além: nossos próprios traços via GhostCLI, vários professores, português, mais tensores treinados (incluindo roteador) e avaliação publicada.
- **google-ai-edge/litert** (Apache 2.0) apenas como referência para o gabarito Rust (81.1), não para usar direto.

**(3) Número esperado e contra qual variante publicada**

Contra o candidato banyohavlusu23 (top-5 da bancada, sem benchmarks no cartão) e contra o MTP nativo puro (aceitação ~0,80–0,84, speedup ~1,4× em CPU medido).

Esperado, medido no PC do usuário: aceitação de rascunho ≥0,80 em português/código; speedup efetivo ≥1,4× sobre baseline sem rascunho; GPQA ≥81,8% (padrão QUASAR Q4_K_M); accept length ≥4,5 em GSM8K/MATH-500; arquivo ≤10% maior que 4 bits plano após 81.6; zero regressões nas 60 + 240 tarefas. Não prometo 3× ou 3,6×: esses números são de B200/H200 em BF16 e não se transferem para uma 3050 de 6 GB.

**(4) Principal risco**

Destilação com dados só em inglês piorar o português — por isso o corpus dourado em português é portão de promoção. Outro risco grave: encher os 6 GB da RTX 3050 (placa já causou tela azul; trava de um processo por vez). O planejador 81.4 com folga de 512 MB é obrigatório. Não há medição prévia no i5-13420H + 3050 6 GB; todos os números publicados são de outros hardwares.

**(5) Como provar na bancada (critério que falharia se o trabalho estivesse errado)**

Medir tok/s no i5-13420H + RTX 3050 6 GB, com e sem rascunho, em prosa, código e matemática. Falha se speedup <1,4× ou se aceitação cair mais de 5 pontos (ou um desvio padrão) nas 20 medições (81.5). 81.2 reprova se a lista das 32 próximas palavras mudar além do limite, o texto se separar antes da oitava palavra, houver repetição, velocidade cair >7% ou memória crescer >256 MB. 81.3 exige mesma resposta em duas conversas seguidas sem fechar o programa. 81.8 exige que interrupção de gravação em qualquer ponto deixe arquivo utilizável. 81.1 exige que o gabarito Rust aponte a primeira camada divergente e capture erro posto de propósito. Juízes GhostCLI revisam dados, código e qualidade; avaliação publicada com portões.

**(6) O que roda em cada faixa de máquina**

- **(A) 8 GB RAM, sem placa:** não roda o Qwen4 inteiro (35 B em 4 bits + Engram ultrapassam a RAM). Só CPU AVX2, rascunho leve/n-gram ou versão muito enxuta; velocidade baixa (~9–13 tok/s com MTP em CPU similar, medido em i5-8400). Não é o alvo.
- **(B) 16 GB, sem placa ou placa pequena:** ainda apertado. CPU ou GPU pequena com offloading pesado para SSD; lento. MTP nativo ajuda (×1,2–1,4). Não é o foco.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** alvo. Motor Rust carrega modelo em 4 bits, Engram no SSD sob demanda, planejador coloca especialistas quentes na 3050 (folga 512 MB), resto na RAM. MTP nativo como rascunho (um processo por vez na placa). Esperado: speedup ≥1,4× real, medido.
- **(D) 32–64 GB + placa de 12–24 GB:** cabe mais na placa; rascunhos separados (DFlash2/EAGLE) ficam viáveis e batch maior aumenta o speedup. Não é o alvo do zylos, mas serve de referência de teto.

**Papéis dos professores GhostCLI:** Opus 5.6 = juiz principal (qualidade, português, regressão; decide promoção); Fable 5.2 = gera prompts, traços de código e casos de teste; Sonnet 5.5 = revisora de código e consistência; GPT-6 Astra = segundo juiz em domínios diferentes (código, matemática, agente).

**Discordo do dossiê em três pontos.** Primeiro: dizer que “o melhor é MTP nativo com n-max 2” trata o baseline como destino. MTP é nosso primeiro rascunho, não o fim; vamos melhorá-lo com SoloSpec, n-gram da camada 2 e destilação própria. Segundo: descartar DFlash2/EAGLE apenas por causa da VRAM de 6 GB ignora que seus princípios (bloco inteiro, árvore de tokens) podem inspirar nosso rascunho leve, sem copiar números de datacenter. Terceiro: afirmar que não há o que medir em português. Vamos criar o corpus dourado em português como portão, porque destilação só em inglês pode quebrar nosso idioma.

Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 11763 / saída 8112 tokens
