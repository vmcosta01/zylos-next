<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "KV de 20,5 KiB/token → ≤ 10 KiB/token" e "slot KV 1.056 → 816 B" misturam métricas incompatíveis: o dossie dá 20.480 B/token de KV puro (20,5 KiB) e o K8V4 é 1.056→816 B por slot; a resposta trata os dois como se fossem a mesma unidade, sem explicar que 816 B é por slot de camada, não por token total— a meta de 10 KiB/token não decorre do K8V4.
- "decode ≥ 15,5 t/s em 32K (Ember, RTX 8 GB)" apresentado como referência de velocidade sem ressalva de que é de outro modelo/placa e não do Qwen4; o dossie marca isso como [MEDIDO] de Ember, não do nosso PC — a resposta não deixa claro que é só ponto de partida.
- "KLD médio ≤ 0,000362 (barra do fork g002b)" e "retenção ≥ 97,6%" usados como prova de estado da arte, mas 97,6% é do par Qwen3 14B→32B (NVIDIA), não de professor→Qwen4; a resposta não distingue que é o melhor par publicado, não uma garantia para o nosso caso.
- "MTP ~83% de aceitação" atribuído ao QUASAR, mas o dossie diz que é medição do QUASAR no modelo deles; a resposta não deixa claro que não foi medido no Qwen4 nem no PC do usuário.
- "hit-rate de prefixo ≥ 90% entre conversas novas" e "KV ≤ 10 KiB/token" listados como critérios de estado da arte, mas o dossie só garante ≥90% como meta do F57.11 e 10 KiB como meta da Etapa 3 — a resposta os apresenta como se já fossem resultados esperados, não metas a medir.
- Faltou o que o dossie pede: dizer explicitamente que o candidato banyohavlusu23 tem SEM benchmarks no cartão e que a vantagem nossa é publicar avaliação — a resposta menciona "sem benchmarks publicados" mas não usa isso como critério de superação (mais tensores treinados, português, vários professores).
- Faltou mencionar que o CacheBridge foi testado só em modelos densos e que a transferência entre camadas lineares e de atenção nunca foi publicada — a resposta diz "hipótese, não fato" mas não cita o cache_compat.py exigindo num_key_value_heads/head_dim idênticos.
- "Engram no SSD, lida sob demanda com LRU" sem o aviso do dossie de que o MNN desliga o prompt cache quando mNgramEmbedding está ativo (m012) — risco de cache de prefixo quebrado não citado.

— claude-opus-5-6 via GhostCLI · entrada 10747 / saída 616 tokens

--- PROPOSTA ---
**Proposta: KV cache para o nosso Qwen4-35B-A3B (4 bits, motor próprio)**

**(1) O que fazer**

Separar o que cresce com o contexto do que não cresce. No Qwen4, só as 10 camadas de atenção esparsa precisam de KV por token (~20,5 KiB/token medido). As 30 camadas Gated DeltaNet têm estado fixo (~60 MB) e não entram no KV cache.

- **KV híbrido:** K em int8 por canal, V em q4_0 por token (regra do KIVI), posição 0 sempre exata (token sink). Começar tudo em 4 bits e subir para 8 só nas partes frágeis, medindo cada passo e desfazendo o que não ajuda (F81.6).
- **Prefixo frio:** tabela Engram (~20,5 B, camada 2) fica no SSD, lida sob demanda com LRU de linhas quentes. Nunca colocar KV quente de decode em SSD.
- **Cache de prefixo do zylos:** instruções e ferramentas idênticas byte a byte entre inícios; hit-rate de prefixo ≥ 90% entre conversas novas.
- **Transferência professor → aluno:** mapa ridge por camada + auto-destilação com perda KL (ideia do CacheBridge), adaptado para MoE híbrido (30 lineares + 10 atenção), usando professores GhostCLI.
- **Gabarito em Rust (F81.1):** versão lenta e simples que confere o motor rápido camada por camada.
- **Arquivo seguro (F81.8):** gravar em provisório e trocar ao fim, com conferência de cabeçalho e rodapé.

**(2) De quem copiar**

- Artigo **KIVI** (arXiv:2402.02750): regra K por canal, V por token. O dossie não cita código; copiar a ideia, não o código.
- Artigo **CacheBridge** (arXiv:2611.12062): mapa linear por camada + refino KL. Licença de código não confirmada no dossie; copiar a metodologia.
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (Apache-2.0; dados CC-BY-4.0): base GGUF, LoRA rank 32, KV q8_0. Copiar formato e ponto de partida; superar sem benchmarks publicados.
- **google-ai-edge/litert** (Apache-2.0): gabarito F81.1, planejador de memória F81.4, arquivo seguro F81.8. Código aberto, citar origem.

**(3) Número esperado e contra quem**

- Meta: KV de 20,5 KiB/token → ≤ 10 KiB/token; hit-rate de prefixo ≥ 90%; KLD médio ≤ 0,000362; retenção ≥ 97,6% na transferência professor → aluno.
- Contra **K8V4** (Sisyphbaous-DT-Project): slot KV 1.056 → 816 B, 512K de 5,16 → 3,98 GiB. Devemos bater isso no nosso Qwen4 com MoE + Engram e, diferentemente do candidato, publicar benchmarks.
- Contra **CacheBridge**: qualidade nativa dentro do IC 95%.
- Referência de velocidade: ≥ 15,5 t/s em 32K (Ember, RTX 8 GB), mas só vale se medido no PC do usuário.

**(4) Principal risco**

Nenhum método publicado foi testado em MoE de 35 B com atenção híbrida + tabela Engram de ~20 B. Não existe transferência de KV entre camadas lineares e de atenção. O q4_0 em V por token pode colapsar a qualidade em contexto longo. Por isso: medição primeiro, promessa depois.

**(5) Como provar na bancada (critério que falha se estiver errado)**

- F81.1: motor rápido e gabarito lento rodam mesma entrada; teste aponta a primeira camada divergente; erro ≤ 0,001.
- F81.2: top-32 palavras, repetição, queda > 7% de velocidade ou memória + 256 MB reprovam.
- F81.3: mesma pergunta em duas conversas seguidas deve dar mesma resposta.
- F81.7: leitura de 8 mil palavras deve ficar ≥ 15% mais rápida no PC do usuário, senão descarta o item.
- F81.8: interromper gravação em qualquer ponto deve deixar arquivo inteiro.
- Falha crítica: se KV quente for para SSD, latência de decode salta ~18× (0,043 s → 0,798 s) e o teste de 8 mil palavras não acelera.

**(6) O que roda em cada faixa**

- **(A) 8 GB RAM, sem placa:** CPU apenas. Especialistas em 4 bits, roteador/atenção em 8 bits, Engram no SSD, KV curto (4K–8K). Sem MTP pesado. Lento, só curto contexto.
- **(B) 16 GB, sem placa ou placa pequena:** CPU (+iGPU). KV médio (16K–32K), Engram SSD + LRU, estado GDN em RAM. Rascunho leve.
- **(C) 24 GB + RTX 3050 6 GB (PC do usuário):** foco. Planejador F81.4 coloca especialistas quentes na placa, resto na RAM, com folga de 512 MB. KV misto q4_0/q8_0 na VRAM/RAM. Engram no SSD. Decode token-a-token com trava (1 processo por vez). MTP como rascunho.
- **(D) 32–64 GB + placa 12–24 GB:** mais camadas na placa, KV longo (128K+), Engram mais na RAM, múltiplos rascunhos e destilação local.

**Professores GhostCLI e estado da arte**

- **Opus:** gerar traços de raciocínio longo e corpus dourado em português (portão 68.1).
- **Fable:** gerar traços de código/debug (base do candidato prioritário) e destilar estilo.
- **Sonnet:** julgar qualidade da destilação e revisar português.
- **GPT-6 Astra:** juiz de estado da arte, comparar com publicados e revisar avaliação pública.

Métodos do qwen4-proprio: **QUASAR** (destilação professor → aluno, corte por grupo de 128 pesos), **SDS** (aluno gera sozinho, freio on-policy, LoRA), **AES** (RL, resposta curta como régua, menos hesitação), **SoloSpec** (adaptadores LoRA ligados/desligados por passada), **MTP** (cabeça de 1 camada como rascunho, ~83% aceitação).

Prova de estado da arte: KLD ≤ 0,000362, retenção ≥ 97,6%, decode ≥ 15,5 t/s em 32K, hit-rate ≥ 90%, KV ≤ 10 KiB/token, 60 tarefas + 240 regressão (SelfForge), avaliação publicada e corpus português aprovado.

**Discordo do dossie quando:**

- Diz que q4_0 é “grátis”: não é para V por token; KIVI mostra erro 5× maior se quantizar K por-token. Nossa regra é K por canal, V por token, não “tudo 4 bits”.
- Aponta CacheBridge como melhor prático: é o melhor publicado, mas em modelos densos. Para nosso MoE híbrido é hipótese, não fato.
- Sugere KV em SSD para decode: o dossie mesmo cita o giga (18× mais lento fora da VRAM). SSD só para prefixo frio/Engram.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 10628 / saída 7150 tokens
