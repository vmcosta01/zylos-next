<!-- modelo: claude-opus-5-5 -->
## 0) Aviso sobre a qualidade do material
Este slice (parte 1 de 1) traz **só títulos + pontos do HN + datas**. Não há tabela de KLD, PPL, RAM ou latência em nenhum item. Os únicos números citáveis são os que estão dentro dos próprios títulos. Tudo abaixo está ancorado nisso.

## 1) Técnicas/ideias concretas (com número, quando existe)- **Qwen4-35B-A3B** (HF `Qwen/Qwen4-35B-A3B`, **1039 pts**, 04/12/2026): o modelo-base. Nenhum número no corpus; `artificialanalysis.ai/models/qwen4-35b-a3b` (**32 pts**) existe como fonte de benchmark independente, mas o slice não traz os valores.
- **`Djordje-Stojanovic/dgx-spark-inferencetune` (4 pts): 100,2 tok/s num DGX Spark com "3 Python patches, 0 CUDA"** — o item de maior alavancagem: ganho de velocidade puramente por agendamento/seleção de kernel, sem escrever CUDA.
- **`EschaLabs/Qwen3.6-35B-A3B-Escha-W2` (3 pts): 2-bit, 12,3 GB, 225 tok/s numa 4090.** Único dado de tamanho do corpus (base diferente: Qwen3.6).- **`ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF` (2 pts): "quantization better-than-original"**, em GGUF → compatibilidade direta com o ecossistema llama.cpp.
- **`coderredlab/runNburn` (11 pts): 295B MoE a partir de um GGUF de 98 GB num desktop de 64 GB RAM** — pesos maiores que a RAM, com paging/streaming de NVMe.
- **`alesha-pro/llm.asm` (3 pts): Qwen4-35B-A3B rodando de um flash bootável** — inferência usando armazenamento como camada primária.- **`doug.sh/posts/qwen4-35b-a3b-r9700-benchmarks` (4 pts): contexto de 1M em 2× Radeon AI Pro R9700.**
- **`jeena.net/qwen4-35b-a3b` (10 pts): RTX 3060 12 GB é o ponto onde o modelo fica "útil".**
- **`runtimenotes.com` (5 pts): "Beyond tokens per second"** — crítica à métrica tok/s isolada.
- **Launch HN: General Instinct (YC P26) (63 pts): modelos de fronteira em edge** — defende roteamento para viabilizar edge, sem números.
- **`woct0rdho/transformers5-qwen3.5-recipe` (1 pt): LoRA sobre GGUF, 40 GB de VRAM.**
- **`whoreson/picolm` (3 pts)** e o post "prosumer hardware findings" (7 pts, sem URL): sem conteúdo técnico extraível.
## 2) O que funciona de verdade (e o que falhou)
- **Funciona, segundo usuários:** 12 GB de VRAM bastam para uso útil (jeena.net); patches só-em-Python dão salto de velocidade (inferencetune); MoE maior que a RAM funciona com spill (runNburn); rodar de mídia gravável funciona (llm.asm).
- **Falhou: nada.** O corpus não contém um único resultado negativo, thread de reclamação ou OOM. Isso é ausência de evidência, não evidência de sucesso. O único limiar implícito é o do jeena.net: abaixo de 12 GB ninguém no slice alega "útil" — e a RTX 3050 Laptop tem 6 GB.

## 3) O que o zylos deve copiar/combinar
1. **Copiar `inferencetune`** (100,2 tok/s com 3 patches Python, 0 CUDA): é o caminho mais barato para velocidade no nosso hardware, e é portável para Rust.
2. **Copiar a tese GSQ-RCO do ISTA-DASLab** ("better-than-original" no mesmo tamanho): é exatamente o tipo de claim que diferencia um 4-bit dos concorrentes. **Emitir em GGUF** dá credibilidade e baseline comparável de graça.
3. **Combinar `runNburn` + `llm.asm`**: streaming de experts com NVMe como camada 0, DDR5 como camada 1, 6 GB de VRAM como camada 2 (KV + partes compartilhadas). É a única arquitetura do corpus que usa SSD+RAM+GPU juntos — e é a resposta direta ao requisito "sem travar".
4. **Instrumentar como `runtimenotes`** (TTFT/tokens-úteis, não tok/s bruto): é a métrica que casa com "sem travar" e com o roteador.
5. **Roteador + rascunho especulativo:** `General Instinct` (63 pts, maior engajamento entre as entradas não-base) valida rotear para o modelo menor; o rascunho casa com a otimização de agendamento do `inferencetune`.
6. **Alvo de usabilidade:** o post do jeena.net é relato de usabilidade, não benchmark — o critério de "melhor" tem que ser "útil", não só KLD/PPL.
7. **Limite honesto:** nada no corpus cobre tarefa de **decompilação** nem reescrita de contêiner GGUF. O mais próximo é `llm.asm` (asm/AI OS). Esse módulo precisa vir de outra fonte.

## 4) Hype / não serve para o PC- **1M de contexto e 2× R9700** (doug.sh): irreal com 6 GB.
- **LoRA em 40 GB de VRAM** (woct0rdho): impossível aqui.- **225 tok/s em 4090** (EschaLabs): intransferível para 3050 Laptop; só o dado de 12,3 GB aproveita.
- **98 GB de GGUF em 64 GB de RAM** (runNburn): a técnica serve, o orçamento não (temos 23,7 GB).
- **General Instinct** e **"treinei um MoE por $1 aos 11 anos" (4 pts)**: marketing/sem dado técnico.
- **Risco central:** não existe nenhum KLD/PPL no material. Um claim de "melhor que todas" exige harness de avaliação próprio — o zylos terá que produzir o próprio número.

— claude-opus-5-5 via GhostCLI · entrada 1697 / saída 4724 tokens
