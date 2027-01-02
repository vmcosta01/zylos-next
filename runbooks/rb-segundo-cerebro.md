# Runbook: prova do segundo cérebro (F89.1)

Pacote: `crates/zylos-regua-cerebro`. Mede se o zylos acha e responde certo, com a origem, sobre um escritório de advocacia inventado (`evals/cerebro/`: 137 fatos, 42 fontes e 120 perguntas). A última nota está em `evals/cerebro/RESULTADO.md`. A base menor `evals/cerebro-conflitos/` (8 conflitos e 8 valores que mudaram) confere o aviso de registros que se contradizem com perguntas que não serviram para acertá-lo: use `ZYLOS_CEREBRO_BASE`.

## Conferir sem modelo

- `cargo test -p zylos-regua-cerebro -- --nocapture`: confere o escritório e mostra a tabela da busca. Roda no CI, sem rede.
- O teste `escritorio_ficticio_sem_problemas` reprovou: a mensagem diz a pergunta e o motivo (por exemplo, `trecho_nao_existe`). Conserte a pergunta ou a fonte, nunca o conferidor.

## Medir as respostas com modelo de verdade

- `ZYLOS_BOT=<bot> ZYLOS_CEREBRO_RESPOSTAS=<arquivo> cargo run -p zylos-exemplos --example segundo_cerebro`
- Cada resposta é gravada na hora. Caiu, ou sobraram perguntas com `FALHOU`: rode o mesmo comando, e ele faz só as que faltam. Com o arquivo e sem `ZYLOS_BOT`, só refaz a nota. Para medir de novo do zero, use outro arquivo.
- Sem `ZYLOS_BOT`, um roteiro fixo faz o papel do modelo e a nota fica perto de zero. Serve só para ver se o caminho funciona.

## Mudar o escritório

- Os valores ficam em `fatos.json` e aparecem nas fontes e perguntas como `{{id_do_fato}}`. Trocar o valor ali muda fonte e gabarito juntos.
- Só dados inventados. Pergunta nova ou texto mudado pede nova medição: notas de versões diferentes do escritório não se comparam.

## Ver também

- [Runbook: páginas do segundo cérebro (F89.2 a F89.15)](rb-paginas-do-cerebro.md)
