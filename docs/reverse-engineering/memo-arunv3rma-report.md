# Relatório de engenharia reversa por leitura: arunv3rma/MeMo
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| :--- | :--- |
| Repo | arunv3rma/MeMo |
| Commit e data | a679d322cf7723185f14603a67595bf0bdf98c69 2026-05-21T19:14:48+08:00 |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Python (209), Shell (39), Markdown (17), JavaScript/JSX (8), HTML (2), CSS (2), YAML (2) |
| Arquivos versionados | 310 |

**Veredito de trivialidade**: Não é trivial em volume (310 arquivos, 209 `.py`), mas é um repositório de pesquisa acadêmica composto exclusivamente por scripts de pipeline, baselines e utilitários de síntese de dados. Não há biblioteca empacotada, servidor ou CLI instalável. O README promete "Memory as a Model"; o código entrega pipelines de extração de QA via LLM, fine-tuning com TRL/DeepSpeed e avaliação multi-turno. A rodada esperava "pesquisa de memória por modelo treinado" e classificou como fora do escopo. O código confirma que se trata de treinamento paramétrico pesado (SFT de modelos 1.5B-14B), não de um mecanismo de busca de memória aplicável diretamente a agentes de software.

## 2. Propósito e público

O README diz que o MeMo codifica conhecimento em um modelo de memória dedicado (MEM) que qualquer LLM congelado (EM) pode consultar em tempo de inferência via protocolo multi-turno estruturado (`README.md:22-27`). O público-alvo são pesquisadores de NLP e engenheiros de ML focados em benchmarks intensivos em conhecimento (BrowseComp-Plus, NarrativeQA, MuSiQue). O código faz uma série de pipelines assíncronos para extrair fatos diretos e indiretos de corpora usando chamadas a APIs de LLM, treinar modelos via SFT completo ou LoRA, fundir pesos no espaço de parâmetros e avaliar respostas com juízes LLM.

## 3. Arquitetura e stack

A arquitetura não é um sistema coeso, mas um conjunto de diretórios de scripts independentes acionados via linha de comando.

*   **Stack principal**: Python 3.10+, PyTorch, Hugging Face `transformers`, `trl` (SFTTrainer), `peft` (LoRA), `deepspeed`, `flash-attn`.
*   **Infraestrutura de chamadas**: `openai.AsyncOpenAI` apontando para endpoints vLLM locais ou OpenRouter/OpenAI (`data_synthesis_pipeline/generate_directfact_qa.py:46`, `evaluation_pipeline/unstructured_multi_turn_baseline/eval_bcp_trng_naive_multi_step.py:385-386`).
*   **Orquestração assíncrona**: `asyncio` extensivo com semáforos, filas e padrão de "hedging" (requisições redundantes paralelas com cancelamento da perdedora) (`data_synthesis_pipeline/generate_directfact_qa.py:346-380`).
*   **Avaliação**: DeepEval com métrica GEval customizada e juiz LLM próprio (`evaluation_pipeline/deepeval_utils.py:291-316`).
*   **Modelos base**: Qwen2.5 (14B, 32B), Llama 3.2, Gemma, com implementações customizadas de FlexAttention para prefix tuning/cartridges (`baselines/cartridges/cartridges/models/qwen/modeling_qwen3.py:23`, `baselines/cartridges/cartridges/models/llama/modeling_llama.py:27`).
*   **Rastreabilidade**: Weights & Biases (wandb) integrado em quase todos os scripts de treino e síntese (`baselines/cartridges/cartridges/train.py:27`, `sft_training/sft_pipeline.py:106`).

## 4. Funcionalidades principais

### 4.1 Síntese de dados de reflexão (Extração de QA)
O que faz: Extrai pares de pergunta e resposta auto-contidos de documentos de corpus.
Onde: `data_synthesis_pipeline/generate_directfact_qa.py:387-450` (fatos diretos), `data_synthesis_pipeline/generate_indirect_fact_qa.py:387-450` (fatos indiretos).
Como funciona: Distribui chunks de documentos entre N clientes vLLM via round-robin. Usa prompts massivos (`data_synthesis_pipeline/general_prompt_utils.py:261-433` para direto, `22-258` para indireto) exigindo que o LLM extraia fatos, resolva pronomes, calcule datas absolutas e garanta que cada par QA seja compreensível isoladamente. Implementa "query_with_hedging" (`data_synthesis_pipeline/generate_directfact_qa.py:346-380`) que dispara múltiplas requisições idênticas com atrasos escalonados e retorna a primeira que tiver sucesso, cancelando as outras.

### 4.2 Combinação de entidades cruzadas entre documentos
O que faz: Gera perguntas que exigem raciocínio sobre fatos espalhados em múltiplos documentos.
Onde: `data_synthesis_pipeline/generate_crossdoc_entity_combination_cache.py:372-449`.
Como funciona: Recebe o cache de QA superficial, agrupa documentos por query_id e usa um documento âncora para comparar seus pares QA contra todos os outros documentos no grupo, gerando questões Tipo A (pistas convergentes para a mesma entidade) e Tipo B (propriedades paralelas de entidades diferentes).

### 4.3 Verificação e correção de auto-contenção
O que faz: Garante que os pares QA gerados não dependam de contexto externo.
Onde: `data_synthesis_pipeline/check_self_containment_post_combination.py:278-442`.
Como funciona: Loop de até 5 tentativas (`MAX_FIX_ATTEMPTS = 5` na linha 56). Chama o LLM para classificar se o par é auto-contido; se falhar, chama outro prompt para reescrever o par usando o chunk original, repetindo até passar ou esgotar tentativas.

### 4.4 Treinamento SFT (Completo e LoRA)
O que faz: Fine-tuning supervisionado de modelos causais nos pares QA sintetizados.
Onde: `sft_training/sft_pipeline.py:250-450` (completo), `sft_training/sft_lora_pipeline.py:267-450` (LoRA).
Como funciona: Lê o JSON combinado, formata como chat template (`sft_training/sft_pipeline.py:226-243`), filtra por comprimento máximo e treina com `SFTTrainer` da biblioteca `trl`. O pipeline LoRA inclui um callback `MergeAndSaveCallback` (`sft_training/sft_lora_pipeline.py:201-260`) que funde os adaptadores nos pesos base após cada checkpoint para facilitar inferência direta via vLLM.

### 4.5 Fusão de modelos no espaço de parâmetros
O que faz: Combina múltiplos checkpoints treinados em um único modelo.
Onde: `model_merging_scripts/model_merge/merge.py:40-450`, `model_merging_scripts/model_merge/model.py:69-175`.
Como funciona: Implementa Linear, SLERP, Task Arithmetic, TIES, DARE e Fusion. O método Fusion (`model_merging_scripts/model_merge/merge.py:284-450`) calcula scores combinando magnitude e divergência KL, aplica threshold dinâmico (IQR ou Knee/Elbow) e mascara os deltas antes de somar ao modelo base.

### 4.6 Avaliação Multi-Turno Estruturada e Naiva
O que faz: Simula o protocolo de inferência EM-MEM descrito no paper.
Onde: `evaluation_pipeline/structured_multi_turn/eval_bcp_trng_structured_multi_step.py:176-450`, `evaluation_pipeline/unstructured_multi_turn_baseline/eval_bcp_trng_naive_multi_step.py:134-328`.
Como funciona: O modelo Executivo (LM) decompõe a pergunta em sub-perguntas de ancoragem (grounding) e fixação de entidade (entity pinning). O modelo de Memória (SM) responde via API vLLM. O LM analisa as respostas, atualiza candidatos, detecta becos sem saída ("dead ends") e gera novas perguntas até confirmar a entidade ou esgotar turnos, culminando em uma síntese final.

### 4.7 Baseline Cartridges (KV Cache Trainable)
O que faz: Treina prefixos de KV cache em vez de pesos do modelo.
Onde: `baselines/cartridges/cartridges/train.py:120-450`, `baselines/cartridges/cartridges/generation.py:14-133`.
Como funciona: Congela o modelo base, inicializa um `TrainableCache` e otimiza apenas os tensores de chave/valor usando FlexAttention customizada com máscaras de bloco (`baselines/cartridges/cartridges/models/qwen/modeling_qwen3.py:360-364`).

## 5. Modelo de extensão / integrações / APIs expostas

Não há API exposta para consumo externo. O repositório consome APIs externas.
*   **Consumo de LLMs**: Tudo via interface compatível com OpenAI (`AsyncOpenAI`). Suporta endpoints vLLM locais (`evaluation_pipeline/unstructured_multi_turn_baseline/eval_bcp_trng_naive_multi_step.py:385`), OpenAI oficial e OpenRouter (`data_synthesis_pipeline/generate_directfact_qa.py:243-266`).
*   **Extensão de ferramentas (Cartridges)**: O módulo `baselines/cartridges/cartridges/data/tools.py:19-61` define uma classe abstrata `Tool` com métodos `run_tool` e `batch_run_tool`, usada pelo `SelfStudySynthesizer` (`baselines/cartridges/cartridges/synthesizers/self_study.py:230-329`) para permitir que o gerador de dados invoque ferramentas durante a síntese.
*   **Retrievers**: Abstração em `baselines/cartridges/cartridges/data/retrieval/retrievers.py:17-108` com implementações BM25 (`111-171`) e OpenAI Embeddings (`175-253`).

## 6. Estado, persistência, memória

*   **Memória de execução**: Totalmente baseada em RAM e estado assíncrono. A classe `RunState` (`data_synthesis_pipeline/generate_directfact_qa.py:154-185`) mantém listas de resultados e falhas protegidas por `asyncio.Lock`.
*   **Persistência de Checkpoints**: Salvos atomicamente em disco via gravação em arquivo `.tmp` seguido de `os.rename` (`data_synthesis_pipeline/generate_directfact_qa.py:208-220`). Formato JSON contendo `qa_pairs_cache` e `failed_context_length_chunks`.
*   **Persistência de Modelos**: Safetensors sharded (`model_merging_scripts/model_merge/model.py:260-358`) e checkpoints padrão HuggingFace/TRL.
*   **Memória do Sistema (MeMo)**: O conceito central do paper (memória embutida nos pesos do modelo MEM) não é um banco de dados, mas o resultado do processo de SFT (`sft_training/sft_pipeline.py`).

## 7. Segurança

*   **Chaves de API**: Esperadas via variáveis de ambiente ou arquivo `.env` (`README.md:148-155`, `sft_training/sft_pipeline.py:257-258`). Nenhuma criptografia em repouso para as chaves no código.
*   **Parsing de LLM**: Uso de `ast.literal_eval` seguido de `json.loads` (`data_synthesis_pipeline/generate_directfact_qa.py:115-147`). O `literal_eval` mitiga execução arbitrária de código comparado a `eval()`, mas a confiança cega nas saídas do LLM para estruturar fluxos de controle (como dicionários de decisão) apresenta risco de injeção de prompt ou loop infinito se o LLM for manipulado.
*   **Timeouts**: Requisições assíncronas possuem timeouts rígidos (`asyncio.wait_for(..., timeout=300)` em `data_synthesis_pipeline/generate_directfact_qa.py:244`), mitigando travamentos por provedores lentos.

## 8. Build, testes, CI

*   **Build**: Não existe. É um repositório de scripts. Instalação via `pip install -r memo_requirements.txt` (`README.md:137`).
*   **Testes**: Zero testes unitários ou de integração automatizados. A única validação é o próprio pipeline de avaliação de benchmark (`evaluation_pipeline/`).
*   **CI**: Nenhum arquivo de GitHub Actions ou configuração de CI foi encontrado na evidência.

## 9. Pontos de atenção e riscos

*   **Licença**: MIT (`LICENSE:1-12`). Permite uso comercial, cópia e modificação. No entanto, o código é fortemente acoplado a pesquisas específicas e requer infraestrutura pesada de GPU.
*   **Custo Computacional**: Os scripts de síntese e avaliação disparam milhares de chamadas a LLMs grandes (exigindo múltiplas instâncias vLLM em portas diferentes, `data_synthesis_pipeline/generate_directfact_qa.py:12-13`). O padrão de "hedging" multiplica esse custo por N requisições redundantes.
*   **Fragilidade de Parsing**: Todo o fluxo depende de extração de JSON perfeito a partir de texto gerado por LLM. Apesar das rotinas de fallback com regex (`evaluation_pipeline/deepeval_utils.py:70-113`), mudanças sutis nos modelos base podem quebrar os pipelines silenciosamente.
*   **Acoplamento a Hardware**: O código assume CUDA, bf16, flash-attn e múltiplas GPUs. Não há caminhos de execução para CPU ou ambientes restritos.

## 10. Escopo da leitura

*   **Lido**: `LICENSE`, `README.md`, pipelines de síntese de dados (`generate_directfact_qa.py`, `generate_indirect_fact_qa.py`, `generate_crossdoc_entity_combination_cache.py`, `combine_direct_and_indirect.py`, `check_self_containment_post_combination.py`), scripts de treino (`sft_pipeline.py`, `sft_lora_pipeline.py`), lógica de fusão (`merge.py`, `model.py`), pipelines de avaliação estruturada e naiva, módulos do framework baseline `cartridges` (synthesizers, train, generation, models qwen/llama, evaluate, structs, retrievers, tools, utils).
*   **Fora do escopo (não fornecido na evidência)**: Diretórios `baselines_icl/`, scripts shell de orquestração (`datasynth_pipeline/`), arquivos de configuração de aceleração/Deepspeed, utilitários específicos de datasets (`bcp_data_utils.py`, `nqa_data_utils.py` completos), prompts exatos de consolidação e verificação de auto-contenção (apenas referenciados via import).

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área

**Veredito da Rodada**: A rodada esperava "Pesquisa de memória por modelo treinado" e disse "fora do escopo". O código confirma essa decisão. O MeMo não é um sistema de recuperação de memória ou RAG utilizável por agentes; é um pipeline de pesquisa para treinar LLMs pequenos para atuarem como bancos de conhecimento paramétricos via protocolos multi-turno complexos. As buscas no mapa do zylos (`synthesize_reflection_qa`, `memory_model_sft`, `executive_decomposition`, etc.) retornaram SEM OCORRÊNCIAS, provando que não há interseção arquitetural.

**O que o zylos já tem na área**:
*   **Item 34.20 (Memória em três camadas) e 34.7 (RAG multimodal)**: Cobertos por `crates/zylos-memory-system` (ContextGraph com SQLite WAL e busca por similaridade de embeddings) e `crates/zylos-rag` (busca por significado com embeddings locais/remotos e chunking). O zylos usa memória externa e vetorial, não paramétrica.
*   **Item 34.22 (Forte planeja / barato executa)**: O conceito do MeMo de dividir um modelo Executivo (LM) e um de Memória (SM) ecoa vagamente esta ideia, mas o zylos implementa isso via roteamento de modelos (`crates/zylos-model-config` e `crates/zylos-router`), não via treinamento de modelos dedicados.
*   **Item 34.3 (Coordenação multiagente)**: O protocolo multi-turno estruturado do MeMo lembra a coordenação de agentes, mas o zylos resolve isso com `crates/zylos-swarm-orchestrator` (DAG topológico) e `crates/zylos-a2m` (mensageria Agent-to-Agent).

**O que construir (Só Ideia)**:
Não portar o pipeline de SFT nem a fusão de modelos. A única ideia aproveitável é o **Protocolo de Decomposição e Fixação de Entidade (Entity Pinning)** visto em `evaluation_pipeline/structured_multi_turn/eval_bcp_trng_structured_multi_step.py:276-396`.
*   **Como (em Rust)**: Criar uma estratégia dentro de `crates/zylos-resolver` ou um novo skill em `crates/zylos-skills` onde o agente executivo, ao lidar com consultas ambíguas, entra em um laço determinístico de decomposição de pistas (clues), consulta ao `zylos-memory-system` ou `zylos-rag` para fixar a entidade candidata, verifica "becos sem saída" (dead ends) e itera até confirmar a entidade antes de formular a resposta final.
*   **Por quê**: Melhora a resiliência de consultas complexas sem depender de alucinação zero-shot, forçando o modelo a validar premissas contra a base de conhecimento antes de responder.

**Veredito final**:
SÓ IDEIA (para o item 34.22 / 34.3), motivo: o repositório é um pipeline de pesquisa de treinamento paramétrico de LLMs incompatível com a arquitetura de agentes em Rust do zylos, mas o protocolo lógico de decomposição multi-turno para fixação de entidades pode inspirar um algoritmo de resolução de ambiguidade no orquestrador.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 45 |
| Corretas de primeira | 45 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
