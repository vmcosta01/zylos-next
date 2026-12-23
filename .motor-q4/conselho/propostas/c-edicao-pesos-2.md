<!-- modelo: claude-sonnet-5-5 -->
# Edição de pesos — Qwen4-35B-A3B em 4 bits

## 1. O que fazer

**Não editar o modelo inteiro de uma vez. Editar por partes, com portão de medição entre cada parte.**

A ordem que proponho (e que difere do dossiê em um ponto importante):

1. **Congelar o roteador e a tabela Engram.** Roteadores em 8 bits, Engram no SSDsob demanda. Isso é o que o candidato banyohavlusu23 já faz certo — e é o que o dossiê acerta em dizer.
2. **Destilar, não só fundir.** O professor é o próprio Qwen4 em 16 bits (QUASAR, Etapa A). O aluno aprende a imitar as respostas dele. Isso é mais seguro que TIES/DARE, que o dossiê trata como equivalentes — não são: TIES resolve conflito de sinal, mas nenhum número no Qwen4-35B em 4 bits foi medido para fusão. **Fusão é plano B, não plano A.**
3. **SDS para comportamento** (Etapa B): o professor vê a resposta certa, o aluno gera sozinho. Manter 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%). Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.
4. **AES para concisão** (Etapa C): entre várias respostas certas, a mais curta vira a régua. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). No MoE: cortar texto nas partes de especialistas e manter a atenção presa ao original.
5. **SelfForge para o laço** (Etapa D): o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões.

**Onde o dossiê erra:** ele trata abliteration como custo baixo (KL 0,000492 no AEON-7). Isso é verdade para recusa, mas o custo aparece em benchmarks de recusa, não em PPL. **Abliteration é edição de comportamento, não de conhecimento** — não usar como prova de qualidade.
## 2. De quem copiar
| Técnica | Fonte | Licença |
|---|---|---|
| Destilação QUASAR | arXiv 2608.13966 | — |
| SDS | arXiv 2608.07935 | — |
| AES | arXiv 2611.11901 | — |
| MergeKit (fusão MoE) | MergeKit | Apache-2.0 |
| TIES | arXiv 2306.01708 | — |
| DARE | arXiv 2304.14670 | — |
| Model soups | Wortsman et al., 2022 | — |
| REAP (poda por ativação) | arXiv 2510.13999 | — |
| AlphaEdit | arXiv 2410.02355 (ICLR 2025) | — |
| LiteRT (referência de motor) | google-ai-edge/litert | Apache-2.0 |

**Candidato prioritário a vencer:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0). **Ele é o melhor porque é o único com roteadores congelados e Engram separada.** Mas **não tem benchmarks no cartão** — é um candidato, não um campeão comprovado.

## 3. Número esperado e contra qual variante publicada

**Meta:** bater o candidato banyohavlusu23 em **3 frentes ao mesmo tempo**:

1. **Qualidade de código:** Terminal-Bench ~77,1% (vs. 70,1% do base) com 48% menos tokens — número do AES, não do candidato.
2. **Preservação de conhecimento:** 93% da nota em matemática difícil após treinar outra tarefa (vs. 53% do treino comum) — número do SDS.
3. **Velocidade no PC do usuário:** 97–107 tok/s no decode de código com 81% de aceitação e saída byte-idêntica em temp 0 (MichaelS1011, Q8_0 → Q2_K no `output.weight`).
**Como provar:** Seq-KL, % de pesos bit-idênticos e concordância de próximo token vs. referência (10.518 tokens) [MEDIDO]; KLD/Top-1 com seeds e prompt longo [MEDIDO]; bit-a-bit contra CPU [MEDIDO]; `inkspec_log_round` para rascunho [MEDIDO]; portões 81.2 (lista de 32 próximas palavras) e 81.3 (conversa limpa) [MEDIDO — F81]. **Nenhum número entra sem hardware identificado.**

## 4. Principal risco

**O roteador.** Se o roteador mudar, o MoE perde a vantagem de 3B ativos. Por isso: **roteadores congelados em todas as etapas** (QUASAR, SDS, AES, SelfForge). Se um professor da GhostCLI mudar o roteador, o portão 81.2 reprova.

**Segundo risco:** a tabela Engram de ~20 B de parâmetros só na camada 2. Se ela ficar no RAM, o PC trava. **Solução:** SSD sob demanda, cache das linhas mais usadas (81.4).

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1 — Gabarito do Qwen4 em Rust:** cada peça bate com o gabarito dentro de erro máximo definido antes de programar (o Google usa 0,001 nas contas de precisão normal). Se a primeira camada que diverge não for apontada, o teste falhou.
2. **81.2 — Alarme de piora palavra por palavra:** reprova quando a lista das 32 próximas palavras muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB.
3. **81.3 — Teste da conversa limpa:** fazer a mesma pergunta em duas conversas seguidas, sem fechar o programa, e exigir a mesma resposta. Se a segunda sair diferente, sobrou algo da primeira conversa.4. **81.5 — Regra justa para o rascunho:** só dizer que o rascunho piorou quando a queda for maior que a variação normal. Medir quantas palavras do rascunho são aproveitadas em várias perguntas (3 é o mínimo absoluto; a meta é 20). Só reprovar se a queda passar de 5 pontos ou da variação normal, o que for maior.
5. **81.6 — Busca automática de bits por parte:** a receita muda menos as respostas do que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.
**Se qualquer um falhar, o trabalho está errado** — não é opinião, é medição.

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda |
|---|---|---|
| **A** | 8 GB RAM, sem placa | Qwen4 em 4 bits, Engram no SSD, roteadores em 8 bits, especialistas em 4 bits. **Sem rascunho, sem LoRA.** |
| **B** | 16 GB RAM, sem placa ou placa pequena | Qwen4 em 4 bits + LoRA rank 32 (como o candidato). **Sem MTP.** |
| **C** | 24 GB RAM + RTX 3050 6 GB (PC do usuário) | Qwen4 em 4 bits + MTP + LoRA + 81.4 (planejador de placa). **Um processo por vez** (a placa já causou tela azul). |
| **D** | 32–64 GB RAM, placa 12–24 GB | Qwen4 em 4 bits + MTP + LoRA + 81.6 (busca automática de bits) + 81.7 (leitura mais rápida). |

**Regra geral:** se a medição no PC não confirmar ganho, o item é descartado. **Números do Google são ponto de partida, não promessa.**

---## Como cada professor entra (GhostCLI)
| Professor | Papel | O que faz |
|---|---|---|
| **Opus 5.6** | Juiz de correção técnica e de licença | Auditoria de arquivo/tamanho, números de bench. |
| **Fable 5.2** | Juiz de qualidade de código | Revisão de traços de código, dados de treino. |
| **Sonnet 5.5** | Planejador de portabilidade | Listas copiar/descartar, matemática de hardware. |
| **GPT-6 Astra** | Gerador de dados | Traços de código, PT, raciocínio curto. |
| **Todos** | Geram dados, destilam (on-policy), julgam (DPO/RL) e revisam (portões 81.2/81.3). | |

**O que medimos para provar que chegamos ao estado da arte:** (1) Seq-KL, % de pesos bit-idênticos e concordância de próximo token vs. referência (10.518 tokens); (2) KLD/Top-1 com seeds e prompt longo; (3) bit-a-bit contra CPU; (4) `inkspec_log_round` para rascunho; (5) portões 81.2 (lista de 32 próximas palavras) e 81.3 (conversa limpa). **Nenhum número entra sem hardware identificado.**

---*Entrada: 35267 tokens / Saída: 2811 tokens — claude-opus-5-6 via GhostCLI*

— claude-sonnet-5-5 via GhostCLI · entrada 8351 / saída 2283 tokens
