# zylos-agente

O laço do agente do zylos: pensar, usar ferramenta, observar e repetir, com limites de passos, tempo e custo, aprovação humana e cancelamento.

O laço do agente: pensar → usar ferramenta → observar → repetir.

## O que tem dentro

- `ablacao`: F40.11: ablações do harness.
- `achar_na_tela`
- `afiar`: Módulo de afiação do plano: árvore de decisões, rodadas de perguntas, plano autocontido e pedidos aos modelos.
- `agui`: Eventos do agente no formato do protocolo AG-UI (o que CopilotKit e afins entendem).
- `agui_oficial`: O fluxo do zylos do jeito que um cliente AG-UI 1.0 espera (F78.5).
- `ajudantes`: `modelo.perguntar`: uma pergunta de uma volta só a um modelo ajudante que o bot liberou em `[modelos] ajudantes` (por exemplo, um modelo barato da GhostCLI).
- `alvo_aprovado`: A aprovação vale para o alvo que a pessoa viu (CÓRTEX C2): ao pedir aprovação de uma escrita, guarda a impressão (SHA-256) do conteúdo atual dos arquivos que ela vai gravar; se algum mudar antes da aprovação ser aplicada, a chamada é recusada.
- `analise_spec`: F60.3: conferência de consistência entre spec, tarefas e regras do projeto.
- `arquivo_contexto`: Arquivo do contexto compactado (F39.18): o texto inteiro que sai da conversa fica guardado na execução, e o modelo pede de volta uma faixa ou busca com contexto.recuperar_faixa, com limite por turno.
- `arriscada`: F40.7: declaração obrigatória de risco nas chamadas sensíveis.
- `assinaturas`: F40.1: assinaturas de falha no laço.
- `avaliacao`: Avaliação de respostas (fase F5): datasets, critérios e notas.
- `barreira_memoria`: Barreira de vazamento de memória entre projetos e canais (F35.6).
- `briefing`: F65.6: a tarefa só começa com briefing completo (junta a entrevista de tarefa da 47.1 e o portão de pedido da 61.1 num só lugar, sem modelo).
- `busca_contexto`: `contexto.buscar` (44.1): busca em tudo o que as ferramentas devolveram nesta execução, inclusive o que já saiu da conversa: o original guardado no depósito do CCR (`<<ccr:CHAVE>>`) e os textos podados pela compactação (F39.18).
- `cache_pedidos`: Cache de respostas em pedidos repetidos, dentro do zylos (não é o cache de prompt do provedor).
- `cache_prefixo`: Prefixo do cache de prompt (F39.19): quantas mensagens do começo continuam iguais às da chamada anterior, onde foi a primeira edição, a taxa de acerto do cache e a conta de quando vale reescrever o histórico (custo de perder o cache contra a economia nos próximos turnos).
- `camadas`: F60.8: instruções em camadas.
- `capturas`: Capturas das execuções (F25.1m), para o visor quadro a quadro estilo rerun.
- `catalogo_memoria`: Catálogo da memória no início da execução e taxa de reuso (F40.10).
- `catraca`: Catraca de asserções (CÓRTEX C1): impede fechar uma tarefa enfraquecendo a suíte de testes.
- `ccr`: CCR — "comprime no fio, recupera sem perda".
- `cerebro`: O "cérebro": quem responde a cada volta.
- `cerebro_agente`: Agente externo como cérebro (F27 27.13 e 27.26): o bot pensa por um agente de código que a pessoa já tem (Claude Code ou Codex logados na assinatura, ou qualquer agente ACP), sem chave de API.
- `checklist_requisito`: F60.4: checklist do texto do requisito.
- `circuito`: Disjuntor (circuit breaker) para chamadas aos verificadores.
- `circulo`: 63.22 — Agente andando em círculo.
- `citacao_literal`: F45.6: citação literal conferida contra a fonte guardada.
- `classificador_injecao`: F65.10: segunda checagem de injeção, por modelo, no conteúdo que vem de fora.
- `cliente`: O cliente AG-UI como parte da execução (F25.1j, CopilotKit): ferramentas que o cliente executa e o estado compartilhado nos dois sentidos.
- `comando_rapido`: Comandos instantâneos sem modelo (F65.12).
- `compactacao_reversivel`: F71.7: compactação que se pode desfazer e medir.
- `conclusao`: F40.13: métrica de primeira classe de **falsa conclusão**, o agente dizer que terminou sem ter verificado.
- `condicao`: Avaliador da condição de término do objetivo (F37.8 `/objetivo`).
- `conferencia`: 68.15: as três conferências de conteúdo antes de entregar a resposta, todas feitas por código, sem outro modelo
- `conselheiro`: `conselheiro` (F37.9): o modelo que executa é barato e consulta um modelo mais forte só nos momentos difíceis — quando o próprio modelo pede pela ferramenta `conselheiro.perguntar`, ou automaticamente quando o laço do agente chama `Conselheiro::aconselhar` depois de falhas de ferramenta seguidas e põe a resposta como nota para o modelo.
- `contaminacoes`: Contaminações no recibo da execução (F58.2, ideia dos recibos do google/anneal).
- `contexto`: `/contexto` e `/compactar` (F37.6): quanto da janela cada parte ocupa, compactação pedida (com foco) e compactação ociosa.
- `contrato`: Contrato de etapa (F45.1, base da F45.2 e F45.8).
- `coordenacao`: Coordenação de agentes no mesmo repositório (F34.3, ideia do jcode e do DeskcommCRM).
- `coorte`: Item 70.1: coorte com identidade.
- `cuidadoso`: F29 D3: modo cuidadoso do celular (`[mobile] modo = "cuidadoso"`).
- `decisao_forma`: Decisão reconhecida pela forma, não por palavras (F57.10).
- `decisor_ponte`: Ponte entre o decisor e o cérebro do agente.
- `degradacao`: F39.20: se uma parte do "cérebro" do bot falhar, só ela degrada: a conversa segue sem ela, e a saúde do gateway e o `zylos-cli doutor` mostram qual parte caiu.
- `diario_recusas`: F39.95: diário de recusas do provedor.
- `dobras`: Turnos dobráveis e grafo de trabalho (F56.4, ideia do XMU Self-Context): o próprio modelo dobra resultados antigos numa linha e desdobra sem perda, e anota objetivo, achados, hipóteses e pendências num grafo pequeno que atravessa a compactação.
- `documentos_lidos`: 68.15: antes de entregar a resposta, o código confere quais partes de um documento grande ficaram sem leitura, pelo rastro que `documentos.*` deixa em cada passo.
- `duravel`: Execuções que sobrevivem a reinício (fase F4 de `docs/PLANO.md`).
- `economia`: Economia de tokens (F25.2): o que vai para o modelo a cada volta.
- `economia_ferramentas`: Economia por ferramenta e subagente (44.7).
- `efeitos`: Ações externas idempotentes (F32.4).
- `entrega`: F38.9: entrega declarada no início; a tarefa só termina quando ela existe.
- `envelope_final`: F71 — envelope final do subagente: o pai lê o último objeto JSON com `content`/`ready` e só conclui quando `ready` é verdadeiro.
- `esbocos`: Esboço no código barra o "terminei" (CÓRTEX C6).
- `esclarecer`: F60.2: perguntar antes de adivinhar, com limite.
- `especificacao`: F56.7: especificação com mudanças revisáveis, aprovadas antes do código e conferidas depois.
- `estado_compacto`: Estado de 2 KB depois da compactação, sem modelo (F44.5, detalha o C10).
- `estagios_plano`: Revisão de plano grande em estágios (F50.6).
- `estimador`: Estimador de relevância (F39.17): decide quais resultados antigos de ferramenta saem do contexto primeiro (recência, citação posterior, turno ativo, erro, releitura).
- `experiencia`: Memória experiencial (F40.4), separada da memória de trabalho.
- `f52_armazem`: F52.1/F52.7 ao vivo: o `Aprendizado` da F52 guardado por bot em `<pasta>/<bot>-<hash>.json` (nome limpo mais 8 hex do SHA-256, para não colidir nem sair da pasta).
- `f52_detectores`: F52.2: detectores sem modelo.
- `f52_estagnacao`: F52.4 (parte pura): estagnação e envelope de passos.
- `f52_fatos`: F52.1: fatos do projeto aprendidos, com ciclo de vida.
- `f52_juiz`: F52.5: juiz de "preso".
- `f52_poda`: F52.3: poda de ferramentas por uso real entre execuções de um bot.
- `f52_sombra`: F52.6: modo sombra da F52.
- `fato_sem_fonte`: 68.15: em pergunta de fato, dado específico que não veio de fonte nenhuma volta ao modelo uma vez, para buscar ou dizer que não sabe (arXiv 2509.06861: pensar mais não resolve, o ganho vem de abster-se).
- `ferramentas_texto`: Ferramentas por texto, para modelos sem chamada de ferramentas nativa (muitos modelos locais pequenos).
- `fila`: Fila de orientações (F39.12): a mensagem que a pessoa manda com a execução rodando nunca se perde.
- `forma`: F44.4 — Resumo de forma para JSON e log grandes: em vez de só cabeça e cauda, a visão compacta do CCR ganha contagens por molde (ou por chave), as linhas (objetos) raras e os extremos.
- `formato`: F37.10 — resposta em formato garantido.
- `ganchos`: Ganchos do laço do agente (F37.3): regras do dono que rodam sozinhas antes e depois das ações do agente e podem bloquear, reescrever argumentos ou resultado, acrescentar contexto ou manter o agente trabalhando.
- `gasto_aprovado`: Gasto aprovado e contabilizado em código (F35.2, ideia do `spend-consent.ts` do rerun-build).
- `governanca`: Governança no laço: toda chamada de ferramenta passa por aqui antes de rodar.
- `hibernacao`: Hibernação de sessões ociosas para controle de RAM.
- `humano`: Humano assumiu (F56.16, ideia do ego-lite): quando a pessoa assume a tela (navegador ou desktop) que um bot usa, o laço do agente para na hora em vez de clicar por cima dela.
- `imagens_pedido`: Só as últimas imagens vão ao modelo (CÓRTEX C5).
- `instantaneos`: Instantâneos do espaço de trabalho por passo (F25.1d).
- `instrucoes`: F37.2: instruções de projeto em arquivo, como o `CLAUDE.md` do Claude Code.
- `itens_pedido`: 68.15: confere por código se a resposta tratou de todas as partes do pedido (arXiv 2512.20662).
- `juiz`: F40.7: juiz por spawn.
- `juiz_imutavel`: 63.8 — Juiz imutável nas entregas de agente.
- `julgamento`: F70: explicar uma execução com prova.
- `legendas`
- `leitor_offline`: Leitor offline de execuções gravadas pelo duravel.
- `leituras`: Registro de leituras de uma execução de agente (CÓRTEX C4).
- `lembranca`: Lembrança empurrada depois da compactação (F44.6).
- `limites_ambiente`: F40.12: os limites do ambiente descritos ao agente e as fragilidades que ele relata.
- `lote_modelo`: F71 — Lote de chamadas ao modelo com limite de concorrência, ordem mantida, repetição só do que vale repetir e contagem de tokens.
- `mascara_provedor`: Filtro de dados sensíveis antes do provedor (F35.7).
- `material_delegado`: F71 — delega material grande por metadados: o conteúdo fica num arquivo da filha e o pedido leva só tamanho, tipo e fatiamento.
- `minerador`: Minerador de skills (F25.1e): acha nos rastros reais sequências de ferramentas que se repetem em execuções diferentes e sugere cada uma como skill, com um `SKILL.md` pronto para revisar.
- `minificar`: Minificação determinística por níveis (F39.5), aplicada só na cópia das mensagens que vai ao provedor: o histórico guardado nunca muda e argumentos de chamadas ficam intactos.
- `modelo_economico`: F61.6: perto do teto de gasto, o agente troca sozinho para um modelo mais barato.
- `modo_direto`: F65.18: modo de resposta direto (ação primeiro, passos numerados, sem abertura nem despedida), com conferência automática.
- `modos`: O que cada modo de permissão (37.4) faz com uma chamada de ferramenta: rodar, perguntar à pessoa ou negar sem perguntar.
- `nao_duravel`: Um valor que só vive na memória do processo: não sobrevive a um reinício.
- `objetivo`: Juiz de objetivo por evidência (F32.3).
- `observacoes`: Observações antigas em cabeça + cauda (F40.4).
- `origem_escolha`
- `origens`: F89.5: a resposta que diz de onde veio.
- `otimizador`: Otimizador de prompt (F25.1e, o "smithtune" do zylos): dado um dataset e os critérios dele, gera variações da `ALMA.md` de um bot, avalia cada uma e propõe a melhor, com a diferença explicada.
- `paciencia`: Espera pelo provedor (34.10): quando ele está fora do ar ou sem cota, a execução não morre; fica parada, sem gastar o próprio tempo, e continua quando ele volta.
- `pacote_git`: Entrega de código por `git bundle` verificado (F46.8).
- `pacote_papel`: Pacote de contexto por papel: cada peça entra com o limite do seu papel e o que ficou de fora é listado, nunca some em silêncio.
- `pedidos`: Catálogo tipado de pedidos ao humano (F35.3, ideia do `hitl.ts` do rerun-build).
- `permissao`: Decisão de permissão num lugar só: a política, o veredito da governança, os ganchos e o raio de explosão do comando dizem a mesma coisa, e `juntar` decide quem vence.
- `pesquisa`: Pesquisa profunda (F25.1d): a conferência das citações do relatório final.
- `piso_caminhos`: Piso fixo de caminhos protegidos.
- `plano_tarefa`: Plano escrito de uma tarefa de programação, conferido por um modelo diferente do que age.
- `porte`: F38.10: acima de um tamanho, resumo simples aprovado pela pessoa antes de qualquer código.
- `pre_parada`: F40.3: verificação antes de encerrar.
- `previsao`: Previsão de duração a partir de execuções parecidas já terminadas.
- `programa`: Code mode no laço (F30.3, 30.4)
- `programa_sob_demanda`: Code mode sob demanda (F30, decisão do dono em 2026-12-08).
- `prompt_juiz`: F71 — Pedido ao juiz: três blocos, escala no tipo e passos gerados antes da nota.
- `rastro`: Rastro de uma execução em spans (fase F5 de `docs/PLANO.md`).
- `rastro_pedidos`: Rastro sem perda dos pedidos ao modelo (F56.13).
- `recibos`: Recibos de execução de ferramenta (F35.1, ideia dos recibos HMAC do ZeroClaw).
- `recompensa`: Memória de recompensa do roteador de modelos (F32.16).
- `recuperacao`: F71 — Envelope de recuperação: pedido, próximo passo, erros, pendências e memórias.
- `reforcos`: F56.16: reforços do laço (ideias de OpenMonoAgent, OpenCursor e itsaplan; só ideias, nenhum código copiado).
- `regras`: Regras do repositório (F25.1i): o agente de código lê o `AGENTS.md` e o `CLAUDE.md` do espaço de trabalho, como o Codex, o Claude Code e o ecc fazem.
- `regras_versao`: F60.7: regras do projeto com versão.
- `resumo_extrativo`: 63.23 — Resumo de execução sem modelo.
- `retencao`: Política de retenção de resultado por ferramenta (T16 / F39.41).
- `retomada_fixa`: Configuração fixada na primeira volta: depois de uma queda, nada de aprovação antiga nem troca de modelo.
- `revisor`: Revisor automático de aprovações (F32.2, modo "inteligente").
- `rota_fluxo`: Roteador de fluxos (F50.11): decide se o pedido do Victor começa pela ideia, pelo rascunho, pela revisão ou pela execução.
- `roteador`: Roteador de modelos (F25.1k): escolhe, a cada volta, qual dos modelos do bot responde, por ordem, custo, latência ou tamanho da tarefa, e pula quem acabou de cair.
- `sessao_longa`: Protocolo de sessão longa (F34.19), do artigo da Anthropic "Effective harnesses for long-running agents".
- `skills_uso`: Taxa de sucesso de cada versão de cada skill (F40.9).
- `subagentes`: Subagentes (fase F6)
- `supervisao`: O modo sem supervisão: o bot trabalha sem perguntar, e só os passos graves que a pessoa não liberou (`SecaoAprovacao::liberados`) ainda pedem o sim.
- `tarefas_spec`: F60.1: plano em tarefas a partir da spec aprovada, e retomada.
- `tipos`: Estado de uma execução, limites, passos, gasto e eventos.
- `trajetorias`: Trajetórias para ajuste fino (F25.1n), na linha do smithtune (langchain-ai/smithtune): as execuções que deram certo viram exemplos de treino no formato de chat com ferramentas da OpenAI (`{"messages": [...], "tools": [...]}`, uma linha por exemplo), que Fireworks, Together, OpenAI e o `trl` leem.
- `trava_teste`: Trava de teste (F51.1): depois que um teste falhou nesta execução, mudar um arquivo de teste pede aprovação da pessoa ("o teste estava errado ou o código?").
- `trechos`: Blocos de uma saída grande e os que mais casam com uma consulta (44.2; base do 44.1).
- `valores_secretos`: O que foi digitado em campo de senha, cartão ou código não fica na execução gravada (F78.7).
- `verificador`: F40.5: verificador leve antes de o coordenador de projeto (F31) encerrar.
- `worktree`: Subagente isolado (F37.15 parte 2) com quarentena (F58.4).

## Testar

```sh
cargo test -p zylos-agente
```

## Documentos

- [Runbook: janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens (zylos)](../../runbooks/rb-zylos-contexto.md)
- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](../../runbooks/rb-zylos-avaliacao-juizes.md)
- [Runbook: projetos com coordenador (zylos)](../../runbooks/rb-zylos-projetos.md)
- [RB-zylos-governanca-agente: Governança no Laço do Agente (F14)](../../runbooks/rb-zylos-governanca-agente.md)
