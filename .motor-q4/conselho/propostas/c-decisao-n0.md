<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-sonnet-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-sonnet-5-5):
VEREDITO: ERRO_GRAVE
- Fato inventado: "cabeça de decisão leve" e "cabeça de decisão dentro do próprio Qwen4" — material não descreve cabeça de decisão no Qwen4; pplx-decider/Clef são modelos separados, e o pedido não define essa cabeça.
- Número errado: "corte de confiança 0,9, zero erros retidos" — material diz 840/824tickets sem nenhum erro (não é 0,9 universal nem "zero erros retidos" como meta do Qwen4); 0,9 é do Nemotron 3.5 Decision 8B, não do nosso modelo.
- Fonte trocada: "Decision Index geral ≥ 68,09 (referência publicada do pplx-decider-v1.2)" — 68,09 é do v1.2 joint, mas o material não garante que seja "geral" comparável ao Qwen4; resposta trata como meta direta sem ressalva.
- Conclusão não sustentada: "Qwen4 já cabe: ~28–30 GB com tabela Engram no SSD" — 28–30 GB é só pesos a 4 bits; material diz apertado contra 23,7 GB RAM e Engram ~20,5B (~10 GB a 4 bits) separada; não prova que "cabe" sem troca SSD/RAM.
- Faltou: requisitos obrigatórios do adendo — SoloSpec, QUASAR, SDS, AES, MTP, --ple, KV q8_0, LoRA rank 32/1 época do candidato, e faixas A-D com detalhes de Engram/SSD; resposta cita mas não detalha SoloSpec nem QUASAR como exigido.
- Erro: "roteador, atenção, especialista compartilhado e embeddings em 8 bits; os 256 especialistas em 4 bits" — material diz roteador, atenção, especialista compartilhado e embeddings em 8 bits, mas não confirma "256 especialistas" como unidade de quantização (são por camada).

— claude-sonnet-5-5 via GhostCLI · entrada 14916 / saída 435 tokens

--- PROPOSTA ---
**Proposta de decisão: transformar nosso Qwen4-35B-A3B em estado da arte**

**1. O que fazer**

Não comece por “o que cabe no PC”. O Qwen4-35B-A3B já cabe: ~3 B ativos por token, pesos a 4 bits (~28–30 GB) com a tabela Engram (~20,5 B) no SSD e apenas as linhas usadas em cache. O objetivo é **transformar nosso próprio modelo e motor** num sistema estado da arte, usando os professores da GhostCLI, e bater o candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`.

Ordem de trabalho:
1. **81.1 (gabarito Rust):** escrever no Rust uma versão lenta e simples do Qwen4 (memória de camadas, atenção esparsa, escolha de especialistas, fórmula da tabela de sequências) para conferir o motor rápido. É a segunda referência de paridade, ao lado do loopy.
2. **Etapa A (QUASAR estendido ao MoE):** comprimir para 4 bits por destilação (modelo original como professor), escolhendo o melhor “corte” por grupo de 128 pesos. Estender ao MoE: roteador, atenção, especialista compartilhado e embeddings em 8 bits; os 256 especialistas em 4 bits ou menos. Rotação Hadamard opcional antes de comprimir.
3. **Etapas B e C (SDS + AES):** SDS para ensinar português, ferramentas e estilo do zylos sem esquecer o resto; AES para encurtar respostas (a mais curta vira régua; só hesitações depois dela são desestimuladas).
4. **Etapa D (SelfForge):** laço noturno com tarefas reais, conferência de verdade (compila, testa, mede), promoção só se passar nos portões.
5. **SoloSpec / MTP:** usar a cabeça MTP de 1 camada como primeiro rascunhador; ligar/desligar por medição de velocidade no PC, não por achismo.
6. **F81 restante:** alarmes de regressão (81.2), conversa limpa (81.3), planejador de placa (81.4), regra justa do rascunho (81.5), busca automática de bits por parte (81.6), leitura longa mais rápida (81.7), arquivo atômico com SHA-256 (81.8).

**Como cada professor entra:**
- **Opus 5.6:** juiz final e arquiteto. Define o gabarito 81.1, aprova promoção de versão, julga abstenção e revisa traces difíceis.
- **Fable 5.2:** professor de código. Gera traços de programação (base do candidato, mas nós ampliamos).
- **Sonnet 5.5:** juiz rápido e revisor. Triagem barata de itens, gera pares SFT/DPO, propõe 3 mudanças ranqueadas com antes/depois, custo e “o que não fazer”.
- **GPT-6 Astra:** professor de raciocínio e revisor cruzado. Gera cadeias de pensamento curtas (AES) e detecta viés do juiz principal.
- **GhostCLI:** orquestrador. Roda os professores, coleta traços e mede tudo localmente.

**2. De quem copiar (repositório / artigo, licença)**

- **QUASAR-QAT** (Apache-2.0; artigo 2608.13966): compressão 4 bits por grupo de 128 pesos. Copiar a ideia, não o código cego, pois cobre apenas atenção e MLP densos; especialistas e roteador do MoE teremos de estender.
- **SDS** (artigo 2608.07935) e **AES** (artigo 2611.11901): destilação on-policy e controle de raciocínio. Base das etapas B e C.
- **SelfForge** (ficha do material): loop noturno com portões e adaptador LoRA. Base da etapa D.
- **banyohavlusu23/…-Fable-5-Coding-Distilled-GGUF** (Apache-2.0): **candidato a bater, não modelo a copiar**. Usa LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0), GGUF sem tabela Engram (`--ple`), KV q8_0, **sem benchmarks**. Vamos além: vários professores, português, mais tensores treinados (incluindo roteadores e tabela Engram) e avaliação publicada.
- **pplx-decider-v1.3 / Clef** (Apache-2.0): copiar apenas o padrão de cabeça de decisão (`choice`/`noul`/`score`, um forward, zero tokens de saída). **Não** copiar como modelo separado (49 GiB, inviável no alvo).
- **google-ai-edge/litert** (Apache-2.0): usar apenas como referência para o gabarito Rust (81.1). **Não** embarcar no zylos: é C++, quebra a regra de tudo em Rust e no Windows não usa a NVIDIA pelo caminho direto.

**3. Número esperado e contra qual variante publicada**

- **Qualidade:** Decision Index geral ≥ 68,09 (referência publicada do pplx-decider-v1.2) e publicar nossos benchmarks contra o candidato banyohavlusu23, que tem zero no cartão.
- **Abstenção:** corte de confiança 0,9, zero erros retidos, ECE calibrado por tarefa (não limiar fixo).
- **Velocidade:** leitura de 8 mil palavras ≥ 15% mais rápida no PC do usuário (81.7), com as mesmas respostas. Ganho só conta se medido lá.
- **Memória:** uso real da placa ≤ 10% diferente do previsto (81.4); arquivo do modelo com SHA-256 antes do primeiro uso (81.8).

**4. Principal risco**

Destilar com professores em inglês e quebrar o português, ou comprimir o MoE a 4 bits e perder qualidade do roteador de especialistas e da tabela Engram, sem ter medição local para provar o contrário. Números de nuvem (Groq, Gemini) são ponto de partida, não promessa.

**5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)**

O trabalho está errado se qualquer item da F81 falhar:
- **81.1:** cada peça bate com o gabarito Rust dentro do erro definido antes (ex.: 0,001 em precisão normal); erro posto de propósito é apontado na camada certa.
- **81.2:** alarme palavra por palavra (32 próximas palavras). Reprova se a lista muda além do limite, texto se separa antes da oitava palavra, entra em repetição, velocidade cai > 7% ou memória cresce > 256 MB.
- **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa, deve dar mesma resposta.
- **81.4:** nenhum plano simulado invade a folga de 512 MB; no PC, uso real ≤ 10% diferente do previsto.
- **81.5:** só reprova o rascunho se a queda passar de 5 pontos ou da variação normal medida no nosso modelo.
- **81.6:** busca de bits por parte muda menos as respostas que 4 bits uniforme, com arquivo no máximo 10% maior.
- **81.7:** leitura de 8 mil palavras ≥ 15% mais rápida no PC do usuário, mesmas respostas.
- **81.8:** interromper gravação em vários pontos, inclusive na troca atômica, deixa sempre um arquivo inteiro e utilizável.

**6. O que roda em cada faixa de máquina**

- **(A) 8 GB RAM, sem placa:** só CPU. Quantização agressiva (4 bits ou menos), tabela Engram no SSD sem cache grande, cabeça de decisão leve, sem rascunho MTP pesado. Roda, mas lento; não é o alvo.
- **(B) 16 GB, sem placa ou placa pequena:** CPU (talvez iGPU), 4 bits, parte da tabela Engram em RAM, rascunho leve opcional. Bom para testes, não para estado da arte.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Motor Rust AVX2 + RTX 3050 6 GB (um processo por vez, trava respeitada). Especialistas quentes na placa; resto na RAM/SSD; tabela Engram no SSD com cache das linhas mais usadas; cabeça de decisão dentro do próprio Qwen4; MTP/SoloSpec como rascunho só se a medição local confirmar ganho; busca automática de bits por parte (81.6).
- **(D) 32–64 GB + placa 12–24 GB:** mais especialistas na placa, menos troca com SSD, treino local de LoRA possível, vários professores em paralelo, rascunho MTP ligado por padrão se a medição confirmar.

**7. Discordâncias do dossiê**

- Discordo que a “decisão” principal seja roteador de modelos ou cascata pequeno→grande. No PC local com um único modelo, o “rho” é ~1; a cascata não paga por custo, só por qualidade, e não é o foco. O foco é transformar nosso Qwen4.
- Discordo em copiar o pplx-decider como modelo separado (49 GiB). Copiamos apenas o padrão de cabeça (`choice`/`noul`/`score`) dentro do próprio Qwen4, um forward, zero tokens de saída.
- Discordo em congelar roteadores, como faz o candidato. Vamos treinar roteadores e tabela Engram: mais tensores treinados, não menos.
- Discordo em usar números de nuvem como promessa. Ganho de velocidade só conta se a medição no PC do usuário confirmar.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 13562 / saída 5609 tokens
