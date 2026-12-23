# ATA — Derivados Qwen

## (1) DECISÃO e motivo

**Decisão:** construir o nosso próprio Qwen4-35B-A3B em 4 bits, com motor próprio em Rust, aprendendo com os derivados publicados — não comprar um derivado pronto. O alvo não é "o que cabe no PC": é transformar o nosso Qwen4, com professores da GhostCLI, num modelo estado da arte.

**Motivo:** nenhum derivado publicado é o nosso Qwen4-35B-A3B em 4 bits com motor próprio. O melhor medido em qualidade por token é o Swift-Qwen4-35B-A3B (ukisai); o melhor em fidelidade de quantização é o Geode q4i. Mas ambos são de parentes (Qwen3.6) ou de outra base, e nenhum foi medido no PC do usuário. O candidato prioritário é o único derivado do próprio Qwen4-35B-A3B — mas não tem nenhum benchmark no cartão. Logo, ele é ponto de partida, não resposta.
**Ordem:** (a) abrir o `config.json` do checkpoint e fechar o orçamento de memória; (b) gabarito em Rust (81.1); (c) alarmes (81.2, 81.3); (d) só então nuvem: comprimir (QUASAR estendido ao MoE), ensinar (SDS), encurtar (AES), melhorar com portões (SelfForge). SDS antes de AES: encurtar resposta que ainda não aprendeu o comportamento só encurta o erro.
## (2) De quem copiamos e licença
- **QUASAR-QAT** (arXiv 2608.13966, Apache-2.0): compressão aprendida por grupo de 128 pesos, com destilação do BF16. O código deles só cobre atenção e MLP densos — especialistas e roteador são o nosso trabalho.
- **SDS** (arXiv 2608.07935): destilação on-policy com freio. **AES** (arXiv 2611.11901): encurtar sem perder nota.
- **Swift-Qwen4-35B-A3B** (ukisai): referência de comportamento. **Geode q4i**: referência de fidelidade (KL 0,080 / top-1 93,5%).- **LiteRT** (google-ai-edge/litert, Apache-2.0): gabaritos, alarme, planejador e busca de bits — copiar as ideias, não o runtime (é C++; a casca Rust não usa a placa pela NVIDIA).
- **Candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; dados CC-BY-4.0): LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, GGUF sem Engram (vai a parte via `--ple`), KV q8_0.
- **SelfForge**: laço com portões (60 tarefas + 240 de regressão). Não copiar a base "sem travas" da geração 4.
- **llama.cpp/ggml** (MIT): dequant, KV q8_0, agrupamento de especialistas.

## (3) Número-alvo e contra qual variante

**Contra o candidato prioritário** (mesmo harness, Engram na mesma configuração — ele publica sem a tabela): **+3 a +6 pontos em código/depuração em português, ≥30% menos tokens de raciocínio com nota igual, e cartão publicado** com harness, temperatura e número de tarefas — o que ele não tem. Metas de referência (não promessas): KL ≤ 0,08 e top-1 ≥ 93,5% (nível Geode); Terminal-Bench 2.1 ≥ 77% com −48% de tokens de pensamento (nível Swift); BFCL ≥ 98,5 (nível Clef); 0% de vazamento de idioma. **Não prometer** Terminal-Bench 77 nem BFCL 98,5 como meta do nosso modelo: são auto-relatos de outra base.## (4) DIVERGÊNCIAS
- **qwen/qwen4-35b-a3b** (revisão ERRO_GRAVE): o alvo de quantização está errado — em MoE, a métrica principal deve ser concordância de roteamento (% de tokens que escolhem os mesmos 8+1 especialistas), com KL/top-1 secundários. **Muda o plano:** sim, entra como critério principal.
- **qwen/qwen4-35b-a3b**: a tabela Engram não deve ser só "lida do SSD" — deve ser opcional, com destilação para funcionar sem ela ou com tabela 4× menor. **Muda:** sim, vira portão de qualidade.
- **qwen/qwen4-35b-a3b**: o dossiê nunca fez a conta — corpo ~18 GB a 4 bits + partes em 8 bits não fecha em ~17–18 GB de RAM útil + ~4,5 GB de placa com folga de 512 MB. Poda de especialistas medida no nosso corpus em português + low-rank nos fracos entram no plano. **Muda:** sim.
- **qwen/qwen4-35b-a3b**: não treinar os roteadores (colapso de especialistas). **Muda:** sim — roteadores congelados, como no candidato.
- **qwen/qwen4-35b-a3b**: SDS e AES não juntas. **Muda:** sim, ordem fixada.- **claude-opus-5-6** e **claude-sonnet-5-5**: o Swift é derivado do Qwen3.6, não do Qwen4 — o ganho de +7,01 pp é de parente. **Não muda a decisão**, só reforça que é ponto de partida.
- **poolside/laguna-xs-2.1** (revisão ERRO_GRAVE): discordou que "nenhum derivado publica benchmark independente" — mas a revisão apontou que todos são auto-relatados, inclusive BigBang e anzr299/REAL. **Não muda nada.**
- **nvidia/nemotron-3.5-super-vl-120b-a12b** (revisão OK): 56,8 B totais é especulação sem o `config.json`; números do Google são ponto de partida, não promessa. **Muda:** sim, vira o passo (a).

**Propostas com revisão ERRO_GRAVE: 2** (qwen/qwen4-35b-a3b e poolside/laguna-xs-2.1). Nenhum fato ou número refutado pela revisão foi usado como base — só como opinião do conselheiro.## (5) O que fica para TESTE na bancada, com o critério
1. **81.1 — gabarito:** erro posto de propósito deve ser apontado **na camada certa**. Se aparecer só no resultado final, o gabarito não serve.
2. **81.2 — alarme:** compressão exagerada de propósito deve reprovar (lista das 32 próximas palavras muda além do limite, texto se separa antes da 8ª palavra, repetição, velocidade cai >7% ou memória cresce >256 MB). Se passar, o alarme é decorativo.
3. **81.3 — conversa limpa:** mesma pergunta, duas conversas seguidas, sem fechar o programa — resposta idêntica. Se a segunda sair diferente, sobrou estado.
4. **Troca de professor gerador (Fable → Opus):** tem que mudar a nota. Se não mudar, o ganho é do harness, não da destilação.
5. **Julgador não-LLM obrigatório:** código compila e passa no teste. Nota de juiz LLM sem isso não conta.
6. **81.4:** uso real da placa no máximo 10% diferente do previsto; folga de 512 MB nunca invadida.
7. **81.5:** 20 perguntas sem alarme falso; piora de 10 pontos posta de propósito dispara. Só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior.8. **81.7:** leitura de 8 mil palavras ≥15% mais rápida no PC real, com as mesmas respostas. Se não mostrar ganho, o item é descartado.
9. **81.8:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.
10. **81.6:** receita adaptativa muda menos as respostas que o 4 bits por igual, com arquivo no máximo 10% maior.

**Ganho de velocidade só conta se a medição no PC confirmar.** Números do Google são ponto de partida, não promessa.

## (6) O que roda em cada faixa de máquina

- **(A) 8 GB, sem placa:** o 35B não roda e não deve fingir que roda. O produto é o **aluno destilado** (1,5–4 B, 4 bits, 1–2,5 GB) saído da mesma receita.
- **(B) 16 GB, sem placa ou placa pequena:** aluno de 7–9 B a 4 bits. O 35B só com poda agressiva e Engram desligado — experimental.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Planejador 81.4: roteador, atenção, especialista compartilhado e embeddings em 8 bits; 256 especialistas em 4 bits; Engram no SSD com cache LRU; cabeça MTP como rascunhador; trava de um processo por vez na placa (tela azul); folga de 512 MB. Esperado: 3–6 tok/s residentes, 1–2 tok/s com Engram no SSD — **meta, não medição**.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo residente. É aqui que rodam QAT, destilação e os números do cartão.

## (7) Riscos no PC do usuário

1. **Engram no SSD:** ~20 B de parâmetros (~10 GB a 4 bits) só na camada 2. Ninguém publicou medição dela no i5-13420H + RTX 3050 6 GB. Se o prefetch/cache falhar, o modelo fica lento demais — e a compressão dos especialistas não resolve.
2. **Orçamento de memória:** corpo ~18 GB a 4 bits + partes em 8 bits não fecha sem poda medida. Sem o `config.json`, qualquer número é palpite.
3. **Tela azul:** a placa só pode ser usada por uma trava, um processo por vez. Encher a placa sem folga é o risco que o 81.4 quer evitar.
4. **Português:** destilação só em inglês pode piorar o português sem quebrar o resto. O corpus dourado em português entra como portão.
5. **QUASAR no MoE:** nenhum método foi publicado num MoE de 35B, exceto o Swift (sem receita completa) e o SelfForge (sem custo). Se os especialistas não aguentarem 4 bits, o plano desaba e sobra só poda. Mitigação: rodada pequena de nuvem (~100 M de tokens, uma camada) antes de gastar US$ 150–400.
6. **Rascunho MTP:** na CPU, 86% de aproveitamento e mesmo assim mais lento. Quem decide ligar ou desligar é a velocidade medida no PC, não a aceitação.
## Professores GhostCLI — como cada um entra

- **Opus:** professor principal de raciocínio e código — gera traços longos, soluções de referência e testes. Medimos acurácia em benchmarks PT + EN.
- **Fable:** professor de estilo e concisão — gera traços de código e depuração. Medimos cobertura de tarefas de código e taxa de aceitação do rascunho.
- **Sonnet:** juiz de qualidade e de português — pontua respostas, detecta vazamento de idioma. Medimos % de revisões aceitas e vazamento (meta: 0% CJK/Han).
- **GPT-6 Astra:** juiz de decisão e de formato — verifica tool-calls. Medimos BFCL e taxa de erro de formato.
- **Nemotron:** professor de velocidade e de formato — exemplos de respostas curtas. Só entra se a licença permitir.

**Regra:** cada professor gera **e** julga uma coisa diferente, e nenhum julga o que ele mesmo gerou. **Como batemos o candidato:** mais dados próprios via GhostCLI (incluindo português), vários professores em vez de um, mais tensores treinados (não só três), roteadores treinados em segunda fase só se a entropia de uso se mantiver, e avaliação publicada.
**Estado da arte = bater os cinco números ao mesmo tempo, no mesmo harness, com média e desvio** — não só o melhor run.
---

**Fatos medidos vs. apostas:** fatos medidos são os números com fonte (Swift +7,01 pp, Geode KL 0,080, Qwen3.6 GSM8K 87,87/89,08, MMLU 83,73, 40 camadas, 256 especialistas, Engram ~20 B na camada 2, MTP 83% / 3,46 tok/passo). Apostas são: custo de nuvem (US$ 150–400), tok/s nas faixas, e que a destilação com professores melhora o português.

— claude-fable-5.2 via GhostCLI · entrada 28430 / saída 2949 tokens
