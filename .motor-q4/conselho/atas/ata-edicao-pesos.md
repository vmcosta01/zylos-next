# ATA — Edição de pesos do nosso Qwen4-35B-A3B em 4 bits

**Presidente:** Claude Fable 5.2. **Convidados:** 6 de 12 responderam; 4 já não estão no catálogo. **Propostas com revisão independente:** 3, todas com veredito **ERRO_GRAVE** — ou seja, 3 propostas vieram assim. Nestas, nenhum fato ou número refutado pela revisão foiusado como base abaixo; metas e opiniões delas valem só como opinião.## 1. DECISÃO e motivo

**Decidir:** transformar o nosso próprio Qwen4-35B-A3B (40 camadas: 30 recorrentes Gated DeltaNet + 10 de atenção esparsa com indexador de 2.048 tokens; 256 especialistas por camada, 8 escolhidos + 1 compartilhado; tabela Engram de ~20,5 B de parâmetros só na camada 2) em 4 bits, com motor e modelo próprios em Rust, em quatro etapas na ordem: **(A) comprimir** (QUASAR estendido ao MoE), **(B) ensinar comportamentos** (SDS), **(C) pensar menos** (AES), **(D) melhorar sozinho com portões** (SelfForge). Antes de qualquer peso, o motor se confere sozinho (F81).

**Motivo:** o QUASAR só cobre atenção e MLP densos — especialistas e roteador ficam por nossa conta. A política de precisão é a que o material sustenta: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os especialistas em 4 bits ou menos. A busca de bits por parte (81.6) parte de tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. A rotação Hadamard (ideia do loyal-6gb) é opcional e só entra se medir ganho no PC.

## 2. De quem copiamos e licença

- **QUASAR-QAT** (Apache-2.0, arXiv 2608.13966): compressão por destilação, grupos de 128 pesos, 15 cortes por grupo, peso aos números mais sensíveis.
- **SDS** (arXiv 2608.07935) e **AES** (arXiv 2611.11901): treino comportamental.
- **SelfForge** (ficha interna): laço com portões 60 tarefas + 240 de regressão.
- **LiteRT do Google** (Apache-2.0): só referência de código (C++). Não entra no zylos — quebrar a regra de tudo em Rust; a casca Rust não usa a RTX pelo caminho NVIDIA. Origem dos itens 81.1–81.8.
- **Candidato a vencer:** banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0). Copiamos a ideia de roteadores congelados e Engram separada — não o modelo pronto, que não tem benchmarks no cartão.
- **Não copiamos:** Darwin (hype, inviável em 6 GB), abliteration sem travas (edição de comportamento, não de conhecimento), fusão evolutiva com CMA-ES (sem garantia no nosso hardware).

## 3. Número-alvo e contra qual variante
**Contra:** o candidato banyohavlusu23 acima. **Alvo:** bater o candidato em três frentes ao mesmo tempo — qualidade de código, português e velocidade no PC do usuário — com avaliação publicada. **Fato medido:** o candidato não tem benchmarks no cartão; o Swift-Qwen4 é o melhor medido hoje (merge de dois LoRAs, 190 módulos trunk). **Aposta:** ganhar de 0,5 a 1,5 ponto na nossa suíte (código + PT + agente) com arquivo no máximo 10% maior. Se a diferença cair dentro da banda de ruído do 81.2, é reprovado — não "empate". Nenhum número entra sem hardware identificado.

## 4. DIVERGÊNCIAS
- **Fusão vs. poda:** claude-opus-5-6 e gpt-6-astra dizem que poda é edição direta e mensurável, fusão é heurística sem garantia. **Muda algo:** sim — poda vem antes da fusão, e só em especialistas frios, com portão.
- **Orçamento de bytes:** qwen/qwen4-35b-a3b aponta que 56,8 B menos ~20,5 B da tabela ≈ 36,3 B fora dela, e que a receita sem poda pode não fechar na faixa C. **Muda algo:** sim — a busca de bits (81.6) e o planejador (81.4) vêm antes da nuvem, não depois.
- **Poda cedo ou tarde:** qwen/qwen4-35b-a3b quer poda por último (irreversível). **Muda algo:** parcialmente — poda só no fim, mas só se o orçamento exigir.
- **Abliteration:** claude-opus-5-6 e claude-sonnet-5-5 concordam que o custo aparece em benchmarks de recusa, não em PPL. **Muda algo:** não — fica fora do plano.
- **Treino local:** claude-opus-5-6 e gpt-6-astra colocam treino local na faixa D. **Muda algo:** não — o treino é em nuvem (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400); a faixa D só mede o teto de qualidade.

## 5. O que fica para TESTE na bancada antes de decidir de vez
Critério que falha se o trabalho estiver errado:
1. **81.1 — Gabarito do Qwen4 em Rust** (P0, ~5 dias): cada peça bate com o gabarito dentro de erro máximo definido antes de programar (o Google usa 0,001); um erro posto de propósito é apontado na primeira camada divergente. Segunda referência de paridade, independente da atual.
2. **81.2 — Alarme de 32 próximas palavras** (~4 dias): reprova se a lista mudar além do limite, se o texto se separar antes da oitava palavra, se entrar em repetição, se a velocidade cair mais de 7% ou se a memória crescer mais de 256 MB. Duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada.
3. **81.3 — Conversa limpa** (~1 dia): mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta.
4. **81.4 — Planejador da placa** (~2 dias): nenhum plano simulado invade a folga (o Google usa 512 MB como ponto de partida); no PC, o uso real fica no máximo 10% diferente do previsto. Reforça 68.5 e 68.10.
5. **81.5 — Regra justa do rascunho** (~1 dia): só reprova se a queda passar de 5 pontos ou da variação normal (medida no nosso modelo; meta de 20 perguntas). Reforça 68.8.
6. **81.6 — Busca de bits por parte** (~4 dias): a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior. Reforça 68.3.
7. **81.7 — Leitura mais rápida** (~3 dias): leitura de 8 mil palavras pelo menos 15% mais rápida no PC do usuário, com as mesmas respostas. Se não ganhar, o item é descartado.
8. **81.8 — Arquivo que não se estraga** (~2 dias): interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro e utilizável. Reforça 68.4.
**Fato medido:** na CPU, a leitura fica entre 31 e 46 palavras por segundo e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra. **Aposta:** 81.7 e o MTP (cabeça de 1 camada, ~2 B) melhoram isso — só conta se o PC confirmar.

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** motor CPU puro (AVX2), especialistas em 4 bits, roteador/atenção em 8 bits, tabela Engram no SSD sob demanda. Sem rascunho, sem LoRA. **Aposta:** uma miniatura destilada de 1–2 B, mesmo vocabulário e mesma fórmula de tabela, como modelo de decisão e campo de teste do 81.1.
- **(B) 16 GB, sem placa ou placa pequena:** mesmo que A, com mais cache de linhas quentes da tabela Engram. MTP só se o 81.5 aprovar. Fusão TIES/DARE em nuvem, não local.- **(C) 24 GB + RTX 3050 6 GB (PC do usuário):** o alvo. Placa por um processo só, com trava. 81.4 decide quais especialistas ficam na placa (folga de 512 MB). Engram no SSD com cache das linhas mais usadas. Portões 81.2/81.3 rodam aqui.
- **(D) 32–64 GB, placa 12–24 GB:** modelo inteiro na memória, contexto longo. Aqui se mede o teto de qualidade, sem amarração — referência de quanto o modelo vale.

## 7. Riscos no PC do usuário

1. **Placa instável:** a RTX 3050 já causou tela azul. Trava de um processo por vez e folga de 512 MB são obrigatórias; se travar, priorizar CPU.
2. **Tabela Engram no SSD:** ~20,5 B de parâmetros (~10 GB a 4 bits), só na camada 2. Se o motor não ler sob demanda com cache, a leitura cai para 31–46 palavras por segundo.
3. **Português:** destilação só em inglês piora o português. O corpus dourado em português (68.1) entra como portão, não opcional.
4. **Rascunho que atrasa:** na CPU, 86% de aceitação ainda deixou o modelo mais lento. A velocidade decide ligar ou não, não a aceitação.
5. **Números de outros modelos:** os números do Google e dos artigos são ponto de partida, não promessa — vieram de outros modelos e placas.

## Professores da GhostCLI e prova de estado da arte

- **Opus 5.6 e Fable 5.2:** juízes de correção técnica e de licença (auditoria de arquivo/tamanho, números de bench).
- **Sonnet 5.5:** planejador de portabilidade (listas copiar/descartar, matemática de hardware).
- **GPT-6 Astra:** gerador de dados (traços de código, PT, raciocínio curto).
- **Todos:** geram dados, destilam (on-policy), julgam (DPO/RL) e revisam (portões 81.2/81.3). Regra: quem gera não julga o próprio tipo de saída; o juiz primário é executável, LLM só para PT e estilo. Antes de destilar, os professores passam por uma avaliação cega pequena — nenhum foi medido ainda.

**Como fazemos melhor que o candidato:** nossos próprios traços via GhostCLI (não só Fable), vários professores (não só um), português como prioridade, mais tensores treinados (não congelar tudo) e avaliação publicada.

**Prova de estado da arte:** paridade 81.1 + KL/PPL vs. professor em 10.518 tokens + % de pesos bit-idênticos + portões 60/240 + corpus PT + tok/s e GB no PC do usuário, cada número com hardware identificado.

— claude-fable-5.2 via GhostCLI · entrada 27566 / saída 2707 tokens
