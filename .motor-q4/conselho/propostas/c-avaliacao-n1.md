<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-fable-5.2 (GhostCLI) - veredito: OK -->
# Avaliação — minha proposta

## 1. O que fazer

Ordem **invertida** em relação ao dossiê: medir antes de treinar.

1. **81.1 primeiro** — gabarito do Qwen4 em Rust, segunda referência ao lado do loopy. Sem gabarito, todo número depois é opinião.
2. **81.6 (busca automática de bits) antes de pagar nuvem.** É a linha de base barata: se a política mista (roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4) já chega perto do BF16, o QAT do QUASAR talvez não seja necessário.
3. Só então Etapas A→D (QUASAR → SDS → AES → SelfForge), cada uma com portão próprio.
4. **Três eixos separados, nunca um número só:** fidelidade (KLD/top-1 vs BF16), capacidade (benchmarks + corpus PT dourado 68.1), velocidade real no PC (TTFT/prefill, decode, pico de RAM/VRAM).
5. **Fatia selada aberta uma vez**; ganho exigido cresce com o número de tentativas.

**SoloSpec** é o que torna isso possível: ligar/desligar adaptador por passada permite rodar BF16, 4-bit e LoRA no mesmo binário — comparação pareada, não entre builds diferentes.

## 2. De quem copiar

- **llama.cpp (MIT)** — harness de KLD/PPL e formato GGUF.
- **lm-evaluation-harness (MIT)** — benchmarks downstream.
- **QUASAR-QAT (Apache-2.0)** — código de compressão; falta lá especialista e roteador.
- **LiteRT (Apache-2.0)** — itens 81.1 a 81.8, citando a origem.
- Artigos 2608.13966 (QUASAR), 2608.07935 (SDS), 2611.11901 (AES).
- **Candidato Fable-5 (Apache-2.0)** entra como base de comparação; os traços **CC-BY-4.0** exigem atribuição, registrada no cartão do nosso modelo.

## 3. Número esperado e contra quem

Alvo: **KLD ≤ 1,5× o piso de ruído medido pelo nosso próprio harness** (não um número absoluto), top-1 ≥ piso, PPL ≤ 1,02× do BF16 no mesmo corpus, e capacidade ≥ candidato Fable-5 em código **e** acima do base em PT.

Contra quem: **Yanyun233 Q4-Mixed (PLE-Q8)** é o teto de fidelidade (KLD 0,0075–0,0118); **QUASAR-QAT Q4_K_M** é o teto de equilíbrio (top-1 94,76%); **Fable-5** é o teto de capacidade — e não tem número nenhum, então nós publicamos os dele.

**Discordo do dossiê.** r-avaliacao-0 propõe KLD ≤ 0,01 e r-avaliacao-1 propõe "< 0,01", mas o próprio dossiê cita piso de ruído de **0,0149** (BF16 vs BF16). Meta abaixo do ruído é meta impossível de provar. Corrijo: meta relativa ao ruído do nosso harness, com McNemar pareado.

## 4. Principal risco

**A bancada chamar ruído de estado da arte.** Três causas: (a) metas abaixo do piso; (b) a tabela Engram (~10 GB a 4 bits) vinda do SSD com 23,7 GB de RAM — paging e térmica do laptop tornam tok/s irrepetível; (c) comparar com modelos de outra base.

**Discordo de r-avaliacao-1** por misturar BigBang-v1, DaisyRose-27B, d3 e DFlash como "estado da arte". São outros modelos, outra arquitetura, outra placa. Nosso Qwen4 não "vence" o DaisyRose; só vale comparação **na mesma base**. Esses números viram referência de método, não de ranking.

Segundo risco: KLD baixo não significa modelo melhor. Destilar pode dar fidelidade alta e PT pior.

## 5. Como provar na bancada

Critérios que **falham se o trabalho estiver errado**:

- **81.1:** erro posto de propósito numa camada tem que ser apontado naquela camada, com tolerância 1e-3 declarada antes de programar. Se não localizar, tudo depois é nulo.
- **81.2:** compressão exagerada de propósito tem que ser reprovada; duas execuções da mesma versão, sem aviso.
- **81.3:** segunda pergunta na mesma conversa tem que sair igual.
- **81.8:** cortar a gravação em ≥10 pontos, inclusive na troca atômica; arquivo sempre utilizável.
- **Falsificador principal:** mesmo lote de 512 prompts, BF16 vs nosso 4-bit, **McNemar pareado**. Se vencermos em KLD e perdermos no corpus PT selado ou em código, **não é estado da arte — é só compressão melhor**. Publicamos isso mesmo se der ruim.
- **Velocidade:** 3 execuções a frio, mediana; ≥15% de prefill no PC real ou o 81.7 morre. Os números de 3090/4090/5090 de r-avaliacao-0 são irrelevantes para a decisão — corto da seção "melhor".

## 6. Faixas de máquina

- **A (8 GB, sem placa):** o Qwen4 não cabe. Roda o **harness** (81.1 em miniatura com pesos sorteados, 81.2, 81.3, 81.8) e um denso ≤4B em 4 bits para o modelo de decisão e o rascunho.
- **B (16 GB, sem/placa pequena):** denso 7–9B em 4 bits; Engram fora. Harness, ferramenta de arquivo e LoRA.
- **C (24 GB + 6 GB — o PC dele):** alvo. ~28 GB de pesos em 4 bits ⇒ streaming do NVMe obrigatório; Engram no SSD com cache LRU; KV q8_0; **81.4** decide o que vai à placa com folga de 512 MB e um processo por vez (trava); MTP como primeiro rascunhador, mas **81.5** manda — se a queda não passar de 5 pontos nem da variação normal, e o tok/s não subir, fica desligado.
- **D (32–64 GB, 12–24 GB):** tudo em RAM/VRAM; BF16 de referência local; QAT e benchmarks em lote.

## Professores (GhostCLI)

| Modelo | Papel | Prova |
|---|---|---|
| Opus 5.5 | gera traços de decisão/roteamento; revisa | AUROC/recall no corte (CLINC150+OOS) |
| Fable 5.2 | gera e julga código; **juiz fixo** | HumanEval+, BFCL, KLD |
| Sonnet 5.5 | gera PT; julga fluência | PPL em PT, vazamento de idioma |
| GPT-6 Astra | raciocínio longo | GSM8K/GPQA, tokens por tarefa (AES) |

Juiz ≠ gerador. Cada um entra numa etapa: QUASAR comprime, SDS ensina (Opus/Sonnet), AES encurta (Astra), SelfForge promove só com portão.

**Como ficamos acima do Fable-5:** vários professores (não um), eixo PT, mais tensores treinados que atenção+GDN+compartilhado, Engram integrada com custo medido, e publicação dos números que ele não tem.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 14113 / saída 6292 tokens


---
Revisao (claude-fable-5.2):
VEREDITO: OK
- "Piso de ruído 0,0149 / top-1 95,20%" (scronkfinkle) e "KLD ≤ 1,5× o piso" são coerentes com o material; a crítica a metas < 0,01 está correta.
- "56,8 B × ~4 bits ≈ 28 GB" e "Engram ~10 GB a 4 bits" batem com o material (20,5 B × 4 bits ≈ 10 GB).
- "81.4 folga de 512 MB" e "81.5 queda > 5 pontos ou variaçãonormal" conferem com o relatório LiteRT.
- "81.7 ≥ 15% mais rápido" e "81.8 ≥ 10 pontos de corte" conferem com o relatório.
- "Candidato Fable-5: LoRA rank 32, 1 época, atenção + GDN + compartilhado, roteadores congelados, KV q8_0, sem benchmarks" confere com o adendo.- "Yanyun233 KLD 0,0075–0,0118" e "QUASAR top-1 94,76%" conferem com r-avaliacao-0.
- "SoloSpec = ligar/desligar adaptador por passada" é a definição do material; "MTP como primeiro rascunhador" também.
- Faixas A–D cobrem as quatro exigidas, com o PC do usuário (C) como alvo e streaming do NVMe obrigatório.
- Professores GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) têm papéis e métricas plausíveis; juiz ≠ gerador respeitado.
- Faltou mencionar explicitamente o decompilador de programas e a ferramenta que abre/re-escreve o arquivo do modelo, mas o 81.8 e a menção à ferramenta de arquivo cobrem parcialmente; não muda a conclusão.

— claude-fable-5.2 via GhostCLI · entrada 14883 / saída 415 tokens
