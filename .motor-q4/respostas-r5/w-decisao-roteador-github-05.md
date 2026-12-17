<!-- modelo: claude-opus-5-5 -->
## Aviso importante antes de responder

O material enviado (`decisao-roteador__github.json`, bytes 225000–270000) **não contém nada sobre roteamento de decisão, rascunho especulativo, MoE, quantização ou decompilação**. É documentação do próprio produto GitHub. Responder aos 4 tópicos com "técnicas e números medidos" exigiria inventar dados, o que você proibiu explicitamente. Abaixo, portanto, o que existe de fato, marcado por fonte.### 1) Técnicas/ideias com número medido**Nenhuma.** Números de velocidade (tok/s), KLD, PPL, benchmark ou RAM: zero ocorrências no trecho. O conteúdo é composto só de:
- `content/discussions/managing-discussions.md`, `content/discussions/quickstart.md`, `content/discussions/moderating-discussions.md` — fixar/desafixar discussão, travar conversa, converter issue→discussion, categorias (fonte: `decisao-roteador__github.json`).
- `content/education/guides.md`, `content/education/index.md`, `content/education/work-with-github-classroom/*.md` — Classroom: MakeCode Arcade, Repl.it, `.github/settings.yml` via Probot Settings app, LTI, trabalho em grupo (mesmo arquivo).
Não há nem um repo de ML, nem um post do r/LocalLLaMA, nem um resumo de arXiv neste fatia.

### 2) O que funciona na prática segundo usuários
Não há usuário nenhum no trecho — nenhum comentário do r/LocalLLaMA, nenhum HN. Os únicos fatos verificáveis são de docs, e são irrelevantes para o zylos:
- Import de roster via LTI 1.0/1.1 **testado** com Canvas, Google Classroom, Moodle e Sakai; **não suportado** Blackboard ou Brightspace (`connect-a-learning-management-system-to-github-classroom.md`).
- Moodle precisa ser versão 3.0+ (mesmo arquivo).
- MakeCode Arcade "does not support multiplayer-editing" para trabalhos em grupo (`about-using-makecode-arcade-with-github-classroom.md`).- Discussions são beta; máx. 4 discussões fixadas (`managing-discussions.md`).
Nada disso foi testado por usuários reais, e nada disso serve para inference local.

### 3) O que o zylos deveria copiar
**Não há base para recomendar técnica nenhuma a partir deste arquivo.** Qualquer coisa que eu escrevesse aqui ("copie roteador X", "aceite especulação com KLD tal") seria fabricação. O que dá para fazer de útil:

- **Tratar isto como bug de pipeline de coleta.** O byte range 225000–270000 capturou o repo de docs do GitHub (`github/docs`), não material sobre o tema. Sugeriria: filtrar por palavra-chave do tema (router, MoE, expert, speculative/draft, offload, mmap, GGUF, safetensors), descartar arquivos `content/**` de docs, e exigir que cada chunk tenha ≥1 número ou ≥1 repo real para entrar no prompt.
- **Métricas que vale exigir das outras 9 partes** (isto é plano de medição, não achado do material): tok/s de decode com o expert ativo em VRAM vs. offload; taxa de aceite do rascunho; KLD/PPL na versão ~4 bits vs. baseline; pico de RAM com mmap+SSD; latência de troca de experts entre NVMe e RAM; sobreposição de janelas PCIe.
- Sobre "abrir/reescrever o arquivo do modelo": o tema é acessível, mas **nenhum repo no material trata disso**. Não vou citar nada.

### 4) Hype / o que não serve para o seu PC
- O arquivo inteiro, 100% dele, não serve: é documentação de Classroom e Discussions. É "hype" no sentido literal de ruído que entrou por erro de indexação.
- Não existe, aqui, nenhuma promessa grandiosa para desmontar — o perigo real neste lote não é hype, é **ausência de sinal**. Consumir 225 KB de texto inútil num prompt de 700 palavras de resposta custa contexto e empurra para fora as partes que talvez tenham dados bons (1–5, 7–10).

**Próximo passo concreto:** me passe as partes 1–5 e 7–10 (ou só os chunks que sobrevivam ao filtro acima), e eu faço a síntese nos 4 tópicos com fonte e número para cada afirmação. Se o material realmente não trouxer números em nenhuma parte, a resposta honesta continua sendo "não há evidência", e o caminho passa a ser você medir no i5-13420H/3050, não copiar.

— claude-opus-5-5 via GhostCLI · entrada 10922 / saída 1818 tokens
