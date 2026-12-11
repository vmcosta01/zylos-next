## Agoragentic/agoragentic-desktop (535edf9, TypeScript/JavaScript + Rust, Apache-2.0)
**O que é:** App Electron que roda uma equipe de agentes local (llama.cpp + runner Prime Agent em Rust), com "salas" multiagente, aprovação humana e recibos, para Windows e macOS.
**Como funciona:**
- `prime-agent-loop/pa-agent/src/agent_loop/run.rs`: laço de agente em Rust com ferramentas em série/paralelo e ganchos antes/depois.
- `src/risk-fork/risk-classifier.mjs` + `skillspector-admission.mjs`: classificador determinístico de risco (LOW→IRREVERSIBLE) com decisão reconferível (`verifyRiskDecision`); skill só entra com evidência de scanner selada (hash do scanner + regras).
- `scripts/package-win.ps1`, `docs/signpath-component-audit.json`: empacotamento com SHA-256 de cada runtime e auditoria de licenças que bloqueia a assinatura.
**Ideias novas para o zylos:**
- Decisão de risco reconferível por replay — estende 34.1/F14.
- Admissão de skill com evidência de scanner selada — estende 51.2/51.4.
- Auditoria de licenças de componentes antes do release — estende 26.9.
- Descarregar modelo local ocioso — já coberto em 34.13.
**Veredito:** garimpar.
