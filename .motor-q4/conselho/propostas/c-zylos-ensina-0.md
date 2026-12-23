<!-- modelo: claude-opus-5-5 -->
# zylos-ensina — proposta independente

## 1. O que fazer

O alvo é o nosso Qwen4-35B-A3B em 4 bits, motor e modelo. A ordem é: primeiro o motor se confere sozinho (F81), depois o modelo é transformado em quatro etapas — comprimir (QUASAR estendido ao MoE), ensinar sem esquecer (SDS), pensar menos (AES) e melhorar com portões (SelfForge). O candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` entra no top-5 da bancada como referência a bater, não como teto.

**Motor (F81, ~22 dias):** 81.1 gabarito lento em Rust das contas do Qwen4 (memória de camadas, atenção esparsa, ligações, escolha de especialistas, fórmula PLE) com miniatura de números sorteados que aponta a primeira camada divergente; 81.2 alarme palavra por palavra (lista de 32 próximas palavras, reprova se velocidade cai >7% ou memória cresce >256 MB); 81.3 teste de conversa limpa (mesma pergunta, duas conversas, mesma resposta); 81.4 planejador de especialistas na placa com folga de 512 MB; 81.5 regra justa para o rascunho (só reprova queda >5 pontos ou acima da variação normal); 81.6 busca automática de bits por parte (começa tudo em 4 bits, devolve 8 bits às frágeis); 81.7 leitura longa mais rápida agrupando por especialista; 81.8 arquivo atômico (grava em provisório, troca de uma vez, confere primeiros e últimos 4 KB).

**Modelo (4 etapas):** A — QUASAR-QAT estendido ao MoE (roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits ou menos; rotação Hadamard opcional). B — SDS: professor vê a resposta certa, aluno gera sozinho (on-policy), com freio de volta. C — AES: entre respostas certas, a mais curta vira a régua; só hesitação depois da régua é desestimulada. D — SelfForge: tarefas reais, conferência de verdade (compila, testa, mede), promoção só com portões (60 tarefas + 240 de regressão).
## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0): destilação com escolha de "corte" por grupo de 128 pesos entre 15 opções, peso extra aos números sensíveis. Limite: só cobre atenção e MLP densos — especialistas e roteador são acréscimo nosso.
- **SDS** (arXiv 2608.07935): destilação on-policy com freio; mantém 93% da nota em matemática difícil (treino comum: 53%), com LoRA.
- **AES** (arXiv 2611.11901): economia de tokens por reforço; 7B: 74,1% → 75,2% com 47% menos texto.
- **SelfForge** (DeepSeek, MIT): laço de auto-melhoramento com fila durável de efeitos, auto-merge só com <200 linhas, marcador escondido contra postagem dupla. Gen-3.2: 189/240 contra 174/240 do original.
- **LiteRT do Google** (Apache 2.0, `bb5f52c3`): não entra como motor (é C++; a versão Rust não usa a placa NVIDIA no Windows) — serve como gabarito de referência para o 81.1 e origem dos itens 81.2–81.8.
- **Swift-Qwen4**: usa SDS + AES juntos (Terminal-Bench 70,1% → ~77,1% com 48% menos tokens), mas não publica a receita completa — usamos como direção, não como receita.
- **loyal-6gb**: rotação Hadamard antes de comprimir, para tirar valores extremos.

## 3. Número esperado e contra qual variante

**Contra o candidato prioritário** (`banyohavlusu23/...-Fable-5-Coding-Distilled-GGUF`, Apache-2.0, LoRA rank 32, 1 época, roteadores congelados, sem benchmarks no cartão): nosso alvo é **vencer em avaliação publicada** — o candidato não tem número nenhum, então a vitória é provar com holdout pareado e juiz ≠ gerador. Em compressão, o alvo é **empate com o original no GPQA (81,8%)** como o Q4_K_M deles já faz, e **metade do erro do QAT oficial do Google** no Gemma-4 pequeno em GGUF 4 bits. Em eficiência, **~48% menos tokens com nota igual ou maior** (Swift-Qwen4). Em retenção, **93% da nota em matemática difícil** após treinar outra tarefa (SDS). Em velocidade no PC: **leitura de 8 mil palavras ≥15% mais rápida** (81.7) e **3,46 tokens por passo** com a cabeça MTP (83% de aceitação). Nenhum desses números é promessa — são metas a medir no PC do usuário.

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com a receita completa.** O QUASAR não cobre especialistas nem roteador; o Swift-Qwen4 não publica a receita; o SelfForge não publica custo. Se a extensão ao MoE falhar, o 4 bits perde qualidade sem aviso. Mitigação: 81.1 primeiro (gabarito), 81.2 como alarme, e 81.6 devolvendo 8 bits às partes frágeis — medido, não palpite.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **81.1 aponta a primeira camada divergente** (erro posto de propósito é detectado na camada certa); **81.2 reprova** quando a lista de 32 próximas palavras muda além do limite, o texto se separa antes da 8ª palavra, há repetição, velocidade cai >7% ou memória cresce >256 MB; **81.3** reprova se a segunda conversa sair diferente; **81.4** reprova se o uso real da placa ficar >10% do previsto; **81.5** reprova queda >5 pontos ou acima da variação normal; **81.6** reprova se a receita não mudar menos as respostas que o 4 bits por igual, com arquivo ≤10% maior; **81.7** reprova se a leitura de 8 mil palavras não ficar ≥15% mais rápida com as mesmas respostas; **81.8** reprova se interromper a gravação em qualquer ponto deixar o arquivo inutilizável. Além disso: prova por artefato (cada afirmação com `arquivo:linha`), juiz ≠ gerador, mordida (reverter a correção e exigir teste vermelho), e comparação pareada com IC — vitória só com holdout.

## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** só o tronco (atenção + GatedDeltaNet) em RAM, especialistas e tabela Engram no SSD, sem GPU. Velocidade baixa (streaming puro), mas funciona. O 81.7 (agrupar por especialista) é o ganho principal aqui.
- **(B) 16 GB sem placa ou placa pequena:** tronco + especialistas quentes em RAM, Engram no SSD com cache de linhas quentes. Placa pequena só recebe o tronco, com a trava de um processo por vez.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o planejador 81.4 decide quais especialistas ficam na placa (folga de 512 MB), o resto na RAM, Engram no SSD. A placa já causou tela azul — a trava é obrigatória. Meta: 3–6 tok/s em streaming puro, a confirmar no PC.
- **(D) 32–64 GB, placa de 12–24 GB:** especialistas quentes na placa, KV em q8_0 (q4 só com rotação Hadamard), MTP ligada como primeiro rascunhador. É onde o 81.7 e o 81.6 rendem mais.

## 7. Como cada professor entra (GhostCLI)

- **Opus 5.6 / Opus 5.5:** gerar dados (traços de código/depuração, casos de falha) e julgar por evidência (nota 0–10 só sobre rubrica escrita, com `ground` obrigatório e refutação válida).
- **Fable 5.2:** revisar (revisão de PRs, sem receber a defesa do autor) e destilar estilo; juiz de segunda opinião no `zylos-panel`.
- **Sonnet 5.5:** gerar dados (traços de agente) e revisar spec; juiz de qualidade.
- **GPT-6 Astra:** julgar e revisar planos; rascunho factual conferido no código pelo agente `analisador-espectro`.
- **DeepSeek / MiMo-V2.6-Pro:** leitura de pacotes de pesquisa (DeepSeek caiu, pacote refeito no MiMo).
- **Nemotron-3.5-Super-120B (NVIDIA):** revisão de pacotes de pesquisa.
Regra de ouro: **juiz ≠ gerador** — quem gerou não avalia. A constituição que os professores herdam: prova por artefato, nada simulado, revisão por outro modelo, juiz por evidência, trava de teste, mordida e sigilo (chave de auditoria no `zylos-vault`, AES-GCM).

## 8. Como fazemos melhor que o candidato prioritário
1. **Traços próprios via GhostCLI** (não só o dataset CC-BY-4.0 em inglês do Fable 5).
2. **Vários professores** (Opus, Fable, Sonnet, GPT-6 Astra) em vez de um só.
3. **Português** — corpus dourado em português (68.1) como portão, para a destilação não apagar o português.
4. **Mais tensores treinados** — além de atenção + GatedDeltaNet + especialista compartilhado, treinar também os roteadores e os especialistas (o candidato congela os roteadores).
5. **Avaliação publicada** — o candidato não tem benchmarks no cartão; nós publicamos holdout pareado com IC, juiz ≠ gerador e números medidos no PC do usuário.
## 9. Discordâncias com o dossiê

1. **"O Qwen4 cabe no PC" vs. "não cabe".** O pack UD-Q4_K_M pesa 35,2 GB contra ~29,7 GB de RAM+VRAM. **Parece certa a segunda**: o SSD é obrigatório; o "cabe" só vale com streaming de experts por NVMe.
2. **"MTP rende" vs. "MTP não rende".** O ganho depende de usar 2 draft tokens com a cabeça MTP embutida, não de um drafter separado. O QUASAR mede 83% de aceitação, 3,46 tokens por passo.
3. **"KV q8_0 é suficiente" vs. "KV q4 viável".** q8_0 é o seguro; q4 só com rotação Hadamard/QAQ antes de quantizar K e V, separando K e V em tipos distintos.
4. **"O zylos já tem constituição" vs. "não tem".** O PLANO-100 tem 22 conceitos canônicos, mas nenhum dos pacotes de referência traz regras constitucionais, trajetórias/falhas reais ou dados de comportamento do zylos. **Parece certa a segunda para o que o modelo precisa aprender**: a constituição existe no papel, mas não está em dados de treino.
*Fontes: qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md, docs/PLANO-100.md, docs/CONCEITOS-DESENVOLVIMENTO-IA.md v3.1.0, crates/zylos-agente/src/rastro.rs, crates/zylos-skills/src/trajectory.rs. Nenhum número foi inventado; onde a fonte é [ALEGADO], o valor é alegação do autor, não medição independente.*

— claude-opus-5-6 via GhostCLI · entrada 17350 / saída 2715 tokens
