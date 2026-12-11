# Pedido: segunda versão da seção C (itens F53.x)

A versão atual da seção C (abaixo do material) deixou de fora pontos que o material cobre e que o
coordenador pediu atenção especial. Reescreva a seção C completa, com as mesmas regras do pedido original
(o que construir, como em Rust/Kotlin mínimo, por quê com âncora, esforço P/M/G, prioridade P0/P1/P2,
como medir), entre 10 e 15 itens, ordenados por prioridade, no máximo ~1800 palavras. Incorpore:

1. **Fonte da árvore por serviço de acessibilidade no aparelho** (como o Portal do mobilerun e o helper do
   Artemis): app Android mínimo em Kotlin (só acessibilidade, permitido pelo plano do zylos) que entrega a
   árvore sem depender do `uiautomator dump`, com timeout por leitura e último snapshot marcado como
   "degradado". Avalie se isso deve ser P0 frente a simples retentativas do dump: no zylos a falha (a) é
   persistente nas telas que animam, não intermitente.
2. **Digitação/limpeza por IME próprio** (Portal: commitText + clear com conferência antes/depois), e o
   `focus_and_clear_text` / `erase` do mobile-use, comparados com a limpeza por keyevents.
3. **Esperar a tela assentar** antes/depois de agir, como o mobile-use e outros fazem (se o material
   mostrar como).
4. **Responder perguntas pelo texto, não pela imagem** (extrator de dados como o Hopper/Outputter do
   mobile-use, ou o par rótulo-valor), ligado à falha (b).
5. **Harness do android_world** para rodar as 116 tarefas contra o zylos (como as tarefas são criadas,
   rodadas e pontuadas, pelo material), como item de medição.
6. Cuidado com o item do verificador por adb: o agente do zylos não tem shell livre (decisão de
   segurança) e um verificador que conhece o comando de checagem de cada tarefa do benchmark mede o
   benchmark, não o agente. Reformule para algo que funcione em tarefa nova (por exemplo, o verificador
   exigir evidência na tela lida por texto antes de aceitar "concluído"), ou explique por que mantém.

Depois dos itens, inclua uma linha curta dizendo o que mudou em relação à versão anterior.
