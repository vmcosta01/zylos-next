# Motor próprio do zylos para rodar um modelo grande no PC (e tudo o mais que serve ao zylos)

Data: 17/12/2026. Pesquisa feita a pedido do Victor nesta conversa.
Base: leitura do CÓDIGO de 32 repositórios (os 21 links enviados + 11 motores/métodos achados no catálogo e na pesquisa) e de 70 artigos científicos, sempre por modelos da GhostCLI (Opus, Fable, GPTAstra, Sonnet; cada pacote lido por um modelo, com rodízio). Notas completas: `motor-local-2026-12-17-notas-repos.md` e `motor-local-2026-12-17-notas-artigos.md` nesta mesma pasta.

---

## 1. Resposta curta

**Dá para fazer, mas não do jeito "um único modelo gigante turbinado roda rápido na placa de vídeo".** O caminho que os artigos e os códigos mostram como o que funciona num PC como o do Victor é este:

1. **Primeiro medir de verdade** quanto o PC aguenta com um modelo do tipo Qwen 35B-A3B (35 bilhões de parâmetros no total, mas só ~3 bilhões "acordados" por palavra), usando um motor que já existe (llama.cpp), só na CPU e na RAM, sem tocar na placa de vídeo (regra das telas azuis).
2. **Encolher o modelo com cuidado** para ~2 a 2,5 bits por peso, protegendo as partes que fazem o modelo saber *parar de pensar*. Isso faz o modelo caber inteiro na RAM (~12–14 GB contando as tabelas de escala, em vez de ~19–21 GB a 4 bits). Há dois artigos recentes que fazem exatamente isso com modelos Qwen 35B-A3B (versões 3.5 e 3.6) e relatam 94–98% da qualidade — números dos autores, em testes de matemática/código em inglês; precisa medir nas tarefas do zylos em português.
3. **Construir, por partes e em Rust, o nosso motor**: um "armário" de experts no SSD, um cache em RAM (e VRAM só se a GPU for liberada), e um **modelo pequeno que adivinha quais experts vão ser usados** antes da hora. O melhor previsor encontrado relata 93–97% de acerto e custa 0,1 ms (em outro caso, mais difícil, a lucebox mediu só ~53%; por isso o plano não depende só dele).
4. **Treinar e modificar o modelo com os professores da GhostCLI**, mas o treino em si roda na nuvem (Colab/GPU alugada), porque a GhostCLI não tem API de treino e a placa do PC não pode ser usada. Os professores geram e conferem os dados; o treino mexe só nos experts do assunto (5–15% deles), com travas para o modelo não esquecer o que já sabia.
5. **Mudar a forma de pensar** (laço de raciocínio) é possível e há receitas que preservam o modelo original, mas elas só foram provadas em modelos pequenos (0,5B a 1,7B). Proposta: fazer primeiro nos modelos pequenos de decisão do zylos; no modelo grande, controlar o pensamento na hora de gerar (orçamento de pensamento, anti "pensar demais" e anti "desistir cedo").

**Velocidade esperada (estimativa, a confirmar na medição):** só CPU + RAM, com o modelo a ~2,5 bits: algo como **5 a 12 palavras por segundo** na geração (o teto teórico pela banda da RAM fica perto de 30, mas aquecimento do processador e o resto do sistema puxam para baixo). O README do BigMoeOnEdge relata 5 tok/s num notebook Windows de 16 GB com o Qwen3.6-35B-A3B, o que é coerente. **Atenção à leitura do texto de entrada (prefill):** em CPU, um contexto longo de agente pode levar dezenas de segundos ou minutos até a primeira palavra; isso precisa ser medido logo no começo. Com a GPU liberada não dá para prever com segurança: a 3050 tem cerca de metade da banda e da memória da RTX 3060 onde o BigMoeOnEdge mediu 55 tok/s.

**"Lyra" e "Laya" não são escolhedores de experts.** Lyra é um modelo pequeno comum (326M) com pesos de uso não comercial. Laya é um motor de *decisões* (escolher entre opções), muito bom para a fase D (modelos de decisão), e tem até biblioteca em Rust. O "escolhedor de experts" tem de ser nosso: os artigos mostram que ele é minúsculo (duas camadas lineares) e se treina com registros do próprio modelo rodando.

---

## 2. O que o PC permite (e o que não permite)

| Recurso | O que o PC tem | Consequência |
|---|---|---|
| Placa de vídeo | RTX 3050 Laptop 6 GB, histórico de tela azul (0x116) | Regra atual: nada de IA local na GPU. O motor tem de funcionar 100% sem GPU. GPU vira opção futura, só com proteção térmica/energia (item D.10 já sugerido) e o "ok" do Victor. |
| RAM | 23,7 GB | Qwen 35B-A3B em 4 bits (~19–21 GB com escalas) não cabe junto com Windows + apps (sobram ~17–18 GB livres). Em ~2,5 bits (~12–14 GB) cabe, deixando espaço para o resto. |
| SSD | NVMe | Serve de "armário" para experts pouco usados. Leituras repetidas gastam o SSD: precisa de orçamento de desgaste (artigo PACER). |
| CPU | i5-13420H, 8 núcleos | Faz a conta dos experts. Artigos mostram que 2–4 núcleos calculando um expert ausente já vencem esperar trazê-lo para a GPU. |

**Ponto honesto:** quase todos os motores rápidos que lemos (ninfer, basalt/lavalight, halogen, TensorFold) exigem placas novas (RTX 5090, Blackwell, AMD Strix Halo) ou Linux. Nenhum serve pronto para este PC. O que serve são as **ideias**, e quase todas já foram medidas em hardware parecido.

---

## 3. Como o motor do zylos funcionaria (arquitetura proposta)

Nome provisório: **zylos-motor** (crate Rust novo).

### 3.1 Formato no disco ("armário de experts")
- Cada expert (as três matrizes dele) vira **um bloco contínuo no arquivo**, lido de uma vez. Um índice (manifesto) diz onde está cada um. (SSD-LLaMA, basalt, PowerInfer)
- Cada pedaço é conferido (tamanho, posição, código SHA-256) antes de usar, para pegar download quebrado. (mlx, strata, lavalight)
- Os experts que costumam ser usados juntos são **reordenados no disco** para leitura em sequência. (BigMoMo)
- No Windows: leitura direta sem cache do sistema (`FILE_FLAG_NO_BUFFERING`) e leitura assíncrona (IoRing/overlapped), o equivalente do io_uring do Linux. (llama.cpp já faz parte disso)

### 3.2 Cache em camadas
- **RAM:** guarda o máximo de experts possível, com **lugares reservados por camada** (não uma fila única), ajustados pela taxa de acerto de cada camada. (MoE-CORE, lucebox Spark, lição do llama-moe-cache que ficou 5,6× mais lento com fila única)
- **VRAM (só se liberada):** partes fixas (atenção, expert compartilhado, cabeça de saída) + experts mais quentes.
- **Regra "copiar ou calcular na CPU" (só quando a GPU for liberada):** se um expert não está na GPU, calcular na CPU costuma sair mais barato que trazê-lo; só vale copiar em textos longos (ponto de empate ~11 palavras por expert). (Ostinato, CPU-GPU colaborativo)
- **Duas versões do mesmo expert:** a boa (4 bits) e uma reserva bem pequena (2 bits). Se faltar a boa na hora, usa a reserva para experts de menor peso; nunca para o principal. Perda <1% com até 20% dos experts em reserva. (HOBBIT)

### 3.3 O "adivinhador" de experts (o modelo treinado que escolhe os próximos experts)
Em três degraus, do mais simples ao melhor:
1. **Tabelas sem rede neural:** quem a camada anterior escolheu e quem o token anterior escolheu predizem bem (acerto ~85%). (ST-MoE, Fate)
2. **Previsor antes da atenção:** duas camadas lineares olham o estado do modelo antes da atenção e preveem os experts da mesma camada, enquanto a atenção é calculada; acerto 93–97%, custo 0,1 ms. Treina com registros do próprio modelo rodando (dá para gerar no PC, na CPU). (artigo 2511.10676)
3. **Usar o rascunho como previsor:** quando houver decodificação especulativa, o próprio rascunho mostra quais experts a verificação vai pedir. (SpecMoE, Specter, DraftExpert, CCAMoE)

Alertas encontrados no código: o teto de acerto medido pela lucebox para previsão pura foi ~53% num caso difícil, e o artigo SSD-LLaMA diz que pré-busca sozinha escondeu só ~5% da espera no SSD deles. Por isso o previsor vem **junto** com cache por camada, modo "metade dos experts" e cálculo na CPU, nunca sozinho.

### 3.4 Usar menos experts quando dá
- Palavra "fácil" usa metade dos experts; palavra importante usa todos. 1,6–1,7× mais rápido, mesma qualidade, sem treino. (MoBiLE)
- Quantos experts buscar a mais por palavra também se ajusta pela confiança. (APEX)

### 3.5 Rascunho rápido (decodificação especulativa)
- Um rascunho propõe várias palavras e o modelo grande confere todas de uma vez; isso também junta os pedidos de experts e esconde a leitura do disco (2,5× no SpecMoEOff).
- Melhor opção para nós: **o próprio modelo em versão menor ou só com os experts que já estão no cache**, sem treinar um rascunho separado. (Specter, CCAMoE)
- Ressalva da revisão: só na CPU, que já está limitada pela banda da RAM, a especulação costuma ganhar pouco. Por isso este item fica condicionado à GPU liberada ou a uma medição que mostre ganho.
- DFlash/DFlash2 ficam para depois (precisam de rascunho treinado e de GPU).

### 3.6 Memória de conversa (KV cache)
- Em páginas de tamanho fixo, com prefixo de sistema compartilhado entre conversas. (vLLM PagedAttention, turboquant-kv)
- Para conversas longas do agente: compactar a memória em até 50× em segundos e guardar no SSD. (KV Compaction 2602.16284, kvflash)

### 3.7 Base de código
Não há base pronta em Rust para isso. Referências mais próximas: `routed/mod.rs` do magnitude (Rust, Apache), mistral.rs/candle (Rust, MIT) para as contas, rabbit (Rust, CPU, experts do disco). Proposta: **primeira etapa usando o llama.cpp como motor de referência** (já roda no Windows, já manda experts para a RAM com `-cmoe`), e o zylos-motor substitui as partes aos poucos, sempre comparado contra ele com um "corpus dourado" (mesmas 50 perguntas, respostas iguais). (lucebox, openset-llm)

---

## 4. Encolher o modelo sem perder a inteligência

O achado mais importante para o pedido do Victor:

- **RTAQ (2611.37751):** a ~2 bits, modelos de raciocínio não perdem o conhecimento, **perdem a capacidade de parar de pensar** (47% dos erros). Protegendo ~2% dos experts (os que agem perto do fim do pensamento) em 3 bits e o resto em ~2 bits, o **Qwen3.6-35B-A3B ficou com 85,8 contra 87,9 do original**, usando 6,3× menos memória. Tem código público.
- **ProQuant (2610.30779):** testado no Qwen3.5-35B-A3B a 1,5–2,5 bits: decide por expert entre podar, 2 ou 3 bits, e ajusta só as normalizações sem mudar o roteamento.
- **Quantização por expert com garantia (2604.06515), Q-Strata, DartMoQP:** escolhem quais experts merecem mais bits.

Tudo isso é feito **uma vez, fora do PC** (calibração na nuvem, horas de GPU), e o resultado é um arquivo que o PC só lê. Portão de qualidade antes de aceitar: perplexidade, divergência KL contra o original, teste de agulha no palheiro, e as tarefas reais do zylos. (halogen, openset-llm)

---

## 5. Modificar e treinar o modelo com os professores da GhostCLI

**Regra base:** os professores (Opus, Fable, GPTAstra, GLM) não treinam nada sozinhos, porque a GhostCLI não tem API de treino. Eles **geram, conferem e consertam dados**; o treino roda na nuvem (Colab ou GPU alugada, com a oficina Soup já analisada).

Receitas que os artigos mostram funcionar:
1. **Dados poucos e bons:** 1.000 exemplos bem escolhidos bastaram no s1 (26 minutos de treino). Gerar e auditar em chamadas separadas; consertar em vez de jogar fora. (s1, Mimir)
2. **Filtrar pensamento ruim dos professores:** descartar traços que trocam de ideia cedo demais (underthinking) ou que oscilam e passam de ~7 mil palavras (overthinking). (2501.18585, 2604.10739)
3. **Treinar só os experts do assunto (5–15%)** em vez do modelo todo: mesma melhora e preserva o conhecimento geral melhor (61,5 contra 58,8). (ESFT)
4. **Travas contra esquecer:** o modelo gera respostas para tarefas antigas e o treino não pode se afastar delas (TASR); escolher só os "canais" que menos estragam o resto (SVC); máscara de relevância (2605.05285).
5. **Preferências do próprio zylos:** usar os 👍/👎 que o zylos já coleta (DRO), e pares melhor/pior gerados pelos professores (DPO).
6. **Pensar mais curto sem perder acerto:** "long2short" do Kimi K1.5 (fundir pesos, escolher a resposta certa mais curta).
7. **Fundir adaptadores** sem treinar (EvoGM): procura a mistura ideal com ~200 exemplos; roda no PC.
8. **Cuidados técnicos obrigatórios** no código de treino: forma certa de medir a KL (2506.09477, 2505.17508), CISPO e cabeça em FP32 (MiniMax-M1, ScaleRL).
9. **Publicar só se melhorou, com botão de desfazer**, e marcador `#nolearn` para conversas sensíveis não entrarem no treino. (songe)

### 5.1 Mudar a capacidade de pensar e o laço
- **Retrofitting Recurrent Depth (2608.11233):** transforma um modelo pronto (Qwen2.5-0.5B) num modelo que repete um bloco interno várias vezes ("pensa em laço") usando só um adaptador LoRA de 6 milhões de parâmetros; **com 1 volta ele é idêntico ao original**, que é a garantia de preservar a qualidade. Com mais voltas generaliza melhor.
- **Think-at-Hard:** só repete nos ~7% de palavras difíceis; +4% com o mesmo tamanho.
- **MELT:** o laço não multiplica a memória (KV 9,2 GB → 0,76 GB), o que é essencial em 6 GB.
- **LoopFormer, Loop-Think-Generalize:** escolher quantas voltas na hora de usar, sem retreinar; começar o bloco como "identidade" para não quebrar.
- **LoopSpec:** acelera modelos em laço até 6,8× sem perder nada.

**Limite:** tudo isso foi provado em modelos de 0,5B a 1,7B. No 35B-A3B seria pesquisa nova e cara. Proposta: aplicar primeiro nos modelos pequenos (decisão e um modelo pequeno de raciocínio local), e no 35B usar controles na geração: **orçamento de pensamento** ("Wait"/"Final Answer", s1), **penalidade de troca de ideia** (TIP), **sufixo "não pense demais"** (−23% de palavras sem perda) e um **decisor de quando parar** (liga com a fase D).

---

## 6. Outras ideias úteis ao zylos (não só motor)

| Ideia | De onde | Para quê no zylos |
|---|---|---|
| "Contexto como variável": o agente lê um documento enorme por código, em pedaços, chamando a si mesmo | Recursive Language Models | Encaixa no code mode (F30); +26% em tarefas longas |
| Validador de cobertura da resposta (pedido com várias partes) | 2512.20662 | Modelos entregam 13–40% do pedido; checar antes de responder |
| Abster-se em vez de inventar; perguntas de fato vão para memória/busca, não para mais raciocínio | 2509.06861 | Menos alucinação |
| Interface única de decisão (escolha / sim-não / nota) com "abster" como opção | Decision 1.0, Laya | Fase D |
| Ler a resposta pelas letras A–P numa passada só, com temperatura calibrada | Inner Jev | Fase D, 58 ms por decisão |
| Doctor com conserto sugerido, download retomável com SHA, gravação atômica, assinatura de binários | lavalight, strata | Painel de saúde e atualizações do zylos |
| "Cabe ou não cabe" antes de baixar um modelo; escolher quantização automaticamente | llmfit (Rust, MIT, dá para usar como biblioteca), atomic-chat | Cockpit, tela de modelos locais |
| Banco de medição com estatística (bootstrap, McNemar, alerta de regressão >2%) | openset-llm | Portão de qualidade de qualquer troca de modelo |
| Liberar/recarregar a GPU sob comando | lucebox | Dividir a GPU com o desktop, menos risco |
| Sondar recurso antes de ligar; cair para modo seguro | atomic-chat, ktransformers | Contra tela azul |

---

## 7. Proposta de fase (número provisório **F68 – Motor local próprio**)

Tudo CPU/RAM por padrão. Nenhum item liga a GPU sem a trava térmica e o "ok" do Victor.

| Item | O que é | Onde roda | Esforço |
|---|---|---|---|
| 68.1 | Bancada de medição + planejador "cabe/não cabe" (llmfit como biblioteca; higiene de medição do moe-autopilot; estatística do openset-llm) + **corpus dourado com tarefas reais do zylos em português** (anonimizadas) | PC, CPU | 3 d |
| 68.2 | Rodar o Qwen 35B-A3B (ou o mais novo equivalente) pelo llama.cpp (servidor compatível OpenAI, com streaming), experts na RAM, como provedor local do zylos; medir geração E leitura de entrada (prefill) com contexto de agente real, temperatura e aquecimento da CPU | PC, CPU | 2 d |
| 68.3 | Encolher para ~2,5 bits protegendo o "parar de pensar" (RTAQ/ProQuant) + portão de qualidade em português; arquivos versionados com volta atrás | Nuvem (calibração, só dados públicos) + PC (teste) | 4 d |
| 68.4 | zylos-motor: formato "armário de experts", manifesto, conferência SHA, reordenação por uso conjunto | PC | 5 d |
| 68.5 | Cache por camada em RAM, regra copiar-ou-CPU, experts em duas precisões, orçamento de desgaste do SSD | PC | 5 d |
| 68.6 | Adivinhador de experts: v1 tabelas, v2 previsor antes da atenção treinado com registros locais | PC (CPU) | 4 d |
| 68.7 | Metade dos experts em palavras fáceis + busca adaptativa | PC | 2 d |
| 68.8 | Rascunho rápido usando o próprio modelo/cache como rascunho (só se a GPU for liberada ou a medição mostrar ganho na CPU) | PC | 4 d |
| 68.9 | Memória de conversa paginada + compactação para o SSD | PC | 4 d |
| 68.10 | Caminho de GPU opcional, só com trava térmica/energia (D.10), Vulkan como opção suave | PC (com ok) | 3 d |
| 68.11 | Esteira de dados dos professores: gerar, auditar, filtrar pensamento ruim, 👍/👎 (DRO), `#nolearn` | GhostCLI | 4 d |
| 68.12 | Treino só dos experts do assunto + travas contra esquecer + publicar-só-se-melhorou com desfazer | Nuvem (Soup/Colab) | 6 d |
| 68.13 | Controles de pensamento na geração: orçamento, anti-troca-cedo, anti-pensar-demais, decisor de parada | PC | 3 d |
| 68.14 | Laço de pensamento por adaptador (Retrofitting/MELT) nos modelos pequenos primeiro | Nuvem + PC | 6 d |
| 68.15 | Ideias de agente: contexto-como-variável, validador de cobertura, abstenção | PC | 4 d |

**Total ≈ 59 dias de trabalho**, sem contar integração extra que a medição possa revelar. Itens 68.13 e 68.14 dependem da fase D (ainda não aprovada). Os itens 68.1 a 68.3 respondem à pergunta que decide o resto: *quantas palavras por segundo e com que qualidade este PC consegue, sem GPU?*

**Recomendação:** aprovar agora só **68.1 a 68.3** (~9 dias). Com os números reais na mão, decidir o motor próprio (68.4–68.10) e o treino (68.11–68.14).

Relação com a fase D (modelos de decisão), que ainda espera aprovação: o item 68.13 usa o decisor de parada da D; o 68.14 começa pelos modelos da D; a trava térmica D.10 é pré-requisito do 68.10.

---

## 8. Riscos

- **GPU:** sem liberar a placa, o teto é a CPU. Ligar a GPU sem trava pode trazer de volta as telas azuis.
- **Qualidade a 2–2,5 bits:** os números são dos autores; precisam ser medidos nas tarefas do zylos.
- **Licenças:** llama-moe-cache é AGPL (só ideias); Lyra tem pesos não comerciais; EvoGM, text-to-lora, colibri, halogen e outros sem licença no pacote (só ideias). Apache/MIT prontos para usar: llama.cpp, llmfit, mistral.rs, magnitude, basalt, strata, songe, lucebox, BigMoeOnEdge.
- **Linguagem:** o motor e o planejador ficam em Rust; o llama.cpp entra como motor externo de referência (como o Ollama já entra hoje); o treino em Python fica isolado na nuvem.
- **Desgaste do SSD:** leitura constante de experts; precisa de orçamento e de manter o máximo na RAM.
- **Custo de nuvem:** calibração e treino precisam de GPU alugada (horas, não semanas, nos itens propostos); definir um teto de gasto por item antes de começar.
- **Privacidade:** calibração usa só textos públicos; treino com dados do zylos só depois de anonimizados, e conversas marcadas `#nolearn` nunca saem do PC.
- **Aquecimento da CPU:** horas de uso pesado podem fazer o i5 reduzir a velocidade; a medição 68.2 inclui sessões longas.
- **Leitura do texto de entrada (prefill) lenta na CPU:** pode tornar o modelo grande ruim para agentes com contexto longo; se a medição confirmar, o modelo local fica para tarefas curtas e o resto continua na GhostCLI.
- **Qualidade em português e em tarefas de agente:** os artigos medem matemática/código em inglês.

---

## Anexo A – Repositórios lidos (código)
llama.cpp, mistral.rs, llama-moe-cache (FATE), BigMoeOnEdge, ninfer, ninfer-windows, ninfer-v100, Laya, Soup, Lyra, TensorFold, rabbit, colibri, lucebox (kvflash/Spark), MFlashKV, z-lab DFlash, vLLM speculators (DFlash2), ktransformers, PowerInfer, moe-autopilot, llmfit, halogen-flash-server, turboquant-kv, basalt, strata, magnitude, songe, lavalight, openset-llm, atomic-chat, EvoGM, text-to-lora, mlx. Detalhes em `motor-local-2026-12-17-notas-repos.md`.

## Anexo B – Artigos lidos (70)
Ids e resumo de cada um em `motor-local-2026-12-17-notas-artigos.md`. Mais importantes para a decisão: 2611.37751 (RTAQ), 2610.30779 (ProQuant), 2511.10676 (previsor antes da atenção), 2611.11533 (Ostinato), 2610.01950 (MoE-CORE), 2411.01433 (HOBBIT), 2510.12357 (MoBiLE), 2609.14643 (BigMoMo), 2609.18110 (SSD-LLaMA), 2511.14102 (Specter), 2407.01906 (ESFT), 2608.11233 (Retrofitting Recurrent Depth), 2605.07721 (MELT), 2612.21572 (TASR), 2501.19393 (s1).
