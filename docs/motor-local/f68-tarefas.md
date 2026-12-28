# F68: lista de tarefas pequenas (itens 68.1 a 68.3)

Fonte: relatório de pesquisa de 2026-12-17 (motor local próprio) e seção F68 do `docs/PLANO-100.md` (PR #421).
Regras: o motor usa GPU, CPU e RAM juntas sem derrubar o PC (decisão do Victor, 2026-12-17 13:20Z, que substitui a regra antiga de GPU desligada): a medição começa só na CPU e depois liga a GPU aos poucos, vigiando a memória de vídeo; cada tarefa é escrita pelo GPTAstra (GhostCLI) e revisada por outro modelo antes da próxima; tudo em Rust.

## 68.1 Bancada de medição (`crates/zylos-bancada`)

| # | Tarefa | Arquivo |
|---|---|---|
| 1 | Estatística: mediana, percentil, bootstrap da mediana, McNemar exato, alerta de piora > 2% | `src/estatistica.rs` |
| 2 | Corpus: formato JSONL e verificadores (contém, não contém, regex, número, JSON, escolha), ignorando `<think>` | `src/corpus.rs` |
| 3 | Planejador cabe/não cabe (pesos + KV + folga contra RAM livre; teto de palavras/s pela banda da RAM e parâmetros ATIVOS) | `src/planejador.rs` |
| 4 | Leitura pura do stream SSE: tempo até a primeira palavra, `timings` do llama.cpp, raciocínio separado | `src/leitura.rs` |
| 5 | Corpus dourado: 36 tarefas inventadas e anônimas em 6 categorias | `corpus/dourado-pt.jsonl` |
| 6 | Medição com rede: `cache_prompt: false`, enchimento de contexto de agente, erros sem pânico | `src/medicao.rs` |
| 7 | Relatório: resumo por enchimento e categoria, comparação A/B com McNemar e bootstrap | `src/relatorio.rs` |
| 8 | Comando `zylos-bancada` (`planejar`, `medir`, `comparar`, `vigiar-cpu`) | `src/bin/zylos-bancada.rs` |

## 68.2 Qwen 35B-A3B só na CPU (PC)

1. Inventário do PC (i5-13420H 8 núcleos, 23,7 GB de RAM a 5200 MT/s, RTX 3050 6 GB) e builds CPU e CUDA do llama.cpp.
2. Baixar Qwen3.6-35B-A3B UD-Q2_K_XL (~12,3 GB, unsloth, Apache-2.0). O UD-Q4_K_M (22 GB) não cabe com folga em 23,7 GB de RAM.
   O Qwen4-35B-A3B tem 56,8 B de parâmetros no total (o nome engana) e não cabe bem: fica fora.
3. `llama-server` primeiro só na CPU (`-ngl 0`), depois com atenção e parte comum na GPU e experts na RAM (`--n-cpu-moe`), subindo devagar; medir com o corpus, enchimento 0 / 2k / 8k / 16k palavras, 3 rodadas + 1 de aquecimento descartada.
4. Sessão longa (30-60 min) vigiando a frequência da CPU para ver se ela esquenta e reduz.
5. Registrar a ficha `llamacpp` local no zylos e anotar os números em `docs/motor-local/medicoes-68-2.md`.

## 68.3 Compressão para ~2,5 bits

Decidida com os números da 68.2. Caminho previsto: começar pelas quantizações prontas (UD-Q2_K_XL, IQ2_M) como linha de base,
depois a nossa mistura no estilo RTAQ/ProQuant (camadas e partes sensíveis em mais bits), com calibração só em textos públicos,
portão de qualidade = o corpus dourado + McNemar contra o Q4, e arquivos versionados com SHA-256 e volta atrás.

## 68.10 Proteção da placa (agora P1, anda junto com a 68.2)

Vigiar temperatura, energia e memória de vídeo; limite de carga; devolver a placa sob comando; cair para a CPU sem perder a resposta; teste de horas.
A medição da 68.2 com a GPU só roda com essa proteção ligada.

## Decisões do Victor (2026-12-17)

- 13:48Z: o modelo alvo é o **Qwen4-35B-A3B a 4 bits**, que nós vamos quantizar e melhorar. Antes, analisar todas as variações dele (299 com mais de 5 mil downloads) e os repositórios lookatmyquant e qwen4-phone.
- 14:00Z: o objetivo é fazer uma versão melhor que todas as pesquisadas. "Melhor" só vale se ganhar na mesma bancada (68.1), contra as 5 melhores.
- 14:01Z: o "decompilador" são as duas coisas:
  1. **Rascunho rápido** (68.8): um modelo pequeno adivinha as próximas palavras e o grande só confere (ex.: DFlash2 e MTP, que já vêm com várias variações).
  2. **Abrir e reescrever o modelo** (junto do 68.4): uma ferramenta em Rust que lê GGUF e safetensors, mapeia cada tensor e expert (tamanho, tipo, importância medida) e regrava tudo no nosso formato de "armário de experts", ou de volta em GGUF.

## Notas para itens futuros

- **68.11 (dados dos professores):** incluir um passo no estilo "IA constitucional" (arXiv 2212.08073). Os professores da GhostCLI criticam e corrigem as respostas do nosso modelo seguindo uma lista escrita de regras do zylos, e o par (resposta original, resposta corrigida) vira dado de preferência para o DPO do 68.12 (arXiv 2305.18290). Não muda prazo nem escopo.
- **Revisão da bancada (68.1):** corpus, medicao, planejador e o binário foram revisados por outro modelo (Opus e Fable via GhostCLI). estatistica, leitura e relatorio foram revisados pelo Sonnet 5.5 em 7 pedaços (delegar 50367757026, 19/12): achados reais corrigidos (infinitos fora da mediana, sorteio sem viés, última linha sem quebra lida no fim, `timings` vazio não desliga o relógio, erro do servidor vira erro da medida, letra UTF-8 cortada entre pedaços, medida com erro fora do McNemar com contagem de pares, colunas em tokens/s). Recusados por não serem defeito: `prompt_n` do llama.cpp já é o total do pedido; `\r\n` já sai no `trim`; limites do intervalo presos à mediana de propósito. Faltam 2 pedaços (fim de estatistica e de relatorio: Sonnet estourou o limite/ficou instável): refazer antes de marcar o PR como pronto.
- **Sabi Noema 1.5 (Victor, 18/12):** Qwen3.8-27B denso refinado por RL (Apache-2.0); alucinação 15% vs 30%, ~2,3× menos tokens. Interessa pelo laço de camadas "LoopRes" (pensar em laço, a confirmar no código), pela receita de RL (68.11/68.12) e pela irmã Sabi-Noema-MLA (KV menor). Ler na próxima rodada; candidato a comparação/professor na bancada, não a modelo do motor (denso, ~2-3 tok/s no PC).
- **SoloSpec (NVlabs, Victor 18/12; relatório em `/mnt/project-files/solospec/relatorio-solospec-2026-12-18.md`):** auto-rascunho com LoRA no próprio modelo. O Qwen3.6-35B-A3B está entre os testados (1,47× contra geração normal; checkpoint oficial ainda "em breve"). Vira o método do 68.8. Requisitos para já prever no projeto do motor (68.4/68.5):
  - ligar e desligar um LoRA a cada passada;
  - máscara de bloco bidirecional;
  - entrada por mistura de embeddings (carry top-8);
  - snapshot e restauração do estado das 30 camadas GDN quando o rascunho é rejeitado;
  - um conjunto de especialistas compartilhado por bloco (8 de 256 por camada, escolhidos pela média do roteador).
- **Alvo confirmado (Victor, cartão 19/12 01:38Z):** o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo. Plano atualizado no PR #421 (commit a058e090); relatório em `docs/reverse-engineering/qwen4-proprio-2026-12-19.md`.
  - 68.2 mede o Qwen4 no llama.cpp com a tabela de n-gramas (camada 2, 10,7 GiB) no SSD, contra o Qwen3.6.
  - 68.3: destilação com quantização no treino (QUASAR, estendida aos especialistas e ao roteador).
  - 68.8: primeiro o MTP embutido, depois o SoloSpec.
  - 68.12: SDS mais o laço com portões.
  - 68.13: AES.
  - Requisitos do motor:
    - tabela de n-gramas lida do SSD sob demanda;
    - estado das 30 camadas GDN salvo e restaurável;
    - indexador de atenção esparsa (2048 tokens);
    - precisão mista por tensor;
    - LoRA que liga e desliga;
    - MTP.

### Achados de 9 repositórios (19/12, para o motor e o decompilador)

- Roteador do Qwen4: softmax sobre os 256, top-8 e renormalização por max(soma, 2^-14); não é sigmoid (loopy `qwen4_cpu_ref.rs`, qvac-grid `topk_softmax`).
- GDN: a cabeça V h usa a cabeça K h%16 no GGUF, mas h/2 nos safetensors originais (o conversor reordena). Nosso formato grava o layout de origem, com teste que falha se trocar.
- Gabarito de paridade: itsthecsguy/loopy (MIT/Apache), spec + referência em CPU (eles não chegaram à paridade). Começar por kernel com GGUF mini-sintético; prompts > 2051 tokens para exercitar o indexador da QSA.
- Hash da tabela de n-gramas: resto **sem sinal** (como llama.cpp, loopy e Seppia; o gabarito ainda tem com sinal como padrão; conferir com o GGUF real na Fase 3), EOS reinicia o n-grama, histórico atualizado depois da busca.
- GPU (chonk.cpp, MIT): pré-busca dos experts da camada j+1 guiada pelo roteador, cache LRU de dois bancos, expert compartilhado calculado enquanto os faltantes chegam.
- CPU/SSD (dynamic-engram-engine, Apache): fixar na RAM os 144-152 experts mais usados, frios lidos do NVMe em blocos alinhados, peneira 1-bit do lm_head, threads passivas.
- Especulação: liga/desliga automático (loopy); a verificação nunca mexe no estado vivo, grava só o aceito (qvac).
- Quantização: bits por expert com teto de tamanho para caber mais vagas na VRAM (só a técnica); fusão de adaptadores TSV-M sem tocar roteador nem experts.


## Ajustes aprovados em 24/12 (estudo de um motor fechado de terceiros; ideias de fonte aberta)

O Victor aprovou em 24/12 medir a segunda pergunta da mesma conversa e levar estes ajustes aos itens
já aprovados (o programa estudado foi deixado de lado; nada dele entra no código):

| Item | Ajuste |
| --- | --- |
| 68.9 memória da conversa | Foto do estado por resposta, guardar as 3 últimas; restaurar só se conversa, modelo, contexto, formato e modelo de conversa forem os mesmos, senão reler. Não gravar com menos de 4 GB livres. A foto contém a conversa: fica na pasta de dados, some junto com a conversa e nunca é criada para conversa que não pode ser guardada. |
| 68.9 | Aquecer enquanto a pessoa digita: pedido de 1 token fora da conversa, cancelado quando ela envia. |
| 68.10 proteção da placa | Dizer por que parou: sem sinal do motor por 15 s e menos de 300 MB livres, mostrar "parado por falta de memória" e como sair; o aviso só some com 64 MB de folga. |
| 68.13 pensar menos | Teto de raciocínio pelo espaço que resta: no máximo 75% do contexto, reservando até 512 tokens para a resposta. |
| Fase 3 (motor próprio) | Texto de fora nunca vira comando: marcas como `<\|im_end\|>` dentro de páginas são lidas como texto comum, com a mesma separação texto/comando que o llama.cpp faz ao montar a entrada; com teste. |

Medição: subcomando `segunda-pergunta` da bancada (cenários A a D: 2ª pergunta com e sem o raciocínio
anterior, duas conversas alternando, salvar/reiniciar/restaurar), 8 mil e 16 mil tokens, `--cache-ram 0`
primeiro, RAM acompanhada. Se a 2ª pergunta reler tudo, isso passa à frente do 81.7.
Cenário E (pedido do Victor em 24/12: o zylos tem vários agentes usando o mesmo motor): 2 e 4 agentes
pedindo ao mesmo tempo (`-np 2` e `-np 4`), primeira e segunda pergunta de cada um; mede espera de
cada um, vazão somada e RAM. O desenho do motor próprio (Fase 3) precisa atender vários pedidos ao
mesmo tempo, com o estado de cada conversa separado.


## Ideias do Seppia aprovadas em 25/12 (card do Victor, 04:31Z)

Estudo: /mnt/project-files/seppia (fora do repositório). Licença do Seppia é BUSL-1.1: só ideias, nenhum código.
Os números são do Seppia e servem só como ponto de partida; cada um será medido no PC.

| Onde | Ajuste | Por quê |
| --- | --- | --- |
| 68.13 (pensar menos) — **novo** | **Cortar o raciocínio em círculos.** Se os últimos 32 tokens do pensamento repetem um trecho igual dos 2.048 anteriores, encerrar o pensamento com uma frase curta e pedir a resposta. Corta na hora se a repetição é colada; se é espaçada, só na terceira ocorrência. | O plano já tem teto de raciocínio por espaço, mas ele só age no fim: um modelo em círculos gasta tudo até lá. O zylos hoje percebe ferramenta repetida, não pensamento repetido. **Aceite:** um pensamento repetido de propósito é cortado, e 20 raciocínios normais, com listas e citações de lei, não são. |
| Fase 3 (motor próprio), cenário de vários agentes — **novo** | **Dividir o tempo, não os pedidos.** Cada bloco de leitura de um agente dá aos que estão escrevendo o mesmo tempo de escrita, até 250 ms por vez. Uma leitura com menos da metade do tamanho passa à frente, no máximo 2 vezes, para a longa não ficar esperando sempre. | Responde ao pedido de medir vários agentes: sem isso, um agente que lê 16 mil tokens congela os outros. Os 250 ms são da placa deles; no PC, blocos levam segundos e o valor precisa ser medido. |
| 68.9 (memória da conversa) | **Fotos também no meio da leitura.** Além da foto por resposta, já aprovada, guardar algumas durante a leitura de textos longos. No Seppia, o espaço mínimo entre fotos é de 4 mil tokens, e aumenta em textos grandes, com poucas vagas para fotos ou quando parte do modelo está fora da placa. | O Qwen4 tem camadas que não sabem voltar atrás: sem foto, mudar o fim de um texto longo obriga a reler tudo. O documento deles estima de 63 a 71 MiB por foto, então o número precisa de teto. |
| 68.5 (quem fica na placa) | Acrescentar uma **terceira regra** à comparação: o especialista só vai para a placa no segundo uso recente; no primeiro, o processador faz a conta. | Evita gastar a ligação com a placa em especialista usado uma vez só. As outras duas (preencher e não trocar; trocar pelo uso recente) vieram do Soup e do Betelgeuse. |
| 68.5 e 81.4 (planejador) | **Medir a máquina ao ligar:** velocidade da ligação com a placa, da RAM e do processador, e calcular a partir de quantos tokens compensa mandar o especialista para a placa. O Seppia limita o resultado entre 32 e 2.048 e usa 64 quando falta medição ou quando a RAM é lenta demais perto da ligação com a placa. Contar "RAM presa" como orçamento separado da RAM comum. | O plano já prevê escolher entre copiar e calcular. Isto troca um número fixo por um medido em cada computador. |

Teste aprovado junto: menos núcleos no llama.cpp (-t 4, 5 e 6 contra -t 8; -tb só para a leitura), mediana de 3 rodadas; adotar só com ganho de 10% ou mais.

## Regras para o 68.9 vindas do estudo do 3FS (26/12)

Estudo fora do repositório (pasta 3fs dos arquivos do projeto). Só ideias.

1. **Conferir antes de usar:** soma de conferência por bloco do estado salvo; se não bater, o motor relê o texto da conversa (a memória é descartável: usar estragada custa resposta errada).
2. **Primeiro os dados, depois o índice:** gravar o bloco num lugar novo, forçar para o SSD e só então registrar no índice; a versão antiga vale até lá.
3. **Separar o que cresce do que muda:** atenção (10 camadas, cresce, blocos de 128 tokens com nome tirado do texto anterior) separada do estado das 30 camadas recorrentes (vale só no ponto salvo). Fica por último: só vale se a medição mostrar que regravar tudo (731 MB em 25/12) atrapalha.
4. **Descartar com critério:** sai primeiro o mais antigo sem uso; em empate, o fim da conversa antes do começo; quem está lendo segura o bloco; teto de espaço; conversa apagada some do SSD na hora.

Prova: derrubar o programa em pontos aleatórios durante gravação, leitura e limpeza, muitas vezes; toda conversa que voltar passa na conferência, as outras são relidas.

## Notas do estudo do LittleBit (outra frente, 28/12; só ideias, código de uso não comercial)

- 68.3: mais um sinal a favor de girar os pesos antes de comprimir; em 1 bit, girar ao acaso já dá a maior parte
  do ganho.
- 81.6: antes de investir em 2 bits, medir nos pesos reais se poucas direções concentram a informação dos
  especialistas, cada um sozinho e os 256 juntos por camada. É conta só na CPU, sobre os arquivos do Qwen4 original.
  Fica para quando o PC voltar a ficar livre para testes.
- Se houver esse padrão, comparar no mesmo tamanho: 3 bits com rotação, 2 bits com rotação e 2 a 3 bits com base
  dividida (ideia do BitsMoE, arXiv 2606.00079). A base dividida custaria cerca de 1 GB sempre na memória.
