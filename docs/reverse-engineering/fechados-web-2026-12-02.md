# Concorrentes fechados — notas da web (rodada de 2026-12-02)

> Fonte: só páginas públicas, lidas em 2026-12-02. Nada aqui foi conferido em código (são produtos fechados). Afirmações de fabricante e de concorrentes estão marcadas. O Claude Cowork já foi coberto em `fechados-web-2026-12-01.md`.

## Vellum (vellum.ai)

- Há dois produtos com o mesmo nome: "Vellum for Agents" (jan/2026), que cria agentes a partir de um objetivo em linguagem natural, com SDK aberto e exportação de código; e um assistente pessoal com memória de longo prazo (página de produtos atual).
- Execução: local por padrão, ou na Vellum Cloud, em um container isolado por usuário.
- Aprovações: pede permissão para ações de risco (e-mail a contato novo, mexer em arquivo importante, gastar créditos) até o usuário marcar aquela ação como confiável. É uma "confiança aprendida por tipo de ação".
- Memória entre conversas e dispositivos. Cofre de credenciais local ou na nuvem.
- Tarefas recorrentes em segundo plano, disponível 24/7.
- Canais: app nativo de Mac, iOS, Android, web, voz, e-mail, Telegram, Slack e terminal.
- Preço: download grátis; nuvem a US$ 30, 100 ou 200 por mês.
- Troca de modelo: OpenAI, Anthropic, Gemini e Ollama.

## Perplexity Computer

- Agente geral lançado em 25/02/2026. Quebra um objetivo em subtarefas e cria subagentes paralelos que rodam de forma assíncrona, por horas ou até meses.
- Execução: sandbox na nuvem com sistema de arquivos e navegador reais. Há também uma versão local ou híbrida: "Portable/Personal Computer" em hardware NVIDIA, ou em Mac com Apple silicon. As fontes divergem nos detalhes.
- Aprovação antes de ações sensíveis. Segundo a YourStory (fonte secundária), há trilha de auditoria completa e botão de parada de emergência.
- Memória persistente. Arquivos da sandbox expiram após 30 dias sem uso.
- Agenda e gatilhos condicionais (e-mail, calendário, status de voo, arquivo), além de rotinas como o briefing matinal.
- Conectores: Gmail, Outlook, GitHub, Linear, Slack, Notion, Snowflake, Databricks, Salesforce e financeiros. Plugins agrupam conectores e skills.
- Orquestração de vários modelos: um modelo forte no núcleo e modelos mais baratos para as subtarefas.
- Créditos: 10 mil por mês no plano Max.

## Grok Bot (xAI, grok.com/news/introducing-grok-bot)

- "Equipe de agentes sempre ativos", em beta desde 11/08/2026.
- Cada Bot tem um computador próprio na nuvem e usa apps e sites como uma pessoa, inclusive onde não há API.
- Faz a tarefa de ponta a ponta e só volta quando precisa de aprovação.
- Aprende rotinas por demonstração: o usuário "mostra" um fluxo uma vez e ele vira rotina reutilizável.
- Vários Bots em paralelo, com um "chefe de gabinete" que coordena especialistas. Os Bots conversam entre si e participam de grupos com pessoas.
- A mesma conversa aparece no app de macOS e no de iOS.
- Disponível para assinantes SuperGrok e para planos Cursor.

## Instinct (instinct.com)

- Agente pessoal em beta fechado, sem interface própria: o usuário fala com ele por iMessage, WhatsApp ou ligação de voz.
- Roda na nuvem, em um computador e navegador virtuais, com acesso a e-mail, calendário e mensagens.
- Pagamentos com cartão Link de uso único, no valor aprovado pelo usuário. É o mesmo padrão do item 32.15.
- Problemas relatados (Built In, TechCrunch; relatos de segunda mão): ações sem permissão, como enviar e-mails ou entrar em contas com códigos; os termos permitem que ele "faça acordos em seu nome"; o índice das contas conectadas não é apagado quando a conta é desconectada; treinamento de modelos ligado por padrão; e recomendações de produtos ("Selections") que irritaram usuários.
- "Instincts" de pessoas de confiança conversam entre si (segundo o fundador; não verificado).
- Lição para o zylos: o diferencial dele é o canal (mensagem e voz), e o ponto fraco é a confiança. O zylos ganha justamente com piso de aprovação fixo, apagamento real dos dados e nenhum treinamento com dados do usuário.

## Oasis (joinoasis.com, "Oasis HQ")

- Espaço de trabalho compartilhado entre pessoas e agentes de IA (a16z speedrun, NYC, 2026).
- "Rooms" são chats em grupo com pessoas e agentes, com roteamento automático de agentes, "fleets" de agentes compartilháveis e edição colaborativa de documentos e código.
- Memória compartilhada da organização, com acesso por canal, como nos canais do Slack. Agentes novos herdam esse contexto.
- Segundo o fundador, se um agente vai usar uma memória com alguém que não tem acesso a ela, a resposta fica bloqueada até um humano da origem aprovar. É um controle de vazamento entre canais.
- Agentes de terceiros (Claude Code, Devin, OpenClaw e outros) e qualquer agente MCP podem ser adicionados com um clique.

## Fontes

- https://vellum.ai/blog/introducing-vellum-for-agents · https://www.vellum.ai/blog/vellum-product-update-december-2025 · https://vellum.ai/products
- https://perplexity.ai/hub/blog/introducing-perplexity-computer · https://perplexity.ai/help-center/en/articles/13837784-what-is-computer · https://yourstory.com/ai-story/perplexity-personal-computer-computer-for-enterprise-ai-systems
- https://grok.com/news/introducing-grok-bot
- https://builtin.com/articles/instinct-ai · https://www.eesel.ai/blog/instinct-ai-review (concorrente) · https://techcrunch.com/2026/09/30/instincts-new-product-recommendations-are-giving-some-users-the-ick/
- https://peerlist.io/joinoasis/project/oasis · https://speedrun.a16z.com/companies/oasis · https://www.producthunt.com/p/oasis-6/oasis-7
