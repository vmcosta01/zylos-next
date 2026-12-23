<!-- modelo: gpt-6-astra -->
# Decisão: o roteador que decide quando pensar, quando responder e quando calar

## (1) O que fazer

Não criar um "modelo de decisão" separado. Criar **três decisões em camadas, todas dentro do nosso Qwen4-35B-A3B em 4 bits**:

1. **Roteador de especialistas (dentro do MoE):** top-8 de 256 + 1 compartilhado, mantido em BF16, com busca de bits por parte (81.6) — começa tudo em 4 bits, devolve 8 bits só às partes frágeis, medido pelo alarme 81.2.
2. **Cabeça de decisão (um forward, zero tokens de saída):** sobre o hidden state do último token, devolve `choice` / `noul` / `score` com probabilidades por opção. É a decisão "responder / não sei / escalar para o juiz".
3. **Gate de confiança calibrado por tarefa:** corte de confiança medido no nosso modelo (não fixo 0,9), com abstenção como saída de primeira classe. Se a confiança cair, o sistema pede esclarecimento, fica calado ou escala — nunca inventa.

A cascata pequeno→grande **não é econômica no PC** (rho ≈ 1, um único modelo carregado). Ela só entra por qualidade: o rascunho MTP (cabeça de 1 camada, 83% de aceitação, 3,46 tokens/passo no QUASAR) decide quando adiantar texto, e a regra 81.5 decide ligar/desligar o rascunho pela velocidade medida, não pela aceitação.**Ordem:** 81.1 (gabarito Rust, segunda referência ao lado do loopy) → 81.2/81.3 (alarmes) → 81.4/81.8 (planejador da placa + arquivo atômico) → 81.5/81.6 → 81.7. Sem 81.1, nenhuma decisão do roteador é verificável.
## (2) De quem copiar
- **pplx-decider-v1.3** (base Qwen3.8-27B, Apache-2.0): o desenho da cabeça `choice`/`noul`/`score`, um forward, zero tokens de saída. Decision Index 62,30 → 68,09 (v1.1 → v1.2 joint).
- **Clef** (Cloudflare, Apache-2.0): um logit por opção permitida, softmax por pergunta, sem geração de texto livre.
- **QUASAR-QAT** (Apache-2.0): compressão 4 bits com destilação; estender ao MoE (especialistas e roteador, que o código deles não cobre).
- **SDS + AES** (artigos 2608.07935 e 2611.11901): SDS para ensinar sem esquecer (93% vs 53% de retenção); AES para pensar menos sem errar mais (7B: 74,1% → 75,2% com 47% menos texto).
- **LiteRT** (Google, Apache-2.0): gabarito de referência 81.1, planejador 81.4, regra do rascunho 81.5, busca de bits 81.6, leitura agrupada 81.7, arquivo atômico 81.8.
- **SelfForge**: laço de auto-melhoramento com portões (60 tarefas + 240 de regressão).

## (3) Número esperado e contra qual variante publicada
- **Contra o candidato banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0, LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados CC-BY-4.0, GGUF sem Engram via `--ple`, KV q8_0, **sem benchmarks**): ele entra no top-5 da bancada. Nosso alvo: **bater o Decision Index 68,09 do pplx-decider-v1.2** com avaliação publicada, e vencer em português, com vários professores e mais tensores treinados.
- **Contra o pplx-decider-v1.3:** Decision Index geral 68,09; Knowledge 56,3; Tools 84,4.
- **Contra o cascade-router:** rho > 3,37 para a cascata pagar; no PC, rho ≈ 1, então a meta é qualidade, não custo.- **Contra o Nemotron 3.5 Decision 8B:** corte 0,9 retém 840/824 sem erro — nossa meta é zero erros retidos no nosso corte calibrado.

## (4) Principal risco
**Confundir os dois roteadores.** O roteador de experts decide *onde* o token vai; o roteador de modelos decide *se* vale a pena gastar. O material mostra que o roteador aprendido quase não importa (AUC 0,757 vs 0,705 do "só-query") — o que paga é a política de escalonamento. E a confiança é uma distribuição, não um limiar universal: subir a cobertura de 70,4% para 91,3% **piora** os nocivos (91,5% → 88,6%). Se treinarmos um roteador bonito sem fold de seleção e sem calibração por tarefa, ele é um chute.

## (5) Como provar na bancada (critério que falharia se o trabalho estivesse errado)

1. **81.1:** cada peça bate com o gabarito Rust dentro de 0,001; um erro posto de propósito é apontado na camada certa. Falha se a camada errada for apontada.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. Falha se a lista de 32 próximas palavras mudar além do limite, se o texto se separar antes da oitava palavra, ou se a velocidade cair >7%.
3. **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa, mesma resposta. Falha se sobrar algo da primeira.
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; uso real no máximo 10% diferente do previsto.
5. **81.5:** 20 perguntas repetidas não disparam alarme; uma piora de 10 pontos posta de propósito dispara.
6. **81.6:** a receita muda menos as respostas que a de 4 bits por igual, com arquivo no máximo 10% maior.
7. **81.7:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas.
8. **81.8:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.

## (6) O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** só o núcleo de decisão — cabeça `choice`/`noul`/`score` sobre um modelo pequeno (2–4B) em 4 bits, sem Engram, sem MTP. Decisão por probabilidade do token, sem cascata.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits com Engram no SSD, cache de linhas quentes, roteador de especialistas em BF16, cabeça de decisão, abstenção calibrada. Sem rascunho MTP se a velocidade cair.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo completo — 81.1 a 81.8, planejador 81.4 com folga de 512 MB, trava de um processo por vez na RTX 3050, Engram no SSD, especialistas quentes na placa, MTP como primeiro rascunhador, SDS + AES com os professores da GhostCLI.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo do (C) + especialistas mais quentes na placa, busca de bits 81.6 completa, laço SelfForge noturno com portões, e treino de LoRA com mais tensores (incluindo roteadores e Engram).

## Como cada professor entra (GhostCLI)
| Professor | Papel | O que faz |
|---|---|---|
| **Opus 5.6** | Juiz principal / System 2 | Rótulos difíceis, revisão de traces, calibração de limiares, aprovação de promoção |
| **Fable 5.2** | Gerador de dados de código | Traços de programação (base do candidato banyohavlusu23) |
| **Sonnet 5.5** | Juiz rápido / roteador | Triagem de 1.250+ itens, pré-roteamento barato |
| **GPT-6 Astra** | Juiz de qualidade / revisor | Verificação cruzada, detecção de viés do juiz principal |

**Vencer o candidato:** vários professores (não só Fable-5), português como língua primária, mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado), avaliação publicada (81.1–81.8, não "sem benchmarks").
**Discordância com o dossie:** o dossie trata a cascata como decisão de custo. No PC, rho ≈ 1 — a cascata é decisão de **qualidade**, não de custo. E o dossie subestima o risco do corte único: a confiança deve ser calibrada por tarefa (ECE), não fixada em 0,9.

— gpt-6.3-astra via GhostCLI · entrada 12675 / saída 2089 tokens
