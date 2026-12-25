### 2026-12-25 — F31: a tela de projetos completa (31.10 a 31.13)

- 🟡 **31.10** Aba Biblioteca: todos os arquivos do projeto, com filtro, download e a conversa de onde cada um veio (`apps/zylos-cockpit/src/components/projeto_biblioteca.rs`, `origem_dos_arquivos` em `crates/zylos-empresa/src/projeto.rs`). aceite: usar no PC com um projeto real.
- 🟡 **31.11** Aba Agendadas: retornos do coordenador, lembretes, pulso, fluxos e gatilhos numa lista só, com cancelar para os retornos (`apps/zylos-gateway/src/projeto_agenda.rs`, `Cron::proxima` em `crates/zylos-fluxos/src/agenda.rs`). aceite: usar no PC com um projeto real.
- 🟡 **31.12** Arquivar e desarquivar conversa, separado de concluir; as arquivadas saem da lista e do que o coordenador lê (`crates/zylos-empresa/src/projeto.rs`, `apps/zylos-gateway/src/projetos_api.rs`). aceite: usar no PC com um projeto real.
- 🟡 **31.13** Formulário de projeto novo: nome, objetivo e equipe; os bots que faltam são instalados (`apps/zylos-gateway/src/projeto_novo.rs`, `apps/zylos-cockpit/src/components/projeto_novo.rs`). aceite: criar no PC um projeto com modelo real.

Evidência: testes de `zylos-empresa`, `zylos-fluxos`, `zylos-contrato`, `zylos-cockpit` e `zylos-gateway` (partes internas, `projetos_api`, `projeto_agenda`, `projeto_novo`, `celular`), jornada nova no teste de navegador e conferência no Chromium em tamanho de computador e de celular. Módulo principal da tela: 1.028.254 bytes comprimidos, com limite de 1.048.576. Procedimento: `playbooks/pop-projeto-tela.md`.
