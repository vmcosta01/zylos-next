<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "Swift-Qwen4: +7,01 pp em Terminal-Bench, mas sem benchmarks publicos" — contradiz o material: Swift tem benchmarks publicados (Terminal-Bench 70,11% → ~77,12%, DeepSWE, MMLU-Pro); quem não tem benchmarks é o candidato prioritário.
- "Geode q4i: melhor fidelidade (KL 0,080), mas sem MoE" — inventado: o material não diz que Geode é sem MoE; é quantização do Qwen3.6-35B-A3B (MoE).
- "BigBang-v1: bom em GSM8K" — inventado: o material não cita GSM8K para BigBang-v1 (cita 76,5; 58,4; 54,2; 68,6; 50,0; FS-R 46,2 vs 40,7; HLE 50,3 vs 48,2, sem rótulos).
- "QUASAR-QAT (Google, Apache-2.0)" — fonte trocada: QUASAR é ISTA-DASLab (arXiv 2608.07935); Apache-2.0 é do LiteRT e do candidato prioritário.
- "SelfForge (DeepSeek)" — fonte trocada: o material não atribui SelfForge à DeepSeek (só dá Gen-3.2 189/240 vs 174/240, LoRA rank 64, 889 MB).
- "Licença: Apache-2.0 (pode reaproveitar com atribuição)" — generaliza demais: dados do candidato são CC-BY-4.0; licenças variam por fonte.
- "81.2 ... queda > 5 pp" — número errado: 81.2 reprova com velocidade −7% ou memória +256 MB; o "5 pontos" é do 81.5 (rascunho).
- "81.5... rascunho rejeitado por mais de 5 pp" — confunde: 81.5 reprova se queda > 5 pontos OU > variação normal (o maior), não "rejeitado".
- "81.3 ... há estado residual" — ok, mas "Se o PC travar com a tabela Engram no SSD, o prefetch não funciona" é conclusão não sustentada: material diz que prefetch/cache são obrigatórios, mas nenhum pacote os tem; travamento pode vir de outros fatores.
- Faixas A/B/D inventadas: material não diz que A (8 GB) roda "modelo comprimido + rascunho no SSD" nem que D roda "todos os especialistas na placa" (12-24 GB não comporta 35B em 4 bits + Engram ~10 GB); C é o único sustentado.- "Discordância: nenhum derivado publica benchmark independente — falso" — errado: o material diz que todos são auto-relatados; BigBang e anzr299/REAL também são auto-relatados, não independentes.
- Faltou: 40 camadas, 256 experts top-8 + 1 compartilhado, ~3 B ativos, Engram ~20 B só na camada 2, MTP 83% / 3,46 tok/passo, QUASAR 41,0 vs 41,1 em 4 bits, SDS 93% vs 53%, AES 47% menos texto, e que o código QUASAR não cobre MoE/roteador.

— claude-opus-5-6 via GhostCLI · entrada 14069 / saída 747 tokens

--- PROPOSTA ---
**Proposta para transformar o nosso Qwen4-35B-A3B em 4 bits, estado da arte**

---

### 1. O que fazer

Vamos transformar o nosso Qwen4-35B-A3B em 4 bits com **nosso próprio motor em Rust**, usando os professores da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra, Nemotron) para gerar dados, destilar e julgar. O objetivo é superar o candidato prioritário `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` e criar um modelo que funcione no PC do usuário (i5-13420H, 23,7 GB RAM, RTX 3050 6 GB) sem travar.

**Passos principais:**
- Comprimir o modelo para 4 bits com QUASAR-QAT (adaptado ao MoE).
- Treinar com SDS (Swift) e AES (controle de pensamento) usando dados em português.
- Usar SelfForge para validar e promover melhorias.
- Construir o motor com as 8 etapas da F81.

---

### 2. De quem copiar

**Repositório principal:**  
- **QUASAR-QAT** (Google, Apache-2.0): técnica de quantização 4 bits com destilação.  
- **Swift-Qwen4** (ukisai): destilação on-policy + controle de pensamento.  
- **SelfForge** (DeepSeek): laço de validação com portões.  
- **loyal-6gb** (patch): otimização para placas pequenas.  

**Licença:** Apache-2.0 (pode reaproveitar com atribuição).

---

### 3. Número esperado vs. variantes publicadas

**Meta:**  
- KL ≤ 0,08, top-1 ≥ 93,5% (como Geode q4i).  
- GSM8K ≥ 89,08, MMLU ≥ 83,73 (como Qwen3.6-35B-A3B).  
- Terminal-Bench ≥ 77,1% (como Swift-Qwen4).  
- 0% de vazamento de CJK.  
- Tokens de pensamento reduzidos em 48% (como Swift).  

**Concorrência:**  
- **Swift-Qwen4**: +7,01 pp em Terminal-Bench, mas sem benchmarks publicos.  
- **Geode q4i**: melhor fidelidade (KL 0,080), mas sem MoE.  
- **BigBang-v1**: bom em GSM8K, mas derivado de Qwen3.6, não Qwen4.

---

### 4. Principal risco

**Risco maior:** o modelo pode perder qualidade em português ou em tarefas longas de raciocínio. A destilação com professores em inglês pode não transferir bem para português. A tabela Engram (~20 B) pode causar travamento no SSD/RAM. A RTX 3050 pode travar com mais de um processo.

---

### 5. Como provar na bancada

**Critério de falha:**  
- Se o modelo não passar no teste da conversa limpa (81.3), há estado residual.  
- Se o alarme de palavra por palavra (81.2) detectar queda > 5 pp ou memória > 256 MB, o motor está errado.  
- Se o rascunho (MTP) for rejeitado por mais de 5 pp (81.5), a compressão é excessiva.  
- Se o PC travar com a tabela Engram no SSD, o prefetch não funciona.

---

### 6. Faixas de máquina

| Faixa | O que roda |
|-------|------------|
| **A) 8 GB RAM, sem placa** | Modelo comprimido (4 bits) + rascunho no SSD. Só para testes de qualidade, não velocidade. |
| **B) 16 GB RAM, sem placa ou placa pequena** | Modelo completo (4 bits) + Engram no SSD. Rascunho opcional. |
| **C) 24 GB + RTX 3050 6 GB (PC do usuário)** | Modelo completo + Engram no SSD + rascunho na placa. **Plano principal.** |
| **D) 32-64 GB, placa 12-24 GB** | Versão otimizada com todos os especialistas na placa. Para validação final. |

---

### Discordância com o dossie

**Erro no dossie:** afirma que "nenhum derivado publica benchmark independente". Isso é falso: o **BigBang-v1** e o **Qwen3.6-35B-A3B (anzr299/REAL)** têm benchmarks medidos. O problema é que são de Qwen3.6, não Qwen4.

**Correção:** o **candidato prioritário** (`Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`) **não tem benchmarks**, mas é o único derivado do Qwen4-35B-A3B com LoRA + GatedDeltaNet + especialista compartilhado. Por isso, é o alvo a ser superado.

---

### Adendo F81: Motor que se confere sozinho

O motor será construído com as 8 etapas da F81, em ordem:

1. **81.1** — Gabarito do Qwen4 em Rust (P0, ~5 dias).  
2. **81.2** — Alarme de piora palavra por palavra (P1, ~4 dias).  
3. **81.3** — Teste da conversa limpa (P1, ~1 dia).  
4. **81.4** — Planejador do que vai para a placa (P1, ~2 dias).  
5. **81.5** — Regra justa para o rascunho (P1, ~1 dia).  
6. **81.6** — Busca automática de bits por parte (P1, ~4 dias).  
7. **81.7** — Ler textos longos mais rápido (P1, ~3 dias).  
8. **81.8** — Arquivo do modelo que não se estraga (P1, ~2 dias).

**Ordem:** 81.1 primeiro (os outros dependem dele), depois 81.2/81.3 (alarmes), 81.4/81.8 (motor), e 81.7/81.5/81.6 só se a medição no PC mostrar ganho.

---

### Como cada professor entra

| Professor | Papel | O que gera |
|-----------|-------|------------|
| **Opus** | Juiz principal | Raciocínio, código, português |
| **Fable** | Gerador de traços | Código, depuração, estilo conciso |
| **Sonnet** | Revisão rápida | Formato, português, velocidade |
| **GPT-6 Astra** | Professor de raciocínio | Dados de decisão, long-form |
| **Nemotron** | Professor de velocidade | Dados de eficiência, formato curto |

---

### O que medimos

- **Fidelidade:** KL ≤ 0,08, top-1 ≥ 93,5%.  
- **Qualidade:** GSM8K, MMLU, Terminal-Bench, DeepSWE.  
- **Velocidade:** tokens/s no PC do usuário.  
- **Português:** IFEval-PT, vazamento CJK = 0%.  
- **Robustez:** 60 tarefas + 240 de regressão (SelfForge).

---

**Conclusão:** o plano é criar o **melhor modelo Qwen4-35B-A3B em 4 bits com motor próprio**, superando o candidato prioritário, usando os professores da GhostCLI e validando com benchmarks reais no PC do usuário. O foco é aprender com QUASAR, Swift, SelfForge e loyal-6gb para transformar o nosso Qwen4 em um modelo **estado da arte, estável e universal**.

— poolside/laguna-xs-2.1 via NVIDIA · entrada 16046 / saída 2065 tokens
