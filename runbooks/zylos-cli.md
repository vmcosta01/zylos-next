# Runbook: zylos-cli — operação e problemas comuns

**Versão:** 2.0
**Data:** 2026-12-15
**Gatilho:** um comando da CLI `zylos` falhou, ou é preciso acompanhar uma execução pelo terminal
**Pré-requisitos:** o gateway no ar (padrão `http://127.0.0.1:3000`, configurável com `ZYLOS_GATEWAY_URL` ou `--gateway-url`) e o executável `zylos-cli` no terminal

## Visão Geral

O `zylos-cli` é a linha de comando do zylos-next, o sistema de agentes de IA desta máquina. Ele não tem lógica própria de agentes: é um cliente do `zylos-gateway` (REST em `127.0.0.1:3000`). Ele inicia e acompanha execuções, decide aprovações, consulta custos, rastros e evidências, e também roda comandos só locais (diagnóstico, banco de execuções, MCP por stdio, ACP para editores).

Para quem usa o zylos (uma pessoa, sem programar), este runbook é executado pelo próprio agente zylos ou seguido passo a passo no terminal. Nada aqui precisa de equipe, plantão ou servidor externo: tudo roda neste computador.

**Componentes:**

- `apps/zylos-cli/src/main.rs` — a árvore de subcomandos (o binário se chama `zylos`)
- `apps/zylos-cli/src/executar.rs` — `bot executar|decidir|responder` e o modo de acompanhamento
- `apps/zylos-cli/src/http.rs` — cliente HTTP com o token (`--token` ou `ZYLOS_TOKEN`)
- `apps/zylos-cli/src/login.rs` — `login`/`logout`, token pessoal em `~/.zylos/cli.toml`
- `apps/zylos-cli/src/aprovacoes.rs` — `aprovacoes chave|assinar` (decisão assinada nesta máquina)
- `apps/zylos-cli/src/evolucao.rs`, `evidencias.rs`, `doutor.rs`, `execucao.rs`, `contexto.rs`, `mcp.rs`, `acp.rs` — subcomandos citados abaixo

## Nível Senior

Decisões de desenho que explicam o comportamento observado:

| Decisão | Por quê |
|---|---|
| A CLI é uma ponte fina do gateway | Execução, aprovação, rastro e evidência ficam no gateway; a CLI não reimplementa nada. |
| Modo local sem senha por padrão | Gateway sem `ZYLOS_AUTH_SECRET` aceita decisões só de quem conecta pelo 127.0.0.1 (conferido no socket); a autoria vira `local:<nome>`. `ZYLOS_APROVACAO_LOCAL=0` fecha isso. |
| Dois caminhos de token | JWT de bootstrap (`POST /api/v1/auth/login` com `ZYLOS_AUTH_BOOTSTRAP_TOKEN`) ou token pessoal (`zyl_pat_...`, criado em `POST /api/v1/tokens` e guardado por `zylos-cli login`). O token sai no cabeçalho `Authorization: Bearer`. |
| Fora de terminal, `bot executar` não pergunta | Quando a execução para à espera de uma pessoa, imprime o comando `bot decidir`/`bot responder` e sai com código 2 — scripts nunca travam. |
| Decisão assinada (F39.48) | Com `ZYLOS_APROVACAO_ASSINADA=1` no gateway, aprovações de alta consequência exigem `aprovacoes assinar` com a chave local; o gateway compara os argumentos por hash e cada assinatura vale uma vez. |
| Sem terminal no caminho do protocolo | `mcp` e `acp` usam o stdout só para o protocolo; avisos vão para o stderr. |

Comércio de alternativas rejeitado: não há login por senha no gateway (`/auth/register` responde 501); a autenticação é por token, sempre.

## Nível Pleno

### Comandos principais

| Comando | O que faz |
|---|---|
| `zylos-cli status` | Saúde do gateway e dos subsistemas |
| `zylos-cli bot executar <bot> "<tarefa>"` | Dá a tarefa ao bot; mostra cada ferramenta chamada e pergunta no terminal quando o bot pede aprovação ou faz uma pergunta |
| `zylos-cli bot executar <bot> "<tarefa>" --sem-esperar` | Só inicia e imprime o id da execução |
| `zylos-cli bot decidir <execucao> [--recusar] [--motivo...]` | Aprova ou recusa o que a execução espera |
| `zylos-cli bot responder <execucao> "<resposta>"` | Responde a pergunta que a execução fez (`humano.perguntar`) |
| `zylos-cli task status <execucao>` | Estado, resposta, pendências e gasto de uma execução |
| `zylos-cli task cancel <execucao>` | Cancela a execução |
| `zylos-cli task submit <spec.yaml>` | Envia um DAG para `POST /api/v1/orchestrate` |
| `zylos-cli bot perguntar <bot> "<pergunta>"` | Pergunta simples, sem ferramentas |
| `zylos-cli agent list` / `zylos-cli agent inspect <id>` | Agentes registrados no orquestrador (`GET /api/v1/agents`) |
| `zylos-cli logs --tail N` | Acompanha os eventos do gateway ao vivo (0 = até Ctrl+C) |
| `zylos-cli custo --desde 7d` | Gasto por bot, dia e ferramenta |
| `zylos-cli eval ...` | Datasets e experimentos A/B |
| `zylos-cli rastros listar|ver|exportar` | Execuções e seus spans (OpenTelemetry) |
| `zylos-cli evidencias verificar` | Confere a cadeia do livro de evidências nesta máquina |
| `zylos-cli evidencias trocar-chave --sim` | Troca a chave do livro de evidências (a cadeia antiga continua conferível) |
| `zylos-cli comparar-telas` | Compara duas imagens de tela |
| `zylos-cli execucao ver <id>` / `listar` | Consulta direta ao banco local de execuções, sem gateway |
| `zylos-cli contexto ler <chave> --execucao <id>` | A saída guardada `<<ccr:CHAVE>>`, inteira e em ordem |
| `zylos-cli politicas testar [--bot X] [--projeto P] [--ferramenta N]` | Confere os `politicas.toml` (instalação, projeto, bot), roda os exemplos e diz qual regra vale para uma chamada |
| `zylos-cli doutor` | Diagnóstico desta máquina (executores, bancos, ganchos, restos de instalações e versão atrasada) |
| `zylos-cli crawl <url>` | Rastreia um site nesta máquina |
| `zylos-cli mobile ...` | Fluxos de teste YAML num Android |
| `zylos-cli mcp` | O zylos como servidor MCP por stdio |
| `zylos-cli acp --bot <nome>` | Um bot dentro de Zed, JetBrains, Neovim ou Emacs |
| `zylos-cli problema...` | Relatório de problema pronto para issue, sem dado pessoal (nada é enviado) |
| `zylos-cli desinstalar [--sim] [--apagar-dados]` | Mostra o plano de remoção; com `--sim` desliga o daemon (marcador `parar-daemon`), tira só as entradas do zylos das configs de outros programas e, com `--apagar-dados`, apaga `~/.zylos` se tiver o arquivo `.zylos-pasta` (nunca a pasta de `ZYLOS_DADOS`) |

### Variáveis de ambiente

| Variável | Papel |
|---|---|
| `ZYLOS_GATEWAY_URL` | Endereço do gateway (padrão `http://localhost:3000`; sem ela, a CLI também lê `~/.zylos/gateway.json`) |
| `ZYLOS_TOKEN` | Token enviado como Bearer em cada pedido |
| `ZYLOS_BOT` | Bot padrão do modo sem tela (`--sem-tela`) |
| `ZYLOS_CLI_CONFIG` | Onde o `login` guarda o token (padrão `~/.zylos/cli.toml`) |
| `ZYLOS_EXECUCOES_DB` | Caminho alternativo do banco de execuções para `execucao` |
| `ZYLOS_SEM_AUTOINICIO` | Impede a CLI de subir o gateway sozinha |

## Nível Júnior

Cada passo diz o que fazer, o comando exato e o que se espera ver.

**Passo 1 — conferir o gateway.** Rode `zylos-cli status`. Esperado: a saúde do gateway, sem erro de conexão. Se der "não deu para falar com o gateway", confira com `curl http://127.0.0.1:3000/api/v1/health` (esperado: corpo com estado de saúde). A CLI também sobe o gateway sozinha quando ele não responde, a menos que `ZYLOS_SEM_AUTOINICIO` esteja definida.

**Passo 2 — dar uma tarefa a um bot.** Rode `zylos-cli bot executar <bot> "Sua tarefa aqui"`. Esperado: cada ferramenta chamada aparece no terminal; se o bot pedir aprovação, aparece a pergunta (responda `s` para aprovar) e a execução segue; no fim, a resposta do bot.

**Passo 3 — acompanhar uma execução já iniciada.** Rode `zylos-cli task status <id>`. Esperado: estado, resposta e gasto. Para cancelar: `zylos-cli task cancel <id>`.

**Passo 4 — login, só se o gateway tem `ZYLOS_AUTH_SECRET`.**

- Caminho simples: crie um token pessoal no cockpit (aba Tokens) ou com `POST /api/v1/tokens`, e rode `zylos-cli login`. Cole o token na entrada padrão (Enter no fim). Esperado: `token guardado em ~\.zylos\cli.toml` (Windows) ou `~/.zylos/cli.toml`. Para apagar: `zylos-cli logout`.
- Caminho por JWT: com `ZYLOS_AUTH_BOOTSTRAP_TOKEN` definido, gere o token e exporte como `ZYLOS_TOKEN` (ou passe `--token`):

```
export ZYLOS_TOKEN=$(curl -s -X POST http://127.0.0.1:3000/api/v1/auth/login \
-H "authorization: Bearer $ZYLOS_AUTH_BOOTSTRAP_TOKEN" -H 'content-type: application/json' \
-d '{"user_id":"eu","tenant_id":"local","roles":["admin"]}' | jq -r.access_token)
```

Aprovar exige papel `admin`. `roles` aceitos: `admin`, `editor`, `viewer`, `service_account`.

**Passo 5 — decisão assinada, se o gateway exige (`ZYLOS_APROVACAO_ASSINADA=1`).** Rode `zylos-cli aprovacoes chave` uma vez: ele imprime a chave pública e a linha `ZYLOS_APROVACAO_CHAVES=...` para colar no ambiente do gateway. Depois, para cada pedido: `zylos-cli aprovacoes assinar <id>`. Esperado: o resumo do pedido, e no fim `Aprovação <id> decidida com sucesso.`

**Gate de decisão:** antes de aprovar qualquer ação externa (enviar e-mail, deploy, pagamento), leia o resumo e a categoria no pedido e só aprove se reconhece a ação. Recusar é sempre seguro: `zylos-cli bot decidir <id> --recusar --motivo "..."`

**Passo 6 — validação final.**

- [ ] `zylos-cli status` responde com a saúde ok
- [ ] `zylos-cli bot executar <bot> "Quanto é 2 * 21?"` termina com a resposta 42
- [ ] Um bot com aprovação sempre perguntando para, pergunta e segue depois do `s`
- [ ] `zylos-cli rastros listar` mostra a execução do passo anterior

### Problemas comuns

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `token ausente` | Gateway com `ZYLOS_AUTH_SECRET` e CLI sem token | Passo 4 |
| `HTTP 403: aprovação exige papel admin` | Token sem `admin` | Gere o token com `roles: ["admin"]` |
| `HTTP 503` ao aprovar | Aprovação vinda de outra máquina com o gateway em modo local | Aprove desta máquina, ou configure `ZYLOS_AUTH_SECRET` |
| `HTTP 403 Forbidden` no `aprovacoes assinar` | Chave local não cadastrada | Reconfira `ZYLOS_APROVACAO_CHAVES` no gateway com a saída de `aprovacoes chave` |
| `HTTP 428 Precondition Required` | Gateway exige assinatura e algo faltou | Refaça `zylos-cli aprovacoes assinar <id>` |
| `HTTP 409 Conflict` | A aprovação já foi decidida por outra requisição | Confira com `zylos-cli task status` da execução |
| `HTTP 410 Gone` | A aprovação expirou antes da assinatura chegar | Pegue o id atual em `GET /api/v1/aprovacoes` e assine de novo |
| `não deu para falar com o gateway` | Gateway fora do ar ou URL errada | `curl http://127.0.0.1:3000/api/v1/health`; se preciso, rode `zylos-cli status` sem `ZYLOS_SEM_AUTOINICIO` |
| Execução parada em espera de aprovação | Ninguém decidiu | `zylos-cli task status <id>` e depois `zylos-cli bot decidir <id>` |
| Execução não encontrada com o gateway fora | O banco local tem o registro | `zylos-cli execucao ver <id>` (sem gateway) |

## Referências Cruzadas

- Código: `apps/zylos-cli/` (crate completo), gateway em `apps/zylos-gateway/`
- Modo sem tela e códigos de saída: `zylos-cli --help` (opção `--sem-tela` de `main.rs`)
- MCP e editores: `docs/mcp.md`
- Manifesto de documentos do projeto: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`
- Playbook pai e workflow SOAR correspondente: não existe ainda para este runbook
- Índice geral de documentos: `docs/INDICE.md` (atualizado por `cargo xtask indice`)

## Complemento de 2026-12-25: comandos da CLI, doutor, sem tela

### Como usar (passo a passo simples)

1. Confira o gateway com `zylos-cli status`. Se o gateway não responder, confira com `curl http://127.0.0.1:3000/api/v1/health`. A CLI sobe o gateway sozinha só no primeiro uso sem setup (F39.54, ainda 🟡), a menos que `ZYLOS_SEM_AUTOINICIO` esteja definida.
2. Para ver o estado do serviço, rode `zylos-cli servico estado`. Para instalar, iniciar, parar ou remover o serviço, use `zylos-cli servico instalar`, `zylos-cli servico iniciar`, `zylos-cli servico parar` e `zylos-cli servico remover`. No Windows, rode o terminal como administrador para instalar.
3. Para conferir o livro de evidências, rode `zylos-cli evidencias listar` e depois `zylos-cli evidencias verificar`. Para guardar uma cópia, rode `zylos-cli evidencias exportar --saida <ARQUIVO>`.
4. Para usar a CLI sem tela, rode `zylos-cli -p "pedido" --bot <NOME>`. A saída pode ser texto, json ou fluxo. Sem terminal, ou com `ZYLOS_SEM_TELA=1`, perguntas sim/não não esperam resposta: o comando para e aponta a opção da linha de comando.
5. Para diagnosticar a máquina, rode `zylos-cli doutor`. Ele mostra executores de código, agentes de código externos, a integridade dos bancos do zylos, ganchos, restos de instalações e versão atrasada.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli evidencias listar [--execucao <EXECUCAO>] [--limite <LIMITE>]` | Lista as entradas do livro de evidências |
| `zylos-cli evidencias verificar [--chave <CHAVE>]` | Confere a cadeia do livro nesta máquina |
| `zylos-cli evidencias exportar --saida <SAIDA>` | Grava o livro em JSONL |
| `zylos-cli servico estado [--json]` | Mostra se o serviço está instalado e rodando, e como está o gateway |
| `zylos-cli servico instalar` | Instala o zylos como serviço do sistema |
| `zylos-cli servico iniciar` | Inicia o serviço já instalado |
| `zylos-cli servico parar` | Para o serviço |
| `zylos-cli servico remover` | Para e remove o serviço |
| `zylos-cli doutor` | Diagnóstico desta máquina |

| Variável | Papel |
|---|---|
| `ZYLOS_DAEMON_BIN` | Caminho do binário `zylos-daemon` quando ele não está ao lado da CLI nem no PATH |
| `ZYLOS_SEM_TELA` | Com valor `1`, as perguntas sim/não não esperam resposta |
| `ZYLOS_BOT` | Bot padrão do modo sem tela |
| `ZYLOS_DADOS` | Pasta de dados usada pelos testes do modo sem tela |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `zylos-cli evidencias verificar` avisa que a chave veio do gateway | Nenhuma `--chave` foi dada | Rode de novo com `--chave <CHAVE>` usando a chave pública guardada |
| `zylos-cli servico estado` não acha o daemon | O binário não está ao lado da CLI nem no PATH | Defina `ZYLOS_DAEMON_BIN` com o caminho do binário |
| `zylos-cli ganchos aprovar` ou `zylos-cli mods aprovar` para sem perguntar | Sem terminal ou com `ZYLOS_SEM_TELA=1` | Rode de novo com `--sim` |
| `zylos-cli bot executar` sai com código 2 | A execução parou à espera de uma pessoa | Rode `zylos-cli bot decidir <EXECUCAO>` ou `zylos-cli bot responder <EXECUCAO> "<RESPOSTA>"` |
| `zylos-cli -p` sai com código 3 | Bateu num limite de passos, tempo ou dólar | Ajuste o limite e rode de novo |
| `zylos-cli -p` sai com código 4 | A tarefa foi cancelada | Rode de novo |
| `zylos-cli -p` sai com código 5 | Erro de uso ou de conexão | Confira o pedido e a conexão com o gateway |

### Limites e riscos

- O modo sem tela não pergunta nada no terminal. Se a execução precisar de uma pessoa, ela para e sai com código 2.
- `zylos-cli evidencias verificar` confere a cadeia nesta máquina, sem confiar na resposta do gateway. Sem `--chave`, a chave pública vem do gateway e a CLI avisa.
- O atalho `zylos-cli servico` repassa o comando ao `zylos-daemon` e não reimplementa nada. Se o daemon não for achado, o comando não roda.
- A CLI usa o `gateway.json` do serviço como endereço padrão do gateway quando nem `--gateway-url` nem `ZYLOS_GATEWAY_URL` foram dados.
- `zylos-cli doutor` só diagnostica. Ele não conserta nada sozinho.
- Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.30 | Estado real do servidor de modelo local (carregando, pronto, dormindo ou erro) | `crates/zylos-pensar/src/ciclo_local.rs` e `apps/zylos-gateway/src/modelo_local_api.rs` |
| 14.9 | `zylos-cli evidencias listar`, `verificar` e `exportar` | `apps/zylos-cli/src/evidencias.rs` |
| 20.7 | `zylos-daemon instalar/remover/iniciar/parar/estado` e o atalho `zylos-cli servico` | `apps/zylos-cli/src/servico.rs` |
| 37.20 | Modo sem tela `zylos -p` e guia de uso do `zylos-agente` como biblioteca | `apps/zylos-cli/src/sem_tela.rs` e `docs/sem-tela-e-biblioteca.md` |
| F39.53 | `zylos-cli stop` e atualização do daemon nunca sinalizam PID de processo alheio | `apps/zylos-cli/src/sem_tela.rs` |
| F39.54 | Primeiro uso sem setup: cliente inicia o daemon sozinho e mostra o erro real do log de startup | `apps/zylos-cli/src/sem_tela.rs` |
| 60.14 | Nada trava sem tela: perguntas sim/não não esperam resposta | `apps/zylos-cli/src/pergunta.rs` e `apps/zylos-cli/tests/sem_tela.rs` |

## Complemento de 2026-12-26: a saída do modo sem tela é testada

`apps/zylos-cli/tests/sem_tela_fluxo.rs` roda o binário de verdade contra um gateway falso e segura o fim da tarefa. Assim o teste vê o que sai antes e depois do fim.

| Saída | Antes do fim | Depois do fim |
|---|---|---|
| `fluxo` | `inicio` e as mensagens, uma linha cada | só as mensagens novas e `fim` |
| `json` | nada | um único JSON |
| `texto` | nada | a resposta e uma quebra de linha |

Os códigos de saída 0 a 5 e o aviso no erro também são conferidos. Quem lê a saída por programa pode contar com essa ordem.

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.83 | Contrato da saída sem tela conferido antes e depois do fim do turno | `apps/zylos-cli/tests/sem_tela_fluxo.rs` |

## Ver também

- [POP — Instalar, conferir permissões, desligar e revogar um mod (Procedimento Operacional Padrão)](../playbooks/pop-mods-instalar-revogar.md)
- [Runbook: CI & Release — build, testes e release do zylos-next](rb-zylos-ci-release.md)
- [Runbook: Ganchos do laço do agente e modos de permissão](rb-zylos-ganchos-modos.md)
- [Runbook: zylos-daemon — Supervisor do Gateway](zylos-daemon.md)
