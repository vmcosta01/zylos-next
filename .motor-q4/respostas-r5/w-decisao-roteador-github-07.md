<!-- modelo: claude-sonnet-5-5 -->
## (0) Veredito primeiro: este lote é ruído, não é o tema

O trecho coletado (`decisao-roteador__github.json`, bytes 315.000–360.000, "parte 8 de 10") **não contém nada sobre roteador de decisão, MoE, quantização, especulação ou inferência local**. Ele contém duas coisas sem relação entre si:

1. Um dump de arquivos do site de documentação do próprio GitHub (`content/packages/guides/...`, `data/reusables/...`, `lib/rest/static/dereferenced/api.github.com.deref.json`, `javascripts/filter-cards.js`, etc.), com listagens de linhas deletadas ("This file was deleted") — ou seja, foi capturado o HTML de UI do github.com, não o conteúdo de um repositório.
2. O repositório **`jettbrains/-L-`**, e o "README" registrado é na verdade o texto do **W3C Strategic Highlights — September 2019** (pagamentos, EPUB 3.2, WebRTC 1.0, WebGPU/WebAssembly, JSON-LD, WPT).

## (1) Técnicas/ideias concretas com número medido**Nenhuma.** Não há um único tok/s, KLD, PPL, RAM usada, VRAM, ou nota de benchmark sobre LLMs no material. Os únicos números presentes são metadados irrelevantes:

- `jettbrains/-L-`: **180 stars**, `pushed: 2021-08-18` (fonte: `decisao-roteador__github.json`).
- Contagens de linhas de arquivos do dump de docs: 495 linhas em `lib/rest/static/dereferenced/api.github.com.deref.json`, 231 no `decorated`, 140 em `tests/unit/page.js`, etc. (fonte: mesmo JSON).Nada sobre: 56,8 B totais / 3 B ativos, roteamento de experts, 4 bits, offload SSD+RAM+GPU, "decompilador" ou rascunho especulativo. Zero menção a Qwen.

Do W3C (o único documento legível): há a menção qualitativa de "Bring the Power of the GPUs to the Web (graphics, machine learning, heavy processing), under incubation in the **GPU for the Web CG**" e do **WebAssembly** como "near-native performance, optimized load time" (fonte: `jettbrains/-L-`, W3C Strategic Highlights set/2019). Isso é padronização de navegador, não inferência local — e não traz números.
## (2) O que funciona de verdade segundo usuários / o que falhou

**Não há usuários no material.** Este slice não inclui nenhum post do r/LocalLLaMA, nenhum comentário, nenhuma thread do Hacker News e nenhum resumo de arXiv, apesar de a pergunta pedir. Portanto não posso dizer qual técnica "funciona" nem qual falhou — qualquer resposta minha aqui seria inventada. O que **falhou de forma comprovável** foi o **coletor**: ele fez varredura ampla por "github", pegou páginas de docs e de repositórios aleatórios, e ainda corrompeu o texto (o nome do repo aparece como `"jettbrains/-L-"`, provavelmente de um texto chinês/arabicizado mal decodificado, e o dump de docs veio com marcação Markdown embarcada).

## (3) O que o zylos deveria copiar/combinar

Do **conteúdo**: nada extraível. Não há como escolher entre técnicas concorrentes se o lote não traz técnicas.

Do **processo** (lição direta do fracasso acima, e é a única ação acionável deste arquivo): o zylos precisa corrigir a ingestão antes de decidir arquitetura. Concretamente, o que este arquivo prova que é necessário:
- **Filtrar por URL/host** (só repositórios e posts de discussão), rejeitando `docs.github.com`, `/login`, "This file was deleted".
- **Deduplicar** e descartar repositórios por heurística de tamanho de star + data de push (aqui: 180 stars, push 2021 → descartado imediatamente).
- **Checar densidade de termos do domínio** (tok/s, KLD, perplexity, GGUF, expert, MoE, offload) e só aceitar o arquivo se passar de um limiar — este passaria de 0% e nunca deveria ter entrado no prompt.
- **Reingestar as partes 1–7, 9 e 10** e as fontes do r/LocalLLaMA/HN/arXiv, que é onde provavelmente está o material útil; a parte 8 está perdida.

## (4) Hype / o que não serve para o PC

Este lote inteiro é "não serve". Especificamente, **descarte**: todo o material W3C 2019 (WebPayments, EPUB, WebRTC, DID, JSON-LD, WPT) e todo o dump de docs do GitHub. Nenhum deles toca i5-13420H, 23,7 GB DDR5, RTX 3050 Laptop 6 GB ou Windows 11.

Importante: **este arquivo não valida nem invalida** seu plano de misturar SSD+RAM+GPU, nem a ideia de roteador + rascunho especulativo + "decompilador". Não existe evidência aqui a favor nem contra. Se eu dissesse "copie o X porque deu Y tok/s", estaria fabricando.

**Próximo passo sugerido:** reenvie as outras partes (ou uma revarredura filtrada) e eu respondo os tópicos 1–3 com números e fontes reais. Prefiro responder "vazio" a responder com números inventados.

— claude-sonnet-5-5 via GhostCLI · entrada 10017 / saída 2217 tokens
