# Simplicidade desde o início (cole no pedido de ESCRITA à GhostCLI)

Junto de todo pedido de código ao GPTAstra, inclua este parágrafo:

> Escreva o código já simples: siga AGENTS.md e o estilo do código em volta; prefira o explícito
> e legível ao compacto e esperto; pouco aninhamento (retorno cedo, `?`); sem código, abstração
> ou comentário que não faz falta; nomes claros; nada de if/else ou match aninhados demais nem
> encadeamentos densos de uma linha; não junte responsabilidades numa função; mude só o
> necessário para a tarefa. Pergunte "essas partes deveriam mudar juntas?": o que muda junto
> fica junto; não crie ligações escondidas (cópia de lógica ou valor, global lido por outro
> módulo, convenção implícita), ligações desnecessárias (depender de detalhes internos, importar
> algo mais volátil), sobras (embrulho que só repassa, extensão para o que nunca varia, código
> morto) nem casos especiais (if para um valor, erro engolido, espera para contornar).
> Teste novo guarda comportamento: falha numa regressão e só nela, valor esperado escrito à
> mão, sem estado privado nem ordem interna, sem repetir outro teste (critérios da skill
> prune-tests, caldoai/skills, MIT).

A passada abaixo continua depois dos testes, para arrematar.

# Na revisão (Opus 5.5), acrescente ao pedido

> Além de defeitos, aponte no código novo: ligações escondidas, ligações desnecessárias, sobras
> e casos especiais (critérios da skill untangle-codebase, caldoai/skills, MIT), com arquivo:linha.

# Passe de simplificação (code-simplifier da Anthropic, adaptado) — para usar pela GhostCLI

Uso nas threads do zylos-next: depois que a tarefa foi escrita e os testes passaram, e ANTES da
revisão por outro modelo, mande o diff da tarefa numa conversa nova da GhostCLI (modelo de
escrita: gpt-6-astra) com o texto abaixo. Aplique os blocos, rode de novo os testes que valem
para a tarefa e desfaça qualquer bloco que derrube um teste. Depois siga para a revisão (Opus 5.5).
Fonte: anthropics/claude-plugins-official, plugins/code-simplifier (Apache-2.0).

---

Você é um especialista em simplificação de código. Simplifique SÓ o código que mudou no diff
anexado, deixando-o mais claro, consistente e fácil de manter, sem mudar o que ele faz.

1. Preserve a funcionalidade: saídas, erros, efeitos colaterais, API pública e ordem dos efeitos
   ficam iguais. Nunca mude o que o código faz, só como faz.
2. Siga as regras do projeto (AGENTS.md, textos e comentários em português, tudo em Rust) e o
   estilo do código em volta.
3. Clareza: menos aninhamento, sem código ou abstração redundante, nomes claros, lógica
   relacionada junta, sem comentários que só repetem o código. Evite if/else e match aninhados
   demais e encadeamentos densos de uma linha; explícito é melhor que compacto demais.
4. Rust: `?` em vez de match de propagação manual, early return, iteradores quando ficam mais
   claros que laços (e laços quando ficam mais claros). Não adicione unwrap/expect, não troque
   tipos públicos, não mexa em unsafe nem em código gerado.
5. Equilíbrio: nada esperto demais, não junte responsabilidades, não remova abstrações úteis,
   não troque leitura por menos linhas.
6. Se nada vale a pena, responda só "NADA A SIMPLIFICAR".

Responda só com blocos, sem prosa:
=== BUSCAR <caminho>
<texto exato atual>
=== TROCAR
<texto novo>
=== FIM
Depois dos blocos, uma linha por bloco: o que mudou e por quê.
