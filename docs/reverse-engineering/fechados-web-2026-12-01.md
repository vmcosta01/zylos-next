# Produtos fechados: notas da pesquisa web (2026-12-01)
Fontes lidas: claude.com/docs/cowork/claude-desktop-changelog, claude.com/product/cowork, openai.com/index/codex-for-almost-everything (16/04/2026), helpnetsecurity (17/04/2026), developers.googleblog.com (Antigravity, 20/11/2025), guia rkalani1 (Antigravity, 05/2026), about.fb.com Muse Spark (08/04/2026), datacamp.com/blog/muse-agent (09/2026), cursor.com/blog/cursor-3 (02/04/2026), infoq (16/04/2026).

## Claude Desktop / Cowork (v4.16336.0, 03/11/2026)
- Trabalha em pastas escolhidas e entrega para revisão; mostra cada passo; plugins = skills + conectores + subagentes; marketplaces (.zip/.skill).
- Tarefas grandes divididas em partes paralelas; sessões aninhadas que reportam à original; painel de tarefas em segundo plano.
- Navegador integrado próprio (painel lateral), importa cookies de Chrome/Edge/Firefox; uso do computador com permissão por aplicativo.
- Aprovação antes de agir (plano), modos Auto/Accept edits/Plan/Bypass; admin limita pastas, ferramentas e hosts de rede; sandbox padrão no Code.
- Memória e instruções globais; importação de notas para memória.
- MCP gerenciado pelo admin; conectores M365, Drive, GitHub.
- Tarefas agendadas diárias/semanais/mensais com nova tentativa por ~3,5 h se o provedor cair.
- Iniciar e acompanhar pelo celular; tarefa segue na nuvem com laptop fechado; Remote Control, SSH/WSL.

## Codex app (OpenAI, atualização 16/04/2026)
- Uso do computador em segundo plano com cursor próprio, vários agentes em paralelo no Mac sem atrapalhar o usuário.
- Navegador integrado com comentários direto na página; geração de imagens; 90+ plugins (skills, apps, MCP).
- Revisão de PRs e comentários do GitHub; terminais em abas; visualiza PDF, planilha e slides; painel de resumo com planos, fontes e artefatos.
- Memória (preferências, correções); sugestões de "por onde começar o dia".
- Automações que reutilizam threads; o agente agenda trabalho futuro para si e acorda para continuar (dias/semanas).
- SSH para devboxes remotas (alpha).
- Worktrees git por thread (lançamento do app, 02/2026).

## Google Antigravity (prévia desde 20/11/2025)
- Dois modos: Editor e Agent Manager (vários agentes assíncronos em workspaces diferentes).
- Artefatos de verificação: lista de tarefas, plano, capturas, gravação do navegador; comentar no artefato sem parar a execução.
- Subagente de navegador (extensão do Chrome); testa o que fez com terminal e navegador.
- Políticas: Secure, Review-driven, Agent-driven, Custom; desfazer por checkpoints.
- Knowledge base que o agente alimenta; regras em .agents/rules e ~/.gemini/GEMINI.md; workflows e skills em .agents/; CLI agy.

## Meta Muse (agente, 09/2026, modelo Muse Spark 1.3)
- iOS, Android, web e WhatsApp. Metas de longo prazo; continua com o app fechado e volta para pedir aprovação.
- Envia e-mail, reserva viagem, preenche formulário; compra com cartão de uso único (Link/Stripe).
- VM dedicada na nuvem por usuário; agente "Sentinel" separado controla tudo que sai para a internet; credenciais em cofre; trilha de auditoria.
- Memória com "esquecer" pontual. Conectores: e-mail, calendário, pagamentos, saúde, casa inteligente, compras.
- Meta AI (Muse Spark) abre subagentes paralelos para uma tarefa.

## Cursor 3 (02/04/2026)
- Janela de agentes feita do zero; barra lateral com todos os agentes locais e de nuvem; diffs com stage/commit/PR.
- Muitos agentes em paralelo, multi-repo; agentes de nuvem geram demos e capturas para verificação.
- Passa a sessão do local para a nuvem e de volta; agentes iniciados por celular, web, Slack, GitHub, Linear.
- Navegador integrado; marketplace de plugins (MCP, skills, subagentes) incluindo marketplaces privados.
