<!-- modelo: claude-fable-5.2 -->
## Aviso de procedência (leia primeiro)

O arquivo `decompilador-modelo__hn.json` contém **8 itens do Hacker News, nenhum deles sobre quantização de LLM, MoE, offload SSD/RAM, roteamento, decodificação especulativa ou engenharia reversa de pesos**. São, na prática, itens sobre vibe coding, um framework web, simulações de pesquisa e um prompt anti-alucinação. Não há repositórios GitHub de quantização, nem posts do r/LocalLLaMA, nem resumos de arXiv no material. Portanto, **não vou fabricar números**: abaixo separo rigorosamente o que o material sustenta do que ele não cobre.

## (1) Técnicas/ideias concretas com número medido
**Nenhuma técnica do seu tema aparece.** Inventário completo das 8 fontes, com o que cada uma é:

| Fonte | Pontos | Relevância para o tema |
|---|---|---|| "Show HN: prompt para parar a alucinação do Gemini" (2026-02-10) | 2 | Zero. É prompt, sem URL, sem métrica |
| "A Software Architect's Level-Headed Take on Vibe Coding" (2025-06-30) | 1 | Zero. Ensaio de opinião |
| "Show HN: TX-2 ECS" (2025-11-25) | 4 | Zero. Framework web (tx-2.dev) |
| "Show HN: business SIM onde humanos beat GPT-5 by 9.8X" (2025-11-19) | 23 | Zero. Sem URL, sem detalhe metodológico || "Show HN: Deslop" — `github.com/etodanik/deslop` (2026-11-16) | 17 | Tangencial. Skill de pós-processamento de texto, com base em linguística de corpus/psicolinguística |
| "Ask HN: What explains the recent surge in LLM coding capabilities?" (2026-02-15) | 12 | Tangencial. Discussão aberta, sem números primários |
| "Ask HN: por que nenhum provedor deixa editar/apagar mensagens" (2025-06-22) | 3 | Zero |
| "Launch HN: Roundtable (YC S23)" — simular pesquisas com IA (2023-07-25) | 121 | Tangencial. Não há dado de KLD/PPL/velocidade no item |

**Zero números de velocidade (tok/s), KLD, PPL, RAM ou benchmark.** Qualquer cifra que eu colocasse aqui seria inventada.
## (2) O que funciona de verdade na prática (e o que falhou)
**Indepescorribil.** Não há relatos de usuário sobreGGUF, `llama.cpp`, offload de experts MoE, KLD de quantização ou uso de VRAM+RAM+SSD. Não há nem relato de fracasso. Este ponto é uma lacuna total de coleta, não uma conclusão sua ou minha.

## (3) O que o zylos deveria copiar/combinarDo material disponível, **só há uma coisa aproveitável, e é marginal**: o `etodanik/deslop` (17 pontos, 2026-11-16) — uma "skill" ancorada em linguística de corpus. Ela não é um decompilador de modelo; serve, no máximo, como camada de **pós-processamento de estilo** na saída do seu rascunho especulativo. Copiá-la não ajuda a superar as quantizações de 4 bits.

Para os três objetivos centrais (roteador, rascunho especulativo, "decompilador"), **o material não dá base para recomendar nada**, e eu me recuso a chutar. O que faz falta — e que você precisa coletar antes de decidir — são estes alvos de busca:- **Quantização MoE**: medições de KLD/PPL por bits por camada de expert (não média global), em posts do r/LocalLLaMA e benchmarks deGGUF/`llama-quantize`/imatrix.
- **Offload híbrido**: números de tok/s com `--n-gpu-layers`, `--override-tensor`, mmap de pesos no NVMe vs. RAM — o gargalo do i5-13420H é PCIe e latência de página, não a largura de banda da DDR5.
- **Speculative decoding**: taxa de aceite por tamanho de draft, e o custo de carregar o draft model.
- **Roteamento de experts**: papers sobre expert choice / cache de experts, que é o que decide se 3 B ativos cabem em 6 GB.
- **Engenharia reversa de binários**: Ghidra/retdec/Binary Ninja e literatura de lifting — tema separado, e o seu "abrir e reescrever o arquivo do modelo" (GGUF/safetensors) é format hacking, não decompilação. Não confunda os dois no desenho do zylos.

## (4) O que é hype ou não serve para este PC

- **"Humanos beat GPT-5 by 9.8X"** (23 pontos): número sem URL, sem metodologia, sem amostra. Trate como marketing.
- **O prompt anti-alucinação** (2 pontos, sem URL): não é infraestrutura; não move ponteiro nenhum para o seu orçamento de 6 GB de VRAM.
- **Vibe coding / TX-2 ECS**: fora do escopo.
- **Roundtable** (121 pontos): popular ≠ aplicável; é simulação de pesquisa, não inferência local.
- **Regra geral para o i5-13420H + RTX 3050 6 GB**: qualquer fonte que não traga **tok/s medidos com o modelo real carregado** e **pico de RAM/VRAM** é ruído para o seu caso. Com 56,8 B totais em ~4 bits, o corpo do MoE tem de viver em mmap/RAM; se a fonte não reportar o custo de paging, ela não serve para dimensionar o seu sistema.

**Recomendação de processo:** refaça a coleta com as palavras-chave da seção (3). Este lote foi coletado com um termo genérico demais e a resposta honesta é que ele não contém a informação que você pediu.

— claude-fable-5.2 via GhostCLI · entrada 900 / saída 2498 tokens
