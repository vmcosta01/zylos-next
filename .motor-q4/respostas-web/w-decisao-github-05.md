<!-- modelo: claude-opus-5-5 -->
## ⚠️ Antes de tudo: o material recebido é ruído, não dados

O arquivo `decisao__github.json` (parte 6/12) **não contém nada sobre o seu tema**. O conteúdo inteiro é documentação oficial do **GitHub Classroom**: como usar Repl.it/MakeCode Arcade como IDE, `._github/settings.yml` com o Probot Settings app, integração LTI com Canvas/Moodle/Google Classroom/Sakai, importação de *roster*, tarefas individuais vs. em grupo, *template repositories*, feedback via pull request, glossário. Zero menção a quantização, MoE, GGUF, offload, roteamento de experts, rascunho especulativo ou decompilação.

**Não há um único número mensurável** (tok/s, KLD, PPL, RAM) no chunk. Respondo abaixo por tópico mesmo assim, marcando explicitamente quando não há dado.---

### (1) Técnicas/ideias concretas com número medido

- **Nenhuma.** Não existe nenhum repositório, post ou paper relevante neste trecho.
- O que existe e é citável (mas é irrelevante para o zylos): `About using Repl.it with GitHub Classroom`, `Configure default settings for assignment repositories` (Probot `settings.yml`), `Connect a learning management system to GitHub Classroom` (LTI 1.0/1.1), `Create a group assignment`. Nenhum traz velocidade, KLD, PPL ou RAM — são tutoriais de UI.
- Não vou inventar números de outros trechos que não recebi.

### (2) O que funciona na prática segundo usuários

- **Zero relatos de usuários.** Não há r/LocalLLaMA nem Hacker News neste chunk — só texto institucional de documentação de produto.
- O que **falhou de verdade aqui foi o pipeline de coleta**: a busca por "decisão + github" capturou documentação de um produto chamado Classroom, cujos textos falam em "decidir", "escolher tipo de tarefa", "roteirizar" — provavelmente por casamento superficial de palavras. Isso é importante para o zylos: **um coletor que não filtra por domínio vai envenenar o contexto** de qualquer sistema de decisão que consuma esses chunks. Guarde isso como lição de engenharia, não como resultado.

### (3) O que o zylos deveria copiar/combinar para superar os demais- **Não há baseline no material**, então eu não posso apontar "o repo X bate Y tok/s" sem fabricar. Qualquer coisa que eu escrevesse aqui seria alucinação.
- O que eu **posso** recomendar com honestidade é o processo: (a) re-rodar a coleta com termos técnicos reais (`MoE expert offload`, `GGUF quantization`, `speculative decoding`, `KLD vs fp16`, `perplexity llama.cpp`), (b) exigir de cada chunk um campo `metric` e descartar o que não vier com número, (c) deduplicar por URL/domínio antes de mandar para o roteador.
- Se você me enviar as partes 1–5 e 7–12 (ou as partes certas sobre inferência local), eu faço a comparação com números citados. Sem isso, o item (3) fica deliberadamente vazio.
- Fora do material, apenas como orientação de arquitetura (não como dado): a sua ideia de **roteador + rascunho + mapeamento SSD/RAM/GPU coordenados** é plausível em princípio para um MoE de ~3B ativos, mas o ganho real só se prova medindo latência de primeiro token, RAM pico e degradação de qualidade local. Nada disso está no material recebido.
### (4) O que é hype ou não serve para o PC

- **Não serve para o PC:** tudo neste chunk. Documentação de Classroom não diz nada sobre i5-13420H, 23,7 GB DDR5 ou RTX 3050 6 GB.
- **Hype (aviso meu, não do material):** metas do tipo "~4 bits melhor que todas as versões existentes" são infalsificáveis sem um conjunto de benchmarks local fixo. Recomendo que o zylos trate toda afirmação de qualidade como hipótese até você medir PPL/KLD contra o FP16 de referência na sua máquina.
- **Risco prático real que este chunk revela:** contexto poluído. Se o roteador do zylos decidir com base em material off-topic como este, ele vai tomar decisões ruins. Filtro de relevância é o primeiro módulo que precisa existir, não o último.
**Ação sugerida:** reenvie as partes do tema certo. Posso produzir a análise completa (técnicas + números + veredito copy/descartar) assim que houver material sobre inferência local.

— claude-opus-5-5 via GhostCLI · entrada 10482 / saída 1947 tokens
