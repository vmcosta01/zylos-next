<!-- modelo: claude-opus-5-5 -->
# Decisão: o roteador que decide quando pensar, quando parar e quando não sabe

## 1. O que fazer

A decisão no nosso Qwen4 não é um modelo separado. É **uma cabeça de decisão de um único forward** (zero tokens de saída) sobre o hidden state do próprio Qwen4, com três saídas: `choice` (qual caminho: responder direto, usarferramenta, pensar mais, escalar para o juiz), `noul` (margem true−false, sem saturar em empate) e `score` (confiança calibrada). O roteador de especialistas (256 experts, top-8 + 1 compartilhado, BF16) continua dentro do modelo; a cabeça decide **se** vale gastar, não **onde** o token vai.

Regra de ouro: **confiança é distribuição, não limiar fixo.** O corte é calibrado por tarefa (ECE), não 0,9 universal. E a decisão só conta se o 81.1 (gabarito Rust) e o 81.2 (alarme palavra por palavra) passarem.
## 2. De quem copiar (e o que discordar do dossiê)
- **pplx-decider-v1.3** (base Qwen3.8-27B, Apache-2.0): copiar o desenho `choice`/`noul`/`score`, um forward, zero tokens. **Discordância:** o dossiê trata o Decision Index 68,09 como meta; ele é de outro modelo (27B, ~49 GiB) e não cabe no nosso PC. Usamos como referência de desenho, não de número.
- **Clef** (Cloudflare, Apache-2.0): um logit por opção permitida, softmax por pergunta. Copiar a forma de saída.
- **cascade-router** (1,5B→7B, 1.250 itens): copiar a matemática `saving(r) = 1 − 1/rho − r` e a lição de que o roteador aprendido (AUC 0,757) quase empata com o "só-query" (0,705). **Discordância:** o dossiê sugere cascata local; no PC, rho ≈ 1 (um só modelo), então a cascata só paga por qualidade, não por custo. Não é cascata de modelos, é cascata de **esforço** (responder / pensar / escalar).
- **Nemotron 3.5 Decision 8B**: copiar o gate de confiança 0,9 (840/824 retidos, zero erros). **Discordância:** o agent-router-bench mostra que subir cobertura de 70,4% → 91,3% **piora** os nocivos (91,5% → 88,6%). Calibrar para responder mais não é calibrar para acertar mais.
- **LiteRT / F81** (Google, Apache-2.0): 81.1 gabarito Rust, 81.4 planejador da placa (folga 512 MB), 81.5 regra justa do rascunho, 81.6 busca de bits por parte, 81.8 arquivo atômico. Reforçam 68.5, 68.10, 68.8, 68.3, 68.4.
- **QUASAR-QAT** (Apache-2.0): destilação do original 16 bits, escolha de "corte" por grupo de 128 pesos. Estender ao MoE (especialistas e roteador, que o código deles não cobre).
- **Swift-Qwen4 / SDS / AES**: SDS (professor vê a resposta certa, aluno gera sozinho) + AES (resposta mais curta vira régua; só hesitação depois da régua é desestimulada). Meta: metade dos tokens, nota igual ou maior.
- **SelfForge**: laço com portões (60 tarefas + 240 de regressão). **Discordância:** não copiar a base "sem travas" da geração 4.

## 3. Número esperado e contra qual variante publicada**Contra o candidato banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados DSFFGFG456/fable-5-coding-and-debugging-traces CC-BY-4.0, GGUF sem Engram via `--ple`, KV q8_0, **sem benchmarks no cartão**):

- **Meta 1 — Decision Index:** ≥ 68,09 (o pplx-decider-v1.2) no nosso Qwen4, com os cinco subíndices publicados. O candidato não tem nenhum número — publicamos os nossos.
- **Meta 2 — Abstenção:** corte calibrado por tarefa com ECE < 0,05 e zero erros retidos no conjunto de validação (meta do Nemotron 0,9, mas calibrada, não fixa).
- **Meta 3 — Velocidade:** 81.7, leitura de 8 mil palavras ≥ 15% mais rápida no PC, mesmas respostas; 81.5, regra do rascunho só reprova queda > 5 pontos ou variação normal.
- **Meta 4 — Memória:** 81.4, uso real da placa no máximo 10% diferente do previsto, folga de 512 MB; 81.6, receita muda menos as respostas que a de 4 bits por igual, arquivo no máximo 10% maior.

Se não bater o candidato em Decision Index **e** em abstenção, não é estado da arte — é só outro quant.

## 4. Principal risco

**A cabeça de decisão treina bem em inglês e piora o português** (o candidato é inglês; os dados DSFFGFG456 são inglês). Se o corpus dourado em português (68.1) não for portão, a destilação apaga o que o Qwen4 já sabe em português. Segundo risco: o roteador de experts em BF16 não sobrevive à quantização 4 bits sem perda — o 81.6 (busca de bits por parte) é a resposta, mas ainda não foi executado no nosso modelo.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)1. **81.1:** cada peça bate com o gabarito Rust dentro de 0,001; erro posto de propósito é apontado na camada certa. Se o gabarito não aponta a camada, o motor não é confiável.2. **81.2:** duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito é reprovada. Se a compressão exagerada passar, o alarme não mede nada.
3. **81.3:** mesma pergunta, duas conversas seguidas, sem fechar o programa, mesma resposta. Se diferir, sobrou estado da primeira.
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; no PC, uso real ≤ 10% do previsto.
5. **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; piora de 10 pontos posta de propósito dispara.
6. **81.6:** receita muda menos as respostas que a de 4 bits por igual, arquivo ≤ 10% maior.
7. **81.8:** interromper a gravação em vários pontos (inclusive na troca) sempre deixa um arquivo inteiro e utilizável.
8. **Decisão:** ECE < 0,05 por tarefa; Decision Index ≥ 68,09 publicado; abstenção com zero erros retidos na validação.

## 6. Como cada professor entra (GhostCLI)
| Professor | Papel | O que faz |
|---|---|---|
| **Opus 5.6** | Juiz principal / System 2 | Rótulos difíceis, revisão de traces, calibração de limiares, aprovação de promoção |
| **Fable 5.2** | Professor de código | Traços de programação (base do candidato banyohavlusu23) |
| **Sonnet 5.5** | Juiz rápido / roteador | Triagem de 1.250+ itens, pré-roteamento barato |
| **GPT-6 Astra** | Juiz de qualidade / revisor | Verificação cruzada, detecção de viés do juiz principal |

Regra: o juiz não escreveu o código (pstack). Vários professores, português como língua primária, mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado — também roteadores e tabela Engram), avaliação publicada.

## 7. Faixas de máquina

- **(A) 8 GB de RAM, sem placa:** Qwen4 em 4 bits não cabe inteiro. Roda só a cabeça de decisão + um modelo pequeno (1,5B) como rascunho; o Qwen4 fica no SSD, carregando especialistas sob demanda (81.4/81.7). Decisão: abstenção alta, só tarefas curtas.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits (~28–30 GB) ainda não cabe todo em RAM. Planejador 81.4 coloca especialistas quentes na placa, resto na RAM/SSD. Decisão: cascata de esforço, não de modelos.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Placa com trava de um processo (tela azul), folga de 512 MB, Engram no SSD, especialistas quentes na placa, resto na RAM. Cabeça de decisão + MTP como rascunho (83% de aceitação, 3,46 tokens/passo no QUASAR — a confirmar no PC).
- **(D) 32–64 GB, placa de 12–24 GB:** Qwen4 inteiro em RAM/VRAM, Engram em RAM, LoRA rank 64 (SelfForge, 889 MB) e treino local possível. Decisão: todos os portões rodam sem nuvem.
**Ordem:** 81.1 → 81.2/81.3 → 81.4/81.8 → 81.5/81.6 → 81.7. Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— claude-opus-5-6 via GhostCLI · entrada 12710 / saída 2253 tokens
