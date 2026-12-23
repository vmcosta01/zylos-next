# ATA — Riscos do PC

**6 propostas recebidas de 12 convidados; 4 modelos já não existem no catálogo. 3 propostas vieram com revisão independente ERRO_GRAVE** (Nemotron 3.5 Super 120B, Qwen4-35B-A3B e Laguna XS 2.1) — os números que elas inventaram foram descartados; só valem as opiniões delas.

## (1) DECISÃO e motivo
**Decisão:** o alvo é o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo, treinado com professores da GhostCLI. O PC do usuário (23,7 GB + RTX 3050 6 GB) não é o limite — é o teste final. Primeiro o gabarito em Rust (81.1), depois a compressão QUASAR estendida ao MoE, depois SDS + AES, e por fim o laço SelfForge.

**Motivo:** nenhum arquivo publicado cabe inteiro no PC (28,4 GB de pesos a 4 bits > 23,7 GB de RAM). O que importa não é encaixar um GGUF pronto, e sim transformar o nosso modelo aprendendo com os outros.
## (2) De quem copiamos e licença

- **QUASAR-QAT** (Apache-2.0): destilação com escolha de corte por grupo de 128 pesos. Falta estender aos 256 especialistas e ao roteador — é o nosso trabalho.
- **LiteRT do Google** (Apache-2.0, versão bb5f52c3): só como referência — gabarito 81.1, planejador 81.4, regra do rascunho 81.5, busca de bits 81.6, arquivo atômico 81.8. Não entra no zylos: é C++, e no Windows a casca Rust não usa a placa NVIDIA.- **llama.cpp / GGUF**: formato de referência, tabela separada via `--ple`.
- **SelfForge**: laço de portões (60 tarefas + 240 de regressão). **SDS** e **AES**: ensinar sem esquecer e pensar menos.
- **banyohavlusu23** (Apache-2.0; dados CC-BY-4.0): candidato a vencer, não base obrigatória.

## (3) Número-alvo e contra qual variante
Contra o **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** (LoRA rank 32, 1 época, roteadores congelados, **sem benchmarks no cartão**). Meta: **1–5 tok/s medidos no PC real** (não em B200/H100), pico de RAM ≤ 23,7 GB, VRAM ≤ 6 GB com folga de 512 MB. Publicar os números já vence — ele não tem nenhum. Em qualidade, o portão é o 81.2: a receita de bits por parte deve mudar menos as respostas que o 4 bits uniforme, com o arquivo no máximo 10% maior.

## (4) DIVERGÊNCIAS

- **Qwen4-35B-A3B** discordou da conta "28,4 GB > 23,7 GB": disse que o risco real é falta de página no Windows, não capacidade — a tabela só existe na camada 2 e cada token lê poucas linhas. **Muda algo:** sim — por isso o cache de linhas quentes e o SSD sob demanda são obrigatórios.
- **Qwen4-35B-A3B** também discordou da ordem: propôs AES antes de SDS. **Não muda:** a ordem do documento (QUASAR → SDS → AES) fica, porque SDS é a base do português e do estilo.
- **Nemotron 3.5 Super 120B** discordou que "4 bits não é rápido" seja regra: com 81.6 e 81.7, se medir ganho no PC, usa; se não, descarta. **Muda algo:** sim — velocidade só conta se a medição no PC confirmar.
- **Laguna XS 2.1** discordou que "nenhum modelo cabe": citou Q3_K_M de 21,3 GB. **Não muda:** a revisão apontou que esse número é do 45B, não do nosso 35B. A aritmética vence.
- **Opus 5.5 e Sonnet 5.5** concordaram: 4 bits compra tamanho, não velocidade (QUASAR mede 0,96×); a GPU é recurso de um processo por vez, não a solução.## (5) O que fica para TESTE na bancada, com critério
- **81.1:** motor e gabarito rodam a mesma entrada; erro posto de propósito deve ser apontado na camada certa, dentro do erro máximo definido antes (0,001 nas contas de precisão normal).
- **81.2:** duas execuções da mesma versão passam sem aviso; compressão exagerada de propósito é reprovada.
- **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta.
- **81.4:** nenhum plano simulado invade a folga de 512 MB; uso real de VRAM no máximo 10% diferente do previsto.
- **81.5:** 20 perguntas repetidas não disparam alarme; piora de 10 pontos posta de propósito dispara.- **81.7:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas.- **81.8:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro.
- **Portão final:** 60 tarefas + 240 de regressão; promoção só se passar.

## (6) O que roda em cada faixa

- **(A) 8 GB, sem placa:** só o backbone sem a tabela Engram, especialistas no SSD, KV curto. Emergência, não a meta.
- **(B) 16 GB, sem placa ou placa pequena:** backbone em RAM, Engram no SSD, especialistas quentes em RAM. Apertado; 81.6 ajuda a caber.
- **(C) 24 GB + placa de 6 GB (PC do usuário):** o alvo. Corpo em 4 bits, Engram no SSD com cache de linhas quentes, placa atrás da trava, um processo por vez, folga de 512 MB.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo em RAM/VRAM, sem SSD no caminho crítico. É onde o Q4_K_M de 35,18 GB (23,66 + 11,52 GB) roda inteiro.

## (7) Riscos no PC do usuário
**Fato medido:** 56,8 B de parâmetros, ~3 B ativos por token, 40 camadas (30 recorrentes + 10 de atenção esparsa), tabela Engram de ~20 B (~10 GB a 4 bits, 11,52 GB em IQ4_NL). A 4 bits, ~28,4 GB de pesos — mais que a RAM. A RTX 3050 já deu tela azul e só pode ser usada por uma trava, um processo por vez. O i5-13420H tem AVX2, sem AVX-512/AMX.
**Aposta:** que o cache de linhas quentes resolva a latência do SSD; que a trava de GPU evite a tela azul; que o rascunho MTP ajude (aceitação cai de 0,90 para 0,40 em texto novo). Nenhum tok/s foi medido neste PC — todos os números de B200/H100/5090 são ponto de partida, não promessa.

## Professores GhostCLI — como cada um entra

- **Opus 5.6 / 5.5:** juiz principal e revisor de código; decide promoção de checkpoints.
- **Fable 5.2:** gera traços de código e explicações em português; revisa estilo.
- **Sonnet 5.5:** revisa e corrige saídas, destilação on-policy (aluno gera, professor corrige), triagem de regressão.
- **GPT-6 Astra:** professor de raciocínio e matemática, verificação passo a passo.
- **Nemotron 3.5 Super 120B:** juiz de larga escala, avaliação em lote.

**Como fazemos melhor que o banyohavlusu23:** nossos próprios traços via GhostCLI (não só o dataset deles); vários professores (não só Fable 5); português como portão; mais tensores treinados (também roteadores e tabela Engram, não só atenção + GatedDeltaNet + especialista compartilhado); avaliação publicada.

**O que medimos para provar estado da arte:** KLD/PPL por camada (não só final), aceitação do rascunho (81.5), tok/s no PC real, pico de RAM/VRAM, estabilidade (100 edições sem arquivo corrompido, 24/24 testes de stop/loop), e portões de qualidade (60 + 240).

— claude-fable-5.2 via GhostCLI · entrada 24791 / saída 1967 tokens
