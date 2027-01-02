# zylos-motor

Motor de inferência próprio do nosso Qwen4 (F68.4/F81, Fase 3): leitor de GGUF, armário de especialistas com gravação segura, cache, planejador da placa.

## O que tem dentro

- `acelerador`: Interface da placa de vídeo do motor (tarefa 9).
- `adiante`: Rascunho MTP para quem gera uma palavra por vez, como o servidor (68.8).
- `adivinho`: Adivinhador de especialistas (MoE) v1 por tabelas.
- `armario`
- `atencao`: Atenção GQA com cache de K/V: cheia ou, com o indexador, esparsa (QSA).
- `blocos`: Blocos de quantização do ggml: tipos, desquantização e matrizes.
- `cache`: Cache de especialistas em RAM (tarefa 4 da Fase 3, item 68.5): orçamento de bytes, despejo do menos usado recentemente e contagem de acertos.
- `carregador`: Carregador do GGUF real do Qwen4-35B-A3B: configuração lida dos metadados `qwen4exp.*` e leitura de tensores como matrizes de blocos ou vetores.
- `conta_rapida`: Conta rápida: produto direto nos pesos quantizados, como o llama.cpp.
- `conversas`: Conversas pausadas no SSD, em páginas (68.9).
- `cronometro`: Tempo gasto em cada parte da passada, somado desde o início do processo.
- `diario`: Diário das respostas em andamento: depois de uma queda, o mesmo pedido continua da palavra em que parou (104.4).
- `especular`: Rascunho rápido conferido pelo tronco (68.8 e ligação do 78.12).
- `feixe`: Produtos escalares em feixe: várias linhas contra o mesmo vetor, ao mesmo tempo.
- `ferramentas`: Ferramentas no formato em que o Qwen4 foi treinado: escreve a lista e as chamadas antigas, e lê a chamada que o modelo escreve (104.1).
- `fila`: Vários pedidos ao mesmo tempo num motor só.
- `foto`: Foto do estado da conversa do motor: serialização binária com SHA-256 por bloco e gravação atômica de arquivos.
- `fusao_ple`: Fusão PLE (per-layer embedding) no motor: projeções key/value, normas agrupadas, porta sigmoid e convolução causal depthwise dilatada.
- `gdn`: Gated DeltaNet (atenção linear) do motor, um token por vez.
- `gguf`
- `guarda`: Quando as conversas vão para o SSD e quando voltam dele.
- `hiperconexoes`: Mistura de entrada e combinação de saída das hiperconexões (hc_pre_mix / hc_post_combine).
- `http`: Transporte HTTP/1.1 mínimo do servidor do motor, só com a biblioteca padrão: um pedido por conexão, cada um na sua linha de execução.
- `indexador`: Lightning Indexador da atenção QSA do motor.
- `leitura`: Leitura de textos longos em blocos (81.7).
- `linear`: Projeções lineares do motor: pesos em `f32`, em Q4K ou no bloco do GGUF.
- `lote`: Passada em lote: vários tokens seguidos da mesma conversa numa passada só (68.8).
- `mapa`: O arquivo do modelo visto direto na memória do sistema, sem cópia.
- `memoria_livre`: Orçamento automático do cache de especialistas: usa a RAM que sobra na máquina.
- `moe`: Camada Mixture-of-Experts (MoE) do motor, com pesos quantizados em Q4_K (tarefa 7b).
- `montagem`: Montagem do `ModeloMotor` (tronco, sem a camada MTP) a partir do GGUF real do Qwen4-35B-A3B.
- `paginas`: Linhas de `f32` em páginas divididas entre cópias (68.9).
- `paralelo`: Divide contas independentes entre linhas de execução, sem mudar resultado (81.7).
- `passada`: Tarefa 7, primeira parte: matrizes em Q4_K e a passada da miniatura do gabarito com os pesos que o motor realmente vê (quantizados e desquantizados), conferida contra o f32.
- `perfil`: Perfil dos especialistas mais usados, salvo em disco entre sessões (ideia do perfil quente do Tundra, escrita do zero).
- `placa`: Planejador do que vai para a memória da placa (tarefa 5 da Fase 3, item 81.4): nunca invade a folga; exato com poucos itens, regra rápida com muitos.
- `placa_cuda`: Placa NVIDIA pelo CUDA (tarefa 9), com a biblioteca `cudarc`.
- `prefixo`: Começo de texto compartilhado entre conversas (pontos de parada do prefixo).
- `produto`
- `produto_bf16`: Produto de uma linha de pesos BF16 por um vetor `f32`, sem desquantizar a linha antes (conta rápida).
- `produto_k`
- `produto_k2`
- `quant`: Desquantização e quantização de blocos no formato ggml (little-endian).
- `rascunho`: Rascunho rápido a partir do próprio texto repetido (prompt lookup / n-gramas).
- `servidor`: Respostas no formato do llama-server (`/v1/chat/completions`) a partir do nosso motor: monta a conversa no formato ChatML do Qwen4, lê o pedido, gera palavra por palavra com a amostragem pedida e devolve o texto com `logprobs` (id, texto, bytes e as mais prováveis) e `timings` (`cache_n`, `prompt_n`, `prompt_ms`, `predicted_n`, `predicted_ms`, `draft_n`, `draft_n_accepted`), que a bancada do zylos lê. Aceita `tools`, `tool_choice` e resultados de ferramenta, e devolve `tool_calls` (104.1).
- `sob_demanda`: Especialistas do MoE lidos do arquivo GGUF só quando o roteador os escolhe.
- `tabela_ple`: Tabela de n-gramas do Qwen4 (`per_layer_token_embd.weight`, ~11,5 GB no 2º arquivo do Q4_K_M) lida do disco linha a linha: para cada palavra, o hash dos 2-gramas e 3-gramas escolhe 16 linhas de 128 pesos, e só essas 16 são lidas.
- `tokenizador`: Tokenizador do Qwen4 lido do próprio GGUF
- `trava`: Trava de um processo por vez e controle da placa (tarefa 6 da Fase 3): placa desligada por padrão; depois de uma falha, fica na CPU até reiniciar.
- `tronco`: Tronco do motor: a passada inteira, na mesma ordem do gabarito.
- `varias`: Várias conversas numa passada só: uma palavra de cada, lidas juntas.

## Testar

```sh
cargo test -p zylos-motor
```

## Documentos

- [Runbook: modelo local e motor próprio, medições na placa (zylos)](../../runbooks/rb-zylos-motor-local.md)
