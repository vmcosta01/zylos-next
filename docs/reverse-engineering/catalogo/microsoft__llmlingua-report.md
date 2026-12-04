> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# microsoft/llmlingua — relatório espectro

## Veredito (uma frase)
Código real e maduro de compressão de prompt por perplexidade e por classificador de tokens, com métricas de fidelidade reutilizáveis, que o plano do zylos cobre só de forma parcial nos itens de eficiência de tokens e compactação de contexto — vale como referência de mecanismo, não como código (é Python/PyTorch).

## O que o repositório faz de verdade (lido no código)
- `apply_context_budget` em `llmlingua/prompt_compressor.py`: expressão de orçamento tipo `+100`, `-50`, `*1.5`, `/2`, validada por regex `_CONTEXT_BUDGET_PATTERN`; vazio deixa inalterado, entrada inválida levanta `ValueError` e divisão por zero é rejeitada explicitamente (só no operador `/`).
- `PromptCompressor` em `llmlingua/prompt_compressor.py`: compressor com modelo causal (Llama por padrão) ou de classificação de tokens; escolhe a classe do modelo inspecionando `config.architectures` por `ForTokenClassification`.
- `get_ppl` em `llmlingua/prompt_compressor.py`: perplexidade por token/sentença com `past_key_values` (cache de KV), `use_cache=True`, `condition_mode` "before"/"after" para pontuar trechos condicionados ao resto do prompt.
- `init_llmlingua2` em `llmlingua/prompt_compressor.py`: modo LLMLingua-2 com tokens especiais adicionais `[NEWi]` para forçar preservação (`max_force_token`), `seed_everything(42)` e lote configurável (`max_batch_size`, `max_seq_len` 512).
- `load_model` em `llmlingua/prompt_compressor.py`: usa `trust_remote_code=True` como padrão quando o config não traz o valor — comportamento perigoso a não replicar.
- `process_structured_json_data` e `precess_jsonKVpair` em `llmlingua/utils.py`: compressão de JSON por campo com taxa (`rate`), tipo do valor (`value_type`: str, int, float, bool, list, dict, tuple) e pares marcados `compress=False`/`pair_remove` preservados à força; valida com `assert` que chaves do dado e do config (YAML ou dict) batem; `set` é rejeitado.
- `TokenClfDataset` em `llmlingua/utils.py`: dataset PyTorch para classificação de tokens com tokenizadores BERT multilíngue e XLM-RoBERTa, padding/truncagem em 512; outros modelos levantam `NotImplementedError`.
- `seed_everything` em `llmlingua/utils.py`: semente determinística (Python, NumPy, torch, CUDA, cudnn determinístico).
- `filter_by_metric` em `experiments/securitylingua/filter.py`: filtro de dados de treinamento em dois estágios por percentil (no `main()`) — primeiro `variation_rate`, depois `alignment_gap` — mantendo as amostras abaixo do percentil e propagando todas as métricas juntas.
- `calculate_metrics` em `experiments/securitylingua/label_word.py`: métricas de fidelidade da compressão — `comp_rate`, `variation_rate` (1 − taxa de tokens achados na origem), `hitting_rate`, `matching_rate`, `alignment_gap` — por correspondência de tokens com janela bidirecional (`window_size`) e lematização spaCy (`en_core_web_sm`).
- Pipeline de destilação em `experiments/securitylingua/run.sh`: anotação a partir de pares origem/compressão (dataset `jailbreak-pairs`) → filtro por métrica → fine-tuning de XLM-RoBERTa (partindo de `microsoft/llmlingua-2-xlm-roberta-large-meetingbank`) com `Accelerator`, wandb e split 90/10 (`train_roberta.py`).
- Avaliação em benchmarks reais em `experiments/llmlingua2/evaluation/`: LongBench (`eval_longbench.py` com mapa dataset→métrica), BBH e GSM8K (`eval_bbh.py`, `eval_gsm8k.py`), com `qa_f1_score`, `rouge_score`, `code_sim_score`, `best_subspan_em`, `count_score` e mais em `metrics.py`.
- Versão 0.2.3 em `llmlingua/version.py`, licença MIT em `setup.py`/`LICENSE`; testes próprios em `tests/` (test_llmlingua, test_llmlingua2, test_longllmlingua) e CI em `.github/workflows/unittest.yml`.

## Mecanismos que valem para o zylos
1. **Poda de contexto por relevância com cache de KV** — `get_ppl` em `llmlingua/prompt_compressor.py`. Pontua trechos do prompt por perplexidade condicional antes de cortar, reusando o cache. Importa para o zylos porque a poda do 35.8 (contexto em 3 camadas) hoje é heurística; pontuar por perplexidade é mais defensável que cortar do fim.
2. **Classificador de tokens treinado por destilação** — `TokenClfDataset` em `llmlingua/utils.py` + `train_roberta.py` em `experiments/securitylingua/`. Compressão task-agnóstica sem modelo causal grande, rodando um BERT pequeno. Serve ao 25.2: comprimir prompts de RAG com um modelo pequeno local (rodável em ONNX como o 22.1).
3. **Compressão estruturada de JSON por campo** — `process_structured_json_data` em `llmlingua/utils.py`. Taxas por campo, campos marcados preservados à força e validação de que as chaves batem. Serve ao zylos para compactar resultados de ferramentas que retornam JSON (o caso típico das ferramentas do 35.8) sem quebrar o contrato do esquema.
4. **Expressão de orçamento aritmético** — `apply_context_budget` em `llmlingua/prompt_compressor.py`. Pequeno, testável, ideal para configuração declarativa no zylos (`politicas.toml` do 32.8, `ZYLOS.md` do 37.2) tipo `orcamento_contexto = "*0.5"`.
5. **Métricas de fidelidade de compressão** — `calculate_metrics` em `experiments/securitylingua/label_word.py` e filtro percentil em dois estágios em `experiments/securitylingua/filter.py`. Dá ao zylos como medir se a compactação do 37.6/35.8 perdeu informação (`variation_rate`, `alignment_gap`), base objetiva para o conjunto de avaliação do 22.6.
6. **Destilação de modelo forte para rotular dados** — `label_word.py` rotula quais tokens sobreviveram à compressão (via pares origem/compressão, inclusive de dataset externo como `jailbreak-pairs` em `run.sh`) para treinar um classificador leve; paralela à ideia do 34.22 (modelo forte planeja, barato executa) aplicada a contexto.

## O que já existe no plano do zylos
- Poda antes de compactar: 35.8 (contexto em 3 camadas) cobre a ordem poda→memória→compactação; 37.6 (`/contexto` e `/compactar` com foco, compactação ociosa) cobre o comando e o gatilho.
- Fatiamento e RAG: 22.4 (fatiamento por estrutura) e 22.6 (avaliação com 200 perguntas) cobrem parte do ciclo em que a compressão se encaixa; 22.1 (embeddings ONNX) é o veículo natural para um modelo pequeno de classificação de tokens.
- Eficiência de tokens: 25.2 e 34.21 (índice de ferramentas só por nome, esquema sob demanda) já atacam o custo de tokens por outro ângulo; 37.7 (cache de prompt) cobre outro ponto de custo.
- Modelo forte destila para modelo barato: 34.22 cobre a ideia em planejamento de tarefas, não em contexto — o mecanismo 6 não duplica, complementa.
- Configuração declarativa: 32.8 (`politicas.toml`) é onde uma expressão de orçamento se encaixaria; sem item dedicado a expressões de orçamento, mas é detalhe de superfície, não mecanismo novo.
- Rastro e memória: o registro de métricas por compactação se apoia no 14.5/14.6 (entrada por chamada, rastro liga evidência) — já planejado, só estende conteúdo.

## O que construir no zylos (como e por quê)
**Nada do repositório é copiável** (Python/PyTorch; o zylos é Rust e roda em Windows-first, sem GPU garantida). O que falta no plano é o **avaliador de compressão** — o zylos compacta contexto (35.8, 37.6) mas não mede se perdeu informação.

Módulo proposto: `crates/zylos-rag/src/fidelidade.rs` (ou `crates/zylos-agente/src/compactacao/fidelidade.rs`).
- Passo 1: métricas `variation_rate`/`matching_rate`/`alignment_gap` em Rust puro (tokenização simples por palavra, janela bidirecional de correspondência — ~150 linhas, sem dependência nova).
- Passo 2: plugar no compactador do 37.6: cada compactação registra as métricas no rastro (14.5/14.6) e, se `variation_rate` passar de um teto, o resultado entra na memória inteira em vez do resumo (fallback de segurança do 35.8).
- Passo 3: usar as métricas como colunas do conjunto de avaliação do 22.6 (não só acerto da resposta, mas perda de informação na ida ao modelo).
- Riscos: correspondência léxica ingênua erra com paráfrase (o original usa lematização spaCy; em Rust, aceitar comparação só por substring normalizada ou embutir lematizador leve); métrica barata demais dá falsa segurança — validar contra as 200 perguntas antes de confiar no fallback automático.
- Passo opcional: classificador de tokens ONNX (via `fastembed`/`ort`, veículo do 22.1) para compressão agressiva de contexto de RAG; só depois das métricas existirem, pois sem elas não há como julgar.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.24 | P1 | 2 d | Compactação de contexto passa a reportar quanto conteúdo sobreviveu; menos resposta "perdeu pedaço" após `/compactar` | `crates/zylos-agente/src/compactacao/fidelidade.rs` com testes de propriedade; rastro da execução mostra `variation_rate`/`alignment_gap` de cada compactação |
| F39.25 | P1 | 1 d | Se a compactação perder demais, o zylos volta ao conteúdo cheio sozinho (sem o usuário perceber perda) | Teste E2E: contexto com teto de `variation_rate` estourado preserva o texto integral; decisão registrada no rastro |
| F39.26 | P2 | 2 d | Avaliação de RAG mede também perda de informação na ida, não só acerto da resposta | `evals/rag/` ganha colunas de fidelidade no relatório do noturno; baseline comparado antes/depois |
| F39.27 | P2 | 3 d | Compressão agressiva opcional de contexto de RAG com modelo pequeno local (ONNX), para janelas longas | Benchmark em `docs/benchmarks/`: taxa de compressão ≥ 2x com queda de acerto ≤ 2 pontos nas 200 perguntas |

## Licença e riscos de reaproveitamento
- MIT (`LICENSE`, `setup.py`): uso, modificação e incorporação permitidos com aviso de copyright. Nada a copiar diretamente mesmo assim (Python/PyTorch vs. Rust); o que se reaproveita é o algoritmo e as métricas, que são ideias sem restrição.
- Riscos: os modelos pré-treinados citados (`microsoft/llmlingua-2-*`) têm pesos próprios no Hugging Face — conferir a licença de cada checkpoint antes de embutir; `trust_remote_code=True` como padrão no `load_model` é prática perigosa que o zylos não deve replicar; as métricas léxicas dependem de lematização em inglês (`en_core_web_sm`), fraca para português sem adaptação.

## Recomendação (uma linha)
Não incorporar o código; implementar as métricas de fidelidade (itens 1–3) como juiz da compactação que o plano já tem, e deixar o compressor por classificador (item 4) como experimento medido depois.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Todas as âncoras de arquivo/função citadas existem na árvore e no código: `apply_context_budget`, `PromptCompressor`, `get_ppl`, `init_llmlingua2`, `load_model`, `process_structured_json_data`, `TokenClfDataset`, `seed_everything`, `filter_by_metric`, `calculate_metrics`, `run.sh`, avaliação em `experiments/llmlingua2/evaluation/` — confirmadas.
- Detalhes técnicos verificados no código: regex `_CONTEXT_BUDGET_PATTERN` com `+ - * /`, ValueError em entrada inválida, divisão por zero rejeitada só no operador `/`; `trust_remote_code=True` como padrão no `load_model`; `seed_everything(42)` no `init_llmlingua2`; `max_seq_len` 512; versão 0.2.3 em `version.py`; licença MIT — tudo correto.
- Correlação com o índice do plano: itens 35.8, 37.6, 37.7, 22.1, 22.4, 22.6, 25.2, 32.8, 34.21, 34.22, 14.5/14.6 existem; a leitura de sobreposição/complementaridade é honesta e o avaliador de fidelidade não duplica item existente.
- Ressalva 1: a frase "pares marcados `compress=False`/`pair_remove` preservados à força" está imprecisa — no código, `pair_remove=True` remove o par; quem é preservado à força é o par com `pair_remove=False` (forçado via `forced_context_ids`).
- Ressalva 2: `TokenClfDataset` não recebe/usa rótulos no código mostrado de `utils.py` (só ids/mask), enquanto `securitylingua/train_roberta.py` espera `batch["targets"]` — o `TokenClfDataset` da `llmlingua/utils.py` parece incompatível com esse pipeline sem adaptação; o relatório não menciona essa fratura entre os dois módulos.
- Ressalva 3: "get_ppl ... por token/sentença" não é totalmente verificável pois o arquivo está truncado no trecho final (`res = loss.m`), mas a assinatura com `condition_mode` e cache de KV é confirmada.
- Sem prioridade exagerada relevante: P1/P2 das propostas F39 são coerentes com o tamanho do gap (métricas de fidelidade inexistem no plano), e o item 4 (compressor ONNX) está corretamente marcado como opcional/P2.
- Riscos apontados (lematização `en_core_web_sm` fraca para português, licenças dos checkpoints, `trust_remote_code`) são reais e bem calibrados.

## Conferência automática das âncoras

16 caminhos citados; não encontrados na árvore: `politicas.toml`, `ZYLOS.md`. 42 símbolos citados; todos achados nos arquivos lidos.
