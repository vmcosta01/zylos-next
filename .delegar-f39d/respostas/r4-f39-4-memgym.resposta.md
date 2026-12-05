VEREDITO: reprovado

1. `src/lib.rs` — `recuperar` ignora `limite_prompt`. A spec exige "chars no prompt"; o método nunca trunca a saída pelo limite configurado, invalidando o guardrail de tokens e o sweep desse knob.
Correção: após ordenar, acumule `texto.len()` e pare quando atingir `self.knobs.limite_prompt`.

2. `src/lib.rs:239-242` — cenário 1 ("fato_antigo_sobrevive") tem `ids_sobreviventes: vec![]`. A spec diz "precisa sobreviver à poda", mas um Fato bruto sem uso é podado por design. O cenário não testa o que promete.
Correção: chame `mem.usar(id_fato)` no cenário ou mude o tipo para Preferencia/Decisao, e preencha `ids_sobreviventes: vec![id_fato]`.

3. `src/lib.rs:326-328` — teste `casamento_palavra_inteira` falha porque item 2 (dia 1) e item 1 (dia 1) empatam em sobreposição=0, recência=igual, tipo=igual, e o desempate por ID ascendente coloca o 2 antes. O algoritmo de palavras está correto, mas o teste ignora o critério de desempate.
Correção: dê ao distrator um dia menor ou tipo diferente para garantir pontuação inferior, ou ajuste o esperado para refletir o desempate real.

4. `src/lib.rs:350-357` — teste `guardrail_rejeita_knobs_extremo` falha (`rejeitado: None`). Com `dias_para_podar=0`, preferências nunca são podadas (linha 157), logo `sobreviveu_poda` fica 1.0 e tokens não mudam. Nenhum guardrail dispara.
Correção: o teste deve injetar ruído suficiente para estourar `tokens > 1.5x padrao`, ou validar um knob que realmente degrade `sobreviveu_poda` (ex.: forçar poda de itens esperados).

5. `src/lib.rs:303-310` — paridade_restart compara `antes != depois` da poda na mesma instância. Isso testa se a poda altera resultados, não se salvar+carregar preserva estado. A spec exige "salvar+carregar no meio dá o mesmo resultado".
Correção: recupere com a memória original, salve, carregue numa nova instância, recupere novamente e compare os dois vetores.

6. `src/sweep.rs:43-68` — a suíte não discrimina knobs: `limite_prompt` nunca é lido; `peso_recencia` e `peso_tipo` variam pouco entre cenários pequenos; `usos_para_promover` só afeta um cenário já calibrado pro default. Nota fica travada em 0.9833.
Correção: adicione cenários sensíveis a cada knob (ex.: muitos itens para testar limite, tipos variados para peso_tipo, dias variados para recência).

7. `Cargo.toml` / workspace — arquivo `Cargo.toml` da crate não foi fornecido. Não há como verificar `version.workspace = true`, `lints.workspace = true`, deps ou `[[bin]]`.
Correção: inclua o `Cargo.toml` completo na entrega.