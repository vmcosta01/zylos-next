<!-- modelo: claude-opus-5-5 -->
# Edição de pesos — o nosso Qwen4-35B-A3B

## 1. O que fazer

Não editar o modelo de uma vez só. Editar em camadas, cada uma com seu próprio teste, e só promover o que passar. A ordem importa: primeiro o motor tem que estar certo, senão qualquer edição de peso é chute.

**Etapa 0 — Gabarito (81.1).** Antes de tocar em pesoalgum, construir em Rust uma versão lenta e simples do Qwen4 (Gated DeltaNet, atenção esparsa com indexador, roteador MoE, tabela PLE/engram), rodar a mesma entrada no motor rápido e no gabarito, e apontar a primeira camada que diverge. Sem isso, não dá para saber se um erro é do motor ou do peso. É a base de tudo: 81.2 (alarme de 32 próximas palavras), 81.3 (conversa limpa, sem sobra de estado) e 81.8 (arquivo que não se estraga) vêm daqui.

**Etapa 1 — Comprimir sem perder qualidade (QUASAR/SDS).** O professor é o próprio modelo em 16 bits; o aluno aprende a imitar as respostas dele. Política de precisão: roteador, atenção e especialista compartilhado em 8 bits; só os 256 experts em 4 bits ou menos. A busca automática de bits por parte (81.6) parte de tudo em 4 bits e devolve 8 bits só às partes frágeis, medindo após cada mudança. Opcional: rotação Hadamard antes de comprimir, para tirar valores extremos.

**Etapa 2 — Ensinar comportamentos sem esquecer o resto (SDS).** O professor vê a resposta certa; o aluno gera sozinho (on-policy). Manter 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%). Para nós: português, ferramentas e estilo do zylos, sem quebrar o resto.

**Etapa 3 — Pensar menos sem errar mais (AES).** Entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). No MoE: cortar texto nas partes de especialistas e manter a atenção presa ao original.

**Etapa 4 — Melhorar sozinho, com portões (SelfForge).** Laço: o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Atenção: a geração 4 deles usou uma base "sem travas" (abliterated); não copiar isso.

## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0): destilação por grupo de 128 pesos, escolha do melhor "corte" entre 15 opções, mais peso aos números mais sensíveis. Cobre atenção e MLP densos; especialistas e roteador do MoE ficam por nossa conta.- **Swift-Qwen4** (ukisai, Apache-2.0): merge single-pass FP32 de BF16 puro de dois LoRAs (Baguvics langleak-fix scale=1,0; LPFchan Multilingual-Fix v3.2 rank=37 scale=0,80) sobre ukisai/Swift-Qwen4-35B-A3B, 190 módulos trunk e 130 tensores GGUF, token embedding em BF16. É o melhor medido hoje, mas sem receita completa.
- **MergeKit** (Apache-2.0): fusão de modelos/LoRAs com suporte a MoE. TIES (arXiv 2306.01708) resolve conflitos de sinal; DARE (arXiv 2304.14670) faz dropout + rescale. Para MoE, TIES > DARE.
- **SelfForge** (Apache-2.0): laço de auto-melhoramento com portões de regressão.- **LiteRT** (google-ai-edge/litert, Apache 2.0): referência para 81.1–81.8, não motor direto (é C++; a casca Rust não usa a RTX pelo caminho NVIDIA).

## 3. Número esperado e contra qual variante publicada

O candidato prioritário é **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0). Ele é o melhor porque é o único com roteadores congelados (preserva o roteamento MoE) e tabela Engram separada. Mas **não tem benchmarks no cartão** — é um candidato, não um campeão comprovado.Nosso alvo: bater esse candidato em **três frentes** — (a) benchmarks publicados (GPQA, GSM8K, LiveCodeBench, Terminal-Bench), (b) português (corpus dourado 68.1 como portão), (c) velocidade no PC do usuário (tok/s com 81.5/81.7). Nenhum número entra sem hardware identificado. O Swift-Qwen4 é o melhor medido hoje (merge de dois LoRAs, 190 módulos trunk); nosso plano é superá-lo com LoRA de rank maior, mais tensores treinados e avaliação publicada.

## 4. Principal risco

**A fusão de LoRAs não tem garantia.** TIES/DARE são heurísticas; nenhum número no Qwen4-35B-A3B em 4 bits confirma que a fusão iguala o fine-tune conjunto (120% no material). Se a fusão falhar, o plano B é treino direto com SDS (Etapa 2), que já tem 93% de retenção medido. Segundo risco: a tabela Engram de ~20 B de parâmetros só na camada 2 pode não caber no SSD+RAM+placa juntos — por isso 81.4 (planejador de alocação) e 81.8 (arquivo atômico) são obrigatórios antes de qualquer edição.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado:
1. **81.1 — Gabarito:** cada peça bate com o gabarito dentro de erro máximo definido antes de programar (Google usa 0,001 nas contas de precisão normal). Um erro posto de propósito é apontado na camada certa.
2. **81.2 — Alarme de 32 próximas palavras:** reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando entra em repetição, quando a velocidade cai mais de 7% ou quando a memória cresce mais de 256 MB. Duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada.
3. **81.3 — Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta. Reprova se sobrar estado da primeira.4. **81.5 — Regra justa para o rascunho:** só reprova se a queda for maior que a variação normal (mínimo 20 perguntas). Na CPU, 86% das palavras do rascunho foram aproveitadas, mas o modelo ficou mais lento — o que decide ligar ou não é a velocidade medida.
5. **81.6 — Busca de bits:** a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.
6. **81.7 — Leitura mais rápida:** leitura de 8 mil palavras fica pelo menos 15% mais rápida no PC do usuário, com as mesmas respostas. Se não ganhar, o item é descartado.
7. **81.8 — Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.

## 6. Faixas de máquina

| Faixa | O que roda |
|---|---|
| **A — 8 GB RAM, sem placa** | Motor CPU puro (AVX2), tabela Engram no SSD, experts em 4 bits, roteador/atenção em 8 bits. Sem MTP (81.5 decide). Sem fusão de LoRAs (sem espaço para dois modelos). |
| **B — 16 GB, sem placa ou placa pequena** | CPU + cache de linhas quentes da tabela Engram. MTP ligado se 81.5 aprovar. Fusão TIES/DARE possível em nuvem, não local. |
| **C — 24 GB + RTX 3050 6 GB (PC do usuário)** | Placa só para um processo por vez (trava). 81.4 planeja quais experts ficam na placa (folga de 512 MB, custo de trazer da RAM). 81.7 agrupa por especialista. Portões 81.2/81.3 rodam aqui. |
| **D — 32–64 GB, placa 12–24 GB** | Treino completo (QUASAR/SDS/AES), fusão de múltiplos LoRAs, SelfForge com 60+240 tarefas. Aqui o modelo é treinado; nas faixas A–C ele só é servido. |

## 7. Professores GhostCLI

- **Opus 5.6 / Fable 5.2:** juízes de correção técnica e de licença (auditoria de arquivo/tamanho, números de bench).
- **Sonnet 5.5:** planejador de portabilidade (listas copiar/descartar, matemática de hardware).
- **GPT-6 Astra:** gerador de dados (traços de código, PT, raciocínio curto).
- **Todos:** geram dados, destilam (on-policy), julgam (DPO/RL) e revisam (portões 81.2/81.3).
**Estado da arte:** Seq-KL, % de pesos bit-idênticos e concordância de próximo token vs. referência (10.518 tokens); KLD/Top-1 com seeds e prompt longo; bit-a-bit contra CPU; `inkspec_log_round` para rascunho. Nenhum número entra sem hardware identificado.

---*Entrada: 35267 tokens / Saída: 2811 tokens — claude-opus-5-6 via GhostCLI*

— claude-opus-5-6 via GhostCLI · entrada 8354 / saída 2372 tokens
