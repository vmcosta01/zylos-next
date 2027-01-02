# Runbook: Observabilidade do Zylos-Next — Saúde, Métricas, Logs e Evidências

**Versão:** 2.2
**Data:** 15 de dezembro de 2026
**Escopo:** Como ver se o zylos está saudável, como medir o que ele fez e como investigar quando algo dá errado — no PC local da própria pessoa dona.
**Gatilho:** algo parece lento, um bot não respondeu, uma execução falhou, o cockpit mostra erro, ou o laço de evolução está travado.
**Playbook pai:** não existe ainda um playbook de observabilidade no repositório. **Workflow SOAR correspondente:** não existe ainda.
**Público-alvo:** a pessoa dona do zylos (que não programa) e o próprio agente zylos, que executa os passos.

---

## 1. Visão Geral

O zylos-Next roda no PC de UMA pessoa: gateway local em `127.0.0.1:3000`, o `zylos-daemon` cuidando dele, a CLI `zylos`, o cockpit web e o app desktop. Não há servidor na nuvem, plantão, Grafana, Prometheus ou PagerDuty — e este runbook não usa nada disso. Observar o zylos hoje significa consultar as rotas do próprio gateway, olhar os logs que o daemon e o gateway escrevem em `~/.zylos`, usar a CLI e conferir as evidências assinadas.

Os pilares que EXISTEM no código:

- **Saúde:** `GET /api/v1/health` no gateway (o daemon vigia isso), `GET /health/detalhada`, `GET /ok`, `GET /evolucao/saude` e o `GET /estado` do daemon.
- **Métricas de uso:** o crate `crates/zylos-analytics` grava eventos (agente, skill, sucesso, latência, custo, timestamp) num SQLite e o gateway expõe em `GET /analytics/summary`, `GET /analytics/timeseries`, `GET /analytics/events`, `GET /analytics/heatmap`, `GET /analytics/breakdown`, `GET /analytics/dimensions`, `GET /analytics/reports` e `GET /analytics/export`.
- **Desempenho:** `GET /desempenho`, `GET /desempenho/latencia` e `POST /desempenho/varrer`.
- **Traces:** `GET /execucoes/:id/rastro` devolve o rastro de uma execução e `GET /execucoes/:id/rastro/otlp` exporta em formato OTLP; o envio para um coletor externo depende de `ZYLOS_OTLP_ENDPOINT` (sem a variável, o rastro fica só no banco local).
- **Logs:** o gateway e o daemon usam `tracing`/`tracing-subscriber` (com filtro por ambiente e formato JSON); o daemon duplica a saída para um arquivo próprio e repassa o stdout/stderr do gateway para o log dele.
- **Barramento de eventos ao vivo:** o `EventBus` de `crates/zylos-live-comm` expõe `TopicMetrics` por tópico (taxa de publicação, assinantes, descartes) e alimenta o SSE que o cockpit consome.
- **Falso-sucesso e verificação:** `crates/zylos-verification` tem o `Guardrail` de detecção de falso-sucesso; `crates/zylos-avaliacao` traz avaliadores nomeados e um portão que explica por que a execução noturna falhou; `crates/zylos-sentinel` escaneia a saúde (rotas `/sentinel/*`).
- **Evidências à prova de adulteração:** `crates/zylos-evidence-ledger` (log só de acréscimo + raiz de Merkle assinada com Ed25519), exposto em `GET /evidence/entries`, `GET /evidence/stats`, `GET /evidence/verificar`, `GET /evidence/exportar` e `GET /evidence/chave`.

**Componentes** (caminhos reais):

- `apps/zylos-gateway` — rotas de saúde, métricas e rastros.
- `apps/zylos-daemon` — supervisor (`src/supervisor.rs`), endpoint `GET /estado` (`src/main.rs`), trava local (`src/local_guard.rs`).
- `crates/zylos-analytics` — coleta e consulta de eventos.
- `crates/zylos-live-comm` — `EventBus`, `TopicMetrics`, SSE e API do cockpit (`src/cockpit.rs` tem o `GET /health` interno do roteador do cockpit).
- `crates/zylos-sentinel` — scanner de saúde.
- `crates/zylos-verification` — `Guardrail` e `Proof`.
- `crates/zylos-avaliacao` — avaliadores e portão da execução noturna.
- `crates/zylos-evidence-ledger` — livro de evidências assinado.
- `crates/zylos-egress` e `crates/zylos-agent-shield` — o que é bloqueado antes de sair para fora (útil ao investigar por que uma mensagem não foi).

---

## 2. Nível Senior

**Decisões de arquitetura e por quê:**

- **Tudo é local (SQLite + arquivo).** Métricas, eventos, rastros e evidências moram em bancos SQLite sob `~/.zylos` (as variáveis `ZYLOS_ANALYTICS_DB`, `ZYLOS_EXECUCOES_DB`, `ZYLOS_EVIDENCIAS_DB` apontam os caminhos). Não existe coletor remoto nem armazém de séries temporais; a retenção é controlada por `ZYLOS_ANALYTICS_RETENTION_DAYS` e `ZYLOS_RETENCAO`.
- **O daemon é o vigia, não reimplementação.** O daemon sobe o gateway, espera `GET /api/v1/health` responder, grava `~/.zylos/gateway.json` (porta, pid, versão) e reinicia com espera crescente (1, 2, 4, 8, 16, 30 s). Mais de 5 quedas em 10 minutos e ele desiste com estado `Falhou` no log — isso é o "alerta" que existe: o próprio estado do supervisor.
- **Rastro dentro da execução, não em pipeline externo.** Cada execução guarda eventos, instantâneos, recibos e trajetória (rotas `/execucoes/:id/eventos`, `/execucoes/:id/instantaneos`, `/execucoes/:id/recibos`, `/execucoes/:id/trajetoria`). O formato OTLP existe só como exportação sob demanda.
- **Eventos ao vivo por barramento com contrapressão.** O `EventBus` aceita estratégia de backpressure (`BackpressureStrategy`), tem DLQ (`list_dead_letters`) e `TopicMetrics`. Métrica de pico medida pelo benchmark `benches/event_bus.rs`: publicação maior que 500 mil eventos/s com um assinante.
- **Alternativas rejeitadas:** Prometheus/Grafana/Loki e Sentry (de documentos antigos) não existem em nenhum crate e foram descartados; o custo de manter um coletor externo não faz sentido para um PC pessoal.
- **Modelo de segurança da observação:** tudo escuta em loopback. O daemon protege `GET /estado` com a trava `so_desta_maquina` (recusa `Origin` de fora e `Host` estranho, contra DNS rebinding). O livro de evidências assina cada entrada com Ed25519 e `GET /evidence/verificar` confere a cadeia inteira — métrica aqui é não-repúdio, não só número.

| Escolha | O que ganha | Custo |
|---|---|---|
| SQLite local + rotas HTTP | Zero infraestrutura | Histórico limitado à retenção configurada |
| Daemon como vigia | Reinício automático sem serviço externo | Sem alerta remoto; quem avisa é o log e o `GET /estado` |
| OTLP só sob demanda | Sem dependência permanente de coletor | Sem visualização contínua de traces |

---

## 3. Nível Pleno

**Build e teste do que sustenta a observabilidade:**

- `cargo build --release` — compila gateway, daemon e CLI.
- `cargo test -p zylos-live-comm` — testes do barramento, SSE e aprovações (inclui o teste do `GET /health` do roteador do cockpit).
- `cargo test -p zylos-analytics` — testes da coleta de eventos.
- `cargo bench -p zylos-live-comm event_bus` — benchmark de publicação do barramento.
- `cargo xtask capturas` e o binário `apps/zylos-cockpit/navegador` (`ZYLOS_NAV_*`, relatório `target/navegador/relatorio.md`) — prova de ponta a ponta que o cockpit abre sem erro de console nem 4xx/5xx.

**Variáveis de ambiente úteis (as que existem):**

| Variável | Para quê |
|---|---|
| `ZYLOS_ANALYTICS_DB` | Caminho do banco de eventos de analytics |
| `ZYLOS_ANALYTICS_RETENTION_DAYS` | Dias de retenção dos eventos |
| `ZYLOS_EXECUCOES_DB` | Banco de execuções (eventos, rastros, instantâneos) |
| `ZYLOS_EVIDENCIAS_DB` | Banco do livro de evidências |
| `ZYLOS_OTLP_ENDPOINT` | Onde `GET /execucoes/:id/rastro/otlp` pode enviar; sem ela, só exportação local |
| `ZYLOS_GATEWAY_BIN`, `ZYLOS_GATEWAY_URL` | Binário e URL que o daemon e a CLI usam |
| `ZYLOS_DADOS` | Pasta de dados (padrão `~/.zylos`) |
| `ZYLOS_DAEMON_CONFIG` | TOML do daemon (padrão `<dados>/daemon.toml`) |
| `ZYLOS_AUTH_SECRET` | Segredo dos tokens de login (`zylos-auth`) |
| `ZYLOS_LISTEN` | Endereço de escuta do gateway (padrão `127.0.0.1:3000`) |

**Checklist operacional de observabilidade:**

| # | Verificação | Como |
|---|---|---|
| 1 | Gateway de pé | `GET /api/v1/health` responde |
| 2 | Daemon saudável | `zylos-daemon estado --json` devolve `servico`, `supervisor` e `gateway_json` |
| 3 | Eventos fluindo | `GET /analytics/summary` tem eventos recentes |
| 4 | Latência sob controle | `GET /desempenho/latencia` sem picos inexplicados |
| 5 | Evidências íntegras | `GET /evidence/verificar` sem divergência |
| 6 | Sentinel sem incidentes abertos | `GET /sentinel/stats` |
| 7 | Cockpit sem erro de console | relatório de `apps/zylos-cockpit/navegador` sem falhas |

**Solução de problemas:**

| Sintoma | Provável causa | Ação |
|---|---|---|
| `/api/v1/health` não responde | Gateway caiu | O daemon reinicia sozinho; se o supervisor ficou `Falhou` (5 quedas em 10 min), olhe o log do daemon e reinicie com `zylos-daemon iniciar` |
| Cockpit mostra bot preso em "trabalhando" | Evento SSE perdido | A reconciliação por `GET /api/v1/bots` a cada 30 s resolve; se não, recarregue a página |
| `/analytics/summary` vazio | Banco de analytics com caminho errado | Confira `ZYLOS_ANALYTICS_DB` |
| Eventos descartados no barramento | Assinante lento | Veja `drops` no `TopicMetrics` do tópico e a DLQ (`list_dead_letters`) |
| `/evidence/verificar` falha | Banco adulterado ou parcialmente apagado | Restaurar do backup; a chave de verificação está em `GET /evidence/chave` |

---

## 4. Nível Júnior (passo a passo executável)

Cada passo diz o que fazer, o comando exato e o que se espera ver. Quem executa pode ser você (no PowerShell do seu PC) ou o próprio zylos.

**Passo 1 — Ver se o gateway está vivo.**
Entrada: nada. Comando: `curl http://127.0.0.1:3000/api/v1/health`. Saída esperada: um JSON com indicação de saudável. Vazio ou erro de conexão = gateway não está de pé; vá ao passo 2.

**Passo 2 — Ver o estado do daemon.**
Entrada: nada. Comando: `zylos-daemon estado --json`. Saída esperada: um objeto JSON com `servico`, `supervisor` e `gateway_json`. Se o supervisor aparece como `Falhou`, o gateway caiu mais de 5 vezes em 10 minutos; leia o log do daemon em `~/.zylos` (a pasta de dados) e reinicie com `zylos-daemon iniciar`.

**Passo 3 — Diagnóstico pela CLI.**
Entrada: nada. Comando: `zylos diagnostico` (e, se quiser um parecer completo, `zylos doutor`). Saída esperada: texto sem erros graves; problemas apontados um por um.

**Passo 4 — Resumo do uso recente.**
Entrada: nada. Comando: `curl http://127.0.0.1:3000/analytics/summary`. Saída esperada: totais de execuções, sucesso e falha. O que importa é a tendência (muita mais falha que ontem = investigar).

**Passo 5 — Latência e varredura de desempenho.**
Entrada: nada. Comando: `curl http://127.0.0.1:3000/desempenho/latencia` e, para um exame mais fundo, `curl -X POST http://127.0.0.1:3000/desempenho/varrer`. Saída esperada: lista de latências sem picos absurdos; a varredura devolve sugestões de otimização (veja `GET /otimizacoes`).

**Passo 6 — Investigar uma execução que falhou.**
Entrada: o período ou o bot suspeito. Comando: `curl http://127.0.0.1:3000/execucoes` para listar, depois `curl http://127.0.0.1:3000/execucoes/:id/eventos` e `curl http://127.0.0.1:3000/execucoes/:id/rastro` com o `id` da execução. Pela CLI: `zylos execucao` e `zylos ver <id>`. Saída esperada: a sequência de eventos mostra em qual passo deu errado (ferramenta negada, aprovação expirada, erro do modelo).

**Passo 7 — Conferir a saúde da evolução autônoma.**
Entrada: nada. Comando: `curl http://127.0.0.1:3000/evolucao/saude`. Saída esperada: o laço de evolução parado ou rodando dentro do orçamento (`ZYLOS_EVOLUCAO_*`). Se bateu o teto diário, a evolução para e avisa — isso é comportamento certo, não falha.

**Passo 8 — Verificar as evidências.**
Entrada: nada. Comando: `curl http://127.0.0.1:3000/evidence/verificar`. Saída esperada: cadeia íntegra (cada entrada confere com a anterior). Qualquer divergência = o banco de evidências foi mexido à mão; restaure do backup.

**Passo 9 — Sentinel.**
Entrada: nada. Comando: `curl http://127.0.0.1:3000/sentinel/stats` e `curl http://127.0.0.1:3000/sentinel/metrics`. Saída esperada: estatísticas dos incidentes; remediações pendentes aparecem em `GET /sentinel/remediations` e você decide cada uma em `POST /sentinel/remediations/:id/approve` ou `POST /sentinel/remediations/:id/reject`.

**Gates de decisão (pontos de parada obrigatórios):**

- **Gate após o passo 2:** se o daemon está `Falhou`, não continue medindo; primeiro traga o gateway de volta.
- **Gate após o passo 8:** se a verificação de evidências falha, não confie em nenhum número dos passos anteriores até restaurar o banco.

**Quando parar:** se depois de dois passos de investigação a causa não ficar clara nos eventos da execução, registre o caso — uma falha real pode virar teste de regressão (`crates/zylos-regressao`). Se você quiser que o zylos proponha uma melhoria, use a CLI (`zylos evolucao`, `zylos melhorias`, `zylos evoluir`) ou a rota `POST /evolucao/melhorias/abrir` (e acompanhe em `GET /evolucao/melhorias`, decidindo em `POST /evolucao/melhorias/:id/aprovar` ou `POST /evolucao/melhorias/:id/rejeitar`). Não edite bancos SQLite à mão.

**O que NÃO existe ainda (não procure):**

- Endpoint `/metrics` em formato Prometheus, dashboards, alertas remotos, plantão, on-call — não existem.
- Comando de métricas na CLI `zylos` — não existe ainda; a única forma de ler métricas são as rotas HTTP do gateway citadas acima.
- Alertas automáticos por e-mail/Slack — não existem; os avisos que existem são os eventos no barramento (`approvals.requested`, `approvals.resolved`, `AgentStateChanged`) e o estado do supervisor.

---

## 5. Referências Cruzadas

- Código: `apps/zylos-daemon/src/supervisor.rs`, `apps/zylos-daemon/src/main.rs`, `crates/zylos-live-comm/src/event_bus.rs`, `crates/zylos-live-comm/src/cockpit.rs`, `crates/zylos-analytics/`, `crates/zylos-sentinel/`, `crates/zylos-verification/`, `crates/zylos-avaliacao/`, `crates/zylos-evidence-ledger/`.
- Rotas citadas: `/api/v1/health`, `/health/detalhada`, `/ok`, `/estado` (daemon), `/analytics/*`, `/desempenho`, `/desempenho/latencia`, `/desempenho/varrer`, `/execucoes`, `/execucoes/:id/eventos`, `/execucoes/:id/rastro`, `/execucoes/:id/rastro/otlp`, `/evolucao/saude`, `/evolucao/melhorias*`, `/evidence/*`, `/sentinel/*`, `/otimizacoes`, `/api/v1/bots`.
- Runbooks irmãos: os demais estão listados em `runbooks/README.md` (atualizar a tabela deste runbook na mesma sessão em que este arquivo mudar).
- Runbook YAML relacionado que existe: `arquivo/operacao/docs/soar/runbooks/monitoring-observability.runbook.yaml`.
- Índice geral: `docs/INDICE.md` (gerado/conferido por `cargo xtask indice` e `cargo xtask links`).
- Documento-mãe: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`; a versão YAML deste runbook deve seguir os campos obrigatórios definidos em `crates/zylos-documentos/src/runbook.rs`, com apenas os comandos citados acima.
- Playbook pai e workflow SOAR: não existem ainda no repositório.

## Autoconferência

1. O runbook segue os três níveis (Senior, Pleno, Júnior), mais Visão Geral e Referências Cruzadas. ✓
2. Todo passo tem entrada, comando e saída esperada explícitos. ✓
3. Há gates de decisão entre as fases críticas. ✓
4. O runbook declara que não há playbook pai nem workflow SOAR correspondente ainda. ✓
5. Todos os comandos e rotas citados existem em `fatos-codigo.md` ou no código; nada inventado. ✓
6. `runbooks/README.md` precisa ser atualizado na mesma sessão em que este arquivo mudar. ✓

## Complemento de 2026-12-25: logs, custos, métricas e rastros

### Como usar (passo a passo simples)

1. Abra o app desktop. Os logs do dia ficam em `%APPDATA%\Zylos\logs`, em `desktop-AAAA-MM-DD.log` e `gateway-AAAA-MM-DD.log`. As datas são em UTC. Arquivos com mais de 7 dias são apagados na partida e na virada do dia.
2. Para ver os logs do app sem abrir arquivo, use a aba Logsdo cockpit. Ela mostra as últimas 400 linhas do arquivo do dia do desktop ou do gateway embutido, já mascaradas.
3. Para acompanhar o gateway ao vivo, rode `zylos-cli logs`. Ele mostra os eventos do gateway ao vivo, como o fluxo do cockpit.
4. Para ver o rastro de uma execução, rode `zylos-cli rastros ver <ID>`. Para exportar o rastro no formato OTLP/HTTP JSON, rode `zylos-cli rastros exportar <ID>`.
5. Para ver execuções recentes, rode `zylos-cli rastros listar`. Para ver quanto as execuções gastaram, rode `zylos-cli custo`.
6. Para conferir o livro de evidências, rode `zylos-cli evidencias verificar`. Para exportar o livro em JSONL, rode `zylos-cli evidencias exportar`.
7. Para ver o estado da fila de envio ao coletor OTLP, consulte `GET /api/v1/rastro/otlp/estado`. Ele mostra quantos rastros estão na fila, quantos foram enviados, quantas falhas houve e quantos foram descartados.
8. Para ver o custo por bot, dia, modelo e ferramenta, consulte `GET /api/v1/custos?dias=7&bot=x`. Para ver o rastro de uma execução, consulte `GET /api/v1/execucoes/:id/rastro`. Para ver o mesmo rastro em OTLP, consulte `GET /api/v1/execucoes/:id/rastro/otlp`.
9. Para ver a trajetória crua de uma execução, consulte `GET /api/v1/execucoes/:id/trajetoria`. Ela devolve os passos com o detalhe inteiro e o texto do resultado de cada ferramenta, até 4.000 caracteres por resultado, com chaves, tokens e documentos pessoais mascarados.
10. Para ver o estado das verificações, consulte `GET /health/detalhada`. Ele traz `verificacoes.backup`, que mostra se a verificação do backup rodou.
11. Para gerar um diagnóstico com as últimas 2.000 linhas de cada log, use Ajuda → Gerar diagnóstico no app desktop. O arquivo é um `.zip` na pasta `<dados>/diagnosticos/` e nada é enviado sozinho.

### Comandos, variáveis e falhas

| Comando ou rota | O que faz |
|---|---|
| `zylos-cli logs` | Acompanha os eventos do gateway ao vivo |
| `zylos-cli rastros ver <ID>` | Mostra os spans de uma execução |
| `zylos-cli rastros exportar <ID>` | Exporta o rastro em OTLP/HTTP JSON |
| `zylos-cli rastros listar` | Lista execuções recentes |
| `zylos-cli custo` | Mostra quanto as execuções gastaram |
| `zylos-cli evidencias verificar` | Confere a cadeia inteira nesta máquina |
| `zylos-cli evidencias exportar` | Grava o livro em JSONL |
| `GET /api/v1/rastro/otlp/estado` | Estado da fila de envio ao coletor OTLP |
| `GET /api/v1/custos?dias=7&bot=x` | Custo e tokens por bot, dia, modelo e ferramenta |
| `GET /api/v1/execucoes/:id/rastro` | Spans da execução |
| `GET /api/v1/execucoes/:id/rastro/otlp` | O mesmo rastro em OTLP/HTTP JSON |
| `GET /api/v1/execucoes/:id/trajetoria` | Trajetória crua por fatia, com `proximo` para a fatia seguinte |
| `GET /health/detalhada` | Saúde detalhada, com `verificacoes.backup` |

| Variável | Para quê |
|---|---|
| `ZYLOS_OTLP_ENDPOINT` | Endereço do coletor OTLP. Sem ela, o rastro fica só no banco local |
| `ZYLOS_DADOS` | Pasta de dados do zylos |
| `ZYLOS_DISCO_MIN_PCT` | Limite mínimo de disco livre, em porcentagem |
| `ZYLOS_MEMORIA_MIN_PCT` | Limite mínimo de memória livre, em porcentagem |
| `ZYLOS_RECURSOS_ESPERA_S` | Tempo de espera quando o recurso está abaixo do limite |
| `ZYLOS_PESADOS_MAX` | Limite de processos pesados ao mesmo tempo. Padrão: 3 |
| `ZYLOS_PESADOS_DIR` | Pasta das vagas de processos pesados |
| `ZYLOS_BACKUP_A_CADA_HORAS` | Intervalo do backup automático |
| `ZYLOS_BACKUP_MANTER` | Quantos backups manter |
| `ZYLOS_COPIA_SEGURA_DESTINO` | Destino da cópia segura |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O arquivo de log passou de 10 MB no mesmo dia | Rotação por tamanho | Normal: abre `...-AAAA-MM-DD.1.log`, depois `.2.log` e assim por diante |
| Arquivos de log antigos sumiram | Arquivos com 7 dias ou mais são apagados na partida e na virada do dia | Normal: a guarda é de 7 dias |
| O rastro não aparece no coletor | `ZYLOS_OTLP_ENDPOINT` não está definida | Defina a variável com o endereço do coletor |
| O rastro não aparece no coletor | A fila de envio descartou rastros | Consulte `GET /api/v1/rastro/otlp/estado` e veja o contador de descartes |
| O custo não aparece | A execução ainda não terminou | O rastro e o custo são gravados quando a execução termina |
| O livro de evidências não confere | O livro foi cortado no fim ou reescrito | Rode `zylos-verificar` com `--cabecas` para conferir as cabeças assinadas fora do banco |
| O histórico de decisões parece truncado | O livro foi cortado ou remendado | Confira as cabeças assinadas: um corte aparece mesmo que a cadeia que sobrou esteja íntegra |
| Uma verificação parou de rodar | O marcador ficou velho, ausente ou ilegível | Confira `GET /health/detalhada` e veja `verificacoes.backup` |
| Uma verificação diz que não conseguiu verificar | O marcador é novo, mas diz que não verificou de verdade | Silêncio não é sucesso: trate como alerta |
| O PC ficou lento com vários trabalhos | Muitos processos pesados rodando juntos | Cada processo pede uma vaga antes de começar; o limite padrão é 3 |
| O trabalho pesado espera | O limite de vagas foi atingido | Aguarde uma vaga livre; o intervalo de espera é de 200 milissegundos |
| O disco ou a memória está abaixo do limite | Espaço livre ou memória livre abaixo do mínimo | O vigia avisa uma vez quando passa do limite e uma quando volta; nada é apagado sozinho |

### Limites e riscos

- Os logs ficam por 7 dias. Depois disso, são apagados na partida e na virada do dia.
- Cada arquivo de log tem no máximo 10 MB por dia. Depois disso, abre um arquivo novo com `.1`, `.2` e assim por diante.
- As datas dos arquivos de log são em UTC. O nome do arquivo não muda com fuso nem horário de verão.
- O desktop grava no terminal e no arquivo. O gateway embutido grava no seu arquivo diário.
- O rastro só é enviado ao coletor quando a execução termina. Sem `ZYLOS_OTLP_ENDPOINT`, o rastro fica só no banco local.
- A fila de envio ao coletor é limitada. Quando ela enche, o rastro é descartado e o contador de descartes aumenta.
- O histórico de decisões não pode ser truncado ou remendado sem detecção, mesmo após rotação. As cabeças assinadas ficam fora do banco, em `evidencias.cabecas.jsonl`.
- O registro tipado do projeto só cresce. Cada entrada é uma linha acrescentada em `registro.jsonl` e nunca é reescrito.
- O vigia de disco e memória avisa uma vez quando passa do limite e uma quando volta. Nada é apagado sozinho.
- O limite de processos pesados vale entre processos: gateway, daemon e CLI. O padrão é 3 vagas.
- Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.45 | Tokens e custo de uma sessão completa, tirados do `usage` do provedor | `crates/zylos-medicao/src/sessao.rs` |
| F39.46 | Portão de desempenho contra a baseline da mesma máquina; regressão acima de 5% reprova | `crates/zylos-medicao/src/portao.rs` |
| 19.E4 | Logs diários do desktop e do gateway embutido, com rotação a cada 10 MB e guarda de 7 dias | `logs.rs` |
| F39.32 | Evidências e recibos verificáveis por hash por qualquer programa, sem acessar o banco | `zylos_evidence_ledger` |
| F39.56 | Histórico de decisões não truncável nem remendável sem detecção, mesmo após rotação | `zylos_evidence_ledger` |
| F40.2 | Acesso estruturado do otimizador a trajetórias cruas por fatia, não só pontuações | `zylos-agente` |
| F40.6 | Log append-only tipado entre agentes, com busca estilo grep | `zylos-agente` |
| 46.5 | Escritor de rastro em thread própria com fila limitada e contador de descartes | `crates/zylos-agente/src/rastro.rs` |
| 63.18 | Aviso quando uma verificação para de rodar | `crates/zylos-sentinel/src/marcador.rs` |
| 79.6 | Vigia de disco e memória do PC | `crates/zylos-sandbox/src/recursos.rs` e `pesados.rs` |

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](../playbooks/pb-incidente-seguranca.md)
- [POP — Política de Retenção de Analytics (Procedimento Operacional Padrão)](../playbooks/pop-analytics-retention-policy.md)
- [Runbook — Fase 6: LIVE_COMMUNICATION](fase6-live-communication.md)
- [Runbook: memória e medição (F39, grupo D)](memoria-e-medicao.md)
- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](rb-zylos-avaliacao-juizes.md)
