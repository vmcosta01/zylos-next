<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-fable-5.2 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-fable-5.2):
VEREDITO: ERRO_GRAVE
- "36,3 B fora da tabela" e "≈31 GB, que não cabe em 23,7 GB": inventado/errado — o material dá 35B totais, ~20,5B na tabela Engram e ~0,56 B/peso só como estimativa do autor; 35−20,5 = 14,5B, não 36,3B, e a conta de 20 GB + 11 GB não se sustenta. A conclusão "não cabe" é certa, mas o número que a sustenta está errado.
- "pass@1 ≥ 0,65 ... ≥ 0,75 com 2 reparos": inventado — nenhum número de pass@1 para o Qwen4 4 bits existe no material; o 0,6494 é do LLM4Decompile-9B-v2 e o 84,1% é do MCGD, não do nosso modelo.
- "≥ 5 pontos acima do candidato Fable-5": inventado — o material diz explicitamente que o candidato Fable-5 tem SEM benchmarks no cartão; não há base para comparar em pontos.
- "roteador congelado + 4 bits quebrando sintaxe exata": o roteador congelado é do candidato Fable-5 (LoRA), não do nosso plano; o material não liga roteador congelado a quebra de sintaxe.
- "81.5 decide a MTP medindo aceitação em C (provavelmente maior que em chat)": inventado — o material dá 83% de aceitação do MTP (QUASAR) e 86% na CPU, sem comparação C vs chat.
- "81.7 pesa mais aqui que no chat — 4,9 min até a primeira palavra em 8 mil mata a iteração de reparo": o 4,9 min é do LiteRT (81.7), não do decompilador; a resposta não distingue que é estimativa de outro modelo/placa.
- "gramática C elimina uma classe inteira de erro de sintaxe": sem fonte no material — é proposta do autor, apresentada como fato.
- "prefixo de KV compartilhado sem isso pass@8 vira pass@1": sem fonte no material.
- "LoRA por tarefa com troca quente (SoloSpec)": SoloSpec no material é "ligar/desligar adaptadores por passada", não troca quente por tarefa decompilar/conversar.
- "Ghidra (Apache-2.0)": o material não dá licença do Ghidra; só RetDec é citado como Apache-2.0 no pedido original.
- "Capstone (BSD)": licença não aparece no material.
- "NeverD é AGPL": correto no material, mas a resposta não cita que é WIP nem que o strict mode lança UnliftedInstruction.
- "rsleigh (19★)": correto, mas a resposta omite que é Rust + SLEIGH, sem JVM/Ghidra.
- "Decompile-Bench: só avaliação, nunca treino": o material diz eval com repos pós-2025; "nunca treino" é inferência do autor, não fato do material.
- "ranking com modelo de 0,5–1,5 B em 4 bits" na faixa (A): inventado — nenhum modelo de 0,5–1,5 B aparece no material para decompilação.
- "denso 7–8 B em 4 bits (~4,5 GB)" na faixa (B): inventado — o material não dá esse número nem esse modelo.
- "pass@8 local de verdade" na faixa (D): inventado — sem fonte.
- "81.8 vale também para o SQLite do grafo de chamadas": inventado — o material liga 81.8 ao arquivo do modelo (>20 GB), não ao SQLite.
- "Opus 5.5: traços de raciocínio longo + revisão de arquitetura": o material não atribui isso ao Opus; só diz que Opus 5.5 e Fable 5.2 geram pares binário→código.
- "Fable 5.2: revisa e aponta a primeira divergência": o material diz "revisa o código gerado, apontando a primeira camada que diverge (padrão 81.1)" — a resposta troca camada por divergência sem fonte.
- "Sonnet: volume barato": inventado — o material só diz que Sonnet julga candidatos por re-executabilidade.
- "GPT-6 Astra: juiz de fabricante diferente": inventado — o material só lista GPT-6 Astra entre professores/juízes, sem dizer fabricante.
- "cabeça MTP treinada (velocidade)": o material diz que a cabeça MTP já vem no modelo; "treinada" não é dito.
- "busca de bits por parte (81.6) usando o banco de decompilação como juiz": inventado — 81.6 usa o alarme do 81.2 como juiz, não um banco de decompilação.
- "avaliação publicada com condição stripped": o material não propõe isso; é proposta do autor.
- "corpus próprio de gabarito exato": o material fala de corpus dourado em português (68.1), não de corpus próprio de gabarito exato para decompilação.- "81.1 antes de tudo": correto, mas a resposta omite que 81.1 é P0 ~5 dias e que a miniatura não inclui especialistas.
- "81.2/81.3 como alarmes": correto, mas omite que 81.2 reprova se velocidade cair >7% ou memória crescer >256 MB.
- "81.4 e 81.8 junto do motor": correto, mas omite que 81.4 reserva folga de 512 MB e que 81.8 faz conferência de 4 KB no início/fim.
- "81.5 decide a MTP": o material diz que 81.5 é regra justa para o rascunho, não especificamente para MTP.- "81.7... 4,9 min até a primeira palavra em 8 mil": o material diz "conversa de 8 mil levou 4,9 minutos até a primeira palavra", não "8 mil palavras".
- "pass@100 = 93%": correto, mas a resposta não cita que é HumanEval-Decompile.- "pass@1 cai para 86,3%": correto, mas é ExeBench, não HumanEval.
- "token certo está no top-5 em 95,6%": correto, mas a resposta não cita que é Rethinking Neural Decompilation (2611.02788v1).- "Ghidra e RetDec como processos separados, só CPU": o material diz "processo isolado sem compartilhar memória/artefatos", não "só CPU".
- "lifting determinístico <20 ms, zero LLM": o material diz "leitura/parsing <20 ms + checagem estrutural com zero LLM" — a resposta atribui <20 ms ao lifting, não à leitura/parsing.
- "cache por SHA-256": correto, mas o material também cita retry em 429 e limite de 2 MB (dogbolt-mcp) que a resposta omite.
- "negative perplexity": correto, mas a resposta não cita que é o melhor seletor estático com 73,3% pass@1.
- "2 reparos": o material diz ">90% resolvem em ≤2 iterações" (MCGD), não "2 reparos".
- "probabilidade calibrada e bucket 'não sei'": correto, mas a resposta não cita que é regra de ouro do material.
- "compilamos o nosso próprio código (C/C++/Rust, Juliet, módulos do zylos)": o material não propõe isso; é invenção do autor.
- "sem alucinação de professor e sem problema de licença": inventado — o material não garante isso.
- "LLM4Decompile: copiar método e dados, não pesos": o material não diz isso; os checkpoints derivam de Yi/Llama, mas a resposta não cita.
- "Decompile-Bench: só avaliação, nunca treino": ver acima.
- "NeverD é AGPL: referência de comportamento, zero código no zylos": correto, mas omite que é WIP e C++20.
- "rsleigh: ideia boa (brief JSON, fatias semânticas), código sem garantia": o material diz "sem garantia" não aparece; diz "binário pronto para Windows x86-64, sem JVM/Ghidra".
- "pass@1 ≥ 0,65 no ExeBench/HumanEval-Decompile": o 0,6494 é média de re-executabilidade do 9B-v2, não pass@1.
- "≥ 0,75 com 2 reparos": inventado.
- "84,1% de correção comportamental (MCGD), que exige fuzz": o material diz 84,1% vs 80,3% do LLM4Decompile, mas não diz que exige fuzz; o fuzz é do Decompile-Diverge.
- "27% dos prompts (77% sem símbolos)": correto, mas a resposta não cita que é modelo frontier e que é "carrier effect".- "rendimento de ~6% ao compilar CVE real": correto, mas a resposta não cita que é "braço com CVEs reais não fechou".
- "roteador congelado + 4 bits quebrando sintaxe exata mesmo com texto bom": inventado.
- "Ablação do verificador": proposta do autor, não no material.
- "Condição stripped: exigir ≥ 70% da nota": inventado — o material não dá 70%.
- "Hold-out pós-2025 intocado no treino": o material diz Decompile-Bench eval com repos pós-2025, não hold-out intocado.
- "Canário: binário sintético com gabarito conhecido": inventado.
- "Determinismo (81.3): mesmo binário, mesma saída": o material diz "mesma pergunta em duas conversas seguidas", não "mesmo binário".
- "81.1 antes de tudo: gabarito do Qwen4 em Rust, segunda referência ao lado do loopy": correto, mas omite que loopy "não chegou a bater os resultados do original".
- "36,3 B fora da tabela": ver primeiro item — erro grave.
- "a ~0,56 B/peso ≈ 20 GB": o material não dá 0,56 B/peso; dá "~10 GB a 4 bits" para a tabela de ~20,5B.
- "mais ~11 GB da tabela Engram": o material dá ~10 GB, não 11 GB.
- "Tem que vir de SSD: tabela com cache LRU de 2–3 GB": inventado — o material diz "lida do SSD sob demanda, com cache das linhas mais usadas", sem tamanho.
- "especialistas pré-buscados pelo roteador": inventado.
- "81.4 reservando folga para o KV (prompt de assembly é longo)": o material diz folga de 512 MB, não para KV especificamente.
- "Medir, não prometer": correto, mas genérico.
- "modelo inteiro na RAM/placa, pass@8 local de verdade": inventado.
- "Treino continua na nuvem": correto, mas o material diz "Python é permitido só fora do sistema".
- "Nenhum professor é confiado: tudo passa por compilar+rodar": correto, mas o material diz "verificação por compilação e execução (padrão MCGD)".
- "O Fable-5 usou um professor, uma época e nenhum benchmark": correto, mas o material diz "LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados".
- "Vencemos com: corpus próprio de gabarito exato, vários professores, português no corpus dourado, cabeça MTP treinada (velocidade), busca de bits por parte (81.6) usando o banco de decompilação como juiz, e avaliação publicada com condição stripped": vários itens inventados, ver acima.
- "81.1 primeiro; 81.2/81.3 como alarmes; 81.4 e 81.8 junto do motor (81.8 vale também para o SQLite do grafo de chamadas); 81.7 pesa mais aqui que no chat — 4,9 min até a primeira palavra em 8 mil mata a iteração de reparo; 81.5 decide a MTP medindo aceitação em C (provavelmente maior que em chat, por ser repetitivo)": ver itens anteriores.- "— qwen/qwen4-35b-a3b via NVIDIA · entrada 11605 / saída 7916 tokens": correto, mas o material não confirma esses números.

— claude-fable-5.2 via GhostCLI · entrada 11913 / saída 2795 tokens

--- PROPOSTA ---
# Decompilador binário no zylos — proposta independente

## 1. O que fazer

O produto não é "um modelo que decompila". É **um verificador em Rust com o modelo dentro**. O próprio dossiê traz a prova: o token certo está no top-5 em 95,6% das posições e pass@100 = 93%, mas pass@1 cai para 86,3% — o gargalo é **escolher**, não gerar. Ordem:

1. Lifting determinístico em Rust (Capstone/SLEIGH), <20 ms, zero LLM, cache por SHA-256.
2. Ghidra e RetDec como **processos separados, só CPU**, nunca junto com a placa (trava da 3050).
3. Nosso Qwen4-35B-A3B em 4 bits gera N candidatos (`-End`) ou refina pseudocódigo (`-Ref`).
4. Ranking barato por logits (negative perplexity) → compilar → teste diferencial → fuzz curto → 2 reparos.
5. Saída com probabilidade calibrada e bucket "não sei".

Três coisas que o dossiê não pede e eu acrescento:

- **Decodificação com gramática C** (máscara determinística). Código C é feito de tokens raros — hex, ponteiros, identificadores — e é exatamente onde 4 bits estraga. Gramática custa quase nada e elimina uma classe inteira de erro de sintaxe.
- **Prefixo de KV compartilhado** entre os N candidatos. Sem isso, pass@8 vira pass@1 por falta de memória.
- **LoRA por tarefa com troca quente (SoloSpec)**: um adaptador "decompilar", outro "conversar", mesmo arquivo.

**Dados**: não precisamos decompilar coisa de ninguém. Compilamos o nosso próprio código (C/C++/Rust, Juliet, módulos do zylos) — o fonte é gabarito de graça, sem alucinação de professor e sem problema de licença.

## 2. De quem copiar

- **Ghidra** (Apache-2.0) e specs SLEIGH; **RetDec** (Apache-2.0, confirmar cláusulas).
- **Capstone** (BSD) para o lifting.
- **LLM4Decompile** (`albertan017`): copiar **método e dados**, não pesos — os checkpoints derivam de bases com licença própria (Yi, Llama).
- **Decompile-Bench**: só avaliação, nunca treino.
- **NeverD é AGPL**: referência de comportamento, zero código no zylos.
- **rsleigh** (19★): ideia boa (brief JSON, fatias semânticas), código sem garantia.

## 3. Número esperado e contra qual variante

Alvo primário: **pass@1 de re-executabilidade ≥ 0,65** no ExeBench/HumanEval-Decompile com o laço verificador, **≥ 0,75 com 2 reparos** — contra o `LLM4Decompile-9B-v2` (0,6494), a variante publicada mais próxima em porte aberto. Alvo secundário: **≥ 5 pontos acima do candidato Fable-5** no nosso banco interno. Distante e não prometido: 84,1% de correção comportamental (MCGD), que exige fuzz. Nada disso foi medido em MoE 4 bits.

## 4. Principal risco

Não é a quantização. É **memorização e efeito portador**: o dossiê mostra recusa de 27% dos prompts (77% sem símbolos) e rendimento de ~6% ao compilar CVE real. Um modelo que decora HumanEval passa na bancada e falha no mundo. Segundo risco, específico do nosso caso: **roteador congelado + 4 bits quebrando sintaxe exata** mesmo com texto bom.

## 5. Como provar na bancada

Critérios que **reprovam** se o trabalho estiver errado:

- **Ablação do verificador**: tirar compilar+teste+fuzz e a nota não cair → o ganho não é nosso.
- **Condição stripped**: sem símbolos/strings, exigir ≥ 70% da nota. Se desabar, estávamos lendo nomes, não código.
- **Hold-out pós-2025** intocado no treino.
- **Canário**: binário sintético com gabarito conhecido; se o modelo "adivinha" pelo nome, reprova.
- **Determinismo (81.3)**: mesmo binário, mesma saída — sem isso nem o cache por SHA funciona.
- **81.1 antes de tudo**: gabarito do Qwen4 em Rust, segunda referência ao lado do loopy. Kernel errado envenena o dataset de destilação em silêncio.

## 6. Faixas de máquina

- **(A) 8 GB, sem placa**: só a parte determinística — lifting, Ghidra/RetDec CLI, grafo em SQLite, ranking com modelo de 0,5–1,5 B em 4 bits. Nosso Qwen4 não cabe; ponto.
- **(B) 16 GB, sem placa ou placa pequena**: denso 7–8 B em 4 bits (~4,5 GB) no modo `-Ref`. Refina, não gera em volume.
- **(C) 24 GB + 6 GB (o PC dele)**: **correção ao dossiê** — 36,3 B fora da tabela, a ~0,56 B/peso ≈ 20 GB, mais ~11 GB da tabela Engram ≈ **31 GB, que não cabe em 23,7 GB**. Tem que vir de SSD: tabela com cache LRU de 2–3 GB e especialistas pré-buscados pelo roteador, com o 81.4 reservando folga para o KV (prompt de assembly é longo). Medir, não prometer.
- **(D) 32–64 GB + 12–24 GB**: modelo inteiro na RAM/placa, pass@8 local de verdade. Treino continua na nuvem.

## Professores (GhostCLI) e como vencemos o candidato

- **Opus 5.5**: traços de raciocínio longo + revisão de arquitetura.
- **Fable 5.2**: revisa e aponta a primeira divergência; traços de depuração.
- **Sonnet**: volume barato.
- **GPT-6 Astra**: **juiz de fabricante diferente**, julga por re-execução, não por estilo.

Nenhum professor é confiado: tudo passa por compilar+rodar. O Fable-5 usou **um** professor, **uma** época e **nenhum** benchmark. Vencemos com: corpus próprio de gabarito exato, vários professores, português no corpus dourado, cabeça MTP treinada (velocidade), busca de bits por parte (81.6) usando o banco de decompilação como juiz, e avaliação publicada **com condição stripped**.

## F81

81.1 primeiro; 81.2/81.3 como alarmes; 81.4 e 81.8 junto do motor (81.8 vale também para o SQLite do grafo de chamadas); **81.7 pesa mais aqui que no chat** — 4,9 min até a primeira palavra em 8 mil mata a iteração de reparo; 81.5 decide a MTP medindo aceitação em C (provavelmente maior que em chat, por ser repetitivo).

— qwen/qwen4-35b-a3b via NVIDIA · entrada 11605 / saída 7916 tokens
