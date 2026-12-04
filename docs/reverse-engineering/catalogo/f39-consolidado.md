# Itens F39 — lista consolidada

> Escrito por gpt-6-astra; revisado por claude-opus-5-5 (via GhostCLI). 109 itens no registro; todos com linha na tabela. Cada item tem relatório completo em docs/reverse-engineering/catalogo/ (ou docs/reverse-engineering/ para os pedidos diretos).

## Como ler (3 linhas)
Cada item F39 é uma melhoria que veio de olhar outros projetos; o número (F39.XX) é só o nome da melhoria. "P0" é urgente, "P1" é importante, "P2" pode esperar. Os dias são o tamanho do trabalho estimado para cada item.

## Resumo
- **Prioridades:** 7 itens P0, 60 itens P1, **42 itens P2** (os 5 que vieram como "média"/"baixa" foram convertidos para P1/P2 conforme o relatório de origem).
- **Esforço total:** cerca de **265 dias de trabalho** somando tudo (varia ±5 dias por causa dos itens com faixa de estimativa).
- **Temas que agrupam os itens:**
  1. **Segurança e portões de aprovação** — F39.1, F39.2, F39.7, F39.11, F39.33, F39.48, F39.57, F39.88, F39.89, F39.94, F39.97
  2. **Contexto e economia de tokens (compactação)** — F39.5, F39.17, F39.18, F39.21, F39.22, F39.24, F39.25, F39.26, F39.27, F39.41, F39.73, F39.92
  3. **Memória do bot** — F39.16, F39.61, F39.62, F39.63, F39.64
  4. **Execuções confiáveis (não quebrar, não repetir, não perder)** — F39.3, F39.6, F39.12, F39.13, F39.14, F39.15, F39.37, F39.38, F39.52, F39.77, F39.79, F39.106
  5. **Provas e recibos verificáveis** — F39.32, F39.34, F39.56, F39.58, F39.59, F39.68, F39.104
  6. **Medição honesta de custo e desempenho** — F39.19, F39.23, F39.45, F39.46, F39.86, F39.87
  7. **Instalação, daemon e infraestrutura** — F39.28, F39.29, F39.30, F39.35, F39.42, F39.43, F39.50, F39.53, F39.54, F39.55, F39.60, F39.65, F39.66, F39.67, F39.105
  8. **Clonar sites** — F39.98, F39.99, F39.100, F39.101, F39.102, F39.103
  9. **Interface, painel e multimídia** — F39.76, F39.78, F39.80, F39.81, F39.82, F39.83, F39.90, F39.91, F39.93, F39.95, F39.96
  10. **Código e manutenção** — F39.4, F39.8, F39.9, F39.10, F39.20, F39.31, F39.36, F39.39, F39.40, F39.47, F39.49, F39.51, F39.69, F39.70, F39.71, F39.72, F39.74, F39.75, F39.84, F39.85, F39.107, F39.108

## Repetidos e sobreposições
Grupos que dizem a mesma coisa (fazer junto, escolher um caminho):
- **Clonar site:** F39.98, F39.99, F39.100, F39.101, F39.102 (e F39.103 ajuda depois).
- **Retry não cria duas execuções:** F39.77 e F39.106.
- **Contexto de código em uma chamada só:** F39.72, F39.73, F39.75.
- **Compactação honesta (diz o que sobreviveu, volta ao conteúdo cheio):** F39.22, F39.24, F39.25.
- **Números reais de custo e desempenho:** F39.23, F39.45, F39.46.
- **Recibos verificados por fora:** F39.58 e F39.59.
- **Vídeo local com diagnóstico:** F39.93 e F39.96.
- **Configuração com origem e conflitos:** F39.39 e F39.40.
- **Testes de interface confiáveis:** F39.80 e F39.81.
- **Documentação que o CI confere:** F39.90 e F39.107.
- **Nada apagado por engano:** F39.31 e F39.51.
- **Comandos disfarçados no portão de risco:** F39.57 e F39.88.
- **Contexto antigo guardado e buscável:** F39.17, F39.18 e F39.62.

O que o plano já cobre (parcialmente ou por inteiro):
- F39.1 → itens 17.11, 17.12 e 37.4 do plano
- F39.2 e F39.88 → item 34.1 (classificador de risco)
- F39.11 → item 26.3
- F39.91 → item 34.7 (parcial)
- F39.94 → itens 37.12 e 32.9
- F39.95 → item 38.8 (parcial)
- F39.108 → item 35.4 (a parte de assinar já está no plano)
- F39.63 → item 37.18 (parcial)
- F39.82 → item 34.3
- F39.53 → itens 20.1 e 20.7
- F39.49 → itens 15.6 e 35.4
- F39.59 → item 35.1

## Ordem sugerida (os 10 primeiros)
1. **F39.89** — se o verificador de segurança "doente" aprovar ações perigosas, o estrago é grande; é o risco mais sério e custa só 2 dias.
2. **F39.1** — impede que um comando errado apague coisas do sistema inteiro; base de segurança para todo o resto.
3. **F39.8** — saber o motivo (com nome) de uma falha da noite acelera consertar todos os outros itens.
4. **F39.21** — saídas grandes de ferramentas são o maior gasto de tokens; a economia é imediata em tudo que roda.
5. **F39.44** — o teste automático pega regressão de memória antes do usuário sofrer; barato (2 dias) e evita dor futura.
6. **F39.52** — o portão de fim de turno nunca pode prender o bot; garante que nada fique travado esperando revisor.
7. **F39.37** — responder a uma execução antiga retomar a sessão certa é uso básico do dia a dia com agentes externos.
8. **F39.3** — avisar que a resposta foi cortada custa 1 dia e elimina respostas "pela metade" que parecem completas.
9. **F39.6** — a tela limpa após rejeição também custa 1 dia e evita o usuário ver lixo na conversa.
10. **F39.11** — esconder senhas e chaves no que fica salvo custa 2 dias e fecha um vazamento grave.

## Todos os itens

| Item | De onde veio | O que muda para o usuário | Prioridade | Esforço | Recomendação (fazer / fazer depois / juntar com X / não fazer) | Sobreposição (plano ou outro F39) |
|---|---|---|---|---|---|---|
| F39.5 | Repositório intelligencedev/manifold | Sessões longas gastam menos tokens por um jeito simples e previsível, sem alterar nada do histórico guardado | P1 | Médio (3 dias) | Fazer | Itens 25.2 e 37.6 do plano |
| F39.7 | Repositório intelligencedev/manifold | O portão do item 34.18 aprova sozinho sugestões repetidas e confiáveis; as parecidas ou duvidosas vão para fila de revisão em vez de mudar coisas | P2 | Pequeno (2 dias) | Fazer depois | Item 34.18 do plano |
| F39.11 | Repositório open-multi-agent/open-multi-agent | Se o agente escrever uma senha ou chave na memória, ela sai mascarada (escondida) no que fica salvo | P2 | Pequeno (2 dias) | Fazer | Itens 26.3 do plano |
| F39.15 | Repositório primeintellect-ai/prime-agent | Cada modelo já nasce com sua ficha de limites (tamanho máximo, formato de raciocínio), então o primeiro uso é imediato, sem demora | P2 | Médio (3 dias) | Fazer depois | Item 28.3 do plano |
| F39.17 | Repositório zjunlp/lightrsi | Em conversas longas, conteúdo velho sai do contexto de forma mais inteligente, gastando menos sem piorar as respostas | P1 | Médio (4 dias) | Fazer depois (pode ir junto com F39.18) | Item 35.8 do plano |
| F39.1 | Repositório andrewyng/openworker | Nenhum modo, nem o que ignora permissões, pode gravar em pastas do sistema, em tarefas agendadas ("executar depois"), em hooks de git, em workflows de CI ou nos programas essenciais; evita que um comando errado estrague a máquina | P0 | 2 dias | Fazer | 17.11 e 17.12 (sandboxes do sistema) e 37.4 (modos de permissão) |
| F39.2 | Repositório andrewyng/openworker | Comandos só de leitura (como ver o estado do git e procurar texto) rodam sem pedir aprovação, mas apagar arquivos ou baixar coisa da internet nunca passa como leitura; cada leitura lista o que foi aberto | P1 | 4 dias | Fazer | 34.1 (classificador de risco de comando) |
| F39.3 | Repositório andrewyng/openworker | Quando a resposta é cortada, o bot avisa em vez de fingir que terminou; evita resposta "pela metade" que parece completa | P1 | 1 dia | Fazer | 37.6 (controle de contexto e compactação) |
| F39.4 | Repositório intelligencedev/manifold | As regras de memória do item 34.20 passam a ser medidas com testes objetivos e repetíveis, sem custo de modelo de linguagem; dá para comparar opções com números, não achismo | P1 | 4 dias | Fazer | 34.20 (memória em três camadas) |
| F39.6 | Repositório intelligencedev/manifold | Se uma resposta é rejeitada, o usuário nunca vê o pedaço que já tinha aparecido na tela; a tela volta limpa e mostra a resposta seguinte | P1 | 1 dia | Fazer | F36 (laço de melhoria) |
| F39.8 | Repositório open-multi-agent/open-multi-agent | Quando o trabalho da noite falha, aparece o motivo com nome (custo alto, repetição, sem progresso) em vez de um número solto; facilita consertar | P0 | 3 dias | Fazer | 34.18 (laço de melhoria com portão) |
| F39.9 | Repositório open-multi-agent/open-multi-agent | As mudanças no próprio zylos são revisadas por duas "pessoas" independentes (autor e auditor), e a discordância entre elas fica registrada; nada entra sem os dois pareceres | P1 | 3 dias | Fazer | 37.1 (o zylos cuida dos próprios PRs) |
| F39.10 | Repositório open-multi-agent/open-multi-agent | Se uma revisão foi pulada porque o limite de custo estourou, o usuário vê isso com um aviso claro, nunca silenciosamente | P1 | 1 dia | Fazer, junto com F39.9 | 37.1 (o zylos cuida dos próprios PRs) |
| F39.12 | Repositório primeintellect-ai/prime-agent | Mensagem enviada no meio de uma execução não se perde: ela entra na fila do turno atual, pode ser cancelada antes de rodar e as da fila chegam na ordem certa | P1 | 2 dias | Fazer | 35.10 (mensagem nova interrompe a geração) e 37.3 (ganchos do laço) |
| F39.13 | Repositório primeintellect-ai/prime-agent | Quando um modelo mais fraco falha no meio da resposta, o sistema entende o tipo de problema (limite de uso, contexto cheio, internet) e reage do jeito certo, em vez de só quebrar | P1 | 3 dias | Fazer | 28.3 (capacidades declaradas por modelo) |
| F39.14 | Repositório primeintellect-ai/prime-agent | Uma execução pai não termina "deixa por conta" enquanto um ajudante interno ainda está trabalhando; metas com limite de custo param direitinho; evita trabalho perdido e resultados pela metade | P1 | 4 dias | Fazer | 37.8 (objetivo com término verificado), 37.6 e 37.13 (subagentes) |
| F39.16 | Repositório memodb-io/memobase | O bot lembra fatos fixos sobre você (como "prefere Python" ou "fuso de Brasília") sem precisar achar a frase exata na conversa; cada fato guarda de onde veio, dá para conferir e corrigir | P1 | 3 dias | Fazer | 34.20 (memória em três camadas), 32.6 (curador de memória) e 14.5/14.6 (rastro das chamadas) |
| F39.18 | Repositório zjunlp/lightrsi | Conteúdo antigo guardado de lado pode ser buscado pelo bot na hora certa, por chave e período, sem encher o contexto de novo; conversas longas ficam mais baratas | P1 | 3 dias | Fazer | 35.8 (contexto em camadas: guarda na memória antes de cortar) |
| F39.19 | Repositório zjunlp/lightrsi | Editar mensagens antigas da conversa não faz o desconto de custo do provedor se perder; sessões longas ficam mais baratas, com a economia medida no rastro | P1 | 3 dias | Fazer | 37.7 (cache de prompt nos provedores) |
| F39.20 | Repositório zjunlp/lightrsi | Se uma parte do "cérebro" do bot sair do ar, só ela degrada e o comando de diagnóstico mostra qual parte caiu; a conversa continua funcionando | P2 | 2 dias | Fazer depois | 18.8 (saúde detalhada) e 17.8 (diagnóstico de executores) |
| F39.21 | headroomlabs-ai/headroom | Saídas grandes de ferramentas passam a gastar poucos tokens sem perder informação; o agente busca o trecho que precisa quando precisar | P0 | 5 d | Fazer | 25.2, 37.6, 37.7 |
| F39.22 | headroomlabs-ai/headroom | A compressão para de "engolir" erros reais e não perde o item importante em listas grandes | P1 | 2 d | Fazer | F39.24 |
| F39.23 | headroomlabs-ai/headroom | Números de economia de tokens honestos (frio vs. morno) na documentação e nos benchmarks | P2 | 1 d | Juntar com o 26.7 (refazer benchmarks) | 26.7, 37.7, F39.45 |
| F39.24 | microsoft/llmlingua | A compactação de contexto passa a dizer quanto conteúdo sobreviveu; menos resposta que "perdeu pedaço" após `/compactar` | P1 | 2 d | Fazer | 37.6, F39.22 |
| F39.25 | microsoft/llmlingua | Se a compactação perder demais, o zylos volta ao conteúdo cheio sozinho, sem você perceber perda | P1 | 1 d | Juntar com F39.24 (mesma área de código) | 37.6, F39.24 |
| F39.26 | microsoft/llmlingua | A avaliação do RAG passa a medir também perda de informação na ida, não só acerto da resposta | P2 | 2 d | Fazer depois | 22.6, F39.24 |
| F39.27 | microsoft/llmlingua | Compressão agressiva opcional (modelo pequeno local) para contextos de RAG muito longos | P2 | 3 d | Fazer depois (só depois de F39.24/25/26 prontos) | 22.1, 25.2, F39.65 |
| F39.28 | mostlygeek/llama-swap | Testes do gateway rodam sem GPU e em qualquer máquina | P1 | 2 d | Fazer | 13.1, 13.2, 13.3, F28A |
| F39.29 | mostlygeek/llama-swap | Provedor local dorme ao encerrar e acorda ao voltar, liberando a memória da placa de vídeo sem fechar o programa | P1 | 3 d | Fazer | 28A (28.5, 28.6), F39.28 |
| F39.30 | mostlygeek/llama-swap | O `zylos doutor` mostra o estado real do backend local (carregando/pronto/erro) sem matar carregamentos lentos | P2 | 1 d | Juntar com F39.28 (mesmo simulador) | 17.8, 18.8 |
| F39.31 | mostlygeek/llama-swap | Nada criado pelo zylos é apagado por engano: marcador de "de quem é" com identificação original | P2 | 1 d | Fazer | F16 (16.3, 16.4) |
| F39.32 | smartcomputer-ai/agent-os | Evidências e recibos viram verificáveis por hash por qualquer programa, sem acessar o banco | P1 | 3 d | Fazer | 14.9, 14.10 |
| F39.33 | agentgateway/agentgateway | Ferramentas MCP podem ser liberadas só para leitura, reescritas ou negadas por regra, sem bloquear tudo | P1 | 3 d | Fazer | 27.1 (F27A) |
| F39.34 | agentgateway/agentgateway | Custo por execução aparece no livro de evidências e nas cotas mesmo com provedores novos, sem mudar código | P1 | 2 d | Fazer | 16.7, 35.2, F39.45 |
| F39.35 | agentgateway/agentgateway | Servidor de identidade falso para testes: mais confiança na identidade por tenant sem depender de serviço externo | P2 | 1 d | Fazer | 16.2 |
| F39.36 | agentscope-ai/agentscope | README e documentação nunca divergem: novidade publicada num lugar aparece em todos | P2 | 0,5 d | Fazer (barato e evita dor de cabeça) | 13.6, 38.1 |
| F39.37 | banteg/takopi | Responder a uma execução antiga retoma a sessão certa do agente externo, sem comando novo | P0 | 2–3 d | Fazer | 27.8, 27.9, 27.10 |
| F39.38 | banteg/takopi | Duas conversas não misturam a mesma sessão externa; aparece erro claro em vez de resultado embaralhado | P1 | 1–2 d | Fazer (junto de F39.37) | F39.37 |
| F39.39 | banteg/takopi | O comando de configuração mostra de onde veio cada valor (conversa, canal, projeto, global); mudança coletiva só para admin | P1 | 2 d | Fazer | F39.40 |
| F39.40 | banteg/takopi | Configuração de projeto/canal rejeita conflitos na hora de salvar, com mensagem explicando o conflito | P2 | 1 d | Juntar com F39.39 | F39.39 |
| F39.41 | deepseek-ai/deepseek-harness | Respostas longas não estouram a janela: o resultado gigante vira resumo/memória, a conversa segue sem travar | P1 | 2 d | Fazer | 37.3 (gancho pós-ferramenta) e F39.21 |
| F39.42 | deepseek-ai/deepseek-harness | No Windows, o histórico sobrevive a queda abrupta do processo; o rastro não perde blocos inteiros | P2 | 1 d | Fazer | 13.8 e 13.1 |
| F39.43 | deepseek-ai/deepseek-harness | Sessões muito longas abrem rápido e sem estourar RAM; exportar/retomar funciona com histórico grande | P2 | 3 d | Fazer depois | 31.1 (chat.jsonl) e 34.13 (teto de RAM) |
| F39.44 | ferax564/codixing | Regressão de memória semântica falha no CI antes de chegar ao usuário | P0 | 2 d | Fazer | 22.6 (conjunto de avaliação) |
| F39.45 | ferax564/codixing | Números reais de tokens e custo em sessão completa, não estimativas | P1 | 3 d | Fazer | 13.7 (noturno), 25.2 e 22.6 |
| F39.46 | ferax564/codixing | Alegações de desempenho da 2.0 com base estatística, não em uma rodada solta | P1 | 3 d | Juntar com F39.45 (mesma infraestrutura de medição) | 26.7 e F39.23 |
| F39.47 | ferax564/codixing | "Onde isso é definido e o que quebra se eu mudar" em uma chamada, sem depender de LSP ativo | P2 | 4 d | Fazer depois (comparável ao baseline do F39.44) | 37.18 e 38.5 |
| F39.48 | infinri/writ | Aprovações de alta consequência assinadas por passkey na própria máquina, sem depender do navegador do cockpit | P1 | 5–7 d | Fazer depois | F15 (aprovação única, itens 15.4 e 15.8) |
| F39.49 | infinri/writ | Recibos, expirações e agenda sobrevivem a rollback de relógio: o sistema recusa/acknowledga em vez de confiar cegamente | P1 | 3–4 d | Fazer | 15.6 (expiração) e 35.4 (anti-replay) |
| F39.50 | infinri/writ | Parar o gateway/daemon distingue parada limpa de interrupção e de prazo estourado; o supervisor reinicia só quando deve | P2 | 2–3 d | Fazer | 18.7 (encerramento limpo) e 20.1 (supervisor) |
| F39.51 | infinri/writ | Ferramentas de manutenção do zylos nunca apagam dados sem recusa prévia, snapshot exato e restauração garantida | P2 | 1–2 d | Fazer | 18.4 (backup/restauração) e F39.31 |
| F39.52 | josephschmitt/monocle | Portão de fim de turno nunca prende o agente: sem revisor, segue em ≤10 s; com pausa pedida, espera de verdade | P0 | 2 d | Fazer | 37.3 (gancho de fim de turno) |
| F39.53 | josephschmitt/monocle | `zylos stop` e atualização do daemon nunca sinalizam PID de processo alheio | P1 | 2 d | Fazer | 20.1 e 20.7 |
| F39.54 | josephschmitt/monocle | Primeiro uso sem setup: cliente inicia o daemon sozinho e, se falhar, mostra o erro real do log de startup | P1 | 2 d | Fazer | 20.1 (supervisor) e 27.14 (diagnóstico) |
| F39.55 | josephschmitt/monocle | Desinstalar o zylos de um agente externo não apaga config do usuário | P2 | 1 d | Fazer | — |
| F39.56 | microsoft/agent-governance-toolkit | O histórico de decisões não pode ser truncado ou remendado sem detecção, mesmo após rotação | P1 | 2 d | Fazer | 14.4 (livro de evidências) e 14.10 |
| F39.57 | microsoft/agent-governance-toolkit | Comandos com `$()`, aspas e wrappers deixam de ser classificados por regex enganável | P1 | 3 d | Fazer | 34.1 (classificador de risco) e 14.3 (egress) |
| F39.58 | ai-openshell/openshell | Recibos e respostas citam fatos por digest com fingerprint canônico, verificáveis de fora | P1 | 3 d | Fazer | 35.1 (recibos) e 14.10 (verificador independente) |
| F39.59 | ai-openshell/openshell | Recibo prova qual binário (caminho + SHA-256) executou cada ação no Linux | P1 | 2 d | Juntar com F39.58 (mesma família de recibos) | 35.1 |
| F39.60 | ai-openshell/openshell | Login no desktop/CLI não pode ser sequestrado por outro processo local | P2 | 1 d | Fazer | — |
| F39.61 | shvmvrshny/memex | O agente lembra "por que" e de que tipo é cada memória: preferências e decisões voltam primeiro no contexto, e descobertas não viram bugs repetidos | P1 | 3 d | Fazer | 34.20 |
| F39.62 | shvmvrshny/memex | Perguntas do tipo "o que era verdade naquela época" têm resposta; fatos antigos saem do contexto sozinhos, sem o usuário limpar nada | P1 | 4 d | Fazer | 34.20; reforça F39.17 |
| F39.63 | shvmvrshny/memex | O agente conhece a estrutura do projeto de memória (quem chama o quê, o que depende de quê) sem precisar de ferramenta de análise de código ligada | P2 | 5 d | Fazer depois | 38.5; parcialmente coberto por 37.18 |
| F39.64 | shvmvrshny/memex | Buscas de memória trazem o que importa, e não só o texto mais parecido | P2 | 2 d | Fazer | 22.3; avaliação usa o conjunto do 22.6 |
| F39.65 | topoteretes/cognee-rs | Menos falha intermitente na instalação/local do RAG local (ONNX) | P1 | 1 d | Fazer | 22.1 |
| F39.66 | topoteretes/cognee-rs | Os programas do zylos no computador não quebram em versões antigas do Linux | P2 | 2 d | Fazer depois | 19.4/20.2 (binários do desktop e daemon) |
| F39.67 | topoteretes/cognee-rs | Testes que passam realmente rodaram; os testes rápidos deixam de sujar a máquina do usuário | P2 | 1 d | Fazer | 13.1 (qualidade do CI) |
| F39.68 | entireio/cli | O zylos audita o que um agente externo fez (arquivos tocados, custo) sem depender só da palavra do agente | P1 | 5 d | Fazer | 27.8–27.12; registro no livro de evidências (14.4, 35.1) |
| F39.69 | entireio/cli | O usuário vê por que um gatilho (hook) do zylos não disparou: vencido, de outro sistema ou ausente, em vez de "erro genérico" | P1 | 2 d | Fazer | 37.3; diagnóstico no `doutor` (17.8, 27.14) |
| F39.70 | entireio/cli | O contexto do zylos (memória, regras) entra na conversa do agente externo sem protocolo complicado | P2 | 2 d | Fazer | 27.8–27.12; reforça F39.68 |
| F39.71 | entireio/cli | Trabalho de subagente deixa de aparecer na conta como se fosse do usuário | P2 | 1 d | Fazer | 27.26 |
| F39.72 | barnett-studios/cxpak | O bot cita o arquivo e a linha certos ao responder sobre código, porque o contexto vem do mapa do código e não de busca por texto | P1 | 4 d | Fazer | 38.5; reforça 37.18 |
| F39.73 | barnett-studios/cxpak | Respostas sobre código cabem no limite do turno: o contexto é empacotado com cortes marcados que o bot consegue abrir depois | P1 | 3 d | Fazer | 37.6; princípio do 35.8 |
| F39.74 | barnett-studios/cxpak | A busca de código prioriza o que é importante e o que mudou, não só o que parece parecido no texto | P2 | 2 d | Fazer depois | 38.5/38.6; reforça 22.3; avaliação no noturno (13.7) |
| F39.75 | barnett-studios/cxpak | Uma única ferramenta para pedir contexto de código, em vez de várias chamadas que gastam mais tokens | P2 | 1 d | Juntar com F39.72/F39.73 | 34.21/25.2 |
| F39.76 | hmbown/codewhale | Abas do painel deixam de ser fachada: o que o servidor não tem não aparece para o usuário | P1 | 3 d | Fazer | F23 (23.1/23.2) |
| F39.77 | hmbown/codewhale | Duplo clique ou queda de rede nunca cria duas execuções ou dois turnos repetidos | P1 | 4 d | Fazer | 32.4; juntar com F39.79 |
| F39.78 | hmbown/codewhale | Reconectar o painel ou o celular não perde eventos do que está rodando | P1 | 3 d | Fazer | F29; fluxo de eventos do 16.9 |
| F39.79 | hmbown/codewhale | Quando a rede falha, o aviso já diz qual comando é seguro repetir | P2 | 2 d | Juntar com F39.77 | F39.77 (mesma chave de operação) |
| F39.80 | mistralai/mistral-vibe | Bugs da interface de linha de comando deixam de voltar em silêncio: qualquer falha reproduzida vira um teste com imagem comparada | P1 | 4 d | Fazer | F39.81 (mesma suíte de testes de interface) |
| F39.81 | mistralai/mistral-vibe | Os testes da tela do sistema param de falhar por sorte: eles esperam a confirmação real do sistema em vez de esperar um tempo fixo | P1 | 2 dias | Fazer | — |
| F39.82 | mistralai/mistral-vibe | Duas mudanças na mesma tela param de brigar no git antes de chegar ao teste automático | P2 | 2 dias | Fazer | 34.3 (aviso de arquivo em disputa) |
| F39.83 | mistralai/mistral-vibe | O modo sem tela (`zylos -p`) nasce testado: a saída em texto estruturado é conferida antes e depois do fim do turno | P2 | 3 dias | Fazer | 37.20 |
| F39.84 | ordewell/ordewell | Menos noites pagas perdidas: erros de coordenação são pegos num ensaio sem internet, antes da rodada de verdade | P1 | 3 dias | Fazer | — |
| F39.85 | ordewell/ordewell | Subagentes e agentes de código com limite provado por testes, não só prometido: nada de escrita, terminal ou caminho proibido passa | P1 | 2 dias | Fazer | 37.13 e 32.5 |
| F39.86 | ordewell/ordewell | O ganho do coordenador deixa ser "achismo": é comparado com um agente único em 10 tarefas, com resultado no relatório da noite | P2 | 2 dias | Fazer | 31.9 |
| F39.87 | ordewell/ordewell | "O encerramento ajudou?" vira curva com pontos conferidos; se o último ponto não bate com o resultado final, fica marcado como não verificado | P2 | 3 dias | Fazer depois | 32.3 (verificação por evidência) |
| F39.88 | browser-use/terminal | Comandos disfarçados (caminho diferente, nome completo) deixam de escapar do portão de risco: a decisão é tomada sobre o comando "limpo" | P1 | 3 dias | Fazer | 34.1 (refino direto); relacionado a F39.57 |
| F39.89 | browser-use/terminal | Nenhuma ação sensível é aprovada quando o verificador está doente: 3 falhas seguidas fecham o portão por 30 segundos, e isso fica registrado | P0 | 2 dias | Fazer primeiro (P0) | 14.3, 32.2 e 32.3 (citados pelo próprio item) |
| F39.90 | browser-use/terminal | A lista de "o que funciona" passa a ser conferida pelo teste automático; se um rascunho vazar para a parte real, o teste falha | P2 | 1 dia | Fazer | 13.5 (extensão direta) |
| F39.91 | qwenlm/qwen-mm-plugins | Modelo que não vê imagem passa a "enxergar por texto" (legenda automática, opcional), em vez de receber `[imagem]` vazio | P1 | 2 dias | Fazer | 34.7 (multimodal, parcial) |
| F39.92 | qwenlm/qwen-mm-plugins | Sessão com muitas capturas de tela não estoura o limite de contexto nem o custo: imagens grandes são reduzidas com resumo do que foi cortado | P1 | 2 dias | Fazer | 35.8 (poda de contexto) e F39.21 (saídas grandes de ferramenta) |
| F39.93 | qwenlm/qwen-mm-plugins | O bot passa a assistir vídeo local e descrever momentos com marca de tempo (precisa do ffmpeg instalado) | P1 | 3 dias | Juntar com F39.96 (mesma entrega) | 17.8 (diagnóstico de executores) e F39.96 |
| F39.94 | qwenlm/qwen-mm-plugins | Uma skill não pode mais se conceder permissões escondidas no cabeçalho: é recusada com explicação | P2 | 1,5 dia | Fazer | 37.12 (complemento direto) e 32.9 |
| F39.95 | qwenlm/qwen-mm-plugins | Para de gastar cota reenviando conteúdo que o provedor já recusou: há um diário de recusas consultado antes da rede | P2 | 2 dias | Fazer depois | 38.8 (cache de pedidos, parcial) |
| F39.96 | qwenlm/qwen-mm-plugins | O comando de diagnóstico diz "falta o ffmpeg para a ferramenta de vídeo" antes de dar erro | P2 | 1 dia | Juntar com F39.93 (mesma entrega) | 17.8 e F39.93 |
| F39.97 | qwenlm/qwen-mm-plugins | O usuário confia num servidor MCP novo depois de um laudo de inspeção, não no escuro | P2 | 2 dias | Fazer depois | 32.9 (integridade de MCP) e F39.33 |
| F39.98 | jcodesmore/ai-website-cloner-template | O usuário pede para clonar um site próprio e o zylos baixa os arquivos, gera o código base e abre o preview local | P1 | 5 dias | Juntar com F39.101 (mesma ideia, escolher um) | F39.101 |
| F39.99 | jcodesmore/ai-website-cloner-template | Garantia de que a cópia não viola marcas de terceiros sem querer: aviso antes de rodar e logos trocados por marcadores por padrão | P1 | 3 dias | Fazer (junto com F39.98/F39.101) | F39.98 e F39.101 |
| F39.100 | jcodesmore/ai-website-cloner-template | O código gerado é ajustado sozinho até ficar visualmente igual ao original (compara imagens, até 3 tentativas) | P2 | 4 dias | Juntar com F39.102 (relatório de diferenças cobre o mesmo papel) | F39.102 |
| F39.101 | Repositório mahanaicoach/ai-site-cloner (P1, 6 dias) | Você pede para clonar um site que é seu, o zylos gera o código base com aviso legal e sanitização de marcas (logos/fontes licenciadas viram placeholders registrados no livro) | P1 | 6 dias | Fazer (juntar com F39.98/F39.99/F39.100, que tratam da mesma função) | Plano: itens 34.6, 34.24 e 30 (F30); livro 14.4; outros F39: 98, 99 e 100 |
| F39.102 | Repositório mahanaicoach/ai-site-cloner (P1, 5 dias) | Você recebe um relatório exato do que difere entre o site original e o clone: onde (faixa) e o quê (propriedade CSS, por impacto) | P1 | 5 dias | Fazer | Outro F39: o 100 (quer o mesmo resultado: clone visualmente idêntico) |
| F39.103 | Repositório mahanaicoach/ai-site-cloner (P2, 2 dias) | Iterações de correção custam menos: só o clone é re-renderizado e assets do original vêm do cache; a segunda iteração não recarrega o original | P2 | 2 dias | Fazer depois | Plano: item 38.8 (base `CachePedidos`) |
| F39.104 | Repositório temporalio/temporal (P1, 2 dias) | Uma execução "estranha" pode ser inspecionada sem abrir execução viva nem tocar o banco; segredos saem mascarados; diagnóstico falha de forma clara em vez de mentir | P1 | 2 dias | Fazer | Plano: item 34.2 (mesma ideia de fixtures de estado gravado) |
| F39.105 | Repositório temporalio/temporal (P2, 1 dia) | Pré-visualização e rascunho nunca "sobrevivem" por acidente a um reinício; comportamento documentado no tipo | P2 | 1 dia | Fazer depois | Plano: item 13.8 (testes de caos com `kill -9`) |
| F39.106 | Repositório temporalio/temporal (P1, 2 dias) | Tentar de novo o mesmo update não aplica duas vezes nem dá erro confuso; o segundo pedido com o mesmo ID devolve resposta de duplicado | P1 | 2 dias | Fazer | Outro F39: o 77 (retry de rede não cria duas execuções) |
| F39.107 | Repositório triggerdotdev/trigger.dev (P2, 3 dias) | Docs e skills do zylos nunca entram quebrados: o que falha verificação fica "aguardando" com o motivo visível; corrigido o problema, volta sem intervenção manual | P2 | 3 dias | Fazer | Plano: item 13.6; outro F39: o 90 (docs conferidas pelo CI, não por promessa) |
| F39.108 | Repositório triggerdotdev/trigger.dev (P2, 2 dias) | Publicar duas vezes o mesmo conteúdo não cria versão nova (a segunda reporta "nada a publicar"); cada publicação é assinada | P2 | 2 dias | Juntar com F39.107 (publicação de docs no mesmo fluxo) | Plano: item 35.4 (assinatura Ed25519 já cobre a parte de assinar) |
| F39.109 | QwenLM/Qwen-MM-Plugins | O zylos passa a ter portes Rust nativos (plugin wasm32-wasip2) das lógicas puras do Qwen-MM-Plugins — orçamento de imagem, fps dinâmico, validações — sem depender de Python, com equivalência garantida pelo portão | P1 | 12 dias (1ª rodada; ~111 dias no total, na ordem do adendo) | Fazer | 34.4 (assimilador), F33 trilha B; amplia F39.91 a F39.97 |
