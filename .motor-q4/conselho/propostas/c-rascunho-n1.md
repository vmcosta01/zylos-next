<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- Inventou que o candidato Fable-5 tem "nenhum benchmark" como fato do cartao? Não — correto, mas afirmou "LoRA rank 32, 1 época, roteadores congelados" sem fonte no material; o material só diz isso no PEDIDO, ok. Erro real: afirmou "MTP Q8_0 = 2,01 GB" e "cabeça ~2 B" como se fosse do Qwen4, mas omaterial diz "~2 B" e "2,01 GB em Q8_0" — correto. O erro grave: disse "aceitação ≥0,80 em prosa, ≥0,85 em código" como padrão medido em GPU, mas o material só dá 0,80–0,84 geral e 26–36% em prosa (n-gram), não 0,85 em código — número inventado.
- Inventou "GPQA ≥81,8% (padrão do Q4_K_M do QUASAR)" como meta de estado da arte, mas o material diz que o Q4_K_M deles empata com o original no GPQA (81,8%) — ok, mas a resposta tratou como meta sem dizer que é do Qwen3-4B/Gemma, não do Qwen4-35B.- Afirmou "DFlash2 em B200: 355 tok/s single-user, 4.050 tok/s batch 64" — material não traz esses números; inventou fonte arXiv 2612.17856 sem respaldo.
- Afirmou "EAGLE-3 aceita 3,76 tokens por verificação (Patrick B. Devaney)" — material não traz esse número nem autor.
- Afirmou "MTP em CPU i5-8400: 8,92 → 12,64 tok/s (×1,42)" — material traz, ok, mas a resposta usou como padrão para meta ≥1,4× sem distinguir CPU vs GPU.
- Deixou de fora: SoloSpec, QUASAR, SDS e AES como requisitos obrigatórios — citou só QUASAR e SDS de forma vaga, sem explicar SoloSpec (ligar/desligar LoRA por passada) e sem a receita completa das 4 etapas.
- Deixou de fora a faixa A/B/C/D com números de RAM/VRAM por faixa — só deu conclusão geral, sem dizer o que roda em 8 GB sem placa (modelo não cabe, precisa destilado) nem em 16 GB.
- Afirmou "DFlash2 block=16 atinge 1.116,3 tok/s (3,61×) no MATH-500" — material traz, ok, mas a resposta não distinguiu que é Qwen3.6-35B-A3B, não Qwen4.
- Inventou "accept length pooled 4,354 (T=1,0) / 4,664 (greedy)" para DFlash2 em Qwen4 — material traz, ok.
- Erro de conclusão: disse "o melhor é o MTP nativo, com n-max 2" sem considerar que o material mostra DFlash2 em 5090 laptop 374,4 tok/s vs MTP 315,8 — em GPU maior MTP perde, mas na 3050 6 GB não há medição, então conclusão é hipótese, não fato.- Não cumpriu o adendo: não disse como cada professor (Opus, Fable, Sonnet, GPT-6 Astra) entra em gerar/destilar/julgar/revisar com papéis distintos — só listou juiz/gerador/revisor de forma genérica, sem ligar ao SDS on-policy nem ao corpus PT.
- Não mencionou que o candidato Fable-5 tem "GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0" — omitiu requisito do pedido.
- Não tratou do risco de tela azul / trava de um processo por vez da RTX 3050 — omitiu restrição central do PC do usuário.
- Afirmou "81.5: 86% das palavras do rascunho foram aproveitadas, mas o modelo ficou mais lento" — material traz, ok, mas a resposta não usou isso para definir critério de falha (só velocidade decide).
- Inventou "DSpine: 5 camadas, block size 16, sliding window 8.192 tokens" — material traz, ok.
- Não explicou como fazer MELHOR que o candidato: só listou 5 pontos genéricos, sem dizer que ele tem LoRA só em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, 1 época — e que nós treinamos mais tensores.


— claude-opus-5-6 via GhostCLI · entrada 11787 / saída 1016 tokens

--- PROPOSTA ---
# Rascunho — proposta independente

## 0. Onde discordo do dossiê (muda o plano)

1. **"MTP é grátis" está errado.** O dossiê cita ele mesmo +0,37 GiB de VRAM e 2,01 GB em Q8_0. Numa 3050 de 6 GB, a cabeça MTP é a primeira candidata a sair da placa. Ela **tem que entrar no planejador 81.4**, não ficar de fora.
2. **Metas de aceitação do dossiê são de GPU de desktop.** Exigir ≥0,80 em prosa no PC do usuário é irreal — o próprio dossiê mede 26–36% em prosa com n-gramas. O portão tem que ser **tok/s (81.5)**, não aceitação.
3. **Ordem errada entre AES e rascunho.** A Etapa C corta metade dos tokens. Se medirmos o ganho do rascunho antes da AES, medimos contra uma linha de base inflada. **Rascunho se mede depois da AES.**
4. **O dossiê esquece o problema difícil.** Num modelo híbrido com 30 camadas GatedDeltaNet, voltar atrás não é de graça como num transformer puro: o estado recorrente precisa de snapshot por posição de rascunho ou recálculo. Isso, e não a escolha do rascunhador, é o trabalho.
5. **A tabela Engram é tratada como obstáculo.** Eu inverte: a tabela PLE/Engram (~20 B, camada 2) **já é um rascunhador de n-gramas de graça**, dentro do arquivo. Ela é o rascunho primário nas faixas A, B e C.
6. **"O melhor é o MTP nativo" é conclusão sobre o modelo dos outros.** Para o NOSSO, o movimento estado-da-arte é **treinar a cabeça MTP junto com o alvo em 4 bits** — ninguém publica rascunhador treinado contra o alvo já comprimido.

## 1. O que fazer

Rascunho em três camadas, tudo no mesmo processo (respeita a trava da placa):
- **Camada 0 — Engram como rascunhador.** Ler as linhas da tabela PLE para o sufixo atual e propor 4–8 tokens. Custo zero de parâmetro. Só vale em código, JSON, texto repetitivo.
- **Camada 1 — MTP nativo, profundidade 1–2**, quantizado em Q4 (não Q8), colocado pela regra 81.4.
- **Camada 2 — NOSSO rascunhador treinado.** Um LoRA SoloSpec sobre a cabeça MTP, ligado/desligado por passada, treinado por SDS com traços dos professores. Métrica de treino: **comprimento de aceitação**, não perplexidade.

Ordem: 81.1 (gabarito) → compressão QUASAR (Etapa A) → AES (Etapa C) → **só então** treinar o rascunhador (Etapa B/SDS) sobre o modelo já em 4 bits. Treinar rascunhador antes de comprimir joga aceitação no lixo.

## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h` | gabarito do Qwen4 em Rust (81.1) | Apache-2.0 |
| `litert_quantizer/.../auto_quant` | 81.6, busca de bits | Apache-2.0 |
| QUASAR-QAT | compressão 4 bits + política por grupo de 128 | Apache-2.0 |
| llama.cpp / MNN `ngram.hpp` | estrutura do cache de n-gramas (não o loop sem SIMD) | MIT / Apache-2.0 |
| EAGLE, DFlash2, DSpine, UBTree | **só a ideia** (árvore, bloco, limiar τ) | conferir no repositório antes de copiar linha |

Não copiar código de rascunhador publicado: todos são de outro tokenizer/alvo.

## 3. Número esperado e contra qual variante

**Meta no PC do usuário (faixa C), medido, não estimado:** ≥1,35× em código, ≥1,25× em matemática, ≥1,10× em prosa em português; aceitação por posição ≥0,60 (pos 1), ≥0,35 (pos 2), ≥0,15 (pos 3).

**Contra qual variante publicada:** o cartao `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` entra no top-5 da bancada **como está**, sem ajuste. Ele é hipótese, não resultado: LoRA rank 32, 1 época, roteadores congelados, **nenhum benchmark**. Nós fazemos melhor em cinco pontos: (a) publicamos a avaliação; (b) corpus dourado em português; (c) vários professores, não só Fable; (d) **treinamos a cabeça MTP**, que ele nem menciona; (e) destilamos com aceitação como alvo, não só qualidade.

## 4. Principal risco

**Rollback do estado recorrente.** Se o snapshot das 30 camadas GatedDeltaNet estiver errado, o sistema continua rápido e escreve texto errado — o pior tipo de defeito. Segundos: I/O da tabela Engram no SSD comendo o ganho (o dossiê marca como desconhecido); tela azul no meio de uma verificação.

## 5. Como provar na bancada

**Critério que falha se o trabalho estiver errado:** greedy, mesma semente, rascunho ligado vs desligado — a saída tem que ser **byte a byte idêntica** em 200 prompts. Qualquer divergência reprova, mesmo com tok/s ótimo.
Complementos: aceitação medida **por posição** (média pooled esconde que a posição 3 nunca é aceita); ≥20 medições com desvio (81.5); teste com rascunhador envenenado de propósito (deve custar ≤5%); custo de I/O do Engram medido separado; 81.2 e 81.3 sempre.

## 6. Faixas de máquina

- **A (8 GB, sem placa):** o modelo de 35 B não cabe. Roda o **irmão destilado** (nosso Qwen4 ensinando um modelo pequeno por SDS). Rascunho = só Engram/n-gramas. Sem promessa de velocidade.
- **B (16 GB, sem ou placa pequena):** alvo 4 bits com Engram no SSD, MTP em Q4 na RAM, profundidade 1. Ganho esperado 1,1–1,3×, só se a medição confirmar.
- **C (24 GB + 6 GB — PC do usuário):** especialistas divididos pela regra 81.4 com folga de 512 MB; MTP Q4 posicionado pelo mesmo planejador; Engram no SSD com cache. É aqui que a meta do item 3 vale.
- **D (32–64 GB, 12–24 GB):** MTP em Q8, profundidade até 3, árvore de rascunho viável. **É aqui que publicamos os números de estado daarte**, porque só aqui dá para comparar honestamente com DFlash2/DSpine.

## Professores e prova de estado da arte

| Modelo | Papel |
|---|---|
| **Opus 5.6** | juiz-chefe; português; promove versão |
| **Fable 5.2** | gera traços de código/depuração — mais que o candidato, e em português |
| **Sonnet 5.5** | revisa traços, escreve o corpus dourado PT, caça regressão |
| **GPT-6 Astra** | 2º juiz (código/matemática/agente) **e gerador de prompts onde o rascunho falha** |

Nenhum professor escreve a resposta final: eles **julgam a resposta do nosso modelo** (SDS on-policy). Prova de estado da arte = uma tabela pública na faixa C e na D: tok/s, aceitação por posição, corpus PT, GPQA/MATH/GSM8K, tokens por tarefa (AES), MB por ponto, regressões (60+240) e o teste byte-a-byte. Sem essa tabela, "estado da arte" é só manchete.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 11387 / saída 6326 tokens
