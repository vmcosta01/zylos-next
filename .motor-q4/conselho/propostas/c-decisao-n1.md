<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "Q4_K_M deles empata com o original no GPQA (81,8%)" — o material diz "o Q4_K_M deles empata com o original no GPQA (81,8%)" sem dizer que é o Q4_K_M do QUASAR; a resposta atribui ao QUASAR sem fonte clara, mas o material diz "Na ficha do Qwen4: o Q4_K_M deles empata..." — ok, não é erro grave. Mas"41,0 vs 41,1 em 4 bits" está correto.
- "KL ≤ 0,06 nats/token" — inventado: o material só cita KL 0,0495 → 0,1004 nats/token (stock→turbo, outro modelo) e não define meta 0,06.
- "AES: −35% de tokens" — inventado: material diz 47% menos texto (7B) e 48% menos tokens (Terminal-Bench); −35% é meta nova sem fonte, apresentada como expectativa sem marcar como meta.- "4 bits dá ~18–20 GB" na faixa B — errado: material diz 56,8 B a ~4 bits ≈ 28–30 GB de pesos; 18–20 GB não se sustenta.
- "2–3 bits" na faixa B — o material diz que em 2-3 bits o QUASAR é grande, mas não que cabe em 16 GB; a resposta afirma sem cálculo.- "83% de aceitação, 3,46 tokens/passo" atribuído ao QUASAR — material diz "o QUASAR mede 83% de aceitação, 3,46 tokens por passo" — correto, mas a resposta usa como se fosse do MTP do nosso modelo sem distinguir.- "Opus 5.6 juiz final, nunca julga o que escreveu" — material não diz isso; é regra inventada (pstack é "veredito dado só por quem não escreveu o código" — ok, mas atribuir a Opus é extrapolação).
- "Banco de teste escrito por professor que não gerou treino" — inventado, não está no material.
- "Engram ~10 GB a 4 bits" — material diz "~10 GB a 4 bits" — correto.
- "256 especialistas por camada, 8 escolhidos + 1 compartilhado" — correto.- "LoRA rank 64 (889 MB)" do SelfForge — material diz "Adaptador LoRA rank 64 (889 MB)" — correto, mas a resposta não cita.
- "Gen-3.2: 189/240 contra 174/240" — correto, mas não citado.
- "93% vs 53% em matemática difícil" — correto, mas não citado.
- "Terminal-Bench 70,1% → ~77,1%" — correto, mas não citado.
- "MMLU-Pro 84,9 → 84,5" — correto, mas não citado.
- "Swift-Qwen4 e SelfForge — Licença conferir antes de copiar" — correto, material não diz licença.
- "llama.cpp (MIT)" — material não cita licença do llama.cpp; inventado.- "QUASAR-QAT (Apache-2.0)" — material diz "código do QUASAR-QAT (Apache-2.0)" — correto.
- "litert (Apache-2.0)" — correto.
- "candidato banyohavlusu23 (Apache-2.0)" — correto.
- "DSFFGFG456 (CC-BY-4.0)" — correto.- "81.4 folga de 512 MB" — correto.
- "81.7 leitura 31–46 palavras/s, 8 mil palavras 4,9 minutos" — correto.
- "81.5 86% aproveitamento e ainda mais lento" — correto.
- "81.2 reprova se velocidade cai >7% ou memória >256 MB" — correto.
- "81.6 arquivo no máximo 10% maior" — correto.
- "81.8 SHA-256 antes do primeiro uso" — correto.
- "81.1 erro 0,001" — correto.
- "Faixa A: irmão destilado 1,5–3 B" — inventado: material não propõe destilado para 8 GB; é extrapolação sem fonte.
- "Faixa D: referência BF16 só existe aqui" — inventado, não no material.
- "Trocar só de quantizador não deve dar nada" — material diz "em 4 bits a vantagem sobre métodos comuns é pequena (41,0 vs 41,1)" — ok.
- "Melhor que todas as variantes publicadas" — a resposta discorda corretamente, mas não cita que o material não tem benchmarks do candidato.
- "Contaminação do banco de teste" como principal risco — plausível, mas material não menciona; é invenção razoável, não erro grave.
- "81.6 em versão barata antes de nuvem" — ordem inventada, mas o material sugere 81.6 depois de 81.1; não é erro factual.
- "SoloSpec" — material menciona "Ligar e desligar adaptadores LoRA por passada (SoloSpec, adaptadores do 68.12)" — correto.- "MTP de 1 camada (~2B)" — material diz "Cabeça MTP de 1 camada (~2B)" — correto.- "30 recorrentes Gated DeltaNet + 10 de atenção esparsa" — correto.
- "indexador que olha só 2.048 tokens" — correto.
- "tabela só na camada 2" — correto.
- "roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits" — correto.
- "Hadamard (como o loyal)" — correto.
- "600 milhões de tokens e 5 h para um modelo de 4B" — correto.
- "8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12-36 h, US$ 150-400" — correto, mas a resposta não cita.
- "QUASAR só nas partes que o 81.6 marcar" — ok, proposta.
- "Congelar roteador" — correto, candidato congela.
- "Treinar cabeça de decisão separada (só leitura no backbone)" — inventado, não no material.
- "Rodar sem a tabela Engram e medir o delta" — proposta, não erro.
- "Cascata é o próprio MTP" — interpretação, ok.
- "81.5 decide quando ligar" — ok.
- "Ordem B e C primeiro" — proposta, ok.
- "81.1 → 81.2/81.3 → 81.4 + 81.8 → 81.6 → 81.5 → 81.7" — ordem proposta, ok.
- "Gabarito em Rust" — correto.
- "QUASAR-QAT compressão com destilação" — correto.
- "llama.cpp linha de base" — ok.
- "Swift-Qwen4 e SelfForge receita SDS/AES e laço com portão" — correto.
- "Número esperado: bater candidato em ≥3 dos 5 eixos do Decision Index" — inventado: material não define 5 eixos nem meta ≥3; é proposta, mas apresentada como número esperado sem marcar como meta.
- "Banco fixo de 300 itens PT+EN" — inventado.
- "Protocolo publicado" — ok.
- "Geração ≥ llama.cpp Q4_K_M na mesma máquina" — ok, meta.
- "Expectativa honesta: trocar só de quantizador não deve dar nada" — ok.
- "O que assino: melhor que o candidato e que o Q4_K_M, medido e publicado" — ok.
- "Principal risco: contaminação" — ok.
- "Segundo risco: nuvem não sair" — ok.
- "Três reprovações" — ok, propostas.
- "Troca de professor" — ok.
- "4 bits não pode bater o BF16" — ok.
- "Português" — ok.
- "81.2 juiz de regressão" — ok.
- "Faixa C: Sem tabela Engram, KV q8_0, especialistas divididos pelo 81.4, MTP na placa" — ok, mas "MTP na placa" inventado.
- "Faixa D: mais especialistas na placa" — ok.
- "Faixa B: versão 2–3 bits (onde o QUASAR é forte) ou aluno de 7–14 B" — 7–14 B inventado.
- "Faixa A: Qwen4 não cabe, ponto" — correto.
- "Pipeline passa a ter produto na faixa mais pobre" — ok.
- "Como cada professor entra: Fable gera traços de código" — ok.- "Sonnet gera e revisa em português" — ok.- "GPT-6 Astra gera par longo/curto" — ok.
- "Opus juiz final" — ok.
- "Todos julgam entre si, rodação cega" — inventado.
- "Banco de teste escrito por professor que não gerou treino" — inventado.
- "Onde discordo: Mais tensores treinados, incluindo roteadores — Errado na primeira rodada" — ok, discordância válida.
- "Engram no SSD como padrão" — ok.
- "Cascata com rho" — ok.
- "Ordem A→B→C" — ok.
- "Plano final com F81" — ok.
- "Regra de ouro: ganho de velocidade só conta medido no PC" — correto.
- "81.1 → 81.2/81.3 → 81.4 + 81.8 → 81.6 → 81.5 → 81.7" — ok.
- "81.7 só se medição mostrar ganho" — correto.
- "81.6 em versão barata" — ok.
- "SDS + AES (etapas B e C)" — correto.
- "QUASAR só nas partes que o 81.6 marcar" — ok.
- "SelfForge por último, com portão" — ok.
- "Cada etapa termina num arquivo que já dá para usar" — ok.
- "Se a nuvem nunca sair, o usuário fica com algo melhor que hoje" — ok.
- "Treinar cada professor como adaptador LoRA separado, trocando por passada (SoloSpec)" — ok.
- "Uma base, N adaptadores" — ok.
- "Teste de ablação barato" — ok.
- "De quem copiar: google-ai-edge/litert (Apache-2.0) — 81.1, 81.4, 81.6, 81.8" — ok.
- "QUASAR-QAT (Apache-2.0) — compressão com destilação" — ok.
- "llama.cpp (MIT) — linha de base a vencer e formato GGUF/--ple" — licença inventada.
- "Candidato banyohavlusu23 (Apache-2.0) e o conjunto DSFFGFG456 (CC-BY-4.0) — adversário e crédito obrigatório" — ok.
- "Swift-Qwen4 e SelfForge — receita SDS/AES e laço com portão. Licença conferir antes de copiar; o dossiê não diz" — ok.
- "Número esperado e contra qual variante: Contra: (a) o candidato Fable-5 (sem benchmarks) e (b) o Q4_K_M oficial, que o dossiê diz empatar o original no GPQA (81,8%)" — ok.
- "Metas — alvos, não promessas" — ok.
- "Bater o candidato em ≥3 dos 5 eixos do Decision Index, banco fixo de 300 itens PT+EN, protocolo publicado" — inventado.- "KL ≤ 0,06 nats/token contra o BF16 no corpus dourado" — inventado.
- "AES: −35% de tokens com nota igual ou maior (o Swift reporta 47% menos texto em modelo denso; em MoE eu miro menos)" — −35% inventado.
- "No PC: geração ≥ llama.cpp Q4_K_M na mesma máquina" — ok.
- "Expectativa honesta: trocar só de quantizador não deve dar nada. O próprio QUASAR mostra 41,0 vs 41,1 em 4 bits" — ok.
- "'Melhor que todas as variantes publicadas' eu não assino. O que assino: 'melhor que o candidato e que o Q4_K_M, medido e publicado'" — ok.
- "Principal risco: Contaminação do banco de teste" — ok.
- "Se os professores geram o treino e os itens de teste, vencemos contra nós mesmos e o número não vale nada" — ok.
- "É barato de evitar e o dossiê não menciona" — ok.
- "Segundo risco: a nuvem não sair" — ok.
- "Como provar na bancada: Três reprovações que matariam o trabalho se estivesse errado" — ok.
- "Troca de professor. Dois alunos: um só com traços do Fable, outro só com traços da Sonnet. Se empatam, 'vários professores' é falso — o ganho veio do dado, não do método" — ok.
- "4 bits não pode bater o BF16. Se a versão de 4 bits superar a referência em qualquer eixo, há vazamento. Reprova na hora" — ok.
- "Português. Ganho em inglês com queda maior em português = contaminação. O corpus dourado PT é portão, não métrica secundária" — ok.
- "O 81.2 (alarme palavra por palavra) é o juiz de regressão de cada mudança" — ok.
- "Faixas de máquina: (A) 8 GB sem placa: o Qwen4 não cabe, ponto. Roda um irmão destilado (1,5–3 B) feito pelo mesmo SDS a partir do nosso 35B. O pipeline passa a ter produto na faixa mais pobre" — 1,5–3 B inventado.- "(B) 16 GB: 4 bits dá ~18–20 GB, não cabe. Roda a versão 2–3 bits (onde o QUASAR é forte) ou um aluno de 7–14 B" — 18–20 GB errado, 7–14 B inventado.
- "(C) 24 GB + 6 GB (o PC): alvo. Sem tabela Engram, KV q8_0, especialistas divididos pelo 81.4, MTP na placa" — ok.
- "(D) 32–64 GB + 12–24 GB: modelo completo com Engram na RAM, mais especialistas na placa, e a referência BF16 — que só existe aqui" — ok, BF16 só aqui inventado.
- "Como cada professor entra: Fable 5.2 gera traços de código — mesmo professor do candidato → comparação justa" — ok.
- "Sonnet 5.5 gera e revisa em português — é o que o candidato não tem" — ok.
- "GPT-6 Astra gera par longo/curto do mesmo problema — dá a régua do AES" — ok.
- "Opus 5.6 juiz final — nunca julga o que escreveu" — ok.
- "Todos julgam entre si — rodação cega" — inventado.
- "O banco de teste é escrito por professor que não gerou treino" — inventado.
- "Onde discordo do dossiê: 'Mais tensores treinados, incluindo roteadores' (r-0). Errado na primeira rodada. O candidato congela roteadores de propósito, e ninguém mediu se o roteador top-8 sobrevive a 4 bits. Destravar roteador em MoE de 256 especialistas arrisca desequilíbrio de carga. Eu congelo roteador, treino cabeça de decisão separada (só leitura no backbone) e deixo o 81.6 decidir bits" — ok.
- "Engram no SSD como padrão. Com 23,7 GB de RAM, 28–30 GB de pesos e ~10 GB de tabela, o padrão honesto é rodar sem a tabela e medir o delta. Se for pequeno, economizamos o maior item de memória do sistema" — ok.
- "Cascata com rho. No PC o rho é ~1. A cascata que vale não é pequeno→grande: é o próprio MTP (1 camada, já no modelo) como rascunhador. Carregar um segundo modelo custa RAM que não temos. E é o 81.5 que decide quando ligar — a medição do dossiê (86% de aproveitamento e ainda assim mais lento) mostra que só a velocidade pode decidir" — ok.
- "Ordem A→B→C. Eu inverteria: B e C primeiro" — ok.
- "Plano final com F81: 81.1 → 81.2/81.3 → 81.4 + 81.8 (o arquivo atômico pesa mais ainda porque vamos gravar N variantes e adaptadores) → 81.6 → 81.5 → 81.7, este só se a medição mostrar ganho" — ok.
- "Regra de ouro: ganho de velocidade só conta medido no PC" — ok.


— claude-opus-5-6 via GhostCLI · entrada 13484 / saída 3791 tokens

--- PROPOSTA ---
# Decisão — minha proposta independente

## 1. O que fazer

Ordem que eu defendo, **diferente do dossiê**:

1. **81.1 — gabarito em Rust.** Sem segunda referência independente, nenhuma decisão é verificável.
2. **81.6 em versão barata.** Medir quais partes do Qwen4 são frágeis *antes* de gastar nuvem.
3. **SDS + AES (etapas B e C).** É aqui que o ganho existe.
4. **QUASAR só nas partes que o 81.6 marcar.** Não estender ao MoE inteiro por princípio.
5. **SelfForge por último**, com portão.

Cada etapa termina num arquivo que já dá para usar. Se a nuvem nunca sair, o usuário fica com algo melhor que hoje — não com promessa.

Detalhe que abarata tudo: treinar cada professor como **adaptador LoRA separado**, trocando por passada (**SoloSpec**). Uma base, N adaptadores. Isso torna o teste de ablação barato.

## 2. De quem copiar

- **google-ai-edge/litert (Apache-2.0)** — 81.1, 81.4, 81.6, 81.8.
- **QUASAR-QAT (Apache-2.0)** — compressão com destilação.
- **llama.cpp (MIT)** — linha de base a vencer e formato GGUF/`--ple`.
- **Candidato banyohavlusu23 (Apache-2.0)** e o conjunto **DSFFGFG456 (CC-BY-4.0)** — adversário e crédito obrigatório.
- **Swift-Qwen4** e **SelfForge** — receita SDS/AES e laço com portão. **Licença conferir antes de copiar**; o dossiê não diz.

## 3. Número esperado e contra qual variante

Contra: (a) o candidato Fable-5 (sem benchmarks) e (b) o Q4_K_M oficial, que o dossiê diz empatar o original no GPQA (81,8%).

Metas — alvos, não promessas:
- Bater o candidato em ≥3 dos 5 eixos do Decision Index, banco fixo de 300 itens PT+EN, protocolo publicado.
- KL ≤ 0,06 nats/token contra o BF16 no corpus dourado.
- AES: −35% de tokens com nota igual ou maior (o Swift reporta 47% menos texto em modelo denso; em MoE eu miro menos).
- No PC: geração ≥ llama.cpp Q4_K_M na mesma máquina.

**Expectativa honesta:** trocar só de quantizador não deve dar nada. O próprio QUASAR mostra 41,0 vs 41,1 em 4 bits. "Melhor que todas as variantes publicadas" eu não assino. O que assino: "melhor que o candidato e que o Q4_K_M, medido e publicado".

## 4. Principal risco

**Contaminação do banco de teste.** Se os professores geram o treino *e* os itens de teste, vencemos contra nós mesmos e o número não vale nada. É barato de evitar e o dossiê não menciona. Segundo risco: a nuvem não sair.

## 5. Como provar na bancada

Três reprovações que matariam o trabalho se estivesse errado:

1. **Troca de professor.** Dois alunos: um só com traços do Fable, outro só com traços da Sonnet. Se empatam, "vários professores" é falso — o ganho veio do dado, não do método.
2. **4 bits não pode bater o BF16.** Se a versão de 4 bits superar a referência em qualquer eixo, há vazamento. Reprova na hora.
3. **Português.** Ganho em inglês com queda maior em português = contaminação. O corpus dourado PT é portão, não métrica secundária.

O **81.2** (alarme palavra por palavra) é o juiz de regressão de cada mudança.

## 6. Faixas de máquina

- **(A) 8 GB sem placa:** o Qwen4 não cabe, ponto. Roda um **irmão destilado** (1,5–3 B) feito pelo mesmo SDS a partir do nosso 35B. O pipeline passa a ter produto na faixa mais pobre.
- **(B) 16 GB:** 4 bits dá ~18–20 GB, não cabe. Roda a versão **2–3 bits** (onde o QUASAR é forte) ou um aluno de 7–14 B.
- **(C) 24 GB + 6 GB (o PC):** alvo. Sem tabela Engram, KV q8_0, especialistas divididos pelo **81.4**, MTP na placa.
- **(D) 32–64 GB + 12–24 GB:** modelo completo com Engram na RAM, mais especialistas na placa, e a referência BF16 — que só existe aqui.

## 7. Como cada professor entra

| Professor | Papel | Regra |
|---|---|---|
| Fable 5.2 | gera traços de código | mesmo professor do candidato → comparação justa |
| Sonnet 5.5 | gera e revisa em português | é o que o candidato não tem |
| GPT-6 Astra | gera par longo/curto do mesmo problema | dá a régua do AES |
| Opus 5.6 | juiz final | **nunca julga o que escreveu** |
| Todos | julgam entre si | rodação cega |

O banco de teste é escrito por professor que **não** gerou treino.

## 8. Onde discordo do dossiê

- **"Mais tensores treinados, incluindo roteadores" (r-0).** Errado na primeira rodada. O candidato congela roteadores de propósito, e ninguém mediu se o roteador top-8 sobrevive a 4 bits. Destravar roteador em MoE de 256 especialistas arrisca desequilíbrio de carga. Eu congelo roteador, treino cabeça de decisão separada (só leitura no backbone) e deixo o 81.6 decidir bits.
- **Engram no SSD como padrão.** Com 23,7 GB de RAM, 28–30 GB de pesos e ~10 GB de tabela, o padrão honesto é **rodar sem a tabela** e medir o delta. Se for pequeno, economizamos o maior item de memória do sistema.
- **Cascata com rho.** No PC o rho é ~1. A cascata que vale não é pequeno→grande: é **o próprio MTP** (1 camada, já no modelo) como rascunhador. Carregar um segundo modelo custa RAM que não temos. E é o **81.5** que decide quando ligar — a medição do dossiê (86% de aproveitamento e ainda assim mais lento) mostra que só a velocidade pode decidir.
- **Ordem A→B→C.** Eu inverteria: B e C primeiro.

## 9. Plano final com F81

81.1 → 81.2/81.3 → 81.4 + **81.8** (o arquivo atômico pesa mais ainda porque vamos gravar N variantes e adaptadores) → 81.6 → 81.5 → 81.7, este só se a medição mostrar ganho.

Regra de ouro: ganho de velocidade só conta medido no PC.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 13108 / saída 7504 tokens
