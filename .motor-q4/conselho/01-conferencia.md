# Conferência independente do plano final

É a quinta e última conferência, feita por modelo diferente de quem escreveu. Todas deram CORRIGIR; os pontos ainda abertos estão no fim do plano. Nesta, os itens 2, 5, 9 e 14 e o SoloSpec (15) foram incluídos no plano depois, sem nova conferência.

---

# CONFERÊNCIA — PLANO FINAL contra as atas

## Verificação rápida dos números centrais

- **56,8 B − 20,5 B = 36,3 B** ✓ (corpo). 36,3 B × 4 bits ≈ 18,2 GB ✓; com partes em 8 bits, até ~22 GB ✓.
- **Tabela Engram:** 20,5 B × 4 bits ≈ 10,25 GB; o plano usa **11,52 GB** (IQ4_NL, com escalas) ✓ — bate com as atas.
- **RAM:** 5 + 2 + 16,7 = 23,7 GB ✓. Mas ver problema 1.
- **KLD 0,035:** menor que 0,0375 (UD-Q4_K_XL) ✓, menor que 0,0532 (UD-IQ4_XS) ✓, menor que 0,0554 (QUASAR Wiki) ✓; **maior** que 0,0345 (QUASAR Chat), 0,0315 (LookAtMyQuant) e 0,00746–0,01177 (Yanyun233) ✓ — o plano diz isso corretamente.- **Piso de ruído:** BF16 vs si mesmo KLD 0,0149, top-1 95,20% ✓ (atas de avaliação e pesos-quant).
- **MTP:** 83% de aceitação, 3,46 tokens/passo (QUASAR) ✓; 86% na CPU e mesmo assim mais lento ✓.
- **SDS:** 93% vs 53% ✓. **AES:** 74,1% → 75,2% com 47% menos texto ✓. **Swift:** 70,1% → ~77,1% com 48% menos tokens ✓. **SelfForge:** 189/240 vs 174/240, zero regressões ✓.
- **Candidato:** LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados CC-BY-4.0, sem benchmarks ✓.

---

## Problemas encontrados
### 1. ALTA — A conta de RAM da faixa (C) não fecha com o corpo de 22 GBO plano diz: corpo de 22 GB, mas só **16,7 GB** cabem em RAM. Ou seja, ~5,3 GB do corpo ficam no SSD — o plano admite isso ("~5,3 GB do corpo" no SSD). **Mas a Fase 5 (busca de bits) e a Fase 6 (compressão) tratam o corpo como se fosse um bloco único de 22 GB.** Se 5,3 GB ficam no SSD, o que é "corpo ≤ 22 GB"? É o tamanho em disco, não o residente. O plano mistura os dois conceitos e não diz qual é o critério de reprovação: se o arquivo tiver 22 GB mas só 16,7 GB residentes, o decode paga leitura de SSD em ~24% dos pesos — e o plano não estima esse custo nem o inclui no risco 2.

**Correção:** declarar explicitamente: "corpo ≤ 22 GB **em disco**; no máximo 16,7 GB residentes em RAM; o restante (~5,3 GB) é streaming do SSD, medido na Fase 3". E adicionar ao risco 2: "se o streaming de 5,3 GB do corpo for o gargalo, a saída é menos bits nos especialistas ou poda — já prevista, mas sem número".### 2. ALTA — Fase 5 (busca de bits) antes da nuvem, mas a base de comparação é um Q4_K_M que não é o nosso

O plano diz: "Base de comparação: um Q4_K_M já publicado, porque o nosso ainda não existe nesta fase." Isso é correto e honesto. **Mas a Fase 5 vem antes da Fase 6 (compressão na nuvem), e a Fase 6 usa a receita da Fase 5.** Se a busca de bits roda sobre um Q4_K_M publicado (que já tem imatrix, escalas e política própria), a receita encontrada pode não transferir para o nosso Qwen4 destilado. As atas (pesos-quant, derivados) dizem que a busca de bits é sobre **o nosso modelo**, não sobre um publicado.

**Correção:** Fase 5 roda sobre o **checkpoint BF16 original** (ou sobre um Q4_K_M gerado por nós a partir dele, com imatrix própria), não sobre um Q4_K_M de terceiros. Se não houver tempo, declarar que a receita é hipótese a confirmar na Fase 6.

### 3. ALTA — O plano não tem critério de reprovação para a Fase 4 (ablation da Engram)

A Fase 4 diz: "Se desligada ela não piorar nem a qualidade nem a velocidade, as fases seguintes usam a versão sem ela." **Mas não há número:** quanto de piora conta como "piorar"? 1 ponto de GPQA? 5% de KLD? 10% de velocidade? Sem isso, a decisão é subjetiva.

**Correção:** definir: "desligada reprova se KLD subir > 0,005 vs ligada, ou GPQA cair > 1 ponto, ou velocidade cair > 10%". E medir os três.

### 4. MÉDIA — O plano diz "roteador congelado em 8 bits" mas não diz o que acontece com os 256 especialistas na primeira rodada

A Fase 6 diz "roteador congelado em 8 bits na primeira rodada; destravar depois, só se a 81.6 mostrar ganho". **Mas a 81.6 é a Fase 5, que já passou.** A ordem está invertida: a Fase 5 decide os bits, a Fase 6 congela o roteador. Se a 81.6 já decidiu, por que a Fase 6 congela? E se a 81.6 não decidiu o roteador, a Fase 6 congela sem critério.

**Correção:** Fase 5 decide os bits de **todos** os tensores, incluindo o roteador. Fase 6 congela o roteador **só se** a 81.6 indicar 8 bits e baixa sensibilidade. Se a 81.6 indicar que o roteador precisa de treino, a Fase 6 destrava.### 5. MÉDIA — O plano não menciona o rollback do estado recorrente das 30 camadas GatedDeltaNet
A ata-rascunho e a ata-kernels destacam que o problema difícil do rascunho MTP é o **rollback do estado recorrente** (snapshot das 30 camadas), não a escolha do rascunhador. O plano menciona "estado das 30 camadas recorrentes salvo e restaurável" no resumo, mas **não tem teste nem critério** para isso na Fase 8.

**Correção:** adicionar à Fase 8 um teste: "rascunho rejeitado → estado recorrente restaurado → próxima resposta idêntica à sem rascunho". Se falhar, o rascunho está desligado até corrigir.

### 6. MÉDIA — O plano não tem critério de reprovação para a Fase 7 (SDS + AES)

A Fase 7 diz "Teste por professor: tirar os dados de um professor tem de piorar a parte que ele ensina; se não piorar, ele sai." **Mas não diz quanto de piora conta.** E não diz o que acontece se o SDS piorar o português (risco 4) — o corpus dourado é portão, mas sem número.

**Correção:** definir: "tirar o professor X piora a métrica dele em ≥ 1 ponto (ou ≥ 1 desvio padrão); se não, ele sai". E: "corpus dourado PT reprova se PPL subir > 2% vs base".

### 7. MÉDIA — O plano não tem critério de reprovação para a Fase 9 (laço noturno / LoopRes)

A Fase 9 diz: "Teste decisivo: mesmos pesos, dados e semente, laço ligado e desligado, 20 ou mais prompts por tarefa; sem ganho acima da variação normal, sai do plano." **Mas não diz o que é "ganho"** — em que métrica? GPQA? Terminal-Bench? E não diz o que acontece com os 60 + 240 portões se o laço falhar.

**Correção:** definir: "ganho = ≥ 1 ponto em GPQA ou ≥ 2 pontos em Terminal-Bench, com IC 95% não cruzando zero". E: "se o laço falhar, o modelo final é o da Fase 7, não o da Fase 9".

### 8. MÉDIA — O plano não menciona a licença de SDS e AES
As atas dizem que SDS (2608.07935) e AES (2611.11901) têm licença **não confirmada** — algumas atas dizem Apache-2.0, outras dizem "conferir antes de copiar". O plano diz "reimplementar pela descrição dos artigos, sem copiar código, porque a licença não está confirmada" — **correto**, mas não diz **quando** confirmar. Se a licença for incompatível, a reimplementação já está feita, mas o plano não tem passo de verificação.
**Correção:** adicionar à Fase 7: "antes de reimplementar, confirmar a licença dos dois artigos; se Apache-2.0, pode copiar; se não, reimplementar".

### 9. MÉDIA — O plano não menciona o `ple_conv1d` / `ssm_beta` / `ssm_alpha` em BF16
A ata-atencao-engram e a ata-pesos-quant dizem que `ple_conv1d` e `ssm_beta`/`ssm_alpha` devem ficar em BF16 (ou ser decididos pela 81.6). O plano menciona "precisão mista por tensor" mas **não lista esses tensores**. Se a 81.6 não os incluir, eles podem ir para 4 bits e quebrar o modelo.

**Correção:** adicionar à Fase 5: "a busca de bits inclui explicitamente `ple_conv1d`, `ssm_beta` e `ssm_alpha` como candidatos a 8 bits ou BF16".
### 10. BAIXA — O plano diz "corpo ≤ 22 GB" mas a ata-pesos-quant diz que o Q4_K_M publicado tem 23,66 GB sem a tabela

O plano usa 22 GB como teto, mas a referência Q4_K_M tem 23,66 GB. Se o nosso for 22 GB, ele é **menor** que o publicado — o que é bom, mas o plano não diz se isso é meta ou se é consequência da política de bits. E a ata-pesos-quant diz que 22 GB só fecha se a PLE sair do arquivo — o plano já separa a PLE, então ok. Mas o plano não diz se o teto de 22 GB é **em disco** ou **residente**.
**Correção:** declarar "corpo ≤ 22 GB **em disco** (sem a tabela Engram)".
### 11. BAIXA — O plano não menciona o `maddubs` vs `dpbusd` na Fase 3

O plano diz na Fase 3: "O caminho da CPU usa `maddubs` (AVX2), não `dpbusd` (AVX-512 VNNI, que o i5-13420H não tem)." ✓ Correto. Mas não diz **quando** isso é testado. Se o kernel for escrito com `dpbusd` por engano, o motor não roda.

**Correção:** adicionar à Fase 3 um teste: "compilar com AVX2 e rodar no i5-13420H; se falhar com erro de instrução, reprova".

### 12. BAIXA — O plano não menciona o `flash-linear-attention` (SM86)

A ata-atencao-engram e a ata-kernels dizem que `flash-linear-attention` exige SM90+ e não roda na RTX 3050 (SM86). O plano não menciona isso. Se alguém tentar usar, vai falhar.

**Correção:** adicionar à Fase 3: "sem `flash-linear-attention` (SM90+); a RTX 3050 é SM86".
### 13. BAIXA — O plano não tem critério de reprovação para a Fase 0 (fechar a conta)

A Fase 0 diz: "Entrega: orçamento de memória fechado em papel, sem palpite". **Mas não diz o que acontece se a conta não fechar** — se o corpo for 24 GB em vez de 22 GB, o plano muda? E não diz quem aprova.

**Correção:** adicionar: "se o corpo for > 22 GB, a Fase 5 (busca de bits) deve encontrar uma receita ≤ 22 GB ou a Fase 4 (ablation) deve desligar a Engram".
### 14. BAIXA — O plano não menciona o `imatrix` como obrigatórioA ata-pesos-quant diz: "o imatrix é obrigatório, não opcional" (KL 0,0282 com imatrix vs 0,1252 sem). O plano não menciona imatrix. Se a Fase 6 não usar imatrix, o KLD pode ser 4× pior.

**Correção:** adicionar à Fase 6: "imatrix obrigatória, gerada no nosso corpus (inglês + português)".

### 15. BAIXA — O plano não menciona o `SoloSpec` (adaptadores LoRA por passada)
O plano menciona "Ligar e desligar adaptadores LoRA por passada (SoloSpec, adaptadores do 68.12)" no resumo, mas **não tem fase nem teste** para isso. A ata-recuperacao-treino menciona SoloSpec na faixa C. Se não for testado, pode não funcionar.

**Correção:** adicionar à Fase 7 ou 9: "teste de troca quente de LoRA: ligar/desligar adaptador por passada, sem recarregar o modelo; reprova se a resposta mudar sem o adaptador".

---
## Veredito
**CORRIGIR**

O plano é sólido na estrutura (F81 → motor → ablação → bits → nuvem → ensino → rascunho → laço), respeita as faixas de máquina, a trava da placa, a folga de 512 MB, o `maddubs`, o KLD 0,035 com piso de ruído, e os professores separados por papel. Mas tem **3 problemas altos** (conta de RAM vs corpo, base da Fase 5, critério da Fase 4) e **6 problemas médios** (ordem roteador/81.6, rollback do estado recorrente, critérios das Fases 7 e 9, licença SDS/AES, tensores BF16) que precisam ser fechados antes de aprovar. Nenhum é fatal — todos são de especificação, não de arquitetura.

— claude-fable-5.2 via GhostCLI · entrada 64134 / saída 3255 tokens
