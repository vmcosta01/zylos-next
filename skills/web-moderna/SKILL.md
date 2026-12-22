---
name: web-moderna
version: "1.0.0"
author: zylos
origem: GoogleChrome/modern-web-guidance (ideia; guias lidos sob demanda, F65.19)
license: CC-BY-4.0 (guias de terceiros, com crédito) / skill do zylos
description: Antes de construir interface web, busca só o guia atual necessário (HTML/CSS/JS no cliente) e exige plano B para cada recurso novo.
metadata:
  zylos:
    tags: [web, html, css, acessibilidade, f65]
    related_skills: [design-system-author, testing-checklist-author]
---
# Web moderna

## Quando usar

Acione esta skill no começo de qualquer trabalho com interface web:

- HTML, CSS ou JavaScript executado no navegador do usuário;
- padrões que mudam rápido na plataforma: diálogos, modais e popovers, tabelas responsivas, modo escuro, formulários e validação, animações ligadas à rolagem, transições de visualização, posicionamento por âncora, consultas de contêiner, datas e fusos horários, sanitização de HTML, acessibilidade e métricas de carregamento (LCP, INP, CLS).

Não acione para: backend (bancos de dados, ORMs, rotas de API), infraestrutura e scripts (CI/CD, Docker, Git, Python/Go) ou tarefas de ferramenta sem lógica de interface (renomeações, configuração de bundler, testes). Na dúvida, aplique: o custo é uma leitura rápida; o erro é escrever código obsoleto.

## Como buscar só o guia necessário

1. Converta a intenção do usuário em uma consulta de 2 a 5 palavras em inglês, nomeando o elemento de interface (`confirmation dialog`, `responsive data table`, `date picker input`). Sem nomes de frameworks nem de arquivos do projeto. Um recurso por consulta; tarefas com vários recursos viram várias consultas.
2. Abra o índice público de guias (endereço em Referências).
3. Escolha o guia que casa com a consulta e leia apenas esse arquivo, pelo conteúdo bruto (molde do endereço em Referências, trocando `<area>/<guia>`).
4. Nunca baixe nem clone o repositório inteiro: um guia por recurso e nada além dele.
5. Nada de `npx`: o zylos não roda Node para isto; a busca é leitura de página, não instalação de pacote.
6. Os guias estão em inglês; releia o trecho relevante antes de levar as decisões para o código.
7. Se nada casar depois de reformular a consulta uma vez, siga sem guia e registre isso na entrega.

## Regras ao aplicar

- Use o recurso padrão atual indicado pelo guia; adapte ao framework do projeto sem tirar o recurso moderno.
- **Plano B obrigatório:** todo recurso novo da plataforma sai com alternativa funcional para navegador sem suporte: `@supports` no CSS, detecção de recurso no JS (`if ('showPopover' in HTMLElement.prototype)`) ou caminho degradado. Recurso sem plano B não é entregue.
- Confira o suporte Baseline do recurso antes de confiar nele; se o guia pede um fallback, o fallback entra no código.
- Acessibilidade primeiro: teclado, foco, papéis/ARIA e contraste fazem parte do recurso, não são retoque final.
- Não acrescente recursos que ninguém pediu: o guia serve para fazer melhor a tarefa, não para aumentar o escopo.

## Entrega

Toda resposta ou PR que se apoiou em guias fecha com dois blocos:

**Guias usados**
- `<nome do guia>`: link do arquivo bruto lido

seguido desta linha de crédito, sem alteração:

"Contém orientação adaptada de GoogleChrome/modern-web-guidance, licença CC BY 4.0." (com o link da licença que está em Referências)

**Plano B**
- `<recurso novo>` → `<alternativa>` (uma linha por recurso usado)

Sem guia aplicável? Escreva "nenhum guia aplicável" e omita os dois blocos.

## Referências

- Índice de guias: https://github.com/GoogleChrome/modern-web-guidance/tree/main/skills/modern-web-guidance/guides
- Molde do guia bruto: `https://raw.githubusercontent.com/GoogleChrome/modern-web-guidance/main/skills/modern-web-guidance/guides/<area>/<guia>.md`
- Licença dos guias: https://creativecommons.org/licenses/by/4.0/

## Checklist final

- [ ] Li só o(s) guia(s) dos recursos desta tarefa
- [ ] Apliquei o recurso moderno, adaptado ao framework sem removê-lo
- [ ] Todo recurso novo tem plano B funcional (`@supports` ou detecção de recurso)
- [ ] Suporte Baseline conferido e fallbacks do guia respeitados
- [ ] Acessibilidade conferida: teclado, foco, ARIA e contraste
- [ ] Blocos "Guias usados" e "Plano B" presentes na resposta ou PR
- [ ] Linha de crédito CC BY 4.0 copiada sem alteração quando houve guia
