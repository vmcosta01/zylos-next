# Ideias de 35 links para o zylos (proposta F65, 2026-12-16)

Pedido do Victor (16/12, 12:52Z). Método: cópia rasa de cada repositório na nuvem, pacote de ~300 KB com a árvore e o código principal (testes e imagens fora), enviado ao PC e lido pela GhostCLI numa conversa nova por repositório (GLM-5.3 e MiMo-V2.6-Pro), junto com o índice das ~585 linhas do plano (F13-F64). Os achados que diziam "o zylos não tem" foram conferidos no código do master (43ea450). Notas por repositório ficaram na pasta do projeto (fora do repositório).

## Veredito em uma linha
Nada aqui pede mudar a arquitetura do zylos. Saem 21 melhorias pequenas e concretas (F65, ~53 dias, nenhuma urgente), metade de robustez no Windows/PC e na entrega de mensagens, metade em navegador, celular, juízes e laço noturno.

## O que já existe no zylos (conferido no código, então NÃO entra)
- Retomada sem repetir efeito depois de queda (`zylos-agente/src/duravel.rs`, `preparar_retomada`) — era a melhor ideia do superbot.
- Catálogo único de operações para HTTP e MCP com versão (`apps/zylos-gateway/src/catalogo_operacoes.rs`, F56.8) — ideia do clara e do langbot.
- Limite de pareamento do celular por IP (`apps/zylos-gateway/src/celular/acesso.rs`) — ideia do twindesk.
- Espera pedida pelo provedor em cabeçalho `retry-after` e nos cabeçalhos de reset (`zylos-pensar/src/espera.rs`) — falta só ler o texto do erro (65.4).
- Job Object no sandbox nativo do Windows (`zylos-sandbox/src/nativo_windows.rs`) — falta nos executores comuns (65.1).
- Semáforos por ferramenta (`codigo.rs`, `programa.rs`) — falta um orçamento único da máquina (65.2).
- Seletor cego de candidatos (36.1), avaliador que não rodou reprova (63.17), agente em círculo (63.22), escrita segura em config de outros programas (57.1), gravar e repetir (61.9), relógio de cota (63.2), rodízio de chaves (56.9).
- Artigo "always-on agents" (Anthropic): as 5 peças (caixa de entrada durável, timers, memória, permissões, aprovação adiada) já têm equivalentes (43.1, 32.7, 33.x/42.13, 43.4/35.2, 35.3). Serve como lista de conferência.

## Descartados
- dao-ailab/flash-attention: kernels de GPU; llama.cpp/candle já usam; nada a construir.
- santiaoqiao/zword: outro projeto com o mesmo nome (leitor de .docx em Go). O zword que importa é o sai2fast/zword (65.20).
- Artigos NCM (2610.14162) e NDP (2307.08197): arquitetura de modelo, não de agente.
- multica, libredesk, langbot, rusty-teams, IBM ContextForge: produtos inteiros (Go/Python/TS) cujas boas ideias o zylos já tem; sobras pequenas anotadas nas notas.
- Licenças: twindesk (GPL-3.0), wigolo e libredesk (AGPL-3.0) e langbot só como ideia, sem copiar código. MIT/Apache com crédito quando houver porte.

## Proposta F65 — "Robusto no PC, entrega sem duplicar, navegador e juízes medidos"

Revisão por outro modelo (MiMo-V2.6-Pro; Opus e Fable deram tempo esgotado) e auditoria de aceite (GLM-5.3) aplicadas: 65.15 subiu para P1, gravação de tela e modo direto desceram para P3, o lint de "teste de fachada" saiu (já é a 63.16) e cada item ganhou critério de aceite automático. Itens marcados **FIM** só fecham com o Victor no fim do projeto (regra de 16/12).

| Item | O que é, em português simples | Origem | Aceite (automático, salvo FIM) | Dias | Prioridade |
|---|---|---|---|---|---|
| 65.1 | **Windows sem travar.** Comando que o bot roda vai num Job Object (some com filhos e netos ao terminar ou cancelar) e os canais de saída órfãos fecham 150 ms após o processo sair, em vez de esperar 25-60 s. Toda gravação de arquivo do zylos usa um escritor atômico que tenta de novo quando o Windows ou o antivírus trava o arquivo (erros 5, 32, 33), estendendo a 57.1 a todo o sistema | fastsh, sleepytoken, superbot | neto do processo morre em ≤2 s após cancelar; leitura da saída termina ≤500 ms após o filho sair; gravação com arquivo travado simulado conclui | 3 | P1 |
| 65.2 | **Orçamento único de processos pesados.** Um contador da máquina limita quantos builds, testes, revisores e ferramentas externas rodam juntos (padrão 3, como o Victor pediu para o PC), com fila visível no cockpit | panache (ExternalToolBudget) | 10 tarefas pesadas simultâneas nunca passam de 3; fila aparece na API do cockpit | 2 | P1 |
| 65.3 | **PC acordado enquanto o laço noturno roda.** O daemon pede ao Windows para não dormir só durante execução longa e solta ao terminar | sleepytoken (awake.rs) | teste da chamada ao sistema; **FIM**: conferir no PC real | 1 | P1 |
| 65.4 | **Hora de liberação da cota lida no texto do erro.** "try again in 2 hours", "resets 3am (fuso)", data com fuso viram espera exata para o rodízio (56.9) e o freio (63.2) quando o provedor não manda cabeçalho | sleepytoken (limits.rs) | 20 textos de erro reais: espera calculada erra ≤1 min; texto desconhecido mantém o comportamento atual | 2 | P1 |
| 65.5 | **Bateria de testes de quem pode entrar.** Sobe o gateway de verdade numa pasta temporária, só em 127.0.0.1, e confere: anônimo recebe 401, cookie forjado e Host/Origin estranhos são recusados, a configuração sobrevive a reinício | dsh-im (verify-lan-management) | todos os casos passam no CI | 3 | P1 |
| 65.6 | **Tarefa só começa com briefing completo.** Antes de abrir conversa de código ou subagente, uma checagem sem modelo exige estado inicial, estado alvo, arquivos que pode mexer e "pronto quando" escrito como verificação executável que o supervisor roda de novo no fim. Junta 47.1 e 61.1 num portão | prompt-master, unlazy | 4 briefings incompletos = 4 recusas; verificação do "pronto quando" roda no fim | 3 | P1 |
| 65.7 | **Mensagem nunca vai duas vezes.** (a) No Telegram, o último `update_id` tratado é gravado; hoje ele vive só na memória (`canais_api.rs`, `offset` começa em 0), então uma queda no meio de um lote faz o bot responder de novo ao reiniciar. (b) Reenviar só quando o erro garante que não foi entregue (429 com Retry-After); erro ambíguo confere antes. (c) Marcação de ferramenta vazada no texto é limpa antes de enviar | wacrm, dsh-im, código do zylos | reinício no meio do lote não repete resposta; 5xx não duplica; texto sai limpo | 2 | P1 |
| 65.8 | **Relatório publicado sem segredo, nem por hash.** O que vai para PR, Telegram ou tela compartilhada é refeito a partir da versão mascarada, e ids calculados do texto são recalculados depois de mascarar | nvidia/skillevaluator | gitleaks no relatório = 0 achados; id muda após mascarar | 3 | P2 |
| 65.9 | **Memória das tentativas do laço noturno.** Cada tentativa guarda o problema que ataca, o porquê, o resultado previsto e o medido; ao trocar de modelo ou de teste o laço continua dessa memória. O relatório da manhã lista primeiro o que foi palpite | artigo SIM (arXiv 2611.18856: +2,36 pontos, p=0,003), sleepytoken | retomada com modelo trocado consulta a memória antes da 1ª ação | 2 | P2 |
| 65.10 | **Juízes medidos com matriz de acerto.** Cada juiz (preso 52.5, revisão F50, candidatos F36) ganha conjunto rotulado (≥50 casos), mede acertos e erros por classe e testa limiares antes de apertar | AIHOT | matriz por classe no CI; mudar limiar exige varredura registrada | 2 | P2 |
| 65.11 | **Foto de tela sem vazamento.** Antes de mandar a captura ao modelo, apaga tudo fora da janela do programa-alvo; se não conseguir, não manda | freefall (privacy.py) | captura de teste não tem pixel fora da janela; falha de recorte = nada enviado | 3 | P2 |
| 65.12 | **Comandos instantâneos sem modelo** no controle do PC e do celular: "rolar", "voltar", "próxima aba", "digitar X" casados antes de chamar o modelo | freefall (instant.py) | 10 comandos casados em <10 ms; resto segue o fluxo normal; **FIM** para o celular | 3 | P2 |
| 65.13 | **Navegador que acha o botão mesmo quando a página muda.** Cada passo guarda todos os seletores que já funcionaram e termina por condição tipada (download criado, texto apareceu, valor no campo). Estende 61.9 | FreeComputerUse | 5 páginas de teste com seletores trocados terminam pela condição | 4 | P2 |
| 65.14 | **Pedir aprovação pelo campo, não pelo nome da ação.** Campo de cartão, senha ou botão "pagar/excluir/publicar" (português e inglês) pede confirmação mesmo que a ferramenta não diga que é arriscada. Estende 32.2 | FreeComputerUse (policy.ts) | páginas de teste disparam confirmação | 2 | P2 |
| 65.15 | **Extração de página conferida na fonte.** Valor extraído que não aparece na página vira vazio; página de desafio anti-robô vira erro "bloqueado por desafio", nunca conteúdo (sem camada para burlar desafio) | wigolo (ideia; AGPL, sem copiar código) | valor ausente vira vazio; página de desafio vira o erro | 2 | P2 |
| 65.16 | **Grafo de código não esquece função por engano.** Na atualização, símbolo só sai se o analisador provar que foi apagado; dúvida bloqueia e tenta de novo uma vez | Understand-Anything | símbolo modificado fica; apagado sai; ambíguo tenta 1 vez | 3 | P3 |
| 65.17 | **Gravação de tela vira roteiro.** O Victor grava um procedimento; o zylos transcreve no PC (whisper.cpp da 64.7), marca cliques e pausas e tira fotos, gerando um Markdown que alimenta a 47.1 | clipy (formato AREC, CC0) | áudio de teste vira roteiro com marcas; **FIM**: gravação real | 5 | P3 |
| 65.18 | **Modo de resposta direto.** Estilo opcional para chat e Telegram: ação primeiro, passos numerados, sem introdução nem despedida, com conferência automática | i-have-adhd | 5 respostas de teste sem abertura/despedida | 2 | P3 |
| 65.19 | **Skill "web moderna" para o bot que faz sites.** Busca e traz só o guia necessário (recurso atual + plano B obrigatório), com crédito CC-BY | googlechrome/modern-web-guidance | skill traz guia com plano B e crédito | 3 | P3 |
| 65.20 | **zword como servidor MCP opcional** para "o que faz este programa", sem construir descompilador (binário baixado com SHA-256 fixado) | sai2fast/zword (Apache-2.0, Rust) | MCP sobe e descreve um binário de teste | 1 | P3 |
| 65.21 | **Comparar telas por números.** Médias por zona e percentis de luz e cor entre a foto e a referência, para a 59.3 não depender de olho | threejs-cinematic-skill (measure.py) | imagem igual passa, alterada numa zona reprova | 3 | P3 |

Total: 21 itens, ~53 dias, nenhum P0. Ordem sugerida: 65.1 → 65.2 → 65.7 → 65.4 → 65.5 → 65.6 → 65.3 → 65.8 → resto.

Ficaram de fora depois da revisão: lint de teste de fachada (é a 63.16), espelhar mídia recebida (Telegram guarda os arquivos; WhatsApp pessoal fica para a fase Meta), auditoria fora da transação (o livro de evidências é SQLite próprio; conferir na implementação da 35.1).
