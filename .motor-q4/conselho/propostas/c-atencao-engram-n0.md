<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-sonnet-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-sonnet-5-5):
VEREDITO: ERRO_GRAVE
- Inventou "Q4_K_M do QUASAR em tarefas tipo GPQA" como comparador: o material diz que o Q4_K_M empata com o original no GPQA (81,8%), mas não atribui isso ao QUASAR nem como variante publicada de referência; a comparação esperada era contra o candidato prioritário banyohavlusu23.
- Afirmou "30 camadas GDN em CPU AVX2" como decisão no PC-alvo, mas o material não mede isso: o dossie diz que o flash-linear-attention não roda na RTX 3050 (SM86) e que nenhum benchmark mede a atenção híbrida isolada no PC-alvo; a afirmação de CPU primária é inferência, não fato do material.- Troca de fonte: atribui a "dossie" a afirmação de que o candidato "entra no top-5 da bancada" como se fosse do dossie, quando o pedido original (usuário, 19/12 01:53Z) é quem diz isso; o dossie não contém essa frase.
- Faltou o número central do candidato prioritário: LoRA BF16 rank 32, 1 época, KV q8_0, sem tabela Engram (--ple) — a resposta só cita rank 32 e KV q8_0, omitindo 1 época e a ausência da Engram, que é o ponto de comparação.
- Faltou o número de aceitação do MTP do QUASAR (83%, 3,46 tokens/passo) e a política de precisão completa (roteador/atenção/compartilhado/embeddings em 8 bits, só os 256 experts em 4 bits) como receita esperada, não só como exemplo.
- Afirmou "cache LRU" para a Engram no PC-alvo sem fonte: o material só menciona cache LRU de 1.536 slots como hipótese não medida, não como decisão do plano.
- Não citou que o estado recorrente total é ~60 MiB (2 MiB/camada) e que o KV QSA é 10,7 KiB/token em Q8_0 (~1,46 GB a 128K) — números que sustentam a viabilidade em 6 GB.
- Não mencionou que o ple_conv1d e ssm_beta/ssm_alpha devem ficar em BF16 (não só 8 bits) em todos os tiers, como o dossie afirma.


— claude-sonnet-5-5 via GhostCLI · entrada 10128 / saída 528 tokens

--- PROPOSTA ---
**Proposta: atenção-engram — transformar o nosso Qwen4-35B-A3B em 4 bits**

Sou conselheiro independente. Minha posição: o objetivo não é encaixar um modelo pronto no PC do usuário, mas construir o nosso próprio Qwen4-35B-A3B em 4 bits, com motor próprio em Rust e modificações nossas, usando os modelos da GhostCLI como professores e juízes.

**(1) O que fazer**

Seguir a receita do documento de 19/12 em quatro etapas. Etapa A (QUASAR): comprimir para 4 bits com destilação, estendendo ao MoE (especialistas e roteador, que o QUASAR original não cobre). Etapa B (SDS): treino on-policy, onde o próprio modelo é professor e aluno, com um “freio” que corrige erros iniciais, para ensinar português, ferramentas e estilo zylos sem esquecer o resto. Etapa C (AES): reforço que encurta o raciocínio, mantendo a atenção colada ao original em tarefas longas. Etapa D (SelfForge): laço noturno com tarefas reais do zylos, confirmação real (compila, testa, mede) e promoção de peso só passando nos portões.

Em paralelo, construir o motor em Rust (F68/F81): tabela Engram lida do SSD com cache, estado recorrente salvável, atenção esparsa com indexador de 2.048 tokens, precisão mista por tensor, adaptadores LoRA ligáveis/desligáveis (SoloSpec), cabeça MTP como primeiro rascunhador, gabarito Rust (81.1), alarme palavra por palavra (81.2), conversa limpa (81.3), planejador de placa (81.4), regra justa de rascunho (81.5), busca automática de bits (81.6), leitura agrupada por especialista (81.7) e arquivo que não se estraga (81.8).

**(2) De quem copiar**

- QUASAR-QAT (Apache-2.0) e artigos 2608.13966 (QUASAR), 2608.07935 (SDS), 2611.11901 (AES): base da compressão e do treino.
- banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0): referência de arquitetura (LoRA rank 32, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0), não de qualidade, pois não tem benchmarks publicados.
- DSFFGFG456/fable-5-coding-and-debugging-traces (CC-BY-4.0): exemplo de dados de traço.
- google-ai-edge/litert (Apache-2.0): apenas como referência de gabarito e memória; não copiar código C++ para o motor Rust.
- llama.cpp: referência de medição de --ple, não motor de destino.

**Como cada professor GhostCLI entra:** Opus gera dados SFT/DPO e julga qualidade final; Fable gera traços próprios de coding/debugging e raciocínio; Sonnet revisa código Rust e gera traços estruturados; GPT-6 Astra faz revisão independente e atua como juiz nos portões do SelfForge.

**(3) Número esperado e contra quem**

Esperado: PPL menor em português e inglês que o candidato prioritário; tok/s real no PC-alvo com tabela no SSD; taxa de aceitação MTP alta sem perda de velocidade; KLD por camada vs BF16 baixo; arquivo no máximo 10% maior que 4 bits uniforme. Contra quem: contra o candidato banyohavlusu23 (Fable-5-Coding-Distilled) e contra Q4_K_M do QUASAR em tarefas tipo GPQA. Prova de estado da arte: avaliação publicada, não só cartão do modelo.

**(4) Principal risco**

A tabela Engram (~20,5B, 16 lookups/token) em SSD NVMe com i5-13420H e RTX 3050 6GB pode ser um gargalo de IOPS muito maior do que o dossie admite (ele cita 0,5%–3% em outro hardware). Além disso, flash-linear-attention não roda na RTX 3050 (SM86), então as 30 camadas Gated DeltaNet não terão aceleração de placa confiável; o motor deve tratar a CPU AVX2 como caminho primário. Destilação só em inglês pode matar o português.

**(5) Como provar na bancada (critério de falha)**

O trabalho está errado se: o gabarito Rust (81.1) divergir do motor rápido em mais de 0,001 em alguma camada; o alarme palavra por palavra (81.2) reprovar uma compressão exagerada; a conversa limpa (81.3) não for determinística; a busca de bits (81.6) deixar o arquivo >10% maior ou mudar mais as respostas que o 4 bits uniforme; o rascunho MTP (81.5/81.7) não acelerar a leitura de 8k tokens em pelo menos 15% no PC do usuário; ou o pico de RAM/VRAM invadir a folga de 512 MB planejada (81.4). Números do Google são ponto de partida, não promessa: só conta o que medir no PC.

**(6) O que roda em cada faixa**

(A) 8 GB RAM, sem placa: apenas CPU. Não roda o Qwen4 completo de forma útil. Pode rodar o gabarito miniatura (81.1) e versões com offload agressivo para SSD, muito lento.

(B) 16 GB, sem placa ou placa pequena: CPU AVX2, tabela Engram no SSD/RAM, partes do modelo na memória. Sem placa, decode lento. Com placa pequena (ex. 4 GB), o planejador (81.4) coloca poucos experts na placa; maioria fica na RAM.

(C) 24 GB + placa 6 GB (PC do usuário): alvo. Motor Rust com tabela no SSD e cache LRU, estado recorrente em RAM, 30 camadas GDN em CPU AVX2, 10 camadas QSA com indexador, planejador decide o que vai para os 6 GB da 3050 (folga 512 MB), busca automática de bits (roteador, ple_conv1d, ssm_beta/ssm_alpha em 8 bits; especialistas em 4 bits), arquivo seguro (81.8), alarmes (81.2, 81.3).

(D) 32–64 GB + placa 12–24 GB: mais experts na placa, mais cache da Engram em RAM/VRAM, mais tensores em 8 bits, MTP mais agressivo, possível fine-tune local.

**Discordo do dossie quando:**

1. Ele aponta o llama.cpp com --ple como “o melhor hoje”. Para nós é apenas referência de medição; o motor deve ser próprio em Rust, senão quebramos a regra do zylos.
2. Ele trata custos de I/O da Engram (0,5%–3%) como confiáveis. São medições de outro hardware; no PC-alvo podem ser muito maiores e não devem guiar o planejamento sem medição local.
3. Ele afirma que o candidato prioritário “entra no top-5 da bancada”. Sem benchmarks publicados, não há como afirmar posição; é referência de arquitetura, não de qualidade comprovada.
4. Ele foca em “o que cabe no PC”. O foco correto é transformar o nosso Qwen4, não encaixar um modelo pronto.

Ganho de velocidade só conta se confirmado no PC do usuário; números do Google são ponto de partida.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 8898 / saída 7205 tokens
