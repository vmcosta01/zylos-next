<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- O material não sustenta a conta de bytes: 56,8 B totais menos ~20,5 B da tabela = ~36,3 B, mas a resposta afirma ~18 GB a 4 bits e ~21–22 GB com partes em 8 bits, sem mostrar a conta; o anexo diz ~10 GB a 4 bits para a tabela, e a soma final de ~32 GB depende de estimativas não explicitadas.
- A respostaafirma que a receita do dossiê "não fecha" na faixa C, mas o material não dá o tamanho final do modelo sem Engram nem a política de bits completa para concluir isso; é inferência apresentada como fato.
- A resposta diz que 81.4 e 81.6 vêm "antes da nuvem", mas o relatório sugere ordem 81.1, depois 81.2/81.3, depois 81.4/81.8, e 81.7/81.5/81.6 só se medição mostrar ganho; a resposta inverte a ordem sem justificar com o material.
- A resposta afirma que a poda é "irreversível" e deve vir por último, mas o material não diz isso; HOPE e REAP são apresentados como técnicas de poda, não como etapa final obrigatória.- A resposta afirma que o candidato banyohavlusu23 é forte "por segurança, não por qualidade", mas o material só diz que ele é o único com roteadores congelados e Engram separada e que não tem benchmarks; qualidade não foi medida.
- A resposta propõe ganhar "0,5 a 1,5 ponto" na suíte, mas nenhum número do material sustenta essa faixa; é palpite apresentado como alvo.
- A resposta afirma que o truque do output.weight Q2_K exige "saída byte-idêntica em temp 0 no nosso MTP", mas o material atribui byte-idêntico ao decode de código do Swift-Qwen4, não ao MTP.
- A resposta afirma que a faixa A usa "miniatura destilada de 1–2 B", mas o material não menciona miniatura de 1–2 B para a faixa A; é proposta nova apresentada como se derivada do dossiê.
- A resposta afirma que a faixa B usa "4–5 bits nos especialistas", mas o material não define 4–5 bits para a faixa B; a política citada é 4 bits ou menos nos especialistas.- A resposta afirma que o juiz primário é "executável" e LLM só para PT/estilo, mas o material não estabelece essa regra; é decisão nova, não fato do dossiê.
- A resposta afirma que "quem gera não julga o próprio tipo de saída", mas o material não contém essa regra; é proposta, não conclusão do material.

— claude-opus-5-6 via GhostCLI · entrada 9962 / saída 595 tokens

--- PROPOSTA ---
# Edição de pesos — minha proposta independente

## 0. Onde discordo do dossiê

1. **Não existe orçamento de bytes no plano.** O dossiê diz 56,8 B totais; o anexo diz "35 B no total". As duas fontes discordam e ninguém fez a conta. Com 56,8 B: ~36 B fora da tabela Engram → ~18 GB a 4 bits, ~21–22 GB subindo roteador/atenção/compartilhado/embeddings a 8 bits, + ~10 GB da tabela no SSD ≈ **32 GB**. O PC tem 23,7 GB + 6 GB ≈ 29,7 GB, e a placa já deu tela azul. **A receita do dossiê, sem poda, não fecha na faixa C.**
2. **81.4 e 81.6 não são acessório, são viabilidade.** O dossiê os trata como reforços da F81. Errado: sem planejador de colocação e busca de bits por parte, a Etapa A queima o orçamento de nuvem num modelo que não roda no alvo. Eles vêm **antes** da nuvem.
3. **Poda fora de ordem.** Aceito que REAP vença a fusão (edição direta e mensurável vs. heurística), mas discordo de podar cedo: poda é irreversível, e destilar depois é destilar num aluno aleijado. Poda é o **último** passo, só em especialistas frios, com portão.
4. **Abliteration: tirar do plano, não só "não copiar".** É edição de comportamento, não de conhecimento; o 81.2 a reprovaria. Para um sistema de quem não programa, o custo é pior que o ganho.
5. **Etiqueta [MEDIDO] está frouxa.** HOPE, Avalon, GEMQ e Darwin são números de outros modelos/hardware. Proponho `[NOS]` só para o que rodou no i5-13420H; o resto, `[FORA]`. Sem isso, a regra "só conta se o PC confirmar" morre no papel.
6. **"Melhor que todas as variantes publicadas" não é meta mensurável.** A mensurável é: mesmo tamanho, nota igual ou maior; mesma nota, arquivo menor — contra lista nomeada.

## 1. O que fazer (ordem)

0. **81.1 gabarito em Rust** — segunda referência, ao lado do loopy, cobrindo MoE e a fórmula da tabela; tolerância 0,001, apontando a primeira camada divergente. Nenhuma edição de peso antes disso.
1. **81.2 + 81.3** (alarme de 32 palavras, conversa limpa) e **81.4 + 81.8** (colocação, arquivo à prova de queda).
2. **81.6 busca de bits por parte** → define o orçamento real da faixa C.
3. **Etapa A (QUASAR estendido a MoE):** professor 16 bits, aluno 4 bits, grupos de 128, rotação Hadamard antes de comprimir. Cobrir especialistas e roteador, que o código deles não cobre.
4. **Etapas B+C (SDS+AES)**, com **SoloSpec** ligando/desligando LoRA por passada — é assim que comparamos nossa variante com o candidato sobre a mesma base, sem reescrever o arquivo.
5. **MTP** como primeiro rascunhador, mas **só entra se o tok/s no PC subir**: o dossiê cita 83% de aceitação e nosso dado já mostrou 86% de aceitação com o modelo mais lento. Regra 81.5 decide.
6. **Etapa D (SelfForge)** por último, com portões. Poda, se vier, depois.

## 2. De quem copiar

- **google-ai-edge/litert (Apache-2.0):** gabarito, guard, `moe_placement.h`, `auto_quant`, cache persistente. Copiar citando origem.
- **QUASAR-QAT (Apache-2.0):** Etapa A.
- **SDS (2608.07935), AES (2611.11901), REAP (2510.13999), AlphaEdit (2410.02355), GEMQ (2605.23078):** método, não código.
- **Swift-Qwen4 (ukisai)** e **SelfForge:** receita de merge e de laço com portões.
- **banyohavlusu23/… (Apache-2.0)** e dados **DSFFGFG456 (CC-BY-4.0):** base de comparação; CC-BY exige atribuição.
- Não copiar: Darwin (hype) e abliteration.

## 3. Número esperado e contra quem

Alvo primário: **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF**. Ele é forte por *segurança* (roteadores congelados, Engram separada), não por qualidade — e não tem bench. Nossa aposta: **ganhar de 0,5 a 1,5 ponto** na nossa suíte (código + PT + agente) com arquivo ≤10% maior, e **publicar** os números. Se a diferença cair dentro da banda de ruído do 81.2, é reprovado — não "empate".
Secundários: **Swift-Qwen4** (empatar o ganho em tarefa longa sem a queda de MMLU-Pro) e o truque do `output.weight` em Q2_K (exigir saída byte-idêntica em temp 0 no nosso MTP; velocidade só se o PC confirmar).

## 4. Risco principal

Não é a técnica: é **queimar o orçamento de nuvem num modelo que não cabe na faixa C**, por causa da contradição 35 B vs 56,8 B. Segundo risco: destilar em inglês e perder português — o corpus dourado PT é portão, não opcional.

## 5. Prova na bancada

Critério que **falha** se o trabalho estiver errado: (a) 81.1 aponta a primeira camada MoE divergente do professor; (b) 81.2 reprova a lista de 32 palavras ou divergência antes da 8ª palavra; (c) 81.3 reprova conversa limpa; (d) qualquer queda nas 240 tarefas de regressão; (e) divergência no bit-a-bit contra CPU. E o teste do teste: uma compressão exagerada posta de propósito **tem** que ser reprovada — se passar, o portão está errado, não o modelo.

## 6. Faixas de máquina

- **A (8 GB, sem placa):** miniatura destilada do nosso (1–2 B, mesmo vocabulário e mesma fórmula de tabela). É o modelo de decisão e o campo de teste do 81.1.
- **B (16 GB):** núcleo sem Engram, 4–5 bits nos especialistas, tabela no SSD com cache pequeno. Valida a receita barato antes da C.
- **C (24 GB + 6 GB, PC do usuário):** o alvo. Exige 81.4, Engram no SSD e quase certamente poda ou <4 bits nos especialistas frios. Placa por um processo só, com trava.
- **D (32–64 GB + 12–24 GB):** modelo inteiro na memória, contexto longo. Aqui medimos o **teto** de qualidade, sem amarração — a referência de quanto o modelo vale.

## 7. Professores e prova de estado da arte

- **GPT-6 Astra:** gera traços com resultado **verificável** (testes que passam/falham), não só texto.
- **Opus / Fable:** geram e **julgam cegos**; auditam licença, tamanho e números.
- **Sonnet:** planejador de portabilidade e de bytes (81.4/81.6).
- **Regra minha:** quem gera não julga o próprio tipo de saída; o juiz primário é executável, LLM só para PT e estilo. E antes de destilar, os professores passam por uma avaliação cega pequena — o dossiê admite que nenhum foi medido.

Prova final: paridade 81.1 + KL/PPL vs professor em 10.518 tokens + % de pesos bit-idênticos + portões 60/240 + corpus PT + tok/s e GB **no PC do usuário**, cada número com hardware identificado.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 9187 / saída 9167 tokens
