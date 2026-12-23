<!-- modelo: claude-sonnet-5-5 -->
# Decisão: o roteador que decide quando gastar, quando parar e quando dizer "não sei"

## 1. O que fazer

Não criar um "modelo de decisão" separado. Criar **uma cabeça de decisão dentro do nosso Qwen4-35B-A3B em 4 bits**, treinada com os professores da GhostCLI, que decide em **um único forward pass, zero tokens de saída**:

1. **Roteador de especialistas (dentro do MoE):** manter em BF16, top-8 + 1 compartilhado, como já é. É a decisão mais barata do sistema — decide *onde* o token vai.
2. **Cabeça de decisão (fora do MoE):** uma cabeça pequena sobre o hidden state do último token, com `choice` / `noul` / `score` — o padrão do pplx-decider-v1.3 e do Clef. Decide *se* vale a pena gastar: responder direto, escalar para o juiz (Opus 5.6), ou abster-se ("não sei").
3. **Gate de confiança calibrado por tarefa:** corte medido por tarefa (ECE), não fixo em 0,9. O corte 0,9 do Nemotron 3.5 Decision 8B retém 840/824 sem erro — mas o agent-router-bench mostra que subir a cobertura de 70,4% para 91,3% **piora** os nocivos (91,5% → 88,6%). Confiança é distribuição, não limiar universal.

A cascata pequeno→grande **não é economicamente óbvia no PC** (rho ≈ 1, um único modelo): ela só se justifica por qualidade, não por custo. O que paga é a política de escalonamento, não o roteador aprendido (AUC 0,757 vs 0,705 do "só-query" — quase decorativo).**Ordem:** 81.1 (gabarito Rust) → 81.2/81.3 (alarmes) → cabeça de decisão treinada → 81.4/81.8 (placa e arquivo) → 81.5/81.6 (rascunho e bits por parte) → 81.7 (leitura rápida).
## 2. De quem copiar
- **pplx-decider-v1.3** (base Qwen3.8-27B, Apache-2.0): o desenho da cabeça — um forward, zero tokens, `confidence` com margem `true − false` do `noul` que não satura em empates. Decision Index 62,30 → 68,09 (v1.1 → v1.2).
- **Clef** (Cloudflare, Apache-2.0): um logit por opção permitida, softmax por pergunta, sem geração livre nem parsing.
- **cascade-router** (1,5B→7B, 1.250 itens out-of-fold): a matemática `saving(r) = 1 − 1/rho − r`; só paga se rho > 3,37×. Serve como régua, não como arquitetura.
- **Nemotron 3.5 Decision 8B**: a regra de abstenção (corte 0,9, zero erros retidos) — ponto de partida, não regra final.
- **LiteRT** (Google, Apache 2.0): origem dos itens 81.1–81.8 (gabarito, planejador de placa, regra do rascunho, busca de bits, arquivo atômico).

## 3. Número esperado e contra qual variante publicada

**Meta:** Decision Index ≥ 68,09 (pplx-decider-v1.2) **em português**, com abstenção correta ≥ 90% dos casos "não sei" e ECE ≤ 0,05 — contra o candidato **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem tabela Engram via `--ple`, KV q8_0; **sem benchmarks no cartão**). Ele entra no top-5 da bancada; nós publicamos os números que ele não tem.

## 4. Principal risco

**Treinar a cabeça de decisão sem fold de seleção.** O `fit_head` só tem garantia de "não piorar que zero-shot" se houver fold de seleção — sem ele, o roteador é um chute. Risco secundário: destilação só em inglês piorar o português (o corpus dourado em português, 68.1, entra como portão).

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

1. **81.1:** cada peça bate com o gabarito Rust dentro de erro definido antes (0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa.2. **81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada (lista de 32 próximas palavras muda além do limite, texto se separa antes da 8ª palavra, repetição, velocidade cai >7% ou memória cresce >256 MB).
3. **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. Sobrou algo da primeira? Reprova.
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; uso real no PC fica no máximo 10% diferente do previsto.
5. **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.
6. **81.6:** a receita de bits por parte muda menos as respostas que a de 4 bits por igual, com arquivo no máximo 10% maior.
7. **81.7:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas.
8. **81.8:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** só o backbone em 4 bits, sem tabela Engram (fica no SSD, lida sob demanda), sem cabeça de decisão treinada — decisão por regra (limiar 0,35, padrão PicoClaw). Sem rascunho MTP (CPU mais lenta com ele ligado).
- **(B) 16 GB sem placa ou placa pequena:** backbone + cabeça de decisão + abstenção calibrada; especialistas quentes em RAM, frios no SSD. Sem 81.7 (leitura agrupada) até medição confirmar.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** tudo — cabeça de decisão, MTP como rascunho (83% de aceitação, 3,46 tokens/passo no QUASAR), planejador 81.4 com folga de 512 MB, trava de um processo por vez na RTX 3050. É aqui que os números acima são medidos.
- **(D) 32–64 GB, placa de 12–24 GB:** especialistas quentes na placa, Engram em RAM, busca de bits 81.6 completa, treino SDS + AES com os professores.

## Como os professores entram (GhostCLI)
| Professor | Papel | O que faz |
|---|---|---|
| **Opus 5.6** | Juiz principal / System 2 | Rótulos de decisão difíceis, revisão de traces, calibração de limiares |
| **Fable 5.2** | Gerador de dados de código | Traces de programação (base do candidato banyohavlusu23) |
| **Sonnet 5.5** | Juiz rápido / roteador | Triagem de 1.250+ itens, pré-roteamento barato |
| **GPT-6 Astra** | Juiz de qualidade / revisor | Verificação cruzada, detecção de viés do juiz principal |

**Vencer o candidato:** vários professores (não só Fable-5), português como língua primária, mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado — também roteadores e tabela Engram), e avaliação publicada (81.1–81.8). O candidato tem zero benchmarks; nós publicamos os nossos.

**Discordância com o dossie:** o dossie trata a cascata como decisão central. Não é — no PC com um único modelo, rho ≈ 1 e a cascata não paga. A decisão que importa é a cabeça de um forward + o gate de confiança por tarefa.

— claude-sonnet-5-5 via GhostCLI · entrada 12707 / saída 1929 tokens
