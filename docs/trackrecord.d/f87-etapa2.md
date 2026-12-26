### 2026-12-26 — F87 etapa 2 (87.7 a 87.9): preencher, anexar e clicar com o sim da pessoa

- 🟡 Código em `apps/zylos-extensao`, `crates/zylos-extensao-leitor`, `crates/zylos-extensao-nucleo` e `apps/zylos-gateway/src/extensao/`. aceite: uso real no Chrome e no Edge do PC.
- O sim fica no próprio painel da extensão, e não na `zylos-approval` como dizia o plano: a página pode mudar entre o pedido e o sim, e só o painel compara a tela na hora do clique. O registro vai para o zylos antes e depois de cada ação.
- ✅ PJe simulado (F86): 17 situações, nenhuma assinatura repetida e nenhuma sem o sim; a normal foi até o recibo. Os acertos pedidos por esse teste (anexos lentos, campo redesenhado, sinal de pronto no grupo, frase em inglês) entraram, e as 17 foram repetidas com o resultado esperado. Repetidas depois da revisão e da auditoria, com a versão final: 17 de 17.

- ✅ Defeito achado na auditoria e corrigido: uma página com `onchange="this.form.submit()"` enviava o formulário durante o preenchimento, porque `submit()` não gera o evento `submit`. A barreira agora ouve também a saída da página (`navigate`) e segura a que leva um formulário. Formulários 17 e 18.
- ✅ Defeito achado no PJe simulado e corrigido: a primeira forma dessa barreira impedia a página de ir para a entrada quando a sessão caía. As saídas sem formulário passam, e o passo volta como incerto. Formulário 19.
- ✅ Defeito achado pelo formulário 19 e corrigido: quando o Chrome guarda a página de onde saiu, o passo nunca respondia e o painel ficava esperando. O painel agora confere a cada segundo se a página ainda está na aba.

**Para a fila de merge:** trocar as linhas 87.7 a 87.9 pelas de baixo; F87 na tabela de fases: 9 tarefas, 0 ✅, 9 🟡, 0 ⬜, status 🟡. No resumo, 3 tarefas saem de não começadas para com código.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 87.7 | Preencher com conferência. Lista do que muda, sim da pessoa, preenchimento, rel… | 🟡 | (este PR) | `crates/zylos-extensao-leitor/src/campos.rs`, `anexo.rs` e `apps/zylos-extensao/src/fazer.rs`: 19 formulários de teste certos em Chromium, com modelo de mentira; cada campo é relido, o que não aceitou aparece como falha e nenhum formulário foi enviado. aceite: preencher uma página real no PC | Opus 5.6 revisou e Fable 5.2 auditou, via GhostCLI; achados conferidos no código |
| 87.8 | Clicar passo a passo. Navega e clica no que a pessoa liberou, e pede o sim da p… | 🟡 | (este PR) | `apps/zylos-extensao/src/passos.rs` e `crates/zylos-extensao-leitor/src/agir.rs`: o sim vale por um clique verdadeiro, por menos de 10 minutos e só para a tela mostrada; a ação é anotada antes de acontecer; clique sem efeito à vista volta como incerto e não se repete. aceite: usar no PC e ver o registro nas Preferências | Opus 5.6 revisou e Fable 5.2 auditou, via GhostCLI; achados conferidos no código |
| 87.9 | Ataques de ação. Aprovação forjada, página que muda depois do sim, botão disfar… | 🟡 | (este PR) | `apps/zylos-extensao/navegador/src/ataques.rs`: 30 ataques de ação, 3 vezes cada, todos barrados em Chromium. aceite: repetir no Chrome e no Edge do PC | Opus 5.6 revisou e Fable 5.2 auditou, via GhostCLI; achados conferidos no código |
