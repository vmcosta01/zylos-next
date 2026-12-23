# ATA — Conselho Zylos · Tema: decompilador-binário

**Presidente:** Claude Fable 5.2 (Anthropic) · **Data:** 23/12/2026

## 1. DECISÃO e motivo

**Decisão:** o decompilador não é um modelo novo nem um programa comprado. É o nosso próprio Qwen4-35B-A3B em 4 bits, rodando no nosso motor Rust (F68 + F81), em três camadas: (1) determinística, sem LLM — desmontar, levantar para SSA e extrair o grafo de chamadas; (2) refinamento pelo Qwen4 no modo `-Ref` (refina o pseudocódigo do Ghidra/RetDec, não gera C do zero); (3) verificação por execução — recompilar e rodar contra o binário original. O modo `-End` (assembly → C direto) só entra quando não há decompilador clássico.

**Motivo:** o campo inteiro mostra que o gargalo é **escolher**, não gerar. O token certo está no top-5 em 95,6% das posições e o pass@100 chega a 93%, mas o pass@1 cai para 86,3% com seleção guiada por execução (Rethinking Neural Decompilation, 2611.02788v1). E compilar não basta: o MCGD mede 91–99% de compilação, mas 0% de correção comportamental quando só se compila. Um decompilador que só gera texto bonito reprova no nosso critério.
**Fato medido vs. aposta:** os números acima são medidos em outros modelos e máquinas (A100, RTX 5090/4090/4080). **Nenhum** número de decompilação foi medido no i5-13420H/RTX 3050, e nenhum modelo de 4 bits foi testado em decompilação no material. A decisão é sobre arquitetura; a qualidade no nosso PC é aposta até a bancada medir.## 2. De quem copiamos e licença
- **LLM4Decompile** (arXiv 2403.05286v3, `albertan017/LLM4Decompile`) — estrutura `-End`/`-Ref`, dataset decompile-ghidra-100k, decompile-bench. Licença Apache-2.0 (verificar no repo). O `-Ref` dá **+16,2%** sobre o `-End` e >100% sobre GPT-4o/Ghidra em HumanEval/ExeBench.
- **Rethinking Neural Decompilation** (2611.02788v1) — seleção por logits (negative perplexity, 73,3% pass@1) e por execução (86,3% pass@1); 88,8% pass@1 em ofuscados.
- **MCGD** (2604.23940v2) — laço parse→GCC→testes, 84,1% vs 80,3% do LLM4Decompile, >90% em ≤2 iterações, custo US$0,03–0,05/binário.
- **ALT4Decompile** (2509.14646v2) — árvore de loops alinhada ao C antes de gerar: 70,4% em Decompile-Eval, +10,6 p.p.
- **Idioms** (2502.04536v2) — prever tipos de usuário junto do código: 54,4% no ExeBench.
- **LiteRT** (google-ai-edge/litert, **Apache 2.0**) — referência para o gabarito Rust (81.1), planejador de placa (81.4), regra do rascunho (81.5), busca de bits (81.6) e arquivo atômico (81.8). **Não** embutir no zylos: é C++, quebra a regra de tudo em Rust, e não há prova de ganho no PC do usuário.
- **rsleigh** (Rust + SLEIGH, v0.7.0) — brief JSON, fatias semânticas, cache de instruções/SSA, binário Windows x86-64 sem JVM/Ghidra. Licença não confirmada no material — verificar antes de copiar código.
- **NeverD** (NeverSight, C++20, **AGPL**) — lifting 1:1 estrito, `UnliftedInstruction` quando falta lifter. Copiar a ideia, reescrever em Rust; AGPL é pesado demais para o zylos.
- **QUASAR** (2608.13966, Apache-2.0), **SDS** (2608.07935) e **AES** (2611.11901) — quantização 4 bits, destilação on-policy e raciocínio curto. **SelfForge** — portões de 60 + 240 tarefas.
- **Candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0; **sem benchmarks no cartão**). É espelho, não fonte única.

## 3. Número-alvo e contra qual variante

**Alvo primário:** re-executabilidade **pass@1 ≥ 86,3%** (padrão Rethinking, seleção guiada por execução) e **pass@100 = 93%** no HumanEval-Decompile, com custo ≤ US$0,05/binário e >90% resolvendo em ≤2 iterações (padrão MCGD). **Contra:** o candidato Fable-5 (top-5 da bancada, sem nenhum número publicado — então a comparação é contra os padrões acima, não contra ele diretamente) e contra o LLM4Decompile-9B-v2 (0,6494 de re-executabilidade média).**Alvos secundários (padrões, não promessas):** 88,8% pass@1 em ofuscados; 70,4% em Decompile-Eval; 54,4% em tipos de usuário no ExeBench; 91–99% de compilação com correção comportamental medida por fuzzing (5,4% até 13% dos que passam nos testes divergem sob fuzzing — Decompile-Diverge).

**Como fazemos melhor que o candidato:** nossos próprios traços via GhostCLI (vários professores, não um), dados em português, mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado), e avaliação publicada — o candidato não publicou nenhum benchmark.

## 4. DIVERGÊNCIAS**Quem discordou e por quê:**
- **claude-opus-5-5** (proposta 0): o decompilador roda **fora** do loop de inferência, como etapa offline, para nunca pagar I/O de SSD no decode. **nvidia/nemotron-3.5-super-vl-120b-a12b** (proposta n0): o decompilador deve ser **parte do motor**, lendo o próprio arquivo do modelo (GGUF + Engram) e gerando pares binário→código para treino. **Muda algo?** Sim, mas não é contradição: a inferência roda isolada (regra da trava da RTX 3050); o treino usa o decompilador como fonte de dados. As duas coisas valem, em momentos diferentes.
- **qwen/qwen4-35b-a3b** (proposta n1): propôs gramática C na decodificação, prefixo de KV compartilhado entre candidatos e LoRA por tarefa com troca quente (SoloSpec). **Muda algo?** Não muda a decisão; são acréscimos a testar. A gramática C é aposta — o material não a cita.
- **poolside/laguna-xs-2.1** (proposta n2): discordou do dossiê dizendo que o modo `-End` é viável mas não mede bem em 4 bits, e que "compilar = correto" é erro grave. **Muda algo?** Não: o dossiê já dizia que o `-Ref` é o recomendado e que compilar ≠ correto (MCGD). A proposta n2 é a mais fraca: confundiu 81.1 com MTP e 81.8 com SelfForge, e inventou pass@1 ~80% para o candidato.
- **gpt-6-astra** (proposta 1) e **claude-sonnet-5-5** (proposta 2): concordam com a estrutura de três camadas e com o `-Ref` como padrão. A Sonnet acrescenta que a faixa (A) usa `-End` sem Ghidra; a GPT-6 usa `-Ref` em todas as faixas. **Muda algo?** Não — em 8 GB, sem Ghidra, o `-End` é o único caminho; com Ghidra, o `-Ref` vence.

**Revisões independentes:** 3 das 6 propostas vieram com veredito **ERRO_GRAVE** (n0, n1, n2). Nenhum fato ou número refutado por essas revisões foi usado como base nesta ata — metas e opiniões dessas propostas valem como opinião. As propostas sem revisão (Opus 5.6, GPT-6 Astra, Sonnet 5.5) foram usadas como base, mas seus números também são padrões de outros modelos, não medições do nosso.

## 5. O que fica para TESTE na bancada antes de decidir de vez

1. **Paridade 81.1:** motor Rust vs. gabarito de referência rodam a mesma entrada; a primeira camada que diverge é apontada. **Critério:** cada peça bate dentro do erro máximo definido antes de programar (o Google usa 0,001); um erro posto de propósito é apontado na camada certa.
2. **Re-executabilidade real:** candidatos → compilar → executar contra o binário original, com fuzzing. **Critério:** reprova se pass@1 < 86,3% ou se a taxa de compilação for alta mas a correção comportamental cair (o padrão MCGD: 91–99% compilam, 0% corretos só compilando).3. **Conversa limpa 81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa. **Critério:** a segunda resposta deve ser idêntica; se não for, sobrou estado da primeira.
4. **Alarme 81.2:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. Reprova também se a velocidade cair >7% ou a memória crescer >256 MB.
5. **Regra do rascunho 81.5:** 20 perguntas repetidas não disparam alarme; uma piora de 10 pontos posta de propósito dispara. Só reprova se a queda passar de 5 pontos ou da variação normal.6. **Leitura longa 81.7:** conversa de 8 mil palavras fica pelo menos 15% mais rápida no PC do usuário, com as mesmas respostas. Se não, o item é descartado.7. **Arquivo que não se estraga 81.8:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.
8. **Portões SelfForge:** 60 tarefas + 240 de regressão; um novo peso só é promovido se passar em tudo. **Critério:** zero regressões.
9. **Velocidade no PC:** tokens/s no i5-13420H/RTX 3050 medidos, não prometidos. Números do Google são ponto de partida, não promessa.

## 6. O que roda em cada faixa de máquina

**Foco:** transformar o nosso Qwen4-35B-A3B em 4 bits, motor e modelo. As faixas são consequência, não o objetivo.

- **(A) 8 GB de RAM, sem placa:** só a camada determinística — desmontar, levantar para SSA, grafo de chamadas em SQLite fora da RAM, ranking por logits. O Qwen4 inteiro não cabe; a tabela Engram (~20,5 B, ~10 GB a 4 bits) fica no SSD. Sem MTP, sem treino local.
- **(B) 16 GB, sem placa ou placa pequena:** camada determinística + Qwen4 em 4 bits com Ghidra/RetDec em processo isolado, modo `-Ref`, laço de 2 iterações. Placa pequena só para o refinamento.
- **(C) 24 GB + RTX 3050 6 GB (o PC do usuário):** tudo — `-Ref` + MTP (aceitação 83%, 3,46 tokens/passo, medido no QUASAR), planejador 81.4 com folga de 512 MB, busca de bits 81.6, arquivo atômico 81.8, um processo por vez na placa. Treino (LoRA/QAT) só na nuvem.
- **(D) 32–64 GB, placa 12–24 GB:** tudo da (C) + LoRA rank 64, laço SelfForge completo sem nuvem, avaliação completa (Decompile-Bench, 70k de eval). O modelo inteiro na placa fica apertado mesmo em 24 GB — a tabela Engram (~10 GB a 4 bits) + KV não cabem inteiros em 12 GB.

## 7. Riscos no PC do usuário

1. **Tela azul da RTX 3050:** a placa já causou tela azul. Mitigação: um processo por vez, decompilador isolado, sem compartilhar memória com o runtime do modelo, folga de 512 MB no planejador (81.4).
2. **Tabela Engram no SSD:** ~20,5 B de parâmetros (~10 GB a 4 bits) só na camada 2, lida sob demanda com cache das linhas mais usadas. Se o cache falhar, a leitura cai para 31–46 tokens/s e uma conversa de 8 mil palavras leva 4,9 minutos até a primeira palavra (medido no LiteRT, não no nosso PC — ponto de partida).
3. **4 bits em MoE de 35 B:** nenhum método foi publicado num MoE de 35 B, exceto o Swift (sem receita completa) e o SelfForge (sem números de custo). O roteador e os especialistas podem perder precisão; a política é 8 bits no roteador/atenção/compartilhado/embeddings e 4 bits só nos 256 especialistas.
4. **Memorização e efeito portador:** nomes e strings mudam o veredito em até 1,5/10; um modelo frontier recusa 27% dos prompts decompilados (77% sem símbolos). Mitigação: condição stripped na bancada e hold-out pós-2025.
5. **Nenhum número medido no PC:** todos os números desta ata vêm de outros modelos e máquinas. Se a medição no i5-13420H/RTX 3050 não confirmar, a decisão volta à bancada.
---
**Professores GhostCLI e como entram:** **Opus 5.5 e Fable 5.2** geram pares binário→código (SFT), com verificação por compilação e execução (padrão MCGD). **Destilação:** o professor é o próprio modelo vendo a resposta certa; o aluno gera sozinho (on-policy) — padrão SDS/QUASAR. **Sonnet 5.5 e GPT-6 Astra** julgam candidatos por re-executabilidade (recompilar e rodar), não por "parece C". **Fable 5.2** revisa o código gerado, apontando a primeira camada que diverge (padrão 81.1). **Prova de estado da arte:** pass@1 e pass@100, taxa de compilação, correção comportamental sob fuzzing, custo por binário, tokens/s no i5-13420H/RTX 3050, RAM/VRAM e portões de regressão (60 + 240) — tudo medido no PC do usuário, não copiado de outros modelos.

— claude-fable-5.2 via GhostCLI · entrada 27690 / saída 3600 tokens
