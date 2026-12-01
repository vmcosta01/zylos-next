# RB-zylos-soar: SOAR como fluxo com gatilho de incidente (F21)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F21 — SOAR real de ponta a ponta
**Componentes:** `apps/zylos-gateway/src/soar_api.rs` (incidentes, webhook, ações, modelos), `orchestrate_api.rs` (nós `ferramenta` `soar.*` e `condicao` com `expressao`), `livro.rs` (gancho do egress), `crates/zylos-fluxos/src/expressao.rs` (linguagem de condições), `crates/zylos-fluxos/src/lib.rs` (gatilho `incidente`), `crates/zylos-egress/src/varredura.rs` (segredos com nome), cockpit `soar_dashboard.rs`
**POP Relacionado:** [`pop-soar-ligar-origem.md`](../playbooks/pop-soar-ligar-origem.md)
**Modelos:** [`playbooks/soar/`](../playbooks/soar/README.md)
**Plano:** [PLANO-100 §F21](../docs/PLANO-100.md) · **Status:** [TRACKRECORD §F21](../docs/TRACKRECORD.md) · **Handoff:** [HANDOFF_F21](../docs/handoffs/HANDOFF_F21.md)

> Substitui, para o gateway, o motor de máquina de estados descrito em
> [`soar-incident-response.md`](./soar-incident-response.md) e [`fase6-soar-orchestration.md`](./fase6-soar-orchestration.md).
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

Operadores: `== != < <= > >=`, `contem`/`contém`/`contains`, `em`/`in`, `&&`/`e`/`and`, `||`/`ou`/`or`,
`!`/`nao`/`não`/`not`, parênteses. Caminhos com `.`, `[n]` e `['chave']`. Strings comparam sem
diferenciar maiúsculas. Severidade ordena: `info < baixa < media < alta < critica` (aceita os nomes em inglês).
Tipos diferentes dão `falso`, nunca erro em execução.

No filtro do gatilho só valem as raízes do incidente (`origem`, `severidade`, `categoria`, `titulo`, `descricao`,
`ativos`, `dados`, `id`, `recebido_em`). Num nó `condicao` com `expressao`, o contexto são as saídas dos nós
anteriores mais o alias `incidente`.

### 2.3 Ações `soar.*` (nó `ferramenta`)

| Ação | Argumentos | Guarda |
|---|---|---|
| `soar.avisar` | `texto`, `chat?` | Telegram configurado (`ZYLOS_TELEGRAM_TOKEN`, `ZYLOS_TELEGRAM_BOT`, `ZYLOS_TELEGRAM_CHATS`); o texto passa pelo egress |
| `soar.revogar_segredo` | `nome` ou `nomes` | Precisa de nó `humano` aprovado antes; apaga do cofre do tenant |
| `soar.abrir_issue` | `repo` (`dono/nome`), `titulo`, `corpo`, `sem_aprovacao?` | `humano` aprovado antes ou `"sem_aprovacao": true`; `GITHUB_TOKEN` do cofre (ou do ambiente no tenant `local`); `ZYLOS_GITHUB_API` troca a base |

Cada ação grava evidência `soar_acao` com o hash dos argumentos.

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
curl -s localhost:3000/api/v1/soar/playbooks | jq '.[].id'
curl -s localhost:3000/api/v1/soar/events | jq '.[0] | {id, severidade, execucoes}'
curl -s localhost:3000/api/v1/evidence/verificar | jq .   # cadeia do livro íntegra
```

## 4. Nível Júnior: problemas comuns

| Sintoma | Causa | O que fazer |
|---|---|---|
| Webhook devolve 404 | Origem não criada neste tenant | [POP](../playbooks/pop-soar-ligar-origem.md) passo 1; confira `?tenant=` |
| Webhook devolve 401 | Assinatura errada (corpo alterado, segredo trocado) | Recrie a origem e atualize o segredo no remetente |
| Incidente sem execuções | Nenhum filtro casou | Veja o filtro em `/soar/playbooks`; teste em `POST /soar/events` |
| Execução falhou em `soar.revogar_segredo` | Sem `humano` aprovado antes, ou nome fora do cofre | Corrija o fluxo; revogue à mão em `/cofre` |
| Nada chega no Telegram | Variáveis do Telegram ausentes | Configure e repita pelo painel SOAR → Testar |
