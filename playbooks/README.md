# 📚 Playbooks Estratégicos — Zylos-Next

**Última Atualização:** 25 de dezembro de 2026
**Versão:** 2.0.1
**Escopo:** Índice e regras de decisão dos playbooks do zylos-next
**Público:** a pessoa dona do sistema (que não programa) e o próprio agente zylos, que executa os procedimentos

O zylos-next é um sistema de agentes de IA em Rust, de uso pessoal de UMA pessoa, rodando no PC Windows dela (gateway local em `127.0.0.1:3000`, daemon, CLI `zylos`, cockpit web, desktop Tauri, app Android). Não existe equipe, plantão, Kubernetes, Helm, staging/produção em nuvem, Slack corporativo, PagerDuty, Grafana ou clientes: onde os modelos de playbook falam de "papel", aqui o papel é da pessoa dona ou do agente zylos.

---

## 🎯 Diferença: Playbook vs Runbook

| Dimensão | Playbook | Runbook |
|----------|----------|---------|
| **Foco** | Estratégia, decisão, governança ("o quê", "quando", "quem decide") | Operação, execução técnica ("como fazer") |
| **Público Primário** | A pessoa dona do sistema | A pessoa e o agente zylos que executa |
| **Conteúdo** | Critérios de severidade, gates de decisão, quando agir ou parar | Comandos exatos, passo a passo, o que esperar ver |
| **Atualização** | Depois de mudança estratégica ou de um incidente grave | Depois de mudança operacional ou técnica |
| **Exemplo** | "Quando pedir aprovação humana" | "Como reiniciar o gateway pelo daemon" |

**Regra:** todo playbook referencia ao menos um runbook e um workflow SOAR (`/api/v1/soar/playbooks` lista os playbooks SOAR instalados; `zylos soar list` e `zylos soar list-playbooks` são os subcomandos da CLI). Nunca crie um sem o outro.

---

## 🗂️ Índice de Playbooks

Playbooks e procedimentos vivem nesta pasta (`playbooks/`). O índice completo dos documentos do projeto fica em `docs/INDICE.md` (reindexar com `cargo xtask indice`).

| Papel no cenário | Documento | Escopo |
|---------|-----------|--------|
| Estratégia geral | `arquivo/operacao/PLAYBOOK.md` (raiz do repositório) | Governança global, RACI, valores, gates de fase |
| Resposta a incidentes | `arquivo/operacao/playbooks/incident-response.md` | Detecção, triagem, contenção, recuperação |
| Deploy e release | `arquivo/operacao/playbooks/deploy-release.md` | Gates de release, rollback, versionamento |
| Onboarding (do dono e do agente) | `arquivo/operacao/playbooks/onboarding-devs.md` | Jornada inicial, gates de competência |
| Auditoria adversarial | `playbooks/adversarial-audit.md` | Dupla auditoria, refutação, aprovação de artefatos críticos |
| SOP Triagem de incidentes | `arquivo/operacao/playbooks/sop-incident-triage.md` | Procedimento padrão de triagem e classificação de severidade |
| POP Restart do gateway | `playbooks/pop-gateway-restart.md` | Restart seguro com rollback |
| SOP Deploy canary | `arquivo/operacao/playbooks/sop-canary-deploy.md` | Promoção gradual e rollback automático |
| POP Docker Sandbox | `playbooks/pop-docker-sandbox.md` | Criação, monitoramento e limpeza de sandboxes |
| POP Backup/Restore | `playbooks/pop-backup-restore.md` | Backup e restore dos bancos SQLite |
| POP Evidence Ledger | `playbooks/pop-evidencias-verificacao-independente.md` | Consulta, integridade e exportação de evidências (`/evidence/entries`, `/evidence/verificar`) |
| POP Sentinel | `playbooks/pop-sentinel-alert-investigation.md` | Investigação e classificação de alertas AIOps (`/sentinel/metrics`, `/sentinel/stats`) |
| POP Verificação independente de evidências | `playbooks/pop-evidencias-verificacao-independente.md` | Exportar o livro e conferir com `zylos verificar`, sem confiar no gateway |
| POP Executor WSL | `playbooks/pop-executor-wsl-preparar.md` | Preparar e remover a distro `zylos-sandbox` (`zylos preparar-wsl`) |
| POP Atualização do Desktop | `playbooks/pop-desktop-atualizacao.md` | Atualizador assinado, conferência e volta à versão anterior |
| POP Emergência do controle do computador | `playbooks/pop-desktop-controle-computador-emergencia.md` | Parar (`Esc`/"Parar"), desligar e preservar evidência |
| POP Trocar modelo e reindexar | `playbooks/pop-memoria-trocar-modelo-reindexar.md` | Trocar embeddings/reordenador e reindexar coleções |
| POP Conectar cliente MCP | `playbooks/pop-mcp-conectar-cliente.md` | Ligar Claude Code, Codex, Cursor, VS Code, Zed ou Hermes ao zylos, com rollback |
| POP Decidir aprovação | `playbooks/pop-approval-decide.md` | Passos de API em `/aprovacoes` (decidir por `/aprovacoes/:id/decidir`) |
| POP | `playbooks/pop-conversa-parada.md` | conversa parou, cortou ou repete |
| POP | `playbooks/pop-projeto-acompanhar.md` | abrir projeto e acompanhar |
| POP | `playbooks/pop-mcp-servidor-adicionar.md` | adicionar servidor MCP de terceiro |
| POP | `playbooks/pop-fluxo-falhou.md` | fluxo ou rotina falhou |
| POP | `playbooks/pop-skill-quarentena.md` | liberar ou recusar skill |
| POP | `playbooks/pop-prazo-conferir.md` | conferir prazo processual |
| POP | `playbooks/pop-peca-conferir.md` | conferir peça e citações antes de protocolar |
| POP | `playbooks/pop-contrato-revisar.md` | revisar contrato em Word |
| POP | `playbooks/pop-sala-abrir.md` | abrir sala e convidar |
| POP | `playbooks/pop-raspagem-bloqueada.md` | página não veio ou bloqueou |
| POP | `playbooks/pop-evolucao-desfazer.md` | desfazer algo que o zylos aprendeu ou mudou |
| POT | `playbooks/pot-juizes-calibrar.md` | medir e calibrar juízes |
| POT | `playbooks/pot-economia-de-contexto.md` | medir economia de tokens |
| POT | `playbooks/pot-celular-acerto.md` | medir acerto no celular |
| POT | `playbooks/pot-motor-local-medir.md` | medir motor local |
| POT | `playbooks/pot-busca-medir.md` | medir qualidade da busca |
| Playbook | `playbooks/pb-escolher-modelo.md` | qual modelo, quanto gastar, quando parar |
| Playbook | `playbooks/pb-autonomia-do-agente.md` | quanta liberdade dar ao agente, modos e aprovações |
| Playbook | `playbooks/pb-fila-de-merge.md` | o que entra no lote, quando congelar |
| Playbook | `playbooks/pb-uso-juridico.md` | o que a IA pode fazer no jurídico, sigilo e conferência humana |

**Status de cada documento:** ✅ completo e conferido contra o código · ⏳ rascunho · ❌ bloqueado (dependência não resolvida).

---

## 1. Visão Geral

- **Cenário coberto:** governança das ações do sistema de agentes — quando a pessoa decide, quando o zylos age sozinho, quando tudo para.
- **Gatilho de ativação:** uma aprovação pendendo na caixa (`GET /aprovacoes` ou `zylos aprovacoes`), um alerta do Sentinel (`GET /sentinel/metrics`), um evento no painel (`GET /eventos/painel`) ou um pedido manual da pessoa.
- **SLA/RTO/RPO:** não existem SLAs formais; o compromisso prático é o daemon reiniciar o gateway sozinho quando `GET /api/v1/health` cai, e os bancos SQLite ficarem em `<casa de dados>` com backup coberto pelo `playbooks/pop-backup-restore.md`.
- **Runbooks referenciados:** os POPs listados no índice acima (cada um traz os comandos exatos).

---

## 2. Nível Senior (decisão — a pessoa dona do sistema)

**Matriz RACI** (papéis: Dona = a pessoa que não programa; Zylos = o agente; Gateway = o serviço local):

| Decisão | Responsible | Accountable | Consulted | Informed |
|---------|-------------|-------------|-----------|----------|
| Aprovar ação externa (email, deploy, pagamento) | Zylos (prepara e pede) | Dona (decide na caixa `/aprovacoes`) | — | Cockpit |
| Declarar incidente grave | Dona | Dona | Zylos (diagnóstico pelo `playbooks/pop-sentinel-alert-investigation.md`) | Livro de evidências |
| Publicar nova versão (gates de release) | Zylos (testes e PRs) | Dona (aprova o gate) | CI (`ci.yml`, `noturno.yml`) | `zylos prs estado` |
| Mudar nível de autonomia da evolução | Dona | Dona | Zylos (propõe em `zylos evolucao propostas`) | Histórico (`zylos evolucao historico`) |

**Severidade:**

- **SEV-1** — dados podem sair de casa sem aprovação (egress vazou), ou o cofre (`zylos-vault`) foi destrancado por outra pessoa, ou o gateway roda sem o piso de segurança. Agir imediatamente: pedir o encerramento limpo pela rota `POST /api/v1/sistema/encerrar` (o comando de CLI para encerrar não existe ainda), preservar evidência (`GET /evidence/entries`).
- **SEV-2** — gateway fora desde a manhã, sandbox fugiu do isolamento, skill não assinada carregou. Tratar no mesmo dia.
- **SEV-3** — uma execução falhou de forma estranha; virar caso de regressão (`zylos-regressao`) no dia seguinte.
- **SEV-4** — lentidão, custo acima do teto diário da evolução (`ZYLOS_EVOLUCAO` / orçamento). Observar.

**Gates de decisão (condições objetivas):**

1. Gate "agir agora": health fora por mais de 5 minutos com o daemon sem conseguir reiniciar → seguir `playbooks/pop-gateway-restart.md`.
2. Gate "confiar em evidência": só confiar após `GET /evidence/verificar` retornar íntegra e `zylos verificar` conferir fora do gateway.
3. Gate "promover release": todos os workflows de CI verdes e o gate de assinatura (`zylos-assinatura`, `ZYLOS_SKILLS_EXIGIR_ASSINATURA`) ativo.

**Trade-offs documentados:** autonomia da evolução acelera melhorias mas gasta o teto diário (US$ 0,30 por padrão); modo local sem `ZYLOS_AUTH_SECRET` é conveniente mas só protege decisões humanas por loopback (`ZYLOS_APROVACAO_LOCAL`).

---

## 3. Nível Pleno (o agente zylos executa)

**Fluxo de decisão:**

- SE aprovado pendente na caixa ENTÃO notificar a pessoa (cockpit `/eventos/painel`) e aguardar; NÃO decidir sozinho.
- SE health falhar ENTÃO esperar o daemon reiniciar; SE falhar 3 vezes na janela do daemon ENTÃO escalar para a pessoa com o diagnóstico (`zylos doutor`).
- SE alerta do Sentinel ENTÃO classificar pela gravidade dos detectores e só executar remediação com aprovação (`POST /sentinel/remediations/:id/approve` é decisão humana).
- SENÃO continuar e registrar tudo no livro de evidências.

**Escalação:** condição → o que fazer → timeout:

| Condição | Ação | Timeout |
|----------|------|---------|
| Aprovação sem resposta | Continuar aguardando, lembrar no painel | `ZYLOS_MCP_PRAZO_APROVACAO` / `ZYLOS_OPERACOES_PRAZO_APROVACAO` |
| Execução travada | Cancelar e registrar falha (`POST /execucoes/:id/cancelar`, `GET /failures`) | 30 min |
| Custo acima do teto | Parar evolução e avisar | Imediato |

**Runbooks por fase:** diagnóstico → `playbooks/pop-sentinel-alert-investigation.md`; contenção → `playbooks/pop-desktop-controle-computador-emergencia.md` e `playbooks/pop-gateway-restart.md`; recuperação → `playbooks/pop-backup-restore.md`.

**Métricas de sucesso do playbook:** nenhuma ação externa sem aprovação registrada; 100% dos incidentes SEV-1/SEV-2 com entrada no livro de evidências; falhas reais virando casos de regressão.

---

## 4. Nível Júnior (triagem inicial — a pessoa que não programa)

Passo a passo com o que esperar ver:

1. **Está vivo?** Abra o cockpit ou rode `zylos status`. Esperado: o gateway responde e `GET /api/v1/health` diz ok.
2. **Tem aprovação esperando?** Rode `zylos aprovacoes` ou olhe a caixa no cockpit. Esperado: lista (possivelmente vazia).
3. **Algo estranho aconteceu?** Rode `zylos logs` e veja os últimos eventos. Esperado: linhas de rastro das execuções (`GET /execucoes`).
4. **Quando NÃO agir e escalar:** se o passo envolve apagar arquivos, editar código ou desligar proteção (`ZYLOS_SKILLS_EXIGIR_ASSINATURA=0`, `ZYLOS_SEM_LOGIN_NA_REDE=1`, `ZYLOS_APROVACAO_LOCAL=0` sem entender) → pare e siga o runbook correspondente; não improvise comando.

**Glossário:** *aprovação* = pedido de permissão humana na caixa `/aprovacoes`; *evidência* = registro assinado no livro (`zylos-evidence-ledger`); *execução* = uma tarefa do agente com rastro; *sandbox* = ambiente isolado onde código de fora roda; *SOAR* = playbooks que o zylos executa sozinho (`zylos soar list`).

---

## 5. Referências Cruzadas

- **Runbooks (execução):** os POPs e SOPs desta pasta, listados no índice acima; comandos só neles, nunca no corpo de um playbook.
- **SOAR (automação):** origens e playbooks em `zylos soar list` / `zylos soar list-playbooks`; a ingestão de eventos é `POST /api/v1/soar/webhook/:origem` (assimétrica, HMAC da origem).
- **SOPs/POPs (procedimentos filhos):** `arquivo/operacao/playbooks/sop-incident-triage.md`, `playbooks/pop-gateway-restart.md` e demais do índice.
- **Índice e conferência:** `docs/INDICE.md` (`cargo xtask indice`), checagem de links (`cargo xtask links`, também em `cargo test -p xtask`), manifesto em `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` e tabela de gatilhos em `AGENTS.md`.
- **Não existe ainda:** dashboard externo de monitoramento, status page e canais de comunicação externos — nada disso faz sentido neste sistema de uma pessoa.
- **Última revisão:** 2026-12-15 · **Próxima revisão obrigatória:** 2027-03-15, ou imediatamente após qualquer incidente SEV-1/SEV-2.

---

## 🔄 Manutenção

Atualizar este índice sempre que: um novo playbook for criado, um post-mortem revelar um domínio novo, ou um playbook existente mudar de forma significativa. A checagem de links roda em `cargo xtask links`; documentos novos entram no índice com `cargo xtask indice`.

**Responsável:** a pessoa dona do sistema, com o agente zylos propondo as revisões via `zylos evolucao propostas`.

---

## ⚠️ Gaps Conhecidos

| Domínio | Prioridade | Justificativa |
|---------|-----------|---------------|
| Planejamento de capacidade | Média | Limites existem (`ZYLOS_COTA_SIMULTANEAS`, `ZYLOS_COTA_SANDBOXES`, `ZYLOS_HOST_MEMORY_LIMIT_MB`) mas não há playbook estratégico para ajustá-los |
| Incidente de segurança específico | Alta | Subconjunto de incident-response; falta protocolo dedicado a breach |
| Troca de dependência crítica | Baixa | O assimilador reduz dependência de fora, mas falta plano B para crates críticos |

**Ação:** criar estes playbooks quando a necessidade real aparecer, seguindo a estrutura de 5 seções acima.
