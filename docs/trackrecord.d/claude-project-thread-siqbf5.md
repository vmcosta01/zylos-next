### 2026-12-18 — Aceitação real no PC (rodadas 2 e 3): 69 itens passam, 8 falham com correção proposta, o resto segue 🟡

Rodada 2 = lotes 1 a 9 da lista de aceite; rodada 3a = itens novos do master `1d1a44d9`; rodada 3b = PRs abertos que mesclam limpo sobre esse master. Tudo rodou em worktrees descartáveis, sem push e sem comentar no GitHub. Cada veredito saiu de juízes independentes da GhostCLI, com um revisor de outro modelo nos casos duvidosos. As rodadas com modelo real usaram a API da NVIDIA (nuvem, plano gratuito) quando a GhostCLI ficou instável.

#### Placar por rodada

| frente | passou | não provado | falhou | não rodou | pulado | total |
|---|---|---|---|---|---|---|
| Rodada 2 | 50 | 99 | 6 | 21 | 1 | 177 |
| Rodada 3a | 13 | 36 | 2 | 0 | 27 | 78 |
| Rodada 3b | 6 | 2 | 0 | 1 | 0 | 9 |

Suíte do master `1d1a44d9`: 271 binários de teste, 6221 testes passaram e 7 falharam (o Python do Windows, a licença de skill do 51.7, `grafos_api`, `telas` e 3 binários de rag/mcp_cli cortados por tempo). Na rodada 3b, 22 dos 30 PRs abertos dão conflito com o master; o #353 mescla limpo, mas não compila.

Na rodada 2 o id 33.15 aparece em dois lotes: passou na parte sem modelo e não rodou na parte real.

#### Passaram → ✅

| rodada | id | evidência |
|---|---|---|
| R2 | 35.6 | teste `zylos_agente` (filtro `barreira`): testes da barreira entre projetos e canais passam |
| R2 | 35.7 | teste `zylos_egress` (filtro `mascara`): mascara na ida e deteccao de injecao provadas |
| R2 | F39.32 | teste `zylos_evidence_ledger`: hash canonico jcs1, cabecas e cadeia aprovados no livro |
| R2 | F39.49 | teste `zylos_approval` (filtro `relogio`): relogio recuado nao ressuscita aprovacao vencida |
| R2 | F39.57 | teste `banco_200`: banco_200 e disfarces aprovados |
| R2 | F39.85 | teste `limites_subagente`: escrita, terminal e codigo negados em todos os modos |
| R2 | F39.88 | teste `zylos_risco_comando` (filtro `disfarces`): disfarces de comando decididos sobre o comando limpo |
| R2 | 32.5 | teste `sandbox_nativo` (PowerShell): 9/9 com PATH normal; no Git Bash 8 falham porque um shim python sem .exe vem antes no PATH |
| R2 | C0 | testes da worktree: Testes painel_* do orchestrate_api cobrem ground obrigatorio e refutacao que veta; todos passam. |
| R2 | 35.4 | testes da worktree: 7 testes do zylos-assinatura (adulteracao, chave desconhecida, piso sem chave, repeticao e versao velha recusadas) e skill assinada passam. |
| R2 | F39.56 | testes da worktree: Testes de cabecas gravadas e conferidas no gateway e de livro cortado no verificador passam. |
| R2 | 32.7 | testes da worktree: Testes de acordar_em, agenda com recuo e despertar pelo relogio passam (empresa e gateway), cobrindo gravacao e reinicio. |
| R2 | 32.10 | testes da worktree: Testes de cockpit, gateway e coordenador passam, incluindo worktree, checkpoint e barra de conversas. |
| R2 | 32.11 | testes da worktree: Testes do laco, pedidos e coordenador passam; orientacao enviada durante a execucao entra no proximo passo sem parar. |
| R2 | 35.2 | testes da worktree: tests/gasto.rs (6) e gasto_aprovado passam; ferramenta paga real fica fora do criterio coberto. |
| R2 | 35.3 | testes da worktree: tests/pedidos.rs (6), cofre no gateway e caos com kill -9 passam, cobrindo os 7 tipos e o segredo. |
| R2 | 37.15 | testes da worktree: Testes de worktree (isolar, branch, quarentena, sem mudanca some) e de subagente passam. |
| R2 | F39.5 | testes da worktree: Testes de minificar (niveis, idempotencia, historico intacto) passam. |
| R2 | F39.17 + F39.18 | testes da worktree: Testes de estimador, arquivo_contexto e busca_contexto passam; a meta de -30% e do item 44.1. |
| R2 | F39.33 | testes da worktree: Testes de politica MCP (so leitura, reescrita, negacao, ambiguidade recusada) passam. |
| R2 | F39.37 | testes da worktree: Testes de retomada (4 motores, ids invalidos, normalizacao) passam. |
| R2 | F39.92 | testes da worktree: Testes de orcamento_imagem (dimensoes, base64 invalido, ambiente) passam. |
| R2 | 33.14 | testes da worktree: Testes de familias, pares, obrigatorios e rota no gateway passam contra documentos reais. |
| R2 | 33.15 | testes da worktree: Testes do executor, juiz, redator, ensaio e gateway passam cobrindo o ciclo (parte sem modelo; a parte real e do lote 8). |
| R2 | F39.9 + F39.10 | testes da worktree: Testes de ciclo, estado, marcador e revisor cobrem revisao dupla, divergencia e bloqueio. |
| R2 | 58.10 | testes da worktree: 7 testes de travas do xtask passam (duas fases, Mitiga e Corrige juntos, trava sem teste ou sem issue). |
| R2 | 34.4 | testes: portao diferencial coberto pelos testes do 33.11 |
| R2 | 41.1 | teste `zylos_mods`: 53 testes de zylos-mods ok |
| R2 | 41.2 | teste `caixa`: 16 testes da caixa wasm ok |
| R2 | 41.3 | teste `ganchos`: 14 testes de ganchos do agente ok |
| R2 | 41.4 | teste `gerente`: 9 testes do gerente ok |
| R2 | 41.6 | teste `acoes`: status_do_mod ok |
| R2 | 41.7 | testes: roda_comando_com_e_sem_prefixo ok |
| R2 | 41.8 | testes: lista_e_roda_ferramenta ok |
| R2 | 41.10 | testes: nativos_desligaveis ok |
| R2 | 48.5 | teste `zylos_prs` (filtro `triagem`): triagem ordena e resume em teste |
| R2 | 50.1 | teste `zylos_prs` (filtro `achados`): gravidade e bloqueador sem prova testados |
| R2 | 50.2 | testes: sintetizador testado no mesmo binario |
| R2 | 57.14 | teste `busca_medida`: busca_medida aprovado |
| R2 | 58.3 | teste `zylos_prs` (filtro `olhar`): bloco olhar gerado e conferido em teste |
| R2 | 58.9 | teste `zylos_prs` (filtro `achado_aberto`): achado aberto so fecha pelo revisor |
| R2 | F39.53 | testes da worktree: Testes de processo cobrem recusa de PID reservado ou inexistente, do proprio e de alheio ao sinalizar. |
| R2 | F39.104 | testes da worktree: Testes de listar e descrever do banco local de execucoes passam, cobrindo a inspecao sem execucao viva. |
| R2 | 29.C1 | testes da worktree: Testes de mobile e da CLI ligados ao item passam; a unica falha do binario e de Python, alheia. |
| R2 | 29.C3 | testes da worktree: Testes do agente e das ferramentas para aprovacao por alvo passam; a falha do binario e de Python, alheia. |
| R2 | 25.1i | exemplo de benchmark com modelo real da GhostCLI: bench_regras com modelo real: as 10 tarefas seguiram a regra do AGENTS.md do repositorio. |
| R2 | 32.3 | exemplos 12 e 13 com modelo real (NVIDIA qwen4-35b, nuvem), 18/12: Modelo real (NVIDIA qwen): banco fora da amostra barrou 20/20 falsas e aceitou 20/20 verdadeiras; ajustados 60/60 e 59/60, acima da regua. |
| R2 | 57.13 | exemplo 21_compactacao_dura com modelo real (NVIDIA qwen4-35b, nuvem), 18/12: Rodada real completa (NVIDIA qwen): pontas sem/com intercaladas por semente, 12 validas cada, 36/36 nas duas e decisao calculada. |
| R2 | F39.72 + F39.75 | gateway de teste (debug) + zylos-cli bot executar com bot de teste (NVIDIA qwen4-35b, nuvem), 18/12: Conversa real (NVIDIA qwen) no repositorio: citou definicao e as 3 chamadas com arquivo:linha certos; mapa e referencias deram a definicao, busca textual completou. |
| R2 | 56.4 | exemplo 19_dobras_turnos com modelo real (NVIDIA qwen4-35b, nuvem), 18/12: Rodada real (NVIDIA qwen, 10 tarefas por braco): ligado gastou 55,8% menos tokens de entrada e acertou 9/10 contra 1/10 do desligado; meta >=20% sem perder acerto. |
| R3a | 57.3 | testes do master 1d1a44d9: Testes da troca cobrem queda entre renomeacoes, corte no meio e volta ao anterior; todos passaram. |
| R3a | 59.7 | testes do master 1d1a44d9: Teste do mod recarregado no meio da execucao passou e cobre a regra. |
| R3a | 59.8 | testes do master 1d1a44d9: Testes da logica de Windows (pathext, npm.cmd, pastas) passaram fora do Windows. |
| R3a | 59.10 | testes do master 1d1a44d9: Teste de dois testes de tela em sequencia passou, com trava orfa e limite de espera. |
| R3a | 59.11 | testes do master 1d1a44d9: Rastro por sessao nas duas direcoes e metodo inexistente sem derrubar a sessao passaram. |
| R3a | 60.3 | gateway de teste + bot de teste (NVIDIA qwen4-35b) preenchendo uma mudanca de zylos spec num projeto de teste; depois spec validar/checklist/analisar/esclarecer; 18/12: Spec real escrita por modelo: spec analisar apontou cenarios sem tarefa como criticos (exit 2), sem alterar nada. |
| R3a | 60.4 | gateway de teste + bot de teste (NVIDIA qwen4-35b) preenchendo uma mudanca de zylos spec num projeto de teste; depois spec validar/checklist/analisar/esclarecer; 18/12: Spec real escrita por modelo: spec checklist cobrou o cenario de erro ausente nos dois requisitos (CHK001/CHK002). |
| R3a | 60.6 | testes do master 1d1a44d9: Testes da exportacao (marca, agentes conhecidos, exportar contra o gateway) passaram. |
| R3a | 60.14 | testes do master 1d1a44d9: Testes do modo sem tela (codigos fixos, resposta nao interativa, chamada da CLI) passaram. |
| R3a | 61.6 | gateway de teste (debug), bot de teste principal NVIDIA nemotron-super, economico NVIDIA qwen4-35b, teto 0,25 USD com precos de teste; 18/12: Rodada real: perto do teto (0,222 de 0,25) trocou uma vez para o economico com aviso no rastro; terminou em 0,229, dentro do teto. |
| R3a | 62.8 | testes do master 1d1a44d9: Nove testes cobrem contagem de instrucoes e alocacoes, antes/depois e piso de ruido; todos passaram. |
| R3a | 38.2a | testes do master 1d1a44d9: Teste do teto de aparelhos cobre a recusa e o codigo nao gasto; passou. |
| R3a | 38.2b | testes do master 1d1a44d9: Testes da queda do stream em ate 10 s apos revogar e da continuidade sem revogar passaram. |
| R3b | 43.11 | testes do master + PRs abertos: Teste das tres listas com a conversa da fonte passou. |
| R3b | 60.13 | testes do master + PRs abertos: Testes de arquivo inteiro valido, invalido, ausente e ilegivel passaram. |
| R3b | 60.11 | testes do master + PRs abertos: Testes de encaixes, condicao validada e explicacao passaram. |
| R3b | 50.8 | testes do master + PRs abertos: Testes de funcao ausente, atalhos e limites do relatorio passaram. |
| R3b | 50.11 | testes do master + PRs abertos: Testes de rotas por origem, negacao e precedencia passaram. |
| R3b | 50.12 | testes do master + PRs abertos: Teste de confirmacao acima de 15 pastas e demais passaram. |

#### Falharam → continuam 🟡, com correção

| rodada | id | o que falhou | correção provável |
|---|---|---|---|
| R2 | 34.8 | o teste ao vivo das CLIs para em `python3`, que no Windows é o atalho da Store; nada é gerado nem registrado | resolver o interpretador por candidatos (`python3`, `python`, `py -3`) e somar um teste determinístico com CLIs de fixture |
| R2 | 33.13 | mesmo teste ao vivo de `crates/zylos-cli-skill-gen/tests/clis.rs`: `python3` não mostra ajuda (7 de 8 passam) | pular e avisar CLI ausente ou quebrada em vez de entrar em pânico; ignorar os atalhos da Store e cair para `python`/`py -3` |
| R2 | 20.3 | `texto_unidade_systemd` dobra `$` no executável do `ExecStart`; o systemd 249 não desfaz e `systemd-analyze verify` recusa | não dobrar `$` na primeira palavra; conferir no Ubuntu se os argumentos mantêm `$$` e ajustar o teste do caminho com espaço |
| R2 | 25.1l | `bench_bugs` com modelo real: 5 de 10 corrigidos (meta 7); os 5 bugs com `_` no id nunca começam porque o nome do bot é recusado | trocar `_` por `-` no nome do bot, mantendo o id original para achar a pasta do bug |
| R2 | 34.11 | conselho real com 5 bots de 3 provedores: 4 escolheram a mesma opção com textos diferentes e viraram grupos de 1 voto; o quórum nunca se forma | agrupar pela escolha (linha de decisão curta ou passo que junte respostas equivalentes) e somar votos antes do quórum |
| R2 | 33.2 | conversa terminada depois de uma recusa de ferramenta ficou sem rastro bruto e sem revisão; uma ordem só daquele turno virou preferência durável | rodar o fim da execução (rastro + revisor) em todo término; o extrator de sinais descarta ordens do próprio turno |
| R3a | 51.7 | `envenenada_nao_instala_e_copyleft_avisa` falha: a busca da licença sobe 4 pastas e lê um `LICENSE` alheio | limitar a busca à raiz do catálogo de origem e montar o teste num catálogo isolado |
| R3a | 60.2 | com modelo real o bot adivinhou formatos e escreveu as dúvidas fora do formato; `spec esclarecer` gravou 0 respostas sem avisar | `esclarecer` e `validar` recusam linhas fora do formato em `## Dúvidas`; a regra de não adivinhar chega ao bot que edita a mudança |

#### Não provados (continuam 🟡)

- **falta modelo, agente ou servidor real**: 33.9, 27.11, 27.16, 27.26, 33.4, 34.18, F40.11, 33.10, 33.11, 44.12, 47.6 (R3a), 47.8 (R3a), 54.7 (R3a), 54.8 (R3a), 54.9 (R3a), 61.1 (R3a), 61.2 (R3a), 61.8 (R3a)
- **testes passam; falta uso ou execução real no PC**: F40.7, 54.1, 54.2, 54.3, 58.1, 58.4, 54.11, 54.12, 54.13, 54.14, 42.1, 42.2, 42.3, 42.9, 42.10, 42.11, 42.12, 42.13, 42.15, 42.16, 42.17, 33.1, 33.3, 33.5, 33.8, F40.5, F40.6, 43.4, 29.D3, 43.8 (R3a), 43.9 (R3a), 43.15 (R3a), 47.4 (R3a), 51.2 (R3a), 51.4 (R3a), 52.7 (R3a), 54.5 (R3a), 54.6 (R3a), 54.10 (R3a), 54.15 (R3a), 54.17 (R3a), 60.1 (R3a), 60.10 (R3a), 62.9 (R3a), 59.2 (R3a)
- **falta PR, CI, noite ou canal real (GitHub, Telegram)**: D.1, D.2, D.3, D.4, D.5, D.6, D.7, D.8, D.9, D.10, 57.16, 58.8, 59.1 (R3a), 59.4 (R3a), 43.6 (R3b)
- **falta ligar a peça ao resto (integração pendente)**: 34.23, 35.1, F39.58 + F39.59, F39.68, 31.1, 31.2, 31.7, 58.2, 58.5, 24.2a, 37.1, 33.7, 56.1, 57.10, 52.1 (R3a), 60.5 (R3a)
- **nenhum teste ligado ao item ou teste que não cobre o critério**: 27.27, 34.3, 34.10, 35.5, 35.8, 35.10, 37.3, F39.2, F39.29, F39.34, F39.39 + F39.40, F39.54, F39.69, F39.77 + F39.79, F39.80, F39.81, F39.28 + F39.30, 41.9, 42.6, 57.11, 58.11, 58.12, 47.1 (R3a), 47.5 (R3a), 51.3 (R3a), 59.6 (R3a)
- **medição real não feita, incompleta ou abaixo da meta**: 37.7, F40.8, 56.13, 44.1, 25.1a, 25.1d, F39.109, 29.D1, 44.5 (R3a), 44.6 (R3a), 61.7 (R3a)
- **rodada real interrompida pelo provedor (sem resposta, 502/504)**: 25.1e, 30.10, 51.1 (R3a)
- **juiz e revisor divergiram**: 32.2, F39.73, 61.10 (R3b)
- **não rodaram** (sem roteiro automático, sem janela, exigem instalar algo fora da regra, ou PR que não compila sobre o master): 19.D5, 27.13, 33.6, 33.15, 33.17, 34.6, 34.7, 34.19, 34.22, 34.24, 37.25, F39.91, F39.93 + F39.96, F39.98 + F39.99 + F39.101, F39.100 + F39.102, 41.11, 41.13, 42.5, 43.1, 57.15, 58.14, 60.9 (R3b)

Ids sem marca são da rodada 2.

#### ⏸️ Pulados por precisarem do Victor

29.D2, 22.9 (R3a), 29.D4 (R3a), 43.12 (R3a), 43.14 (R3a), 46.2 (R3a), 47.2 (R3a), 47.7 (R3a), 47.10 (R3a), 50.3 (R3a), 50.4 (R3a), 50.10 (R3a), 51.5 (R3a), 52.6 (R3a), 54.16 (R3a), 59.3 (R3a), 61.4 (R3a), 61.5 (R3a), 61.9 (R3a), 61.11 (R3a), 62.2 (R3a), 62.3 (R3a), 62.4 (R3a)

#### ⏸️ Pulados por bloqueio

27.23 (R3a), 27.24 (R3a), 52.4 (R3a), 59.5 (R3a), 62.1 (R3a)
