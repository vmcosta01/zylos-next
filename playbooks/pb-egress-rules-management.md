# PB-002: Gerenciamento de Regras de Egress

**Versão:** 1.1.0
**Última atualização:** 2026-12-15
**Responsável:** a pessoa dona desta instalação (decide) e o próprio agente zylos (executa)
**POP relacionado:** [pop-egress-false-positive.md](./pop-egress-false-positive.md)
**Runbook relacionado:** [rb-zylos-egress.md](../runbooks/rb-zylos-egress.md)
**SOAR relacionado:** [soar-egress-block-response.md](../docs/soar/soar-egress-block-response.md)

## 1. Visão Geral

**Cenário coberto:** criar, testar, ativar e remover regras customizadas de detecção de dados sensíveis no verificador de egress (`crates/zylos-egress`). Regras customizadas servem para padrões específicos desta pessoa (IDs internos, códigos de projeto, formatos proprietários) que os padrões embutidos não pegam.

**Gatilhos de ativação:**
- Manual: um vazamento ou quase-vazamento mostrou um padrão que o egress não detecta.
- Manual: um falso positivo recorrente apontado pelo POP de falso positivo pede ajuste de regra.

**Componentes (código real):**
- `crates/zylos-egress/src/schema.rs` — tipos `SensitiveCategory`, `SensitiveFinding`, `EgressCheckResult`, `EgressRule`.
- `crates/zylos-egress/src/checker.rs` — motor `EgressChecker` com padrões embutidos e `with_custom_rules`.
- `crates/zylos-egress/src/varredura.rs` — varredura dos argumentos das ferramentas (segundos como hashes SHA-256).
- `crates/zylos-egress/src/lib.rs` — tabela dos endpoints do gateway.

**Rotas do gateway (documentadas em `crates/zylos-egress/src/lib.rs`):**
- `GET /api/v1/egress/rules` — lista as regras customizadas.
- `POST /api/v1/egress/rules` — cria uma regra customizada.
- `DELETE /api/v1/egress/rules/:id` — remove uma regra.
- `POST /api/v1/egress/check` — verifica um texto e devolve os achados e a versão redigida.
Não existe ainda rota para desativar uma regra sem apagar (não há `PATCH` nem `PUT` em `/api/v1/egress/rules`).

**SLA/RTO/RPO:** não há SLA de disponibilidade (sistema pessoal rodando no PC da dona). RTO: o tempo de reiniciar o `zylos-gateway` — não existe ainda recarga de regras a quente no código anexado. RPO: o que o store do gateway persistir; se a persistência das regras não estiver configurada, tratar como "não existe ainda" e recriar as regras após um reinício.

**Runbooks referenciados:** [rb-zylos-egress.md](../runbooks/rb-zylos-egress.md) (execução passo a passo). Os comandos técnicos estão lá e na seção Júnior deste playbook.

## 2. Nível Senior (a pessoa dona da instalação)

**RACI:**

| Papel | Responsabilidade |
|---|---|
| Dona da instalação (você) | Accountable: aprova a criação e a remoção de regras; decide os gates |
| Agente zylos (bot de correção) | Responsible: cria, testa e remove as regras via API, sob aprovação |
| Verificador de egress (`zylos-egress`) | Consulted: devolve os achados que mostram se a regra funciona |
| Livro de recibos (`recibo.rs`) | Informed: cada envio bloqueado fica registrado antes de sair |

**Severidade:**
- SEV-1: dado real (segredo, CPF, cartão) saiu da máquina sem detecção. Criar regra imediatamente e revisar o runbook de egress.
- SEV-2: dado real foi detectado e bloqueado, mas só porque a pessoa percebeu (a regra embutida não pegaria).
- SEV-3: falso positivo recorrente atrapalhando o trabalho (mais de 5 por dia).
- SEV-4: melhoria preventiva (padrão novo que ainda não vazou nada).

**Gates de decisão:**
- Gate 1 (criar → ativar): a regra só fica com `blocks: true` depois de uma semana rodando com `blocks: false` e nenhum falso positivo constatado.
- Gate 2 (ativar → remover): uma regra só é apagada se o padrão não existe mais OU se virou padrão embutido. O contrário (desativar sem apagar) não existe ainda via API.
- Gate 3 (bloqueio → rollback): três falsos positivos em uma semana com `blocks: true` → remover a regra no mesmo dia.

**Trade-offs documentados:** regras bloqueantes dão segurança e dão atrito (todo envio com casamento vira bloqueio ou pedido de aprovação). Por isso a ordem é sempre `blocks: false` primeiro. Padrões universais (e-mail, CPF) já são embutidos no `checker.rs`; regra customizada é só para o que é específico daqui.

## 3. Nível Pleno (o agente zylos que executa)

**Fluxo de decisão:**
- SE um vazamento ou teste mostrar um padrão não detectado, ENTÃO criar a regra com `blocks: false`.
- SE após 1 semana o `POST /api/v1/egress/check` não der falso positivo em textos comuns, ENTÃO recriar a regra com `blocks: true`.
- SE aparecer falso positivo recorrente (mais de 5 por dia), ENTÃO seguir o POP de falso positivo; se não resolver, remover a regra.
- SE o padrão for universal (serve para qualquer instalação), ENTÃO não criar regra customizada: propor como padrão embutido no `crates/zylos-egress/src/checker.rs`.

**Escalação (condição → quem → caminho → tempo):**
- Bloqueio que travou um envio legítimo → a pessoa decide no cockpit (caixa de aprovações, `GET /api/v1/aprovacoes?estado=pendente`) → imediato.
- Dúvida se o padrão é seguro de bloquear → a pessoa decide → 1 semana de observação com `blocks: false`.

**Runbooks por fase:** diagnóstico e teste com `POST /api/v1/egress/check` ([rb-zylos-egress.md](../runbooks/rb-zylos-egress.md)); resposta a bloqueio ([soar-egress-block-response.md](../docs/soar/soar-egress-block-response.md)); análise de falso positivo ([pop-egress-false-positive.md](./pop-egress-false-positive.md)).

**Métricas:** achados corretos por semana; falso positivo esperado: 0 em regra bloqueante; qualquer bloqueio falso é incidente.

## 4. Nível Júnior (triagem inicial — copiar e colar)

Os comandos usam o gateway local (`http://127.0.0.1:3000`). Cada passo diz o que esperar.

**Passo 1 — ver as regras que existem hoje:**

curl -s http://127.0.0.1:3000/api/v1/egress/rules

Esperado: uma lista JSON (pode vir vazia). Cada regra tem `id`, `name`, `pattern`, `category`, `blocks`, `enabled`.

**Passo 2 — criar uma regra nova (sempre começar com `blocks: false`):**

curl -X POST http://127.0.0.1:3000/api/v1/egress/rules -H "Content-Type: application/json" -d "{\"name\":\"codigo_projeto\",\"pattern\":\"PROJ-[A-Z]{2,4}-[0-9]{4,6}\",\"category\":\"custom\",\"blocks\":false,\"enabled\":true}"

Esperado: a regra criada, com um `id`. O campo `category` aceita os valores de `SensitiveCategory` (em `schema.rs`): `email`, `phone`, `credit_card`, `brazilian_tax_id`, `secret`, `health_data`, `financial_account`, `ip_address`, `custom`.

**Passo 3 — testar a regra antes de confiar nela:**

curl -X POST http://127.0.0.1:3000/api/v1/egress/check -H "Content-Type: application/json" -d "{\"text\":\"Referência ao projeto PROJ-ENG-2024-001 no documento\"}"

Esperado: um achado (`findings`) com a categoria certa, o texto redigido (`redacted_text`) e `passed` de acordo com o `blocks` da regra.

**Passo 4 — remover uma regra problemática:**

curl -X DELETE http://127.0.0.1:3000/api/v1/egress/rules/<id>

Esperado: a regra sai da lista do Passo 1. Não existe ainda forma de desativar sem apagar.

**Quando NÃO agir e escalar para a pessoa:**
- O texto do vazamento já saiu da máquina: além da regra, é SEV-1 — a pessoa precisa revogar o segredo (cofre).
- A regra bloqueante está travando envios legítimos: remover a regra e mostrar o caso para a pessoa.
- O padrão pede mudança no código do `checker.rs`: é trabalho de código, não de regra.

**Glossário:**
- **Achado (finding):** trecho detectado como sensível, com categoria e posição no texto.
- **Regra customizada:** padrão (regex) somado aos padrões embutidos do `EgressChecker`.
- **Egress:** qualquer dado saindo da máquina para um destino externo.
- **Segundo de recibo:** antes de um envio sensível, um recibo é gravado e encadeado (`crates/zylos-egress/src/recibo.rs`).

## 5. Referências Cruzadas

- Runbook de execução: [rb-zylos-egress.md](../runbooks/rb-zylos-egress.md)
- POP de falso positivo: [pop-egress-false-positive.md](./pop-egress-false-positive.md)
- SOAR de resposta a bloqueio: [soar-egress-block-response.md](../docs/soar/soar-egress-block-response.md)
- Documento de conceitos: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`
- Observação de monitoramento: o dia a dia do egress aparece nas métricas da frota em `GET /api/v1/fleet/metrics`; não existe ainda painel dedicado às regras de egress.

**Última revisão:** 2026-12-15. **Próxima revisão obrigatória:** após qualquer incidente SEV-1/SEV-2 de egress, ou em 2027-03-15 (trimestral), o que vier primeiro.

## Ver também

- [RB-zylos-governanca-agente: Governança no Laço do Agente (F14)](../runbooks/rb-zylos-governanca-agente.md)
