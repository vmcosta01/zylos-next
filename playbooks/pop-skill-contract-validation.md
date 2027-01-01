# POP — Validação de Skill Contracts (Procedimento Operacional Padrão)

**Versão:** 2.2
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/skill-evolution-lifecycle.md`](./skill-evolution-lifecycle.md)
**Runbook Relacionado:** [`runbooks/fase5-skills-registry.md`](../runbooks/fase5-skills-registry.md) (complemento: `docs/soar/runbooks/skills-registry.runbook.yaml`)
**Público:** você (dona do zylos) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 10-15 minutos

## 1. Objetivo

Este POP padroniza a verificação de que as skills instaladas no zylos têm contratos formais (P, O, A, V, F) válidos e que o registry de skills está íntegro antes de o sistema usar essas skills em execuções.

## 2. Pré-Condições

Antes de começar, confira cada item. Se algum falhar, resolva antes de continuar:

- [ ] O gateway está rodando: abra `http://127.0.0.1:3000/api/v1/health` no navegador ou rode `curl http://127.0.0.1:3000/api/v1/health`. Esperado: resposta de status saudável (JSON).
- [ ] O código do repositório está compilado: rode `cargo build -p zylos-skills`. Esperado: `Finished` sem erro.
- [ ] A pasta de skills existe: confira `%USERPROFILE%\.zylos\skills\` (variável `ZYLOS_SKILLS_DIR`).
- [ ] Você sabe o nome das skills instaladas (o Passo 2 lista isso).
- [ ] Não há execução de agente em andamento (nada rodando pelo cockpit ou pela CLI neste momento).

## 3. Procedimento

### Passo 1: Validar os contratos no código-fonte (até 3 minutos)

Rode os testes do crate de skills, que incluem os testes de `contract.rs` (estrutura `(P, O, A, V, F)`):

```bash
cargo test -p zylos-skills
```

**Output esperado:** linhas `test result: ok.` para cada módulo de teste, sem `FAILED`.

**Se falhar:** leia o primeiro erro mostrado. Em geral é uma skill ou um contrato com campo faltando. Corrija o arquivo apontado pelo teste e rode de novo. Se não souber corrigir, anote o erro e vá para § Rollback.

### Passo 2: Listar as skills instaladas (até 2 minutos)

Pela CLI:

```bash
zylos skills listar
```

Ou pela rota do gateway:

```bash
curl http://127.0.0.1:3000/skills/instaladas
```

**Output esperado:** lista em JSON com nome, versão e descrição de cada skill instalada. Anote os nomes — você vai usá-los nos passos seguintes.

**Se falhar:** confira se `ZYLOS_SKILLS_DIR` aponta para a pasta certa. A rota que lista os contratos formais publicados existe no gateway (GET `/skills/contracts`); rode `curl http://127.0.0.1:3000/skills/contracts` para ver os contratos.

### Passo 3: Validar uma skill contra o schema JSON (até 2 minutos)

O crate tem um validador three-phase (schema, semântica, integração) em `crates/zylos-skills/src/schema.rs`, com o `DEFAULT_SKILL_SCHEMA` embutido. Ele é exercido pelos testes do Passo 1. Para conferir uma skill específica por nome:

```bash
curl http://127.0.0.1:3000/skills/instaladas/NOME-DA-SKILL
```

**Output esperado:** JSON com os metadados da skill (nome, versão, tags, digest). Um endpoint de validação de contrato por HTTP (`POST.../validate`) **não existe ainda** — a validação formal é feita em load-time pela função `validate()` do contrato, dentro do gateway, e pelos testes do Passo 1.

**Se falhar:** a skill não está instalada com esse nome. Volte ao Passo 2 e copie o nome exato.

### Passo 4: Conferir a integridade do registry (até 3 minutos)

O registry guarda um digest SHA-256 de cada `SKILL.md` e consegue detectar conteúdo alterado. Isso é coberto pelos testes do Passo 1 (`verify_integrity`). Para ver as skills sugeridas (candidatas geradas pelo miner, que só viram skills oficiais após aprovação):

```bash
curl http://127.0.0.1:3000/skills/sugeridas
```

**Output esperado:** lista de candidatos com status. Nenhum candidato deve ser promovido sem passar pela avaliação do eval flywheel.

**Se falhar:** se aparecer candidato marcado como aprovado que você não reconhece, anote o nome e não instale. Rode `zylos skills listar` de novo para confirmar que nada foi instalado sozinho.

### Passo 5: Conferir o grafo de evolução das skills (até 2 minutos)

O grafo de evolução (Extends, Replaces, Repairs, DependsOn) fica no `zylos-skills` (arquivo `crates/zylos-skills/src/evolution.rs`). A rota para consultá-lo pelo gateway é:

```bash
curl http://127.0.0.1:3000/hermes/skill-evolution/graph
```

**Output esperado:** JSON do grafo, sem ciclo de dependência (`has_cycles` falso quando exposto nos dados).

**Se falhar:** anote a resposta e vá para § Rollback. Dependência circular entre skills é motivo para não usar as skills envolvidas até corrigir.

### Passo 6: Verificar o lint de escrita das skills (até 2 minutos)

O módulo `escrita.rs` aplica regras de lint aos `SKILL.md` (autoconferência no fim, rótulo de origem em números, regras no topo, referências, diagnóstico). Ele roda dentro do sistema; para conferir manualmente, rode os testes que o cobrem:

```bash
cargo test -p zylos-skills escrita
```

**Output esperado:** `test result: ok.`

**Se falhar:** o teste aponta qual regra de lint quebrou em qual estrutura; ajuste o `SKILL.md` indicado.

## 4. Validação Pós-Execução

- [ ] `cargo test -p zylos-skills` passou inteiro.
- [ ] `curl http://127.0.0.1:3000/api/v1/health` continua respondendo bem depois de tudo.
- [ ] `GET /skills/instaladas` lista as mesmas skills de antes (nenhuma skill sumiu ou apareceu sozinha).
- [ ] Nenhum candidato de `/skills/sugeridas` foi instalado sem sua aprovação.
- [ ] O grafo de evolução não mostra dependência circular.
- [ ] Se algo foi corrigido, registre o que mudou no seu caderno de anotações (o zylos usa `crates/zylos-audit-log` para ações externas; a edição manual de `SKILL.md` não gera registro automático).

## 5. Rollback

Acione o rollback se: algum teste quebrou de um jeito que você não consegue corrigir, o grafo de evolução ficou com ciclos, ou uma skill mudou de conteúdo sem você ter mudado nada.

1. Anote o nome e o caminho de cada skill envolvida (Passo 2 e Passo 3).
2. Não há comando de reverter skill por HTTP no gateway (**não existe ainda**; o módulo `evolution.rs` tem `retire`/`deprecate` em código, mas nenhuma rota o expõe). Reverta manualmente: devolva o arquivo `SKILL.md` alterado para o conteúdo anterior (use o histórico do git do repositório, se a pasta de skills for versionada, ou sua cópia de segurança em `%USERPROFILE%\.zylos\`).
3. Rode `cargo test -p zylos-skills` de novo. Esperado: `test result: ok.`
4. Rode `zylos skills listar` e confira que a lista voltou ao estado do começo.
5. Se o problema persistir, desligue a skill problemática da lista de ativas no seu `index.json` da pasta de skills e registre o incidente no seu caderno.

Validação pós-rollback: repita todos os itens de § Validação Pós-Execução.

## 6. Quando NÃO Usar Este POP

- Você quer auditar comandos de shell ou detectar PII em saídas → isso é trabalho de `crates/zylos-risco-comando` e `crates/zylos-agent-shield`, não de contratos de skill.
- Você quer minar novas skills dos logs de execução → consulte o módulo `miner.rs` (`arquivo/modulos/zylos-skills/miner.rs`) e os candidatos em `GET /skills/sugeridas`; o miner já tem gate próprio de aprovação.
- Você quer agendar rotinas de skills → veja o scheduler (`arquivo/modulos/zylos-skills/scheduler.rs`); este POP não agenda nada.
- Você quer validar um comando antes de executar → use os aprovadores HITL (`crates/zylos-approval` e as rotas `/aprovacoes`).
- Você quer gerenciar o ciclo de vida (merge, deprecação, substituição) de skills ao longo do tempo → use o playbook pai [`playbooks/skill-evolution-lifecycle.md`](./skill-evolution-lifecycle.md).

## 7. Histórico

| Versão | Data | Mudança |
|--------|------|---------|
| 2.2 | 2026-12-15 | Playbook pai corrigido para `playbooks/skill-evolution-lifecycle.md` e runbook para `runbooks/fase5-skills-registry.md` (o caminho `playbooks/sop-skills.md` não existe e foi removido). |
| 2.1 | 2026-12-15 | Playbook pai e runbook do componente marcados como "não existe ainda" (não há link para arquivo não confirmado). |
| 2.0 | 2026-12-15 | Reescrita sobre o código atual: rotas reais (`/skills/instaladas`, `/skills/contracts`, `/skills/sugeridas`, `/hermes/skill-evolution/graph`), remoção de rotas de validação e revert por HTTP que não existem, ajuste para uso pessoal no Windows. |
| 1.0 | 2026-11-11 | Criação inicial. |

## 8. Componentes

- `crates/zylos-skills/src/contract.rs` — estrutura do contrato (P, O, A, V, F) e `validate()`
- `crates/zylos-skills/src/schema.rs` — validação three-phase, `DEFAULT_SKILL_SCHEMA`, `validate_ci`
- `crates/zylos-skills/src/registry.rs` — `SkillRegistry`, digest SHA-256, `verify_integrity`
- `crates/zylos-skills/src/evolution.rs` — grafo de evolução (`retire`, `merge`, `has_cycles`)
- `crates/zylos-skills/src/escrita.rs` — lint de `SKILL.md`
- `arquivo/modulos/zylos-skills/miner.rs` — candidatos com gate anti-falso-positivo
- `crates/zylos-skills/src/eval.rs` — eval flywheel (LLM como juiz)
- `arquivo/modulos/zylos-skills/trajectory.rs` — fora da compilação desde 2027-01-01: conversão de HANDOFF/playbook em contrato
- Rotas do gateway usadas: `GET /api/v1/health`, `GET /skills/instaladas`, `GET /skills/instaladas/:nome`, `GET /skills/contracts`, `GET /skills/sugeridas`, `GET /hermes/skill-evolution/graph`
- CLI: `zylos skills listar`

## Referências

- Fatos do código deste repositório (seções Crates e apps e Rotas do gateway).
- Skill `pop-author` (em `skills/`), que define as 7 seções obrigatórias deste documento.

## Ver também


