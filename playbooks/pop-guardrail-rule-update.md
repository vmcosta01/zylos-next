# POP — Atualização de Regras de Guardrail (Procedimento Operacional Padrão)
**Versão:** 1.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/soar-guardrail-enforcement.md`](./soar-guardrail-enforcement.md)
**Runbook Relacionado:** `runbooks/zylos-personalities.md`
**Público:** a dona do zylos e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 15-30 minutos

## 1. Objetivo
Este procedimento padroniza como adicionar, alterar ou remover regras de guardrail do `GuardrailEnforcer` (crate `zylos-personalities`, módulo `guardrails`), mantendo o gateway funcionando e com teste de regressão verde.

## 2. O que o código faz hoje
As regras de guardrail moram em `arquivo/modulos/zylos-personalities/guardrails.rs`. Uma regra (`GuardrailRule`) tem: nome único, descrição, roles aplicáveis (vazio = todos), padrão de rotina com curinga `*`, padrão de recurso opcional (ex.: `filesystem:/etc/*`), ação (`Permitir`, `Bloquear` com razão ou `PedirAprovacao`), prioridade (maior avalia primeiro) e o sinal de ativa.

O `GuardrailEnforcer` avalia as regras em ordem de prioridade: a primeira que casa decide. Se nenhuma casa, permite. Existe `with_defaults()` que cria regras de segurança padrão, `add_rule`/`remove_rule`, `list_rules`, `evaluate`, `stats` e `recent_decisions` para auditoria.

**Importante:** hoje NÃO existe ainda rota HTTP no gateway para criar, editar, listar ou remover regras de guardrail (`/api/v1/guardrails/...` não existe na lista de rotas). Não existe também persistência de regras em arquivo ou banco. As regras vivem em memória, definidas em código. Por isso este POP funciona por **mudança no código Rust** + recompilação e reinício do gateway, não por chamada de API.

## 3. Pré-Condições
- [ ] O gateway está parado ou você aceita reiniciá-lo no fim (as regras em memória voltam ao estado do código após o reinício)
- [ ] O terminal está na pasta do repositório (use `cd %USERPROFILE%\zylos-next` no Windows ou `cd ~/zylos-next`)
- [ ] `cargo --version` funciona
- [ ] Você sabe qual regra quer criar (nome, rotina que ela mira e ação: bloquear, pedir aprovação ou permitir)
- [ ] Nenhuma outra mudança em andamento na mesma pasta

Se qualquer pré-condição falhar, resolva antes de começar. Não inicie com o repositório em estado de dúvida.

## 4. Procedimento (Passos Numerados)

### Passo 1: Abrir o arquivo das regras (2 minutos)
```bash
code arquivo/modulos/zylos-personalities/guardrails.rs
```
**Output esperado:** o arquivo abre no editor. Localize o construtor `with_defaults()` e as chamadas a `GuardrailRule::block(...)`, `allow(...)` e `require_approval(...)`.
**Se falhar:** confirme que está na pasta certa com `git status`.

### Passo 2: Criar ou alterar a regra (5 minutos)
Escolha UMA das três formas, usando os construtores do código:
- Bloquear: `GuardrailRule::block("nome-da-regra", "padrao-rotina")`
- Permitir explicitamente: `GuardrailRule::allow("nome-da-regra", "padrao-rotina")`
- Pedir aprovação humana: `GuardrailRule::require_approval("nome-da-regra", "padrao-rotina")`

Complete com os builders que existem:
```rust
GuardrailRule::block("bloqueia-shell-contentcreator", "shell*")
.for_roles(vec![EmployeeRole::ContentCreator])
.for_resource("filesystem:/etc/*")
.with_description("ContentCreator não pode rodar shell em /etc")
.with_priority(85)
```

E registre a regra no `with_defaults()` com `enforcer.add_rule_sync(regra)`.

**Output esperado:** uma regra nova ou alterada dentro de `with_defaults()`, com nome único (nunca repetido).
**Se falhar:** o compilador mostra o erro; corrija o nome do builder e salve.

### Passo 3: Remover ou desativar uma regra (se for o caso) (2 minutos)
Para remover: apague o bloco da regra no `with_defaults()`. Para desativar sem apagar: acrescente `.disabled()` ao final da cadeia de builders.
**Output esperado:** a regra some (ou ganha `.disabled()`) e o resto do arquivo não muda.
**Se falhar:** reverta com `git checkout -- arquivo/modulos/zylos-personalities/guardrails.rs`.

### Passo 4: Compilar e rodar os testes do crate (5-10 minutos)
```bash
cargo test -p zylos-personalities
```
**Output esperado:** `test result: ok` em todas as seções, zero falhas. O módulo `guardrails` tem testes próprios dentro do arquivo.
**Se falhar:** leia a primeira falha; normalmente é uma regra que casa antes da que você queria (prioridade) ou um curinga escrito errado. Corrija e repita.

### Passo 5: Compilar o gateway inteiro (5-10 minutos)
```bash
cargo build --release
```
**Output esperado:** `Finished` sem erro vermelho.
**Se falhar:** rode `cargo build` (sem release) para ver o erro mais rápido e corrija.

### Passo 6: Reiniciar o gateway (2 minutos)
Não existe ainda um subcomando da CLI para reiniciar o gateway. Use os scripts que existem no repositório (no Windows, rode pelo WSL ou Git Bash):
```bash
bash scripts/zylos-stop.sh
bash scripts/zylos-start.sh
```

Alternativa: se o gateway está sob o `zylos-daemon`, matar o processo do `zylos-gateway` faz o daemon perceber (via `GET /api/v1/health`) e subi-lo de novo automaticamente com o binário novo.

**Output esperado:** o serviço volta a responder.
**Se falhar:** vá para § 6 Rollback.

### Passo 7: Conferir a saúde do gateway (1 minuto)
```bash
curl http://127.0.0.1:3000/api/v1/health
```
**Output esperado:** resposta com estado saudável (status `ok`).
**Se falhar:** rode `zylos doutor` (ou `zylos diagnostico`) e, se não resolver, vá para § 6 Rollback.

## 5. Validação Pós-Execução
- [ ] `cargo test -p zylos-personalities` passou
- [ ] `curl http://127.0.0.1:3000/api/v1/health` respondeu saudável
- [ ] A rota `GET /personalities` responde (prova que o crate carregou no gateway)
- [ ] Nenhuma tarefa do dia a dia passou a ser bloqueada sem motivo (faça uma pergunta de teste com `zylos perguntar` ao bot que você usa)
- [ ] O log de auditoria do enforcer (`recent_decisions`) mostra as decisões novas quando a rotina alvo roda (não existe ainda rota HTTP para isso; confira no teste unitário do crate ou no log do gateway)

## 6. Rollback
**Quando acionar:** o gateway não sobe, os testes falham e não há correção simples, ou a regra nova bloqueia algo que você precisa usar agora.

1. Desfaça a mudança no código:
```bash
git checkout -- arquivo/modulos/zylos-personalities/guardrails.rs
```
**Output esperado:** o arquivo volta ao conteúdo anterior.

2. Recompile:
```bash
cargo build --release
```
**Output esperado:** `Finished` sem erro.

3. Reinicie o gateway (Passo 6) e confirme a saúde (Passo 7).

**Validação pós-rollback:** `curl http://127.0.0.1:3000/api/v1/health` responde saudável e o uso normal do bot funciona.

**Notificação:** registre o motivo do rollback no livro de evidências do dia (ou anote na sua documentação), porque este POP precisa ser revisado após toda execução que terminou em rollback.

## 7. Quando NÃO Usar Este POP
- Ajustar limites de taxa por employee → isso é o `rate_limiter` (`arquivo/modulos/zylos-personalities/rate_limiter.rs`), não guardrail
- Exigir plano aprovado antes de uma rotina → use o `plan_first_gate` (`arquivo/modulos/zylos-personalities/plan_first_gate.rs`)
- Bloquear envio de dados sensíveis para fora → use `crates/zylos-egress` ou `crates/zylos-agent-shield`
- Regra que vira ação externa (deploy, pagamento) exigindo aprovação → veja `crates/zylos-approval`
- Classificar risco de comando de shell → use `crates/zylos-risco-comando`

## 8. Componentes
- `arquivo/modulos/zylos-personalities/guardrails.rs` — `GuardrailRule`, `GuardrailAction`, `GuardrailEnforcer`
- `crates/zylos-personalities/src/roles.rs` — os 8 `EmployeeRole` que as regras podem mirar
- `arquivo/modulos/zylos-personalities/routine_catalog.rs` — catálogo de rotinas referenciadas pelos padrões das regras
- `crates/zylos-personalities/src/lib.rs` — carrega o módulo `guardrails`

## 9. Runbook equivalente
O par `.runbook.yaml` deste POP (formato de `crates/zylos-documentos/src/runbook.rs`) deve conter, no mínimo:
```yaml
titulo: Atualização de regras de guardrail
documento: playbooks/pop-guardrail-rule-update.md
passos:
- descrever a regra desejada
- editar arquivo/modulos/zylos-personalities/guardrails.rs (with_defaults)
- rodar cargo test -p zylos-personalities
- rodar cargo build --release
- rodar scripts/zylos-stop.sh e scripts/zylos-start.sh
- conferir GET /api/v1/health
rollback:
- git checkout -- arquivo/modulos/zylos-personalities/guardrails.rs
- recompilar e reiniciar
- reconferir GET /api/v1/health
```

## 10. Histórico
| Versão | Data | Mudança |
|--------|------|---------|
| 1.0 | 2026-12-15 | Reescrita sobre o código real: sem rotas HTTP de guardrail (não existem), procedimento por edição de código + recompilação; reinício pelos scripts `zylos-stop.sh`/`zylos-start.sh` |
| 1.1 | 2026-12-15 | O playbook relacionado passa a ser `playbooks/soar-guardrail-enforcement.md` (o `playbooks/sop-governanca.md` não existe no repositório) |

## Ver também

- [Runbook — zylos-personalities (Personalidades de Agentes)](../runbooks/zylos-personalities.md)
