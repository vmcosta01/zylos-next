<!-- modelo: claude-opus-5-5 -->
## 0) Escopo do material (leia antes)
Este lote contém **só resumos de arXiv** (tema: hiper-redes que geram LoRA). **Não há** repositórios GitHub, nem posts do r/LocalLLaMA, nem comentários do Hacker News. Também **não há nenhum número** de tokens/s, KLD, PPL, RAM ou latência de inferência. Onde você pediu "segundo usuários", a resposta honesta é: esse material não existe aqui.
## 1) Técnicas concretas com números medidos
- **Drag-and-Drop LLMs (DnD), arXiv:2506.16406** — hiper-rede/prompt→pesos: até **12.000× menos overhead** que fine-tuning completo e ganhos médios de até **30%** sobre os melhores LoRAs treinados em raciocínio comum, matemática, código e multimodal; gera parâmetros "em segundos".
- **Text-to-LoRA (SakanaAI), arXiv:2506.06105** — treinada com **9** adaptadores pré-treinados (GSM8K, ARC etc.); LoRAs reconstruídos *empatam* os específicos por tarefa, comprime centenas de LoRAs e generaliza zero-shot.
- **LoRA-RITE, arXiv:2410.20625** — trocar Adam por LoRA-RITE em Gemma-2B: **+4,6%** em Super-Natural Instructions e **+3,5%** em HellaSwag/ARC/GSM8K/OpenBookQA.
- **Hard-Routed MoR-LoRA, arXiv:2606.31413** — top-1 rígido por token + straight-through; preserva o comportamento do especialista com bem menos parâmetros treináveis; a análise mostra que **misturas suaves concentram a massa quase toda em um único especialista**.- **ECR-LoRA, arXiv:2612.02986** — Core LoRA (blocos iniciais) + LoRAs residuais (blocos finais); **melhor acurácia final em 4/4** benchmarks e melhor média em 3/4.
- **MapReduce LoRA, arXiv:2511.20629** — +36,1%/+4,6%/+55,7% (GenEval/PickScore/OCR) e +32,7%/+4,3%/+67,1%; vídeo +48,1%/+90,0%; em Llama-2 7B helpful +43,4%, harmless +136,7% (tudo difusão/RLHF).
- **CARE-LoRA, arXiv:2607.11940** — reconstrução de ativações comprimidas: reduz muito a memória sem números absolutos; código em github.com/fishandyu/CARE-LoRA.
- **PLoP, arXiv:2506.20629** — escolha automática de onde colocar LoRA; supera as heurísticas usuais (sem número único).
- **Hypernet p/ personalização on-device, arXiv:2609.24979** — gerar LoRA por passe de frente só; evita a latência do ICL (sequência maior) e o custo do PEFT.
- **LoRA-C, arXiv:2410.16954** — regra empírica: melhor desempenho quando **α/r é constante**.
## 2) O que funciona na prática
Sem relatos de campo, a única evidência é de autores, e ela converge: geração de LoRA por hiper-rede **funciona** quando o adaptador-alvo é pequeno e o roteamento é rígido (DnD, T2L, MoR-LoRA). O que **falha**, segundo os próprios papers: soft-routing/mistura ponderada (MoR-LoRA, 2606.31413) e compartilhamento indiscriminado de adaptadores — "compartilhar/mergear promiscua representações; isolar custa transferência" (ECR-LoRA, 2612.02986).

## 3) O que o zylos deve copiar e combinar
1. **Roteador = MoR-LoRA + ECR-LoRA**: top-1 rígido por token (não mistura suave) e, de graça, um sinal de roteamento por **entropia/incerteza do Core** — exatamente seu "modelo de decisão", sem retraining e sem IDs de tarefa (2606.31413; 2612.02986).
2. **Rascunho especulativo = hiper-rede小 gerando LoRA de rascunho** no estilo 2609.24979/2506.06105: o custo é um passe de frente, não uma sequência maior — crítico num i5-13420H com banda DDR5 limitada.
3. **"Decompilador" = LoRA como camada cirúrgica reversível**: reescrever comportamento sem tocar no peso congelado; a *Bounds in Hypernetwork Theory* (2512.14707) oferece a ideia de *views* com escopo conservador e identidade preservada — mas é matemática pura, sem números, e não resolve abrir arquivos nem decompilar binários (fora do material).
4. **Se for treinar**: PLoP (colocação), LoRA-RITE (otimizador, +4,6%), CARE-LoRA (memória) e α/r constante (LoRA-C).

## 4) Hype / não serve para o nosso PC
- Todos os números de MapReduce LoRA são de difusão/vídeo; **não transferem** para um MoE de texto.
- UnHype (2602.03410), HyperErase (2609.31154), B-LoRA (2403.14572), Text-to-Motion (2605.13333): unlearning/estilo/imagens — fora do alvo.
- LoRA-FAIR (2411.14961) exige federação multi-cliente; Attention as a Hypernetwork (2406.05816) e Boundaries (2512.14707) são teóricos.
- **Ruído do lote**: RADx Data Hub (2502.00265) e Drag and Drop in GUI (1404.7121).
- E o ponto mais importante: **nada deste material mede 4 bits, MoE, KV, VRAM ou t/s**. Qualquer número de velocidade/RAM "derivado daqui" é inventado — precisa de outro lote (llama.cpp/ik_llama, benchmarks locais) para o i5-13420H + RTX 3050 6 GB.

— claude-opus-5-5 via GhostCLI · entrada 8427 / saída 3766 tokens
