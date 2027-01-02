# POP — Fallback de modelo indisponível (Procedimento Operacional Padrão)

**Versão:** 1.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`arquivo/operacao/playbooks/pb-model-tier-strategy.md`](../arquivo/operacao/playbooks/pb-model-tier-strategy.md)
**Runbook Relacionado:** `runbooks/zylos-gateway.md`
**Público:** a dona do zylos (uma pessoa, que não programa) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 10 a 20 minutos

## 1. Componentes

Caminhos reais do código envolvidos neste POP:

- `crates/zylos-pensar` — o bot pensa pela ficha do `bot.toml` (provedor + modelo) e pela `ALMA.md`.
- `apps/zylos-gateway/src/bots_api.rs` — as rotas de bots, provedores e métricas usadas abaixo.
- `apps/zylos-daemon` — supervisiona o `zylos-gateway` e monitora `GET /api/v1/health`.
- `%USERPROFILE%\.zylos\bots\NOME\bot.toml` — o arquivo que declara `provedor` e `modelo` do bot.

## 2. Objetivo

Padronizar o que fazer quando um bot do zylos não responde porque o provedor ou o modelo que ele usa está indisponível (erro de API, chave recusada, modelo fora do ar, timeout).

**Importante:** o zylos ainda NÃO faz fallback automático de modelo. O bot pensa pelo `zylos-pensar` usando a ficha do `bot.toml` e, se o bot tem `provedor = "padrao"`, usa o modelo padrão global do `provedores.toml`. Trocar de modelo é sempre uma ação manual (ou orientada pela pessoa), feita por arquivo ou pela rota do modelo padrão. Fallback automático de tier não existe ainda.

## 3. Pré-Condições

- [ ] O gateway está de pé: `curl -sf http://127.0.0.1:3000/api/v1/health` devolve `ok`.
- [ ] Você sabe o nome do bot com problema (a lista está em `GET /api/v1/bots`).
- [ ] A pasta de bots está acessível (padrão `%USERPROFILE%\.zylos\bots\`, ou a pasta apontada por `ZYLOS_BOTS_DIR`).
- [ ] Existe pelo menos um provedor alternativo configurado ou descobrível (`GET /api/v1/provedores`, ou um Ollama/LM Studio local achado por `GET /api/v1/provedores/descobrir`).
- [ ] Não há outra execução sua pendente de aprovação atrapalhando o teste (ver `GET /api/v1/aprovacoes?estado=pendente`).

**Regra:** se o gateway não está de pé, este POP não é o procedimento certo — o problema é o processo, não o modelo. Use `runbooks/zylos-gateway.md` e `playbooks/pop-gateway-restart.md`.

## 4. Procedimento (Passos Numerados)

### Passo 1: Confirmar que o problema é o modelo/provedor (2 minutos)

```bash
curl -s http://127.0.0.1:3000/api/v1/bots
```

**Output esperado:** JSON com a lista de bots; o bot com problema aparece com o estado `error` em vez de `trabalhando`.
**Se falhar:** o gateway está fora — pare este POP e suba o gateway (`zylos-gateway` ou pelo daemon, que monitora `GET /api/v1/health` e reinicia o processo). Veja § 7.

Teste o bot com uma pergunta mínima:

```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/bots/NOME/perguntar -H "Content-Type: application/json" -d '{"pergunta":"diga ok"}'
```

**Output esperado:** uma resposta do bot; se vier erro de API do provedor (chave recusada, 429, 503, modelo não encontrado) ou timeout, o problema é de modelo/provedor. No cockpit, a mesma falha aparece como `AgentStateChanged` com `new_state = "error"` no barramento SSE.
**Se falhar:** repare no texto do erro: ele diz se é chave recusada, provedor fora do ar ou modelo inexistente. Siga para o Passo 2.

### Passo 2: Ver o que o bot usa hoje (2 minutos)

```bash
curl -s http://127.0.0.1:3000/api/v1/provedores
```

**Output esperado:** as fichas de provedores (endereço, idioma) e, por modelo, o resultado das sondagens de chamada de ferramentas (`"ferramentas": "nativo"` ou `"texto"`). A resposta nunca contém o valor de chaves, só se a chave está pronta.
**Se falhar:** abra o `bot.toml` do bot em `%USERPROFILE%\.zylos\bots\NOME\bot.toml` e anote os campos `provedor` e `modelo` direto do arquivo.

Anote: (a) o provedor e o modelo que estão no `bot.toml` e (b) se o bot usa `provedor = "padrao"`, qual é o modelo padrão global (`GET /api/v1/provedores/padrao`). Você vai precisar disso no rollback.

### Passo 3: Escolher um modelo alternativo que exista (3 minutos)

```bash
curl -s http://127.0.0.1:3000/api/v1/provedores/NOME_DO_PROVEDOR/modelos
```

**Output esperado:** a lista de modelos que o provedor oferece de verdade agora. Escolha um que apareça nessa lista (nunca um modelo de cabeça — se o modelo saiu do catálogo, foi ele o problema).
**Se falhar:** o provedor inteiro pode estar fora do ar. Use `GET /api/v1/provedores/descobrir` para achar um provedor local (Ollama, LM Studio, vLLM, llama.cpp, LocalAI ou Jan) e escolha um modelo dele; provedor local pode vir sem chave.

### Passo 4: Trocar o modelo do bot (3 minutos)

Escolha UMA das duas formas:

**Opção A — trocar o modelo padrão global** (só se o bot usa `provedor = "padrao"`; afeta todos os bots nesse modo):

```bash
curl -s -X PUT http://127.0.0.1:3000/api/v1/provedores/padrao -H "Content-Type: application/json" -d '{"padrao":"provedor/modelo"}'
```

**Output esperado:** confirmação de gravação no `provedores.toml`; `GET /api/v1/provedores/padrao` passa a devolver o modelo novo. Formas aceitas no corpo: `padrao` (`"provedor"` ou `"provedor/modelo"`) ou o par `provedor` + `modelo`; `null` tira o padrão.
**Se falhar:** o pedido mistura as duas formas — use só uma.

**Opção B — trocar só este bot:** não há rota HTTP para isso. Feche o gateway (ou pare o bot), edite o `bot.toml` do bot em `%USERPROFILE%\.zylos\bots\NOME\bot.toml`, trocando os campos `provedor` e/ou `modelo`, e suba o gateway de novo. O `bot.toml` é a fonte da ficha que o `zylos-pensar` lê na hora de pensar.

**Output esperado:** `GET /api/v1/bots` mostra o bot com o provedor/modelo novos.
**Se falhar:** confira que o nome do provedor no `bot.toml` é exatamente o de uma ficha em `GET /api/v1/provedores`.

### Passo 5: Validar que o bot voltou a responder (2 minutos)

```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/bots/NOME/perguntar -H "Content-Type: application/json" -d '{"pergunta":"diga ok"}'
```

**Output esperado:** resposta normal do bot, sem erro de API.
**Se falhar:** o modelo alternativo também está com problema — volte ao Passo 3 e escolha outro; se nada funcionar, vá para § 6.

## 5. Validação Pós-Execução

- [ ] `GET /api/v1/bots` mostra o bot com o modelo novo e sem estado de erro.
- [ ] `GET /api/v1/fleet/metrics` mostra o bot respondendo (a taxa de sucesso só volta a subir com perguntas novas; os contadores zeram quando o gateway reinicia).
- [ ] Uma pergunta teste pelo cockpit (ou `POST /api/v1/bots/NOME/perguntar`) foi respondida sem erro.
- [ ] Nenhuma execução ficou presa por causa do teste (ver `GET /api/v1/execucoes`; se ficou, cancele por `POST /api/v1/execucoes/:id/cancelar`).
- [ ] O custo continua dentro do esperado: a tabela usada pela Frota vem de `GET /api/v1/modelos/precos` (arquivo apontado por `ZYLOS_PRECOS_FILE`). Se o modelo novo não está na tabela, `cost_usd` sai `null` — não é erro, é falta de preço.

## 6. Rollback

**Quando acionar:** o modelo alternativo também falha, responde mal, ou o modelo original volta ao ar e você quer restaurá-lo.

1. Desfaça exatamente o que fez no Passo 4, na ordem inversa:
- Opção A: `PUT /api/v1/provedores/padrao` com o valor anotado no Passo 2 (ou `{"padrao":null}` para remover o padrão).
- Opção B: devolva o `bot.toml` do bot ao conteúdo original anotado no Passo 2.
2. Se o gateway foi parado para editar o arquivo, suba-o de novo (`zylos-gateway` ou pelo daemon).
3. Valide com `GET /api/v1/bots` (modelo original de volta) e repita o teste do Passo 5.
4. Se o modelo original ainda falha após o rollback, o problema é o provedor — mantenha o fallback e trate a causa (chave, quota, rede) antes de tentar de novo.

**Validação pós-rollback:** mesma lista da § 5, com o modelo original.

## 7. Quando NÃO Usar Este POP

- O gateway inteiro está fora (`GET /api/v1/health` não responde) → o problema é o processo/daemon, não o modelo; use `runbooks/zylos-gateway.md` e `playbooks/pop-gateway-restart.md`.
- O bot responde, mas com conteúdo errado ou qualidade ruim (sem erro de API) → não é indisponibilidade; investigue a `ALMA.md` e as instruções do bot, não o modelo.
- O erro é de ferramenta/aprovação (execução parada em `aguardando_aprovacao` ou em pergunta) → resolva na caixa de aprovações (`GET /api/v1/aprovacoes?estado=pendente`); use `playbooks/pop-approval-decide.md`.
- O erro é de chave do provedor (401/403 na gravação de chave) → guarde ou corrija a chave no cofre (`PUT /api/v1/cofre/NOME_DA_CHAVE`), não troque de modelo.
- Falha recorrente de execução que merece virar caso de teste → use o caminho de regressão do `crates/zylos-regressao` (execuções gravadas viram casos herméticos), não este POP.

## Notas de limites do código (para não inventar)

- Fallback automático de modelo/tier no gateway: não existe ainda.
- Não há rota HTTP para trocar o modelo de UM bot específico: a troca por bot é feita no `bot.toml` (Opção B). A única troca por API é a do modelo padrão global (`PUT /api/v1/provedores/padrao`).
- Rotas antigas de "config de modelo por bot" citadas em documentos velhos (por exemplo, `PUT /api/v1/models/config/:bot_id`) não existem no gateway — descartadas deste POP.
- Limite de tempo do pensamento por pergunta: `ZYLOS_PENSAR_TEMPO_LIMITE_S`; se os "timeouts" forem frequentes, aumentar esta variável pode resolver sem trocar de modelo.

## Ver também

- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](../runbooks/rb-zylos-modelos-e-gasto.md)
