# arquivo/operacao/

Documentos operacionais (runbooks, playbooks, POPs, SOPs e roteiros SOAR) tirados de uso na revisão de
2026-12-15. Cada um foi conferido contra o código (rotas do gateway, subcomandos da CLI, variáveis
`ZYLOS_*`, pacotes do workspace) e caiu em um destes casos:

- descrevia infraestrutura de empresa que o zylos não tem (equipe de plantão, Kubernetes/Helm,
  staging em nuvem, Slack/PagerDuty, canary com clientes);
- descrevia pacotes ou comandos que não existem mais (por exemplo `zylos-soar` antigo, `zylos-core`,
  `zylos-docker`, `zylos-model-config`, `zylos-spaces`, o desktop SolidJS);
- repetia outro documento mais completo (indicado abaixo).

Ficam aqui, com o histórico do git, só para consulta. Não descrevem o sistema de hoje: para operar,
use `runbooks/`, `playbooks/`, `playbooks/soar/` e `docs/soar/`.

| Documento antigo | Substituído por |
|---|---|
| `arquivo/operacao/PLAYBOOK.md` | — |
| `arquivo/operacao/docs/GAPS_ANALYSIS_RUNBOOKS_PLAYBOOKS.md` | — |
| `arquivo/operacao/docs/playbooks/capacity-planning.md` | — |
| `arquivo/operacao/docs/playbooks/disaster-recovery.md` | — |
| `arquivo/operacao/docs/playbooks/on-call-playbook.md` | — |
| `arquivo/operacao/docs/playbooks/stakeholder-communication.md` | — |
| `arquivo/operacao/docs/playbooks/vendor-dependency-pivot.md` | — |
| `arquivo/operacao/docs/runbooks/dev-onboarding-offboarding.md` | — |
| `runbooks/zylos-cli.md` | `runbooks/zylos-cli.md` |
| `runbooks/zylos-cockpit.md` | `runbooks/zylos-cockpit.md` |
| `runbooks/zylos-daemon.md` | `runbooks/zylos-daemon.md` |
| `arquivo/operacao/docs/soar/RUNBOOK_AUTHORING_GUIDE.md` | — |
| `arquivo/operacao/docs/soar/runbooks/cortex-patterns.runbook.yaml` | — |
| `arquivo/operacao/docs/soar/runbooks/dag-execution.runbook.yaml` | — |
| `arquivo/operacao/docs/soar/runbooks/deploy-cicd.runbook.yaml` | — |
| `arquivo/operacao/docs/soar/runbooks/dev-onboarding-offboarding.runbook.yaml` | — |
| `arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml` | — |
| `arquivo/operacao/docs/soar/runbooks/mobile-mcp.runbook.yaml` | `docs/celular.md` |
| `arquivo/operacao/docs/soar/runbooks/monitoring-observability.runbook.yaml` | `runbooks/rb-zylos-observabilidade.md` |
| `arquivo/operacao/docs/soar/runbooks/task-durability.runbook.yaml` | — |
| `runbooks/zylos-cli.md` | `runbooks/zylos-cli.md` |
| `runbooks/zylos-cockpit.md` | `runbooks/zylos-cockpit.md` |
| `runbooks/zylos-daemon.md` | `runbooks/zylos-daemon.md` |
| `runbooks/rb-zylos-desktop-app.md` | `runbooks/rb-zylos-desktop-app.md` |
| `runbooks/zylos-gateway.md` | `runbooks/zylos-gateway.md` |
| `docs/soar/soar-incident-notification-workflow.md` | `docs/soar/soar-incident-notification-workflow.md` |
| `arquivo/operacao/playbooks/deploy-release.md` | — |
| `arquivo/operacao/playbooks/disaster-recovery.md` | — |
| `arquivo/operacao/playbooks/incident-response-soar.md` | — |
| `arquivo/operacao/playbooks/incident-response.md` | — |
| `arquivo/operacao/playbooks/onboarding-devs.md` | — |
| `arquivo/operacao/playbooks/pb-axiom-logging-setup.md` | — |
| `arquivo/operacao/playbooks/pb-legacy-sync.md` | — |
| `arquivo/operacao/playbooks/pb-model-tier-strategy.md` | — |
| `arquivo/operacao/playbooks/pb-morning-brief-config.md` | — |
| `arquivo/operacao/playbooks/pop-brief-regenerate.md` | — |
| `playbooks/pop-evidencias-verificacao-independente.md` | `playbooks/pop-evidencias-verificacao-independente.md` |
| `arquivo/operacao/playbooks/security-incident-response.yaml` | — |
| `arquivo/operacao/playbooks/sop-canary-deploy.md` | — |
| `arquivo/operacao/playbooks/sop-incident-triage.md` | — |
| `arquivo/operacao/playbooks/vendor-dependency-pivot.yaml` | — |
| `arquivo/operacao/playbooks/workflow-orchestration.md` | — |
| `arquivo/operacao/runbooks/browser-headless-anti-detect.md` | — |
| `arquivo/operacao/runbooks/canary-deployment.md` | — |
| `runbooks/fase0-core-foundation.md` | `runbooks/fase0-core-foundation.md` |
| `runbooks/fase0-core-foundation.md` | `runbooks/fase0-core-foundation.md` |
| `arquivo/operacao/runbooks/fase1-bot-system.md` | — |
| `arquivo/operacao/runbooks/zylos-mobile.md` | `runbooks/rb-zylos-celular.md` |
| `arquivo/operacao/runbooks/fase2-bot-system.md` | — |
| `runbooks/rb-zylos-soar.md` | `runbooks/rb-zylos-soar.md` |
| `arquivo/operacao/runbooks/fase7b-task-durability.md` | — |
| `runbooks/fase7c-sentinel-aiops.md` | `runbooks/fase7c-sentinel-aiops.md` |
| `arquivo/operacao/runbooks/helm-hardened-deployment.md` | — |
| `runbooks/fase7a-proof-verification.md` | `runbooks/fase7a-proof-verification.md` |
| `arquivo/operacao/runbooks/rb-cockpit-release.md` | — |
| `arquivo/operacao/runbooks/rb-gateway-reverse-proxy.md` | — |
| `arquivo/operacao/runbooks/rb-notify-slack.md` | — |
| `arquivo/operacao/runbooks/rb-production-incident-response.md` | — |
| `arquivo/operacao/runbooks/rb-zylos-brief.md` | — |
| `arquivo/operacao/runbooks/rb-zylos-model-config.md` | — |
| `arquivo/operacao/runbooks/rb-zylos-spaces.md` | — |
| `arquivo/operacao/runbooks/resolver-conflicts.md` | — |
| `runbooks/rb-zylos-soar.md` | `runbooks/rb-zylos-soar.md` |
| `arquivo/operacao/runbooks/web-research-adapters.md` | — |
| `arquivo/operacao/runbooks/zylos-core.md` | — |
| `runbooks/rb-zylos-desktop-app.md` | `runbooks/rb-zylos-desktop-app.md` |
| `runbooks/rb-zylos-desktop-app.md` | `runbooks/rb-zylos-desktop-app.md` |
| `arquivo/operacao/runbooks/zylos-docker.md` | — |
| `runbooks/vlm-ocr-sidecar.md` | `runbooks/vlm-ocr-sidecar.md` |
