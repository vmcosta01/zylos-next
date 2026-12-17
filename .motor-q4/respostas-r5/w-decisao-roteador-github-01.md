<!-- modelo: claude-sonnet-5-5 -->
## 1. Técnicas/ideias com números
- **Decisions API (não‑autoregressiva):** lê um estado compartilhado uma vez e responde dezenas–1.000 perguntas tipadas com probabilidade calibrada (Brier), 18–190 ms, $0 de token de saída; já é >20% das chamadas do OpenRouter [bloco "Decision Models", decisao-roteador__github].
- **Primitivas `noul/choice/score`:** do TypeSafe Jev 1.14 (66 no AA Index, 70–500 ms, $0,042/M); Clef/Mammoth‑1 são "Jev‑API compatible" [mesma tabela].
- **Nemotron 3.5 Decision 8B:** atenção bidirecional completa 128K, NVFP4 ≈6,6 GiB, 18 ms (RTX PRO 6000), guardrails 29,6× mais rápidos, +15–17 pt com LoRA, "Reasoning Early Stopping" [mesma tabela].
- **Perplexity Decider v1.3:** 262K de contexto servido por Qwen‑27B / 4B Flash, ~530 ms, #1 em Amazon ESCI (62,8%) — router pequeno com backbone barato é viável [mesma tabela].
- **Cascata de probabilidade:** gemini-decisions-sensitive-data-benchmark (500 docs / 4.500 respostas, Nemotron‑PII): decision‑1 isolado = 76 erros, F1 0,954, 0,31 s; gemini‑3.8‑flash generativo F1 0,974 mas 3,5 s (@level=low) e 6,8 s (default); a cascata decision‑1 → flash na banda 0,2–0,8 cai para 51 erros, F1 0,968.
- **Rotear + guardrail:** agent-router-bench — 1 de 10 agentes/out-of-scope: Gemini Decision 2 90,3% (87,0–93,3) vs Naive Bayes 64,0%; median 393 ms (roteamento) e 216–228 ms (guardrails).
- **SFT estreito vence prompt:** workshop AWS/NVIDIA (GridOps): 21% de exact match + código de ativo inventado → 100% no holdout, prompt 4,6× menor, 3,6× mais rápido, 64% mais barato.
- **Tabelas como modalidade:** Kumo-Labs TLP 4B, ~45 ms/1K linhas; 2 linhas ≈ 256 (+22% AUROC, 15× mais rápido) [mesma tabela].

## 2. O que funciona de verdade (e o que falhou)

- **Corte de threshold:** agent-router-bench mediu AUROC 98,7% em injeção mas só 43% de recall no corte 0,5; calibrar o corte por validação cruzada sobe de 70,4% para 91,3% nos respondidos — e *piora* em nocivos (91,5%→88,6%).
- **Escalonar por confiança:** enviar abaixo de 0,7 a humanos deixa 85% automático com 94,9% de acerto [idem].
- **Falhas reais:** out-of-scope é o ponto fraco (17 dos 29 erros); Naive Bayes puro **venceu** o modelo de decisão em injeção (79,3% vs 70,7%); no autoktone/hackaton_GenAI_2026 o painel JUDGE com nemotron-3-ultra devolveu saída não parseável, zerou os candidatos e se abstenhou nos dois — verificação inexistente.
- **Reprodutibilidade fraca:** duas rodadas do gemini-3.5-flash-lite discordam em 41/4.500 respostas, causa não isolada [gemini-decisions-benchmark].
- **Ainda não há dado local:** o adapter do Nemotron 3.5 Decision 8B via vLLM em agent-router-bench está "not measured yet", testado só contra servidor falso.

## 3. O que o zylos deve copiar/combinar

- **Head tipada, não texto:** implementar `choice/score` como logits sobre a lista de opções (um passe, sem decode autoregressivo) elimina exatamente o "brittle JSON parsing" que a tabela atribui ao LLM-as-a-Judge. Isso é o que permite rotear com o resto da máquina ocupado.
- **Cascata de duas etapas (copiar direto do benchmark):** router barato decide no caso claro; só a banda incerta 0,2–0,8 sobe para o MoE de ~3B ativos. No benchmark isso trocou 76→51 erros com custo 4× maior — aqui o custo é GPU, não dólar.
- **Calibrar corte + classe explícita out-of-scope + banda de escalonamento <0,7** (agent-router-bench): é o conjunto de 3 linhas que separa um router de brinquedo de um router defensável, e mede-se com CLINC150+OOS / deepset-prompt-injections / JBB, todos públicos.
- **Validar contra Naive Bayes em Rust** antes de aceitar qualquer ganho do head neural: o baseline local gratuito ganhou em injeção (79,3%).
- **LoRA estreito por tarefa** (workshop AWS/NVIDIA): em vez de um router genérico, um adapter de 15–17 pt por decisão (rotear expert, decidir rascunho especulativo, decidir "decompilar ou reescrever").
- **Roteamento em camadas** estilo KADAM (Nano→Super→Ultra) vira: router → expert de ~3B ativos → rascunho → verificação — mas com saída tipada, nunca painel livre.

## 4. Hype / não serve ao nosso PC
- Preços em $/1M tokens, AA Decision Index, ">20% do OpenRouter", "Video-MME 84,0%": claims de marketing sem medição independente no material.
- Gemini Decision 2, OpenAI Decisions, Liquid d1.3, Clef/Mammoth (edge) e Nemotron‑3‑ultra‑550b: fora de alcance de 6 GB VRAM + 23,7 GB RAM; e o único caminho on-prem documentado (vLLM/Nemotron 8B) **não foi medido** [agent-router-bench].
- gridClear (DGX Spark, nemotron3:3b + VGGT) é arquitetura boa, hardware inatingível; husam025/jetson-nemotron é só descrição; Sfedfcv/redesigned-pancake é ruído (diff de workflows do github/docs); model-board é doutrina, não engenharia mensurável.
- Este lote (parte 2/10) **não traz nenhum número** sobre offload SSD+RAM+VRAM, decodificação especulativa ou decompilação de binários — não dá para inferir nada disso daqui.

— claude-sonnet-5-5 via GhostCLI · entrada 13416 / saída 6212 tokens
