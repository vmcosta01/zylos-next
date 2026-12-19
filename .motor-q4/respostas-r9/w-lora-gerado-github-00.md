<!-- modelo: claude-fable-5.2 -->
**Aviso de cobertura:** neste lote só chegou `lora-gerado__github.json` (3 repos). Não vieram itens do r/LocalLLaMA, HN nem arXiv — logo **não existe, nesta amostra, nenhum número de velocidade, KLD, PPL, RAM ou relato de usuário**. Cito apenas o que consta nos READMEs; não invento o resto.

## (1) Técnicas concretas

**SakanaAI/text-to-lora (1351★, push 2025-06-08)** — hypernetwork que gera pesos de LoRA a partir de só a descrição textual da tarefa.
- Requisitos declarados: "**>16GB GPU**" para base+T2L simultâneos; a demo roda `Mistral-7B-Instruct-v0.2` ao lado do T2L; alternativa leve citada é `gemma-2-2b-it`.
- Treino: "**around 5 days on a single H100 GPU**" por script; o modo de reconstrução exige antes treinar "oracle adapters" (centenas de LoRAs, muitas horas).
- Harness de avaliação: `scripts/run_eval.py --tasks gsm8k`, com tarefas não vistas em `configs/hyper_lora_decontam_lol_tasks.yaml`.
- Disclaimer do próprio repo: com descrições aleatórias ainda saem LoRAs "reasonable", mas "aligned LoRAs perform noticeably better", e isso difere da Tabela 5 do paper (treino por reconstrução).

**shilpathota/Text_To_LoRA (0★)** — Parte 1: DistilBERT + LoRA `r=8, alpha=16` em `q/k/v/out_lin`, dropout 0.05, 1 época, AdamW lr 2e-4, batch 8, sobre recorte de **200 treino/50 teste** do IMDB; ganho chamado de "small and illustrative". Parte 2: GPT-2 + `LoRAHyperNet` (embedding → 512 → 2×hidden×r), `r=4`, escala 0.05, projeções aleatórias com seed. O README avisa que a hypernetwork **não é treinada** — "demo mostra o mecanismo, não um T2L de produção".
**seismael/llm-patch (0★)** — usa o T2L da Sakana como backend ("single hypernetwork forward pass, no training loop") e empacota em CLI: `doctor/init/compile/watch/chat/serve/push/pull`; fontes Markdown/PDF/JSONL/HTTP via `IDataSource`/`CompositeDataSource`; **watch mode** regenera o adapter em segundos; adapters **composáveis** (empilhar, fundir, *hot-swap por requisição*); "`--help` is fast (no torch on cold start)". Base do quickstart: `google/gemma-2-2b-it`.

## (2) O que funciona / o que falhou

Sem usuários na amostra, só auto-relatos:
- **Funciona como runtime/empacotamento:** `llm-patch` é o único que descreve um pipeline real (ingest→compile→attach→serve, hot-swap por requisição, `doctor`).
- **Funciona como método:** T2L (Sakana) é o único com avaliação explícita (gsm8k + tarefas decontaminadas).
- **Falhou como qualidade:** a hypernetwork não treinada do shilpathota; e o ganho de acurácia da Parte 1, que o autor mesmo chama de ilustrativo.
- **Falhou em portabilidade:** o install do Sakana fixa wheel `flash_attn … +cu123torch2.3…cp310-linux_x86_64` — não instala em Windows 11 como está.

## (3) O que o zylos deve copiar/combinar

- **Adapter como artefato, em vez de reescrever o arquivo.** A meta "abrir/reescrever o modelo" é arriscada num 35B MoE de 56,8B totais; o padrão llm-patch (adapter separado + hot-swap por requisição) entrega "reescrever comportamento" sem tocar nos pesos. Em Rust: formato próprio de adapter + tabela de troca.
- **Roteador = seletor de adapter.** Nada na amostra roteia. Mas a forma "modelo pequeno emite parâmetros condicionados a uma descrição" (T2L) + "selecionar/empilhar adapters" (llm-patch) dá desenho concreto: o roteador escolhe entre um banco de adapters pré-computados e carrega **um por vez** — barato em VRAM e acoplável ao rascunho especulativo.
- **Oracle adapters offline.** Copiar a ideia do treino por reconstrução (Sakana) invertendo o custo: treinar os oracle adapters fora da máquina local, distribuir só adapters (MB) e a hypernetwork pequena. É o caminho para "superar os demais" sem pagar ~5 dias/H100.
- **Oracle de medição.** Copiar o `run_eval.py` + lista decontaminada e rodar no zylos: "melhor que todas as existentes" só vale com KLD/PPL medidos, e hoje a amostra não traz nenhum.
- **Disciplina de engenharia.** `doctor`, SPEC.md, ADRs e verificação de layering do llm-patch tradutíveis para Rust (ABCs → traits).

## (4) Hype / não serve no nosso PC

- "**>16GB GPU**" (Sakana): impossível em 6 GB de 3050 Laptop; a saída citada é `gemma-2-2b-it` ("might be able to"), sem número.
- "~5 dias por H100" e "centenas de LoRAs" na fase de reconstrução: fora de alcance local.
- "Your language model learns new knowledge instantly" e o "Adapter Market" (llm-patch): marketing — o próprio shilpathota mostra que hypernetwork não treinada não aprende nada.- A wheel linux/cu123/torch2.3: não serve no Windows.
- Os números de 200/50 exemplos do IMDB: irrelevantes para o alvo.

— claude-fable-5.2 via GhostCLI · entrada 4345 / saída 5087 tokens
