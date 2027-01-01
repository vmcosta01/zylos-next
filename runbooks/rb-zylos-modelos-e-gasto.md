# Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-agente`, `crates/zylos-pensar`, `crates/zylos-evolucao`, `crates/zylos-empresa`, `crates/zylos-decisor`, `crates/zylos-provado`, `apps/zylos-gateway`, `apps/zylos-cockpit`

## 1. O que é

O mesmo lugar decide quanto o modelo pensa, se a resposta vem mais rápida, quanto pode gastar e se o começo do pedido é reaproveitado do cache do provedor. Ferramentas pagas só rodam com gasto aprovado. Perto do teto, o agente troca sozinho para um modelo mais barato. O conselho usa vários provedores com quórum e limite por provedor.

## 2. Nível Júnior: passo a passo

### Trocar o modelo no meio da conversa

1. Abra o chat do cockpit.
2. Digite `/modelo` para ver a lista.
3. Digite `/modelo nome` para trocar. Para voltar ao do bot, digite `/modelo padrao`.
4. Se o modelo escolhido for mais caro que o do bot, o chat avisa. Leia o aviso antes de continuar.
5. Se nada aparecer, pare e peça ajuda. Não mude o `bot.toml` agora.

### Trocar o nível de raciocínio

1. No chat, digite `/esforco nivel` ou `/raciocinio nivel`.
2. Os níveis são: padrão do bot, baixo, médio, alto, muito alto ou máximo.
3. Se o nível for muito alto ou máximo, o chat avisa. Leia o aviso antes de continuar.
4. Se o pedido demorar muito, volte ao padrão do bot e peça ajuda.

### Ligar o modo rápido

1. No chat, digite `/rapido`.
2. O modo rápido usa `speed: "fast"` na Anthropic e `service_tier: "priority"` na OpenAI, onde existem.
3. O chat avisa sobre o custo. Leia o aviso antes de continuar.
4. Se o provedor recusar o modo rápido, o zylos lembra a recusa e segue sem ele.
5. Para voltar ao do bot, digite `/rapido` de novo.

### Ver quanto foi gasto

1. Rode `zylos-cli custo`.
2. O comando mostra quanto as execuções do agente gastaram.
3. Se o gasto estiver alto, pare e peça ajuda antes de rodar mais tarefas.

### Ver se o provedor está vivo

1. Rode `zylos-cli doutor --provar`.
2. O comando faz uma pergunta real ao provedor e espera uma palavra-senha de volta.
3. Se o provedor não responder, pare e peça ajuda. Não mude o modelo agora.

### Ver os provedores

1. Rode `zylos-cli provedores listar`.
2. O comando mostra os provedores e se a chave de cada um está pronta.
3. Se uma chave não estiver pronta, pare e peça ajuda.

### Ver os modelos de um provedor

1. Rode `zylos-cli provedores modelos <NOME>`.
2. O comando pergunta ao provedor e lista os modelos dele.
3. Se a lista vier vazia, pare e peça ajuda.

### Ferramenta paga sem saldo aprovado

1. A execução para e mostra um pedido de `gasto`.
2. O pedido diz quanto falta, quanto já gastou e o que as chamadas pagas já trouxeram.
3. Aprove só se souber o valor. Se não souber, pare e peça ajuda.
4. Nenhuma chamada paga roda antes da aprovação.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | Para que serve |
|---|---|
| `zylos-cli custo` | Quanto as execuções do agente gastaram |
| `zylos-cli doutor --provar` | Prova de vida dos provedores |
| `zylos-cli provedores listar` | Provedores e se a chave está pronta |
| `zylos-cli provedores modelos <NOME>` | Modelos que o provedor oferece |
| `zylos-cli provedores descobrir` | Procura provedores locais nesta máquina |
| `zylos-cli config show` | Modelo, raciocínio e modo rápido em uso por bot |
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot |
| `zylos-cli bot perguntar <NOME> <PERGUNTA>` | Pergunta ao bot sem ferramentas |
| `zylos-cli -p "texto" --bot dev` | Pedido rápido pela CLI |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_CACHE` | Liga ou desliga o cache de prompt. `desligado` desliga. |
| `ZYLOS_CACHE_TTL` | Validade longa da Anthropic. `1h` pede a validade longa. |
| `ZYLOS_PRECOS_FILE` | Tabela de preços do operador, usada no roteador e no aviso de custo. |
| `ZYLOS_DIARIO_RECUSAS` | Troca o caminho do diário de recusas. `0` desliga. |
| `ZYLOS_DECISOR` | Liga o decisor em modo sombra com `sombra`. |
| `ZYLOS_DECISOR_BOT` | Bot que fornece o cérebro do decisor em modo sombra. |
| `ZYLOS_EMPRESAS_DIR` | Pasta das empresas. |

### Rotas

| Rota | Para que serve |
|---|---|
| `GET /api/v1/modelos` | Lista única de modelos de todos os provedores |
| `GET /api/v1/modelos/telemetria` | Saúde dos modelos e acerto do cache por bot |
| `POST /api/v1/bots/:nome/provar` | Prova de vida de um provedor |
| `POST /api/v1/enxame/conselho` | Conselho multiprovedor com quórum |
| `POST /api/v1/planos/arvore` | Árvore de decisões do modelo forte |
| `POST /api/v1/planos/responder` | Aplica as respostas da árvore |
| `POST /api/v1/planos/plano` | Plano autocontido do modelo forte |
| `POST /api/v1/planos/executar` | Executa o plano com o modelo barato |
| `POST /api/v1/bots/:nome/executar` | Executa um bot |

### Ferramentas

| Ferramenta | Para que serve |
|---|---|
| `conselheiro.perguntar` | Consulta um modelo mais forte quando o agente trava |
| `busca.paga` | Ferramenta paga usada no gasto aprovado |
| `skills.carta_de_despedida` | Carta de despedida do modelo, em rascunho |

### Falhas e consertos
| O modelo não responde | O modelo caiu | O roteador o deixa de lado por 30 s e usa a reserva |
| A execução para pedindo `gasto` | Ferramenta paga sem saldo aprovado | Aprove o valor ou pare e peça ajuda |
| O gasto passa do teto | O teto de custo foi atingido | A execução para. Perto do teto, troca para o modelo econômico |
| O cache não aparece no gasto | `ZYLOS_CACHE` está `desligado` | Tire o valor ou deixe de fora |
| O modo rápido não muda nada | O provedor não tem modo rápido | A recusa fica lembrada e o pedido segue sem ele |
| O conselho não decide | Sem quórum | Confira os bots e os provedores do conselho |
| O provedor parece vivo mas falha | A lista de modelos responde 200 mesmo com chave revogada | Rode `zylos-cli doutor --provar` |
| O mesmo conteúdo é recusado de novo | O diário de recusas não foi consultado | Confira `ZYLOS_DIARIO_RECUSAS` |

## 4. Nível Sênior: decisões, limites e riscos

O roteador tem cinco políticas em `[modelos] rotear`: `ordem`, `custo`, `latência`, `tarefa` e `recompensa`. A padrão é `ordem`. Em `custo`, quem não tem preço vai por último. Em `latência`, quem ainda não foi medido entra primeiro uma vez, para ser medido. Em `tarefa`, volta leve vai ao mais barato e o resto segue a ordem. Em `recompensa`, o roteador olha as 8 tarefas mais parecidas do passado e põe na frente o modelo mais barato que costuma acertar. Abaixo da confiança 0,6 ele se abstém e segue a ordem.

A saúde dos modelos é da instalação inteira, não da execução. Um modelo que cai fica de lado por 30 s. As próximas execuções nem tentam nele.

O conselho verifica chave e cota antes de começar. As ondas vão por provedor, com limite de chamadas ao mesmo tempo por provedor. O juiz decide no empate. A divergência vai para o livro de evidências. O conselho ainda não tem painel no cockpit nem rodada com modelos reais.

O modelo forte planeja e o barato executa. O plano é autocontido e validado. O executor em worktree isolada, a tela no cockpit e o bench de 10 tarefas com modelo real ainda faltam. Este item tem código pronto, mas ainda sem prova em uso real.

O raciocínio vai de baixo a máximo e é traduzido por provedor. Na Anthropic, modelos novos usam `thinking: {type: "adaptive", display: "summarized"}` com `output_config: {effort}`. Modelos antigos usam `thinking: {type: "enabled", budget_tokens}`. Na OpenAI e compatíveis, usa `reasoning_effort`. O raciocínio que volta em `reasoning_content`, `reasoning` ou entre `<think>` e `</think>` vira uma parte de raciocínio visível e dobrada no chat.

O modo rápido usa `speed: "fast"` na Anthropic e `service_tier: "priority"` na OpenAI, onde existem. A recusa é lembrada. O modo rápido tem código pronto, mas ainda sem prova em uso real.

O cache de prompt marca o começo do pedido para reaproveitamento. Na Anthropic, no máximo 4 marcas `cache_control`: sistema, última ferramenta, penúltima mensagem e última mensagem. Na OpenAI, uma chave `prompt_cache_key` estável por modelo e instruções. O acerto aparece em `gasto.taxa_cache`, de 0 a 1. O cache de prompt tem código pronto, mas ainda sem prova em uso real.

O gasto aprovado soma o custo de cada chamada paga e recusa a que passaria do valor aprovado, em todos os caminhos, inclusive na retomada depois de uma queda. O teto por laço usa `OrcamentoLaco`. Perto do teto, a troca para o modelo econômico acontece uma vez por execução, quando o gasto passa de 80% do teto. O aviso de "termine agora" por custo passa a vir só aos 95%.

O freio de gasto pelas janelas de cota bloqueia pela pior janela. "Não consegui medir" também bloqueia. O freio ainda não tem aceite com a cota de um provedor real.

O ritmo por provedor reserva um lugar na janela de 60 s antes de cada pedido. A conta é por nome de provedor e vive só na memória do processo. O rodízio de chaves tem até 8 reservas por provedor. Quando uma chave bate no limite, o zylos passa à próxima livre.

O diário de recusas guarda só hashes sha256 do conteúdo recusado, por provedor e modelo, por 7 dias. O conteúdo nunca vai para o disco. O pedido para antes da rede e volta uma recusa local que cita o registro. O diário de recusas tem código pronto, mas ainda sem prova em uso real.

O custo por execução aparece no livro de evidências e nas cotas mesmo com provedores novos, sem mudar código. Este item tem código pronto, mas ainda sem prova em uso real.

A carta de despedida vira 10 a 16 skills em rascunho. Nada fica ativo sem o aceite da pessoa. A carta de despedida tem código pronto, mas ainda sem prova em uso real.

O cache de prompt que não quebra tem travas prontas. Falta comparar com o master. Este item tem código pronto, mas ainda sem prova em uso real.

A hora de liberação da cota é lida no texto do erro, só em recusa de cota, taxa ou sobrecarga sem cabeçalho. Este item tem código pronto, mas ainda sem prova em uso real.

O decisor em modo sombra registra o que teria decidido, sem aplicar. Ele fica desligado por padrão. Com `ZYLOS_DECISOR=sombra`, o bot `ZYLOS_DECISOR_BOT` fornece o cérebro. O estado é mascarado antes de sair.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.39 | Diz de qual camada veio o modelo escolhido (pedido, conversa, canal, projeto, bot ou provedor) | `crates/zylos-agente/src/origem_escolha.rs` |
| F39.40 | Recusar configuração conflitante na hora de salvar: ainda sem código que o registro comprove | — |
| 25.1k | Roteador ligado, Discord e WhatsApp nativos, cache de prompt com telemetria | `crates/zylos-agente/src/roteador.rs`, `apps/zylos-gateway/src/telemetria_api.rs`, `apps/zylos-gateway/src/canais_nativos.rs` |
| 28.3 | Capacidades do modelo, sondagem `eco`, `janela_contexto` limita a compactação | `crates/zylos-agente/src/cerebro.rs` |
| 34.11 | Conselho multiprovedor com quórum, limite por provedor e divergência registrada | `crates/zylos-empresa/src/conselho.rs`, `apps/zylos-gateway/src/empresas_api.rs` |
| 34.22 | Modelo forte planeja, barato executa, plano autocontido como contrato | `crates/zylos-agente/src/afiar.rs`, `apps/zylos-gateway/src/planos_api.rs` |
| 32.16 | Roteador por classificador com memória de recompensa | `crates/zylos-agente/src/recompensa.rs` |
| 35.2 | Gasto aprovado e contabilizado em código | `crates/zylos-agente/src/gasto_aprovado.rs`, `crates/zylos-agente/tests/gasto.rs` |
| 36.5 | Teto de custo por laço | `crates/zylos-evolucao/src/laco.rs` |
| 37.7 | Cache de prompt com `cache_control` e `prompt_cache_key` | `crates/zylos-pensar/src/cache.rs` |
| 37.9 | Conselheiro com consulta automática após 2 falhas | `crates/zylos-agente/src/conselheiro.rs`, `apps/zylos-gateway/src/atalhos_pr.rs` |
| 37.10 | Formato garantido com JSON Schema | `crates/zylos-agente/src/formato.rs` |
| 37.23 | Trocar modelo e esforço no meio da conversa | `apps/zylos-cockpit/src/components/seletor_modelo.rs`, `apps/zylos-gateway/src/modelos_api.rs` |
| 37.24 | Nível de raciocínio de baixo a máximo por provedor | `crates/zylos-pensar/src/raciocinio.rs` |
| 37.25 | Modo rápido e prioridade por provedor | `apps/zylos-cockpit/src/components/seletor_modelo.rs` |
| 38.8 | Cache de respostas em pedidos determinísticos repetidos | `crates/zylos-agente/src/cerebro.rs` |
| F39.13 | Erros de provedor com tipo próprio | `crates/zylos-pensar/src/falhas.rs` |
| F39.19 | Editar mensagens antigas sem perder o desconto do cache | `crates/zylos-agente/src/cache_prefixo.rs` |
| F39.34 | Custo por execução no livro de evidências e nas cotas | `crates/zylos-pensar/src/falhas.rs` |
| F39.95 | Diário de recusas para não reenviar conteúdo recusado | `crates/zylos-agente/src/diario_recusas.rs` |
| 46.1 | Erros de provedor sanitizados | `crates/zylos-pensar/src/falhas.rs` |
| 47.4 | Carta de despedida do modelo | `crates/zylos-skills/src/despedida.rs`, `apps/zylos-gateway/src/atalhos_pr.rs` |
| 56.9 | Rodízio das 3 chaves GhostCLI | `crates/zylos-pensar/src/rodizio.rs` |
| 57.11 | Cache de prompt que não quebra | `crates/zylos-pensar/src/cache.rs` |
| 58.14 | Piloto de verificação formal com o anneal | `crates/zylos-provado/src/lib.rs`, `xtask/src/provas.rs` |
| 61.6 | Trocar sozinho para modelo mais barato perto do teto | `crates/zylos-agente/src/modelo_economico.rs` |
| 61.7 | Ritmo por provedor de pedidos e tokens por minuto | `crates/zylos-pensar/src/ritmo.rs` |
| 63.2 | Freio de gasto pelas janelas de cota | `crates/zylos-evolucao/src/cota.rs`, `crates/zylos-pensar/src/limites.rs` |
| 63.3 | Provedor só está vivo depois de responder de verdade | `crates/zylos-pensar/src/prova_vida.rs`, `apps/zylos-gateway/src/bots_api.rs` |
| 65.4 | Hora de liberação da cota lida no texto do erro | `crates/zylos-pensar/src/espera.rs` |
| 77.2 | Primeiro decisor sem custo pela GhostCLI | `crates/zylos-decisor/src/chat.rs`, `apps/zylos-gateway/src/decisor_sombra.rs` |

## Complemento de 2026-12-25: limite de pedidos por provedor

### Como usar (passo a passo simples)
1. Não há comando para mudar o limite. O limite é aprendido sozinho.
2. O teto começa em 8 pedidos ao mesmo tempo por provedor.
3. Se o provedor recusar por cota, o teto encolhe e volta aos poucos.
4. Se uma fonte falhar 3 vezes, ela fica 90 s fora da busca.
5. Se o pedido demorar, espere. Não mude o modelo agora.
6. Se o provedor não voltar, rode `zylos-cli doutor --provar`.
7. Se o doutor falhar, pare e peça ajuda.
### Comandos, variáveis e falhas

| Comando | Para que serve |
|---|---|
| `zylos-cli doutor --provar` | Prova de vida dos provedores |
| `zylos-cli provedores listar` | Provedores e se a chave está pronta |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O pedido demora ou é recusado | O teto encolheu por causa da cota | Espere e tente de novo |
| Uma fonte some da busca | A fonte falhou 3 vezes | Espere 90 s e tente de novo |
| O provedor não responde | O provedor caiu ou a chave falhou | Rode `zylos-cli doutor --provar` |

### Limites e riscos
- O teto inicial é 8 e o máximo é 32 pedidos ao mesmo tempo por provedor.
- A espera máxima depois de uma recusa é 600 s.
- O encolhimento acontece a cada 5 s.
- Nos modelos, a cota só segura o ritmo.
- O código não oferece um comando para mudar o teto.
- O código não oferece uma variável para mudar o teto.
- O código não oferece uma tela para ver o teto.
- Este item tem código pronto, mas ainda sem prova em uso real.

### Itens cobertos
| Item | O que entrega | Onde está no código |
|---|---|---|
| 75.4 | Governo por provedor: teto de pedidos simultâneos que encolhe na cota e volta aos poucos. Nos modelos a cota só segura o ritmo; a fonte que falha 3 vezes fica 90 s fora na busca. | `crates/zylos-pensar/src/governo.rs` |

## Ver também

- [Playbook: escolher modelo, quanto gastar e quando parar](../playbooks/pb-escolher-modelo.md)
- [POP — Fallback de modelo indisponível (Procedimento Operacional Padrão)](../playbooks/pop-model-fallback.md)
- [Runbook: decisor em sombra (`crates/zylos-decisor`, F77.1-77.5, 77.7, 77.10 e 77.11)](rb-zylos-decisor.md)
- [Runbook: delegar trabalho a modelos da GhostCLI](rb-zylos-delegar-ghostcli.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](rb-zylos-skills.md)
