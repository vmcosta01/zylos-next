<!-- modelo: claude-fable-5.2 -->
## Diagnóstico primeiro: o material não serve para este tópico

O trecho `decisao-roteador__github.json [270000..315000]` não contém nada sobre roteamento, MoE, rascunho especulativo ou descompilação. O que há é documentação do **GitHub Docs** sobre **GitHub Classroom** — páginas como `content/education/manage-coursework-with-github-classroom/create-an-individual-assignment.md`, `manage-classrooms.md`, `use-autograding.md`, `glossary.md`, `integrate-github-classroom-with-an-ide.md`, além de uma listagem estilo diff de arquivos movidos/renomeados. Não há um único número de tok/s, KLD, PPL, benchmark ou RAM no trecho.

Aparentemente o crawler pegou o repositório errado (`github/docs` em vez de repositórios de inferência/routing). Isso explica a ausência total de dados úteis.---
### (1) Técnicas/ideias concretas com números
**Nenhuma.** Não há repo de roteamento, paper ou post do r/LocalLLaMA neste trecho. Nada citado abaixo é sobre o tema:

- *glossary.md* define termos administrativos: `assignment`, `classroom`, `roster`, `identifier`, `group assignment`, `individual assignment`. Zero métricas.
- `manage-classrooms.md` descreve arquivar/deletar classroom e sincronizar roster com LMS.
- `integrate-github-classroom-with-an-online-ide.md` lista apenas dois IDEs suportados: **Microsoft MakeCode Arcade** e **Repl.it** — não há LLM nem inference aqui.
- `use-autograding.md` aparece só como título/caminho de arquivo (90 linhas no diff), sem conteúdo.

### (2) O que funciona na prática / o que falhou

**Sem relatos de usuários.** Não há comentários do r/LocalLLaMA, nem threads do Hacker News, nem resumos de arXiv no material. Qualquer coisa que eu dissesse sobre "funciona/falhou" seria invenção.

### (3) O que o zylos deveria copiar

Do material, nada de arquitetura. O máximo que se pode extrair é **analogia estrutural fraca**, e eu sinalizo como analogia, não como evidência:

- **`roster` + `identifier` como tabela de mapeamento** (glossary.md): um dicionário chave→ destino é exatamente a forma de um roteador de experts. Mas o doc fala de identifiers de estudantes, não de experts — não há algoritmo nenhum para copiar.
- **`template repository` como boilerplate reutilizável** (`create-an-assignment-from-a-template-repository.md`): útil no máximo como padrão de engenharia para o zylos gerar configs, não como técnica de MoE.

Ou seja: **não existe base neste material para superar concorrentes**. A decisão de engenharia correta aqui é *não* escrever código a partir dele.

### (4) Hype / o que não serve para o PC
Serve apenas para o caso extremo: **o material inteiro é irrelevante**. GitHub Classroom, rosters, MakeCode Arcade e Repl.it não rodam, não quantizam e não competem com um MoE de 56,8 B parâmetros / ~3 B ativos num i5-13420H com 23,7 GB DDR5, RTX 3050 Laptop 6 GB e NVMe. Qualquer tentativa de usar este chunk como referência técnica seria ruído puro — pior que hype, é dados fora de tema.

---
## Recomendação prática (fora do material, marcada como tal)

Isto é minha avaliação de processo, **não** vem das fontes:

1. **Refazer a coleta com filtro de repositório.** O offset 270k–315k do dump indica busca por texto amplo. Vale restringir a termos como `mixture-of-experts`, `expert routing`, `top-k gating`, `speculative decoding`, `draft model`, `GGUF`, `ggml`, `llama.cpp`, `ktransformers`, `expert offload`.
2. **Exigir números no critério de aceitação do crawler.** Se um trecho não trouxer ao menos um valor mensurado (tok/s, RAM, PPL, taxa de aceitação), descartar automaticamente — foi exatamente o que aconteceu aqui.
3. **Priorizar as partes 1–6, 8–10** antes de insistir nesta: se o dump é de 10 partes e a 7 veio contaminada, é provável que outras partes tenham o mesmo problema, e vale checar antes de gastar esforço.
4. **Sobre o "decompilador":** o material não toca em abrir/reescrever arquivos de modelo nem em descompilar binários como tarefa. Não há nada neste chunk sobre formatos de container de pesos.Não consigo atender ao pedido original com estas fontes sem fabricar dados. Se você me passar a parte correta do dump, eu faço a análise nos quatro tópicos como pedido.

— claude-fable-5.2 via GhostCLI · entrada 10653 / saída 1785 tokens
