<!-- modelo: gpt-6-astra -->
# Edição de pesos — o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

**Não inventar uma técnica nova. Fazer a edição certa, na ordem certa, e provar cada passo no PC do usuário.**

O alvo é o nosso Qwen4-35B-A3B (40 camadas: 30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens; tabela Engram de ~20 B de parâmetros só na camada 2, que fica no SSD). O motor é Rust, tudo em Rust, com a RTX 3050 de 6 GB usada por um processo por vez (a placa já causou tela azul; trava obrigatória).

**A ordem é a do dossiê, com uma correção:** primeiro o gabarito (81.1), depois os alarmes (81.2/81.3), depois a compressão (Etapa A), depois o comportamento (Etapas B e C), e só no fim a fusão de LoRAs. Fusão sem gabarito é chute — o dossiê acerta nisso, mas erra ao tratar fusão como "plano B" genérico: para nós, fusão é **última etapa**, não alternativa.

**Etapa A — Comprimir sem perder qualidade (QUASAR/SDS).** O professor é o próprio modelo em 16 bits; o aluno aprende a imitar as respostas dele (destilação). Política de precisão: roteador, atenção e especialista compartilhado em 8 bits; só os 256 experts em 4 bits. A busca automática de bits por parte (81.6) parte de tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. Opcional: rotação Hadamard antes de comprimir para tirar valores extremos.

**Etapa B — Ensinar comportamentos sem esquecer o resto (SDS).** O professor vê a resposta certa; o aluno gera sozinho (on-policy). Manter 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%). Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.
**Etapa C — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). No MoE: cortar texto nas partes de especialistas e manter a atenção presa ao original.
**Etapa D — Melhorar sozinho, com portões (SelfForge).** Laço: o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões.
**Fusão de LoRAs (depois de A–D):** task arithmetic (Ilharco et al., 2023), TIES (arXiv 2306.01708), DARE (arXiv 2304.14670), model soups (Wortsman et al., 2022) e MergeKit. Para MoE, TIES > DARE (resolve conflitos de sinal; DARE não repara a soma). Roteadores congelados — como no candidato banyohavlusu23.
## 2. De quem copiar
| Técnica | Fonte | Licença |
|---|---|---|
| QUASAR (destilação por grupo de 128 pesos) | arXiv 2608.13966 | — |
| SDS (on-policy, freio) | arXiv 2608.07935 | — |
| AES (régua da resposta curta) | arXiv 2611.11901 | — |
| SelfForge (laço de portões) | SelfForge, gen-3.2 | — |
| LiteRT (gabarito, 81.1–81.8) | google-ai-edge/litert | Apache-2.0 |
| TIES / DARE / MergeKit | arXiv 2306.01708 / 2304.14670 / MergeKit | — |
| ROME / MEMIT (edição de fato) | arXiv 2210.11415 | — |
| AlphaEdit (espaço nulo) | arXiv 2410.02355, ICLR 2025 | — |
| GEMQ (bits por expert via ILP) | arXiv 2605.23078, ICML 2026 | — |
| REAP (poda por ativação) | arXiv 2510.13999 | — |
| HOPE (poda guiada por calibração) | aadeshdev/HOPE | — |
| Swift-Qwen4 (merge de LoRAs) | ukisai/Swift-Qwen4-35B-A3B-GSQ-RCO-GGUF | — |
| Candidato a vencer | banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF | Apache-2.0; dados CC-BY-4.0 |

## 3. Números esperados e contra quem

**Candidato a vencer:** banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0). **Sem benchmarks no cartão** — é candidato, não campeão comprovado.

**Como fazemos melhor que ele:**
- **Nossos próprios traços via GhostCLI** (não um único professor Fable-5): Opus, Fable, Sonnet e GPT-6 Astra gerando dados em português e inglês.
- **Vários professores, não um:** Opus 5.6 / Fable 5.2 julgam correção técnica e licença; Sonnet 5.5 planeja portabilidade; GPT-6 Astra gera dados (traços de código, PT, raciocínio curto).- **Mais tensores treinados:** além de atenção + GatedDeltaNet + especialista compartilhado, treinar também o roteador com SDS (on-policy) e a cabeça MTP.
- **Avaliação publicada:** portões 81.2 (lista de 32 próximas palavras) e 81.3 (conversa limpa), mais 60 tarefas + 240 de regressão — o que o candidato não tem.

**Números de referência (não promessa):** QUASAR em 4 bits empata com o original no GPQA (81,8%); Swift-Qwen4: decode de código 85,0 → 97–107 tok/s com 81% de aceitação e saída byte-idêntica em temp 0; SelfForge gen-3.2: 189/240 vs 174/240 do original. **Nenhum número entra sem hardware identificado** — o i5-13420H + RTX 3050 6 GB é o juiz final.
## 4. Principal risco

**A tabela Engram de ~20 B de parâmetros (camada 2) não cabe em RAM nem em VRAM.** Se o motor não ler sob demanda do SSD com cache das linhas mais usadas, o modelo trava ou cai para 31–46 tok/s de leitura. O 81.4 (planejador de quais experts ficam na placa, com folga de 512 MB) e o 81.8 (arquivo que não se estraga) são a mitigação — mas **nenhum ganho de velocidade é prometido até medir no PC**.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1 — Gabarito:** cada peça bate com a referência em Rust dentro de erro máximo pré-definido (0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa.
2. **81.2 — Alarme de piora:** reprova se a lista das 32 próximas palavras mudar além do limite, se o texto se separar antes da oitava palavra, se entrar em repetição, se a velocidade cair mais de 7% ou se a memória crescer mais de 256 MB.
3. **81.3 — Conversa limpa:** a mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta (sem sobra de estado).4. **81.5 — Regra justa do rascunho:** só reprova se a queda de aceitação passar de 5 pontos ou da variação normal (medida no nosso modelo).
5. **81.6 — Busca de bits:** a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.
6. **Portões de comportamento:** 60 tarefas + 240 de regressão; promoção só se passar tudo.

## 6. Faixas de máquina

| Faixa | O que roda |
|---|---|
| **(A) 8 GB RAM, sem placa** | Motor CPU puro, AVX2, tudo em 4 bits, Engram no SSD. Sem rascunho de GPU. |
| **(B) 16 GB, sem placa ou placa pequena** | 4 bits + busca de bits (81.6); roteador/atenção em 8 bits. |
| **(C) 24 GB + RTX 3050 6 GB (PC do usuário)** | Planejador 81.4: experts quentes na placa (folga 512 MB), resto na RAM/SSD; MTP como rascunho (81.5). |
| **(D) 32–64 GB, placa 12–24 GB** | Etapas A–D completas, fusão de LoRAs, abliteration opcional, treino local. |

**Discordo do dossiê em um ponto:** ele trata a fusão como "plano B" e a poda REAP como alternativa. Para o nosso Qwen4, **poda é edição direta e mensurável; fusão é heurística sem garantia** — então poda vem antes, fusão depois. E o dossiê subestima o risco do rascunho: na CPU, 86% de aceitação ainda deixou o modelo mais lento — por isso a velocidade decide, não a aceitação.---
*Fontes: dossiê r-edicao-pesos-0.md (claude-opus-5-6), qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md. Nenhum número novo inventado; onde o material diz [ALEGADO] ou [MEDIDO], mantive a marca.*

— gpt-6.3-astra via GhostCLI · entrada 8255 / saída 2436 tokens
