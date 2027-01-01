# zylos-decisor

Decisor trocável (F77): escolhe entre opções fixas e devolve a probabilidade de cada uma; entra em modo sombra.

## O que tem dentro

- `chat`: Decisor que usa um modelo de conversa comum para devolver probabilidades.
- `especialistas`: Um decisor por ponto sobre um geral (F77.11): o mesmo modelo base com um adaptador para cada ponto em que o adaptador venceu a comparação.
- `exemplos`: Exemplos inventados, rotulados por modelos fortes, para treinar o decisor (F77.5).
- `exemplos_textos`: Textos dos pedidos aos modelos que criam e aos que rotulam exemplos (F77.5).
- `portao`: Portão de decisão: compara o decisor com a regra atual, por ponto.
- `previsao`: Notas cruas de um modelo fora do zylos, calibradas para comparar versões (F77.7).
- `registro`: Registro de decisões reais e desfechos, para treino do decisor.
- `sombra`: Decisor em modo sombra: registra o que teria decidido, sem aplicar.

## Testar

```sh
cargo test -p zylos-decisor
```

## Documentos

- [Runbook: decisor em sombra (`crates/zylos-decisor`, F77.1-77.5, 77.7, 77.10 e 77.11)](../../runbooks/rb-zylos-decisor.md)
- [Runbook: memória, fatos, perfil, notas, sincronização (zylos)](../../runbooks/rb-zylos-memoria-do-bot.md)
- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](../../runbooks/rb-zylos-modelos-e-gasto.md)
