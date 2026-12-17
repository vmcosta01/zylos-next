<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas concretas + números (só o que o material traz)

- **Roteamento como LLM com RL:** *Router-R1* (arXiv 2506.09033) faz roteamento multi-LLM multi-rodada; o roteador alterna ações "think"/"route", usa recompensa规则based (formato + resultado + **custo**) e condiciona-se só a descritores simples (preço, latência, desempenho em exemplos), generalizando a modelos não vistos; supera baselines em 7 benchmarks de QA (o resumo não dá número).
- **MoE como roteador externo:** *MoER* (2612.18311) substitui text-embeddings por **padrões de ativação de experts** e melhora a eficiência de custo nos 12 routers avaliados; cascateia padrão-de-query (escolhe modelo) + padrão-de-resposta (decide chamar outro): ganho médio **2,6–4,9 pp** (4 splits ID) e **1,7–3,4 pp** (3 splits OOD), ao custo do melhor modelo único.
- **Decisão por token:** *Pro-Router* (2608.28726): pré-scorer leve de prompt antes de gerar + verificador que lê a **distribuição de probabilidade de amostragem de cada token** para decidir "entregar" ou "escalar"; dimensiona cada dispatch pela taxa de serviço **medida** do device, sem tuning manual.
- **Roteador como "decision model":** (2612.23206) API que devolve probabilidade por opção: 1 frase por opção = **+3,5 pts**; sobre 5.035 itens held-out, de **+0,02** (MIPROv2) a **+5,3** (ReAPO), até **+15,6** no MetaTool (199 tools); repo BjBodner/decision-model-prompt-.- **Drafter/spec decode real:** *Nemotron 3.5 Bolt E4B 4GB* (2611.20771), solto **com DFlash drafter**: **2,74×** decode por usuário vs. sem spec-decoding (concorrência 1) e **1,21×** throughput vs. Gemma-4-E4B-it com MTP; melhor média em 21 benchmarks com menos tokens de saída.
- **Rascunho paralelo/difusor:** *TwoTower* (2606.26493), sobre Nemotron-3-Nano-**30B-A3B**, ~2,1T tokens: torre AR congelada + torre difusora bidirecional em bloco mantém **98,7%** da qualidade com **2,42×** throughput wall-clock; código e pesos liberados.
- **KV cache por camada:** *YouZhi* (2606.05868): GQA→MLA adaptativo (FreqFold por camada) corta degradação de PPL em **até 35%** vs. uniforme; 7B: +12,3% e 2,69× concorrência; 14B: +7,0% e 2,43× — medidos em **Ascend/vLLM-Ascend**.
- **Referência de MoE 3B ativo e receita de treino:** *Nemotron-Cascade 2* (2603.19220, 30B/3B, nível IMO/IOI/ICPC com "20× menos parâmetros") + *Cascade RL* (2512.13607) + *AceReason 1.1* (2506.13284: escalar prompts rende mais que escalar respostas; entropia ajustada ~0,3).

## 2) O que funciona de verdade (e o que falhou)

Aviso honesto: **o material é só abstract de arXiv** — não há GitHub, r/LocalLLaMA nem HN, logo não há relato de usuário. A única evidência humana é o estudo anônimo do *ReX-GG* (2610.41901): precisão percebida **0,778** vs. gold humano, com saída JSON + peer-review anônimo contra alucinação e ponto único de falha. Falhas registradas no próprio material: routers supervisionados podem ficar **abaixo do melhor modelo único** (motivação do MoER, 2612.18311) e, no Banking77, **nenhum** dos 4 optimizers extras superou a baseline de 1 frase (2612.23206).

## 3) O que o zylos deve copiar/combinar

1. **Pré-scorer + verificador por token** (Pro-Router, 2608.28726) sobre um roteador minúsculo: é a única técnica que decide token a token e por taxa medida — encaixa em SSD+RAM+GPU, onde a latência muda conforme o offload.
2. **Roteador como decision model** com probabilidade por opção (2612.23206): barato, mensurável, e evita a falha do Banking77 se começar com 1 frase por opção.
3. **Reaproveitar o roteador interno do próprio Qwen4-35B-A3B** (MoER, 2612.18311): os logits do MoE já existem, custo ~zero, e o paper mostra ganho real de 2,6–4,9 pp ID.
4. **Drafter dedicado** no estilo DFlash (2,74×/1,21×, 2611.20771) e, se quiser ambicioso, a torre difusora em bloco do TwoTower (2,42×, 98,7%).
5. **KV cache FreqFold por camada** (2606.05868): copie a *mecânica* (tamanho por camada), que é o que permite graduar camada-a-camada entre VRAM/RAM/NVMe.
6. **Treino do modelo 4-bit**: Cascade RL por domínio + destilação on-policy (2603.19220; 2512.13607) e RL com entropia ~0,3 (2506.13284).## 4) Hype / não serve para o nosso PC

- 2,69×/2,43× do YouZhi: é **Ascend**, não RTX 3050 6 GB.
- "20× menos parâmetros" e medalhas (2603.19220) são marketing de inteligência, não tok/s local.
- *Cascade: Token-Sharded Private LLM Inference* (2507.05228): SMPC/privacidade, irrelevante em máquina única.
- ReX-GG serve só como padrão anti-alucinação, não como motor rápido.
- Ruído de busca por "decision": 1107.2338 (turbulência 2D), 1202.4918 (decisão quântica), hep-ex/0208028 (fonte Word), 1808.01474 e 1711.08769 (Microsoft Academic), cs/9809011 (TerraServer), 1902.10283 (Kinect), 2308.10669, 2506.17929 (ASTER), 2612.23553 (auditoria psiquiátrica).
- **Lacuna crítica:** nada no material mede quantização 4-bit, KLD, PPL pós-quant, offload RAM/NVMe ou descompilação de binários — "melhor que todas as existentes" ainda não é sustentável por essa coleta.

— claude-opus-5-5 via GhostCLI · entrada 7583 / saída 5771 tokens
