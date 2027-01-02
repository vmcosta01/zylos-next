# zylos-bancada

Bancada de medição do motor local (F68.1): velocidade de leitura e geração, qualidade num corpus dourado em português, estatística de comparação e planejador cabe/não cabe.

Bancada de medição do motor local (item 68.1 do `docs/PLANO-100.md`, fase F68).

## O que tem dentro

- `alarme`
- `alarme_lote`: Alarme de piora numa captura inteira (81.2): cada pergunta passa pelo `alarme`, e a velocidade e a memória se julgam no conjunto, porque a de uma pergunta só varia demais.
- `aprendizado`: Item 84.4, segunda metade: julgar se a versão nova aprendeu a ideia das correções ou só decorou a pergunta.
- `aula`: Item 84.1, parte 2: conferir a aula antes de ensinar.
- `autos`: Autos inventados e longos, cheios de datas, valores e números de processo, para saber se comprimir a memória da conversa (KV) faz o modelo errar (68.9, conferido pelo alarme 81.2).
- `boletim`: Item 84.2: boletim com a melhor nota de cada matéria.
- `captura`: Captura: faz as mesmas perguntas ao servidor do modelo e guarda o que o alarme (81.2), a conversa limpa (81.3) e a regra do rascunho (81.5) comparam depois.
- `conversa_limpa`: Teste da conversa limpa (item 81.3 da F81): a mesma pergunta em duas conversas seguidas, no mesmo processo e sem sorteio, tem de dar a mesma resposta; se não der, sobrou estado da primeira conversa no motor (cache KV, estado recorrente, histórico de n-gramas).
- `conversa_qwen4`: Item 84.1, parte 1: formato de conversa do Qwen4, portado do codificador oficial `encoding_qwen4.py` (Qwen/Qwen4-35B-A3B, Apache-2.0).
- `corpus`: Corpus dourado do `zylos-bancada`: tarefas em português, uma por linha (JSONL).
- `correcoes`: Item 84.4, primeira metade: correções viram aula, com uma parte guardada para prova.
- `estatistica`: Estatística para comparar duas medições (ideia do openset-llm, MIT).
- `freio`: Item 84.6, primeira metade: freio no treino que falha.
- `leitura`
- `margem`: Item 84.3: margem de erro da prova e julgamento de ganho.
- `medicao`: `medicao.rs` — primeiro contato com a rede: o alvo medido, o corpo do pedido e o registro de cada medida (a função `medir` vem em seguida).
- `planejador`: Planejador "cabe / não cabe": mede o modelo antes de baixar ou carregar.
- `prova`: Item 84.3: correção da prova e impressão do corpus.
- `rascunho`: Regra justa para o rascunho rápido (81.5): só diz que ele piorou quando a queda é maior que a variação normal; ligar ou não se decide pela velocidade medida.
- `relatorio`
- `segredo`: Item 84.5, "teste de segredo decorado": frases inventadas com códigos sorteados são espalhadas entre as aulas; depois do treino, a perda média por token de cada código é comparada com códigos que nunca entraram.
- `segunda_pergunta`
- `troca`: Item 84.6, segunda metade: troca de versão interrompida no meio se conserta sozinha.

## Testar

```sh
cargo test -p zylos-bancada
```

## Documentos

- [Runbook: zylos-bancada (F68.1)](../../runbooks/rb-zylos-bancada.md)
- [POT: medir motor local](../../playbooks/pot-motor-local-medir.md)
- [Runbook: modelo local e motor próprio, medições na placa (zylos)](../../runbooks/rb-zylos-motor-local.md)
- [Runbook: conversa no cockpit e CLI (zylos)](../../runbooks/rb-zylos-chat.md)
