<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- Faixa A (8 GB RAM): Q4_K_M não cabe — modelo ~20 GB + Engram ~10 GB; nem Q4_K_M nem MTP cabem em 8 GB.
- Faixa B (16 GB): também não cabe Q4_K_M completo com Engram; MTP (2,01 GB) e Engram no SSD não resolvem a RAM do alvo.
- Faixa D: "todo o modelo na GPU" com 12-24 GB é impossível — modelo ~20 GB +Engram ~10 GB > 24 GB.
- Aceitação ≥0,80 em prosa / ≥0,85 em código: inventado — material dá 26-36% em prosa e 0,80-0,84 em GPU, sem limiar por idioma.
- GPQA ≥81,8% como meta do nosso modelo: é o empate do Q4_K_M do QUASAR com o original, não garantia de destilação própria.
- "Superar o Fable-5-Coding-Distilled em velocidade": sem benchmarks no cartão dele, não há base para comparação de velocidade.
- Licença única Apache 2.0 para todos: ignora CC-BY-4.0 dos dados DSFFGFG456 e licenças dos outros repos.
- Faltou: SoloSpec, QUASAR, SDS e AES como requisitos obrigatórios do adendo; plano cita só QUASAR/SDS/AES/SelfForge sem SoloSpec.
- Faltou: 81.5 regra de 20 medições / queda >5 pontos ou >desvio padrão; 81.6 busca automática por tensor; 81.7 meta 15% em 8 mil palavras.
- Faltou: candidato treinado só em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, LoRA BF16 rank 32, 1 época — plano não diz como fazer melhor que ele nesses pontos.
- Faltou: 81.2 limites exatos (top-32, 8 palavras, >7%, >256 MB) e 81.4 folga de 512 MB / 10% de erro.
- Faltou: ordem 81.1 → 81.2/81.3 → 81.4/81.8 → 81.7/81.5/81.6 e que Python só fora do sistema, motor em Rust.
- Faltou: risco de BSOD da 3050 já ocorrido e trava um processo por vez; plano só diz "pode travar".- Faltou: DFlash2/EAGLE números de referência (3,61×, 1.116,3 tok/s) e por que MTP n-max 2 é o melhor no PC real.
- Faltou: português como portão e que destilação pode piorar português se dados só em inglês.

— claude-opus-5-6 via GhostCLI · entrada 11326 / saída 619 tokens

--- PROPOSTA ---
**RASCUNHO: Plano para transformar o Qwen4-35B-A3B em 4 bits e o motor em Rust**

---

### 1. O que fazer

O objetivo é criar um **motor de inferência em Rust** para o **Qwen4-35B-A3B em 4 bits**, com **rascunho especulativo (MTP)**, **tabela Engram no SSD**, e **otimizações próprias**, rodando no PC do usuário (i5-13420H + RTX 3050 6 GB). O plano tem duas partes:

- **Motor (F81):** implementar o Qwen4 em Rust com as 8 etapas do relatório-litert-repo-2026-12-23.md (81.1 a 81.8), garantindo corretude, estabilidade e eficiência.
- **Modelo (Qwen4-proprio-2026-12-19.md):** aplicar QUASAR, SDS, AES e SelfForge para comprimir, ajustar e validar o modelo em 4 bits, usando os modelos da GhostCLI como professores/juízes.

O foco é **melhorar o Qwen4 próprio**, não só adaptar o existente.

---

### 2. De quem copiar

- **Repositório/artigo:**  
  - `google-ai-edge/litert` (Apache 2.0) – para referência de implementação e testes.  
  - `QUASAR-QAT` (Apache 2.0) – para compressão em 4 bits.  
  - `RadixArk/Qwen4-35B-A3B-Dflash2` – para inspiração em rascunho.  
  - `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` – candidato a superar.  
  - `Tencent/DSpine`, `incoai/Qwen3.8-27B-DFlash2`, `Atlas3D` – para técnicas de rascunho.

- **Licença:** Apache 2.0 (pode reaproveitar com atribuição).

---

### 3. Número esperado e comparação

- **Velocidade esperada:** ≥1,4× em CPU (i5-13420H) com MTP ativado.  
- **Aceitação (accept length):** ≥0,80 em prosa, ≥0,85 em código.  
- **Qualidade:** GPQA ≥81,8% (mesmo do Q4_K_M do QUASAR).  
- **Comparação com candidato:** superar o `Fable-5-Coding-Distilled` em velocidade, português e estabilidade.

---

### 4. Principal risco

- **Risco principal:** o modelo comprimido em 4 bits pode perder qualidade em português ou em tarefas complexas.  
- **Risco secundário:** o rascunho (MTP) pode causar instabilidade ou lentidão se mal implementado.  
- **Risco técnico:** a RTX 3050 pode travar ou causar BSOD se mal usada (já ocorreu).

---

### 5. Como provar na bancada

- **Critério de falha:** se o modelo:
  - Caí na velocidade >7% (81.2).
  - Perder aceitação <0,75 em prosa ou <0,80 em código.
  - Gerar respostas diferentes em conversas repetidas (81.3).
  - Travar ou causar BSOD.
  - Não passar em 60 tarefas + 240 de regressão (SelfForge).

---

### 6. Faixas de máquina

| Faixa | Configuração | O que roda |
|-------|--------------|------------|
| **A** | 8 GB RAM, sem placa | Qwen4-35B-A3B em Q4_K_M, sem MTP, sem Engram |
| **B** | 16 GB RAM, sem placa ou placa pequena | Qwen4-35B-A3B em Q4_K_M, com MTP, Engram no SSD |
| **C** | 24 GB + RTX 3050 6 GB | Qwen4-35B-A3B em Q4_K_M, com MTP, Engram no SSD, parte do modelo na GPU |
| **D** | 32-64 GB, placa 12-24 GB | Qwen4-35B-A3B em Q4_K_M, com MTP, Engram no SSD, todo o modelo na GPU |

---

### 7. Discordância com o dossiê

O dossiê foca em **o que cabe no PC do usuário**, mas o objetivo é **melhorar o Qwen4 próprio**. O candidato `Fable-5-Coding-Distilled` é bom, mas:

- **Não tem Engram** (a tabela é crucial para o motor).
- **Não tem benchmarks no cartão** (não sabemos se funciona na 3050).
- **Não foi treinado com os professores da GhostCLI** (Opus, Sonnet, GPT-6 Astra).

Portanto, o plano deve:

- Usar **GhostCLI** para gerar dados, distilar e julgar.
- Treinar o modelo com **SDS + AES + SelfForge**.
- Medir tudo no PC real, não em datacenter.

---

### 8. Como cada modelo da GhostCLI entra

| Modelo | Função |
|--------|--------|
| **Opus 5.6** | Juiz principal: avalia qualidade, português, regressão |
| **Fable 5.2** | Gerador de dados: cria prompts, traços, casos de teste |
| **Sonnet 5.5** | Revisora: revisa código, verifica consistência |
| **GPT-6 Astra** | Segundo juiz: avalia em domínios diferentes (código, matemática, agente) |

---

### 9. Medidas para provar estado da arte

- **Velocidade:** tok/s no PC (CPU + GPU).
- **Aceitação:** ≥0,80 em prosa, ≥0,85 em código.
- **Qualidade:** GPQA ≥81,8%, GSM8K/MATH-500 com accept length ≥4,5.
- **Português:** corpus dourado como portão.
- **Sem regressão:** 60 tarefas + 240 de regressão.
- **Estabilidade:** 81.3 e 81.8 passam sempre.

---

**Conclusão:** O plano é transformar o Qwen4-35B-A3B em 4 bits com motor próprio em Rust, usando GhostCLI como professores, e provar que é melhor que o candidato, rodando no PC do usuário.

— poolside/laguna-xs-2.1 via NVIDIA · entrada 12956 / saída 1701 tokens
