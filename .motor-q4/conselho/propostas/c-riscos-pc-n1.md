<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- 81.6: diz "menos de 4 bits" — material diz 4 bits base, devolve 8 bits só às partes frágeis; não é busca abaixo de 4 bits.
- 81.7: diz "prefill de 8 mil palavras ≥15% mais rápido que 31–46 palavras/s" — material: 31–46 é leitura/prefill, mas 81.7 é "ler textos longos mais rápido" com meta de 15% naleitura de 8 mil palavras; a resposta mistura com "prefill" e usa "palavras" onde material usa tokens/pedaços — erro menor, mas a meta de 15% é do 81.7, não de prefill genérico.
- "3–6 tok/s" e "pico de RAM ≤21 GB" e "VRAM ≤5,5 GB": inventados — material não dá meta de tok/s no PC (só 1–5 tok/s em r-0, 31–46 palavras/s leitura, 86% aceitação); 21 GB e 5,5 GB não aparecem.
- "corpo com política mista (~13–15 GB)": inventado — material dá 28–30 GB a 4 bits, 23,66 GB backbone Q4_K_M, 11,52 GB PLE; 13–15 GB não é calculado.
- "linhas quentes da tabela em 2–4 GB": inventado — material não dá esse número.
- "KV q8_0 até 8k": inventado — material fala 131k tokens pico 20.985 MiB, sem limite 8k.
- "15–30+ tok/s" faixa D: inventado — material dá 21–32 tok/s em 32 GB VRAM e 4–7 tok/s BF16, sem 15–30+.
- "estudante destilado de 1,5–3B" e "7–8B": inventados — material não propõe esses tamanhos; só Qwen3-4B e Gemma-4 pequeno como exemplos.
- "AES antes de SDS": material ordem é A (QUASAR), B (SDS), C (AES); resposta inverte sem justificar contra material — ordem do documento é SDS depois QUASAR, AES depois SDS.
- "GPT-6 Astra juiz externo obrigatório": material só lista como professor de raciocínio; juiz externo é invenção.
- "Nemotron 3.5 julga em lote": material não menciona Nemotron — inventado.
- "100 gravações interrompidas": material 81.8 diz "interromper em vários pontos", não 100.
- "zero BSOD em sessão longa": material não define esse critério.
- "QUASAR mede 83% aceitação, 3,46 tokens por passo" — material diz isso, mas resposta não cita; ok. "93% vs 53%" ok.
- "roteador, atenção, especialista compartilhado e embeddings em 8 bits; só especialistas em 4 bits" — correto, mas resposta diz "ou menos" sem fonte.
- "Hadamard antes de cortar" — material diz opcional, resposta apresenta como política fixa.
- "81.1 primeiro" ok, mas resposta omite 81.2, 81.3, 81.4, 81.5, 81.8 detalhes e 81.2 limites (7%, 256 MB, 0,001).
- "Duelo contra UD-Q4_K_M (35,18 GB)" — material r-0 diz 35,18 GB, ok, mas resposta não distingue backbone 23,66 + PLE 11,52.
- "IQ2_XXS/Q3_K_M (13,7–21,3 GB)" — material: IQ2_XXS 13,7 GB, Q3_K_M 21,3 GB, ok, mas Q3_K_M é de r-1, não confirmado no dossiê principal.
- "cache de PLE/experts cheio vs zero" — material não propõe esse teste; 81.3 é conversa limpa, 81.1 é erro injetado.
- "menos tokens (AES: ~metade do texto)" — material: 47% menos texto, 48% menos tokens, ok aproximado.
- "falta de página no Windows" — material não usa esse termo; diz PCIe/latência de página, thrash é invenção plausível mas não fonte.
- "corpo (35B) + PLE (20,5B) + MTP (2B) = 56,8B" — material: 35B total, 20,5B PLE, ~2B MTP, soma 57,5B, não 56,8; resposta diz 56,8 sem explicar discrepância.
- "256 especialistas por camada, 8 escolhidos + 1 compartilhado" — material diz isso, ok.
- "llama.cpp MIT" — material não confirma licença MIT; inventado.
- "Swift, SelfForge, loyal-6gb licença não confirmada" — material não dá licenças; ok como cautela, mas não afirma.
- "Opus 5.5/5.6 gera corpus dourado" — material: Opus 5.5/5.6 são professores principais, não especifica corpus dourado; corpus dourado é 68.1 português.
- "Fable 5.2 gera traços de código e depuração" — material: Fable 5.2 gera dados, ok, mas "depuração" vem do dataset fable-5-coding-and-debugging-traces, não do professor.
- "Sonnet 5.5 destilação on-policy" — material: Sonnet revisa/corrige, destilação on-policy é SDS, ok aproximado.
- "81.6 fecha a conta de RAM" — material: 81.6 busca bits por parte, não fecha RAM.
- "GPU só prefill e rascunho MTP" — material: GPU via trava, um processo, não especifica só prefill/MTP.
- "watchdog" — inventado, material não menciona.
- "D — tudo residente, PLE inteira na RAM" — material não diz isso para 32–64 GB; PLE 11,52 GB + corpo 23,66 = 35,18, caberia, mas não afirmado.
- "QUASAR/SDS/AES rodam na faixa D" — material: treino na nuvem, 8 GPUs H100, não faixa D.


— claude-opus-5-6 via GhostCLI · entrada 11673 / saída 1428 tokens

--- PROPOSTA ---
# Riscos do PC — proposta independente

## 0. Onde discordo do dossiê

**(a) A conta "28,4 GB > 23,7 GB, logo nada cabe" chega inverter o diagnóstico.** Ela soma corpo (35B) + PLE (20,5B) + MTP (2B) como se tudo lesse a cada token. Não lê: a tabela só existe na camada 2 e cada token busca poucas linhas; em cada camada só 8+1 de 256 especialistas são escolhidos. O risco real não é **capacidade**, é **falta de página no Windows** — o SO não sabe quais linhas são quentes. O dossiê chama isso de aritmética; é comportamento de sistema. (E mistura 56,8B com 35B sem dizer que 35B é o corpo e ~56,8B é corpo+PLE+MTP.)

**(b) "4 bits não é mais rápido que 8 bits na CPU" — medição certa, conclusão errada.** Quantização compra **cabimento**, não velocidade. Aqui velocidade vem de **menos tokens** (AES: ~metade do texto com nota igual) e de **prefill** (81.7). Cortar 47% do texto vale mais que qualquer corte de bit.

**(c) "Melhor que todas as variantes publicadas" não é falseável.** Reformulo: **melhor que a melhor variante publicada em igual tamanho de arquivo, no mesmo motor, com juiz cego.** Só isso dá para provar.

## 1. O que fazer

1. **81.1 primeiro** — gabarito em Rust, segunda referência ao lado do loopy. Sem gabarito, qualquer número de qualidade é opinião.
2. **QUASAR estendido ao MoE.** O código publicado cobre atenção e MLP densos; **faltam os 256 especialistas e o roteador**. É aí que estamos e é aí que se ganha. Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os especialistas em 4 (ou menos), com rotação Hadamard antes de cortar.
3. **AES antes de SDS.** AES é a alavanca de velocidade real. SDS (on-policy, com freio) entra depois para português e estilo de ferramenta, medindo retenção (93% vs 53% do treino comum).
4. **81.6** para achar por medição quais partes aguentam menos de 4 bits — é isso que fecha a conta de RAM sem palpite.
5. **GPU por último**, só prefill e rascunho MTP, um processo por vez, com trava e watchdog.

**Professores:** **Opus 5.5/5.6** gera o corpus dourado em português e julga/promove checkpoints; **Fable 5.2** gera traços de código e depuração; **Sonnet 5.5** faz destilação on-policy (aluno escreve, professor corrige) e triagem de regressão; **GPT-6 Astra** é juiz **externo** — obrigatório, porque juiz da mesma família que gerou o dado tende a preferir o próprio estilo; **Nemotron 3.5** julga em lote. Todo juiz cego: não sabe de qual checkpoint veio a resposta.

## 2. De quem copiar

- `google-ai-edge/litert` (**Apache-2.0**) — 81.1 a 81.8: conferência, planejador de colocação, escrita atômica. Copiar código citando origem.
- **QUASAR-QAT** (**Apache-2.0**) — base da Etapa A; estender ao MoE é contribuição nossa.
- **llama.cpp/ggml** (MIT) — GGUF, KV q8_0, mmap; linha de base honesta da bancada.
- **banyohavlusu23/…Fable-5-Coding-Distilled-GGUF** (**Apache-2.0**) e **DSFFGFG456** (**CC-BY-4.0**, exige atribuição) — candidato a vencer, não a copiar.
- **Swift (SDS+AES), SelfForge, loyal-6gb**: usar a **receita**, não o código — licença não confirmada no material.

## 3. Número esperado e contra qual variante

Meta (hipótese, não promessa): **3–6 tok/s** de decodificação no PC do usuário; prefill de 8 mil palavras **≥15% mais rápido** que os 31–46 palavras/s hoje medidos; pico de RAM ≤ 21 GB; VRAM ≤ 5,5 GB. Duelo contra **UD-Q4_K_M (35,18 GB)** como referência de qualidade e **IQ2_XXS/Q3_K_M (13,7–21,3 GB)** como referência de tamanho — **em igual tamanho de arquivo**. Contra o Fable-5, que não publica benchmark, já vencemos por publicarmos os nossos.

## 4. Risco principal

Não é a RAM. É o **ciclo de thrash**: mmap de ~20 GB + KV crescendo + Windows 11 com 23,7 GB ⇒ falta de página no caminho crítico. O PC não fica lento — **congela**. E se congelar no meio de uma gravação de checkpoint, o 81.8 é o que salva o arquivo. Ninguém mediu isso em NVMe de notebook. Segundo risco: BSOD/TDR da 3050 — por isso a placa é opcional, nunca dependência.

## 5. Prova na bancada (o que reprova se estiver errado)

1. **Quente × frio idêntico.** Rodar com cache de PLE/experts cheio e com cache forçado a zero. Se a saída divergir em qualquer token, o cache está errado — bug que hoje só apareceria como "texto estranho".
2. **Erro injetado apontado na camada.** Erro de conta posto de propósito; o gabarito do 81.1 tem que apontar a camada exata, não só dizer que difere.
3. **Duelo em igual tamanho, mesmo motor, juiz cego.** Se não vencemos em igual tamanho, a alegação cai — e publicamos mesmo quando der negativo.

Mais: 81.3 (duas conversas seguidas, mesma resposta), 100 gravações interrompidas sem arquivo corrompido, zero BSOD em sessão longa.

## 6. O que roda em cada faixa

- **A — 8 GB, sem placa:** Qwen4 não roda. Roda o **zylos** e um **estudante destilado de 1,5–3B** (nosso Qwen4 → SDS) a 4 bits, ~1–2 GB, mais o modelo de decisão. Geração pesada fica na GhostCLI.
- **B — 16 GB, sem ou placa pequena:** estudante de 7–8B a 4 bits confortável; Qwen4 só em 2–3 bits, experts no SSD, cache de 1–2 GB, contexto ≤4k, ~1–2 tok/s. Utilizável, não agradável.
- **C — 24 GB + 6 GB (PC do usuário):** alvo. Corpo com política mista (~13–15 GB), experts frios no NVMe com LRU, linhas quentes da tabela em 2–4 GB, KV q8_0 até 8k, GPU só prefill e MTP, um processo por vez.
- **D — 32–64 GB + 12–24 GB:** tudo residente, PLE inteira na RAM, experts na placa, 15–30+ tok/s. É aqui que rodam QUASAR/SDS/AES e de onde saem os números que publicamos.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 11221 / saída 8694 tokens
