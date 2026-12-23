<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-fable-5.2 (GhostCLI) - veredito: OK -->
**Proposta: Derivados Qwen4 — nosso próprio modelo em 4 bits com motor em Rust**

**1. O que fazer.** Transformar o checkpoint Qwen4-35B-A3B (40 camadas, 256 especialistas por camada, top-8 + 1 compartilhado, ~3 B ativos por token, tabela Engram ~20 B na camada 2, cabeça MTP de 1 camada, atenção híbrida: 30 camadas Gated DeltaNet recorrentes + 10 esparsas com indexador de 2.048 tokens) no nosso próprio modelo em 4 bits, com motor de inferência próprio em Rust. Não basta rodar no PC: aprender com os publicados para recriar o Qwen4 com nossas modificações, professores GhostCLI e avaliação pública. Ordem: gabarito lento em Rust (81.1) → alarmes (81.2, 81.3) → planejador de placa e arquivo seguro (81.4, 81.8) → busca de bits por parte (81.6) → rascunho/MTP e leitura longa (81.5, 81.7) → destilação SDS + AES com GhostCLI → laço SelfForge com portões.

**2. De quem copiar.** QUASAR-QAT (repositório google-ai-edge/litert, Apache-2.0) e artigos QUASAR (2608.13966), SDS (2608.07935), AES (2611.11901): quantização aprendida por tensor, destilação on-policy com freio e reforço por resposta curta. O QUASAR cobre apenas camadas densas; vamos estender a especialistas e roteador MoE. Swift-Qwen4-35B-A3B (ukisai): referência de destilação on-policy + entropy-sparing. Candidato prioritário banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; dados CC-BY-4.0): LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, GGUF sem Engram (--ple), KV q8_0. Copiamos a estrutura, mas vamos além. SelfForge: laço com portões (60 tarefas + 240 de regressão). O gabarito Rust do LiteRT é só segunda referência de paridade, não código para copiar.

**3. Número esperado e contra qual variante publicada.** Contra o candidato prioritário (sem benchmarks no cartão) e contra Swift-Qwen4 (ukisai). Meta: KL ≤ 0,08 e top-1 ≥ 93,5% na quantização (nível Geode q4i); GSM8K ≥ 88 e MMLU-Pro ≥ 84,5; Terminal-Bench 2.1 ≥ 77 % com ≥ 48 % menos tokens de pensamento (nível Swift); BFCL ≥ 98,5 (nível Clef); aceitação do rascunho/MTP ≥ 80 %. No PC do usuário (faixa C): ≥ 3 tok/s com pesos residentes, sem travar com 23,7 GB RAM + 6 GB VRAM.

**4. Principal risco.** A tabela Engram (~20 B, ~10 GB a 4 bits) e o orçamento de memória. Ninguém publicou medição dela no i5-13420H + RTX 3050 6 GB com trava de um processo por vez. Se não couber com folga no SSD+RAM+placa, o motor trava ou fica lentíssimo. Segundo risco: destilação só em inglês quebrar o português.

**5. Como provar na bancada.** Bancada fixa no PC do usuário. Critério de falha: após qualquer mudança, disparar o alarme 81.2 (lista das 32 próximas palavras mudar além do limite, texto se separar antes da 8.ª palavra, repetição, velocidade cair > 7 % ou RAM crescer > 256 MB) ou o teste de conversa limpa (81.3) dar respostas diferentes para a mesma pergunta em duas sessões sem fechar o programa. Números do Google não valem: ganho de velocidade só conta se a medição no PC confirmar. Se passar nos portões SelfForge (60 + 240 tarefas, zero regressões) e bater as metas do item 3, o trabalho está certo.

**6. O que roda em cada faixa.**
(A) 8 GB RAM, sem placa: só CPU, 4 bits agressivo, Engram no SSD, poucos especialistas ativos. Esperado: 1–2 tok/s, contexto curto.
(B) 16 GB RAM, sem placa ou placa pequena: CPU (+ iGPU), 4 bits padrão, Engram cacheado em RAM/SSD. Esperado: 2–4 tok/s. Rascunho MTP opcional.
(C) 24 GB + placa 6 GB (PC do usuário): alvo. Motor Rust com planejador 81.4: roteador, atenção, especialista compartilhado e embeddings em 8 bits; 256 especialistas em 4 bits ou menos; Engram no SSD com cache LRU; cabeça MTP como rascunhador; uma trava por processo; folga de 512 MB. Esperado: 3–6 tok/s residentes, 1–2 tok/s com Engram no SSD, sem tela azul.
(D) 32–64 GB + placa 12–24 GB: mais especialistas na placa, Engram maior na RAM, mais bits, rascunho sempre ligado. Esperado: 8–20 tok/s.

**7. Professores GhostCLI e o que medimos.** Opus gera traços de raciocínio longo e soluções de referência. Fable gera traços de código e depuração e exemplos concisos. Sonnet é juiz rápido de formato e português; revisa saídas intermediárias. GPT-6 Astra é professor de raciocínio longo e decisão; julga tool-calls e formato de saída. Nemotron (opcional) dá exemplos de resposta curta e eficiência. Medimos: qualidade (MMLU, GPQA, Terminal-Bench, LiveCodeBench em PT e EN, média e desvio); fidelidade (KL/top-1 vs BF16); eficiência (tokens de pensamento, tok/s no PC real); português (IFEval PT, vazamento de idioma 0 % CJK/Han); decisão (BFCL, ToolRet, API-Bank). Para bater o candidato prioritário: mais dados próprios via GhostCLI (incluindo português), mais professores, mais tensores treinados (não só três), roteadores treinados em segunda fase e avaliação publicada com harness, temperatura e número de tarefas declarados.

**8. Onde discordo do dossiê.** (a) O dossiê dá 56,8 B totais como certo por causa da Engram; não dá para afirmar sem o config.json do checkpoint. O orçamento de memória deve vir do arquivo real. (b) Trata Swift como “melhor documentado”, mas é auto-relatado: ponto de partida, não verdade. (c) Diz que o candidato prioritário entra no top-5 da bancada sem benchmarks: especulação. Não prometemos posição sem medir. (d) Números do Google/LiteRT são ponto de partida, não promessa; no PC do usuário são irrelevantes até medir.

**9. Motor que se confere sozinho (F81/F68).** 81.1 primeiro (gabarito do Qwen4 em Rust, segunda referência ao lado do loopy); depois 81.2 e 81.3 (alarmes); depois 81.4 e 81.8 junto com o motor (reforçam 68.5, 68.10 e 68.4); por fim 81.7, 81.5 e 81.6, cada um só se a medição no PC mostrar ganho (reforçam 68.8, 68.8 e 68.3).

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 14151 / saída 10260 tokens


---
Revisao (claude-fable-5.2):
VEREDITO: OK
- Item 3: "GSM8K ≥ 88" e "MMLU-Pro ≥ 84,5" são metas inventadas (não estão no material; o material só dá GSM8K 87,87/89,08 e MMLU 83,73 do Qwen3.6, e MMLU-Pro 84,91→84,48 do Swift). Não mudam a conclusão, mas deveriam ser marcadas como metas, não como números do dossiê.
- Item 3: "≥ 3 tok/s com pesos residentes" é uma meta, não medição; o material só dá teto de ~2–4 tok/s (NVMe) / ~6–12 tok/s (RAM). Correção: apresentar como meta, não como dado.
- Item 6(D): "8–20 tok/s" é extrapolação sem fonte no material (que só dá 68–241 tok/s em H100/B200/M5). Aceitável como estimativa, mas não está sustentada.
- Item 6(A): "1–2 tok/s" e (B) "2–4 tok/s" são estimativas plausíveis, mas não aparecem no material; o material só dá tetos para o PC do usuário.
- Item 2: "QUASAR-QAT (repositório google-ai-edge/litert)" é impreciso: o material separa o código QUASAR-QAT (Apache-2.0) do LiteRT do Google; o QUASAR é artigo 2608.13966, não necessariamente do repo litert. Não muda a conclusão.
- Item 7: "Nemotron (opcional)" — o material não menciona Nemotron como professor; é adição razoável, mas não está no dossiê.
- Item 8(c): "top-5 da bancada" é decisão do usuário (19/12), não especulação do dossiê; a discordância é fraca, mas não errada.
- Item 9: ordem 81.7/81.5/81.6 está correta conforme o relatório, mas o texto diz "reforçam 68.8, 68.8 e 68.3" — 81.7 reforça 68.8 (leitura longa), 81.5 reforça 68.8 (rascunho), 81.6 reforça 68.3. Correto, só repetição.
- Item 1: "cabeça MTP de 1 camada" e "30 recorrentes + 10 esparsas" estão corretos; "tabela Engram ~20 B na camada 2" correto.
- Item 4: risco principal (Engram ~10 GB a 4 bits, sem medição no PC) está bem sustentado.- Item 5: critérios 81.2 (32 palavras, 8ª palavra, >7%, >256 MB) e 81.3 estão fiéis ao relatório.
- Item 6(C): política de bits (8 bits roteador/atenção/compartilhado/embeddings, 4 bits especialistas) e folga 512 MB estão corretos.
- Item 7: papéis de Opus/Fable/Sonnet/GPT-6 Astra estão fiéis ao pedido; metas KL ≤ 0,08 / top-1 ≥ 93,5% (Geode q4i), Terminal-Bench ≥ 77% e −48% tokens (Swift), BFCL ≥ 98,5 (Clef) estão corretos.
- Item 8(a): discordância sobre 56,8 B vs 35 B está correta e bem fundamentada (config.json).

— claude-fable-5.2 via GhostCLI · entrada 14920 / saída 779 tokens
