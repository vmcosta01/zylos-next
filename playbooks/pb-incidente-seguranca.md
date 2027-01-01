# Playbook: Resposta a Incidente de Segurança — Zylos-Next

**Versão:** 2.0.2
**Data:** 15 de dezembro de 2026
**Próxima revisão obrigatória:** 15 de março de 2027 (ou imediatamente após qualquer incidente real)
**Escopo:** resposta a incidente de segurança no zylos-next de uma única pessoa, rodando no próprio PC Windows (gateway em 127.0.0.1:3000, daemon, CLI `zylos`, cockpit web, desktop Tauri, app Android).
**Público-alvo:** você (dona/o do sistema, que não programa) e o próprio agente zylos, que executa o procedimento.

---

## 1. Visão Geral

**Cenário coberto:** qualquer evento em que as defesas do zylos falhem ou sejam burladas — credencial vazada, skill maliciosa aprovada por engano, componente wasm hostil, comando de shell destrutivo aprovado sem querer, dado pessoal (PII) enviado para fora, ou o gateway se comportando de forma estranha depois de carregar algo de terceiros.

**Gatilhos de ativação:**
- Detecção por você mesma/o (algo estranho na tela do cockpit ou na CLI);
- Aviso do próprio agente zylos durante uma execução (aprovação pendente estranha, gancho barrando algo inesperado);
- Resultado ruim de verificação (`zylos evidencias verificar` apontando quebra de cadeia);
- Qualquer falha do health do gateway (`GET /api/v1/health`, vigiado pelo `zylos-daemon`) que não volte ao normal sozinho, ou indicação nas rotas de saúde do gateway (`/health/detalhada`, `/sentinel/metrics`, `/sentinel/stats`, `/failures`).

**Compromissos de tempo (para uma pessoa, sem plantão):**
- Reconhecer e classificar o problema: no momento em que notar (não há SLA externo, não há clientes);
- Conter: no mesmo dia, antes de voltar a usar o sistema normalmente;
- Investigar e corrigir: nos dias seguintes, sem pressa, com o sistema parado se necessário;
- Registro da lição aprendida: mesma semana, num documento na pasta de documentos do repositório.

**Runbooks referenciados (todos existem no repositório):**
- [runbooks/evidence-ledger.md](../runbooks/evidence-ledger.md) — operação e verificação do livro de evidências;
- [arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml](../arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml) — coleta forense de evidências (SOAR);
- [playbooks/pop-evidencias-verificacao-independente.md](pop-evidencias-verificacao-independente.md) — verificação independente da cadeia, fora do gateway;
- [playbooks/pop-evidencias-verificacao-independente.md](pop-evidencias-verificacao-independente.md) — consulta ao livro de evidências.

**Importante:** este playbook diz O QUÊ decidir e QUANDO. Os comandos exatos de verificação estão nos níveis Pleno e Júnior abaixo; nada aqui exige programar.

---

## 2. Nível Senior (você como dona/o do sistema + o agente zylos como executor)

Neste sistema não há tech lead, SRE nem equipe: a matriz RACI tem dois papéis reais — **você (dona/o)** e **o agente zylos (executor)**. Papéis vagos ("a equipe") não existem aqui e não devem ser escritos.

### Matriz RACI

| Atividade | Você (dona/o) | Agente zylos |
|---|---|---|
| Reconhecer e classificar severidade | **A/R** | C (pode avisar e sugerir) |
| Rodar verificações e coletar evidências | A | **R** |
| Aprovar ou negar ações pendentes durante o incidente | **A/R** | I (apresenta o pedido) |
| Desligar o gateway/daemon por segurança | **A/R** | C (prepara e explica o efeito) |
| Rotacionar credenciais de provedores | **A/R** | C (aponta quais bots/provedores usam chaves) |
| Decidir se um componente/skill volta a ser carregado | **A/R** | C |
| Registrar o registro pós-incidente | A | **R** (escreve o rascunho do documento) |

### Severidades (com exemplos concretos deste sistema)

| Severidade | Critério objetivo | Exemplo |
|---|---|---|
| **SEV-1** | Dados seus saíram para fora sem você querer, ou um componente de terceiros rodou código além do que declarou | PII enviada por uma ferramenta apesar do filtro de egress; componente wasm acessando arquivo fora da pasta dele |
| **SEV-2** | Defesa falhou mas o dano ficou dentro da máquina | Credencial de provedor impressa num log; skill sem assinatura carregada porque `ZYLOS_SKILLS_EXIGIR_ASSINATURA` estava desligada |
| **SEV-3** | Fraqueza encontrada antes de causar dano | `zylos doutor` apontando banco corrompido; gancho desligado sem você ter pedido |
| **SEV-4** | Ajuste de configuração inseguro, sem indício de uso | `ZYLOS_APROVACAO_ASSINADA` sem chave cadastrada em `ZYLOS_APROVACAO_CHAVES` |

### Gates de decisão (condições objetivas entre fases)

1. **Gate Triagem → Contenção:** passe para contenção quando você tiver resposta a DUAS perguntas: (a) o problema envolveu algo vindo de fora (skill, componente, site rastreado, repo aberto)? (b) alguma execução com ferramenta externa roda desde então? Se ambas "sim" = SEV-1/SEV-2. Sem resposta a ambas, fique na triagem.
2. **Gate Contenção → Recuperação:** só volte a usar o sistema quando TODOS forem verdadeiros: verificação de saúde OK, cadeia de evidências conferida (`zylos evidencias verificar`), itens suspeitos desligados, e você decide conscientemente "confio de novo".
3. **Gate Recuperação → Encerramento:** encerre o incidente só quando houver um documento escrito com: o que aconteceu, o que foi feito, o que muda (config, gancho novo, regra de aprovação). Sem documento, o incidente NÃO encerra.

### Trade-offs aceitos (por que este fluxo e não outro)

- **Parar tudo em vez de "deixar rodando para observar":** é um sistema de uma pessoa; perder horas de trabalho dos agentes custa pouco, perder dados ou credenciais custa muito.
- **Assinatura local de aprovações:** aprovações decididas pela CLI são assinadas com a chave deste computador (`zylos aprovacoes chave` / `zylos aprovacoes assinar`, gateway com `ZYLOS_APROVACAO_CHAVES` e `ZYLOS_APROVACAO_ASSINADA=1`). Preferimos assinar do que confiar em qualquer processo local.
- **Skills e mods exigem verificação antes de carregar:** assinatura Ed25519 de manifesto (`crates/zylos-assinatura`) e validação de `mod.toml` + componente wasm (`crates/zylos-mods`); o custo é não poder carregar coisa nova por impulso durante um incidente.

---

## 3. Nível Pleno (o fluxo operacional, para você guiando o agente zylos)

### Fluxo de decisão

```text
SE algo estranho foi notado:
ENTÃO rode a triagem (seção Júnior) e classifique SEV-1..SEV-4

SE SEV-1 ou SEV-2:
PARAR uso normal; coletar evidências; desligar o suspeito
SE envolveu execução com ferramentas:
LER os rastros e os recibos da execução antes de apagar qualquer coisa
SE envolveu credencial de provedor:
ROTACIONAR a chave no provedor ANTES de reiniciar o sistema

SE SEV-3 ou SEV-4:
CORRIGIR com calma; registrar no documento; sem contenção

SEMPRE no fim:
RODAR verificação geral (doutor + evidências) e escrever o documento
```

### Tabela de "escalação" (condição → o que fazer → onde → espera)

Não há quem escalar além de você e do agente; a tabela abaixo diz onde procurar ajuda real:

| Condição | O que fazer | Onde | Prazo realista |
|---|---|---|---|
| Gateway não sobe e `zylos doutor` não explica | Ler as últimas linhas de erro que o autoinício da CLI mostra; procurar no repositório (issue/busca) | Terminal, `zylos doutor` | Mesmo dia |
| Suspeita de bug do próprio zylos (não de terceiros) | Gravar a falha como caso de regressão (`crates/zylos-regressao`) e abrir relatório no repo | `zylos` CLI / site do repo | Esta semana |
| Credencial de provedor comprometida | Rotacionar no painel do provedor (não é coisa do zylos) | Site do provedor | Imediato |
| Recusa de aprovação que você não fez | Checar quem pediu: rastro da execução e livro de evidências | `zylos evidencias listar` | Imediato |

### Checklist de comunicação

Não há canal interno nem clientes; a "comunicação" é o registro escrito:

- [ ] Documento do incidente criado na pasta de documentos, com data, severidade e o que foi feito;
- [ ] Índice atualizado (`cargo xtask indice` — se você não programa, peça ao agente zylos para rodar);
- [ ] Se a causa foi um componente/skill de terceiros: anotar nome, versão e de onde veio, para não recarregar;
- [ ] Se houve decisão de segurança nova (ex.: ligar `ZYLOS_SKILLS_EXIGIR_ASSINATURA`), anotada no documento e aplicada no ambiente.

### Runbooks acionáveis por fase

- **Diagnóstico:** comandos da seção Júnior (passo a passo); monitoramento em [runbooks/rb-zylos-observabilidade.md](../runbooks/rb-zylos-observabilidade.md).
- **Contenção:** desligar ou desligar fonte suspeita — ver seção Júnior, passos 4 a 6; coleta de evidências segue [arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml](../arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml).
- **Recuperação:** voltar serviços na ordem: gateway (via daemon) → checagens → uso normal; detalhes em [runbooks/zylos-daemon.md](../runbooks/zylos-daemon.md) e [playbooks/pop-gateway-restart.md](pop-gateway-restart.md).

### Métricas de sucesso deste playbook

- Tempo entre notar e conter: alvo **mesmo dia** (não há MTTR de plantão para bater);
- Todo incidente SEV-1/SEV-2 termina com documento escrito: alvo **100%**;
- Nenhum incidente repetido por causa idêntica: se repetir, o playbook não funcionou — revisar.

---

## 4. Nível Júnior (passo a passo de triagem — pode copiar e colar)

Comandos reais do `zylos-cli` e do `zylos-daemon`. O que se espera ver está em cada passo.

**Passo 1 — O gateway está vivo?**
Comando: `zylos doutor`
Esperado: relatório dos executores de código desta máquina (sandbox, runtimes, bancos). Qualquer seção com problema é candidata a causa — anote.

**Passo 2 — O daemon e o serviço estão de pé?**
Comando: `zylos-daemon estado`
Esperado: estado do serviço e, se o daemon roda, o estado do supervisor (gateway rodando, quantidade de quedas). Se o supervisor mostra quedas repetidas, anote quantas e quando.

**Passo 3 — O banco de execuções conta a história?**
Comando: `zylos execucao listar` e depois `zylos execucao ver <id>` (funciona mesmo com o serviço fora do ar, lendo o banco local).
Esperado: as execuções recentes; procure a que coincide com o comportamento estranho. Anote ids.

**Passo 4 — As evidências conferem?**
Comando: `zylos evidencias verificar`
Esperado: a cadeia do livro de evidências conferida NESTA máquina; qualquer quebra é sinal de SEV-2 ou mais. Com `--chave <hex>` você confere contra uma chave pública que você guardou, sem confiar no gateway.

**Passo 5 — Quem pediu aprovação e o que ficou pendente?**
Comando: `zylos aprovacoes` (lista pendentes no gateway) e, se necessário, `zylos aprovacoes assinar <id>` para decidir com a chave local.
Esperado: lista com resumo e categoria de cada ação pendente. Qualquer pedido que você não reconheça = conter antes de decidir.

**Passo 6 — Conter o suspeito:**
- Componente/mod suspeito: `zylos mods desligar <nome>` (ou modo seguro: `zylos mods modo-seguro`); confirme com `zylos mods status`.
- Gancho que fez algo que você não pediu: `zylos ganchos listar` e depois `zylos ganchos remover <arquivo>`.
- Precisa parar tudo: `zylos-daemon parar` (e `zylos-daemon iniciar` quando voltar).
Esperado: item desligado na listagem seguinte; nada é apagado — só deixa de carregar.

**Passo 7 — Rotacionar credencial (só se SEV-1/SEV-2 com chave exposta):**
A rotação acontece no painel do provedor (fora do zylos). Depois de trocar a chave, confirme que os bots passam a usá-la com `zylos provedores` e `zylos modelos`.

**Regras de quando NÃO agir e escalar (aqui: parar e pensar):**
- NÃO aprovar aprovação pendente que você não reconhece, nem "para testar";
- NÃO reinstale nem reabra componente/skill suspeito "para ver se era isso";
- NÃO apague bancos (`ZYLOS_*_DB`) antes de o agente zylos ter copiado os rastros/recibos relevantes;
- Se em qualquer passo o resultado não bate com o esperado, pare, anote exatamente o que apareceu, e trate como uma severidade a mais.

### Glossário do cenário

- **Gateway:** serviço principal do zylos, em 127.0.0.1:3000; quem atende cockpit, CLI e canais.
- **Daemon:** supervisor que mantém o gateway vivo (reinicia com esperas de 1, 2, 4, 8, 16, 30 s; desiste após 5 quedas em 10 minutos).
- **Livro de evidências:** registro encadeado com hash e assinatura Ed25519 do que os agentes fizeram (`crates/zylos-evidence-ledger`).
- **Aprovação HITL:** ação externa que só roda depois de você decidir (no cockpit, CLI, Telegram, desktop ou por link assinado de uso único).
- **Assimilador:** converte skill/CLI de fora em código Rust nativo, sem confiar no porte (`crates/zylos-assimilator`).
- **Red team:** o zylos ataca as próprias defesas por rotina (`crates/zylos-redteam`); um achado dele entra aqui como SEV-3 no mínimo.

---

## 5. Referências Cruzadas

**Runbooks operacionais (existentes):**
- [runbooks/evidence-ledger.md](../runbooks/evidence-ledger.md) — operação do livro de evidências;
- [arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml](../arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml) — coleta forense (SOAR);
- [runbooks/rb-zylos-approval.md](../runbooks/rb-zylos-approval.md) e [runbooks/rb-zylos-aprovacao-unica.md](../runbooks/rb-zylos-aprovacao-unica.md) — decisões de aprovação;
- [runbooks/zylos-daemon.md](../runbooks/zylos-daemon.md) — supervisor e serviço.

**SOAR (automação):**
- Playbooks SOAR são listados e executados pelo gateway nas rotas `/soar/playbooks`, `/soar/execucoes` e `/soar/events`; coleta de evidências e verificação podem ser automatizadas seguindo [arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml](../arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml) e [arquivo/operacao/playbooks/incident-response-soar.md](../arquivo/operacao/playbooks/incident-response-soar.md).

**SOPs/POPs (procedimentos táticos):**
- Lint e regras de escrita de skills: `crates/zylos-skills/src/escrita.rs` (toda nova skill passa por lá antes de carregar).
- Verificação de repositório hostil antes de abrir código de terceiros: `crates/zylos-repo-armadilha` e [playbooks/pop-repo-hostil-e-comandos.md](pop-repo-hostil-e-comandos.md).
- Classificação de risco de comando de shell por raio de explosão: `crates/zylos-risco-comando` (base do revisor que pede aprovação).
- Verificação independente de evidências: [playbooks/pop-evidencias-verificacao-independente.md](pop-evidencias-verificacao-independente.md) e [playbooks/pop-evidencias-verificacao-independente.md](pop-evidencias-verificacao-independente.md).

**Dashboards/monitoramento:**
- Não existe Grafana nem agregador externo. O monitoramento real é: `GET /api/v1/health` (vigiado pelo daemon), `/health/detalhada`, `/sentinel/metrics`, `/sentinel/stats`, `/failures` e `/auditoria` no gateway, mais o `zylos doutor` local. Referência: [runbooks/rb-zylos-observabilidade.md](../runbooks/rb-zylos-observabilidade.md).

**Canais de comunicação:**
- Não existe Slack nem PagerDuty (e não devem existir). O canal é o próprio cockpit/desktop e o documento escrito no fim.

**Documentos do repositório:**
- `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` (manifesto) e `AGENTS.md` (regras dos agentes); a família de documentos fica indexada por `crates/zylos-documentos`.

---

**Última revisão:** 15 de dezembro de 2026
**Próxima revisão obrigatória:** 15 de março de 2027
**Revisão imediata também após:** qualquer incidente SEV-1/SEV-2, qualquer achado novo do red team que mude um gate acima.

## Ver também

- [POP — Parar bot que controla o celular e revogar o pareamento (Procedimento Operacional Padrão)](pop-celular-parar-controle.md)
- [POP — Revogação de Tokens do Relay do Desktop (Procedimento Operacional Padrão)](pop-relay-token-revoke.md)
- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](../runbooks/rb-zylos-skills.md)
- [Modelo: relatório pós-incidente](modelo-pos-incidente.md)
- [POP: trazer o zylos para um computador novo](pop-computador-novo.md)
- [Runbook: dados pessoais e privacidade](../runbooks/rb-zylos-dados-pessoais.md)
