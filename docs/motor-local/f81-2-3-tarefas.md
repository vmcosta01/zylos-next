# F81.2, F81.3 e F81.5: alarmes do motor (Fase 2 do plano do nosso Qwen4)

Plano aprovado: [`plano-qwen4-conselho-2026-12-23.md`](plano-qwen4-conselho-2026-12-23.md), Fase 2.
Entrega da fase: dois testes que reprovam um erro plantado de propósito.

| # | Tarefa | Aceite | Estado |
|---|--------|--------|--------|
| 1 | `zylos-bancada::alarme` (81.2): compara duas execuções gulosas (32 palavras mais prováveis por passo) e dá passou / aviso / reprovado. Limites iniciais do nvguard: diferença de logit > 8, KL do começo > 0,01, KL média > 0,1, menos de 80% de palavras em comum, texto que se separa antes da 8ª palavra, repetição, velocidade 7% menor, memória 256 MB maior. Aviso na metade do limite. | testes de unidade com cada motivo | feito (9 testes) |
| 2 | `zylos-bancada::conversa_limpa` (81.3): mesma pergunta em duas conversas seguidas dá a mesma resposta; versão com uma conversa intrusa no meio. | gerador de brinquedo limpo passa, vazado reprova | feito (6 testes; revisado pelo Opus 5.5) |
| 3 | Teste com a miniatura do gabarito (`zylos-gabarito`, só como dependência de teste): duas execuções da mesma versão passam sem aviso; pesos comprimidos de propósito (2 bits por linha) são reprovados; uma miniatura que esquece de zerar o estado entre conversas é reprovada pela conversa limpa. | feito: `tests/alarmes_miniatura.rs`, 5 testes; a compressão de 2 bits é reprovada (a resposta muda já na 1ª palavra) e a sobra entre conversas é pega pela conversa intrusa |
| 3b | Ligar os alarmes a um servidor de verdade: `capturar` faz as perguntas ao `llama-server` e repete cada uma depois de outras conversas; `alarme` compara duas capturas. | feito (29/12): com o llama-server b13494 e um modelo pequeno de pesos sorteados, a mesma versão passa (diferença 0) e a comprimida a 2 bits reprova |
| 3c | Regra do rascunho (81.5): `rascunho variacao`, `conferir` e `ligar`. A ordem do plano (medir depois da AES) vale para a medição no nosso modelo; a regra já fica pronta. | feito (29/12): 20 perguntas repetidas passam, uma queda plantada de 10 pontos reprova, e no llama-server um rascunho ruim no lugar do bom também |
| 4 | Recalibrar os limites com o motor real (Fase 3) e o piso de ruído do BF16. | registrado em `medicoes-68-2.md` | depois da Fase 3 |
