# Runbook: Orquestração de Workflows Multi-Agente (Cerebelo)

**Versão:** 2.1
**Data:** 2026-12-15
**Gatilho:** fluxo agendado não rodou, execução travada, ou dúvida sobre como o zylos orquestra várias tarefas
**Público-alvo:** a pessoa dona do zylos (que não programa) e o próprio agente zylos executando o procedimento
**Pré-requisitos:** o gateway rodando (`zylos-start.sh`, ou o daemon `apps/zylos-daemon` mantendo-o vivo) em `127.0.0.1:3000`

---

## 1. Visão Geral

Não existe um crate chamado `zylos-cerebelo` (o runbook antigo descrevia algo que não está no código). A orquestração do zylos hoje é feita por três crates:

- **`crates/zylos-grafo`** — grafo de estado explícito (equivalente do LangGraph em Rust). Nós são funções assíncronas, há arestas fixas e condicionais (com ciclos), redutores por campo e nó de entrada. `Grafo::compilar` roda em **superpassos**: os nós ativos rodam ao mesmo tempo sobre o mesmo estado.
- **`crates/zylos-fluxos`** — os fluxos do editor visual: um grafo de blocos versionável em JSON ou TOML, validado e convertido em DAG (`para_dag`) que o orquestrador do gateway executa. `agenda` diz quando um fluxo agendado roda.
- **`crates/zylos-swarm-orchestrator`** — enxame multi-agente: decomposição de tarefa em unidades atômicas, DAG de dependências com agendamento topológico, atribuição e balanceamento entre bots.

O `apps/zylos-gateway` expõe as rotas HTTP destes três. A execução de cada tarefa é feita pelo laço do agente em `crates/zylos-agente`, com persistência em SQLite (`duravel`, checkpoint por passo).

---

## 2. Nível Senior

### Decisões de arquitetura

| Decisão | Alternativa | Racional |
|---------|------------|----------|
| Fluxo é texto versionável (JSON/TOML) | Grafo só no banco | Dá para revisar e versionar no git; o grafo runtime nasce do texto |
| Superpassos no `zylos-grafo` | Um nó por vez em sequência | Nós independentes rodam em paralelo dentro de um superpasso |
| Execuções persistidas em SQLite WAL com checkpoint por passo | Só memória | O gateway pode cair e a execução ser retomada (`crates/zylos-agente/src/duravel.rs`) |
| Ação externa passa por livro de efeitos (`efeitos`) | Repetir a chamada | Evita enviar o mesmo e-mail duas vezes depois de uma queda |

### Modelos de falha

| Falha | Comportamento | Recuperação |
|-------|---------------|-------------|
| Gateway cai no meio da execução | Execução gravada com checkpoint | `POST /grafos/:id/threads/:t/retomar` para grafos; fluxos reaparecem em `GET /fluxos/:id/execucoes` |
| Efeito externo interrompido | Chave fica `resultado_desconhecido` | Execução para em `aguardando_aprovacao`; a pessoa decide pela rota de decisão da execução |
| Nó do grafo com erro | A thread registra o evento | Consultar `GET /grafos/:id/threads/:t/eventos` e `GET /grafos/:id/threads/:t/historico` |
| Cota diária atingida | O laço para antes de gastar | Ver `GET /cotas` e ajustar `ZYLOS_COTA_CUSTO_DIARIO_USD` |

---

## 3. Nível Pleno

### Variáveis de ambiente relevantes

| Variável | Para que serve |
|----------|----------------|
| `ZYLOS_FLUXOS_DIR` | Onde os arquivos de fluxo ficam guardados |
| `ZYLOS_GATEWAY_URL` | Endereço do gateway para a CLI |
| `ZYLOS_SWARM_DB` | Banco SQLite do enxame |
| `ZYLOS_EXECUCOES_DB` | Banco das execuções (checkpoint e retomada) |
| `ZYLOS_COTA_CUSTO_DIARIO_USD` | Teto de custo por dia |

### Rotas principais (gateway em `127.0.0.1:3000`)

**Fluxos** (`crates/zylos-fluxos`):
- `GET /fluxos` — lista os fluxos.
- `POST /fluxos/validar` — valida um fluxo antes de salvar.
- `POST /fluxos/importar` — importa fluxo (inclusive simples do langflow).
- `POST /fluxos/:id/executar` — executa um fluxo.
- `GET /fluxos/:id/execucoes` e `GET /fluxos/:id/execucoes/:eid` — histórico e detalhe.
- `POST /fluxos/:id/execucoes/:eid/cancelar` e `.../continuar` — cancelar ou continuar uma execução de fluxo.
- `GET /fluxos/:id/versoes` — versões do fluxo.

**Grafos** (`crates/zylos-grafo`):
- `GET /grafos` e `GET /grafos/:id` — grafos compilados.
- `GET /grafos/:id/threads` — threads em andamento.
- `POST /grafos/:id/threads/:t/estado` — estado atual da thread.
- `POST /grafos/:id/threads/:t/cancelar` e `.../retomar` — cancelar ou retomar.
- `GET /grafos/:id/threads/:t/eventos` e `.../historico` — eventos e histórico.

**Enxame** (`crates/zylos-swarm-orchestrator`):
- `POST /enxame/debate`, `POST /enxame/conselho` (+ `/enxame/conselho/revisao`), `POST /enxame/votacao`.
- `GET /swarm/topology` — topologia atual.

**Execuções** (laço do agente):
- `GET /execucoes` e `GET /execucoes/:id` — lista e detalhe.
- `GET /execucoes/:id/eventos` — eventos da execução.
- `POST /execucoes/:id/cancelar` — cancelar.
- `POST /execucoes/:id/decidir` — responder um pedido de decisão pendente na execução (o corpo exato do pedido não está documentado nos fatos; use o cockpit ou a CLI para decidir).
- `GET /execucoes/:id/trajetoria` — trajetória quadro a quadro.

### Checklist operacional

1. Confirmar que o gateway está de pé: `curl http://127.0.0.1:3000/api/v1/health` → resposta com estado saudável.
2. Confirmar que os fluxos carregaram: `curl http://127.0.0.1:3000/fluxos`.
3. Validar antes de editar um fluxo: `POST /fluxos/validar` com o corpo do fluxo.
4. Conferir execuções travadas: `curl http://127.0.0.1:3000/execucoes`.

---

## 4. Nível Júnior

### Fluxo agendado não rodou

1. **Ver se o fluxo existe e está certo.** Comando: `curl http://127.0.0.1:3000/fluxos`. Esperado: o fluxo aparece na lista. Se não aparece, ele não foi salvo em `ZYLOS_FLUXOS_DIR`.
2. **Validar o fluxo.** Comando: `curl -X POST http://127.0.0.1:3000/fluxos/validar -d @fluxo.json`. Esperado: validação sem erro. Erro = bloco mal ligado; corrigir o arquivo e validar de novo.
3. **Rodar manualmente para testar.** Comando: `curl -X POST http://127.0.0.1:3000/fluxos/<id>/executar`. Esperado: resposta com id de execução do fluxo.
4. **Ver o que aconteceu.** Comando: `curl http://127.0.0.1:3000/fluxos/<id>/execucoes/<eid>/eventos`. Esperado: lista de eventos; o último mostra onde parou.

### Execução travada

1. **Achar a execução.** Comando: `curl http://127.0.0.1:3000/execucoes`. Esperado: a execução com estado que não é concluído.
2. **Ver os eventos.** Comando: `curl http://127.0.0.1:3000/execucoes/<id>/eventos`. Esperado: o passo em que parou (ferramenta, aprovação ou erro).
3. **Se parou em aprovação:** decidir pelo cockpit (painel de aprovações, rotas `/aprovacoes`) ou pela CLI (`zylos decidir`, subcomando `Decidir`). Não existe um corpo de payload documentado nos fatos para o POST de decisão; prefira a interface pronta.
4. **Se não faz sentido continuar:** cancelar com `curl -X POST http://127.0.0.1:3000/execucoes/<id>/cancelar`. Esperado: estado muda para cancelada.
5. **Depois de queda do gateway:** a execução gravada volta com `POST /grafos/:id/threads/<t>/retomar` (grafos). O livro de efeitos garante que ações externas já concluídas não se repetem.

### Cancelar um trabalho do enxame

1. Ver a topologia: `curl http://127.0.0.1:3000/swarm/topology`.
2. Cancelar a execução envolvida pelo caminho da seção anterior.

### Quando parar e não insistir

- O mesmo erro aparece em três execuções seguidas: cancele, anote o que aconteceu e descreva o problema numa nova tarefa para o agente, em vez de repetir.
- O erro menciona cota ou gasto: veja `GET /cotas` antes de tentar de novo.

---

## 5. Referências Cruzadas

**Componentes (caminhos reais):**
- `crates/zylos-grafo` — grafo de estado e superpassos.
- `crates/zylos-fluxos` — fluxos, validação, DAG e agenda.
- `crates/zylos-swarm-orchestrator` — enxame e DAG de dependências.
- `crates/zylos-agente` — laço do agente, `duravel.rs` (checkpoint e retomada), `efeitos.rs` (livro de efeitos).
- `crates/zylos-approval` — portões HITL usados nas decisões.
- `apps/zylos-gateway` — rotas listadas acima.
- `apps/zylos-daemon` — mantém o gateway vivo.
- `scripts/zylos-start.sh` e `scripts/zylos-stop.sh` — subir e parar o gateway.

- Índice de documentos: `docs/INDICE.md` (atualizar com `cargo xtask indice`; checagem de links com `cargo xtask links`).
- Playbook pai: não existe ainda um playbook de orquestração em `playbooks/` citado nos fatos.
- Workflow SOAR correspondente: não existe ainda nos fatos.

---

## Apêndice: pipeline equivalente em formato runbook (YAML)

Este YAML é parte integrante deste documento (não é um arquivo separado; não existe ainda um `.runbook.yaml` entregue à parte):

```yaml
name: cerebelo-orchestration
trigger: manual
agents:
- role: operador
profile: dono
input: sintoma (fluxo não rodou ou execução travada)
output: diagnóstico e ação tomada
steps:
- id: saude
agent: operador
action: conferir GET /api/v1/health
depends_on: []
- id: listar
agent: operador
action: conferir GET /fluxos e GET /execucoes
depends_on: [saude]
- id: eventos
agent: operador
action: ler eventos da execução travada
depends_on: [listar]
- id: agir
agent: operador
action: decidir (pelo cockpit ou CLI), retomar ou cancelar
depends_on: [eventos]
gates:
- after: eventos
criteria: causa identificada antes de cancelar qualquer execução
```

## Ver também

- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
- [Runbook — zylos-gateway](zylos-gateway.md)
