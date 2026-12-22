# Modelos de decisão para o zylos: quais existem, como melhorar, quantizar e treinar

Pesquisa de 17/12/2026. Continua a conversa sobre o Nemotron 3.5 Decision e o Microsoft Decision 1.1 e reaproveita a pesquisa de treino local de 03/12 (`treino-local/relatorio-treino-local-2026-12-03.md`).

## Resumo em 6 linhas

1. Modelos de decisão não escrevem texto: escolhem entre opções fixas e dão a probabilidade de cada uma, em 60 a 350 milissegundos.
2. Hoje existem uns 30. Os melhores são fechados e só funcionam pela internet (GLiDE, Gemini Decision 2, Liquid d1.3). Os melhores abertos (Bison-1, Decider) precisam de placa de vídeo grande.
3. Há modelos abertos pequenos (0,6 a 4,5 bilhões de parâmetros, licença Apache) que, segundo os testes publicados, rodam só no processador, sem placa de vídeo.
4. Um modelo pequeno melhora muito com ajuste fino rotulado por um "professor" maior: um de 0,8 bilhão foi de 45% para 96% de acerto no domínio dele, com 22 minutos de treino.
5. A GhostCLI não treina, mas os modelos fortes dela podem rotular exemplos e conferir respostas. O treino em si pode rodar de graça numa placa de vídeo emprestada (Kaggle ou Colab), fora do seu PC.
6. Recomendação: criar o encaixe do "decisor" no zylos, primeiro em modo sombra com a GhostCLI. Só depois treinar um decisor próprio, e só rodá-lo no seu PC se você liberar.

## 1. O que é um modelo de decisão

É um modelo que recebe um "estado" (as informações do caso) e perguntas com respostas já definidas. Ele devolve a probabilidade de cada resposta. Há três tipos de pergunta: escolha entre opções (A, B ou C), sim ou não, e nota numa escala (por exemplo, de 0 a 2).

A diferença para pedir a um modelo grande "responda em JSON" é que o modelo de decisão não escreve nada. Ele faz uma única passada e lê as chances de cada opção. Por isso não existe resposta quebrada ou fora do formato, a resposta sai muito mais rápido e o número de confiança pode ser usado para decidir (por exemplo, "só bloquear se a chance passar de 90%").

Eles servem para escolher qual modelo responde, qual ferramenta usar, triar mensagens e conferir se um texto tenta enganar o agente.

## 2. Os modelos que existem hoje

Notas do índice de decisão da Artificial Analysis (versão 2.1), quando existem. Os tamanhos e licenças são os publicados.

### (a) Fechados, só pela internet

| Modelo | Quem faz | Nota | Serve ao zylos? |
| --- | --- | --- | --- |
| GLiDE v1.3 | Fastino | 79,1 | Só como serviço pago pela internet |
| Gemini Decision 2 | Google | 78,6 | Idem |
| SubQ Snap 1.3 | Subquadratic | 76,9 | Idem |
| d1.3-ultra | Liquid AI | 76,4 | Idem |
| Microsoft-Decision-1.1 | Microsoft (base Gemma 4 26B) | 67,8 | Idem (Foundry, OpenRouter, Vercel) |
| Jev 1.14 (o 1.16 saiu em 16/12) | TypeSafe AI | 66,2 | Idem |

Nenhum roda dentro do zylos. Podem entrar como provedores opcionais ou como "professores" pagos.

### (b) Abertos grandes (precisam de placa de vídeo grande)

| Modelo | Quem faz | Tamanho | Licença | Nota | Serve ao zylos? |
| --- | --- | --- | --- | --- | --- |
| Bison-1 | Baseten | 31B (~62 GB) | MIT + Apache | 75,9 (melhor aberto) | Não no seu PC |
| Decider v1.3 | Perplexity | 27B (~49 GB) | Apache 2.0 | 70,4 | Não no seu PC |
| Groundhog-1 | Baseten | 26B (~4B ativos) | MIT + Apache | não medida | Não no seu PC |
| elephant-1 | Baseten | 9B | MIT + Apache | 66,4 | Não no seu PC |
| Nemotron 3.5 Decision | NVIDIA | 8,5B (~17 GB) | OpenMDW 1.1 | 66,4 | Não: pede placa NVIDIA com 17 GB |

### (c) Abertos pequenos (cabem no processador)

| Modelo | Quem faz | Tamanho | Licença | Nota | Serve ao zylos? |
| --- | --- | --- | --- | --- | --- |
| Decider Flash v1.3 | Perplexity | 4,5B | Apache 2.0 | 64,1 | Sim, candidato forte |
| Intern-Decision-4B | InternLM | 4,5B | Apache 2.0 | não medida | Sim |
| Kev-0.8B / Kev-4B | Jared Palmer (sobre Qwen3.5) | 0,8B / 4B | Apache 2.0 | não medida | Sim; o de 0,8B é o mais leve já testado em processador |
| Família Decision 1.0 (Kai, Lex, Eos, Sol, Nox) | projeto Decision 1.0 | 0,6B a 4B | Apache 2.0 | não medida | Sim (o irmão maior, Lux-9B, acerta 77% no teste deles) |
| d1-2B | Liquid AI | 1,9B | LFM Open | não medida | Sim, mas ler a licença antes |
| GLiNER2.5-Decide | Fastino | 0,5B | Apache 2.0 | não medida | Só para rótulos simples; acerta pouco |

Esse é o único grupo que caberia no seu PC, rodando no processador por meio do llama.cpp chamado de dentro do zylos em Rust. Hoje isso esbarra na sua decisão de não ter IA local no PC (seção 8).

## 3. Como melhorar um modelo de decisão

A receita publicada mais completa ("Releasing the Inner Jev") usa um ajuste fino chamado LoRA, que mexe só em peças pequenas encaixadas no modelo. Ela parte de um modelo que já sabe seguir instruções: partindo de um modelo "cru", o resultado foi 70,3 pontos, e partindo do instruído, 89,0.

- **Alvos suaves com professor.** Cada exemplo é rotulado duas vezes: pelo conjunto de dados e por um modelo maior, que pensa antes de responder. O treino mira a média dos dois. Exemplos inventados só ficam se o professor chega à resposta pretendida. Tirar os rótulos do professor custou 1,9 ponto.
- **Exemplos contrafactuais.** A mesma mensagem repetida com um único campo trocado, para o modelo aprender exatamente o que muda a decisão. Assim o Kev-0.8B foi de 44,7% para 96,3% de acerto no domínio treinado e de 43% para 88% em casos fora dele.
- **Calibração por temperatura.** Um ajuste depois do treino que faz "90% de confiança" significar de fato acertar 9 em 10. Uma temperatura para cada tipo de pergunta.
- **Mistura de sementes.** O mesmo treino feito três vezes, com os três resultados misturados num só modelo.
- **O que não ajuda:** treinar só a "cabeça" de decisão não trouxe ganho.

Ganhos medidos: Qwen3.5-4B de 63,6 para 79,3; Gemma 4 12B de 75,4 para 85,0; Gemma 4 31B de 79,6 para 89,0.

**Papel da GhostCLI.** Ela não treina, só responde. Mas os modelos fortes dela (Opus 5.5, Fable 5.2, GPTAstra, GLM-5.3) podem ser os professores que rotulam os exemplos e os juízes que conferem as respostas, de graça para você.

## 4. Quantização

Quantizar é guardar os números internos do modelo com menos detalhe. O arquivo fica menor, usa menos memória e roda em máquinas simples, com uma pequena perda de qualidade.

- **Q8_0** é o padrão seguro. O Kev-0.8B em Q8_0 acertou de 88,7% a 99,6%, com calibração boa, levando de 386 a 635 milissegundos por pergunta e 2,6 GB de memória num processador Snapdragon X Elite.
- **Q4_K_M** é menor, mas concorda menos com o modelo original (o estudo não deu números).
- Depois de quantizar, é preciso recalibrar a temperatura, senão as probabilidades ficam erradas.

No seu i5-13420H o tempo deve ficar na mesma ordem, mas isso não foi medido.

## 5. Onde treinar

A pesquisa de 03/12 deixou quatro caminhos: A, no notebook com proteções; B, placa de vídeo grátis emprestada (Kaggle ou Colab); C, nuvem paga; D, não treinar.

Recomendo começar pela **B**. Ela não toca no seu PC e não custa nada. Os números cabem nela: o Kev-0.8B treinou em 22 minutos com pico de 7,5 GB de memória de vídeo, e a receita do Unsloth pede de 2,5 a 14,4 GB por 10 a 49 minutos. Vários desses treinos passam dos 6 GB da sua RTX 3050, e a regra das telas azuis já proíbe IA na placa do notebook, então a **A** fica de reserva. A **C** só entra se for preciso treinar modelos maiores. A **D** continua valendo: se o modo sombra mostrar ganho pequeno, nada se perde.

## 6. Onde o decisor entra no zylos

- **Roteador de modelos** (`zylos-agente/roteador.rs`): a chance de cada modelo resolver bem a tarefa do momento.
- **Juiz de chamadas arriscadas** (`zylos-agente/juiz.rs`): uma nota de risco antes de a chamada seguir.
- **Detector de injeção** (`zylos-egress/injecao.rs`): segunda opinião sobre textos que tentam dar ordens ao agente; hoje é só heurística.
- **Triagem de mensagens** (`zylos-live-comm/triage.rs`): a segunda etapa, quando nenhuma regra fixa decidiu.
- **Triagem de PRs** (`zylos-prs/triagem.rs`): a ordem de quais mudanças olhar primeiro.
- **Risco de comandos** (`zylos-risco-comando`): o perigo de cada comando antes de rodar.

Regra para todos: começa em **modo sombra**, só registrando o que teria decidido. Em segurança ele nunca decide sozinho, só soma uma opinião às regras de hoje.

## 7. Proposta de fase

| Item | O que é | Por que | Dias | Prioridade |
|---|---|---|---|---|
| D.1 | Encaixe de "decisor" trocável em Rust, com modo sombra, ligado aos 6 pontos da seção 6. | Testa sem quebrar nada e segue a regra de tudo em Rust. | 3 | P0 |
| D.2 | Primeira versão grátis via GhostCLI: GLM-5.3-Flash devolvendo probabilidades para as opções. | Custo zero e nenhuma IA local no PC. | 2 | P0 |
| D.3 | Guardar cada decisão real e o que aconteceu depois, como dado de treino (junto da exportação de trajetórias que já existe, F25.1n). | Sem dados reais não há decisor da casa. | 2 | P0 |
| D.4 | Portão de avaliação: compara o decisor com as regras de hoje antes de trocar qualquer coisa (reusa F33.4 e F34.18). | Só troca regra por modelo quando o modelo vence. | 2 | P0 |
| D.5 | Rotulagem pelos professores da GhostCLI (Opus, Fable, GPTAstra) com alvos suaves e exemplos contrafactuais. | A receita perdeu 1,9 ponto sem o professor. | 3 | P1 |
| D.6 | Treinar um decisor pequeno de licença Apache (0,6B a 4B, por exemplo Kev ou Decider Flash) em placa grátis (Kaggle ou Colab). O treino em Python fica isolado, fora do sistema. | Chega perto dos grandes no seu domínio, sem custo. | 5 | P1 |
| D.7 | Quantizar em Q8_0 e recalibrar. | Mantém acerto e calibração no caso estudado. | 2 | P2 |
| D.8 | Rodar no processador dentro do zylos via llama.cpp em Rust (llama-cpp-2), depois de confirmar o suporte a modelos de decisão e **só se você liberar IA local no processador**. | Grátis, offline, menos de 1 segundo por pergunta no caso estudado. | 3 | P2 |
| D.9 | Microsoft Decision 1.1 e Nemotron 3.5 Decision como provedores opcionais no encaixe. | Comparação com o decisor da casa quando houver chave paga ou placa adequada. | 1 | P2 |

Total estimado: cerca de 23 dias. D.1 a D.4 já dão valor sozinhos e não dependem de treino.

## 8. Riscos e o que falta conferir

- **IA local no PC.** Hoje você não quer IA local no PC (placa proibida pelas telas azuis; e você recusou mover a IA do CÓRTEX para o processador). D.8 só anda com o seu sim.
- **Confiança do Nemotron.** Um teste independente viu 94% de confiança média contra 84% de acerto, e ele mudou de resposta quando alguém sugeria "não". A própria NVIDIA diz que a confiança dele não é calibrada.
- **Licenças.** Apache 2.0 é a mais tranquila. A LFM Open (d1-2B) e a OpenMDW (Nemotron) precisam ser lidas antes de qualquer uso comercial.
- **Rust.** Falta provar que o llama-cpp-2 carrega um GGUF de decisão. A documentação do Hugging Face diz que o llama.cpp serve esses modelos, mas não foi testado aqui.
- **Números de processador** vieram de um Snapdragon X Elite, não do seu i5. Medir antes de prometer tempo.
- **Decision 1.0** não publica resultados de quantização; isso fica para D.7.

## 9. Fontes

- [Ranking dos modelos de decisão (MarkTechPost, 16/12/2026)](https://www.marktechpost.com/2026/12/16/best-ai-decision-models/)
- [Receita aberta de treino: "Releasing the Inner Jev"](https://arxiv.org/pdf/2610.17205)
- [Família Decision 1.0](https://arxiv.org/pdf/2611.18629)
- [Hugging Face: como rodar e ajustar modelos de decisão](https://raw.githubusercontent.com/huggingface/blog/main/decision.md)
- [Kev-0.8B: treino contrafactual e Q8_0 em processador](https://github.com/turbo998/AIPC-Decision-Model-Finetune)
- [Nemotron 3.5 Decision no Hugging Face](https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16)
- [Teste independente do Nemotron](https://news.sulat.com/2026/12/16/nemotron-3-5-decision/)
- [Microsoft Decision 1.1](https://ai-tldr.dev/models/microsoft-decision-1-1/)

_Rascunho das seções 3 a 8 pela GhostCLI (GLM-5.3-Flash; GPTAstra, Sonnet e GLM-5.3 estouraram o tempo), conferido e corrigido contra as fontes._

## 10. Anexo: um modelo mais forte mudando os pesos (17/12, pergunta do Victor)

| Jeito | O que muda | Maduro? | Para o decisor do zylos |
|---|---|---|---|
| Destilação (seção 3) | O forte rotula exemplos; o treino ajusta os pesos do pequeno | Sim | Caminho principal |
| Edição cirúrgica (ROME, MEMIT, AlphaEdit) | Troca um fato ou regra específica nos pesos, sem treino | Médio; muitas edições seguidas estragam o modelo | Corrigir um erro pontual achado pelo forte. O Soup tem `soup edit` com limitador de edições seguidas |
| Fusão de pesos (média de modelos, fusão evolutiva como EvoGM) | Combina pesos de vários modelos treinados | Sim para média simples; evolutiva é pesquisa | Juntar decisores treinados com sementes diferentes ("mistura de sementes") |
| Gerar pesos a partir de texto (Text-to-LoRA, Drag-and-Drop) | Uma rede escreve um adaptador LoRA em segundos a partir da descrição da tarefa | Pesquisa (2025); Text-to-LoRA com licença não comercial no artigo | Só acompanhar |
| Vetores de direção (steering) | Não mexe nos pesos: empurra a resposta na hora de rodar | Médio | Ajuste fino de tendência sem retreinar. O Soup tem `soup steer` |
| Poda + cura (`soup shrink`) | Corta camadas pouco usadas e o forte "cura" com destilação | Médio | Deixar o decisor menor e mais rápido no processador |

Ideia proposta, **D.11 "Laço noturno do decisor"**: o laço noturno do zylos (F43.14/43.15) passa a cuidar do decisor. Um modelo forte da GhostCLI lê os erros do dia, cria exemplos contrafactuais ou uma edição pontual, a GPU grátis retreina, e o portão (D.4) só aceita se melhorar sem piorar nada. O modelo forte nunca grava pesos direto: ele propõe e o portão decide. Cerca de 4 dias, P2, depois de D.6.

Fontes: [Drag-and-Drop LLMs](https://arxiv.org/abs/2506.16406), [Text-to-LoRA](https://arxiv.org/abs/2506.06105v2), [EvoGM](https://arxiv.org/abs/2605.29295), código do Soup (`commands/edit.py`, `steer.py`, `shrink.py`).

## 11. Anexo: mistura de especialistas (MoE)

- **O que é:** o modelo tem vários "especialistas" internos e um roteador que liga só alguns para cada pedaço do texto. Ele sabe como um modelo grande, mas gasta o esforço de um pequeno.
- **Já aparece nos decisores:** o Microsoft Decision 1.1 é feito sobre o Gemma 4 26B A4B (26 bilhões no total, cerca de 4 bilhões ativos por vez), e o Groundhog-1 (Baseten, aberto, MIT/Apache) também é MoE de 26B com ~4B ativos.
- **Limite no processador:** a velocidade é de modelo de 4B, mas a memória precisa guardar os 26B inteiros: cerca de 26 GB em Q8_0 (não cabe nos 23,7 GB de RAM do PC) ou cerca de 15 GB em Q4 (cabe, mas apertado e com perda). Estimativa, não medido.
- **Versão leve que serve ao zylos: mistura de adaptadores LoRA (MoLE).** Um modelo base pequeno e congelado, vários adaptadores LoRA treinados por assunto (roteamento de modelo, injeção, triagem, risco de comando) e um roteador pequeno que escolhe ou mistura os adaptadores. Só o roteador treina. O Soup já tem esse treino (`trainer/mole_routing.py`, "Mixture of LoRA Experts", Wu et al. 2024).
- **Mais simples ainda (recomendado primeiro):** um adaptador LoRA por ponto de decisão e o zylos escolhe qual ligar pelo ponto que está chamando, sem roteador aprendido. O roteador aprendido só vale se os pontos começarem a se misturar.

Proposta, **D.12 "Decisor com especialistas"**: depois do D.6, treinar um adaptador por ponto de decisão sobre o mesmo modelo base e trocar o adaptador conforme o ponto. Medir no portão contra um decisor único. MoLE com roteador aprendido só se o ganho aparecer. Cerca de 3 dias, P2.
