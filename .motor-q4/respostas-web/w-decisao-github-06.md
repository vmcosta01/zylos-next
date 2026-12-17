<!-- modelo: claude-fable-5.2 -->
## (0) Veredito primeiro: o material não serve

O trecho `decisao__github.json [270000..315000]` **não contém nada sobre roteamento, quantização, speculative decoding ou inferência em MoE**. É um dump bruto de (a) documentação do GitHub Classroom em docs.github.com e (b) o README do repositório `jettbrains/-L-` (180 estrelas, último push 2021‑08‑18), que é o *W3C Strategic Highlights, September 2019*. O crawler capturou uma listagem de diffstat (linhas com "This file was deleted."), não conteúdo técnico de LLM.

## (1) Técnicas/ideias que aparecem — e seus números

- **Não existe nenhum número útil no material.** Zero menções a tokens/s, KLD, PPL, RAM, VRAM, GGUF, MoE, especulação ou bench. O que há são contagens de diffstat (ex.: 121, 93, 42, 8 linhas) e metadados do repo (180 stars, 2021‑08‑18).
- Únicos números reais do texto, todos irrelevantes para o zylos: "33 working groups", "300 community groups", *Payment Request API 1.0* (W3C Strategic Highlights, via `jettbrains/-L-`).
- **Ideias abstratas resgatáveis** (sem número algum): - *Strategy Funnel* do W3C: áreas novas viram "cards" que atravessam colunas Exploration → Incubation → Evaluation → Chartering (W3C Highlights). Serve como metáfora de pipeline para triagem de candidatos a roteador/quant, não como técnica.- *GitHub Classroom + IDE online*: pré-configuração de ambiente e OAuth com escopos de leitura em metadados/administração/código e escrita em administração/código (`integrate-github-classroom-with-an-ide.md`, `run-student-code-in-an-online-ide.md`). É só UX de provisionamento.
 - *Feedback por pull request* e *roster via CSV/LMS* (`leave-feedback-with-pull-requests.md`, `manage-classrooms.md`): controle de versão e importação em lote.
 - Uma frase que é o único argumento conceitual transferível: um MOU W3C/WHATWG diz que "duas especificações normativas distintas é geralmente nocivo" — aplicado por analogia, um único artefato canônico do modelo vale mais que forks divergentes. **Isso é analogia minha, não tese do paper.**

## (2) O que funciona na prática / o que falhou

Não há usuários de r/LocalLLaMA ou comentários no material — só documentação institucional. Nenhuma evidência empírica. O que se pode dizer com honestidade: **falhou a coleta**. O arquivo é parte 7 de 12 e veio contaminado; repetir o crawl assim gera 12 partes de ruído.

## (3) O que o zylos deveria copiar ou combinar

Sentença dura: **nada daqui**. As fontes corretas estão nas outras partes do crawl (llama.cpp, ik_llama.cpp, exllama3, KTransformers, llama-file-magic, e papers de router/speculative decoding). Enquanto isso, três pontos que são seus, do enunciado, e não do material:

1. **Roteador barato antes de tudo.** Com 56,8 B totais e ~3 B ativos, o gargalo no seu PC não é FLOPs, é bandwidth de RAM DDR5. Um roteador que decide *qual especialista/carregar ou pular* é o item de maior retorno; sem medição própria (KLD por token vs. FP‑baseline) você não sabe se o roteador está certo.
2. **Especulação com rascunho do mesmo MoE** (o próprio modelo em 2–3 bits como draft) tende a ser melhor que rascunho externo, porque compartilha o vocabulário e o KV já carregado — mas isso é hipótese a testar, não número citado.
3. **"Decompilador" de arquivo de modelo ≠ desmontar GGUF.** Separar as duas coisas: um parser/rewritter de container (layouts, tensor names, scale/min) é engenharia de formato e vale a pena em Rust; decompilar binários como *tarefa do modelo* em 4 bits é outra coisa e não é suportado por nenhuma evidência aqui.

## (4) Hype / o que não serve para o PC

- **Não serve, integralmente:** todo o material desta parte. Classroom, W3C, rosters, autograding.
- **Hype a evitar por princípio:** a ideia implícita de que "abrir e reescrever o arquivo" do modelo melhora qualidade sem re‑validação — reescrever tensores sem medir KLD/PPL só degrada.- **Sua janela real:** 23,7 GB RAM + 6 GB VRAM. Um modelo ~4 bits de 56,8 B totais fica na ordem de dezenas de GB — **não cabe**; o jogo é streaming/expert‑offload com prefetch pelo NVMe, e o risco número um do projeto é paging/thrashing travando o Windows, não a velocidade de cálculo.

**Ação:** refaça a coleta desta parte 7 filtrando por termos (router, MoE offload, speculative drafting, GGUF container). Sem isso, eu estaria inventando números — e não vou.

— claude-fable-5.2 via GhostCLI · entrada 11091 / saída 2412 tokens
