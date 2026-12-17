<!-- modelo: claude-sonnet-5-5 -->
## Aviso de coleta (define tudo abaixo)

O `decisao-roteador__hn.json` tem **3 itens**: nenhum repo GitHub, nenhum post do r/LocalLLaMA, nenhum paper de arXiv, e **zero números medidos** (sem KLD, PPL, tokens/s, RAM ou benchmark). Dois dos três são a mesma postagem da Microsoft. Logo, não existe "número medido" que eu possa citar sem inventar — e você pediu para não inventar.

## (1) Técnicas/ideias concretas que aparecem no material- **NVIDIA "Nemotron 3.5 Decision"** (developer.nvidia.com/blog): pitch "fast, accurate decisions to AI agents". Ideia: modelo pequeno e especializado em **decidir/rotear para agentes**, não em gerar texto longo. Sem número no material.
- **"Microsoft-Decision-1.1 is now GA"** (commandline.microsoft.com, 8 pontos em 2026-11-17; reapostado com 2 pontos em 2026-11-19): pitch "fast, low-cost decision making". Sem número no material.
- **"Where's the Moat in Decision Models?"** (HN, 2 pontos): única amostra de opinião da comunidade. É uma **pergunta**, não afirmação — o sinal é ceticismo sobre valor defensável, não sobre qualidade técnica.
- **Padrão comum aos dois fornecedores**: a decisão é vendida como **produto separado** do LLM generalista. Ou seja: roteador é componente de primeira classe, não truque de prompt.

## (2) O que funciona de verdade / o que falhou

- **Não respondível a partir deste material**: não há um único comentário de usuário.
- Proxy enfraquecido: 8 e 2 pontos = engajamento quase nulo → **nenhuma evidência de adoção prática**. E a única thread com discussão pública pergunta sobre "moat", não sobre desempenho.

## (3) O que o zylos deveria copiar ou combinar

Do material só dá para copiar **o enquadramento**; a arquitetura tem que vir do seu hardware (i5-13420H, 23,7 GB DDR5, RTX 3050 6 GB, NVMe) e do seu alvo (Qwen4-35B-A3B: 56,8 B totais, ~3 B ativos).

- **Copiar a separação roteador / modelo grande**, exatamente como NVIDIA e Microsoft fazem (fontes acima). Um roteador pequeno e treinado à parte decide: qual grupo de experts toca, qual rascunho usar, e quando baixar para CPU/NVMe.
- **Combinar roteador → rascunho especulativo → verificação**: o roteador prevê o caminho barato; o modelo 4-bit só confirma. Isso é a única forma de o offload parar de "travar": o roteador decide *quanto* offload é necessário, em vez de despejar 56,8 B no orçamento de 6 GB de VRAM.
- **Aritmética do seu próprio prompt** (não é número de fonte): 56,8 B em ~4 bits dão ~28–30 GB de pesos só isso — acima da VRAM e apertado contra os 23,7 GB de RAM. Com ~3 B ativos, o ganho real vem de **não tocar todos os experts**; por isso rotear bem vale mais que comprimir mais.
- **Instrumentar antes de comparar**: como a fonte não dá números, as métricas canônicas que o zylos deve medir são KLD/pessoas vs. FP16, PPL, tokens/s (GPU pura vs. GPU+RAM+SSD), pico de RAM e **taxa de aceite do rascunho**. O "melhor que todas as existentes" só é demonstrável com esses números medidos por você.
- **O material não fala nada sobre decompilação**: a parte "decompilador" é aposta sua, sem apoio nas fontes coletadas.## (4) O que é hype ou não serve para o PC

- **Ambos os lançamentos existem só como anúncios de blog/GA** no material: nada indica pesos locais, tamanho, licença ou requisito de RAM. **Não se pode afirmar** que Nemotron 3.5 Decision ou Microsoft-Decision-1.1 caibam em 6 GB.
- **"Moat"** é pauta de negócio de quem vende API — irrelevante para o zylos.
- **Erro a evitar**: achar que um modelo de decisão dispensa quantização ou offload. O material não sustenta isso.
- **Falha operacional**: esta coleta não cobre o tema. Repetir a busca incluindo r/LocalLLaMA, arXiv e repos de *routing* / *speculative decoding* / *MoE offload* é o próximo passo para ter números reais — e remover o post duplicado da Microsoft, que infla a amostra.

— claude-sonnet-5-5 via GhostCLI · entrada 611 / saída 3255 tokens
