<!-- modelo: claude-sonnet-5-5 -->
## Aviso inicial (necessário antes dos tópicos)
O material que chegou (`edicao-conhecimento__hn.json`, "parte 1 de 1") tem **3 itens**, todos títulos de HN sem corpo, sem repositórios de quantização, sem posts de r/LocalLLaMA e sem resumos de arXiv — apesar de o escopo anunciado incluir essas fontes. **Nenhum item traz um único número medido** (velocidade, KLD, PPL, benchmark, RAM). Não vou fabricar números para preencher as lacunas; abaixo separo o que está no material do que é raciocínio meu, rotulado.## (1) Técnicas/ideias que aparecem no material

- **`ramongougis/sublock` — "Show HN: Sublock: Concept-Pair Activation Steering for Deception Reduction in AI"** (HN, 2 pontos, 2026-12-11). Único item pertinente ao tema. Pelo próprio título: *steering* de **ativações** com **pares de conceitos** (eixo oposto), aplicado em tempo de inferência, alvo: reduzir engano. Isso é a família "edição/controle de conhecimento sem retreinar", mas **o registro não traz métrica nenhuma** — nem KLD, nem PPL, nem velocidade, nem RAM.
- "Open Source AI with Vinod Valloppillil and Bob van Luijt (Weaviate)" (HN, 5 pontos, 2024-01-23): entrevista/bate-papo, sem conteúdo técnico no registro.
- "My startup functional equivalent, mapping human impacts on the ocean" (HN, 22 pontos, 2008): fora do tema.
- Sobre **roteador**, **rascunho especulativo** e **"decompilador"**: o material é **mudo**. Não há nada sobre nenhum dos três.
## (2) O que funciona / o que falhou segundo usuários

Não há como responder com base neste corpus: **não existe um único relato de usuário** nele. O único sinal é fraco e vai na direção contrária — Sublock tem **2 pontos** e nenhum registro de discussão, ou seja, **nenhuma tração documentada** e nenhuma validação independente no material.

O que falhou de verdade, aqui, foi o **processo de coleta**, não a técnica: a busca devolveu itens irrelevantes e um item de 2008 sobre impactos oceânicos. Tratar como falha da ferramenta, não como "a comunidade não tem nada".

## (3) O que o zylos deveria copiar/combinar
Sendo direto: **com este material, não há nada copiável.** O que dá para extrair é pouco:- *(inferência minha a partir do título, não dado)* A única ideia aproveitável é **intervir em ativações em vez de mexer em pesos**. Isso combina bem com o seu "modelo de decisão/roteador": um vetor de direção é barato em RAM/VRAM, não adiciona parâmetros, e é aplicável só nos tokens que o roteador marcar — bom para um alvo com ~3B ativos. Mas **não existe evidência de qualidade** no material para sustentar isso no seu caso.
- **Antes de qualquer decisão de arquitetura, reexecute a coleta** com termos que retornem artefatos: nomes de ferramentas de quantização/offload, `site:reddit.com r/LocalLLaMA` + termos de offloading de MoE e de experts em RAM, e arXiv por tema. E defina os números que importam para o seu alvo: **tokens/s** (experts em VRAM vs RAM vs NVMe), **pico de RAM**, **latência de primeiro token**, e degradação medida por **KLD vs FP16** e **PPL** — porque é assim que se compara "melhor que as existentes" de forma não-hype.
- *(cálculo meu sobre o seu contexto, não medida do material)*: 56,8 B totais em ~4 bits ≈ **~28–32 GB só de pesos**, contra **~30 GB** somando 23,7 GB RAM + 6 GB VRAM — e ainda faltam Windows, KV cache e contexto. Ou seja, **o orçamento não fecha com folga**, e isso é restrição de projeto antes de qualquer técnica de edição de conhecimento.
## (4) Hype / o que não serve para o PC

- **Descarte o material inteiro** como fonte de decisão. Ele não sustenta nenhuma afirmação sobre o seu alvo.
- **"Melhor que todas as existentes"** sem linha de base numérica é definição de hype; nada no material define o critério.
- **Não trate Sublock como validado**: 2 pontos, um repositório, zero métricas replicadas. Vale como *pista de leitura*, não como resultado.
- Não dá para dizer nada sobre decompilação de binários nem sobre rascunho especulativo a partir deste arquivo — se você quer esses componentes, são buscas à parte.
Se quiser, eu reescrevo a lista de consultas de coleta (com fontes-alvo e termos específicos para MoE offload e quantização em hardware restrito) para a parte 1 voltar a trazer material utilizável.

— claude-sonnet-5-5 via GhostCLI · entrada 578 / saída 2695 tokens
