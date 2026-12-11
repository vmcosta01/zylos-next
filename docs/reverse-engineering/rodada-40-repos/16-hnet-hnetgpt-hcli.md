## goombalab/hnet (3673fe1, Python, MIT)
**O que é:** Implementação oficial do H-Net (artigo 2507.07955): modelo de linguagem hierárquico que aprende a dividir bytes em pedaços sozinho (chunking dinâmico), com checkpoints no HuggingFace.
**Como funciona:** `hnet/models/hnet.py` (encoder → roteador de fronteiras por similaridade cosseno → modelo principal → decoder), `hnet/modules/dc.py` (dechunk com média móvel sobre kernel Mamba2), `configs/*.json`.
**Para o zylos:** é arquitetura de treino de modelo; o zylos não treina modelos (F37 de fine-tuning foi arquivada). Nada a portar agora.
**Veredito:** descartar (acompanhar se surgirem modelos H-Net prontos para rodar localmente).

## CaraccioloFrancesco/HNet-GPT (0aab1ea, Python, MIT)
**O que é:** Protótipo que junta um "encoder hierárquico" com pedaços heurísticos (def/class) a blocos GPT-2 para gerar código; resultados pequenos e suspeitos (baselines com 0% de geração sugerem bug).
**Veredito:** descartar.

## h-network/h-cli (c8ab117, só Markdown)
**O que é:** O repositório atual só tem README, TRADEMARKS e LICENSE (licença restritiva, proíbe uso em datasets de ML). Nenhum código.
**Veredito:** descartar.
