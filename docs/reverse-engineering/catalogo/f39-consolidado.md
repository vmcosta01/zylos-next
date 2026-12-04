# Itens F39 — lista consolidada

> Escrito por gpt-6-astra; revisado por claude-opus-5-5 e XiaomiMiMo/MiMo-V2.6-Pro (via GhostCLI). 108 itens no registro; sem linha na tabela: F39.61, F39.62, F39.63, F39.65, F39.66, F39.67, F39.68, F39.69, F39.70, F39.71, F39.72, F39.73, F39.74, F39.75, F39.76, F39.77, F39.78, F39.79, F39.80. Cada item tem relatório completo em docs/reverse-engineering/catalogo/ (ou docs/reverse-engineering/ para os pedidos diretos).

Conferindo as linhas contra as seções, encontrei os seguintes erros:

1. **Contagens erradas:** na tabela há **48 itens P1** (não 49) e **34 itens P2** (não 33). P0 = 7 está correto.
2. **Esforço total errado:** a soma correta é **cerca de 215 dias** (216 com arredondamento), não 219. Se os pares "juntos" contarem como um trabalho só, cai para cerca de 207 dias.
3. **Repetidos incompletos:** faltou o par **F39.42 + F39.43** (a própria linha diz "juntar com F39.43").
4. **"Já cobertos" incompleto:** faltaram F39.7 → 34.18, F39.41 → 35.8, F39.85 → 32.5, F39.102 → F39.100 (e F39.101 → F39.98, já citado como par).
5. **Ordem sugerida:** coerente (os 7 P0 vêm primeiro, depois P1; "3 dias no total" de 24+25 confere). Sem correção necessária.

Seções corrigidas e completas:

## Como ler

- Cada item tem um número F39, uma prioridade (P0 = urgente, P1 = importante, P2 = pode esperar) e um esforço em dias.
- "Juntar" significa que dois itens dizem a mesma coisa e viram um trabalho só.
- As referências tipo "34.20" apontam para itens que o plano do zylos já cobre.

## Resumo

- **P0:** 7 itens (F39.1, 8, 21, 37, 44, 52, 89)
- **P1:** 48 itens
- **P2:** 34 itens
- **Esforço total:** cerca de 215 dias somando tudo (as faixas tipo "5–7 d" contadas pelo meio). Contando cada par "junto" como um trabalho só, o total cai para cerca de 207 dias.

**Temas que agrupam os itens:**

1. **Memória e contexto** — o bot lembra o que importa sem estourar o limite: F39.4, 5, 16, 17, 18, 19, 21, 22, 24, 25, 41, 64
2. **Segurança e permissões** — travar o que é perigoso e não ser enganado: F39.1, 2, 11, 33, 57, 60, 88, 89, 94
3. **Confiabilidade e erros** — falhas avisadas, sem quebrar a conversa: F39.3, 6, 8, 10, 13, 14, 20, 106
4. **Sessões e conversas** — retomar, não misturar, abrir rápido: F39.12, 37, 38, 43, 105
5. **Números honestos** — custo e velocidade com comprovação real: F39.23, 26, 34, 45, 46, 86, 87, 95
6. **Provas e registros** — recibos verificáveis e histórico à prova de adulteração: F39.31, 32, 51, 56, 58, 59
7. **Primeira experiência e configuração** — fácil de começar e de diagnosticar: F39.15, 28, 29, 30, 36, 39, 40, 54, 55, 90, 96, 97, 107, 108
8. **Multimídia e cópia de sites** — ver imagem/vídeo e clonar sites próprios: F39.81, 82, 83, 84, 85, 91, 92, 93, 98, 99, 100, 101, 102, 103, 104

## Repetidos e sobreposições

**Juntos numa linha só (dizem a mesma coisa):**
- **F39.24 + F39.25** — encurtar texto com aviso do que sobrou e voltar ao texto completo se cortar demais.
- **F39.42 + F39.43** — histórico do Windows que não se perde e conversas antigas enormes que abrem rápido: um trabalho só de robustez e desempenho do histórico.
- **F39.57 + F39.88** — comandos disfarçados deixam de enganar o portão de segurança.
- **F39.58 + F39.59** — recibos com provas verificáveis de quem executou o quê.
- **F39.98 + F39.101** — clonar site próprio com confirmação e avisos (F39.100 e F39.102 são desdobramentos: cópia idêntica e relatório de diferenças).

**Já cobertos pelo plano (com o número do plano):**
- F39.4 → 34.20 | F39.5 → 25.2, 37.6 | F39.6 → F36 | F39.7 → 34.18 | F39.9 → 37.1 | F39.11 → 26.3, 35.7 | F39.12 → 37.3 | F39.13 → 34.10 | F39.14 → 37.14 | F39.15 → 28.3 | F39.16 → 34.20, 32.6 | F39.17 → 37.6 | F39.18 → 35.8 | F39.19 → 37.7 | F39.20 → 18.8 | F39.23 → 26.7 | F39.24/25 → 37.6 | F39.26 → 22.6 | F39.27 → 22.1 | F39.29 → 28A | F39.30 → 17.8 | F39.31 → 32.5 | F39.32 → 14.9, 14.10 | F39.33 → 27A | F39.34 → 35.2 | F39.35 → 16.2 | F39.36 → 13.6 | F39.37/38 → 27B | F39.39/40 → 32.8 | F39.41 → F39.21, 35.8 | F39.42 → 13.8 | F39.43 → 31.1, 34.13 | F39.44 → 22.6 | F39.45 → 13.7, 26.7 | F39.46 → 26.7 | F39.47 → 38.5, 38.6 | F39.48 → 15.1, 15.8 | F39.49 → 15.6 | F39.50 → 18.7, 20.1 | F39.51 → 31.1, 37.5 | F39.52 → 37.3 | F39.53 → 20.6 | F39.54 → 19.1 | F39.56 → 14.4, 35.1 | F39.57 → 34.1 | F39.58/59 → 35.1 | F39.60 → 16.2 | F39.64 → 22.3, 22.6 | F39.83 → 37.20 | F39.85 → 32.5 | F39.86 → 31.9 | F39.88 → 34.1 | F39.89 → 14.3, 32.2, 32.3 | F39.90 → 13.5 | F39.93 → F17 | F39.94 → 37.12 | F39.96 → 17.8 | F39.97 → 33 | F39.98 → 16.4, F17 | F39.101 → F39.98 | F39.102 → F39.100 | F39.103 → 38.8 | F39.105 → 13.8 | F39.106 → F32.4 | F39.108 → 35.4

## Ordem sugerida (os 10 primeiros)

1. **F39.21** — é P0 e resolve o problema mais grave: respostas gigantes de ferramentas enchendo a conversa; muita coisa de memória depende disso.
2. **F39.1** — P0 de segurança: pastas travadas contra escrita, risco de o sistema alterar o que não deve.
3. **F39.89** — P0 de segurança: nenhuma ação sensível pode passar quando o verificador está falhando.
4. **F39.8** — P0: sem saber o motivo da falha do teste noturno, ninguém consegue consertar nada.
5. **F39.44** — P0: pegar problemas de memória nos testes antes de atrapalhar o usuário.
6. **F39.52** — P0: o sistema não pode ficar travado esperando revisão que não vai chegar.
7. **F39.37** — P0: responder a uma tarefa antiga deve retomar a sessão certa, é uso comum.
8. **F39.57 + F39.88 (juntos)** — P1 de segurança alta: comandos disfarçados são uma brecha real e os dois viram um trabalho só.
9. **F39.24 + F39.25 (juntos)** — P1 barato (3 dias no total) que melhora muito conversas longas junto com o F39.21.
10. **F39.14** — P1 que evita o pior tipo de erro: a tarefa principal terminar deixando subtarefas rodando soltas.

## Todos os itens

| Item | De onde veio | O que muda para o usuário | Prioridade | Esforço | Recomendação (fazer / fazer depois / juntar com X / não fazer) | Sobreposição (plano ou outro F39) |
|---|---|---|---|---|---|---|
| F39.1 | andrewyng/openworker | Pastas do sistema e de tarefas agendadas ficam travadas contra escrita, mesmo se o usuário tentar liberar tudo. | P0 | 2 d | fazer | — |
| F39.2 | andrewyng/openworker | Comandos que só leem arquivos rodam sem pedir permissão; comandos que apagam ou baixam coisas continuam bloqueados. | P1 | 4 d | fazer | — |
| F39.3 | andrewyng/openworker | Se a resposta for cortada por limite de tamanho, o turno avisa "truncado" em vez de fingir que terminou normal. | P1 | 1 d | fazer | — |
| F39.4 | intelligencedev/manifold | O sistema passa a medir sozinho qual política de memória funciona melhor, sem gastar cota de modelo grande. | P1 | 4 d | fazer | 34.20 |
| F39.5 | intelligencedev/manifold | Conversas longas gastam menos tokens, mas o histórico salvo no disco continua idêntico ao original. | P1 | 3 d | fazer | 25.2, 37.6 |
| F39.6 | intelligencedev/manifold | Se uma resposta for rejeitada no meio, o texto já mostrado some da tela antes de tentar de novo. | P1 | 1 d | fazer | F36 |
| F39.7 | intelligencedev/manifold | Melhorias automáticas são aceitas sozinhas só quando passam de uma nota mínima; empates vão para revisão humana. | P2 | 2 d | fazer depois | 34.18 |
| F39.8 | open-multi-agent/open-multi-agent | Quando o teste noturno falha, o aviso diz o motivo (custo alto, repetição, falta de avanço) em vez de só um número. | P0 | 3 d | fazer | — |
| F39.9 | open-multi-agent/open-multi-agent | Mudanças no código do próprio sistema passam por duas revisões separadas antes de entrar. | P1 | 3 d | fazer | 37.1 |
| F39.10 | open-multi-agent/open-multi-agent | Se o orçamento acabar e pular a revisão, aparece um aviso claro na tela em vez de acontecer escondido. | P1 | 1 d | fazer | — |
| F39.11 | open-multi-agent/open-multi-agent | Senhas que o agente salva na memória ou nos pontos de controle aparecem mascaradas no disco. | P2 | 2 d | juntar com 35.7 | 26.3 |
| F39.12 | primeintellect-ai/prime-agent | Mensagens enviadas durante a execução não se perdem: entram em fila e podem ser canceladas antes de rodar. | P1 | 2 d | fazer | 37.3 |
| F39.13 | primeintellect-ai/prime-agent | Falhas de conexão ou limite de uso param de quebrar a conversa; o sistema entende o tipo de erro e tenta de novo. | P1 | 3 d | fazer | 34.10 |
| F39.14 | primeintellect-ai/prime-agent | A tarefa principal não encerra enquanto uma subtarefa ainda trabalha; estouro de orçamento manda sinal para parar. | P1 | 4 d | fazer | 37.14 |
| F39.15 | primeintellect-ai/prime-agent | O primeiro uso de um modelo novo não trava mais esperando configuração; os limites vêm prontos de fábrica. | P2 | 3 d | fazer depois | 28.3 |
| F39.16 | memodb-io/memobase | O bot lembra preferências fixas (como idioma ou fuso horário) sem precisar achar a frase exata no histórico. | P1 | 3 d | fazer | 34.20, 32.6 |
| F39.17 | zjunlp/lightrsi | Informações antigas saem da conversa de forma inteligente, evitando respostas inventadas em sessões longas. | P1 | 4 d | fazer | 37.6 |
| F39.18 | zjunlp/lightrsi | Conteúdo arquivado volta para a conversa só quando necessário, sem recarregar tudo de uma vez. | P1 | 3 d | fazer | 35.8 |
| F39.19 | zjunlp/lightrsi | Editar o histórico antigo não faz o custo disparar, porque o cache de prompt sobrevive à edição. | P1 | 3 d | fazer | 37.7 |
| F39.20 | zjunlp/lightrsi | Se uma parte do contexto cair, o resto continua funcionando e o painel de saúde mostra exatamente o que falhou. | P2 | 2 d | fazer depois | 18.8 |
| F39.21 | headroomlabs-ai/headroom | Respostas de ferramentas muito grandes gastam menos espaço na conversa sem perder informação; o sistema busca só o pedaço que precisa quando necessário | P0 | 5 d | fazer | — |
| F39.22 | headroomlabs-ai/headroom | O resumo automático não apaga erros reais nem esconde informações importantes escondidas no meio de listas grandes | P1 | 2 d | fazer | — |
| F39.23 | headroomlabs-ai/headroom | Os números de economia mostrados nos relatórios passam a ser mais honestos, separando o que realmente economizou do que já estava pequeno | P2 | 1 d | fazer depois | 26.7 |
| F39.24 | microsoft/llmlingua | Quando o sistema encurta o texto para caber na memória, ele avisa quanto conteúdo sobreviveu; menos respostas dizendo "perdi um pedaço" depois de compactar | P1 | 2 d | fazer | 37.6 |
| F39.25 | microsoft/llmlingua | Se o encurtamento cortar demais, o sistema volta sozinho ao texto completo sem você perceber nenhuma perda | P1 | 1 d | juntar com F39.24 | 37.6 |
| F39.26 | microsoft/llmlingua | Os testes automáticos passam a medir se informações sumiram durante a busca, e não apenas se a resposta final acertou | P2 | 2 d | fazer depois | 22.6 |
| F39.27 | microsoft/llmlingua | Opção extra para encurtar bastante os textos de busca usando um modelo pequeno local, útil em conversas muito longas | P2 | 3 d | fazer depois | 22.1 |
| F39.28 | mostlygeek/llama-swap | Os testes do servidor rodam em qualquer computador sem precisar de placa de vídeo especial, e dão sempre o mesmo resultado | P1 | 2 d | fazer | — |
| F39.29 | mostlygeek/llama-swap | Modelos rodando no seu computador liberam a memória da placa de vídeo quando param e voltam sozinhos quando chamados, sem travar o programa | P1 | 3 d | fazer | 28A |
| F39.30 | mostlygeek/llama-swap | O comando de diagnóstico (`zylos doutor`) mostra se o modelo local está carregando, pronto ou com erro, sem derrubar processos demorados | P2 | 1 d | fazer depois | 17.8 |
| F39.31 | mostlygeek/llama-swap | Arquivos e itens criados pelo sistema ganham uma marca de dono para nunca serem apagados por engano | P2 | 1 d | fazer depois | 32.5 |
| F39.32 | smartcomputer-ai/agent-os | Comprovantes e registros passam a poder ser conferidos por qualquer ferramenta usando um código único (hash), sem precisar acessar o banco de dados | P1 | 3 d | fazer | 14.9, 14.10 |
| F39.33 | agentgateway/agentgateway | Ferramentas externas conectadas podem ser liberadas só para leitura, alteradas por regra ou bloqueadas, sem precisar desligar tudo | P1 | 3 d | fazer | 27A |
| F39.34 | agentgateway/agentgateway | O custo de cada execução aparece nos comprovantes e limites de uso mesmo quando você adiciona provedores novos, sem mudar o código | P1 | 2 d | fazer | 35.2 |
| F39.35 | agentgateway/agentgateway | Testes de identidade por usuário passam a usar um verificador falso interno, gerando mais confiança sem depender de serviço de fora | P2 | 1 d | fazer depois | 16.2 |
| F39.36 | agentscope-ai/agentscope | O manual principal e a documentação nunca ficam desatualizados um em relação ao outro: novidades publicadas em um lugar aparecem em todos | P2 | 0,5 d | fazer depois | 13.6 |
| F39.37 | banteg/takopi | Responder a uma tarefa antiga retoma a sessão exata do assistente externo, sem precisar dar um comando novo | P0 | 2-3 d | fazer | 27B |
| F39.38 | banteg/takopi | Duas conversas ao mesmo tempo não misturam as sessões externas; se houver conflito, aparece um erro claro em vez de uma resposta bagunçada | P1 | 1-2 d | fazer | 27B |
| F39.39 | banteg/takopi | O comando de configuração mostra exatamente de onde veio cada ajuste (conversa, canal, projeto ou geral); mudanças globais exigem permissão de administrador | P1 | 2 d | fazer | 32.8 |
| F39.40 | banteg/takopi | Ao salvar configurações de projeto ou canal, o sistema avisa na hora se houver conflito com algo que já existe, explicando qual é o problema | P2 | 1 d | fazer depois | 32.8 |
| F39.41 | deepseek-ai/deepseek-harness | Respostas longas não estouram a janela: o resultado gigante vira resumo ou memória e a conversa segue sem travar | P1 | 2 d | fazer | F39.21, 35.8 |
| F39.42 | deepseek-ai/deepseek-harness | Se o programa fechar de repente no Windows, o histórico da conversa não some nem perde pedaços inteiros | P2 | 1 d | juntar com F39.43 | 13.8 |
| F39.43 | deepseek-ai/deepseek-harness | Conversas antigas e enormes abrem rápido sem deixar o computador lento; dá para exportar e voltar nelas | P2 | 3 d | fazer | 31.1, 34.13 |
| F39.44 | ferax564/codixing | Problemas na memória do sistema são pegos nos testes internos antes de atrapalhar você | P0 | 2 d | fazer | 22.6 |
| F39.45 | ferax564/codixing | Os números de custo e uso mostrados passam a ser reais, baseados em sessões completas, e não chutes | P1 | 3 d | fazer depois | 13.7, 26.7 |
| F39.46 | ferax564/codixing | Quando o sistema disser que está mais rápido, isso terá comprovação estatística real, não só um teste isolado | P1 | 3 d | fazer depois | 26.7 |
| F39.47 | ferax564/codixing | Perguntar onde algo foi criado no código e o que quebra se mudar trará a resposta certa direto, sem depender de ferramentas externas | P2 | 4 d | juntar com 38.5 | 38.5, 38.6 |
| F39.48 | infinri/writ | Aprovações muito importantes poderão ser confirmadas pela própria máquina (como biometria ou chave), sem precisar abrir o navegador | P1 | 5–7 d | fazer | 15.1, 15.8 |
| F39.49 | infinri/writ | O sistema não se confunde nem aceita coisas vencidas se o relógio do computador for alterado para trás | P1 | 3–4 d | fazer | 15.6 |
| F39.50 | infinri/writ | O sistema sabe a diferença entre uma parada normal e uma falha, e só reinicia sozinho quando realmente precisa | P2 | 2–3 d | juntar com 18.7 | 18.7, 20.1 |
| F39.51 | infinri/writ | Ferramentas de manutenção nunca apagarão seus dados sem avisar antes, tirar uma cópia exata e garantir que dá para desfazer | P2 | 1–2 d | fazer | 31.1, 37.5 |
| F39.52 | josephschmitt/monocle | O sistema não trava esperando uma revisão no fim de uma tarefa: se não houver ninguém, ele segue em menos de 10 segundos | P0 | 2 d | fazer | 37.3 |
| F39.53 | josephschmitt/monocle | Comandos de parar ou atualizar o sistema nunca vão mexer no programa errado por engano | P1 | 2 d | fazer | 20.6 |
| F39.54 | josephschmitt/monocle | Na primeira vez que usar, o programa liga os serviços necessários sozinho; se der erro, mostra o motivo real em vez de uma mensagem confusa | P1 | 2 d | fazer | 19.1 |
| F39.55 | josephschmitt/monocle | Tirar o sistema de dentro de outro programa não apaga as suas configurações pessoais | P2 | 1 d | fazer | — |
| F39.56 | microsoft/agent-governance-toolkit | O histórico de decisões não pode ser cortado ou adulterado sem que o sistema perceba, mesmo após mudanças de chave | P1 | 2 d | fazer | 14.4, 35.1 |
| F39.57 | microsoft/agent-governance-toolkit | Comandos disfarçados com truques de texto deixam de enganar a segurança do sistema | P1 | 3 d | fazer | 34.1, F39.88 |
| F39.58 | ai-openshell/openshell | Recibos e respostas mostram provas verificáveis dos fatos citados, que podem ser conferidos por fora | P1 | 3 d | juntar com 35.1 | 35.1, 14.10 |
| F39.59 | ai-openshell/openshell | O recibo prova exatamente qual programa executou cada ação, impedindo trocas maliciosas no meio do caminho | P1 | 2 d | juntar com 35.1 | 35.1, 32.9 |
| F39.60 | ai-openshell/openshell | Outros programas no seu computador não conseguem roubar a sua sessão ao tentar entrar no sistema | P2 | 1 d | fazer | 16.2 |
| F39.64 | shvmvrshny/memex | Quando o bot busca algo na memória, ele acha o que realmente importa para você, não apenas o texto mais parecido. | P2 | 2 d | fazer | 22.3, 22.6 |
| F39.81 | mistralai/mistral-vibe | Testes de interface deixam de ser instáveis: o sistema espera a confirmação certa em vez de "dormir" por tempo fixo | P1 | 2 d | fazer | — |
| F39.82 | mistralai/mistral-vibe | Duas mudanças na mesma tela avisam o conflito antes de travar a esteira automática | P2 | 2 d | fazer depois | — |
| F39.83 | mistralai/mistral-vibe | O modo sem tela (37.20) já nasce conferido: o texto gerado é validado antes e depois do fim da rodada | P2 | 3 d | juntar com 37.20 | 37.20 |
| F39.84 | ordewell/ordewell | Menos noites pagas perdidas: erro de orquestração é pego no ensaio offline antes da rodada real | P1 | 3 d | fazer | — |
| F39.85 | ordewell/ordewell | Agentes auxiliares e de código ficam presos de verdade, com prova de que não escapam | P1 | 2 d | fazer | 32.5 |
| F39.86 | ordewell/ordewell | O ganho de ter um coordenador deixa de ser "achismo": é medido contra um agente único trabalhando seguido | P2 | 2 d | juntar com 31.9 | 31.9 |
| F39.87 | ordewell/ordewell | A pergunta "salvar o andamento ajudou?" vira gráfico com pontos ao longo da execução e conferência no final | P2 | 3 d | fazer depois | — |
| F39.88 | browser-use/terminal | Comandos disfarçados (com caminho completo ou prefixo) deixam de escapar do portão de risco | P1 | 3 d | fazer | 34.1 |
| F39.89 | browser-use/terminal | Nenhuma ação sensível passa quando o verificador está doente; o usuário vê no livro que o portão fechou | P0 | 2 d | fazer | 14.3, 32.2, 32.3 |
| F39.90 | browser-use/terminal | A documentação do "o que funciona" passa a ser conferida pela esteira automática, não só por promessa | P2 | 1 d | juntar com 13.5 | 13.5 |
| F39.91 | qwenlm/qwen-mm-plugins | Modelo que não enxerga imagem passa a receber uma descrição em texto em vez de um aviso vazio | P1 | 2 d | fazer | — |
| F39.92 | qwenlm/qwen-mm-plugins | Sessão com muitas capturas de tela não estoura o limite de memória nem o custo | P1 | 2 d | fazer | — |
| F39.93 | qwenlm/qwen-mm-plugins | O bot assiste vídeo local e descreve os momentos com a marca de tempo exata | P1 | 3 d | fazer | F17 |
| F39.94 | qwenlm/qwen-mm-plugins | Uma habilidade nova não consegue mais se dar permissões escondidas no cabeçalho | P2 | 1,5 d | fazer | 37.12 |
| F39.95 | qwenlm/qwen-mm-plugins | Para de gastar cota reenviando conteúdo que o provedor já recusou antes | P2 | 2 d | fazer depois | — |
| F39.96 | qwenlm/qwen-mm-plugins | O doutor avisa "falta tal programa para a ferramenta de vídeo" antes de a tarefa falhar | P2 | 1 d | fazer | 17.8 |
| F39.97 | qwenlm/qwen-mm-plugins | O usuário ganha confiança num servidor externo novo depois de ler um laudo automático, não no escuro | P2 | 2 d | fazer | 33 |
| F39.98 | jcodesmore/ai-website-cloner-template | Usuário pede para clonar um site próprio e o zylos baixa os arquivos, gera o código base e abre a prévia local | P1 | 5 dias | fazer | 16.4, F17 |
| F39.99 | jcodesmore/ai-website-cloner-template | Garantia de que a cópia não viola marcas de terceiros por acidente, com aviso claro de uso só em sites próprios | P1 | 3 dias | fazer | — |
| F39.100 | jcodesmore/ai-website-cloner-template | O código gerado se ajusta sozinho até ficar visualmente idêntico ao original, sem intervenção manual | P2 | 4 dias | fazer depois | — |
| F39.101 | mahanaicoach/ai-site-cloner | Você pede para copiar um site seu e o sistema pede confirmação de que o site é seu, avisa sobre as leis, gera o código básico e troca logos e fontes com direitos por espaços vazios marcados, tudo registrado no livro de evidências. | P1 | 6 dias | fazer | F39.98 |
| F39.102 | mahanaicoach/ai-site-cloner | Você recebe um relatório exato mostrando onde e o que é diferente entre o site original e a cópia (posição, texto, cor), do mais importante ao menos. | P1 | 5 dias | fazer | F39.100 |
| F39.103 | mahanaicoach/ai-site-cloner | Corrigir a cópia fica mais rápido e barato, porque o sistema guarda as imagens do site original e não precisa baixar tudo de novo. | P2 | 2 dias | fazer depois | 38.8 |
| F39.104 | temporalio/temporal | Você consegue investigar uma tarefa "estranha" que já terminou sem risco de mexer nela por acidente ou estragar o banco de dados; se der erro, o sistema avisa em vez de mentir. | P1 | 2 dias | fazer | — |
| F39.105 | temporalio/temporal | Rascunhos e pré-visualizações somem de propósito quando o sistema reinicia, e isso vem explicado de forma clara para você não perder trabalho achando que estava salvo. | P2 | 1 dia | fazer depois | 13.8 |
| F39.106 | temporalio/temporal | Se a internet falhar e o sistema tentar repetir um pedido seu, ele não faz a mesma coisa duas vezes nem mostra mensagens de erro confusas. | P1 | 2 dias | fazer | F32.4 |
| F39.107 | triggerdotdev/trigger.dev | Manuais e habilidades novas nunca entram no sistema quebrados: se algo falhar na verificação, fica "aguardando" com o motivo visível para você até ser consertado. | P2 | 3 dias | fazer depois | — |
| F39.108 | triggerdotdev/trigger.dev | Publicar a mesma coisa duas vezes não cria versões duplicadas; o sistema avisa que "nada mudou" e mantém tudo seguro e assinado. | P2 | 2 dias | juntar com F39.107 | 35.4 |
