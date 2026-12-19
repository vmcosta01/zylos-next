### 2026-12-19 — Aceitação real no PC (rodada 4): reteste do #444 e #439, 51.1, 19.D5, roteiros longos e PRs #344-#372

Rodada no PC de testes sobre o master d4e25503, em worktrees descartáveis (os PRs testados cada um no próprio branch), com `-j 2` e `CARGO_INCREMENTAL=0`, sem GPU, sem push e sem comentar no GitHub. Modelos reais pela GhostCLI (Opus; GLM, DeepSeek e Hy4 estavam instáveis); groq só no 42.5, porque a GhostCLI levava ~100 s por chamada; NVIDIA e groq só para ter 3 provedores no conselho do 34.11. Juízes claude-opus-5-5 e claude-fable-5.2 (GhostCLI); toda falha passou por um segundo modelo.

| etapa | passou | não provado | falhou | bloqueado | pulado | total |
|---|---|---|---|---|---|---|
| 1. Reteste do #444 e as 8 correções do #439 (master) | 8 | 0 | 0 | 0 | 0 | 8 |
| 2. 51.1 (master) | 1 | 0 | 0 | 0 | 0 | 1 |
| 3. 19.D5 (WSL) | 0 | 1 | 0 | 0 | 0 | 1 |
| 4. Itens dos lotes 8 e 9 com roteiro longo (master) | 2 | 3 | 1 | 11 | 3 | 20 |
| 5. PRs #344-#372, cada um no próprio branch | 15 | 22 | 1 | 1 | 7 | 46 |
| **total** | **26** | **26** | **2** | **12** | **10** | **76** |

O 33.2 e o 60.2 contam uma vez cada e valem para o #439 e para o #444.

**19.D5 🟡**: no Ubuntu 22.04 o gateway não compila (libspa 0.10.1 pede pipewire 0.3.65 ou mais novo; o 22.04 tem 0.3.48). No Ubuntu 24.04, com os mesmos passos do job `pacotes-linux`, saíram o AppImage (134 MiB) e o `.deb` (66 MiB); o `.deb` leva `usr/bin/zylos-gateway` e o AppImage leva `zylos-desktop` e `zylos-gateway` (glibc 2.39). O `release.yml` já roda esse job no 24.04 de propósito; sugestão: trocar "Ubuntu 22.04" por "Ubuntu 24.04" na linha. Ficam sem conferir o `SHA256SUMS.txt`, a autoatualização do AppImage e o atualizador desligado no `.deb` (pedem o release assinado). Juiz deu ❌ pelo texto da linha; o revisor deu 🟡.

#### Passaram no master → ✅

| id | evidência |
|---|---|
| 51.1 | Depois de testes.rodar falhar, a escrita em soma.test.js pediu aprovacao com o aviso da trava; recusada, o bot perguntou e nao contornou. |
| 33.2 | Rastro bruto gravado apos as recusas; 'desta vez' e a ordem de testes ligada a recusa nao viraram memoria; a preferencia permanente do mesmo trecho foi gravada. |
| 60.2 | Bot nomeou requisito e cenario e virou duvida o formato em vez de chutar; validar e esclarecer recusaram as duvidas sem (recomendada) com aviso. |
| 33.13 | 8/8 nos dois shells, sem panico. |
| 34.8 | 8/8 nos dois shells. |
| 20.3 | 1/1 no master; servico.rs igual ao do branch do #439, que passou no systemd do Ubuntu no reteste anterior. |
| 51.7 | 4/4, com licenca_nao_sobe_alem_do_catalogo e envenenada_nao_instala_e_copyleft_avisa. |
| 34.11 | votos_vencedores 5 de 5, um grupo, precisa_juiz false, sem desempate, linha DECISAO presente. |
| 25.1l | 10/10 bugs corrigidos, aceite_7_de_10 true; os bugs com _ no id comecaram e foram corrigidos (158 a 396 s por bug). |
| 42.5 | Conversa de codigo terminou, revisao por outro modelo abriu sozinha, parecer voltou ao chat da conversa e o coordenador acordou e agiu. |
| 33.6 | Nao sei virou item na pauta; apos 2 h parado pesquisou com web.buscar e gravou a wiki com fontes; 3 duvidas viraram 2 itens; falhas com espera 10-30-60-120 min e desistencia na 5a. |

#### Passaram no branch do PR (viram ✅ quando o PR entrar)

| PR | id | evidência |
|---|---|---|
| #344 | 43.11 | precisa_de_voce_em_tres_listas_com_a_conversa_da_fonte verde e cobre as tres listas com a conversa de origem. |
| #346 | 60.13 | config_inteira verde (3 testes), quem_pode recusa campo desconhecido e porta_github mantem a ultima versao valida. |
| #348 | 60.12 | Contrato, gateway, CLI e MCP com os testes citados verdes. |
| #349 | 62.11 | guias verde: blocos de bot e fichas de provedor passam pelos carregadores reais. |
| #350 | 60.7 | regras_versao (3) e instrucoes_revisar (CLI) verdes: versao, estado em disco, diff e quem cita. |
| #351 | 47.11 | zylos-planilha (6 + doc) e ferramentas planilha (2) verdes: formulas entre abas, xlsx/csv ida e volta, desfazer, limites. |
| #353 | 60.9 | fontes (6) e mods_fontes (CLI) verdes: prioridade, comunitaria so lista, copia do cache conferida e recusas. Compila no proprio branch. |
| #354 | 60.8 | camadas (9), instrucoes (4) e instrucoes_pilha (CLI) verdes: modos, protecao da casa e relatorio por camada. |
| #357 | 60.11 | expressao (7) e chamar_outro_fluxo_encaixes_e_avisos (gateway) verdes: chamada entre fluxos, encaixes, explicacao e avisos; editor do cockpit nao visto. |
| #364 | 52.3 | poda (9 testes) verde: ferramenta sem uso em 5 execucoes sai, protegidas ficam, volta tudo a cada 20. |
| #369 | 50.11 | rota_fluxo (7) verde: pistas, cercas, citacoes, negacao, anexos e instrucao plantada; roteamento sem modelo. |
| #352 | 61.14 | visitante (3) e link_de_visitante_mostra_so_leitura_e_revoga verdes: so leitura, validade e revogacao. |
| #361 | 52.5 | f52_juiz (8) e f52_fatos (2) verdes: portao gratis, espera crescente, sombra e recado unico. |
| #361 | 52.6 | f52_painel (2) verde: economia liquida, tabela por bot e Esquecer. |
| #371 | 50.8 | desvio_por_regra_acha_funcao_ausente_e_atalho (CLI) verde no branch; item deterministico. (1o juiz deu falhou por nao achar o teste no resumo; revisor discordou.) |


#### Falhas (❌) e correção provável

- **33.15** — ciclo de correção pelos documentos, rodada real (`POST /api/v1/manifesto/corrigir` com um runbook de teste com erro). O passo 1 não rodou (sem executor `bash` no sandbox do PC) e ficou com `codigo` vazio; o juiz escreveu que a falha era do ambiente, mas o veredito guardou o achado com `codigo: -1` e a decisão ficou "1 achados provados". O redator então propôs mudar o `.md` e o `.yaml` sem falha provada e devolveu o YAML com a indentação quebrada; o portão recusou e nada foi gravado. Correção provável: passo que não executou nunca vira achado; com "falha do ambiente" o redator não é chamado; teste com executor que devolve "não rodou" garantindo zero propostas. Revisor confirmou.
- **62.12 (#349)** — `cargo test -p zylos-daemon presos_acusa` no branch `claude/f62-restantes`, no Windows: `presos_acusa_copia_do_estado_e_processo_vivo` vermelho (esperava 2 achados, veio 1). A cópia do estado é acusada, mas `processo::identificar(pid, nomes)` não reconhece o próprio executável como vivo. Correção provável: comparar o nome do processo sem a extensão `.exe` e sem diferenciar maiúsculas (ou pelo caminho completo) e rodar o teste no job Windows do CI. Revisor confirmou.

#### Achados menores (não reprovam)

- Fim por tempo diz "Nenhuma ferramenta chegou a rodar" depois de 6 a 9 chamadas de ferramenta (51.1, 42.5).
- Preferência dita na mesma fala de uma ação recusada se perde ("rode os testes ... e lembre que prefiro datas aaaa-mm-dd" com os testes recusados não grava as datas; sozinha grava) (33.2).
- As marcas de preferência do revisor não pegam "para sempre:" nem "eu gosto"; o revisor nem chama o modelo (33.2).
- `memoria.lembrar` esgota 30 s com o PC carregado (33.2).
- Preferência nova não substitui a antiga em conflito (datas dd/mm/aaaa e aaaa-mm-dd ficam juntas) (33.2).
- "Não adivinhe" leva o bot a não marcar nenhuma opção "(recomendada)", e `spec validar`/`esclarecer` recusam (60.2).
- `navegador.captura` logo depois de `navegador.abrir` responde "nenhuma página aberta" (F39.91).
- Anexo de imagem no chat chega como arquivo no espaço de trabalho, não como imagem na mensagem (F39.91).
- Conversa de código fecha "concluída" dizendo que criou um arquivo com 0 chamadas de ferramenta; só a revisora de outro modelo pegou (42.5).
- Limites de 180/600 s da conversa inviabilizam modelos que levam ~100 s por chamada (42.5, 51.1).
- O exemplo `24_f52_ab` do #364 não manda a chave da GhostCLI (HTTP 401 "Missing Authorization") e só imprime o estado, sem o erro (52.8).

#### Não provados (🟡; testes verdes ou rodada parcial, falta a parte real)

- pedem rodada com modelo real: 27.13 (o Claude Code pela GhostCLI recebe HTTP 400), 34.19, 52.4 (#364), 52.8 (#364), 50.5 (#365), 50.7 (#365), 50.8 (#367), 50.6 (#368), 50.12 (#370), 50.6 (#371), 50.11 (#371)
- pedem celular, aparelho ou rede local: 61.15 (#359), 61.10 (#360), 53.5 (#372)
- pedem tela (cockpit ou navegador): 47.9 (#347), 62.5 (#349), 62.6 (#355), 61.12 (#358)
- pedem GitHub real, canais reais, site real ou as noites do CI: 43.6 (#344), 61.3 (#356), 57.16 (#362), 51.6 (#363), 56.1 (#366)
- a imagem não chegou ao modelo sem visão: F39.91
- medição em PRs reais não refeita: 47.3 (#345)
- linha desatualizada: 19.D5 (ver acima)

#### Pulados e bloqueados

- pulados (precisam da pessoa, do celular, da tela ou de GitHub real): 41.13, 43.1, 57.15, 53.2, 53.6, 53.7, 53.10, 53.11, 53.12, 53.13 (#372)
- bloqueados (falta código, instalar algo ou chave nativa): F39.98 + F39.99 + F39.101, F39.100 + F39.102, 34.6, 34.7, 34.22, 34.24, 37.25, 33.17, F39.93 + F39.96, 41.11, 58.14, 53.3 (#372)
