# Runbook: decisor em sombra (`crates/zylos-decisor`, F77.1-77.4)

## Para que serve

Um modelo pequeno ("decisor") observa seis pontos de decisão do zylos (roteador, juiz, detector de injeção, triagem de mensagens, triagem de PRs e risco de comando) e grava o que teria escolhido ao lado da escolha das regras. As regras continuam decidindo. Com os desfechos reais anotados, o portão compara o decisor com as regras (acerto e calibração) antes de qualquer troca. Detalhes em `docs/decisor.md`.

## Configuração

- `ZYLOS_DECISOR=sombra` no gateway liga a observação. Sem isso, nada roda e nada é gravado.
- `ZYLOS_DECISOR_BOT` escolhe o bot cujo cérebro responde (padrão `decisor`); o modelo é o do `bot.toml` dele. Os nomes mudam: `zylos-cli provedores modelos ghostcli` mostra os que o provedor oferece hoje; escolha um pequeno e barato.
- Registros: arquivos `decisor-AAAA-MM-DD.jsonl` na pasta de dados `decisor`. O estado de cada caso passa pela máscara de segredos e dados pessoais antes de sair da máquina.

## Comandos

- `zylos decisor portao`: placar por ponto (acerto, Brier, calibração) e veredito (poucos dados, manter, trocar, só opinião).
- `zylos decisor exportar`: grava treino, validação, manifesto e descartes para treinar o próximo decisor.

## Problemas comuns

- **Nenhum arquivo aparece.** Confira `ZYLOS_DECISOR=sombra` e se o bot do decisor existe; sem cérebro o gateway segue sem a sombra.
- **Muitos casos com `erro`.** O modelo demorou mais de 60 s ou respondeu fora do formato. A sombra atende até 8 casos ao mesmo tempo e descarta o excesso quando a fila de 256 enche, sem atrasar o caminho principal.
- **O portão diz "poucos dados".** Faltam desfechos anotados: são precisos ao menos 200 casos com desfecho por ponto.
- **Pontos de segurança.** Juiz, injeção e risco de comando nunca passam a ser decididos só pelo decisor: o veredito máximo ali é "só opinião".
