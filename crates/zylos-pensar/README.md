# zylos-pensar

O zylos pensa sozinho: fichas de provedor, chaves do Hermes, duas linguas (OpenAI chat / Anthropic messages) e bots com personalidade.

## O que tem dentro

- `bots`
- `cache`: Cache de prompt de verdade (F37.7).
- `chaves`: Chaves de API lidas do arquivo de chaves do Hermes (`<pasta do Hermes>\.env`).
- `ciclo_local`
- `config_inteira`: F60.13: arquivo de configuração vale inteiro ou não vale.
- `conversa`: Conversa com ferramentas: mensagens, chamadas de ferramenta e resultados, nas duas línguas (OpenAI chat e Anthropic messages).
- `descoberta`: Descoberta de servidores de modelo locais (F28.5)
- `donos`: F60.5: arquivos com dono.
- `escrita_segura`
- `espera`: Lógica de espera e classificação de recusas de provedores.
- `falhas`: Falhas do provedor com nome (F39.13): o laço do agente reage conforme o tipo (limite de uso, contexto cheio, rede...) em vez de só quebrar, e os argumentos de ferramenta que um modelo fraco manda cortados ou sujos são consertados quando dá.
- `ficha_modelo`: F39.15: a ficha de limites de cada modelo, embutida no programa: o primeiro pedido já sai com o campo e os tetos certos, sem rede.
- `governo`: Governo por provedor: o que se aprende sozinho, por nome de provedor ou de fonte.
- `hardware`: Detecta o hardware desta máquina e sugere o modelo local que cabe (F34.17b).
- `limites`: 63.2 — Últimos cabeçalhos de limite de cada provedor.
- `linguas`: As duas línguas
- `memoria_prompt`: Montagem do bloco de memória/perfil injetado no prompt de sistema do bot.
- `permissoes`: Modos de permissão e regras de aprovação com argumentos (37.4).
- `politicas`: Políticas declarativas em `politicas.toml` (F32.8).
- `precos`: Tabela de preços dos modelos, atualizada toda semana (F56.14).
- `presenca`: Presença das políticas: um campo que some não pode virar silêncio.
- `prova_vida`: 63.3 — Provedor só está vivo depois de responder de verdade.
- `provedores`: Fichas de provedor: nome, língua, endereço, nome da chave (opcional), modelo padrão e capacidades do modelo.
- `raciocinio`: Nível de raciocínio (F37.24): quanto o modelo pensa antes de responder, de baixo a máximo, traduzido para o que cada provedor entende.
- `ritmo`: Ritmo por provedor (F61.7).
- `rodizio`: Rodízio de chaves por provedor (item 56.9 do plano).
- `sigilo`: Sigilo (CÓRTEX C12): com `[modelos] sigilo = true` no `bot.toml`, a execução só fala com provedores nesta máquina ou na rede de casa: nenhuma reserva, juiz, resumo ou modelo escolhido no chat na nuvem.
- `sse`: Respostas em stream (SSE) do `/chat/completions` compatível com OpenAI.
- `supervisao`: Supervisão: o que ainda pede o sim com a supervisão desligada.
- `texto`: Leitura de arquivos de texto escritos à mão no Windows: tira BOM UTF-8, recusa UTF-16 (o que o PowerShell 5.1 grava por padrão) e texto que não é UTF-8.

## Testar

```sh
cargo test -p zylos-pensar
```

## Documentos

- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](../../runbooks/rb-zylos-modelos-e-gasto.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](../../runbooks/rb-zylos-retomada.md)
- [Runbook: Ganchos do laço do agente e modos de permissão](../../runbooks/rb-zylos-ganchos-modos.md)
- [Runbook: modelo local e motor próprio, medições na placa (zylos)](../../runbooks/rb-zylos-motor-local.md)
