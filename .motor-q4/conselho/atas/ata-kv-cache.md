# ATA — Conselho Zylos · Tema: KV-cache

**Presidente:** Claude Fable 5.2 (Anthropic). **6 de 12 convidados responderam; 4 não existem mais no catálogo.** **2 propostas vieram com revisão independente ERRO_GRAVE** (nvidia/nemotron-3.5-super-vl-120b-a12b e qwen/qwen4-35b-a3b): nelas, só metas e opiniões valem — nenhum fatoou número refutado pela revisão foi usado como base abaixo.## 1. DECISÃO e motivo
**Decisão:** KV híbrido em três camadas, medido antes de prometido. (i) **Quente (RAM):** só as 10 camadas de atenção esparsa têm KV por token; K em INT8 por canal, V em 4 bits por token (regra KIVI), posição 0 sempre exata. As 30 camadas Gated DeltaNet têm estado fixo (~60 MB) em RAM pinada — não entram no KV. (ii) **Fria (SSD):** prefixo estável (system prompt, ferramentas) e a tabela Engram (~20,5 B, camada 2) via `--ple`, com LRU de linhas quentes. (iii) **Gabarito F81.1** em Rust como segunda referência de paridade, ao lado do loopy.

**Motivo:** é o único desenho que respeita o que foi medido: KV quente em SSD custa ~18× mais lento (0,043 s → 0,798 s, `giga`); q8_0 é quase grátis (ΔPPL 0,0043 vs. f16), mas 4 bits em V por token é arriscado (KIVI: GSM8K 13,50 → 5,76 a 2 bits). E nenhum método publicado foi testado num MoE de 35 B híbrido — então a decisão é de método, não de número.

## 2. De quem copiamos e licença

- **KIVI** (arXiv:2402.02750) — regra K por canal, V por token. Licença de código não confirmada: copiamos a ideia.
- **CacheBridge** (arXiv:2611.12062) — mapa linear por camada + refino KL, qualidade nativa dentro do IC 95%. Licença não confirmada: metodologia.
- **Sisyphbaous-DT-Project** — K8V4 (K INT8 + V Q4_0), slot 1.056 → 816 B, KV de 512K: 5,16 → 3,98 GiB. Licença não confirmada.- **LiteRT** (google-ai-edge/litert, Apache-2.0) — F81.1, 81.4, 81.6, 81.8. Citar origem; não entra direto (é C++, a casca Rust não usa a placa NVIDIA).- **llama.cpp** (MIT) — linha de base q8_0 e `--ple`.- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; dados CC-BY-4.0) — ponto de partida: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, **sem benchmarks no cartão**.

## 3. Número-alvo e contra qual variante**Alvo:** KV de **20,5 KiB/token → ≤ 10 KiB/token** (K8V4), hit-rate de prefixo **≥ 90%** entre conversas novas (F57.11), KLD médio **≤ 0,000362** (barra do fork g002b) e retenção **≥ 97,6%** (melhor par NVIDIA, Qwen3 14B→32B — referência, não garantia para o nosso caso). Velocidade: **≥ 15,5 t/s em 32K** (Ember, RTX 8 GB) — ponto de partida, não promessa.

**Contra:** o candidato banyohavlusu23. Ele usa KV q8_0 e não publica benchmark. Nós fazemos melhor com: nossos próprios traços via GhostCLI, vários professores (não um só), português no corpus dourado (68.1), mais tensores treinados (não só atenção/GDN/compartilhado) e avaliação publicada (60 tarefas + 240 de regressão, SelfForge).

## 4. DIVERGÊNCIAS

- **"KV q4_0 é grátis" vs. "destrói a qualidade"** (Opus 5.5, Sonnet 5.5, GPT-6 Astra, Nemotron): **a segunda leitura vence.** q8_0 é quase grátis; 4 bits é bom para K por canal e arriscado para V por token. Muda o desenho: K8V4, não "tudo 4 bits".- **Transferência de KV professor → aluno** (Opus 5.5, Sonnet 5.5, GPT-6 Astra defendem; Qwen4-35B discorda): **divergência real, muda o plano.** O CacheBridge foi testado só em modelos densos; o `cache_compat.py` exige `num_key_value_heads`/`head_dim` idênticos; nenhuma fonte transfere KV entre camadas lineares e de atenção. Decisão: tratar como **hipótese** — primeiro reuso entre as nossas próprias variantes (rascunho → alvo, checkpoint → checkpoint); professor → aluno só se o teste de paridade passar. Sem logit-KL entre tokenizers diferentes: usamos supervisão por verificador (SDS) e por preferência.
- **"Liberar ~10 GB de RAM"** (Qwen4-35B): **falso a 32K** — são ~400 MB. 10 GB só a 1M de contexto, inviável no PC (1M ≈ 20,5 GB de KV). Muda a promessa: o ganho no PC é largura de banda, não RAM.
- **SSD para decode** (Nemotron): **rejeitado.** SSD só para prefixo frio e Engram; KV quente fica em RAM/VRAM.
- **MTP dentro dos 27.796 B/token** (Qwen4-35B): estado de rascunho é transitório, não cache por token — infla o orçamento em ~7%. Aceito como correção de contagem.

## 5. O que fica para TESTE na bancada antes de decidir de vez
Critérios que falhariam se o trabalho estivesse errado:

1. **F81.1:** motor e gabarito rodam a mesma entrada; erro posto de propósito é apontado na camada certa; tolerância 0,001 nas contas de precisão normal.
2. **F81.2:** reprova se a lista das 32 próximas palavras mudar além do limite, se o texto se separar antes da 8ª palavra, se houver repetição, queda > 7% de velocidade ou memória + 256 MB.
3. **F81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa, deve dar a mesma resposta.
4. **F81.5:** rascunho só reprova se a queda passar de 5 pontos ou do desvio, o que for maior (mínimo 20 perguntas; na CPU, 86% de aceitação mas mais lento que o alvo — velocidade decide).
5. **F81.8:** interromper a gravação em vários pontos sempre deixa arquivo inteiro e utilizável.
6. **Teste que mata:** recuperação em 32K/128K ≥ baseline − 1 ponto. Se passar nos testes curtos e falhar aqui, a quantização está errada — é o teste que decide.
7. **F81.7:** leitura de 8 mil palavras ≥ 15% mais rápida no PC do usuário, senão o item é descartado. **F81.4:** uso real da placa no máximo 10% diferente do previsto, com folga de 512 MB. **F81.6:** busca de bits só vale se mudar menos as respostas que o 4 bits por igual, com arquivo no máximo 10% maior.

## 6. O que roda em cada faixa de máquina

- **(A) 8 GB sem placa:** Qwen4 completo não cabe com folga. Roda o nosso modelo destilado pequeno, KV q8_0, contexto curto (≤ 4K). O esforço é no destilado, não no KV.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits com KV K8V4, prefixo frio no SSD, estado GDN em RAM. Contexto moderado (16K–32K); MTP desligado se não acelerar.- **(C) 24 GB + RTX 3050 6 GB (PC do usuário):** foco. Planejador F81.4 coloca especialistas quentes na placa (folga de 512 MB), resto em RAM; KV ≤ 10 KiB/token; Engram no SSD com LRU; trava de um processo por vez; MTP só se a medição confirmar ganho.
- **(D) 32–64 GB + placa 12–24 GB:** KV longo (128K+), mais camadas na placa, Engram mais em RAM, busca de bits F81.6 completa e destilação local.

## 7. Riscos no PC do usuário
1. **Nenhum número de KV foi medido no PC** (i5-13420H, 23,7 GB, RTX 3050 6 GB) — todas as referências são A100/H100/RTX 3090/4070/M4 Pro. Medição primeiro.
2. **Placa já causou tela azul** — trava de um processo por vez é obrigatória; encher a VRAM sem folga é o risco que F81.4 quer evitar.
3. **MNN desliga o prompt cache quando `mNgramEmbedding` está ativo** — Engram no SSD pode quebrar o cache de prefixo; testar antes de confiar.
4. **CacheBridge em MoE híbrido é hipótese** — pode falhar nas 30 camadas lineares; fallback é KIVI puro.
5. **Português:** destilação só em inglês pode piorar o português — corpus dourado (68.1) é portão, não bônus.
6. **Custos de nuvem são estimativas** (8 GPUs H100, 12–36 h, US$ 150–400) — rodada pequena primeiro.

## Adendo — os professores GhostCLI e o estado da arte

- **Opus:** traços de raciocínio longo e redação em português (portão 68.1).
- **Fable:** traços de código e depuração (linha do candidato, em volume e com português).
- **Sonnet:** julgar qualidade da destilação e revisar português.
- **GPT-6 Astra:** juiz de estado da arte, comparar com publicados e revisar a avaliação pública.
- **Julgamento:** três juízes em par, com troca de posição para remover viés de ordem; maioria decide. **Revisão:** os juízes recebem o relatório da bancada e tentam encontrar onde a quantização quebrou.

**Prova de estado da arte:** KLD ≤ 0,000362, retenção ≥ 97,6%, decode ≥ 15,5 t/s em 32K medido no PC real, hit-rate ≥ 90%, KV ≤ 10 KiB/token, 60 tarefas + 240 de regressão sem regressão, corpus dourado em português aprovado e avaliação publicada. **Fato medido** é o que a bancada confirmou; **aposta** é tudo o mais — inclusive os números do Google, que são ponto de partida, não promessa.

— claude-fable-5.2 via GhostCLI · entrada 27778 / saída 2598 tokens
