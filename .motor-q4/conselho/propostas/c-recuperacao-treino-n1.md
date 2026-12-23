<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- 56,8 B: o material só traz 35 B totais + ~20,5 B de Engram; 56,8 B não aparece em nenhum dos três documentos — número inventado.
- "Q4_K_M publicado (22,0 GB)" e "IQ4_XS (19,66 GB)": esses números vêm da resposta r-recuperacao-treino-0, não do material fornecido (qwen4-proprio e relatorio-litert nãoos trazem) — fonte trocada/inventada.
- "KLD ≤ 0,030 e top-1 ≥ 95%": o material não traz KLD 0,030 nem top-1 95% para o Qwen4; o 0,030/95% não tem origem no dossiê — meta inventada.
- "PPL ≤ 2,30 (BF16 = 2,25)": o 2,25/2,27 vem da resposta 0 (Tiiny), não do material; o qwen4-proprio não dá PPL do Qwen4 — número importado de outro modelo.
- "6–15 tok/s de decode, 30–60 tok/s de prefill": o material só dá 31–46 palavras/s de leitura (prefill) na CPU e 4,9 min para 8 mil; o decode 6–15 tok/s é inventado.
- "MTP pode dar 1,5–2×": o material dá 83% de aceitação e 3,46 tokens/passo (QUASAR), não 1,5–2× — multiplicador inventado.
- "zylos-mini (1,5–3 B)": nenhum modelo de 1,5–3 B aparece no material; faixa A inventada.- "MoE de 8–14 B em Q4" na faixa B: sem fonte no material.
- "corpo em 4 bits na RAM (~19,7–22 GB)": o 19,7–22 GB vem da resposta 0, não do material; o material só diz ~10 GB a 4 bits para a Engram.
- "placa recebe só atenção + especialista compartilhado + KV": o material não fixa esse recorte; é inferência apresentada como fato.
- Faltou: o custo estimado do QUASAR (8 GPUs H100, ~1 bi de tokens, 12–36 h, US$ 150–400) e o resultado SDS (93% vs 53%) e AES (74,1% → 75,2% com 47% menos texto) — números centrais do dossiê que a resposta não usa.

— claude-opus-5-6 via GhostCLI · entrada 13887 / saída 575 tokens

--- PROPOSTA ---
# Conselheiro independente — recuperação-treino

## 1. O que fazer (ordem)

1. **Gabarito primeiro (81.1).** Sem segunda referência em Rust não dá para saber se o defeito é do modelo ou do motor. Miniatura do Qwen4 com números sorteados, tolerância fixada **antes** de programar (0,001 nas contas de precisão normal), especialistas em teste separado.
2. **Bancada e alarmes (81.2, 81.3) antes de gastar na nuvem.**
3. **81.6 (busca automática de bits) ANTES da nuvem — discordo do dossiê, que a coloca por último.** Motivo: o próprio material diz que, em 4 bits, a vantagem do QUASAR sobre o método comum é pequena (41,0 vs 41,1). O ganho real não vem do método, vem da **alocação por parte** (roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4). 81.6 é o item que produz "nossa quantização melhor que as publicadas". Fazê-lo depois inverte a ordem causal: primeiro se descobre a receita, depois se treina.
4. **Etapa A (QUASAR estendido ao MoE)** com a receita que o 81.6 devolver; Hadamard antes de comprimir.
5. **Etapas B (SDS) e C (AES) juntas**, em LoRA, com corpus dourado em português como portão.
6. **SoloSpec:** adaptadores ligados/desligados por passada, para medir base e adaptado no mesmo arquivo.
7. **MTP** como primeiro rascunhador (83% de aceitação, 3,46 tokens/passo) — mas só depois de medir aceitação **a 4 bits**; quem liga ou desliga é o 81.5, pela velocidade.
8. **81.4 e 81.8 junto do motor:** planejador com folga (512 MB do Google como ponto de partida) e gravação atômica. Pela tela azul, a placa recebe só atenção + especialista compartilhado + KV; corpo de especialista nunca.
9. **81.7** só como otimização de *prefill*, medida separada do decode; se não der 15% no PC, cai.
10. **Etapa D (SelfForge)** por último, com portões; não copiar a base "sem travas" deles.

## 2. De quem copiar

- **google-ai-edge/litert (Apache-2.0):** só as referências de conferência (81.1), o guard (81.2) e o planejador de colocação (81.4). Citar origem.
- **QUASAR-QAT (Apache-2.0):** o código de compressão; a extensão para especialista e roteador é nossa.
- **llama.cpp (MIT):** formato GGUF e a ferramenta que abre e reescreve o arquivo (81.8).
- **Métodos:** LoRA (arXiv:2106.09685), DPO (arXiv:2305.18223), IA constitucional (arXiv:2212.08073); receitas 2608.13966 (QUASAR), 2608.07935 (SDS), 2611.11901 (AES).
- **banyohavlusu23 (Apache-2.0)** e o dataset DSFFGFG456 (CC-BY-4.0): linha de base, não teto.

## 3. Número esperado e contra qual variante

Alvo: **KLD ≤ 0,030 e top-1 ≥ 95% contra o BF16, em arquivo ≤ 20 GB com Engram no SSD** — isto é, KLD melhor que o Q4_K_M publicado (22,0 GB) e que o IQ4_XS (19,66 GB) em tamanho igual ou menor. PPL ≤ 2,30 (BF16 = 2,25) é meta realista; prometer 2,27 é promessa.

Contra o candidato prioritário: mesmo motor, mesma seed, 200 prompts em PT + 100 de ferramenta. Portão sugerido: **≥ 3 pp em PT dourado e ≥ 2 pp em uso de ferramenta**. Ele não publicou benchmark, então o portão é nosso — e publicado.

## 4. Principal risco

Não é a qualidade: é a **latência do Engram e da troca de especialistas**. Se a tabela de ~20 B no SSD dominar o tempo, qualquer ganho de nota fica invisível para o usuário. Risco secundário: o 81.6 virar busca sem juiz — ele só funciona com o 81.2 calibrado no *nosso* modelo.

## 5. Como provar na bancada (critérios que falhariam se o trabalho estivesse errado)

- Erro posto de propósito no gabarito tem que ser apontado **na camada certa** (81.1).
- Sobra de estado entre conversas tem que **reprovar** (81.3). Se passar com sobra, o teste é falso.
- **Canary:** treinar um LoRA que se sabe pior em PT. Se a bancada não reprovar, a bancada não vale.
- **Teste decisivo:** os quatro arquivos (BF16, Q4_K_M publicado, banyohavlusu23, o nosso) no mesmo motor, mesma seed, mesmo conjunto. Se o nosso não bater o KLD do Q4_K_M publicado em tamanho igual ou menor, fracassamos — e o que decide é esse número, não a impressão do texto.

## 6. Faixas de máquina

- **(A) 8 GB sem placa:** o Qwen4 não roda. Roda o *zylos-mini* (1,5–3 B) destilado do nosso com a mesma receita SDS+AES, o modelo de decisão e a ferramenta de arquivo. Serve para desenvolver o pipeline barato.
- **(B) 16 GB sem placa ou placa pequena:** MoE de 8–14 B em Q4 com nossos adaptadores. O Qwen4 só com podagem de especialistas e Engram desligado — leitura, não conversa.
- **(C) 24 GB + 6 GB (PC do usuário):** corpo em 4 bits na RAM (~19,7–22 GB), Engram no SSD com cache de linhas quentes, atenção + compartilhado + KV q8_0 na placa, amostragem na CPU, um processo só. Estimativa a medir: 6–15 tok/s de decode, 30–60 tok/s de prefill; MTP pode dar 1,5–2× se a aceitação segurar.
- **(D) 32–64 GB + 12–24 GB:** corpo inteiro na placa em 4–5 bits, Engram na RAM. É aqui que a qualidade se valida rápido; o PC do usuário só confirma.

## Professores (com uma correção ao dossiê)

**Opus:** traços de raciocínio e código, julga pares (DPO), revisa a constituição. **Fable:** traços de depuração, em PT. **Sonnet:** estilo, PT e "delivery" — **discordo** de fazê-la "professora de velocidade": AES só é justo com régua mecânica (compila, teste passa, mais curta entre as corretas); modelo de estilo julgando correção premia resposta fluida errada. **GPT-6 Astra:** juiz cego, sem ver os outros, para PT e para não sobreajustar a um só estilo.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 13604 / saída 6116 tokens
