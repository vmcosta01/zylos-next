# HANDOFF F63 — Lições do CÓRTEX: provar o efeito, frear o gasto e não confiar em verde vazio

> **Situação em 2026-12-25:** 24 itens no registro: 9 concluídos ✅, 15 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase foi aprovada pela pessoa dona do sistema em 2026-12-16, com 24 itens, e traz para o zylos as regras que o CÓRTEX aprendeu com incidentes reais. O CÓRTEX era um sistema de automação em Node.js que rodava em volta do Claude Code e foi desligado em 2026-12-16; seu código não é portado, pois era preso ao Claude Code e a uma máquina só, e cerca de 65% das ~450 "fases" dele eram simulações. O que vem são os mecanismos, lidos em 13 pacotes de código (cerca de 400 arquivos) contra os 67 crates do zylos, com revisão por um segundo modelo.
O objetivo é provar o efeito, frear o gasto e não confiar em verde vazio. Antes de propor, foi conferido no `master` que o zylos já tinha a proteção contra endereço interno de rede, o desembrulho de comando aninhado, o juiz por hash do defensor, a cabeça assinada contra truncamento do livro, o teto diário e por laço do orçamento, o curador que arquiva sem apagar, o painel adversarial e o grafo de tarefas com checkpoint. A parte jurídica do CÓRTEX (DJEN, corpus de leis, ato, peças, OCR, voz, automação de navegador) vai numa fase própria.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 63.1 | Fotografia da pasta antes e depois; com permissão de editar, sucesso sem mudança vira erro | `agentes_externos/fotografia.rs`, `codigo.delegar_*` |
| 63.2 | Freio de gasto pelas janelas de cota; bloqueia pela pior janela e quando não consegue medir; `cota.json` gravado dos cabeçalhos `*-ratelimit-*` | `zylos-evolucao::cota`, `zylos_pensar::limites` |
| 63.3 | Prova de vida do provedor com palavra-senha, sem redirecionamento e corpo de erro com teto; rota de prova e `zylos-cli doutor --provar` | `zylos-pensar::prova_vida::provar`, `POST /api/v1/bots/:nome/provar`, `zylos-cli doutor --provar` |
| 63.4 | Todo número da afirmação tem de estar no trecho citado; números normalizados e piso de sobreposição por origem; vai para `sem_apoio` | `zylos-verification::citacao::conferir`, `recibos::verificar` |
| 63.5 | Painel com famílias de modelo diferentes; um voto por família; uma família só vai para `revisao_humana` | `zylos-panel::familia` |
| 63.6 | Gancho que falha fica quieto e o laço segue; 10 s por gancho, tempo medido, calado após 3 falhas; tabela `medidas_ganchos` no cockpit | `zylos-ganchos`, `ganchos-desligados.txt`, `medidas_ganchos` |
| 63.7 | Canário que prova a contenção antes de executar; 3 escritas proibidas antes de cada execução; `ContencaoFurou`; também nos executores Docker e Podman | `zylos-sandbox::canario`, `provar_no_conteiner` |
| 63.8 | Juiz imutável nas entregas de agente; julga o commit em quarentena só com o git do pai, em pastas descartáveis; `--no-renames` | `zylos-agente::juiz_imutavel::julgar_commit` |
| 63.9 | Dado pessoal mascarado na ida e devolvido na volta; CPF/CNPJ cortado no fim do texto é mascarado e volta byte a byte | `zylos-egress::mascara` |
| 63.10 | Número de processo só vai para modelo local; recusa CNJ para provedor remoto com `ProcessoParaRemoto` em todos os caminhos com recibo | `zylos-egress::processo`, `CerebroMascarado`, `recibo::antes_de_enviar` |
| 63.11 | Cópia de segurança que se recusa a encolher; testemunha, recusa origem encolhida ou que voltou no tempo; cópia agendada no gateway | `zylos-evolucao::copia_segura::espelhar`, `backup::manter_agendado` |
| 63.12 | Regra nova só com prova e depois de repetir; artefato + porquê + 3 vezes em 30 dias; rota de analytics | `zylos-evolucao::regras_com_prova::filtrar`, `GET /api/v1/analytics/regras` |
| 63.13 | Saber se a regra funcionou; cedo, sinal inválido, funcionou, morta; devolvido pela rota de analytics | `regras_com_prova::efeito`, rota de analytics |
| 63.14 | Medições só se comparam com a mesma régua; hash do avaliador, motor e amostra; régua diferente = incomparável | `zylos-skills::regua` |
| 63.15 | Vigia do vigia, opcional; sinal só com gateway rodando e saúde recente; sem configuração nada sai | `apps/zylos-daemon/src/vigia.rs`, `ZYLOS_VIGIA_URL` |
| 63.16 | Teste que não morde não conta; a guarda só conta se o teste citado ficou vermelho; restauração por hash; 7 guardas do `zylos-risco-comando` ganharam teste que morde | `cargo xtask guardas --rodar`, `zylos-risco-comando` |
| 63.17 | Avaliador que não rodou reprova; `FalhaGate::VerificadorAusente` | `zylos-avaliacao`, teste `avaliador_esperado_que_nao_rodou_reprova` |
| 63.18 | Aviso quando uma verificação para de rodar; marcador com hora e estado; `GET /health/detalhada` traz `verificacoes.backup` | `zylos-sentinel::marcador`, `vigiar_marcador`, `backup::fazer_e_marcar` |
| 63.19 | Não encerrar agente com filho trabalhando; filho vivo ou não verificado ganha mais prazo | `apps/zylos-daemon/src/processo.rs`, `filhos_vivos` |
| 63.20 | Varredura reversa do grafo de código; sumiu / mudou de nome; `Retrato` guardado por pasta; `codigo.ligacoes` avisa | `zylos-grafo-codigo::reversa`, `Retrato`, `codigo.ligacoes` |
| 63.21 | Conjunto de teste escondido que acusa alteração; casos `privado` não saem nos relatórios; `Selo` prova que não mudaram | `zylos-skills`, `Selo` |
| 63.22 | Agente andando em círculo; 5 iguais em 8 → um aviso por episódio | `zylos-agente::circulo` |
| 63.23 | Resumo de execução sem modelo; ligado no `resumo::parcial` | `zylos-agente::resumo_extrativo`, `resumo::parcial` |
| 63.24 | Construir só depois de N pedidos; 3 pedidos viram melhoria em `EsperaIdeia`; rota de registro | `zylos-evolucao::faltou`, `POST /api/v1/evolucao/faltou` |

## 3. Blockers Conhecidos

Os 14 itens 🟡 têm código e testes no `master`, com revisão por outro modelo pela GhostCLI, e falta prova em uso real. Os 10 itens ✅ já tiveram aceite no PC em 2026-12-23, no PR #508.
63.1 — Falta um agente externo real que diga "terminei" sem mudar nada.
63.2 — Falta frear de verdade com a cota de um provedor real.
63.6 — Falta ver a tabela com ganchos reais no app.
63.7 — Falta rodar no Windows e num contêiner real.
63.11 — Falta cópia agendada rodando no PC.
63.12 — Falta regras saindo de falhas reais.
63.13 — Falta dados reais de algumas semanas.
63.14 — Falta comparar duas avaliações reais.
63.15 — Falta configurar um endereço real.
63.16 — A [auditoria isolada](../../evals/audits/f63-audit.md) de 29/12 reprovou: 33 das 41 guardas não dizem qual teste tem de falhar, e guarda morta não reprova o noturno (defeito 278).
63.17 — Falta portão real com avaliador faltando.
63.18 — Recibos de saída, sentinela, fila de PRs e limpeza da memória gravam marcador; falta ver o alerta em uso real.
63.22 — Falta pegar um laço real.
63.23 — Falta conferir resumos de execuções reais.
63.24 — Falta pedidos reais pelo chat.

## 4. Próximo Passo Esperado

1. Rodar os aceites de uso real dos 14 itens 🟡, um por um, começando pelos que já têm caminho pronto: 63.1 com um agente externo real, 63.2 com a cota de um provedor real, 63.6 com ganchos reais no app, 63.7 no Windows e num contêiner real, 63.11 com cópia agendada no PC.
2. Coletar os dados de uso real que faltam para 63.12, 63.13, 63.14, 63.22, 63.23 e 63.24: falhas reais, algumas semanas de dados, duas avaliações reais, um laço real, resumos de execuções reais e pedidos reais pelo chat.
3. Configurar um endereço real para o vigia de 63.15 e ver, em uso real, o alerta de uma verificação parada (63.18).
4. Consertar o defeito 278 (63.16) e rodar o portão real com avaliador faltando de 63.17.
5. Promover cada item 🟡 para ✅ somente depois do aceite em uso real, mantendo os 10 itens ✅ já aceitos em 2026-12-23.

## 5. Perguntas Abertas

Nenhuma no registro.
