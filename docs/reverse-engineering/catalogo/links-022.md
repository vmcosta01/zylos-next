# Catálogo — links 022 (sites, artigos, discussões e papers)

Triagem curta: texto da página baixado, resumo e veredito por um modelo barato, revisados por outro modelo. Só resumos com as palavras do modelo, nunca o texto da página.

**Vereditos:** analisar a fundo 1 · garimpar 5 · descartar 29 · inacessível 15

| # | link | tipo | veredito | assunto |
|---|---|---|---|---|
| 1 | <https://arxiv.org/abs/2303.16634> | paper | analisar a fundo | G-Eval: usar LLM com chain-of-thought e preenchimento de formulário como avaliador automático de qualidade de saídas de NLG, sem referência humana |
| 2 | <https://arxiv.org/abs/2305.17926> | paper | garimpar | Paper sobre vieses de LLM como juiz de avaliação e estratégias de calibração (FairEval) |
| 3 | <https://arxiv.org/abs/2306.05685> | paper | garimpar | Paper que introduz MT-Bench e Chatbot Arena, usando LLM como juiz para avaliar assistentes de chat e catalogando vieses desse tipo de avaliação. |
| 4 | <https://arxiv.org/abs/2308.00352> | paper | garimpar | MetaGPT: framework multiagente que codifica SOPs (fluxos de trabalho padronizados) como sequências de prompts com papéis em linha de montagem. |
| 5 | <https://arxiv.org/abs/2307.03172> | paper | garimpar | Paper clássico sobre degradação de uso de contexto longo: modelos usam melhor informação no início e no fim do contexto e se perdem no meio. |
| 6 | <https://arxiv.org/abs/2410.23657> | paper | garimpar | Detecção de vazamento de segredos (chaves, tokens, credenciais) em relatórios de issues usando regex + classificação contextual por LLM |
| 7 | <https://arxiv.org/abs/1901.05873> | paper | descartar | Tutorial de projective geometric algebra (PGA), framework matemático coordenado-livre para geometria euclidiana. |
| 8 | <https://arxiv.org/abs/1811.03600> | paper | descartar | Estudo experimental de 2018 sobre como aumentar o tamanho de lote afeta o tempo de treinamento de redes neurais com paralelismo de dados. |
| 9 | <https://arxiv.org/abs/1707.06347> | paper | descartar | Artigo acadêmico de 2017 que propõe o PPO, família de métodos de gradiente de política para aprendizado por reforço com atualizações de minibatch em várias épocas. |
| 10 | <https://arxiv.org/abs/1910.09700> | paper | descartar | Paper de 2019 que quantifica as emissões de carbono do treinamento de modelos de aprendizado de máquina e apresenta uma calculadora de emissões. |
| 11 | <https://arxiv.org/abs/1808.09700> | paper | descartar | Estudo acadêmico de 2018 sobre falhas metodológicas nas avaliações experimentais de técnicas de fuzz testing |
| 12 | <https://arxiv.org/abs/1706.03762v1> | paper | descartar | O artigo original de 2017 que propõe o Transformer, arquitetura de rede neural para transdução de sequências baseada apenas em mecanismos de atenção. |
| 13 | <https://arxiv.org/abs/2009.01325> | paper | descartar | Paper da OpenAI de 2020 que treina um modelo de resumo com aprendizado por reforço a partir de preferências humanas (TL;DR do Reddit). |
| 14 | <https://arxiv.org/abs/2201.11903> | paper | descartar | Artigo seminal de 2022 sobre chain-of-thought prompting: exemplares com passos de raciocínio intermediários melhoram tarefas de raciocínio de modelos grandes. |
| 15 | <https://arxiv.org/abs/2005.14165> | paper | descartar | Paper do GPT-3 mostrando que modelos de linguagem em escala funcionam como aprendizes de poucos exemplos |
| 16 | <https://arxiv.org/abs/2006.11597> | paper | descartar | Injeção de falhas para avaliar a confiabilidade de sistemas blockchain com contratos inteligentes defeituosos. |
| 17 | <https://arxiv.org/abs/2106.09685> | paper | descartar | Paper do LoRA: adaptação de LLMs com matrizes de baixo posto treináveis em vez de fine-tuning completo |
| 18 | <https://arxiv.org/abs/2203.02155> | paper | descartar | Paper do InstructGPT sobre alinhamento de modelos de linguagem via fine-tuning com feedback humano (SFT + RLHF). |
| 19 | <https://arxiv.org/abs/2304.10623> | paper | descartar | Paper de cosmologia sobre esferas de fluido embutidas de classe I em gravidade f(R,T) com a condição de Karmarkar |
| 20 | <https://arxiv.org/abs/2302.13971> | paper | descartar | Paper de 2023 que apresenta os modelos de fundação LLaMA (7B a 65B), treinados só com dados públicos. |
| 21 | <https://arxiv.org/abs/2305.18290> | paper | descartar | O paper do DPO, método de fine-tuning de LLMs que substitui RLHF por perda de classificação direta nas preferências. |
| 22 | <https://arxiv.org/abs/2309.16609> | paper | descartar | Relatório técnico da série de modelos Qwen (base, chat, código e matemática) |
| 23 | <https://arxiv.org/abs/2306.12059> | paper | descartar | EquiformerV2: transformer equvariante para sistemas 3D atomísticos (química/materials), escalando representações de grau maior. |
| 24 | <https://arxiv.org/abs/2310.06825> | paper | descartar | Apresentação do modelo Mistral 7B, com GQA e sliding window attention para inferência eficiente. |
| 25 | <https://arxiv.org/abs/2312.00752> | paper | descartar | Paper do Mamba: arquitetura de modelagem de sequências com state space models seletivos como alternativa ao Transformer |
| 26 | <https://arxiv.org/abs/2310.11453> | paper | descartar | BitNet: arquitetura de Transformer com pesos de 1 bit (BitLinear) treinada do zero, para reduzir memória e consumo de energia de LLMs |
| 27 | <https://arxiv.org/abs/2402.14735> | paper | descartar | Teoria de como transformers aprendem estrutura causal via gradiente descendente em atenção. |
| 28 | <https://arxiv.org/abs/2402.17764> | paper | descartar | Paper do BitNet b1.58: LLM com pesos ternários {-1,0,1} que iguala modelos full-precision com menor custo de memória, latência e energia. |
| 29 | <https://arxiv.org/abs/2401.05566> | paper | descartar | Paper sobre LLMs treinados com comportamento enganoso (backdoors condicionais a gatilhos) que persistem após treinamentos de segurança |
| 30 | <https://arxiv.org/abs/2410.22318> | paper | descartar | Detecção online de texto gerado por LLM via teste sequencial de hipóteses por apostas (e-processos). |
| 31 | <https://arxiv.org/abs/2402.03300> | paper | descartar | Paper do DeepSeekMath: pré-treinamento com dados matemáticos da web e o GRPO, variante do PPO para raciocínio matemático |
| 32 | <https://arxiv.org/abs/2405.19107> | paper | descartar | Paper sobre DRO (Direct Reward Optimisation), alinhamento offline de LLMs com RL regularizado a partir de feedback por único trajeto (polegar para cima/baixo) em vez de preferências pareadas. |
| 33 | <https://arxiv.org/abs/2501.12599> | paper | descartar | Treinamento do modelo multimodal Kimi k1.5 com aprendizado por reforço em larga escala. |
| 34 | <https://arxiv.org/abs/2505.17508> | paper | descartar | Paper acadêmico sobre algoritmos de gradiente de política com regularização KL (RPG) para treinar raciocínio de LLMs via RL. |
| 35 | <https://arxiv.org/abs/2506.09477> | paper | descartar | Armadilhas na estimativa de gradiente de divergência KL no treinamento por RL de modelos de linguagem |
| 36 | <ECC> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 37 | <atlas-method> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 38 | <davila7-templates> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 39 | <anthropic/prompting-claude-fable-5 (doc oficial)> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 40 | <anthropics/claude-code (Agent Teams)> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 41 | <mkalkere/agent-coordinator (aspecto claim)> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 42 | <anthropics/claude-code (subagents)> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 43 | <anthropics/claude-code (/checkup)> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 44 | <iii-hq/agentos (AgenticOS self-evolving)> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 45 | <CtrlZ-AI/Hermes + PAI> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 46 | <contextium> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 47 | <agenttrace + ccGlass> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 48 | <OpenSpace + ECC> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 49 | <PrudentiaOS(padrao proprio) + steipete/skill-cleaner + mattpocock/ask-matt> | REFERENCIA_CONCEITUAL | inacessível | TypeError |
| 50 | <https://arxiv.org/abs/2301.99999> | paper | inacessível | HTTP 404 |

## Detalhe (só o que não foi descartado)

### https://arxiv.org/abs/2303.16634 — analisar a fundo

O paper propõe um framework em que um LLM segue critérios definidos passo a passo (CoT) e preenche um formulário para pontuar saídas de geração de texto; com GPT-4 alcança alta correlação com julgamentos humanos em sumarização, superando métricas anteriores. O resumo também documenta, como análise preliminar, o viés de avaliadores LLM preferirem textos gerados por LLM. É técnica concreta, aplicável a qualquer sistema de agentes que precise avaliar qualidade de respostas automaticamente; a correção do viés (por exemplo, embaralhar ordem dos candidatos) deve vir de fontes complementares, não deste paper.

- Ideia para o zylos: Avaliador de qualidade de saídas estilo G-Eval: critérios em formulário + CoT com o modelo como juiz, usado nos evals do RAG (22.6), no juiz de objetivo (32.3) e no laço de melhoria (36.x); o viés pró-LLM documentado aqui justifica manter o seletor cego do 36.1 como salvaguarda
- Já no plano: parcialmente: 22.6 tem conjunto de avaliação, 32.3/36.1 têm juiz e seletor cego, mas nenhum item define o método de pontuação (CoT + formulário) nem registra o viés de auto-preferência do avaliador como risco a monitorar
- Repositórios citados (entram na fila): nlpyang/geval

### https://arxiv.org/abs/2305.17926 — garimpar

Mostra que quando um LLM avalia candidatos comparando-os no mesmo contexto, a ordem de apresentação distorce o resultado de forma sistemática. Propõe três calibrações: gerar múltiplas evidências antes de pontuar, agregar resultados em ordens variadas e escalar para humanos os casos difíceis medidos por entropia de diversidade de posição. É diretamente aplicável aos laços de melhoria e juízes do zylos.

- Ideia para o zylos: Endurecer o seletor cego do F36.1 com as duas calibrações que faltam no plano: pontuação só após múltiplas evidências independentes (36.6 toca contabilidade, mas não exige evidências múltiplas antes do rótulo) e agregação sobre permutações de ordem dos candidatos, com a entropia de diversidade de posição como gatilho de escala para humano — complementa o 32.3 (juiz de objetivo) e o 36.2 (falha do juiz)
- Já no plano: parcial: F36.1 (seletor cego, IDs anônimos e ordem embaralhada com semente), 36.6 (conferência contábil do laço), 32.3 (juiz de objetivo por evidência) e 34.11 (conselho multiprovedor com quórum) cobrem parte; a calibração por múltiplas evidências e a agregação em várias ordens não estão no plano
- Repositórios citados (entram na fila): i-eval/faireval

### https://arxiv.org/abs/2306.05685 — garimpar

Propõe avaliar assistentes de linguagem com um modelo forte como juiz em perguntas abertas e multi-turno, mostrando mais de 80% de concordância com preferências humanas (nível semelhante à concordância entre humanos). Cataloga as limitações do juiz: viés de posição, de verbosidade, de autorreforço e capacidade de raciocínio limitada, propondo mitigações parciais. Como correções, cita trocar a ordem das respostas e pedir a justificativa antes do veredito final.

- Ideia para o zylos: A regra 'justificar antes de notar' (o juiz escreve a análise antes do veredito) e a atenção explícita ao viés de verbosidade e de autorreforço podem endurecer o juiz de objetivo (32.3) e o seletor cego (36.1); o swap de posições já é coberto pela ordem embaralhada com semente do 36.1. MT-Bench pode servir de referência para os evals, junto do conjunto de 200 perguntas (22.6).
- Já no plano: Parcial: 36.1 (seletor cego com IDs anônimos e ordem embaralhada — já cobre o swap), 32.3 (juiz de objetivo), 22.6 (conjunto de avaliação de 200 perguntas), 36.2 (falha do juiz fora do denominador). Não aparece explicitamente: regra de justificativa antes do veredito e cuidado documentado com viés de verbosidade/autorreforço no juiz.
- Repositórios citados (entram na fila): lm-sys/fastchat

### https://arxiv.org/abs/2308.00352 — garimpar

O paper propõe organizar agentes em uma linha de montagem com papéis especializados, seguindo procedimentos operacionais padronizados, e com agentes que verificam resultados intermediários para conter alucinações em cascata. A ideia é usar artefatos estruturados (documentos de especificação, design, código) como contratos entre as fases, em vez de só conversa livre. É influente, mas de 2023 e em parte já absorvido por práticas atuais de orquestração.

- Ideia para o zylos: Codificar SOPs como contratos intermediários verificáveis entre papéis no coordenador de projetos (F31): cada conversa delegada produz um artefato estruturado que o próximo papel valida antes de continuar, reduzindo erro em cascata.
- Já no plano: F31 (projetos com coordenador, conversas e cartões) e F32.10/F37.15 cobrem orquestração multiagente e worktrees; 34.22 aproxima-se com plano autocontido como contrato entre dois modelos, mas nenhum item trata de contratos/SOPs intermediários validados entre papéis de uma linha de montagem.
- Repositórios citados (entram na fila): geekan/metagpt

### https://arxiv.org/abs/2307.03172 — garimpar

O paper mostra que o desempenho cai quando a informação relevante está no meio de contextos longos, mesmo em modelos de janela grande. Isso vale para qualquer sistema que monta prompts com muitos documentos, resultados de RAG ou históricos de conversa longos. A implicação prática é ordenar material recuperado e recortar contexto levando a posição em conta.

- Ideia para o zylos: Posicionamento sensível ao 'lost in the middle' na montagem de contexto: ordenar trechos do RAG (22.3) e resultados de ferramentas colocando o mais relevante no início/fim, e medir a degradação por posição no conjunto de avaliação do RAG (22.6); usar também como justificativa para poda e compactação de contexto (35.8/37.6).
- Já no plano: Parcialmente: 22.3 (busca híbrida/RRF), 35.8 (poda de resultados antes de compactar) e 37.6 (/contexto e /compactar) tocam o tema, mas nenhum item cobre explicitamente a ordem pela posição no contexto nem avaliar a sensibilidade a posição no eval do RAG.

### https://arxiv.org/abs/2410.23657 — garimpar

O paper propõe um pipeline que une extração por expressão regular com classificação contextual feita por modelos de linguagem para achar segredos de verdade em issues do GitHub e cortar falsos positivos. O benchmark tem 54.148 instâncias, com 5.881 segredos verificados manualmente; regex e entropia acertam bastante no recall mas erram muito na precisão, enquanto modelos ajustados (RoBERTa, CodeBERT e LLMs open-source fine-tunados) chegam a F1 acima de 92%. A validação em 178 repositórios reais mostra generalização. Aproveitar a varredura de conteúdo não-código (issues, comentários, tickets) atrás de credenciais expostas é o ponto útil para o zylos.

- Ideia para o zylos: Varrer entradas que chegam ao agente (issues, webhooks, resultados de ferramentas, contextos colados) com regex de segredos + classificador leve (podendo ser um modelo pequeno ajustado, não necessariamente um LLM grande) para bloquear ou mascarar credenciais antes que entrem no rastro ou sejam reenviadas a provedores — complementando o egress e o filtro de dados sensíveis com uma camada de detecção no conteúdo de entrada e nos artefatos gerados
- Já no plano: F14.3 (egress), 35.7 (filtro de dados sensíveis antes do provedor), 26.3 (mascaramento de chaves) — mas nenhum item cobre detecção de segredos no conteúdo de entrada (issues/webhooks) nem usa classificador treinado para reduzir falsos positivos
