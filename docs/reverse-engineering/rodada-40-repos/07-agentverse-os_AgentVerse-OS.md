## agentverse-os/AgentVerse-OS (9cf7afa, Rust + Svelte 5, Apache-2.0)
**O que é:** "Cloud OS" pessoal auto-hospedado para um dev e seus agentes de código: desktop no navegador, um container Incus por projeto com VS Code e 6 motores de agente (Claude Code, Codex, Gemini CLI, pi, Antigravity, Oh My Pi), loja de 978 apps, tudo atrás de Tailscale.
**Como funciona:**
- `cloudd/src/agents.rs`: núcleo Rust faz polling de 10 s dos agentes, deduplica uso por (projeto, sessão, seq) no ledger de custos e detecta transições working→waiting/error para push via ntfy só quando o desktop está "ausente" (presença por heartbeat, 90 s).
- `agents/src/hub.rs`: hub de eventos por workspace; "Inbox" derivado do snapshot alimenta push, canais (Telegram/Slack/Discord via `chanfmt.rs` com mascaramento de segredos) e cartões de memória/execução longa (`watch.rs`).
- `agentd/src/transfer.rs` + `agents/src/proxy.rs`: sessões movíveis entre workspaces via tar sanitizado; proxy reverso que bloqueia rotas internas mesmo com encoding/dot-segments.
**Ideias novas para o zylos:**
- Notificar só quando o dono está ausente (presença por heartbeat) — estende F20/F31 (43.12).
- Pool de contas por provedor com troca automática ao bater limite de assinatura — estende F28.1.
- Cartão "processo morto por falta de memória / comando calado há N h" com botão de matar — estende 37.14.
- Mover uma sessão de agente entre workspaces (tar sanitizado) — novo.
- Já coberto: mascaramento de segredos em canais (35.7).
**Veredito:** garimpar.
