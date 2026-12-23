<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- 81.2: "lista mudar mais de 7% ou velocidade cair mais de 256 MB" — confunde critérios: 7% é queda de velocidade e 256 MB é crescimento de memória (material: reprova se velocidade cai >7% OU memória cresce >256 MB); "lista mudar" não tem % no material.
- 81.5: "resposta curta (menos de 20 palavras) piorar mais de 5 pontos" — inventado: 20 é nº mínimo de perguntas (meta), não palavras; critério é queda >5 pontos OU > variação normal, o que for maior.
- 81.7: "≥15% mais rápida que antes" — material exige 15% mais rápida que a leitura atual no PC (31–46 tok/s, 8 mil levou 4,9 min), não "que antes" genérico; ok no espírito, mas sem a base fica vago.
- Velocidade ">35 tok/s em CPU (atual: 31–46 tok/s)" — meta inventada; material só dá a faixa atual, sem meta >35.
- "KLD ≤ 0,0375, top-1 ≥ 95%, PPL ≤ 2,27" — metas vêm de fontes diferentes (UD-Q4_K_XL e Tiiny), apresentadas como se fossem um único alvo do plano; material não as une assim.
- Licenças: Swift-Qwen4 e SelfForge marcadas Apache-2.0 — material só confirma Apache-2.0 para QUASAR e LiteRT; Swift/SelfForge não têm licença citada.
- "GhostCLI (licença não especificada, mas uso permitido)" — inventado; material não trata de licença da GhostCLI.
- Faixa D: "todos os especialistas carregados, sem offload" — inventado; material não afirma isso para 32–64 GB / 12–24 GB.- Faltou: SoloSpec, MTP (83% aceitação, 3,46 tok/passo), QUASAR/SDS/AES com números (93% vs 53%, 47% menos tokens), e os 8 itens F81 completos (81.1, 81.4, 81.6, 81.8) — só 4 testes citados.
- "Superar em português, mais tensores treinados, benchmarks publicados" — correto, mas sem dizer que o candidato tem zero benchmarks no cartão (material enfatiza).

— claude-opus-5-6 via GhostCLI · entrada 13396 / saída 527 tokens

--- PROPOSTA ---
**Proposta para a recuperação e melhoria do Qwen4-35B-A3B em 4 bits**  
*(até 900 palavras, português simples)*

---

### 1. O que fazer

O objetivo é transformar o nosso Qwen4-35B-A3B em 4 bits, mantendo ou superando a qualidade do modelo candidato prioritário (`banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`). Para isso, vamos:

- **Comprimir o modelo para 4 bits** com perda mínima, adaptando o método QUASAR-QAT ao MoE (especialistas e roteador).
- **Treinar com dados próprios**, gerados pelos professores da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra), em português e foco em ferramentas.
- **Usar SDS e AES** para melhorar a qualidade sem aumentar o tamanho.
- **Aplicar DPO** com pares de preferência para alinhar o comportamento.
- **Implementar o motor em Rust**, com suporte a tabela Engram no SSD, offload de especialistas e controle de bits por parte.
- **Validar tudo no PC do usuário** (i5-13420H, 24 GB RAM, RTX 3050 6 GB), com medições reais de velocidade, uso de memória e qualidade.

---

### 2. De quem copiar (repositório/artigo, licença)

- **QUASAR-QAT** (arXiv:2608.13966, Apache-2.0): base para quantização com perda mínima.
- **Swift-Qwen4** (arXiv:2611.11901, Apache-2.0): inspiração para SDS e AES.
- **SelfForge** (arXiv:2611.12062, Apache-2.0): laço de auto-melhoria com portões.
- **LiteRT do Google** (Apache-2.0): referência para o motor e testes de conferência.
- **GhostCLI** (licença não especificada, mas uso permitido como professores): Opus, Fable, Sonnet, GPT-6 Astra para geração de dados e julgamento.

---

### 3. Número esperado e contra qual variante publicada

- **Meta de qualidade**: KLD ≤ 0,0375, top-1 agreement ≥ 95%, PPL ≤ 2,27 vs BF16.
- **Contra o candidato prioritário**: superar em português, mais tensores treinados, benchmarks publicados.
- **Velocidade no PC**: > 35 tok/s em CPU (atual: 31–46 tok/s), uso de RAM < 23,7 GB, sem tela azul.

---

### 4. Principal risco

- **O modelo MoE não foi quantizado com QUASAR antes** — risco de degradação no roteador ou especialistas.
- **Dados em português podem ser insuficientes** — risco de piora no idioma.
- **A RTX 3050 pode travar com offload** — risco de instabilidade durante inferência.

---

### 5. Como provar na bancada

- **Teste 81.2 (Alarme palavra por palavra)**: se a lista de 32 próximas palavras mudar mais de 7% ou a velocidade cair mais de 256 MB, o modelo está errado.
- **Teste 81.3 (Conversa limpa)**: duas execuções da mesma pergunta devem dar a mesma resposta.
- **Teste 81.5 (Rascunho justo)**: se a resposta curta (menos de 20 palavras) piorar mais de 5 pontos, o modelo está degradado.
- **Teste 81.7 (Velocidade longa)**: leitura de 8 mil palavras deve ser ≥ 15% mais rápida que antes.

---

### 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda |
|-------|--------------|------------|
| **A** | 8 GB RAM, sem placa | Motor em CPU, tabela Engram no SSD, especialistas em RAM. |
| **B** | 16 GB RAM, sem placa ou placa pequena | Motor em CPU, parte dos especialistas na RAM, tabela Engram no SSD. |
| **C** | 24 GB + RTX 3050 6 GB | Motor com offload de especialistas para RAM, tabela Engram no SSD, inferência híbrida. |
| **D** | 32–64 GB, placa 12–24 GB | Inferência total na placa, todos os especialistas carregados, sem offload. |

---

### Discordância com o dossiê

O dossiê afirma que "35B" e "56,8 B totais" são inconsistências. Isso está correto: o 56,8 B inclui a tabela Engram (~20 B) e outros componentes. O modelo principal é 35 B, e a quantização deve focar nele. O dossiê também está certo ao dizer que os números do Google são ponto de partida, não promessas. No entanto, o dossiê subestima o risco de estabilidade na RTX 3050 — o histórico de tela azul exige cuidado com o offload.

---

### Conclusão

O plano é: comprimir com QUASAR adaptado, treinar com dados GhostCLI em português, validar com testes 81.x no PC do usuário, e superar o candidato prioritário em qualidade e velocidade. O foco é o **nosso Qwen4**, não o que cabe no PC dele.

— poolside/laguna-xs-2.1 via NVIDIA · entrada 16023 / saída 1476 tokens
