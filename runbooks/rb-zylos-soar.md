# RB-zylos-soar: SOAR como fluxo com gatilho de incidente (F21)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F21 — SOAR real de ponta a ponta
**Componentes:** `apps/zylos-gateway/src/soar_api.rs` (incidentes, webhook, ações, modelos), `orchestrate_api.rs` (nós `ferramenta` `soar.*` e `condicao` com `expressao`), `livro.rs` (gancho do egress), `crates/zylos-fluxos/src/expressao.rs` (linguagem de condições), `crates/zylos-fluxos/src/lib.rs` (gatilho `incidente`), `crates/zylos-egress/src/varredura.rs` (segredos com nome), cockpit `soar_dashboard.rs`
**POP Relacionado:** [`pop-soar-ligar-origem.md`](../playbooks/pop-soar-ligar-origem.md)
**Modelos:** [`playbooks/soar/`](../playbooks/soar/README.md)
**Plano:** [PLANO-100 §F21](../docs/PLANO-100.md) · **Status:** [TRACKRECORD §F21](../docs/TRACKRECORD.md) · **Handoff:** [HANDOFF_F21](../docs/handoffs/HANDOFF_F21.md)

> Substitui, para o gateway, o motor de máquina de estados descrito em
> [`soar-incident-response.md`](rb-zylos-soar.md) e [`fase6-soar-orchestration.md`](rb-zylos-soar.md).
> O crate `zylos-soar` continua existindo (biblioteca e testes), mas o gateway não o carrega mais.

---

## 1. Visão geral

Decisão 21.4: **um playbook SOAR é um fluxo** (`zylos-fluxos`) com o gatilho `incidente`. Não há um
segundo motor. O caminho é:

```
POST /api/v1/soar/webhook/<origem>   (HMAC por origem, sem login)
POST /api/v1/soar/events             (com login)
egress barra segredo do cofre        (gancho do livro de evidências)
Sentinela pede remediação            (ParaIncidentes)
          │
          ▼
  soar_api::normalizar → incidente {id, origem, severidade, categoria, titulo, descricao, ativos, dados, recebido_em}
          │  grava em <ZYLOS_SOAR_DIR|~/.zylos/soar>/<tenant>/incidentes/<id>.json
          │  evidência soar_incidente no livro
          ▼
  fluxos do tenant com incidente.filtro verdadeiro → fluxos_api::lancar (entradas {"incidente": …})
          │  nós: agente (bot com governança F14), humano (caixa F15), condicao (expressao), ferramenta soar.*
          ▼
  fim da execução → evidência soar_execucao + estado no incidente
```

## 2. Nível Senior

### 2.1 Decisões

| Decisão | Racional | Alternativa rejeitada |
|---|---|---|
| Playbook = fluxo com gatilho `incidente` | Um motor só: versões, execução durável, cockpit e aprovação já existem nos fluxos | Manter a máquina de estados do `zylos-soar` |
| Linguagem própria de condições (`zylos_fluxos::expressao`) | Sem acesso a nada além do contexto; erro aparece na validação; limite de 2000 caracteres e 40 níveis | `evalexpr` (traz funções e atribuição) |
| Segredo do webhook por origem no cofre do tenant (`SOAR_ORIGEM_<ORIGEM>`) | Revogável, por tenant, nunca em texto no `gateway.toml` | Chave única em config |
| Chave de auditoria = chave do livro de evidências | Uma trilha só, já guardada no cofre; `[soar] audit_key` foi removido | `AuditTrail` separado com chave fixa |
| Ações que mexem no cofre exigem `humano` aprovado antes no mesmo fluxo | Revogar é irreversível | Confiar no autor do fluxo |

### 2.2 Linguagem de condições

Operadores: `== != < <= > >=`, `contem`/`contém`/`contains`, `comeca_com`/`começa_com`/`starts_with`, `em`/`in`, `&&`/`e`/`and`, `||`/`ou`/`or`,
`!`/`nao`/`não`/`not`, parênteses. Caminhos com `.`, `[n]` e `['chave']`. Strings comparam sem
diferenciar maiúsculas. Severidade ordena: `info < baixa < media < alta < critica` (aceita os nomes em inglês).
Tipos diferentes dão `falso`, nunca erro em execução.

No filtro do gatilho só valem as raízes do incidente (`origem`, `severidade`, `categoria`, `titulo`, `descricao`,
`ativos`, `dados`, `id`, `recebido_em`). Num nó `condicao` com `expressao`, o contexto são as saídas dos nós
anteriores mais o alias `incidente`.

### 2.3 Ações `soar.*` (nó `ferramenta`)

| Ação | Argumentos | Guarda |
|---|---|---|
| `soar.avisar` | `texto`, `chat?` | Telegram da instalação (`ZYLOS_TELEGRAM_TOKEN`, `ZYLOS_TELEGRAM_BOT`, `ZYLOS_TELEGRAM_CHATS`): só o tenant `local`; `chat` tem de estar na lista |
| `soar.revogar_segredo` | `nome` ou `nomes` | Precisa de um nó `humano` **ancestral** aprovado de verdade na caixa (`fluxo.humano`); entradas e saídas de outros nós não contam; apaga do cofre do tenant |
| `soar.abrir_issue` | `repo` (`dono/nome`, só letras, dígitos, `-_.`), `titulo`, `corpo`, `sem_aprovacao?` | `humano` ancestral aprovado ou `"sem_aprovacao": true`; `GITHUB_TOKEN` do cofre (ou do ambiente no tenant `local`); `ZYLOS_GITHUB_API` troca a base |
| `soar.diagnosticar` | `minutos` | Só lê a saúde e os registros do zylos; só o tenant `local` |
| `soar.reiniciar_zylos` | nenhum | `humano` ancestral aprovado por quem administra; só o tenant `local`; só com o daemon ou o app por cima, e nunca nos 2 primeiros minutos |
| `soar.reiniciar_travado` | nenhum | Sem `humano`: a ação confere na hora se algo travou e recusa se não; no máximo 2 vezes em 24 horas, com 1 hora entre elas; de resto, como `soar.reiniciar_zylos` |

Cada ação grava evidência `soar_acao` com o hash dos argumentos. Texto que sai (Telegram, issue) passa
pelo egress: segredos do operador, valores do cofre do tenant e formatos de chave (`sk-`, `ghp_`...) barram.

### 2.4 Proteções da entrada

| Proteção | Valor | Onde |
|---|---|---|
| Repetição | mesmo `(origem, categoria, título, ativos)` em 10 min devolve o incidente anterior com `repetido: true` e não roda nada | `Incidentes::admitir` (replay do webhook e laço egress → playbook → egress) |
| Limite | 30 incidentes novos por minuto por tenant; acima, `429` | `MAX_POR_MINUTO` |
| Corpo do webhook | 256 KiB; acima, `413` | `MAX_CORPO_WEBHOOK` |
| Origens reservadas | `egress` e `sentinela` só o gateway usa; API, webhook e orquestrador recebem `400` | `ORIGENS_INTERNAS` |
| Nome da origem | `a-z`, `0-9` e `_` (o `-` colidia com `_` no nome do cofre) | `origem_valida` |
| `?tenant=` do webhook | até 64 caracteres; tenant sem cofre dá `404` sem entrar no cache | `post_webhook`, `Cofres::valores` |
| Tenant do egress | vem do registro do livro (`GovernancaEgress::com_tenant`); sem tenant, nada é aberto | `ligar_egress` |

## 3. Nível Pleno

### 3.1 Rotas (`/api/v1`)

| Método | Rota | Quem |
|---|---|---|
| POST | `/soar/webhook/:origem[?tenant=]` | Sem login; `X-Zylos-Assinatura: sha256=<hex>` ou `X-Hub-Signature-256` |
| GET/POST | `/soar/origens` | Lista / cria (dono ou admin); o segredo aparece uma vez |
| DELETE | `/soar/origens/:origem` | Dono ou admin |
| GET/POST | `/soar/events` | Lista / cria incidente com login |
| GET | `/soar/events/:id` | Incidente com execuções e evidência |
| GET | `/soar/playbooks` | Fluxos do tenant com gatilho `incidente` |
| GET | `/soar/execucoes` | Execuções com origem `incidente` |
| GET | `/soar/modelos`, POST `/soar/modelos/:id/instalar` | Os 3 modelos de `playbooks/soar/` |

### 3.2 Verificações rápidas

```bash
curl -s localhost:3000/api/v1/soar/playbooks | jq '.playbooks[].id'
curl -s localhost:3000/api/v1/soar/events | jq '.incidentes[0] | {id, severidade, execucoes}'
curl -s localhost:3000/api/v1/evidence/verificar | jq .   # cadeia do livro íntegra
```

## 4. Nível Júnior: problemas comuns

| Sintoma | Causa | O que fazer |
|---|---|---|
| Webhook devolve 404 | Origem não criada neste tenant | [POP](../playbooks/pop-soar-ligar-origem.md) passo 1; confira `?tenant=` |
| Webhook devolve 401 | Assinatura errada (corpo alterado, segredo trocado) | Recrie a origem e atualize o segredo no remetente |
| Webhook devolve 429 | Mais de 30 incidentes por minuto no tenant | Agrupe os alertas no remetente |
| Resposta com `repetido: true` | O mesmo incidente chegou há menos de 10 min | Nada a fazer: o primeiro já rodou os playbooks |
| `soar.avisar` falha em outro tenant | O Telegram é da instalação | Use outro canal ou rode no tenant `local` |
| Incidente sem execuções | Nenhum filtro casou | Veja o filtro em `/soar/playbooks`; teste em `POST /soar/events` |
| Execução falhou em `soar.revogar_segredo` | Sem `humano` aprovado antes, ou nome fora do cofre | Corrija o fluxo; revogue à mão em `/cofre` |
| Nada chega no Telegram | Variáveis do Telegram ausentes | Configure e repita pelo painel SOAR → Testar |

## Complemento de 2026-12-25: incidentes SOAR

### Como usar (passo a passo simples)

1. Crie a origem no painel SOAR ou pela API `POST /soar/origens`.
2. Guarde o segredo que aparece uma vez só. Ele fica no cofre do tenant.
3. Aponte o remetente para `POST /soar/webhook/:origem`.
4. Envie a assinatura HMAC-SHA256 do corpo no cabeçalho `X-Zylos-Assinatura: sha256=<hex>`.
5. O GitHub pode usar `X-Hub-Signature-256` no lugar.
6. O gateway cria o incidente e roda os fluxos que casam com o filtro.
7. Veja o resultado no painel SOAR, em execuções e evidências.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli soar list-playbooks` | Listaos fluxos com gatilho `incidente` |
| `zylos-cli soar submit-event <EVENT_PATH>` | Envia um evento SOAR de um arquivo JSON ou YAML |

| Variável | Para que serve |
|---|---|
| `ZYLOS_SOAR_DIR` | Pasta onde ficam os incidentes do SOAR (lida ao iniciar o gateway) |
| `ZYLOS_GITHUB_API` | Troca a base da API do GitHub |
| `ZYLOS_TELEGRAM_TOKEN` | Token do Telegram da instalação |
| `ZYLOS_TELEGRAM_BOT` | Nome do bot do Telegram |
| `ZYLOS_TELEGRAM_CHATS` | Chats permitidos para `soar.avisar` |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Webhook devolve 404 | Origem não criada neste tenant, ou tenant sem cofre | Crie a origem e confira `?tenant=` |
| Webhook devolve 401 | Assinatura errada ou segredo trocado | Recrie a origem e atualize o segredo no remetente |
| Webhook devolve 429 | Mais de 30 incidentes por minuto | Agrupe os alertas no remetente |
| Resposta com `repetido: true` | Mesmo `(origem, categoria, título, ativos)` há menos de 10 min | Nada a fazer: o primeiro já rodou |
| Incidente sem execuções | Nenhum filtro casou | Veja o filtro em `/soar/playbooks` |
| Execução falhou em `soar.revogar_segredo` | Sem `humano` ancestral aprovado antes | Corrija o fluxo ou revogue à mão em `/cofre` |
| Nada chega no Telegram | Variáveis do Telegram ausentes | Configure e repita pelo painel SOAR (se repetir em menos de 10 min, a resposta vem com `repetido: true`) |

### Limites e riscos

- O corpo do webhook tem no máximo 256 KiB. Acima disso, devolve `413`.
- O mesmo incidente em 10 min não roda de novo.
- O limite é de 30 incidentes novos por minuto por tenant.
- As origens `egress` e `sentinela` são só do gateway.
- O nome da origem usa só `a-z`, `0-9` e `_`.
- `soar.avisar` só funciona no tenant `local` e o `chat` tem de estar em `ZYLOS_TELEGRAM_CHATS`.
- `soar.revogar_segredo` exige um `humano` ancestral aprovado antes no mesmo fluxo.
- `soar.abrir_issue` exige `humano` aprovado ou `"sem_aprovacao": true`.
- Texto que sai passa pelo egress. Segredos do cofre são barrados.
- A condição tem limite de 2.000 caracteres e 40 níveis de profundidade.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real (o 34.5 é 🟡; os 21.x são ✅).

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 21.1 | Avaliador de condições | `crates/zylos-fluxos/src/expressao.rs` |
| 21.2 | Webhook ligado ao executor | `POST /soar/webhook/:origem` |
| 21.3 | Passos que chamam o agente | `soar.avisar`, `soar.revogar_segredo`, `soar.abrir_issue`; desde a F100, `soar.diagnosticar`, `soar.reiniciar_zylos` e `soar.reiniciar_travado` |
| 21.4 | Avaliar fundir com Fluxos | playbook = fluxo com gatilho `incidente` (ADR-063); gateway não carrega mais o motor do `zylos-soar` |
| 21.5 | Chave de auditoria no cofre | Sai `[soar] audit_key` e o `AuditTrail` com chave fixa; trilha no livro de evidências |
| 21.6 | Painel com dados reais | `soar_dashboard.rs` |
| 21.7 | Playbooks de exemplo | `playbooks/soar/` |
| 34.5 | Investigador de CI vermelho | 🟡 `apps/zylos-gateway/src/ci_repair.rs` (veio do `zylos-soar`) |

## Ver também


