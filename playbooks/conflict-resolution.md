# Playbook: Estratégia de Resolução de Conflitos Multi-Agente

**Versão:** 2.1
**Data:** 2026-12-15
**Próxima revisão obrigatória:** 2027-03-15
**Gatilho:** Conflito entre respostas de bots, decisão com outputs divergentes ou aprovação pendente no laço do agente
**Público-alvo:** A dona do sistema (uma pessoa que não programa) e o agente zylos que executa o procedimento
**SLA:** Conflito SEV-1 resolvido em menos de 30 minutos; conflito rotineiro em menos de 4 horas

---

## 1. Visão Geral

Este playbook define **QUANDO** usar cada estratégia de resolução de conflito e **QUEM** decide. O sistema é de uso pessoal, rodando no PC da dona (gateway local em 127.0.0.1:3000, supervisionado pelo `zylos-daemon`). Não existe equipe: os papéis abaixo são exercidos pela própria dona ou por bots do zylos. Para os passos técnicos, consulte o runbook associado.

**Runbooks associados:**

- [arquivo/operacao/runbooks/resolver-conflicts.md](../arquivo/operacao/runbooks/resolver-conflicts.md) — operação do comparador de outputs e do painel adversarial (o par `.runbook.yaml` correspondente fica registrado no índice de `crates/zylos-documentos`).

**Componentes do código envolvidos:**

- `crates/zylos-panel` — painel adversarial determinístico com votação por refutação.
- `crates/zylos-approval` — portões de aprovação HITL.
- `crates/zylos-independent-verifier` — verificador adversarial que valida apenas outputs, sem histórico.
- `crates/zylos-avaliacao` — avaliadores nomeados que explicam por que a execução falhou.
- `crates/zylos-evidence-ledger` — livro de evidências para registrar a decisão.

---

## 2. Nível Senior — Estratégia de Resolução

### Matriz de seleção de estratégia

| Cenário | Estratégia | Autoridade |
|---------|-----------|------------|
| Output não crítico, ≥5 bots respondendo | Voto por maioria (conselho) | Agente zylos |
| Bots com confiança diferenciada | Peso por confiabilidade do bot | Dona |
| Output crítico (dinheiro, legal, apagar dados) | Painel adversarial (`zylos-panel`) | Dona |
| Ambiguidade irresolvível | HITL obrigatório | Dona |
| Dados PII saindo para fora | HITL obrigatório + checagem de egress | Agente zylos |

### Matriz RACI

| Atividade | Responsible | Accountable | Consulted | Informed |
|-----------|-------------|-------------|-----------|----------|
| Escolher estratégia padrão de resolução | Agente zylos | Dona | — | — |
| Aprovar ação bloqueada por gate | Dona | Dona | Agente zylos | — |
| Registrar decisão no livro de evidências | Agente zylos | Agente zylos | — | Dona |
| Revisar padrão de conflito recorrente | Dona | Dona | Agente zylos | — |

### Gates de decisão

| Gate | Condição objetiva | Ação |
|------|-------------------|------|
| G1: Auto-resolução | Verificador independente confirma o output e não há PII | Resolver sem pedir à dona |
| G2: HITL | Ação externa, dados regulados ou refutação no painel adversarial | Bloquear até decisão na fila de aprovações |
| G3: Pós-resolução | Decisão registrada no livro de evidências | Permitir que o padrão alimente os avaliadores |

**Trade-off documentado:** a votação por maioria é rápida, mas um painel adversarial (`zylos-panel`) detecta falso-sucesso que a maioria aceitaria; por isso toda decisão crítica passa pelo painel, mesmo que 5 bots concordem.

---

## 3. Nível Pleno — Operação

### Fluxo de decisão

```
Conflito detectado → Envolve PII ou ação externa?
├─ SIM → HITL: aprovação entra na fila do gateway
└─ NÃO → Quantos bots divergem?
├─ ≥5 → Conselho (voto por maioria)
├─ 2 a 4 → Painel adversarial com refutação
└─ 1 → Verificador independente valida o output
→ Confirmado? → Aceitar
→ Senão → HITL
```

### Tabela de escalação

| Situação | Quem decide | Como é acionado | Tempo limite |
|----------|-------------|-----------------|--------------|
| Aprovação pendente em execução | Dona | Aprovação listada em `GET /aprovacoes` e decidida em `POST /aprovacoes/:id/decidir` | 30 minutos em SEV-1 |
| Aprovação de ação externa (cockpit v2) | Dona | `POST /api/v1/approval/resolve` | 30 minutos |
| Padrão novo de conflito | Dona | Resumo em `GET /evolucao/resumo` | 24 horas |
| Execução que deu errado | Agente zylos | Gravação vira caso de regressão em `crates/zylos-regressao` | Automático |

Não existe canal corporativo de plantão (Slack, PagerDuty): a escalação é sempre pela fila de aprovações do gateway, vista no cockpit.

### Métricas de sucesso

- Menos de 5% de falsos positivos do verificador (`crates/zylos-verification`, guardrail de falso-sucesso).
- Conflito SEV-1 fechado em menos de 30 minutos após a aprovação ser vista.
- Toda decisão registrada com hash de argumentos em `crates/zylos-audit-log`.

---

## 4. Nível Júnior — Triagem

### Passo 1: Ver se há aprovações pendentes

Comando: `zylos aprovacoes`

Esperado: lista das aprovações abertas com id e motivo. Se a lista vier vazia, o conflito já foi resolvido ou é entre outputs, não uma aprovação.

### Passo 2: Ver o estado da execução conflitante

Comando: `zylos execucao ver <id>`

Esperado: eventos da execução, incluindo qual ferramenta e quais bots divergiram.

### Passo 3: Decidir a aprovação

Comando: `zylos aprovar <id>` (ou rejeitar, se o output estiver errado)

Esperado: confirmação da decisão; a execução continua ou é cancelada.

### Quando NÃO agir e escalar para a dona

- O conflito envolve dados financeiros, médicos ou PII.
- A ação vai para fora do PC (enviar email, deploy, pagamento) sem aprovação registrada.
- Mais de 3 bots divergem e o painel adversarial não chegou a veredito.
- A dona não entende o que está sendo pedido — nunca chutar.

### Glossário

- **HITL:** human-in-the-loop; a ação espera a dona aprovar.
- **Painel adversarial:** comparação determinística de outputs com votação por refutação (`crates/zylos-panel`).
- **Verificador independente:** valida só o output final, sem ver a conversa (`crates/zylos-independent-verifier`).
- **Evidência:** registro assinado e à prova de adulteração do que foi decidido (`crates/zylos-evidence-ledger`).

---

## 5. Referências Cruzadas

- **Runbook:** [arquivo/operacao/runbooks/resolver-conflicts.md](../arquivo/operacao/runbooks/resolver-conflicts.md) (execução técnica passo a passo).
- **SOAR:** os fluxos de automação ficam em [docs/soar/SOAR_ARCHITECTURE.md](../docs/soar/SOAR_ARCHITECTURE.md) e os runbooks executáveis em `docs/soar/runbooks/` (ex.: `docs/soar/runbooks/hitl-approval.runbook.yaml`); o par `.md` ↔ `.runbook.yaml` fica registrado no índice de `crates/zylos-documentos`.
- **SOP/POP relacionado:** [playbooks/pop-approval-decide.md](pop-approval-decide.md) (como decidir uma aprovação) e [runbooks/rb-zylos-approval.md](../runbooks/rb-zylos-approval.md).
- **Playbook relacionado:** [playbooks/adversarial-audit.md](adversarial-audit.md).
- **Documentos do manifesto:** `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` e `AGENTS.md`.
- **Última revisão:** 2026-12-15. **Próxima revisão obrigatória:** 2027-03-15 (ou imediatamente após qualquer SEV-1/SEV-2).

Correção aplicada: o caminho inexistente `runbooks/resolver-conflictos.md` foi trocado pelo arquivo real `arquivo/operacao/runbooks/resolver-conflicts.md` (nas duas menções, agora com link relativo válido), além de ajustes menores de referências cruzadas para arquivos que existem.

## Ver também


