# Rodada de 15/12/2026: 26 links, 24 repositórios lidos pelo código

Pedido do Victor em 15/12 (24 links, mais teaql-agent-kit e VoiceOS no mesmo dia).
Método: clone raso na nuvem, um pacote por repositório (árvore + arquivos centrais, até 510 KB), e uma conversa nova na GhostCLI por repositório com o índice do plano (532 linhas de PLANO-100, master 43ea450). Leitores: GLM-5.3, MiMo-V2.6-Pro e DeepSeek-V4.1 (o GLM ficou instável, então alternei). Os achados que viraram item foram conferidos no código do zylos (grep no master 43ea450).

Fora da análise:
- RinDig/icm-architect: último commit 23/10, antes da análise de 09/12 que virou a F45. Nada mudou.
- DavidSunok/DavidSunok: é só a página de perfil de um pesquisador (world models / JEPA), sem código.

## Fichas curtas

| Repositório | O que é | Licença | Veredito | O que aproveitar |
|---|---|---|---|---|
| usemoss/moss | Busca semântica local + SDKs, apps de voz | BSD-2 (SDKs PolyForm) | garimpar | sync de pasta remota com detecção de remoção; índice marcado "velho" depois de gravar memória (P2, não entrou) |
| zifacorp/zifamem | Memória emocional para companheiros de IA (Python) | não declarada | garimpar | força da memória que decai e é reforçada pelo uso; campos de identidade só mudam com 3 evidências; perfil refeito depois de esquecer → 61.4 (força), 61.5 (mudança e resumo refeito) |
| zcag/tela | Wiki de equipe com RAG e MCP (Go) | AGPL | garimpar | comentário ancorado no trecho de texto; auditoria de cobertura de docs gerados (já coberto pela F33 trilha C) |
| lsdefine/genericagent | Agente mínimo que controla o PC (Python) | MIT | garimpar | conferir clique pela mudança na tela → 61.11; canal de intervenção (já existe 32.11) |
| wrong-nebula/sculta | Motor de modelagem 3D para agentes (Rust) | GPL-3 | garimpar pouco | raízes de caminho que falham fechado (o zylos já canonicaliza em arquivos.rs; não entrou) |
| modelscope/ultron | Memória e skills coletivas entre agentes (Python) | Apache-2 | garimpar | camadas quente/morna/fria pelo uso, fusão de memórias quase iguais → 61.4 |
| LewisOrton/tailremote | Área de trabalho remota de 0,5 MB (C/Swift) | AGPL | garimpar | acordar o PC pela rede via outro aparelho → 61.15 |
| heardlabs/heard | Voz que narra o que os agentes de código fazem (Python) | Apache-2 | garimpar | avisos em três pistas (modelo só quando vale) e agrupamento por projeto → 61.8 |
| DEEIX-AI/cpui | UI desktop em Rust desenhada na CPU | Apache-2 | garimpar | testes pela árvore de acessibilidade; capturas determinísticas → 61.12 |
| Koimsurai/Arke | Explorador de arquivos Windows (Rust) | AGPL | garimpar pouco | busca por MFT/USN já é o 34.16 |
| hindsightai/hindsight | Memória de longo prazo para agentes | MIT | garimpar | consolidação que guarda "antes X, agora Y" com contagem de provas → 61.5 |
| pingdotgg/t3code | Interface para Claude Code/Codex (TS) | MIT | garimpar | orçamento de bytes por rota no CI → 61.13; link de visitante HMAC → 61.14 |
| divinelabio/argus | OSINT com 135 módulos (Python) | MIT | descartar | perfis rápido/seguro/fundo (já há modos 37.4) |
| pierridotite/mobile-agent-testers | Testadores de IA em emuladores Android/iOS | MIT | garimpar forte | gravar a tarefa e repetir sem modelo pelo nome do elemento → 61.9; robô explorador sem modelo → 61.10; checagem de acessibilidade e daltonismo → 61.12 |
| zhojyu/nedo | Simulação de tecido na GPU | Apache-2 | descartar | domínio sem relação |
| KrishSingaria/graphzero | Grafos em disco por mmap (C++) | MIT | descartar | domínio sem relação |
| GrafeoDB/grafeo | Banco de grafos embutido (Rust) | Apache-2 | garimpar pouco | "resultado desconhecido" já é o 32.4; limites de memória por consulta (não entrou) |
| microsoft/RPG-ZeroRepo | Grafo de planejamento de repositório | MIT | garimpar | servidor MCP com modo degradado que explica → 61.16; mapa requisito→código já coberto pela F60 |
| Doriandarko/make-it-heavy | 4 agentes em paralelo + síntese | licença própria (MIT com cláusula de atribuição para uso comercial grande) | descartar | já coberto pela F31 e 34.11 |
| agentjido/jido | Agentes duráveis em Elixir | Apache-2 | garimpar | resultado guardado até confirmação de leitura → 61.3 |
| Kocoro-lab/Shannon | Plataforma multiagente (Go/Rust/Python) | MIT | garimpar | trocar para modelo mais barato perto do teto de gasto → 61.6; ritmo por provedor → 61.7 |
| master-co/css | Framework CSS com motor em Rust | MIT | descartar | domínio sem relação |
| teaql/teaql-agent-kit | Kit de contexto para agentes de código (TS) | MIT na raiz, Apache-2.0 no pacote | garimpar forte | guarda de conclusão (editou → testa antes de encerrar) → 61.1; detector de "promete e não faz" → 61.2 |
| AjayRajan05/VoiceOS | Assistente de voz que orquestra agentes (Python) | MIT | garimpar pouco | política de mensagem durante execução já é o 32.11; snapshot antes de rodar sozinho já é o 37.5 |

## Conferido no zylos (master 43ea450)

- Já existe e ficou de fora: orientação durante a execução (32.11, `zylos-agente/src/lib.rs`), `resultado_desconhecido` (32.4), detecção de contradição com decaimento de 30 dias (`zylos-memory-system/src/contradiction.rs`), rastro com falha virando teste (34.2), gancho `FimTurno` que pode mandar continuar (`zylos-ganchos/src/config.rs`), caminhos canonicalizados nas ferramentas de arquivo.
- Não existe: regra pronta "editou → testa antes de encerrar", detector de promessa sem ação, troca de modelo por pressão de gasto, ritmo por RPM/TPM de provedor, conferência de clique por diferença de pixels, Wake-on-LAN, orçamento de bytes por rota, link de visitante, força/camadas de memória por uso, histórico "antes/agora" nos fatos, repetição de tarefa de tela sem modelo.

## Proposta: F61 "Terminar direito e lembrar melhor" (16 itens, ~56 dias, sem P0)

Revisão do Opus 5.5 aplicada (61.1 vira regra do 37.8/38.9, 61.2 entra no pacote 56.16, 61.3 estreitado frente ao 46.6, "3 provas" já é o 52.1). Auditoria do Fable 5.2 aplicada (painel da memória sem base nas fichas foi retirado; licenças corrigidas; caminhos do PC fora).

| Item | O que muda para o Victor | Origem | Dias | Prioridade |
|---|---|---|---|---|
| 61.1 | Regra no 37.8/38.9: se o bot mexeu em arquivos, a condição de término inclui build e testes passando (até 3 rodadas; nova edição invalida a conferência). Usa o gancho `FimTurno` que já existe. | teaql | 3 | P1 |
| 61.2 | "Promete e não faz", no pacote 56.16: 3 respostas seguidas dizendo "vou fazer" sem usar ferramenta disparam uma recuperação (refaz a visão mantendo as instruções do Victor). | teaql | 2 | P1 |
| 61.3 | Resposta "não lida" em todos os canais: o resultado final fica marcado até o Victor abrir no cockpit, celular ou Telegram, e o canal que ficou offline recebe de novo (o 46.6 só cobre o desktop reiniciado). | jido | 2 | P2 |
| 61.4 | Memória com força: cada lembrança ganha força que cai com o tempo e sobe quando é usada ou repetida; quase iguais se fundem; as frias são arquivadas. Soma ao ciclo de vida do 52.1. | zifamem, ultron | 4 | P1 |
| 61.5 | Memória que guarda a mudança: quando um fato novo contradiz um antigo, fica "antes X, agora Y" com quantas provas cada um tem, e o resumo é refeito ao apagar algo. Liga o `contradiction.rs` que já existe ao 56.3. | hindsight, zifamem | 4 | P1 |
| 61.6 | Perto do teto de gasto, trocar sozinho para um modelo mais barato, avisando no rastro (em vez de parar). Estende 35.2 e 32.16. | Shannon | 4 | P1 |
| 61.7 | Ritmo por provedor: limite de pedidos e tokens por minuto declarado por provedor, com espera calculada; junta com o rodízio de chaves 56.9. | Shannon | 3 | P2 |
| 61.8 | Avisos que não incomodam: evento simples vira aviso pronto sem modelo, só o importante passa por um modelo barato; eventos de vários bots do mesmo projeto viram um aviso só. | heard | 4 | P1 |
| 61.9 | Gravar e repetir: tarefa de celular ou navegador resolvida uma vez vira roteiro repetível sem modelo, pelo nome do elemento; se falhar, diz o motivo sem expor o conteúdo da tela. Estende 53.15 e 34.24. | mobile-agent-testers | 8 | P1 |
| 61.10 | Robô explorador sem modelo: percorre o app, evita botões perigosos (apagar, pagar, sair) e chama o modelo só onde travou. | mobile-agent-testers | 6 | P2 |
| 61.11 | Conferir clique pela mudança na tela (captura antes e depois): sinal barato de que o clique funcionou, no PC e no celular. | genericagent | 2 | P1 |
| 61.12 | Teste de acessibilidade do cockpit: botões sem nome, alvos pequenos e simulação de daltonismo nas capturas do 59.3. | mobile-agent-testers, cpui | 3 | P2 |
| 61.13 | Orçamento de bytes por rota no CI: o PR que fizer o fluxo de eventos ou a API mandar bytes demais é reprovado. Estende 59.2. | t3code | 3 | P2 |
| 61.14 | Link de visitante: mostrar uma execução a alguém sem conta, só leitura, que expira e pode ser revogado. | t3code | 4 | P2 |
| 61.15 | Acordar o PC pela rede (Wake-on-LAN) pelo celular, via outro aparelho ligado na mesma casa, para os runners e o acesso remoto. | tailremote | 3 | P2 |
| 61.16 | Servidor MCP que sobe mesmo sem um recurso e responde "indisponível, faça X" em vez de derrubar a conexão. | RPG-ZeroRepo | 1 | P2 |

Ordem sugerida: 61.1 → 61.2 → 61.11 → 61.4/61.5 → 61.6 → 61.8 → 61.9 → resto.

Licenças: tela, tailremote e Arke são AGPL e sculta é GPL: só ideias, nenhum código copiado. make-it-heavy tem licença própria com cláusula de atribuição. zifamem não declara licença: só ideias, nenhum código.
