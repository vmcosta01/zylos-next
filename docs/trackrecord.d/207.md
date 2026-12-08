### 2026-12-08 — F42 urgentes (42.1 a 42.5) e 42.8

- **42.1/42.2** `REGRAS_DE_TRABALHO` em `zylos-empresa` (começar pelo resultado, calar sem novidade, reversível sem perguntar e sem volta só com ok, pedido vale inteiro, leitura mais provável dita, evidência ou palpite, sem bastidores, uma sugestão, títulos verbo+objetivo, nada de fora aprova), no pedido do coordenador e no de cada conversa.
- **42.3** `Autor::Fora { origem }`: novidade de PR do GitHub entra como "de fora"; rótulo no pedido do coordenador e no cockpit; nunca escolhe cartão.
- **42.4** reações (`Mensagem.reacoes`, `Loja::reagir`, `POST .../chat/:id/reagir`, `projeto.reagir`); 👀 automático do coordenador na mensagem da pessoa, retirado quando a volta dele termina; cockpit mostra e alterna.
- **42.5** `[revisao] modelo = "..."` no projeto: conversa de código (cópia git ou PR) que termina ganha revisora com modelo diferente; parecer volta ao chat da conversa e acorda o coordenador.
- **42.8** `Loja::editar`, `POST .../chat/:id/editar`, `projeto.editar_mensagem` (só quem escreveu; linha final "Editado: ...").
- Método: rascunhos gpt-6-astra e revisões claude-opus-5-5 pela GhostCLI (`delegar`), uma tarefa por pedido; testes `zylos-empresa`, `projetos_api`, `coordenador` (ponta a ponta com modelo falso).
