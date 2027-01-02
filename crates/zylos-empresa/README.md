# zylos-empresa

Empresa de agentes do zylos: organograma com cargos e chefes, quadro de tarefas, orçamento por mês, plano do chefe, catálogo de personas e enxame (votação e debate).

## O que tem dentro

- `antes_de_desistir`: 79.12: antes de desistir, a conversa consulta o que o projeto já sabe.
- `bots_prontos`: Catálogo de bots prontos: bots completos que o zylos já traz instalados ou prontos para instalar, inspirados nos bots dos concorrentes e reescritos do zero para o zylos.
- `checkins`: Check-ins proativos do coordenador por regra (F35.5).
- `conselho`: Conselho multiprovedor com quórum, limite por provedor e divergência registrada.
- `conselho_formato`: F44.10 — Formato fixo do conselho de revisão (amplia a 34.11): revisores com papéis fixos, cada um num modelo diferente do autor; cada parecer traz exatamente 3 mudanças com citação exata do texto revisado, antes/depois e custo, e uma lista do que não fazer.
- `duplicado`: Detecção de trabalho duplicado: itens do plano no título e na descrição, ação pedida pelo título e comparação de títulos sem item do plano.
- `enxame`: Enxame: vários bots sobre a mesma pergunta.
- `estagnacao`: Mensagem sem resposta: acha a última que espera resposta e decide quando cutucar.
- `indice_chat`: F39.43: o lugar de cada mensagem no `chat.jsonl`, para abrir uma conversa longa lendo só o trecho pedido.
- `ordens`: Ordens permanentes do coordenador: quantas conversas manter abertas, abrir a próxima do plano quando uma acaba, um só resumo quando todas acabam, com pausa e limite de gasto.
- `papeis`: Modelos por papel de um projeto (79.11): quem escreve, quem revisa, quem audita e quem faz tarefa simples, cada um com a lista em ordem de preferência.
- `pendencias`: Caixa do que só a pessoa pode fazer, por projeto (F79.7).
- `personas`: Catálogo de personas prontas para ocupar cargos.
- `precisa_de_mim`: F44.11 — Resumo "o que precisa de mim" em três listas (formato do 31.6 e da tela 43.11): a quem devo resposta, o que espera minha decisão e o que mudou.
- `projeto`: Projeto (F31): a empresa com chat.
- `questionario`: F45.14: todo projeto começa com o mesmo questionário curto (voz, regras, o que é pronto, público e o que nunca fazer), gravado na pasta do projeto e perguntado uma vez só.
- `recados`: Recados entre projetos do mesmo dono (79.13): o coordenador escreve, a pessoa aprova o texto exato num cartão e só então ele chega.
- `registro`: Registro tipado do projeto, só de acréscimo (F40.6).
- `relatorio`: Relatório semanal da empresa (F25.1h): o que foi feito, o que espera aprovação, o que falhou, o gasto da semana contra o orçamento e o avanço de cada meta.
- `versao`: Versão de um assunto da memória: o sha256 (16 primeiros hexadecimais) do conteúdo lido.
- `worktree`: Worktree por conversa (F31 31.8): cada conversa de um projeto ligado a um repositório git trabalha numa cópia própria (`git worktree`), num ramo só dela, e assim duas conversas não pisam nos arquivos uma da outra.

## Testar

```sh
cargo test -p zylos-empresa
```

## Documentos

- [Runbook: projetos com coordenador (zylos)](../../runbooks/rb-zylos-projetos.md)
- [Runbook: conversa no cockpit e CLI (zylos)](../../runbooks/rb-zylos-chat.md)
- [Runbook: especificar antes de programar (zylos)](../../runbooks/rb-zylos-spec.md)
- [Runbook: memória, fatos, perfil, notas, sincronização (zylos)](../../runbooks/rb-zylos-memoria-do-bot.md)
