<!-- modelo: claude-sonnet-5-5 -->
## Aviso sobre o material recebido
Este bloco (`rascunho__arxiv.json`, parte 2/2) contém **três itens de arXiv** e **nenhum** repo GitHub, post do r/LocalLLaMA ou thread de Hacker News. Também não há um único número sobre VRAM, quantização 4-bit, KLD, PPL ou tok/s. Logo, ele não cobre o núcleo do seu problema (MoE 56,8 B em 6 GB de VRAM com offload SSD+RAM+GPU).

## (1) Técnicas/ideias concretas que aparecem, com números
- **NGPU-LM** (`arxiv.org/abs/2505.22857v1`, 28/05/2025): reposiciona o *design* das estruturas de dados de LM n-gram para operações paralelas otimizadas a GPU. Resultados medidos pelos autores: **overhead computacional < 7%** no decoding guloso; elimina **mais de 50%** da lacuna de acurácia entre *greedy* e *beam search* em cenários *out-of-domain*, sem o slowdown do beam search. Suporta transducer, encoder–decoder com atenção e CTC. Open-source.
- **D1HT** (`arxiv.org/abs/1408.7070v1`, 29/08/2014): DHT *single-hop*, auto-organizada e peer-to-peer, com mecanismo de **Quarantine** para reduzir overhead de peers voláteis. Números: redução de banda de **até uma ordem de magnitude** frente a DHTs single-hop concorrentes; latência **igual ou melhor que um servidor de diretório** nos experimentos citados.
- **Fragmento truncado**: só aparece "…iveness of our proposed ANPD", sem título, resumo ou número. **Inutilizável** — não construa nada em cima disso.## (2) O que "funciona de verdade" segundo usuários- **Não há evidência de usuário neste material.** Não há relatos de instalação, benchmarks reproduzidos por terceiros, nem falhas reportadas.
- Toda métrica acima é **medição dos próprios autores** (NGPU-LM e D1HT), em domínios que não são o seu (biasing de ASR e lookup P2P). Não há confirmação independente aqui, nem lista de "o que falhou".

## (3) O que o zylos deve copiar/combinar (e por que)
Isto é **inferência de design** minha, não número do material:
- **Padrão "estrutura estatística leve + decoding guloso" (NGPU-LM).** A ideia transferível é: manter um modelo barato e consultável em paralelo ao modelo grande, para *enviesar* sem pagar o custo de beam search. No zylos isso casa com um **cache n-gram/prefixo de rascunho** que sesga o Qwen4-35B-A3B e valida/rejeita em lote — é o "rascunho especulativo" feito de forma estatística, não com um segundo modelo em VRAM (o que é inviável em 6 GB).
- **Reestruturar dados para acesso paralelo, não para acessos sequenciais (lição explícita do NGPU-LM: "poor parallelization" era o gargalo).** É exatamente o que o "decompilador"/reescritor de arquivos precisa: mmap + varredura paralela de estruturas/offsets, em vez de parse sequencial de um arquivo de dezenas de GB.
- **Filosofia *single-hop* (D1HT).** O roteador de decisão deve resolver a escolha de experts/tier **em um único acesso de indexação**, sem cascata de consultas. Cascata = latência que você não tem em DDR5.
- **Quarantine (D1HT) para o tier "morde SACO".** O mecanismo de isolar peers voláteis em vez de bloquear é análogo bom para páginas de RAM evictadas ou leituras NVMe atrasadas: marcar o bloco como suspeito, seguir em outro caminho e revalidar depois — em vez de travar o pipeline todo.

## (4) Hype / o que não serve para este PC
- **D1HT em si não serve.** É infraestrutura P2P para datacenters e aplicações com milhões de usuários; a comparação de latência é contra servidor de diretório, não contra inferência em GPU. Use só a *metáfora* (single-hop, quarentena).- **Do NGPU-LM, não use as métricas como meta.** "<7%" e ">50% de gap" são para contexto de ASR (transducer/CTC); não têm correspondência com um MoE de texto. Transfere a arquitetura de dados, não os números.- **Nada aqui resolve 56,8 B totais vs 6 GB de VRAM**, nem qualidade de 4-bit, nem política de offload. Não decida nada do seu plano com este arquivo.
- **O item ANPD truncado é ruído.** Descarte.
**Pendente:** o que faltava (repos, posts, HN) provavelmente está na parte 1 ou num arquivo trocado. Mande-o que eu comparo números de verdade — inclusive se alguém já rodou MoE grande em VRAM de 6 GB.

— claude-sonnet-5-5 via GhostCLI · entrada 987 / saída 2604 tokens
