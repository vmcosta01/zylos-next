# Playbook: Cadeia de Custódia de Evidências

**Versão:** 1.1
**Data:** 2026-12-15
**Autor:** dono do zylos (revisado pelo próprio agente zylos)
**Gatilho:** suspeita de incidente de segurança, pedido de conferência de prova, ou necessidade de preservar evidências de uma execução
**Público-alvo:** a dona do sistema (uma pessoa que não programa) e o próprio agente zylos que executa o procedimento
**SLA:** registrar a evidência imediatamente; exportar para conferência em até 1 hora se a dona pedir

---

## 1. Visão Geral

Este playbook define a estratégia de preservação, verificação e exportação de evidências no zylos-next, um sistema pessoal de agentes de IA em Rust rodando no PC da dona. O objetivo é que toda prova (o que o agente viu, decidiu e produziu) fique num livro de evidências à prova de adulteração, e que qualquer verificação seja reproduzível por quem não programa.

**Runbooks associados (procedimento tático passo a passo):**

- `docs/formatos/evidencias-verificacao.md` — formato do hash `jcs1:` (RFC 8785) e como conferir em qualquer linguagem
- Runbooks dedicados de ledger e de certificação de provas em `runbooks/` não existem ainda; a execução técnica está neste documento e no runbook do formato acima.

**Componentes (onde o código mora):**

- `crates/zylos-evidence-ledger` — livro de evidências append-only, encadeado por hash, assinatura Ed25519, raiz de Merkle, exportação JSONL, cabeças assinadas (`cabeca.rs`), canonicalização JCS (`canonico.rs`) e citações de fatos (`fatos.rs`)
- `crates/zylos-verification` — níveis de certeza (`Ground`: Crido, Observado, Confirmado), provas com cadeia de evidência (`Proof`/`Evidence`), guardrail de falso-sucesso e painel adversarial
- `crates/zylos-assinatura` — assinatura Ed25519 de manifestos de skills e plugins
- `crates/zylos-audit-log` — trilha de auditoria de ações externas com hash de argumentos
- `apps/zylos-cli` — comandos da CLI, incluindo o subcomando `Evidencias`

---

## 2. Nível Sênior — Governança das Evidências

No zylos não existe equipe: quem decide é a dona do sistema; quem executa é o agente zylos; quem dá garantia criptográfica é o código. A matriz abaixo usa esses papéis.

### Matriz RACI

| Atividade | Responsible | Accountable | Consulted | Informed |
|-----------|-------------|-------------|-----------|----------|
| Registrar evidência no livro | agente zylos | dona do sistema | — | — |
| Verificar integridade da cadeia | agente zylos | dona do sistema | — | — |
| Autorizar exportação | dona do sistema | dona do sistema | — | — |
| Rotacionar chave de assinatura | agente zylos (com aprovação da dona) | dona do sistema | — | — |
| Investigar possível adulteração | agente zylos | dona do sistema | — | — |

### Requisitos e o que o código garante

| Requisito | Implementação real | Como conferir |
|-----------|--------------------|---------------|
| Imutabilidade | Livro append-only em SQLite WAL; cada entrada tem `payload_hash`, `previous_hash` e `entry_hash` | `GET /evidence/verificar` |
| Assinatura | Ed25519 sobre o `entry_hash` (`LedgerKeys`) | `GET /evidence/chave` |
| Cabeças assinadas guardadas fora do banco | `cabeca.rs` detecta livro Truncado ou Divergente | conferir JSONL das cabeças |
| Hash reproduzível entre linguagens | `jcs1:` + SHA-256 do JSON canônico RFC 8785 | `docs/formatos/evidencias-verificacao.md` |
| Verificação offline do export | `verificar_cadeia` sobre o JSONL, sem abrir o banco | conferir manualmente o arquivo exportado |
| Política de retenção (quente/morna/fria) | não existe ainda | — |
| Hold legal e purga segura | não existe ainda | — |
| Certificação de export (SOC2 etc.) | não existe ainda; o que há é a assinatura Ed25519 e a raiz de Merkle | — |

### Gates de decisão

| Gate | Condição objetiva | Ação |
|------|-------------------|------|
| G1 — Preservação | Suspeita confirmada pela dona? | Registrar tudo a partir de agora no livro com tag do incidente; não apagar nada |
| G2 — Integridade | `GET /evidence/verificar` reporta todas as checagens verdadeiras? | Se sim, seguir com a análise. Se não, tratar como adulteração: comparar com as cabeças assinadas e escalar à dona antes de qualquer decisão |
| G3 — Exportação | A dona pediu o export explicitamente? | Se sim, gerar o JSONL e conferir a cadeia do arquivo. Se não, não exportar |
| G4 — Rotação de chave | A chave atual foi comprometida? | Registrar entrada do tipo `rotacao_chave` assinada pela chave anterior; só com aprovação da dona |
| G5 — Descarte | Não existe política de descarte no código ainda | Nada é apagado |

### Trade-offs

- O livro é append-only de propósito: perder a conveniência de editar é o preço da prova. Correções entram como novas entradas, nunca como edições.
- A verificação offline via `verificar_cadeia` não precisa do banco: isso permite conferir o exportado em qualquer máquina, ao custo de confiar que o export veio do disco da dona.
- Cabeças assinadas guardadas fora do banco existem porque o banco sozinho não prova truncamento.

---

## 3. Nível Pleno — Fluxo de decisão e execução

### Fluxograma de decisão (texto estruturado)

- SE houve ação do agente que precise virar prova → ENTAO registrar no livro com tag (ex.: id da execução) → seguir.
- SE a dona desconfia de uma prova → ENTAO verificar a entrada e a cadeia → SE verificar falhar → ENTAO parar e comparar com as cabeças assinadas.
- SE a dona pedir exportação → ENTAO exportar JSONL → conferir a cadeia do arquivo exportado → entregar o arquivo.
- SENÃO → nada é gravado ou exportado sem pedido.

### Comandos e rotas reais (o que existe hoje)

- Verificar integridade de uma entrada: `GET /evidence/entries/:id/prova` e `GET /evidence/verificar`.
- Listar entradas: `GET /evidence/entries`.
- Estatísticas do livro: `GET /evidence/stats`.
- Chave pública de assinatura: `GET /evidence/chave`.
- Exportar tudo em JSONL: `GET /evidence/exportar`.
- Na CLI, o grupo de comandos de evidências existe (`zylos evidencias`, variante `Evidencias` do subcomando); as bandeiras detalhadas de snapshot/retention/export da versão anterior deste playbook **não existem** e foram removidas.
- Entradas por etiqueta: `EvidenceLedger::list_by_tag` no código; não há rota dedicada de busca por tag ainda.

### Tabela de escalação

| Situação | O que fazer | Prazo |
|----------|-------------|-------|
| Verificação de integridade falha | Parar; comparar o livro com as cabeças assinadas fora do banco; apresentar o resultado à dona | Imediato |
| Pedido de export sem pedido explícito da dona | Não exportar; perguntar à dona | — |
| Banco do livro inacessível (`ZYLOS_EVIDENCIAS_DB`) | Não tentar reparar por conta própria; reportar à dona | 30 min |
| Tentativa de apagar evidência (por agente ou mod) | Recusar; registrar o fato; avisar a dona | Imediato |

### Checklist de comunicação

Não há canal externo corporativo (Slack, PagerDuty): toda comunicação é com a dona, pelo cockpit web ou pela resposta do próprio agente. Template da mensagem: "Verifiquei X. Resultado: passou/falhou nas checagens Y e Z. O que decidi: W."

### Métricas de sucesso

- 100% das verificações de cadeia respondem por `GET /evidence/verificar` sem erro.
- Zero apagamentos ou edições de entradas (o livro nem permite; qualquer tentativa fica na trilha de auditoria do `crates/zylos-audit-log`).
- Export conferido offline com sucesso antes de ser usado.

---

## 4. Nível Júnior — Passo a passo de triagem (para a dona e para o agente em modo seguro)

### Verificar se uma evidência é confiável

1. Abra o cockpit ou rode `zylos` e peça as evidências (`zylos evidencias`).
2. Espere ver a lista de entradas com id, tipo, ator e descrição.
3. Peça a verificação da entrada; espere ver as checagens nomeadas (`payload_hash`, `entry_hash`, assinatura, elo com a anterior, sequência) todas marcadas como verdadeiras.
4. Se alguma checagem aparecer falsa → NÃO use a evidência → avise a dona imediatamente.

### Regras claras de quando NÃO agir

- NUNCA editar, apagar ou reescrever uma entrada do livro.
- NUNCA exportar sem a dona ter pedido.
- NUNCA aceitar "acho que passou": só vale o resultado com nível de certeza `Observado` ou `Confirmado` do `crates/zylos-verification`; `Crido` não é prova.
- Na dúvida sobre autorização de um export → perguntar à dona.

### Glossário

- **Ledger (livro de evidências):** caderno append-only onde cada página cita a anterior por hash.
- **`entry_hash`:** hash combinado do conteúdo + hash anterior + número de sequência; quebra se alguém mexer no meio.
- **Cabeça assinada:** recibo de "até aqui havia N entradas e a última era H", guardado fora do banco.
- **Merkle:** árvore de hashes que resume o livro inteiro numa raiz.
- **`jcs1:`:** formato de hash que qualquer linguagem reproduz (RFC 8785).
- **Ground:** nível de certeza — Crido (confiança), Observado (vi), Confirmado (duas fontes independentes confirmaram).

---

## 5. Referências Cruzadas

- **Runbook tático:** `docs/formatos/evidencias-verificacao.md` (formato e verificação do hash `jcs1:`).
- **SOAR:** a pasta `soar` e as rotas `/soar/...` existem no gateway; um workflow SOAR específico de coleta forense de evidências não existe ainda.
- **Documentos irmãos:** `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` (manifesto de documentos) e `docs/INDICE.md` (índice; manter atualizado com `cargo xtask indice` e `cargo xtask links`).
- **Provas formais:** regras de decisão de inteiros e bool vivem em `crates/zylos-provado`, com provas conferidas pelo job `cargo xtask provas`.
- **Dashboards de monitoramento:** não existem (sistema pessoal, sem Grafana); o acompanhamento é pelas rotas `GET /evidence/stats` e pela trilha do `crates/zylos-audit-log`.
- **Última revisão:** 2026-12-15.
- **Próxima revisão obrigatória:** 2027-03-15, ou imediatamente após qualquer incidente confirmado com verificação de cadeia falha.

## Ver também

- [POP — Verificação Independente do Livro de Evidências (Procedimento Operacional Padrão)](pop-evidencias-verificacao-independente.md)
- [Runbook: Evidence Ledger — livro de evidências à prova de violação](../runbooks/evidence-ledger.md)
- [RB-zylos-governanca-agente: Governança no Laço do Agente (F14)](../runbooks/rb-zylos-governanca-agente.md)
