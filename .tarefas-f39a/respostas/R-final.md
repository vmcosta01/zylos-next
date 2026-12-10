Conformidade: a implementação atende à F39.25 (segunda tentativa literal, fallback arquivado) e ao break-even (zona 80-90% com `compactar_compensa`, sem bloquear compactação obrigatória acima de 90%).

[alta] lib.rs:5063 — A guarda `textos.is_empty()` impede que o bloco de resumo execute quando há textos para resumir. O código original já tinha esse bug (ou é um truque muito obscuro), mas com a segunda chamada a `resumir` dependendo de `&textos`, se `textos` estiver vazio o fluxo inteiro de F39.25 nunca roda. Verifique se não deveria ser `!textos.is_empty()`. — BUSCAR `if let (Some(r), Some(i), false) = (&self.resumidor, primeiro, textos.is_empty())` / TROCAR `false` por `!textos.is_empty()` (se for erro).

[alta] lib.rs:5147 — `compactar_compensa` usa `e.gasto.chamadas_modelo` como proxy de passos restantes. Se houver chamadas de modelo fora do laço principal (ex.: inicialização, fallback), `chamadas_modelo` será maior que o número de passos executados, subestimando os passos restantes e impedindo a compactação preventiva indevidamente. — BUSCAR `e.gasto.chamadas_modelo` / TROCAR pelo contador real de passos do laço ou documentar a premissa estrita.

[media] lib.rs:5085 — `f_opt` é sobrescrito com `f2` na segunda tentativa. Se a segunda também falhar (`aceito == None`), o log de compactação registrará apenas a fidelidade da segunda tentativa, perdendo o diagnóstico da primeira. — BUSCAR `f_opt = Some(f2);` dentro do bloco `if aceito.is_none()` / TROCAR por guardar ambas ou manter `f_opt` com a pior/primeira para auditoria.

[media] laco.rs:863 — O teste `resumo_ruim_ganha_segunda_tentativa_literal` depende de comportamento estocástico do mock `Roteiro`: assume que o primeiro resumo perderá demais e o segundo passará. Se o `Roteiro` consumir as respostas em ordem diferente devido a mudanças no laço, o teste passa falso ou falha intermitentemente. — Adicionar assertivas intermediárias ou usar um mock determinístico por chamada.

[baixa] lib.rs:5222 — O prompt literal pede "até 400 palavras", mas o teto de caracteres é 3200. Em português, 400 palavras podem facilmente ultrapassar 3200 caracteres (média ~6-7 chars/palavra com espaços = ~2800, mas com trechos literais de caminhos/JSON pode estourar e podar no meio de uma frase). — Ajustar o teto para 4000 ou alinhar palavras/caracteres.

— claude-opus-5-5 via GhostCLI · entrada 4363 / saída 667 tokens