<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "Tabela ~10 GB em 4 bits" (faixa C): inventado — material só dá 20,5 B params; 10 GB é o valor do qwen4-proprio (~10 GB a 4 bits) mas a resposta usa sem fonte e contradiz IQ4_NL 11,52 GB do dossiê.
- "Especialistas ~10–12 GB em 4 bits divididos": inventado — nenhum número de especialistas em GB no material; total35B/56,8B não permite derivar isso.
- "Decode de 5 a 12 tok/s na faixa C": inventado — material não traz decode do Qwen4 no PC-alvo (só 31–46 tok/s de prefill CPU, 4,9 min 8k); hipótese apresentada sem marcar como tal.
- "Prefill de 8 mil caindo de 4,9 min para menos de 2 min com 81.7": inventado — 81.7 exige ≥15% mais rápido, não <2 min; 4,9 min é do LiteRT, não do alvo.
- "Tabela desligada custando menos de 1 ponto de PPL em PT": inventado — material não tem ablação de PPL da tabela; é hipótese, mas apresentada como critério de decisão sem base.
- "Roda um modelo nosso destilado de 1,5–4 B" (faixa A): inventado — material não menciona modelo 1,5–4 B; QUASAR cita Qwen3-4B, não destilado nosso.
- "Decode de 1 a 3 tok/s" (faixa B): inventado — sem medição no material.
- "2–3 GB de cache quente" (faixa C): inventado — material cita cache LRU 1.536 slots, não 2–3 GB.
- "flash-linear-attention (licença a conferir)": incompleto — material não dá licença; ok marcar, mas não resolve.
- Faltou: custo QUASAR (600M tokens, 5h, 4B), SDS 93% vs 53%, AES 47% menos tokens, MTP 83% aceitação/3,46 tok por passo, e que 81.1 não inclui especialistas (teste separado) — resposta trata gabarito como completo.
- "Nenhum C++ dentro do zylos" correto, mas "llama.cpp fixado num commit" é adição sem fonte no material.

— claude-opus-5-6 via GhostCLI · entrada 10228 / saída 542 tokens

--- PROPOSTA ---
# Parecer independente — atenção-engram

**Tese em uma linha:** a tabela Engram não é o problema do nosso Qwen4, é a sua **maior despesa**. Antes de otimizar a leitura dela, precisamos provar quanto ela vale.

## 1. O que fazer

- **(a) Ablação da tabela primeiro (3 dias).** Rodar o modelo com a tabela desligada, com ela em RAM (versão pequena) e no SSD, medindo PPL em PT e EN. Se desligar custa pouco, os ~10 GB vão para os especialistas — que são usados em todo token.
- **(b) Um planejador só, de três níveis.** SSD → RAM → placa, com a tabela como cidadão de primeira classe, não como detalhe do `--ple`.
- **(c) Gabarito em Rust (81.1) com três referências cruzadas**, não duas: LiteRT para as contas do Qwen4, a versão ingênua do Gated DeltaNet para a matemática recorrente, e llama.cpp para a fórmula do PLE. Três fontes independentes é o mínimo para um erro não se esconder entre duas.
- **(d) Bits por parte medidos (81.6), nunca presumidos.**
- **(e) GDN em layout de cache:** estado contíguo por camada, tiling por cabeça, AVX2 FMA. O GDN é sequencial; ganho vem de cache, não de kernel.
- **(f) Tabela treinável e quantizável por nós**, com sensibilidade por linha — ninguém publicou isso.

## 2. De quem copiar

llama.cpp (**MIT**) pela fórmula do PLE e pelo caminho mmap/`-ot`, **fixado num commit** (é alvo móvel); LiteRT (**Apache-2.0**) pelas referências de conferência e `moe_placement.h`; flash-linear-attention (licença a conferir no repositório) **só pela implementação ingênua**, nunca pelos kernels CUDA; QUASAR-QAT (**Apache-2.0**) pelo corte por grupo de 128; Swift pela receita SDS+AES; SelfForge pelo laço com portão; loyal-6gb pela rotação Hadamard. Nenhum C++ dentro do zylos.

## 3. Números esperados e contra qual variante

**Contra três, não contra um:** (i) `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` — sem tabela e sem benchmark, é o candidato mas é frágil como régua; (ii) llama.cpp **IQ4_NL completo** (11,52 GB, erro 0,0758 vs BF16) — este é o adversário de verdade; (iii) Unsloth BF16 como teto de qualidade.

**Hipóteses, não promessas:** decode de 5 a 12 tok/s na faixa C; prefill de 8 mil caindo de 4,9 min para menos de 2 min com 81.7; tabela desligada custando menos de 1 ponto de PPL em PT. Se a tabela custar mais que isso, ela fica — e passamos a defendê-la.

## 4. Principal risco

**Gastar semanas em I/O de um componente que talvez não valha os 10 GB.** O dossiê mesmo mostra 1 KB/token lidos: é um problema de IOPS, não de banda, e IOPS se resolve com cache e prefetch. O risco maior é engenhoso, não técnico: otimizar com carinho o que deveria ser encolhido. Risco secundário, real: a placa de 6 GB que já deu tela azul corrompendo um arquivo de 20 GB — daí 81.8 é pré-requisito, não refinamento.

## 5. Como provar na bancada

Critérios que **falhariam** se o trabalho estivesse errado:

1. **Erro posto de propósito** (trocar o top-2048 por 2047, ou o sinal do decaimento) tem de ser apontado na camada e operação certas. Apontar outro lugar = arnês quebrado.
2. **Monotonicidade de bits:** dar 8 bits a uma parte tem de reduzir o KLD *dela*. Se não reduzir, nossa medição de sensibilidade está errada e o 81.6 inteiro cai.
3. **Tabela SSD ≈ RAM:** se no nosso PC a diferença ficar dentro do ruído, todo o trabalho de I/O é desnecessário e deve ser abandonado.
4. **Rascunho (81.5):** 86% de aceitação já deixou o modelo mais lento. Se o relógio não melhorar em 20+ perguntas, o rascunho desliga.
5. **Conversa limpa (81.3)** com sobra posta de propósito tem de reprovar.

## 6. Faixas de máquina

- **(A) 8 GB, sem placa:** o Qwen4-35B **não roda**, ponto. Roda um modelo nosso destilado de 1,5–4 B pela mesma receita. A tabela Engram se testa aqui, em miniatura.
- **(B) 16 GB, sem ou com placa pequena:** só com especialistas em 2–3 bits — exatamente onde o QUASAR mostra vantagem grande. Tabela no SSD. Decode de 1 a 3 tok/s: serve para tarefa curta, não para agente.
- **(C) 23,7 GB + 6 GB (o PC dele):** tabela ~10 GB em 4 bits no SSD com 2–3 GB de cache quente; especialistas ~10–12 GB em 4 bits divididos; roteador, atenção, especialista compartilhado e embeddings em 8 bits. A placa recebe KV das 10 camadas QSA, estado GDN, cabeça MTP e os especialistas mais quentes. **Modo "placa desligada" obrigatório** até a conferência de disco passar.
- **(D) 32–64 GB + 12–24 GB:** tudo em RAM, tabela em Q8, placa com especialistas e atenção. É aqui que rodamos os laços de treino e avaliação — e é a bancada que valida o que entregamos na faixa C.

## Onde discordo do dossiê

1. **"Não importa onde fica, importa o formato"** (IcPick, 295,5 vs 292,4 tok/s). Aquilo foi medido em Mac com memória unificada onde a tabela **cabe**. No PC dele, 21,76 GB em Q8_0 **não cabem** em 23,7 GB junto com os especialistas. Aqui, lugar importa muito.
2. **"`ple_conv1d`, `ssm_beta`/`ssm_alpha` em BF16 em todos os tiers."** O dossiê admite que não há ablação. Não presumir: é saída do 81.6, barato de testar.
3. **"O melhor hoje é llama.cpp com `--ple`."** Melhor para *rodar o modelo dos outros*. Para o nosso alvo, a régua é o gabarito do 81.1, não a velocidade de um projeto que não bate o original.
4. **flash-linear-attention como fonte de velocidade:** inútil na SM86. Vale só como segunda referência de matemática.

## Professores e o que prova estado da arte

**Opus:** corpus dourado em PT e juiz com rubrica, pares trocados de posição. **Fable:** traços de código e depuração — os nossos, não os do candidato. **Sonnet:** traços de raciocínio e revisão do Rust do gabarito. **GPT-6 Astra:** juiz independente de outra família e caça-regressões. Regra: nenhum checkpoint é promovido sem passar por **duas famílias diferentes** de juiz.

**Medimos:** PPL em PT e EN; KLD por camada vs BF16; tok/s de prefill e decode no PC-alvo; aceitação do rascunho; pico real de RAM/VRAM; e uma **ficha publicada com o hash do arquivo**. "Estado da arte" só vale com baseline nomeado e reprodutível — sem isso, é opinião.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 8633 / saída 5592 tokens
