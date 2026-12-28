# Inventário das abas do cockpit

> Gerado por `cargo run -p zylos-cockpit-navegador -- --inventario docs/cockpit-abas.md`
> (F23.1). Não edite à mão: rode de novo depois de mudar uma aba.

Para cada aba: as rotas do gateway que ela chamou ao abrir (gateway real, pasta de dados
vazia, modo local), o resultado do teste de navegador (sem erro no console e sem
requisição 4xx/5xx) o começo do texto que a pessoa vê e a situação: **real** (chamou o gateway e tudo deu 2xx/3xx),
**sem rota** (não chamou nada: só faz sentido em aba local, como Temas; senão é casca) ou
**erro**.

| Aba | Classe | Rotas chamadas ao abrir | Teste | Situação | O que aparece |
|---|---|---|---|---|---|
| Agentes | `tab-agents` | `GET /api/v1/agents` 200<br>`GET /api/v1/aprovacoes` 200<br>`GET /api/v1/aprovacoes` aberta<br>`GET /api/v1/bots` 200<br>`GET /api/v1/bots` aberta<br>`GET /api/v1/computer-view/sessions` 200<br>`GET /api/v1/health` 200<br>`GET /api/v1/health` aberta<br>`GET /api/v1/spaces` 200<br>`GET /api/v1/spaces` aberta<br>`GET /api/v1/threads` 200 | ok | real | STATUS healthy STREAMS ATIVOS 1 VERSÃO 1.0.0 Nenhum agente registrado Agentes aparecerão aqui quando registrados no swarm. |
| Tarefas | `tab-tasks` | `GET /api/v1/empresas` 200 | ok | real | Tarefas Atualizar Nenhuma empresa ainda. As tarefas nascem das metas de uma empresa de agentes. Crie uma na aba Empresas. |
| Memória | `tab-memory` | `GET /api/v1/memory/entries` 200 | ok | real | Memória de todos os Spaces Salvar nota Nenhuma nota neste Space ainda. Escreva acima o que os agentes deste Space devem lembrar. |
| Metas | `tab-goals` | `GET /api/v1/goals` 200 | ok | real | Metas Atualizar Prioridade baixa Prioridade média Prioridade alta Prioridade crítica Criar meta Nenhuma meta ainda. Crie a primeira acima e  |
| Personalidades | `tab-personalities` | `GET /api/v1/personalities` 200 | ok | real | Personalidades Atualizar Perfis de comportamento que os agentes podem usar: estilo, especialidade e trecho de prompt. Todas as divisões Enge |
| DAG do Swarm | `tab-swarm-dag` | `GET /api/v1/execucoes` 200 | ok | real | Árvore de execuções Atualizar Cada execução com os subagentes que ela criou. Atualiza a cada 10 s. Nenhuma execução ainda. Mande uma tarefa  |
| Sentinela | `tab-sentinel` | `GET /api/v1/phase2/status` 200<br>`GET /api/v1/sentinel/metrics` 200<br>`GET /api/v1/sentinel/remediations` 200 | ok | real | Anomalias em tempo real CPU 11.6 % limite 80.0 % · 0 anomalias MEMÓRIA 7.8 % limite 90.0 % · 0 anomalias LATÊNCIA P95 1.6 ms limite 1500 ms  |
| Livro de Evidências | `tab-evidence-ledger` | `GET /api/v1/evidence/entries` 200<br>`GET /api/v1/evidence/stats` 200 | ok | real | ENTRADAS 0 RAIZ MERKLE CHAVE PÚBLICA (ED25519) 7727f9c1…c13f559c Filtrar Verificar cadeia Exportar JSONL Nenhuma entrada Cada chamada de fer |
| Aprovações HITL | `tab-hitl` | `GET /api/v1/approvals/rules` 200<br>`GET /api/v1/aprovacoes` 200 | ok | real | Nenhuma aprovação pendente Pedidos de aprovação HITL aparecerão aqui quando agentes solicitarem ações que requerem confirmação humana. Regra |
| Skills | `tab-skills` | `GET /api/v1/skills/contracts` 200<br>`GET /api/v1/skills/instaladas` 200 | ok | real | Skills dos agentes Atualizar Nenhuma skill instalada. Uma skill é uma pasta com SKILL.md (nome e descrição no cabeçalho). Os agentes procura |
| Logs | `tab-logs` | nenhuma | ok | sem rota | Ao vivo Aguardando eventos... |
| SOAR | `tab-soar` | nenhuma | ok | sem rota | Visão Geral Playbooks Eventos Validação TOTAL PLAYBOOKS 4 ATIVOS 1 ISOLADOS 1 SAÚDE DA VALIDAÇÃO 100% |
| Segurança | `tab-security` | `GET /api/v1/hermes/security/capability-tokens` 200<br>`GET /api/v1/hermes/security/egress/rules` 200<br>`GET /api/v1/hermes/security/guardrails/stats` 200<br>`GET /api/v1/hermes/security/sanitizer/rules` 200 | ok | real | Painel de segurança Proteções ativas 0 Decisões bloqueadas 0 Tokens de capacidade 0 Regras de saída 0 Regras de limpeza 0 |
| Consciência | `tab-awareness` | `GET /api/v1/hermes/desktop/awareness/attention` 200<br>`GET /api/v1/hermes/desktop/awareness/states` 200 | ok | real | Consciência dos agentes Ocioso 0 Pensando 0 Executando 0 Esperando 0 Erro 0 Concluído 0 Nenhum agente pede atenção |
| Evolução de Skills | `tab-skill-evolution` | `GET /api/v1/hermes/skill-evolution/contracts` 200<br>`GET /api/v1/hermes/skill-evolution/graph` 200<br>`GET /api/v1/hermes/skill-evolution/hierarchy` 200 | ok | real | Evolução de skills Hierarquia de skills (0 contratos) Planejamento 0 Funcional 0 Atômica 0 Grafo de evolução Nós: 0 Arestas: 0 ExtendsReplac |
| Governança | `tab-employee-governance` | `GET /api/v1/hermes/employee/rate-limiter/stats` 200<br>`GET /api/v1/hermes/employee/roles` 200<br>`GET /api/v1/hermes/employee/routines` 200 | ok | real | Governança de funcionários Cargos padronizados (8) developer0 func. designer0 func. devops0 func. qa engineer0 func. product manager0 func.  |
| Triagem | `tab-task-triage` | `GET /api/v1/approvals/handled` 200<br>`GET /api/v1/aprovacoes` 200<br>`GET /api/v1/failures` 200<br>`GET /api/v1/goals` 200 | ok | real | Triagem de Tarefas Precisa de Você 0 Nenhuma ação urgente pendente Erros 0 Sem erros recentes Pode Esperar 0 Nenhuma tarefa em andamento Con |
| Threads | `tab-threads` | `GET /api/v1/threads` 200 | ok | real | Threads + Nenhuma thread ainda. Use + para criar. |
| Subagentes | `tab-subagents` | `GET /api/v1/subagents` 200 | ok | real | Subagentes Nenhum subagente no momento. |
| Arquivos | `tab-files` | `GET /api/v1/files` 200 | ok | real | Gerenciador de Arquivos Upload root Nenhum arquivo nesta pasta. Use Upload para guardar um. |
| Voz | `tab-voice` | nenhuma | ok | sem rota | Painel de Voz 🎙️Aguardando Bot (opcional): Nenhuma transcrição ainda. Ouvir⏹ PararMudo1.0x |
| Reações | `tab-reactions` | `GET /api/v1/channels/ch-an%C3%BAncios/messages` 200<br>`GET /api/v1/channels` 200 | ok | real | Reaja às mensagens reais dos canais (persistidas no gateway). Canais # anúncios• 0 membros # engenharia• 0 membros # geral• 0 membros 🔒 segu |
| Avatares | `tab-avatars` | `GET /api/v1/agents` 200<br>`GET /api/v1/bots` 200 | ok | real | Equipe de Agentes 1 agentes CA |
| Temas | `tab-skins` | nenhuma | ok | sem rota | Temas Visuais Escolha um tema para personalizar o cockpit Default Tema padrão escuro com acentos azul/roxo Ativo Ocean Azul profundo com ace |
| Frota | `tab-fleet` | `GET /api/v1/fleet/metrics` 200 | ok | real | Auditor da frota Contadores em memória desde 2026-12-02 00:12; reiniciar o gateway zera. Tokens são os informados pelos provedores; o custo  |
| Federação | `tab-federation` | `GET /api/v1/federation` 200 | ok | real | Federação Sondar Outros gateways configurados em ZYLOS_FEDERATION_PEERS, sondados pelo /api/v1/health de cada um. Última sondagem: 2026-12-0 |
| Chat | `tab-chat` | `GET /api/v1/aprovacoes` 200<br>`GET /api/v1/computer-view/sessions` 200<br>`GET /api/v1/threads` 200 | ok | real | Geral Conversando com calc Envie uma mensagem para começar Enviar |
| Canais | `tab-channels` | `GET /api/v1/channels/ch-an%C3%BAncios/messages` 200<br>`GET /api/v1/channels` 200 | ok | real | Canais # anúncios• 0 membros # engenharia• 0 membros # geral• 0 membros 🔒 segurança• 0 membros Criar # anúncios Comunicados oficiais Entrar  |
| Phone Relay | `tab-phone-relay` | `GET /api/v1/computer-view/sessions` 200<br>`GET /api/v1/hermes/desktop/relay/devices` 200 | ok | real | 📲 Phone Relay Gerencie dispositivos pareados e relay de tela Parear Novo Dispositivo Gere um código para parear um celular (válido por 5 min |
| Integrações | `tab-integrations` | `GET /api/v1/integrations/status` 200 | ok | real | 🔌 Integrações Slack, Notion e Linear — status, configuração e teste de conexão Recarregar 💬 Slack Não configurado Token (SLACK_BOT_TOKEN) De |
| Topologia Swarm | `tab-swarm-topology` | `GET /api/v1/swarm/topology` 200 | ok | real | NÓS NO TOTAL 2 ONLINE 2 CONEXÕES 1 PESO MÉDIO 1.00 ↻ Restaurar layout Gateway Orquestrador |
| Editor de Skills | `tab-skill-editor` | `GET /api/v1/skills/contracts` 200 | ok | real | Skills + Nova skill + Adicionar passo ↩ Desfazer ↪ Refazer Salvar no gateway Selecione uma skill na lista à esquerda ou crie uma com + Nova  |
| Analytics | `tab-analytics` | `GET /api/v1/analytics/breakdown` 200<br>`GET /api/v1/analytics/dimensions` 200<br>`GET /api/v1/analytics/heatmap` 200<br>`GET /api/v1/analytics/recommendations` 200<br>`GET /api/v1/analytics/reports` 200<br>`GET /api/v1/analytics/summary` 200<br>`GET /api/v1/analytics/timeseries` 200 | ok | real | Análises Últimos 7 dias · daily · agente: todos · skill: todas Período 24 h 7 dias 30 dias 90 dias Granularidade Hora Dia Semana Mês Agente  |
| Colaboração | `tab-collab` | nenhuma | ok | sem rota | Edição colaborativa (CRDT) Documento Nome Conectar Desconectado Editar como rascunho Online (0) |
| Inbox | `tab-inbox` | `GET /api/v1/aprovacoes` 200 | ok | real | Inbox O que está esperando por você Nada esperando por você Quando um agente precisar de uma aprovação, ela aparece aqui e no chat. |
| Activity | `tab-activity` | `GET /api/v1/approvals/handled` 200<br>`GET /api/v1/bots` 200 | ok | real | Activity O que você decidiu e o que o gateway avisou Resolvido por regras (sem perguntar) Nada ainda. Quando uma regra Sempre permitir liber |
| Execuções | `tab-execucoes` | `GET /api/v1/custos` 200<br>`GET /api/v1/datasets` 200<br>`GET /api/v1/execucoes` 200 | ok | real | Execuções Atualizar US$ 0.0000 em 7 dias, 0 execuções Nenhuma execução ainda. Escolha uma execução para ver os passos. |
| Avaliações | `tab-avaliacoes` | `GET /api/v1/datasets` 200<br>`GET /api/v1/experimentos` 200 | ok | real | Avaliações Atualizar Datasets Novo dataset Experimentos Rodar experimento Dataset... Rodar |
| Rastreamentos | `tab-rastreios` | `GET /api/v1/crawl` 200 | ok | real | Rastreamentos Atualizar Novo rastreamento Rastrear |
| Fluxos | `tab-fluxos` | `GET /api/v1/fluxos` 200 | ok | real | Fluxos Novo Versões Execuções não salvo Validar Salvar Exportar TOML Apagar + Entrada + Agente + Ferramenta + Condição + Laço + Juntar + Hum |
| Empresas | `tab-empresas` | `GET /api/v1/empresas` 200<br>`GET /api/v1/personas` 200 | ok | real | Empresas Atualizar Nova empresa (TOML) Personas Pesquisador Levanta fontes confiáveis e resume o que encontrou, com links. Instalar como bot |
| Documentos | `tab-documentos` | `GET /api/v1/documentos/colecoes` 200 | ok | real | Documentos Atualizar Embeddings: hash-512 Coleção Adicionar documento Importar um rastreamento Reindexar Buscar Documentos em documentos |
| Tokens e cofre | `tab-tokens` | `GET /api/v1/cofre` 200<br>`GET /api/v1/tokens` 200 | ok | real | Tokens pessoais Atualizar Para a CLI (zylos-cli login), scripts e clientes MCP. O valor aparece uma vez só. Validade (dias) Só leitura Criar |
| Preferências | `tab-preferencias` | `GET /api/v1/provedores/padrao` 200<br>`GET /api/v1/provedores` 200<br>`GET /api/v1/sistema/busca` 200<br>`GET /api/v1/sistema/executores` 200 | ok | real | Preferências Assistente inicial Passa de novo por provedor, modelo, busca e primeiro bot. Abrir o assistente Aparência e idioma Idioma Portu |
| Caderno | `tab-caderno` | `GET /api/v1/aprovacoes` 200<br>`GET /api/v1/cerebro/clientes` 200<br>`GET /api/v1/cerebro/paginas` 200<br>`GET /api/v1/nao_lidas` 200<br>`POST /api/v1/cerebro/importar-espacos` 200 | ok | real | Caderno Nova nota Cliente (vazio: só o que é geral) Nenhuma nota ainda. Clique em Nova nota e comece a escrever. Escolha uma nota ou comece  |
| Painel do dia | `tab-painel-dia` | `GET /api/v1/aprovacoes` 200<br>`GET /api/v1/bots` 200<br>`GET /api/v1/nao_lidas` 200<br>`GET /api/v1/painel-dia` 200 | ok | real | Painel do dia 25/12/2026 Atualizar agora Fontes consultadas DJEN não configurada nenhuma consulta boa ainda A lista está vazia, mas nem toda |
