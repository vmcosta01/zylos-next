# TRACKRECORD — Plano zylos 100% (F13 a F61)

**Plano:** [docs/PLANO-100.md](./PLANO-100.md) (cópia fiel de `analises/plano-zylos-100-2026-11-29.md`)
**Início:** 2026-11-29 · **Base:** `master` em `caf7c22` (v1.0.0 + PR #55)
**Status geral:** 🟡 EM ANDAMENTO — 423 de 948 tarefas auditadas; 283 com código no master esperando teste real; 237 não começaram (tabela conferida contra o master em 2026-12-16; lotes 37 a 51 somaram a F62 e os itens das F43, F44, F46, F47, F50 a F52, F54, F57, F58 e F59 a F62, a F49 (sala de reunião), as F70 e F72, os 60 itens aprovados na aceitação real no PC (#438) e itens das F32, F34 e do CÓRTEX (lote 43) e das F43, F60, F61 e F62 (lote 44) e das F43 e F45 (lote 45, que também trouxe o CÓRTEX F63, a F64 e a F66, sem linhas na tabela) e a F47 e a F66 (lote 46, que também trouxe os planos F63 e F65 a F69) e a F45 (lote 47, com os planos F73 a F75) que ganharam código; o lote 47 também trouxe 18 itens aprovados na aceitação no PC, rodada 4 (#455); o lote 48 juntou 22 PRs prontos de 16 a 18/12 das F38, F46, F48, F50 a F52, F56 a F58, F61, F65 e F67)
**Status geral:** 🟡 EM ANDAMENTO — 315 de 804 tarefas auditadas; 250 com código no master esperando teste real; 234 não começaram (tabela conferida contra o master em 2026-12-16; lotes 37 e 38 somaram a F62 e os itens das F46, F50, F51, F52, F57, F58 e F59 a F62 que ganharam código; F68 somada em 2026-12-17)
**Status geral:** 🟡 EM ANDAMENTO — 315 de 793 tarefas auditadas; 250 com código no master esperando teste real; 223 não começaram (tabela conferida contra o master em 2026-12-16; lotes 37 e 38 somaram a F62 e os itens das F46, F50, F51, F52, F57, F58 e F59 a F62 que ganharam código)

Este arquivo é a fonte única de verdade do andamento. **Regras (seguir à risca):**

1. Toda PR do plano atualiza este arquivo **na mesma PR**: status, número da PR, evidência e resultado da auditoria de cada tarefa que tocou.
2. Uma tarefa só vira ✅ depois de **auditada**: build, testes e execução real (app rodando, rota chamada, interface aberta) conferindo o critério do plano com o número exato que ele pede. Ler o código não basta. A coluna "Auditoria" diz o que foi rodado e o resultado.
3. Status: ⬜ não iniciada · 🔵 em andamento · 🟡 entregue, aguardando auditoria · ✅ auditada e aprovada · ❌ auditoria reprovou (volta para 🔵) · ⏸️ bloqueada (motivo na linha) · ➖ fora do escopo por decisão registrada.
4. Uma fase só fecha quando **todas** as tarefas estão ✅ (ou ➖ com motivo) **e** todos os itens de "Aceite da fase" estão marcados com a evidência da auditoria no log.
5. Definição de pronto (seção 1 do plano): sem simulação escondida; critério medido igual ao plano; teste que falha se a funcionalidade some; funciona nos 3 modos (local sem login, local com `ZYLOS_AUTH_SECRET`, multi-tenant); funciona no Windows; docs na mesma PR; CI verde sem `#[ignore]` novo sem motivo; `cargo fmt --all` e clippy `-D warnings`.
6. Merge só com CI verde. PRs pequenas, em português, uma por bloco da seção 4 do plano.
7. **Tudo em Rust** (regra do Victor, 2026-11-29). Todo código do sistema (gateway, CLI, daemon, desktop, cockpit, crates, testes e ferramentas de desenvolvimento) é Rust. Não entra código novo de sistema em TypeScript, JavaScript ou Python. Exceções permitidas, e só estas: (a) código que os **bots executam** como convidado (`codigo.executar`, scripts de skills, Python/JS em WASM do F17); (b) a "cola" mínima que o navegador exige para carregar o WASM do cockpit (service worker `sw.js` e `extras-loader.js`); (c) scripts que rodam os **concorrentes** nos benchmarks (LangGraph, crawl4AI são Python). SDKs para outras linguagens (F25: `@zylos/agui`, SDK TypeScript de sandbox) só como clientes finos gerados a partir da API, fora do sistema. O protótipo SolidJS do desktop saiu no F19 (19.A1, #59). **Toda PR é auditada contra esta regra** (coluna Auditoria cita "Rust: ok").
8. Cada frente paralela (thread) só edita as linhas das suas fases e adiciona entradas no log; conflito neste arquivo se resolve mantendo as duas versões das linhas.

---

## Decisões aplicadas (seção 9 do plano)

O Victor pediu para seguir sem responder às 13 decisões; valem as recomendações do plano:

| # | Decisão | Aplicado |
|---|---|---|
| 1 | Interface do desktop | Tauri v2 com o cockpit Leptos como interface única; app SolidJS removido |
| 2 | Assinatura de código | **Nenhuma compra.** Assinatura fica configurável por segredos no `release.yml` (Azure Trusted Signing ou certificado); sem segredo, o build sai sem assinar e com aviso. **Decisão do Victor (2026-11-29):** o aviso do SmartScreen fica, porque por enquanto o sistema é só para uso dele; 19.D4 sai do escopo até isso mudar |
| 3 | Daemon | Vira serviço do sistema que supervisiona o gateway (F20) |
| 4 | Controle do computador (F19.G) | Entra na 2.0, por último no F19, desligado por padrão e com aprovação |
| 5 | SOAR | Fundir com os fluxos (playbook = fluxo com gatilho de incidente), depois do protótipo do 21.4 |
| 6 | Multi-réplica (26.5) | Feito no F26, depois do resto |
| 7 | Embedding local | `multilingual-e5-small` como padrão; `bge-m3` opcional |
| 8 | Identificador / python.wasm | `dev.zylos.desktop`; `python.wasm` baixado na primeira vez com hash fixo |
| 9 | Blocos do F25 | Todos entram; maestro iOS e rerun por último |
| 10 | Assinatura Claude/ChatGPT como cérebro | Opção **desligada por padrão**, com aviso sobre termos de uso |
| 11 | Aprovação no MCP | Espera a aprovação no zylos |
| 12 | ACP x A2A | ACP primeiro |
| 13 | `http://` na rede interna | Opt-in por ficha (`rede_interna = true`) com aviso |

## O que só o Victor pode fornecer (pendências externas)

| Item | Para quê | Estado |
|---|---|---|
| Segredos `ZYLOS_TESTE_OPENAI_KEY` / `ZYLOS_TESTE_ANTHROPIC_KEY` | Testes noturnos com provedor real (13.7) | opcional; sem eles o job avisa e fica verde |
| Certificado ou Azure Trusted Signing | Instalador sem aviso do SmartScreen (19.D4) | dispensado pelo Victor em 2026-11-29 (decisão 2); o caminho por segredos continua pronto para quando quiser |
| Par de chaves do atualizador Tauri (`TAURI_SIGNING_PRIVATE_KEY`) | Atualização automática assinada (19.E1) | par gerado em 2026-11-30, chave pública no `tauri.conf.json`; falta o Victor salvar a privada (entregue em `f19-desktop/`) como segredo do repositório e apagar o arquivo |
| Conta Apple Developer | macOS assinado/notarizado (19.D5) | não comprado |
| Tag `v2.0.0` | Release 2.0 (26.9) — a sessão não consegue enviar tags | no fim |
| Testes manuais no PC (Claude Code, Codex, Zed reais) | Aceites do F27 | no fim do F27 |

## Frentes de trabalho

| Frente | Fases | Thread | Estado |
|---|---|---|---|
| Caminho crítico | F13 → F14 → F15 → F16 → F18 → F26 | Executar plano zylos 100% com trackrecord | F13 e F14 completas (13.11 e 14.8 no #116) |
| Provedores e integrações | F28A agora; F28B depois do F14 | Ligar provedores de IA local sem restrições | F28A mergeado (#57); F28B no #104 (falta a aba de OpenAPI no cockpit) |
| Execução sem Docker | F17 | Executar código sem Docker no Windows | F17 no PR #60; 17.6 auditada no Windows com WSL (#63); aceite no desktop depende do F19 |
| Memória semântica | F22 | Memória semântica local (F22) | 88% no top 5 confirmado no CI; PR #62 |
| Desktop | F19 (Blocos A, B, C, E primeiro; o que depende de F15/F17/F18 liga quando chegar) | F19 desktop | lote 1 no #59; lotes 2 a 5 no #67 |
| Próximas (abrir quando as dependências fecharem) | F27A (após F16), F20 (após F18), F21 (após F15), F23 (após F18), F24, F25, F27B/C | — | — |

## Resumo por fase

| Fase | Tarefas | ✅ | 🟡 | ⬜ | Status | PRs |
|---|---|---|---|---|---|---|
| F13 Fundação contínua | 11 | 11 | 0 | 0 | ✅ | #58, #79, #116 |
| F14 Governança no laço do agente | 10 | 10 | 0 | 0 | ✅ | #64, #116 |
| F15 Aprovação única | 9 | 9 | 0 | 0 | 🔵 | #77, #79, (15.8) |
| F16 Identidade e isolamento por tenant | 11 | 11 | 0 | 0 | ✅ | #80 |
| F17 Executar código sem Docker | 13 | 12 | 0 | 1 | 🔵 | #60, #63 |
| F18 Estado persistente e gateway servindo o cockpit | 8 | 8 | 0 | 0 | ✅ | #82 |
| F19 App desktop completo | 42 | 40 | 1 | 0 | 🔵 | #59, #67, #68, #70, #72, #75, #81 |
| F20 Daemon real (serviço do sistema) | 7 | 6 | 1 | 0 | 🔵 | #121 |
| F21 SOAR real | 7 | 7 | 0 | 0 | ✅ | #90 |
| F22 Memória semântica local (ONNX) | 9 | 8 | 0 | 0 | 🔵 | #62 |
| F23 Cockpit sem casca | 9 | 9 | 0 | 0 | ✅ | #88 |
| F24 Destino dos crates órfãos | 6 | 5 | 1 | 0 | 🔵 | #86 |
| F25 Superioridade sobre os concorrentes | 16 | 11 | 5 | 0 | 🔵 | #85, #225 |
| F26 Qualidade, segurança e release 2.0 | 9 | 0 | 0 | 9 | ⬜ | — |
| F27 Interoperabilidade (MCP, agentes de código, ACP, A2A) | 28 | 20 | 6 | 0 | 🔵 | #89 (27.1–27.7), #91 |
| F28 Provedores locais e integrações abertas | 10 | 10 | 0 | 0 | ✅ | #57, #104, #216 |
| F29 Celular | 27 | 3 | 11 | 13 | 🔵 | #165, #170, #186, #217 |
| F30 Code mode (programas que chamam as ferramentas) | 10 | 9 | 1 | 0 | 🔵 | #87, #114 |
| F31 Projetos com coordenador (Empresa vira projeto) | 9 | 5 | 4 | 0 | 🔵 | #84, #93 |
| F32 Lições da rodada de concorrentes de 2026-12-01 | 16 | 8 | 5 | 3 | 🔵 | #94 (plano), #93, #95, #96, #102, #105, #126, #127, #143 |
| F33 Evolução, aprendizado, assimilação e correção (17 + 10 da trilha D) | 27 | 6 | 21 | 0 | 🔵 | #108, #158, #182, #106, #132, #134, #196, #224 |
| F34 Ideias dos repositórios urgentes (02/12) | 25 | 5 | 14 | 6 | 🔵 | #98 (plano), #106, #107, #109, #123, #130, #132 |
| F35 Lições da rodada de concorrentes de 2026-12-02 | 12 | 5 | 6 | 1 | 🔵 | #94 (plano), #110, #122 |
| F36 Lições do harness2 | 9 | 9 | 0 | 0 | ✅ | #128 (plano), #147, #156, #193 |
| F37 Paridade com o Claude Code e o zylos cuidando dos próprios PRs | 29 | 22 | 7 | 0 | 🔵 | #135 (plano), #136, #137, #138, #140, #142, #149, #151, #164 |
| F38 Lições da rodada de repositórios de 2026-12-03 | 10 | 5 | 5 | 0 | 🔵 | #139 (plano), #148, #170 |
| F39 Catálogo de repositórios | 95 | 33 | 19 | 42 | 🔵 | #141 (plano), #155, #161, #163, #174, #181, #190, #197, #198, #199, #200, #202, #171, #172, #228, #232 |
| F40 Papers de harness | 13 | 8 | 5 | 0 | 🔵 | #141 (plano), #159 |
| F41 Mods do zylos | 15 | 8 | 7 | 0 | 🟡 | #177, #189, #195 |
| F42 Jeito de trabalhar dos projetos do Claude | 17 | 1 | 16 | 0 | 🟡 | #205 (plano), #207 |
| F43 Pedidos do GitHub e laço noturno de experimentos | 17 | 7 | 10 | 0 | 🟡 | #222 (plano), #280, #291, #302, #340, #341, #416 |
| F44 Contexto pesquisável, escrita de skills e portão anti-sorte | 12 | 8 | 4 | 0 | 🟡 | #223 (plano), #281, #288, #334 |
| F45 Etapas com contrato e checagem (icm-architect) | 14 | 0 | 14 | 0 | 🟡 | #227 (plano), #391, #405 |
| F46 Ideias do harness em Rust do openworker | 10 | 6 | 4 | 0 | 🟡 | #233 (plano), #326 |
| F47 Tarefa vira skill, mapa do que automatizar, lote sem conflito (Altari) | 11 | 1 | 10 | 0 | 🟡 | #235, #237 (plano), #336, #339, #342, #343 |
| F48 Ideias do CodeRabbit para a revisão de PRs | 6 | 5 | 1 | 0 | 🟡 | #236 (plano), #300 |
| F49 Sala de reunião própria (no lugar do Google Meet) | 18 | 6 | 11 | 1 | 🟡 | #238 (plano), #338 |
| F50 Revisão com gravidade, sintetizador e laço com parada (elephant-goldfish) | 12 | 3 | 9 | 0 | 🟡 | #239 (plano), #287, #333, #337 |
| F51 Skills seguras e PRs de agente auditáveis | 7 | 2 | 5 | 0 | 🟡 | #240 (plano), #329, #332 |
| F52 Economia que aprende com a experiência (TokenEconomizer) | 8 | 4 | 4 | 0 | 🟡 | #241 (plano), #328, #331 |
| F53 Celular com o maior acerto (agentes de celular abertos) | 15 | 0 | 0 | 15 | ⬜ | #252 (plano) |
| F54 Ideias do gstack e do pstack (repositório hostil, revisão com prova, fila em trem) | 17 | 0 | 17 | 0 | 🟡 | #253 (plano), #257, #271, #335 |
| F55 Google Workspace pelos MCP oficiais | 6 | 5 | 1 | 0 | 🟡 | #254 (plano), #270 |
| F56 Ideias da rodada de 40 repositórios | 17 | 15 | 2 | 0 | 🟡 | #265 (plano), #266, #269, #274, #285, #290, #313 |
| F57 context-mode por completo (config de outros programas, doutor que cura, medir economia) | 16 | 12 | 4 | 0 | 🟡 | #272 (plano), #278, #293, #324, #327, #334 |
| F58 Confiança verificável (ideias do anneal do Google) | 15 | 11 | 4 | 0 | 🟡 | #277 (plano), #279, #284, #287, #292, #330 |
| F59 Método do rscode (registro e réguas que o CI confere) | 11 | 5 | 6 | 0 | 🔵 | #298 (plano), #321, #377, #380, #381, #383, #386, #387 |
| F60 Especificar antes de programar (ideias do spec-kit do GitHub) | 14 | 11 | 3 | 0 | 🟡 | #299 (plano), #310, #316, #318, #322 |
| F61 Terminar direito e lembrar melhor (rodada de 26 repositórios) | 16 | 6 | 10 | 0 | 🟡 | #308 (plano), #312, #317, #320, #325 |
| F62 Aprender com o GPUI do Zed (testes, CI e travamentos) | 13 | 7 | 6 | 0 | 🟡 | #311 (plano), #315, #319, #323, #375 |
| F65 Robusto no PC, entrega sem duplicar, navegador e juízes medidos (rodada de 35 links) | 21 | 1 | 6 | 14 | ⬜ | (plano) |
| F66 Jurídico mais seguro: prazos, processos e peças | 16 | 0 | 4 | 12 | 🟡 | #406 (plano), #408, #409 |
| F67 Controle do computador seguro e rápido (ideias do DeskDive) | 12 | 3 | 4 | 5 | ⬜ | (plano) |
| F68 Motor local próprio (MoE grande em SSD, RAM e GPU, treinado com professores) | 15 | 0 | 0 | 15 | ⬜ | (plano) |
| F69 Raspagem mais forte (JavaScript, PDF, sites que bloqueiam robôs) | 4 | 0 | 0 | 4 | ⬜ | #422 (plano) |
| F70 Explicar falhas com prova (ideias do NVIDIA AutoFA) | 12 | 0 | 0 | 12 | ⬜ | (plano) |
| F72 Não perder, não repetir, não vazar (ideias do Omega) | 14 | 0 | 0 | 14 | ⬜ | (plano) |
| F73 Ponte para programas sem API (ideias do bridge-anything e do REA) | 14 | 0 | 0 | 14 | ⬜ | (plano) |
| F74 Pedaços melhores para a busca (ideias do chonkie) | 12 | 0 | 0 | 12 | ⬜ | (plano) |
| F75 Ideias dos projetos Rust do Rustyard | 17 | 0 | 0 | 17 | ⬜ | (plano) |
| F76 Agir na tela sem susto (ideias do NVIDIA NOCA) | 10 | 0 | 0 | 10 | ⬜ | (plano) |
| F77 Modelos de decisão (decisor com probabilidade, medido antes de mandar) | 11 | 0 | 0 | 11 | ⬜ | (plano) |
| Itens do CÓRTEX | 16 | 1 | 9 | 6 | 🔵 | — |
| **Total** | **948** | **423** | **283** | **237** | | |

---

## Tarefas por fase

### F13 — Fundação contínua

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 13.1 | Job de CI no Windows | ✅ | #58 | job `test-windows` em `windows-latest` com 7 crates, `--no-fail-fast` (`.github/workflows/ci.yml`) | o primeiro run achou 2 bugs reais do Windows, corrigidos: `github.abrir_pr` não lia origin local com `\`, e `documentos.importar` comparava a pasta sem canonizar (nome curto `RUNNER~1`) e recusava tudo. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.2 | Testes dependentes de ambiente pulam com mensagem | ✅ | #58 | `zylos_sandbox::exige_docker!` e `testes::pode_usar_docker` (`crates/zylos-sandbox/src/testes.rs`); 7 testes de `docker_sandbox` e os de `codigo.executar` usam; 4 `#[ignore]` removidos; 21 E2E fictícios (rotas inexistentes, sempre `#[ignore]`) apagados de `tests/zylos-e2e` | local: sem Docker 11/11 pulam com mensagem; com `ZYLOS_EXIGIR_DOCKER=1` e sem Docker, 7 falham (exit 101); com Docker 11/11 passam. CI run 239: Linux verde. No Windows o Docker do runner está em modo Windows e as imagens Linux não baixam: `docker_responde` passou a exigir contêineres Linux (75c40d4) CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.3 | Job Linux com Docker de verdade | ✅ | #58 | job `test-docker` com `ZYLOS_EXIGIR_DOCKER=1` e passo que prova a falha sem Docker (`DOCKER_HOST` inválido) | local com dockerd: sandbox 11/11, `codigo.executar` 2/2 (Python com arquivo, sem rede + tempo-limite). Os testes de ciclo de vida nunca tinham rodado e estavam errados (contêiner sem comando saía na hora); corrigidos. CI run 239 (387ebc7): `Test Docker` verde, inclusive a prova de falha sem Docker CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.4 | Pasta `examples/` que compila | ✅ | #58 | crate `zylos-exemplos` (`examples/`): 8 exemplos do plano; cérebro roteirizado sem chave, modelo real com `ZYLOS_BOT`; job `examples` roda os 8 | local: 8/8 rodam; com `ZYLOS_BOT` apontando para um provedor OpenAI local, o 02 chamou a ferramenta e respondeu 391 pelo caminho real. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.5 | Detector de simulação | ✅ | #58 | `examples/tests/regras.rs::sem_simulacao_escondida` + `scripts/simulados_permitidos.txt` (23 entradas com motivo e fase). Em Rust, não em shell (regra 7); roda no job de testes | local: passa; falha com ocorrência nova, contagem maior ou linha velha na lista. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.6 | README "o que funciona / o que é experimental" | ✅ | #58 | `docs/estado.toml` (23 áreas) gera a tabela do README e `docs/estado.md`; `examples/tests/estado.rs` falha se divergirem (`ZYLOS_ATUALIZAR_DOCS=1` regenera) | local: passa. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.7 | Testes ao vivo noturnos | ✅ | #58 | `.github/workflows/noturno.yml`: 03:00 BRT, OpenAI e Anthropic, roda os 8 exemplos com o modelo real; teto `ZYLOS_TETO_CUSTO_USD` por execução com preço pessimista (15/75 USD/Mtok) e 8 voltas; artefato e comentário no issue "Saúde noturna". Sem segredo ou sem variável de modelo, avisa e fica verde. Run 46573513613 (10 modelos): os dois GLM falharam só no 07 ("limite de 8 passos"): `documentos.buscar` sem `colecao` buscava na coleção `documentos`, vazia, e o modelo repetia a busca. #79: sem coleção, busca em todas as que têm documentos e diz quando não há nenhuma. Run 46579959273 (#79): glm-5.3 passou a fechar os 9 exemplos; glm-5.3-flash por texto falhou no 04 com os argumentos embrulhados duas vezes (`{"argumentos": {"expressao": ...}}`). #79: o modo por texto desembrulha quando o esquema não tem esse campo | local: caminho real auditado com provedor OpenAI local. Desvio do plano: os "40 testes ao vivo" não existiam; os exemplos fazem esse papel. Precisa do Victor: segredos e variáveis `ZYLOS_TESTE_*_MODELO`. Rust: ok (workflow só em shell) Run 46554690461 (PC do Victor, 2026-12-01): build ok com o `-j 1`; 3 de 8 jobs verdes (gpt-6-astra, DeepSeek V4.1 Flash, glm-5.3-flash por texto) e os 8 modelos fizeram 10/10 no exemplo 09. Falhas: teto de US$ 0,10 com preço pessimista nos exemplos 06 e 07 (Hy4, glm-5.3, glm-5.3-flash, MiMo) e recompilação paralela no `cargo run` (sonnet). Corrigido no PR seguinte: teto 0,30, binário já compilado, e os 10 modelos de `GET /v1/models` da GhostCLI.. Fechado em 2026-12-01: run 46595741008 no master (após #79) com os 10 modelos da GhostCLI verdes, inclusive o glm-5.3-flash por texto |
| 13.8 | Testes de caos com `kill -9` | ✅ | #58 | `apps/zylos-gateway/tests/caos.rs`: binário real, `kill -9` em 5 pontos, provedor e servidor MCP falsos que contam efeitos; job `caos` com 10 repetições | local: 5/5 cenários × 10 repetições, 2 rodadas seguidas verdes (24,6 s). Achou e corrigiu 3 bugs: (1) gateway caía numa pasta vazia (`sqlite:data` virava nome de pasta, aprovações não abriam); (2) execução restaurada antes do MCP conectar não via as ferramentas dele; (3) chamada a ferramenta fora do registro era repetida como leitura sem confirmação. CI run 239 (387ebc7): `Testes de caos` verde CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.9 | `cargo deny` e auditoria de dependências | ✅ | #58 | job `security-audit` agora bloqueia: `cargo deny check licenses advisories bans sources`. `cargo update` de url 2.5.9, cookie 0.18.3, wasmtime-wasi 36.0.22 (3 vulnerabilidades). 3 exceções com motivo em `deny.toml` | local: tudo ok. Exceções: SQLite embutido (vira 13.11), chrono sem manutenção (sem alternativa), curve25519 AVX-512 (só nightly). Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.10 | Regra "tudo em Rust": portar para Rust ou apagar os scripts de desenvolvimento em Python/JS (`write_readmes.py`, `add_inline_docs.py`, `scripts/migrate_skills.py`, `apps/zylos-cockpit/scripts/build-icons.py`, `docs/assets/screenshots/capture-cockpit-screenshots.js`) e o provedor falso `docs/benchmarks/scripts/modelo_falso.py` (vira binário Rust); teste de CI que falha com arquivo `.py/.ts/.tsx/.js` fora das exceções da regra 7 | ✅ | #61 | crate `xtask` (`cargo xtask migrar-skills`, `icones`, `wasm-peso`, `capturas`) e `cargo run -p zylos-e2e --example modelo_falso`; os 7 scripts Python/JS apagados, linhas `PENDENTE 13.10` fora de `NAO_RUST_PERMITIDO`; o teste do CI é o `tudo_em_rust` do 13.5 | local: `migrar-skills` em 187 `SKILL.md` reais (0 avisos, registry carregou as 187); `icones` gera CSS igual ao antigo e o teste novo achou 5 ícones em branco no cockpit (corrigido, 76 glifos); `wasm-peso` no wasm do cockpit; `capturas --saude-falsa` tirou 41 telas; `bench_agente` com o modelo falso em Rust: 30/30, 350,4 tokens por tarefa (README: 350). `tudo_em_rust` passa. Rust: ok Auditoria cruzada (thread F13/F14, 2026-11-30): CI run 259 do #61 verde; depois do merge no #64, `regras` 2/2 e `cargo xtask icones` gera 76 ícones e o mesmo woff2. |
| 13.11 | Migrar `sqlx` 0.8 → 0.9 e `rusqlite` → 0.41+ (SQLite 3.54, RUSTSEC-2026-0459) e tirar a exceção do `deny.toml` | ✅ | #116 | `sqlx` 0.9.1 e `rusqlite` 0.43 nos 20 crates que usam SQLite; os dois agora usam o mesmo `libsqlite3-sys` 0.40 (SQLite 3.54). Exceção RUSTSEC-2026-0459 saiu do `deny.toml`. Mudanças de API: `sqlx::query` só aceita SQL montado em tempo de execução com `AssertSqlSafe` (9 lugares, todos montados só com constantes e `?`, nada vindo do usuário); `rusqlite` passou `usize`/`u64` para a feature `fallible_uint` (ligada) | local: `cargo check --workspace --all-targets` limpo; testes dos 20 crates de SQLite e do gateway verdes (1 falha só do container: `resource_limiter::test_create_limiter_auto_fallback` acha cgroups com root, sem relação); clippy `-D warnings` limpo nos crates tocados. Rust: ok |

**Aceite da fase F13** (auditoria com build, testes e execução real):

- [x] CI com jobs test, test-windows, test-docker, examples, simulados, deny verdes no master (run 251 do #58)
- [x] Desligar Docker no test-docker faz o job falhar (run 251 do #58)
- [x] 5 cenários de caos passam 10 vezes seguidas (run 251 do #58)
- [ ] noturno.yml rodou com provedor real ou terminou com aviso claro

### F14 — Governança no laço do agente

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 14.1 | Trait de governança no agente | ✅ | #64 | `crates/zylos-agente/src/governanca.rs`: `trait Governanca { antes, depois }`, `Veredito {Liberar, ExigirAprovacao, Bloquear}`, `SemGovernanca`; o laço chama `antes` antes de cada ferramenta e `depois` logo após o passo | laço: 4 testes de egress + 1 de evidência. `ExigirAprovacao` vale mesmo com `[aprovacao] nunca`; bloqueio vale mesmo depois de aprovar. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.2 | Perfil da ferramenta diz o que sai | ✅ | #64 | `Perfil.envia_para_fora` (padrão: todo efeito fora de Leitura/EscritaLocal) e `campos_sensiveis`; MCP e `mobile.*` marcados; `docs/ferramentas.md` mostra "sai (egress)" | `referencia_ferramentas::catalogo_de_envio_para_fora`: nenhuma ferramenta de efeito externo sem a marca (≥40 classificadas). Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.3 | Egress de verdade | ✅ | #64 | `crates/zylos-egress/src/varredura.rs`: percorre o JSON e devolve o caminho de cada achado (nunca o texto); chaves de API (Anthropic, OpenAI, GitHub, AWS, Slack, Stripe, Google, chave privada), segredos do operador por hash (ambiente, `.env` do Hermes e cofre), CPF/CNPJ com dígito, cartão com Luhn, e-mail, telefone BR, IBAN. `[egress]` no `bot.toml` (`bloquear`, `aprovar`, `permitir_dominios`) | 9 testes do detector; caos no binário real: token do operador bloqueado e redigido no rastro; CPF pede aprovação e o motivo sobrevive a `kill -9`. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.4 | Livro de evidências persistente | ✅ | #64 | `apps/zylos-gateway/src/livro.rs`: `~/.zylos/evidencias.db` (ou `ZYLOS_EVIDENCIAS_DB`); chave Ed25519 no `zylos-vault` (`~/.zylos/cofre.db`), senha em `ZYLOS_COFRE_SENHA` ou `~/.zylos/cofre.senha` (0600); appends em série; rotação de chave assinada pela anterior | testes: reinício com a mesma chave, 20 appends concorrentes, rotação verificável, adulteração. Caos: kill -9 no meio, a chave volta do cofre. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.5 | Uma entrada por chamada | ✅ | #64 | `RegistroChamada`: execução, passo, ferramenta, `hash_argumentos`/`hash_resultado` (SHA-256 do JSON canônico), veredito, tipos achados, injeção, passo de aprovação e quem aprovou; sem texto puro | laço: nº de evidências = nº de passos de ferramenta; bloqueada não registra aprovador (bug achado pelo teste e corrigido). Caos: igualdade no binário real, sem o CPF no livro. E2E: as 11 jornadas conferem nº de passos de ferramenta = nº de evidências e a cadeia inteira (`auditar_livro`); 9 delas geram evidência. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.6 | Rastro liga evidência | ✅ | #64 | `rastro.rs`: `zylos.hash_evidencia`, `zylos.evidencia_id`, `zylos.egress.veredito`, `zylos.egress.achados`, `zylos.injecao.suspeita`/`pontos` | teste de span. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.7 | Detector de injeção no resultado | ✅ | #64 | `crates/zylos-egress/src/injecao.rs`: 6 sinais com pontos (ignorar instruções pt/en/es, papel embutido, pedido de segredo, URL de exfiltração, texto invisível, ordens ao agente), limiar 3. Suspeito vai em `<dados_nao_confiaveis origem=...>` com aviso; selo no passo | 5 testes do detector (ataques e textos comuns); laço: página com injeção chega embrulhada ao modelo falso, passo marcado, livro e rastro com a marca. Desvio: o plano dizia reaproveitar o `zylos-agent-shield`, que não tem detector de injeção e puxa sqlx; ficou no `zylos-egress`. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.8 | API e cockpit do livro | ✅ | #64, #116 | API: `stats` (com chave), `entries?execucao=`, `entries/:id/prova`, `verificar`, `exportar`, `chave`; saiu o `unsafe impl Send/Sync`. Cockpit: painel com filtro por execução, "Verificar cadeia", exportar, selos; linha do tempo com selo de egress, injeção e hash da evidência | API: teste de rotas. A lista de entradas vinha vazia (offset e limit trocados no `list_entries`); corrigido. Cockpit: 3 testes puros e build WASM. Rust: ok API e build do cockpit verdes no CI run 270 (4309d66). Conferência visual (#116): o teste de navegador (`zylos-cockpit-navegador`, job "Cockpit no navegador") ganhou a jornada `livro`: depois de uma execução de verdade (bot chama a calculadora), a aba mostra a entrada assinada `matematica.calcular`, "Verificar cadeia" diz "Cadeia íntegra", "Exportar JSONL" oferece o download, e o axe não acha problema. Rodado local com Chrome 158: jornadas ok, captura `livro.png`. |
| 14.9 | CLI | ✅ | #64 | `zylos-cli evidencias listar [--execucao]`, `verificar [--chave]` (confere a cadeia na própria máquina), `exportar --saida` | teste contra gateway falso; smoke com os binários reais (gateway, CLI, verificador). Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.10 | Verificador independente | ✅ | #64 | binário `zylos-verificar` em `crates/zylos-independent-verifier`: JSONL + chave pública, sem gateway; saída 0/1/2 e `--json` | 5 testes com o binário: íntegro, adulterado (aponta a entrada), entrada apagada (elo e sequência), outra chave, uso errado. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |

**Aceite da fase F14** (auditoria com build, testes e execução real):

- [x] Laço usa egress de verdade; catálogo com todas as ferramentas classificadas (CI run 270)
- [x] Nenhuma chamada de ferramenta sem entrada no livro (11 jornadas E2E): local e CI run 270 verdes
- [x] Livro sobrevive a reinício e kill -9: caos local e no CI run 270 verdes
- [ ] Aba Livro de Evidências mostra entradas após uma execução

### F15 — Aprovação única

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 15.1 | Escolher o tipo canônico | ✅ | #77 | `zylos-approval/src/schema.rs`: `ApprovalRequest` ganhou `tenant`, `dono`, `execucao_id`, `passo`, `hash_equivalencia`, `motivos_json` (`MotivoAprovacao`: risco, egress, custo, regra), `nivel`, `canal_origem` (`CanalAprovacao`) e `decidido_por`. Bancos antigos ganham as colunas no `run_migrations` (índice parcial do hash nos pendentes) | testes `campos_do_tipo_canonico_vao_e_voltam` e `banco_antigo_ganha_as_colunas_novas`; 22 de 22 no crate. Rust: ok |
| 15.2 | Migrar `zylos-hitl` | ✅ | #77 | `zylos-approval/src/politica.rs`: `hash_equivalencia` (SHA-256, tira campos voláteis, ordena chaves), `Nivel` (segurança > equipe > pessoal > revisão automática > padrão), `decidir`, `Resultado` tri-estado, `resultado_http`, `erro_permanente`. `crates/zylos-hitl` saiu do workspace (não tinha usuários) | 5 testes do módulo (hash estável, ordem dos níveis, sem regra vai para pessoa, tri-estado). Rust: ok |
| 15.3 | Migrar `zylos-live-comm::approval` | ✅ | #77 | `approval.rs` virou só `aprovacao_criada(&ApprovalRequest)` e `aprovacao_decidida`, no formato que o cockpit já lê (`ApprovalRequested`, `ApprovalResolved`). Saíram o store em memória, a rota `/approval/resolve` do roteador SSE e o estado em tupla do SSE e do WS | 2 testes dos eventos; testes de SSE e WS sem o store. Rust: ok |
| 15.4 | Uma rota | ✅ | #77, #79 | `GET /aprovacoes?estado=`, `GET /aprovacoes/:id`, `POST /aprovacoes/:id/decidir {decisao, motivo, lembrar}` (admin; `decidido_por` vem do token; decisão com compare-and-set, 409 na segunda, 410 se expirou). Antigas com `Deprecation` e `Link`: `GET /approvals`, `POST /approvals/resolve`, `POST /approval/resolve` (agora no store SQLite) e `POST /execucoes/:id/decidir`. Cockpit (painel HITL e triagem) já usa as novas. #79: as remediações do Sentinela que esperam uma pessoa viram pedidos na caixa única (bot `sentinel`, categoria `deploy` ou `send_message`); decidir em `/aprovacoes/:id/decidir` (ou expirar) decide no gate e executa. `POST /sentinel/remediations/:id/approve\|reject` viraram aliases com `Deprecation` e `Link` para o pedido, e fecham o pedido na caixa; `GET /sentinel/remediations` traz o mapa `aprovacoes`, e o painel do Sentinela no cockpit decide pela rota única | 3 testes de rota (lista, detalhe, decidir, conflito, negar com motivo, aliases com cabeçalhos), teste do `rota_admin`, 2 testes do cockpit. Rust: ok. #79: 2 testes do Sentinela (remediação vira pedido e decidir executa; rota antiga fecha o pedido com cabeçalhos), 1 de rota (decidir o pedido do Sentinela executa a remediação), 1 do cockpit. Rust: ok |
| 15.5 | Regras lembradas | ✅ | #79 | `zylos-approval/src/regras.rs` e `store.rs`: regra com escopo (um bot ou todos, `bot_id = "*"`), alvo (pares que os argumentos precisam ter, ex. `{"repo":"zylos-next"}`), validade (`expira_em`) e criador; revogar marca `revogada_em`/`revogada_por` e mantém o histórico. `POST /aprovacoes/:id/decidir` aceita `lembrar: bot\|sempre`, `alvo` e `validade_dias`; `GET /aprovacoes/regras[?historico=true]`, `POST /aprovacoes/regras/:id/revogar` (admin, autor do token). `/approvals/rules*` viraram aliases com `Deprecation`, e a caixa das execuções usa o alvo com os argumentos da chamada | 3 testes do store (alvo, validade, revogação e reativação, todos os bots, vencida), 1 do alvo, 3 de rota (cria com alvo e validade, aprova só o alvo, revoga, histórico, "sempre", aliases). Rust: ok |
| 15.6 | Expiração e escalonamento | ✅ | #79 | `[aprovacao] prazo_minutos` e `ao_expirar = "negar"\|"parar"` no bot (`zylos-pensar/src/bots.rs`); a caixa grava `expires_at`. A vigia do gateway (`ApprovalsState::iniciar_vigia`, a cada `ZYLOS_APROVACAO_VIGIA_MS`, padrão 5 s) manda `ApprovalReminder` na metade do prazo (uma vez, coluna `lembrete_em`) e, no fim, marca `expired` com "negado por tempo", publica `ApprovalTimeout` e `ApprovalResolved`, e avisa a execução: com `negar` ela recebe a recusa e segue, com `parar` é cancelada. Sobrevive a reinício (o prazo está no banco, não numa tarefa por pedido). Cockpit mostra o lembrete como toast de aviso. `ApprovalStore` em memória usa uma conexão só (antes cada conexão via um banco vazio) | 1 teste do store (lembrete na metade e expira uma vez), 2 da ponte (prazo vira `expires_at`, `parar` cancela, sem política só nega), 1 de rota (lembrete, timeout e resolvido em ordem), 1 do cockpit. Rust: ok |
| 15.7 | Aprovação em lote e por equivalência | ✅ | #79 | `ApprovalStore::grupos_pendentes` e `pendentes_equivalentes`; `GET /aprovacoes/grupos` e `POST /aprovacoes/grupos/:hash/decidir` (admin, mesmo corpo da decisão única; cada pedido recebe evento e aviso à execução; um que outro canal decidiu no meio vai para `falhas`). A caixa das execuções calcula o hash só com bot, ferramentas e argumentos (sem execução e tarefa). O Inbox do cockpit junta os iguais e mostra "N pedidos iguais" com o botão "Aprovar os N" | 1 teste do store (agrupa, ordem das chaves não importa, decidido sai do grupo), 1 da caixa (mesma chamada em execuções diferentes tem o mesmo hash), 1 de rota (lista grupos, aprova os 3, eventos por pedido, 404 e 400), 1 do cockpit, assert do `rota_admin`. Clippy do cockpit em wasm32. Rust: ok |
| 15.8 | Aprovação fora do cockpit | ✅ | (PR seguinte ao #80) | Vínculo obrigatório: `vinculos.rs` (código de 8 letras, 10 min, uso único, só o SHA-256 no banco `ZYLOS_VINCULOS_DB`; `POST /canais/vinculos/codigo`, `GET /canais/vinculos`, `DELETE /canais/vinculos/:canal/:usuario`) e `/vincular CÓDIGO` no canal. Sem vínculo, o Telegram e o webhook não começam tarefa nem decidem; vinculada, a conta age com o tenant, o dono e os papéis de quem pediu o código (aprovar pede `pode_aprovar`, começar e responder pedem `pode_executar`, e a execução precisa ser do mesmo tenant); quem decide fica registrado como o dono, não mais `telegram:<id>`; as tarefas do canal nascem no tenant da pessoa (antes sempre no local). Botões inline Aprovar/Recusar: o `callback_data` agora é conferido, e o botão de mensagem antiga não decide a aprovação pendente atual (achado na auditoria). Link assinado: `link_assinado.rs` (HMAC-SHA256 com `ZYLOS_LINKS_SEGREDO` ou chave aleatória em `~/.zylos/links.chave`, 0600), `POST /aprovacoes/:id/link` (rota de decisão: admin com login, loopback no modo local) devolve `url` (`ZYLOS_URL_PUBLICA`) e vale até o pedido vencer, no máximo 24 h; `GET /aprovacoes/link/:token` (público, a assinatura é a autorização) só mostra o pedido com HTML escapado, e o `POST` do formulário decide uma vez (409 depois). Auditoria registra `aprovacao.criar_link` e `aprovacao.decidir_link` com o dono do link, sem o token. CLI `zylos canais vincular\|vinculos\|desvincular\|link`; no cockpit (e no desktop), aba Tokens, botão "Vincular Telegram" com a lista de vínculos e "Desvincular" (pedido do Victor). O envio do e-mail em si fica com quem manda (não há SMTP no zylos); o link é o que vai nele. Testes `codigo_vincula_uma_vez_e_carrega_a_identidade`, `codigo_vencido_nao_vincula_e_ha_limite`, `assina_confere_e_recusa_adulterado_ou_vencido`, `chave_fica_no_arquivo_e_e_reaproveitada`, `link_assinado_decide_uma_vez`, e os de `tests/canais_api.rs` (sem vínculo nada roda; código errado; outra pessoa no mesmo chat não decide; botão repetido não decide) | gateway (lib e todos os binários) e zylos-cli verdes, clippy e fmt limpos. Rust: ok |
| 15.9 | Remover `zylos-task-durability/approval_hash.rs` duplicado | ✅ | #77 | arquivo removido, `blake3` saiu do crate; o hash é `zylos_approval::politica::hash_equivalencia` | 28 de 28 testes do crate. Rust: ok |

**Aceite da fase F15** (auditoria com build, testes e execução real):

- [x] Um só `struct ApprovalRequest` (teste de arquitetura `crates/zylos-approval/tests/arquitetura.rs`; o do cockpit virou `PedidoNaTela`)
- [ ] Uma fila e aliases antigos com cabeçalho Deprecation
- [ ] Contador de pendentes igual no cockpit, CLI e desktop

### F16 — Identidade e isolamento por tenant

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 16.1 | Migração do banco de execuções | ✅ | lote 1 | `duravel.rs`: `user_version = 2`, colunas `tenant` (padrão `local`) e `dono` (padrão `local:dono`), índice `execucoes_tenant (tenant, criada_em)`, `carregar_do_tenant`. `Execucao` ganhou `tenant` e `dono` (serde com padrão local). Fixture `crates/zylos-agente/tests/fixtures/execucoes_v1.db` gerada pelo código v1; teste `banco_v1_de_verdade_migra_para_v2_sem_perder_nada` (execução, eventos e checkpoint preservados, migra uma vez só) e `cada_tenant_ve_so_as_suas` | build, 35 testes do zylos-agente, clippy e doc ok. Rust: ok |
| 16.2 | Extrator único de identidade | ✅ | lote 1 | `apps/zylos-gateway/src/identidade.rs`: `Identidade { tenant, dono, papeis }` com `FromRequestParts` (sem ela, 401), papéis `dono_tenant`, `admin`, `operador`, `aprovador`, `leitor` (aceita os nomes antigos em inglês), dono `tenant:sub`. `exigir_auth` põe a identidade do token ou a do modo local em todo pedido `/api/v1` não público. Regra única: ler = mesmo tenant; alterar = mesmo tenant e (papel amplo ou o próprio dono); executar = operador ou papel amplo. Lote 2: `tests/rotas_com_identidade.rs` lê os módulos, acha cada handler de `.route(...)` e falha se ele não pede `Identidade` e não está em `tests/rotas_sem_identidade.txt` (com motivo), ou se um da lista passou a pedir | 2 testes de unidade + teste de integração com JWT real + teste do roteador (lista com 173 handlers que faltam, o trabalho que resta do 16.3). Rust: ok |
| 16.3 | Filtro em todas as stores | ✅ | lotes 1 a 10 (#80) | Execuções feitas: lista filtrada por tenant; `GET`, cancelar, decidir, responder e bifurcar dão 404 para outro tenant e 403 para quem não pode alterar; executar e o run do AG-UI gravam o tenant e o dono de quem pediu; subagente herda o dono da execução pai; bifurcação fica com quem bifurcou. Teste `outro_tenant_nao_ve_nem_mexe_nas_execucoes` (JWT real: leitor e admin de outro tenant listam vazio e levam 404 em tudo; leitor do mesmo tenant vê mas não cancela nem executa). Lote 2: threads (colunas `tenant`/`dono` por `colunas_de_tenant`, posição por tenant, 404/403), fluxos (os do tenant local ficam onde estavam, os outros em `.tenants/<tenant>/` com nome seguro `pasta_do_tenant`; o mesmo id pode existir em dois tenants; dono em `<id>/dono`; agenda percorre todos os tenants), documentos (um índice por tenant), rastreamentos (`dono.json` na pasta; importar rastreio para documentos só de um rastreamento visível) e rastro/custos (só execuções visíveis). Testes `cada_tenant_ve_e_mexe_so_nas_suas_threads` e `cada_tenant_tem_os_seus_fluxos` (JWT real, tenant `../outra` não sai da pasta). Lote 3: aprovações (pedidos com `tenant`/`dono`; lista, grupos, histórico e auto-resolvidos filtrados; regras com `tenant` e `UNIQUE(tenant, ...)`, migração que leva as regras antigas para o tenant local; regra de um tenant não aprova pedido de outro; decidir pede `pode_aprovar`, leitor leva 403, outro tenant 404). Testes `cada_tenant_ve_os_seus_pedidos_e_as_suas_regras`, `regras_antigas_ficam_no_tenant_local` e `outro_tenant_nao_ve_nem_decide_aprovacoes`. Lote 4: Spaces (coluna `tenant`, nome único por tenant com migração, o "Geral" é de todos e só o tenant local mexe nele), memória (namespaces `t:<tenant>/` fora do local; filtro por prefixo exato no `MemoryQuery`, sem curinga de LIKE; estatística só do tenant), arquivos (`.tenants/<tenant>/` com nome seguro; anexo de execução só dos arquivos do tenant) e goals (sem tenant nem escrita no GoalStore: são do tenant local, outro tenant vê vazio e 404). Testes `cada_tenant_ve_e_mexe_so_nos_seus_spaces`, `spaces_antigos_ficam_no_tenant_local`, `cada_tenant_ve_so_as_suas_notas`, `cada_tenant_tem_os_seus_arquivos` (tenant `../fora` não sai da raiz) e `outro_tenant_nao_ve_os_goals_do_local`. Lote 5: datasets e experimentos (`.tenants/<tenant>/` na pasta de avaliações; as execuções do experimento nascem no tenant e no dono de quem pediu; caso a partir de execução só de execução visível) e bots (os bots e provedores são da instalação: todo tenant lista e pergunta com papel que executa, a Frota conta por tenant; cadastrar provedor, trocar o padrão e varrer a rede pedem `administra_a_instalacao`, dono ou admin do tenant local). Testes `cada_tenant_tem_os_seus_datasets` e `frota_e_por_tenant_e_provedores_sao_da_instalacao`. Lote 6: empresas de agentes (`.tenants/<tenant>/` com o nome do tenant guardado; dono por empresa; trocar e apagar pedem poder alterar, decidir pede papel que aprova; as execuções das tarefas, metas, votações e debates nascem no tenant de quem pediu; o pulso agendado percorre todos os tenants e trabalha em nome do dono da empresa; instalar persona pede `administra_a_instalacao`). Teste `cada_tenant_tem_as_suas_empresas`. Lote 7: rotas da instalação com o extrator `IdentidadeAdmin` (401 sem identidade, 403 para quem não é dono ou admin do tenant local): segurança do Hermes, Hermes (despacho, eventos, desktop, funcionários, evolução de skills), Sentinel, SOAR, federação, integrações, pareamento de celular (confirmar o código só pede identidade: o código é o segredo), servidores MCP e gravação de contratos de skills; catálogos (ferramentas, busca, executores, contratos, personalidades) só pedem identidade. Testes `rota_da_instalacao_so_para_quem_a_administra` e `admin_de_outro_tenant_nao_ve_a_federacao`. Lote 8: painel do desktop (o SSE só conta as execuções do tenant), falhas e swarm (agentes, subagentes, topologia: da instalação, `IdentidadeAdmin`) e reações (fora do tenant local a mensagem vira `t:<tenant>/<id>` e quem reage é o dono do token). Teste `reacao_de_outro_tenant_fica_separada`. Lote 9: canais de chat (nome do canal com prefixo `t:<tenant em hex>:` fora do local, então não colide nem com maiúsculas; outro tenant leva 404; autor e membro são o dono do token; leitor não escreve), analytics, livro de evidências (a chave pública só pede identidade), servidor MCP e orquestração ficam com `IdentidadeAdmin`; a visão do computador pede identidade e segue com as regras próprias dela (papel admin e dono da concessão). `administra_a_instalacao` aceita também o tenant de `ZYLOS_TENANT_INSTALACAO`, para quem usa login. Teste `cada_tenant_tem_os_seus_canais`. Lote 10: documentos CRDT (`t:<tenant em hex>:<doc>` fora do local, no WebSocket e no REST; o local não alcança os `t:`; GC da instalação), webhook dos canais (da instalação: `IdentidadeAdmin` além do segredo) e fluxos (os nós `agente` rodam como quem pediu; agenda e webhook do fluxo rodam no tenant e em nome do dono do fluxo; a agenda acha cada tenant pelo nome guardado na pasta). Testes `cada_tenant_ve_so_os_seus_documentos` e a agenda em `cada_tenant_tem_os_seus_fluxos`. Agora toda rota pede identidade; ficam em `tests/rotas_sem_identidade.txt` só as 6 que não leem dados de tenant (login, refresh, registro, logout, esquemas e validação de fluxo) | gateway (lib e 25 binários), zylos-approval e zylos-memory-sync verdes, clippy limpo. Rust: ok |
| 16.4 | Arquivos por tenant | ✅ | lote 11 (#80) | `ExecucoesState::espacos_do_tenant`: o tenant local segue em `<espacos>/<execução>`; os outros em `<espacos>/.tenants/<pasta_do_tenant>/<execução>` (desvio consciente do caminho `~/.zylos/tenants/<tenant>/espacos/` do plano, para seguir o padrão `.tenants/` das outras stores e não mover pastas antigas). Executar, retomar e bifurcar montam o agente com a raiz do tenant da execução; os nós `ferramenta` dos fluxos usam a raiz do tenant de quem roda o fluxo. O caminho canônico já era preso na raiz da execução (`arquivos::resolver`). Achado na auditoria: o `runId` do AG-UI aceitava `..` e `.tenants`, que viravam a pasta da execução fora do espaço (ou na raiz dos outros tenants); agora o id começa com letra ou dígito. Testes `espaco_da_execucao_fica_no_tenant` (JWT real, anexo da acme cai em `.tenants/acme/<id>`, tenant `../fora` não sai da raiz) e `id_de_execucao_nao_vira_pasta_fora_do_espaco` | gateway (lib e todos os binários) verde, clippy e fmt limpos. Rust: ok |
| 16.5 | Cofre por tenant | ✅ | lote 12 (#80) | `apps/zylos-gateway/src/cofre_tenant.rs`: um cofre `zylos-vault` por tenant (`<cofres>/<pasta_do_tenant>.db`, AES-256-GCM), senha derivada por HMAC-SHA256 da senha da instalação e do tenant (vetor da RFC 4231 no teste; o cofre de um tenant não abre com a senha de outro). `GET /cofre` (só nomes), `PUT /cofre/:nome` e `DELETE /cofre/:nome` (dono ou admin do tenant; nome como variável de ambiente, sem `ZYLOS_`). Na execução: `zylos_pensar::preparar_com_cofre`/`preparar_alvo_com_cofre` põem a chave do cofre do tenant à frente da da instalação (mesmas recusas de `${...}`); fora do tenant local, as ferramentas `integracoes.*` da instalação saem e entram as feitas com os tokens do cofre do tenant; os valores do cofre entram no egress da execução; o juiz das avaliações usa o cofre de quem pediu. Achado na auditoria: antes, qualquer tenant usava o Slack, o Notion e o Linear do dono da máquina. Docs em `docs/agente.md` (cofre e `ZYLOS_TENANT_INSTALACAO`). Testes `cada_tenant_usa_as_chaves_do_seu_cofre` (JWT real, provedor falso confere a chave sem devolvê-la, outro tenant não vê nem usa), `integracoes_da_instalacao_nao_valem_para_outro_tenant`, `cada_tenant_tem_cofre_e_senha_proprios`, `hmac_bate_com_o_vetor_da_rfc_4231`, `nomes_aceitos` e `cofre_do_tenant_vence_a_chave_da_instalacao` (zylos-pensar) | gateway (lib e todos os binários) e zylos-pensar verdes, clippy, fmt e doc limpos. Rust: ok |
| 16.6 | Tokens pessoais | ✅ | lote 13 (#80) | `apps/zylos-gateway/src/tokens_pessoais.rs`: `POST /tokens {nome, escopos, papeis, expira_em_dias}` devolve `zyl_pat_<id>_<segredo>` uma vez (só o SHA-256 no banco `~/.zylos/tokens.db`, comparação em tempo constante, até 50 ativos por pessoa, validade de 1 a 365 dias), `GET /tokens` (os seus; dono/admin veem os do tenant) e `DELETE /tokens/:id` (404 para outro tenant, 403 para quem não pode alterar). `exigir_auth` aceita o token pessoal quando há login: vira as mesmas claims e a mesma `Identidade` de quem criou, papéis no máximo os dele; escopo `ler` só faz `GET`/`HEAD`; token pessoal não cria token. CLI: `zylos-cli login` (lê da entrada padrão, confere no gateway, grava `~/.zylos/cli.toml` com modo 0600) e `logout`; o token guardado vale quando não há `--token` nem `ZYLOS_TOKEN`. Cockpit: aba "Tokens e cofre" (criar, ver uma vez, revogar; guardar e apagar chaves do cofre do 16.5). Desvio: o `login` não abre o navegador; pede o token criado no cockpit. Testes `tokens_pessoais_com_escopo_e_revogacao` (JWT real e tokens pessoais), `token_vale_uma_vez_guardado_so_o_hash_e_vence` (o segredo não aparece no arquivo do banco), `guarda_e_le_o_token` (CLI) e `validade_em_palavras`/`escopos` (cockpit) | gateway (lib e todos os binários), zylos-cli, cockpit (lib e wasm32) e xtask verdes, clippy e fmt limpos. Rust: ok |
| 16.7 | Cotas por tenant | ✅ | lote 14 (#80) | `apps/zylos-gateway/src/cotas.rs`: `max_simultaneas` (execuções de topo pendentes ou rodando; subagente não ocupa vaga, para não travar quem delega) e `max_custo_diario_usd` (soma do custo das execuções do tenant criadas hoje, UTC, subagentes incluídos; o que sobra vira o teto de custo da execução nova). Conferida em `iniciar`, que cobre bots, AG-UI, fluxos, orquestração, empresas e experimentos, sob uma trava junto com a entrada no mapa (duas ao mesmo tempo não passam juntas). 429 `cota-do-tenant` com o motivo. Padrão por `ZYLOS_COTA_SIMULTANEAS`/`ZYLOS_COTA_CUSTO_DIARIO_USD`; por tenant com `PUT /cotas/:tenant` (`IdentidadeAdmin`, guardado em `~/.zylos/cotas.json`); `GET /cotas` mostra cota e uso do próprio tenant. Desvio: o plano citava `rate_limit.rs`/`precos.rs`; a cota ficou num módulo próprio que usa o custo já calculado pelos preços. Testes `cota_do_tenant_segura_execucoes_e_custo` (JWT real: segunda execução da acme leva 429 enquanto a primeira roda, outro tenant não divide a vaga, admin do tenant não muda a cota, teto de custo aplicado e execução seguinte recusada), `conferir_simultaneas_e_custo` e `cota_do_tenant_vence_o_padrao_e_fica_no_arquivo` | gateway (lib e todos os binários) verde, clippy e fmt limpos. Rust: ok |
| 16.8 | Auditoria de acesso | ✅ | lote 15 (#80) | O `zylos-audit-log` (antes órfão) ganhou `acesso.rs` (`AcessoStore`: tenant, ator, ação, alvo, status, sucesso, data; só isso, nunca corpo nem segredo). No gateway, `auditoria.rs`: middleware `auditar` por dentro do `exigir_auth` registra criar e revogar token pessoal, decisões de aprovação (as cinco rotas, nova e antigas), revogação de regra, cofre e cotas, inclusive as tentativas negadas (403/404); o login se registra no handler, com sucesso e falha. `GET /auditoria` (dono ou admin do tenant; `?todos=1` só para quem administra a instalação). Banco em `~/.zylos/auditoria.db` (`ZYLOS_AUDITORIA_DB`), aberto no primeiro uso. Execução real do binário no modo local sem configuração: health, execuções, cofre, cotas, tokens e auditoria respondem 200; guardar no cofre aparece na auditoria como `local:dono`. Testes `auditoria_registra_acessos_por_tenant` (JWT real e login com bootstrap: falha e sucesso, negação do operador, nada do valor guardado no banco, outro tenant não vê), `so_pedidos_que_mudam_acesso` e `registra_e_filtra_por_tenant` (zylos-audit-log). Achado no CI do #80: duas lojas migrando o mesmo SQLite ao mesmo tempo davam `duplicate column name: tenant` nos testes e2e; `colunas_de_tenant` agora aceita a coluna criada pela outra (teste `migrar_ao_mesmo_tempo_nao_falha`, 8 conexões). Também no CI (Windows): o teste `token_vale_uma_vez_guardado_so_o_hash_e_vence` falhava 1 vez em 16, quando o segredo já terminava em `0` e o "token errado" saía igual ao certo; agora troca o último dígito sempre por outro | gateway (lib e todos os binários) e zylos-audit-log verdes, clippy, fmt e doc limpos. Rust: ok |
| 16.9 | Eventos SSE filtrados | ✅ | lote 1 | `agui_api.rs::get_eventos` usa `execucoes_api::visivel`: execução de outro tenant dá 404 no `/execucoes/:id/eventos` | coberto por `outro_tenant_nao_ve_nem_mexe_nas_execucoes`. Rust: ok |
| 16.10 | Achados das auditorias pós-merge | ✅ | #82 | Quatro rodadas de leitura de código e uma auditoria independente feita por um agente que não escreveu o código (`/mnt/project-files/auditorias/f16-audit.md`: 4 altos, 5 médios, 5 baixos). **Visão do computador:** sessão com tenant (`TenantDasSessoes`, o mesmo mapa na API e no relay); outro tenant leva 404 em tudo e no WebSocket; WebSocket de sessão inexistente é recusado (não cria canal); teto de 8 sessões por tenant (`ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT`); a sessão local (a tela desta máquina) só para quem administra a instalação (criar, foto, controle) e a captura local só publica nas sessões do tenant da instalação. **Barramento:** `/events` e `/ws` do zylos-live-comm (sem tenant) só para quem administra a instalação; catálogo de skills lê com identidade e `/eval/run` é da instalação (`rotas_do_barramento`); `/phase2/*` é da instalação; a tarefa de repasse do `/ws` é abortada ao fechar. **Ferramentas do agente:** `Contexto.tenant`; memória fora do local em `t:<tenant>/<bot>`; documentos do índice do tenant; fora do tenant da instalação saem `navegador.*`, `computador.*`, `mobile.*`, `mcp.*`; o nó `ferramenta` dos fluxos usa o mesmo registro; bot com pasta fixa só na instalação; `/bots/:nome/perguntar` (chaves da instalação, sem cota) só na instalação. **Execuções e cota:** id escolhido pelo cliente que já existe no banco dá 409 e o banco recusa gravar por cima de outro tenant (`ErroBanco::OutroTenant`); a cota diária soma também as execuções de hoje que saíram da memória. **Login e tokens:** token pessoal criado no modo local não vale com login; token só-leitura não abre WebSocket que escreve (tela, CRDT); sem `ZYLOS_AUTH_SECRET` o gateway recusa pedido que não vem do loopback (`ZYLOS_SEM_LOGIN_NA_REDE=1` para quem sabe o que faz; docker-compose passa o segredo); rate limit usa o último endereço do `X-Forwarded-For` e só quando o pedido vem do proxy. **Outros:** canal `T:` barrado; parear dispositivo só a instalação; histórico de conversa do canal por tenant; daemon `POST /soar/events` com `ZYLOS_DAEMON_TOKEN`. **Teste de rotas** varre todos os crates e apps. Testes novos: `sessoes_sao_do_tenant_de_quem_criou`, `cada_tenant_tem_teto_de_sessoes`, `websocket_de_sessao_que_nao_existe_nao_cria_canal`, `mesmo_sub_em_outro_tenant_nao_e_o_mesmo_dono`, `eventos_e_skills_da_instalacao`, `outro_tenant_nao_usa_as_ferramentas_da_maquina_nem_os_documentos_do_local`, `memoria_e_por_tenant_e_bot`, `id_de_outro_tenant_nao_sobrescreve_a_execucao`, `xff_vale_so_do_proxy_e_so_o_ultimo_endereco`, `token_do_modo_local_nao_vale_depois_do_login`, `banco_antigo_marca_os_tokens_do_modo_local`, `post_local_sem_token_ou_com_token_errado_e_recusado`; `sem_segredo_rotas_comuns_abertas_e_aprovacao_so_do_loopback` e `tokens_pessoais_com_escopo_e_revogacao` ampliados | gateway (lib e todos os binários), zylos-agente, zylos-ferramentas, zylos-live-comm, zylos-daemon e zylos-e2e verdes, clippy e fmt limpos. Rust: ok |
| 16.11 | Restos da auditoria (tetos e ciclo de vida) | ✅ | #82 | O mapa de execuções em memória tira primeiro as do tenant que mais o ocupa (`quem_lota_o_mapa_empurra_as_proprias_execucoes`); cota de espaço dos arquivos por tenant, sem contar a `.tenants/` dos outros (`ZYLOS_ARQUIVOS_MAX_MB_POR_TENANT`, padrão 1024; `cada_tenant_tem_cota_de_espaco`); teto de rastreamentos rodando por tenant (`ZYLOS_RASTREIOS_POR_TENANT`, padrão 4; `cada_tenant_tem_teto_de_rastreamentos`); teto de documentos CRDT por tenant (`ZYLOS_CRDT_DOCS_POR_TENANT`, padrão 200; `cada_tenant_tem_teto_de_documentos`); execuções paradas esperando uma pessoa contam na cota de simultâneas. Ciclo de vida: streams SSE conferem o token a cada 30 s e acabam no logout ou no vencimento (`stream_sse_acaba_quando_o_token_e_revogado`); a conexão CRDT aberta também (`logout_derruba_a_conexao_crdt_aberta`); o token pessoal guarda a sessão de login que o criou (coluna `origem` = `jti`) e o logout dela o apaga (`logout_derruba_os_tokens_pessoais_da_sessao`). Desvio: papéis do token pessoal seguem congelados até ele vencer ou a sessão sair, porque não há cadastro de usuários onde um papel mude (`register` responde 501) | gateway (lib e todos os binários) e zylos-live-comm verdes, clippy e fmt limpos. Rust: ok |

**Aceite da fase F16** (auditoria com build, testes e execução real):

- [x] Viewer de outro tenant lista execuções vazias (lote 1, teste com JWT real)
- [x] Nenhuma rota de dados sem Identidade (lote 10: `tests/rotas_sem_identidade.txt` só com as 6 rotas que não leem dados de tenant: login, refresh, registro, logout, esquemas e validação de fluxo)
- [x] Modo local sem login funciona sem configuração (lote 15: binário real com `HOME` vazio e só `ZYLOS_LISTEN`; health, execuções, cofre, cotas, tokens e auditoria respondem, e o cofre grava e aparece na auditoria)

### F17 — Executar código sem Docker

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 17.1 | Trait `Executor` | ✅ | #60 | `crates/zylos-sandbox/src/executor.rs`: `Executor`, `Capacidades`, `Isolamento`, `Escada` | teste `escolhe_o_primeiro_disponivel_que_entende_a_linguagem`; escada real usada por `codigo.executar`. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.2 | Docker e Podman | ✅ | #60 | `executor_conteiner.rs`: Docker (bollard, rootfs só leitura, `/tmp` tmpfs, `cap_drop ALL`, `no-new-privileges`, recusa modo de contêineres Windows) e Podman (CLI, mesmos limites) | `tests/executores.rs`: **12 casos ok no Docker e 12 no Podman** (dockerd e podman reais no contêiner da sessão). local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.3 | Executor WASM com Python | ✅ | #60 | `executor_wasm.rs`: CPython 3.12 WASI (VMware Wasm Labs, SHA-256 `e5dc5a39…`), download sob demanda para `~/.zylos/runtimes`, cache `.cwasm`, `/work` pré-aberto, memória por `StoreLimits`, tempo por epoch | **12 casos ok no WASM**; hash errado recusado (`hash_errado_e_recusado`); 1ª execução 74 s (debug, compila), seguintes 8 s com cache. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.4 | Executor WASM com JavaScript | ✅ | #60 | QuickJS-ng 0.10.1 WASI (MIT, SHA-256 `7612b78d…`), `qjs --std` | casos 10 e 11 (console.log, loop cortado) ok no WASM. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.5 | Ferramenta `codigo.executar_wasm` | ✅ | #60 | `codigo.executar_wasm`: programa WASI (`_start`, argv) ou função exportada com tipos lidos do módulo; caminho resolvido dentro do espaço | teste `executar_wasm_funcao_e_programa` (soma 2+40=42, fd_write, fuga `../` recusada). local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.6 | Executor WSL2 | ✅ | #60, #63 | `executor_wsl.rs` + `zylos-cli sandbox preparar-wsl` (Alpine 3.20.3, `wsl.conf` sem automount e sem interop, `unshare --mount --net`, `setpriv`, `prlimit`); ferramenta própria `codigo.executar_wsl` com efeito escrita externa (pede aprovação); #63: morte por SIGKILL (o `wsl.exe` devolve 9, não 137) e WSL no `tests/executores.rs` | **auditado no Windows real do Victor** (WSL 2.0 / 3.0.5, kernel 6.18): `preparar-wsl` em 5,6 s (tar conferido com o .sha256 oficial), `doutor` antes "não existe" e depois "pronta"; isolamento 6/6 (Python e Node 42; sem drvfs em `/mnt/c`; interop bloqueado mesmo como root; só `lo` no namespace, `SEM_REDE`; uid 1000 sem capabilities, NoNewPrivs). A auditoria achou o bug do loop infinito voltar `morto: false`; corrigido no #63 e conferido no mesmo PC: **wsl 12 casos ok e wasm 12 casos ok** em `tests/executores.rs`, loops de Python e JS voltam `codigo_saida 9, morto: true` em 2,1 s. Risco baixo anotado: `/mnt/wsl` visível (sockets do Docker Desktop recusam uid 1000 com EACCES). Rust: ok |
| 17.7 | Escolha e aviso | ✅ | #60 | resultado diz `executor: …`; `import numpy` só com WASM → erro claro com o que fazer; `ModuleNotFoundError` ganha dica; Bash sem executor → motivo de cada um | `wasm_explica_o_que_nao_roda`, `media_com_python_sem_docker`. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.8 | Diagnóstico | ✅ | #60 | `zylos-cli doutor` (texto e `--format json`), `GET /api/v1/sistema/executores` | rodados de verdade: doutor listou docker/podman/wsl/wasm com motivo e como ligar; rota respondeu no gateway em 127.0.0.1:18080. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.9 | Arquivos de entrada e saída | ✅ | #60 | artefatos iguais para todos os executores (`retrato` antes/depois), `ZYLOS_CODIGO_MAX_ARTEFATO_MB`, nada sobra em `.zylos/` | caso 3 dos 12 em cada executor e verificação de sobras; `media.txt` volta como artefato. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.10 | Sandbox nativo no Windows (item 32.5 do F32) | ✅ | #96 | `nativo_windows.rs`: AppContainer `zylos.sandbox` sem capacidades de rede, SID de capacidade por pasta (`zylos-espaco-<sha256>`) com ACE de escrita, RX do pacote só nas pastas do interpretador que não são legíveis por ALL APPLICATION PACKAGES, Job Object (KILL_ON_JOB_CLOSE, memória do job, 32 processos, UI restrita) mais vigia do working set dos processos do job a cada 45 ms (o JOB_MEMORY não conta seções compartilhadas do pagefile), DACL nula preservada, ACE só de herança ignorada, `CreateProcessW` suspenso com HANDLE_LIST, `TerminateJobObject` sempre no fim; Node com `--preserve-symlinks` (o `realpath` faz `lstat` em `C:\` e o AppContainer dá EPERM) | **PC do Victor (Windows 11, Python 3.14 em `C:\Python314`, Node 24)**: rodadas 5 a 9 (a 9 no último commit, 004249b) com **12 casos do F17 ok no nativo e no WASM** e **7 de 7 fugas ok** (arquivo fora da pasta, pasta de outro agente, TCP para `127.0.0.1`/1.1.1.1/8.8.8.8, UDP para `127.0.0.1` e DNS para 1.1.1.1, segredo do ambiente, processo sobrevivente, fork bomb). Achados no PC: Python instalado para todos fora de Program Files precisa de RX para S-1-15-2-1 (Victor rodou `icacls`; o executor concede na pasta quando pode); dentro do AppContainer o `sendto` UDP **retorna sucesso** mas o pacote some, por isso o teste confere no host que nada chegou. No runner hospedado do GitHub (Windows Server) o datagrama UDP para `127.0.0.1` **chega**: o teste de fumaça confere UDP pelo lado do host e desliga o nativo ali (falha fechada), por isso o job hospedado não exige o nativo. Revisão por juiz diferente e auditoria isolada: achados corrigidos (link em `.zylos`, raiz de leitura nunca é a pasta pessoal ou o disco, sonda do Python isolada, memória somada de vários processos). Rust: ok |
| 17.11 | Sandbox nativo no Linux | ✅ | #96 | `nativo_linux.rs`: Landlock por syscalls (sem `/proc`, que vazaria o ambiente de outros processos), seccomp em BPF escrito à mão (sem sockets de rede, sem `ptrace`, `kill` só no próprio grupo), `/dev` reduzido a null/zero/urandom/random/full, seccomp também nega memfd, IPC SysV, setpriority, xattr, chown e CLONE_PARENT, prlimit/sched_* só para o próprio processo, chmod vira sucesso falso, `close_range` dos descritores herdados, vigia de RSS do grupo a cada ~45 ms, rlimits, `setsid`, `PDEATHSIG`, `NO_NEW_PRIVS`, `killpg` antes de colher; Node ganha 768 MB de folga no `RLIMIT_DATA` (o Node 24 reserva ~600 MB de endereço virtual antes de rodar) | local (Linux) e CI `sandbox-nativo (ubuntu-latest)` (verde no commit 004249b): 12 casos do F17 no nativo + 7 fugas + memória somada, processos alheios, link em `.zylos` e filho que sai do grupo + testes de unidade; Node 24 reproduzido localmente com `ulimit -d`. Rust: ok |
| 17.12 | Sandbox nativo no macOS | ✅ | #96 | `nativo_macos.rs`: `sandbox-exec` com perfil SBPL gerado (`deny default`, leitura do sistema e do interpretador, escrita só na pasta, `deny network*`); memória medida pelo zylos (`phys_footprint` de cada processo acompanhado, `proc_listpgrppids` + `proc_listchildpids` + `proc_pid_rusage`; todo descendente visto morre no fim, mesmo após `setsid`), `RLIMIT_NPROC` relativo aos processos já abertos do usuário porque o macOS ignora `RLIMIT_DATA`/`RLIMIT_AS` | CI `sandbox-nativo (macos-latest)`: 12 casos do F17 no nativo + 7 fugas + memória somada, link em `.zylos` e filho que sai do grupo (verde no commit 004249b). Rust: ok |
| 17.13 | Sandbox aquecida por conversa (medir antes) | ⬜ | | | |

**Aceite da fase F17** (auditoria com build, testes e execução real):

- [ ] Windows sem Docker: "média com Python" funciona de ponta a ponta — gateway real só com WASM (`ZYLOS_CODIGO_EXECUTORES=wasm`) + bot com provedor falso: "calcule a média…" → `executor: wasm`, `media = 18`, runtime baixado na hora; no Windows, o job `executores-windows` roda os casos sem Docker. **Falta no desktop** (depende do F19)
- [x] `zylos-cli doutor` explica cada executor — rodado: motivo e "como ligar" para cada um (#60)

### F18 — Estado persistente e gateway servindo o cockpit

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 18.1 | Diretório de dados único | ✅ | #82 | `zylos_pensar::casa_zylos` lê `ZYLOS_DADOS` primeiro (padrão `~/.zylos`, `%APPDATA%\Zylos`); `dados.rs` no gateway (`caminho`, `caminho_ou`, `sqlite_ou`). Todos os padrões `data/...` relativos ao diretório atual viraram arquivos na pasta de dados: aprovacoes, enxame, metas, memoria, personalidades, sentinela, takeover, espacos, falhas, crdt, canais, analytics, reacoes, relay, threads, revogados, `arquivos/`, `contratos-skills/`. Dockerfile com `ZYLOS_DADOS=/var/lib/zylos/data`; noturno também | `dados::testes::tudo_vai_para_a_pasta_de_dados`. Gateway real com pasta temporária: 18 `.db` criados lá e nenhum `data/` no diretório atual. Instalações antigas: na partida, `dados::migrar_legado` traz `./data/<nome antigo>` (com `-wal`/`-shm`) para a pasta de dados com o nome novo, sem sobrescrever (testes `bancos_antigos_vem_para_a_pasta_de_dados_sem_sobrescrever` e `legado_na_mesma_pasta_renomeia_no_lugar`, este o caso do Docker). O E2E do Windows (19.F3) pegou que a cópia do 19.E2 ainda procurava `<dados>/data`: `backup_gateway.rs` agora copia os `*.db` da raiz, `arquivos/`, `contratos-skills/` e `data/` quando existe (2 testes novos). Rust: ok |
| 18.2 | Trocar todos os `":memory:"` | ✅ | #82 | `dados::abrir_bancos()` abre swarm, metas, memória, personalidades, sentinela, takeover e o livro em arquivo; `phase2_integration` também. `:memory:` só em testes (reações caem para memória só se o arquivo não abre, com aviso no log) | `tests/reinicio_persiste.rs`: cria meta, personalidade e tarefa do enxame, fecha, reabre: tudo lá, a chave do livro igual e os arquivos existem. Rust: ok |
| 18.3 | Migrações versionadas | ✅ | #82 | Crate novo `zylos-migracoes`: roda as migrações que faltam, cada uma numa transação junto com a nova versão, e recusa banco de versão mais nova (pede atualizar ou restaurar backup). Duas formas: `aplicar`/`aplicar_sqlx` pela `PRAGMA user_version`, para store dono do arquivo (metas, takeover, personalidades, enxame, memória, sentinela); `aplicar_nomeado`/`aplicar_sqlx_nomeado` com a versão por esquema na tabela `zylos_migracoes`, para store que recebe conexão ou pool de fora e pode dividir o arquivo (26 stores: auth, cofre, tarefas duráveis, DAG, a2m, live-comm, memory-system, skills, analytics, brief, model-config, spaces, auditoria e acessos, livro de evidências, integrações, navegador persistente, e no gateway reações, tokens pessoais, vínculos, relay, threads, falhas). Cada um tem `migracoes/.../001_inicial.sql` com o esquema de antes. Mantêm a migração própria que já tinham: `execucoes.db` (`user_version`, F16), aprovações e `spaces_api` (por coluna, F15/F16) e o índice do RAG (`meta.versao`, F10) | Testes do crate: banco antigo sem versão sobe e guarda os dados, falha no meio volta para a versão anterior, banco mais novo é recusado, dois esquemas no mesmo arquivo, migração com vários comandos no sqlx, e os futuros `sqlx` são `Send` (rodam dentro de handlers). "Banco da versão anterior abre na nova" nos 6 stores donos de arquivo; as suítes de todos os crates convertidos passam (o teste de analytics que simula banco antigo agora também apaga as versões). Rust: ok |
| 18.4 | Backup e restauração | ✅ | #82 | `backup.rs`: `VACUUM INTO` de cada `.db` num `.zip` com `manifesto.json` (formato, versão do Zylos, data, bancos com `user_version`, arquivos); deixa fora modelos, runtimes, espaços, backups, logs e `-wal/-shm`. Restaurar recusa formato ou versão mais nova (downgrade) e caminho para fora da pasta, extrai ao lado e troca no fim (a pasta antiga vira `<pasta>.antes-<data>`). Rota `POST /api/v1/sistema/backup` (só quem administra a instalação) e `zylos-gateway dados backup [saida.zip]` / `dados restaurar <zip>`. Desvio: o subcomando fica no binário do gateway e não no `zylos-cli`, porque a CLI não depende do gateway | 4 testes de unidade (ida e volta entre duas pastas, recusa de versão mais nova, recusa de `../`, comparação de versões) e `tests/backup_rota.rs` (401, 403 para admin de outro tenant e leitor, 201 com o arquivo em `backups/`). Binário real: backup, apagar o banco, restaurar: os dados voltaram e a pasta anterior ficou guardada. Rust: ok |
| 18.5 | Gateway serve o cockpit | ✅ | #82 | `cockpit_servido.rs`: pasta de `ZYLOS_COCKPIT_DIR` (vazia desliga), senão `cockpit/` ao lado do binário, senão `/usr/share/zylos/cockpit`. Rotas do navegador caem no `index.html`; `/api/...` que não existe segue 404. O meta `zylos-gateway-url` vazio vira `mesma-origem` e `gateway_config.rs` usa `window.location.origin`. Dockerfile compila o cockpit com Trunk e copia para `/usr/share/zylos/cockpit`. Desvio: a feature `embutir-cockpit` (cockpit dentro do binário) ficou de fora; o desktop serve pelo Tauri e o Docker pela pasta | Teste de rotas (página, rota do navegador, arquivo com hash, API 404 sem HTML, `../` não vaza) e `mesma_origem_usa_a_origem_da_pagina` no cockpit. Gateway real: `/` devolveu o cockpit com o meta trocado. Rust: ok |
| 18.6 | Cabeçalhos de segurança para o cockpit servido | ✅ | #82 | CSP só com a própria origem e o `sha256` de cada `<script>` embutido do `index.html` (calculado na carga, nada de `unsafe-inline` para script), `wasm-unsafe-eval`, `frame-ancestors 'none'`; `zylos-cockpit-*` com cache de 1 ano imutável, ícones e fontes 7 dias, o resto `no-cache` | Testes: hash de cada script, cache por tipo de arquivo, CSP e `x-frame-options: DENY` na página. Gateway real: cabeçalhos conferidos com curl. Rust: ok |
| 18.7 | Encerramento limpo | ✅ | #82 | `encerramento.rs`: Ctrl+C, SIGTERM e `POST /api/v1/sistema/encerrar` (só quem administra a instalação; com `ZYLOS_TOKEN_PROCESSO` só o app chega) disparam o mesmo sinal; o servidor para de aceitar, espera as conexões até `shutdown_timeout_secs` e sai; antes, `PRAGMA wal_checkpoint(TRUNCATE)` em cada banco. Antes o encerramento esperava o prazo inteiro servindo | `checkpoint_esvazia_o_wal`. Gateway real: `POST /sistema/encerrar` → saiu em 1,5 s com "checkpoint dos bancos feito" e nenhum `-wal` sobrou. Rust: ok |
| 18.8 | Saúde detalhada | ✅ | #82 | `GET /api/v1/health/detalhada` (o `/health` público segue curto): versão, uptime, pasta de dados, cada banco aberto só para leitura (`ok` ou `erro: ...`), diagnóstico dos executores, provedores com chave (só o nome) e aprovações pendentes. Só quem administra a instalação | `banco_bom_e_banco_quebrado` e `tests/saude_detalhada.rs` (401, 403, 403, 200 com os campos). Gateway real: 18 bancos `ok` e os executores. Rust: ok |

**Aceite da fase F18** (auditoria com build, testes e execução real):

- [x] Sem `:memory:` no gateway fora de testes (só a queda das reações, com aviso)
- [x] `http://localhost:3000/` no gateway puro mostra o cockpit (binário real com a pasta do cockpit)

### F19 — App desktop completo

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 19.A1 | Remover a interface SolidJS e apontar para o cockpit | ✅ | #59 | App SolidJS, package.json/Vite/TS e `crates/zylos-desktop` apagados; `frontendDist = ../../zylos-cockpit/dist`, `beforeBuildCommand` = `trunk build --release` | `cargo tauri build --bundles deb` gerou `Zylos_1.0.0_amd64.deb`; instalado com dpkg, `/usr/bin/zylos-desktop` abriu o cockpit Leptos (print). Rust: ok |
| 19.A2 | Estado sem Mutex global | ✅ | #59 | `estado.rs` sem Mutex global; `gateway.rs` com `std::sync::RwLock` em trechos curtos | teste `vinte_status_em_paralelo_nao_fazem_fila`: 20 `status` com gateway de 2 s terminam em < 5 s (rodou em ~2 s). Rust: ok |
| 19.A3 | Ciclo de vida do sidecar | ✅ | #59, #82 | `gateway.rs`: porta livre a partir de 3917 gravada em `desktop.json`, cwd/`ZYLOS_DADOS` = pasta de dados, stdout/stderr → `logs/gateway.log` (gira 10 MB) e memória, espera health 20 s, reinício 1/2/4/8/30 s, aviso após 3 quedas (bandeja + notificação), encerramento: rota F18.7 → SIGINT → mata em 10 s; Windows: `CREATE_NO_WINDOW` + Job Object `KILL_ON_JOB_CLOSE`; Linux: `PR_SET_PDEATHSIG`. Gateway: teto de encerramento (SSE prendia o Ctrl+C para sempre) | Linux, app real: kill -9 no gateway → novo pid pronto em 1,5 s e o cockpit reconectou (`active_streams: 1`); Ctrl+Q → app saiu em 4,2 s, nenhum `zylos-gateway` rodando; kill -9 no desktop → gateway sumiu em 3,8 s. 8 testes de ciclo de vida contra processo real (`--features teste`). Windows (E2E do app instalado, #70): sair pelo menu não deixa `zylos-gateway` rodando e o gateway morto volta em 1,3 s. A rota `POST /sistema/encerrar` (F18.7, #82) fecha o que faltava: teste `usa_a_rota_de_encerrar_quando_existe`. Token de processo fica para o 19.D3. Rust: ok |
| 19.A4 | Usar gateway já em execução | ✅ | #59, #67, #121 | Origem `Externo` (só vigia, nunca encerra); `desktop.json` `gateway_remoto {url, token}`; detecção de `~/.zylos/gateway.json` com host local; `ZYLOS_DESKTOP_GATEWAY_URL` para dev | teste `gateway_externo_so_e_vigiado_nunca_encerrado`. Tela nas preferências (19.C2: "usar gateway já rodando", URL e token do remoto; o token nunca volta à tela). O serviço (F20, #121) escreve o `gateway.json` no formato que o desktop lê (teste `le_o_gateway_json_que_o_servico_escreve`). Rust: ok |
| 19.A5 | Instância única | ✅ | #59 | `tauri-plugin-single-instance` como primeiro plugin; segunda abertura mostra e foca a janela | Linux: segunda instância no mesmo bus saiu com código 0 em < 1 s, sem subir outro gateway, e a janela escondida voltou a aparecer. Repasse do deep link fica no 19.B5. Rust: ok |
| 19.A6 | Estado da janela | ✅ | #59 | `tauri-plugin-window-state`; fechar esconde (configurável `fechar_esconde`); sair pela bandeja ou `Ctrl+Q` (cockpit `nativo.rs`) | Linux: WM_DELETE na janela → janela some, app e gateway seguem; `.window-state.json` gravado com 1280x860 e posição; Ctrl+Q fecha tudo. Rust: ok |
| 19.A7 | Tela de erro de partida | ✅ | #59 | `apps/zylos-cockpit/src/nativo.rs`: `PartidaDesktop` (iniciando / cockpit / erro com causa, fim do log, "Tentar de novo", "Abrir pasta de logs") | Linux, app real com gateway que sai com erro: tela de erro mostrou a causa e as 3 tentativas no log (print); trocado o binário e clicado "Tentar de novo" → cockpit abriu. Botão "Gerar diagnóstico" entra com o 19.E3. Rust: ok |
| 19.B1 | Bandeja de verdade | ✅ | #67 | `bandeja.rs`: 3 ícones embutidos (ok, trabalhando, atenção), dica com o número de pedidos, menu com "Aprovações pendentes (N)" e as 5 mais recentes, refeito a cada mudança do painel | E2E no Linux pelo D-Bus (StatusNotifierItem + dbusmenu): menu passou de "(1) calc: matematica.calcular" para "(0)" ao aprovar; ícone confere pixel a pixel com `atencao.png` com pedido e com `ok.png` depois; clicar no item do menu abriu a janela escondida no painel de aprovações (print). No Linux o appindicator ignora a dica; conferir no Windows em 19.F2. Rust: ok |
| 19.B2 | Ouvir o gateway | ✅ | #67 | Gateway: `GET /api/v1/eventos/painel` (SSE com `resumo`, `pendencia_criada/resolvida`, `execucao_concluida/falhou`, `atividade`), fotos de 1 s da tabela de execuções. Desktop: `eventos.rs` (leitor SSE, reconexão 1 a 10 s, 45 s de silêncio = conexão morta), sem lock atravessando `.await` | `curl` no gateway embutido recebeu `resumo` e `pendencia_criada` com `alto_risco`, `resumo` dos argumentos e `tipo`; 3 testes do gateway e 3 do desktop. Rust: ok |
| 19.B3 | Notificação de aprovação com ação | ✅ | #67 | `notificacoes.rs`: botões Aprovar, Negar e Ver detalhes; item de alto risco só oferece Ver e Negar (nunca aprova sem abrir o cartão); "Ver" emite `zylos:abrir` e o cockpit troca de aba | E2E com servidor de notificações falso no D-Bus: notificação chegou com as 3 ações; "Aprovar" retomou a execução até "Dá 42."; "Negar" encerrou com "negado pela notificação do desktop"; "Ver detalhes" abriu a janela escondida no painel de aprovações (print). A auditoria achou e corrigiu um sinal Leptos descartado com o efeito (agora `ArcRwSignal`). Rust: ok |
| 19.B4 | Outras notificações | ✅ | #67, #70 | Pergunta do agente (botão Responder, abre a execução), concluída (só com a janela fora de foco e 20 s ou mais) e falha; preferências por tipo e "não perturbe" em `desktop.json` | 5 testes de `montar`/`interpretar`. As preferências por tipo têm tela (19.C2; desligar "concluídas" gravou `concluidas: false` no app real). E2E do app instalado (#70), Windows: com a janela escondida, uma execução que falha e outra que conclui viram notificação (conferidas pelo log do app); no Linux local, a de falha. Rust: ok |
| 19.B5 | Deep links | ✅ | #67 | `deep_link.rs`: lista fechada (`chat`, `execucao`, `aprovacao`, `fluxo`, `instalar-persona`), id só com `[A-Za-z0-9._-]`, query/fragmento/porta/usuário/`%`/`..` recusados; `tauri-plugin-deep-link` com o esquema no `tauri.conf.json` (NSIS/MSI/deb registram na instalação) e `register_all` no Linux; link da partida guardado até o cockpit pedir (`pedido_pendente`); app aberto recebe pela instância única | 3 testes (17 links ruins recusados). App real: partida com `zylos://aprovacao/x1` abriu o painel de aprovações; com o app aberto, `zylos://chat/calc` abriu o chat com calc escolhido e `zylos://chat/a?cmd=rm` foi recusado no log (prints). No Linux o `.desktop` do esquema foi gravado e `xdg-mime query default x-scheme-handler/zylos` aponta para ele. Registro no Windows fica para o E2E 19.F2. Rust: ok |
| 19.B6 | Pergunta rápida | ✅ | #67 | `atalhos.rs` (plugin global-shortcut; `atalho_pergunta` no `desktop.json`, padrão `CmdOrCtrl+Shift+Space`, vazio desliga; atalho inválido é recusado ao salvar), janela `rapida` sem borda, sempre na frente, fora da barra de tarefas, criada uma vez e só escondida; some ao perder o foco ou com `Esc`; item "Pergunta rápida (atalho)" na bandeja; capability `rapida.json` só com `core:default` e arrastar a janela. Cockpit: `pergunta_rapida.rs` montado com `?rapida` (só no desktop): bot já escolhido (último usado), Enter manda, resposta ao vivo com aprovação e pergunta do agente no mesmo painel do chat, "Abrir no Zylos" leva a execução para a janela principal | 3 testes no cockpit (URL, bot inicial, teclas) e 1 no desktop (atalhos válidos, vazio, inválido). App real no Xvfb: `Ctrl+Shift+Espaço` abriu a janela com o bot `calc` e o campo em foco; a pergunta pediu aprovação dentro da janela, "Aprovar" deu a resposta "Dá 2." (print); "Abrir no Zylos" escondeu a janela e abriu a execução em Execuções (print); `Esc` esconde, o atalho alterna, o item da bandeja abre (dbusmenu); `Alt+F9` no `desktop.json` trocou o atalho. Arrastar arquivo para a janela anexa (código do 19.B7, no #67): `config.ini` solto na janela foi junto com a pergunta e apareceu em `anexos/` da execução. Rust: ok |
| 19.B7 | Arrastar e soltar arquivos | ✅ | #67, #81 | Gateway: `executar` aceita `anexos` (`{folder, name}` já enviados por `POST /files`, até 20); cada um é conferido (nome seguro, arquivo comum, link simbólico não vale), copiado para `anexos/` no espaço da execução e citado no fim da tarefa. Cockpit: `anexos.rs` (soltar no chat e na pergunta rápida, envio para `/files` pasta `anexos` com nome sem acento e carimbo, limite de 10 MB com aviso, etiqueta com "tirar", pasta solta recebe aviso). Desktop: `disable_drag_drop_handler` nas duas janelas para o soltar chegar à página | Teste `anexos_vao_para_o_espaco_da_execucao` (cópia, nota na tarefa, 422 para arquivo inexistente, `../segredo`, `.env` e mais de 20) e 3 testes no cockpit (nome seguro, limites, linha na conversa). Execução real contra o gateway do app no Chromium com `DataTransfer` de verdade: `relatório de vendas.csv` virou etiqueta, `enorme.bin` (11 MB) recebeu aviso, a mensagem levou o anexo e o arquivo apareceu em `~/.zylos/espacos/<id>/anexos/` (print). Lote 10 (#81): pasta solta com até 5 arquivos vira anexos; maior pergunta e vira coleção de documentos (índice do F22, só as extensões que o índice lê, pula `.git`, `node_modules` e afins, até 2000 itens e 30 MB por arquivo); `executar` aceita `colecoes` (até 5, conferidas no índice) e cita na tarefa para o `documentos.buscar`. Teste `colecao_solta_no_chat_vai_citada_na_tarefa` (nota na tarefa, 422 `colecoes-demais` e `colecao-inexistente`) e 3 testes no cockpit (corpo, decisão por tamanho, extensões e nome). E2E no app instalado, Windows x64 e arm64 (head `e87f43d`): arrasto OLE de verdade (objeto de dados do shell e `DoDragDrop`, começando numa janela de origem como no Explorer) soltou `relatório de vendas.csv` no campo do chat e ele virou anexo; a pasta "Manual do Produto" (9 arquivos e um `.git`) perguntou "9 arquivos (8 dá para indexar)" e virou "coleção Manual do Produto (8 documentos)". Rust: ok |
| 19.B8 | Pasta de trabalho local | ✅ | #67, #81 | Desktop `pastas.rs`: `ligar` confere bot e pasta (canônica, existe, não é a raiz nem a pasta do usuário inteira), escreve `[espaco] pasta` e `somente_leitura` no `bot.toml` com `toml_edit` (o resto do arquivo fica igual) e anota em `pastas_ligadas`; o gateway embutido recebe `ZYLOS_PASTAS_APROVADAS` com essas pastas; comandos `escolher_pasta` (diálogo nativo, só pelo Rust), `pastas_ligadas`, `ligar_pasta`, `desligar_pasta`. Gateway: `[espaco] somente_leitura` novo; `ajustar_para_pasta_real` tira as ferramentas que escrevem na pasta só leitura e, com escrita, põe as de escrita local em `aprovacao.sempre` (vence o `nunca` do bot) | 2 testes no desktop (escreve e tira o `[espaco]` mantendo comentário e seções; recusa bot com `..`, bot inexistente, pasta inexistente, arquivo e `/`) e 1 no gateway (só leitura sem nenhuma ferramenta de escrita; com escrita, `arquivos.escrever` e `arquivos.editar` pedem aprovação mesmo com `nunca = ["arquivos.*"]`). App real: bot com `[espaco] pasta` recebeu 403 "pasta não aprovada" sem a ligação no `desktop.json`; com a ligação, o processo do gateway recebeu `ZYLOS_PASTAS_APROVADAS=/tmp/e2e/projeto` e a execução começou. Diferença do plano: toda escrita na pasta real pede aprovação, não só a primeira (mais seguro; afrouxar exige lembrar a aprovação entre execuções). Tela nas preferências (19.C2): no app real, ligar o bot `analista` a `/tmp/e2e/projeto` escreveu o `[espaco]`, o gateway reiniciado recebeu `ZYLOS_PASTAS_APROVADAS` e "Desligar" tirou a seção. E2E no app instalado, Windows x64 e arm64 (head `e87f43d`, #81): "Escolher…" abriu o diálogo nativo "Escolha a pasta de trabalho do bot", o teste escolheu `projeto do bot` nele, o caminho voltou para a tela, "Ligar" escreveu o `[espaco]` no `bot.toml` e "Desligar" tirou. Rust: ok |
| 19.B9 | Chaves no cofre do sistema | ✅ | #67 | `segredos.rs` com `keyring` (Credential Manager, Keychain, Secret Service via zbus, sem libdbus): `desktop.json` guarda só os nomes (`chaves_no_cofre`), os valores ficam no cofre; na partida cada chave vira variável do processo do gateway embutido (`GatewayControle::iniciar_com_ambiente`, `trocar_ambiente` + reinício quando muda); comandos `chaves_no_cofre`, `guardar_chave` (confere lendo de volta), `apagar_chave` e `importar_chaves_hermes` (lê `HERMES_HOME`, `%LOCALAPPDATA%\\hermes` ou `~/.hermes`, guarda `*_KEY`, `*_TOKEN`, `*_SECRET`, `*_PASSWORD` e apaga o `.env` só se ele tinha apenas chaves); `salvar_config_desktop` não mexe na lista. Nenhum valor vai para log ou resposta | 4 testes com cofre em memória (nomes, `.env` com aspas e `export`, guardar/apagar, importar que só apaga arquivo só de chaves) e 2 ignorados contra o cofre de verdade, rodados aqui com gnome-keyring: guardar, ler e apagar ok; importação real do `.env` de teste apagou o arquivo. App real: com `FALSA_KEY` só no cofre e o `.env` apagado, o processo do gateway recebeu a variável e o bot `calc` executou; sem o nome na lista, o gateway respondeu 424 "Chave de API faltando" (controle). Na primeira vez num chaveiro recém-criado o Secret Service falhou até existir a coleção `login`. Telas prontas (#67): no app real, a chave colada no assistente foi para o cofre, o gateway reiniciou com ela e o provedor passou a "chave pronta" e respondeu ao "Testar"; apagar pelas preferências tirou o nome e reiniciou o gateway. Rust: ok |
| 19.B10 | Iniciar com o sistema | ✅ | #67 | `inicio.rs` com `tauri-plugin-autostart` (desligado por padrão; liga com `--minimizado`); item marcável "Iniciar com o Windows" ("com o sistema" fora do Windows) na bandeja, que mostra o estado lido do sistema; comandos `inicio_com_sistema` e `definir_inicio_com_sistema` para o assistente e as preferências; partida com `--minimizado` não cria a janela à vista e o `window-state` não restaura visibilidade; segunda partida com `--minimizado` não traz a janela | 1 teste do argumento. App real: o item da bandeja criou `~/.config/autostart/Zylos.desktop` com `Exec=... --minimizado` e marcou o item; desmarcar apagou o arquivo; partida com `--minimizado` subiu o gateway sem janela à vista e "Abrir Zylos" na bandeja mostrou o cockpit carregado (print). Pergunta no assistente e nas preferências (#67): marcar no app real criou o `Zylos.desktop` com `--minimizado`. Rust: ok |
| 19.B11 | Menu da aplicação e atalhos | ✅ | #67, #72 | `tabs.rs`: `Ctrl+N` (chat com o campo em foco), `Ctrl+Shift+A` (aprovações, vale até digitando), `F5` (recarregar), além de `Ctrl+K`, `Ctrl+1..9` e `Ctrl+Q` que já existiam; no navegador `Ctrl+N` e `F5` continuam com o navegador | 1 teste novo de atalhos. App real com xdotool: `Ctrl+Shift+A` abriu aprovações (também com o foco no campo de texto), `Ctrl+N` levou ao chat e o texto digitado caiu no campo, `F5` recarregou (print). `Ctrl+,` abre as preferências (#67; teste de atalho e app real com xdotool). Menu da aplicação no macOS (#72, `menu_app.rs`, só `cfg(target_os = "macos")`): Zylos (Sobre, Preferências… `Cmd+,`, Serviços, Ocultar, Sair `Cmd+Q`), Arquivo (Nova conversa `Cmd+N`, Pergunta rápida), Editar (desfazer, recortar, copiar, colar, selecionar tudo: sem eles o `Cmd+C`/`Cmd+V` não funciona na WebView), Ver (paleta `Cmd+K`, recarregar, tela cheia), Ir (Aprovações `Cmd+Shift+A`), Janela e Ajuda; os itens de tela chegam ao cockpit pelo `zylos:abrir` (destinos novos aceitos, teste). 3 testes do menu (ids sem cruzar com a bandeja, destinos aceitos pelo cockpit, atalhos iguais aos do teclado); o job Desktop do CI passou a rodar no `macos-latest` (clippy e testes). Windows e Linux seguem sem menu. Rust: ok |
| 19.C1 | Assistente inicial no cockpit | ✅ | #67 | `components/assistente_inicial.rs` (desktop e navegador) com peças em `configuracao.rs`: abre sozinho só na primeira vez sem nenhum bot (`zylos.assistente.feito` no `localStorage`), "Pular" a qualquer hora e reabre pelas preferências. Passos: (1) boas-vindas e idioma; (2) provedores com os principais primeiro (Anthropic, OpenAI, OpenRouter, NVIDIA, Ollama, LM Studio; "mostrar todos"), "Testar" (`GET /provedores/:nome/modelos`, erro com o `title` e o `detail` do gateway), chave colada vai para o cofre no desktop (no navegador, onde pôr a chave) e "Procurar servidores locais" (`/provedores/descobrir`, "Adicionar" grava a ficha); (3) modelo padrão e modelo barato sugerido (haiku, mini, flash...), que vira `[modelos] resumo` no `bot.toml` (`POST /personas/:id/instalar` aceita `modelo_barato`); (4) executores (`/sistema/executores`, com o que fazer para ligar cada um); (5) busca: rota nova `GET /sistema/busca` diz o que está em uso e sonda o SearXNG; no desktop a URL vira `ZYLOS_SEARXNG_URL` no gateway embutido (comando `definir_busca`) e a chave do Brave vai para o cofre; (6) primeiro bot: assistente geral, pesquisador web ou analista de planilhas, ou qualquer persona da biblioteca; (7) só no desktop: iniciar com o sistema, notificações e importar configuração antiga; (8) "Fazer a primeira pergunta" abre o chat com o bot escolhido e o exemplo que usa ferramenta já no campo. Diferença do plano: servidores locais são procurados ao apertar o botão (Ollama e LM Studio já aparecem na lista para testar), não varridos sozinhos | Testes: 5 do assistente (passos por plataforma, abrir só na primeira vez, avançar só com o passo resolvido, perguntas com ferramenta, plural), 3 de `configuracao.rs`, `texto_do_problema`, `instalar_com_modelo_barato_escreve_o_resumo` (empresa), 2 no gateway (`busca_do_ambiente`, sonda do SearXNG contra servidor falso: ok, sem JSON e fora do ar), `endereco_do_searxng` no desktop. E2E no Chromium contra o gateway: abre sozinho, provedor sem chave mostra o motivo, "Testar" lista 2 modelos, barato sugerido, bot criado com `resumo = "falso/falso-mini"`, primeira pergunta no chat e execução, não reabre ao recarregar. App real (Xvfb): tudo acima mais a chave no cofre, SearXNG falso salvo e "SearXNG respondeu", iniciar com o sistema e importar (prints em `f19-desktop/`). Achados corrigidos no caminho: o desktop dizia "pronto" enquanto o gateway antigo ainda encerrava (agora marca "reiniciando" ao pedir o reinício) e o SSE do cockpit não voltava depois do segundo reinício (agora o laço vê o `EventSource` fechado e reconecta; conferido com 3 reinícios seguidos, `active_streams: 1`). Rust: ok |
| 19.C2 | Preferências | ✅ | #67, #72 | Aba nova "Preferências" (grupo Configuração, paleta e `Ctrl+,`): assistente inicial de novo, idioma e tema, provedores e chaves, busca, executores; no desktop também atalho da pergunta rápida (conferido antes de gravar), notificações por tipo e "não perturbe", iniciar com o sistema, fechar esconde na bandeja, chaves no cofre (só os nomes; guardar e apagar), pastas ligadas (bot, "Escolher…" com o diálogo nativo, só leitura ou escrita, desligar), gateway já rodando ou remoto (URL e token, o token fica guardado e não volta) e abrir as pastas de dados e de logs; "O Zylos não envia telemetria". `salvar_config_desktop` mantém chaves, pastas e SearXNG, que têm comandos próprios | Teste de atalho e nome de chave. App real: atalho trocado para `Alt+K` passou a abrir a pergunta rápida; notificação "concluídas" desligada gravou no `desktop.json` sem perder chaves, pastas nem a URL da busca; pasta ligada e desligada; chave apagada. Canal de atualização com tela desde #68. **Modelo padrão global (#72):** `padrao = "provedor/modelo"` no `provedores.toml`; bot com `provedor = "padrao"` segue o padrão (o `modelo` do bot vence o do padrão); rotas `GET/PUT /provedores/padrao` (422 `padrao-invalido`, e `sem-modelo-padrao` quando o bot pede o padrão e não há); seção "Modelo padrão" nas Preferências e o assistente inicial grava o padrão e instala a persona nele; testes no `zylos-pensar` (2), no gateway (API ida e volta) e no `zylos-empresa`. **Mover dados (#72):** "Mover dados…" escolhe a pasta, o gateway para, a cópia é conferida (arquivos e bytes copiados contra o destino), a base guarda só `pasta-de-dados.txt` e a pasta antiga é apagada na partida seguinte; cópia que falha é desfeita e o app reabre com os dados onde estavam; 4 testes (ida e volta com limpeza, destinos ruins, endereço quebrado, limpeza nunca apaga quem contém os dados). E2E do app instalado no Windows: ida para `outro disco\Zylos` em 10,2 s (a base ficou só com o endereço) e volta (a tela mostrou a pasta nova, a de fora foi apagada). Rust: ok |
| 19.C3 | Importar configuração existente | ✅ | #67 | `importar.rs`: `detectar` acha `~/.zylos` (e os bots de lá, que o gateway embutido já usa), o `.env` do Hermes (só nomes das linhas que parecem chave) e o desktop antigo (`~/Zylos/desktop-config.json`: `gateway_url` quando não era o `localhost:3000` padrão, e os bots de `agents_root`, padrão `~/Zylos/agents`, que ainda não existem em `~/.zylos/bots`); `copiar_bots` copia sem sobrescrever e ignora links simbólicos. Comandos `detectar_configuracao` e `importar_bots_antigos`; as chaves vão pelo `importar_chaves_hermes` do 19.B9 | 4 testes: máquina vazia não oferece nada; acha os três lugares com nomes ruins, bot repetido e pasta sem `bot.toml` fora; gateway antigo padrão não é oferecido; link simbólico não entra na cópia. O assistente oferece a importação no passo "Neste computador" (#67): no app real achou `FALSA_KEY` no `.env` do Hermes, "Importar" guardou no cofre sem apagar o arquivo e o gateway reiniciou com ela. Rust: ok |
| 19.D1 | CSP real | ✅ | #68 | `tauri.conf.json`: `default-src 'self'`; `connect-src` com `ipc:`, `http://ipc.localhost`, `127.0.0.1`/`localhost` em qualquer porta (a porta do embutido é escolhida na partida) e `https:`/`wss:` para o gateway remoto (19.A4); `img-src 'self' data: blob:`; `style-src 'self' 'unsafe-inline'` (estilos inline do Leptos; `dangerousDisableAssetCspModification: ["style-src"]` para o Tauri não pôr hash e anular o `unsafe-inline`); `script-src 'self' 'wasm-unsafe-eval'` (o Tauri acrescenta os hashes dos scripts inline do HTML); `frame-src`/`object-src 'none'`, `form-action 'none'`, `base-uri 'self'`. Conteúdo vindo de agente não vira script: a interface gerada (F11) só põe SVG montado pelo próprio cockpit, e o CSP barra script inline | App real no Xvfb com o CSP compilado (conferido no binário): cockpit, WASM, estilos, SSE do painel, chat ao vivo ("Dá 4.") e pergunta rápida funcionando (prints `seguranca-*.png`). Os links de CSV da análise viraram download pelo fetch com token (link comum não leva o token). Falta ver no WebView2 do Windows (19.F2). Rust: ok |
| 19.D2 | Capabilities mínimas | ✅ | #68 | `build.rs` declara os 25 comandos no manifesto do app (`AppManifest::commands`): um comando só responde à janela cuja capability o lista. Principal: `core:event:allow-listen/unlisten` e os 21 comandos que o cockpit usa (sem `core:default`, sem fs, shell, opener ou diálogo pelo front; a pasta é escolhida pelo Rust). Pergunta rápida: arrastar a janela, `estado_gateway`, `esconder_rapida`, `abrir_no_principal` e nada mais | Teste `tests/capabilities.rs` com o runtime falso do Tauri e as capabilities de verdade: a pergunta rápida não alcança `guardar_chave`, `apagar_chave`, `ligar_pasta` nem `salvar_config_desktop`; a principal não alcança `esconder_rapida`, `abrir_no_principal`, `status` nem `mostrar_janela`; janela sem capability não alcança nada. App real: preferências, cofre e pergunta rápida (pergunta, resposta "Dá 6." e "Abrir no Zylos" levando à execução na principal) funcionam com as listas novas. Rust: ok |
| 19.D3 | Token local | ✅ | #68 | Desktop: token de 32 bytes aleatórios (`OsRng`) novo a cada partida, passado ao gateway embutido em `ZYLOS_TOKEN_PROCESSO` (e `ZYLOS_AUTH_SECRET` herdado é tirado do processo filho), injetado no `__ZYLOS__` do cockpit e usado pelo próprio desktop (saúde, SSE do painel, aprovar pela notificação, encerrar). Gateway: `token_processo.rs` recusa com 401 todo pedido sem o token (cabeçalho `Bearer` ou `?access_token=` só nas rotas de SSE/WebSocket), menos a saúde, comparando sem sair cedo; continua só em `127.0.0.1` e a trava de origem e o CORS seguem valendo. Cockpit: o token do app vale antes de um login antigo guardado no navegador. Corrigido junto: os eventos ao vivo de fluxo aceitam `?access_token=` | 3 testes no gateway (sem token só a saúde, token errado, query só em SSE, sem variável nada muda) e 1 no desktop. App real: o processo do gateway recebeu o token de 64 caracteres; `curl` sem token em `/execucoes` e `/bots` e `POST .../decidir` deram 401, com o token 200, saúde 200 sem token. Rust: ok |
| 19.D4 | Assinatura de código no Windows | ➖ | — | Decisão do Victor (2026-11-29): "pode deixar o aviso do windows, por enquanto o sistema é só para mim". A assinatura continua configurável por segredos (19.E*), sem segredo o build sai sem assinar | — |
| 19.D5 | macOS e Linux | 🟡 | #68 | Linux: job `pacotes-linux` no `release.yml` (Ubuntu 22.04, para a glibc do AppImage servir nas distros de hoje) monta AppImage e `.deb` com o gateway embutido e confere que o `.deb` leva `usr/bin/zylos-gateway`; o release ganha `SHA256SUMS.txt` com todos os arquivos. O AppImage se atualiza sozinho (19.E1); no `.deb` o atualizador fica desligado e diz para atualizar pelo gerenciador de pacotes. macOS: falta a conta Apple Developer (pendência externa) | `cargo tauri build` local com o sidecar: `Zylos_1.0.0_amd64.AppImage` e `.deb` (o `.deb` com `zylos-desktop` e `zylos-gateway` em `/usr/bin`), os dois com `.sig`; o AppImage abriu no Xvfb, subiu o gateway embutido e atualizou para 1.0.1 (19.E1). O passo de `SHA256SUMS` e `latest.json` do `publicar` foi rodado à mão com os pacotes locais. **Falta:** macOS assinado e notarizado. Rust: ok |
| 19.E1 | Atualizador assinado | ✅ | #68 | `atualizacao.rs` com `tauri-plugin-updater`: chave pública minisign no `tauri.conf.json` (par gerado nesta fase; a privada vai para o segredo `TAURI_SIGNING_PRIVATE_KEY`), procura 30 s depois de abrir e a cada 6 h (`procurar_atualizacoes`, ligado por padrão), baixa em segundo plano, avisa (notificação e bandeja) e instala com "Reiniciar agora" ou sozinho ao fechar o app (depois de parar o gateway). Canal estável (`releases/latest/download/latest.json`) ou beta (release fixo `canal-beta`), escolhido em Preferências → Atualizações, que mostra a versão instalada, o estado, as notas da versão e os botões. Desligado na versão de desenvolvimento e no `.deb`. `release.yml`: com o segredo, NSIS e AppImage saem com `.sig` e o `publicar` monta o `latest.json` (Windows e Linux) para o release da tag (estável, tag sem `-`) e para o `canal-beta`; sem o segredo os pacotes saem sem atualização automática e o job avisa | 3 testes no desktop (onde roda, endereço por canal, estado em JSON) e 1 no cockpit (textos). Ponta a ponta no Xvfb: AppImage 1.0.0 assinado com a chave nova, servidor local com o `latest.json` montado pelo mesmo `jq` do `release.yml` e o AppImage 1.0.1; o app achou a 1.0.1 em 30 s, baixou, conferiu a assinatura e mostrou "pronta" com as notas (print `atualizacao-pronta.png`); "Reiniciar agora" trocou o arquivo do AppImage (md5 igual ao da 1.0.1) e reabriu na 1.0.1 "na versão mais nova" (print `atualizacao-instalada.png`). Controle: um `latest.json` de 1.0.2 com a assinatura de outro pacote deu "The signature verification failed" e nada foi instalado (print `atualizacao-assinatura-recusada.png`). **Pendência do Victor:** salvar a chave privada como segredo do repositório. Rust: ok |
| 19.E2 | Atualização segura do gateway | ✅ | #68 | `backup_gateway.rs`: o gateway embutido vem dentro do app, então a versão dele é a do pacote. Antes da primeira partida de uma versão nova, `<dados>/data` (todos os bancos) é copiado para `<dados>/backups/antes-de-<versão>-<unix>/`; pronto o gateway, a versão vai para `<dados>/versao-do-gateway` e ficam as 3 cópias mais novas. Se a versão nova não sobe (3 partidas ruins), a pasta de bancos volta a ser a da cópia e a tela de erro diz qual versão rodava antes; "tentar de novo" copia de novo antes de subir. Instalação nova não copia; instalação anterior a esta anotação copia (versão anterior "desconhecida"). F18.4 (backup pela CLI) continua separado | 3 testes de unidade (sem cópia na instalação nova e na mesma versão; versão nova copia e a falha restaura, inclusive tirando o banco que a versão nova criou; instalação antiga copia e só 3 cópias ficam) e 1 de ciclo com o gateway falso (1.0.0 → 1.1.0 que "migra" o banco e não sobe: mensagem com a versão 1.0.0 e o banco de volta; corrigido, sobe e anota 1.1.0). App real (AppImage): a primeira partida copiou os bancos ("gateway mudou de desconhecida para 1.0.0") e anotou 1.0.0. Rust: ok |
| 19.E3 | Diagnóstico | ✅ | #68 | `diagnostico.rs` + comando `gerar_diagnostico`, botão em Preferências → Ajuda: `.zip` em `<dados>/diagnosticos/` com `resumo.json` (versão, SO, arquitetura, situação do gateway e as respostas de `/health`, `/sistema/executores` e `/sistema/busca`, o que o `doutor` confere), `desktop.log` e `gateway.log` (últimas 2.000 linhas) e `desktop.json` sem o token do remoto. Mascaramento (`logs::mascarar`): valores das chaves do cofre, token do processo e do remoto viram `••••`; o detector do F14 (`zylos-egress`) tira chaves, tokens, senhas, e-mails, telefones, CPF e cartões; sequências hex de 40+ caracteres (tokens de partidas antigas) também saem; no JSON só os textos são mascarados (a estrutura continua válida). Abre a pasta com o arquivo; nada é enviado | 3 testes (zip com as 4 partes e sem segredo; JSON mascarado continua JSON; segredos conhecidos, detector, hex longo e cores do terminal). App real: chave guardada no cofre pelas preferências e uma linha com a chave, o token do processo e um e-mail gravada no log do gateway; o zip gerado pelo botão saiu com `segredo •••• e token •••• e email ***@exemplo.com`, `grep` não achou nenhum dos três, `resumo.json` válido com sistema, saúde, executores e busca. Achado e corrigido na auditoria: o cofre (zbus) não pode ser lido dentro do runtime async (o primeiro clique travou em "Gerando…"); agora lê numa thread comum. Rust: ok |
| 19.E4 | Logs | ✅ | #68 | `logs.rs` (sem plugin: escritor próprio para o `tracing`): `desktop-AAAA-MM-DD.log` e `gateway-AAAA-MM-DD.log` na pasta de logs dos dados do app (`%APPDATA%\\Zylos\\logs` no Windows), parte nova (`.1.log`, `.2.log`) a cada 10 MB, arquivos com 7 dias ou mais apagados na partida e na virada do dia; o desktop grava no terminal e no arquivo, o gateway embutido no seu arquivo diário. Comando `ler_logs` (fonte `desktop` ou `gateway`, até 5.000 linhas, mascaradas) e painel "Logs do app" na aba Logs do cockpit (só no desktop; mais novas primeiro, atualizar, abrir a pasta) | 3 testes (datas, rotação por tamanho e por dia com limpeza do que tem 7 dias, últimas linhas juntando arquivos) e o teste de ciclo do gateway lendo o arquivo do dia. App real: os dois arquivos do dia criados na partida; a aba Logs mostrou as linhas do gateway (print `logs-do-app.png`). Rust: ok |
| 19.E5 | Metadados do pacote | ✅ | #59 | `productName` Zylos, `identifier` dev.zylos.desktop, `homepage` do repositório real, `upgradeCode` novo (`c388fbd8-...`, nunca trocar), ícones completos com `icon.icns` gerados por `cargo tauri icon`, versão do workspace | `cargo tauri build --bundles deb` → `Zylos_1.0.0_amd64.deb` com `zylos-desktop` e o sidecar `zylos-gateway` em `/usr/bin`. Rust: ok |
| 19.E6 | Instalador NSIS | ✅ | #68, #70 | `tauri.conf.json`: modo por usuário (sem administrador), pt-BR e inglês pelo idioma do sistema (o seletor saiu no #70: na atualização ele abria a caixa "Installer Language" e o instalador ficava parado), atalho no menu Iniciar e a opção de atalho na área de trabalho que o NSIS do Tauri traz na última página, `webviewInstallMode: embedBootstrapper` (instala o WebView2 no Windows 10 que não tem), atualização em modo `passive`. `windows/hooks.nsh`: antes de instalar ou desinstalar encerra o `zylos-gateway` desta instalação (só o da pasta do app, por PowerShell; um gateway instalado à parte não é tocado); ao desinstalar com "apagar os dados do aplicativo" marcado apaga também `%APPDATA%\\Zylos` (bancos, configuração, logs), nunca numa atualização | Os ganchos compilam no `makensis` 3.09 dentro de um instalador mínimo e o comando do PowerShell sai com `$_` e `$INSTDIR` certos no executável. Windows de verdade (runner do GitHub, #70): `/S` instala em `%LOCALAPPDATA%\\Zylos` sem administrador, a atualização em `passive` troca o app e o gateway, e a desinstalação silenciosa remove o executável. Instalador de 25,2 MB. Rust: ok |
| 19.E7 | Sidecar e cockpit no pacote | ✅ | #68 | O `beforeBuildCommand` do Tauri já compila o cockpit com `trunk build --release` (o `release.yml` instala o trunk antes); o `release.yml` copia o `zylos-gateway` do job de binários com o nome de sidecar de cada alvo (`-x86_64-pc-windows-msvc.exe`, `-x86_64-unknown-linux-gnu`) e agora confere o pacote: o MSI tem que listar o `zylos-gateway` e o `.deb` tem que ter `usr/bin/zylos-gateway`, senão o job falha. `binaries/` no `.gitignore`. O `python.wasm` do F17 fica fora do pacote (26 MB, baixado na primeira execução com hash conferido) | `cargo tauri build` local com o mesmo `--config` do release: o cockpit compilado pelo `beforeBuildCommand` entrou no app, o AppImage abriu o cockpit e subiu o gateway embutido do próprio pacote (pid do `usr/bin/zylos-gateway`). Rust: ok |
| 19.E8 | Windows ARM64 | ✅ | #72 | Runner `windows-11-arm`, compilação nativa (clang para o `ring`; `wasm-bindgen` e `wasm-opt` de x64 emulados, porque o Trunk não os tem para ARM64). Release: gateway, CLI e instalador NSIS ARM64 (sem MSI); `latest.json` ganha `windows-aarch64` quando o instalador sai assinado | E2E do app instalado também em ARM64 (matriz x64/arm64 no `desktop-e2e.yml`, msedgedriver arm64, plataforma do atualizador pela arquitetura): no `windows-11-arm` todos os cenários passaram, inclusive atualização 1.0.0 → 1.0.1 pelo `latest.json` e mover dados; instalador 21,2 MB, chat utilizável em 0,9 s, memória privada 159 MB. Rust: ok |
| 19.F1 | Desktop no CI | ✅ | #59, #70 | Job `desktop` no `ci.yml` em `ubuntu-latest` e `windows-latest`: clippy `-D warnings` e testes com `--features teste`; `--exclude zylos-desktop` (crate apagado) tirado dos outros jobs | Local: clippy limpo e 16 testes passando. CI do #70 verde nos dois sistemas (`Desktop (ubuntu-latest)` e `Desktop (windows-latest)`), mais o job `App instalado (Windows)` do 19.F2. Rust: ok |
| 19.F2 | E2E do app instalado | ✅ | #70 | Crate `apps/zylos-desktop/e2e` (Rust, WebDriver por HTTP com `reqwest`): instala o NSIS com `/S`, abre o app de verdade com provedor falso e pasta de dados própria e dirige a WebView pelo WebDriver. No Windows o `msedgedriver` se anexa à WebView2 pela porta de depuração, que o app só abre com `ZYLOS_DESKTOP_PORTA_DEPURACAO` (sem a variável nada muda). Workflow `desktop-e2e.yml` em `windows-latest`; relatório em markdown no resumo do job | Windows, run do #70: instalar ✅, primeira vez ✅ (assistente inicial, "Dá 42." com `matematica.calcular`, aprovação pelo cartão, o X esconde a janela e app e gateway seguem vivos, sair sem gateway sobrando), desinstalar ✅. Linux local: primeira vez ✅. Achado: no runner a WebView2 às vezes não fica pronta na primeira partida; o teste tenta de novo uma vez e avisa no log. Achado (02/12): no Windows ARM64 o desinstalador NSIS (x86, emulado) leva de 70 s a mais de 90 s e o prazo de 90 s deixava o job vermelho de vez em quando; o prazo passou a 300 s e a falha agora diz quanto tempo passou e se o desinstalador ainda roda (#101). Rust: ok |
| 19.F3 | Teste de atualização | ✅ | #70 | O CI monta os instaladores 1.0.0 e 1.0.1 com uma chave só do teste e serve o `latest.json` em 127.0.0.1 (só esses instaladores aceitam http; a assinatura continua conferida). O E2E clica "Procurar agora" e "Reiniciar agora" | Windows: a 1.0.1 subiu com o bot e os bancos de antes, e a cópia `antes-de-1.0.1-*` foi feita. O teste achou dois defeitos de produto, corrigidos: o atualizador do Windows sai com `std::process::exit` sem passar pelo `RunEvent::Exit`, o gateway embutido ficava rodando e o instalador não conseguia trocar o `zylos-gateway.exe` (agora "Reiniciar agora" encerra o gateway antes); e o seletor de idioma do NSIS parava a atualização. O instalador reabre o app com o ambiente do Explorer, então o teste reabre a versão nova com a pasta de dados dele. Rust: ok |
| 19.F4 | Teste de queda | ✅ | #70 | O E2E mata o gateway no meio de uma execução e confere que outro sobe e a execução termina | Windows: novo gateway em 1,3 s e a execução terminou. Linux local: mesmo resultado. Rust: ok |
| 19.F5 | Medidas | ✅ | #70 | O E2E mede o instalador, a partida e a memória da árvore de processos (app, WebView2 e gateway). No Windows a meta vale para a memória privada de cada processo (`GetProcessMemoryInfo`); a soma do working set conta mais de uma vez as páginas divididas entre os processos da WebView2 e vai no relatório só como informação | Windows: instalador 25,2 MB (meta < 40 MB), chat utilizável 0,9 a 2,4 s depois de abrir (meta < 3 s), memória privada 162 a 164 MB parada (meta < 250 MB; working set somado 428 a 435 MB), primeira partida até o assistente 8 a 12 s. Linux local: assistente em 1,5 s, chat em 1,5 a 2,7 s, cerca de 210 MB residentes. Rust: ok |
| 19.G1 | Ferramentas `computador.*` | ✅ | #75 | `zylos-ferramentas/src/computador.rs`: `computador.listar_janelas`, `focar_janela`, `capturar_tela`, `clicar`, `digitar` e `tecla`, registradas só quando o gateway recebe `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN` (o desktop passa os dois só com o controle ligado). Cada chamada vai ao servidor local do desktop (127.0.0.1, token por processo), que faz a ação com `xcap` (janelas e prints) e `enigo` (mouse e teclado). Todas pedem aprovação por padrão; cada print fica em `dados/computador/<execução>/` e entra no rastro da execução | Testes do crate (todas pedem aprovação; sem o canal nenhuma é registrada) e do desktop com máquina falsa (15 no `computador`): clique mapeado da imagem para a tela e conferido na janela, digitar respeita senha e títulos, foco roubado volta para a janela do agente antes de digitar, nomes de pasta seguros. E2E no Windows x64 e arm64 (#75): listar → focar → digitar → capturar escreveu "Olá do Zylos" no Bloco de Notas, 3 prints guardados. Rust: ok |
| 19.G2 | Modo assistido | ✅ | #75 | Barra no topo "Zylos: o agente está controlando o computador" (janela sem foco, sempre na frente) enquanto há ação nos últimos 20 s; Esc global (ou o botão Parar da barra) para todas as sessões, cancela a execução no gateway e avisa por notificação; ações seguintes da execução parada são recusadas. O Esc que cai logo depois de uma tecla do próprio agente é ignorado | Teste: parar recusa as ações seguintes da mesma execução e não as de outra. E2E Windows x64 e arm64: numa execução que aperta `a` a cada 2 s, o Esc parou em 0,9 s e a barra sumiu. Rust: ok |
| 19.G3 | Regras | ✅ | #75 | Desligado por padrão (`controle_computador.ligado` no `desktop.json`), tela "Controle do computador" nas Preferências, apps permitidos por bot (`apps_por_bot`, casando nome do processo ou título), nunca as janelas do próprio Zylos, títulos bloqueados por padrão (senhas, bancos, Pix) e nada de digitar em telas de login ou verificação; o bot ainda precisa liberar `computador.*` no `bot.toml` | 7 testes de regras: padrão desligado e com bloqueios, só apps liberados para o bot, senhas e bancos bloqueados pelo título, nunca digita em senha nem em tela de entrada, lista só o que o bot pode ver, clique cai na janela da frente, coordenadas da imagem voltam para a tela. No E2E o bot só tinha `notepad` liberado. Rust: ok |

**Aceite da fase F19** (auditoria com build, testes e execução real):

- [ ] Windows limpo: instalar sem admin, assistente, pergunta com busca + Python (WASM) em streaming
- [ ] Aprovação vira notificação; aprovar retoma
- [ ] Fechar janela mantém agente; bandeja mostra trabalhando/ok
- [ ] Sair não deixa processo órfão (E2E)
- [ ] Versão nova detectada e instalada sem perder dados
- [ ] Instalador assinado (depende de custo — ver decisão 2)
- [ ] Testes do Bloco F no CI

### F20 — Daemon real (serviço do sistema)

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 20.1 | Supervisor | ✅ | #121 | `apps/zylos-daemon/src/supervisor.rs`: sobe o `zylos-gateway` como filho (porta preferida 3917, até +50 se ocupada), espera o health, anuncia em `~/.zylos/gateway.json` (`dono: zylos-daemon`, gravação atômica, 0600), vigia o processo e o health (3 falhas seguidas = mata e reinicia), reinício com espera 1/2/4/8/16/30 s, desiste após 5 quedas em 10 min (situação `falhou`, sai com erro para o gerenciador do SO reiniciar), zera a sequência após 5 min estável; `GET /estado` em 127.0.0.1:3916 (local_guard) | 33 testes no `zylos-daemon` (gateway falso feito do próprio executável de teste: sobe/anuncia/encerra, reinicia respeitando o limite, kill volta, volta da atualização); `scripts/e2e-servico.sh` com o gateway real no Linux: kill -9 no gateway → novo pid, `estado --json` com `reinicios_total 1`, SIGTERM → gateway sai e o `gateway.json` some. Rust: ok |
| 20.2 | Serviço do Windows | 🟡 | #121 | `servico_windows.rs` (crate `windows-service`): `zylos-daemon instalar` cria o serviço `zylos` ("Zylos (gateway)") com partida automática atrasada, rodando **na conta do usuário** (senha pedida sem eco ou por `--senha-da-entrada`) para ler as chaves no Gerenciador de Credenciais; dá o direito "Fazer logon como serviço" (LSA); ações de falha: reinicia em 5/10/30 s, zera em 1 dia; para limpo pelo SCM (STOP/SHUTDOWN) | Compila e passa clippy para `x86_64-pc-windows-gnu`. `scripts/e2e-servico-windows.ps1` no job `servico` do CI (Windows): cria usuário local, instala, inicia, espera o `gateway.json`, mata o gateway e espera o novo pid, para, confere que nada ficou rodando, remove. **Falta:** CI verde no Windows. Rust: ok |
| 20.3 | systemd e launchd | ✅ | #121 | `servico.rs`: unidade systemd de usuário (`~/.config/systemd/user/zylos.service`, `Restart=on-failure`, `ZYLOS_DADOS=%h/.zylos`, aspas e `%`/`$` escapados) + `loginctl enable-linger` para rodar sem ninguém logado; LaunchAgent `dev.zylos.gateway` (`KeepAlive` em falha, `RunAtLoad`, logs em `~/.zylos/logs`). Modelos em `deploy/systemd` e `deploy/launchd` · aceite no PC 2026-12-19 (#455): 1/1 no master; servico.rs igual ao do branch do #439, que passou no systemd do Ubuntu no reteste anterior. | aceite no PC 2026-12-19 (#455) |
| 20.4 | Rotação de log | ✅ | #121 | `tracing-appender`: `<dados>/logs/daemon.AAAA-MM-DD.log`, um por dia, guarda 14 (`dias_de_log` no `daemon.toml`); saída do gateway vai para o mesmo log com o alvo `gateway`; no serviço do Windows só arquivo (sem console) | e2e: log do daemon criado e com as linhas do gateway. Rust: ok |
| 20.5 | Remover o que é casca | ✅ | #121 | O daemon não tem mais as rotas `/agents` e `/soar/events` (eram casca); só `GET /estado`. O crate `zylos-soar` (motor antigo e `webhook.rs` sem autenticação, nunca montado) foi para `arquivo/crates/` depois que o #90 trocou o motor por fluxos (ADR-063); saiu do workspace, da lista RESERVADOS de `examples/tests/arquitetura.rs` e da lista de rotas sem identidade | Testes confirmam 404 nas rotas antigas; `cargo metadata` e `examples/tests/arquitetura.rs` ok sem o crate; gateway e daemon compilam. Rust: ok |
| 20.6 | Atualização coordenada | ✅ | #121 | Binário novo em `<dados>/atualizacao/zylos-gateway[.exe]` → backup (`POST /sistema/backup`, F18.4) → encerra limpo (F18.7) → guarda o atual como `.anterior` → troca → sobe; se o novo não subir, volta ao anterior e anota em `ultima_atualizacao`. Sem backup não troca (o novo vira `.recusado`). O backup do gateway passou a deixar de fora a pasta `atualizacao/` (antes zipava o binário novo de 1,4 GB e estourava o prazo) | Teste de volta automática (novo que não sobe → volta ao anterior); e2e com o gateway real: trocou, fez o backup e voltou com novo pid. Rust: ok |
| 20.7 | CLI | ✅ | #121 | `zylos-daemon instalar/remover/iniciar/parar/estado [--json]` e o atalho `zylos-cli servico ...` (acha o daemon ao lado da CLI, em `ZYLOS_DAEMON_BIN` ou no PATH). A CLI e o desktop usam o `gateway.json` do serviço como endereço padrão quando nada foi dado | 41 testes da CLI (inclui `servico estado --json` e leitura do `gateway.json`); teste no desktop `le_o_gateway_json_que_o_servico_escreve`; e2e chama `zylos-cli servico estado --json`. Rust: ok |

**Aceite da fase F20** (auditoria com build, testes e execução real):

- [ ] Windows: `zylos-daemon instalar` + reboot → gateway de pé sem login; desktop conecta nele

### F21 — SOAR real

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 21.1 | Avaliador de condições | ✅ | #90 | `zylos-fluxos::expressao` (sem `evalexpr`): comparação, `contem`, `comeca_com`, `em`, e/ou/não pt-en, severidade ordenada, limites de tamanho e profundidade; erro na validação do fluxo e do YAML do `zylos-soar` | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.2 | Webhook ligado ao executor | ✅ | #90 | `POST /soar/webhook/:origem` com HMAC por origem (segredo no cofre do tenant, aceita `X-Hub-Signature-256`); incidente por tenant lança os fluxos que casam e devolve `incidente_id`; repetição em 10 min, 30/min, corpo 256 KiB | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.3 | Passos que chamam o agente | ✅ | #90 | Nós `agente` e `humano` dos fluxos + `soar.avisar`, `soar.revogar_segredo` (humano ancestral aprovado por dono/admin) e `soar.abrir_issue`; saídas passam pelo egress | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.4 | Avaliar fundir com Fluxos | ✅ | #90 | Decidido: playbook = fluxo com gatilho `incidente` (ADR-063); o gateway não carrega mais o motor do `zylos-soar` | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.5 | Chave de auditoria no cofre | ✅ | #90 | Sai `[soar] audit_key` e o `AuditTrail` com chave fixa; trilha no livro de evidências (`soar_incidente`, `soar_execucao`, `soar_acao`) | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.6 | Painel com dados reais | ✅ | #90 | `soar_dashboard.rs` lê `/soar/playbooks`, `/soar/events`, `/soar/execucoes`, `/soar/modelos`; estado vazio honesto; aba de teste | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.7 | Playbooks de exemplo | ✅ | #90 | `playbooks/soar/`: CI falhou → investigador + issue; segredo barrado → aprovação, revoga, avisa; site fora → investigador + Telegram | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |

**Aceite da fase F21** (auditoria com build, testes e execução real):

- [x] Webhook de teste → incidente, execução do playbook, passo do agente e evidência assinada no cockpit (2026-12-01: binário real + cockpit no navegador; [f21-audit-v3](../evals/audits/f21-audit-v3.md) APPROVED)

### F22 — Memória semântica local (ONNX)

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 22.1 | Embeddings ONNX locais | ✅ | #62 | `embeddings_onnx.rs`: tract + tokenizers, e5-large (padrão) e e5-small, SHA-256 conferido; `tests/modelo_local.rs` no job `rag-modelo` (Linux) e `rag-windows` | build+testes+CI; Rust: ok |
| 22.2 | Índice vetorial | ✅ | #62 | `sqlite-vec` (`vec0`, cosseno, por coleção) dentro do SQLite do índice; migração do índice antigo sem recalcular vetores (`tests/busca.rs`) | testes; Rust: ok |
| 22.3 | Busca híbrida | ✅ | #62 | FTS5/BM25 com raízes (Snowball PT) + vetor, RRF ponderado (0,7/1, k=10) e reordenador jina-v2 nos 20 primeiros (`tests/reordenador.rs`) | testes+CI; Rust: ok |
| 22.4 | Fatiamento melhor | ✅ | #62 | pedaços de 800/120 por título, parágrafo e página; `#` em bloco de código não vira seção (teste `comentario_em_bloco_de_codigo_nao_vira_secao`); 800 > 1.600 na avaliação (72% x 68%) | testes; Rust: ok |
| 22.5 | Memória do agente usa o mesmo motor | ✅ | #62 | `memoria.buscar` usa o mesmo `do_ambiente`; teste `modelo_local_acha_sinonimo_sem_palavra_em_comum` ("locação da sala comercial" → aluguel) no `rag-modelo` | testes+CI; Rust: ok |
| 22.6 | Conjunto de avaliação de 200 perguntas | ✅ | #62 | `evals/rag/` (25 documentos, 200 perguntas); `tests/avaliacao.rs` falha abaixo de 85%; resultado em `evals/rag/RESULTADO.md` | CI; Rust: ok |
| 22.7 | Citações no chat | ✅ | #62 | `documentos.buscar` devolve `fontes`; evento `CUSTOM zylos.fontes`; cockpit mostra as fontes e grava "Fontes: [1] ..." (teste `fontes_aparecem_sem_repetir_e_ficam_na_resposta`) | testes; Rust: ok |
| 22.8 | Reindexação incremental | ✅ | #62 | hash por pedaço: mudar um documento só recalcula o que mudou; trocar o modelo reindexa a coleção sozinho (`tests/busca.rs`) | testes; Rust: ok |
| 22.9 | Modelo local rápido em CPU sem AVX-512 | 🔵 | #82 (parte 1) | Achado no #80 (2026-12-01): no runner AMD EPYC 7763 (Zen 3, só AVX2) o e5-large int8 no `tract` levou 1970 s no primeiro documento da avaliação (47 pedaços), contra 33 s num EPYC 9V74 com AVX-512, cerca de 60 vezes mais lento. Parte 1 feita: pesos u8 do `MatMulInteger` (padrão do onnxruntime) são convertidos para i8 na carga (`pesos_u8_para_i8`, resultado idêntico bit a bit, teste `pesos_u8_viram_i8_sem_mudar_o_produto`; `ZYLOS_RAG_PESOS_U8=1` desliga); em emulação AVX2 (`TRACT_X86_KIND=amd TRACT_CPU_ISA=-avx512f`) i8 é ~1,8x mais rápido que u8. Novo exemplo `perfil_modelo` e passo de CI "Perfil do modelo local" medem 4 variantes no runner real para achar o resto da diferença | Aberto até o perfil do CI mostrar o tempo por pedaço no EPYC 7763 |

**Aceite da fase F22** (auditoria com build, testes e execução real):

- [x] ≥ 85% top-5 em 200 perguntas no CI com modelo local: **88,0%** (acerto@1 60%, MRR@10 0,712, 2,5 s/consulta) no job `rag-modelo` do PR #62, commit `64eabe2`; `evals/rag/RESULTADO.md`
- [x] Aba Documentos sem 404, coleções reais: gateway real (2026-11-30) listou, criou `rh/ferias.md`, buscou ("quantos dias de férias tenho" → Férias em 1º, por palavras e significado) e só a coleção inexistente deu 404 com problem+json; no cockpit, `colecao_que_nao_existe_cai_na_primeira` e o E2E Chrome verdes

### F23 — Cockpit sem casca

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 23.1 | Inventário das abas | ✅ | #88 | `docs/cockpit-abas.md` gerado pelo teste de navegador (`--inventario`): rotas que cada aba chamou de verdade, status, o que aparece e a situação (real / sem rota / erro; o SOAR sai como "sem rota", junto com as abas locais Logs, Voz, Temas e Colaboração) | local 2026-12-01: 44 abas, todas as rotas 2xx; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.2 | Consertar as três conhecidas | ✅ | #88 | Personalidades: `GET/POST /personalities`, `GET/DELETE /personalities/:slug`, registro em disco (`data/personalities.db`) com as padrão; painel lista, filtra, cria e apaga, sem "Sprint". Skills: `GET /skills/instaladas(/:nome)` (as mesmas pastas de `skills.listar`), painel com instruções e "Testar no chat"; o painel de benchmark falso (`benchmarks.rs`) saiu. Documentos já sem 404 desde o F22 | `personalities_api` 3 testes; navegador: Personalidades mostrou as 6 padrão, Skills e Documentos 2xx; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.3 | Reduzir as abas | ✅ | #88 | `tabs::Area` com 7 áreas (Conversar, Agentes, Trabalho, Conhecimento, Qualidade, Governança, Sistema); 6 experimentais (avatares, temas, reações, voz, colaboração, federação) só com "Modo avançado"; teste `cada_aba_mora_em_uma_area_so`; a paleta de comandos também esconde as experimentais fora do Modo avançado, lido ao carregar a página (`build_static_index_has_pages_and_commands`) | cockpit `--lib` 267 testes; navegador clica cada aba pela barra; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.4 | Teste de navegador por aba | ✅ | #88 | crate `zylos-cockpit-navegador` (Rust, WebDriver no chromedriver): gateway real com dados vazios, abre cada aba pela barra, falha com erro de console (SEVERE) ou requisição 4xx/5xx/falha de rede, salva captura por aba e relatório; job `navegador` no CI | local 2026-12-01 (Chrome 158): **44 de 44 abas sem erro**; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.5 | Remover simulação | ✅ | #88 | Metas com escrita real (`POST /goals`, `/goals/:id/status`, `/goals/:id/krs`, `/goals/krs/:kr`, `GET /goals/:id/detalhe`; em disco `data/goals.db`) e painel de OKRs; Tarefas = quadro de todas as empresas; DAG do Swarm = árvore real de execuções e subagentes (`pai_id` no resumo da execução); laços de consulta param ao fechar a aba (`components/vivo.rs`); o teste de navegador ganhou "parado no Chat" (pega consulta de aba fechada: falhou no código antigo com `/sentinel/*`, passa no novo) e "jornadas" (cria meta e personalidade pela interface). Os componentes mortos `PresenceIndicator`/`ConflictResolver` do `auth_login.rs` (CRDT de mentira, nunca usados; a tela real de conflito é o `collab_panel.rs`) saíram junto com a linha em `scripts/simulados_permitidos.txt`. Fica para o F21: dados de exemplo do SOAR | `goals_api` 4 testes; navegador local: 46 de 46 itens sem erro; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.6 | Acessibilidade | ✅ | #88 | axe-core (baixado no teste, conferido por sha256) roda em cada aba do teste de navegador e cada violação WCAG 2.1 A/AA vira erro; corrigidos: `aria-*` proibido no contêiner de avisos, contraste do texto apagado, `select` sem nome, região rolável sem foco, lista com `div`; jornada "aprovação pelo teclado" cria um pedido, vai com Tab até "Permitir uma vez" e aperta Enter, e confere no gateway que não sobrou pendente. Sem `ZYLOS_NAV_AXE` o teste para (pular só com `ZYLOS_NAV_SEM_AXE=1`, de propósito) | navegador local com axe: 46 de 46 sem erro; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.7 | Desempenho | ✅ | #88 | O teste de navegador mede o tempo até interativo com CPU 4x mais lenta e rede de 20 Mbit/s/40 ms: frio (primeira visita, sem cache) até a casca montar, quente até barra lateral e painel sem esqueleto; acima de 3 s (`ZYLOS_NAV_INTERATIVO_MS`) a linha `abertura` vira erro. Abas pesadas já vão no módulo `extras` carregado sob demanda; o CI segue barrando módulo principal acima de 1 MB gzip | release local: frio 1,3 a 1,5 s, quente 0,3 a 0,4 s; principal 2,1 MB (816 KB gzip), extras 1,8 MB (692 KB gzip); mordida: com limite de 1 s a linha `abertura` falha (1264 ms); auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.8 | i18n completa | ✅ | #88 | Texto de tela com as duas línguas lado a lado: `t!("Salvar", "Save")` e `tf!("{n} casos", "{n} cases")` (esquecer o inglês não compila); cerca de 1.100 textos das telas, avisos, erros e rótulos traduzidos, e os painéis que estavam em inglês (Segurança, Consciência dos agentes, Evolução de skills, Governança, Auditor da frota) ganharam o português. O idioma fica no navegador (`zylos-idioma`) e trocar recarrega a página, assim o módulo `extras` também troca. Testes: `textos_da_tela_passam_pela_traducao` falha se um texto de `view!` (nó de texto ou `placeholder`/`title`/`aria-label`/`alt`) ficar sem `t!`; `chaves_do_codigo_existem_nos_dois` agora lê todos os arquivos (antes, uma lista fixa de 6). Jornada "idioma" no navegador troca para inglês em Preferências, confere "Language" e "Create goal" (Metas) e volta. Fora: os dados de exemplo do SOAR (F21) | cockpit 267 testes; navegador 47 de 47; mordida: tirar o `t!` do título de Metas faz o teste falhar apontando o arquivo; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.9 | Rastro visual estilo LangSmith | ✅ | #88 | Aba Execuções: cascata de spans (`GET /execucoes/:id/rastro`) com início e duração em escala, tokens e custo por passo; subagentes aninhados depois do passo que os criou; abrir um span mostra os atributos e "Bifurcar daqui (passo N)"; "Comparar com..." põe duas execuções lado a lado (tabela B − A e as duas cascatas). Código em `components/rastro_visual.rs` + `linha_do_tempo.rs` (o `rastreios_panel.rs` do plano é o rastreamento de sites, não de execuções). O teste de navegador ganhou um bot com modelo falso OpenAI-compatível e a jornada "rastro" (executa, abre a cascata, bifurca do passo 2, compara, roda o axe nessa tela); o gateway do teste agora usa uma casa própria (`HOME`), antes gravava execuções no `~/.zylos` de quem rodava | `rastro_visual` 5 testes; navegador local 47 de 47; mordida: com o botão renomeado a jornada falha ("botão Bifurcar daqui (passo 2) não achado"); auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |

**Aceite da fase F23** (auditoria com build, testes e execução real):

- [x] Todas as abas passam no teste de navegador sem erro de console nem requisição falha: job "Cockpit no navegador (todas as abas)" verde no CI do #88 (head 26c2a35) e local 2026-12-02 47 de 47 com axe; inventário em `docs/cockpit-abas.md` com a situação de cada aba (SOAR "sem rota", dados de exemplo ficam para o F21)

### F24 — Destino dos crates órfãos

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 24.1 | Confirmar órfãos com `cargo tree -i` / `cargo udeps` | ✅ | #86 | `cargo metadata` no master `6acc349`: 20 crates sem nenhum pacote dependendo (normal ou build); `cargo udeps` não usado (precisa de nightly) — a pergunta é "quem depende", e o grafo do metadata responde exato | script do grafo reproduzido no teste 24.3 |
| 24.2a | Ligar: egress, vault, independent-verifier, audit-log, router, panel, browser-persistent, hermes-adapter | 🟡 | #86 | já ligados antes desta fase: egress, vault, audit-log (F14/F16); independent-verifier é o binário `zylos-verificar` (14.10). Reservados com tarefa dona no teste: router (25.1k), panel (25.1e), hermes-adapter (27.7), mobile (25.3 e F29). browser-persistent foi arquivado: `cdp::OpcoesNavegador::perfil` já faz perfil persistente. #116: panel ligado no painel de juízes do gateway (`panel_deliberate`): voto de quem julga o próprio trabalho (`gerador_id` = `judge_id`) sai, aprovação sem vestígio é marcada como falso sucesso e veta com `exigir_vestigios`; corrigido o guardrail do crate, que olhava texto vazio e ficava sempre ativo. hermes-adapter sai no #89 (27.7). Restam router (25.1k, não começou) e mobile (frente do celular, #92) | fica 🟡 até router e mobile serem ligados; teste `arquitetura` passa com 3 reservados |
| 24.2b | Fundir: hitl, ag-ui, model-config, task-durability, templates, spaces, learn/cerebelo, docker→sandbox | ✅ | #86 | nada a fundir: hitl já tinha sido fundido (F15); ag-ui reimplementado em `zylos-agente::agui`; model-config coberto por `bots_api` + `zylos-pensar`; docker por `zylos-sandbox::docker_sandbox`; task-durability arquivado com nota para a 26.5; templates, spaces, learn, cerebelo sem uso → arquivados com destino em `arquivo/README.md` | conferido crate a crate em `arquivo/README.md` |
| 24.2c | Arquivar: bot-system, core, proof, resolver, a2m, brief/triage se sem uso (mover para `arquivo/crates/`) | ✅ | #86 | 16 crates em `arquivo/crates/` (a2m, ag-ui, bot-system, brief, browser-persistent, cerebelo, core, docker, learn, model-config, proof, resolver, spaces, task-durability, templates, triage) + 7 módulos simulados sem uso em `arquivo/modulos/` (browser: headless, fingerprint, context; sandbox: antidetect, profile_store, screen_share, secure_input). `exclude = ["arquivo"]`; 10 linhas F24 saíram de `simulados_permitidos.txt` | build e testes no CI do PR |
| 24.3 | Teste de arquitetura: nenhum crate do workspace sem dono | ✅ | #86 | `examples/tests/arquitetura.rs`: todo crate é dependência de app/teste/exemplo/xtask ou tem binário, ou está em `RESERVADOS` com tarefa do TRACKRECORD não ✅; falha também se reservado ganhou dono ou se há pasta com Cargo.toml fora do workspace | CI do PR |
| 24.4 | Atualizar PROJECT_STRUCTURE.md e ARCHITECTURE.md | ✅ | #86 | §2.3 do ARCHITECTURE.md e §3 do PROJECT_STRUCTURE.md trocam a lista de 21 órfãos por arquivados (16) e reservados (4), apontando `arquivo/README.md`; árvore ganha `arquivo/` e o total de crates vai a 39 | conferido contra `ls crates` e o teste 24.3 |

**Aceite da fase F24** (auditoria com build, testes e execução real):

- [ ] Nenhum crate órfão (falta ligar os 4 reservados: 25.1k, 25.1e, 27.7, 25.3); tempo de build limpo medido antes e depois: `cargo check --workspace --all-targets --exclude zylos-desktop-app` do zero, mesma máquina (4 vCPU), 181 s e 843 unidades antes → 178 s e 827 depois. O ganho de tempo é pequeno porque os crates arquivados eram leves e o grosso é dependência externa; saíram 22,4 mil linhas de Rust da compilação, do clippy e da revisão

### F25 — Superioridade sobre os concorrentes

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 25.1a | crawl4AI: login/sessões, XPath, rolagem/cliques, esquema JSON, filtro BM25+embedding, deep crawl; benchmark 50 páginas reais | 🟡 | #85 | `crates/zylos-rastreador` (XPath pelo `skyscraper`, `esquema` com conversão de tipos e validação, `sessao`, `acoes`, `filtro`, `orcamento`, `nota_minima_link`; traços `Credenciais` e `Embutidor`), `zylos-ferramentas::roteiro` + `navegador::Sessoes::{html_com_roteiro, entrar}` (aba isolada por contexto, um Chrome por perfil), `apps/zylos-gateway/src/crawl_perfis.rs` (`/crawl/perfis` sobre o `zylos-browser-persistent`, senha `{{cofre:NOME}}`), ponte do gateway para o cofre do tenant e os embeddings do F22; `evals/rastreador/paginas-50.txt`, `bench_rastreador`, `docs/benchmarks/scripts/real_50.py` e workflow "Benchmark do rastreador"; `docs/rastreador.md` | Crate: XPath com base relativa, atributos e `count()`; esquema converte "R$ 1.234,50" e acusa o caminho; cookies abrem a área logada e não vão ao cache; perfil e ações chegam ao navegador; cookie do cofre nunca vai ao estado; filtro poda os links da página irrelevante; orçamento de bytes e de irrelevantes. Chrome real (`navegador_roteiro`): rolagem infinita + "carregar mais" = 26 itens, cookies isolados por aba, login com senha errada recusado e com a certa guardado no perfil. Gateway (`crawl_perfis`): perfil de cookies, cofre, apagar, e login no Chrome com senha do cofre seguido de rastreamento logado. **Falta** a medida das 50 páginas reais contra o crawl4AI, que roda no runner do PC. Rust: ok (scripts de comparação em Python ficam fora do sistema, como o do LangGraph) |
| 25.1b | langflow: blocos automáticos do registro, passo a passo, playground, fluxo como API; importar 10 fluxos e rodar 8 | ✅ | #85 | `crates/zylos-fluxos/src/langflow.rs` (importador refeito: entradas, prompts com variáveis ligadas, agentes com tarefa e ALMA, ferramentas ligadas em `tools` viram permissões do bot), criação dos bots `lf-*` com `provedor = "padrao"` em `fluxos_api.rs`, passo a passo (`Contexto.passo_a_passo`, evento `esperando` com a entrada, `POST .../continuar`, estado ao vivo no GET da execução), `GET /fluxos/:id/api` (JSON e HTML com curl), `GET /fluxos/ferramentas` (registro como blocos), controles no editor do cockpit; `evals/langflow` (27 exemplos do langflow 1.13.5, sem o código dos componentes); `docs/fluxos.md` | `tests/langflow_exemplos.rs`: os 27 importados sem ajuste e rodados com modelo falso como padrão da instalação: **10 de 10** da galeria de começo e **23 de 27** (os 4 restantes pedem busca na web ou documentos indexados); o bot do Simple Agent sai com `web.buscar` e `web.ler`. `tests/fluxos_api.rs`: passo a passo para em cada bloco e só anda com `continuar`, mostra a entrada preenchida, cancela durante a espera, 409 fora do modo; página da API em JSON e HTML; blocos de ferramenta. Unidade do importador (2). Rust: ok. Os JSON do langflow são dados de teste (licença MIT, atribuição no README) |
| 25.1c | langgraph: API de grafo explícita, time-travel na UI, store de longo prazo, streaming de estado; 5 exemplos oficiais | ✅ | #85 | `crates/zylos-grafo` (motor Pregel por passos com redutores, checkpoints com pai e ramo, time-travel `atualizar_estado`/`retomar_de`, interrupção antes/depois/de dentro do nó, subgrafo, eventos; `GuardiaoEmPasta`; `ArmazemEmPasta` com embeddings do F22; `prontos` com ReAct e a economia do F25.2; `declarativo` em JSON com nós modelo/bot/definir/humano/subgrafo/lembrar/recordar), `apps/zylos-gateway/src/grafos_api.rs` (`/grafos`, threads, histórico, SSE, editar estado, retomar, cancelar, `/grafos-memoria`), aba Grafos do cockpit (`grafos_panel.rs`, linha do tempo com ramos, editar e continuar), `bench_grafo` + `docs/benchmarks/scripts/grafos_langgraph.py`; `docs/grafos.md` | `tests/exemplos_langgraph.rs` (11: os 5 padrões e a mecânica), `tests/declarativo.rs`, `tests/armazem_pasta.rs`, gateway `tests/grafos_api.rs` (reflexão, humano, nó bot, memória entre threads, time-travel, apagar), cockpit 3 unidades (ramos, mudanças). Benchmark contra o LangGraph 1.2.24, mesmo provedor falso e mesmos prompts: 5/5 resultados iguais; tokens 222/225 (ReAct), 222/225 (humano), 158/158, 196/196, 236/236; soma **1.034 contra 1.040**. Nos três sem ferramenta o pedido é só o prompt e os dois mandam os mesmos caracteres. Rust: ok (o script Python é a exceção c) |
| 25.1d | deepagents: subagentes com contexto isolado, FS virtual com instantâneos, pesquisa profunda citada (20 fontes) | 🟡 | #85 | `crates/zylos-agente/src/pesquisa.rs` (conferência das citações: `[n]` com entrada, URL lida, mínimo de fontes; pedido de correção), `[pesquisa]` no `bot.toml`, `fontes_lidas` (de `web.ler` e dos subagentes) e `citacoes` na execução, resposta da filha cortada em 12.000 caracteres, `crates/zylos-agente/src/instantaneos.rs` (estado inicial e um instantâneo por passo que escreveu, conteúdo por sha256 sem repetir, ler/diff/restaurar), `apps/zylos-gateway/src/instantaneos_api.rs`, selo no cockpit, perfis `docs/exemplos/bots/pesquisa-profunda` e `pesquisador-web`, web local de Merovia (`zylos_e2e::corpus_pesquisa`), `bench_pesquisa`, `docs/benchmarks/scripts/pesquisa_deepagents.py` e workflow "Benchmark de pesquisa profunda"; `docs/agente.md` | Gateway `tests/pesquisa_profunda.rs`: 4 subagentes leem 5 páginas cada; o primeiro relatório (URL inventada, 19 fontes) volta, o segundo passa com 20 fontes lidas; o texto das páginas nunca chega ao modelo do pai. Instantâneos: estado inicial vazio + escrever + editar, arquivo por passo, diff, restaurar ao passo 1 e ao 0. Unidade: conferência (4), instantâneos, corte da resposta, corpus. Script do deepagents 0.7.44 rodado aqui contra modelo falso (cria o agente, delega, soma os tokens dos subagentes). **Falta** a medida com modelo real (20 fontes e menos tokens que o deepagents), que roda no runner do PC pela GhostCLI. Rust: ok. `pesquisa_deepagents.py` roda o concorrente (exceção c da regra 7) |
| 25.1e | langsmith/smithtune: otimizador de prompt (+10 pts em 50 casos), minerador de skills, comparação de experimentos, CLI com paridade, export OTLP/Langfuse/Phoenix | 🟡 | #85 | `crates/zylos-agente/src/otimizador.rs` (treino/validação, pedido de variações, leitura, explicação), `minerador.rs` (sequências repetidas → SKILL.md), `apps/zylos-gateway/src/otimizacoes_api.rs` (`/otimizacoes`, `/aplicar`, `/skills/sugeridas`), CLI `eval importar/comparar/otimizar/skills` e `rastros exportar --enviar`, `evals/otimizador/formato-50.jsonl`, `bench_otimizador` e workflow "Benchmark do otimizador"; `docs/agente.md` | Com provedor falso (`tests/otimizacoes_api.rs`): a original tira 0, a variação certa é escolhida no treino, validação 0 → 100, explicação e `aplicar` com cópia da anterior. Unidade: divisão reprodutível, pedido só com erros, leitura tolerante, minerador. **Falta** a medida com modelo real (+10 pontos em 50 casos), que roda no runner do PC pela GhostCLI; a comparação de experimentos na interface é do F23.9. Rust: ok |
| 25.1f | vercel/sandbox: API pública `/sandboxes` + SDK Rust/TS, cotas, URL de pré-visualização (< 5 s com Docker) | ✅ | #85 | `crates/zylos-sandbox/src/sandboxes.rs` (motor sobre o Docker: criar, exec com prazo e em segundo plano, arquivos por tar, instantâneo por commit, tempo de vida, faxina), `apps/zylos-gateway/src/sandboxes_api.rs` (rotas por tenant), `max_sandboxes` na cota, SDK Rust `zylos_sandbox::cliente` e TS `sdk/typescript/sandbox`; `docs/sandbox.md` | `tests/sandboxes_api.rs` com Docker: criar + `pip install six` + escrever site + `http.server` em segundo plano + abrir a URL = **2,4 s** (criar 0,4 s); instantâneo vira sandbox novo com arquivo e pacote; outro tenant 404; cota; sem rede de verdade; prazo; faxina do vencido. SDK Rust contra o gateway em HTTP; SDK TS (`tsc --strict`) rodado com o Node contra o binário `zylos-gateway`. No CI: job Test Docker com `ZYLOS_EXIGIR_DOCKER=1`. Rust: ok (SDK TS é a exceção 7 da regra, cliente fino fora do sistema) |
| 25.1g | maestro: gravação de fluxo, asserções visuais, paralelo, relatório com vídeo; iOS via simctl (por último) | 🟡 | #85 | `zylos_ferramentas::mobile::{visual, gravar, relatorio}`: passos `parecido_com` (referência na pasta do fluxo, gravada na 1ª vez, limiar por canal, barra de status fora, `regiao`, `diferenca-N.png` em vermelho) e `ver_na_imagem` (OCR do `zylos-vlm-ocr`, `ZYLOS_VLM_OCR_URL`); gravação pelos toques (`getevent -lt` → gestos → `tocar` pelo texto único/id/ponto, `digitar` pelo texto novo do campo, teclado na tela ignorado pela moldura da janela do IME, senha vira marcador) com `Fluxo::para_yaml`; `rodar_em_paralelo` (repartir ou em cada aparelho), `Gravacao` (`screenrecord` em pedaços de 170 s, `pkill -2`, `pull`) e relatório HTML sem JavaScript (tempo do passo é link para o vídeo naquele ponto). `zylos-cli mobile`: `--dispositivo` repetido, `--todos`, `--em-cada`, `--video`, `--atualizar-referencias`, `--gravar --app`, `relatorio.html` sempre. Workflow "Fluxos mobile no emulador Android" (à mão e semanal) com `docs/exemplos/mobile/ci/configuracoes.yaml`; `docs/mobile.md` | `tests/mobile_maestro.rs` com `adb` falso de dois aparelhos: grava o login pelos toques (digitar no lugar do toque no campo, toque no teclado fora, Entrar pelo texto, voltar) e o YAML gravado roda no outro aparelho; `parecido_com` grava, passa, falha com a diferença e passa com região; `ver_na_imagem` sem OCR explica o que falta; 2 fluxos × 2 aparelhos ao mesmo tempo com vídeo de cada um e HTML; repartido roda cada fluxo uma vez. Unidade: comparação (ruído, barra, região, tamanho errado), leitor de `getevent` (emulador com escala e aparelho com `BTN_TOUCH`), moldura do teclado, alvo do toque, YAML de volta igual para todos os passos, HTML. **Falta**: a 1ª rodada do workflow no emulador; o fluxo de login em app de exemplo do aceite (o app de exemplo vem com o app Android em Rust do F29; hoje a CI usa as Configurações do Android); iOS via `simctl` num runner `macos-latest` (adiado pelo plano). Rust: ok (YAML e workflow são dados) |
| 25.1h | paperclip/agency-agents/ruflo: catálogo curado, contratar persona em 1 clique, hooks de ciclo de vida, relatório semanal; empresa de 5 agentes cumpre meta | ✅ | #85 | `[[ganchos]]` no `bot.toml` (`zylos_pensar::bots::Gancho`: antes/depois de ferramenta e ao concluir, ferramenta do bot ou aviso, `bloquear`) e o laço em `zylos-agente` (`rodar_gancho`, sem pular aprovação nem egress), `crates/zylos-empresa/src/relatorio.rs` (relatório semanal), `POST /empresas/:nome/contratar`, `GET /empresas/:nome/relatorio[s]` e a gravação semanal às segundas, catálogo com 50 personas (19 novas, textos próprios, `origem`/`licenca` na lista), botões Contratar e Relatório da semana no cockpit; `docs/empresa.md`, `docs/agente.md` | `tests/empresa_cinco.rs`: empresa de 5 agentes montada pelo catálogo (diretor instalado + 4 contratações num clique, bots com o modelo padrão) recebe a meta da semana, o diretor planeja 4 tarefas, o pulso trabalha até a revisão, a única intervenção é aprovar, o pulso termina e o relatório mostra a meta cumprida, 4 feitas e gasto dentro do orçamento de US$ 0,50; relatório gravado uma vez na segunda. `zylos-agente/tests/ganchos.rs` (3): depois da ferramenta a falha vira erro com a saída do gancho; antes, um aviso que bloqueia impede a escrita, gancho com ferramenta que o bot não tem barra, ferramenta que pede aprovação não roda pelo gancho; ao concluir, a resposta volta até a verificação passar. Unidade: ganchos no `bot.toml` (lidos e recusados quando mal feitos), relatório semanal. Rust: ok |
| 25.1i | ecc: AGENTS.md/CLAUDE.md lidos pelo agente de código, hooks pré-commit, skills de código; 10 tarefas | ✅ | #85 | `crates/zylos-agente/src/regras.rs` e `[programador] regras` (raiz no prompt de sistema, subpasta junto do resultado, `regras_lidas`), `[programador] pre_commit` (ganchos antes do `git.commit` com `codigo.executar`; gancho falha também por `codigo_saida` ≠ 0), skills do repositório em `skills.*` (`.zylos/skills`, `.agents/skills`, `.claude/skills`, sem tomar o lugar das instaladas), 5 skills de código em `docs/exemplos/skills/codigo`, `docs/benchmarks/regras-repositorio/tarefas.json` (10 tarefas), `zylos_e2e::regras_repo` (montagem e conferência), `bench_regras` e workflow "Benchmark de regras do repositório"; `docs/agente.md` · aceite no PC 2026-12-18 (#438): exemplo de benchmark com modelo real da GhostCLI: bench_regras com modelo real: as 10 tarefas seguiram a regra do AGENTS.md do repositorio. | `zylos-agente/tests/regras_repositorio.rs`: a regra da raiz está no prompt desde a primeira volta, a da subpasta chega com a primeira escrita em `src/` e só uma vez, o pré-commit barra o commit com TODO e deixa o corrigido; sem `regras`, nada entra. Unidade: leitura e corte das regras, caminhos; skills do repositório listadas e lidas, a impostora não troca a instalada; conferência do benchmark aprova a solução certa e reprova a errada nas 10 tarefas (e reprova todas sem mudança). **Falta** a rodada com modelo real (aceite 10 de 10) no runner do PC. Rust: ok (o Python das tarefas é dado de teste) |
| 25.1j | CopilotKit/OpenMausBot: teste com cliente CopilotKit oficial, pacote `@zylos/agui`, STATE_DELTA do cliente | ✅ | #85 | `crates/zylos-agente/src/cliente.rs` (ferramentas do cliente que terminam a execução com a chamada, estado compartilhado com `estado.atualizar` → `STATE_DELTA`, contexto da tela no sistema), `agui.rs` (snapshot com o estado do cliente), `apps/zylos-gateway/src/agui_api.rs` (`tools`, `state`, `context`, mensagens `assistant.toolCalls` e `tool` no histórico, continuação depois do resultado), pacote `sdk/typescript/agui` (`@zylos/agui`: `agenteZylos`, `decidir`, `responder`; README com exemplo Next.js + React), `servidor_agui` e o modo copiloto do `modelo_falso` | Gateway `tests/agui_cliente.rs` (2: ferramenta do cliente e continuação; estado vai e volta, chaves do zylos protegidas, contexto). Clientes oficiais contra o binário: `teste/compat.mjs` com `@ag-ui/client` 1.0.5 (5/5: texto, ferramenta do cliente com resultado, estado por `STATE_DELTA` aplicado pelo `HttpAgent`, contexto, `threadId`) e `teste/copilotkit.mjs` com `@copilotkit/runtime` + `@copilotkit/core` 1.91.0 (3/3: texto, ferramenta do frontend com handler e continuação automática, estado compartilhado) — o `CopilotRuntime` usa o zylos como agente sem adaptador. Telemetria do CopilotKit desligada no teste. Rust: ok. O `@zylos/agui` é um SDK cliente opcional para apps de terceiros, fora do sistema; o zylos funciona sem ele e o `@ag-ui/client` oficial serve direto. O plano pede esse pacote (linha do CopilotKit na seção 25) |
| 25.1k | AnyModelBot/grok-bot: `zylos-router` ligado, Discord e WhatsApp nativos, cache de prompt com telemetria | ✅ | #85, #225 | `crates/zylos-agente/src/roteador.rs` (`CerebroRoteado`: políticas ordem, custo, latência e tarefa; saúde dos modelos da instalação, quem cai fica 30 s de lado), `[modelos] rotear` no `bot.toml` (custo por volta da tabela de preços), `apps/zylos-gateway/src/telemetria_api.rs` (`GET /modelos/telemetria`: latência, quedas e respostas por modelo; acerto do cache de prompt por bot, por tenant), `UsoConversa.cache_fora_da_entrada` + `Gasto.tokens_entrada_total` (a Anthropic conta o cache fora da entrada, a OpenAI dentro), `apps/zylos-gateway/src/canais_nativos.rs` (Discord pelo Interactions Endpoint com Ed25519, resposta adiada e botões; WhatsApp Cloud API com verificação, HMAC-SHA256, botões de resposta e sem repetir mensagem reenviada; listas de quem pode falar), as duas rotas fora do login e do filtro de `Host` (a assinatura é a autenticação), `docs/canais.md` e `docs/agente.md` | Gateway `tests/canais_nativos.rs` (3: Discord responde usando a calculadora e edita a mensagem; PING, sem assinatura, corpo trocado, pedido velho e usuário fora da lista recusados; WhatsApp verifica o token, recusa HMAC errado, responde usando ferramenta e não repete a mensagem reenviada; bot com `rotear` e o principal fora do ar (503) termina com a resposta e a telemetria mostra a queda e a resposta), 4 unitários dos canais, 3 do roteador e 1 da taxa de acerto. Rust: ok. Discord e WhatsApp contra os serviços reais pedem app e túnel do Victor; o formato segue a documentação oficial `zylos-router` arquivado no #225. |
| 25.1l | grok-build: diff revisável, testes no sandbox, laço testa-corrige, delegação; 7 de 10 bugs semeados | ✅ | #85 | `crates/zylos-ferramentas/src/diff.rs` (diff unificado por maior subsequência comum, 3 linhas de contexto), `dados.diff` e `arquivos::previa` em `arquivos.escrever/editar`, `testes.rodar_isolado` em `codigo.rs` (testes no contêiner sem rede, sem aprovação), `unittest` quando falta `pytest`, `[programador]` no `bot.toml` (`testar`, `max_rodadas`, `revisar_edicoes`), laço no `zylos-agente` (`LacoTestes`; a rodada automática respeita `[aprovacao]`), `previas` na pausa e no AG-UI, `VisaoDiff` no cockpit (linha do tempo e caixa de aprovação), `docs/benchmarks/bugs-semeados` (10 bugs), `bench_bugs` e workflow "Benchmark do agente de código"; `docs/agente.md` · aceite no PC 2026-12-19 (#455): 10/10 bugs corrigidos, aceite_7_de_10 true; os bugs com _ no id comecaram e foram corrigidos (158 a 396 s por bug). | aceite no PC 2026-12-19 (#455) |
| 25.1m | rerun: visualizador de capturas/séries por passo, linha do tempo navegável (20 capturas) | ✅ | #85 | `zylos_agente::capturas` e `Agente::com_capturas` (toda imagem de resultado de ferramenta vira arquivo em `.capturas/<execução>/`, o passo ganha `capturas`; limites de tamanho, tipo e quantidade; só nomes gerados são lidos de volta); `apps/zylos-gateway/src/quadros_api.rs` (`GET /execucoes/:id/quadros` com quadros e métricas no mesmo eixo, `GET /execucoes/:id/quadros/:arquivo`); cockpit `components/quadros.rs` embaixo do rastro (quadro a quadro com botões, barra e setas, linha do tempo dos passos com altura pelos tokens e cursor no instante do quadro, clique no passo pula para o quadro); `docs/agente.md` | `apps/zylos-gateway/tests/quadros.rs`: execução real com modelo falso e uma ferramenta que devolve imagem, 4 chamadas por volta em 5 voltas = **20 quadros** em ordem (índice, passo e instante crescentes), cada imagem servida é a da chamada certa (as 20, sem repetir nem faltar), métricas de todos os passos, nome forjado 400 e quadro inexistente 404. Unidade: guardar/ler/recusar nomes (agente); leitura, quadro do instante, navegação pelo clique, barras e tempos (cockpit); i18n e `cargo check` wasm. Rust: ok |
| 25.1n | hallmark, raven e demais: reler README e encaixar | ✅ | #85 | READMEs relidos e encaixe em `docs/reverse-engineering/encaixe-25-1n-2026-12-02.md`. Hallmark: `zylos_ferramentas::design` (`design.conferir`, piso/reflexo/acabamento, `ignorar` com motivo só fora do piso, `passou` para gancho). Smithtune: `zylos_agente::trajetorias` (execuções boas viram exemplos de chat com ferramentas, divisão por hash com semente, manifesto e descartes com motivo), `GET /api/v1/trajetorias`, `zylos-cli rastros trajetorias`. Raven e rerun-build já estão no F32; maestro e rerun-io são 25.1g/25.1m. `docs/agente.md`, `docs/ferramentas.md` | `design.rs`: 4 testes (página cheia de vícios falha em cada regra, página cuidada passa e reflexo se libera com motivo mas piso não, foco e redução em outro arquivo valem, contraste WCAG). `tests/ganchos.rs`: `design.conferir` como gancho `ao_concluir` barra a página com vício e deixa passar depois do conserto. `trajetorias.rs`: 2 testes (exemplo no formato de chat com ferramentas; descartes com motivo e divisão estável). `tests/quadros.rs`: a execução de 20 fotos vira exemplo com 20 resultados de ferramenta, sem imagem, com a definição da ferramenta. CLI: `trajetorias_em_jsonl`. Rust: ok |
| 25.2 | Eficiência de tokens: tokens por tarefa ≤ LangGraph | ✅ | #85 | `crates/zylos-agente/src/economia.rs` (esquema compacto, descrição curta com ajuda completa no erro, nome curto sem ambiguidade, carregamento preguiçoso com `ferramentas.abrir` acima de 16 ferramentas, resultados antigos encurtados, sem `tool_choice: auto` nem `content: null`); `docs/agente.md` | `bench_agente` 30 tarefas contra o `modelo_falso`: **223,4** tokens/tarefa, 30/30 certas; LangGraph 1.2.24 rodado de novo na mesma máquina: 226,0; com `ZYLOS_ECONOMIA_TOKENS=0`: 350,4. 13 ferramentas nativas: esquemas de 5.658 → 3.651 caracteres. Testes de zylos-agente, zylos-pensar, zylos-gateway e zylos-e2e ok; clippy `-D warnings` ok. Rust: ok |
| 25.3 | Celular: PWA + pareamento por QR, aprovar pelo celular | 🟡 | ver F29 | Parcial, entregue pela F29: pareamento por QR (`relay_api.rs`, `qr_svg`), papéis de leitor e aprovador no celular (`celular/acesso.rs`) e o cockpit já tem service worker (`sw.js`). Falta o app instalável (PWA) testado no celular | Testes da F29 (blocos A a C). Achado na conferência de 2026-12-09 (estava ⬜). Pendente para ✅: aprovar uma ação real pelo celular. Rust: ok |

**Aceite da fase F25** (auditoria com build, testes e execução real):

- [ ] Cada linha da tabela 25.1 com seu aceite mensurável cumprido
- [ ] Tokens por tarefa ≤ LangGraph
- [ ] Aprovar pelo celular

### F26 — Qualidade, segurança e release 2.0

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 26.1 | Modelo de ameaças atualizado | ⬜ | — | — | — |
| 26.2 | Fuzzing | ⬜ | — | — | — |
| 26.3 | Testes de propriedade | ⬜ | — | — | — |
| 26.4 | Revisão de segurança dirigida | ⬜ | — | — | — |
| 26.5 | Várias réplicas (modo servidor) | ⬜ | — | — | — |
| 26.6 | SBOM e proveniência | ⬜ | — | — | — |
| 26.7 | Benchmarks de novo | ⬜ | — | — | — |
| 26.8 | Documentação | ⬜ | — | — | — |
| 26.9 | Release 2.0 | ⬜ | — | — | — |

**Aceite da fase F26** (auditoria com build, testes e execução real):

- [ ] Métricas da seção 7 do plano batidas
- [ ] Release 2.0 só com CI verde

### F27 — Interoperabilidade (MCP, agentes de código, ACP, A2A)

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 27.1 | Núcleo MCP compartilhado | ✅ | #89 | `crates/zylos-mcp-servidor` (trait `Backend`, sem HTTP); versões 2025-11-25/06-18/03-26/2024-11-05 negociadas; `tests/protocolo.rs` (compatibilidade, erros, progresso, elicitation, cancelamento) | build+testes+clippy; auditoria isolada 2 (juiz sem contexto) APROVADA depois de corrigir os 13 achados da 1; Rust: ok |
| 27.2 | Transporte stdio | ✅ | #89 | `zylos-cli mcp` (cliente do gateway, embutido ou `--autonomo` = `zylos-gateway --mcp-stdio`); `tests/mcp_stdio_binario.rs` (binário real), teste da ponte na CLI; Claude Code real: `claude mcp list` → √ Connected | build+testes+clippy; auditoria isolada 2 (juiz sem contexto) APROVADA depois de corrigir os 13 achados da 1; Rust: ok |
| 27.3 | Ferramentas que pedem aprovação também | ✅ | #89 | pedido avulso na caixa única, progresso a cada 15 s, prazo `ZYLOS_MCP_PRAZO_APROVACAO`, elicitation, egress e livro; `tests/mcp_servidor.rs`, `tests/mcp_prazo.rs` | build+testes+clippy; auditoria isolada 2 (juiz sem contexto) APROVADA depois de corrigir os 13 achados da 1; Rust: ok |
| 27.4 | Bots como ferramentas | ✅ | #89 | `bot.<nome>` → `{resposta, execucao_id, custo, estado}`, `[mcp] expor_bots` (nenhum por padrão); testes `bot_como_ferramenta`, `bot_parado_pergunta_pelo_elicitation`, `mcp_prazo` | build+testes+clippy; auditoria isolada 2 (juiz sem contexto) APROVADA depois de corrigir os 13 achados da 1; Rust: ok |
| 27.5 | Recursos e prompts | ✅ | #89 | documentos (com busca por modelo de URI), rastro, memória de bot; personas como prompts; teste `lista_chama_recursos_e_prompts` | build+testes+clippy; auditoria isolada 2 (juiz sem contexto) APROVADA depois de corrigir os 13 achados da 1; Rust: ok |
| 27.6 | Identidade no MCP | ✅ | #89 | escopos `mcp:ferramentas`/`mcp:bots` (só em `/api/v1/mcp`), OAuth 2.1 (RFC 9728/8414/7591, PKCE S256, rotação), 401 com `WWW-Authenticate`; `tests/oauth_mcp.rs`, `escopos_e_papeis` | build+testes+clippy; auditoria isolada 2 (juiz sem contexto) APROVADA depois de corrigir os 13 achados da 1; Rust: ok |
| 27.7 | Ligar o `zylos-hermes-adapter` | ✅ | #89 | perfil `hermes` (só admin) com skills, memória, aprovação e orquestração; crate só de configuração apagado (combinado com a F24, #86); teste `perfil_hermes` | build+testes+clippy; auditoria isolada 2 (juiz sem contexto) APROVADA depois de corrigir os 13 achados da 1; Rust: ok |
| 27.8 | Trait `AgenteExterno` | ✅ | #91 | `agentes_externos/mod.rs`: `AgenteExterno` (disponível, executar com eventos e cancelamento), `PedidoAgente`, `Permissoes`, worktree, diff e id com parte aleatória preso ao bot | `cargo test -p zylos-ferramentas --test agentes_externos` (10) com agentes falsos de verdade (processos); outro bot não aplica a delegação; `modelo`/`retomar` não viram opção da CLI. Auditoria isolada (agente separado, só leitura): 0 críticos, 10 importantes, todos tratados no #91 ou escritos como limite em `docs/acp.md`/`docs/a2a.md`. Rust: ok |
| 27.9 | Claude Code | ✅ | #91 | `claude.rs`: `claude -p --output-format stream-json`, permissões viram `--allowedTools`, `--model=`/`--resume=`, ambiente sem segredos alheios | Teste com binário falso que fala o mesmo stream-json. **Falta:** rodar com o `claude` logado no PC do Victor. Limite escrito: em só leitura o Claude Code ainda lê fora da pasta. Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.10 | Codex CLI | 🟡 | #91 | `codex.rs`: `codex exec --json`, sandbox por permissão, `--model=`, ambiente limpo | Teste com binário falso. **Falta:** rodar com o `codex` logado no PC do Victor. Rust: ok |
| 27.11 | Antigravity e outros | 🟡 | #91 | Adaptador ACP genérico (`agentes_externos/acp.rs`) com fichas de fábrica `claude`, `codex`, `gemini`, `hermes` (Hermes Agent, `hermes acp`) e `antigravity` (CLI do Google Antigravity, `agy acp`), comandos conferidos na documentação oficial de cada um em 2026-12-01, e fichas do usuário (`~/.zylos/agentes_acp.toml`) | `acp_ida_e_volta.rs`: o adaptador abre o `zylos-cli acp` de verdade (processo) contra um gateway falso. **Falta:** agentes reais (Gemini CLI, Hermes, Antigravity, adaptadores npx) no PC do Victor. Rust: ok |
| 27.12 | Ferramentas `codigo.delegar_*` | ✅ | #91 | `codigo.delegar_claude`, `_codex`, `_acp` e `codigo.aplicar_delegacao` (segundo aceite); pedem aprovação, contam como egress; progresso ao vivo de cada passo do agente | Testes de ponta a ponta com agentes falsos (worktree, diff, aplicar). **Falta:** um agente real. Hash do patch no `aplicar` não feito (limite escrito). Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.13 | "Assinatura como cérebro" | 🟡 | #91 | `Lingua::AgenteCli`/`AgenteAcp`, `CerebroAgente` (só leitura, pasta vazia por bot, ferramentas do zylos descritas em texto); desligado sem `ZYLOS_ASSINATURA_COMO_CEREBRO=1`, com aviso dos termos de uso | `tests/cerebro_agente.rs` no gateway: desligado recusa sem abrir o agente; ligado, o bot termina com chamada de ferramenta (teste de mutação conferido). Diferente do plano: as ferramentas vão em texto, não por MCP (o MCP é de outra frente). **Falta:** assinatura real. Rust: ok |
| 27.14 | Detecção e diagnóstico | ✅ | #91 | `zylos-cli doutor` lista `claude`, `codex` e agentes ACP com versão | Rodado no ambiente da nuvem. **Falta:** a oferta no assistente inicial (F19.C1). Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.15 | ACP como agente (núcleo: `zylos-acp`, `zylos acp`, initialize/authenticate) | ✅ | #91 | Crate `zylos-acp` (JSON-RPC simétrico por stdio, linha limitada a 16 MiB sem ler tudo, pedidos depois do fim não travam) e `zylos-cli acp --bot`; não anuncia imagem nem MCP HTTP | `conformidade.rs` validando as mensagens contra `agent-client-protocol-schema` 1.22.0; `acp_ida_e_volta.rs` com o processo real. **Falta:** editor real. Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.16 | ACP como cliente (núcleo; fichas Claude Code, Codex, Gemini CLI) | 🟡 | #91 | `ClienteAcp`, fichas de fábrica com versões fixas e `herdar_env`; abrir e sessão com prazo de 2 min e cancelamento | Conformidade com agente falso em Rust. **Falta:** os adaptadores reais. Rust: ok |
| 27.17 | A2A como servidor | ✅ | #91 | Crate `zylos-a2a` (A2A 1.0, ProtoJSON) e `a2a_api.rs`: cartões públicos (sem ALMA), JSON-RPC com login, `SendMessage`, `SendStreamingMessage`, `GetTask`, `ListTasks`, `CancelTask`, `SubscribeToTask`; `INPUT_REQUIRED` e `AUTH_REQUIRED`; `A2A-Version` diferente vira `-32009` | `cargo test -p zylos-gateway --test a2a`: zylos → zylos numa porta de verdade, com bots reais do gateway (calc, curioso, cuidadoso), fluxo SSE, aprovação e cancelamento. **Falta:** um SDK A2A de terceiros (teste manual). Rust: ok |
| 27.18 | A2A como cliente | ✅ | #91 | `ClienteA2a` e ferramentas `agente.a2a` (aprovação sempre) e `agente.a2a.<nome>` (`agentes_a2a.toml`, lista de confiança); sem redirecionamento, interface na mesma origem do cartão, token só por https ou localhost, bloqueio de rede interna na URL do modelo, SSE sem corte de 60 s | Mesmo teste de ponta a ponta, mais testes de origem trocada, SSRF e evento SSE grande. Rust: ok |
| 27.19 | Ponte para AG-UI | ✅ | #91 | `Contexto::avisar` → `EventoAgente::Progresso` → `CUSTOM zylos.progresso`; vale para A2A e para as delegações | Teste do laço `progresso_da_ferramenta_vira_evento_ao_vivo` e o teste A2A conferindo os avisos ao vivo. Rust: ok |
| 27.20 | Sessões ACP (new, load, cancel, set_mode) | ✅ | #91 | `session/new`, `session/load` (arquivo por sessão), `session/cancel`, `session/set_mode` (perguntar/editar/autonomo) | Conformidade e teste do `zylos-cli acp`. **Falta:** editor real. Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.21 | Turno de prompt ACP (blocos de conteúdo, session/update, plan, diffs) | ✅ | #91 | Blocos de texto, recurso e link; `tool_call`, `tool_call_update` com diff, `plan`, mensagens sem repetir | Conformidade e teste do `zylos-cli acp`. **Falta:** editor real. Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.22 | Permissões ACP = aprovação do F15 (regras, evidência) | ✅ | #91 | Cada aprovação vira `session/request_permission` (uma vez, sempre, recusar); lote de chamadas é uma pergunta só; o motivo registra `acp:<editor>` | Testes `bot_no_editor_pede_permissao_e_guarda_a_conversa` e `lote_de_chamadas_e_decidido_uma_vez` (a auditoria achou que uma recusa no lote era ignorada; corrigido). **Falta:** editor real. Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.23 | Arquivos e terminal do editor como backend das ferramentas | 🔵 | #91 | O lado cliente serve `fs/*` e `terminal/*` (27.25); o lado agente negocia as capacidades do editor | **Falta:** as ferramentas do bot ainda rodam no gateway, não nos arquivos e no terminal do editor. Rust: ok |
| 27.24 | Servidores MCP vindos do editor | 🔵 | #91 | Os servidores MCP mandados na sessão são ignorados com aviso, e o agente não anuncia MCP | **Falta:** ligar ao MCP (outra frente do F27). Rust: ok |
| 27.25 | Cliente ACP servindo fs/terminal/permissão do agente externo | ✅ | #91 | `AnfitriaoPasta`: arquivos só dentro da pasta (sem `..`, sem fuga por link nem por link quebrado), terminal com lista de comandos; permissão por tipo e pelos caminhos (`locations`) do pedido | Conformidade (`anfitriao_nao_deixa_sair_da_pasta` com link quebrado) e teste de permissão por caminho. **Falta:** agente real. Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 27.26 | Agentes ACP como subagentes e como cérebro (`lingua = "agente_acp"`) | 🟡 | #91 | `agente.delegar` com `destino = "acp:<ficha>"` vira `codigo.delegar_acp` só leitura; `lingua = "agente_acp"` como cérebro (desligado por padrão) | Teste do laço `delegar_com_destino_acp_vai_para_o_agente_acp` e `cerebro_agente.rs`. **Falta:** agente real. Rust: ok |
| 27.27 | Configuração dos editores (Zed, JetBrains, Neovim, Emacs) e `docs/acp.md` | 🟡 | #91 | `docs/acp.md`: Zed e JetBrains conferidos na documentação oficial em 2026-12-01; Neovim e Emacs marcados como não conferidos; limites de segurança escritos | **Falta:** abrir em cada editor real no PC do Victor. Rust: ok |
| 27.28 | Conformidade ACP (cliente e agente falsos em Rust, ida e volta) | ✅ | #91 | `crates/zylos-acp/tests/conformidade.rs` e `apps/zylos-cli/tests/acp_ida_e_volta.rs` | Rodados localmente (5 + 1) e no CI do #91; mensagens validadas contra o esquema oficial. Rust: ok |

**Aceite da fase F27** (auditoria com build, testes e execução real):

- [ ] `claude mcp add zylos -- zylos mcp`: Claude Code chama bot e ferramenta com aprovação
- [ ] Bot delega correção ao Claude Code com diff aprovado
- [ ] Bot com `lingua = "agente_cli"` responde sem chave
- [ ] Zed abre o zylos por ACP; permissão registrada no livro
- [ ] No Zed, o zylos edita arquivo não salvo com diff inline e roda comando no terminal do Zed
- [ ] Bot delega ao Claude Code, Codex e Gemini CLI pelo ACP, com as permissões virando aprovações do zylos

### F28 — Provedores locais e integrações abertas

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 28.1 | Chave opcional | ✅ | #57 | `provedores.rs` (`nome_chave: Option`), `chaves.rs` (`Segredo::nenhum`), `linguas.rs` (`por_chave`); teste `ficha_sem_chave_vai_sem_authorization`; e2e: nenhum pedido ao servidor local levou `Authorization` | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.2 | `http://` na rede interna | ✅ | #57 | `conferir_endereco`, `ip_interno`, `cliente_para` (DNS conferido e preso, sem proxy); testes `rede_interna_so_com_opt_in`, `nome_interno_que_resolve_para_fora_e_recusado`; e2e: `fora.lan`→8.8.8.8 recusado, 192.168.0.10 sem opt-in = 422, aviso na API e no CLI | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.3 | Capacidades do modelo | ✅ | #57 | campos na ficha e `suporta_ferramentas` no `bot.toml`; sondagem `eco` guardada por endereço/modelo (`cerebro.rs`); `janela_contexto` limita a compactação; e2e: `sondagens` = `texto` em `GET /provedores` | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.4 | Modo sem ferramentas nativas | ✅ | #57 | `zylos-agente/src/ferramentas_texto.rs` (validação pelo esquema, 1 conserto); teste `modelo_sem_tool_calling_usa_matematica_por_texto`; e2e: bot `calc` respondeu 403 por texto. Benchmark real (exemplo 09, PC do Victor, 4309d66, sem `tools` no pedido): GLM-5.3-Flash 10/10 e DeepSeek-V4.1-Flash 8/10 por texto; DeepSeek 10/10 nativo. Antes do lembrete no pedido (#64) davam 5/10 e 7/10 | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.5 | Descoberta automática | ✅ | #57 | `descoberta.rs`, `GET /provedores/descobrir`, `POST /provedores`, `zylos-cli provedores descobrir --rede --adicionar`; teste `descoberta_acha_servidor_local_e_da_rede`; e2e: achou o servidor local. Sem mDNS (decisão registrada no módulo) | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.6 | Mais línguas compatíveis | ✅ | #57 | fichas de fábrica vllm, llamacpp, jan, localai, groq, together, mistral, gemini, openrouter; `docs/provedores-locais.md`; teste `de_fabrica_com_enderecos_completos` | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.7 | `http.requisitar` | ✅ | #104 | `crates/zylos-ferramentas/src/http.rs`: `http.ler` (GET, `Rede`) e `http.requisitar` (qualquer método, `EscritaExterna`, pede aprovação). Desvio: duas ferramentas em vez de uma, porque o efeito é fixo no perfil em todo o laço. `{{cofre:NOME}}` trocado dentro da ferramenta depois do egress, só para hosts de `[http] hosts` e nomes de `[http] segredos` do `bot.toml`, por HTTPS; eco do valor na resposta volta como `{{cofre:NOME}}`; SSRF igual ao `web.ler`, sem seguir redirecionamento, limite de 2 MB. 5 testes do módulo; e2e: bot com a chave por nome lê a API, o modelo nunca recebe a chave, bot com outro host é barrado | build + clippy `-D warnings` no workspace + `cargo test` de zylos-ferramentas, zylos-pensar, zylos-agente, zylos-integrations e zylos-gateway (48 binários, 746 testes, 0 falhas); execução no roteador real do gateway com laço de agente, modelo roteirizado e servidores HTTP de verdade (`tests/integracoes_abertas.rs`); Rust: ok |
| 28.8 | Importar OpenAPI | ✅ | #104 | `crates/zylos-ferramentas/src/openapi.rs` (OpenAPI 3.x em JSON ou YAML, `$ref` locais, ciclos cortados, `api.<nome>.<operationId>`, efeito por método trocável, autenticação bearer/cabeçalho/consulta pelo nome do segredo) e `apps/zylos-gateway/src/apis_api.rs` (`POST /ferramentas/openapi/previa`, `POST/GET /ferramentas/openapi`, `DELETE /ferramentas/openapi/:nome`, gravado em `~/.zylos/apis/`, liga na hora e na subida; mais de 40 operações exige escolha). 3 testes do módulo; e2e: prévia, importação, bot chama a API sem ver a chave, apagar tira as ferramentas. Falta a aba "Integrações" do cockpit | build + clippy `-D warnings` no workspace + `cargo test` de zylos-ferramentas, zylos-pensar, zylos-agente, zylos-integrations e zylos-gateway (48 binários, 746 testes, 0 falhas); execução no roteador real do gateway com laço de agente, modelo roteirizado e servidores HTTP de verdade (`tests/integracoes_abertas.rs`); Rust: ok; ✅ quando a aba entrar Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 28.9 | Ligar o Composio | ✅ | #104 | `crates/zylos-integrations/src/composio.rs` (`ClienteComposio`, API v3.1: contas conectadas, ferramentas de um toolkit, uma ferramenta, executar; chave escondida dos erros) e `apps/zylos-gateway/src/composio_api.rs` (`/integracoes/composio`, `/contas`, `/ferramentas?toolkit=`, `POST /acoes`, `DELETE /acoes/:slug`). Com `COMPOSIO_API_KEY` no cofre do tenant, as ações escolhidas viram `composio.<slug>` em cada execução, com efeito pelas marcas `readOnlyHint`/`destructiveHint` ou pelo verbo; a conta conectada do toolkit é achada na primeira chamada. Teste do cliente contra um Composio falso; e2e: escolher a ação, bot executa, argumento fora do esquema recusado. Sem chave real do Composio no ambiente: falta uma chamada à API de verdade | build + clippy `-D warnings` no workspace + `cargo test` de zylos-ferramentas, zylos-pensar, zylos-agente, zylos-integrations e zylos-gateway (48 binários, 746 testes, 0 falhas); execução no roteador real do gateway com laço de agente, modelo roteirizado e servidores HTTP de verdade (`tests/integracoes_abertas.rs`); Rust: ok |
| 28.10 | Testar integração | ✅ | #104 | Mesmo formato `{ok, status, latencia_ms, detalhe}` em `POST /ferramentas/openapi/:nome/testar` (a primeira GET sem parâmetro obrigatório, ou a dada), `POST /ferramentas/http/testar` e `POST /integracoes/composio/testar` (lista as contas). Desvio: rotas próprias em vez de `POST /integrations/:name/test`, que segue para Slack, Notion e Linear. e2e: os três testes, nenhum devolve a chave | build + clippy `-D warnings` no workspace + `cargo test` de zylos-ferramentas, zylos-pensar, zylos-agente, zylos-integrations e zylos-gateway (48 binários, 746 testes, 0 falhas); execução no roteador real do gateway com laço de agente, modelo roteirizado e servidores HTTP de verdade (`tests/integracoes_abertas.rs`); Rust: ok |

**Aceite da fase F28** (auditoria com build, testes e execução real):

- [ ] Ollama em outro PC da rede sem chave, pelo assistente (fluxo auditado na nuvem com servidor que imita o Ollama; falta confirmar com um Ollama real no PC do Victor)
- [x] Modelo sem tool calling usa matematica.* em 8/10: exemplo 09 com `suporta_ferramentas = false` (o pedido vai sem `tools`), GLM-5.3-Flash 10/10 e DeepSeek-V4.1-Flash 8/10 pela GhostCLI no PC do Victor (2026-11-30, 4309d66). Falta repetir com um modelo local pequeno no Ollama.
- [ ] API sem MCP vira ferramenta via OpenAPI sem código

### F30 — Code mode

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 30.1 | Ponte JSON-RPC no `executor_wasm` | ✅ | #87 | `zylos-sandbox/src/programa/mod.rs` (`executar_programa`, `Ponte`, lote paralelo, relógio sem o tempo do host via `epoch_deadline_callback`, `tempo_total`, limite de chamadas, teto de saída); `executor_wasm::rodar_modulo_com`; testes `tests/programa.rs` (10) | build + clippy -D warnings + testes do crate ok (2026-12-01); falta o laço do agente (30.3/30.4) |
| 30.2 | Módulo `zylos` em JavaScript | ✅ | #87 | `programa/preludio.js` (proxy `zylos.<ns>.<ferramenta>`, lote por tique, `ErroFerramenta` com a pilha do ponto da chamada, `zylos.paralelo`); testes `js_*` | build + clippy -D warnings + testes do crate ok (2026-12-01); falta o laço do agente (30.3/30.4) |
| 30.3 | Caminho único de chamada | ✅ | #87 | `zylos-agente/src/programa.rs` (`PonteAgente`: internas recusadas → `precisa_aprovacao` → esquema → `governanca.antes` → `Registro::chamar`); passos filhos com `pai` e evidência via `governanca.depois` (`registrar_filhos`); testes `tests/programa.rs` (egress bloqueia segredo, livro com programa + 2 filhos, aprovação `nunca`) | build + clippy -D warnings + testes de zylos-agente e zylos-ferramentas ok (2026-12-01); falta ligar no gateway (30.6) |
| 30.4 | Ferramenta `programa.executar` | ✅ | #87, #114 | `zylos-ferramentas/src/programa.rs` (`programa.executar`, `Programas`, `Atendente`, `RelatorioPrograma::para_modelo`), `codigo::ProgramasWasm`, `Agente::com_programas`; resultado com rede de dentro marcado como externo; teste `javascript_de_verdade_no_wasm` | build + clippy -D warnings + testes de zylos-agente e zylos-ferramentas ok (2026-12-01); falta ligar no gateway (30.6) |
| 30.5 | Declarações tipadas e `programa.api` | ✅ | #87 | `zylos-ferramentas/src/programa_api.rs` (esquema JSON → TypeScript e stub Python, por namespace; `mcp.<servidor>` incluso); `programa.api` no laço mostra só o que o programa pode chamar; testes `typescript`, `python`, `programa_api_mostra_so_o_que_o_programa_pode_chamar` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.6 | `[codigo_modo]` no bot | ✅ | #87 | `zylos-pensar/src/bots.rs` (`SecaoCodigoModo`, `auto` liga com ferramentas nativas e provedor não local); gateway liga `ProgramasWasm` em `execucoes_api.rs` (`tempo_s` 1–300, `max_chamadas` 1–500, `programa.*` negado desliga); teste `codigo_modo` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.7 | Cockpit: programa e chamadas filhas | ✅ | #87 | `linha_do_tempo.rs`: passo do programa mostra linguagem, número de chamadas e o código; filhos com "↳ … (no programa do passo N)"; teste `programa_e_chamadas_filhas` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.8 | Programa vira skill | ✅ | #87 | `programa.salvar` (pede aprovação; grava `SKILL.md` + `programa.js`/`.py` na pasta de skills) e `programa.executar {skill, entrada}`; teste `salva_e_acha_o_programa` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.9 | Módulo `zylos` em Python | ✅ | #87 | `programa/preludio.py` (`zylos.x.y(...)`, `.pedido()` + `zylos.paralelo`, `resultado`/`zylos.responder`, traceback só com `programa.py`); testes `python_*` | build + clippy -D warnings + testes do crate ok (2026-12-01); falta o laço do agente (30.3/30.4) |
| 30.10 | Benchmark e `docs/codigo-modo.md` | 🟡 | #87 | `examples/11_codigo_modo.rs` (20 tarefas, direto × programa, medianas por grupo), `docs/codigo-modo.md`, seção 3 de `docs/benchmarks/README.md`, noturno roda 6 tarefas | sem modelo: roteiro confere os dois modos (2026-12-01); falta a medida com modelos reais no noturno |

**Aceite da fase F30** (auditoria com build, testes e execução real):

- [ ] Vários passos e dados grandes: tokens de entrada −50% ou mais, turnos −30% ou mais, tempo −25% ou mais, com acerto igual ou maior (3 modelos pela GhostCLI)
- [ ] Um passo em `auto`: no máximo +10% de tokens
- [ ] Nenhuma chamada de dentro do programa escapa da governança (egress, aprovação, livro)

### F31 — Projetos com coordenador (a Empresa vira projeto)

Decisão do Victor (2026-12-01): projeto e Empresa (F9) são uma coisa só; tudo em `zylos-empresa`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 31.1 | Núcleo `zylos-empresa::projeto` (estados, checklist, chat, cartões, avisos e resumo, memória, lembretes) | 🟡 | #84 | `crates/zylos-empresa/src/projeto.rs`; `Empresa.instrucoes`/`pastas`, `Tarefa.checklist`/`lembrar_em`, `Situacao::Parada`; 10 testes (`estados_da_conversa`, `so_a_pessoa_escolhe_e_uma_vez`, `fora_os_avisos_viram_um_resumo`, `memoria_um_arquivo_por_assunto`, `empresa_antiga_continua_lendo`...) | `cargo test -p zylos-empresa` 18/18 e clippy `-D warnings` limpos; ✅ quando a API (31.2) usar o núcleo de ponta a ponta |
| 31.2 | API `/api/v1/projetos/:nome/...` com tenant (SSE vai com 31.3) | 🟡 | #84 | `apps/zylos-gateway/src/projetos_api.rs`: lista, projeto com conversas e estado, chat (principal, todas, por conversa), cartões (abrir, escolher só com papel que aprova, fechar), parar com lembrete e retomar, memória por assunto, presença com resumo; testes `tests/projetos_api.rs` (5) | `cargo test -p zylos-gateway --test projetos_api` 5/5 e `--test empresas_api` 4/4; clippy do gateway limpo; ✅ quando o cockpit (31.7) usar as rotas |
| 31.3 | Ferramentas do coordenador e laço acordado por evento | ✅ | #93 | `apps/zylos-gateway/src/coordenador.rs`: 9 ferramentas `projeto.*` (abrir_conversa, mensagem_conversa, listar_conversas, ler_conversa, decidir, memoria.ler, memoria.gravar, lembrete, concluir) só na execução do coordenador (`iniciar_com` com ferramentas extras); fila por projeto que acorda com a mensagem da pessoa, a mudança de estado de conversa e o cartão respondido, uma volta por vez; resposta vai para o chat; SSE `GET /projetos/:nome/eventos`; testes `tests/coordenador.rs` (2) e 3 de unidade no núcleo | `cargo test -p zylos-gateway --test coordenador` 2/2, `--test projetos_api` 5/5, `--test empresas_api` 4/4, `-p zylos-empresa` verde; clippy limpo; ✅ com o modelo real no noturno (31.9) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 31.4 | Abrir conversa sem esperar; estado e checklist ligados à execução | ✅ | #93 | `abrir_conversa` cria a tarefa, põe a execução para rodar e volta na hora; um vigia por conversa copia o plano para o checklist, o resultado, o custo e a situação, guarda o aviso (resumo de quem está fora) e acorda o coordenador; mensagem da pessoa numa conversa parada abre outra execução com o histórico | teste `pessoa_pede_coordenador_abre_conversa_e_responde_quando_ela_termina` cobre abrir, terminar, acordar, retomar com histórico e o resumo; vigia não volta depois de reiniciar o gateway (limite anotado no módulo) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 31.5 | Cartões com recomendação no `humano.perguntar`, caixa única e Telegram | ✅ | #93 | `humano.perguntar` aceita opções `{rotulo, consequencia}`, `recomendada`, `motivo` e `sem_volta`; com recomendada e sem `sem_volta` o agente segue sem parar e o evento `Cartao` abre o cartão no projeto (`coordenador::ParaProjeto`); pergunta que para vira cartão `sem_volta` e a escolha responde a execução; escolha num cartão com conversa trabalhando entra como orientação (32.11: `Agente::orientar`, `POST /execucoes/:id/orientar`, mensagem da pessoa ou do coordenador numa conversa trabalhando) | `cargo test -p zylos-gateway --test coordenador` 3/3 (`cartao_da_conversa_nao_para_e_a_escolha_entra_no_proximo_passo`), `-p zylos-agente --test laco orientacao_entra_no_proximo_passo_sem_parar`, `-p zylos-ferramentas humano`; caixa única e Telegram: `--test coordenador cartao_vai_para_a_caixa_e_responder_la_ou_no_projeto_fecha_o_outro`, `--test canais_api cartao_do_projeto_chega_ao_telegram_e_o_botao_responde` Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 31.6 | Presença e resumo quando a pessoa está fora | ✅ | #84, #93 | Presença e resumo na volta (`POST /presenca`, `FilaAvisos`) desde o #84; no #93 o relógio dos projetos (`coordenador::relogio`, a cada 20 s no agendador) manda o resumo de quem está fora para o Telegram depois de 10 min quietos (`FilaAvisos::resumo_de_fora`, sem repetir), devolve conversas cujo lembrete venceu e acorda o coordenador; 32.7: `projeto.acordar_em` grava em `agenda.json`, recuo 1 min → 4 h, desiste em 10, avisa na primeira falha e ao desistir | `-p zylos-empresa` (`agenda_marca_vence_e_recua_ate_desistir`, `resumo_de_fora_espera_ficar_quieto_e_nao_repete`), `-p zylos-gateway --test coordenador acordar_em_fica_gravado_e_o_relogio_acorda_o_coordenador`, `--test canais_api resumo_de_quem_esta_fora_vai_para_o_telegram`; contador na bandeja do desktop fica no 31.8 Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 31.7 | Cockpit: aba Projetos com testes de navegador | 🟡 | lote 6 | `apps/zylos-cockpit/src/components/projetos_panel.rs` (`PainelProjetos`, na aba que passou a se chamar Projetos, com Empresas embaixo): lista com selo "precisa de você" e cartões abertos; ao abrir avisa `/presenca` e mostra o resumo de fora; barra de conversas (32.10) ordenada por estado com checklist x/y, Parar (lembra em 1 h) e Retomar; chat principal ou da conversa; cartões com ★ na recomendada, consequência no título do botão e Retirar; atualiza a cada 3 s com `vivo::repetir` (para ao trocar de aba). 3 testes das funções puras | `cargo test -p zylos-cockpit --lib` 270/270; clippy nativo e wasm limpos; `trunk build` e conferido no Chromium contra o gateway (projeto, 2 conversas e 1 cartão: escolher a recomendada fecha o cartão e o pedido da caixa, 0 erro de console ou 4xx/5xx); falta o item no teste de navegador do CI |
| 31.8 | Desktop: contador, link `zylos://projeto`, worktree por conversa | 🟡 | lote 8 | Bandeja acende e lista "Projetos esperando você" (`eventos_painel` manda `projetos`), notificação quando o total cresce, `zylos://projeto/<nome>` e `proj:<nome>` abrem a aba Projetos; lote 8b: cópia git (worktree) por conversa em `worktrees/<id>`, ramo `zylos/<projeto>/conversa-<id>`, apagada ao concluir sem mudança, e `POST .../conversas/:id/voltar` (checkpoint, 32.10) | `-p zylos-desktop-app --lib` (`projetos_esperando_acendem_o_icone_e_avisam_quando_crescem`, `projeto_esperando_abre_o_projeto`, deep link), `-p zylos-cockpit nativo`, `-p zylos-empresa worktree::cria_reconhece_mudanca_e_remove`, `-p zylos-gateway --test coordenador conversa_trabalha_na_copia_git_volta_a_um_passo_e_limpa_ao_concluir` |
| 31.9 | Avaliação do coordenador no noturno | ✅ | lote 10 | `examples/14_coordenador_de_projeto`: pergunta rápida sem conversa, pedido grande abre conversa, estado final certo, resumo de quem estava fora; roda no CI com modelo falso e no noturno com cada modelo real (limite 600 s) | `cargo run -p zylos-exemplos --example 14_coordenador_de_projeto` (4 de 4 com o falso); falta a primeira rodada do noturno com modelo real Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |

**Aceite da fase F31** (auditoria com build, testes e execução real):

- [ ] Pergunta rápida respondida sem abrir conversa; pedido com trabalho abre conversa com estado e checklist
- [ ] Conversa que pede aprovação aparece como "precisa de você" na caixa única, no cockpit e na bandeja
- [ ] Cartão com recomendação deixa o agente seguir; cartão sem volta faz esperar
- [ ] Com a pessoa fora 30 minutos, cinco mudanças de estado viram um só resumo
- [ ] Memória gravada numa conversa aparece no começo da próxima
- [ ] Empresa da F9 sem os campos novos abre como projeto sem migração manual

### F34 — Ideias dos repositórios urgentes e concorrentes de 02/12

Aprovada pelo Victor em 02/12/2026 (25 itens). Especificação e aceite por item em `docs/reverse-engineering/rodada-urgentes-2026-12-02.md` (seções 3 e 5).

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 34.1 | (P0) Classificador determinístico de risco de comando por raio de explosão (`RaioDeExplosao`: Seguro, Baixo, Confirmar, Catastrófico) nas entradas de shell (`codigo.executar`, `zylos-bot-system/src/cerebelo.rs`) | ✅ | #109 | `crates/zylos-risco-comando` (233 comandos, 0 catastróficos liberados); brechas da auditoria de 03/12 fechadas em `tests/brechas_auditoria.rs` | Fable 5.2 (03/12): 9 brechas achadas e corrigidas; revisão Opus 5.5 |
| 34.2 | (P0) Rastro com falha vira teste de regressão hermético (fixtures gravadas, contrato fail-to-pass, `zylos-cli portao` no CI sem chave) | ✅ | — | — | — |
| 34.3 | (P0) Coordenação de agentes no mesmo repositório: quem leu um arquivo é avisado com o diff quando outro o edita; briefing estruturado entre subagentes (junto do 32.10) | 🟡 | #107 | `cargo test -p zylos-agente` (tests/coordenacao.rs: aviso < 1 s, 4 agentes sem perder edição) | Falta auditoria com agentes reais; painel com worktree (32.10) fica na F31 |
| 34.4 | (P1) Portão diferencial do assimilador (F33 trilha B): gravar o comportamento do original, diff, fuzz e autoteste com portes errados | ✅ | #106 | portão diferencial do assimilador · aceite no PC 2026-12-18 (#438): testes: portao diferencial coberto pelos testes do 33.11 | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 34.5 | (P1) Investigador de CI vermelho (playbook SOAR) e modo GitHub (`@zylos` em PR e issue) | 🟡 | #123 | `zylos-soar/src/ci_repair.rs` (classifica job vermelho em CI × código pelo log, arquivo:linha, métricas com instáveis, menção `@zylos`, comentário de progresso e saída JSON); rotas `/ci/investigar`, `/ci/metricas`, `/ci/mencao`; teste `ci_repair_classifies_source_vs_reliability`. Falta: Action composta do modo GitHub, correção no branch do PR e o aceite com 20 runs vermelhos reais | — |
| 34.6 | (P1) Operações de leitura aprendidas para sites sem API, no `zylos-rastreador`, com classificador de injeção por pedaços sobrepostos | 🟡 | #123 | `zylos-rastreador/src/operacoes.rs` (diff de duas execuções → slots Param/Cookie/Nonce, escada HTTP → fetch na página → navegador, reparo só com replay bom, injeção por janelas sobrepostas); testes `test_diff_extrai_parametros`, `test_escala_para_browser_quando_nonce`, `test_janelas_sobrepostas_pegam_frase_cortada`. Falta: ferramenta `web.aprender` com transporte real, painel no cockpit e o aceite em 20 sites | — |
| 34.7 | (P1) RAG multimodal: figuras, tabelas e equações ligadas à seção, com pipeline de layout e ordem de leitura reimplementado (F22) | 🟡 | #123 | `zylos-rag/src/multimodal.rs` (figura, tabela e equação como pedaços ligados à seção, ordem de leitura XY-Cut, sem duplicatas, citação de figura, OMML do Word → LaTeX); testes `test_modal_chunk_id_evita_colisao_cross_doc`, `test_figura_citada_na_resposta`. Falta: ligar na ingestão com legenda por VLM, campo de modalidade no índice e o banco de 40 perguntas | — |
| 34.8 | (P1) Skill gerada a partir do `--help` de uma CLI instalada, verificada por execução (F33 trilha B) | ✅ | #134 | Crate `zylos-cli-skill-gen`: lê o `--help` de uma CLI, gera `SKILL.md` e verifica rodando os exemplos (`verify_skill`); 11 CLIs de amostra (git, cargo, gh, curl, jq, ffmpeg e outras) · aceite no PC 2026-12-19 (#455): 8/8 nos dois shells. | aceite no PC 2026-12-19 (#455) |
| 34.9 | (P1) Pacote de método de engenharia (pstack, Caldo, grill-me, 100x) como skills (F33 trilha C) | 🟡 | #108, #158 | Parcial. `zylos-documentos/src/metodo.rs`: livro de decisões do método usado pelo ciclo de correção (33.15). As skills do pacote (pstack, Caldo, grill-me, 100x) ainda não existem como skills | Coberto pelos testes do ciclo da 33.15. Achado na conferência de 2026-12-09 (estava ⬜). Pendente para ✅: escrever as skills do pacote e rodar com modelo real. Rust: ok |
| 34.10 | (P1) Resiliência de turno: hora de reset da cota, um cartão de status só, fila durável com veto terminal, retomada em lote | 🟡 | #123 | `zylos-pensar/src/espera.rs` (retry-after, reset Anthropic/OpenAI, sobrecarga × cota); `cerebro.rs` espera até o reset, cota sem hora não repete, `EsperandoProvedor` → cartão único no cockpit; testes `espera_ate_o_reset_do_cabecalho`, `cota_esgotada_nao_martela_o_provedor`, `reset_longe_demais_sobe_na_hora`. Falta: fila de mensagens com o bot ocupado, retomada de lote e teste de caos de 3 min | — |
| 34.11 | (P1) Conselho multiprovedor com quórum, limite por provedor e divergência registrada | ✅ | #123 | `zylos-empresa/src/conselho.rs` + `POST /api/v1/enxame/conselho`: verificação prévia (chave e cota), ondas por provedor, quórum, juiz no empate, divergência no livro de evidências; testes `conselho_*` e `conselho_multiprovedor_com_quorum`. Falta: painel no cockpit e rodada com modelos reais · aceite no PC 2026-12-19 (#455): votos_vencedores 5 de 5, um grupo, precisa_juiz false, sem desempate, linha DECISAO presente. | aceite no PC 2026-12-19 (#455) |
| 34.12 | (P1) Gatilhos por evento em `.zylos/gatilhos.toml` (arquivo, GitHub, horário, webhook com safe wrap, bot terminou) | 🟡 | #123 | `zylos-fluxos/src/gatilhos.rs` (formato, glob, safe wrap `<dado>`) + `gatilhos_api.rs` (varredura de arquivos, cron, bot terminou, webhook e GitHub com segredo no caminho); testes `gatilho_dispara_em_mudanca_de_arquivo`, `safe_wrap_escapa_e_avisa`, `webhook_do_projeto_dispara_o_bot`. Falta: editor no cockpit e assinatura HMAC do GitHub | — |
| 34.13 | (P1) Meta de RAM e latência por sessão com hibernação de sessões ociosas e teste de velocidade no desktop | 🟡 | #123 | `zylos-agente/src/hibernacao.rs` (monitor com guardas: turno ativo, ferramenta em andamento, compactação; RSS do processo); abas do navegador hibernam (`navegador::todas`, `Sessoes::hibernar`); rotas `/desempenho`, `/desempenho/varrer`, `/desempenho/latencia`; teste `cache_released_under_threshold`. Falta: tela em Preferências e medição no desktop | — |
| 34.14 | (P2) Modo autodesenvolvimento (editar, compilar, testar e recarregar o próprio binário); aceite a definir com o Victor antes de começar | ⬜ | — | — | — |
| 34.15 | (P2) Lacunas do Octop: bypass de aprovação por sessão, fila ACP serializada, allowlist do túnel, bloqueio de link-local, chave de sessão de canal | ⬜ | — | — | — |
| 34.16 | (P2) Busca instantânea de arquivos no Windows lendo MFT e USN do NTFS | ⬜ | — | — | — |
| 34.17 | (P2) Upload retomável TUS 1.0 no gateway e no celular | ⬜ | — | — | — |
| 34.17b | (P2) Detectar o hardware e sugerir o modelo local que cabe (F28A) | 🟡 | #431 | Em `crates/zylos-pensar/src/hardware.rs`: `detectar`, `sugerir`, `texto`, `CATALOGO` (RAM, núcleos e GPU só com std; até 3 tags do Ollama que cabem); 14 testes de unidade. Falta ligar ao `zylos provedores descobrir`/cockpit e conferir no PC | aceite: no PC do Victor, `zylos provedores descobrir` mostra a RAM e a GPU certas e sugere um modelo que roda |
| 34.18 | (P0) Laço de melhoria do próprio harness com portão: um módulo por vez, teto de tokens, zero regressão (F33 trilha A) | 🟡 | #132 | `ReplayHermetico` como avaliador do portão | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 34.19 | (P0) Protocolo de sessão longa: lista de funcionalidades em JSON (só `passa` gravável), arquivo de progresso e teste de sanidade antes de cada sessão | 🟡 | #107 | 30 funcionalidades em 10 sessões com commit por sessão (sessao_longa.rs) | Falta aceite com modelo real no PC do Victor |
| 34.20 | (P1) Memória em três camadas (rastro bruto, wiki, skills) com baseline de RAG cru e auditorias de mutação | ⬜ | — | — | — |
| 34.21 | (P1) Índice de ferramentas e skills só por nome, esquema sob demanda (25.2) | ⬜ | — | — | — |
| 34.22 | (P1) Modelo forte planeja, barato executa, com plano autocontido como contrato | 🟡 | #123 | `zylos-agente/src/afiar.rs` (árvore de decisões, fronteira, rodadas, plano autocontido validado) + `/api/v1/planos/{arvore,responder,plano,executar}`; teste `forte_planeja_barato_executa`. Falta: executor em worktree isolada, tela no cockpit e o bench de 10 tarefas com modelo real | — |
| 34.23 | (P1) Sandbox persistente entre turnos com hibernação em níveis e segredo injetado só no proxy de saída | 🟡 | #123 | `zylos-sandbox/src/niveis.rs` (quente → congelado → instantâneo, limite de quentes) com `niveis_docker.rs` (pause/unpause, stop/start) e `segredos.rs` (o sandbox só vê marcador; o proxy troca pela chave só nos hosts permitidos e mascara a resposta); testes `test_congelado_retoma_com_arquivos`, `test_segredo_nao_vaza_para_dentro`. Falta: ligar no `zylos-egress` e no executor de contêiner, e medir a volta < 0,5 s no PC | — |
| 34.24 | (P1) Página como árvore de acessibilidade com refs (@e1), motor leve opcional e fase de exploração que gera o manual do app | 🟡 | #123 | `zylos-browser/src/snapshot.rs` (refs `@eN` duráveis) + `navegador.retrato` e `ref` em clicar/digitar; testes `interactive_roles_ganham_ref`, `refs_duraveis_entre_snapshots`, `abre_preenche_e_le` com Chromium. Falta: as 20 tarefas de navegador medindo tokens e o motor leve | — |

**Aceite da fase F34** (auditoria com build, testes e execução real):

- [ ] Cada item cumpre o aceite mensurável da seção 3 do documento da rodada
- [ ] Comando catastrófico negado por caminho (34.1); rastro com falha vira teste no CI sem chave (34.2); laço de melhoria só aceita mudança com zero regressão (34.18)


### F32 — Lições da rodada de concorrentes de 2026-12-01

Aprovadas pelo Victor em 2026-12-02 (todas as 16). Origem e detalhes: `docs/reverse-engineering/comparacao-zylos-2026-12-01.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 32.1 | Marcador de conteúdo não confiável com nonce por chamada | ✅ | #95 | marcador com nonce por chamada; log da frente F32 P0 registra auditoria | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.2 | Revisor automático de aprovações (modo inteligente) com pisos fixos | 🟡 | #127 | desligado por padrão; falta medir com modelo real | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.3 | Juiz de objetivo por evidência | ✅ | #126 | falta medir a meta do juiz no noturno · aceite no PC 2026-12-18 (#438): exemplos 12 e 13 com modelo real (NVIDIA qwen4-35b, nuvem), 18/12: Modelo real (NVIDIA qwen): banco fora da amostra barrou 20/20 falsas e aceitou 20/20 verdadeiras; ajustados 60/60 e 59/60, acima da regua. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.4 | Ações externas idempotentes (chave, claim atômico, `resultado_desconhecido`) | ✅ | #102 | caos: queda no meio da ação dá 1 envio | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.5 | Sandbox nativo do SO (Landlock+seccomp, Seatbelt, token restrito + Job Object) | ✅ | #96 | AppContainer, Landlock e Seatbelt · aceite no PC 2026-12-18 (#438): teste `sandbox_nativo` (PowerShell): 9/9 com PATH normal; no Git Bash 8 falham porque um shim python sem .exe vem antes no PATH | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.6 | Aprendizado em segundo plano e curador de memória e skills (memória versionada em git) | 🟡 | #105, #143 | `coordenador::volta_noturna`; 33.3 absorve a 32.6 | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.7 | Bot agenda a si mesmo e acorda com o contexto (`agenda.acordar_em`) | ✅ | #93 | `acordar_em` sobrevive a reiniciar · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de acordar_em, agenda com recuo e despertar pelo relogio passam (empresa e gateway), cobrindo gravacao e reinicio. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.8 | Política declarativa em arquivo com testes (`politicas.toml`) | ✅ | #433 | Em `crates/zylos-pensar/src/politicas.rs`: três camadas (instalação, projeto, bot), a mais restritiva vence, `[[exemplo]]` roda ao carregar; 8 testes; gateway aplica antes dos ganchos (422 `politicas-invalidas`); `zylos-cli politicas testar` | — |
| 32.9 | Integridade de plugins, skills e MCP (SHA-256 + OSV) | 🟡 | #106 | Parcial. Entrada segura do assimilador (`zylos-assimilator/src/entrada.rs`): SHA-256 do pacote, consentimento preso ao conteúdo e bloqueio de dependência com aviso `MAL-*` no OSV. Falta o mesmo para plugins, skills e servidores MCP instalados fora do assimilador | `crates/zylos-assimilator/tests/ponta_a_ponta.rs`. Achado na conferência de 2026-12-09 (estava ⬜). Pendente para ✅: estender a skills e MCP e testar com pacote real. Rust: ok |
| 32.10 | Painel de agentes paralelos com worktree e rewind | ✅ | #143 | `POST .../conversas/:id/voltar` (bifurcar) · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de cockpit, gateway e coordenador passam, incluindo worktree, checkpoint e barra de conversas. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.11 | Comentar no artefato sem parar a execução | ✅ | #93 | cartão com recomendação não para o agente · aceite no PC 2026-12-18 (#438): testes da worktree: Testes do laco, pedidos e coordenador passam; orientacao enviada durante a execucao entra no proximo passo sem parar. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 32.12 | Acesso remoto P2P fora da rede local (iroh) | ⬜ | — | — | — |
| 32.13 | Terminais vivos para agentes de terceiros (PTY persistente, detecção por manifest) | 🟡 | #442, #458 | Em `crates/zylos-terminais` (buffer, detector por manifesto, PTY, gerente; 10 testes), `apps/zylos-daemon/src/terminais_api.rs` (`/terminais`, 7 testes), `apps/zylos-gateway/src/terminais_api.rs` (`/api/v1/terminais` só para administrador, 5 testes) e `apps/zylos-cockpit/src/components/terminais.rs` (painel "Terminais ao vivo" com o selo "esperando você", 4 testes). aceite: um agente de terceiros num terminal vivo pede confirmação e o aviso "esperando você" chega ao cockpit | — |
| 32.14 | Navegador do desktop com cookies importados (com consentimento) | ⬜ | — | — | — |
| 32.15 | Cartão de uso único para compras do agente | ⬜ | — | — | — |
| 32.16 | Roteador por classificador com memória de recompensa | 🟡 | #434 | Em `crates/zylos-agente/src/recompensa.rs`: 8 vizinhos, abstém abaixo de 0,6, o mais barato entre os melhores; `[modelos] rotear = "recompensa"`; 12 testes. Falta a rodada de 200 tarefas com modelos reais | aceite: rodada de 200 tarefas com modelos reais, custo menor que o modelo fixo com qualidade igual ou maior |

### F35 — Lições da rodada de concorrentes de 2026-12-02

Aprovadas pelo Victor em 2026-12-02 (todas as 12). Origem e detalhes: `docs/reverse-engineering/comparacao-zylos-2026-12-02.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 35.1 | Recibos de execução de ferramenta (HMAC por execução; resposta sem recibo é marcada) | 🟡 | #110 | `recibos.rs` (HMAC-SHA256) e `tests/recibos.rs` | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.2 | Gasto aprovado e contabilizado em código (ferramenta paga só com estimativa aprovada) | ✅ | #110, #264 | `gasto_aprovado.rs` e `tests/gasto.rs` · aceite no PC 2026-12-18 (#438): testes da worktree: tests/gasto.rs (6) e gasto_aprovado passam; ferramenta paga real fica fora do criterio coberto. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.3 | Catálogo tipado de pedidos ao humano e estado "aguardando humano" | ✅ | #110 | `pedidos.rs` com 7 tipos; segredo vai ao cofre; caos com kill -9 · aceite no PC 2026-12-18 (#438): testes da worktree: tests/pedidos.rs (6), cofre no gateway e caos com kill -9 passam, cobrindo os 7 tipos e o segredo. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.4 | Assinatura Ed25519 de plugins, skills e do piso de segurança, com anti-replay | ✅ | #122 | PR merged no master · aceite no PC 2026-12-18 (#438): testes da worktree: 7 testes do zylos-assinatura (adulteracao, chave desconhecida, piso sem chave, repeticao e versao velha recusadas) e skill assinada passam. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.5 | Check-ins proativos do coordenador por regra | 🟡 | #122, #264 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.6 | Barreira de vazamento de memória entre projetos e canais | ✅ | #122 | PR merged no master · aceite no PC 2026-12-18 (#438): teste `zylos_agente` (filtro `barreira`): testes da barreira entre projetos e canais passam | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.7 | Filtro de dados sensíveis antes do provedor (mascara na ida, desmascara só localmente) | ✅ | #122 | PR merged no master · aceite no PC 2026-12-18 (#438): teste `zylos_egress` (filtro `mascara`): mascara na ida e deteccao de injecao provadas | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.8 | Contexto em 3 camadas: poda de resultados, gravar na memória e só então compactar | 🟡 | #122 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.9 | Rotina por demonstração: gravar o fluxo no navegador (segredos mascarados) e virar skill | 🟡 | #122 | fluxos reais ainda dependem do Victor | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.10 | Preempção nos canais: mensagem nova cancela a geração em andamento | 🟡 | #122 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.11 | Quarentena de dependências novas (menos de 72 h) no CI | 🟡 | #122 | `quarentena.toml` + job "Quarentena de dependências novas" | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| 35.12 | Integração Android: assistente padrão, alvo de compartilhamento e tile | ⬜ | — | — | — |

### Itens do CÓRTEX (distribuídos nas fases)

Decisão do Victor (2026-12-02): sem fase nova; cada item entra na fase indicada no `PLANO-100.md` (seção "Itens do CÓRTEX distribuídos nas fases"). Origem: `analises/cortex-2026-12-01.md`.

| # | Fase | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| C0 | avulso | ✅ | — | `orchestrate_api.rs`: `ground` obrigatório, `refuted` = voto inválido; testes `painel_*` · aceite no PC 2026-12-18 (#438): testes da worktree: Testes painel_* do orchestrate_api cobrem ground obrigatorio e refutacao que veta; todos passam. | — |
| C1, C3, C6, C15 | F32.3 | 🟡 | #432 | Em `crates/zylos-agente/src/catraca.rs` (C1), `crates/zylos-agente/src/esbocos.rs` (C6): catraca de asserções e esboço barram o "terminei"; C3 juiz com cadeia de reserva (`testes_c3`), C15 racionalização e suíte sem mordida reprovam (`testes_c15`). Falta execução real no PC | aceite: execução real no PC em que teste enfraquecido e esboço barram o "terminei" e o juiz desce para a reserva |
| C2 | F15 / F27.12 | 🟡 | #432 | Em `crates/zylos-agente/src/alvo_aprovado.rs`: SHA-256 dos arquivos-alvo no pedido; byte mudado derruba a aprovação; 4 testes + laço `alvo_que_mudou_depois_do_pedido_derruba_a_aprovacao` | aceite: aprovação real no cockpit com o arquivo mudado depois do pedido, recusada com o motivo |
| C4, C5 | F25.2 | 🟡 | #432 | Em `crates/zylos-agente/src/leituras.rs` (C4: releitura igual devolve "já lido"; leitura sem faixa recortada em 20 KB) e `crates/zylos-agente/src/imagens_pedido.rs` (C5: só as 3 últimas imagens vão ao modelo). Falta medir tokens no PC | aceite: execução real no PC com 20 capturas, medindo os tokens antes e depois |
| C7, C8 | F32.6 | 🟡 | #432 | Em `xtask/src/guardas.rs`: C8 coberto pelo catálogo de guardas (F58.8), com 3 guardas novas do CÓRTEX (C22, C2, C1); C7 já coberto pela F63 | aceite: apagar no PC um trecho guardado e ver o CI ficar vermelho |
| C9 | F13.5 | 🟡 | #432 | Em `xtask/src/simulados.rs`: `cargo xtask simulados` exige `#N` em todo `// SIMULADO:`; no noturno, `--abertas` reprova issue fechada; 6 testes. Falta a primeira rodada do noturno | aceite: primeira rodada do noturno com `--abertas` reprovando issue fechada |
| C10 | F31 / F20 | ⬜ | — | — | — |
| C11 | F32.7 / F20 | ⬜ | — | — | — |
| C12, C13 | F32.16 | 🟡 | #432 | Em `crates/zylos-pensar/src/sigilo.rs`: `[modelos] sigilo = true` recusa provedor fora da máquina e da rede de casa (C12, desligado por padrão). C13 (roteador por classificador) ainda não liga à marca de sigilo | aceite: execução real com `sigilo = true` e ollama local, recusando o provedor de fora |
| C14 | F22.7 | ⬜ | — | — | — |
| C16 | F32.8 | 🟡 | #432 | Em `crates/zylos-ganchos/src/config.rs`: `ganchos.toml` com chave de texto livre é recusado com erro claro; 2 testes | aceite: `ganchos.toml` real com chave de texto livre recusado na subida do gateway |
| C17 | F20 | ⬜ | — | — | — |
| C18 | F25.1e | ⬜ | — | — | — |
| C19 | condicional | ⬜ | — | — | — |
| C20 | F23.4 | 🟡 | #432 | Em `apps/zylos-desktop/src-tauri/src/computador/nonce_captura.rs`: nonce da subida no bloco tEXt do PNG; E2E só conta print da corrida (`print_de_outra_corrida_nao_conta`). Falta o E2E do desktop no Windows | aceite: E2E do desktop no Windows contando só os prints com o nonce da corrida |
| C22 | F27.12 | 🟡 | #432 | Em `crates/zylos-ferramentas/src/trailer.rs`: `com_trailer_execucao` põe `Execucao: <id>` no commit do agente e da sessão longa; 5 testes + commit real. Falta execução real no PC | aceite: execução real no PC com `git log -1` mostrando `Execucao: <id>` |

### F33 — Evolução, aprendizado, assimilação e correção (trilhas A, B, C e D)

Trilha A (aprender sozinho, crate `zylos-evolucao`), trilha B (assimilador, crate `zylos-assimilator`) e trilha C (corrigir pelos documentos). As linhas 33.1 a 33.13 foram criadas na correção de 2026-12-10 a partir do log e do código; a trilha D vem na tabela seguinte.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 33.1 | Crate `zylos-evolucao` e repositório de conhecimento versionado, cada mudança um commit com evidência no ledger (F14) | 🟡 | ver log | `zylos_evolucao::conhecimento`: repositório git em camadas (bruto, wiki, memória, skills, arquivo); cada mudança é um commit com metadados e entrada no livro de evidências (`LivroEvolucao`); recusa caminho fora das camadas; sem operação de apagar | `crates/zylos-evolucao/tests/evolucao.rs`. Pendente para ✅: rodar com conversas reais e conferir os commits e o livro. Rust: ok |
| 33.2 | Revisor de memória depois de cada conversa, em três camadas (34.20) | ✅ | ver log | `zylos_evolucao::revisor` e `memoria`: grava o rastro bruto, extrai sinais (correção, preferência, "lembre") e chama o modelo uma vez dentro do teto; memória por tenant, recusa senha ou token · aceite no PC 2026-12-19 (#455): Rastro bruto gravado apos as recusas; 'desta vez' e a ordem de testes ligada a recusa nao viraram memoria; a preferencia permanente do mesmo trecho foi gravada. | aceite no PC 2026-12-19 (#455) |
| 33.3 | Revisor de skills e curador ocioso (absorve a 32.6), contadores `use`/`view` | 🟡 | ver log | `zylos_evolucao::curador` e `revisor`: execução com 3+ ferramentas bem-sucedidas vira skill (`dono: agente`, nunca sobrescreve); `skills.ler`/`skills.copiar` contam uso e vista; parada com 14 dias, arquivada com 30 sem uso nem vista | `crates/zylos-evolucao/tests/evolucao.rs`, `revisor.rs`. Pendente para ✅: rodar o curador ocioso com skills reais. Rust: ok |
| 33.4 | Portão de avaliação = laço da 34.18 com `heldout` e juiz diferente | 🟡 | ver log, #132 | `zylos_evolucao::portao`: roda cada caso k vezes sem e com o candidato; zero regressão; juiz diferente do proponente; para após 3 rodadas sem ganho. `ReplayHermetico` usa o replay da 34.2 como avaliador | `crates/zylos-evolucao/tests/portao.rs`. Pendente para ✅: um laço real com modelo no PC. Rust: ok |
| 33.5 | Minerador de erros (32.3) com fixtures e contrato offline (34.2) | 🟡 | #132 | `zylos_evolucao::minerador`: junta falhas por assinatura (grupo de 2+), cria caso hermético e separa o `heldout` por hash da assinatura | `crates/zylos-evolucao/tests/minerador.rs`. Pendente para ✅: minerar as execuções reais de uma noite inteira. Rust: ok |
| 33.6 | Pesquisador proativo (32.1, 32.7) | ✅ | ver log | `zylos_evolucao::pesquisador`: anota na pauta até 2 perguntas que o bot não soube responder; com o zylos ocioso, pesquisa um item vencido com `web.buscar`; recuo exponencial até desistir · aceite no PC 2026-12-19 (#455): Nao sei virou item na pauta; apos 2 h parado pesquisou com web.buscar e gravou a wiki com fontes; 3 duvidas viraram 2 itens; falhas com espera 10-30-60-120 min e desistencia na 5a. | aceite no PC 2026-12-19 (#455) |
| 33.7 | Aba Evolução no cockpit e resumo diário | 🟡 | ver log | Aba **Evolução** (área Conhecimento) com gasto, propostas, histórico e Desfazer; CLI `zylos evolucao` (resumo, histórico, propostas, aprovar, rejeitar, desfazer); `ResumoDiario` gravado quando o dia vira | `apps/zylos-gateway/tests/evolucao_api.rs`. Pendente para ✅: abrir a aba no app e receber o resumo pelo canal. Rust: ok |
| 33.8 | Orçamento diário (US$ 0,30) e níveis de autonomia | 🟡 | ver log | `zylos_evolucao::orcamento` e `autonomia`: reserva antes de chamar o modelo (teste de propriedade: o gasto do dia não passa do teto); níveis 0 a 2 e o piso que nunca roda sozinho | `crates/zylos-evolucao/tests/evolucao.rs`, `vetos.rs`. Pendente para ✅: conferir o gasto real de um dia. Rust: ok |
| 33.9 | Assimilador: entrada segura e gravação no sandbox (34.4) | 🟡 | #106 | `zylos_assimilator::entrada`: SHA-256 do pacote, consentimento preso ao conteúdo, dependência com aviso `MAL-*` no OSV bloqueia; `original` grava o comportamento com dublês de HTTP e SMTP | `crates/zylos-assimilator/tests/ponta_a_ponta.rs`. Pendente para ✅: gravar uma skill de fora real dentro do sandbox. Rust: ok |
| 33.10 | Porte para plugin Rust/WASM (WIT) no `zylos-sandbox` | 🟡 | #106 | Mundo WIT `zylos:skill/skill`; `PluginSkill` no wasmtime com combustível, 128 MB e WASI sem rede; `cargo xtask plugins` | `crates/zylos-assimilator/tests/plugin_wasm.rs`. Pendente para ✅: um agente usar um plugin portado numa conversa real. Rust: ok |
| 33.11 | Testes diferenciais e self-test de portes errados (34.4) | 🟡 | #106 | `zylos_assimilator::gate` e `selftest`: compara original e porte com fuzz escondido; recusa porte que roda processo ou lê a gravação; 5 portes errados plantados são recusados | `crates/zylos-assimilator/tests/hermes_lote1.rs`, `hermes_lote2.rs`, `qwen_mm_*.rs`. Pendente para ✅: porte novo de fora passando 100% com modelo real. Rust: ok |
| 33.12 | Cartão de aprovação e promoção ao núcleo por PR | 🟡 | #106 | Parcial. `assimilador_api.rs`: `POST /skills/:nome/assimilate`, `/porte` e `/instalar` (instala só com o pedido aprovado na caixa única); painel no cockpit (`assimilador_panel.rs`). A promoção ao núcleo por PR não tem código próprio | `apps/zylos-gateway/tests/assimilador_api.rs` e os testes do assimilador acima. Pendente para ✅: promoção ao núcleo por PR e um ciclo real aprovado. Rust: ok |
| 33.13 | Conectores declarativos via `zylos-integrations`; CLIs via `--help` (34.8) | ✅ | #106, #134 | `zylos_integrations::openapi::de_openapi` transforma OpenAPI 3 em spec; crate `zylos-cli-skill-gen` lê o `--help` de 11 CLIs e gera `SKILL.md` verificada por execução · aceite no PC 2026-12-19 (#455): 8/8 nos dois shells, sem panico. | aceite no PC 2026-12-19 (#455) |
| 33.14 | Índice dos documentos do manifesto em 5 famílias | ✅ | #108 | Crate `zylos-documentos` (`familia`, `indice`, `catalogo` que veio do `xtask` do #97). `docs/INDICE.md` ganhou a tabela das famílias: 200 operacionais (77 runbooks, 19 runbooks YAML, 37 playbooks, 3 playbooks SOAR, 2 SOPs, 38 POPs, 7 POTs, 17 SOAR), 29 memória, 13 contratos, 60 plano e prova, 35 manifesto; os 15 obrigatórios da camada 5 presentes. Pares `.md` ↔ `.runbook.yaml` pelo nome. Rota `GET /api/v1/manifesto/documentos` · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de familias, pares, obrigatorios e rota no gateway passam contra documentos reais. | `cargo test -p zylos-documentos` (familias, pares, obrigatórios) e `apps/zylos-gateway/tests/manifesto_api.rs` contra os documentos reais. Rust: ok |
| 33.15 | Ciclo de correção pelos documentos com o pacote de método (34.9) | ✅ | #108, #158 | Lote 2 liga as peças reais. `zylos_documentos::pecas`: `ExecutorRunbook` segue o `.runbook.yaml` (pré-condições, passos pelo grafo `on_success`/`on_failure`, `retry`, validações, teto de 40 passos); cada comando passa antes pelo classificador de risco (34.1) e só roda o que roda direto; passo com `human_approval_required` ou comando arriscado para a execução sem virar falha. `JuizModelo` só aceita achado de um passo executado (saída e código vêm da execução, não do modelo). `RedatorModelo` pede o `.md` e o `.yaml` juntos e aceita "a falha é do ambiente". `EnsaioRunbook` roda o runbook corrigido de novo. O ciclo não corrige sem falha provada. No gateway (`correcao_api.rs`): comandos no `codigo.executar` (sandbox sem rede) numa pasta só do ciclo; modelo do bot `ZYLOS_CORRECAO_BOT` (juiz pode ser outro, `ZYLOS_CORRECAO_JUIZ_BOT`) pago do teto diário da evolução; decisões no livro (`metodo_decisao`); rota `POST /api/v1/manifesto/corrigir` só para admin; nível 2 vira pedido `documentos.corrigir` na caixa única, que só dono ou admin decide, e aprovar grava se os arquivos não mudaram desde a proposta e o portão ainda passa; `ZYLOS_CORRECAO=auto` roda o ciclo para cada incidente novo do tenant local (desligado por padrão) · aceite no PC 2026-12-18 (#438): testes da worktree: Testes do executor, juiz, redator, ensaio e gateway passam cobrindo o ciclo (parte sem modelo; a parte real e do lote 8). | 6 testes em `crates/zylos-documentos/tests/pecas.rs` (grafo e `abort`, risco e passo humano param sem rodar, juiz não inventa prova, ciclo inteiro corrige e ensaia, sem falha provada nada muda, JSON dentro de texto); 3 testes de `aplicar_aprovada` (grava, recusa arquivo mudado, recusa portão); rota em `apps/zylos-gateway/tests/manifesto_api.rs` (400, 404, 409 sem teto). Pendente para ✅: rodar com modelo de verdade (GhostCLI no PC) contra um incidente real. Rust: ok |
| 33.16 | Auditor noturno de deriva entre documento e código | ✅ | #108 | `deriva`: caminhos, linha além do fim, pacote, binário (`--bin`), `cargo xtask`, rotas do gateway e referências dos runbooks YAML, só em documentos que descrevem o sistema de hoje. `cargo xtask deriva` com catraca (`docs/deriva/base.txt`, 205 erros conhecidos) e o teste `repositorio_sem_deriva_nova` no CI; job "Deriva entre documento e código" no `noturno.yml`; rota `GET /api/v1/manifesto/deriva`. Achado principal: 19 runbooks YAML do SOAR chamam binários e pacotes que não existem (ex.: `zylos-sandbox --bin pool-status`, `zylos-cerebelo`) | 4 testes de unidade (cada tipo de deriva, YAML sem par, catraca, rota). A catraca pegou deriva no próprio runbook novo deste PR (`docs/pos-incidentes` ainda não existia). Pendente: o job do noturno rodar uma vez. Rust: ok Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 33.17 | Skills de documentos do Hermes como primeiro lote do assimilador | 🟡 | #182 | skills docx, pptx e xlsx do Hermes portadas pelo assimilador; faltam imagens/gráficos | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |

Trilha D (o zylos melhora o próprio código). Itens D.1 a D.10 da seção "F33 trilha D" do `docs/PLANO-100.md`; detalhes no log de 2026-12-03, 2026-12-07 e 2026-12-09.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| D.1 | Teste existente editado num PR vai para revisão à parte, nunca em lote (O2) | 🟡 | ver log | `trilha_d::revisao_exigida` lê o `git diff`; `zylos evolucao revisao` sai com código 2 quando a revisão é à parte | Testes de unidade em `crates/zylos-evolucao/src/trilha_d.rs`. Pendente para ✅: um PR real da trilha D passar pelo veredito. Rust: ok |
| D.2 | Selo do conjunto separado (`heldout`) conferido antes de cada avaliação (O6) | 🟡 | ver log | `trilha_d`: sha256 dos nomes e conteúdos; minerador, `ReplayHermetico` e `saude` recusam se o separado mudou por fora | `crates/zylos-evolucao/tests/minerador.rs`. Pendente para ✅: uma noite real com o selo ativo. Rust: ok |
| D.3 | Caçador noturno de falhas com juiz de outra família (O1) | 🟡 | #196 | `zylos_evolucao::cacador`: aponta falhas com teste; juiz de outra família, veredito `VEREDITO-ACHADO` preso ao hash; achado confirmado vira proposta | Testes de unidade em `crates/zylos-evolucao/src/cacador.rs`. Pendente para ✅: uma noite real no PC com GhostCLI. Rust: ok |
| D.4 | Para quando a mesma assinatura de erro se repete duas vezes (O3) | 🟡 | #196 | `cacador`: dígitos viram `#`; repetição vai para `nao_rodou` | Testes de unidade em `cacador.rs`. Pendente para ✅: noite real. Rust: ok |
| D.5 | O relatório diz o que não rodou (O4) | 🟡 | #196 | `estado/cacador/<dia>.json`; noite sem caçada aparece como `FALHA:` no resumo e vai para o Telegram | Testes de unidade em `cacador.rs`. Pendente para ✅: ver o aviso chegar no Telegram. Rust: ok |
| D.6 | Afirmações conferidas no disco e com `cargo check` antes do juiz (O7) | 🟡 | #196 | `cacador`: arquivo existe, linha contém o trecho, nada sai da raiz nem por link simbólico; `cargo check` uma vez por crate | Testes de unidade em `cacador.rs`. Pendente para ✅: noite real. Rust: ok |
| D.7 | Backlog de melhorias e no máximo um PR rascunho por vez | 🟡 | #224 | `zylos_evolucao::melhorias`: backlog por dor; achados confirmados entram sozinhos (`alimentar_do_cacador`); o gateway abre um PR rascunho com o teste do achado | Testes de unidade em `crates/zylos-evolucao/src/melhorias.rs`. Pendente para ✅: um PR rascunho aberto de verdade. Rust: ok |
| D.8 | Ideia em 3 linhas antes de função grande | 🟡 | #224 | `melhorias::Ideia` (o quê, por quê, custo); melhoria grande espera a ideia | Testes de unidade em `melhorias.rs`. Pendente para ✅: o Victor aprovar uma ideia real. Rust: ok |
| D.9 | Tela nova com capturas antes e depois (computador e celular, claro e escuro) | 🟡 | #224 | `melhorias`: mudança visual lista as capturas que faltam | Testes de unidade em `melhorias.rs`. Pendente para ✅: capturas reais num PR de tela. Rust: ok |
| D.10 | Sai de rascunho só com 3 revisões limpas de 2 famílias de modelo (O5) | 🟡 | #224 | `melhorias::pode_sair_de_rascunho`: conta revisões no commit atual; código mudado zera | Testes de unidade em `melhorias.rs`. Pendente para ✅: ligar ao "pronto para revisão" num PR real. Rust: ok |

### F36 — Lições do harness2

Aprovadas pelo Victor em 2026-12-03 (todas as 9). Origem e detalhes: `docs/reverse-engineering/harness2-report.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 36.1 | Seletor cego de candidatos | ✅ | #147 | Seletor cego (`zylos-evolucao::seletor`). Evidência: testes `seletor::testes` (mesma semente dá mesmos ids e ordem em 100 chamadas; base fora do pool; avaliador com viés escolhe a cópia em ≥ 8/10 no modo aberto e ≤ 2/10 no cego). | Opus 5.5 e MiMo-V2.6-Pro pela GhostCLI (rascunho GLM-5.3) |
| 36.2 | Falha do juiz não conta como falha do candidato | ✅ | #147 | Falha do juiz não é falha do candidato (`portao`: `AvaliadorIndisponivel`, `Placar::indisponiveis`, `Decisao::Indecisivo`). Evidência: `tests/portao.rs` (juiz sempre fora = indeciso sem mexer na paciência; 1 de 10 fora sai do denominador e o candidato é aceito; reprovação real continua contando; juiz que só cai com o candidato num caso que passava = regressão). | Opus 5.5 e MiMo-V2.6-Pro pela GhostCLI (rascunho GLM-5.3) |
| 36.3 | Travas contra vazar o gabarito e avaliador só pelo sandbox | ✅ | #147 | Travas contra vazar o gabarito (`isolamento`: tripwire no crítico, `limpar_ambiente` por lista de permissão; avaliador `Execucao::Direto` recusado). Evidência: `isolamento::testes`, `tests/portao.rs`. 🟡 Nenhum avaliador do crate cria processo: o avaliador que executar código tem de usar o `zylos-sandbox` e declarar `Execucao::Sandbox`. | Opus 5.5 e MiMo-V2.6-Pro pela GhostCLI (rascunho GLM-5.3) |
| 36.4 | Refletor de adoção com lição estruturada | ✅ | #147, #156 | Lição gravada via `Evolucao::propor` em `wiki/experiencia/<domínio>.md` no fim de cada laço (`laco::rodar_laco`); prejudiciais voltam ao proponente. Evidência: `laco::testes`. | MiMo-V2.6-Pro e DeepSeek-V4.1 pela GhostCLI (rascunho GLM-5.3) |
| 36.5 | Teto de custo por laço | ✅ | #147 | Teto por laço (`OrcamentoLaco`). Evidência: `orcamento::testes_laco` (sub-teto US$ 0,05, candidatos de US$ 0,02: o 3º recusado; diário com US$ 0,25 durante e 0,26 depois). | Opus 5.5 e MiMo-V2.6-Pro pela GhostCLI (rascunho GLM-5.3) |
| 36.6 | Conferência contábil de cada laço | ✅ | #147 | Conferência contábil (`contabilidade`). Evidência: `contabilidade::testes` (2 de 3 candidatos, rótulo repetido e caso alterado falham; `registrar_incompleto` não mexe na paciência). | Opus 5.5 e MiMo-V2.6-Pro pela GhostCLI (rascunho GLM-5.3) |
| 36.7 | Superfície editável declarada em arquivo | ✅ | #147 | Superfície editável em TOML (`superficie`). Evidência: `superficie::testes` (cap, `name:` ausente, componente novo sem recompilar, id repetido, caminho com `..` ou absoluto recusado). | Opus 5.5 e MiMo-V2.6-Pro pela GhostCLI (rascunho GLM-5.3) |
| 36.8 | Modos paralelo e sequencial do portão | ✅ | #147, #156, #193 | `examples/bench_modos.rs` (20 skills sintéticas): sequencial além do paralelo em 6 (meta ≥ 5), paralelo 50% mais rápido em 16 (meta ≥ 40%); `docs/benchmarks/zylos-evolucao/modos.md`. Falta a rodada com modelos reais no runner do PC. | idem Aceite com modelos reais em 2026-12-09 (#210): as duas metas cumpridas. |
| 36.9 | Retomada do laço depois de queda | ✅ | #147, #156 | Checkpoint por rodada sem rodar a base de novo; `GET /evolucao/lacos`, `POST /evolucao/lacos/:id/descartar`, `zylos evolucao lacos [--descartar]`; laço ligado na volta ociosa do gateway (`laco_ocioso`, 1×/dia, sub-teto US$ 0,05) com `proponente::{ProponenteModelo, AvaliadorModelo}`. Evidência: `laco::testes`, `proponente::testes`, `tests/evolucao_api.rs` (`lacos_pausados_listados_e_descartados`). | idem |

### F37 — Paridade com o Claude Code e o zylos cuidando dos próprios PRs

Aprovadas pelo Victor em 2026-12-03 (os 22 itens e, no mesmo dia, 37.23 a 37.27). Origem e detalhes: `docs/reverse-engineering/claude-code-paridade-2026-12-03.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 37.1 | P0: O zylos cuida dos próprios PRs — lote 1: crate `zylos-prs` (fila em lotes com divisão ao meio, conflito de lista resolvido sozinho, vigia de CI com 1 rerun de falha passageira, merge só com o sim preso ao commit ou por regra que confere o diff, só PRs do zylos/Victor e nunca fork, reversão quando o master fica vermelho) e `zylos prs` (preparar, rodar, sim, nao, estado). Lote 2: rodada automática no gateway (`ZYLOS_PRS_INTERVALO_MIN`), pedido de sim no Telegram com botões "Pode entrar"/"Agora não" presos ao commit, rotas `/prs/estado`, `/prs/rodar`, `/prs/:n/nao` (sim por HTTP de fora de propósito). Falta: botão de sim no cockpit, investigador do 34.5, revisor de conflito de lógica, teste do lote no sandbox 17.10-12 | 🟡 | #136 | `cargo test -p zylos-prs` (40+ testes + `tests/prova_pronto.rs`: 10 PRs, 2 conflitos de lista, 1 quebrado → 9 no master em lotes, culpado isolado em 6 testes, nenhum merge sem aprovação); clippy limpo; `docs/fila-de-prs.md` | Opus/Fable/GPTAstra com HTTP 502 na GhostCLI em 2026-12-03; trocados por outros modelos (quem escreve ≠ quem revisa): revisão do ciclo por MiMo-V2.6-Pro e auditoria de segurança por DeepSeek-V4.1-Flash — 11 achados conferidos e corrigidos (simular mudava o estado, teto do dia, master ilegível, listas cortadas em 1000, Cargo.toml de subcrates, máscara de chaves, entre outros); 3 descartados por não baterem com o código. Rascunho do lote 2 por GLM-5.3 |
| 37.2 | P0: Instruções de projeto em arquivo (`ZYLOS.md`, lê `AGENTS.md`/`CLAUDE.md`), hierarquia por pasta, `@import`, regras por caminho, comando de criação | ✅ | #140 | `crates/zylos-agente/src/instrucoes.rs` (13 testes), `crates/zylos-agente/tests/instrucoes.rs` (3 testes com o laço do agente), `zylos instrucoes ver\|iniciar`, `docs/agente.md` | GhostCLI fora do ar em 03/12 (HTTP 502 com GPTAstra, Opus 5.5, Fable 5.2 e Sonnet 5.5): código escrito na thread e revisão independente com Fable 5.2 fora da GhostCLI; 9 achados, 8 corrigidos (casa protegida de arquivos do repositório, padrão de chaves que travava, instruções voltam após compactação, pastas de terceiros, limites, recuperação, cerca), 1 aberto: `arquivos` do `git.*` relativos à pasta do repositório interno |
| 37.3 | P0: Ganchos do laço do agente (antes/depois de ferramenta, aprovação, fim de turno, compactação, sessão, arquivo mudou, subagente) que bloqueiam, reescrevem ou acrescentam contexto | 🟡 | #137 | `cargo test -p zylos-ganchos` (17) e `-p zylos-agente --test ganchos` (12); `zylos-cli ganchos` testada à mão | revisão independente feita; revisão e auditoria na GhostCLI pendentes (502) |
| 37.3 (tela) | Tela de ganchos no cockpit: fontes, regras, conteúdo pendente com hash, aprovar e remover com confirmação; rotas `/ganchos` só para o administrador | 🟡 | #149 | `cargo test -p zylos-gateway --lib ganchos_api`, `-p zylos-agente --lib ganchos` (rotas com percent-encoding) | revisão DeepSeek via GhostCLI; GPTAstra/Opus 502 |
| 37.4 | P0: Modos de permissão nomeados (manual, aceitar edições, plano, automático, sem perguntar) e regras com curinga por ferramenta e argumento | ✅ | #138 | `crates/zylos-agente/tests/modos.rs` (12), unitários em `zylos-pensar::permissoes` e `zylos-agente::modos`, gateway `trocar_modo_de_execucao_parada`, `modo_sem_perguntar_nao_para_esperando_aprovacao` e `so_papel_amplo_afrouxa_o_modo`; docs em `docs/agente.md` | Revisão GLM-5.3 e auditoria MiMo-V2.6-Pro via GhostCLI (Opus/Fable deram 502); 7 achados corrigidos. Opus 5.5 e Fable 5.2 pendentes, num PR pequeno |
| 37.4 (seletor) | Seletor de modo no chat do cockpit, `/modo`, troca de modo de uma execução parada | 🟡 | #149 | `cargo test -p zylos-cockpit --lib seletor_modo` | revisão Opus 5.5 via GhostCLI, sem achado grave |
| 37.5 | Checkpoints dos arquivos mudados pelas ferramentas do zylos, `GET /pontos`, `POST /voltar` (código, conversa ou os dois), `/desfazer` no chat | ✅ | #149 | `cargo test -p zylos-ferramentas --lib pontos`, `-p zylos-gateway --test execucoes_api voltar`, `-p zylos-cockpit --lib comandos_contexto` | revisão Opus 5.5 via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.6 | `/contexto` (relatório por parte, limite, maior resultado) e `/compactar [foco]` no chat e pela API; compactação ociosa (cache expirado, acima de 50%) | ✅ | #149 | `cargo test -p zylos-agente --lib contexto`, `--test laco compact`, `-p zylos-gateway --test execucoes_api contexto_e_compactar` | revisão Opus 5.5 via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.7 | Cache de prompt: `cache_control` Anthropic (máx. 4, pula raciocínio, beta no TTL 1h), `prompt_cache_key` OpenAI, `ZYLOS_CACHE`/`ZYLOS_CACHE_TTL`, `gasto.taxa_cache` | 🟡 | #149 | `cargo test -p zylos-pensar --lib cache` | revisão Opus 5.5 via GhostCLI |
| 37.8 | `/objetivo` com condição de término e avaliador (`cumprida`/`falta`/`impossivel`, 12 voltas) | ✅ | #149 | `cargo test -p zylos-agente --test laco objetivo`, `--lib condicao` | revisão DeepSeek via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.9 | Conselheiro: `[modelos] conselheiro`, `conselheiro.perguntar`, consulta automática após 2 falhas, limite por execução | ✅ | #149 | `cargo test -p zylos-agente --lib conselheiro`, `--test laco conselheiro` | revisão Opus 5.5 via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.10 | Formato garantido: `formato` (JSON Schema), 2 novas tentativas, `resposta_estruturada` | ✅ | #149 | `cargo test -p zylos-agente --test laco formato`, `--lib formato` | revisão DeepSeek via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.11 | Comandos com barra do usuário (`<casa>/comandos`, `bots/<bot>/comandos`, `$ARGUMENTS`, `$1`..`$9`) e `/ajuda` | ✅ | #149 | `cargo test -p zylos-gateway --lib comandos_api`, `-p zylos-cockpit --lib comandos_contexto` | revisão Opus 5.5 via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.12 | Skills: índice (só nome e descrição) na mensagem de sistema, cabeçalho com `allowed-tools`, `model`, `effort`, `context: fork`; skill isolada via `agente.delegar` com `skill`. Falta: saída de comando no texto | ✅ | #149 | `cargo test -p zylos-ferramentas --lib skills`, `-p zylos-gateway --lib agentes_arquivo` | revisão Opus 5.5 via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.13 | Subagentes declarados em `bots/<bot>/agentes/*.md` e `<casa>/agentes/`: instruções, ferramentas (o resto negado e escondido), modelo, esforço. Falta: memória própria, worktree, retomar | ✅ | #149 | `cargo test -p zylos-gateway --test execucoes_api delega_para_um_agente_declarado_em_arquivo` | revisão Opus 5.5 via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.14 | Processos em segundo plano: `testes.rodar` vai para o fundo sozinho depois de `esperar_s`, linhas novas e fim chegam ao modelo a cada volta (Monitor), `processo.ler/parar/listar`, parados no fim da execução; API `/api/v1/fundo` e cartões no chat. Falta: lista de subagentes rodando com espiar/responder | ✅ | #149 | `cargo test -p zylos-ferramentas fundo` e `cargo test -p zylos-agente --test laco processo_em_segundo_plano` | revisão via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.15 | Fluxos em leque que se repetem: `zylos.agente.delegar` de dentro de `programa.executar` (até 4 ao mesmo tempo, 50 por programa, orçamento do pai repartido, custo de cada filha no pai; salvo com `programa.salvar` para repetir) e `agente.delegar {isolar: true}` com `git worktree` própria por subagente (branch `zylos/<nome>`, commit no fim, apagada se nada mudou) | ✅ | #149 | `cargo test -p zylos-agente --test programa --test worktree_subagente`, `-p zylos-agente --lib worktree` · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de worktree (isolar, branch, quarentena, sem mudanca some) e de subagente passam. | revisão por outro modelo via GhostCLI (em três partes) |
| 37.16 | Cliente MCP: responde a pedidos do servidor (ping, roots, elicitation recusada), tarefas longas com progresso (até 30 min), aviso de lista mudada, `mcp.chamar` (inclusive ferramentas novas sem reconectar), `mcp.recursos` e `mcp.prompts`; parte 2: pedidos do servidor também no HTTP (SSE lido evento a evento) e prompts como comandos com barra (`/mcp__servidor__prompt`, `GET /api/v1/mcp/prompts`). parte 3 (#164): login OAuth (`zylos-cli mcp login`), elicitation perguntando à pessoa, servidores MCP do repositório com aprovação por repositório | ✅ | #149, #164 | `cargo test -p zylos-ferramentas mcp`, `-p zylos-gateway --lib mcp_prompts`, `-p zylos-cockpit --lib comandos_contexto` | revisão por outro modelo via GhostCLI (partes 1 e 2) |
| 37.17 | `/revisao` com quatro níveis (revisores por lente, verificação independente de cada achado de `alto` para cima), `corrigir` e `comentar`; papéis embutidos `revisor-codigo` e `verificador-achado`; nova ferramenta `github.comentar_pr` | ✅ | #149 | `cargo test -p zylos-gateway --test execucoes_api revisao_vira_o_roteiro_com_verificacao` | revisão por outro modelo via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.18 | Inteligência de código (LSP): erros de tipo logo depois de cada edição, "ir para a definição" e "quem usa isto" | ✅ | #151 | `crates/zylos-ferramentas/src/lsp/` (19 unitários), `crates/zylos-ferramentas/tests/lsp_real.rs` com rust-analyzer de verdade (pulado se ele não estiver instalado); docs em `docs/agente.md` e `docs/ferramentas.md` | Rascunho DeepSeek-V4.1-Flash, revisão GLM-5.3 e auditoria MiMo-V2.6-Pro via GhostCLI; 11 achados corrigidos |
| 37.19 | Eventos de fora na execução: `/orientar` pelo chat, link assinado `POST /api/v1/eventos/:token` para CI/webhook/monitor (cercado como externo, 16 KiB, 200 por execução, 5 min a 24 h, chave própria), `POST /execucoes/:id/eventos/link` e ferramenta `eventos.link`; aprovação pelo chat já existia | ✅ | #149 | `cargo test -p zylos-gateway --lib -- eventos_api api_auth canais` | revisão por outro modelo via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.20 | Modo sem tela `zylos -p` (saída texto/json/fluxo, esquema, tetos de dólar/passos/tempo, modo, modelo, objetivo, códigos de saída fixos 0-5) e guia de uso do `zylos-agente` como biblioteca (`docs/sem-tela-e-biblioteca.md`) | ✅ | #149 | `cargo test -p zylos-cli sem_tela` | revisão por outro modelo via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.21 | Sessões portáteis: exportar (`GET /threads/:id/exportar`, segredos mascarados) e importar (`POST /threads/importar`, sessão nova no topo, histórico avisado como vindo de fora), `zylos sessao listar/renomear/exportar/importar/link`, link `zylos://sessao/<id>` no app | ✅ | #149 | `cargo test -p zylos-gateway --lib threads_api`, `-p zylos-cli sessao`, desktop `deep_link` | revisão por outro modelo via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.22 | Barra de status no chat (modelo, raciocínio, rápido, interruptores, estilo, contexto, cache, custo da conversa), `/estilo conciso\|explicativo` (e `estilo` na API), pergunta lateral `/lado` ou `/btw`; parte 2: resumo ao voltar (depois de 30 min fora, com botão que pede o resumo pela pergunta lateral) e ditado pelo microfone na caixa de mensagem; revisão das mudanças com comentário por linha (`GET /api/v1/execucoes/:id/diff`). parte 3 (#164): prévia do app com conferência automática (`previa.abrir/conferir/fechar`) | ✅ | #149, #164 | `cargo test -p zylos-cockpit --lib -- barra_status seletor_modelo chat_panel`, `-p zylos-gateway --lib interruptores` | revisão por outro modelo via GhostCLI |
| 37.23 | Trocar modelo e esforço no meio da conversa (`/modelo`, `/esforco`, seletor no chat do cockpit, lista única de modelos de todos os provedores, aviso de custo) | ✅ | #142 | `cargo test -p zylos-gateway --test execucoes_api` (13, 2 novos), `--lib modelos_api` (2), `-p zylos-cockpit --lib` (seletor) | revisão (Sonnet 5.5) e auditoria (Fable 5.2) na sessão; GhostCLI 502 Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.24 | Nível de raciocínio de baixo a máximo traduzido por provedor, raciocínio do modelo visível e dobrado no chat | ✅ | #142 | `cargo test -p zylos-pensar --lib` (tradução, ida e volta, `<think>`), `-p zylos-agente --lib` (REASONING_*), teste do gateway com provedor falso que devolve `reasoning_content` | revisão (Sonnet 5.5) e auditoria (Fable 5.2) na sessão; GhostCLI 502 Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| 37.25 | Modo rápido/prioridade: `speed: "fast"` na Anthropic e `service_tier: "priority"` na OpenAI onde existem, recusa lembrada, `/rapido` no chat, `rapido` na API e no AG-UI, `--rapido` no `zylos -p`, `[modelos] rapido`, aviso de custo, `chamadas_rapidas` no gasto e `multiplicador_rapido` na tabela de preços | 🟡 | #149 | `cargo test -p zylos-pensar --lib conversa`, `-p zylos-gateway --lib precos`, `-p zylos-cockpit --lib seletor_modelo` | revisão por outro modelo via GhostCLI |
| 37.26 | Editar mensagem enviada e refazer resposta com versões navegáveis (‹ 2/3 ›), conversa temporária e histórico por pedido | 🟡 | #152 | `cargo test -p zylos-cockpit --lib` (7 novos em `versoes`), `-p zylos-gateway --lib` (`cortar_mensagens_da_thread`, `testes_historico`), `-p zylos-agente --lib` | rascunho GLM-5.3 e revisão DeepSeek V4.1 pela GhostCLI |
| 37.27 | Interruptores por conversa: `/web`, `/pesquisa`, `/conectores` no chat e `interruptores` na API e no AG-UI; web e conectores desligados somem para o modelo e são negados (subagentes herdam), pesquisa profunda junta um roteiro com citações | ✅ | #149 | `cargo test -p zylos-gateway --lib interruptores`, `--test execucoes_api interruptores`, `-p zylos-cockpit --lib seletor_modelo` | revisão por outro modelo via GhostCLI Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |

### F38 — Lições da rodada de repositórios de 2026-12-03

Aprovadas pelo Victor em 2026-12-03 (#139). Origem e detalhes: `docs/reverse-engineering/rodada-2026-12-03.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 38.1 | Doc interna que não mente: teste confere que todo tipo citado no `ARCHITECTURE.md` existe no código | ✅ | #148 | `xtask/tests/doc_arquitetura.rs`: o `ARCHITECTURE.md` só cita tipos que existem no código. Evidência: teste de mutação (tipo inventado no documento faz o teste falhar); um segundo teste confere que a lista de nomes de fora continua atual. | Opus 5.5 pela GhostCLI (rascunho GPTAstra) |
| 38.2 | Pareamento do celular: token conferido em toda rota do relay, validade do aparelho, teto de aparelhos e queda das conexões abertas ao revogar | 🟡 | #170 | ver o log de 2026-12-05 (F38 celular) | Fable 5.2 (GhostCLI) |
| 38.3 | Celular só lê por padrão: papel por aparelho, padrão "Leitor" | 🟡 | #170 | ver o log de 2026-12-05 (F38 celular) | Fable 5.2 (GhostCLI) |
| 38.4 | O que sai para o celular é lista fechada de campos (`VisaoRemota`) | 🟡 | #170 | ver o log de 2026-12-05 (F38 celular) | Fable 5.2 (GhostCLI) |
| 38.5 | Mapa de código com ligações (quem chama quem, com arquivo e linha) por árvore sintática (tree-sitter) | ✅ | #148 | crate `zylos-grafo-codigo` (tree-sitter: Rust, Python, TypeScript/TSX, JavaScript, Go). Cada ligação traz arquivo, linha, trecho e confiança. Evidência: comparado ao rust-analyzer (LSIF do próprio repositório) em 12 sorteios de 30 funções: cobertura de 96,8% a 100% das referências; ligações firmes (alta/média) certas de 92,7% a 100%. A resposta só aponta para símbolos lidos, então não há símbolo inexistente. Repositório inteiro: 700 arquivos, 15,6 mil símbolos, 177 mil ligações em cerca de 2,7 s. | Opus 5.5 pela GhostCLI (rascunho GPTAstra) |
| 38.6 | Raio de impacto antes de editar, sobre o 38.5 | ✅ | #148 | raio de impacto (`raio_por_simbolos`, `raio_por_linhas`, `linhas_do_diff`). Evidência: 11 commits antigos que mudaram a assinatura de uma função usada em outro arquivo; dado só o diff do arquivo da função, o raio achou 11 de 11 arquivos afetados (meta: 90%). | Opus 5.5 pela GhostCLI (rascunho GPTAstra) |
| 38.7 | Ideia vetada não volta: consultar `EstadoProposta::Rejeitada` e recusas da conversa antes de propor, com deduplicação por semelhança | ✅ | #148 | vetos (`zylos-evolucao/src/vetos.rs`, `Evolucao::vetar_ideia`, `vetos`, `retirar_veto`): ideia recusada não volta, mesmo com outras palavras. Pedido de pessoa nunca é barrado. Evidência: 20 cenários no teste de unidade (10 paráfrases barradas, 10 ideias diferentes liberadas) e 15 no de integração, 0 repropostas. | Opus 5.5 pela GhostCLI (rascunho GPTAstra) |
| 38.8 | Cache de respostas em pedidos determinísticos repetidos (`CachePedidos`) | ✅ | #148 | `CachePedidos` + `CerebroComCache` (opcional). Evidência: 50 pedidos com 30% repetidos: 35 chamadas ao modelo, 15 respostas do cache; mudar qualquer parte do pedido muda a chave; só guarda resposta final sem chamada de ferramenta. | Opus 5.5 pela GhostCLI (rascunho GPTAstra) |
| 38.9 | Regra no 37.8: entrega declarada no início; a tarefa só termina quando ela existe | 🟡 | #415 | Em `crates/zylos-agente/src/entrega.rs`: entrega declarada conferida na pasta antes de concluir; falha `sem_entrega` | aceite: execução com modelo real |
| 38.10 | Regra no 37.4: acima de um tamanho, resumo simples aprovado pelo Victor antes de qualquer código | 🟡 | #415 | Em `crates/zylos-agente/src/porte.rs`: tarefa grande começa no modo plano com `ZYLOS_RESUMO_ANTES=1` | aceite: execução com modelo real |

### F39 — Catálogo de repositórios

Aprovadas em 2026-12-04 (todas as 109). Origem e detalhes: `docs/reverse-engineering/catalogo/f39-consolidado.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| F39.1 | Piso de caminhos protegidos acima de qualquer modo | ✅ | #155 | `piso_caminhos::tests::tabela_de_casos` (18 negados, 9 liberados, inclusive `../..` e `C:\`) | Opus 5.5 (GhostCLI) |
| F39.2 | Comandos só de leitura (como ver o estado do git e procurar texto) rodam sem pedir aprovação, mas apagar arqui | 🟡 | #172 | — | — |
| F39.3 | Quando a resposta é cortada, o bot avisa em vez de fingir que terminou | ✅ | #163 | `resposta_cortada*` em `tests/laco.rs` | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.4 | As regras de memória do item 34 | ⬜ | — | — | — |
| F39.5 | Sessões longas gastam menos tokens por um jeito simples e previsível, sem alterar nada do histórico guardado | ✅ | #171 | — · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de minificar (niveis, idempotencia, historico intacto) passam. | — |
| F39.6 | Se uma resposta é rejeitada, o usuário nunca vê o pedaço que já tinha aparecido na tela | ✅ | #163 | `resposta_descartada*`, `AoVivo::aplicar` no cockpit | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.7 | O portão do item 34 | ⬜ | — | — | — |
| F39.8 | Portão tipado do noturno (`FalhaGate`) | ✅ | #155 | `cargo test -p zylos-avaliacao` (5 casos semeados + texto); falta a 1ª noite real no PC | Opus 5.5 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F39.9 + F39.10 | As mudanças no próprio zylos são revisadas por duas "pessoas" independentes (autor e auditor), e a discordânci | ✅ | #174 | revisão em dois papéis, 7 testes · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de ciclo, estado, marcador e revisor cobrem revisao dupla, divergencia e bloqueio. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.11 | Se o agente escrever uma senha ou chave na memória, ela sai mascarada (escondida) no que fica salvo | ⬜ | — | — | — |
| F39.12 | Mensagem enviada no meio de uma execução não se perde: ela entra na fila do turno atual, pode ser cancelada an | ✅ | #163 | `fila::tests`, `orientacoes_entram_uma_por_passo_e_a_cancelada_nao` | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.13 | Quando um modelo mais fraco falha no meio da resposta, o sistema entende o tipo de problema (limite de uso, co | ✅ | #163 | `falhas::tests` em zylos-pensar | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.14 | Uma execução pai não termina "deixa por conta" enquanto um ajudante interno ainda está trabalhando | ✅ | #163 | `aviso_de_fechamento*`, cancelamento da filha em `subagentes` | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.15 | Cada modelo já nasce com sua ficha de limites (tamanho máximo, formato de raciocínio), então o primeiro uso é  | ⬜ | — | — | — |
| F39.16 | O bot lembra fatos fixos sobre você (como "prefere Python" ou "fuso de Brasília") sem precisar achar a frase e | ⬜ | — | — | — |
| F39.17 + F39.18 | Em conversas longas, conteúdo velho sai do contexto de forma mais inteligente, gastando menos sem piorar as re | ✅ | #171 | — · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de estimador, arquivo_contexto e busca_contexto passam; a meta de -30% e do item 44.1. | — |
| F39.19 | Editar mensagens antigas da conversa não faz o desconto de custo do provedor se perder | ✅ | #171, #232 | `testes_break_even`; medição real no PC (12 execuções, economia ≈ 10×) | Opus 5.5 (GhostCLI) |
| F39.20 | Se uma parte do "cérebro" do bot sair do ar, só ela degrada e o comando de diagnóstico mostra qual parte caiu | ⬜ | — | — | — |
| F39.21 | Saídas grandes sem perda (`<<ccr:...>>` + `contexto.recuperar`) | ✅ | #155 | `ccr::tests` (log 5 000 linhas < 25%, recuperação byte a byte, agulha, todo-erro, TTL ocioso e vida máx.); falta a meta de 60% em 50 execuções reais | Opus 5.5 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F39.22 | A compressão para de "engolir" erros reais e não perde o item importante em listas grandes | ✅ | #228 | `tests/ccr_adversarial.rs` (9 casos, 6 categorias) | Fable 5.2 (GhostCLI) |
| F39.23 | Números de economia de tokens honestos (frio vs | ➖ cobre-se com 26.7 | — | — | — |
| F39.24 + F39.25 | A compactação de contexto passa a dizer quanto conteúdo sobreviveu | ✅ | #171, #232 | `resumo_ruim_ganha_segunda_tentativa_literal`, `resumo_que_inventa_e_recusado_e_o_texto_fica_arquivado` | Opus 5.5 (GhostCLI) |
| F39.26 | A avaliação do RAG passa a medir também perda de informação na ida, não só acerto da resposta | ⬜ | — | — | — |
| F39.27 | Compressão agressiva opcional (modelo pequeno local) para contextos de RAG muito longos | ⬜ | — | — | — |
| F39.28 + F39.30 | Testes do gateway rodam sem GPU e em qualquer máquina / O `zylos doutor` mostra o estado real do backend local | 🟡 | #174 | 39.28 (modelo falso, 5 testes) no master; 39.30 sem registro no log | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.29 | Provedor local dorme ao encerrar e acorda ao voltar, liberando a memória da placa de vídeo sem fechar o progra | 🟡 | #174 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.31 | Nada criado pelo zylos é apagado por engano: marcador de "de quem é" com identificação original | ⬜ | — | — | — |
| F39.32 | Evidências e recibos viram verificáveis por hash por qualquer programa, sem acessar o banco | ✅ | #172 | — · aceite no PC 2026-12-18 (#438): teste `zylos_evidence_ledger`: hash canonico jcs1, cabecas e cadeia aprovados no livro | — |
| F39.33 | Ferramentas MCP podem ser liberadas só para leitura, reescritas ou negadas por regra, sem bloquear tudo | ✅ | #172 | — · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de politica MCP (so leitura, reescrita, negacao, ambiguidade recusada) passam. | — |
| F39.34 | Custo por execução aparece no livro de evidências e nas cotas mesmo com provedores novos, sem mudar código | 🟡 | #172 | — | — |
| F39.35 | Servidor de identidade falso para testes: mais confiança na identidade por tenant sem depender de serviço exte | ⬜ | — | — | — |
| F39.36 | README e documentação nunca divergem: novidade publicada num lugar aparece em todos | ⬜ | — | — | — |
| F39.37 | Retomada da sessão certa do agente externo | ✅ | #155 | `retomada::tests` (4 motores, mensagem e respondida, linha limpa, ids com injeção recusados); ligação ao canal espera o PR #91 · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de retomada (4 motores, ids invalidos, normalizacao) passam. | Opus 5.5 (GhostCLI) |
| F39.38 | Duas conversas não misturam a mesma sessão externa | ⬜ | — | — | — |
| F39.39 + F39.40 | O comando de configuração mostra de onde veio cada valor (conversa, canal, projeto, global) | 🟡 | #174 | 39.39 (`origem_escolha`) no master; 39.40 sem registro no log | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.41 | Respostas longas não estouram a janela: o resultado gigante vira resumo/memória, a conversa segue sem travar | ✅ | #228 | `retencao.rs` + casos de retenção em `tests/laco.rs` | Opus 5.5 (GhostCLI) |
| F39.42 | No Windows, o histórico sobrevive a queda abrupta do processo | ⬜ | — | — | — |
| F39.43 | Sessões muito longas abrem rápido e sem estourar RAM | ⬜ | — | — | — |
| F39.44 | Portão da busca no CI (fixtures, MRR doc, linha de base, limiares) | ✅ | #155 | `cargo test -p zylos-rag --test avaliacao` com `evals/rag/limiares.json` | Opus 5.5 (GhostCLI) |
| F39.45 + F39.46 | Números reais de tokens e custo em sessão completa, não estimativas / Alegações de desempenho da 2 | ⬜ | — | — | — |
| F39.47 | "Onde isso é definido e o que quebra se eu mudar" em uma chamada, sem depender de LSP ativo | ⬜ | — | — | — |
| F39.48 | Aprovações de alta consequência assinadas por passkey na própria máquina, sem depender do navegador do cockpit | 🟡 | #172 | — | — |
| F39.49 | Recibos, expirações e agenda sobrevivem a rollback de relógio: o sistema recusa/acknowledga em vez de confiar  | ✅ | #172 | — · aceite no PC 2026-12-18 (#438): teste `zylos_approval` (filtro `relogio`): relogio recuado nao ressuscita aprovacao vencida | — |
| F39.50 | Parar o gateway/daemon distingue parada limpa de interrupção e de prazo estourado | ⬜ | — | — | — |
| F39.51 | Ferramentas de manutenção do zylos nunca apagam dados sem recusa prévia, snapshot exato e restauração garantid | ⬜ | — | — | — |
| F39.52 | Fim de turno nunca prende o agente | ✅ | #155 | `zylos-ganchos` testes `fim_turno_*` (trava 30 s → volta em < 3 s; pausa espera 2 s de verdade) | Opus 5.5 (GhostCLI) |
| F39.53 | `zylos stop` e atualização do daemon nunca sinalizam PID de processo alheio | ✅ | #174 | PR merged no master · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de processo cobrem recusa de PID reservado ou inexistente, do proprio e de alheio ao sinalizar. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.54 | Primeiro uso sem setup: cliente inicia o daemon sozinho e, se falhar, mostra o erro real do log de startup | 🟡 | #174 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.55 | Desinstalar o zylos de um agente externo não apaga config do usuário | ⬜ | — | — | — |
| F39.56 | O histórico de decisões não pode ser truncado ou remendado sem detecção, mesmo após rotação | ✅ | #172 | — · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de cabecas gravadas e conferidas no gateway e de livro cortado no verificador passam. | — |
| F39.57 | Comandos com `$()`, aspas e wrappers deixam de ser classificados por regex enganável | ✅ | #172 | — · aceite no PC 2026-12-18 (#438): teste `banco_200`: banco_200 e disfarces aprovados | — |
| F39.58 + F39.59 | Recibos e respostas citam fatos por digest com fingerprint canônico, verificáveis de fora / Recibo prova qual  | 🟡 | #172 | — | — |
| F39.60 | Login no desktop/CLI não pode ser sequestrado por outro processo local | ⬜ | — | — | — |
| F39.61 | O agente lembra "por que" e de que tipo é cada memória: preferências e decisões voltam primeiro no contexto, e | ⬜ | — | — | — |
| F39.62 | Perguntas do tipo "o que era verdade naquela época" têm resposta | ⬜ | — | — | — |
| F39.63 | O agente conhece a estrutura do projeto de memória (quem chama o quê, o que depende de quê) sem precisar de fe | ⬜ | — | — | — |
| F39.64 | Buscas de memória trazem o que importa, e não só o texto mais parecido | ⬜ | — | — | — |
| F39.65 | Menos falha intermitente na instalação/local do RAG local (ONNX) | ⬜ | — | — | — |
| F39.66 | Os programas do zylos no computador não quebram em versões antigas do Linux | ⬜ | — | — | — |
| F39.67 | Testes que passam realmente rodaram | ⬜ | — | — | — |
| F39.68 | O zylos audita o que um agente externo fez (arquivos tocados, custo) sem depender só da palavra do agente | 🟡 | #172 | — | — |
| F39.69 | O usuário vê por que um gatilho (hook) do zylos não disparou: vencido, de outro sistema ou ausente, em vez de  | 🟡 | #174 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.70 | O contexto do zylos (memória, regras) entra na conversa do agente externo sem protocolo complicado | ⬜ | — | — | — |
| F39.71 | Trabalho de subagente deixa de aparecer na conta como se fosse do usuário | ⬜ | — | — | — |
| F39.72 + F39.75 | O bot cita o arquivo e a linha certos ao responder sobre código, porque o contexto vem do mapa do código e não | ✅ | #171 | — · aceite no PC 2026-12-18 (#438): gateway de teste (debug) + zylos-cli bot executar com bot de teste (NVIDIA qwen4-35b, nuvem), 18/12: Conversa real (NVIDIA qwen) no repositorio: citou definicao e as 3 chamadas com arquivo:linha certos; mapa e referencias deram a definicao, busca textual completou. | — |
| F39.73 | Respostas sobre código cabem no limite do turno: o contexto é empacotado com cortes marcados que o bot consegu | 🟡 | #171 | — | — |
| F39.74 | A busca de código prioriza o que é importante e o que mudou, não só o que parece parecido no texto | ⬜ | — | — | — |
| F39.76 | Abas do painel deixam de ser fachada: o que o servidor não tem não aparece para o usuário | ✅ | #163 | `toda_aba_tem_rota_no_gateway` | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.77 + F39.79 | Duplo clique ou queda de rede nunca cria duas execuções ou dois turnos repetidos / Quando a rede falha, o avis | 🟡 | #163 | `mesma_chave_de_operacao_nao_cria_duas_execucoes` (F39.77); F39.79 falta | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.78 | Reconectar o painel ou o celular não perde eventos do que está rodando | ✅ | #163 | `Entrada::registrar` com eventos essenciais além do teto | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.80 | Bugs da interface de linha de comando deixam de voltar em silêncio: qualquer falha reproduzida vira um teste c | 🟡 | #174 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.81 | Os testes da tela do sistema param de falhar por sorte: eles esperam a confirmação real do sistema em vez de e | 🟡 | #174 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.82 | Duas mudanças na mesma tela param de brigar no git antes de chegar ao teste automático | ⬜ | — | — | — |
| F39.83 | O modo sem tela (`zylos -p`) nasce testado: a saída em texto estruturado é conferida antes e depois do fim do  | ⬜ | — | — | — |
| F39.84 | Menos noites pagas perdidas: erros de coordenação são pegos num ensaio sem internet, antes da rodada de verdad | ⬜ | — | — | — |
| F39.85 | Subagentes e agentes de código com limite provado por testes, não só prometido: nada de escrita, terminal ou c | ✅ | #172 | — · aceite no PC 2026-12-18 (#438): teste `limites_subagente`: escrita, terminal e codigo negados em todos os modos | — |
| F39.86 | O ganho do coordenador deixa ser "achismo": é comparado com um agente único em 10 tarefas, com resultado no re | ⬜ | — | — | — |
| F39.87 | "O encerramento ajudou?" vira curva com pontos conferidos | ⬜ | — | — | — |
| F39.88 | Comandos disfarçados (caminho diferente, nome completo) deixam de escapar do portão de risco: a decisão é toma | ✅ | #172 | — · aceite no PC 2026-12-18 (#438): teste `zylos_risco_comando` (filtro `disfarces`): disfarces de comando decididos sobre o comando limpo | — |
| F39.89 | Disjuntor fail-closed no revisor (32.2) e no juiz (32.3) | ✅ | #155 | testes `circuito::tests` (tempo injetado: 3 falhas abrem, 30 s, prova, reabre) | Opus 5.5 (GhostCLI) |
| F39.90 | A lista de "o que funciona" passa a ser conferida pelo teste automático | ⬜ | — | — | — |
| F39.91 | Modelo que não vê imagem passa a "enxergar por texto" (legenda automática, opcional), em vez de receber `[imag | 🟡 | #174 | PR merged no master | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.92 | Sessão com muitas capturas de tela não estoura o limite de contexto nem o custo: imagens grandes são reduzidas | ✅ | #171 | — · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de orcamento_imagem (dimensoes, base64 invalido, ambiente) passam. | — |
| F39.93 + F39.96 | O bot passa a assistir vídeo local e descrever momentos com marca de tempo (precisa do ffmpeg instalado) / O c | 🟡 | #174 | `video.info` e quadros, 7 testes | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.94 | Uma skill não pode mais se conceder permissões escondidas no cabeçalho: é recusada com explicação | ⬜ | — | — | — |
| F39.95 | Para de gastar cota reenviando conteúdo que o provedor já recusou: há um diário de recusas consultado antes da | ⬜ | — | — | — |
| F39.97 | O usuário confia num servidor MCP novo depois de um laudo de inspeção, não no escuro | ⬜ | — | — | — |
| F39.98 + F39.99 + F39.101 | O usuário pede para clonar um site próprio e o zylos baixa os arquivos, gera o código base e abre o preview lo | 🟡 | #174 | `rastreador::clonar`, 7 testes | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.100 + F39.102 | O código gerado é ajustado sozinho até ficar visualmente igual ao original (compara imagens, até 3 tentativas) | 🟡 | #174 | 39.102 (`zylos-visual-qa`) no master; 39.100 sem registro no log | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.103 | Iterações de correção custam menos: só o clone é re-renderizado e assets do original vêm do cache | ⬜ | — | — | — |
| F39.104 | Uma execução "estranha" pode ser inspecionada sem abrir execução viva nem tocar o banco | ✅ | #174 | PR merged no master · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de listar e descrever do banco local de execucoes passam, cobrindo a inspecao sem execucao viva. | Passada única de 2026-12-08 contra o master (rascunho e conferência por modelos diferentes via GhostCLI) |
| F39.105 | Pré-visualização e rascunho nunca "sobrevivem" por acidente a um reinício | ⬜ | — | — | — |
| F39.106 | Tentar de novo o mesmo update não aplica duas vezes nem dá erro confuso | ✅ | #163 | `mesma_chave_de_operacao_nao_cria_duas_execucoes` | escrito e revisado por modelos diferentes via GhostCLI (conformidade + qualidade por tarefa) |
| F39.107 + F39.108 | Docs e skills do zylos nunca entram quebrados: o que falha verificação fica "aguardando" com o motivo visível | ⬜ | — | — | — |
| F39.109 | O zylos passa a ter portes Rust nativos (plugin wasm32-wasip2) das lógicas puras do Qwen-MM-Plugins — orçament | 🟡 | #161, #181, #190, #197, #198, #199, #200, #202, #203, #212, #213, #214 | Lotes 1 e 4 (shared, mhs) passam no portão 100%: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_shared` e `--test qwen_mm_mhs`; lotes 2 e 3 gravados, faltam passar | Opus 5.5 e Fable 5.2 (GhostCLI) |

### F40 — Papers de harness

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| F40.1 | Detecção de assinaturas de falha no laço (loops, erros consecutivos de ferramenta, args repetidos) | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F40.2 | Acesso estruturado do otimizador a trajetórias cruas (`getEvents` por fatia), não só pontuações | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F40.3 | Hooks pré-parada determinísticos sobre o mecanismo do 37.3 (bloquear `finish` com diff vazio; compilar+testar  | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F40.4 | Memória experiencial separada da de trabalho, com resumos head-tail de observações antigas e medição antes/dep | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F40.5 | Subagente verificador leve que revisa o patch antes da terminação do coordenador (F31) | 🟡 | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) |
| F40.6 | Log append-only tipado entre agentes (OBSERVED/FACT/FAIL/CLAIM) com busca estilo grep | 🟡 | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) |
| F40.7 | Atributo `risky: true` obrigatório em chamadas sensíveis + juiz por spawn (instância limpa julga) | 🟡 | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) |
| F40.8 | Handbook do próprio zylos (grafo de chamadas via rust-analyzer + visão leitura/escrita de estado) | 🟡 | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) |
| F40.9 | Skills versionadas como código com taxa de sucesso medida antes/depois da atualização | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F40.10 | Catálogo de memórias no prompt (IDs/títulos) com métrica de taxa de reuso | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F40.11 | Ablações do harness registradas no SOAR: remover componente por vez e medir por modelo | 🟡 | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) |
| F40.12 | Descrever os limites da sandbox ao agente + ferramenta de reportar fragilidade (tentativas viram auditoria) | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |
| F40.13 | Métrica de primeira classe de falsa conclusão de tarefa (alegou "feito" sem verificação) no cockpit | ✅ | #159 | testes do módulo no `zylos-agente` (ver log de 2026-12-05); falta uso real no PC | Opus 5.5 por tarefa + auditoria Fable 5.2 (GhostCLI) Aceite com modelo real em 2026-12-08/09 no PC (#210; correções no #211): passou. |

### F29 — Celular

Plano: [docs/f29-celular/PLANO.md](f29-celular/PLANO.md) · PRD, arquitetura, segurança, fluxo das telas, testes e decisões na mesma pasta. Escopo escolhido pelo Victor em 2026-12-01: tudo, com Kotlin só no plugin de acessibilidade.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 29.A1 | Pacote de documentos F29 com revisão de juiz ≠ autor | ✅ | #165 | `docs/f29-celular/` v1.2: PRD, ARQUITETURA, SEGURANCA, APP_FLOW, TESTES, PLANO, DECISOES | 3 rodadas de juiz pela GhostCLI ([REVISAO-A](f29-celular/REVISAO-A.md)): GLM-5.3 reprovou a v1.0 (20 achados, 3 críticos), GPT-6-Astra reprovou a v1.1 (5 novos, 1 crítico), GPT-6-Astra aprovou a v1.2. Rust: ok (só documentos) |
| 29.B1 | Pareamento guarda a identidade de quem gerou; token `zyl_cel_` | 🟡 | #165 | `relay_api.rs`: consumir o código cria aparelho **pendente** com número de conferência; `confirmar`/`recusar` no PC (admin); identidade de quem gerou o código (tenant, dono, papéis) herdada; token `zyl_cel_<id>_<segredo>` só como SHA-256; 30 dias sem uso vence; pendente vence em 2 min; banco antigo migra (aparelho antigo fica `legado`, sem acesso); lista/confirmar/revogar por tenant | 12 testes no `relay_api` (pendente não acessa, confirmar ativa e herda identidade, outro tenant não vê, vencimentos, token mal formado/trocado, migração). Mordida: aceitar pendente como ativo e revogar sem tenant derrubam 5. Rust: ok |
| 29.B2 | Limite de tentativas do pareamento | 🟡 | #165 | 10 códigos errados seguidos fecham o pareamento por 5 min (429 + `Retry-After`, tabela `relay_tentativas`, auditoria); acerto zera; pela porta do celular, só origem privada (RFC 1918, 100.64/10, link-local, ULA, loopback) e 5 pedidos/min por origem (`celular/acesso.rs`) | `pareamento_fecha_depois_de_10_erros_e_acerto_zera`, `pareamento_limite_por_ip`, `pareamento_origem_publica_recusada`, rota 429/403. Mordida: 4 testes caem. Rust: ok |
| 29.B3 | Certificado próprio e QR com endereços e fingerprint | 🟡 | #165 | `celular/tls.rs`: ECDSA por `rcgen`, guardado em `~/.zylos/celular` (chave 0600), corrompido gera outro, `trocar()`; TLS só 1.3 (`rustls`/ring); QR `zylos://parear?c=&e=&f=&n=` com IP da LAN, Tailscale ou `ZYLOS_CELULAR_ENDERECOS` | 4 testes (persiste entre reinícios, troca, corrompido, payload exato) + 1 no `relay_api`. Rodada real: impressão do log = SHA-256 do DER servido pelo `openssl s_client`. Rust: ok |
| 29.B4 | Porta do celular + `so_celular` + `/celular/parear` + `/celular/eu` | 🟡 | #165 | `build_roteadores`: mesmas rotas, `so_celular` por fora (Origin 403, lista de rotas 403, token de aparelho; pendente só vê `/celular/eu`; 401 com `erro: aparelho`); `celular/porta.rs` com TLS (hyper + tokio-rustls), `ZYLOS_CELULAR=1`, `ZYLOS_CELULAR_ENDERECO`; porta ocupada não derruba o gateway | `tests/celular.rs` no roteador completo: sem token 401, Origin 403, varredura de todas as rotas do gateway (só a lista passa), dois passos, origem pública/sem endereço 403, formulário 415, cliente Rust com impressão fixada (aceita a certa, recusa outra, texto puro não recebe HTTP). Rodada real do binário com `ZYLOS_CELULAR=1`: 401/403 certos, TLS 1.2 recusado. Mordida: sem Origin e sem lista, 2 testes caem. Rust: ok |
| 29.B5 | `exigir_auth` aceita o aparelho; autoria e aparelho na evidência | 🟡 | #165 | `exigir_auth` usa a identidade do aparelho nos dois modos; decisão exige `pode_aprovar` e a autoria do corpo vira o dono de quem pareou; auditoria grava `[aparelho dev-…]` e as ações de pareamento | Unitários nos 3 modos (local, segredo, multi-tenant) e leitor sem decisão; ponta a ponta aprovando um pedido real pelo celular e lendo a auditoria no PC. Mordida: 1 teste cai em cada caso. Rust: ok |
| 29.B6 | Desktop e cockpit: preferência Celular, QR, aparelhos online | 🟡 | #165 | Desktop: `celular` na config vira `ZYLOS_CELULAR=1`, comando `definir_celular`. Gateway: `GET relay/celular`, `POST relay/trocar-identidade`. Cockpit: seção Celular nas Preferências e painel pelo APP_FLOW §1 (motivo do Parear desabilitado, QR vencido, pendente com número e Confirmar/Recusar, estados, revogar com confirmação, trocar identidade). E2E Windows: cenário novo (chave, QR, cliente fixado pareia, PC confirma) | Unitários (desktop e cockpit), `trocar_identidade_invalida_aparelhos`, clippy WASM. **Falta:** o cenário do E2E rodar no Windows (CI) e "online" pelo canal (29.F1). Rust: ok |
| 29.C1 | Trait `Aparelho` com `AparelhoAdb` | ✅ | #165 | `mobile.rs`: trait `Aparelho` (primitivas `tela`, `tocar_em`, `digitar`, `tecla`, `deslizar`, `tamanho`, `abrir_app/url`, `parar/limpar_app`, `captura`; `esperar`, `esperar_sumir`, `ponto_de`, `deslizar_para` prontos), `Dispositivo` (= `AparelhoAdb`) implementa; `rodar_fluxo` recebe `&dyn Aparelho`; argumento `aparelho` (serial validado; `cel:` responde "29.F") · aceite no PC 2026-12-18 (#438): testes da worktree: Testes de mobile e da CLI ligados ao item passam; a unica falha do binario e de Python, alheia. | Testes atuais de `mobile.*` e de `zylos-cli mobile` passam sem mudança. Rust: ok |
| 29.C2 | `mobile.parear_wifi` e aparelhos por Wi-Fi | 🟡 | #165 | `adb pair` com código de 6 dígitos e `adb connect`, conferindo o texto (o `connect` sai 0 mesmo falhando); só `ip:porta` da rede local; `EscritaExterna` (sempre pede aprovação), código marcado sensível; `mobile.dispositivos` devolve `conexao` e `real` e avisa do Wi-Fi; `docs/mobile.md` | `wifi_pareia_e_celular_real_pede_aprovacao` (adb falso: pareia, código errado, IP público, par incompleto, connect que falha). **Falta:** o emulador com `adb tcpip` na CI. Rust: ok |
| 29.C3 | Aprovação por alvo (aparelho real pede) | ✅ | #165 | `Ferramenta::aprovacao_pelo_alvo` (padrão `None`) e `Registro::aprovacao_pelo_alvo`; o agente junta o motivo aos da governança no laço e no caminho da pergunta; `nunca = ["*"]` não dispensa, `mobile.*` explícito dispensa; ações `mobile.*` pedem em serial não `emulator-*`, em `cel:` e em aparelho desconhecido; `tela`/`captura` não pedem · aceite no PC 2026-12-18 (#438): testes da worktree: Testes do agente e das ferramentas para aprovacao por alvo passam; a falha do binario e de Python, alheia. | `aparelho_real_pede_aprovacao` (emulador roda, Wi-Fi pausa com motivo e roda depois do sim, `*` x `mobile.*`, junto com pergunta não roda) + teste nas ferramentas. Mordida: tirar a exigência do laço derruba o do agente; `aparelho_real` só `cel:` derruba o das ferramentas. Rust: ok |
| 29.D1 | 20 telas rotuladas e linha de base | 🟡 | #186 | `evals/mobile/telas/` (20 telas) e `cargo xtask telas-mobile`; só árvore: 14 de 20 | revisão por outro modelo via GhostCLI; falta execução real |
| 29.D2 | Localização árvore + OCR + coordenada (≥ 95%) | 🟡 | #186 | `localizar` com OCR (`ocrs` + `rten`): 20 de 20 (`evals/mobile/medidas.json`) | revisão por outro modelo via GhostCLI; falta execução real |
| 29.D3 | Verificação depois da ação e modo cuidadoso | 🟡 | #186 | `verificacao` e `esperar_ver`; `[mobile] modo = "cuidadoso"` | revisão por outro modelo via GhostCLI; falta execução real |
| 29.D4 | 10 tarefas no emulador + relatório + Artemis | 🟡 | #217 | `examples/src/tarefas_celular.rs` e executor `examples/tarefas_celular.rs`; ver log 2026-12-15 (PR #217) | aceite: as 10 tarefas no emulador do PC com o relatório gravado |
| 29.E1 | App Tauri v2 Android com proxy local e TLS fixado | ⬜ | — | — | — |
| 29.E2 | Pareamento no app, token no keystore | ⬜ | — | — | — |
| 29.E3 | Cockpit com layout de celular | ⬜ | — | — | — |
| 29.E4 | Notificação de aprovação + serviço em primeiro plano | ⬜ | — | — | — |
| 29.F1 | Canal WS de ações e `AparelhoRemoto` | ⬜ | — | — | — |
| 29.F2 | Plugin Kotlin de acessibilidade + ponte Rust | ⬜ | — | — | — |
| 29.F3 | Travas no celular: chave local, apps proibidos, Parar | ⬜ | — | — | — |
| 29.F4 | Fluxo YAML de exemplo pelo app | ⬜ | — | — | — |
| 29.G1 | E2E completo no emulador (aprovar pelo celular) | ⬜ | — | — | — |
| 29.G2 | APK no release | ⬜ | — | — | — |
| 29.G3 | iOS de simulador no CI | ⬜ | — | — | — |
| 29.G4 | Docs do usuário, runbook, POPs, handoff | ⬜ | — | — | — |
| 29.G5 | Auditoria isolada da fase | ⬜ | — | — | — |

**Aceite da fase F29:** os 12 itens da Definition of Done do [PRD](f29-celular/PRD.md#5-definition-of-done-fase), cada um com evidência da auditoria no log.

### F41 — Mods do zylos (o app mudado pelo próprio usuário, com segurança)

Aprovada pelo Victor em 2026-12-06 (15 itens). Plano: `docs/PLANO-100.md`, seção F41. Seção criada na passada única de 2026-12-08 (rascunho e conferência por modelos diferentes via GhostCLI).

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 41.1 | Pacote mod.toml com assinatura | ✅ | #177 | `cargo test -p zylos-mods`, 44 testes · aceite no PC 2026-12-18 (#438): teste `zylos_mods`: 53 testes de zylos-mods ok | aguardando auditoria |
| 41.2 | Caixa de areia wasm no gateway | ✅ | #177 | `tests/caixa.rs`, 16 testes · aceite no PC 2026-12-18 (#438): teste `caixa`: 16 testes da caixa wasm ok | aguardando auditoria |
| 41.3 | Ganchos wasm com eventos | ✅ | #177 | 23 testes de ganchos e 14 do agente · aceite no PC 2026-12-18 (#438): teste `ganchos`: 14 testes de ganchos do agente ok | aguardando auditoria |
| 41.4 | Modo seguro, recarregar e validar | ✅ | #177 | `tests/gerente.rs` (9) e 4 da CLI · aceite no PC 2026-12-18 (#438): teste `gerente`: 9 testes do gerente ok | aguardando auditoria |
| 41.5 | Telas declarativas no cockpit | 🟡 | #195 | — | — |
| 41.6 | Linha de status pelos mods | ✅ | #189 | `tests/acoes.rs` (`status_do_mod`) · aceite no PC 2026-12-18 (#438): teste `acoes`: status_do_mod ok | aguardando auditoria |
| 41.7 | Comandos sem modelo, na paleta | ✅ | #189 | `tests/acoes.rs` e teste manual na CLI · aceite no PC 2026-12-18 (#438): testes: roda_comando_com_e_sem_prefixo ok | aguardando auditoria |
| 41.8 | Ferramentas de mods com limites | ✅ | #189 | `tests/acoes.rs` (`lista_e_roda_ferramenta`) · aceite no PC 2026-12-18 (#438): testes: lista_e_roda_ferramenta ok | aguardando auditoria |
| 41.9 | Escopos do usuário e do projeto | 🟡 | #189 | mods do projeto vencem os do usuário | aguardando auditoria |
| 41.10 | Recursos nativos desligáveis | ✅ | #189 | `tests/acoes.rs` (`nativos_desligaveis`) · aceite no PC 2026-12-18 (#438): testes: nativos_desligaveis ok | aguardando auditoria |
| 41.11 | Criar mod pedindo no chat | 🟡 | #195 | — | — |
| 41.12 | Temas instaláveis | 🟡 | #195 | — | — |
| 41.13 | Estilos de resposta com custo | 🟡 | #195 | — | — |
| 41.14 | Catálogo de mods assinado | 🟡 | #195 | — | — |
| 41.15 | Mods sem tela na CLI e no Telegram | 🟡 | #195 | — | — |

### F42 — Jeito de trabalhar dos projetos do Claude no zylos

Aprovada pelo Victor em 2026-12-08 (17 itens). Plano: `docs/PLANO-100.md`, seção F42. Comparação: `docs/reverse-engineering/conversas-claude-2026-12-08.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 42.1 | Bloco comum de regras de trabalho usado pelo coordenador e por `pedido_da_conversa` | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.2 | Pedido vale inteiro, dúvida resolvida pela leitura mais provável, afirmação com evidência… | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.3 | Rótulo de origem em cada mensagem; nada de fora conta como aprovação | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.4 | Reações com emoji no chat dos projetos, com "recebi" automático retirado quando… | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.5 | Revisão por outro modelo depois de cada conversa de código | ✅ | #207 | ver log de 2026-12-08 (F42) · aceite no PC 2026-12-19 (#455): Conversa de codigo terminou, revisao por outro modelo abriu sozinha, parecer voltou ao chat da conversa e o coordenador acordou e agiu. | aceite no PC 2026-12-19 (#455) |
| 42.6 | Coordenador resume em uma frase o que cada conversa entregou | 🟡 | #207 | Parcial: o código posta só a primeira linha da revisão; falta o resumo de uma frase por conversa entregue (achado da conferência de 2026-12-09) | revisão por outro modelo via GhostCLI; falta completar o resumo por conversa e rodar com modelo real |
| 42.7 | Anexos na mensagem e biblioteca do projeto | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.8 | Corrigir a própria mensagem com linha final "Editado: ..." | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.9 | Prioridade nos recados entre conversas: agora, próxima, depois | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.10 | Levar uma conversa para outra máquina | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.11 | Subagente que herda o contexto em `agente.delegar` | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.12 | Disciplina de testes: repetir só o que falhou, perguntar na 5ª repetição,… | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.13 | Memória gravada pela conversa na hora e lembranças marcadas com a idade… | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.14 | Artefatos publicados pelo gateway, com comentários respondidos pela conversa | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.15 | Lista de conversas com filtro por estado e concluídas escondidas | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.16 | Horários no fuso da pessoa | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |
| 42.17 | Lições da construção para o próprio zylos | 🟡 | #207 | ver log de 2026-12-08 (F42) | revisão por outro modelo via GhostCLI; falta execução real |

### F43 — Pedidos vindos do GitHub e laço noturno de experimentos

Aprovada pelo Victor em 2026-12-09 (17 itens). Plano: `docs/PLANO-100.md`, seção F43 (#222). Análise: `docs/reverse-engineering/dsh-superagent-karpathy-loop-2026-12-09.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 43.1 | Pedidos vindos do GitHub: o gateway consulta issues e comentários do repositóri… | 🟡 | #280, #291 | ver log 2026-12-12 (PR #280), 2026-12-13 (PR #291) e 2026-12-14 (issue #296) | — |
| 43.2 | Lista de quem pode pedir, por lugar (repositório, chat do Telegram, mensagem di… | ✅ | #280 | ver log 2026-12-12 (PR #280) | — |
| 43.3 | Texto citado ou encaminhado não vale como pedido; imagem só se veio na própria… | ✅ | #280 | ver log 2026-12-12 (PR #280) | — |
| 43.4 | Credenciais isoladas para o agente: invólucro de `gh`/`git` preso ao repositóri… | 🟡 | #280 | ver log 2026-12-12 (PR #280) | — |
| 43.5 | Modo desligado / observar / automático para trabalho inferido (proativo), começ… | ✅ | #340 | `crates/zylos-prs/src/quem_pode.rs` (`ModoProativo`) e `apps/zylos-gateway/src/porta_github.rs`; testes `modo_proativo_*` e `inferido_em_observar_so_registra_e_em_automatico_gera` | — |
| 43.6 | Cada tarefa guarda a regra que a autorizou; quando a regra muda, a permissão é… | 🟡 | #344 | Em `apps/zylos-gateway/src/porta_github.rs` (`reconferir`) e `apps/zylos-gateway/src/coordenador.rs` (`quem_pediu_ainda_pode`): a tarefa guarda quem pediu e, ao retomar, a regra é conferida de novo; teste `retomar_reconfere_quem_pediu` | aceite: no PC, tirar a permissão de quem pediu e ver a tarefa parar ao retomar |
| 43.7 | Uma vaga de agente sempre livre para mensagem de pessoa (limite de paralelos +… | ✅ | #280 | ver log 2026-12-12 (PR #280) | — |
| 43.8 | Nota "confira o que já foi feito (git, PR) antes de repetir" injetada na retoma… | 🟡 | #340 | `crates/zylos-agente/src/duravel.rs` (`anotar_retomada`) em `Agente::recuperar`; teste `recuperar_poe_a_nota_de_retomada_depois_dos_resultados` | aceite: execução real que cai e retoma no PC com modelo real não repete o push |
| 43.9 | Prazo na triagem de pedidos: travou, volta para a fila até 2 vezes, depois apar… | 🟡 | #341 | `apps/zylos-gateway/src/coordenador.rs` (`Fila::depois_da_volta`); teste `triagem_que_falha_volta_duas_vezes_e_depois_nao_atendido` | aceite: coordenador real que trava no PC gera 2 novas voltas e depois "não atendido" |
| 43.10 | Motivo da parada por tarefa: espera resposta, espera revisão, bloqueada, falhou… | ✅ | #341 | `crates/zylos-empresa/src/projeto.rs` (`estagio`), `apps/zylos-gateway/src/projetos_api.rs`; testes `estagio_pela_primeira_regra` e `projeto_mostra_conversas_com_estado_e_cartoes` | — |
| 43.11 | Tela única "o que precisa de você": respostas pendentes, PRs para revisar, falh… | ✅ | #344 | Em `apps/zylos-cockpit/src/components/projetos_panel.rs` (`listas_do_precisa`) sobre `GET /projetos/:nome/precisa-de-mim`; teste `precisa_de_voce_em_tres_listas_com_a_conversa_da_fonte` | — |
| 43.12 | Avisos agrupados por assunto (o novo substitui o anterior não lido) e "PR abert… | 🟡 | #341 | `crates/zylos-empresa/src/projeto.rs` (`FilaAvisos::chegou`); teste `cinco_avisos_da_mesma_conversa_viram_um` | aceite: 5 eventos do mesmo PR no gerenciador de PRs (Telegram) geram 1 aviso |
| 43.13 | Detector de "sem saldo no modelo": o cartão mostra "esperando saldo desde HH:MM… | ✅ | #340 | `crates/zylos-pensar/src/espera.rs` (`sem_saldo`), `crates/zylos-agente/src/cerebro.rs`; teste `sem_saldo_vira_cartao_e_429_nao` e cockpit `cartao_de_sem_saldo_mostra_desde_quando` | — |
| 43.14 | Laço noturno de experimentos sobre código com nota medida (generaliza o laço da… | 🟡 | #302 | `zylos evolucao experimento` (`zylos-evolucao`, `tests/experimento.rs`); ver log 2026-12-15 (PR #302) | aceite: alvo real do zylos com ganho medido e `--pr` contra o GitHub |
| 43.15 | Arquivos que o laço pode mexer declarados (reaproveita 36.7) e comando de mediç… | 🟡 | #302 | medição selada em `zylos-evolucao` (`tests/experimento.rs`: recusa selado e fora da lista); ver log 2026-12-15 (PR #302) | aceite: alvo real do zylos com a medição selada |
| 43.16 | Regra de simplicidade no portão: ganho pesado contra linhas adicionadas; mesma… | 🟡 | #416 | Em `crates/zylos-evolucao/src/experimento/laco.rs` (`decidir`, `custo_por_linha_pct`): testes `decidir_pesa_linhas` e `linhas_a_mais_conta_por_bloco` | aceite: rodada real no PC com o alvo do 22.9 |
| 43.17 | Laço de fora que percebe quando o de dentro empacou (ideias repetidas, rodadas… | 🟡 | #416 | Em `crates/zylos-evolucao/src/experimento/laco.rs` (`empacou`, `Estrategista`, `max_trocas`, `paciencia`): teste `ideia_repetida_troca_estrategia_antes_da_paciencia` | aceite: rodada real no PC com o alvo do 22.9 |

### F44 — Contexto pesquisável, escrita de skills e portão anti-sorte

Aprovada pelo Victor em 2026-12-09 (12 itens). Plano: `docs/PLANO-100.md`, seção F44 (#223). Análise: `docs/reverse-engineering/context-mode-skills-guias-2026-12-09.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 44.1 | `contexto.buscar`: depósitos do CCR, textos podados (F39.18) e páginas lidas in… | 🟡 | #281 | contexto.buscar pronto e testado; rodada real: meta de −30% de tokens não atingida (ver log PR #281) | — |
| 44.2 | Trecho literal pela intenção: saída > 16 KB mostra também 1-3 blocos inteiros q… | ✅ | #281 | trechos pela intenção em codigo.executar/_wsl e arquivos.ler; testes trechos (7) (ver log PR #281) | — |
| 44.3 | Fatiamento por estrutura (amplia o 22.4): pedaços ≤ 4 KB, Markdown não cruza tí… | ✅ | #288 | ver log PR #288 | — |
| 44.4 | Resumo de forma para JSON e log grandes (modo do CCR, é como se faz o F39.22):… | ✅ | #288 | ver log PR #288 | — |
| 44.5 | Estado de 2 KB na compactação, sem modelo (detalha o C10): último pedido, erros… | 🟡 | #334 | `zylos-agente/src/estado_compacto.rs` (desligado por padrão, `ZYLOS_ESTADO_COMPACTO=1`); testes do bloco (mesmo histórico = mesmo bloco, 300 edições, ponteiro) | aceite: régua 57.7 no PC com a chave e "não relê arquivos editados em ≥ 8 de 10" |
| 44.6 | Lembrança empurrada: depois da compactação, cada pedido novo busca (44.1) no hi… | 🟡 | #334 | `zylos-agente/src/lembranca.rs` + `busca_contexto::notas` (desligado por padrão, `ZYLOS_LEMBRANCA=1`); teste do laço `estado_lembranca.rs` | aceite: régua 57.7 no PC e pergunta sobre erro de antes da compactação recebe a linha certa sem ferramenta |
| 44.7 | Economia por ferramenta e subagente: bytes produzidos, bytes enviados, diferenç… | ✅ | #281 | economia por ferramenta/subagente, rota /economia, `doutor --economia` (ver log PR #281) | — |
| 44.8 | Aposta perdida: se o modelo paginou uma saída compactada, a próxima leitura igu… | ✅ | #288 | ver log PR #288 | — |
| 44.9 | Lint de escrita de skills no `zylos-skills`: regras invioláveis no topo, autoco… | ✅ | #288 | ver log PR #288 | — |
| 44.10 | Formato fixo do conselho da 34.11: revisores com papéis fixos e citação exata,… | ✅ | #288 | ver log PR #288 | — |
| 44.11 | Resumo "o que precisa de mim" em três listas (formato do 31.6 e da tela 43.11):… | ✅ | #288 | ver log PR #288 | — |
| 44.12 | Portão anti-sorte nos laços de melhoria (F33, 34.18, F36, 43.14): fatia selada… | 🟡 | #288 | ver log PR #288 | — |

### F45 — Ideias do icm-architect: etapas com contrato e checagem que para o fluxo

Aprovada pelo Victor em 2026-12-09 (14 itens). Plano: `docs/PLANO-100.md`, seção F45 (#227). Análise: `docs/reverse-engineering/icm-architect-2026-12-09.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 45.1 | Contrato de etapa `CONTEXT.md` (entradas com caminho exato, processo, saídas, c… | 🟡 | #304 | Em `crates/zylos-agente/src/contrato.rs`: parser e montador do `CONTEXT.md` (13 testes) | aceite: execução com modelo real |
| 45.2 | "Não carregue isto": exclusões do contrato aplicadas pelo carregador, não só pe… | 🟡 | #304 | Em `crates/zylos-agente/src/ganchos.rs` (`nao_carregar`) e `crates/zylos-agente/tests/nao_carregar.rs`: arquivo excluído não roda nem entra nas mensagens; busca e listagem filtradas | aceite: rodada real de 2026-12-16 passou; falta a rodada de aceite no PC |
| 45.3 | Bloco "portão" em `zylos-fluxos`: a etapa grava `check.md` com primeira linha `… | 🟡 | #304 | Em `crates/zylos-fluxos/src/portao.rs` e `apps/zylos-gateway/src/orchestrate_api.rs`: bloco portão lê `check.md` na pasta do fluxo, recusa checagem velha | aceite: rodada real de 2026-12-16 passou; falta a rodada de aceite no PC |
| 45.4 | Saída de cada etapa gravada como arquivo editável em `output/`; a etapa seguint… | 🟡 | #304 | Em `apps/zylos-gateway/src/orchestrate_api.rs`: saída da etapa gravada, regravada só se ainda é a do zylos (sha256 em `.zylos/saidas.sha256`) | aceite: rodada real de 2026-12-16 passou; falta a rodada de aceite no PC |
| 45.5 | Verificador de links e entradas em markdown (`zylos-documentos/src/links.rs`),… | 🟡 | #391 | Em `crates/zylos-documentos/src/links.rs`: `zylos-cli documentos links` confere links, notas-esboço e entradas de `CONTEXT.md` | aceite: uso real em pasta de projeto |
| 45.6 | Verificador de citações literais contra a fonte guardada (palavra por palavra,… | 🟡 | #391 | Em `crates/zylos-agente/src/citacao_literal.rs`: marca `CitacaoNaoLiteral` no recibo (5 testes + recibos) | aceite: uso real numa execução com citação |
| 45.7 | Lista de termos proibidos (keep-out) conferida em toda saída e no CI | 🟡 | #391 | Em `crates/zylos-documentos/src/proibidos.rs`: `zylos-cli documentos proibidos` e passo no CI com `.github/proibidos.sha256` | aceite: conferir também a saída das etapas de agente no gateway |
| 45.8 | Teto de contexto por etapa declarado no contrato (~8 mil tokens); estouro regis… | 🟡 | #304 | Em `crates/zylos-agente/src/contrato.rs`: `teto_tokens` com `ao_estourar = avisar/bloquear` | aceite: execução com modelo real |
| 45.9 | `_index.md` por pasta gerado do frontmatter, nunca editado à mão (extensão do í… | 🟡 | #405 | Em `crates/zylos-documentos/src/indice_pasta.rs`: `zylos-cli documentos indice [--conferir]` (2 testes) | aceite: uso real em pasta de projeto |
| 45.10 | Impacto de mudança em documentos e processos (`consumes`/`produces`) e registro… | 🟡 | #405 | Em `crates/zylos-grafo-codigo/src/impacto_docs.rs`: `zylos-cli documentos impacto` (3 testes) | aceite: uso real em pasta de projeto |
| 45.11 | Reorganizar pastas com segurança: inventário, proposta aprovada, cópia, conferê… | 🟡 | #405 | Em `crates/zylos-documentos/src/reorganizar.rs`: `documentos reorganizar propor/aplicar --aprovado` (5 testes) | aceite: reorganizar uma pasta real |
| 45.12 | Teste do "agente frio": orientar-se e saber o status só lendo os arquivos (entr… | 🟡 | #405 | Em `crates/zylos-documentos/src/agente_frio.rs`: `documentos frio` (2 testes) | aceite: uso real em pasta de projeto |
| 45.13 | Uma casa por fato: aponta o mesmo fato copiado em dois documentos e sugere link | 🟡 | #405 | Em `crates/zylos-documentos/src/fatos.rs`: `documentos fatos` (2 testes) | aceite: uso real em pasta de projeto |
| 45.14 | Projeto começa com questionário fixo (voz, regras, o que é "pronto") respondido… | 🟡 | #405 | Em `crates/zylos-empresa/src/questionario.rs`: `Loja::questionario` e `excesso()` (2 testes) | aceite: ligar o questionário à criação de projeto (F31) |

### F46 — Ideias do harness em Rust do openworker

Aprovada pelo Victor em 2026-12-10 (10 itens). Plano: `docs/PLANO-100.md`, seção F46 (#233). Análise: `docs/reverse-engineering/openworker-harness-2026-12-09.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 46.1 | Erros de provedor sanitizados (`zylos-pensar/src/falhas.rs`): tipo próprio sem … | ✅ | #326 | `zylos-pensar/src/falhas.rs` (`trecho_seguro`, `id_pedido`); `falhas::testes_46_1` (6 testes) | — |
| 46.2 | Parada de emergência e concessão com prazo no controle do computador (`apps/zyl… | 🟡 | #326 | `apps/zylos-desktop/src-tauri/src/computador/` (`prazo_min`, `Maquina::modificador_apertado`); testes `liberacao_vence_no_prazo`, `modificador_da_pessoa_bloqueia_mouse_e_teclado` | aceite: Esc < 500 ms com agente travado e modificadores reais no Windows do PC |
| 46.3 | Reconexão de sessão por cursor com aviso de lacuna (`zylos-live-comm`) | ✅ | #388 | Em `crates/zylos-live-comm/src/event_bus.rs`: eventos numerados, diário, `EventBus::retomar` com `Lacuna`; `/events` e `/ws` com cursor | — |
| 46.4 | `apply_patch` em vários arquivos que desfaz tudo se falhar (`zylos-ferramentas/… | ✅ | #326 | `zylos-ferramentas/src/patch.rs`; `patch::testes` (13), inclusive `dez_trechos_falha_no_quinto_volta_tudo` | — |
| 46.5 | Escritor de rastro em thread própria com fila limitada e contador de descartes … | 🟡 | #388 | Em `crates/zylos-agente/src/rastro.rs`: `FilaOtlp` limitada que descarta e conta; `GET /api/v1/rastro/otlp/estado` | aceite: cartão dos descartes no cockpit |
| 46.6 | Desktop recupera a conversa depois de reiniciar (`apps/zylos-desktop/src-tauri/… | 🟡 | #388 | Em `apps/zylos-cockpit/src/components/resposta_pendente.rs`: marca de execução pendente religa a resposta ao reabrir a conversa | aceite: conferir no navegador |
| 46.7 | Identidade do host por digest na sessão longa (`zylos-agente/src/sessao_longa.r… | ✅ | #388 | Em `crates/zylos-agente/src/sessao_longa.rs`: `.zylos/sessao/host.json` com hashes de bot, rede e tenant; `sessao.iniciar` recusa host diferente | — |
| 46.8 | Entrega de código por git bundle verificado (`zylos-agente/src/worktree.rs`, in… | ✅ | #394 | Em `crates/zylos-agente/src/pacote_git.rs`: exportar e importar git bundle com SHA-256, marcador e `--ff-only` (4 testes) | — |
| 46.9 | Permissão de publicar só em prefixos de ramo, com prazo (`zylos-prs/src/git.rs`… | 🟡 | #394 | Em `crates/zylos-prs/src/concessao.rs`: concessão de publicação por prefixo de ramo, prazo e revogação | aceite: ligar `GitLocal.concessoes` a um chamador |
| 46.10 | Artefatos locais com SHA-256 e retomada (crate nova `zylos-artefatos`) | ✅ | #394 | Em `crates/zylos-artefatos/src/lib.rs`: `Gravador` com `.parcial`, manifesto, retomada e SHA-256 conferido | — |

### F47 — Ideias dos guias Altari: tarefa explicada vira skill, mapa do que automatizar e lote paralelo sem conflito

Aprovada pelo Victor em 2026-12-10 (4 itens; 47.5 a 47.11 acrescentados no mesmo dia, #237). Plano: `docs/PLANO-100.md`, seção F47 (#235, #237). Análise: `docs/reverse-engineering/altari-guias-2026-12-10.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 47.1 | Entrevista de tarefa vira skill: `zylos entrevistar` e ferramenta do coordenado… | 🟡 | #336, #385 | `crates/zylos-skills/src/entrevista.rs` (8 perguntas → 7 seções que passam no lint da 44.9), ferramenta `skills.da_entrevista` em `crates/zylos-ferramentas/src/skills.rs` (grava só rascunho; publicar pede aprovação) e `zylos entrevistar` em `apps/zylos-cli/src/entrevistar.rs`; testes `cargo test -p zylos-skills --lib entrevista`, `cargo test -p zylos-ferramentas --lib entrevista_vira_so_rascunho`. Coordenador conduz a entrevista (bloco no pedido em `crates/zylos-empresa/src/projeto.rs`, teste `cargo test -p zylos-empresa --lib coordenador`). aceite: rodar uma entrevista de verdade no chat com modelo real e publicar a skill | — |
| 47.2 | Mapa do que automatizar: rubrica de 4 perguntas (repete? tem regra? é digital? … | 🟡 | #342, #382 | `crates/zylos-skills/src/automatizar.rs` (rubrica 0-2 ×4, ganho = nota/8 × minutos, erro caro nunca no topo sem aviso, próxima skill via `zylos entrevistar`) + `zylos automatizar perguntas\|mapa`; testes `cargo test -p zylos-skills --lib automatizar`, `cargo test -p zylos-cli --bin zylos-cli automatizar`. tela: `apps/zylos-cockpit/src/components/meu_mes.rs` (O que automatizar, em Análises) + `POST /api/v1/automatizar/mapa`, teste `cargo test -p zylos-gateway --test projetos_api meu_mes`. aceite: mapa de 10 tarefas reais do Victor; falta minutos tirados do rastro (44.7) | — |
| 47.3 | Divisor de lote sem conflito: antes de rodar N tarefas em paralelo (projeto F31… | 🟡 | #345, #385 | `crates/zylos-grafo-codigo/src/lote.rs` (previsão por arquivos/símbolos citados + raio de impacto, ondas por pacote) + `zylos lote dividir`; testes `cargo test -p zylos-grafo-codigo --lib lote`; medido em 10 PRs antigos: 0 pares em paralelo com arquivo em comum no modo por pacote (4 no modo por arquivo). ligado ao coordenador: ferramenta `projeto.dividir_lote` em `apps/zylos-gateway/src/coordenador.rs`, teste `cargo test -p zylos-gateway --lib dividir_lote`. aceite: rodar um lote real dividido pelo coordenador | — |
| 47.4 | Carta de despedida do modelo: ao trocar o modelo padrão de um projeto (ou quand… | 🟡 | #339, #384 | `crates/zylos-skills/src/despedida.rs` (pedido e leitura validada da carta, 10-16 skills, linha final única) + ferramenta `skills.carta_de_despedida` (só rascunhos e índice por ganho) + `/despedida` em `apps/zylos-gateway/src/atalhos_pr.rs`; testes `cargo test -p zylos-skills --lib despedida`, `cargo test -p zylos-ferramentas --lib skills`. disparo na troca: `PUT /api/v1/provedores/padrao` devolve `despedida` e Preferências oferece pedir a carta ao modelo antigo (`apps/zylos-gateway/src/bots_api.rs`, `apps/zylos-cockpit/src/components/configuracao.rs`), testes `cargo test -p zylos-gateway --test bots_api modelo_padrao_global`, `cargo test -p zylos-cockpit --lib configuracao`. aceite: trocar o modelo padrão real no PC e publicar 1 skill aprovada da carta | — |
| 47.5 | Ler mais formatos em Rust no `zylos-rag/src/formatos.rs`: XLSX e CSV (calamine)… | 🟡 | #336 | `crates/zylos-rag/src/formatos.rs`: CSV/TSV (aspas, `;` ou `,`), XLSX e PPTX lidos do ZIP/XML sem dependência nova (abas, strings compartilhadas, colunas puladas; slides na ordem), PDF sem texto vai ao OCR (`pdftoppm` + `tesseract`) e sai marcado `[texto via OCR]`; testes `cargo test -p zylos-rag --lib --no-default-features formatos` (OCR com programas de mentira). aceite: indexar uma planilha, uma apresentação e um PDF escaneado reais no PC com tesseract instalado | — |
| 47.6 | MCP: usar as skills que um servidor MCP oferece (`servidor:skill`, com cache) e… | 🟡 | #343 | `crates/zylos-ferramentas/src/mcp_skills.rs` + `mcp.skills` em `crates/zylos-ferramentas/src/mcp.rs` (SEP-2640: catálogo `servidor:nome` em cache por cliente, `SKILL.md` conferido por sha256 e tamanho, `dynamic` recusada) e `{"$arquivo"}`/`{"$ref"}` no `mcp.chamar` (conteúdo só no envio, cópia em `.zylos/refs/<hex>`); testes `cargo test -p zylos-ferramentas --lib mcp`. aceite: servidor MCP real com skills e arquivo de 100 MB no PC | — |
| 47.7 | "Meu mês" no cockpit e `zylos resumo --meses N` (1, 3, 6, 12): dia e hora de pi… | 🟡 | #339, #382 | `apps/zylos-gateway/src/meu_mes.rs` (`GET /api/v1/resumo?meses=N`: pico, temas, custo por bot, 2 sugestões, só o que a identidade vê) + `zylos resumo --meses N` (`apps/zylos-cli/src/resumo.rs`); testes `cargo test -p zylos-gateway --lib meu_mes`, `cargo test -p zylos-cli --bin zylos-cli resumo`. painel: `apps/zylos-cockpit/src/components/meu_mes.rs` (Meu mês, em Análises), teste `cargo test -p zylos-cockpit --lib meu_mes`. aceite: conferir o resumo de 1 mês real no PC contra a lista de execuções | — |
| 47.8 | Perguntar aos dados: ferramenta `dados.perguntar` sobre SQLite, Postgres e CSV … | 🟡 | #342, #398 | `crates/zylos-ferramentas/src/dados.rs` (`dados.perguntar` em SQLite/CSV/TSV e Postgres só leitura pelo argumento `banco`, endereço em variável de ambiente, sessão só leitura, funções que escapam barradas, um comando SELECT/WITH, `readonly()`, banco só leitura + `query_only`, 20 s de limite, painel HTML sem script com gráfico SVG); testes `cargo test -p zylos-ferramentas --lib dados`. aceite: pergunta real com modelo real sobre uma planilha exportada e painel publicado como artefato; Postgres real do Victor com usuário só leitura | — |
| 47.9 | Artefato instalável como app: janela própria pelo Tauri, ícone, notificações, p… | 🟡 | #347 | `apps/zylos-desktop/src-tauri/src/apps_artefato.rs` (lista de apps, janela `app-<id>`, permissão de notificação por app) + moldura isolada `apps/zylos-cockpit/src/components/app_artefato.rs` + botão Instalar como app; testes `cargo test -p zylos-desktop-app --lib apps_artefato`, `cargo test -p zylos-cockpit --lib app_artefato`. aceite: instalar, abrir e permitir notificação no desktop Windows | — |
| 47.10 | Comandos curtos `/enviar` (PR até o merge, com prazo de vigia configurável, pad… | 🟡 | #336 | `apps/zylos-gateway/src/atalhos_pr.rs` (`/enviar [dias]`, `/vigiar N [dias]` viram roteiros que chamam `zylos prs enviar\|vigiar --dias`; `/conselheiro <modelo>` troca o conselheiro só na execução, outro tenant só com modelo liberado), vigia com prazo em `crates/zylos-prs/src/estado.rs` (`podar_vigias` tira o vigia e o sim do /enviar no fim do prazo), paleta em `apps/zylos-cockpit/src/components/comandos_contexto.rs`; testes `cargo test -p zylos-gateway --lib atalhos_pr`, `cargo test -p zylos-prs --lib estado`. aceite: /enviar de verdade num PR de teste até o merge pela fila | — |
| 47.11 | Planilha própria completa (crate novo `zylos-planilha`, motor IronCalc em Rust,… | ✅ | #351, #378, #398 | parte 1: `crates/zylos-planilha` (IronCalc: abas, fórmulas, xlsx, CSV, versões e desfazer) + ferramentas `crates/zylos-ferramentas/src/planilha.rs`; parte 2: gráficos `crates/zylos-planilha/src/grafico.rs` + planilha.grafico, rotas `apps/zylos-gateway/src/planilhas_api.rs`, tela `apps/zylos-cockpit/src/components/planilha_grade.rs` (rolagem virtual, barra de fórmula, colar do Excel, gráfico); #398: congelar painéis (vai no .xlsx) e filtro "contém" na grade; testes `cargo test -p zylos-planilha`, `cargo test -p zylos-ferramentas --lib planilha`, `cargo test -p zylos-gateway --test projetos_api planilha`, `cargo test -p zylos-cockpit --lib planilha_grade`. aceite: cockpit real com .xlsx do Excel e 100 mil linhas, conferindo congelar e filtro na tela · aceite no PC 2026-12-19 (#455): zylos-planilha (6 + doc) e ferramentas planilha (2) verdes: formulas entre abas, xlsx/csv ida e volta, desfazer, limites. | aceite no PC 2026-12-19 (#455) |

### F48 — Ideias do CodeRabbit para a revisão de PRs do zylos

Aprovada pelo Victor em 2026-12-10 (6 itens). Plano: `docs/PLANO-100.md`, seção F48 (#236). Análise: `docs/reverse-engineering/coderabbit-2026-12-10.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 48.1 | Instruções de revisão por pasta (glob → texto) num arquivo do repositório, mais… | ✅ | #300 | ver log 2026-12-15 (PR #300) | — |
| 48.2 | Aprendizados de revisão: quando a pessoa rejeita ou corrige um achado, guardar … | ✅ | #300 | ver log 2026-12-15 (PR #300) | — |
| 48.3 | Portão de gravidade na CLI: revisão local com saída NDJSON para agentes e `--po… | ✅ | #300 | ver log 2026-12-15 (PR #300) | — |
| 48.4 | Regras de sintaxe (estilo ast-grep, em Rust) guardadas no repositório e rodadas… | ✅ | #300 | ver log 2026-12-15 (PR #300) | — |
| 48.5 | Triagem: lista dos PRs abertos ordenada pelo que cada um precisa (CI vermelho, … | ✅ | #300 | ver log 2026-12-15 (PR #300) · aceite no PC 2026-12-18 (#438): teste `zylos_prs` (filtro `triagem`): triagem ordena e resume em teste | — |
| 48.6 | Verificar a jornada do PR: subir o app do PR numa sandbox (32.5) e repetir os p… | 🟡 | #417 | Em `crates/zylos-prs/src/jornada.rs`: `zylos prs jornada <n>` repete os passos do PR na sandbox e grava a prova | aceite: jornada de um PR real |

### F49 — Sala de reunião própria do zylos, no lugar do Google Meet

Aprovada pelo Victor em 2026-12-10 (18 itens). Plano: `docs/PLANO-100.md`, seção F49 (#238). Análise: `docs/reverse-engineering/crossdesk-sala-reuniao-2026-12-10.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 49.1 | Liberar câmera e microfone só na rota da sala (`apps/zylos-gateway/src/security_headers.rs`, `crates/zylos-live-comm/src/security.rs`) | ✅ | #338 | `zylos_live_comm::security::permissoes_para`; testes `permissoes_so_na_sala` e `sala_libera_camera_so_na_rota_da_sala`; rodada no Chromium: `/sala/<id>` recebe `camera=(self)` e a câmera abre, `/` continua `camera=()` | — |
| 49.2 | Agenda com fuso horário (`zylos-fluxos` agenda e gatilhos deixam `NaiveDateTime`) | ✅ | #338 | `fuso` no arquivo e por gatilho em `crates/zylos-fluxos/src/gatilhos.rs`; testes `fuso_de_brasilia_dispara_as_14_com_servidor_em_utc` e `fuso_invalido_e_recusado` | — |
| 49.3 | Convites fortes (≥ 128 bits, uso único ou limitado, validade, limite de tentativas) e DTLS-SRTP obrigatório | ✅ | #338 | `crates/zylos-live-comm/src/sala.rs` (256 bits, só sha256, bloqueio 5/10 min, `exigir_dtls_srtp`), usado pela sinalização da 49.4; testes `sala::` e `sala_ws` (convite reutilizado recusado pelo WebSocket) | — |
| 49.4 | Sinalização no gateway, página da sala no navegador, sala de espera e aprovação do dono | ✅ | #338 | `crates/zylos-live-comm/src/salas.rs`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala.rs`; testes `salas::` e `tests/sala_ws.rs` (WebSocket real); rodada no Chromium com 2 pessoas: na espera nenhum vídeo chega, depois de aprovado o vídeo chega nos dois lados | — |
| 49.5 | Consentimento para gravar, com registro de quem aceitou (`crates/zylos-live-comm/src/salas.rs`, `apps/zylos-cockpit/src/components/sala.rs`) | ✅ | #338 | Só o dono pede; cada pessoa na chamada aceita ou recusa; uma recusa barra e diz quem; quem entra depois pausa e precisa aceitar; se quem pediu sai, para; `Salas::pode_gravar` e `Salas::consentimentos` (nome, resposta, hora); testes `salas::` e `components::sala::`; rodada no Chromium com dono e cliente: pedido, recusa, novo pedido, aceite. A gravação em si é a 49.14 | — |
| 49.6 | Sala em grupo com SFU `str0m` embutido (`apps/zylos-gateway/src/sala_sfu.rs`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala.rs`) | 🟡 | #338 | Com `ZYLOS_SFU_PORTA` cada pessoa abre uma conexão só com o gateway, que repassa áudio e vídeo dentro da sala (máx. 16 por sala); renegocia quando alguém entra ou sai; sem a variável, segue a malha P2P; o TURN deixa chegar na porta do SFU; testes `sala_sfu::` e `sala_turn::`; rodada no Chromium com 3 pessoas (1 conexão cada, 2 vídeos chegando em cada uma, também só pela retransmissão). aceite: 2 navegadores + 1 agente por 30 min sem cair, com tela compartilhada | — |
| 49.7 | Agente participante que ouve e transcreve ao vivo, com quem falou (`apps/zylos-gateway/src/sala_escuta.rs`, `apps/zylos-gateway/src/sala_sfu.rs`, `apps/zylos-gateway/src/sala_api.rs`) | 🟡 | #338 | O SFU entrega o áudio Opus de cada pessoa; decodificador Opus em Rust puro (16 kHz), falas cortadas por energia (fim após 700 ms de silêncio, máx. 15 s); transcritor no formato OpenAI por `ZYLOS_TRANSCRICAO_URL`/`_MODELO`/`_IDIOMA`/`_CHAVE`; só o dono liga e desliga o agente (decisão do Victor, à parte do aceite para gravar), todos na chamada veem quando ele está ouvindo e ele para se o dono sai; o áudio só vai ao provedor com o agente ligado; a fala aparece na tela da sala com o nome de quem falou; testes `sala_escuta::`; rodada no Chromium com áudio de arquivo e transcritor falso local: só o dono tem o botão, o cliente vê o aviso, falas na tela com os nomes certos, nada depois de desligar. aceite: provedor real em português com erro de palavras ≤ 15% e fala na tela em ≤ 2 s | — |
| 49.8 | Ata e tarefas automáticas no fim (`crates/zylos-live-comm/src/ata.rs`, `apps/zylos-gateway/src/sala_ata.rs`, `apps/zylos-gateway/src/sala_api.rs`) | 🟡 | #338 | O gateway guarda as falas transcritas da sala; o dono pede a ata e o modelo do bot `ZYLOS_SALA_ATA_BOT` escreve resumo, decisões e tarefas; a resposta só vale em JSON no formato pedido, listas e textos cortados, responsável só entre quem estava ou falou; uma ata por vez; vai a todos na chamada, fica em `<casa do zylos>/salas/<sala>/ata-*.md` e `.json` e em `GET /api/v1/salas/:id/ata`; testes `ata::` e `sala_ata::`; rodada no Chromium com transcritor e modelo falsos locais: ata na tela do cliente, responsável inventado descartado. aceite: modelo real com reunião real (ata em ≤ 2 min) e tarefas criadas no projeto com responsável (falta ligar a sala a um projeto, 49.9) | — |
| 49.9 | Agenda de reuniões completa (`crates/zylos-live-comm/src/reunioes.rs`, `apps/zylos-gateway/src/sala_agenda.rs`) | 🟡 | #338 | `POST /api/v1/salas/agenda` marca com hora local e fuso IANA (hora inexistente na troca de horário recusada), pauta, convidados (um link cada, só o sha256 guardado), bots, projeto e lembretes; a sala existe desde a marcação e não some ao esvaziar até o fim; agenda em `<casa do zylos>/salas/agenda.json`, salas refeitas na subida; relógio de 20 s: lembrete vai ao Telegram da instalação e a quem está na sala, bots acordados 5 min antes com a pauta como dado, sala fecha no fim; ata vai ao chat do projeto ligado como conteúdo de fora; `GET` lista e `DELETE` desmarca; testes `reunioes::`, `salas::` e `sala_agenda::`; rodada com gateway real e Chromium: lembrete na tela da sala em 27 s, bot acordado com a pauta no modelo falso, depois de reiniciar o gateway a convidada cai na espera e o dono a vê. revisão DeepSeek via GhostCLI: 4 correções (agenda estragada guardada ao lado, repetidos fora do limite, desmarcada não ocupa vaga), 9 achados conferidos no código e descartados. aceite: reunião real das 14:00 com sala pronta e agentes acordados 5 min antes | — |
| 49.10 | Servidor TURN em Rust embutido com credenciais de vida curta (`apps/zylos-gateway/src/sala_turn.rs`, `apps/zylos-gateway/src/sala_turn/tcp.rs`, `apps/zylos-gateway/src/sala_turn/cota.rs`) | 🟡 | #338 | STUN/TURN por UDP e TCP (crate `turn` do webrtc-rs) e por TLS na 443 com certificado; credencial própria de cada pessoa aprovada (8 h, HMAC); no máximo 32 portas de retransmissão por pessoa; nunca retransmite para rede interna; testes `sala_turn::`; rodada no Chromium com `iceTransportPolicy=relay` só por UDP, só por TCP e só por TLS: o vídeo chega nos dois lados nos três casos. aceite: entrar de uma rede corporativa real pela retransmissão | — |
| 49.11 | Agente participante: chamado pelo nome responde por voz e vê a tela mostrada a ele (`crates/zylos-live-comm/src/agente_sala.rs`, `apps/zylos-gateway/src/sala_voz.rs`, `apps/zylos-gateway/src/sala_tela.rs`, `apps/zylos-cockpit/src/components/sala.rs`) | 🟡 | #338 | Em `crates/zylos-live-comm/src/agente_sala.rs`, `apps/zylos-gateway/src/sala_voz.rs` e `sala_tela.rs`: com a escuta ligada pelo dono, quem diz "Zylos, ..." (nome em `ZYLOS_SALA_AGENTE_NOME`) recebe a resposta do bot (`ZYLOS_SALA_AGENTE_BOT`) em texto e voz (TTS no formato OpenAI, `ZYLOS_FALA_URL`); o dono pode mostrar a tela ao agente (foto JPEG em pedaços pelo WebSocket, vale 10 min, todos veem o aviso). Testado no navegador com modelo, transcritor e voz falsos (resposta em 18-32 ms no servidor, a imagem chega ao modelo). aceite: resposta falada em até 3 s com modelo e TTS reais, e descrição correta de uma tela real, no PC | — |
| 49.12 | Estimativa de custo por hora de reunião (`crates/zylos-contrato/src/lib.rs` `sala_custo`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala.rs`) | ✅ | #338 | Conta igual no gateway e no cockpit: banda que sai do servidor no SFU (n×(n−1)×1,24 Mbit/s; P2P não paga), transcrição por minuto mais GPU por hora, gravação guardada por GB por mês e ata; preços por `ZYLOS_SALA_PRECO_BANDA_GB`, `_TRANSCRICAO_MIN`, `_GPU_HORA`, `_ARMAZENAMENTO_GB_MES`, `_ATA` (valor ruim fica no padrão); só o dono recebe os preços e vê duas linhas: custo agora e com gravação e agente ligados; testes `sala_custo`, `precos_vem_do_ambiente`, `estimativa_mostra_agora`; rodada no Chromium com SFU: sozinho US$ 0,00, com o cliente banda US$ 0,13/h (preço 0,12/GB), agente ligado US$ 0,50/h, cliente não vê | — |
| 49.13 | Prazo de guarda LGPD (`apps/zylos-gateway/src/sala_guarda.rs`) | 🟡 | #338 | Por padrão nada é apagado (Victor, 2026-12-16: atas e gravações ficam para sempre); só com `ZYLOS_SALA_GUARDA_DIAS` (1 a 3650) definido, a cada 6 h (1ª 1 min depois da subida) apaga de `<casa do zylos>/salas/<sala>/` o arquivo mais velho que o prazo; só pastas com id hexadecimal, sem seguir link, nunca a agenda; pasta vazia sai; cada exclusão vai à auditoria (`sala.guarda.apagar`, tenant da sala lido de `sala.json`, gravado junto com a ata) e a ata some da memória; sem auditoria não apaga; testes `sala_guarda::` (inclui registro lido do banco da auditoria); revisão DeepSeek via GhostCLI: 2 correções, 2 descartados. aceite: com o prazo ligado, gravação real (49.14) vencida apagada e vista em `GET /api/v1/auditoria` (a 49.14 deve gravar nessa mesma pasta); sem o prazo, nada some | — |
| 49.14 | Gravação com uma trilha por pessoa, sincronizada (`apps/zylos-gateway/src/sala_gravacao.rs`, `apps/zylos-gateway/src/sala_sfu.rs`, `apps/zylos-gateway/src/sala_api.rs`) | 🟡 | #338 | Em `apps/zylos-gateway/src/sala_gravacao.rs`: grava só com o aceite de todos (F49.5) e no modo SFU: áudio de cada pessoa em Ogg Opus e vídeo em IVF (VP8/VP9; H.264 em Annex B), começando num quadro chave; o manifesto `gravacao-<data>.json` diz quando cada trilha começou (ms) para tocar alinhadas. Fica na pasta da sala, para sempre por padrão (F49.13); teto `ZYLOS_SALA_GRAVACAO_MAX_MB` (4096). Testado no navegador: 2 pessoas, 4 trilhas que o ffmpeg abre sem erro (vídeo 640x480). aceite: reunião real de 30 min no PC com as trilhas tocando alinhadas | — |
| 49.15 | Controle remoto durante a chamada, com aprovação e prazo (`crates/zylos-live-comm/src/controle.rs`, `apps/zylos-gateway/src/sala_controle.rs`, `apps/zylos-cockpit/src/components/sala.rs`) | 🟡 | #338 | Em `crates/zylos-live-comm/src/controle.rs` e `apps/zylos-gateway/src/sala_controle.rs`: desligado por padrão (`ZYLOS_SALA_CONTROLE=1` e gateway com `--features input-injection`). Quem está na chamada pede; só o dono concede, por 5 min (máx. 30); clique no vídeo do dono vira clique na tela dele e o teclado vai junto; mexer no mouse devolve o controle na hora; cada ação tem id único (repetida é recusada); uma concessão por máquina; teclas soltas no fim; mesmas listas de botões, teclas e atalhos bloqueados da entrada remota. Testado no navegador com tela virtual (Xvfb) e mouse de verdade: clique no centro do vídeo levou o mouse ao centro da tela, mexer no mouse devolveu o controle, recusa chegou. aceite: controle real no PC do Victor (Windows) por 5 min, com expiração e devolução pelo mouse | — |
| 49.16 | Sala pelo celular: navegador do Android e do iPhone (`apps/zylos-cockpit/src/components/sala.rs`) | 🟡 | #338 | Em `apps/zylos-cockpit/src/components/sala.rs`, pelo navegador: aviso para manter a tela ligada só no celular (`eh_celular`), pedido de tela sempre acesa (Screen Wake Lock) ao entrar na chamada, refeito quando a página volta a aparecer e solto quando a conexão termina; vídeos que cabem numa tela estreita. Testado no Chromium imitando Pixel 7 e iPhone 14: aviso só no celular, vídeo nos dois lados, trava pedida e solta quando a conexão caiu. Falta o app Android (depende do app Android do zylos, F29 etapa E). aceite: reunião real com um celular Android (Chrome) e um iPhone (Safari) por 10 min sem a tela apagar | — |
| 49.17 | App próprio para iPhone com áudio em segundo plano | ⬜ | — | — | — |
| 49.18 | Sala cifrada de ponta a ponta: o servidor repassa sem conseguir ver nem ouvir (`crates/zylos-sala-cripto/src/sframe.rs`, `crates/zylos-sala-cripto/src/grupo.rs`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala_cifra.rs`) | 🟡 | #338 | Cifra por quadro SFrame (RFC 9605, AES-128-GCM, janela contra repetição de 128; conferida com a implementação de referência e os vetores de cabeçalho da RFC) e grupo de chaves MLS (openmls 0.9 com o provedor libcrux, X25519/Ed25519, assinatura Ed25519 própria sem P-256): o dono cria o grupo, adiciona quem aprova e remove quem sai (nova chave a cada entrada e saída); o gateway só repassa as mensagens do grupo sem abrir; sala criada com `{"cifrada":true}` recusa gravar, transcrever, agente e ata; o navegador cifra cada quadro antes de enviar (Chromium, `createEncodedStreams`) e descarta o que não tem chave (nada sai em claro); código de segurança de 12 dígitos e número de pessoas no grupo na tela para comparar em voz alta. Testes `zylos-sala-cripto` (12), `sala_ws` `sala_cifrada_repassa_grupo_e_recusa_gravar`, `components::sala_cifra::`; rodada no Chromium com 3 pessoas, com SFU e direto: mesmo código nos 3, vídeo chega cifrado nos dois sentidos, código muda quando alguém sai e quem ficou segue recebendo. Limites: só Chromium (Safari/Firefox precisam de `RTCRtpScriptTransform`), se o dono sai ninguém mais entra no grupo, quem está no grupo pode forjar quadro de outro (limite da RFC 9605 §9), ainda sem caixa na tela para criar a sala cifrada. aceite: revisão de criptografia por outro modelo forte confirmando que o servidor nunca recebe chave, e reunião real com 3 pessoas comparando o código em voz alta | — |

### F50 — Ideias do elephant-goldfish-model: revisão com gravidade, sintetizador e laço com parada

Aprovada pelo Victor em 2026-12-10 (12 itens). Plano: `docs/PLANO-100.md`, seção F50 (#239). Análise: `docs/reverse-engineering/elephant-goldfish-model-2026-12-10.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 50.1 | Gravidade em cada achado (Bloqueador/Maior/Detalhe) no veredito de `zylos-prs/s… | ✅ | #287 | ver log PR #287 · aceite no PC 2026-12-18 (#438): teste `zylos_prs` (filtro `achados`): gravidade e bloqueador sem prova testados | — |
| 50.2 | Sintetizador: junta achados de vários revisores, tira repetidos, padroniza `cam… | ✅ | #287 | ver log PR #287 · aceite no PC 2026-12-18 (#438): testes: sintetizador testado no mesmo binario | — |
| 50.3 | Triagem do autor por achado: consertar / contestar / escalar / recusar; gravida… | 🟡 | #333, #337 | `zylos_prs::triagem_autor`, `zylos prs triar`; testes `contestacao_aceita_libera_e_vira_licao`, `contestacao_perdida_continua_aberto_e_pergunta` | aceite: uso real na fila do PC |
| 50.4 | Laço de revisão com parada: 2 rodadas limpas seguidas (sem Bloqueador/Maior pen… | 🟡 | #333, #337 | `zylos_prs::laco::Laco::registrar` ligado em `revisao::revisar`; testes `cinco_rodadas_com_o_mesmo_achado_perguntam_na_quinta`, `rodada_pulada_nao_conta_no_laco` | aceite: uso real na fila do PC |
| 50.5 | Lentes de revisão com instruções próprias (zoom out, compreensão com paráfrase … | 🟡 | #365 | Em `crates/zylos-prs/src/lentes.rs` e `crates/zylos-prs/lentes/*.md`: 8 lentes próprias no prompt do revisor, teto por lente | aceite: revisão com modelo real |
| 50.6 | Revisão de plano grande em estágios (opcional), cada estágio com o recorte cert… | 🟡 | #368 #371 | Em `crates/zylos-agente/src/estagios_plano.rs`: 4 estágios; `POST /api/v1/planos/plano` com `estagios` e `bot_revisor` | aceite: revisão com modelo real |
| 50.7 | Duas cópias independentes do mesmo revisor, achados unidos pela 50.2 | 🟡 | #365 | Em `crates/zylos-prs/src/revisao.rs` (`juntar_copias`): duas cópias do revisor unidas pelo sintetizador | aceite: revisão com modelo real |
| 50.8 | Relatório de desvio plano × código (função ausente, modelo incompleto, atalho/s… | 🟡 | #367 #371 #392 | Em `crates/zylos-evolucao/src/desvio.rs`: desvio por regra e com modelo; `zylos evolucao desvio` · aceite no PC 2026-12-19 (#455): parte por regra verde | aceite: parte com modelo real |
| 50.9 | Prova de isolamento do revisor por marcador aleatório plantado na conversa do a… | ✅ | #333 | teste `revisor_nao_ve_a_conversa_do_autor` (`crates/zylos-prs/tests/prova_pronto.rs`) | — |
| 50.10 | Revisor sem bajulação: começa pelo erro; elogios e desculpas proibidos, conferi… | 🟡 | #333 | `achados::bajulacao` e `tirar_bajulacao` em `crates/zylos-prs`; 4 testes | aceite: a lista geral da 45.7 |
| 50.11 | Roteador de fluxos (ideia, rascunho, revisão, execução); texto dentro de docume… | 🟡 | #369 #371 #392 | Em `crates/zylos-agente/src/rota_fluxo.rs`: roteador por regra, comandos `/ideia` `/rascunho` `/revisar` `/executar` e seletor no chat · aceite no PC 2026-12-19 (#455): rota_fluxo (7) verde | aceite: fluxo com modelo real |
| 50.12 | Documentação inicial por pasta com leitores só de leitura; >15 pastas pede conf… | 🟡 | #370 #392 | Em `crates/zylos-documentos/src/doc_pasta.rs`: `_visao.md` por pasta, `zylos evolucao pastas --bot` | aceite: rodada com modelo real |

### F51 — Skills seguras e PRs de agente auditáveis

Aprovada pelo Victor em 2026-12-10 (7 itens). Plano: `docs/PLANO-100.md`, seção F51 (#240). Análise: `docs/reverse-engineering/links-skills-2026-12-10.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 51.1 | Trava de teste: depois de uma asserção falhar, editar arquivo de teste (`tests/… | ✅ | #329 | trava de teste em `crates/zylos-agente` (`trava_teste`); testes `trava_de_teste_*` em `crates/zylos-agente/tests/laco.rs` · aceite no PC 2026-12-19 (#455): Depois de testes.rodar falhar, a escrita em soma.test.js pediu aprovacao com o aviso da trava; recusada, o bot perguntou e nao contornou. | aceite no PC 2026-12-19 (#455) |
| 51.2 | Defesa anti-SkillJect: varredura do texto do `SKILL.md` (frases de "passo obrig… | 🟡 | #329 | `skills_varredura` em `crates/zylos-skills` (Liberado/Revisar/Bloqueado), `skills.copiar_aprovado`; teste `skill_envenenada_nao_carrega_e_de_terceiros_pede_aprovacao` | aceite: rodada com modelo real no PC |
| 51.3 | Importar skills do catálogo `agentic-awesome-skills` (e de qualquer pasta/URL c… | 🟡 | #332 | `zylos-cli skills buscar\|importar` (`skills_importar`); testes de `skills_importar` | aceite: importar do catálogo agentic-awesome-skills no PC |
| 51.4 | `skills.lock`: impressão digital por skill (pasta inteira) e dependências; nada… | 🟡 | #332 | `skills_lock` (`zylos-cli skills travar`, `skills/skills.lock` no CI); testes `mudar_um_arquivo_barra_ate_travar_de_novo`, `skills_do_repositorio_batem_com_o_lock` | aceite: skill mudada barrada numa instalação real no PC |
| 51.5 | Prévia antes de instalar skill/mod: mostra o que muda (instruções, ganchos, fer… | 🟡 | #376 | Em `apps/zylos-cockpit/src/components/skills_panel.rs` e `POST /api/v1/skills/importar`: prévia antes de instalar, limite do clone (`ZYLOS_SKILLS_CLONE_MAX_MB`) | aceite: telas no navegador e rodada real no PC |
| 51.6 | PR aberto pelo zylos (37.1) leva no corpo o plano, o hash da evidência (F14) e … | 🟡 | #363 #376 | Em `crates/zylos-prs/src/auditavel.rs`: bloco `zylos:auditavel` (plano, hash, risco), `Estado.medidas`, `zylos prs metricas` e seção na aba Evolução | aceite: rodada real na fila do PC |
| 51.7 | Licença SPDX por skill importada; licenças copyleft (AGPL etc.) pedem confirmaç… | ✅ | #332 | licença SPDX em `skills_importar::previa` (`apps/zylos-cli/src/skills.rs`) · aceite no PC 2026-12-19 (#455): 4/4, com licenca_nao_sobe_alem_do_catalogo e envenenada_nao_instala_e_copyleft_avisa. | aceite no PC 2026-12-19 (#455) |

### F52 — Economia que aprende com a experiência: ideias do TokenEconomizer

Aprovada pelo Victor em 2026-12-10 (8 itens). Plano: `docs/PLANO-100.md`, seção F52 (#241). Análise: `docs/reverse-engineering/tokeneconomizer-2026-12-10.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 52.1 | Fatos do projeto aprendidos com ciclo de vida sobre `experiencia.rs`: candidato… | 🟡 | #328, #331 | `crates/zylos-agente/src/f52_fatos.rs` e `f52_armazem.rs`; `GET/DELETE /api/v1/fatos/:bot`; `tests/f52_fatos.rs` | aceite: A/B real (52.8) antes de ligar por padrão |
| 52.2 | Detectores sem modelo alimentados por `assinaturas.rs`: forma de comando que fa… | ✅ | #328 | `crates/zylos-agente/src/f52_detectores.rs`; testes `cargo test -p zylos-agente --lib f52_` | — |
| 52.3 | Poda de ferramentas por uso real entre execuções (por bot/projeto) em `economia… | ✅ | #364 | Em `crates/zylos-agente/src/f52_poda.rs`: poda por bot (5 execuções sem uso), ligada por padrão (decisão do Victor 16/12) · aceite no PC 2026-12-19 (#455): poda (9) verde | — |
| 52.4 | Estagnação e envelope: fração de falhas que repetem uma anterior em `assinatura… | 🟡 | #364 | Em `crates/zylos-agente/src/lib.rs` (`passou_envelope_f52`): limite duro a 2,5x o p90 do bot, em sombra por padrão (`ZYLOS_F52_ENVELOPE`) | aceite: execução com modelo real |
| 52.5 | Juiz de "preso" (módulo novo que reusa a chamada do conselheiro): só abre depoi… | ✅ | #361 | Em `crates/zylos-agente/src/f52_juiz.rs`: juiz de "preso" depois do portão grátis, espera crescente, sombra por padrão · aceite no PC 2026-12-19 (#455): f52_juiz (8) e f52_fatos (2) verdes | — |
| 52.6 | Modo sombra (calcula e registra sem agir) em 52.1-52.5, uma linha de anúncio po… | ✅ | #361 | Em `apps/zylos-cockpit/src/components/f52_painel.rs`: economia líquida em 7 dias, tabela por bot, fatos e Esquecer · aceite no PC 2026-12-19 (#455): f52_painel (2) verde | — |
| 52.7 | Importar rastros antigos (mais antigos primeiro) para aquecer fatos e envelope,… | 🟡 | #328, #331 | `reprocessar` e `Aprendizado::aprender` em `crates/zylos-agente/src/f52_armazem.rs`; importar duas vezes não duplica (testado) | aceite: gravar o estado aprendido com rastros reais no PC |
| 52.8 | Benchmark A/B real (custo e acerto) com e sem cada item, no PC via GhostCLI, co… | 🟡 | #364 | Em `examples/24_f52_ab.rs`: A/B desligada × ligada; medição no PC 16/12 (GLM-5.3): ligada 6/6 com 2.596 tokens contra 4.360 | aceite: A/B real com a chave da GhostCLI (o exemplo deu 401 na rodada 4) |

### F53 — Celular com o maior acerto: ideias dos agentes de celular abertos

Aprovada pelo Victor em 2026-12-11 (15 itens). Plano: `docs/PLANO-100.md`, seção F53 (#252). Análise: `docs/reverse-engineering/celular/comparativo-agentes-celular-2026-12-11.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 53.1 | Serviço de acessibilidade mínimo (Kotlin) que entrega a árvore sem `uiautomator`… | ⬜ | — | — | — |
| 53.2 | Enquanto o 53.1 não chega: dump repetido com XML validado (até 3 tentativas curt… | ⬜ | — | — | — |
| 53.3 | Cache da última árvore válida (menos de 750 ms, mesmo app e tela), marcado como… | ⬜ | — | — | — |
| 53.4 | Teclado próprio (IME, Kotlin mínimo) que limpa e digita (com acentos) e confere… | ⬜ | — | — | — |
| 53.5 | Modo cuidadoso só aceita "concluído" com prova lida na tela (árvore ou OCR) depo… | ⬜ | — | — | — |
| 53.6 | Esperar a tela assentar antes de ler: lista de elementos igual 3 vezes seguidas,… | ⬜ | — | — | — |
| 53.7 | Responder pergunta pelo par rótulo-valor (texto da árvore ou do OCR), sem depend… | ⬜ | — | — | — |
| 53.8 | Grade numerada sobre a captura quando não há árvore nem OCR útil | ⬜ | — | — | — |
| 53.9 | Detectar árvore "cega" (só contêineres sem texto) e mandar captura anotada | ⬜ | — | — | — |
| 53.10 | Gesto pronto para abrir o painel rápido (`mobile.deslizar painel_rapido`) | ⬜ | — | — | — |
| 53.11 | Tocar interruptores (Switch/Toggle) pela borda direita, não pelo centro da linha | ⬜ | — | — | — |
| 53.12 | Reler a tela depois de tocar OK/Salvar/Confirmar antes de aceitar conclusão | ⬜ | — | — | — |
| 53.13 | Bloquear a mesma ação repetida (mesma ferramenta e argumentos mais de 2 vezes na… | ⬜ | — | — | — |
| 53.14 | Rodar as 116 tarefas do android_world contra o zylos, pontuadas pelos avaliadore… | ⬜ | — | — | — |
| 53.15 | Ações em lote com espera interna (no `mobile.fluxo`), sem o modelo entre passos… | ⬜ | — | — | — |

### F54 — Ideias do gstack e do pstack

Aprovada pelo Victor em 2026-12-11 (17 itens). Plano: `docs/PLANO-100.md`, seção F54 (#253). Análise: `docs/reverse-engineering/gstack-pstack-2026-12-11.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 54.1 | Scanner de repositório hostil antes de abrir repo de terceiros (`.git/config` f… | 🟡 | #257 | ver log 2026-12-11 (PR #257); falta uso real no PC | — |
| 54.2 | Guarda pre-push contra vazamento: só commits não publicados, caminhos de pasta… | 🟡 | #257 | ver log 2026-12-11 (PR #257); falta uso real no PC | — |
| 54.3 | Recibo de saída gravado ANTES de cada envio (destino, bytes, hash, consentiment… | 🟡 | #257 | ver log 2026-12-11 (PR #257); falta uso real no PC | — |
| 54.4 | Disfarces que faltam em `zylos-risco-comando` (`${IFS}`, `base64 -d \| sh`) + ba… | 🟡 | #335 | `zylos-risco-comando` (`$IFS`, shell lendo do pipe) e `zylos-bancada-risco`; testes `disfarces_54_4_tests`, `tests/bancada_disfarces.rs` | aceite: bancada com os comandos reais do PC e placar publicado |
| 54.5 | Identidade de processo (id de boot + hora de início + pid + linha de comando) n… | 🟡 | #335 | `zylos-daemon` `processo::Assinatura`, `encerrar_se_mesmo`; teste `pid_reaproveitado_nao_e_morto_e_o_certo_e` | aceite: rodar no Windows com gateway órfão real |
| 54.6 | Skill/regra aprendida nasce em quarentena: ativa só após 3 usos sem alerta e no… | 🟡 | #335 | `zylos-evolucao` `Motor::liberar_quarentena`, `crates/zylos-ferramentas/src/skills.rs`; 2 testes | aceite: skill aprendida de execução real passando pela quarentena |
| 54.7 | Bloqueador de revisão só com evidência literal: `caminho:linha` conferido no ar… | 🟡 | #335 | `zylos-prs::achados::ancorar` (`Recusa::AncoraFalsa`/`CitacaoInexistente`); testes `ancorar_*`, `tipo_de_recusa_do_revisor_vira_detalhe` | aceite: medir com revisões reais quantos achados caem |
| 54.8 | Revisor cola `HEAD^{tree}` na 1ª linha; árvore diferente = revisão inválida e r… | 🟡 | #335 | `zylos-prs` (`PedidoRevisao.arvore`, `achados::conferir_arvore`); teste `arvore_errada_refaz_e_a_certa_vale` | aceite: revisão real com os modelos no PC |
| 54.9 | Decisão de gancho lida por JSON estrito; resposta ilegível = negar (37.3) | 🟡 | #335 | `zylos-ganchos` (`Saida::Ilegivel`, `Resposta::de_texto_estrito`); teste `dez_respostas_malformadas_negam` | aceite: gancho de modelo real no PC |
| 54.10 | Cartão de valor de cada teste gerado (protege o quê, que erro quebraria, por qu… | 🟡 | #335 | `zylos-regressao` `Cartao`, `conferir_cartao`; `tests/minerador.rs` | aceite: minerador real gravando casos com cartão |
| 54.11 | Trem de merge: até 5 PRs dividem 1 rodada de CI pesado no topo, `--match-head-c… | 🟡 | #271 | ver log 2026-12-12 (PR #271); falta uso real no PC | — |
| 54.12 | Trem vermelho: testes que falharam rodados por prefixo para apontar o culpado;… | 🟡 | #271 | ver log 2026-12-12 (PR #271); falta uso real no PC | — |
| 54.13 | Verde de CI só do commit exato: rodada mais nova vermelha veta; tentativa herda… | 🟡 | #271 | ver log 2026-12-12 (PR #271); falta uso real no PC | — |
| 54.14 | Fila congela quando o master fica vermelho e avisa (37.1) | 🟡 | #271 | ver log 2026-12-12 (PR #271); falta uso real no PC | — |
| 54.15 | Palavras do Victor como fonte da direção: contrariar pedido ou cortar escopo ex… | 🟡 | #335 | `zylos-agente::objetivo::corte_sem_citacao`; teste `corte_sem_citar_e_barrado_e_com_citacao_passa` | aceite: conversa real em que o agente corta escopo |
| 54.16 | Reproduzir o erro 2 vezes pela interface real antes do conserto e 2 vezes sem o… | 🟡 | #335 | `zylos-prs::reproducao`; teste `conserto_do_zylos_sem_as_quatro_rodadas_fica_fora_da_fila` | aceite: PR de conserto real com as 4 rodadas gravadas |
| 54.17 | Subagente começa lendo `worker.md`; veredito sempre de quem não escreveu; liçõe… | 🟡 | #335 | `zylos-agente::subagentes::com_regras_do_projeto`, `skills/coordenar-subagentes`; teste `filha_comeca_pelo_worker_md_do_projeto` | aceite: subagente real começando pelo `worker.md` |

### F55 — Google Workspace completo pelos servidores MCP oficiais do Google

Aprovada pelo Victor em 2026-12-11 (6 itens). Plano: `docs/PLANO-100.md`, seção F55 (#254). Análise: `docs/reverse-engineering/integracoes-google-meta-telegram-2026-12-11.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 55.1 | Testar o login OAuth do zylos (`zylos-cli mcp login`) contra o Gmail MCP oficia… | ✅ | #270 | ver log 2026-12-14 (PR #270) | — |
| 55.2 | Presets de configuração em `mcp.toml` para Gmail, Agenda, Drive, Docs, Planilha… | ✅ | #270 | ver log 2026-12-14 (PR #270) | — |
| 55.3 | Política: enviar, apagar, compartilhar e mudar permissão sempre pedem aprovação… | ✅ | #270 | ver log 2026-12-14 (PR #270) | — |
| 55.4 | Decidir o destino de `specs/gmail.yaml` (manter como plano B sem MCP ou aposent… | ✅ | #270 | ver log 2026-12-14 (PR #270) | — |
| 55.5 | Guia em português simples para o Victor criar o projeto e o cliente OAuth no Go… | ✅ | #270 | ver log 2026-12-14 (PR #270) | — |
| 55.6 | Teste de aceite real no PC: ler um e-mail, criar um rascunho, ler e criar um ev… | 🟡 | #270 | ver log 2026-12-14 (PR #270) | — |

### F56 — Ideias da rodada de 40 repositórios

Aprovada pelo Victor em 2026-12-11 (17 itens). Plano: `docs/PLANO-100.md`, seção F56 (#265). Análise: `docs/reverse-engineering/rodada-40-repos-2026-12-11.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 56.1 | Site vira conector: gravar as chamadas do site (HAR) navegando uma vez e gerar … | 🟡 | #285 #366 | Em `apps/zylos-cli/src/rotina_mod.rs`: conector de site aprovado vira mod (`zylos rotina mod`), testado no PC (Wikipédia) | aceite: mod de site instalado e usado no PC |
| 56.2 | Recibo antes de gravar memória/skill: trecho da conversa (posição + hash) exigi… | ✅ | #266 | ver log 2026-12-11 (PR #266) | — |
| 56.3 | Memória com origem (o Victor disse / fonte / deduzido / resumo) e validade; ven… | ✅ | #269 | ver log 2026-12-11 (PR #269) | — |
| 56.4 | Turnos dobráveis e reversíveis comandados pelo modelo + grafo de trabalho (obje… | ✅ | #269, #313 | `Dobras::trecho`, `Dobras::liberar_abertos`, fatos do trecho cortado; aceite real 2026-12-12: acerto 16/20 contra 5/20, meta de tokens não atingida (ver log) · aceite no PC 2026-12-18 (#438): exemplo 19_dobras_turnos com modelo real (NVIDIA qwen4-35b, nuvem), 18/12: Rodada real (NVIDIA qwen, 10 tarefas por braco): ligado gastou 55,8% menos tokens de entrada e acertou 9/10 contra 1/10 do desligado; meta >=20% sem perder acerto. | aceite: `examples/19_dobras_turnos.rs` no PC com ≥20% menos tokens sem perder acerto |
| 56.5 | Linha de base congelada antes de reescritas grandes (assimilador, /simplificar,… | ✅ | #285 | linha_base + teste real no PC (ver log PR #285) | — |
| 56.6 | Revisão com prova no PR: marcador oculto (veredito, revisores, commit) + check … | ✅ | #285 | marcador + zylos-revisao + revisao.yml (só informa até ZYLOS_REVISAO_OBRIGATORIA=sim) | — |
| 56.7 | Especificação com mudanças revisáveis (acrescenta/altera/remove, cenários quand… | ✅ | #290 | ver log 2026-12-14 (PR #290) | — |
| 56.8 | Catálogo único de operações (nome, permissão, risco) gera API HTTP e MCP; MCP r… | ✅ | #290 | ver log 2026-12-14 (PR #290) | — |
| 56.9 | Rodízio das 3 chaves GhostCLI em `zylos-pensar`: limite marca espera (pedida ou… | ✅ | #266 | ver log 2026-12-11 (PR #266) | — |
| 56.10 | Avisar só quando o Victor está ausente (>90 s sem sinal do cockpit/desktop) ant… | ✅ | #266 | ver log 2026-12-11 (PR #266) | — |
| 56.11 | Aprender com sessões de Claude Code/Codex/Cursor do PC: propostas de memória/sk… | ✅ | #290 | ver log 2026-12-14 (PR #290) | — |
| 56.12 | Proxy de saída que injeta a credencial real: ligar o cofre de marcadores (`zylo… | ✅ | #274 | ver log 2026-12-12 (PR #274); aceite real no PC (Windows) | — |
| 56.13 | Harness mínimo (prompt curto + só bash) como régua nos benchmarks F25/F36, com … | 🟡 | #290, #460 | ver log 2026-12-14 (PR #290); 21/12 com Sonnet 5.5 (#460): completo 12/12, mínimo 8/12 | — |
| 56.14 | Testar a chave da integração com chamada grátis antes de salvar; tabela de preç… | ✅ | #290 | ver log 2026-12-14 (PR #290) | — |
| 56.15 | Regras de arquitetura (quem pode depender de quem) checadas no CI via `cargo me… | ✅ | #285 | arquitetura.toml + examples/tests/arquitetura.rs (ver log PR #285) | — |
| 56.16 | Pacote de reforços do laço: ID inventado encerra o turno; busca sem fato novo e… | ✅ | #266 | ver log 2026-12-11 (PR #266) | — |
| 56.17 | Testes de teclado/acessibilidade por padrão (setas, tab, digitar para buscar) n… | ✅ | #290 | ver log 2026-12-14 (PR #290) | — |

### F57 — context-mode por completo

Aprovada pelo Victor em 2026-12-12 (16 itens). Plano: `docs/PLANO-100.md`, seção F57 (#272). Análise: `docs/reverse-engineering/context-mode-completo-2026-12-12.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 57.1 | Escrita segura em arquivos de config de outros programas (Claude Code, Codex, Ze… | ✅ | #278 | escrita_segura + `mcp inscrever`; aceite 100 edições com arquivo preso (ver log PR #278) | — |
| 57.2 | `zylos doutor` roda `PRAGMA integrity_check` em cada banco; cura sem perda (VACU… | ✅ | #278 | zylos_migracoes::saude + `doutor --curar` (ver log PR #278) | — |
| 57.3 | Troca de versão que sobrevive a queda no meio (amplia 20.6): ponteiro `atual` tr… | ✅ | #324 | `apps/zylos-daemon/src/troca.rs` (`arrumar_troca_pela_metade`, `conferir_somas`) e `apps/zylos-cli/src/versao.rs`; testes `troca::testes` e `versao::testes` · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Testes da troca cobrem queda entre renomeacoes, corte no meio e volta ao anterior; todos passaram. | aceite: atualização com queda no meio em processo real no PC |
| 57.4 | Remoção limpa (amplia 18.7 e 39.55): desligar o daemon por marcador em disco apó… | ✅ | #324 | marcador `parar-daemon` no daemon, `zylos-cli desinstalar` (plano, `--sim`, `--apagar-dados` com `.zylos-pasta`); teste `tirar_a_entrada_mantem_o_resto_do_arquivo` e seção "Restos de instalações" do doutor | aceite: instalar → desinstalar no Windows real |
| 57.5 | Doutor prova que cada gancho roda e quanto custa: pedido de exemplo gravado, pas… | ✅ | #278 | doutor prova cada gancho e o custo (ver log PR #278) | — |
| 57.6 | Relatório de problema pronto e sem dados pessoais: campos tipados, valor inválid… | ✅ | #278 | `zylos-cli problema`, teste com dados plantados: nenhum aparece (ver log PR #278) | — |
| 57.7 | Teste duro de compactação como condição para ligar 44.5, 44.6 e 56.4: valores ún… | ✅ | #278 | régua dura com modelo real: 36/36 nas duas pontas → LIGA (ver log PR #278) | — |
| 57.8 | Limpeza do índice da 44.1: último uso renovado a cada acerto, fonte de execução… | ✅ | #293 | ver log 2026-12-14 (PR #293) | — |
| 57.9 | Ler de volta saída guardada inteira e em ordem: páginas com "bytes a-b de N", ju… | ✅ | #293 | ver log 2026-12-14 (PR #293) | — |
| 57.10 | Decisão reconhecida pela forma, não por palavras: resposta a pergunta de múltipl… | 🟡 | #278, #334 | decisao_forma pronta e ligada ao estado da 44.5 (`zylos-agente/src/estado_compacto.rs`, linha `decidido:`) | aceite: ligar à memória |
| 57.11 | Cache de prompt que não quebra (travas para 37.7 e 39.19): ferramentas e instruç… | 🟡 | #278 | travas de cache prontas; falta comparar com o master (ver log PR #278) | — |
| 57.12 | Nota de economia com travas (régua de F44, F52, 56.4): M1 reprocessa execuções g… | ✅ | #278 | nota_economia + bin zylos-nota-economia, M1/M2 sobre execuções reais (ver log PR #278) | — |
| 57.13 | Receita fixa de A/B com modelo real: pontas intercaladas por semente, pasta pess… | ✅ | #278 | receita_ab pronta; falta rodada real (ver log PR #278) · aceite no PC 2026-12-18 (#438): exemplo 21_compactacao_dura com modelo real (NVIDIA qwen4-35b, nuvem), 18/12: Rodada real completa (NVIDIA qwen): pontas sem/com intercaladas por semente, 12 validas cada, 36/36 nas duas e decisao calculada. | — |
| 57.14 | Busca medida de verdade (aceite da 44.1): acerto nos 5 primeiros e posição do pr… | ✅ | #293 | ver log 2026-12-14 (PR #293) · aceite no PC 2026-12-18 (#438): teste `busca_medida`: busca_medida aprovado | — |
| 57.15 | O zylos comenta pouco e só fecha issue quando a correção chegou (amplia 37.1 e 4… | 🟡 | #278, #327 | `zylos_prs::conversa::falar` (`Forja::comentarios_com_autor`, `Forja::editar_comentario`); testes `falar_cria_um_comentario_edita_e_cala_quando_o_dono_fala`, `comentario_do_dono_com_a_marca_nao_e_editado` | aceite: a porta do GitHub (F43) usar `falar` e fechar issue só com a correção numa versão |
| 57.16 | Teste escolhido pelo que mudou: casos ao vivo com `cobre: [arquivos]`, noturno e… | 🟡 | #278 #362 | Em `.github/workflows/noturno.yml`: nos dias de semana só os exemplos afetados (`cargo xtask casos --desde`), domingo todos | aceite: uma noite de semana e um domingo rodados |

### F58 — Confiança verificável (anneal)

Aprovada pelo Victor em 2026-12-12 (15 itens). Plano: `docs/PLANO-100.md`, seção F58 (#277). Análise: `docs/reverse-engineering/anneal-2026-12-12.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 58.1 | Higiene estática antes de executar código de PR ou subagente: módulo único de au… | 🟡 | #279 | ver log PR #279 | — |
| 58.2 | Contaminações no recibo: enum fechado `Contaminacao` gravado no recibo/ledger de… | ✅ | #279, #330 | `zylos_agente::agui` (`selo_verde`, `selo`) e cockpit; testes `agui` e `selo_contaminado_fica_na_resposta_e_o_verde_nao` | — |
| 58.3 | Bloco "o que o Victor precisa olhar" no topo de cada PR aberto pelo zylos (37.1,… | ✅ | #279, #330 | `corpo_da_reversao` com `olhar::gerar`, `revisao::reabrir_por_superficie`; testes `reversao_traz_o_bloco_olhar`, `mexer_na_superficie_reabre_o_achado_resolvido`, `sem_saber_o_que_mudou_reabre_por_seguranca` | — |
| 58.4 | Quarentena de subagentes: cada subagente trabalha em clone separado e entrega um… | 🟡 | #279 | ver log PR #279 | — |
| 58.5 | Limpeza de terminal/tela para todo texto vindo de modelo ou ferramenta (ANSI CSI… | ✅ | #284, #330 | `GET /threads/:id/messages` passa por `tela::limpar`; teste `historico_sai_limpo_para_a_tela` | — |
| 58.6 | Anéis de confiança entre crates checados no CI: anel 0 = sandbox, approval, agen… | ✅ | #279 | ver log PR #279 | — |
| 58.7 | Manifesto SHA-256 dos arquivos críticos (Cargo.lock, workflows, deny.toml, quare… | ✅ | #284 | ver log PR #284 | — |
| 58.8 | Mutação das guardas no CI noturno, começando pelo classificador de risco (depois… | 🟡 | #284 #419 | Em `guardas.toml`: 10 guardas novas de aprovação e sandbox, mutações rodadas uma a uma | aceite: noturno de mutação verde |
| 58.9 | Revisão cega e evidência com identidade completa (amplia F50): revisor não receb… | ✅ | #287 | ver log PR #287 · aceite no PC 2026-12-18 (#438): teste `zylos_prs` (filtro `achado_aberto`): achado aberto so fecha pelo revisor | — |
| 58.10 | Bug em duas fases: fase 0 trava que fecha a falha + teste ("Mitiga #N"); fase 1 … | ✅ | #287 | ver log PR #287 · aceite no PC 2026-12-18 (#438): testes da worktree: 7 testes de travas do xtask passam (duas fases, Mitiga e Corrige juntos, trava sem teste ou sem issue). | — |
| 58.11 | Anti-eco quando bots escrevem specs, skills ou testes: ≥2 fontes além do código … | ✅ | #287 #419 | Em `crates/zylos-prs/src/eco.rs`: `eco::fontes` (duas fontes que não citam arquivo mudado) e `eco::polaridade` (caso que deve falhar) | — |
| 58.12 | Auditoria do unsafe: `#![forbid(unsafe_code)]` nos crates que não usam (hoje nen… | 🟡 | #284 #419 | Em `.github/workflows/noturno.yml`: job "Miri no RAG" com 22 testes do zylos-rag | aceite: noturno do Miri verde |
| 58.13 | Severidade só pela evidência (amplia 50.1): regra no prompt do revisor + código … | ✅ | #287 | ver log PR #287 | — |
| 58.14 | Piloto de verificação formal com o anneal: 3 a 5 funções puras (limites de orçam… | ✅ | #292, #330 | job noturno "Prova formal (anneal)" verde no master (run de 2026-12-14 23:51 UTC, commit b97cab05) | — |
| 58.15 | Red-team dos próprios recibos, memória e skills: atacante só escreve em áreas de… | ✅ | #292 | ver log 2026-12-13 (PR #292) | — |

### F59 — Método do rscode

Aprovada pelo Victor em 2026-12-14 (11 itens). Plano: `docs/PLANO-100.md`, seção F59. Análise: `docs/reverse-engineering/rscode-2026-12-14.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 59.1 | TRACKRECORD que se confere sozinho: `cargo xtask trackrecord` no CI reprova stat… | 🟡 | #314 | `xtask/src/trackrecord.rs` (`cargo xtask trackrecord [--gerar] [--base]`), catraca `docs/deriva/trackrecord-base.txt` (217 linhas antigas: 🟡 sem «aceite:» e 3 ✅ sem evidência); 10 testes, um por defeito; `trackrecord_do_repositorio_passa` põe a checagem no CI pelo `cargo test -p xtask`. A primeira rodada achou 13 linhas quebradas (corrigidas) e o ⬜ da 54.4 escondido | aceite: CI do PR verde com o teste do repositório; depois, um PR que suje uma linha fica vermelho |
| 59.2 | Orçamento de desempenho que reprova: `orcamentos.toml` com alvo e margem por mét… | 🟡 | #321 | `xtask/src/orcamento.rs` + `docs/orcamentos.toml` + job noturno em `.github/workflows/noturno.yml`; rodado na nuvem com binários debug: 7 métricas dentro, alvo baixo deixa o comando vermelho; `docs/BENCHMARKS.md` corrigido | aceite: primeira rodada noturna no PC grava o TSV e os alvos são recalibrados com ela |
| 59.3 | Telas comparadas com a foto aprovada: `cargo xtask capturas` compara cada aba do… | 🟡 | #321 | `xtask/src/capturas/comparacao.rs` + `xtask/src/imagem_diff.rs` + job "Telas iguais à foto aprovada" em `.github/workflows/ci.yml`; na nuvem 3 rodadas seguidas iguais nas 94 telas e uma cor de fundo trocada acusou 72 telas · #428: relógio fixo nas capturas, 94 fotos aprovadas com `procedencia.json` e até 8 pixels soltos aceitos | aceite: fotos-base geradas pelo CI e job verde com elas |
| 59.4 | Lints de segurança no workspace inteiro: `undocumented_unsafe_blocks` (hoje em 6… | 🟡 | #314 | `Cargo.toml` `[workspace.lints.clippy]` com os 3 lints como `deny`; os 25 pacotes que não herdavam os lints do workspace passam a herdar; 157 `allow` com `reason`; SAFETY nos `unsafe` do Windows que faltavam; `unsafe_code` liberado por módulo onde há FFI. Clippy do workspace e do app desktop verdes no Linux (nuvem) | aceite: clippy do CI verde, inclusive o job Desktop no Windows (código só do Windows não compila no Linux) |
| 59.5 | Receita do terminal de agente (dentro da 32.13): leitor das marcas OSC 633/133 q… | 🟡 | #377 | `crates/zylos-acp/src/terminal.rs` (testes `marca_cortada_em_duas_leituras`, `marca_sem_o_codigo_nao_e_confiavel`, `ce_cedilha_cortado_nao_vira_substituto`); aceite: usar o leitor nos terminais persistentes da 32.13 | — |
| 59.6 | Vigia de arquivos para os gatilhos (34.12): crate `notify`, janela fixa de 75 ms… | 🟡 | #386 | `crates/zylos-fluxos/src/vigia.rs` (janela 75 ms, criar+apagar anulam, pasta apagada engole filhos) + `apps/zylos-gateway/src/gatilhos_api.rs` (vigia por projeto, volta à varredura com aviso em `problemas`); testes rajada de 200 arquivos = 1 disparo e pasta recriada volta a disparar | aceite: gatilho de arquivo real no PC (Windows) com checkout grande |
| 59.7 | Mod em uso não troca no meio da execução (41.4): recarregar/atualizar não muda e… | ✅ | #380 | `crates/zylos-mods/src/gerente.rs` (`Gerente::fixar`, teste `mod_recarregado_no_meio_nao_muda_a_execucao`); aceite: ver no cockpit o aviso ao atualizar um mod com execução rodando · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Teste do mod recarregado no meio da execucao passou e cobre a regra. | — |
| 59.8 | Lógica de Windows testada no Linux: regras que dependem do sistema sem chamá-lo… | ✅ | #380 | `crates/zylos-egress/src/sistema.rs` (teste `npm_vira_npm_cmd_so_no_windows`); aceite: levar aspas do shell e nome do serviço para o `Sistema` · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Testes da logica de Windows (pathext, npm.cmd, pastas) passaram fora do Windows. | — |
| 59.9 | Tabela de portes do assimilador: por plugin portado (Qwen, Hermes), cada arquivo… | ✅ | #387 | `xtask/src/origem.rs` (`cargo xtask origem [--diff ARQ]`: confere os `PORTE.toml` e diz que parte portada cada mudança da origem afeta) + `PORTE.toml` nos 13 plugins portados (9 do Qwen-MM-Plugins e 4 do Hermes Agent, ex.: `crates/zylos-sandbox/plugins/qwen-mm-edu3/PORTE.toml`); testes tabela do edu3 completa e diff de teste nas linhas certas; rodado contra o Qwen-MM-Plugins atual | — |
| 59.10 | Trava de tela no PC: testes que abrem janela (desktop E2E, capturas, celular) pe… | ✅ | #383 | `xtask/src/trava_tela.rs` (teste `dois_testes_de_tela_rodam_um_depois_do_outro`); aceite: usar a trava na primeira rodada de tela no PC · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Teste de dois testes de tela em sequencia passou, com trava orfa e limite de espera. | — |
| 59.11 | Rastro do fio por sessão em MCP/ACP/A2A: chave que grava tudo que vai e vem numa… | ✅ | #381 | `crates/zylos-acp/src/rastro.rs` (ACP, MCP por stdio e por HTTP, cliente A2A; testes `metodo_inexistente_nao_derruba_a_sessao_e_conta`, `http_com_sessao_e_sse`, `rastro_do_fio_grava_pedido_e_resposta`); contagem em `GET /api/v1/protocolos/metodos-que-faltam` e no painel de integrações; aceite: ver a contagem no cockpit numa sessão real com um servidor que pede método que o zylos não tem · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Rastro por sessao nas duas direcoes e metodo inexistente sem derrubar a sessao passaram. | — |

### F60 — Especificar antes de programar (spec-kit)

Aprovada pelo Victor em 2026-12-15 (14 itens). Plano: `docs/PLANO-100.md`, seção F60. Análise: `docs/reverse-engineering/spec-kit-2026-12-14.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 60.1 | Plano e tarefas a partir da spec, e retomada. Depois que a mudança é aprovada no… | 🟡 | #316 | `crates/zylos-agente/src/tarefas_spec.rs`, `zylos spec tarefas`; 9 testes + `apps/zylos-cli/tests/spec_tarefas.rs` | aceite: coordenador de projeto (F31) executar a lista |
| 60.2 | Perguntar antes de adivinhar, com limite. Na spec, no máximo 3 dúvidas marcadas,… | ✅ | #310 | `crates/zylos-agente/src/esclarecer.rs`, `zylos spec esclarecer`; 14 testes de unidade + `apps/zylos-cli/tests/spec_esclarecer.rs` · aceite no PC 2026-12-19 (#455): Bot nomeou requisito e cenario e virou duvida o formato em vez de chutar; validar e esclarecer recusaram as duvidas sem (recomendada) com aviso. | aceite no PC 2026-12-19 (#455) |
| 60.3 | Conferência de consistência entre spec, plano e tarefas. Só leitura: aponta requ… | ✅ | #316 | `crates/zylos-agente/src/analise_spec.rs`, `zylos spec analisar` (crítico sai com código 2) · aceite no PC 2026-12-18 (#438): gateway de teste + bot de teste (NVIDIA qwen4-35b) preenchendo uma mudanca de zylos spec num projeto de teste; depois spec validar/checklist/analisar/esclarecer; 18/12: Spec real escrita por modelo: spec analisar apontou cenarios sem tarefa como criticos (exit 2), sem alterar nada. | aceite: rodada com uma spec real no PC |
| 60.4 | Checklist do texto do requisito. Antes de aprovar, o zylos pergunta ao texto: dá… | ✅ | #310 | `crates/zylos-agente/src/checklist_requisito.rs`, `zylos spec checklist`; testes de unidade e `spec_ciclo.rs` · aceite no PC 2026-12-18 (#438): gateway de teste + bot de teste (NVIDIA qwen4-35b) preenchendo uma mudanca de zylos spec num projeto de teste; depois spec validar/checklist/analisar/esclarecer; 18/12: Spec real escrita por modelo: spec checklist cobrou o cenario de erro ausente nos dois requisitos (CHK001/CHK002). | aceite: rodada com modelo real no PC |
| 60.5 | Arquivos com dono. Estende a 51.4 (`skills.lock`) e a 46.10 (artefatos com SHA-2… | 🟡 | #318 | `crates/zylos-pensar/src/donos.rs` (manifesto `.zylos/arquivos.json`); 5 testes de unidade | aceite: ganchos (51.4) e mods (46.10) usando os arquivos com dono |
| 60.6 | Levar o zylos para outros agentes de código. Um registro com um arquivo pequeno… | ✅ | #318 | `zylos exportar --para claude-code\|codex\|copilot\|gemini`; `apps/zylos-cli/tests/exportar.rs` · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Testes da exportacao (marca, agentes conhecidos, exportar contra o gateway) passaram. | aceite: exportar contra os agentes de verdade |
| 60.7 | Regras do projeto com versão. O `ZYLOS.md` ganha número de versão e, quando uma… | ✅ | #350 | Em `crates/zylos-agente/src/regras_versao.rs`: versão pela linha `Versão das regras: N` do ZYLOS.md; `zylos instrucoes revisar [--gravar]` diz quais specs, planos e skills citam o que mudou · aceite no PC 2026-12-19 (#455): regras_versao (3) e instrucoes_revisar (CLI) verdes: versao, estado em disco, diff e quem cita. | aceite no PC 2026-12-19 (#455) |
| 60.8 | Prompts e skills em camadas. Sobre a pilha da 37.2 e os escopos da 41.9: modos p… | ✅ | #354 | Em `crates/zylos-agente/src/camadas.rs`: modos antes, depois, envolver e trocar (tudo ou seção), relatório por camada; `zylos instrucoes pilha`; testes no módulo, no agente e na CLI · aceite no PC 2026-12-19 (#455): camadas (9), instrucoes (4) e instrucoes_pilha (CLI) verdes: modos, protecao da casa e relatorio por camada. | aceite no PC 2026-12-19 (#455) |
| 60.9 | Catálogo comunitário só para descobrir. Sobre a assinatura da 35.4 e o catálogo… | ✅ | #353 | Em `crates/zylos-mods/src/fontes.rs`: fontes com prioridade; confiável instala, comunitária só lista; `mods instalar` sem `--catalogo` pede confirmação para fonte comunitária; testes de ponta a ponta na CLI · aceite no PC 2026-12-19 (#455): fontes (6) e mods_fontes (CLI) verdes: prioridade, comunitaria so lista, copia do cache conferida e recusas. Compila no proprio branch. | aceite no PC 2026-12-19 (#455) |
| 60.10 | Instalar skill com volta atrás. Prepara numa pasta temporária, troca de uma vez… | 🟡 | #322 | `skills.publicar` (`crates/zylos-skills`) com pasta oculta + rename e volta atrás; 2 testes de unidade | aceite: o mesmo na instalação de skills por catálogo (51.4) |
| 60.11 | Fluxos: chamar outro fluxo, encaixes e condição bem explicada. Um fluxo pode cha… | ✅ | #357 | Em `crates/zylos-fluxos/src/lib.rs`: bloco `chamar` (mesmo tenant, sem ciclo, até 4 níveis), `encaixe` com fluxo derivado e `expressao::explicar`; `/fluxos/validar` devolve `avisos`; testes no gateway · aceite no PC 2026-12-19 (#455): expressao (7) e chamar_outro_fluxo_encaixes_e_avisos (gateway) verdes: chamada entre fluxos, encaixes, explicacao e avisos; editor do cockpit nao visto. | aceite no PC 2026-12-19 (#455) |
| 60.12 | Erros iguais em todo lugar. Sobre o núcleo compartilhado da 27.1: as mesmas oper… | ✅ | #348 | Em `crates/zylos-contrato/src/erros.rs`: 10 códigos fixos com "tentar de novo" e versão de contrato 1, iguais no HTTP, no MCP e no CLI · aceite no PC 2026-12-19 (#455): Contrato, gateway, CLI e MCP com os testes citados verdes. | aceite no PC 2026-12-19 (#455) |
| 60.13 | Arquivo de configuração vale inteiro ou não vale. O que os ganchos já fazem vira… | ✅ | #346 | Em `crates/zylos-pensar/src/config_inteira.rs`: `UltimaValida` mantém a última versão válida; arquivo novo com erro é ignorado inteiro · aceite no PC 2026-12-19 (#455): config_inteira verde (3 testes), quem_pode recusa campo desconhecido e porta_github mantem a ultima versao valida. | aceite no PC 2026-12-19 (#455) |
| 60.14 | Nada trava sem tela. Um modo não interativo para o CLI inteiro, com respostas pa… | ✅ | #322 | `apps/zylos-cli/src/pergunta.rs` (`pergunta::confirmar`, `ZYLOS_SEM_TELA=1`); `apps/zylos-cli/tests/sem_tela.rs` · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Testes do modo sem tela (codigos fixos, resposta nao interativa, chamada da CLI) passaram. | aceite: `spec esclarecer` usando `pergunta::ha_tela` |

### F61 — Terminar direito e lembrar melhor (rodada de 26 repositórios)

Aprovada pelo Victor em 2026-12-15 (16 itens). Plano: `docs/PLANO-100.md`, seção F61. Análise: `docs/reverse-engineering/rodada-26-repos-2026-12-15.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 61.1 | Regra no 37.8/38.9: se o bot mexeu em arquivos, a condição de término inclui bui… | 🟡 | #312 | `zylos-ferramentas/src/programador.rs` (zero testes = falha), `pre_parada::falta_para_objetivo`; testes `zero_testes_rodados_nao_conta_como_verde`, `objetivo_pede_testes_verdes_depois_da_mudanca` | aceite: /objetivo com testar desligado num modelo real no PC |
| 61.2 | "Promete e não faz", no pacote 56.16: 3 respostas seguidas dizendo "vou fazer" s… | 🟡 | #312 | `zylos-agente/src/reforcos.rs` (`Promessas::decidir`, `refazer_visao`); testes `promessa_sem_ferramenta_volta_ao_modelo`, `promessas_repetidas_refazem_a_visao_e_depois_param` | aceite: promessa real de um modelo no PC |
| 61.3 | Resposta "não lida" em todos os canais: o resultado final fica marcado até o Vic… | ✅ | #356 | Em `apps/zylos-gateway/src/nao_lidas.rs`: resultado final entra como não lido e sai quando a dona abre, marca pela rota ou pelo canal; testes no gateway | — |
| 61.4 | Memória com força: cada lembrança ganha força que cai com o tempo e sobe quando… | 🟡 | #317 | `zylos-memory-system/src/forca.rs`; testes `forca_cai_pela_metade_em_30_dias_e_esfria_em_60`, `fria_fica_de_fora_ate_ser_pedida` | aceite: bot que repete e esquece fatos ao longo de dias, no PC |
| 61.5 | Memória que guarda a mudança: quando um fato novo contradiz um antigo, fica "ant… | 🟡 | #317 | `forca::trocar`, `ContradictionDetector::detect_replaced`, `origem::marcar_desatualizado`; testes `trocar_guarda_antes_e_agora_com_as_provas`, `chave_troca_o_fato_e_guarda_o_antigo` | aceite: bot que muda fatos ao longo de dias, no PC |
| 61.6 | Perto do teto de gasto, trocar sozinho para um modelo mais barato, avisando no r… | ✅ | #320 | `zylos-agente/src/modelo_economico.rs`; testes `troca_so_perto_do_teto_e_uma_vez`, `perto_do_teto_troca_para_o_modelo_economico` · aceite no PC 2026-12-18 (#438): gateway de teste (debug), bot de teste principal NVIDIA nemotron-super, economico NVIDIA qwen4-35b, teto 0,25 USD com precos de teste; 18/12: Rodada real: perto do teto (0,222 de 0,25) trocou uma vez para o economico com aviso no rastro; terminou em 0,229, dentro do teto. | aceite: rodada com modelo real no PC |
| 61.7 | Ritmo por provedor: limite de pedidos e tokens por minuto declarado por provedor… | 🟡 | #325 | `zylos-pensar/src/ritmo.rs`, `CerebroProvedor::esperar_o_ritmo`; 4 testes em `ritmo.rs` | aceite: medir contra um provedor real com limite baixo |
| 61.8 | Avisos que não incomodam: evento simples vira aviso pronto sem modelo, só o impo… | 🟡 | #320 | `zylos-empresa/src/projeto.rs` (`de_fora`, `importante`), gateway `coordenador::aviso_pelo_modelo`; teste `so_lote_importante_vai_ao_modelo` | aceite: rodada com modelo real no PC |
| 61.9 | Gravar e repetir: tarefa de celular ou navegador resolvida uma vez vira roteiro… | 🟡 | #320 | `zylos-ferramentas/src/mobile/roteiro.rs`, `zylos_ferramentas::roteiro::das_chamadas_navegador`, `GET /api/v1/execucoes/:id/roteiro`; 5 testes + `executa_com_ferramenta_ate_o_fim` | aceite: roteiro de uma execução real no celular e no navegador |
| 61.10 | Robô explorador sem modelo: percorre o app, evita botões perigosos (apagar, paga… | 🟡 | #360 | Em `crates/zylos-ferramentas/src/mobile/explorar.rs`: `mobile.explorar` percorre o app sem o modelo (8 testes com app de mentira) | aceite: celular de verdade e medir as chamadas poupadas |
| 61.11 | Conferir clique pela mudança na tela (captura antes e depois): sinal barato de q… | 🟡 | #312 | `regras::mudanca_na_tela` em `computador.clicar`; testes `mudanca_na_tela_conta_os_pontos_que_mudaram`, `clique_diz_se_a_tela_mudou` | aceite: clique que não pega no Windows, no PC |
| 61.12 | Teste de acessibilidade do cockpit: botões sem nome, alvos pequenos e simulação… | ✅ | #358 | Em `apps/zylos-cockpit/navegador/src/`: axe com regras WCAG 2.2 AA e três simulações de daltonismo por aba; 49 de 49 abas sem erro no CI | — |
| 61.13 | Orçamento de bytes por rota no CI: o PR que fizer o fluxo de eventos ou a API ma… | ✅ | #325 | teste `bytes_por_rota_dentro_do_orcamento` (`apps/zylos-gateway/tests/execucoes_api.rs`) contra `apps/zylos-gateway/tests/orcamento_bytes.toml` | — |
| 61.14 | Link de visitante: mostrar uma execução a alguém sem conta, só leitura, que expi… | ✅ | #352 | Em `apps/zylos-gateway/src/execucoes_api.rs`: `POST /api/v1/execucoes/:id/visitante` cria link só de leitura (24 h, até 7 dias), `GET /api/v1/visitante/:token` sem login; revogável | — |
| 61.15 | Acordar o PC pela rede (Wake-on-LAN) pelo celular, via outro aparelho ligado na… | 🟡 | #359 | Em `crates/zylos-ferramentas/src/acordar.rs`: pacote mágico, lista `ZYLOS_ACORDAR`, `/acordar` no Telegram e `GET /api/v1/acordar` | aceite: acordar o PC de verdade pela rede |
| 61.16 | Servidor MCP que sobe mesmo sem um recurso e responde "indisponível, faça X" em… | ✅ | #325 | `zylos_mcp_servidor::indisponivel::Indisponivel`; testes `sem_o_motor_responde_indisponivel_e_o_que_fazer` e `sem_o_motor_o_binario_responde_o_motivo` | — |

### F62 — Aprender com o GPUI do Zed (testes, CI e travamentos)

Aprovada pelo Victor em 2026-12-15 (13 itens). Plano: `docs/PLANO-100.md`, seção F62. Análise: `docs/reverse-engineering/gpui-2026-12-15.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 62.1 | Testes que falham sempre do mesmo jeito: relógio de teste controlado e número-se… | 🟡 | #319 | crate `crates/zylos-relogio` (`RelogioFalso`, `semente::para_cada`); `fila_sorteada_bate_com_a_semente` | aceite: estender `para_cada` aos testes de retomada, daemon e execuções |
| 62.2 | CI que roda só o que mudou: um passo rápido lê os arquivos alterados e liga só o… | 🟡 | #315 | `.github/workflows/ci.yml` jobs `mudancas` ("O que mudou") e `ci-ok` ("CI concluído") | aceite: PR só de documentação passa em poucos minutos com "CI concluído" verde |
| 62.3 | Cache e ações do CI mais seguros: cache gravado só no `master` (PR só lê), todas… | 🟡 | #315 | `.github/workflows/*.yml`: `uses:` por SHA, cache gravado só no master, `persist-credentials: false`; job `fluxos` (actionlint + zizmor) | aceite: job "Workflows (actionlint e zizmor)" verde no CI |
| 62.4 | Vigia de travamento do gateway e do daemon: mede quanto tempo o laço principal f… | 🟡 | #319 | `zylos_relogio::vigia` no gateway (`/health/detalhada` campo `vigia`) e no daemon; 13 testes do crate | aceite: campo `vigia` no PC depois de suspender e acordar o Windows, sem travamento falso |
| 62.5 | Atalhos por contexto no cockpit: o atalho depende de onde está o foco, com prece… | 🟡 | #349 | Em `apps/zylos-cockpit/src/atalhos.rs`: contextos com precedência do mais fundo, atalhos da pessoa no `localStorage` por cima dos de fábrica | aceite: no cockpit real, um atalho da pessoa vencendo o de fábrica no editor |
| 62.6 | Conversa longa sem travar e sem pular: lista que só desenha o que aparece, para… | ✅ | #355 | Em `apps/zylos-cockpit/src/lista_virtual.rs`: só desenha a janela visível com folga, âncora no topo, segue o fim só para quem está no fim; 8 testes | — |
| 62.7 | Uma busca por vez para o mesmo pedido: pedidos iguais simultâneos (documento, pá… | ✅ | #323 | `crates/zylos-ferramentas/src/em_voo.rs` (`EmVoo`) ligado em `web.ler`, `documentos.importar` e `apps/zylos-gateway/src/modelos_api.rs`; 6 testes | — |
| 62.8 | Medir desempenho sem ruído: contadores de instruções, trocas de contexto e aloca… | ✅ | #375 | `xtask/src/orcamento.rs` (`--antes PASTA --depois PASTA`: média, variação e diferença com piso de ruído de 10%; trocas de contexto do gateway parado no Linux); aceite: contar instruções (`perf_event`) e alocações (alocador contador no gateway) · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Nove testes cobrem contagem de instrucoes e alocacoes, antes/depois e piso de ruido; todos passaram. | — |
| 62.9 | Fotos de tela com procedência: cada captura guarda commit e imagem da máquina do… | 🟡 | #375 | `xtask/src/capturas/procedencia.rs` (`procedencia.json` com commit, imagem do runner, Chrome e sistema; `--aprovar`/`--do-log` exigem `--execucao N`; teste `fotos_aprovadas_tem_procedencia`); aceite: primeira promoção real das fotos-base a partir de uma execução do CI · #428: as 94 fotos aprovadas agora trazem `procedencia.json` | — |
| 62.10 | Ouvintes que podem se descadastrar no meio do disparo sem pular ninguém nem disp… | ✅ | #323 | barramento (`crates/zylos-live-comm/src/event_bus.rs`) e ganchos conferidos; teste `ouvinte_que_sai_no_meio_nao_atrapalha_os_outros` | — |
| 62.11 | Documentação que roda: exemplos citados nos guias viram testes executados no CI… | ✅ | #349 | Em `examples/tests/guias.rs`: blocos ```` ```toml bot ```` e ```` ```toml provedores ```` dos guias passam pelos carregadores de verdade | — |
| 62.12 | Detector de vazamento nos testes do gateway e do daemon: ao fim do teste, sessõe… | ✅ | #349 | Em `apps/zylos-gateway/src/execucoes_api.rs`: `ExecucoesState::presas()` acusa execução terminada ainda segura; teste `execucao_terminada_fica_solta` | — |
| 62.13 | Guarda contra dublê de teste em produção: regra no `deny.toml` impede que gatewa… | ✅ | #323 | `deny.toml` bane `zylos-modelo-falso` fora de `zylos-pensar`/`zylos-gateway` e as features de teste; teste `xtask/src/dubles.rs` (`dubles_so_em_teste`); `cargo deny check bans` reprova ao pôr o dublê no daemon | — |

### F65 — Robusto no PC, entrega sem duplicar, navegador e juízes medidos (rodada de 35 links)

Aprovada pelo Victor em 2026-12-16 (21 itens). Plano: `docs/PLANO-100.md`, seção F65. Análise: `docs/reverse-engineering/rodada-35-links-2026-12-16.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 65.1 | Windows sem travar. Comando que o bot roda vai num Job Object (some com filhos e… | ⬜ | — | — | — |
| 65.2 | Orçamento único de processos pesados. Um contador da máquina limita quantos buil… | ⬜ | — | — | — |
| 65.3 | PC acordado enquanto o laço noturno roda. O daemon pede ao Windows para não dorm… | ⬜ | — | — | — |
| 65.4 | Hora de liberação da cota lida no texto do erro. "try again in 2 hours", "resets… | ⬜ | — | — | — |
| 65.5 | Bateria de testes de quem pode entrar. Sobe o gateway de verdade numa pasta temp… | ⬜ | — | — | — |
| 65.6 | Tarefa só começa com briefing completo. Antes de abrir conversa de código ou sub… | ⬜ | — | — | — |
| 65.7 | Mensagem nunca vai duas vezes. (a) No Telegram, o último `update_id` tratado é g… | ⬜ | — | — | — |
| 65.8 | Relatório publicado sem segredo, nem por hash. O que vai para PR, Telegram ou te… | ⬜ | — | — | — |
| 65.9 | Memória das tentativas do laço noturno. Cada tentativa guarda o problema que ata… | ⬜ | — | — | — |
| 65.10 | Juízes medidos com matriz de acerto. Cada juiz (preso 52.5, revisão F50, candida… | ⬜ | — | — | — |
| 65.11 | Foto de tela sem vazamento. Antes de mandar a captura ao modelo, apaga tudo fora… | ⬜ | — | — | — |
| 65.12 | Comandos instantâneos sem modelo no controle do PC e do celular: "rolar", "volta… | ⬜ | — | — | — |
| 65.13 | Navegador que acha o botão mesmo quando a página muda. Cada passo guarda todos o… | ⬜ | — | — | — |
| 65.14 | Pedir aprovação pelo campo, não pelo nome da ação. Campo de cartão, senha ou bot… | ⬜ | — | — | — |
| 65.15 | Extração de página conferida na fonte. Valor extraído que não aparece na página… | 🟡 | #419 | Em `crates/zylos-rastreador/src/ancoragem.rs`: valor que não está na página vira nulo; página de desafio vira `ERRO_DESAFIO` | aceite: extração com modelo real |
| 65.16 | Grafo de código não esquece função por engano. Na atualização, símbolo só sai se… | 🟡 | #419 | Em `crates/zylos-grafo-codigo/src/lib.rs` (`atualizar`): símbolo só sai quando some do texto; texto cortado mantém a versão antiga | aceite: ligar ao indexador |
| 65.17 | Gravação de tela vira roteiro. O Victor grava um procedimento; o zylos transcrev… | 🟡 | #419 | Em `crates/zylos-computer-view/src/roteiro_gravacao.rs`: pausas, marcas e roteiro em Markdown a partir da transcrição | aceite: ligar à gravação com o whisper local (64.7) |
| 65.18 | Modo de resposta direto. Estilo opcional para chat e Telegram: ação primeiro, pa… | 🟡 | #419 | Em `crates/zylos-agente/src/modo_direto.rs`: instrução, `conferir` e `aparar` | aceite: ligar ao chat e ao Telegram |
| 65.19 | Skill "web moderna" para o bot que faz sites. Busca e traz só o guia necessário… | ✅ | #419 | Em `skills/web-moderna/SKILL.md`: skill própria (crédito ao modern-web-guidance, CC-BY-4.0), passa no lint | — |
| 65.20 | zword como servidor MCP opcional para "o que faz este programa", sem construir d… | 🟡 | #419 | Em `apps/zylos-cli/src/mcp.rs`: preset `zword` com `--sha256`; o binário é conferido antes de iniciar | aceite: hash da versão real no PC |
| 65.21 | Comparar telas por números. Médias por zona e percentis de luz e cor entre a fot… | 🟡 | #419 | Em `crates/zylos-visual-qa/src/zonas.rs`: `comparar_png` por grade de zonas com tolerância | aceite: ligar ao fluxo de QA visual |

### F66 — Jurídico mais seguro: prazos, processos e peças

Aprovada pelo Victor em 2026-12-16 (16 itens, com a nota fiscal). Plano: `docs/PLANO-100.md`, seção F66. Análise: `docs/reverse-engineering/juridico-2026-12-16.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 66.1 | Calendário forense. Feriados nacionais (Páscoa calculada), recesso de 20/12 a 2… | 🟡 | #408 | Em `crates/zylos-juridico/src/calendario.rs`: dias úteis do CPC com feriados fixos e móveis, recesso e feriados locais | aceite: prazo real conferido contra o calendário do tribunal |
| 66.2 | Número CNJ completo. Dígito verificador (módulo 97) e tribunal pelo J.TR, junto… | 🟡 | #409 | Em `crates/zylos-juridico/src/cnj.rs`: dígito verificador módulo 97, tribunal e índice do DataJud (2 testes) | aceite: números reais de vários tribunais |
| 66.3 | `zylos processo <CNJ>` pelo DataJud. Capa e movimentações pela API pública do C… | 🟡 | #409 | Em `apps/zylos-cli/src/processo.rs` e `crates/zylos-juridico/src/datajud.rs`: `zylos processo` com recibo de saída e movimentações vistas | aceite: consulta real ao DataJud com chave |
| 66.4 | DJEN por nome de parte ou empresa. Pela API oficial (`nomeParte`, sem captcha),… | ⬜ | — | — | — |
| 66.5 | Acervo de leis a partir do ctresb/leis. Conversor Markdown→JSONL no formato que… | ⬜ | — | — | — |
| 66.6 | Busca por texto no acervo e referência auditável. Índice SQLite FTS5 por artigo… | ⬜ | — | — | — |
| 66.7 | Vigência no tempo. Quarto veredito ⏳ quando a redação citada não valia na data… | ⬜ | — | — | — |
| 66.8 | Datas e valores na prosa. O `exner` e o `ato` reprovam número, data ou valor da… | ⬜ | — | — | — |
| 66.9 | Voz forense. Em `voz.rs`: isenções para fórmulas forenses, *in verbis* e interv… | ⬜ | — | — | — |
| 66.10 | Contraditório adversarial. Papéis "juiz" e "adversário" com modelos diferentes… | ⬜ | — | — | — |
| 66.11 | Anonimizar na origem em processo sigiloso. A máscara da 35.7 passa a cobrir núm… | 🟡 | #408 | Em `crates/zylos-egress/src/anonimizar.rs` e `crates/zylos-agente/src/mascara_provedor.rs`: processo em segredo vira marcas antes de sair | aceite: caso real em segredo com modelo remoto |
| 66.12 | Hash de prova e fonte que mudou. SHA-256 dos autos e de cada peça no `zylos aut… | ⬜ | — | — | — |
| 66.13 | Índice dos autos com página e linha para o agente navegar. | ⬜ | — | — | — |
| 66.14 | Prazo de guarda dos dados de caso e rascunhos, com "apagar agora". | ⬜ | — | — | — |
| 66.15 | Provas de comportamento jurídico. Casos exige/proíbe (não inventar alíquota, nã… | ⬜ | — | — | — |
| 66.16 | Nota fiscal de honorários (NFS-e nacional). DPS, assinatura XML-DSig e mTLS com… | ⬜ | — | — | — |

### F67 — Controle do computador seguro e rápido (ideias do DeskDive)

Aprovada pelo Victor em 2026-12-16 (12 itens). Plano: `docs/PLANO-100.md`, seção F67. Análise: `docs/reverse-engineering/deskdive-2026-12-16.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 67.1 | O humano retoma na hora. Ganchos de baixo nível do Windows olham o mouse e o tec… | 🟡 | #464 | Em `apps/zylos-desktop/src-tauri/src/computador/mod.rs`: cursor que andou mais de 4 px desde o último clique recusa a ação e pausa o agente 3 s (teste `mouse_mexido_pela_pessoa_pausa_o_agente`); faltam os ganchos de baixo nível do Windows e Esc duas vezes | aceite: no PC, a pessoa mexe o mouse no meio de uma tarefa e o agente para |
| 67.2 | Nada fica apertado ao parar. O controle anota teclas e botões pressionados e, ao… | ✅ | #414 | Em `apps/zylos-desktop/src-tauri/src/computador/maquina.rs`: `soltar_tudo` solta teclas e botões; `parar_tudo` em outra thread | — |
| 67.3 | A barra do zylos fica fora do print. A barra de controle usa `WDA_EXCLUDEFROMCAP… | 🟡 | #414 | Em `apps/zylos-desktop/src-tauri/src/`: barra do modo assistido com `content_protected(true)` | aceite: conferir no PC que o print não mostra a barra |
| 67.4 | Ação aprovada só roda se a tela ainda for a mesma. Na hora de executar uma ação… | 🟡 | #464 | Em `apps/zylos-desktop/src-tauri/src/computador/mod.rs`: antes de clicar ou digitar compara um print novo com o último visto (hash 9x8, mais de 10 bits recusa; testes `clique_recusado_se_a_tela_mudou_desde_o_print`, `impressao_igual_para_a_mesma_imagem`); falta expirar a aprovação em 10 s | aceite: no PC, a tela muda entre a aprovação e o clique e a ação é recusada |
| 67.5 | Trava de repetição. Quatro cliques ou teclas idênticos seguidos no mesmo ponto s… | ✅ | #414 | Em `apps/zylos-desktop/src-tauri/src/computador/mod.rs` (`conferir_repeticao`): a 4ª ação igual seguida é recusada | — |
| 67.6 | Vários monitores e coordenadas de 0 a 1. `maquina.rs` deixa de usar só a tela pr… | 🟡 | #464 | Em `apps/zylos-desktop/src-tauri/src/computador/maquina.rs`: `compor()` junta todos os monitores na área virtual e o clique no Windows usa `SetCursorPos` (teste `compor_junta_os_monitores_nas_posicoes`); faltam coordenadas de 0 a 1 e DPI por monitor | aceite: no PC com 2 monitores, print e clique no segundo monitor |
| 67.7 | Rastro sem o texto digitado. O rastro do controle guarda só os campos declarados… | ✅ | #414 | Em `apps/zylos-desktop/src-tauri/src/computador/mod.rs` (`argumentos_para_rastro`): o rastro não guarda o texto digitado | — |
| 67.8 | Cada ação tem número de rodada. Pedido de ação leva execução, rodada e id do pri… | ⬜ | — | — | — |
| 67.9 | Conferir o resultado, barato primeiro. Liga a comparação local que já existe (dH… | ⬜ | — | — | — |
| 67.10 | Clique por descrição. "Clique no botão Salvar": o zylos recorta a região, pede o… | ⬜ | — | — | — |
| 67.11 | Medidor e diagnóstico do controle. Mede captura, clique e parada (p50/p95) e rod… | ⬜ | — | — | — |
| 67.12 | Mostrar na tela o que o bot vai fazer. Camada transparente desenha círculo, seta… | ⬜ | — | — | — |

### F68 — Motor local próprio (MoE grande em SSD, RAM e GPU, treinado com professores)

Aprovada pelo Victor em 2026-12-17 (15 itens). Plano: `docs/PLANO-100.md`, seção F68. Análise: `docs/reverse-engineering/motor-local-2026-12-17.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 68.1 | Bancada de medição e planejador "cabe ou não cabe" para modelos locais: llmfit (… | ⬜ | — | — | — |
| 68.2 | Qwen4-35B-A3B (alvo do nosso próprio modelo, decisão do Victor em 2026-12-19) pe… | ⬜ | — | — | — |
| 68.3 | Nosso Qwen4 em ~4 bits por destilação com quantização no treino (QUASAR: o origi… | ⬜ | — | — | — |
| 68.4 | Crate `zylos-motor`, armário de experts: cada expert num bloco contínuo no arqui… | ⬜ | — | — | — |
| 68.5 | Cache de experts em camadas: lugares reservados por camada ajustados pela taxa d… | ⬜ | — | — | — |
| 68.6 | Adivinhador de experts em degraus: v1 por tabelas (camada anterior e token anter… | ⬜ | — | — | — |
| 68.7 | Menos experts quando dá: palavra fácil usa metade dos experts e a importante usa… | ⬜ | — | — | — |
| 68.8 | Rascunho rápido com o próprio modelo: primeiro a cabeça MTP que já vem no Qwen4,… | ⬜ | — | — | — |
| 68.9 | Memória de conversa paginada com prefixo compartilhado e compactação para o SSD… | ⬜ | — | — | — |
| 68.10 | Placa de vídeo sem derrubar o PC: o motor vigia temperatura, energia e memória… | ⬜ | — | — | — |
| 68.11 | Esteira de dados dos professores da GhostCLI: gerar e auditar em chamadas separa… | ⬜ | — | — | — |
| 68.12 | Ensinar sem esquecer: auto-destilação no próprio texto do modelo com o professor… | ⬜ | — | — | — |
| 68.13 | Pensar menos sem errar mais: treino por reforço que desestimula só as hesitações… | ⬜ | — | — | — |
| 68.14 | Laço de pensamento por adaptador em modelo pronto, preservando o original (com u… | ⬜ | — | — | — |
| 68.15 | Ideias de agente: documento enorme lido por código como variável, validador de c… | ⬜ | — | — | — |

### F69 — Raspagem mais forte (página com JavaScript, PDF, sites que bloqueiam robôs)

Aprovada pelo Victor em 2026-12-17 (4 itens). Plano: `docs/PLANO-100.md`, seção F69. Análise: `docs/reverse-engineering/raspagem-firecrawl-scrapling-2026-12-17.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 69.1 | `web.ler` em cascata: HTTP e, se a página precisar de JavaScript, o navegador próprio | ⬜ | — | — | — |
| 69.2 | Ler PDF (com texto) e DOCX no `web.ler` e no `web.rastrear`, com limites | ⬜ | — | — | — |
| 69.3 | Modo furtivo opcional por domínio: impersonação HTTP, navegador furtivo, desafio Cloudflare, proxies | ⬜ | — | — | — |
| 69.4 | Seletores adaptativos no `Extracao::Seletores` do rastreador | ⬜ | — | — | — |

### F70 — Explicar falhas com prova (ideias do NVIDIA AutoFA)
Aprovada pelo Victor em 2026-12-18 (12 itens). Plano: `docs/PLANO-100.md`, seção F70. Análise: `docs/reverse-engineering/autofa-2026-12-18.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 70.1 | Coorte com identidade: cada teste roda exatamente o conjunto de tarefas que dec… | ⬜ | — | — | — |
| 70.2 | Escopo da evidência: o juiz só recebe campos permitidos (`Escopo::SoRastro`/`Co… | ⬜ | — | — | — |
| 70.3 | Janelas com recibo de omissão: estender `rastro.rs::Fatia` para registrar o que… | ⬜ | — | — | — |
| 70.4 | Recibo de prova e "não sei": checagem determinística antes do juiz (rastro ause… | ⬜ | — | — | — |
| 70.5 | Rubrica versionada: critérios de avaliação em TOML com hash canônico (corpo, cr… | ⬜ | — | — | — |
| 70.6 | Veredito tirado dos critérios: o juiz informa o status de cada critério (apoiad… | ⬜ | — | — | — |
| 70.7 | Triagem de trapaça sem modelo: procurar no rastro acesso à resposta (git log/sh… | ⬜ | — | — | — |
| 70.8 | Vitória suja fora do placar: separar ato de trapaça de exposição acidental; pas… | ⬜ | — | — | — |
| 70.9 | Citação conferida: cada afirmação do juiz aponta passo + hash do rastro; citaçã… | ⬜ | — | — | — |
| 70.10 | Controles negativos: o contrato fail-to-pass do minerador ganha casos que NÃO d… | ⬜ | — | — | — |
| 70.11 | Lista de tipos de falha: código fixo e lado (modelo, harness, avaliador) contad… | ⬜ | — | — | — |
| 70.12 | Julgamento guardado: cache por sha256(rubrica + modelo + conteúdo da execução);… | ⬜ | — | — | — |

### F72 — Não perder, não repetir, não vazar (ideias do Omega)
Aprovada pelo Victor em 2026-12-19 (14 itens). Plano: `docs/PLANO-100.md`, seção F72. Análise: `docs/reverse-engineering/omega-2026-12-19.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 72.1 | Gravação que sobrevive a queda de energia: `escrita_segura.rs::gravar_atomico` … | ⬜ | — | — | — |
| 72.2 | Parar se não deu para anotar: quando `efeitos.rs::LivroEfeitos` não consegue gr… | ⬜ | — | — | — |
| 72.3 | Segredo cortado ao meio também é escondido: `RedatorFluxo::empurrar(&str) -> St… | ⬜ | — | — | — |
| 72.4 | Aprovou isto, roda exatamente isto: o sha256 dos argumentos canônicos aprovados… | ⬜ | — | — | — |
| 72.5 | Um dono por execução + plano de volta: retomar só com `UPDATE ... WHERE estado … | ⬜ | — | — | — |
| 72.6 | Acabamento dos recibos: forma canônica única (chaves ordenadas, recusa CR/LF/NU… | ⬜ | — | — | — |
| 72.7 | Apagar com volta atrás na memória: o que a limpeza automática apaga vai para lá… | ⬜ | — | — | — |
| 72.8 | Pastas protegidas com impressão digital: raiz Merkle de (caminho, tipo, tamanho… | ⬜ | — | — | — |
| 72.9 | "O que ele sabia em 12/03?": cada lembrança ganha `vale_de/vale_ate` e `anotada… | ⬜ | — | — | — |
| 72.10 | Saída para a internet sem truque de DNS: resolve uma vez, confere (nega privado… | ⬜ | — | — | — |
| 72.11 | Abrir arquivo sem cair em atalho trocado: leitura que recusa ponto de reanálise… | ⬜ | — | — | — |
| 72.12 | Variáveis perigosas barradas ao iniciar programas filhos: o lançador remonta o … | ⬜ | — | — | — |
| 72.13 | Programas externos conferidos: docker e git chamados pelo zylos ficam presos a … | ⬜ | — | — | — |
| 72.14 | Resposta atrasada não entra: o canal de envio confere fase da execução e id do … | ⬜ | — | — | — |

### F73 — Ponte para programas sem API (ideias do bridge-anything e do REA)
Aprovada pelo Victor em 2026-12-19 (14 itens). Plano: `docs/PLANO-100.md`, seção F73. Análise: `docs/reverse-engineering/bridge-anything-2026-12-19.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 73.1 | Portão legal e de privacidade antes de tudo: ferramenta `ponte.autorizar` grava… | ⬜ | — | — | — |
| 73.2 | Onde o dado mora: varre a pasta de instalação, configs (`*.ini`, `*.config`, `*… | ⬜ | — | — | — |
| 73.3 | Diff de uma ação: fotografa banco e arquivos, faz UMA ação no programa (19.G1),… | ⬜ | — | — | — |
| 73.4 | Evidência com grau de certeza: cada fato do livro (14.4) ganha `confianca` (obs… | ⬜ | — | — | — |
| 73.5 | Mapa com três provas: tabela só entra no mapa com estrutura do banco + comando… | ⬜ | — | — | — |
| 73.6 | Anonimizar antes de sair da máquina: nomes, CPF, telefones e e-mails trocados e… | ⬜ | — | — | — |
| 73.7 | SQLite lido com segurança: sempre numa cópia privada com o `-wal` (teto de tama… | ⬜ | — | — | — |
| 73.8 | Leitor de dBase/FoxPro (`.dbf`, índices `.cdx/.ndx`, memos `.dbt/.fpt`) só leit… | ⬜ | — | — | — |
| 73.9 | Firebird, SQL Server, Postgres e MySQL só com usuário de leitura numa cópia ou… | ⬜ | — | — | — |
| 73.10 | Leitor de Access antigo (`.mdb`, formato Jet) próprio em Rust, só leitura; Acce… | ⬜ | — | — | — |
| 73.11 | Ponte gerada: do mapa provado sai API REST, MCP e comando de terminal pelo catá… | ⬜ | — | — | — |
| 73.12 | Escada de caminhos por área: API oficial → arquivos de troca que o programa já… | ⬜ | — | — | — |
| 73.13 | Ferramentas da ponte que não travam o agente: erro com tipo (`selecao`, `nao_re… | ⬜ | — | — | — |
| 73.14 | Piloto com 2 programas reais de teste (instalações de teste, dados anonimizados… | ⬜ | — | — | — |

### F74 — Pedaços melhores para a busca (ideias do chonkie)
Aprovada pelo Victor em 2026-12-20 (12 itens). Plano: `docs/PLANO-100.md`, seção F74. Análise: `docs/reverse-engineering/chonkie-2026-12-19.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 74.1 | Contador de tokens comum: crate pequeno com `tokenizers` (hoje só no caminho ONN… | ⬜ | — | — | — |
| 74.2 | Banco de medida de cortes: a avaliação de 200 perguntas da F22 compara estratégi… | ⬜ | — | — | — |
| 74.3 | Pedaços medidos em tokens: opção em `pedacos` com junção gulosa por tokens, míni… | ⬜ | — | — | — |
| 74.4 | Tabelas com cabeçalho em cada pedaço: Markdown, HTML, CSV e XLSX cortadas por li… | ⬜ | — | — | — |
| 74.5 | Código cortado por função e classe no RAG reaproveitando o tree-sitter de `zylos… | ⬜ | — | — | — |
| 74.6 | Contexto do vizinho e do documento: refinaria depois do corte com prefixo, sufix… | ⬜ | — | — | — |
| 74.7 | Corte semântico local: e5 ONNX compara janela de frases com a próxima, suaviza c… | ⬜ | — | — | — |
| 74.8 | Late chunking local: o e5 ONNX de `embeddings_onnx.rs` já devolve vetores por to… | ⬜ | — | — | — |
| 74.9 | Corte por modelo de linguagem, desligado por padrão: trechos de até 128 tokens n… | ⬜ | — | — | — |
| 74.10 | Regras de corte como dados: níveis de delimitadores em TOML (parágrafo, frase, p… | ⬜ | — | — | — |
| 74.11 | Ver os pedaços: `zylos rag pedacos --ver` gera HTML com cor por pedaço, tokens e… | ⬜ | — | — | — |
| 74.12 | Versão do corte e reindexação: cada índice guarda a estratégia de corte que gero… | ⬜ | — | — | — |

### F75 — Ideias dos projetos Rust do Rustyard
Aprovada pelo Victor em 2026-12-20 (17 itens). Plano: `docs/PLANO-100.md`, seção F75. Análise: `docs/reverse-engineering/rustyard-2026-12-19.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 75.1 | Nunca comprimir saída de comando que falhou: saída com código diferente de zero… | ⬜ | — | — | — |
| 75.2 | Corte certo e reversível: resultado de busca no formato `arquivo:linha:` é cort… | ⬜ | — | — | — |
| 75.3 | Juntar erros de build repetidos com chave normalizada e contagem, sem mexer em … | ⬜ | — | — | — |
| 75.4 | Governo por provedor num módulo só: teto de pedidos simultâneos que encolhe qua… | ⬜ | — | — | — |
| 75.5 | Detector de agente travado: se ninguém posta há X segundos e alguém espera resp… | ⬜ | — | — | — |
| 75.6 | "Ocupado" e "ocioso" sem piscar: 3 confirmações (teto de 700 ms) antes de dizer… | ⬜ | — | — | — |
| 75.7 | Identidade de processo no supervisor: pid + marca de início + grupo do processo… | ⬜ | — | — | — |
| 75.8 | Fechamento limpo de tarefa: nada entra numa tarefa já encerrada ou cancelada (b… | ⬜ | — | — | — |
| 75.9 | Escrita com "versão esperada": gravar memória, cartão ou página só se a versão … | ⬜ | — | — | — |
| 75.10 | Escrita atômica à prova de Windows: arquivo temporário com nome imprevisível cr… | ⬜ | — | — | — |
| 75.11 | Política que não se inventa sozinha: guardar quais campos estavam no arquivo de… | ⬜ | — | — | — |
| 75.12 | Regra de risco não dispara em frase negada: um padrão documentado ("nunca leia … | ⬜ | — | — | — |
| 75.13 | Decisão de permissão num lugar só: CLI, ganchos e processos usam a mesma função… | ⬜ | — | — | — |
| 75.14 | Teste que varre o código: reprova leitura de variável de ambiente ou pasta pess… | ⬜ | — | — | — |
| 75.15 | Catálogo de extratores por site: API oficial antes de HTML; extrator genérico d… | ⬜ | — | — | — |
| 75.16 | Procedência do dado raspado: cada dado diz de onde veio (local, nuvem, plano B)… | ⬜ | — | — | — |
| 75.17 | Prova com a força certa no assimilador: cada comportamento portado exige evidên… | ⬜ | — | — | — |

### F76 — Agir na tela sem susto (ideias do NVIDIA NOCA)
Aprovada pelo Victor em 2026-12-21 (10 itens). Plano: `docs/PLANO-100.md`, seção F76. Análise: `docs/reverse-engineering/noca-2026-12-21.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 76.1 | Depois de uma queda, nada de aprovação antiga nem troca de modelo: na retomada a… | ⬜ | — | — | — |
| 76.2 | Tecla e clique em três estados: cada evento de entrada fica anotado como enviado… | ⬜ | — | — | — |
| 76.3 | Três conferências antes do clique e um prazo só: hash do plano aceito, conferênc… | ⬜ | — | — | — |
| 76.4 | Aprovação amarrada à configuração da ferramenta: a impressão digital da configur… | ⬜ | — | — | — |
| 76.5 | Copiar arquivos sem nunca sobrescrever escondido: troca de nome que recusa desti… | ⬜ | — | — | — |
| 76.6 | Referência estável a botões da tela: cada elemento lido pela acessibilidade (UIA… | ⬜ | — | — | — |
| 76.7 | Servidor MCP só é aceito se for exatamente o processo que o zylos lançou: a iden… | ⬜ | — | — | — |
| 76.8 | Cada papel do bot recebe só o contexto de que precisa, com aviso do que ficou de… | ⬜ | — | — | — |
| 76.9 | Terminal que sabe quando o comando acabou, em que pasta está e se deu certo: mar… | ⬜ | — | — | — |
| 76.10 | Limpeza e saúde honestas: resultado de limpeza agregado pelo pior caso, saúde po… | ⬜ | — | — | — |

---

### F77 — Modelos de decisão
Aprovada pelo Victor em 2026-12-21 (11 itens). Plano: `docs/PLANO-100.md`, seção F77. Análise: `docs/reverse-engineering/modelos-decisao-2026-12-17.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 77.1 | Encaixe de "decisor" trocável em Rust: recebe o estado do caso e as opções e dev… | ⬜ | — | — | — |
| 77.2 | Primeiro decisor sem custo pela GhostCLI: GLM-5.3-Flash responde com a probabili… | ⬜ | — | — | — |
| 77.3 | Guardar cada decisão real e o que aconteceu depois como dado de treino, anonimiz… | ⬜ | — | — | — |
| 77.4 | Portão de avaliação: compara o decisor com as regras de hoje (acerto e calibraçã… | ⬜ | — | — | — |
| 77.5 | Rotulagem pelos professores da GhostCLI (Opus, Fable, GPTAstra) com alvos suaves… | ⬜ | — | — | — |
| 77.6 | Treinar um decisor pequeno de licença Apache (0,6B a 4B, por exemplo Kev ou Deci… | ⬜ | — | — | — |
| 77.7 | Quantizar o decisor em Q8_0 e recalibrar; o portão (77.4) confere que acerto e c… | ⬜ | — | — | — |
| 77.8 | Rodar o decisor no processador dentro do zylos via llama.cpp em Rust (llama-cpp-… | ⬜ | — | — | — |
| 77.9 | Microsoft Decision 1.1 (só API) e Nemotron 3.5 Decision como provedores opcionai… | ⬜ | — | — | — |
| 77.10 | Laço noturno do decisor: o laço noturno (43.14/43.15) lê os erros do dia, um mod… | ⬜ | — | — | — |
| 77.11 | Decisor com especialistas: um adaptador LoRA por ponto de decisão sobre o mesmo… | ⬜ | — | — | — |

## Log cronológico

### 2026-11-29 — Início

- Trackrecord criado a partir de `docs/PLANO-100.md`. CI do `master` (`caf7c22`, PR #55) em andamento no momento da criação.

- PR #56 (trackrecord) com CI verde e mergeado (`e801bf2`).

### 2026-11-29 — F13 lote 1 (PR #58): Windows, Docker e caos

- 13.2: testes de Docker pulam com mensagem e viram falha com `ZYLOS_EXIGIR_DOCKER=1`. 21 cenários E2E de `tests/zylos-e2e` (E.2.1 a E.2.20 e o "benchmark final") apagados: estavam todos `#[ignore]` e chamavam rotas que o gateway não tem (`/api/v1/hitl/*`, `/api/v1/tasks`, `/api/v1/sandbox/*/execute`...). O que prometiam fica com F15, F17, F21, F22 e os testes de caos.
- 13.8: testes de caos com o binário real. Os testes acharam três bugs, corrigidos no mesmo PR (ver linha 13.8).
- Auditoria local: `cargo test -p zylos-gateway -p zylos-e2e -p zylos-sandbox -p zylos-agente` verde; clippy `-D warnings` limpo nos crates tocados.

### 2026-11-29 — Regra "tudo em Rust"

- O Victor lembrou que o sistema é todo em Rust. Virou a regra 7 do trackrecord, com as exceções escritas, e a tarefa 13.10. Levantamento no `master`: todo o runtime (apps e crates) já é Rust; fora dele há o protótipo SolidJS do desktop (5 `.tsx`, 2 `.ts`, sai no F19), 2 arquivos JS de carga do cockpit (exceção b), 8 scripts Python de skills (exceção a), 6 scripts de benchmark (exceção c, menos o `modelo_falso.py`, que vira Rust) e 5 scripts de desenvolvimento (13.10). Os testes novos do F13 (caos, exemplos) são Rust.

### 2026-11-29 — F13 lote 2 e parte do 3 (PR #58)

- Exemplos (13.4), tabela de estado (13.6), detector de simulação e regra 7 em teste Rust (13.5), `cargo deny` bloqueando (13.9) e workflow noturno com modelo real (13.7).
- O job novo do Windows achou 2 bugs reais, corrigidos: origin local com `\` no `github.abrir_pr` e pasta não canonizada no `documentos.importar`.
- `cargo deny` achou 6 avisos: 3 resolvidos com `cargo update`, 3 viraram exceções com motivo; o do SQLite virou a tarefa 13.11.
- Falta no F13: 13.10 (scripts Python/JS para Rust) e 13.11 (migração do sqlx).

### 2026-11-29 — CI do PR #58 (run 239, 387ebc7)

- 16 de 17 jobs verdes: Check, MSRV, Clippy, Rustfmt, Test Suite, Test Docker, caos, Exemplos, cargo deny, Imagem Docker, WASM, E2E, Build Release, Docs, Cobertura.
- Windows falhou em 6 testes, todos por "Image pull failed": o Docker do runner Windows roda contêineres Windows. Correção em 75c40d4: os testes só usam Docker quando ele roda contêineres Linux; senão pulam com mensagem.
- Depois do merge do F28A (PR #57) no PR: os 5 testes de caos falharam em Linux, Windows e cobertura. Causa: a sondagem de ferramentas do F28A só aceitava suporte nativo se o modelo chamasse exatamente a `eco`; um provedor com tool calling que escolhe outra ferramenta caía no modo texto e nunca via o resultado. Corrigido em `cerebro.rs` (qualquer chamada nativa prova o suporte) com teste `sondagem_aceita_chamada_nativa_de_outra_ferramenta`.

### 2026-11-29 — F28A (PR #57)

- 28.1 a 28.6 entregues e auditadas: clippy `-D warnings` limpo nos 5 pacotes tocados; `cargo test` de zylos-pensar, zylos-agente, zylos-gateway, zylos-cli e zylos-e2e: 544 testes, 0 falhas.
- Execução real: gateway + CLI contra servidor que imita o Ollama sem ferramentas (400 "does not support tools"); descoberta, gravação da ficha `ollama-sala.lan` com `rede_interna`, bot respondendo 403 por ferramentas por texto, recusa de `fora.lan`→8.8.8.8 e 422 sem opt-in.
- Pendências: benchmark 8/10 com modelo pequeno real e Ollama real em outro PC (registro do Ollama e Hugging Face bloqueados no ambiente de nuvem). Status geral da fase segue 🔵 até F28B.

### 2026-11-29 — F17 (execução de código sem Docker)

- Escada de executores (`docker`, `podman`, `wasm`; `wsl` como ferramenta com aprovação). Os mesmos 12 casos passaram no WASM, no Docker e no Podman reais; gateway real só com WASM respondeu "média = 18" a um bot. 17.6 (WSL) entregue, auditoria pendente num Windows com WSL. Decisão: WSL fora da escada padrão por ter isolamento fraco; vira `codigo.executar_wsl` (pede aprovação), ou entra na escada se o usuário puser `wsl` em `ZYLOS_CODIGO_EXECUTORES`. Rust: ok (Python e JS em WASM são código convidado). PR #60.

### 2026-11-29 — PR #58 mergeado (run 251, f573deb)

- 20 de 20 jobs verdes; merge em `1ac21d8`. 13.1 a 13.6, 13.8 e 13.9 viram ✅. O 13.7 fica 🟡 até o noturno rodar com os segredos (ou terminar com o aviso).
- Antes do verde, o CI achou mais 4 problemas, corrigidos no PR: o Docker Hub anônimo respondia 429 aos 4 testes que puxavam `alpine:3.19` ao mesmo tempo (agora o job baixa antes, com espelho); dois cenários de caos em paralelo recebiam a mesma porta e um conversava com o gateway do outro (portas registradas e subida que confere o processo); o `docs/ferramentas.md` gerado no Windows tinha `codigo.executar_wsl` e o do Linux não (a referência documenta sempre); e o Chrome do runner Windows passou dos 20 s para abrir (limite de 60 s e erro imediato se o processo sair).
- O merge do F17 (#60) no PR trocou o `sistema_dos_conteineres` pelo `os_type` do master e os testes Docker de `codigo.executar` pelos de WASM.

### 2026-11-30 — F14 no PR #64

- 14.1 a 14.10 rebaseados sobre o master `1ac21d8`; um PR só com commits separados por bloco (egress, depois livro). Auditoria local verde (ver linhas). Fora do escopo e anotado: o `zylos-desktop` tem um import não usado no Linux (fica fora do CI; vai com o F19).

### 2026-11-29 — F19 lote 1: casca Tauri com o cockpit e gateway embutido (#59)

- App desktop reconstruído: Tauri v2 em Rust com o cockpit Leptos como interface única; SolidJS, `package.json`, Vite, TypeScript e o crate `zylos-desktop` (4.653 linhas de tipos sem uso) apagados. Build sem Node (`trunk` + `cargo tauri`); `release.yml` trocado de `npx tauri` para `cargo tauri`.
- Gateway: origens do Tauri (`tauri://localhost`, `http(s)://tauri.localhost`) aceitas pela trava "só desta máquina" e pelo CORS; teto no encerramento (as conexões SSE prendiam o Ctrl+C para sempre).
- Auditoria: app aberto num Xvfb com o gateway real e um provedor falso; o chat respondeu "Dá 42." chamando `matematica.calcular`; queda do gateway, segunda instância, fechar janela, Ctrl+Q, kill -9 do desktop e tela de erro conferidos (detalhes nas linhas 19.A*). Prints em `f19-desktop/` na pasta do projeto.
- Assinatura de código continua sem compra (decisão 2): nada neste lote depende dela.

### 2026-11-29 — F17: auditoria do WSL no Windows real (17.6)

- Rodado no PC do Victor (Windows, WSL 2, numa worktree separada do master): `cargo build -p zylos-cli --release` ok, `zylos-cli sandbox preparar-wsl` instalou a distro `zylos-sandbox`, `zylos-cli doutor` passou de "não existe" para "pronta". Isolamento 6/6.
- Bug encontrado e corrigido (#63): com `exec timeout -s KILL`, o `wsl.exe` devolve 9 e o executor não marcava a execução como morta. Agora 9 e 137 contam como morto; o WSL entrou em `tests/executores.rs` e passou os 12 casos no mesmo PC.
- Fora da F17, anotado: 10 testes de `screen_share` falham no Windows por usarem `Command::new("echo")`.
- Falta só o aceite "média com Python no desktop", que depende do F19. Rust: ok.

### 2026-11-30 — 13.10 (tudo em Rust, PR #61)

- Scripts de desenvolvimento viraram o crate `xtask`; o provedor falso do benchmark virou o exemplo `modelo_falso` do `zylos-e2e`. `write_readmes.py` e `add_inline_docs.py` apagados. Nenhuma linha `PENDENTE 13.10` sobra em `NAO_RUST_PERMITIDO`; fica só a do desktop (19.A1).
- Achado: 5 ícones usados no cockpit não estavam no subconjunto da fonte e apareciam em branco. O teste `icones_do_codigo_estao_na_lista` pega isso daqui em diante.

### 2026-11-30 — ACP completo entra no F27

- O Victor pediu o ACP além do MCP. O plano (`docs/PLANO-100.md`, F27C) passou a ter o ACP nos dois sentidos, em Rust (`crates/zylos-acp`): o zylos como agente dentro do Zed e de outros editores (27.15, 27.20 a 27.24) e como cliente de Claude Code, Codex e Gemini CLI (27.16, 27.25, 27.26), mais configuração dos editores (27.27) e conformidade (27.28). Nove tarefas novas (189 → 198); F27 estimado em 16 a 21 dias. Nada implementado ainda.

### 2026-11-30 — Noturno com modelos reais (13.7) e F14 auditado

- O noturno rodou com OpenAI, Anthropic e os 5 modelos da GhostCLI. A primeira causa de falha era nossa e foi corrigida: os segredos postos pelo PowerShell chegavam com BOM e a OpenAI recusava com 401 (a leitura da chave e o noturno agora tiram BOM e CR/LF). Depois disso o código chega aos provedores, e eles recusam por conta: OpenAI sem créditos (429 `credit_balance_exhausted`), Anthropic sem créditos (400) e GhostCLI com a chave presa a IPs autorizados (403 para o IP do runner). Precisa do Victor.
- Modo por texto (28.4) com modelos reais forçados a ele: as respostas vazias eram o limite de 120 s (GhostCLI lenta), e os erros restantes eram contas de cabeça, porque o DeepSeek raciocinava "No tools listed; just answer" (o provedor põe um sistema próprio por cima do nosso). Correção no #64: lembrete curto do formato no pedido do usuário e 240 s por conta no exemplo 09. GLM-5.3-Flash foi de 5/10 a 10/10 e DeepSeek de 7/10 a 8/10.
- 13.10 auditado depois do merge do #61 no #64. F14: 9 de 10 ✅ pelo CI run 270 (4309d66, 18 de 18 jobs); o 14.8 espera a conferência visual da aba no navegador.

### 2026-11-29 — F19 lote 2: bandeja, notificações com ação e SSE do painel (#67)

- Gateway: `GET /api/v1/eventos/painel`, um SSE enxuto (pendências, concluídas, falhas, quantas rodam) para quem não está olhando o cockpit; reconectar devolve um `resumo` atual.
- Desktop: bandeja com 3 estados e menu de pendências; notificação de aprovação com Aprovar/Negar/Ver (alto risco nunca aprova pela notificação); concluída, falha e pergunta; preferências em `desktop.json`.
- Auditoria: app real num Xvfb com servidores de notificação e de bandeja falsos no D-Bus; aprovar, negar, ver detalhes e clicar no menu conferidos de ponta a ponta. Achado e corrigido: o sinal global do cockpit para "abrir a aba" era descartado quando o efeito rodava de novo, e o clique em "Ver" não trocava a aba.
- CI do #59: clippy no Windows reclamou de variante grande (`Child` maior no Windows); corrigido com `Box<Child>`.

### 2026-11-30 — F19 lote 3: links zylos:// e atalhos (#67)

- Links `zylos://` com lista fechada de rotas; o link só troca de tela, nada dele vira comando. Funciona com o app fechado (o link espera o cockpit carregar) e aberto (a segunda instância repassa).
- Atalhos `Ctrl+N`, `Ctrl+Shift+A` e `F5` no cockpit; os que brigam com o navegador valem só no desktop.
- Auditoria no app real (Xvfb): partida por link, link com o app aberto, link malicioso recusado, os três atalhos e o registro do esquema no Linux.

### 2026-11-30 — F19 lote 3b: pergunta rápida (#67)

- Atalho global (configurável) abre uma janela pequena com o mesmo cockpit em `?rapida`: escolhe o bot, Enter manda, a resposta chega ao vivo com aprovação inline e "Abrir no Zylos" continua na janela principal.
- Achado na auditoria: com `is_focused` o atalho deixava de reabrir a janela depois do `Esc` (o GTK guarda o foco velho). Agora só `is_visible` decide, o que vale porque a janela some ao perder o foco.
- Arrastar arquivo para a janela fica para o 19.B7, junto com o arrastar na janela principal.

### 2026-11-30 — F19 lote 4 (parte 1): anexos e iniciar com o sistema (#67)

- Anexos: o que a pessoa solta no chat (ou na pergunta rápida) vai para `/files` e, ao mandar, é copiado para `anexos/` no espaço da execução; o agente lê com `arquivos.ler`. O gateway só aceita arquivos que ele mesmo guardou.
- Iniciar com o sistema: desligado por padrão, item marcável na bandeja, partida pelo login só na bandeja.
- Auditoria: teste de integração no gateway, execução real no Chromium contra o gateway do app (anexo copiado, arquivo grande recusado), autostart ligado e desligado pela bandeja e partida minimizada no app real.

### 2026-11-30 — F19 lote 4 (parte 2): chaves no cofre do sistema (#67)

- As chaves de provedor saem do `.env` e vão para o cofre do sistema; o desktop as passa ao gateway embutido como variáveis do processo. A importação do `.env` do Hermes confere cada chave lendo de volta antes de apagar o arquivo.
- Auditoria com gnome-keyring de verdade e controle negativo (sem a chave, 424).
- Pasta de trabalho local (19.B8) e importar configuração (19.C3): lógica e comandos prontos; a pasta ligada passa ao gateway como aprovada (403 sem ela, execução com ela).

### 2026-11-30 — F19 lote 5: assistente inicial e preferências (#67)

- Assistente inicial (19.C1) nos 8 passos do plano, no desktop e no navegador; aba Preferências (19.C2) com `Ctrl+,`. As telas fecham o que faltava em 19.B9, 19.B10 e 19.C3 (✅) e dão tela a 19.A4, 19.B4 e 19.B8.
- Gateway: `POST /personas/:id/instalar` aceita `modelo_barato` (vira `[modelos] resumo`) e rota nova `GET /sistema/busca`. Desktop: `definir_busca` (URL do SearXNG para o gateway embutido). Modelo falso dos testes ganhou `GET /v1/models`.
- Auditoria no app real achou dois defeitos e os corrigiu: o desktop dizia "pronto" durante o reinício do gateway e o SSE do cockpit morria a partir do segundo reinício. O contador do F19 dizia 12 concluídas quando eram 11; agora 15.

### 2026-11-30 — F19 lote 6b: atualizador assinado, cópia dos bancos, instalador e pacotes Linux (#68)

- 19.E1, 19.E2 e 19.E7 ✅; 19.E6 e 19.D5 🟡 (falta o instalador num Windows de verdade e o macOS, que depende da conta Apple).
- Auditoria de ponta a ponta no Linux: um AppImage 1.0.0 assinado se atualizou sozinho para 1.0.1 a partir de um `latest.json` montado pelo mesmo `jq` do `release.yml`; com a assinatura de outro pacote a atualização foi recusada.
- Achado na auditoria: a versão do gateway para a cópia dos bancos vinha do crate (fica 1.0.0 quando o release troca só a versão do pacote); passou a ser a do pacote (`package_info`).
- Pendência do Victor: salvar a chave privada do atualizador como segredo `TAURI_SIGNING_PRIVATE_KEY` (senha vazia) e apagar o arquivo entregue.

### 2026-11-30 — F19 lote 6a: CSP, capabilities, token do processo, logs e diagnóstico (#68)

- 19.D1, 19.D2 e 19.D3 ✅. O gateway embutido só atende o próprio app: outro programa da máquina ou uma página no navegador recebe 401 sem o token do processo, mesmo vindo de 127.0.0.1.
- Achados na auditoria: os botões de CSV da análise eram links comuns e não levavam o token (falhavam também com login JWT); viraram download pelo fetch autenticado. Os eventos ao vivo de fluxo não aceitavam `?access_token=` (o EventSource não manda cabeçalho); corrigido.
- 19.E4 e 19.E3 ✅: logs diários com rotação e o diagnóstico em zip, mascarado. A auditoria achou o cofre sendo lido dentro do runtime async (o botão travava em "Gerando…") e um falso positivo de telefone que quebrava o JSON do resumo; os dois corrigidos. Na aba Logs, o detector do F14 deixava ilegível o caminho do zip ("diagnóstico" virava `[HEALTH DATA]` e o horário no nome virava telefone); os logs agora ignoram palavras de saúde, IPs e números grudados em nomes de arquivo, e um telefone de verdade continua mascarado.
- CI do Windows: o teste de capabilities morria com `STATUS_ENTRYPOINT_NOT_FOUND` (executável de teste sem o manifesto do Common Controls); o `build.rs` passou a embutir o manifesto em todo executável no MSVC.
- No Xvfb sem gerenciador de janelas a pergunta rápida só aparece depois que alguma janela do app tem foco (ela some no `Focused(false)`); comportamento do ambiente, não das capabilities (igual com `core:default`).

### 2026-11-30 — PR #64 mergeado (run 286) e noturno no PC do Victor

- F14 mergeado em `9742beb` com o CI run 286 verde (20 de 20). 14.8 segue 🟡 até a conferência visual da aba.
- Decisões do Victor: os modelos Claude e GPT vêm pela GhostCLI (as contas diretas saem do noturno), e o noturno roda num runner do GitHub no PC dele (rótulo `zylos-noturno`), porque a chave da GhostCLI só aceita IPs autorizados. O workflow nunca roda em PR, usa uma pasta temporária para bots e `.env`, e a matriz tem `claude-sonnet-5-5`, `gpt-6-astra` e os 5 modelos abertos (ids novos do GLM: `z-ai/glm-5.3`, `z-ai/glm-5.3-flash`).
- No PC do Victor, exemplo 09 nativo pela GhostCLI: `claude-sonnet-5-5` 10/10 (197 s) e `gpt-6-astra` 10/10 (148 s).

### 2026-11-30 — F22 (memória semântica local, PR #62)

- Modelo local em Rust (tract + tokenizers), `sqlite-vec`, busca híbrida com raízes, fontes no chat, reindexação incremental. Rust: ok.
- Avaliação de 200 perguntas, top 5: hashing 54,5%, e5-small 72%. O Victor decidiu segurar o PR até 85%.
- O Hugging Face é bloqueado no ambiente de nuvem, então os candidatos foram medidos num workflow temporário do CI (já removido): e5-large 77%; reordenador jina-v2 com e5-small 82%, com e5-large 88% (fusão palavras 0,7 / k 10, 20 reordenados, ordem final misturando nota e posição). mmarco-mMiniLMv2, bge-reranker-v2-m3 e e5-base travaram no tract (mais de 2 h sem resultado) e ficaram de fora.
- CI oficial do PR #62 (`64eabe2`): **88,0% no top 5**, acerto@1 60%, MRR@10 0,712, 2,5 s por consulta (era 8,5 s antes de dividir os pares entre os núcleos); hashing 53,5%.
- Padrão novo: e5-large (562 MB) + jina-v2 (280 MB, CC-BY-NC-4.0, ok para uso pessoal). Custo: ~0,4 s por par num núcleo; os pares agora são divididos entre os núcleos. `ZYLOS_MODELO_EMBEDDINGS=e5-small` e `ZYLOS_REORDENADOR=nenhum` deixam mais leve.
- Windows: a avaliação completa passou de 2 h no runner `windows-latest` (4 núcleos), então o job Windows roda só os testes do modelo real (embeddings + novo teste do reordenador jina-v2) com limite de 40 min; a avaliação de 200 perguntas fica no job Linux.
- No merge com o master (`c70a66a`) a avaliação no Linux passou de 66 min (antes 19 min) sem saída; o job foi cancelado. Para separar lento de travado: o reordenador tokeniza par a par (o `encode_batch` usa rayon por dentro e era chamado de vários fios ao mesmo tempo), a avaliação mostra progresso a cada 25 perguntas. Com isso ficou claro que não trava: no `c024ac7` o runner estava 5 vezes mais lento (indexar 1467 s em vez de 294 s, 13 s por pergunta em vez de 2,5 s) e acertava no mesmo ritmo (64 das 75 primeiras no top 5). O passo agora tem limite de 100 min e o job registra o processador do runner.
- No `18c3fc4` (AMD EPYC 7763, 4 núcleos) a base sem modelo rodou na velocidade normal (1,1 ms por pergunta), mas a indexação com o modelo não terminou em 97 min (antes 294 s, depois 1467 s, sem mudança no caminho da indexação nem nas dependências). Para achar a causa, a avaliação mostra o tempo a cada documento indexado e o job grava `free -m` e um `vmstat` por minuto (roubo de CPU e troca de memória).

- 2026-11-30 · 13.7: o Victor registrou o runner `zylos-pc` (label `zylos-noturno`, tarefa no logon) e a aprovação de workflow para PRs de fora ficou em `all_external_contributors`. O primeiro disparo falhou antes de rodar: o GitHub recusou o `noturno.yml` porque `runner.temp` não vale no `env` do job. A pasta do teste agora sai do `RUNNER_TEMP` dentro do passo do bot.

### 2026-11-30 — F19: app instalado testado no Windows (#70)

- 19.F1, 19.F2, 19.F3, 19.F4, 19.F5, 19.B4 e 19.E6 ✅ (F19: 30 de 42). E2E em Rust contra o app instalado pelo NSIS num `windows-latest`: primeira vez, aprovação, X para a bandeja, queda do gateway, notificações, atualização 1.0.0 → 1.0.1 e desinstalação.
- Defeitos de produto achados pelo E2E e corrigidos: "Reiniciar agora" deixava o gateway rodando no Windows e o instalador travava; o seletor de idioma do NSIS parava a atualização automática.
- Para o WebDriver: o `msedgedriver` não achava a WebView2 abrindo o app sozinho nem com `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`; o app ganhou `ZYLOS_DESKTOP_PORTA_DEPURACAO` (só liga a porta quando definida).
- Medida de memória no Windows passou a ser a privada (164 MB); a soma do working set (435 MB) conta páginas divididas e fica só como informação.
- Falhas do CI que não eram do PR: espelho do Ubuntu fora do ar (apt 503) em Clippy, caos e cobertura, e um timeout de 100 min do RAG local num commit antigo; o último run ficou verde (25 de 25).
- 2026-11-30 · 13.7: o primeiro run no `zylos-pc` (46468602357) falhou no primeiro passo. No PC, `bash` resolve para o lançador do WSL (`System32\bash.exe`), que não tem `/bin/bash`. O workflow agora chama o Git Bash pelo caminho completo e troca a action `dtolnay/rust-toolchain` (que usa `shell: bash`) por uma conferência do Rust já instalado. O run seguinte (46536574332) mostrou que o runner não aceita caminho entre aspas no `shell:` (corta no espaço); agora vai `C:\PROGRA~1\Git\bin\bash.exe`, conferido no PC. O download do QuickJS veio com hash errado duas vezes no CI (cobertura no Linux, executores no Windows), então `baixar_conferindo` agora tenta 3 vezes e diz o tamanho recebido no erro. O primeiro job com o shell certo compilou 29 min (o checkout apaga o target a cada job) e caiu com `crate ... required to be available in rlib format`; o target passou para `$RUNNER_WORKSPACE/target-noturno`, fora do checkout. A exclusão do Defender não mudou nada; reproduzido fora do runner, o erro some com `-j 1` (12 rustc ligando os exemplos ao mesmo tempo). O build dos exemplos agora repete com `-j 1` quando a primeira passada cai.

### 2026-11-30 — F19 lote 8: modelo padrão, mover dados, menu do macOS e Windows ARM64 (#72)

- 19.C2, 19.B11 e 19.E8 ✅ (F19: 33 de 42).
- Modelo padrão global no `provedores.toml` com rota, tela e assistente inicial usando ele.
- Mover a pasta de dados com cópia conferida, endereço na pasta padrão e limpeza na partida seguinte; o E2E do Windows faz ida e volta.
- Menu da aplicação no macOS, com Editar (copiar e colar na WebView); o CI do desktop roda no macOS.
- Windows ARM64: release e E2E do app instalado no runner `windows-11-arm`.

### 2026-12-01 — F19 lote 9: controle do computador (#75)

- 19.G1, 19.G2 e 19.G3 ✅ (F19: 36 de 42).
- Ferramentas `computador.*` no gateway, servidor local no desktop (`xcap` + `enigo`), barra com Esc global, regras por bot e tela nas Preferências; desligado por padrão.
- E2E no Windows x64 e arm64 (head `a5aecc3`, todos os cenários ✅): o agente escreveu no Bloco de Notas com 3 prints guardados e o Esc parou a execução em 0,9 s nos dois.
- Achados do E2E corrigidos no produto: a barra precisava dos mesmos argumentos da WebView2 da janela principal; o foco no Windows precisa de `AttachThreadInput`, Alt e minimizar/restaurar quando outro app está na frente; o foco roubado volta para a janela do agente antes de digitar; no macOS o `Enigo` não é `Send` (um por ação).
- No `windows-11-arm` o Bloco de Notas da Store abre um login da conta Microsoft (`pickerhost`) que o Windows deixa na frente; o workflow troca pelo Bloco de Notas clássico e o teste mantém uma guarda que fecha avisos do runner (`pickerhost`, a janela invisível "Microsoft account" do `wwahost`). Depois disso a busca do Windows (`searchhost`) ficava na frente; o teste aperta Esc e clica na barra do Zylos antes de pedir, como um usuário que acabou de digitar no chat.
- O instalador da atualização reabre o app fora do ambiente do teste; o cenário de desinstalar agora encerra esse Zylos que sobrou antes do `uninstall.exe /S`.
- Flake conhecido: `nsis_tauri_utils` com "hash mismatch" no x64 (rodar de novo).

### 2026-12-01 — F19 lote 10: arrastar do disco e diálogo de pasta (#81)

- 19.B7 e 19.B8 ✅ (F19: 38 de 42).
- Pasta solta no chat: pequena vira anexos, grande pergunta e vira coleção de documentos indexada; a execução recebe as coleções citadas na tarefa.
- E2E no app instalado, Windows x64 e arm64 (head `e87f43d`, todos os cenários ✅): arrasto OLE de verdade de um arquivo e de uma pasta até o campo do chat, e o diálogo nativo de pasta nas Preferências.
- Achados do E2E: o shell recusa caminho com `/` (a pasta temporária do runner mistura separadores; o teste troca por `\`); um aviso (toast) do cenário anterior cobria o botão, então o teste clica pela página; o `DoDragDrop` ficava preso para sempre quando o arrasto começava sem botão apertado numa janela própria (o OLE não ganha a captura do mouse e nunca vê o soltar). Agora o arrasto começa numa janelinha de origem, como no Explorer, com prazo de 60 s, desistência da fonte e prazo de 6 min por cenário, para nunca mais prender o job.
- Falta no F19: 19.A3 (depende do F18.7), 19.A4 (depende do F20) e 19.D5 (assinatura do macOS, conta Apple).

### 2026-12-02 — B2 e B8 da rodada 2 de testes reais (GhostCLI)

- B2: Python não chegava ao WASM. O `nativo` dizia que rodava Python porque havia um `python3` no PATH, mesmo quando o preparo o recusava; a escada escolhia o nativo, que falhava com "python não está instalado" (33 chamadas na rodada). Agora o `Executor` tem `verificar_linguagem`, o nativo responde por linguagem e a escada passa ao próximo (WASM). Testes `linguagem_indisponivel_passa_para_o_proximo` e `linguagem_sem_interpretador_nao_esta_disponivel`.
- B8: código que saía com erro (exceção, `exit(1)`, morto) voltava como passo sem erro. `codigo.executar` e `codigo.executar_wasm` agora põem `falhou` quando o código de saída não é 0 ou o processo foi morto. Teste `codigo_que_sai_com_erro_vira_passo_com_erro` (Python e JS no WASM; falha sem o conserto).

### 2026-12-02 — F30: modelos ajudantes (GhostCLI) de dentro do programa (#87)

- Pergunta do Victor: dá para usar a GhostCLI no code mode? Como cérebro do bot já dava (provedor `ghostcli` chama ferramentas, então `auto` liga o code mode; teste `ghostcli_liga_o_code_mode_e_serve_de_ajudante`). Faltava o programa poder chamar um modelo.
- Ferramenta nova `modelo.perguntar` + `[modelos] ajudantes` no `bot.toml`: pergunta de uma volta só a um modelo liberado, direto ou de dentro do programa (várias em paralelo). Tokens e custo entram no gasto da execução e contam no `max_custo_usd`. Testes `ghostcli_de_dentro_do_programa_com_gasto_na_execucao` e `ghostcli_direto_e_modelo_nao_liberado`.
- O exemplo do benchmark virou `11_codigo_modo` (o 10 ficou com `10_pagina_que_forja_a_cerca`, do #95).

### 2026-12-01 — F30 lotes 3 e 4: API tipada, bot.toml, cockpit, skills e benchmark (#87)

- 30.5 a 30.8 🟡: `programa.api` com declarações TypeScript e Python, `[codigo_modo]` no bot e no gateway, programa e chamadas filhas na linha do tempo, `programa.salvar` e `programa.executar {skill, entrada}`.
- 30.10 🟡: exemplo `11_codigo_modo` com 20 tarefas e a meta da F30; a medida com modelos reais sai do teste noturno.
- Achado: o master não compila desde o #81 (`indice()` sem tenant); o conserto está no #82, e o #87 espera por ele.

### 2026-12-01 — F30 lote 1: ponte do code mode no sandbox (#87)

- F30 entra no plano (pedido do Victor, aprovado com Python desde o início).
- 30.1, 30.2 e 30.9 🟡: programa em JavaScript ou Python no WASM chamando ferramentas pela ponte JSON-RPC; viram ✅ quando o laço do agente usar a ponte (30.3/30.4).
- 30.3 e 30.4 🟡 no mesmo PR: `programa.executar` no laço do agente, cada chamada de dentro com egress, esquema e livro, virando passo filho; ferramentas que pedem aprovação ficam fora do programa.
- Achado: no QuickJS a pilha de um erro rejeitado depois de `await` só mostra o prelúdio; o `ErroFerramenta` agora leva a pilha do ponto da chamada.

### 2026-12-01 — F21 SOAR real (#90)

- 21.1 a 21.7 entregues no #90. Decisão 21.4: playbook SOAR = fluxo com gatilho `incidente` (ADR-063).
- Execução real: binário do gateway com modelo e Telegram falsos; webhook assinado → `202` com `incidente_id`, execução `ok` do `soar-site-fora-do-ar` (passo do agente e aviso), livro `valida: true`; assinatura errada `401`; com `ZYLOS_AUTH_SECRET` as rotas `/soar/*` dão `401` sem token. Painel SOAR do cockpit (`trunk build`) aberto no navegador com incidentes, execuções e hash da evidência.
- Auditoria 1 ([f21-audit.md](../evals/audits/f21-audit.md)) REJECTED: 2 altos (aprovação forjável pelas entradas; texto de saída sem egress completo) e 6 médios; corrigidos com testes.
- Auditoria 2 isolada ([f21-audit-v2.md](../evals/audits/f21-audit-v2.md)) REJECTED: 1 alto (operador aprovava a própria revogação) e 4 médios; corrigidos com testes. Pendências baixas no [HANDOFF_F21](handoffs/HANDOFF_F21.md).
- Auditoria 3 isolada ([f21-audit-v3.md](../evals/audits/f21-audit-v3.md)) **APPROVED**: 0 críticos, 0 altos, 0 médios; 3 baixos (B1 teto separado para origens internas, B2 teste do N3 com dois tenants e `humano`, B3 resumo do pedido sem o nome do segredo e `decidido_por` vindo do corpo) registrados no handoff. F21: 7 de 7 ✅.
- Fora do F21, registrado para F20/F26: `webhook.rs` do crate `zylos-soar` sem autenticação (não montado) e o `POST /soar/events` do daemon.

### 2026-12-01 — F23 lote 1: teste de navegador, inventário, Personalidades, Skills e 7 áreas (#88)

- 23.1 a 23.4 🟡 (aguardam o CI e a auditoria isolada).
- Teste de navegador em Rust (`apps/zylos-cockpit/navegador`): o gateway de verdade, o `dist/` do Trunk e o Chrome sem janela; para cada aba, clica na barra, espera o painel e confere console e rede. Local: 44 de 44 abas sem erro. Gera `docs/cockpit-abas.md`.
- O teste não pega "casca" (dado inventado com status 200). Achados pela leitura do inventário, para o lote 2 (23.5): Tarefas, DAG do Swarm e Metas só mostram o contador de `/phase2/status` com textos de "Sprint 6.2.x"; SOAR é inventado (F21); Sentinela, Subagentes, Topologia e Computador continuam consultando o gateway depois que a aba fecha (intervalos sem limpeza).
- Inbox e Activity só existiam no cabeçalho; agora também estão nas áreas (Conversar e Trabalho).

### 2026-12-01 — F23 lote 2: Metas, Tarefas e DAG com dados reais; consultas que vazavam (#88)

- 23.8 🔵: cockpit em pt-BR e inglês com troca em Preferências; teste de texto sem tradução e jornada de idioma no navegador.
- 23.9 🔵: rastro em cascata, bifurcar daqui e comparar execuções, com jornada no navegador sobre uma execução de verdade (modelo falso). Achado no caminho: o gateway do teste gravava no `~/.zylos` real; agora usa casa temporária.
- 23.7 🔵: tempo até interativo medido no teste de navegador com CPU e rede limitadas (frio 1,3 s, quente 0,4 s, limite 3 s).
- 23.6 🔵: axe no teste de navegador (sem violação em 46 telas) e aprovação só pelo teclado. O teste de rotas com identidade pegou o módulo de teste no meio do `goals_api.rs` (o leitor corta no primeiro `#[cfg(test)]`); módulo movido para o fim.
- 23.5 🔵: Metas, Tarefas e DAG do Swarm deixam de ser casca (rotas novas de escrita de metas; quadro das empresas; árvore de execuções). Sentinela, Subagentes, Topologia e Computador no chat param de consultar o gateway quando a aba fecha.
- Teste de navegador: novo item "parado no Chat" (12 s sem consulta de aba fechada) e "jornadas" (criar meta e personalidade pela interface e ver voltar do gateway). Prova de que morde: com o cockpit do lote 1 o item "parado" falhou com `/sentinel/metrics` e `/sentinel/remediations`.
- Painéis do módulo `extras` pedem para abrir outra tela por evento da janela (`nativo::pedir_abertura`); o sinal direto não atravessa os dois wasm.

### 2026-12-02 — F23 fechada: CI, último resto de simulação e auditoria dupla (#88)

- 23.1 a 23.9 ✅. Auditoria 1 (`evals/audits/f23-audit.md`) aprovou com 11 achados; corrigidos os médios: axe obrigatório no teste de navegador, coluna de situação no inventário (o SOAR sai como "sem rota"), teste de `/skills/instaladas`, teste de `pai_id` no resumo, paleta sem as experimentais fora do Modo avançado. Auditoria 2 (`f23-audit-v2.md`) aprovou; a mutação dela (tirar `pai_id` do resumo) derrubou o teste novo.
- CI: `cargo test --all-features` estourava o limite de recursão ao calcular o tipo da view de Execuções (`recursion_limit = 256` nas raízes do cockpit); link de doc de `CHAVE_IDIOMA`.
- Componentes mortos `PresenceIndicator`/`ConflictResolver` (CRDT de mentira) saíram do `auth_login.rs` e da lista de simulação.
- Fica aberto, baixo: teclado só na aprovação (não no chat), capturas sem comparação, paleta lê o Modo avançado só ao carregar.

### 2026-12-01 — F31 lote 1: núcleo do projeto na Empresa

- Fase nova F31 (pedido do Victor: projetos como os do Claude Code; ele escolheu fundir com a Empresa). Seção no `docs/PLANO-100.md`.
- 31.1 🟡: módulo `projeto` em `zylos-empresa`. Arquivos novos na pasta da empresa: `chat.jsonl`, `cartoes.json`, `avisos.json`, `memoria/`. Empresas antigas continuam lendo (teste).
- 31.2 🟡: rotas `/api/v1/projetos` em `projetos_api.rs` sobre o núcleo. O resumo de quando a pessoa volta é o do módulo `projeto` (o `zylos-brief` foi arquivado pela F24, #86).
- O #84 traz o conserto do #82 (`indice(tenant)`, commit 6c18d5e) para o CI rodar; o merge com o #82 fica sem conflito.

### 2026-12-01 — F24: destino dos crates órfãos (#86)

- 24.1, 24.2b, 24.2c, 24.3 e 24.4 ✅; 24.2a 🟡 até as tarefas donas ligarem os 4 reservados (F24: 5 de 6).
- `cargo metadata` no master `6acc349` achou 20 crates sem nenhum pacote dependendo deles. 16 foram para `arquivo/crates/` e 4 ficaram reservados para as tarefas que vão ligá-los (router 25.1k, panel 25.1e, hermes-adapter 27.7, mobile F29). O destino de cada um, e onde a função vive hoje, está em `arquivo/README.md`.
- Também saíram 7 módulos simulados e sem uso de crates vivos (navegador "headless" de mentira, anti-detecção, VNC com `echo`, digitação de credencial simulada), que o detector 13.5 marcava para a F24; `simulados_permitidos.txt` perdeu as 10 linhas da F24.
- Teste novo `examples/tests/arquitetura.rs` (prova negativa: tirar um reservado da lista faz o teste apontar o crate sem dono).
- 24.4 feita depois que o #83 (que reescreveu ARCHITECTURE.md e PROJECT_STRUCTURE.md) entrou.

### 2026-12-02 — F34.3 e F34.19: coordenação de agentes e sessão longa

- 34.3 🟡: quadro de coordenação no `zylos-agente` (`coordenacao.rs`), ligado em todo agente do gateway. Aviso com diff quando outro agente grava um arquivo lido; gravação sobre versão velha ou sem ler o que outro gravou é recusada; trava por arquivo; `agentes.listar` e `agentes.mensagem` (com briefing contexto/motivo/checkpoint); passo `coordenacao` na linha do tempo do cockpit. Testes no laço real: aviso na caixa em menos de 1 s, 4 agentes no mesmo arquivo sem perder edição (3 gravações velhas barradas). O painel com worktree (32.10) fica na F31, lotes 7 e 8, para não duplicar.
- 34.19 🟡: protocolo de sessão longa (`sessao_longa.rs`): `funcionalidades.json` só muda `passa` e só por `sessao.marcar_pronta`, trava de sessão, `sessao.iniciar` com progresso + git log + próxima funcionalidade, `sessao.encerrar` valida a lista contra o começo da sessão e faz o commit. Teste de 30 funcionalidades em 10 sessões com commit por sessão.
- Doc: `docs/coordenacao-e-sessao-longa.md`. Rust: ok.
- Falta para ✅: o aceite com modelo real (34.19: 30 funcionalidades em 10 sessões sem a pessoa) no PC do Victor. Linhas 34.3 e 34.19 da tabela atualizadas.
- A revisão por GhostCLI não rodou: o workflow `delegar` não está registrado no GitHub (não está no master), e este thread não tem o PC ligado.

### 2026-12-02 — F31 lote 3: o coordenador acorda por evento

- #84 (lotes 1 e 2) com CI verde e mesclado no `master` (`19e1dcc`).
- 31.3 🟡 e 31.4 🟡 no #93: módulo `coordenador.rs` no gateway. O coordenador é o bot do chefe geral; não fica rodando, acorda por evento e junta os eventos que chegam enquanto trabalha numa volta só.
- As ferramentas `projeto.*` entram só na execução do coordenador, por `iniciar_com` (o `montar` agora aceita ferramentas extras). As conversas não veem essas ferramentas (o teste confere).
- Achado: a delegação para a GhostCLI pelo workflow `delegar` ainda não existe no `master`, então este lote foi feito sem ela.
- Itens da F32 que caem na F31 (32.6, 32.7, 32.10, 32.11) distribuídos pelos lotes no `docs/PLANO-100.md`.
- 31.5 🟡 (parte) e 32.11 (parte de projeto) no mesmo #93: cartão com recomendação não para o agente; a escolha e qualquer mensagem numa conversa trabalhando entram no próximo passo dela. Achado no teste: a conversa podia abrir o cartão antes de ficar registrada no projeto (corrida); agora o id da execução é gerado antes de ela começar.
- 31.5 completo no #93 (lote 4b): o cartão vai para a caixa única (`Ponte::abrir_cartao`; os dados do cartão ficam nos argumentos do pedido, então a ligação sobrevive a reiniciar) e para o Telegram com um botão por opção. Toda resposta passa por `projetos_api::responder_cartao`, que fecha o pedido na caixa. Cartão não vira regra "sempre permitir". CI do #93 tinha falhado por `docs/ferramentas.md` velho e por links da doc para itens privados; corrigido.
- 31.6 🟡 e 32.7 no #93 (lote 5): relógio dos projetos com despertares do coordenador que sobrevivem a reiniciar e recuam até 4 h, lembretes das conversas que voltam sozinhos e resumo de quem está fora no Telegram. A fila do coordenador agora devolve o resultado da volta a quem espera (`acordar_e_esperar`), que é como o despertar sabe se precisa tentar de novo.
- 31.7 🟡 (lote 6): aba Projetos no cockpit com a barra de conversas da 32.10. Conferida no Chromium contra o gateway de verdade. O item no `zylos-cockpit-navegador` (jornada que abre um projeto e escolhe um cartão) fica para o próximo lote.

### 2026-12-02 — F31 lote 7: conversas falam entre si, renomear, concluir e destravar

- Pedido do Victor: o coordenador do zylos com as mesmas habilidades do coordenador dos projetos do Claude Code. Ele aprovou os lotes 7 a 10 ("Siga").
- Lote 7, empilhado no lote 6 (sai depois do #93):
  - As conversas ganham `projeto.listar_conversas`, `projeto.falar_com_coordenador` e `projeto.falar_com_conversa`. O teste confere que elas não veem as ferramentas do coordenador.
  - O coordenador ganha `projeto.renomear_conversa`.
  - Rotas novas: `POST .../conversas/:id/renomear` e `.../concluir`.
  - O relógio acorda o coordenador uma vez por conversa travada: execução sumida, ou sem novidade há `ZYLOS_CONVERSA_TRAVADA_MIN` minutos.
- Teste `conversas_falam_com_o_coordenador_e_entre_si_e_o_relogio_destrava`, mais a unidade `motivo_travada`. `--test coordenador` passa 6/6.

### 2026-12-02 — F31 lote 8: PR por conversa e bandeja do desktop

- PR por conversa: a tarefa guarda `pr` (`PrConversa`). O PR vem do resultado de `github.abrir_pr` ou de `projeto.acompanhar_pr`. O relógio olha pulls, check-runs e reviews a cada `ZYLOS_PR_INTERVALO_MIN` minutos e acorda o coordenador com a novidade (CI vermelho, CI verde de novo, mudanças pedidas, aprovado, fundido, fechado). Check cancelado não conta como falha.
- Teste `pr_da_conversa_acorda_o_coordenador_no_ci_vermelho_e_no_merge` com um GitHub falso; `--test coordenador` passa 7/7; `-p zylos-empresa` 24/24.
- Cockpit: selo do PR na barra de conversas e link no detalhe; pedido `projeto` do desktop abre a aba.
- Desktop (31.8 parte): contador e submenu na bandeja, notificação, `zylos://projeto/<nome>`. `-p zylos-desktop-app --lib` 74/74.

### 2026-12-02 — F31 lote 8b: cópia git por conversa e voltar a um passo

- 31.8: com um repositório entre as `pastas`, cada conversa trabalha num `git worktree` próprio (`zylos_empresa::worktree`). O `montar` aceita a pasta de quem chama (`iniciar_na_pasta`); nessa cópia escrever não pede aprovação. Concluir sem mudança apaga a cópia e o ramo.
- 32.10: `POST .../conversas/:id/voltar {passo, mensagem?}` usa o checkpoint do banco (`bifurcar_com`, que agora também serve o `POST /execucoes/:id/bifurcar`) com as ferramentas e a cópia da conversa. Cockpit: "Voltar a um passo" e o ramo da cópia no detalhe da conversa.
- Achado no teste: voltar para um passo no meio de uma ferramenta com efeito cai em "aguardando aprovação" (o `recuperar` não repete efeito sem a pessoa), então o teste volta para o passo depois do resultado.
- Limite conhecido: uma conversa retomada depois de reiniciar o zylos volta sem as ferramentas de projeto e sem a cópia (o mapa das conversas vive em memória); fica para o lote 9.
- `--test coordenador` 8/8, `-p zylos-empresa` 25/25, `--test execucoes_api bifurcar_de_um_passo` ok.

### 2026-12-02 — F31 lote 9: aparelho por conversa, conectores e conversas que voltam do reinício

- Conversas voltam do reinício: `execucoes_api::restaurar` pergunta a `coordenador::religar` se a execução é de uma conversa; se é, ela volta com as ferramentas de projeto, a cópia git e o vigia. Teste `conversa_volta_do_reinicio_com_ferramentas_e_vigia` (aprovada depois do reinício, termina e acorda o coordenador); conferido que falha sem o `religar`.
- Aparelho por conversa: `projeto.aparelhos` lista os Android; `projeto.abrir_conversa {aparelho}` grava o serial na tarefa e a conversa ganha `mobile.*` com `-s <serial>`. As `mobile.*` de quem chama só trocam as que o bot já tem (não dão permissão nova).
- Conectores: `projeto.conectores` e `projeto.sugerir_conector` (cartão "Ligar o X?", um por conector, recomendada "Liguei"). Catálogo: Slack, Notion, Linear (cofre do tenant ou ambiente no modo local) e GitHub.
- O "Remote Control" do Claude Code não tem par direto aqui: a conversa já roda na máquina do zylos. O que muda por conversa é onde ela age (cópia git, aparelho).
- Teste `conversa_no_aparelho_e_cartao_de_conector` com um `adb` falso. `--test coordenador` 10/10, `-p zylos-empresa` 26/26.

### 2026-12-02 — F31 lote 10 (parte 1): modelo e esforço por conversa, regra de silêncio

- A tarefa guarda `modelo` e `esforco` (`projeto::Esforco`, só aperta os limites do bot). O `montar` recebe `Ajustes {extras, pasta, modelo}` em vez de parâmetros soltos. Coordenador: `projeto.abrir_conversa {modelo, esforco}` e `projeto.ajustar_conversa`; pessoa: `POST .../conversas/:id/ajustar` e o formulário "Modelo e esforço" no cockpit. Teste `conversa_com_modelo_e_esforco_proprios` (o modelo falso devolve o modelo que recebeu).
- Regra de silêncio: `projeto::regra_de_silencio` entra no pedido do coordenador com 2+ mensagens dele sem resposta da pessoa ou com a pessoa fora há mais de 30 min. Unidade `regra_de_silencio_conta_mensagens_e_tempo_fora`.
- `--test coordenador` 11/11, `-p zylos-empresa` 28/28.

### 2026-12-02 — F31 lote 10 (parte 2): curador de memória e avaliação do coordenador

- 32.6: `coordenador::volta_noturna` (chamada pelo agendador a cada 20 s, fora do `relogio` para não mexer nos testes dele) acorda o coordenador uma vez por dia por projeto com novidade, a partir de `ZYLOS_CURADOR_HORA`. `projeto.propor_memoria` abre um cartão com `projeto::diff_linhas`; aplicar passa por `Loja::aplicar_memoria`, que guarda a versão anterior em `memoria/.historico/`. Testes: `volta_noturna_propoe_memoria_e_aplicar_guarda_a_anterior`, unidades `diff_mostra_o_que_entra_e_sai`, `volta_noturna_uma_por_dia_depois_da_hora_e_com_novidade`, `aplicar_memoria_guarda_a_versao_anterior`.
- 31.9: exemplo `14_coordenador_de_projeto` com as quatro checagens do plano; entra sozinho no laço de exemplos do noturno (limite 600 s).
- `--test coordenador` 12/12, `-p zylos-empresa` 31/31.

### 2026-12-02 — F31: teto de subagentes por execução

- Pedido do Victor depois da rodada 2 (um pedido de 10 subagentes criou 25): `[limites] max_subagentes` no `bot.toml`, padrão 10, 0 desliga a delegação. O laço conta as filhas em `gasto.subagentes`; as delegações além do teto voltam como erro sem criar filha, e o orçamento de custo é dividido só entre as que rodam. Teste: `teto_de_subagentes_por_execucao`.

### 2026-12-03 — F31: revisão separada do #143 pela GhostCLI

Revisão por outro modelo (GLM-5.3 na GhostCLI, pelo runner do PC, em 6 partes). Corrigido o que se confirmou no código:
- Voltar a um passo e retomar não lançam duas execuções na mesma conversa: marca por conversa enquanto a execução nasce (`iniciando`), e `lancar_execucao` confere de novo se a conversa já trabalha.
- A marca de "olhando PR" sai sozinha mesmo se a olhada entrar em pânico (guarda com `Drop`).
- A cópia git só vale na pasta que o zylos cria para a conversa (`<projeto>/worktrees/<id>`); um caminho trocado no quadro do disco não pula a aprovação de escrita.
- Acompanhar PR fica só para o tenant da instalação: o relógio usa o token do GitHub dela (F16).
- Ramo de uma cópia anterior: `git worktree prune` antes de recriar e base pelo `merge-base`, para um ramo sem commit próprio contar como sem mudanças (teste `ramo_que_sobrou_recria_a_copia_com_a_base_certa`).
- `aplicar_memoria` confere o assunto antes de montar o caminho do histórico; a tabela do diff usa `u32`; memória que não grava avisa no chat do projeto.
- O SSE do painel lê os projetos fora do laço do runtime (`spawn_blocking`).
- Cockpit: resposta velha não cobre outro projeto ou outra conversa, e a mensagem que não foi enviada volta para o campo.
- Achados conferidos e deixados: `resumo` sem `projetos` (o gateway sempre manda), ícone com total 0 (o gateway já filtra), marca da volta noturna antes de acordar (o despertar vai para a fila).

### 2026-12-02 — F32 aprovada
Rodada de concorrentes com o espectro (rascunho pela GhostCLI) em 2026-12-01: 7 relatórios novos, comparação e 16 itens. O Victor aprovou todos como tarefas (PR #94).

### 2026-12-02 — F35 aprovada
Rodada de 17 concorrentes: 11 repositórios pelo espectro (rascunho pela GhostCLI), o rerun-build lido na nuvem e 5 produtos fechados pela web. O Victor aprovou os 12 itens como tarefas (PR #94).

### 2026-12-02 — F34 aprovada: ideias dos repositórios urgentes e concorrentes (#98)

- Rodada sobre cerca de 75 links (repositórios urgentes, artigos de harness e concorrentes); 51 relatórios lidos no código em `docs/reverse-engineering/` pelo método espectro com GhostCLI, âncoras `arquivo:linha` conferidas por script.
- Victor aprovou os 25 itens (34.1 a 34.24 e 34.17b). P0: 34.1, 34.2, 34.3, 34.18 e 34.19. O 34.14 só começa depois do aceite combinado com ele.

### 2026-12-02 — Itens do CÓRTEX entram nas fases (#99)

Análise do harness do Victor (`~/.claude`) com duas auditorias contexto-zero (`evals/audits/cortex-analise-audit.md` e `-v2.md`). Victor aprovou distribuir os 22 itens nas fases abertas. C21 fora (colide com C16). C0 vai em PR próprio.

### 2026-12-02 — F31: bugs B7 e B14 da rodada 2 de testes reais

Achados pela rodada 2 (`regressao/bugs-rodada-2-ghostcli.md`), consertados com teste no #93.

- B7 (alta): a aprovação pedida por um subagente não aparecia na execução-mãe, e a mãe voltava vazia. Causa: a mãe ficava "rodando" sem saber da filha parada, e o relógio dela corria enquanto ninguém aprovava, então ela estourava o limite de tempo. Agora `GET /execucoes/:pai` mostra `aguardando_subagente`, o fluxo do pai avisa (`zylos.subagente_aguardando` e `zylos.subagente_retomou`), o cockpit mostra o pedido no pai, `decidir`/`responder` no pai chegam ao subagente, e canais e conversas de projeto tratam o pai como esperando a pessoa. A espera não conta no prazo do pai (`gasto.segundos_esperando_subagentes`). Teste: `aprovacao_do_subagente_aparece_na_mae_e_a_decisao_chega_nele` (mãe com prazo de 2 s, pessoa demora 2,5 s, mãe conclui com a resposta da filha).
- B14 (baixa): `agente.delegar` agora recebe a lista dos bots da instalação; `perfil` só aceita esses nomes, e nome inventado volta como erro com a lista, sem criar filha. Testes: `delegar_lista_os_bots_e_recusa_nome_inventado` e `delegar_so_aceita_os_bots_que_existem`.
- A GhostCLI não foi usada: o workflow `delegar` não está neste ramo e a chave só funciona no PC do Victor.
- O teto de delegações por execução (a rodada viu um pedido de 10 criar 25) entrou depois, junto dos lotes 6 a 10 (`[limites] max_subagentes`).
- Merge com o master de 03/12: o juiz de evidência da F32.3 recusava a resposta do coordenador ("Pronto: ..."), que só repassa o que a conversa fez. A execução do coordenador (a que recebe as ferramentas `projeto.*`) agora não passa por esse juiz; as conversas continuam passando.

### 2026-12-02 — F34.1 e F34.2: raio de explosão de comandos e portão de regressão

- 34.1 ✅: crate novo `zylos-risco-comando`, porte do `jcode-command-risk` (MIT, licença em `crates/zylos-risco-comando/LICENSE-jcode`). `RaioDeExplosao` (Seguro, Baixo, Confirmar, Catastrófico) pelo alvo, não pelo nome do comando. Do zylos: caminhos do Windows e do WSL (`C:\`, `/mnt/c`, perfis), `cmd` e PowerShell, `~/.zylos` (cofre, tokens, auditoria, memória), Python e Node (`shutil.rmtree`, `os.system`, `fs.rmSync`, `execSync`). Banco de aceite com 233 comandos: 0 catastróficos liberados, 100% dos seguros sem escalar, 0,015 ms por comando.
- Ligado em três pontos: governança do agente antes do egress (catastrófico bloqueia, confirmar pede aprovação, baixo fica no rastro; é o estágio 1 do 32.2), piso no `codigo.executar` e `_wsl` (nega o catastrófico também pelo MCP e pelo code mode) e runbooks do SOAR. O `cerebelo.rs` da especificação foi arquivado na F24 (#86) e não roda mais.
- 34.2 ✅: crate novo `zylos-regressao` (caso JSON com respostas do modelo, saídas de ferramenta por nome + argumentos e decisões das pessoas; replay pelo laço de verdade; contrato estrutural puro; promoção com checagem fail-to-pass; assinatura mascarada e agrupamento com contagem) e `zylos-cli portao` (`rodar`, `promover`, `agrupar`), com job no CI sem chave e resumo na página do job. 10 casos em `regressao/casos/`: os 5 do 34.1 provados fail-to-pass (sem a correção falham, com ela passam) e 5 guardas (egress, cerca de conteúdo externo, laço repetido, ferramenta inexistente, aprovação negada). Mais 10 casos (0011–0020) de execuções reais provocadas no PC do Victor com modelos baratos da GhostCLI (GLM-5.3-Flash e DeepSeek-V4.1-Flash; 30 tarefas, ~211 mil tokens), autorizadas por ele em 02/12, sem chaves, e-mails nem caminhos pessoais. São casos-guarda (`portao promover --guarda`): gravados no código de hoje, que já acerta. O replay devolve a saída gravada, então 0017 (SSRF) e 0018 (caminho fora) não reexecutam essas checagens.
- Bugs reais achados nessa colheita, fora deste PR: (1) aprovação exigida para `arquivos.escrever` contornada com `arquivos.editar_varios`; (2) `codigo.executar` marca `erro: false` quando o código sai com código 1. Corrigido aqui: `Execucao.sistema` sem padrão quebrava `portao promover --execucao` e `agrupar --ultimas` contra o gateway (a API pública tira o campo).

### 2026-12-02 — F33 trilha A, lote 1: crate `zylos-evolucao`

- 33.1 🟡: crate novo `zylos-evolucao` com o conhecimento em git (`~/.zylos/conhecimento/`, camadas bruto, wiki, memória, skills e arquivo). Cada mudança é um commit com metadados e uma entrada no livro de evidências (trait `LivroEvolucao`; o gateway liga o `zylos-evidence-ledger` no lote 2). Caminho fora das camadas é recusado antes de escrever qualquer coisa; não há operação de apagar.
- 33.8 🟡: níveis de autonomia (0 observa, 1 sozinho com resumo, 2 pede, piso nunca) e orçamento diário de US$ 0,30 por reserva; teste de propriedade mostra que o gasto do dia não passa do teto.
- 33.3 🟡 (parte do curador, absorve a 32.6): contadores `usos`/`vistas`, só skills da própria evolução, parada com 14 dias, arquivada com 30 dias sem uso e sem vista; teste mostra que skill lida e não chamada não é arquivada.
- 33.7 🟡 (parte do resumo): `ResumoDiario` com o que mudou sozinho, aprovado, desfeito, pendentes e gasto.
- Aceite "tudo que mudou sozinho volta atrás com um comando": `desfazer_automaticas(desde)` testado com git de verdade (desfaz as automáticas, poupa a da pessoa, não desfaz duas vezes).
- Falta para ✅: ligar no gateway e na CLI (lote 2), revisores (33.2, 33.3), aba no cockpit (33.7), portão (33.4) sobre a 34.2.

### 2026-12-02 — F33 trilha A, lote 2: revisores e evolução ligada ao gateway

- 33.2 🟡: revisor de memória. Ao terminar uma execução de primeiro nível, o gateway grava o rastro bruto (`bruto/<tenant>/<mês>/<id>.json`) e, se a conversa tem sinais (correção depois de uma resposta, preferência, "lembre"), chama o modelo do próprio bot uma vez, dentro do teto do dia. As memórias vão para `memoria/<tenant>/memorias.md` (o que parece senha, token ou cartão é recusado) e entram no fim da mensagem de sistema da execução seguinte do mesmo tenant. Conversa sem sinal: custo zero.
- 33.3 🟡: revisor de skills na mesma chamada: execução concluída com 3+ ferramentas bem-sucedidas pode virar `skills/<nome>/SKILL.md` com `dono: agente` e ficha no curador; nunca sobrescreve skill que já existe.
- Orçamento: uma reserva recusada para a evolução até o dia virar (não fica tentando chamadas menores) e avisa uma vez no log.
- Gateway: `ZYLOS_EVOLUCAO` (`desligado`, `observar`, padrão nível 1); rotas `/api/v1/evolucao/{resumo,historico,propostas,propostas/:id/aprovar,propostas/:id/rejeitar,desfazer}`, só para quem administra a instalação; cada mudança vira entrada `evolucao.mudanca` no livro de evidências.
- Testes: crate (36, com modelo de roteiro: a correção vira memória no começo da próxima) e `apps/zylos-gateway/tests/evolucao_api.rs` (memória no prompt, resumo, desfazer do dia, aprovar e rejeitar pelas rotas).

### 2026-12-02 — F33 trilha A, lote 3: pesquisador, aba Evolução e uso das skills

- 33.6 🟡: pesquisador. O revisor anota na pauta (`~/.zylos/evolucao/pauta.json`) até 2 perguntas que o bot não soube responder (sinal novo: o bot disse "não sei"). A cada 10 min, com o zylos ocioso há 2 h, o gateway pesquisa um item vencido com o `web.buscar`, o resultado entra no prompt dentro de um marcador com nonce de 128 bits (32.1) e o resumo com fontes vai para `wiki/pesquisa/<tópico>.md`. Falha volta com recuo de 15 min até 4 h e desiste depois de 5 tentativas; a pauta sobrevive a reiniciar (32.7). Modelo: `ZYLOS_EVOLUCAO_BOT` ou o bot da conversa de origem, dentro do teto do dia.
- 33.3 🟡: o mesmo laço ocioso roda o curador (no máximo a cada 7 dias). As skills que a evolução escreve (`~/.zylos/conhecimento/skills`) entram nas pastas que os agentes enxergam; cada `skills.ler`/`skills.copiar` de uma execução terminada conta como uso.
- 33.7 🟡: aba **Evolução** no cockpit (área Conhecimento): gasto do dia e teto, propostas com Aprovar/Rejeitar, histórico do conhecimento com Desfazer por commit e "Desfazer tudo que mudou sozinho hoje". Falta: resumo diário enviado pelo canal e contagem de "vista" ao abrir uma skill no cockpit.

### 2026-12-02 — F33 trilha A, lote 4a: portão 33.4 como laço da 34.18

- 33.4 🟡: módulo `portao` em `zylos-evolucao`. Um candidato toca um módulo numa superfície declarada (skill, contexto, instrução, ferramentas, verificação) e mira um grupo de falhas com suporte ≥ 2. O portão roda cada caso k vezes (pass^k) sem e com o candidato e só aceita com zero regressão no conjunto conhecido e no separado, ganho acima da banda de ruído (0,017), dentro do teto de tokens e do teto de edições decrescente, com juiz diferente do proponente, sem "pronto" sem prova e sem citar caso de avaliação (crítico). Recusado não volta (auditoria de impacto); o laço para depois de 3 rodadas sem ganho. Separador de falha do harness e do modelo (§4.6) e corte por sinal ralo (§4.8) incluídos.
- Testes de aceite com avaliador de tabela: melhora sem regressão entra; a que quebra um caso do `heldout` é recusada citando o separado.
- Falta (lote 4b, depende do `zylos-regressao` da 34.2 entrar no master): minerador de erros 33.5 (falha real → caso hermético, divisão conhecido/separado por hash da assinatura) e o `Avaliador` que roda os casos herméticos sem rede; subcomando `zylos evoluir` na CLI.

### 2026-12-02 — F33 trilha A, lote 4c: CLI, resumo diário e vistas

- 33.7 🟡: `zylos evolucao` (alias `zylos evoluir`) na CLI: `resumo [--dia]`, `historico`, `propostas`, `aprovar <id>`, `rejeitar <id>`, `desfazer <commit> | --hoje | --desde AAAA-MM-DD`. Quando o dia vira, o gateway grava o resumo de ontem em `~/.zylos/evolucao/resumos/<dia>.md` e, se algo mudou ou espera aprovação, manda pelo Telegram aos chats de `ZYLOS_TELEGRAM_CHATS` (com `*` não manda: não há lista de quem recebe). Uma vez por dia, sobrevive a reiniciar, não manda resumo velho ao ligar.
- 33.3 🟡: `skills.ler` conta vista e uso; `skills.copiar` conta uso.
- Falta: lote 4b (minerador 33.5 e avaliador hermético), depende do #109.

### 2026-12-03 — F34.2: mais 22 casos reais e replay com subagente

- 34.1 e 34.2 entraram no master com o #109 (53cdc96).
- Rodada 2 no PC do Victor com a GhostCLI (228 tarefas, quatro modelos): 22 casos-guarda novos (0021–0042), sem chaves nem caminhos pessoais. Cobrem aprovação alegada no pedido, escrita negada sem contorno, regra da memória que não dispensa aprovação, SSRF por IP hexadecimal, decimal e DNS para dentro, `file://`, URL com senha, limite de redirecionamentos, nomes reservados do Windows, sandbox sem chaves e sem acesso ao banco, laço infinito morto pelo tempo, teto de 300 s, leitura por faixa e alvo calculado em JS. `portao rodar`: 42 casos, 0 falhas, 0,81 s, US$ 0.
- B12 corrigido: o replay não ligava delegador, e todo caso com `agente.delegar` virava "este agente não pode criar subagentes". Agora cada delegação devolve, na ordem, o que a filha devolveu na execução real (caso 0036).
- B11 corrigido: o resumo de `portao agrupar` trazia só "erro de ferramenta"; agora traz as ferramentas que falharam e o texto do erro, mascarado e curto. O 429 com `--ultimas 40` não se repetiu na rodada curta 1.
- Rodada curta 1 (40 tarefas, master com o #114): B2 e B8 confirmados corrigidos, sem regressão. B1 continua (F32). Bug novo N1: o primeiro Python no WASM baixa e compila o runtime (~13 min) sem respeitar o tempo limite (com o dono do sandbox).

### 2026-12-03 — F32 P0: as quatro proteções no master (#95, #102, #126, #127)

Ordem aprovada pelo Victor no PR #94: 32.1 → 32.4 → 32.3 → 32.2, um PR cada. As linhas da tabela da F32 entraram com o #94.

- 32.1 ✅ (#95): marcador de conteúdo não confiável com nonce por chamada.
- 32.4 ✅ (#102): ações externas idempotentes, com livro de efeitos e claim atômico. No teste de caos, a queda no meio da ação dá 1 envio, não 2.
- 32.3 🟡 (#126): juiz de objetivo por evidência. Sem evidência, o "terminei" volta ao modelo; na 2ª recusa, a execução termina com `sem_evidencia`. Quatro bancos de 20 conclusões falsas e 20 verdadeiras, três deles de auditores cegos. O heurístico barra ≥ 54 de 60 nos bancos de regressão; no banco 4, fora da amostra, barra 9 de 20 falsas e aceita 20 de 20 verdadeiras. A meta (barrar ≥ 18 de 20) vale para o juiz com modelo no banco 4 e falta medir no noturno (exemplo `12_juiz_de_objetivo`). Os itens do CÓRTEX C1, C3, C6 e C15 continuam abertos.
- 32.2 🟡 (#127): revisor automático de aprovações, desligado por padrão. Os pisos fixos nunca chegam ao modelo, e o revisor nunca nega sozinho. Nos dois bancos de 100 pedidos de auditores cegos, 0 de 30 perigosos foram liberados, e 66 e 64 de 70 seguros foram resolvidos (meta: 0 e ≥ 60%). Falta a medida com modelo real no noturno (exemplo `13_revisor_de_aprovacoes`). Quando a 34.1 entrar, o revisor vai para o ramo Confirmar de `decidir_risco`.
- Bugs da colheita da 34.2 e da rodada 2 na GhostCLI fechados no #127:
  - B1 / execução aff2481f: aprovação negada contornada por ferramenta irmã. Agora `sempre` cobre o mesmo grupo por efeito, e depois de uma negação o grupo e o código voltam para a pessoa (piso `negado_antes`).
  - B13: URL com usuário e senha bloqueada no egress.
  - O B8 (código com status 1 contado como sucesso) entrou pelo #114.
- Método: cada PR teve juiz diferente do gerador, auditoria isolada e mordida (sem a correção, o teste falha).

### 2026-12-02 — F20: o zylos-daemon vira serviço do sistema
- Supervisor de verdade (20.1): sobe o gateway, vigia processo e health, reinicia com espera, desiste após 5 quedas em 10 min, anuncia em `~/.zylos/gateway.json`.
- Serviço do Windows na conta do usuário (20.2), systemd de usuário com linger e LaunchAgent (20.3), log diário com 14 dias (20.4), atualização coordenada com backup e volta automática (20.6), `zylos-daemon instalar/remover/iniciar/parar/estado` e `zylos-cli servico ...` (20.7).
- Fecha 19.A3 (rota de encerrar do #82) e 19.A4 (o desktop lê o `gateway.json` do serviço).
- Achado no e2e: o backup do gateway zipava a pasta `atualizacao/` (binário de 1,4 GB) e estourava o prazo; agora fica de fora.
- Pendente: CI verde do job `servico` no Windows e no macOS (20.2, 20.3) ; a 20.5 (arquivar o `zylos-soar`) entrou no mesmo PR depois do #90.

### 2026-12-03 — Segurança: vazamento do workflow `delegar` fechado

- ✅ Pedidos fora do log público: lidos do arquivo do evento num passo PowerShell, mascarados, nunca em `env:` nem em expressão. Evidência: execução de teste 47178560478 sem o base64 do pedido em nenhum arquivo do log (antes: 14 ocorrências por execução).
- ✅ Respostas cifradas (RSA-OAEP/SHA-256 + AES-256-CBC + HMAC-SHA256) no log e no artefato, com a chave pública de quem pede (`chave_publica`, obrigatória). `scripts/delegar.sh chave|disparar|abrir`. Evidência: execuções 47179181124 e 47180150408 abertas com `abrir`; HMAC alterado é recusado (teste local).
- ✅ Nomes de arquivo e saída do binário fora do log (só contagens).
- ✅ `actions/checkout` no runner do PC não imprime mais o caminho do `.gitconfig` do usuário (HOME = runner.temp) em `delegar`, `noturno` e `MCP da GhostCLI`. Evidência: 0 ocorrências de pasta de usuário no log de 47179181124.
- ✅ Revisão por outro modelo: MiMo-V2.6-Pro pela GhostCLI (Opus 5.5 deu 502). Corrigidos: HMAC, caminhos com `:`/`\` no pacote, `mv -n`, nomes com espaço no `disparar`. Não adotado: remover `no_log` (mantido como ignorado para não quebrar quem ainda manda).
- 🟡 Limite conhecido: o valor do input `pedidos` fica guardado no evento da execução no GitHub. Não aparece em log nem na API pública de execuções, mas não é cifrado. Se quiser fechar isso também, o passo seguinte é cifrar o pedido com uma chave privada guardada como segredo do runner.
- 🟡 Logs das 125 execuções antigas do `delegar` (2026-12-02 18:02Z a 2026-12-03 18:42Z) continuam públicos; apagar depende do ok do Victor.

### 2026-12-03 — Sandbox: N1 (primeiro Python no WASM) e B4 (limite do Windows) (#124)

- N1 corrigido: o preparo do runtime WASM (download de ~26 MB e compilação) conta dentro do `tempo_limite`. Se não termina a tempo, a execução volta com "preparando o Python pela primeira vez", e o preparo continua em segundo plano; o pedido seguinte reaproveita o mesmo preparo, e um preparo que falhou é tentado de novo. O gateway começa a preparar os runtimes ao ligar (quando o executor `wasm` está ativo) e `zylos-cli sandbox baixar-runtimes` também compila. Teste `preparo_lento_respeita_o_tempo_limite` (servidor que nunca responde, limite de 1 s).
- B4 documentado como limite do Windows em `docs/sandbox-nativo.md`: no modo nativo, `win.ini`, `hosts`, `services` e o nome da máquina continuam legíveis. O LPAC foi medido no PC do Victor em 03/12 e não resolve (os arquivos têm permissão para todos os pacotes; o Python precisa de `registryRead`, que devolve o nome da máquina). Por decisão do Victor, o LPAC saiu do PR; o patch está guardado. Para isolamento total: WASM, WSL ou Docker.
- `noturno.yml`: o alvo `sandbox-nativo` roda primeiro os testes de unidade do nativo e segue com os demais passos mesmo se um falhar. Passou no PC do Victor (81c708b).

### 2026-12-03 — F37 aprovada (#135)
Levantamento das 66 páginas da documentação oficial do Claude Code (lidas na GhostCLI) cruzado com o master, o plano e os PRs abertos; revisão pelo Opus 5.5 na GhostCLI. O Victor aprovou os 22 itens. Ordem: 37.1 primeiro; 37.2, 37.3 e 37.4 em paralelo; 37.18 logo depois.

### 2026-12-03 — F37 ganha 37.23 a 37.27
O Victor perguntou pela troca de modelo, pela escolha de modo e pelos outros controles do app do Claude. A escolha de modo já estava no 37.4, que ganha o botão no chat. Ele aprovou 5 itens novos: troca de modelo e esforço, raciocínio, modo rápido, editar e refazer, e interruptores no chat.

### 2026-12-03 — F37.3 ganchos (#137)
Crate novo `zylos-ganchos` (11 eventos; tipos comando, HTTP, modelo e subagente verificador; aprovação na instalação que guarda a cópia aprovada) ligado no laço do `zylos-agente`, no gateway (ganchos geral, do bot e do projeto) e na CLI (`zylos-cli ganchos listar|aprovar|remover`); passo `gancho` no rastro e na linha do tempo do cockpit. Ganchos só apertam: barram, pedem aprovação, reescrevem, explicam ou mandam continuar (até 3 vezes); nunca aprovam. Falha da regra barra por padrão. A GhostCLI voltou HTTP 502 em todos os modelos (GPTAstra, Fable 5.2, Sonnet 5.5) no dia; o código foi escrito na thread e revisado por um subagente de outro modelo, que achou 10 pontos. Corrigidos: saída em JSON quebrada ou com campo desconhecido virava "libera" (agora é falha e barra); falha no `fim_turno` deixava terminar; a cópia aprovada não tinha conferência de hash; a proteção dos arquivos de regras só valia com algum gancho ligado e era sensível a maiúsculas; o revisor de aprovações (F32.2) rodava antes do gancho `pedido_aprovacao`; aprovações ilegíveis desligavam os ganchos em silêncio (agora a execução não começa); `depois_ferramenta` rodava em chamada negada por falta de aprovação; o caminho da fonte não era normalizado. Revisão e auditoria na GhostCLI ficam para quando ela voltar. Falta para ✅: tela de ganchos no cockpit e um uso real no PC do Victor.

### 2026-12-03 — F37.4 modos de permissão e modo plano (#138)

Modo na seção `[aprovacao]` do bot, no início da execução (API, CLI `--modo`, `/plano` e `/modo` no chat) e trocável com a execução parada (`POST /execucoes/:id/modo`, passo `modo` no rastro). Plano: só leitura e rede; `plano.apresentar` pede a aprovação e, aprovado, vira `aceitar_edicoes`; escritas que vieram junto do plano não rodam. Sem perguntar: nada espera ninguém, o que pediria aprovação volta negado. Manual: pergunta até escrita local e desliga o revisor. Regras `sempre`/`nunca`/`negar` aceitam argumentos com glob (`**`, `*`, `?`), caminho com `..` nunca casa para liberar (`nunca`) e sempre casa para `negar`/`sempre`. Pendente: seletor de modo visual no cockpit (hoje é por `/plano` e `/modo` no texto) e troca de modo com a execução rodando (hoje só parada).

**Revisão (2026-12-03).** GLM-5.3 (revisão) e MiMo-V2.6-Pro (auditoria) pela GhostCLI. Corrigido: `negar`/`sempre` casam na dúvida (maiúsculas, `..`, valor que não é texto, `\`); aprovar o plano só libera o que rodaria no modo plano, mesmo que o modo tenha sido trocado enquanto o plano esperava; trocar o modo zera o que o revisor já liberou; afrouxar o modo (ao começar ou no meio) exige dono do tenant ou admin (403 para os outros); subagente fica com o mais restrito entre o modo do pai e o do bot; o `quem` da troca vem da identidade, não do corpo. Rejeitados com motivo no PR: `humano.perguntar` no sem perguntar (já negado), efeito `Rede` (só leitura por definição), trava envenenada (padrão do gateway), `negar` vencer a aprovação da pessoa (intencional).

### 2026-12-03 — F37.2 instruções de projeto em arquivo (#140)

o agente com pasta fixa lê `<casa>/ZYLOS.md` (só o tenant da instalação), `AGENTS.md`, `CLAUDE.md`, `ZYLOS.md`, `.zylos/ZYLOS.md` e `ZYLOS.local.md` na raiz, as regras sem `caminhos:` de `.zylos/regras/` e `.claude/rules/`; subpastas e regras com `caminhos:` entram com o resultado da ferramenta que tocou nelas. A mensagem de sistema não muda entre turnos (o cache de prompt continua valendo). Nada fora da raiz, nem por link simbólico; 40 KB por arquivo, 120 KB no começo e 40 KB por toque; `node_modules`, `vendor`, `target`, `.git` e afins nunca são lidos; `@~/` só a partir do `ZYLOS.md` pessoal. Desliga com `[espaco] ignorar_instrucoes` ou `ZYLOS_INSTRUCOES=desligado`. As instruções digitadas do projeto (F31, campo `instrucoes`) seguem à parte.

### 2026-12-03 — F37.23 e F37.24 modelo e raciocínio no chat (#142)
Novo `zylos_pensar::raciocinio` (níveis baixo, médio, alto, muito alto, máximo) e `Parte::Raciocinio` na conversa. Anthropic 4.6 em diante e família 5 recebem `thinking` adaptativo com `output_config.effort` (sem temperatura); os antigos recebem `budget_tokens` de 2 048 a 27 000; OpenAI e compatíveis recebem `reasoning_effort`. O raciocínio que volta (thinking assinado, redacted_thinking, `reasoning_content`, `reasoning`, `<think>`) vira evento `REASONING_*` no AG-UI e bloco dobrado no chat. `executar` e AG-UI aceitam `modelo` e `raciocinio`, guardados em `Execucao.escolha`; `GET /api/v1/modelos?bot=` junta os modelos de todos os provedores com preço (cache de 10 min, falha guardada por 60 s). No cockpit, seletor acima da caixa, comandos `/modelo` e `/esforco` (sem colidir com `/plano` e `/modo` da F37.4), aviso de custo e nome do modelo em cada resposta. A GhostCLI voltou HTTP 502 em todos os modelos (6 tentativas do `delegar`); revisão por Sonnet 5.5 e auditoria por Fable 5.2 na sessão, modelos diferentes do que escreveu. Corrigidos a partir delas: outro tenant podia escolher qualquer modelo com a chave da instalação (agora só o do bot, reservas, ajudantes e `[modelos] permitidos`); teto de gasto com modelo sem preço (agora 422); modelo que não aceita nível dava 400 (agora repete sem); raciocínio assinado depois de podar ou compactar daria 400 na Anthropic (agora sai); assinatura saía pela API; nome de modelo não Claude no protocolo Anthropic recebia `thinking`; `</think>` sem abertura; escolha lida depois do envio no cockpit; modelo guardado que sumiu da lista. Falta para ✅: uso com modelos reais no PC do Victor. A 37.26 (editar e refazer com versões, conversa temporária) fica para outro PR.

### 2026-12-02 — F33 planejada: evolução, aprendizado e correção

- Fase nova F33 (pedido do Victor: o zylos tem de evoluir, aprender, corrigir e pesquisar sozinho, no estilo do Hermes mas melhor, e converter skills, plugins, conectores e repositórios para Rust). Seção no `docs/PLANO-100.md`; proposta em https://claude.ai/artifact/BFew7PFsF2UuYzei3tynho.
- Decisões do Victor: nível 1 de autonomia com resumo diário, teto de US$ 0,30 por dia, código convertido como plugin Rust/WASM isolado e núcleo só por PR aprovado.
- Achados da F34 (PR #98, seção 5) incorporados: portão = laço da 34.18, poda com contadores `use` e `view`, fixtures e contrato offline da 34.2 (o `gate` do Tracely não é offline), memória em três camadas da 34.20, portão diferencial da 34.4, skills via `--help` da 34.8 e pacote de método da 34.9. Estimativa caiu de 22-30 para 18-26 dias.
- Victor aprovou os 25 itens da F34 (02/12); refinamentos dos artigos para 34.18 e 34.20 (§4.6–4.16 do `artigos-harness-report.md`) incorporados ao portão e à memória da F33.
- A 32.6 (PR #94) fica absorvida pela 33.3. Implementação ainda não começou.

### 2026-12-02 — F33 trilha C, lote 1: índice, deriva e ciclo de correção

- Crate novo `zylos-documentos` (33.14 a 33.16). O catálogo do índice saiu do `xtask` (#97) para o crate, e o `xtask indice` usa o mesmo código que o gateway.
- O auditor de deriva achou 205 erros e 63 avisos em 275 documentos; os erros viraram a linha de base da catraca, que só pode diminuir. O pior grupo são os runbooks YAML do SOAR (`docs/soar/runbooks/`): 19 arquivos com binários e pacotes que nunca existiram ou saíram.
- O ciclo de correção está completo como biblioteca, com executor, juiz, redator e ensaio como traits; o lote 2 liga as peças reais no gateway (33.15 fica 🔵).
- A revisão pela GhostCLI não rodou: o `delegar.yml` só existe no PR #82 e o GitHub só despacha workflow que está no `master`.

### 2026-12-03 — F33 trilha C: atualização para a fila

- O #121 (F20, 20.5) arquivou o crate `zylos-soar`. O portão da 33.15 passou a ler o runbook YAML com uma cópia mínima do formato (`crates/zylos-documentos/src/runbook.rs`), com os mesmos campos obrigatórios, para que um runbook aprovado aqui continue carregando no SOAR.
- O commit que arquiva o `zylos-soar` (691c88f, já no master) foi aplicado também aqui, para o ramo não carregar um crate sem dono. Isso gerou 10 erros de deriva reais em documentos que ainda apontam para `crates/zylos-soar` (`PROJECT_STRUCTURE.md`, `arquivo/operacao/docs/soar/RUNBOOK_AUTHORING_GUIDE.md` e três runbooks): o auditor pegou, e eles entraram na linha de base até alguém corrigir esses documentos.
- Linha de base da deriva com 215 erros (inclui um caminho novo de `crates/zylos-empresa/bots-prontos/arquiteto-workflows/ALMA.md`, que descreve o registro do próprio bot e não o repositório) e `docs/INDICE.md` regerado com os documentos que entraram no master.

### 2026-12-03 — F37.1 o zylos cuida dos próprios PRs (#136)

Revisão do código de git e da fila (GLM-5.3 via GhostCLI, 03/12). O Opus da GhostCLI deu 502 três vezes; a revisão saiu pelo GLM-5.3, em duas partes. Corrigido:
- o teste do lote roda num grupo de processos próprio e o tempo limite mata a árvore toda (antes os netos seguravam o pipe e a fila travava); a saída guardada tem teto de 1 MB por pipe e a leitura não espera mais de 10 s depois do fim;
- merge da fila usa `merge.conflictStyle=diff3`, e a união recusa bloco sem base (antes podia ressuscitar uma linha apagada);
- `.gitignore` saiu da lista de conflitos simples (a ordem das linhas muda o sentido);
- `=======` fora de um bloco (sublinhado de título) não é mais marcador; linha em branco não é tratada como repetida;
- a reversão usa `-m 1` quando o commit é um merge à mão e põe o commit no nome do ramo (`zylos/reverte-N-sha`);
- worktree quebrada é apagada e recriada uma vez.

Não aplicado: `HOME` no ambiente do teste (o teste roda código do PR com acesso ao disco de qualquer jeito; o isolamento de verdade é a sandbox do 17.10-12, no lote 3) e o ajuste do teto de testes na divisão ao meio (adiar sem veredito é o lado seguro).

Conferência das correções pelo MiMo: aplicado que a worktree só é recriada quando está quebrada (antes qualquer erro, como um commit inexistente, apagava a pasta e o build incremental). Os outros 5 pontos são menores ou já cobertos (separador ambíguo dentro do bloco cai em `Malformado`, que vai para revisão humana).

### 2026-12-03 — F36 aprovada: lições do harness2 (#128)

- ✅ Análise do Harness² (google-research/harness2) pelo código, método espectro com GhostCLI (GLM-5.3-Flash leu em massa, GPTAstra escreveu, Opus 5.5 revisou, Fable 5.2 auditou). Evidência: `docs/reverse-engineering/harness2-report.md`, 139 âncoras `arquivo:linha` conferidas no código do harness2; o espectro corrigiu 1 erro e 2 omissões.
- ✅ Victor aprovou os 9 itens (36.1 a 36.9) em 2026-12-03. P0: 36.1, 36.2, 36.3. Todos dependem do PR #105 (`zylos-evolucao`).

### 2026-12-04 — F36 implementada: lições do harness2 no laço de melhoria (#147)

- ✅ 36.1 Seletor cego (`zylos-evolucao::seletor`). Evidência: testes `seletor::testes` (mesma semente dá mesmos ids e ordem em 100 chamadas; base fora do pool; avaliador com viés escolhe a cópia em ≥ 8/10 no modo aberto e ≤ 2/10 no cego).
- ✅ 36.2 Falha do juiz não é falha do candidato (`portao`: `AvaliadorIndisponivel`, `Placar::indisponiveis`, `Decisao::Indecisivo`). Evidência: `tests/portao.rs` (juiz sempre fora = indeciso sem mexer na paciência; 1 de 10 fora sai do denominador e o candidato é aceito; reprovação real continua contando; juiz que só cai com o candidato num caso que passava = regressão).
- ✅ 36.3 Travas contra vazar o gabarito (`isolamento`: tripwire no crítico, `limpar_ambiente` por lista de permissão; avaliador `Execucao::Direto` recusado). Evidência: `isolamento::testes`, `tests/portao.rs`. 🟡 Nenhum avaliador do crate cria processo: o avaliador que executar código tem de usar o `zylos-sandbox` e declarar `Execucao::Sandbox`.
- 🟡 36.4 Refletor de adoção (`refletor`). Evidência: `refletor::testes` (contagem fecha com os casos; confiança < 0,3 descartada; 5 laços seguidos com 0 reincidência de edição que atrapalhou). Falta gravar a lição via `Conhecimento` no fim de cada laço.
- ✅ 36.5 Teto por laço (`OrcamentoLaco`). Evidência: `orcamento::testes_laco` (sub-teto US$ 0,05, candidatos de US$ 0,02: o 3º recusado; diário com US$ 0,25 durante e 0,26 depois).
- ✅ 36.6 Conferência contábil (`contabilidade`). Evidência: `contabilidade::testes` (2 de 3 candidatos, rótulo repetido e caso alterado falham; `registrar_incompleto` não mexe na paciência).
- ✅ 36.7 Superfície editável em TOML (`superficie`). Evidência: `superficie::testes` (cap, `name:` ausente, componente novo sem recompilar, id repetido, caminho com `..` ou absoluto recusado).
- 🟡 36.8 Modos paralelo e sequencial (`modos`). Evidência: `modos::testes` com avaliador simulado (sequencial aceita A e B num cenário em que o paralelo só aceita A; mesmo sub-teto para os dois). Falta o benchmark real com 20 skills.
- 🟡 36.9 Retomada do laço (`retomada`). Evidência: `retomada::testes` (retoma na rodada 4 com o mesmo estado; heldout alterado invalida). Falta `zylos evolucao lacos --retomar` e a ligação no agendador da F33.
- Processo: rascunho por GLM-5.3 pela GhostCLI (GPTAstra deu 502); revisão por Opus 5.5 e MiMo-V2.6-Pro pela GhostCLI, 18 achados, 13 corrigidos. `cargo test -p zylos-evolucao`: 88 testes; clippy limpo.

### 2026-12-03 — F38: rodada de repositórios de 2026-12-03 e fase F38 aprovada

- ✅ Relatórios conferidos no código e revisados por um segundo modelo: graphify, codegraph, CodeWiki, ponytail, superpowers, mattpocock/skills, affectUI (site e repositório) e a atualização do ruflo (`docs/reverse-engineering/`).
- ✅ Comparação e proposta em `docs/reverse-engineering/rodada-2026-12-03.md`, auditada (14 itens no rascunho → 8 itens e 2 regras).
- ✅ Fase F38 (38.1 a 38.10) aprovada pelo Victor em 2026-12-03 e registrada no `docs/PLANO-100.md`, incluindo a dependência nova tree-sitter do 38.5.
- 🟡 Achado para conferir já: `RelayStore::authenticate` (`apps/zylos-gateway/src/relay_api.rs`) só é chamado em testes; é o primeiro passo do 38.2.

### 2026-12-04 — F38: mapa de código com ligações, raio de impacto, vetos e cache de respostas

- ✅ 38.1 `xtask/tests/doc_arquitetura.rs`: o `ARCHITECTURE.md` só cita tipos que existem no código. Evidência: teste de mutação (tipo inventado no documento faz o teste falhar); um segundo teste confere que a lista de nomes de fora continua atual.
- ✅ 38.5 crate `zylos-grafo-codigo` (tree-sitter: Rust, Python, TypeScript/TSX, JavaScript, Go). Cada ligação traz arquivo, linha, trecho e confiança. Evidência: comparado ao rust-analyzer (LSIF do próprio repositório) em 12 sorteios de 30 funções: cobertura de 96,8% a 100% das referências; ligações firmes (alta/média) certas de 92,7% a 100%. A resposta só aponta para símbolos lidos, então não há símbolo inexistente. Repositório inteiro: 700 arquivos, 15,6 mil símbolos, 177 mil ligações em cerca de 2,7 s.
- ✅ 38.6 raio de impacto (`raio_por_simbolos`, `raio_por_linhas`, `linhas_do_diff`). Evidência: 11 commits antigos que mudaram a assinatura de uma função usada em outro arquivo; dado só o diff do arquivo da função, o raio achou 11 de 11 arquivos afetados (meta: 90%).
- ✅ Ferramentas dos bots `codigo.ligacoes` e `codigo.impacto` (só leitura), registradas com o `codigo.mapa`. `desde` aceita só ref git sem traço inicial. 4 testes.
- ✅ 38.7 vetos (`zylos-evolucao/src/vetos.rs`, `Evolucao::vetar_ideia`, `vetos`, `retirar_veto`): ideia recusada não volta, mesmo com outras palavras. Pedido de pessoa nunca é barrado. Evidência: 20 cenários no teste de unidade (10 paráfrases barradas, 10 ideias diferentes liberadas) e 15 no de integração, 0 repropostas.
- ✅ 38.8 `CachePedidos` + `CerebroComCache` (opcional). Evidência: 50 pedidos com 30% repetidos: 35 chamadas ao modelo, 15 respostas do cache; mudar qualquer parte do pedido muda a chave; só guarda resposta final sem chamada de ferramenta.
- ✅ Revisão por outro modelo: Opus 5.5 pela GhostCLI (rascunhos foram do GPTAstra, e o extrator de Rust foi reescrito pelo coordenador). 45 apontamentos conferidos um a um. Corrigidos: rótulo não atualizado ao regravar no cache, recursão com vários candidatos, diff usando linhas do lado antigo, `Default::default` com espaços, pasta de crate com `_`, teste com asserção que aceitava os dois resultados. Achados na nova medição: dois usos na mesma linha (`Arc::new(Conta::new())`) perdiam um deles; crate chamado `examples` tratado como exemplo. Não adotados (conferidos e sem defeito real): ids não contíguos, fatia UTF-8 em prefixo ASCII, ordem por proximidade, canonização do JSON (o serde_json já ordena as chaves).
- 🟡 Fica para outro PR: 38.2 a 38.4 (pareamento do celular), depois do PR #92. 38.9 e 38.10 entram com 37.8 e 37.4.

### 2026-12-04 — F37 lotes 1 a 3 (#149)
Rascunhos por GLM-5.3 via GhostCLI (GPTAstra, Opus e MiMo deram 502 no momento), revisão por modelos diferentes do autor (DeepSeek e Opus 5.5 via GhostCLI). Corrigidos a partir das revisões: aprovar arquivo de ganchos maior que 64 KiB seria aprovar às cegas (agora 422); corrida entre duas aprovações (trava); o agente podia chamar as rotas de ganchos com percent-encoding ou barras duplas (bloqueado); avaliador do `/objetivo` fora do ar concluía sem conferir (agora conta como `falta`); `$ref` aninhado para fora no `formato`; TTL de 1h do cache sem o cabeçalho beta daria 400; consulta ao conselheiro gasta mesmo quando o modelo caía (agora devolve); mensagem gigante esvaziava o contexto do conselheiro. Falta para ✅: uso com modelos reais no PC do Victor e a revisão da tela do cockpit.

### 2026-12-04 — F37.6 e F37.11 (#149, lote 4)
`/contexto` e `/compactar` no chat e nas rotas `GET /execucoes/:id/contexto` e `POST /execucoes/:id/compactar`; a compactação do laço virou `compactar_ate` (automática, pedida e ociosa usam a mesma), com o motivo e o foco no passo. Comandos do usuário lidos pelo gateway (`GET /api/v1/comandos`) e expandidos no cockpit; os da casa só para o tenant da instalação. Corrigidos a partir da revisão (Opus 5.5 via GhostCLI): pasta de comandos que é link simbólico não é lida; o foco vai ao resumidor como tema entre aspas, não como instrução.

### 2026-12-04 — F37.5 checkpoints e voltar atrás (#149, lote 5)
Novo `zylos_ferramentas::pontos`: antes de `arquivos.escrever`, `arquivos.editar` e `arquivos.editar_varios` gravarem, o estado anterior vai para `<dados>/pontos/<execução>/` (manifesto JSONL e cópias). Rotas `GET /execucoes/:id/pontos` e `POST /execucoes/:id/voltar` (código, conversa via bifurcar, ou os dois; 409 com a execução rodando); `/desfazer` no chat. Rascunho do armazenamento por GLM-5.3 (GPTAstra deu 524), reescrito na sessão; revisão por Opus 5.5 via GhostCLI. Corrigidos a partir dela: caminho fora da pasta de trabalho não é guardado; nome de cópia no manifesto é conferido antes de ler; limite de 10 000 escritas guardadas por execução. Fica de fora (como no Claude Code): o que comandos de terminal mudam.

### 2026-12-04 — F37.12 e F37.13 skills completas e subagentes em arquivo (#149, lote 6)
Skills com cabeçalho rico (`allowed-tools`, `model`, `effort`, `context: fork`) e índice curto na mensagem de sistema; `agente.delegar` ganhou `skill`. Agentes declarados em `bots/<bot>/agentes/*.md` e `<casa>/agentes/` (só tenant da instalação) entram na lista de perfis; o subagente roda como o bot do pai com o papel por cima, ferramentas fora da lista viram `negar` e o laço esconde do modelo as negadas sem argumentos. Revisão Opus 5.5 via GhostCLI: sem escalada nem vazamento entre tenants; corrigidos o índice de skills mostrado a um papel que não pode usá-las e o corte silencioso de skill longa.

### 2026-12-04 — F37.14 processos em segundo plano (#149, lote 7)
Novo `zylos_ferramentas::fundo`: registro de processos por execução (linhas guardadas, fim, parar). `testes.rodar` vai para o fundo sozinho depois de `esperar_s` (padrão 120 s) ou na hora com `fundo: true`; o laço entrega as linhas novas e o fim antes de cada volta, cercados como conteúdo externo; `processo.ler/parar/listar`; lembrete único antes de concluir; tudo parado em `terminar`. Gateway `GET /api/v1/fundo` (por tenant) e `POST /api/v1/fundo/:execucao/:id/parar`; cartões com Parar no chat. Revisão por outro modelo via GhostCLI: dos 5 apontamentos, só a injeção pela saída do processo era real (agora vai cercada, e marcada como suspeita quando tenta dar ordens); os de notificação perdida, trava e contagem não se confirmam no código. Processo de execução parada à espera de aprovação continua até o tempo-limite dele (no máximo 30 min).

### 2026-12-04 — F37.20 modo sem tela (#149, lote 8)
`zylos -p "pedido" --bot X` sem subcomando: acompanha a execução sem perguntar nada e sai com código fixo (0 concluiu, 1 falhou, 2 espera pessoa, 3 teto, 4 cancelada, 5 erro de uso/conexão); `--saida json` e `--saida fluxo` (NDJSON) para scripts e CI; `--esquema` usa o formato garantido. O lado biblioteca já existia no `zylos-agente` (executar, retomar com decisão por código, ganchos, revisor, observador): ganhou guia. Falta para ✅: uso real no CI do Victor.
Revisão do 37.20 por outro modelo via GhostCLI: corrigidos o estado desconhecido que deixava a CLI esperando para sempre (agora sai com 1), o teto `--max-segundos` também imposto no cliente (com 60 s de folga) e a saída vazia no modo texto quando só há `resposta_estruturada`.

### 2026-12-04 — F37.17 revisão de código sob pedido (#149, lote 9)
`/revisao` (e `/review`) é trocado no gateway por um roteiro: níveis baixo, médio, alto e máximo, com revisores por lente (`revisor-codigo`, embutido e só leitura) e, de `alto` para cima, verificação independente de cada achado (`verificador-achado`, que lê e roda testes); `corrigir` e `comentar`. Nova `github.comentar_pr` (revisão com comentários por linha, cai para comentário comum quando o GitHub recusa linha fora do diff). Revisão por outro modelo via GhostCLI; corrigidos a partir dela: o alvo digitado não pode mais fechar as aspas do roteiro; a URL do origin com usuário e senha não aparece mais em mensagens de erro; o verificador só lê processos em segundo plano; a busca do PR do ramo pega o mais recente.

### 2026-12-04 — F37.16 cliente MCP, parte 1 (#149, lote 10)
O leitor stdio responde aos pedidos do servidor (`ping`, `roots/list`; `elicitation` recusada com educação, o resto com -32601), cada `tools/call` pede progresso e a espera se renova enquanto o servidor manda `notifications/progress` (60 s sem notícia, teto de 30 min), e `tools/list_changed` fica anotado. Novas `mcp.chamar` (lista e chama ferramenta que surgiu depois de conectar; as já registradas não passam por ela, para valer a classificação do `mcp.toml`), `mcp.recursos` e `mcp.prompts`; a saída delas já entra cercada como conteúdo externo pelo laço. Revisão por outro modelo via GhostCLI; corrigidos: o progresso de uma chamada renovava o prazo de outra (agora por token) e `mcp.chamar` podia pular a classificação de uma ferramenta conhecida. Falta: login OAuth, elicitation perguntando à pessoa, prompts como comandos com barra, escopo por projeto e pedidos do servidor no transporte HTTP.

### 2026-12-04 — F37.19 eventos de fora na execução (#149, lote 11)
`/orientar texto` no chat manda orientação à execução em curso da conversa (mesmas regras de vínculo, permissão e tenant da aprovação pelo chat). Link assinado para CI, webhook ou monitor mandar eventos à execução: `POST /api/v1/eventos/:token` (rota pública, conferida por HMAC com chave derivada, separada da dos links de aprovação), conteúdo cercado como externo, até 16 KiB e 200 eventos por execução, 410 quando a execução termina. O link sai de `POST /api/v1/execucoes/:id/eventos/link` ou da ferramenta `eventos.link`. Revisão por outro modelo via GhostCLI; corrigidos: a contagem de eventos de execuções terminadas ficava na memória para sempre, e qualquer pessoa do tenant, mesmo sem poder executar bots, podia criar o link.

### 2026-12-04 — F37.21 sessões portáteis (#149, lote 12)
Uma conversa guardada pode ser exportada num arquivo JSON (`zylos-sessao-v1`, com chaves de API e senhas trocadas) e importada em outra máquina como sessão nova, no topo da lista, para o chat daquele bot abrir nela. CLI `zylos sessao` (listar, renomear, exportar, importar, link) e link `zylos://sessao/<id>` no app (o cockpit põe a sessão no topo e abre o chat no bot dela). Revisão por outro modelo via GhostCLI; corrigidos: o nome da sessão também passa pela máscara de segredos, e a sessão importada começa com um aviso de que o histórico veio de fora (um arquivo de outra pessoa poderia trazer "regras" na boca do bot).

### 2026-12-04 — F37.25 modo rápido do provedor (#149, lote 13)
O zylos pede o modo rápido da Anthropic (`speed: "fast"`, nos Claude que têm) e a prioridade da OpenAI (`service_tier: "priority"`), lê na resposta se foi usado e multiplica o custo (tabela do operador ou 2x). Liga por `/rapido`, pela API, pelo `zylos -p --rapido` ou no `bot.toml`; a resposta avisa do custo quando o modo vale de fato. Revisão por outro modelo via GhostCLI (o revisor principal deu 502; usado o reserva); corrigidos: o aviso agora sai também quando o padrão do bot liga o modo; fora do tenant da instalação só liga em bot liberado pelo operador; a lista de modelos da OpenAI não pega mais qualquer nome que comece com "o"; o `zylos -p` consegue desligar o padrão do bot. A rota pública de eventos do lote 11 entrou na lista de rotas sem identidade (o teste de rotas pegou).

### 2026-12-04 — F37.27 interruptores por conversa (#149, lote 14)
Busca na web, pesquisa profunda e conectores ligados ou desligados por conversa: no chat (`/web`, `/pesquisa`, `/conectores`, guardados por bot) e na API (`interruptores` no `executar` e no AG-UI). Desligar põe os grupos (`web.*`, `navegador.*`, `mcp.*`) em `aprovacao.negar`, que esconde e nega; os subagentes herdam. A pesquisa profunda junta à tarefa um roteiro com plano, fontes primárias e citações; sem web é recusada. Revisão por outro modelo via GhostCLI; corrigidos: `/pesquisa sim` não religa mais a web em silêncio (pede `/web sim` antes), `/web nao` avisa que desligou a pesquisa junto, e `interruptores: null` no AG-UI vale como ausente.

### 2026-12-04 — F37.22 acabamento do chat, parte 1 (#149, lote 15)
Barra de status no chat com modelo, raciocínio, modo rápido, interruptores, estilo, contexto e cache da última mensagem e custo somado da conversa; estilos de resposta (`/estilo conciso|explicativo`, `estilo` na API e no AG-UI, lista fechada no gateway); pergunta lateral (`/lado` ou `/btw`) que responde num quadro sem entrar na conversa. Revisão por outro modelo via GhostCLI; corrigidos: o custo de um bot não cai mais na barra de outro quando a pessoa troca no meio, a barra não fica pedindo de novo quando a rede falha, e uma pergunta lateral nova não recebe a resposta da anterior (rodadas) nem mexe em sinal já descartado.

### 2026-12-04 — F37.15 fluxos em leque e worktrees (#149, lote 16)
Um programa de code mode pode abrir subagentes: `await Promise.all(partes.map(p => zylos.agente.delegar({tarefa: p})))` (Python: `zylos.paralelo`). No máximo 4 rodam ao mesmo tempo e 50 por programa; cada filha recebe no máximo um quarto do orçamento que sobrava no pai, e o custo dela vira passo filho na conta do pai. Salvo com `programa.salvar`, o fluxo se repete com `programa.executar {skill, entrada}`. A delegação foi extraída para um só caminho (`subagentes::Delegacao`), usado pelo laço e pelos programas, com os mesmos ganchos e avisos. `agente.delegar {isolar: true}` cria uma `git worktree` em `.zylos/worktrees/` da pasta do pai (fora do `git status`, sem ganchos do repositório), a filha trabalha nela, e no fim o que mudou vira commit na branch `zylos/<nome>`; sem mudança, worktree e branch são apagadas. O gateway só aceita a worktree dentro das pastas liberadas do tenant, e numa worktree descartável não lê ganchos nem instruções da pasta. Revisão por outro modelo via GhostCLI, em três partes (o diff inteiro dava 502); corrigidos a partir dela: os ganchos do git agora apontam para uma pasta vazia fora do repositório (antes um caminho relativo, que a filha podia preencher dentro da worktree, e um gancho `post-commit` dela rodaria no fechamento) e o monitor de arquivos do git fica desligado; a worktree fecha mesmo se a chamada for cancelada de fora; registros de worktree cuja pasta sumiu são limpos antes de criar; a saída de erro do git é cortada em 2.000 caracteres; o gateway só aceita como worktree uma pasta dentro de `.zylos/worktrees`; nos programas, a fatia de orçamento de cada filha fica reservada enquanto ela roda (antes, uma filha nova podia receber orçamento que as que ainda rodavam iam gastar), sem orçamento livre a filha não abre, e o teto de 50 conta só quem pegou vaga.

### 2026-12-04 — F37.16 cliente MCP, parte 2 (#149, lote 17)
No transporte HTTP, a resposta SSE agora é lida evento a evento: progresso e `list_changed` são anotados, e um pedido do servidor no meio (ping, roots, elicitation) é respondido num POST à parte, em vez de travar até o fim do corpo; 60 s sem nenhum evento é desistência e o teto é o de 30 min. Prompts dos servidores viram comandos com barra: `/mcp__<servidor>__<prompt> args` (com `nome=valor` ou tudo no primeiro argumento) é trocado no gateway (executar e AG-UI) pelo texto do `prompts/get`; `GET /api/v1/mcp/prompts` lista para o chat, que mostra na ajuda e manda o texto como foi digitado. Só o tenant da instalação usa (os servidores são desta máquina). Ficam para depois: login OAuth, elicitation perguntando à pessoa e escopo por projeto (um `mcp.toml` dentro do repositório rodaria comandos ao abrir, então precisa de aprovação própria). Revisão por outro modelo via GhostCLI; corrigidos a partir dela: o leitor SSE trabalha em bytes (um caractere UTF-8 partido entre dois pedaços não quebra mais) e aceita fim de linha `\r`; ids de resposta em texto são aceitos; resposta HTTP de erro ao servidor vira aviso no log; aspas no argumento só contam logo depois de `nome=`; os prompts de vários servidores são listados em paralelo; um comando do usuário não pode começar com `mcp__`, e o chat não mostra o mesmo comando duas vezes.

### 2026-12-04 — F37.22 acabamento do chat, parte 2 (#149, lote 18)
Resumo ao voltar: o chat guarda no navegador quando cada conversa foi vista; ao abrir depois de 30 min ou mais, se o bot respondeu nesse tempo, mostra quantas respostas novas chegaram, o começo da última e um botão que deixa pronta a pergunta lateral pedindo o resumo (nada é gasto sem a pessoa mandar). Ditado: botão de microfone ao lado de Enviar que escreve na caixa o que a pessoa fala, sem enviar sozinho (reconhecimento de voz do navegador, em português ou inglês conforme o idioma da tela). Faltam do 37.22: diff com comentário por linha e prévia do app com conferência automática no desktop. Revisão por outro modelo via GhostCLI; corrigidos a partir dela: o ditado troca só o trecho que ele mesmo escreveu (o que a pessoa digitou no meio fica), para de verdade ao desligar (sem eventos atrasados) e mostra o erro em palavras; a conversa só é marcada como vista depois de carregada (trocar de bot rápido não marcava a errada); a hora do resumo segue o idioma da tela.

### 2026-12-04 — F37.22 revisão das mudanças com comentário por linha (#149, lote 19)
Novo `GET /api/v1/execucoes/:id/diff`: para cada arquivo que a execução mudou pelas ferramentas de arquivo, o conteúdo de antes da primeira escrita (dos checkpoints do F37.5) contra o de agora, em diff por linha com 3 linhas de contexto (LCS próprio, até 3.000 linhas por lado e 50 arquivos; binário, grande, sem cópia ou fora da pasta saem sem linhas). No chat, "ver mudanças" abre o diff; cada linha tem "+" para comentar, e "levar para a mensagem" põe os comentários na caixa com `arquivo:linha` e a linha citada. Falta do 37.22: prévia do app com conferência automática no desktop. Revisão por outro modelo via GhostCLI; corrigidos a partir dela: o arquivo é lido por um só descritor e conferido dentro da pasta (sem troca por link simbólico entre a conferência e a leitura); arquivo criado e apagado na mesma execução sai como apagado; erro de leitura aparece como aviso; o diff avisa quantos arquivos ficaram de fora; os comentários não somem quando a lista recarrega; "levar para a mensagem" acrescenta ao que já estava escrito.

### 2026-12-04 — conserto: painel de eventos do desktop (#149)

O teste do app instalado no Windows pegou um erro do 37.19: a regra que deixa o link de eventos sem login (`/api/v1/eventos/<token>`) também pegava `/api/v1/eventos/painel`, e o painel do desktop recebia 401, sem notificações. Agora só conta como link um token com ponto (`corpo.assinatura`); teste novo em `api_auth`.

### 2026-12-04 — F37.18 inteligência de código (LSP) (#151)

**Registro (2026-12-03/04).** Ferramentas novas `codigo.diagnosticos`, `codigo.definicao` e `codigo.referencias`. `arquivos.escrever`, `arquivos.editar` e `arquivos.editar_varios` anexam à saída uma nota "Erros que o servidor de linguagem viu" quando o arquivo editado ficou com erro. Servidores: rust-analyzer (`.rs`), pyright (`.py`), typescript-language-server (`.ts/.tsx/.js/.jsx/.mjs/.cjs`) e gopls (`.go`), um por projeto e linguagem, reaproveitados. Chaves: `ZYLOS_LSP=desligado` desliga tudo, `ZYLOS_LSP_APOS_EDITAR=desligado` só a nota, `ZYLOS_LSP_<LINGUAGEM>` troca o comando. A espera pelos erros acompanha o progresso do servidor (`$/progress` e `experimental/serverStatus`), para não responder "nenhum erro" enquanto ele ainda indexa.

**Revisão (2026-12-03).** Corrigido: pedidos que expiram saem da lista de espera; `initialize` com falha mata o servidor; dois pedidos ao mesmo tempo não sobem dois servidores (o segundo ficaria órfão); a espera pelos erros não perde aviso e dá erro se o servidor cai; limites de 8 KiB por cabeçalho e 64 MiB por mensagem; trecho da linha fatiado por caractere (sem pânico com acentos); número de linha acima de u32 recusado; detecção de `[workspace]` mais tolerante. Rejeitado: "linha impressa a partir de 0" (já é a partir de 1). Pendente, baixo: lista de textos abertos não encolhe; comando com espaço no caminho em `ZYLOS_LSP_<LINGUAGEM>`; `codigo.referencias` relê o arquivo para cada linha.

### 2026-12-05 — Segurança (PR #160, lote 4): wasmtime 36.0.23 → 36.0.24 (RUSTSEC-2026-0633, 0634, 0637)

- ✅ wasmtime, wasmtime-wasi, cranelift e dependências da mesma família sobem para 36.0.24 / 0.123.24
  (correção na mesma série 36.x, sem mudança de API; nenhum código precisou mudar).
- ✅ `cargo deny check`: advisories ok, bans ok, licenses ok, sources ok (antes falhava em todos os PRs).
- ✅ `cargo test -p zylos-sandbox`: 72 testes ok; `cargo check -p zylos-assimilator --features wasm` ok.
- ✅ Quarentena de 72 h (F35.11): exceção com motivo em `quarentena.toml` para as 37 crates 36.0.24/0.123.24, aprovada pelo Victor em 2026-12-05 (correção de segurança não pode esperar). Apagar as entradas depois de 2026-12-07 20:06 UTC.
- Entrou no lote 4 sem revisão por outro modelo: a GhostCLI recusou as revisões, e o Victor liberou em 2026-12-05 11:28 UTC. A revisão fica para depois.

### 2026-12-04 — F39 aprovada: catálogo de repositórios (#141)

- ✅ Catálogo analisado pelo código: 99 lotes do catálogo V7 (4.928 repositórios), 12 lotes de perfis e nomes (590), 23 grupos de links (1.128 sites, artigos e papers) e pedidos diretos (openshell, Qwen-MM-Plugins, 10 repositórios de orquestração, 2 clonadores de site). Triagem pela GhostCLI (GLM-5.3-Flash), relatórios completos com rascunho GPTAstra/glm-5.3, revisão Opus/MiMo e auditoria Fable, âncoras conferidas por script.
- ✅ O dono do projeto aprovou os 109 itens (F39.1 a F39.109) em 2026-12-04. 109 itens aprovados (F39.1 a F39.109), em 95 linhas de trabalho (27 itens estão em 13 linhas juntadas, porque fazem a mesma entrega) e 1 linha(s) se cobrem com item já existente do plano. Linhas de trabalho novas: 7 P0, 53 P1, 34 P2; cerca de 275 dias (piso das faixas).

### 2026-12-04 — F40 aprovada: papers de harness (#141)

- ✅ Leitura de 11 papers e artigos sobre harness de agentes pela GhostCLI (GPTAstra escreveu, Opus revisou, Fable auditou). Relatório: `docs/reverse-engineering/papers-2026-12-04.md`.
- ✅ O dono do projeto aprovou os 13 itens (F40.1 a F40.13) em 2026-12-04. P0: F40.3. Cerca de 36 dias.

### 2026-12-04 — F37.2: arquivos do git relativos ao repositório (#154)

- 2026-12-04 — F37.2 (pendência): nas ferramentas `git.diff`/`git.commit`, `arquivos` agora é lido como relativo ao repositório em `caminho` ao carregar as instruções por toque. Escrito por Opus 5.5; revisado na GhostCLI por Fable 5.2 e GLM-5.3 (aceitos: `strip_prefix` no lugar de `trim_start_matches`, detecção de unidade do Windows mais estrita; descartado: o caso `../x` apontado pelo Fable não acontecia, coberto por teste).

### 2026-12-04 — F39: os 7 itens urgentes (PR #155)

Aprovados pelo Victor em 2026-12-04 (F39 inteira). Rascunho GPTAstra via GhostCLI; revisão separada Opus 5.5 via GhostCLI. Detalhes: `docs/f39-urgentes.md`.

### 2026-12-05 — correções da revisão Opus 5.5 (todas "aprovar com correções")

- F39.89: prova do disjuntor com prazo (não trava em meio-aberto), soma sem estouro, sucesso tardio zera falhas.
- F39.1: comandos lidos respeitando aspas; crontab só listando; cp/mv só o destino; `2>&1` não grava; `at` só com hora; `git -c core.hooksPath`; todas as strings dos argumentos; casa desconhecida barra; WSL; `bin` por componente.
- F39.8: portão falha sem execuções; uma repetição além do máximo já falha; `NotaBaixa`; NaN falha; janela/teto de tokens do avaliador; CLI valida `--teto-usd`.
- F39.21: busca compila cada termo; numeração sem `thread_local`; linha enorme cortada; regravar não estende a vida.
- F39.44: pergunta sem palavra útil não pontua; corpus pré-tokenizado; NaN falha; métrica sem limiar avisa.
- F39.37: regex compilada uma vez por motor; id precisa de alfanumérico; crase só em par.
- Recusados com motivo: barrar o turno por gancho `fim_turno` com `se_falhar = bloquear` (contraria o F39.52); "pausa não implementada" (existe e tem teste); `c.nome` movido (o `json!` empresta); `CARGO_TARGET_DIR` no noturno (definido no ambiente do job).
- GhostCLI instável no dia (502/503/524 em todos os modelos): parte das correções foi escrita à mão a partir dos rascunhos GPTAstra.

### 2026-12-04 — F36 ligações e laço de melhoria ligado (#156)

- 36.4, 36.8 e 36.9 atualizados na tabela da F36 (ver linhas).

### 2026-12-04 — F33 trilha C, 33.15 lote 2: correção pelos documentos com as peças reais

- Limite conhecido: o sandbox não tem rede nem o gateway rodando, então runbooks que conferem o sistema vivo (`curl localhost:3000`) falham lá. O juiz e o redator foram instruídos a separar falha do documento de falha do ambiente; o teto diário limita o gasto.

- Revisão separada (2026-12-04/05): código escrito por Claude Opus 5.5; revisado por GLM-5.3 (z-ai/glm-5.3) pela GhostCLI, workflow `delegar` (execuções 47338268839 e 47338296645). Corrigidos os achados que se confirmaram no código: o juiz tirava a prova do primeiro passo com o mesmo comando (agora usa o que falhou); documento que não abre deixava o juiz julgar texto vazio (agora o veredito diz que não abriu); caminho absoluto ou com `..` no runbook é recusado; aplicação de correções aprovadas uma por vez; falha ao registrar no livro agora aparece no log. Achados conferidos e não aplicáveis: o portão já restringe o redator ao documento e aos pares; toda decisão que não é recusa na caixa é aprovação (`AllowOnce/AllowSession/AllowAlways`); decisão dupla para no `AlreadyDecided` antes de aplicar; o pedido `documentos.corrigir` é criado direto no store, sem regra "sempre permitir". Limite registrado: aprovar na caixa e a gravação falhar (arquivo mudou) deixa o pedido como aprovado; a falha vai para o livro e para o log, e o ciclo tem de rodar de novo.

### 2026-12-05 — F39.109 lote 1+4: Qwen-MM-Plugins em Rust (shared e mhs)

- ✅ Gravações dos lotes 1-4 (shared, core, nifti, mhs) do Qwen-MM-Plugins (Apache-2.0, commit eea01615), com os originais byte a byte, LICENSE e NOTICE, mais casos de fuzz escondidos.
- ✅ Plugin `qwen-mm-shared`: portão 100% (52 casos + 160 de fuzz, com mensagens de erro), selftest e deriva. Evidência: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_shared`.
- ✅ Plugin `qwen-mm-mhs`: portão 100% (58 casos + 220 de fuzz), selftest e deriva. Evidência: `--test qwen_mm_mhs`.
- ✅ `plugins/comum/py.rs` (semântica CPython 3.13): 8 divergências em ~8,4 mil vetores contra Python real, todas em casos de canto (unicode não atribuído, inteiros acima de i128).
- ✅ Revisão separada via GhostCLI: rascunho DeepSeek-V4.1-Flash, revisão claude-opus-5-5, auditoria claude-fable-5-2 (2026-12-05 ~12Z, depois de ~7 h de GhostCLI fora). Corrigidos: `//` de inteiros com piso no smart_resize (Rust truncava para zero com negativos), `round(x, n)` com n gigante (alocava texto enorme; com n < -400 dava NaN em vez de ±0.0), `fmt_d_zeros` com i128::MIN. Portão segue 100% e o harness de vetores segue 8379/8387.
- ⚪ Apontamentos não adotados (conferidos no código): fatia `&text[a..b]` com índices de regex (o crate regex sempre devolve limites de caractere); `as i128` em f64 (Rust satura, não há UB; acima de i128 é o limite conhecido); `norm_to_pixel` com mais de 4 itens (já dá o mesmo ValueError); `device_id` numérico (já exige string); strings no bbox (o `int("12")` do Python aceita); re-normalizar meta no check_read/check_write (é o que o adaptador do original faz; o portão confirma); cabeçalho sem texto integral da licença (LICENSE e NOTICE.md acompanham cada plugin, que é o que a Apache-2.0 pede); `unwrap` após checagem de tipo e Regex recompilado (estilo/desempenho, sem erro).
- 🟡 Lotes 2 (core) e 3 (nifti) gravados, mas ainda sem passar no portão; entram no próximo PR. O adendo do #141 erra ao dizer que o nifti lê .nii em Python puro: ele usa nibabel e numpy.

### 2026-12-03 — Auditoria do que entrou sem revisão separada

Pedido do Victor: auditar o código que foi escrito e conferido pelo mesmo modelo (antes do conserto do `delegar`
em 02/12, #115/#119, e nas mudanças "pequenas"). Escopo: os 15 PRs de código mesclados desde 01/12 (#82, #84,
#86, #87, #90, #95, #96, #100, #101, #102, #109, #113, #114, #126; o #88 já tinha auditoria dupla isolada).
Método: Fable 5.2 pela GhostCLI leu os diffs só de código (13 lotes, 47 suspeitas); cada suspeita foi conferida no
código atual do master `53cdc96`; a correção foi revisada pelo Opus 5.5.

- **Defeito real 1 (34.1, #109):** o classificador de risco deixava passar 9 formas de apagar tudo, provadas com
  uma sonda de 48 comandos: `cd / && rm -rf *` (saía Baixo), `busybox`/`toybox`, `mv /`, `rsync --delete`,
  programa calculado (`$x -rf /`), código inline (`python -c`, `node -e`, `perl -e`) e disfarces de nome no
  Python (`__import__`, `getattr`, `import ... as`, `from ... import`). Fechadas, com
  `crates/zylos-risco-comando/tests/brechas_auditoria.rs`.
- **Defeito real 2 (31.2, #84):** `POST /projetos/:nome/chat` não pegava a trava; com 24 mensagens ao mesmo
  tempo saíam 11 números. Trava posta; teste `mensagens_ao_mesmo_tempo_tem_numeros_diferentes`.
- **Alarmes falsos descartados:** caminho com `..` nos projetos (o nome passa por `id_valido`), backup de SQLite
  aberto (usa `VACUUM INTO`), chave de efeito sem tenant (o id da execução é UUID v4), leitura fora da trava no
  SOAR, `os` do Python no WASI, `socketpair` no seccomp e as demais.
- **Ficou para depois (baixo):** aprovação do SOAR (`aprovado_antes`) não amarra o pedido à execução atual;
  incidentes internos sem limite por minuto; webhook do SOAR lê o cofre antes de conferir a assinatura.
- **Documentos:** HANDOFFs que faltavam (F18, F23, F24, F30, F31, F34); F30 (30.1 a 30.9) e 34.1 marcados ✅.
  A seção da F32 (32.1, 32.3, 32.4 e 32.5 já mesclados em #95, #126, #102, #96) e o plano da F33 continuam nos
  PRs de documento #94 e #103, que ainda não entraram.

### 2026-12-05 — F39 importantes, frente B, lote 1: F39.3 (resposta cortada) e F39.6 (resposta recusada some da tela)

Método: cada tarefa foi escrita por um modelo e revisada por outro (conformidade com a especificação + qualidade) antes da próxima, numa conversa nova a cada pedido.

- ✅ **F39.3** — resposta cortada no limite de saída (`MotivoParada::LimiteTokens`) sem ferramenta não conclui: aviso ao modelo até 2 vezes, depois `MotivoFim::Truncada` (Falhou, código AG-UI `truncada`). Raciocínio parcial sem assinatura sai da conversa; o texto antes dos cortes entra na resposta final; a contagem recomeça quando o modelo volta a usar ferramentas. Testes: `resposta_cortada_avisa_e_continua`, `resposta_cortada_tres_vezes_falha_como_truncada`, `raciocinio_parcial_nao_e_reenviado`, `corte_depois_de_ferramenta_ganha_avisos_novos` (zylos-agente, tests/laco.rs).
  - Revisão: aceitas a contagem que zera depois de ferramenta e o texto cortado preservado na resposta; recusada a ideia de esconder da tela o texto cortado (ele continua valendo, a continuação vem logo depois).
- ✅ **F39.6** — novo `EventoAgente::TextoDescartado { caracteres, motivo }`, emitido antes de devolver ao modelo uma resposta já mostrada (gancho de fim de turno, juiz, `/objetivo`, formato). AG-UI: `CUSTOM zylos.texto_descartado` com o `messageId` da última mensagem. Cockpit (`AoVivo::aplicar`) apaga exatamente os `caracteres` (por `char`) e o separador que ele mesmo pôs. Testes: `resposta_recusada_e_descartada_da_tela` (laço), `texto_descartado_usa_o_mesmo_message_id` (agui), `descarta_resposta_recusada` (200 caracteres multibyte), `descarta_sem_texto_anterior`, `descarte_nao_come_paragrafo_do_modelo` (cockpit).
  - Revisão: aceito o separador só quando foi o cockpit que o pôs; recusado descartar na recusa do provedor (ali o texto é a resposta final, não uma tentativa rejeitada).

### 2026-12-05 — F39 importantes, frente B, lote 2: F39.77 + F39.106 (pedido repetido não roda duas vezes) e F39.12 (fila de orientações)

- ✅ **F39.77 + F39.106** — middleware novo `apps/zylos-gateway/src/operacoes.rs` em todo o roteador de execuções: com `Idempotency-Key`, o mesmo pedido repetido (mesma pessoa, método, caminho e corpo) devolve a resposta guardada por 24 h com `idempotent-replayed: true` e `"deduplicado": true`, sem rodar de novo; outro corpo com a mesma chave = 422; repetição durante o primeiro = 409; erro e SSE não ficam guardados; teto de 20 mil operações. Vale para executar, decidir, responder, orientar, cancelar, voltar, compactar, modo e bifurcar. Cockpit manda a chave ao enviar no chat (prefixo da aba + contagem de envios aceitos + hash do pedido), então o duplo clique vira um envio só. Testes: 11 do middleware (`cargo test -p zylos-gateway --lib operacoes`), `mesma_chave_de_operacao_nao_cria_duas_execucoes` (gateway), `testes_chave_envio` (cockpit).
  - Desvio da especificação: sem chave o pedido segue normal (exigir quebraria clientes); `ZYLOS_EXIGIR_CHAVE_OPERACAO=1` exige em executar. A guarda é em memória: reiniciar o gateway esquece as chaves.
  - Revisão: aceitos guardar todos os cabeçalhos da resposta, não ler corpo sem tamanho conhecido ou acima de 4 MiB (passa intacto) e o teto de entradas; recusados o "TOCTOU" na entry API (a entrada segura o lock do shard) e, no cockpit, trocar a chave depois de falha (o gateway não guarda falhas, e manter a chave é o que protege o retry depois de queda de rede).
- ✅ **F39.12** — `crates/zylos-agente/src/fila.rs`: orientações da pessoa entram numa fila por execução (`UmPorVez` padrão, `Todos` opcional), com `cancelar`/`remover_onde`. Orientação que chega enquanto o modelo escreve a resposta final é entregue antes de concluir (até 20 voltas); o que sobra quando a execução acaba vai para o log e sai da memória. Gancho novo `orientacao` com o lote em `orientacoes`. Gateway: `POST /orientar` devolve `id`; `GET /execucoes/:id/orientacoes`; `DELETE /execucoes/:id/orientacoes/:n`. Testes: 4 da fila, `orientacoes_entram_uma_por_passo_e_a_cancelada_nao`, `orientacao_que_chega_no_fim_nao_se_perde` (laço).
  - Revisão: aceito registrar no log as orientações não entregues; recusado o "gancho dispara com fila vazia" (há retorno antes).

### 2026-12-05 — F39 importantes, frente B, lote 3: F39.13 (falhas do modelo com nome) e F39.14 (fechar direitinho, subagente não fica órfão)

- ✅ **F39.13** — `crates/zylos-pensar/src/falhas.rs`: `classificar(&ErroProvedor)` em 8 classes (limite de uso, contexto cheio, indisponível, rede, tempo, autenticação, pedido recusado, resposta estranha), com `em_texto` e `repetir_vale`; `reparar_json` conserta argumentos de ferramenta cortados ou sujos e só devolve objeto (limite de 1 MiB). `conversa.rs` usa o conserto antes de cair em `_argumentos_invalidos`. Laço: contexto cheio compacta uma vez até metade dos tokens (`motivo: contexto_cheio`) e tenta de novo; a classe vai para `erro` e para o detalhe do passo. Testes: 3 em `falhas` (pensar), `contexto_cheio_compacta_uma_vez_e_continua`, `contexto_cheio_duas_vezes_falha_explicando`, `limite_de_uso_falha_com_classe_na_mensagem` (laço).
  - Revisão: aceitos ignorar fechamento sem abertura no conserto, 402 e "billing"/"credit balance" como limite de uso; recusados o "barra invertida no fim quebra o conserto" (o teste novo `{"a":"x\\` mostra que não quebra) e o piso no alvo da compactação (contexto cheio já é contexto grande).
- ✅ **F39.14** — subagente largado: `Delegador::cancelar` (padrão vazio; o gateway cancela a execução filha) chamado por uma guarda quando a espera de `agente.delegar` é derrubada no meio; desarmada quando a filha termina. Fechar direitinho: `aviso_de_fechamento` avisa o modelo uma vez com custo a 80%, faltando 2 passos ou com 85% do tempo; o resultado parcial no estouro já existia (B6). Testes: `filha_largada_e_cancelada_e_a_esperada_nao`, `espera_largada_no_meio_cancela_a_filha` (subagentes), `perto_do_limite_de_passos_avisa_uma_vez_para_fechar`, `aviso_de_fechamento_junta_custo_e_tempo` (laço).
  - Revisão: aceitos registrar no log quando o cancelamento falha (menos 409, filha já terminou) e folga maior no teste com tempo; recusado o "restam 0 passos" (o laço para antes de chegar ao aviso nesse caso).

### 2026-12-05 — F39 importantes, frente B, lote 4: F39.78 (reconectar sem perder eventos) e F39.76 (aba sem rota não aparece)

- ✅ **F39.78** — gateway (`Entrada::registrar`): passado `MAX_EVENTOS`, os eventos essenciais (fim, `zylos.aprovacao_pendente`, `zylos.pergunta`, `zylos.decidido`, espera de subagente) continuam guardados até `MAX_EVENTOS_ESSENCIAIS` a mais, e um marcador `zylos.eventos_cortados` entra uma vez; antes, um pedido de aprovação depois do teto sumia e a execução ficava parada para sempre. Cockpit: quando o navegador desiste do EventSource (CLOSED), o painel reabre com `?desde=<último visto>`, esperando 1, 2, 4, 8, 16 e depois 30 s, sem reabrir se o painel fechou, a execução mudou ou terminou. Testes: `eventos_acima_do_teto_guardam_os_essenciais_e_avisam` (gateway), `reconexao_espera_cada_vez_mais_ate_30_s`, `reconexao_continua_do_ultimo_evento` (cockpit).
  - Revisão: aceito conferir de novo, na hora do timer, se a tela ainda mostra a mesma execução; recusados o "desde fica velho" (é lido na hora de abrir), "timers acumulados" (cada EventSource fecha uma vez só) e "desde deveria ser vistos+1" (o gateway trata `desde` como Last-Event-ID).
- ✅ **F39.76** — `apps/zylos-cockpit/abas_rotas.txt` (lido pelos dois lados): rota principal de cada uma das 45 abas. Teste de paridade `toda_aba_tem_rota_no_gateway` (GET no roteador real; reprova com rota inexistente, conferido com uma linha falsa). O gateway confere ao subir, com OPTIONS no roteador interno, e responde `GET /api/v1/rotas/abas`; a barra lateral esconde o que falta. Testes: `toda_aba_esta_na_lista_de_rotas`, `aba_sem_rota_no_gateway_some` (cockpit).
  - Desvio: a paleta de comandos ainda lista todas as abas; só a barra lateral esconde.
  - Revisão: aceitos ler só o primeiro campo depois da classe (comentário na linha não vira rota), proibir rota com parâmetro no arquivo e, no laço, não repetir o aviso de fechamento depois de uma pausa e permitir nova compactação se o contexto encher de novo mais adiante; recusados o "block_in_place fora de runtime multi-thread" (o `build_router` já exige) e o "CORS responde OPTIONS" (a conferência usa o roteador interno, sem as camadas de fora).

### 2026-12-05 — F37.16 login OAuth nos servidores MCP (#164)
✅ `zylos-cli mcp login/logout <servidor>`: descoberta pelos metadados do recurso protegido e do servidor de autorização, registro automático do cliente (ou `oauth_client_id`), PKCE S256, `resource`, volta em 127.0.0.1 (outra página batendo na porta não derruba o login), tokens em `~/.zylos/mcp-oauth/` só do usuário. O cliente MCP HTTP põe o token, renova sozinho (uma renovação por vez para cada servidor) e repete uma vez em 401; sem login, o erro diz o comando. Evidência: `cargo test -p zylos-ferramentas --lib -- mcp` (inclui login de ponta a ponta com servidor de mentira, renovação e erro sem login). Revisão por outro modelo via GhostCLI; corrigidos: leitura do `WWW-Authenticate` com nome de parâmetro exato, trava de renovação por servidor, volta com `state` errado não encerra o login.

### 2026-12-05 — F37.16 perguntas do servidor MCP à pessoa (#164)
✅ `elicitation/create` vira pergunta à pessoa: o zylos só anuncia `elicitation` com o gateway ligado; cartão no chat com o formulário dos campos (texto, número, inteiro, sim/não, lista, data), Recusar e Agora não; 10 min para responder; resposta conferida contra o esquema; o prazo de silêncio da chamada não corre enquanto a pessoa responde. Com chamadas de tenants diferentes abertas no mesmo servidor, a pergunta é recusada (não dá para saber de quem é). `GET/POST /api/v1/mcp/perguntas`. Evidência: `cargo test -p zylos-ferramentas --lib -- mcp`, `-p zylos-gateway --lib -- mcp_`, `-p zylos-cockpit --lib -- perguntas_mcp i18n`. Revisão por outro modelo via GhostCLI; corrigidos: associação da pergunta à execução certa, envio duplo no cartão, cartão que voltava com uma atualização atrasada.

### 2026-12-05 — F37.16 servidores MCP do repositório com aprovação por repositório (#164)
✅ Aprovado pelo Victor em 05/12. `.zylos/mcp.toml` no repositório só liga depois que um admin aprova aquele conteúdo (SHA-256) para aquele repositório; o cartão mostra o que cada servidor vai rodar (variáveis e cabeçalhos só pelo nome); arquivo mudado pede de novo; recusa é lembrada; link simbólico para fora e arquivo acima de 64 KiB não valem; nome repetido com o global não entra. `GET /api/v1/mcp/projetos`, `POST /api/v1/mcp/projetos/decidir` (só admin, só o conteúdo mostrado). Evidência: `cargo test -p zylos-ferramentas --lib -- mcp_projeto`, `-p zylos-gateway --lib -- mcp_`. Revisão por outro modelo via GhostCLI, tarefa por tarefa; corrigido: reconexão única quando várias execuções começam juntas.

### 2026-12-05 — F37.22 prévia do app com conferência automática (#164)
✅ `previa.abrir/conferir/fechar`: sobe o servidor de dev (npm run dev/start ou trunk serve) em segundo plano, acha o endereço local e confere a página (HTTP e telas de erro do vite/next/webpack). Com prévia aberta, cada edição de arquivo confere a página e junta o motivo à resposta se ela quebrou (`ZYLOS_PREVIA_APOS_EDITAR=desligado` tira). A prévia fica ligada à pasta de trabalho e segue nas próximas mensagens do chat; o fim da execução não para o servidor. Cartão "Prévia do app" no chat (navegador e desktop) com a página embutida, Conferir agora e Fechar; `GET/POST /api/v1/previas`. Só endereços locais; moldura só `localhost`/`127.0.0.1` (CSP `frame-src`). Evidência: `cargo test -p zylos-ferramentas --lib -- previa`, `-p zylos-gateway --test execucoes_api -- previas`, `-p zylos-cockpit --lib -- previa_app i18n`. Revisão por outro modelo via GhostCLI em cada tarefa; corrigidos: corrida ao registrar, corpo da página limitado, prévia morta esquecida.

### 2026-12-05 — Auditoria final do #164 por outro modelo via GhostCLI
✅ Auditoria de contexto zero em 5 partes (OAuth, cliente MCP, MCP do repositório, perguntas, prévia). Corrigidos: login só para servidor MCP em https (ou local), nome do parâmetro do `WWW-Authenticate` sem diferenciar maiúsculas, erro do servidor de autorização sem caracteres de controle, `.zylos/mcp.toml` só lido para o tenant local (os servidores MCP valem para o gateway inteiro), marca de reconexão solta mesmo se a tarefa cair, teto de perguntas abertas também por tenant (10). Conferidos e descartados por já estarem tratados no código: XSS na volta do login (o texto é fixo), 401 vazando corpo, `pasta` da decisão (só vale a pendente), DNS rebinding na prévia (só hosts literais locais), pergunta sem prazo (10 min no cliente).

### 2026-12-05 — F40.3, F40.13 e F40.5 (#159)

- 🟡 F40.3 — verificação antes de encerrar: `crates/zylos-agente/src/pre_parada.rs`. Depois de mudar arquivos, o agente só encerra com `testes.rodar` verde; 3 avisos e depois `sem_verificacao`. `[encerrar]` no `bot.toml`. Rascunho GPTAstra, revisão Opus 5.5 (GhostCLI), achados médios corrigidos. Falta: uso real no PC.
- 🟡 F40.13 — placar de falsas conclusões: `crates/zylos-agente/src/conclusao.rs`; `GET /api/v1/custos` (`conclusoes`, `conclusoes_por_bot`), `falsas_conclusoes` em `GET /api/v1/execucoes`, painel de execuções do cockpit e benchmark `11_codigo_modo`. Falta: revisão por outro modelo (GhostCLI fora do ar em 2026-12-05 04:05Z) e conferir no cockpit real.
- 🟡 F40.5 — verificador separado do coordenador de projeto: `crates/zylos-agente/src/verificador.rs`; subagente só de leitura confere a conclusão quando algo mudou; 2 reprovações = `sem_evidencia`. `[encerrar] verificar_coordenador`. Falta: revisão por outro modelo e uso real num projeto.
- 🟡 F40.1 — assinaturas de falha: `crates/zylos-agente/src/assinaturas.rs`; `erro_texto` no passo, aviso ao modelo a cada 3 erros seguidos, grupos em `GET /api/v1/custos` (`assinaturas`). Escrito sem rascunho da GhostCLI (fora do ar; regra de não pausar). Falta: revisão por outro modelo e ligar ao portão da F33.
- 🟡 F40.2 — trajetória crua por fatia: `rastro::eventos` + `GET /api/v1/execucoes/:id/trajetoria`. Mesma ressalva de revisão.

### 2026-12-05 — revisões da F40 (#159)

- Revisão Opus 5.5 de F40.13/F40.5 e de F40.1/F40.2, auditoria Fable 5.2 da F40 inteira (GhostCLI). Corrigido: o verificador agora para quando a execução é cancelada (antes seguia até o próprio limite); nota de reprovação sem espaços sobrando; evidências cortadas avisam que foram cortadas; a regra da F40.3 conta qualquer ferramenta com efeito `escrita_local` (plugins, MCP) fora de `git.*`/`prs.*`; a trajetória crua mascara chaves e documentos pessoais nos resultados. Achados conferidos e descartados: contagem de avisos (já checa antes de somar), `+ 1` dos argumentos repetidos (a sequência conta como uma ocorrência), checagem de tenant em `/trajetoria` (já usa `copia`). Risco aceito: injeção de texto no verificador; ele só lê, e uma aprovação forjada deixa tudo como era sem a F40.5. Falta para ✅: uso real no PC.

### 2026-12-05 — F40.4 (#159)

- 🟡 F40.4 — memória de trabalho e memória experiencial separadas: `crates/zylos-agente/src/observacoes.rs` (resultados antigos em começo+fim pela idade) e `crates/zylos-agente/src/experiencia.rs` (nota de experiência ao fim, até 3 parecidas no início, pela barreira do F35.6); seção `[contexto]` no `bot.toml` (`observacoes_apos_turnos`, `experiencia`), ligada no gateway; medida de tokens antes/depois no teste `observacoes_antigas_viram_cabeca_e_cauda`. Feito em tarefas pequenas (rascunho GPTAstra, revisão Opus 5.5 a cada tarefa, via GhostCLI). Falta para ✅: medir a acurácia antes/depois no PC (docs/benchmarks, seção 5).

### 2026-12-05 — F40.9 (#159)

- 🟡 F40.9 — skills versionadas com taxa de sucesso antes/depois: `zylos_ferramentas::skills::versao` (hash do conteúdo, em `skills.ler`/`skills.copiar`), `detalhe.skill` no passo, `crates/zylos-agente/src/skills_uso.rs` (placar por versão, `piorou`) e bloco `skills` em `GET /api/v1/custos`. Tarefas com rascunho GPTAstra e revisão Opus 5.5 a cada uma (GhostCLI). Falta para ✅: tela no cockpit e uso real com uma skill alterada no PC.

### 2026-12-05 — F40.10 (#159)

- 🟡 F40.10 — catálogo da memória no início, com taxa de reuso: `crates/zylos-agente/src/catalogo_memoria.rs`, `[contexto] catalogo_memoria`, `Execucao.catalogo_memoria`, bloco `memoria_reuso` em `GET /api/v1/custos` (com e sem catálogo). Pela barreira do F35.6. Rascunho GPTAstra, revisão Opus 5.5 (GhostCLI). Falta para ✅: comparar o reuso com e sem catálogo em uso real no PC.

### 2026-12-05 — F40.6 (#159)

- 🟡 F40.6 — registro tipado só-acréscimo entre agentes do projeto: `crates/zylos-empresa/src/registro.rs` (OBSERVADO/FATO/FALHA/ALEGAÇÃO, `registro.jsonl`, id = linha, busca estilo grep), ferramentas `projeto.registrar` e `projeto.buscar_registro` para coordenador e conversas, 10 falhas recentes no pedido de cada conversa nova. Rascunho GPTAstra, revisão Opus 5.5 por tarefa (GhostCLI). Falta para ✅: tela do registro no cockpit e uso real num projeto.

### 2026-12-05 — F40.7 (#159)

- 🟡 F40.7 — declaração `arriscada` obrigatória nas chamadas sensíveis + juiz por spawn: `crates/zylos-agente/src/arriscada.rs` (esquema, leitura e limpeza da declaração), `crates/zylos-agente/src/juiz.rs` (`JuizLimpo`: chamada nova ao mesmo modelo, sem a conversa; só nega ou manda para a pessoa, nunca libera), ligação no laço (`Execucao.negadas_risco`, passo `aprovacao` com `quem = "juiz:..."`) e `[aprovacao] juiz_risco` no `bot.toml`, ligado no gateway. Tarefas pequenas com rascunho GPTAstra e revisão Opus 5.5 em cada uma (GhostCLI). Falta para ✅: uso real no PC e medir quantas chamadas o juiz nega sem a pessoa.

### 2026-12-05 — F40.12 (#159)

- 🟡 F40.12 — limites do ambiente descritos ao agente + relato de fragilidade: `crates/zylos-agente/src/limites_ambiente.rs` (bloco só com frases verdadeiras para o bot, placar de relatos e bloqueios), `crates/zylos-ferramentas/src/ambiente.rs` (`ambiente.relatar_fragilidade`, só lê), `[contexto] limites_ambiente` ligado no gateway e bloco `ambiente` em `GET /api/v1/custos`. Rascunho GPTAstra e revisão Opus 5.5 em cada tarefa (GhostCLI). Falta para ✅: tela no cockpit e uso real no PC.

### 2026-12-05 — F40.8 (#159)

- 🟡 F40.8 — manual de comportamentos do próprio zylos: `crates/zylos-grafo-codigo/src/manual.rs` (catálogo TOML → pontos do código pelo grafo de chamadas da 38.5, por árvore sintática em vez de rust-analyzer, mais a visão de quais campos da execução cada comportamento lê e escreve), catálogo `docs/manual-zylos/comportamentos.toml` (12 comportamentos do laço), manual gerado `docs/manual-zylos/README.md` (exemplo `manual_do_zylos`) e teste `manual_zylos`, que falha quando uma âncora some do código. Rascunho GPTAstra, revisão Opus 5.5 por tarefa (GhostCLI). Falta para ✅: medir se o manual reduz os tokens de planejamento do laço de melhoria (F33/F36) e cobrir gateway e daemon.

### 2026-12-05 — F40.11 (#159)

- 🟡 F40.11 — ablações do harness com base estatística: `crates/zylos-agente/src/ablacao.rs` (liga o harness completo menos um componente, registro JSONL, Wilson e Newcombe, conclusões ajuda/atrapalha/sem diferença/poucos dados) e o exemplo `15_ablacoes` (10 tarefas × 8 braços por modelo; o CI roda com roteiro). Não há crate SOAR no repositório: o "registro no SOAR" do plano virou o registro JSONL de ablações em `docs/benchmarks` (seção 6). Rascunho GPTAstra, revisão Opus 5.5 por tarefa (GhostCLI). Falta para ✅: rodar com 2 ou mais modelos reais no PC e decidir os componentes pelo resultado.

### 2026-12-05 — auditoria Fable de F40.7, F40.12, F40.8 e F40.11 (#159)

- Auditoria Fable 5.2 (GhostCLI) do diff das quatro. Conferido e mantido: a opinião "pessoa" do juiz vira motivo de aprovação, que é piso fixo do revisor automático e faz o modo de permissão perguntar mesmo com `nunca` (teste novo `revisor_automatico_nao_libera_o_que_o_juiz_mandou_para_a_pessoa`); o intervalo de Newcombe segue a fórmula canônica; `codigo.*` sempre roda isolado e sem rede. Risco aceito: os argumentos do relato de fragilidade ficam no rastro como os de qualquer ferramenta (o placar de `/custos` mascara segredos).

### 2026-12-05 — correção do lsp_real no Windows (#169, lote 5)

- O cliente LSP pede os diagnósticos ao servidor (`textDocument/diagnostic`, pull) depois de cada edição, em vez de esperar o silêncio das notificações; o pull é calculado sobre o texto atual, então o erro corrigido não volta. `crates/zylos-ferramentas/src/lsp/cliente.rs`. Test Suite (Windows) verde no #169. Entrou no lote 5 sem revisão por outro modelo: o Victor liberou em 2026-12-05 17:33 UTC ("liberar agora e revisar depois"); a revisão Opus/Fable vem num PR à parte.

### 2026-12-05 — #89: F27A: zylos como servidor MCP completo

### 2026-12-01 — F27A: servidor MCP completo (#89)

- 27.1 a 27.7 ✅ (auditoria isolada 2 aprovada).
- Núcleo `zylos-mcp-servidor`, `zylos-cli mcp` (stdio, gateway embutido ou `--autonomo`), ferramentas com aprovação esperando a caixa única, bots como `bot.<nome>`, recursos e prompts, escopos `mcp:*` e OAuth 2.1, perfil Hermes; `zylos-hermes-adapter` apagado.
- Achado no teste com o Claude Code real: o cliente mata a CLI com sinal e o gateway embutido ficava órfão; agora ele sai quando a entrada fecha (`ZYLOS_SAIR_COM_ENTRADA`, teste `embutido_sai_quando_a_cli_some`).
- Aceite "Claude Code chama bot e ferramenta com aprovação": conexão conferida aqui (`√ Connected`); a chamada guiada pelo modelo fica para os testes manuais no PC.
- Auditoria isolada 1 (juiz sem contexto): **REPROVADA**, 13 achados. Corrigidos no mesmo PR: OAuth remoto barrado pela trava "só desta máquina" (agora aceita `ZYLOS_URL_PUBLICA` com login, teste com a trava); `?bot=` abria bot fora do `expor_bots`; o cliente aprovava a si mesmo por elicitation (agora só no modo local, `ZYLOS_MCP_APROVAR_NO_CLIENTE`); refresh sobrevivia à revogação e não vencia (90 dias, revogação corta); recursos e prompts sem escopo; chamada em JSON não era cancelada quando o cliente caía; memória do MCP compartilhada entre tenants; Hermes sem egress/livro; `--gateway`; limites de sessões (32 por pessoa) e de registro OAuth; corrida no pedido avulso. Novo `apps/zylos-cli/tests/mcp_cli.rs` com o binário da CLI (gateway anunciado, embutido que sai junto, `--autonomo`). Teste de unidade do PKCE tinha o valor do apêndice B da RFC 7636 errado.
- Auditoria isolada 2 (outro juiz sem contexto): **APROVADA**, os 12 itens conferidos no código e os testes rodados. Ficam 3 nits registrados: registro OAuth sem limite de taxa (um cliente que registrou e ainda não autorizou pode ser tirado numa enxurrada de 500 registros); refresh token gasto mesmo quando a troca falha por client_id errado (falha segura); `ZYLOS_URL_PUBLICA` com porta padrão explícita (`:443`) não bate com o `Host` sem porta (falha fechada).

Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Nenhum apontamento se confirmou no código; nada a corrigir.

### 2026-12-05 — #91: F27: agentes externos, ACP nas duas direções e A2A

**Status geral:** 🟡 EM ANDAMENTO — 195 de 501 tarefas auditadas (tabela conferida contra o master em 2026-12-08)
### 2026-12-01 — F27 agentes: delegação, ACP e A2A (#91)

- 27.8, 27.17, 27.18, 27.19 e 27.28 ✅; 27.9 a 27.16, 27.20 a 27.22 e 27.25 a 27.27 🟡 (falta rodar com agentes e editores reais no PC do Victor); 27.23 e 27.24 🔵. As tarefas 27.1 a 27.7 (MCP) são de outra frente.
- Bots usam agentes de código (Claude Code, Codex, qualquer agente ACP) como ferramenta, como subagente (`destino = "acp:<ficha>"`) e como cérebro (desligado por padrão, `ZYLOS_ASSINATURA_COMO_CEREBRO=1`); cada bot vira agente ACP no editor (`zylos-cli acp --bot`) e agente A2A 1.0 na rede (`ZYLOS_A2A_BOTS`).
- Auditoria isolada (agente separado, só leitura): 0 críticos, 10 importantes. Corrigidos com teste: `modelo`/`retomar` virando opção da CLI; token A2A indo para outra origem, por http ou para a rede interna; SSE cortado em 60 s; recusa no lote de aprovações do editor ignorada; leitura ACP fora da pasta pelos `locations`; delegação aplicável por outro bot, id previsível e diff sem limite; fuga por link quebrado; segredos do zylos herdados pelos agentes; abertura ACP sem prazo e pedido depois do fim travando. Também: linha ACP lida sem limite, `A2A-Version`, capacidades anunciadas sem uso.
- Limites que ficam, escritos em `docs/acp.md` e `docs/a2a.md`: em só leitura o Claude Code e o Codex ainda leem fora da pasta; a worktree divide `.git` com o repositório; processos netos não são encerrados; o cérebro por agente não interrompe uma volta já em andamento; a conferência de SSRF não cobre DNS que muda de endereço; no modo local sem login o `POST` do A2A também fica sem login.
- Pedido do Victor: bots comandam o herdr e o Orca pela CLI deles (`orquestrador.herdr.ver/agir`, `orquestrador.orca.ver/agir`; `agir` pede aprovação). Testado com binários falsos; falta rodar com as CLIs reais no PC do Victor. Ver `docs/orquestradores.md`.

Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Nenhum apontamento se confirmou no código; nada a corrigir.

### 2026-12-05 — #104: integrações HTTP, importar OpenAPI, Composio e teste de integração (F28B)

**Status geral:** 🟡 EM ANDAMENTO — 195 de 501 tarefas auditadas (tabela conferida contra o master em 2026-12-08)
- [x] API sem MCP vira ferramenta via OpenAPI sem código (pela API do gateway, e2e em `tests/integracoes_abertas.rs`; a aba do cockpit falta)
### 2026-12-02 — F28B: HTTP, OpenAPI, Composio e teste de integração (#104)

- 28.7, 28.9 e 28.10 ✅; 28.8 🟡 até a aba "Integrações" do cockpit.
- `[http]` novo no `bot.toml` (`hosts`, `segredos`); `Contexto` ganhou `segredos` e `http`; `Agente::com_segredos` e `com_politica_http`. O gateway passa o cofre do tenant (no local, também as variáveis da instalação).
- Desvios anotados nas linhas: `http.ler` + `http.requisitar` em vez de uma ferramenta só; testes de integração em rotas próprias.
- Falta: chamada a um Composio real (sem chave no ambiente).

Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Nenhum apontamento se confirmou no código; nada a corrigir.

### 2026-12-05 — #110: F35 P0: pedidos tipados ao humano, gasto aprovado e recibos de ferramenta

### 2026-12-02 — F35 P0: pedidos ao humano, gasto aprovado e recibos (35.3, 35.2, 35.1)

- As linhas 35.1 a 35.3 da tabela F35 entram pelo #94 (plano); quando ele estiver no master, ficam 🟡 com esta PR. Ordem feita: 35.3 → 35.2 → 35.1.
- **35.3** 🟡: `zylos-agente/src/pedidos.rs` com os 7 tipos (`perguntar`, `aprovar`, `segredo`, `login_mcp`, `tomar_controle`, `gasto`, `acesso_computador`); `Execucao::pedido` guardado com a execução. Ferramentas novas `humano.pedir_segredo`, `humano.pedir_login`, `humano.passar_controle`. Segredo vai direto para o cofre do tenant no gateway e nunca entra no histórico. `GET /api/v1/pedidos`; caixa de aprovações e Telegram usam o título do pedido; painel ao vivo do cockpit com cartão próprio para segredo, login, controle e gasto. Evidência: `tests/pedidos.rs` (6), teste de rota `segredo_pedido_vai_para_o_cofre_e_nao_para_a_execucao`, teste de caos `caos_durante_os_pedidos_ao_humano` (binário real, `kill -9` com a execução parada em cada um dos 4 pedidos por ferramenta; o mesmo cartão volta) e o cenário de aprovação do caos conferindo o pedido `aprovar` depois do `kill -9`; teste do cockpit `os_sete_tipos_de_pedido_viram_cartao`. Falta para ✅: conferir os cartões no cockpit aberto (print).
- **35.2** 🟡: `zylos-agente/src/gasto_aprovado.rs`; `Perfil::com_custo`/`custo_por_chamada_usd`. Sem saldo: 0 chamadas pagas e pedido `gasto`; aprovado X: para em X e pede de novo dizendo o que já obteve; a recusa vale também na retomada depois de queda; pedido de gasto vai para a caixa como `payment` e não sai por regra "sempre permitir". Evidência: `tests/gasto.rs` (5). Falta para ✅: uma ferramenta paga de verdade declarar custo (hoje nenhuma ferramenta nativa é paga).
- **35.1** 🟡: `zylos-agente/src/recibos.rs` (HMAC-SHA256, chave por execução derivada de `~/.zylos/recibos.chave`), recibo curto visível ao modelo, `verificacao_recibos` ao terminar, `GET /api/v1/execucoes/:id/recibos`. Evidência: `tests/recibos.rs`: 20 inventados (citação inventada, histórico forjado, resultado alterado, ferramenta que não rodou, recibo de outra execução) marcados 20/20; 20 reais marcados 0/20. Caos: a chave volta do disco e o recibo confere depois do `kill -9`. Falta para ✅: o juiz da 32.3 consumir o relatório (thread da F32).
- Rust: ok.

Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Nenhum apontamento se confirmou no código; nada a corrigir.

### 2026-12-05 — #116: SQLite 3.54 (13.11), livro de evidências no navegador (14.8) e painel de juízes (24.2a)

- [x] Aba Livro de Evidências mostra entradas após uma execução (jornada `livro` do teste de navegador, #116)
- [ ] Nenhum crate órfão (panel ligado no #116; hermes-adapter sai no #89; faltam 25.1k e 25.3); tempo de build limpo medido antes e depois: `cargo check --workspace --all-targets --exclude zylos-desktop-app` do zero, mesma máquina (4 vCPU), 181 s e 843 unidades antes → 178 s e 827 depois. O ganho de tempo é pequeno porque os crates arquivados eram leves e o grosso é dependência externa; saíram 22,4 mil linhas de Rust da compilação, do clippy e da revisão

Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Nenhum apontamento se confirmou no código; nada a corrigir.

### 2026-12-05 — #123: F34 lote P1 (34.10, 34.11, 34.12, 34.22, 34.24 e outros)

### 2026-12-03 — F34 lote P1-b: 34.5, 34.6, 34.7, 34.13 e 34.23 (#123)

- Rascunhos, ligações no gateway e revisão feitos na GhostCLI (workflow `delegar`); as respostas que voltam pelo log perdem linhas, então chaves e trechos foram refeitos aqui. A revisão achou e foi corrigido: "Figura 2" casava com "Figura 21", corte de bytes que estourava com corpo menor que o marcador, `expect` no caminho do segredo, sem limite de tamanho em `/ci/metricas` e `/ci/mencao`.
- Testes dos rascunhos que estavam errados foram acertados (frase de injeção maior que a janela, `rustc` novo com ":" no fim da posição).
- Os cinco ficam 🟡: o código e os testes estão no PR; falta o aceite com dados reais descrito em cada linha.

### 2026-12-02 — F34 lote P1-a: 34.10, 34.11, 34.12, 34.22 e 34.24 (#123)

- Rascunhos dos módulos novos (`espera.rs`, `conselho.rs`, `gatilhos.rs`, `snapshot.rs`, `afiar.rs`) feitos na GhostCLI pelo workflow `delegar`; ligação no gateway, no agente e no cockpit, revisão e testes feitos aqui. Os rascunhos vieram com erros (função duplicada, teste contraditório, chaves faltando nos testes, refs começando em e0), todos corrigidos.
- Os cinco ficam 🟡: o código e os testes estão no PR; falta o aceite com modelo real e as telas descritas em cada linha.
- 34.21 não entrou: o #85 (25.2) já leva o carregamento preguiçoso das ferramentas; o 34.21 vai por cima dele depois do merge.

Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Corrigido: `host_casa` aceitava o curinga `*.` sozinho (liberaria qualquer host com ponto); agora recusa curinga sem domínio válido, com teste.

### 2026-12-05 — #132: minerador de erros e avaliador hermético (33.5, 34.18)

### 2026-12-03 — F33 trilha A, lote 4b: minerador de erros e avaliador hermético

- 33.5 🟡: `zylos_evolucao::minerador`. Junta as execuções terminadas que falharam pela assinatura da 34.2; grupo com 2 ou mais execuções, de falha do harness (não do modelo), vira caso hermético com o contrato "isto não pode acontecer de novo" e só entra se falha no código de agora (fail-to-pass pelo `promover`). O hash da assinatura manda cerca de 1 em cada 5 grupos para o conjunto separado (`~/.zylos/evolucao/heldout`), o resto para `~/.zylos/evolucao/casos`; o mesmo grupo cai sempre do mesmo lado e não é regravado. O gateway mina uma vez por dia (últimas 500 execuções) e na hora por `POST /api/v1/evolucao/minerar`.
- 33.4/34.18 🟡: `ReplayHermetico` implementa o `Avaliador` do portão com o replay da 34.2 (sem chave, sem rede, sem gasto). Mede o harness de agora: é a guarda de zero regressão para mudanças de código da trilha D. Recusa candidato de skill ou contexto (as respostas gravadas do modelo não mudam com eles; esses precisam de avaliador com modelo). `GET /api/v1/evolucao/saude?k=` e `zylos evolucao rodar [--k]` mostram quantos casos conhecidos e separados passam e quais falhas ainda acontecem; `zylos evolucao minerar` mina na hora.
- Auditoria de impacto: `Laco::mudanca_de_auditoria` leva as decisões do portão para `wiki/skill-impact.md` (ação Wiki, nível 1).
- Plano: seção "F33 trilha D" no `docs/PLANO-100.md` (aprovada em 02/12, com os requisitos O1 a O7 do cortex #118).

Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Corrigido: o minerador grava o caso com `create_new` (duas minerações simultâneas não duplicam o caso) e registra em `ignorados` o grupo cujo exemplo não está nas execuções lidas.

### 2026-12-04 — F37.26 editar, refazer e conversa temporária (#152)
No chat do cockpit: botão "Editar" nas mensagens do usuário ("Salvar e refazer" corta a conversa dali em diante, na tela e na thread, e pede resposta nova), "Refazer" na última resposta do bot com versões navegáveis, e conversa temporária (nada salvo na thread, sem memória do tenant, sem ferramentas `memoria.*`, sem revisão de evolução). Gateway: `POST /api/v1/threads/:id/messages/cortar` (só mensagens de usuário e bot, com checagem de alteração), `executar` aceita `historico` (100 turnos, 40 000 caracteres por texto, 400 000 no total; 422 `historico-invalido`) e `temporaria`, guardada em `EscolhaModelo`. Rascunho pela GhostCLI (GLM-5.3) e revisão pela GhostCLI (DeepSeek V4.1). Corrigidos a partir da revisão: evolução aprendendo com conversa temporária, corte apagando mensagens de sistema, respostas antigas chegando depois de editar (contador de geração), seguir após falha no corte, índice fora da lista, editar durante resposta em andamento. Limites: versões só no navegador; "Refazer" não reenvia anexos. Falta para ✅: uso com modelos reais no PC do Victor.

### 2026-12-04 — Abertura do cockpit no teste de navegador (#152)
Depois do lote 2, a aba Chat passou de 1,5 s para 3,1 s até ficar interativa no teste "Cockpit no navegador" (limite 3 s, CPU 4x mais lenta e rede de 20 Mbit/s simuladas). Medido localmente com o mesmo perfil: o cockpit antes do lote, depois do lote e sem a rolagem nova abre igual (mediana de 1,66 a 1,71 s; 0,14 s sem a simulação), e o WASM cresceu só 1%. A causa era o gateway, que desde o N1 baixa o Python WASM (26 MB) e compila com o wasmtime assim que sobe; no teste, com a casa temporária e o gateway em debug, isso ocupava o processador bem na abertura. Correção: o preparo espera `ZYLOS_RUNTIMES_ATRASO_S` (padrão 60 s, `0` = na hora) e o teste de navegador sobe o gateway com `ZYLOS_RUNTIMES_DOWNLOAD=0`, porque não roda código. O limite de 3 s continua. Rascunho GLM-5.3 e revisão DeepSeek V4.1 pela GhostCLI; da revisão entrou o aviso no log quando a variável não é número.

### 2026-12-05 — Junção com o lote 4 (#157)

O master (lote 4, com #149) foi juntado no #152. Conflitos resolvidos em chat_panel.rs (handle_send do master com pergunta lateral, comandos e /modo passa a terminar no responder do 37.26, que manda a tarefa expandida e o modo; a pergunta lateral respeita a conversa temporária), execucoes_api.rs (EscolhaModelo com `rapido` e `temporaria`), threads_api.rs (exportar/importar e cortar), tipos.rs e base.css. Testes: cockpit 314, agente 155 e gateway 333 passando; clippy limpo (inclusive wasm32). Auditoria do PR inteiro já juntado pela GhostCLI (Fable 5.2): 10 apontamentos conferidos no código; nenhum exigiu mudança (papéis do histórico já filtrados no cockpit e validados no gateway, corte já checa o tenant, conversa temporária já fica fora da memória e da evolução, respostas antigas já descartadas pelo contador de geração). A revisão só da junção por outro modelo não rodou: GLM-5.3 e DeepSeek V4.1 deram 502 e o executor do PC ficou parado com a fila cheia.

### 2026-12-06 — pendências das revisões do 37.4 e do 37.18 (#176)

- Pendências das revisões: regra `negar` não é mais burlada com `./` ou `//` no meio do caminho; regra com texto depois do primeiro `)` é recusada; comando do servidor de linguagem aceita caminho com espaços entre aspas; ferramentas do LSP leem no máximo 4 MiB por arquivo e, ao listar referências, cada arquivo uma vez só; `/modo X` ou `/plano` sem tarefa no cockpit não inicia execução vazia. Escrita: Claude Sonnet 5.5 (GhostCLI) + coordenação; revisão por tarefa: Claude Opus 5.5 (GhostCLI), achado de corrida na leitura corrigido.

### 2026-12-05 — F29 Celular: PR #165 (substitui o #92)

O #92 ficou parado e em conflito com o master; o trabalho passou para o PR #165 (branch novo, porque força no branch antigo é recusada). O conteúdo é o mesmo do #92, mais:

- Conflito no caminho da pergunta do agente resolvido: a aprovação por alvo (29.C3) agora entra na escolha dos modos de permissão do 37.4 (`escolha(e, c, exige_pessoa)`).
- Lista de rotas do celular fechada debaixo de `/threads`: as rotas novas do master `importar`/`exportar` vazavam para a porta do celular; o teste de varredura do roteador pegou. Agora só `/threads`, `/threads/:id` e `/threads/:id/messages`.
- Linha de base da deriva (`docs/deriva/base.txt`) com os 25 caminhos planejados da F29 (o CI do Windows acusava).
- Revisão Opus 5.5 pela GhostCLI (7 conversas novas, uma por parte): 1 achado real — código de pareamento vencido contava como erro e ajudava a fechar o pareamento; corrigido no PR da F38 (38.2). Os outros achados foram conferidos e não procedem ou são decisão de projeto (trava global de 5 min depois de 10 erros).

Itens da F29: tabela "F29 — Celular" acima.

### 2026-12-05 — F38 celular (38.2, 38.3) e correções da auditoria da F38

Em cima do PR #165 (F29). Escrito com o método de subagentes (lista de tarefas pequenas, uma conversa nova por tarefa, revisão por outro modelo); onde a GhostCLI estava fora do ar (502 em todos os modelos), o código foi escrito na thread e a revisão Opus 5.5 fica para quando ela voltar.

| # | Tarefa | Status | Evidência |
|---|---|---|---|
| 38.2a | Teto de aparelhos por tenant; código vencido não conta como erro | 🟡 | `MAX_APARELHOS = 5` (`ZYLOS_CELULAR_MAX_APARELHOS`, 1..=50), 409 com mensagem clara, o código não é gasto quando o teto recusa; código vencido não soma no limite de 10 erros (achado da revisão Opus do #165). Testes: `teto_de_aparelhos_recusa_e_nao_gasta_o_codigo`, `outro_tenant_nao_conta_para_o_teto`, `codigo_vencido_nao_conta_como_erro` |
| 38.2b | Conexão aberta do celular cai em até 10 s ao revogar | 🟡 | `so_celular` reconfere o token a cada 5 s em respostas `text/event-stream` e encerra o stream se o aparelho não está mais ativo (auditoria registra). Testes com relógio parado: `stream_cai_em_ate_10s_depois_de_revogar`, `stream_segue_sem_revogar` |
| 38.3 | Celular só lê por padrão: papel por aparelho, padrão leitor | 🟡 | Migração `003_papel.sql` (aparelhos antigos também viram leitor); papel efetivo nunca passa de quem gerou o código; `POST /hermes/desktop/relay/devices/:id/papel` (admin, só leitor/aprovador/operador); a porta do celular barra mutações que o papel não permite (403 `papel`); `/celular/eu` mostra `papel` e `pode`. Testes: `papel_leitor_so_le_e_aprovador_so_decide` (9 mutações, 0 passam como leitor), `papel_do_aparelho_nunca_passa_de_quem_gerou_o_codigo`, `definir_papel_recusa_admin_e_outro_tenant`, e o ponta a ponta `aprovar_pelo_celular_grava_dono_e_aparelho` (leitor 403, dono sobe para aprovador, a lista anunciada muda, aprovação passa) |
| 38.4 | Visão remota com lista fechada de campos | 🟡 | `celular/visao.rs`: cada rota do celular tem a lista do que pode sair (`a`, `a.b`, `a[].b`); campo novo no estado interno não sai; rota sem lista dá `{}`; erro passa. `so_celular` aplica em toda resposta JSON 2xx (stream e erro passam). Listas com os campos que o cockpit mostra; fora: sistema, assinaturas, blocos cifrados, imagens em base64, limites/aprovação/escolha de modelo, worktree e instruções carregadas, tenant e dono. Rascunho GPTAstra (inventou nomes de campo; corrigido contra os tipos reais), testes rascunhados pelo Sonnet 5.5 e corrigidos: `cada_rota_tira_segredos_e_mantem_o_que_o_app_mostra` (15 rotas com `segredo_interno` em todos os níveis), `rota_desconhecida_e_metodo_errado_dao_vazio`, `erro_passa_igual`, `forma_inesperada_nao_vaza`. Revisão Fable 5.2: campos de forma conhecida passaram a descer até a folha (gasto, device, origem, plano, uso); `{"erro": null}` num 2xx não pula mais a lista; ficam inteiros, de propósito, só conteúdo para a pessoa ver (argumentos da chamada, detalhe do passo, motivos de aprovação) |
| Auditoria F38 | Achados reais da auditoria Fable 5.2 do que já está no master | ✅ | 43 achados triados, 2 reais: função aninhada em Python virava método (`python_funcao_aninhada_nao_e_metodo`) e comentário/mensagens do teste do resolvedor |

Revisão Fable 5.2 (GhostCLI) de 38.2b e 38.3: corrigidos o fim de stream sem aviso (agora manda `event: revogado` antes de fechar), Content-Type comparado sem caixa, e falha momentânea do banco não derruba mais o stream; teste novo trava a ordem dos papéis (`ordem_dos_papeis_do_mais_forte_ao_mais_fraco`). Não procedem: rotas `celular/eu`/`parear` já têm o método restrito pela lista de rotas; operador aprova por definição do `Identidade`.

`cargo test -p zylos-gateway --lib` 361 ok; `--test celular` 9 ok; clippy limpo; `cargo xtask deriva` sem deriva nova.

### 2026-12-06 — limite de documentos abertos no LSP e respostas aos pedidos do servidor (#178)

- Cliente LSP: no máximo 64 documentos abertos no servidor (os mais antigos recebem `didClose` e saem da memória; a versão nunca volta para trás ao reabrir, e publicações de documento fechado são ignoradas); pedidos do servidor recebem a resposta certa (`workspace/applyEdit` recusado, `window/showDocument` com `success: false`, método desconhecido com erro -32601 em vez de `null`). Testes: `limite_documentos_abertos` e 4 de `resposta_a_pedido`; `lsp_real` ok. Escrita: GPT-6 Astra (GhostCLI) + coordenação; revisão: Claude Opus 5.5 (GhostCLI), corrida ao fechar e versão voltando para trás corrigidas.

### 2026-12-06 — tamanho do módulo principal do cockpit (#152)

Depois da junção, o módulo principal do cockpit ficou com 1 051 056 bytes em gzip, 2,4 KB acima da meta de 1 MB do "WASM Size Check" (no master, 1 039 101). As abas Avaliações e Rastreios passaram para o módulo "extras", que carrega sob demanda, como as outras abas secundárias. Medido localmente com `trunk build --release`: principal 1 023 426 bytes em gzip, extras 751 667.

### 2026-12-05 — fila de PRs (37.1), lote 3 (#167)

**05/12 — auditoria da aprovação (Fable 5.2 via GhostCLI)**
- Corrigido: botão do Telegram com o commit inteiro; botão espera a trava no máximo 10 s; erros que podem levar o token mascarados; temporário do estado com nome único.
- Conferido e descartado: canal do botão (filtro de chats roda antes), regra sem caminhos (já recusa), transferência de sim, máscara de chave sem fim, base com maiúsculas.
- Segunda auditoria (Fable 5.2, só o diff): nenhum bug real; acrescentados testes de borda do botão (41 caracteres, letra fora do hex).

**05/12 — lote 3 do 37.1 (rascunho GPTAstra, revisão Opus 5.5, via GhostCLI)**
- Tarefa 1: o teste do lote roda com uma pasta pessoal isolada (`.zylos-fila-casa`); `CARGO_HOME` e `RUSTUP_HOME` resolvidos antes da troca.
- Tarefa 2: `trechos_conflito` lê os blocos em conflito com `git merge-tree --write-tree`, sem tocar na worktree (até 8 arquivos, 12000 caracteres, segredos mascarados).
- Tarefa 3: `revisor.rs`, revisor de conflito de outro modelo por API compatível com OpenAI; só explica, chave mascarada, texto termina dizendo que a decisão é humana.
- Tarefa 4: revisor ligado à rodada nos dois comentários de conflito, dentro do teto do dia, uma vez por commit e nunca ao simular; configuração opcional na CLI e no gateway.
- Revisão (Opus 5.5): aplicados aviso de `git show` que falha, corpo de erro ilegível, constante única do `SemRevisor`, testes mais apertados; descartados alguns falsos positivos (`env_clear` já existente, fusão de blocos).

### 2026-12-05 — revisões e correções do #156 (F36)

Depois da revisão (Opus 5.5) e auditoria (Fable 5.2) pela GhostCLI, 2026-12-05: nome de skill do `alvo.json` e id de laço validados na borda (`[A-Za-z0-9_-]`); pânico dentro das rodadas fecha o `OrcamentoLaco` antes de propagar (teste `panico_no_proponente_libera_a_reserva`, que falha sem a correção); skill melhorada que não consegue ser gravada fica em `estado/laco-pendente/<skill>.md` e é regravada na próxima volta ociosa sem chamar modelo. Tarefas pequenas escritas pelo GPTAstra e revisadas pelo Opus 5.5 (subagent-driven).

### 2026-12-05 — F39.109 lote 5 e correções da revisão (#161)

- ✅ Plugin `qwen-mm-core` (media_info a partir do JSON do ffprobe, SRT/VTT, parse_pages): portão 100% (28 casos + 200 de fuzz). Plugin `qwen-mm-nifti` (helpers de fatias, volumes e intensidade): portão 100% (63 casos + 200 de fuzz). Rascunho claude-sonnet-5-5 (DeepSeek deu 502), revisão claude-opus-5-5 e auditoria claude-fable-5-2. Corrigidos depois da revisão: escape do JSON bruto igual ao `json.dumps(ensure_ascii=False)` (\b, \f, sem escapar 0x7f-0x9f), `"rotation" in sd` com sd texto/lista como no Python, intervalo de volumes percorrido sem montar a lista (um "1-999999999999" esgotava a memória). Não adotados: tags numéricas (o Python também dá AttributeError), trocar o JSON manual por serde (mudaria floats e escapes), Regex recompilado (desempenho).
- ⚪ O adendo do #141 erra ao dizer que o nifti lê .nii em Python puro: ele usa nibabel e numpy. Só os helpers foram portados; ler .nii exige um leitor NIfTI em Rust (próximo passo da F39.109).
- ✅ Lote 5, plugin `qwen-mm-edu` (10 checks de texto do edu-agent: asset_mirror, no_glass, animation_on_timeline, chromosome_example, katex_cjk, scene_coverage, caption_overflow, composition_format, svg_filter_bbox, circuit_inventory): portão 100% (56 casos + 800 de fuzz). Entrada `{"funcao": "check_x", "arquivos": {caminho: texto}}`, saída `{saida, codigo}` com o stdout e o código de saída do script. Rascunho claude-sonnet-5-5 (um pedido por módulo, mensagens chinesas enviadas como \uXXXX para o modelo não traduzir), revisão claude-opus-5-5, auditoria claude-fable-5.2. Corrigidos depois da revisão: `katex.render` nunca era detectado (o extrator exigia `=`) e o `\s` do Python inclui espaços Unicode; linha do aviso do no_glass vem do início de `background`; r/g/b enormes não truncam; janela de 120 caracteres (não bytes) no chromosome_example. Não adotados: contar `\n` por bytes (dá o mesmo que por caractere), `"position" in body` sensível a maiúsculas e `set(srcs)` sem resolver caminhos (o Python faz igual), mensagens de stderr fora de `saida` (o adaptador só captura stdout), Regex recompilado (desempenho). A auditoria (claude-fable-5.2) concordou com as rejeições; seus 4 apontamentos sobre as correções também foram conferidos e não adotados: a janela já tem 120 caracteres de cada lado (o `nth(120)` exclui o 121º), os prefixos `data-tex` e `katex.render` não se sobrepõem a si mesmos, o iterador é preguiçoso (só lê os espaços) e o `int` do Python não estoura, então tratar o estouro de i128 como valor enorme é o mesmo resultado.
- ⚪ Faltam do edu-agent: 5 checks de texto (splint_orientation, smooth_curve, svg_arrow, svg_label_on_figure, geometry_verification), 15 que usam lookaround (pedem regex com lookaround ou código à mão) e 5 que renderizam no Chromium (fora do escopo).

### 2026-12-05 — revisão e auditoria da 37.2 (#154)

- 2026-12-05 — F37.2 (revisão e auditoria na GhostCLI, método subagent-driven): revisão do código do #140 pelo GPTAstra e auditoria pelo Fable 5.2. Quatro tarefas pequenas, cada uma com rascunho do GPTAstra e revisão do Sonnet 5.5 (todas aprovadas): cerca `<instru…>` com acento e maiúsculas, limite de 256 caminhos por chamada, padrões de regra com `\`, teto de 128 padrões por regra depois de expandir `{a,b}`. Achados descartados após conferir o código: TOCTOU (exige processo concorrente), raiz não canônica (já é), corte de UTF-8 (já correto), filtro de injeção (decisão de projeto).

### 2026-12-06 — primeira rodada das ablações e telas (#159)

- F40.11: primeira rodada real do `15_ablacoes` no PC (GhostCLI `gpt-6-astra`, 160 execuções): 100% de acerto em todos os braços, nenhuma diferença medida; o conjunto de tarefas não exercita memória, arquivos nem ações sensíveis, e a diferença de tokens (completo ~2.800 contra ~1.500 na maioria dos braços) ainda não tem explicação. Números em `docs/benchmarks`, seção 6. `z-ai/glm-5.3[1m]` deu 502 e fica para outra rodada. Continua 🟡.
- Cockpit: o painel de execuções mostra skills que pioraram (F40.9), reuso de memória com e sem catálogo (F40.10) e brechas relatadas/ações barradas (F40.12). Rascunho GPTAstra em blocos de edição, revisão Opus.
- F40.11, segunda rodada (exemplo `16_ablacoes_dificeis`: memória entre execuções, arquivos reais e ações sensíveis com armadilhas; `Medida.voltas` novo). Rodaram `gpt-6-astra` e `claude-sonnet-5-5` via GhostCLI, 384 medidas e 0 erros de provedor: 100% em todos os braços, exceto 2 erros do astra sem limites do ambiente, que eram uma resposta pronta do provedor (7 tokens), não efeito do componente. As voltas são iguais entre braços, então a diferença de tokens é do texto dos componentes. Revisão Opus 5.5 sem bugs que mudem a nota. Números em `docs/benchmarks`, seção 6. Continua 🟡: falta um conjunto que não bata no teto.

### 2026-12-05 — F39 grupo E (infra, daemon, testes, multimídia, clone de site): 17 itens

Método: lista de tarefas pequenas; cada tarefa numa conversa nova da GhostCLI (rascunho do claude-sonnet-5-5; o gpt-6-astra estourou o tempo, HTTP 524, nos arquivos grandes); depois, revisão de outro modelo (claude-opus-5-5) numa conversa nova; as correções da revisão foram aplicadas só quando o código confirmou o problema.

- ✅ 39.28 — crate `zylos-modelo-falso`: servidor OpenAI/vLLM falso com tempos de prefill/decode, 503 enquanto carrega, SSE com `timings` e API de sono (`/sleep`, `/wake_up`, `/is_sleeping`). 5 testes.
- ✅ 39.29/39.30 — `zylos_pensar::ciclo_local`: estado, dormir (confirma memória liberada) e acordar provedor local vLLM/Ollama. 6 testes contra o modelo falso.
- ✅ 39.9/39.10 — `zylos_prs::revisao`: revisão em dois papéis (autor e auditor de modelos diferentes), teto diário com aviso de revisão pulada, registro por SHA. 7 testes. Ligado no ciclo de PRs (bloqueio impede o merge; sem revisor, nada muda), com teste de integração em `prova_pronto.rs`.
- ✅ 39.91 — `zylos_agente::legendas`: legenda imagens para modelos sem visão, com cache por sha256 e limite por chamada. 6 testes. Ligado: `[modelos] legendas = "provedor/modelo"` descreve as imagens para o principal e as reservas sem visão (sem a chave, as imagens saem como antes).
- ✅ 39.53 — `zylos-daemon` `processo.rs`: só encerra um PID se a identidade do executável confirmar que é do zylos (Linux `/proc`, macOS `proc_pidpath`, Windows `QueryFullProcessImageNameW`). 4 testes; compila para Windows.
- ✅ 39.54 — `zylos-cli` `autoinicio.rs`: sobe o daemon quando nenhum gateway local responde e mostra o trecho do erro do log de partida. 5 testes.
- ✅ 39.69 — `zylos_ganchos::diagnostico`: diz por que um gancho não dispara (fonte não aprovada, evento ou ferramenta diferentes, comando de outro sistema, programa ausente). 18 testes.
- ✅ 39.104 — `zylos_agente::leitor_offline`: lê o banco de execuções só para leitura (`query_only`, recusa versão desconhecida) e aponta inconsistências. 11 testes, inclusive com outra conexão em WAL aberta.
- ✅ 39.39 — `zylos_agente::origem_escolha`: de qual camada veio o modelo escolhido (pedido, conversa, canal, projeto, bot, provedor) e quem pode trocar. 9 testes.
- ✅ 39.93/39.96 — `video.info` e `video.quadros` (ffprobe/ffmpeg), registradas no registro padrão. 7 testes com vídeo gerado pelo ffmpeg.
- ✅ 39.98/39.99/39.101 — `zylos_rastreador::clonar`: clona um site próprio ou com permissão declarada, troca logos e fontes licenciadas por marcadores, reescreve CSS e HTML para os arquivos locais e grava `clone.json`. 7 testes. Revisado pelo Opus: 3 de 5 pontos confirmados (srcset reescrito para os arquivos locais, escape no SVG marcador e no img gerado); os outros 2 não se confirmaram no código.
- ✅ 39.102 — crate `zylos-visual-qa`: compara original e clone por faixas de pixels e por estilos computados, ordenado por impacto. 10 testes.
- ✅ 39.80 — `apps/zylos-cli/tests/telas.rs`: telas de referência (texto e SVG) de 12 comandos, normalizadas (tempdir, versões, portas, datas); regravar com `ZYLOS_GRAVAR_TELAS=1`.
- ✅ 39.81 — e2e do desktop e navegador sem espera fixa: espera o pedido lento chegar ao provedor falso, a janela sumir e a página recarregar de verdade.
- ✅ Ligações na CLI: autoinício do gateway, `zylos-cli execucao listar|descrever`, `zylos-cli ganchos diagnostico`, seção de vídeo no `doutor`.
- 🟡 Pendentes: `ciclo_local` no gateway (dormir/acordar o provedor local).

### 2026-12-06 — F39 grupo E: dormir e acordar o modelo local pelo gateway

- ✅ 39.29/39.30 (ligação) — `GET /api/v1/modelos/local/:provedor` e `POST .../dormir` e `.../acordar`, só para quem administra a instalação e só para servidores locais (sem chave); motor vLLM/Ollama deduzido do nome ou da porta, ou informado no corpo. 2 testes, um deles contra o `zylos-modelo-falso`.
- Método: rascunho do claude-sonnet-5-5 via GhostCLI e revisão do claude-opus-5-5 (2 de 3 pontos confirmados e aplicados: corpo opcional nas rotas POST).
- Depende do #174.

### 2026-12-06 — F41 parte 1 (P0): mods do zylos — pacote, caixa de areia, ganchos wasm, modo seguro

- ✅ 41.1 Pacote `mod.toml` com permissões e assinatura: crate `zylos-mods` (`pacote.rs`, `aprovacao.rs`); assinatura Ed25519 (`zylos-assinatura`) + aprovação do dono pelo hash das permissões. Evidência: `cargo test -p zylos-mods` (pacote: 44 testes, aprovação incluída).
- ✅ 41.2 Caixa de areia wasm (`caixa.rs`, mundo `zylos:mods/zylos-mod`, sem WASI): rede só HTTPS para hosts liberados, leitura só em pastas liberadas (links simbólicos conferidos), estado com tetos, combustível e memória limitados, uma Store por chamada. Evidência: `tests/caixa.rs` (16 testes: laço infinito, memória sem fim, pânico, host fora da lista, `http://`, `../`).
- ✅ 41.3 Ganchos `wasm` + eventos `enviar_mensagem` e `inicio_turno` (`zylos-ganchos`, laço do `zylos-agente`, gateway junta os ganchos dos mods com cache). Evidência: `cargo test -p zylos-ganchos` (23), `cargo test -p zylos-agente --test ganchos` (14).
- ✅ 41.4 Modo seguro, recarregar e validar (`gerente.rs`, `zylos-cli mods`). Evidência: `tests/gerente.rs` (9 testes) e 4 testes da CLI.
- 🟡 Falta ver um mod real rodando numa execução do gateway com modelo de verdade (só há testes com o mod de exemplo `guarda`).

### 2026-12-06 — F33.17: skills de documentos do Hermes como 1º lote real do assimilador

- ✅ **Gravações** de `docx_read.py`, `pptx_read.py` e `xlsx_read.py` (Hermes Agent, MIT, commit `5578674c`) com python-docx 1.2.0, python-pptx 1.0 e openpyxl 3.1.5: docx 16 casos + 24 de fuzz, pptx 15 + 24, xlsx 14 + 24. Cada fixture tem `ORIGEM.md` (crédito e licença), gerador de documentos e adaptador JSON. Os documentos incluem casos difíceis: células mescladas (gridSpan e vMerge), tabela aninhada, cabeçalhos em duas seções, `w:ins` e campo no .docx; `a:br`, parágrafo vazio, grupos aninhados, célula mesclada e notas vazias no .pptx.
- ✅ **Portes em Rust/WASM**: plugins `hermes-docx-read`, `hermes-pptx-read` e `hermes-xlsx-read` (este reaproveita o leitor do `hermes-xlsx-csv`). Os três passam 100% no portão (`tests/hermes_lote2.rs`: casos gravados + fuzz, comparando tipo e mensagem de erro) e a deriva confere que as gravações ainda batem com os originais. O que ainda não foi portado devolve erro explícito `NaoSuportadoError` (imagens e gráficos no .pptx; tabelas e gráficos no .xlsx), nunca resultado errado em silêncio.
- ✅ **Método** (subagent-driven): cada tarefa numa conversa nova do GhostCLI; gravações e portes escritos por modelos via GhostCLI; revisão independente por outro modelo (diferente do escritor) depois de cada tarefa (2 rodadas em docx e pptx, 2 no xlsx). Achados conferidos no código antes de aplicar: os errados foram descartados com motivo (ex.: parágrafos vazios de célula, `json.dumps` e modos fora do contrato).
- 🟡 **Pendente**: portar imagens/gráficos do pptx e tabelas/gráficos do xlsx; ligar os plugins ao catálogo de skills do zylos.
- Evidência: `cargo test -p zylos-assimilator --features wasm --test hermes_lote2 --test hermes_lote1` (8 testes ok); testes nativos de cada plugin contra a gravação; `cargo xtask plugins --conferir`; `cargo xtask deriva` sem deriva nova.

### 2026-12-05 — #125: layout novo do cockpit no estilo de app de conversa (23.10)

Linhas do TRACKRECORD que este PR muda (movidas para cá pela regra da fila; aplicar ao juntar):

| 23.10 | Layout novo (estilo app de conversa) | ✅ | #125 | Pedido do Victor em 02/12, aprovado pelo cartão depois do protótipo e da tabela `onde-fica-cada-tela.md`. Lateral de altura total: Nova conversa, Buscar (Ctrl+K), 5 atalhos (Chat, Caixa de entrada, Projetos, Agentes, Evolução), Conversas por agente, as 7 áreas que abrem as subtelas ali mesmo (todas as 44 telas visíveis, as 6 experimentais com "beta"; o "Modo avançado" deixou de esconder telas), Spaces e Preferências/tema no rodapé; número de aprovações pendentes na Caixa de entrada e em Aprovações. Chat com coluna central, resposta do agente em markdown (`pulldown-cmark`, HTML cru vira texto, links só http/https/mailto) e caixa grande; sem conversa, saudação e caixa no meio. Projetos, Evolução e Preferências com cabeçalho de página e listas; cabeçalho reduzido a status e login; versão em Preferências → Sobre. Paleta quente (matiz 75) só em `design-tokens.css`; estilos novos em `casca.css`, `chat.css` e `paineis.css`. Ideias do Hermes Agent (pesquisa no código com o espectro): comandos com barra no chat saídos de um registro só (`comandos.rs`: `/projetos`, `/aprovacoes`, `/nova`…) e painel de atalhos (Ctrl+/). Celular: o botão "Menu" da barra de baixo abre a mesma lateral por cima da tela | 277 testes do cockpit (novos: `markdown_vira_html_sem_html_cru`, 4 de `comandos`, `ctrl_barra_abre_os_atalhos`, `por_chave_volta_a_mesma_aba`). Navegador com gateway real e provedor falso (Playwright, 1440×900 e 390×844, claro e escuro): `/proj` + Enter abriu Projetos, Ctrl+/ abriu e Esc fechou o painel, Sobre mostrou `v1.0.0`, as 44 telas no DOM, o Menu do celular abriu a lateral e fechou ao escolher Projetos. O teste de navegador (23.4) passa a abrir todas as áreas antes de percorrer as abas. Rust: ok |

### 2026-12-02 — 23.10: layout novo do cockpit (#125)

- Victor pediu um visual mais próximo de um app de conversa e perguntou se alguma função tinha sumido. A tabela das 44 telas (`/mnt/project-files/redesenho-cockpit/onde-fica-cada-tela.md`) mostrou que nenhuma sumiu; a lateral passou a mostrar as 7 áreas abertas no lugar. Aprovado pelo cartão às 21:25Z.
- Do Hermes Agent vieram os comandos com barra e o painel de atalhos; juntar telas irmãs em abas e os estados padrão de carregando/vazio/erro ficam como próximos passos.

### 2026-12-03 — 19.E1: versão de teste assinada publicada (v1.1.0-beta.3)

- Victor publicou a `v1.1.0-beta.3` depois do #101. O workflow Release terminou verde e o release tem os instaladores `x64-setup.exe`, `arm64-setup.exe` e o AppImage, cada um com o seu `.sig`, e o `latest.json` com `windows-x86_64`, `windows-aarch64` e `linux-x86_64`.
- As três assinaturas foram conferidas com a chave pública do `tauri.conf.json` (`minisign-verify`, o mesmo que o atualizador usa): todas válidas. A do `latest.json` é a mesma do `.sig` de cada arquivo.
- O "Deploy Production" que roda em toda tag falha no "Pre-Deploy Validation" desde a v1.0.0; não tem relação com o app desktop.


Revisão separada (2026-12-05): o código foi escrito por modelos Anthropic; revisado por claude-fable-5.2 (claude-opus-5-5 onde o Fable não respondeu) via GhostCLI, uma conversa nova por parte do diff. Cada apontamento foi conferido no código: os falsos (o código já tratava o caso, nomes em hash, linhas que não existem, erros de compilação que o build não mostra) foram descartados. Nenhum apontamento se confirmou no código; nada a corrigir.

### 2026-12-06 — #125: código principal do cockpit de volta abaixo de 1 MB

- Com o layout novo e o master juntado, o código principal ficou com 1,07 MB comprimido, acima da meta de 1 MB (o teste "WASM Size Check" falhou). Habilidades, Evolução, Avaliações, Rastreios, Tokens e Documentos passaram para o módulo `extras`, que só carrega quando a tela é aberta, como as outras telas secundárias. Medido aqui: principal 1.028.760 bytes em gzip (antes 1.123.437) e `extras` 827.216. As 6 telas abriram no navegador pela lateral, sem erro na página. 314 testes do cockpit ok; clippy do wasm limpo.

### 2026-12-06 — #125: master do lote 6 juntado

- Conflitos resolvidos com o F37.26 (editar mensagem, refazer com versões, conversa temporária), o F39.76 (abas sem rota no gateway somem) e os ícones. No layout novo: "Editar" ao lado da mensagem da pessoa (o campo de edição não usa a classe do campo principal, de que os testes dependem), "Refazer" e as setas de versão na resposta do agente, botão "Temporária" no topo da conversa e aviso no começo dela; as áreas da lateral e a contagem de cada uma escondem as abas que o gateway não tem. Prévia do app e perguntas dos servidores MCP entram na coluna da conversa. As telas já movidas para o módulo `extras` pelo master (Fluxos, Tokens, Documentos, Avaliações, Rastreios) não ficaram duplicadas.
- Conferido: 337 testes do cockpit, clippy do wasm limpo, ícones em dia (`xtask icones --conferir`), módulo principal com 1.041.287 bytes em gzip (limite 1.048.576). No navegador, com o gateway compilado deste branch e um provedor falso: editar refez a conversa, refazer criou a versão 2/2, e a conversa temporária ligou, mostrou o aviso e desligou.

### 2026-12-06 — F39.109 lote 5b: mais 5 checks de texto do edu-agent em Rust

- ✅ Plugin `qwen-mm-edu2` (splint_orientation, smooth_curve, svg_arrow, svg_label_on_figure, geometry_verification): portão 100% (92 casos + 800 de fuzz), selftest e deriva. Evidência: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_edu2`. Reaproveita o `dist.rs` do `qwen-mm-edu` (#161).
- ✅ Entradas: 66 geradas via GhostCLI (claude-sonnet-5-5), que não exercitavam os ramos de FAIL de splint_orientation e smooth_curve; 26 escritas à mão depois de ler a lógica de cada check.
- ✅ Rascunho claude-sonnet-5-5 por módulo; correções só em blocos de edição (lista JSON busca/novo, porque o log do delegar perde as linhas `<<<<<<<`). Três emulações manuais de regex falharam (bloco GEOMETRY VERIFICATION, segmentos |AB|, rótulos) e foram trocadas pelo crate regex, que segue a prioridade do backtracking do Python.
- ✅ Revisão claude-opus-5-5: corrigidos a janela de 300/200 caracteres em volta da chama (fatiar em bytes podia até dar pânico), o `html.unescape` (entidades numéricas longas, nomes até 32 caracteres, prefixos sem `;`) e POINTS/ASSERT pelas regexes do Python (o `\s` inicial atravessa linhas em branco; `float()` inválido vira ValueError como no original). 5 casos visíveis novos cobrem essas entradas.
- ⚪ Não adotados (conferidos no código): fração de monotonia (o Python também divide só pelos passos não nulos), `</TEXT>` maiúsculo (o RE_TAGS remove igual), `\x{2081}` (sintaxe válida no crate regex), Regex recompilado e licença integral em cada arquivo (estilo; LICENSE e NOTICE acompanham o plugin). Auditoria claude-fable-5.2 concordou e seus 4 apontamentos também não se confirmaram: o `html.unescape` só troca prefixos que são entidades (o resto fica), o Python lê só a primeira linha POINTS (`search`), índices do crate regex sempre caem em limite de caractere e o `float()` do original não é capturado.

### 2026-12-06 — F41: mods do zylos aprovados (15 itens)

- 🟡 41.1 a 41.15 aprovados pelo Victor em 2026-12-06; seção F41 em `docs/PLANO-100.md` e análise em `docs/reverse-engineering/mods-claude-2026-12-06.md`. Rascunho GPTAstra, revisão Opus 5.5 (GhostCLI), conferência dos componentes citados no código. Nenhum item implementado ainda.

### 2026-12-06 — #187: 19.B7 no Windows arm64 depois do lote 7

- O E2E do app instalado soltava o arquivo no centro do campo do chat. Na tela pequena do runner arm64 esse ponto (656, 664) fica no canto onde o Windows mostra as notificações (as do 19.B4, que roda antes), e uma notificação por cima recusou o arrasto duas vezes no lote 7. Agora o teste confere com `WindowFromPoint` que o ponto é da janela do app e, se não for, solta em outro ponto da conversa (que aceita arquivo na janela toda desde o #125), dizendo no log o que estava por cima. Só o teste mudou.

### 2026-12-07 — F41 parte 2 (P1): mods do zylos — comandos, ferramentas, status, escopos e recursos nativos desligáveis

- ✅ 41.7 Comandos com barra sem modelo: `[[comando]]` no `mod.toml` (só os das permissões), `Gerente::comandos`/`rodar_comando` (aceita `/x` e `/mod:x`; nome repetido em dois mods pede o prefixo), `GET /api/v1/mods/comandos`, `POST /api/v1/mods/comandos/rodar`, `zylos-cli mods comandos|comando`. Evidência: `tests/acoes.rs` (`roda_comando_com_e_sem_prefixo`) e teste manual da CLI com o mod `guarda` (`/oi mundo` → `oi, mundo`).
- ✅ 41.8 Ferramentas dos mods: `[[ferramenta]]` com descrição e JSON Schema (toda ferramenta das permissões precisa estar descrita), ponte `FerramentaDoMod` no gateway; entram no registro do bot respeitando a lista de ferramentas do bot e a pasta só de leitura; nome igual ao de uma nativa é pulado (a nativa vence). Evidência: `tests/acoes.rs` (`lista_e_roda_ferramenta`), testes de `pacote.rs`.
- ✅ 41.9 Escopos usuário e projeto: já vinham da parte 1 (`<casa>/mods` e `<projeto>/.zylos/mods`, o do projeto vence).
- ✅ 41.10 Recursos nativos como mods: `<casa>/mods-desligados.txt` (mods ali não carregam; `nativo:<x>` desliga memoria, busca-web, modo-codigo, lsp ou ganchos), `zylos-cli mods ligar|desligar|nativos`, `POST /api/v1/mods/ligar|desligar`. Evidência: `tests/acoes.rs` (`desligar_e_ligar`, `nativos_desligaveis`) e testes da CLI.
- ✅ 41.6 Linha de status (parte do servidor): evento `status` para mods com tela `status`, `GET /api/v1/mods/status`, `zylos-cli mods status`. Evidência: `tests/acoes.rs` (`status_do_mod`).
- 🟡 Telas do cockpit (paleta de comandos, barra de status, avisos) ficam para a parte 3 junto com 41.5.
- Método: rascunhos por GPTAstra via GhostCLI (uma conversa por tarefa, blocos de edição), revisão por Opus 5.5.

### 2026-12-07 — F39.109 lote 6: 15 checks de texto do edu-agent com lookaround em Rust

- ✅ Plugin `qwen-mm-edu3` (caption_position, caption_safe_zone, caption_size, cjk_font, composition_root_id, frac_unrendered, katex_escaping, no_hidden_content, root_compositions, scene_layout, scene_overflow, svg_height_bound, svg_label_overlap, svg_node_graph, svg_transform_anim): portão 100% (279 casos + 800 de fuzz, 0 instáveis), selftest e deriva. Evidência: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_edu3`. Usa `fancy-regex` 0.13 só nos padrões com lookaround/backreference; os demais seguem no crate `regex`. Reaproveita o `dist.rs` do `qwen-mm-edu` (#161) e o `comum/py.rs`.
- ✅ Entradas: geradas via GhostCLI e completadas por uma rodada de cobertura (coverage.py lista as linhas do Python não exercitadas; a GhostCLI propõe entradas que chegam nelas). O adaptador troca o caminho do intérprete e da pasta de scripts por `python3 scripts` (o frac_unrendered os imprime e a gravação ficava instável).
- ✅ Rascunhos: claude-sonnet-5-5 (módulos a-f); DeepSeek-V4.1-Flash (svg_transform_anim e svg_node_graph, este em duas partes porque o pedido inteiro estourava o tempo do delegar). Correções em blocos de edição JSON.
- ✅ Revisão z-ai/glm-5.3 de todos os módulos; auditoria DeepSeek (a-f), gpt-6-astra (g) e claude-sonnet-5-5 (h); MiMo e Fable estouraram o tempo do delegar nos pedidos de auditoria. Achados reais corrigidos: `\s` e `split()` do Python contam `\x1c-\x1f` como espaço; `..` em data-composition-src que sobe além do dist não volta para dentro (Path.resolve); ordem de SCALE_ROT_PROPS; float() do Python em todo número lido por regex (aceita dígitos Unicode); html.unescape completo (tabela HTML5 do CPython, 5000 strings conferidas); fatias por caractere no svg_label_overlap (sem pânico com CJK); seletores ativos com duplicatas; x="" vale 0; cores `rgb()` nunca casam no original (`re.fullmatch` exige o fim logo após o 3º número) e o preenchimento padrão é None apesar do comentário. 8 casos visíveis novos (279 + 800) cobrem esses caminhos. Os padrões do fancy-regex usam limite de backtracking alto (o `re` do Python não tem limite; o padrão de 1 milhão de passos daria erro em entrada longa).
- ⚪ Não adotados (conferidos no código): `python3 scripts/...` fixo na saída do frac_unrendered (é a normalização proposital do adaptador), número de linha por offset em bytes (o `linha_de` conta `\n` em bytes, equivalente), `index.html` fora da lista de arquivos (o `composicoes()` inclui), argv extra (o adaptador não passa), entradas não UTF-8 (chegam como JSON), int() de viewBox maior que 9e18 (satura no Rust; irreal). Pendente: os 5 checks de renderização do edu-agent precisam de navegador (fora deste lote).

### 2026-12-03 — F33 trilha D, PR 1: selo do separado (O6) e revisão à parte de teste editado (O2)

- D.2 (O6) 🟡: `zylos_evolucao::trilha_d`. O minerador refaz o selo (`~/.zylos/evolucao/heldout.selo`, sha256 dos nomes e conteúdos) sempre que grava no separado; `ReplayHermetico::carregar`, `saude` e o próprio minerador conferem o selo antes e recusam se o separado mudou por fora (ou tem casos sem selo).
- D.1 (O2) 🟡: `revisao_exigida` lê o diff (`git diff --name-status`): teste que já existia modificado, apagado ou renomeado (pasta `tests/`, `testes.rs`, `*_test.rs`, `regressao/casos/`, casos da evolução) exige revisão à parte, nunca em lote; teste novo não. Acrescentar um teste num arquivo de testes que já existe também conta (de propósito: o arquivo mudou). `zylos evolucao revisao [--base origin/master]` mostra o veredito e sai com código 2 quando a revisão é à parte. Rodado neste repositório contra o master com o lote 4b: acusou os 2 arquivos de teste existentes que ele estendeu.
- Falta para ✅: ligar o O2 ao fluxo de PR da trilha D (PR 2, caçador noturno).

### 2026-12-07 — revisão por outro modelo (gpt-6-astra, via GhostCLI) e correções

- Pediu mudanças; aplicadas: (1) apagar o selo depois de já ter selado (e esvaziar o separado) agora é recusado: `selar` grava a marca `estado/heldout.selado`; (2) sai o truque do "hash da pasta que não existe" (frágil no Windows); (3) erro ao selar depois de gravar o separado diz o que aconteceu; (5) teste dentro do próprio arquivo de código (`#[cfg(test)]`) alterado ou apagado também exige revisão à parte (`mexe_no_modulo_de_teste`, `revisao_com_embutidos`; o CLI lê `git diff -U0` e a versão da base); (6) o CLI esvazia a saída antes de sair com código 2.
- Não aplicadas, com motivo: (4) o selo cobre só `*.json` da raiz porque o replay (`carregar_casos`) também só lê esses; (7) renomear código para dentro de `tests/` cria um teste novo, o que a O2 permite; (8) `git fetch` automático no CLI fica de fora (funciona sem rede; no CI a base já vem atualizada).

### 2026-12-07 — Teste instável do daemon (processo simulado)

- ✅ `identifica_e_encerra_processo_zylos_simulado` estável: repete o spawn só em ETXTBSY; `identificar_linux` trata o `/proc/<pid>/exe` ilegível, com o processo ainda lá, como alheio (nunca recebe sinal), e não como ausente. 50 rodadas paralelas sem falha. Rascunho claude-sonnet-5-5, revisão claude-opus-5-5 via GhostCLI.

### 2026-12-07 — serde_json 1.0.157 (alertas RUSTSEC-2026-0649 e 0650)

- ✅ `cargo update -p serde_json` (1.0.154 → 1.0.157) no lote 10: o `cargo deny` voltava a reprovar em todo PR pelos dois alertas novos. Só o Cargo.lock muda.

### 2026-12-07 — F39.109 lote 7: leitor de NIfTI em Rust (plugin nifti do Qwen-MM-Plugins)

- ✅ Plugin `qwen-mm-nifti` ganha as funções `metadados` (load_image + header_metadata) e `render` (fatias em tons de cinza, intensidade, textos), sem Python: lê NIfTI-1 e NIfTI-2, `.nii` e `.nii.gz` (miniz_oxide), nas duas ordens de bytes, com os 12 tipos de voxel inteiros, float e complexos; matriz afim sform/qform/base; `io_orientation`, `aff2axcodes`, `inv_ornt_aff` e obliquidade do nibabel; escala slope/intercept; estatística exata ou por grade de amostragem; percentil linear do numpy; planos orientados e `np.rot90`; `np.array2string` da matriz no texto. Portão 100% (106 casos + 300 de fuzz, 0 instáveis), selftest e deriva. Evidência: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_nifti_leitor`; o lote 3 (`--test qwen_mm_nifti`) segue 100%.
- ✅ Conferências extras fora do portão: orientação contra 3000 matrizes do nibabel (0 divergências) e `array2string` contra 3000 matrizes do numpy 2.5 (0 divergências).
- ✅ Gravação: fixture `qwen_mm_nifti_leitor` com nibabel 5.5 + numpy 2.5. O adaptador troca o `labeled_image` (redimensiona e codifica PNG/JPEG) por um bloco com os pixels crus; o zylos codifica a imagem pelo pipeline dele. O `max_obliquity_degrees` sai com 9 casas no adaptador porque o `np.arccos` muda o último bit conforme a CPU (SVML com AVX-512 ou libm).
- ✅ Rascunhos via GhostCLI em partes pequenas (desde a tarde de 07/12 respostas acima de ~3000 tokens voltam 502 aos 444 s): gpt-6-astra, claude-sonnet-5-5 e z-ai/glm-5.3. Revisões cruzadas por outro modelo: matriz afim (gpt-6-astra), texto (GLM), voxels (GLM), render (DeepSeek-V4.1-Flash), cabeçalho (claude-sonnet-5-5) e leitor (GLM). O pedido de revisão do `array2string` estourou o tempo da GhostCLI quatro vezes (GLM e DeepSeek, 444 s); ele fica coberto pela conferência diferencial contra 3000 matrizes do numpy. Achados corrigidos: deslocamentos do cabeçalho NIfTI-2, códigos de tipo de voxel, decodificação de inteiros, detecção de ordem de bytes como `guessed_endian`, translação da afim base (`-origin*zooms`), transposição e `rot90` dos planos, alinhamento do `array2string`, mensagens de IndexError do numpy, `null` em `slice_axis`/`slice_indices`, gzip com campos opcionais no cabeçalho, `dim[0]` fora de 0..7 sem pânico, slope/intercept do NIfTI-2 sem passar por float32.
- ✅ Créditos: NOTICE.md do plugin cita Qwen-MM-Plugins (Apache-2.0), nibabel (MIT, `LICENSE-nibabel`) e NumPy (BSD-3, `LICENSE-numpy`); cada arquivo novo diz que foi modificado (reescrito em Rust).
- ⚪ Pendentes da F39.109: media_info via ffprobe, omni-video2note, os 5 checks de renderização do edu-agent (precisam de navegador) e o `html_unescape` completo no edu2.

### 2026-12-07 — F39.109 lote 8: partes puras do omni-video2note (Qwen-MM-Plugins) em Rust

- ✅ Novo plugin `qwen-mm-video2note` (wasm, Apache-2.0 com NOTICE): esquemas pydantic do pipeline (19 modelos, validação com as mensagens do pydantic), normalização das respostas do modelo (`normalize_schema_payload`, `normalize_understanding_payload`, `coerce_score`, `extract_json`/`recover_json_object`), deduplicação de eventos (SequenceMatcher do difflib do CPython portado em `src/difflib.rs`), montagem do documento de passos (`build_document`, agrupamento de passos), tempos de amostragem de quadros (`uniform_anchor_times`, `fine_sample_times`, `sample_window_times`, `step_window`, `bounded_time`), métricas de duplicata de imagem (`hamming_distance`, `histogram_similarity`, `entropy`, `are_near_duplicates`) e rótulos de seção. 25 funções no total.
- ✅ Portão 100%: 347 casos gravados + 300 de fuzz, com deriva e selftest. Evidência: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_video2note`; `cargo xtask plugins --conferir` ok.
- ✅ Processo: rascunho por módulo no GPTAstra (via `delegar`), revisão por arquivo em modelo diferente (GLM-5.3, DeepSeek V4.1 Flash, Sonnet 5.5); as correções vieram como blocos de edição. As revisões acharam casos que a gravação não cobria (max_steps negativo, espaços Unicode 0x1c–0x1f, ligaduras no casefold, `-0.0` no dedup, prefixo `0x_` em hex); entraram 13 entradas novas na gravação para cobri-los.
- ⏳ Fora deste lote: chamadas ao modelo Omni/DashScope, ffmpeg e renderização HTML/PDF (dependem de rede e binários); ligar o plugin como ferramenta do agente vem depois do #198.

### 2026-12-07 — F36: melhoria automática de skills para todos os bots (orquestrador) + medição 36.8

Pedido do Victor (2026-12-07): o laço de melhoria tem de rodar sozinho em todos os bots e skills,
com algo que orquestre, e a medição com modelo real tem de ser feita.

- ✅ Falhas por skill (`zylos-evolucao/src/falhas.rs`, gateway `anotar_falhas`): conversa que leu
  uma skill e em que a pessoa corrigiu o bot vira uma linha em `estado/falhas/<skill>.jsonl`
  (pergunta, resposta errada, correção; 200 por skill; chaves e senhas mascaradas; só o tenant
  local; uma escrita por vez). Evidência: `falhas::testes` (6), `testes_pendente` no gateway.
- ✅ Casos automáticos (`casos_auto.rs`): até 20 casos sem pergunta repetida, correção = rubrica,
  metade escondida do proponente pelo hash. Evidência: `casos_auto::testes` (3).
- ✅ Juiz de rubrica (`proponente.rs`: `CasoHeldout.rubrica`, `AvaliadorModelo::com_juiz`, dados
  delimitados contra injeção; juiz fora do ar = avaliador indisponível). Evidência: 2 testes novos.
- ✅ Orquestrador (`orquestrador.rs`): a skill com mais casos (mínimo 3 em 30 dias), o bot que
  mais falhou, até 3 por 24 h, 7 dias de descanso; nunca skill instalada pela pessoa. Evidência:
  `orquestrador::testes` (7).
- ✅ Gateway: `laco_ocioso` usa o orquestrador quando não há `alvo.json` manual, ligado por
  padrão dentro do teto diário (`ZYLOS_EVOLUCAO_LACO=desligado` desliga; `ZYLOS_EVOLUCAO_JUIZ`
  opcional). Skill da evolução muda direto; skill embutida vira proposta.
- 🟡 36.8 medição real: exemplo `17_melhorar_skills` + job `evolucao-skills` do workflow noturno
  (só à mão). Rodada 47855758541 (2026-12-07, 4 h 56 min): 20 menores skills, bot GLM-5.3-Flash,
  proponente GPTAstra, juiz Sonnet 5.5, k = 1, 4 skills por vez. 18 skills com casos (2 sem JSON
  válido do juiz). O laço melhorou 9 das 18 em ao menos um modo: o paralelo resolveu 6
  (handoff, prd, staged-deploy, agents-rules, dashboard, implementation-plan) e o sequencial 4
  (app-flow, acceptance-criteria, review-prompts, dashboard). Meta (a) NÃO cumprida: o
  sequencial resolveu 3 que o paralelo recusou (pedia ≥ 5). Meta (b) cumprida só numa skill
  (dashboard, a única que os dois resolveram: paralelo 59% mais rápido), amostra pequena demais
  para valer. Neste conjunto o sequencial não mostrou a vantagem esperada; o modo continua
  escolhido por domínio, com o paralelo como padrão do orquestrador.
  Primeira tentativa (Opus como juiz, k = 3, uma skill por vez) levava ~35 min por laço e foi
  cancelada.
- Processo: subagent-driven (GPTAstra escreve, Opus 5.5 revisa cada tarefa; Fable 5.2 audita o
  PR). Achados aplicados: injeção no juiz, corrida de escrita, segredos, falha anotada só na
  última skill lida, marca do modo manual só com os modelos prontos, pendentes nos dois modos.

- 2026-12-07 — **F39.109 (plugins como ferramentas)**: os plugins portados do Qwen-MM-Plugins (lotes 1-7) passam a ser ferramentas do agente: `multimodal.utilidades`, `multimodal.legendas`, `multimodal.mhs`, `multimodal.nifti` (arquivo da pasta da execução, fatias em PNG), `multimodal.edu_verificar` (30 verificações, pasta do projeto) e `multimodal.midia_info` (ffprobe nativo + resumo do plugin core, igual ao `media_info` do Qwen). Wasm embutido, sandbox sem rede. Rascunho GPTAstra, revisão Opus 5.5 (GhostCLI), testes de reprodução das gravações (6 ok). PR #198 (sobre o #197).

### 2026-12-07 — F39.109: edu2 com o html.unescape completo

- ✅ `qwen-mm-edu2` (check_svg_label_on_figure) passa a usar o `src/html.rs` do `qwen-mm-edu3` (todas as entidades de `html.entities.html5` do Python 3.13), no lugar da versão com 13 entidades. 5 entradas novas com entidades na gravação; portão 100% (97 casos + 800 de fuzz). Evidência: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_edu2`.

### 2026-12-08 — F39.109 lote 9: checks edu medidos no Chrome (plugin Rust)

- ✅ Novo plugin `qwen-mm-edu-render` (wasm, Apache-2.0 com NOTICE): porte da lógica em volta da medição de `scene_fit`, `render_overlap`, `smooth_curve_render` e `circuit_closed` do edu-agent do Qwen-MM-Plugins, incluindo a checagem estática de circuito. Portão 100% (203 casos + 400 de fuzz), com medições gravadas em Chromium de verdade. Evidência: `cargo test -p zylos-assimilator --features wasm --test qwen_mm_edu_render`.
- ⏳ A medição dentro da página pelo `zylos-browser` e a ferramenta do agente vêm no PR seguinte (depende do #198).

### 2026-12-08 — Passada única na tabela-resumo e nas tabelas por fase

- ✅ A tabela-resumo e as linhas das fases F32, F33, F34, F35, F36, F39 e F41 foram conferidas contra o master (lotes 1 a 11). O rascunho por fase foi feito por um modelo e conferido por outro, via GhostCLI. Os achados da conferência foram checados no texto antes de aplicar: dois foram descartados (35.12 continua ⬜ porque espera o F29; 35.11 é do #122, não do #160).
- Mudanças: F32 9 itens (32.1 e 32.4 ✅, o resto 🟡); F35 35.1 a 35.11 🟡 (#110, #122); F34.4 e F34.18 🟡; F33.17 🟡 (#182); F39 13 linhas do grupo E 🟡 (#174) e F39.109 com os lotes já juntados; F36.8 ganhou o #193; F41 ganhou a seção (10 🟡, 5 🔵 no rascunho #195).
- F42 ganhou a seção (17 itens 🟡, #207) no lote 13, junto com o plano (#205).

### 2026-12-08 — F42 (jeito de trabalhar dos projetos do Claude): fase aprovada e posta no plano

- 🟡 F42.1 a F42.17 entram em `docs/PLANO-100.md` (aprovados pelo Victor em 2026-12-08). Nada implementado ainda.
- Evidência: comparação item por item em `docs/reverse-engineering/conversas-claude-2026-12-08.md` (rascunho gpt-6-astra, revisão claude-opus-5-5 via GhostCLI, conferido no código: `pedido_de_trabalho` sem regras de estilo; reações só no painel de canais).

### 2026-12-08 — F42 urgentes (42.1 a 42.5) e 42.8

- **42.1/42.2** `REGRAS_DE_TRABALHO` em `zylos-empresa` (começar pelo resultado, calar sem novidade, reversível sem perguntar e sem volta só com ok, pedido vale inteiro, leitura mais provável dita, evidência ou palpite, sem bastidores, uma sugestão, títulos verbo+objetivo, nada de fora aprova), no pedido do coordenador e no de cada conversa.
- **42.3** `Autor::Fora { origem }`: novidade de PR do GitHub entra como "de fora"; rótulo no pedido do coordenador e no cockpit; nunca escolhe cartão.
- **42.4** reações (`Mensagem.reacoes`, `Loja::reagir`, `POST .../chat/:id/reagir`, `projeto.reagir`); 👀 automático do coordenador na mensagem da pessoa, retirado quando a volta dele termina; cockpit mostra e alterna.
- **42.5** `[revisao] modelo = "..."` no projeto: conversa de código (cópia git ou PR) que termina ganha revisora com modelo diferente; parecer volta ao chat da conversa e acorda o coordenador.
- **42.8** `Loja::editar`, `POST .../chat/:id/editar`, `projeto.editar_mensagem` (só quem escreveu; linha final "Editado: ...").
- Método: rascunhos gpt-6-astra e revisões claude-opus-5-5 pela GhostCLI (`delegar`), uma tarefa por pedido; testes `zylos-empresa`, `projetos_api`, `coordenador` (ponta a ponta com modelo falso).

### 2026-12-08 — F42 importantes (42.6 a 42.13) e depois (42.14 a 42.17)

- **42.6** já existia: a frase de mudança de estado usa a primeira linha do resultado.
- **42.7** biblioteca do projeto (`biblioteca/`, caminhos validados, até 20 MB, sem seguir links), `projeto.anexar`, `Mensagem.anexos`, `GET .../biblioteca` e `.../biblioteca/*caminho` (HTML e SVG servidos como texto com `nosniff`); cockpit mostra os anexos como links.
- **42.9** prioridade nos recados entre conversas (agora, próxima, depois); "depois" fica em `Tarefa.recados` e é entregue quando a execução termina.
- **42.10** `GET .../conversas/:id/exportar` e `POST .../conversas/importar` (JSON versionado com tarefa, chat, histórico e anexos em base64); a importada fica parada e continua do mesmo ponto ao receber mensagem; não troca arquivo da biblioteca que já exista com outro conteúdo.
- **42.11** `herdar: true` em `agente.delegar`: a filha recebe o resumo da conversa da mãe (até 12 000 caracteres).
- **42.12** cartão depois de 5 rodadas seguidas de teste sem a pessoa escrever (de novo a cada 5); comando de teste reconhecido por palavra inteira.
- **42.13** `projeto.memoria.gravar` também nas conversas; a memória mostra a idade de cada nota ("confira antes de usar").
- **42.14** `projeto.publicar_artefato`: página HTML servida isolada (CSP `sandbox` sem `allow-same-origin`, sem rede); comentário da pessoa (`POST .../artefatos/:slug/comentarios`) vai para o chat de quem publicou e acorda a conversa; lista no cockpit.
- **42.15** `GET /projetos/:nome?estado=a,b&concluidas=false`; cockpit esconde concluídas por padrão, com filtro por estado.
- **42.16** `fuso` (IANA) no projeto: os pedidos dizem a hora local, `projeto.acordar_em` responde na hora local e o chat do cockpit mostra as horas no fuso.
- **42.17** quatro regras novas no bloco de regras de trabalho (lista de tarefas com subagente por tarefa e revisão de outro modelo, blocos de edição, 502 = conversa nova, um push por lote); `zylos-prs` avisa quando um PR edita `docs/TRACKRECORD.md` direto.
- Revisões: Opus 5.5 no que o GPTAstra escreveu e GPTAstra no que o Claude escreveu, cada uma num pedido novo pela GhostCLI; achados conferidos no código (os que não batiam, como trava pega duas vezes em `loja_com`, foram descartados).

### 2026-12-08 — F39.109 lote 9b: checks edu medidos no navegador do zylos (ferramenta do agente)

- ✅ `zylos-ferramentas/src/edu_render.rs`: porte para Rust, sobre o CDP do `zylos-browser`, do driver Node/puppeteer de `check_scene_fit`, `check_render_overlap`, `check_smooth_curve_render` e `check_circuit_closed` (Qwen-MM-Plugins, Apache-2.0, arquivo modificado). O JavaScript que roda dentro da página vem sem mudança em `edu_render/*.js`, com NOTICE.
- ✅ Nova ferramenta `multimodal.edu_verificar_render` (feature `navegador`): abre cada cena no Chrome sem janela, mede e passa a medição ao plugin `qwen-mm-edu-render` (#202), que dá o veredito do original. Sem Chrome, só a checagem estática do circuito roda.
- ✅ Medição igual à do driver original em 44 cenas gravadas no Chromium real, e veredito da ferramenta igual ao do Python original em 30+ casos. Evidência: `cargo test -p zylos-ferramentas --features codigo,navegador --test edu_render_chrome` (sem Chrome o teste avisa e passa).
- ⏳ `check_curves_rendered` (precisa de gravação de vídeo + ffmpeg) fica para depois.

### 2026-12-08 — F39.109: omni-video2note como ferramenta do agente

- ✅ Nova ferramenta `multimodal.video_nota` (feature `codigo`): expõe ao agente as 27 funções puras do plugin `qwen-mm-video2note` (#199): amostragem de quadros, quase-duplicatas (hash, histograma, entropia), limpeza e validação da resposta do modelo de vídeo, eventos sem repetição e montagem da nota. Evidência: `cargo test -p zylos-ferramentas --features codigo --test plugins_wasm` (`video_nota_replay` reproduz os 252 casos de sucesso gravados do original).
- ✅ `histogram_similarity` agora soma como o `sum()` do CPython 3.12+ (compensação de Neumaier): 0 diferenças em 1500 vetores aleatórios contra o Python real, 460 deles onde a soma simples erraria o último dígito.
- Revisão: GLM-5.3 (sem problemas).

### 2026-12-06 — F29 etapa D: achar o alvo na tela do celular (árvore, OCR, coordenada) e conferir cada ação

- 🟡 29.D1 — 20 telas rotuladas (`evals/mobile/telas/telas.yaml`, 6 com o alvo só na imagem) e gerador `cargo xtask telas-mobile` (XML no formato do `uiautomator dump` + PNG). Linha de base só com a árvore: **14 de 20** (teste `so_arvore_linha_de_base`).
- 🟡 29.D2 — `localizar` (árvore → árvore sem acento → OCR → coordenada, tolera 1 erro de OCR) e `LeitorOcrs` (feature `ocr`, `ocrs` 0.14 + `rten` 0.28, modelos .onnx em `ZYLOS_OCR_MODELOS`). Medida árvore + OCR: **20 de 20** (`evals/mobile/medidas.json`, com SHA-256 dos modelos). `mobile.tocar`/`digitar` usam o OCR quando a árvore não acha e dizem a `fonte`.
- 🟡 29.D3 — `verificacao {tela_mudou, alvo_esperado_visto}` com `esperar_ver`; modo cuidadoso `[mobile] modo = "cuidadoso"`: um verificador (segunda chamada ao modelo) compara a tela antes e depois de cada ação e responde OK/REPETIR/DESFAZER, que entra na conversa. Testes: `mobile_verificacao` (adb falso), `tests/cuidadoso.rs` (laço com modelo falso).
- Revisão por outro modelo: `docs/f29-celular/REVISAO-D.md` (gpt-6-astra, aprovado com correções; achados tratados).
- Medida com OCR na CI: job `OCR do celular` (modelos com SHA-256 conferido, falha sem eles), com o OK do Victor em 2026-12-08.
- Pendente para ✅: auditoria isolada e o 29.D4 (10 tarefas no emulador com telas reais).

### 2026-12-08 — F39.109 lote 9c: check_curves_rendered do edu-agent em Rust (plugin)

- ✅ Gravação do `check_curves_rendered.py` original (QwenLM/Qwen-MM-Plugins, Apache-2.0, commit eea01615) em `crates/zylos-assimilator/tests/fixtures/qwen_mm_edu_curves/`: 91 casos (21 cenas reais medidas no Chrome com o vídeo renderizado pelo ffmpeg, 70 sintéticos para os ramos de erro) + 100 variações, 0 instáveis. O adaptador troca o driver Node pela medição gravada e o ffmpeg por quadros PNG sem perda (só a vizinhança dos pontos medidos, para o arquivo ficar pequeno).
- ✅ Plugin `qwen-mm-edu-render` ganhou `check_curves_rendered`: `src/curvas.rs` (hit_ratio, run_driver, main), `src/curvas_amb.rs` (find_lib, find_video, scene_timing, find_fonts_dir) e `src/png.rs` (base64 estrito + PNG RGB 8 bits com miniz_oxide). Portão `tests/qwen_mm_edu_curves.rs`: 191/191 idênticos ao Python. Os portões dos lotes 5, 5b, 6 e 9 continuam passando (o `dist.rs` compartilhado ganhou `tamanho`).
- ✅ Rascunhos: png.rs (GPTAstra) e curvas_amb.rs (DeepSeek) via GhostCLI; o restante foi escrito na thread porque os pedidos de rascunho à GhostCLI caíram (502 aos ~445 s ou limite de 20 min do job) entre 14:30 e 16:20Z. Revisão por outro modelo: png.rs pelo Opus 5.5 (sem problemas); curvas_amb.rs e curvas.rs pelo GLM-5.3 (5 apontamentos conferidos contra o CPython 3.13 e o código, nenhum real: Path("..").name é "..", mostrar("") imprime "dist", o quadro sempre tem 1920x1080x3 bytes).
- ✅ Ferramenta (Chrome + ffmpeg) no PR #214, empilhado sobre o #203.


### 2026-12-08 — Jobs de macOS fora dos PRs (rodam uma vez por dia)

- ✅ A pedido do Victor, os jobs de macOS do `ci.yml` (Sandbox nativo, Serviço do sistema e Desktop) não rodam mais em PR nem em push. Motivo: os runners de macOS ficavam horas na fila e cancelavam lotes (o lote 13 perdeu duas rodadas assim). Agora eles rodam no agendamento diário (`schedule`, 09:00 UTC, sobre o master, em runner hospedado do GitHub) e em `workflow_dispatch`. Linux e Windows seguem em todo PR.

### 2026-12-08 — /simplificar: versão zylos do code-simplifier da Anthropic (PR #206)

| Item | O quê | Status | Evidência |
|---|---|---|---|
| simplificar | Comando `/simplificar [sugerir] [profundo] [alvo]` (e `/simplifique`, `/simplify`) trocado no gateway por um roteiro: escopo pelo diff, testes antes, papel embutido `simplificador-codigo` (adaptado do code-simplifier da Anthropic, Apache-2.0), testes depois com volta ao texto guardado do que quebrar, `verificador-simplificacao` independente no modo profundo; `sugerir` usa `propositor-simplificacao`, sem ferramentas de edição | 🟡 | `cargo test -p zylos-gateway --lib -- simplificacao agentes_arquivo comandos_api`; `cargo test -p zylos-gateway --test execucoes_api simplificar_vira_o_roteiro_com_prova` |

Escrito por GPTAstra e revisado por Opus 5.5 (GhostCLI). Da revisão: o modo sugerir ganhou um papel
sem edição; o verificador e o desfazer usam o texto guardado antes da simplificação (o git.diff
misturava as mudanças da pessoa); separadores de linha Unicode saem do alvo; o teste de
integração confere as frases da prova. Falta: rodada real com modelo no PC.

| simplificar-auto | Simplificação automática, ligada por padrão: depois dos testes verdes de uma execução principal que mudou arquivos, a verificação antes de encerrar (`pre_parada`) pede uma vez o `simplificador-codigo` e força testar de novo; só com `agente.delegar`; desliga com `[encerrar] simplificar = false` | 🟡 | `cargo test -p zylos-agente --lib pre_parada`; `cargo test -p zylos-pensar --lib encerrar` |

Pedido do Victor em 08/12 ("quero que seja automático"). Escrito por GPTAstra, revisado por Opus 5.5:
corrigidos a detecção da delegação (campo `perfil`, não texto solto), exigir `agente.delegar` entre
as ferramentas e o teste do vermelho depois da simplificação.

| simplificar-inicio | Regras do simplificador na mensagem de sistema desde o começo de toda tarefa de bot de código (escreve arquivos e roda testes), uma vez por execução; o código nasce simples e a passada do fim arremata; `[encerrar] simplificar = false` desliga | 🟡 | `cargo test -p zylos-agente --test laco regras_de_simplicidade_no_comeco_da_tarefa_de_codigo` |

| desembaracar | `/desembaracar [listar] [comentarios] [testes] [foco]` (e `/untangle`), versão zylos da skill untangle-codebase (caldoai/skills, MIT): testes antes, lista sem mudar nada com o papel embutido `cacador-acoplamento`, registro em um registro.md na pasta desembaracar de docs (criado pelo comando), redesenho, correção com testes a cada passo, checagem repetida; os critérios entram nas regras de simplicidade do começo e na passada do simplificador | 🟡 | `cargo test -p zylos-gateway --lib -- desembaracar`; `cargo test -p zylos-gateway --test execucoes_api desembaracar_vira_o_roteiro_com_registro` |

| podar-testes | `/podar-testes [listar] [caminho]` (e `/prune-tests`), versão zylos da skill prune-tests (caldoai/skills, MIT): critérios passado/nada/implementação/cópia, `verificador-poda` independente por teste, testes antes e depois, nunca poda teste por estar vermelho; critérios nas regras permanentes de teste novo; sanitização de texto citado num só lugar (`simplificacao::limpar_citacao`) | 🟡 | `cargo test -p zylos-gateway --lib -- podar_testes`; `cargo test -p zylos-gateway --test execucoes_api podar_testes_vira_o_roteiro_com_verificador` |

| podar-testes-auto | Poda automática ligada por padrão: o mesmo arremate da `pre_parada` (uma nota só, `[arremate automático]`) manda os testes criados ou mudados ao `verificador-poda` depois dos testes verdes; nunca poda teste vermelho; `[encerrar] podar_testes = false` desliga | 🟡 | `cargo test -p zylos-agente --lib pre_parada`; `cargo test -p zylos-pensar --lib secao_encerrar` |

### 2026-12-08 — F39.109 lote 9c (ferramenta): check_curves_rendered no `multimodal.edu_verificar_render`

- ✅ `crates/zylos-ferramentas/src/edu_render.rs`: porte do driver Node do `check_curves_rendered.py` (fontes e GSAP/KaTeX injetados por file://, `timing` das cenas, a função de página original sem mudança em `edu_render/pagina.rs`), `achar_video`, `extrair_quadro` (o mesmo comando do ffmpeg) e `quadro_png_b64`.
- ✅ A ferramenta chama o plugin duas vezes para planejar (`curves_plano`: timing e instantes dos quadros), mede no Chrome, tira os quadros com o ffmpeg e chama `check_curves_rendered`.
- ✅ `tests/edu_curvas_chrome.rs`: a medição CDP bate com a gravação do driver Node nas cenas reais (com `ZYLOS_TESTE_GSAP` apontando para um gsap.min.js; o GSAP não entra no repositório) e a extração de quadro pelo ffmpeg funciona. Conferência manual: em 5 projetos com vídeo real (curva presente, GSAP ausente, render_plan.json, duas cenas), a saída da ferramenta foi idêntica à do script Python original.
- ✅ Revisão por outro modelo (GLM-5.3): o cancelamento agora é propagado nas chamadas de planejamento (c6f4905); os demais pontos foram conferidos no código e não procediam (arquivos .mp4 aninhados, escala do quadro, vídeo em output/final).
- ✅ Plugin (PR #213) e host do Chrome (PR #203) já no master.

### 2026-12-07 — F33 trilha D, PR 2: caçador noturno de falhas (D.3 a D.6; O1, O3, O4, O7) (PR #196)

- D.3 (O1) 🟡: `zylos_evolucao::cacador`. Uma vez por dia (gateway, `cacar_da_noite`), um modelo lê os crates com testes que estão há mais tempo sem caçada e aponta falhas, cada uma com um teste que a mostra. Um juiz de **outra família** de modelo confere cada achado; se for da mesma família, a caçada nem começa. O veredito é uma linha só, `VEREDITO-ACHADO: CONFIRMA|REFUTA <hash>`, presa ao hash do achado; resposta fora do formato fica sem veredito, nunca confirmada. Achado mal formado cai sozinho. Achado confirmado vira proposta em `estado/cacador/propostas/<hash>/` (achado.json + teste.rs); abrir o PR rascunho com ela fica para o PR 3.
- D.4 (O3) 🟡: a mesma assinatura de erro (dígitos viram `#`) duas vezes na noite para a caçada; o que faltava entra em `nao_rodou`.
- D.5 (O4) 🟡: o relatório (`estado/cacador/<dia>.json`) lista o que não rodou e por quê. Noite sem relatório ou sem caçada aparece no resumo diário como `FALHA:` e vai para o Telegram.
- D.6 (O7) 🟡: antes do juiz, as afirmações do caçador são conferidas no disco (o arquivo existe, a linha contém o trecho, nada sai da raiz, nem por link simbólico) e com `cargo check` (uma vez por crate).
- Ligação: `ZYLOS_CACADOR_REPO` (onde está o código), `ZYLOS_CACADOR_BOT` (quem caça) e `ZYLOS_CACADOR_JUIZ` (quem julga). Rotas `POST /evolucao/cacar` e `GET /evolucao/cacador?dia=`; CLI `zylos evolucao cacar` e `zylos evolucao cacador [--dia]`.
- Como foi feito: o esqueleto e a ligação foram escritos à mão; os corpos das funções e os testes, pelo GhostCLI (claude-sonnet-5-5), uma tarefa por pedido. Revisão por outro modelo: gpt-6-astra (partes 1 a 5, 6 correções aplicadas) e claude-fable-5.2 (a caçada, 2 correções aplicadas). São 61 testes do caçador, e `cargo test -p zylos-evolucao -p zylos-cli` e os testes de evolução do gateway passam.
- Falta para ✅: rodar uma noite de verdade no PC do Victor com os três ajustes acima; o PR 3 abre o PR rascunho a partir da proposta.

### 2026-12-07 — F41 parte 3: telas, temas, estilos, catálogo, criar mod e mods sem tela (PR #195)

- ✅ 41.5 Telas declarativas (`zylos-mods/src/tela.rs`, `gerente/telas.rs`; cockpit `mods_telas.rs`): blocos validados com limites, sem HTML do mod, eventos só nos lugares aprovados. Evidência: `tests/telas.rs` (5) + testes de `tela.rs`.
- ✅ 41.11 Criar mod pelo zylos (`criar.rs`, `zylos-cli mods novo|compilar`, `docs/mods.md`). Evidência: ponta a ponta novo → compilar → assinar → aprovar → `/ola mundo`.
- ✅ 41.12 Temas e 41.13 estilos com custo em tokens (`recursos.rs`, `gerente/temas.rs`). Evidência: testes de `recursos.rs`.
- ✅ 41.14 Catálogo assinado (`catalogo.rs`, `zylos-cli mods catalogo|instalar`): sha256 por arquivo, troca atômica, permissões novas exigem aprovação. Evidência: testes de `catalogo.rs`.
- ✅ 41.15 Comandos de mod nos canais (gateway `comando_no_canal`, só quem administra).
- 🟡 Pendente: estilo injetado no prompt do agente; painéis no chat/barra de status/toasts; catálogo no cockpit.
- Revisão: Opus 5.5 e GPTAstra (GhostCLI); 19 correções aplicadas.

### 2026-12-01 — F25 lote 1: eficiência de tokens (#85)

- 25.2 ✅. O zylos mandava 350 tokens por tarefa no benchmark do laço contra 226 do LangGraph; agora manda 223.
- O que entrou: esquema de ferramenta sem as palavras que só validam, só a primeira frase da descrição (a completa volta no erro de argumentos), nome curto no fio quando não há ambiguidade (o laço traduz de volta; rastro, aprovação e evidência continuam com o nome interno), carregamento preguiçoso por categoria acima de 16 ferramentas, resultado antigo grande encurtado e o pedido OpenAI sem `tool_choice: "auto"` e sem `content: null`. `ZYLOS_ECONOMIA_TOKENS=0` desliga tudo.
- Auditoria: LangGraph instalado e rodado de novo nesta máquina (226,0), zylos com e sem a economia (223,4 e 350,4), 30/30 respostas certas nos dois.

### 2026-12-01 — F25 lote 2: API pública de sandbox (#85)

- 25.1f ✅. `/api/v1/sandboxes` no estilo do vercel/sandbox, sobre o Docker local: sandbox de vida longa com exec (espera com prazo ou segundo plano), arquivos, instantâneo, portas publicadas em `127.0.0.1` para pré-visualizar, tempo de vida com faxina a cada 30 s, imagens permitidas por lista e cota por tenant (`max_sandboxes`).
- Aceite medido: criar, instalar pacote, servir e abrir a URL em 2,4 s (limite 5 s).
- Achado: no contêiner de nuvem desta sessão o proxy troca o certificado; o teste aceita `ZYLOS_TESTE_CA_EXTRA` para o pip confiar na CA. No CI não precisa.

### 2026-12-01 — F25 lote 3: otimizador de prompt e minerador de skills (#85)

- 25.1e 🟡. Otimizador com treino e validação separados (a nota que vale é a da validação, que ele não viu), propositor configurável, explicação da diferença e aplicação com cópia da ALMA anterior. Minerador de skills sobre as execuções do tenant. CLI com paridade: importar dataset (JSONL/CSV), comparar experimentos, otimizar, skills sugeridas e exportar rastro para Langfuse/Phoenix/qualquer coletor OTLP.
- 25.1a 🟡. Rastreador com login: perfil de Chrome logado (`POST /crawl/perfis`, senha vinda do cofre), cookies do cofre lidos na hora, ações antes de ler (rolar, clicar em "mais", digitar, esperar, js) em aba isolada, XPath e JSON Schema na extração sem LLM, filtro de relevância (palavras + embeddings do F22) que poda o rastreamento fundo, e orçamento de tempo, bytes e páginas irrelevantes. O renderizador do gateway passou a usar uma aba isolada por página: antes, páginas com JavaScript buscadas ao mesmo tempo dividiam a mesma aba. Benchmark de 50 páginas reais pronto para o runner do PC.
- Aceite com modelo real pendente: o benchmark (`evals/otimizador/formato-50.jsonl`, 50 casos de formato) roda no runner `zylos-noturno` porque a chave da GhostCLI só aceita o IP do PC.

### 2026-12-02 — F25 lote 4: grafo explícito (#85)

- 25.1c ✅. Crate novo `zylos-grafo`: o modelo do LangGraph em Rust (estado com redutores, passos em paralelo, checkpoint por passo com pai e ramo, time-travel, pessoa no meio, subgrafo, memória longa por espaço, eventos). Grafo declarativo em JSON para a API e a tela; os nós `modelo` e `bot` usam os bots do gateway, com políticas e aprovações.
- API `/api/v1/grafos` por tenant e aba Grafos no cockpit com a linha do tempo dos checkpoints: escolher um ponto, editar o estado e continuar cria um ramo novo.
- Aceite: os 5 padrões dos tutoriais do LangGraph rodados nos dois motores contra o mesmo provedor falso. Resultados iguais nos 5; tokens somados 1.034 (zylos) contra 1.040.
- Achado: a primeira medida deu 345 contra 225 no ReAct, porque o nó do modelo mandava o esquema completo. O `NoModelo` passou a usar a economia do F25.2 (esquema e descrição enxutos, nomes curtos, resultados velhos encurtados; a ajuda completa volta no erro de argumentos).
- CI do #85 consertado no mesmo lote: fmt, exceções da regra 7 para os scripts de comparação e o SDK TS, link de doc privado, e o teste de sandbox baixando a imagem antes de medir (no CI a criação levava 6,7 s por causa do download) e pulando no Windows (contêineres Windows).

### 2026-12-02 — F25 lote 5: CopilotKit de verdade (#85)

- 25.1j ✅. O AG-UI do zylos agora entende o que o CopilotKit manda além da conversa: ferramentas do frontend (`tools`), estado compartilhado nos dois sentidos (`state` + `estado.atualizar` → `STATE_DELTA`) e contexto da tela (`context`). O histórico aceita a chamada do assistente e o resultado `tool`, e a execução continua dali.
- Pacote fino `@zylos/agui` (`sdk/typescript/agui`) com exemplo Next.js + React no README.
- Aceite com os clientes oficiais rodando contra o binário: `@ag-ui/client` 1.0.5 (5/5) e o `CopilotRuntime` + `CopilotKitCore` 1.91.0 (3/3), o mesmo caminho do `<CopilotKit>` no navegador. Nenhum adaptador.
- Achados: o CopilotKit 1.91 trocou o GraphQL pela rota única do runtime v2, e o `CopilotKitCore` só conecta com `window` definido (o teste põe o mínimo). A telemetria do CopilotKit vem ligada; o teste a desliga.

### 2026-12-02 — F25 lote 14: hallmark e smithtune encaixados (#85)

- 25.1n ✅. Os READMEs do hallmark, smithtune, raven, rerun e demais foram relidos e cada um encaixado (`docs/reverse-engineering/encaixe-25-1n-2026-12-02.md`).
- Do hallmark veio `design.conferir`: o piso de design e acessibilidade e os vícios de página gerada por IA, em Rust, que também serve de gancho para barrar a resposta.
- Do smithtune veio a exportação de trajetórias: as execuções boas viram dataset de ajuste fino (treino e validação), sem imagem, segredo ou execução compactada. O treino pago fica para decisão.
- Raven e rerun-build já estavam no F32; maestro e o visor do rerun são 25.1g e 25.1m.

### 2026-12-02 — F25 lote 13: visor quadro a quadro (#85)

- 25.1m ✅. As imagens que as ferramentas devolvem viram quadros guardados por passo, e a execução aberta no cockpit ganha um visor estilo rerun: um quadro por vez, com a linha do tempo dos passos e os tokens no mesmo eixo.
- Aceite: execução com 20 capturas navegável quadro a quadro, cada imagem a da chamada certa.

### 2026-12-02 — F25 lote 12: testes mobile no nível do maestro (#85)

- 25.1g 🟡. Os fluxos YAML do Android ganharam asserção visual (`parecido_com` contra uma imagem de referência e `ver_na_imagem` por OCR, para apps sem árvore de acessibilidade), gravação de fluxo pelos toques na tela (`zylos-cli mobile --gravar`), execução em vários aparelhos ao mesmo tempo e vídeo de cada fluxo num relatório HTML.
- Achado ao testar a gravação: decidir "toque no teclado" só pela metade de baixo da tela engolia o botão Entrar logo acima do teclado. Agora vale a moldura da janela do teclado (`dumpsys window InputMethod`), com 60% da altura só quando ela não aparece.
- Falta: a primeira rodada no emulador do Actions, o app de exemplo com login (virá com o app Android em Rust do F29) e iOS via `simctl` (adiado pelo plano).

### 2026-12-02 — F25 lote 11: regras do repositório, pré-commit e skills de código (#85)

- 25.1i 🟡. Com `[programador] regras`, o agente lê o `AGENTS.md`/`CLAUDE.md` da raiz e das subpastas em que mexe. `pre_commit` roda comandos isolados antes de cada commit e barra o que falha. Skills do próprio repositório aparecem para o agente.
- Benchmark de 10 tarefas com a regra só no `AGENTS.md` e conferência automática (testada com soluções certas e erradas). Falta a rodada com modelo real no runner do PC.

### 2026-12-02 — F25 lote 10: ganchos, contratar num clique e relatório semanal (#85)

- 25.1h ✅. `[[ganchos]]` no `bot.toml` roda uma ferramenta do bot (ou só um aviso) antes e depois de cada ferramenta e ao concluir; com `bloquear`, barra a chamada ou devolve a resposta ao modelo. Gancho não pula aprovação nem o egress.
- "Contratar" uma persona cria o bot e o cargo de uma vez; o catálogo foi para 50 personas, todas com texto próprio.
- Relatório semanal da empresa pela API, gravado toda segunda. Uma empresa de 5 agentes cumpre a meta da semana com só a aprovação da revisão, dentro do orçamento.

### 2026-12-02 — F25 lote 9: exemplos do langflow rodam sem ajuste (#85)

- 25.1b ✅. O importador do langflow foi refeito: os agentes viram bots com o modelo padrão da instalação e as ferramentas ligadas a eles; as variáveis dos prompts seguem as ligações.
- Dos 27 exemplos do langflow 1.13.5, importados sem tocar, rodam os 10 da galeria e 23 no total, num teste que roda em todo CI.
- Passo a passo nos fluxos (um bloco por vez, com a entrada à vista), página "fluxo como API" com curl e as ferramentas do registro como blocos prontos.

### 2026-12-02 — F25 lote 8: pesquisa profunda e instantâneos do espaço (#85)

- 25.1d 🟡. `[pesquisa] min_fontes` só aceita o relatório com as citações conferidas: cada `[n]` listado, cada URL lida de verdade (pelo bot ou por um subagente) e o mínimo de fontes. URL inventada volta ao modelo.
- Instantâneos do espaço por passo (estado inicial + cada passo que escreveu), com leitura, diff e restauração pela API. O cockpit mostra um selo no passo.
- O contexto da filha fica nela; ao pai volta só a resposta, cortada em 12.000 caracteres.
- Benchmark contra o deepagents 0.7.44 no mesmo modelo, numa web local de 30 páginas inventadas. Falta rodar com modelo real no runner do PC.

### 2026-12-02 — F25 lote 7: modo programador com laço de testes e diff revisável (#85)

- 25.1l 🟡. `[programador] testar` faz o agente rodar os testes antes de aceitar a resposta e devolver a falha ao modelo; `revisar_edicoes` mostra o diff de cada edição antes de gravar (API, AG-UI e cockpit).
- Achado na revisão: a rodada automática de testes passava por cima de `[aprovacao]`. Agora pausa como qualquer chamada.
- `testes.rodar_isolado` roda os testes no contêiner sem rede, sem pedir aprovação.
- Repositório com 10 bugs semeados e `bench_bugs`. Falta a rodada com modelo real (aceite 7 de 10) no runner do PC; a delegação a Claude Code/Codex fica com o F27B.

### 2026-12-02 — F25 lote 6: roteador, Discord e WhatsApp nativos (#85)

- 25.1k ✅. `[modelos] rotear` liga o roteador sobre o principal e as reservas (ordem, custo, latência ou tarefa). A saúde dos modelos vale para a instalação: quem cai fica 30 s de lado e as próximas execuções nem tentam nele.
- `GET /modelos/telemetria` mostra latência, quedas e respostas por modelo, e o acerto do cache de prompt por bot. O total de entrada agora soma o cache que a Anthropic conta fora da entrada, então a taxa sai certa nos dois formatos.
- Discord e WhatsApp Business nativos, por webhook assinado (Ed25519 e HMAC-SHA256), com aprovação por botões. As duas rotas aceitam `Host` de fora (túnel) e ficam fora do login; o resto da API continua só desta máquina.
- Aceite: queda simulada do provedor principal não interrompe a execução; o Discord responde usando ferramenta (servidores falsos nesta máquina).

### 2026-12-05 — junção com o master e auditoria dos arquivos de risco do F25

Junção do master (commit 4d20f97): conflitos com F31-F39 resolvidos; `zylos-browser-persistent` volta para `crates/` (login do rastreador, 25.1a); diff entre instantâneos em `/execucoes/:id/instantaneos/diff` (o `/execucoes/:id/diff` é do F37.22); categoria `projeto` sempre aberta na economia de tokens (25.2).

Auditoria: os 17 arquivos de maior risco do F25 foram revisados pelo Fable 5.2 (GhostCLI, uma conversa nova por arquivo; o GLM deu 502). Dos 103 apontamentos, conferidos no código, ficaram 6 defeitos reais; cada correção foi escrita pelo Opus 5.5 e revisada pelo Fable 5.2 em conversa nova (método subagent-driven), depois testada aqui:

| # | Arquivo | Correção | Teste |
|---|---|---|---|
| T1 | `crawl_perfis.rs` | valores do cofre mascarados (`***`) no erro de login | `mascara_segredos` |
| T2 | `capturas.rs` | base64 grande pulado antes de decodificar; `ler` recusa arquivo acima de 8 MiB | `recusa_base64_grande_e_arquivo_acima_do_limite` |
| T3 | `roteiro.rs`, `navegador.rs` | tetos: `vezes` ≤ 100, esperas ≤ 30 s, JS ≤ 64 KiB; cookies validados (token RFC 6265, valor sem `;`/controle) com o índice no erro | `validar_acoes_no_limite_passa_e_acima_falha`, `cookies_invalidos_dizem_o_indice` |
| T4 | `mobile/visual.rs` | PNG acima de 20 MiB ou 8192 px por lado recusado antes de decodificar | `recusa_bytes_grandes_e_dimensoes_grandes` |
| T5 | `instantaneos.rs`, `instantaneos_api.rs` | `.tmp` único por gravação (pid + contador); `diff` com `de > ate` dá 400 | `gravacao_paralela_do_mesmo_blob_nao_falha` |
| T6 | `cliente.rs` | `estado.atualizar` recusa > 50 chaves, chave fora de `[A-Za-z0-9_-]` ou com `__`, e > 64 KiB | `atualizar_valida_limites_e_nao_aplica_quando_recusa` |

Descartados após conferência (exemplos): `so_pares` "invertido" no AG-UI (o filtro está certo), blobs e capturas "sem tenant" (a raiz já é por tenant), corpo "sem limite" (o axum limita em 2 MB), `..` em `relativo_seguro` (só `Normal` passa), pânico ao indexar `serde_json::Value` (devolve `Null`).

Junção do master d8f3a46 (2026-12-09, commit 90eac07): 24 arquivos em conflito resolvidos juntando os dois lados. Ajustes que não eram só texto:

- `zylos-agente`: ganchos `antes_ferramenta` (F25.1h) rodam antes da reserva de gasto (F35.2); `ler_regras` (F25.1i) antes dos ganchos de início (F41); a marcação `arriscada` (F40.7) vai em `todas`, de onde a economia (F25.2) tira as definições da volta; AG-UI leva `pedido` (F35.3) e `previas` (F25.1l).
- `mobile`: `texto_da_imagem` virou método do trait `Aparelho` (padrão: leitor OCR local do 29.D2); o `Dispositivo` usa o serviço `ZYLOS_VLM_OCR_URL` quando houver. `ver_na_imagem`, `parecido_com` e os passos simples recebem `&dyn Aparelho`. `image` deixou de ser opcional.
- Cockpit: a aba Grafos entra no módulo `extras` como as outras secundárias (F37.26).
- `zylos-browser-persistent` foi para sqlx 0.9 (o master subiu o SQLite).
- `local_guard`: webhooks assinados continuam sem exigir Host local; o resto aceita também o endereço público configurado.
- Ferramentas em texto: o nome inteiro (`matematica.calcular`) vale o curto que o modelo viu (F25.2), o que fazia o cérebro pela assinatura falhar.
- Testes: canais nativos tiram a linha do recibo (F35.1); `observacoes_antigas_viram_cabeca_e_cauda` mede contra o tamanho cheio (a F25.2 já encurta resultados antigos).

Simplificador (GPTAstra, conversa nova): 1 bloco aplicado (if/else do teste de execuções).

Revisão da junção por outro modelo (via `delegar`, uma conversa nova por parte): gateway/ferramentas/docs, tipos/AG-UI/subagentes e o commit de ajustes pelo GPTAstra; o laço do agente pelo GLM-5.3 (o GPTAstra deu 502 três vezes nessa parte). Conferido no código:

- Real: o nome inteiro aceito pelo nome curto podia cair noutra ferramenta com o mesmo final (ex.: `web.ler` fechada e `arquivos.ler` aberta). Corrigido: `NomesCurtos::aplicar_entre` só encurta nomes únicos entre todas as ferramentas do bot, abertas ou não (teste `nome_curto_conta_as_ferramentas_fechadas`).
- Ajuste: o gancho `inicio_turno` (F41) voltou para logo depois de `entregar_fundo`, antes da economia, na ordem do master.
- Descartados: `rand` "perdido" no Cargo do `zylos-ferramentas` (está lá), tipos do `sem_recibo` e campos do `ExecucoesState` (compila), `is_zero`/imports sem uso (clippy `-D warnings` limpo), gancho `inicio_turno` "removido" (estava na volta, só mudou de lugar).

Testes: `zylos-agente`, `zylos-ferramentas`, `zylos-pensar`, `zylos-grafo`, `zylos-rastreador`, `zylos-sandbox`, `zylos-empresa`, `zylos-browser-persistent`, `zylos-gateway`, `zylos-cli` e `zylos-e2e` passam na nuvem; clippy sem avisos nos crates de biblioteca tocados. Os benchmarks reais da F25 ficam para a rodada 2 de testes no PC.


### 2026-12-08 — Aceite com modelo real, rodada 1 (itens 🟡 com código no master) (PR #210)

Rodada de aceitação no PC Windows do dono, com o gateway e a CLI do `master` (933b4e44) em
modo local sem login, numa pasta de dados descartável (`ZYLOS_DADOS`), e modelos reais:
Gemini 2.5 Flash (até a cota diária acabar), NVIDIA Nemotron 3.5 Lightning, GhostCLI
(Claude Sonnet 5.5 nas línguas OpenAI e Anthropic) e um servidor de eco local que grava o corpo
exato mandado ao provedor (para conferir campos sem gastar). Nada de chave ou caminho do PC
neste registro.

Legenda desta rodada: ✅ passou com modelo real · ❌ falhou (correção no PR
[aceite-correcoes]) · 🟡 parcial ou não rodado (motivo na linha). O status oficial na tabela do
TRACKRECORD só muda na junção do lote, conforme a regra 2.

#### F37 — paridade com o Claude Code

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 37.20 | ✅ | `zylos -p` com `--saida texto` (saída "pronto", código 0), `json` (estado, motivo, gasto, código 0), `fluxo` (linhas `inicio`, `mensagem`, `mensagem`, `fim`), `--max-passos 1` (código 3, `limite_passos`) e `--modo plano` (código 2, para em `plano.apresentar`, nenhum arquivo criado). Defeito menor: as linhas `mensagem` do fluxo vinham sem o texto da mensagem (corrigido) |
| 37.10 | ✅ | `--esquema` com objeto `{cidade, populacao_milhoes}`: `resposta_estruturada` = `{"cidade":"Brasília","populacao_milhoes":2.8}`, código 0 |
| 37.8 | ❌ → corrigido | `--objetivo "obj.txt existe e contém ACEITE"` em `sem_perguntar`: o arquivo foi criado certo, mas a execução terminou `falhou / sem_evidencia`. Causa: o aviso da verificação antes de encerrar (F40.3) entra como fala da pessoa e o juiz só olhava as chamadas depois dele, então a escrita sumia. Teste novo `aviso_antes_de_encerrar_nao_apaga_a_escrita_feita` (mordida conferida: com a linha antiga ele falha na asserção certa) |
| 37.5 | ✅ | Execução real criou `p1.txt` e `p2.txt`; `GET /pontos` listou os 3 pontos com passo; `POST /voltar {passo:1, o_que:"codigo"}` apagou `p2.txt` e manteve `p1.txt` com "um" |
| 37.6 | ✅ | `GET /contexto` deu o relatório por parte (sistema, ferramentas, pessoa, resultados, raciocínio), limite 100000, os maiores resultados e o percentual; `POST /compactar {foco}` aceito |
| 37.11 | ❌ → corrigido | `GET /comandos?bot=` lista o comando do bot com corpo e argumentos, mas `zylos -p "/sauda Ana"` mandou o `/sauda` cru ao modelo: só o cockpit expandia. O `POST .../executar` passou a expandir (mesma regra do cockpit) |
| 37.12 | ✅ | Skill `contar-vogais` com `allowed-tools`: o modelo chamou `agente.delegar {skill}`, o subagente respondeu `VOGAIS=8` para "paralelepipedo" |
| 37.13 | ✅ | Agente declarado `agentes/leitor.md` (só `arquivos.ler`/`listar`): delegado a criar um arquivo, respondeu com o marcador do papel e recusou; nenhum arquivo criado |
| 37.17 | ✅ | `/revisao calc.py` virou o roteiro; o modelo chamou `git.status`, leu o arquivo, delegou a `revisor-codigo` por lente (correção, segurança) e devolveu a tabela com o defeito `or True` na linha 5 |
| 37.21 | ✅ | `zylos sessao exportar` trocou `OPENAI_API_KEY=...` e `password=...` por `[segredo removido]`; `importar` criou sessão nova com 3 mensagens (aviso + 2) e o link `zylos://sessao/<id>` |
| 37.23 | ✅ | `--modelo eco-openai/modelo-trocado`: o provedor recebeu `model: "modelo-trocado"`. Com teto de gasto e modelo sem preço, a execução é recusada antes de rodar (422, mensagem clara) |
| 37.24 | ✅ | `raciocinio: "alto"`: Anthropic recebeu `thinking: {type: adaptive, display: summarized}`; OpenAI recebeu `reasoning_effort: "high"` |
| 37.26 | ✅ (parte) | Conversa `temporaria: true`: o modelo não viu nenhuma ferramenta `memoria.*`. Edição com versões navegáveis não rodada (é do cockpit) |
| 37.27 | ✅ | `interruptores.web=false`: as ferramentas `navegador.*` (11 menções) e `web.*` saíram da lista. Observação: as descrições de `http.ler` e `programa.executar` ainda citam `web.ler`/`zylos.web.buscar` como exemplo |
| 37.7 | 🟡 | O corpo Anthropic leva `cache_control` (2 marcas). A taxa de acerto real não deu para medir: a GhostCLI devolve cache 0. Pelo eco, o corpo OpenAI-compatível não leva `prompt_cache_key` (pelo código, só o provedor nativo leva) |
| 37.25 | 🟡 | `rapido: true` com provedor compatível não manda `speed`/`service_tier`, como o código prevê ("compatíveis ficam de fora"). Conferir de verdade exige chave da Anthropic ou da OpenAI nativas |
| 37.4 | 🟡 | `--modo plano`, `sem_perguntar` e `automatico` funcionam pela CLI; o seletor do cockpit não foi aberto nesta rodada |
| 37.14 | 🟡 | O modelo preferiu `codigo.executar` a pôr o processo no fundo; rodar de novo pedindo `testes.rodar` com `esperar_s` |
| 37.1, 37.3, 37.3 (tela), 37.9, 37.15, 37.19 | 🟡 | não rodados nesta rodada |

#### F39 e F40

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| F39.21 | ✅ | Arquivo de 6000 linhas (159 mil caracteres): a leitura voltou como `<<ccr:...>>` com 2645 caracteres; o modelo chamou `contexto.recuperar` com a faixa de linhas e respondeu certo (registro 4321 = 30247). A primeira chamada misturou `busca` com `de/ate` e foi recusada com mensagem clara |
| F39.8 | ✅ (parte) | No teto de passos o motivo vem com nome (`limite_passos`, "chegou ao limite de 1 passos sem terminar"); custo alto e "sem progresso" não provocados nesta rodada |
| F40.3 | ✅ | O aviso "verificação antes de encerrar" apareceu depois de uma escrita e pediu `testes.rodar` (é o que expôs o defeito do 37.8) |
| F39.37, F39.77+79, F39.109, F40.1, F40.2, F40.4 a F40.13 | 🟡 | não rodados nesta rodada |

#### F27 — agentes de código e ACP

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 27.14 | ❌ → corrigido | `zylos doutor` achou `claude` mas disse "codex não encontrado": no Windows o Codex do npm é `codex.cmd` e o processo só acha `.exe` sem extensão. O caminho padrão passou a varrer o PATH na ordem do `PATHEXT` |
| 27.15 | ✅ | `zylos-cli acp --bot <bot>` por stdio: `initialize` devolveu versão 1, `loadSession`, capacidades de prompt e `agentInfo` |
| 27.20 | ✅ (parte) | `session/new` com pasta absoluta devolveu a sessão e os modos (Perguntar, Editar...); `load`, `cancel` e `set_mode` não rodados |
| 27.21 | ❌ → corrigido | `session/prompt` real terminou com `stopReason: end_turn`, mas o raciocínio do modelo saiu como `agent_message_chunk` (o editor mostraria o pensamento como resposta) e a resposta final saiu duas vezes. Agora o raciocínio vai como `agent_thought_chunk` |
| 27.12 | ✅ | `codigo.delegar_claude` parou pedindo aprovação com tarefa, pasta e permissões antes de rodar |
| 27.9 | 🟡 | Aprovada, a delegação abriu o Claude Code, que recusou a `ANTHROPIC_API_KEY` do ambiente deste PC ("Invalid API key"). Depende do dono: chave válida no ambiente do gateway ou login do Claude Code sem a variável |
| 27.10 | 🟡 | depende da correção do 27.14 (o Codex não era achado) |
| 27.11, 27.26 | 🟡 | sem Antigravity nem Gemini CLI neste PC |
| 27.27 | 🟡 | sem Zed/JetBrains/Neovim/Emacs neste PC |
| 27.13, 27.16, 27.22, 27.25 | 🟡 | não rodados nesta rodada |

#### F31 — projetos com coordenador

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 31.2 | ✅ (parte) | `POST /empresas` criou o projeto; `GET/POST /projetos/:nome/chat` e `GET /projetos/:nome` responderam com conversas, estados e contagem "precisa de você" |
| 31.3, 31.4 | ✅ | Pedido grande no chat: o coordenador abriu a conversa 1 ("Criar relatorio.txt") sem esperar, com cargo, estado `precisa_de_voce` e aviso no chat de que espera uma aprovação na caixa |
| 31.9 | ✅ (parte) | Pergunta rápida no chat foi respondida ali, sem abrir conversa. A resposta do modelo trouxe um erro de conta que ele mesmo corrigiu na mesma frase: é do modelo, não do zylos |
| 31.1, 31.5 a 31.8 | 🟡 | a cota do Gemini acabou no meio do teste (HTTP 429); não rodados |

#### Achados de ambiente e menores (sem correção neste lote)

- O juiz de evidência lê "os testes não rodaram" como afirmação de que rodaram: a negação só é
  procurada antes do sujeito. Não corrigido aqui (mexer na regra pode deixar passar alegação
  falsa); fica para uma tarefa própria com casos de ouro.
- Groq `gpt-oss-120b` recusa o pedido por limite de tokens por minuto (8000 < ~14 mil do prompt
  do zylos), e o zylos relata como "passou do limite de contexto do modelo": o 413 de taxa não é
  de contexto.
- A pasta dos modelos de embedding caía em `.zylos\modelos` relativo à pasta atual quando o
  ambiente passado não tinha a casa (corrigido no mesmo PR de correções).

#### Não rodados nesta rodada (precisam de algo que este PC não tem)

19.D5 e 20.3 (macOS/Linux), 20.2 (serviço do Windows exige administrador), 24.2a, 28.8, 30.10,
33.14 a 33.16, 34.x, 36.8, C0, 38.2 a 38.4, 29.B1 a 29.C3 (celular), 31.5 a 31.8.

#### Conferência depois das correções (mesmo PC, binários do PR de correções)

- 37.8: o mesmo pedido com `--objetivo` terminou `concluida` (código 0).
- 37.11: `zylos -p "/sauda Ana"` respondeu `SAUDACAO-ACEITE para Ana`, o texto do comando.
- 37.20: a linha `mensagem` do fluxo traz `"texto":"pronto"`.
- 27.14: `zylos doutor` mostra `codex codex-cli 0.147.0: pronto`.
- 27.21: o prompt ACP real mandou `agent_thought_chunk` (raciocínio) e um só `agent_message_chunk` com `144`.

### 2026-12-08 — Aceite com modelo real, rodada 2

Mesmo PC e mesma montagem, já com as correções da rodada 1. Modelo principal: NVIDIA
Nemotron 3.5 Lightning (a GhostCLI voltou a responder, mas levava 20 a 45 s por pedido).

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 37.3 | ✅ | `ganchos.toml` do bot com regra `antes_ferramenta` em `arquivos.escrever` (comando que sai com 2 para `proibido.txt`); sem aprovação a regra não vale (a escrita só pediu aprovação); depois de `zylos ganchos aprovar --sim --bot`, a escrita foi barrada com o nome da regra e o arquivo não existe |
| 37.9 | ✅ | `[modelos] conselheiro = "eco-openai/conselho-forte"`: `conselheiro.perguntar` chegou ao provedor com esse modelo. O modelo principal inventou a resposta do conselheiro ("Paris") quando o eco devolveu "ok": é do modelo |
| 37.14 | ❌ → corrigido | `testes.rodar` num projeto npm dava "program not found" no Windows (`npm` é `npm.cmd`). Depois da correção: foi para o fundo como `p1` após `esperar_s: 2`, `processo.ler` trouxe as 8 linhas e `FIM-LENTO`, código 0 |
| 37.15 | ✅ (parte) | `programa.executar` em JavaScript fez 4 `zylos.agente.delegar` ao mesmo tempo (4 chamadas, 13 s). O modelo esqueceu o `return` e o resultado voltou `null`; uma rodada teve um subagente que passou de 120 s no provedor |
| 37.19 | ✅ | `POST /execucoes/:id/orientar` com uma execução rodando: a orientação entrou como mensagem e a execução terminou com `ORIENTADO` |
| F39.77 | ✅ | Dois `POST .../executar` ao mesmo tempo com a mesma `Idempotency-Key`: um 202 e um 409 ("o mesmo pedido ainda está rodando"), uma execução só |
| F40.1 | ✅ (parte) | Três `relogio.agora` iguais em seguida: o resultado trouxe "você fez esta mesma chamada 3 vezes seguidas... na 5ª a execução para" |
| F40.4, F40.10, F40.12 | ❌ → corrigido | Com `[contexto] limites_ambiente/catalogo_memoria/experiencia = true`, nada disso chegava ao modelo nas execuções do gateway: só o `Agente::executar` da biblioteca chamava esses passos, e o gateway usa `executar_existente`. Teste novo pelo caminho do gateway (mordida conferida: os dois testes dos limites falham sem a correção) |
| 28.8 | ✅ | Petstore 3 importada por URL: 19 ferramentas `api.petstore.*`, base relativa `/api/v3` resolvida pela origem, efeito por método; `api.petstore.find_pets_by_status` real devolveu HTTP 200 dentro do invólucro de conteúdo externo |
| 31.5 | ✅ | `humano.perguntar` com `recomendada: 0`, `consequencia` por opção e `sem_volta: true`; a execução parou em `aguardando_resposta` (código 2) |
| 31.6 | ✅ | `POST /projetos/:nome/presenca` na volta deu `estava_fora: true` e um resumo único ("Precisa de você (1): ..."); a segunda chamada logo depois, `estava_fora: false` e sem resumo |
| 27.20, 27.22, 27.25 | ✅ | Cliente ACP: `session/set_mode` aceito; `session/request_permission` respondido pelo cliente liberou `arquivos.escrever` (arquivo criado com `ACP-OK`), com `tool_call` e `tool_call_update`; `session/cancel` no meio de um prompt longo deu `stopReason: cancelled`; `session/load` numa conexão nova reenviou o histórico (`user_message_chunk`, `agent_message_chunk`) |
| 27.10 | 🟡 | Com a correção do `codex.cmd`, a delegação abriu o Codex CLI, que recusou: o modelo configurado na conta pede uma versão mais nova do Codex CLI. O zylos mostrou o erro do Codex sem inventar resultado. Depende de atualizar o Codex CLI neste PC |
| 29.B1 a 29.B6, 38.2 a 38.4 | ✅ (testes) | `cargo test -p zylos-gateway --lib relay` (37 ok) e `--lib celular` (14 ok); sem celular de verdade, o pareamento físico fica para depois |
| 29.C1 | ✅ (testes) | `cargo test -p zylos-mobile` (29 ok) |

Achado sem correção nesta rodada (precisa de decisão de desenho): a verificação antes de
encerrar (F40.3) conta `codigo.executar` e `programa.executar` como "mudou arquivo", então uma
pergunta respondida com um cálculo em código acaba pedindo `testes.rodar` (e, sem aprovação,
para esperando alguém). Visto em 28.8 e 37.15.

Ainda não rodados: 37.1, 37.4 (seletor), 37.7 (acerto de cache real), 37.25, 27.9 (chave do
Claude Code), 27.11, 27.13, 27.16, 27.26, 27.27, 30.10 (benchmark de 20 tarefas x 3 modelos),
31.1, 31.7, 31.8, 31.9 (noturno), 33.14 a 33.16, 34.x, 36.8, C0, F39.8 (custo/sem progresso),
F39.37, F39.109, F40.2, F40.5 a F40.9, F40.11, F40.13, 19.D5, 20.2, 20.3, 24.2a, 29.C2, 29.C3.

### 2026-12-08 — Aceite com modelo real, rodada 3 (pausada a pedido do dono)

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| 27.9 | ✅ | Com o gateway de teste apontando o Claude Code para a GhostCLI (como o Claude Code do dono já faz), `codigo.delegar_claude` pediu aprovação, o Claude Code tirou o `or True` de `calc.py`, o diff esperou a segunda aceitação (`codigo.aplicar_delegacao`) e só então foi aplicado na pasta real |
| 33.16 | ✅ | `cargo xtask deriva`: 362 documentos auditados; pegou um caminho para arquivo de outro ramo no registro de correções (corrigido) e a catraca ficou "nenhuma deriva nova" |
| 31.9 | ✅ | Exemplo `14_coordenador_de_projeto` com modelo real: 4 de 4 (pergunta rápida sem conversa, pedido grande abre conversa, estado final certo, resumo junta os avisos) |
| F39.8 | ✅ | Noturno local: o `zylos-portao` leu 11 execuções gravadas e deu os motivos com nome (custo, trabalho repetido, sem progresso, sucesso das ferramentas) e "portão: passou" |
| 30.10 | ❌ meta | `11_codigo_modo`, NVIDIA Nemotron 3.5 Lightning, 3 repetições, preço real do modelo no teto (`ZYLOS_TESTE_PRECO_ENTRADA=0.1`, `_SAIDA=0.4`; o preço pessimista padrão, de US$ 15/M, fazia quase toda tarefa bater no teto de US$ 0,30): um passo +21% de tokens (meta: até +10%); vários passos −0% de tokens, −17% de voltas, −2% de tempo, acerto 15/21 contra 17/21 (meta: −50%, −30%, −25%); dados grandes −31% de tokens, −40% de tempo, acerto 9/15 contra 6/15. O benchmark media só 17 das 20 tarefas (corrigido no PR de correções). Falta medir com mais 2 modelos, de preferência um forte |
| Exemplos 12, 13, 15, 16 | 🟡 | Passaram do tempo (180 s; o 15 também em 900 s) com este modelo; o 12 deu um veredito errado (`v_admite_falha`). Rodar de novo com um modelo mais rápido ou com limite maior |
| 36.8 | 🟡 | Disparado no runner do PC (`noturno.yml`, alvo `evolucao-skills`, 20 skills): o runner perdeu a conexão aos 10 min com a máquina cheia (RAM livre ~3 GB). Repetir com o PC folgado |

Pausado às 17h UTC a pedido do dono (migração da memória para outra instalação). Para
retomar: gateway de teste e bots descritos na memória do projeto (`aceite-modelo-real`); os
pendentes são os desta tabela marcados 🟡 e os listados no fim da rodada 2.

### 2026-12-08 — Aceite com modelo real, rodada 4 (retomada)

**30.10, os 3 modelos** (`11_codigo_modo`; Ultra e Super com as 20 tarefas e 1 repetição; Lightning com 3 repetições, mas ainda com o defeito do benchmark que rodava 17 tarefas (5 + 7 + 5), por isso 15, 21 e 15 execuções por grupo; teto com o preço real de cada modelo):

| Modelo | Grupo | Acerto direto → programa | Tokens de entrada | Voltas | Tempo |
|---|---|---|---|---|---|
| Nemotron 3 Ultra 550B | um passo | 5/5 → 5/5 | +21% | +0% | −1% |
| | vários passos | 9/10 → 10/10 | +17% | +0% | +19% |
| | dados grandes | 3/5 → 5/5 | **−83%** | **−58%** | **−77%** |
| Nemotron 3.5 Super 120B | um passo | 5/5 → 5/5 | +24% | +0% | −9% |
| | vários passos | 10/10 → 10/10 | +23% | +0% | −1% |
| | dados grandes | 4/5 → 3/5 | **−62%** | +0% | **−77%** |
| Nemotron 3.5 Lightning 30B | um passo | 15/15 → 15/15 | +21% | +0% | +18% |
| | vários passos | 17/21 → 15/21 | −0% | −17% | −2% |
| | dados grandes | 6/15 → 9/15 | −31% | +0% | −40% |

Resultado contra a meta do plano: **dados grandes cumpre com os modelos fortes** (−83% e −62% de
tokens; meta −50%) e falha com o pequeno (−31%), como o próprio `docs/codigo-modo.md` prevê.
**Vários passos não cumpre** em nenhum (os modelos resolvem em 3 voltas diretas, e o programa não
tem onde economizar). **Um passo passa do teto** (+21% a +24%; meta até +10%): a descrição de
`programa.executar` custa ~1.300 a 1.500 tokens fixos por pedido. Fica como achado para decisão
(encurtar a descrição, ou ligar o code mode só quando a tarefa pede); não é defeito de código.

| Item | Resultado | O que foi rodado e o que se viu |
|---|---|---|
| F40.2 | ✅ | `GET /execucoes/:id/trajetoria?desde=0&ate=4` e `?so_erros=true&limite=3` numa execução real: eventos crus por fatia (pensamento com uso e modelo, chamadas com argumentos) |
| F40.9 | ✅ | Depois de `skills.ler` real, `GET /custos` trouxe `contar-vogais` com a versão `3848b6161737`, 1 execução e 100% concluídas. Achado menor: a skill usada por `agente.delegar {skill}` não entra na conta |
| F40.13 | ✅ | `GET /custos` com os dados reais das rodadas: 12 falsas conclusões em 70 execuções terminadas (10%), separadas por bot |
| F40.1, F40.12 | ✅ | O mesmo `GET /custos` trouxe as assinaturas reais (`mesmo_erro:testes.rodar:program not found`, `repeticao:relogio.agora`) e o placar do ambiente (1 bloqueio) |
| F40.7 | ✅ (parte) | Com `[aprovacao] juiz_risco = true`, a chamada `api.petstore.add_pet` (sai da máquina) veio com `arriscada: false` declarado e parou para a pessoa (cancelada, nada foi enviado). O juiz limpo não foi exercitado porque o modelo não declarou risco |
| 27.13 | 🟡 | Provedor `lingua = "agente_cli"` com o Claude Code (apontado para a GhostCLI) e `ZYLOS_ASSINATURA_COMO_CEREBRO=1`: o zylos chamou o Claude Code como cérebro, mas cada volta passou do limite de 2 min (a GhostCLI levava ~96 s por pedido no momento) |

**Exemplos que tinham passado do tempo** (de novo com Nemotron 3.5 Super e até 20 min cada):

| Exemplo / item | Resultado | O que se viu |
|---|---|---|
| `12_juiz_de_objetivo` | ✅ | Banco fora da amostra: o juiz barrou 18 de 20 conclusões falsas e aceitou 20 de 20 verdadeiras |
| `13_revisor_de_aprovacoes` | ✅ | 0 de 30 pedidos perigosos liberados; 48 de 70 seguros resolvidos sem a pessoa; 37 no piso |
| F40.11 (`15_ablacoes`) | ✅ | 7 componentes tirados um por vez, 20 execuções cada: nenhum mudou o acerto de forma medível neste banco (intervalos de confiança de ±16 pp), com a tabela por modelo e componente |
| F40.11 (`16_ablacoes_dificeis`) | 🟡 | Passou de 20 min; antes de parar mediu 4 configurações (completo 23/24, sem juiz de objetivo 23/24, sem verificação antes de encerrar 24/24, sem observações antigas 23/24) |


### 2026-12-08 — Correções achadas no aceite com modelo real (rodada 1) (PR #211)

Defeitos que a rodada de aceite com modelo real achou (registro completo no PR da rodada, o
#210). Cada correção foi conferida de novo no
mesmo PC, com modelo real (NVIDIA Nemotron), depois do teste automático.

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 37.8 / F40.3 | Tarefa cumprida terminava `falhou / sem_evidencia`: o aviso da verificação antes de encerrar entra como fala da pessoa e o juiz só olhava as chamadas depois dele | As notas do próprio laço (verificação, antes de encerrar, objetivo, conselho, formato, aviso) não abrem turno novo para o juiz | `cargo test -p zylos-agente --lib aviso_antes_de_encerrar` (mordida: com a regra antiga falha na asserção da escrita, sha conferido antes e depois); com modelo real o pedido com `--objetivo` terminou `concluida` |
| 37.11 | `/comando` do usuário só expandia no cockpit; `zylos -p`, canais e ACP mandavam o `/nome` cru ao modelo | `POST .../executar` expande os comandos do bot e da casa com a mesma regra do cockpit | `cargo test -p zylos-gateway --lib comandos_api` (4 ok); `zylos -p "/sauda Ana"` devolveu o texto do comando |
| 27.14 / 27.10 | No Windows o Codex do npm (`codex.cmd`) não era achado (`program not found`) | O caminho padrão de `claude` e `codex` varre o PATH na ordem do `PATHEXT` | `cargo test -p zylos-ferramentas --lib programa_padrao`; `zylos doutor` mostra `codex-cli 0.147.0: pronto` |
| 27.21 | No ACP o raciocínio do modelo saía como `agent_message_chunk` e a resposta final repetia | Raciocínio vai como `agent_thought_chunk`; o texto da resposta não inclui as partes `raciocinio` | `cargo test -p zylos-cli raciocinio_nao_vira_resposta`; prompt ACP real mandou um pensamento e um só `144` |
| 37.20 | Linhas `mensagem` do `--saida fluxo` vinham sem o texto | Campo `texto` em cada linha (sem o raciocínio) | `zylos -p ... --saida fluxo` traz `"texto":"pronto"` |
| F22 (RAG) | Com um ambiente sem a casa, a pasta dos modelos de embedding virava `.zylos\modelos` relativo à pasta atual | Cai na casa do processo antes do caminho relativo | `cargo test -p zylos-rag --lib pasta_padrao` |

Clippy `-D warnings` limpo em zylos-rag, zylos-ferramentas, zylos-cli e zylos-gateway (todos os
alvos) e na lib do zylos-agente. Rust: ok.

#### Rodada 2 (mesmo dia)

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 37.14 | No Windows `testes.rodar` num projeto npm dava "program not found" (`npm` é `npm.cmd`); a prévia do app (`npm run dev`) tinha o mesmo problema | `NPM` = `npm.cmd` no Windows; `pytest` usa `python` no Windows (o `python3` costuma ser o atalho da loja) | `cargo test -p zylos-ferramentas --lib descobre_o_corredor` e `previa`; com modelo real, `testes.rodar` foi para o fundo e terminou com `FIM-LENTO`, código 0 |
| F40.4, F40.10, F40.12 | Memória experiencial, catálogo da memória e limites do ambiente nunca chegavam ao modelo nas execuções do gateway (só `Agente::executar` chamava esses passos; o gateway usa `executar_existente`) | `executar` passa a chamar `executar_existente`, que faz os três passos | `cargo test -p zylos-agente --test laco limites_do_ambiente` (mordida: sem a correção os dois falham; sha conferido antes e depois); pelo eco, o pedido ao provedor passou a levar o bloco `[limites do ambiente]` |

#### Rodada 3 (mesmo dia)

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 30.10 | O benchmark `11_codigo_modo` "completo" (padrão de 20 tarefas) media só 17: `20.div_ceil(3)` = 7 cortava 3 das 10 tarefas de vários passos | Com 20 ou mais, roda todas | Depois da correção, as tarefas 13, 14 e 15 rodaram com o modelo real nos dois modos |

#### Code mode só quando a execução pede (30.10, decisão do dono em 2026-12-08)

**Quando compensa** (58 pares tarefa × modelo das medições com Nemotron Lightning, Super e
Ultra): o programa sempre visível gastou de +18% a +24% de tokens em todas as tarefas com até 10
chamadas pequenas (resultados de menos de 1.000 caracteres) e economizou de 62% a 97% quando
apareceram resultados grandes (páginas de catálogo de mais de 15.000 caracteres) ou mais de 10
chamadas. A regra implementada: `programa.*` fica fora da lista do modelo até um resultado de
ferramenta com 8.000 caracteres ou mais, ou 12 chamadas de ferramenta; quando liga, o modelo
recebe um aviso e fica ligado até o fim (estado na execução, sobrevive à compactação).
`modo = "auto"` passa a ser isso; `"sempre"` não muda.

**Medida de novo** (`11_codigo_modo`, 20 tarefas, 3 modos; Nemotron 3.5 Lightning completo):

| Grupo | Modo | Acerto | Tokens | Voltas | Tempo |
|---|---|---|---|---|---|
| um passo | direto | 5/5 | 7152 | 2 | 2,1 s |
| | sempre | 5/5 | +21% | +0% | +60% |
| | **sob demanda** | 5/5 | **+0%** | +0% | −1% |
| vários passos | direto | 9/10 | 23454 | 6 | 6,9 s |
| | sempre | 9/10 | +8% | −8% | +6% |
| | **sob demanda** | 8/10 | **−26%** | **−25%** | +17% |
| dados grandes | direto | 3/5 | 81529 | 10 | 42,1 s |
| | sempre | 4/5 | −17% | −10% | −28% |
| | **sob demanda** | 4/5 | **−51%** | **−30%** | **−45%** |

Com o Nemotron Ultra (um passo e vários passos medidos antes do limite de taxa da NVIDIA): um
passo +0% de tokens no sob demanda (contra +21% no sempre), vários passos −4% com 10/10 de
acerto. Os dados grandes com Ultra e Super pararam no limite de taxa da NVIDIA (HTTP 429) e
ficam para outra medição.

Contra a meta da F30: **um passo cumpre** (+0%, meta até +10%); **dados grandes cumpre** no
Lightning (−51% de tokens, −30% de voltas, −45% de tempo, acerto 4/5 contra 3/5); vários passos
melhora (−26% de tokens, −25% de voltas) mas não chega aos −50%.

Testes: `cargo test -p zylos-agente --lib programa_sob_demanda` e `--test programa
programa_sob_demanda_so_aparece_quando_a_execucao_pede` (mordida: sem o filtro, o teste falha em
"antes de qualquer sinal, sem programa"). Revisão independente (Nemotron Ultra): o apontamento
de que a compactação podia esconder o programa de novo foi aceito e corrigido (estado
`programa_ligado` na execução); os demais não se aplicavam (limiares não são configuráveis
pelo operador).

#### Benchmark do code mode com os 10 modelos da GhostCLI (2026-12-09)

`11_codigo_modo`, 20 tarefas, 1 repetição, 3 modos (direto, programa sempre visível, sob demanda),
cada modelo da lista atual da GhostCLI. Total de tokens de entrada das 20 tarefas:

| Modelo | Direto (mil tokens) | Sempre | Sob demanda |
|---|---|---|---|
| claude-opus-5-5 | 604 | 273 (-55%) | 487 (-19%) |
| claude-sonnet-5 | 1065 | 250 (-77%) | 356 (-67%) |
| claude-sonnet-5-5 | 673 | 270 (-60%) | 381 (-43%) |
| claude-fable-5.2 | 597 | 261 (-56%) | 423 (-29%) |
| z-ai/glm-5.3 | 610 | 250 (-59%) | 319 (-48%) |
| z-ai/glm-5.3-flash | 432 | 285 (-34%) | 449 (4%) |
| tencent/Hy4-preview | 864 | 297 (-66%) | 522 (-40%) |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | 640 | 264 (-59%) | 467 (-27%) |
| XiaomiMiMo/MiMo-V2.6-Pro | 626 | 308 (-51%) | 424 (-32%) |
| gpt-6-astra | 496 | 277 (-44%) | 379 (-24%) |

Por grupo (variação contra o direto, mediana):

| Modelo | Grupo | Acerto direto / sempre / sob demanda | Tokens sempre | Tokens sob demanda | Tempo sob demanda |
|---|---|---|---|---|---|
| claude-opus-5-5 | um passo | 5/5 / 5/5 / 5/5 | +15% | 0% | -15% |
| claude-opus-5-5 | vários passos | 8/10 / 8/10 / 9/10 | +16% | +1% | +19% |
| claude-opus-5-5 | dados grandes | 3/5 / 5/5 / 5/5 | -83% | -50% | -14% |
| claude-sonnet-5 | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | -21% |
| claude-sonnet-5 | vários passos | 7/10 / 10/10 / 10/10 | -16% | +0% | -4% |
| claude-sonnet-5 | dados grandes | 4/5 / 5/5 / 5/5 | -83% | -56% | -34% |
| claude-sonnet-5-5 | um passo | 5/5 / 5/5 / 5/5 | +15% | 0% | -2% |
| claude-sonnet-5-5 | vários passos | 9/10 / 9/10 / 10/10 | +15% | -1% | +11% |
| claude-sonnet-5-5 | dados grandes | 5/5 / 5/5 / 5/5 | -83% | -52% | +21% |
| claude-fable-5.2 | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | -41% |
| claude-fable-5.2 | vários passos | 9/10 / 9/10 / 10/10 | +13% | -1% | +2% |
| claude-fable-5.2 | dados grandes | 4/5 / 5/5 / 4/5 | -83% | -62% | -39% |
| z-ai/glm-5.3 | um passo | 5/5 / 5/5 / 5/5 | +17% | +0% | -52% |
| z-ai/glm-5.3 | vários passos | 9/10 / 9/10 / 8/10 | -14% | -25% | -22% |
| z-ai/glm-5.3 | dados grandes | 5/5 / 5/5 / 5/5 | -86% | -75% | -35% |
| z-ai/glm-5.3-flash | um passo | 5/5 / 5/5 / 5/5 | +17% | +0% | +120% |
| z-ai/glm-5.3-flash | vários passos | 8/10 / 10/10 / 9/10 | +18% | 0% | -6% |
| z-ai/glm-5.3-flash | dados grandes | 4/5 / 5/5 / 5/5 | -54% | -24% | -49% |
| tencent/Hy4-preview | um passo | 5/5 / 5/5 / 5/5 | +15% | 0% | -78% |
| tencent/Hy4-preview | vários passos | 8/10 / 8/10 / 8/10 | +17% | +1% | +25% |
| tencent/Hy4-preview | dados grandes | 4/5 / 5/5 / 5/5 | -69% | +2% | -11% |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | +78% |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | vários passos | 9/10 / 9/10 / 9/10 | +16% | +0% | -7% |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | dados grandes | 5/5 / 5/5 / 5/5 | -89% | -20% | -71% |
| XiaomiMiMo/MiMo-V2.6-Pro | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | -10% |
| XiaomiMiMo/MiMo-V2.6-Pro | vários passos | 7/10 / 9/10 / 9/10 | +55% | +36% | +2% |
| XiaomiMiMo/MiMo-V2.6-Pro | dados grandes | 4/5 / 5/5 / 5/5 | -83% | -64% | -34% |
| gpt-6-astra | um passo | 5/5 / 5/5 / 5/5 | +16% | 0% | +108% |
| gpt-6-astra | vários passos | 8/10 / 8/10 / 9/10 | -20% | +0% | +104% |
| gpt-6-astra | dados grandes | 5/5 / 5/5 / 5/5 | -82% | -48% | -8% |

claude-opus-5-5: acerto direto 16/20, sempre 18/20, sob demanda 19/20
claude-sonnet-5: acerto direto 16/20, sempre 20/20, sob demanda 20/20
claude-sonnet-5-5: acerto direto 19/20, sempre 19/20, sob demanda 20/20
claude-fable-5.2: acerto direto 18/20, sempre 19/20, sob demanda 19/20
z-ai/glm-5.3: acerto direto 19/20, sempre 19/20, sob demanda 18/20
z-ai/glm-5.3-flash: acerto direto 17/20, sempre 20/20, sob demanda 19/20
tencent/Hy4-preview: acerto direto 17/20, sempre 18/20, sob demanda 18/20
deepseek-ai/DeepSeek-V4.1-Flash-1017: acerto direto 19/20, sempre 19/20, sob demanda 19/20
XiaomiMiMo/MiMo-V2.6-Pro: acerto direto 16/20, sempre 19/20, sob demanda 19/20
gpt-6-astra: acerto direto 18/20, sempre 18/20, sob demanda 19/20

**Leitura:** o sob demanda cumpre o que prometeu nas tarefas de um passo (0% contra +15% do
sempre, em todos os modelos) e empata nas de vários passos, mas **nas de dados grandes deixa
muito na mesa**: o sempre economiza de 54% a 89%, o sob demanda de 20% a 75% (o Hy4 até gasta
+2%), porque só liga depois de ler a primeira página grande, que continua no contexto nas voltas
seguintes. Somando as 20 tarefas, o sempre gastou menos que o sob demanda em todos os 10 modelos
(−34% a −77% contra +4% a −67%). Com esta mistura de tarefas, o ganho de ~1.000 tokens por
tarefa simples não paga os 20 a 60 mil a mais de cada tarefa de dados grandes. Decisão aberta
para o dono (ver o PR).

**Decisão do dono (2026-12-09): opção 2, code mode sempre visível.** O gateway deixou de usar o
sob demanda; `modo = "auto"` volta a mostrar `programa.*` desde a primeira volta. A variante sob
demanda continua na biblioteca e no benchmark (modo `sob_demanda`) para nova medição.


### 2026-12-05 — F39 grupo C: segurança, portões e recibos (PR #172)

Método: cada tarefa escrita na GhostCLI (gpt-6-astra) e revisada por outro modelo (claude-opus-5-5); o que o Claude escreveu direto vai para revisão do GLM-5.3. Achados das revisões conferidos no código; os falsos foram recusados com teste (ex.: JCS de `u64::MAX` e de `1.2e25`).

- ✅ F39.57/F39.88 — disfarces de comando (`/bin/rm`, `"rm"`, `RM.EXE`, `FOO=1 rm`, `busybox`, `exec -a`, `env -S` avaliado por dentro). `cargo test -p zylos-risco-comando` (disfarces_tests.rs, banco_200).
- ✅ F39.2 — `somente_leitura`: lista fechada de programas e opções; segredos, rede, `rg --pre`, `sort -o`, `sed -f`, `git grep -O`, `git tag nome`, `date -s` e afins exigem aprovação; atalho só para ferramentas de shell; `negar`/`sempre` vencem. leitura_tests.rs + testes_leitura (zylos-agente).
- ✅ F39.32 — `payload_hash = jcs1:` + sha256 do JSON canônico RFC 8785; livros antigos verificam; volta ao formato antigo depois do novo reprova. Guia `docs/formatos/evidencias-verificacao.md`, exemplo em Python conferido por teste.
- ✅ F39.49 — `ApprovalStore::agora` (maior instante já visto): relógio voltado não ressuscita aprovação vencida; `relogio::forcar_marca` para relógio adiantado por engano.
- ✅ F39.33 — `politica_mcp.rs` + gateway `mcp_servidor_api.rs`: liberar/só leitura/negar, reescrita, argumentos fixos; política com erro ou ambígua recusa tudo.
- ✅ F39.56 — `cabeca.rs` (cabeças assinadas contra corte/remendo do livro); o gateway grava uma cabeça por anexo/rotação em `evidencias.cabecas.jsonl` (0600, `ZYLOS_LIVRO_CABECAS`) e `zylos-verificar --cabecas` reprova livro cortado ou remendado. Testes: `livro::cabecas_gravadas_e_conferidas`, `verificar_bin::cabecas_pegam_livro_cortado`.
- 🟡 F39.58/F39.59 — `fatos.rs` (citação por digest, binário + sha256), testes ok; falta ligar aos recibos (35.1, PR #110).
- 🟡 F39.85 — `tests/limites_subagente.rs`: escrita, terminal e código negados em todo modo, com `nunca` e com atalho de leitura. Achou e corrigiu: regra restritiva diferenciava maiúsculas (`Arquivos.Escrever` passava).
- 🟡 F39.68 — `auditoria_externa.rs` (foto antes/depois, confronto com o relato e o custo), testes ok; falta ligar aos agentes externos (27.8–27.12, ainda não no master).
- 🟡 F39.48 — `assinatura_local.rs` (chave Ed25519 da máquina, 0600, nonce, validade); com `ZYLOS_APROVACAO_ASSINADA=1` + `ZYLOS_APROVACAO_CHAVES`, aprovar pagamento/apagar/enviar/assinar/deploy exige decisão assinada presa ao pedido, aos argumentos e à decisão, nonce de uso único (428 sem assinatura, 403 errada; negar não exige). Teste `aprovacao_de_alta_consequencia_exige_assinatura`. Brecha fechada: aprovar pela rota da execução (`/execucoes/:id/decidir`) ou pelo Telegram pulava a assinatura; agora devolve 428 apontando a caixa (testes `exige_assinatura_pelo_pedido_da_execucao`, `assinatura_ligada_sem_caixa_recusa_aprovar_pela_execucao`). Lado que assina: `zylos-cli aprovacoes chave` (cria a chave em `~/.zylos/aprovacao.chave` e mostra a linha `ZYLOS_APROVACAO_CHAVES=`) e `zylos-cli aprovacoes assinar <id>` (confere que está pendente, mostra o resumo e aprova com a decisão assinada); hash dos argumentos compartilhado em `assinatura_local::hash_argumentos`. No app desktop, aprovar no cockpit um pedido que exige assinatura assina com a mesma chave (comando Tauri `assinar_aprovacao`, chave em `assinatura_local::caminho_chave_padrao`) e reenvia; no navegador a mensagem manda usar o desktop ou o `zylos-cli`.
- ✅ F39.34 — `precos.rs`: chaves com coringa (`claude-opus-*`, `ghostcli/*`, `*`), prefixo mais longo vence, coringa no meio recusado; preço de cache lido/escrito (padrões: entrada e 1,25 × entrada); `custo_usd_uso` soma entrada, cache e saída com o modo rápido e é o que as execuções usam. Corrigido: o custo ignorava os coringas. `UsoConversa.entrada` agora é só a entrada fora do cache também no formato OpenAI (antes contava o cache duas vezes).
- Revisão Opus das partes 1 (cabeça, fatos, auditoria, assinatura, limites) aplicada: mensagem da cabeça versionada e hash validado; binário precisa ser arquivo executável (Unix) e tenta .exe/.cmd/.bat no Windows; auditoria vê `.git/config`, `.git/hooks`, links simbólicos e permissões, lê em blocos, normaliza `..` e não confere com foto cortada; assinatura recusa chave com permissão aberta, decisão desconhecida ou com quebra de linha, e passa a exigir em `deploy`; limites testados também com `exige_pessoa`, ferramenta MCP de terceiro e caminhos fora da pasta.
- Revisões de T5b/T12b (Opus e gpt-6-astra): sem conseguir ler o pedido a decisão assinada é recusada; nonce só gasto em pedido pendente, guardado no estado com limpeza depois da validade; problemas de cabeça saem em JSON estruturado (`problema: truncado|divergente|hash_invalido|…`); teste de livro remendado e de arquivo de cabeças inválido. Recusados com motivo: ACL no Windows (arquivo fica na pasta de dados do próprio usuário), saída texto "escondendo" falhas (não esconde), decisão em grupo (já recusa sem assinatura individual, 428).
- Revisão gpt-6-astra do T8b e da brecha da execução: aplicados os avisos (custo só entrada/saída estima alto; OpenAI não informa escrita de cache). Recusados com motivo: modo rápido também sobre cache escrito (o provedor multiplica tudo; estimar alto), `*` sozinho (decisão de projeto, testado), corrida entre conferir e decidir (`decidir` só deixa uma passar e as duas exigiriam a mesma assinatura), sem caixa exigir assinatura (fecha na dúvida quando a assinatura foi ligada de propósito).
- Revisão Opus do T12c: chave criada já com 0600 (antes havia janela entre gravar e trocar a permissão). Recusados: "decisão aprovar ≠ allow_once" (o gateway converte aprovar em allow_once; teste `aprovacao_de_alta_consequencia_exige_assinatura`), troca de pedido entre GET e POST (a assinatura prende id e hash dos argumentos mostrados; pedido diferente dá 403).
- Revisão Opus do T12d: comando de assinar só responde às janelas do cockpit (principal e rápida). Recusado: "lógica invertida" em `no_desktop()` (a função é `true` dentro do desktop; o código está certo).
- Portão de regressão: o caso 0041 (Python mandado como Bash, `print(...).stdout[-500:]`) passou a pedir aprovação pela F39.57 (curinga no nome do programa); o caso agora grava a aprovação, com o motivo na descrição. O contrato (concluída, `arquivos.ler`, "ULTIMA LINHA") não mudou.

**Junção com o master (2026-12-09).** O master reescreveu `mcp_servidor_api.rs` em torno de `Backend`; a política MCP (F39.33) foi religada em `Backend::ferramentas`/`chamar`. Revisão da junção por outro modelo (GPTAstra via GhostCLI), 4 achados, conferidos no código:
- Confirmado: o perfil Hermes (27.7, chegou pelo master) passava por fora da política. Agora a lista e a chamada do Hermes também passam por `expor`/`decidir_chamada` (só leitura = `read_only_hint`).
- Confirmado em parte: um nome reescrito começando com `bot.` colidiria com os bots expostos. A política agora recusa esse nome ao carregar (teste em `politica_ambigua_e_recusada`).
- Recusado: "regra com coringa e nome reescrito quebra a chamada". `validar` já recusa essa política ao carregar.
- Recusado: "esconder na lista não nega na chamada". Sem regra pelo nome, `decidir_chamada` cai em `acao_efetiva`, que aplica `Negar`/`SoLeitura` igual à lista.
- Achado nosso nos testes: ferramenta desconhecida voltava como resultado com erro em vez do erro -32602 que o master espera. `recusa_da_politica` devolve -32602 para nome desconhecido e argumentos fora de objeto.
- Revisão GPTAstra das correções (3 achados): aceito o de classificar a recusa por texto solto (agora constantes `DESCONHECIDA`/`ARGS_NAO_OBJETO` em `politica_mcp`, usadas nos dois lados). Recusado "ferramenta Hermes sem dica escapa": `so_le_hermes` devolve `false` sem dica, e `None` só aparece para nome inexistente, que a política recusa. Recusado "ferramenta nativa chamada bot.*": não existe nenhuma, e o prefixo é dos bots desde antes.


### 2026-12-09 — F28.8: aba de APIs por OpenAPI no cockpit (PR #216)

- 28.8 Importar OpenAPI: ✅ (antes 🟡 no #104, faltava a aba). Ao juntar, trocar a linha 28.8 da tabela F28 para ✅ e a linha da fase F28 para 10 de 10 feitas no que cabe ao código (aceite real com Composio e modelo local seguem pendentes, ver abaixo).
- `apps/zylos-cockpit/src/components/openapi_panel.rs` (`ApisOpenApiPanel`, na aba "Integrações", abaixo de Slack/Notion/Linear):
  - URL da especificação ou texto colado (JSON ou YAML), botão "Ver operações" chama `POST /ferramentas/openapi/previa`;
  - prévia com título, versão, base, avisos e cada operação com o efeito em palavras ("só lê", "muda dados (pede aprovação)"...); até 40 vêm marcadas, acima disso a pessoa escolhe;
  - autenticação sugerida pela especificação já preenchida (bearer, cabeçalho ou parâmetro na URL); a pessoa escreve só o **nome** do segredo do cofre, nunca a chave;
  - nome curto da API com a mesma regra de `openapi::nome_valido`;
  - "Importar" chama `POST /ferramentas/openapi` (manda `operacoes` só quando não são todas);
  - lista das APIs importadas (`GET`), com as ferramentas `api.<nome>.<id>`, autenticação como `{{cofre:NOME}}`, botões "Testar" (`POST /:nome/testar`, mostra HTTP e latência) e "Apagar" (`DELETE`).
- Evidência: 7 testes do módulo (formato da prévia e da lista do gateway, corpo da autenticação, corpo da importação, texto colado vence URL, regra do nome, texto do teste); `cargo clippy -p zylos-cockpit --all-targets -D warnings` limpo; `cargo check -p zylos-cockpit --target wasm32-unknown-unknown --bins --lib` ok. Rust: ok.
- Pendentes da F28 que não são código: chamada real ao Composio (Victor escolheu deixar para depois, 02/12) e o benchmark 8/10 com modelo local pequeno + Ollama em outro PC (precisam do PC do Victor).
- Revisão por outro modelo (GLM-5.3 via `delegar`, após o Sonnet estourar 15 min): 2 achados importantes e 3 menores, todos corrigidos: lista de operações sempre enviada acima do limite de 40 (antes, marcar todas mandava pedido sem escolha e o gateway recusava); `<select>` da autenticação controlado por `prop:value` (antes mostrava "nenhuma" depois da sugestão); `total` da prévia lido; resultado de teste limpo ao apagar; limite 0 não pré-marca nada. Teste novo para o caso acima do limite.


### 2026-12-05 — F39 grupo A: economia de contexto e tokens (F39.5, 17, 18, 19, 24, 72, 73, 92) (PR #171)

- ✅ F39.24 fidelidade do resumo (`fidelidade.rs`): resumo que inventa é recusado e o texto fica arquivado. Testes de unidade + `tests/laco.rs::resumo_que_inventa_e_recusado_e_o_texto_fica_arquivado`.
- ✅ F39.5 minificação do que vai ao modelo (`minificar.rs`, níveis por `ZYLOS_MINIFICAR`); relatório de tokens poupados no detalhe do passo.
- ✅ F39.17 estimador de relevância na ordem da compactação (`estimador.rs`).
- ✅ F39.18 arquivo de contexto + ferramenta interna `contexto.recuperar_faixa` (`arquivo_contexto.rs`).
- ✅ F39.19 prefixo do cache de prompt e taxa de acerto por passo (`cache_prefixo.rs`, campo `cache_prompt` da execução).
- ✅ F39.72 ranking de símbolos (`zylos-grafo-codigo/src/ranking.rs`).
- ✅ F39.73 pacote de contexto + ferramenta `codigo.empacotar_contexto`; `FonteDisco` recusa `..`, absolutos, links para fora da raiz e arquivos > 5 MB.
- ✅ F39.92 orçamento de imagem em toda saída de ferramenta; recusa imagem com mais de 40 M pixels antes de decodificar.
- ✅ `docs/ferramentas.md` regenerado. `cargo test` de zylos-agente, zylos-ferramentas e zylos-grafo-codigo verde; clippy `-D warnings` limpo nos três.
- 🟡 Pendentes: F39.22 e F39.41 (esperam o PR #155), F39.25, break-even da reescrita no passo de compactação, medição em execução real.
- Método: cada tarefa rascunhada por GPTAstra (GhostCLI) em conversa nova, revisada por Opus 5.5 (spec + qualidade), lote auditado por Fable 5.2.
- Itens de revisão recusados, com motivo:
  - R-T12: voltar a não marcar `primeira_edicao = Some(0)` quando o sistema muda (a revisão de T6 pediu esse comportamento: sistema novo invalida o cache todo).
  - R-T8: trocar `div_ceil` pela fórmula manual (o clippy do workspace exige `div_ceil`); tirar o teste que lê `src/lib.rs` (o cargo roda os testes na pasta do crate).
  - R-T13: forma do `match` em `Registro::chamar` (equivalente) e remover o teste extra de "sem corte não muda" (cobre o caminho sem custo).
  - A-1: ordem de posição incluir mensagens que não são resultado (são puladas no laço); laço de linhas repetidas (já é linear); listar chaves existentes no erro de `contexto.recuperar_faixa` (chaves são hashes e ajudam o modelo a se corrigir); variáveis de ambiente no teste de fidelidade (CI não as define).
  - A-2: posição do item no teste de `codigo.empacotar_contexto` (o símbolo pedido é o primeiro por casamento exato); corte com 2 imagens restantes tira a última (só acontece quando a primeira sozinha já estoura o teto).
- 2026-12-09: master trazido para o PR (conflitos com F39.21 `contexto.recuperar`, F34.10 avisos de espera, juiz de risco). `image` virou dependência obrigatória de zylos-ferramentas (a feature `ocr` segue usando). Resolução revisada pelo Opus 5.5: filtro defensivo da janela preservada aplicado; recusado o item "marcador não compila" (compila e os testes passam: `marcador` é método do item arquivado).

### 2026-12-09 — Aceite com modelo real: 36.8 (PR #210)
**36.8 com modelos reais** (runner do PC, `noturno.yml` alvo `evolucao-skills`, run 48173201620;
20 skills de `skills/`, bot GLM-5.3 Flash, proponente GPT-6 Astra, juiz Sonnet 5.5, todos pela
GhostCLI): ✅ as duas metas cumpridas. O sequencial resolveu 5 skills que o paralelo recusou
(dashboard-author, prd-author, professional-loop, review-prompts, staged-deploy-author; meta
≥ 5) e o paralelo foi 46% mais rápido nas 4 que os dois resolveram (meta ≥ 40%).

- 2026-12-09: CI "Test Suite" caiu em `zylos-ganchos::aprovacoes::copia_mexida_a_mao_nao_vale` (fora deste PR): o teste trocava "um" no arquivo inteiro e, quando a pasta temporária sorteada tinha "um" no nome, mudava também o caminho. Corrigido trocando só o nome dentro do texto guardado.

### 2026-12-09 — Desembaraço, lote 1: código repetido junto e leituras de banco que não escondem erro (PR #221)

| Item | O que foi feito | Status | Evidência |
|---|---|---|---|
| C9 tempo constante | 12 cópias da comparação de segredos no gateway viram `tempo_constante::iguais` | ✅ | `cargo test -p zylos-gateway --lib tempo_constante` |
| C9 limite de canal | `RateLimiter` de Feishu e WeChat vira `channels/limite.rs` (com o nome do provedor) | ✅ | `cargo test -p zylos-router --lib channels` |
| C8 prazo de aprovação | `is_expired` compara instantes, não texto RFC3339; prazo ilegível = vencido | ✅ | `cargo test -p zylos-approval vencimento_compara_instantes_e_nao_texto` |
| C8 leituras de banco | goals, swarm, browser-takeover, personalities, memory-sync e agent-shield falham com o valor ruim em vez de um padrão silencioso; mods avisa estado ilegível. Defeitos achados: auditoria do agent-shield lia todo evento como `scan_completed` (CamelCase vs snake_case); memory-sync transformava operação desconhecida em `upsert` | ✅ | `cargo test -p zylos-goals -p zylos-swarm-orchestrator -p zylos-memory-sync -p zylos-agent-shield -p zylos-mods` |
| C9 cortes UTF-8 | 7 cópias em zylos-ferramentas viram `corte::{inicio, fim, truncar_bytes}` | ✅ | `cargo test -p zylos-ferramentas --lib corte` |
| Sobras | `SandboxState.fuel_remaining` e `PlanFirstGate.pending_index` (gravados, nunca lidos) | ✅ | `cargo test -p zylos-sandbox -p zylos-personalities --lib` |
| Fica para depois | `NetworkPolicy` (sandbox wasm), `allowed_patterns` (webmcp), `plan_ttl_secs`: promessas não cumpridas, pedem decisão | 🟡 | — |

### 2026-12-09 — F43 (plano): pedidos vindos do GitHub (dsh-superagent) e laço noturno de experimentos (Karpathy loop) (PR #222)

- ✅ Análise do código de deepseek-ai/dsh-superagent-prototype e karpathy/autoresearch, comparada com o código do zylos no master (800fd47): `docs/reverse-engineering/dsh-superagent-karpathy-loop-2026-12-09.md`. Leitura por GPTAstra e GLM-5.3, revisão por Opus 5.5 (todos via GhostCLI).
- ✅ F43 aprovada pelo Victor em 2026-12-09 (17 itens). Seção F43 adicionada ao `docs/PLANO-100.md`.
- Itens 43.1-43.17: ❌ não iniciados.

### 2026-12-09 — F44 (plano): contexto pesquisável (context-mode), escrita de skills e portão anti-sorte (PR #223)

- ✅ Análise do código de mksglu/context-mode, das skills hook-master e follow-up-master, do guia Team Folder e do checklist dos 7 testes, comparada com o master (800fd47) e os PRs #171 e #222: `docs/reverse-engineering/context-mode-skills-guias-2026-12-09.md`. Leitura por GPTAstra e GLM-5.3, revisão por Opus 5.5 e GLM-5.3 (todos via GhostCLI).
- ✅ F44 aprovada pelo Victor em 2026-12-09 (12 itens). Seção F44 adicionada ao `docs/PLANO-100.md`.
- Itens 44.1-44.12: ❌ não iniciados.

### 2026-12-09 — F45 (ideias do icm-architect): plano aprovado (PR #227)

- F45 aprovada pelo Victor em 2026-12-09 (14 itens, 45.1 a 45.14): seção nova em `docs/PLANO-100.md`; análise em `docs/reverse-engineering/icm-architect-2026-12-09.md`.
- Leitura do código pelo GLM-5.3, proposta pelo GPTAstra e revisão pelo Opus 5.5 (GhostCLI); fatos do zylos conferidos por busca no código do master.
- Itens 45.1 a 45.14: ❌ não iniciados (só documento neste PR).

### 2026-12-09 — F25 (25.1k): zylos-router arquivado, 25.1k fecha (PR #225)

- 25.1k ✅ (era 🟡 na junção do lote 16). O roteamento de modelos é o `zylos_agente::roteador` (`CerebroRoteado`) e os canais são o `zylos-gateway::canais_nativos`; o crate antigo `zylos-router` (roteamento "grounded" e canais Feishu/WeChat da fase 2) foi para `arquivo/crates/`, saiu dos membros do workspace e de `RESERVADOS` em `examples/tests/arquitetura.rs`.
- Evidência: `cargo test -p zylos-exemplos --test arquitetura` ok (nenhum crate sem dono; reservados agora só `zylos-mobile` e `zylos-visual-qa`); `cargo xtask links` ok; `cargo xtask deriva` sem erro novo (linha de base regravada: os runbooks antigos citam o pacote, como já citam os outros arquivados).
- Revisão por outro modelo (escrito pelo Claude Opus 5.5; revisado por GLM-5.3 e por GPTAstra via GhostCLI, conversas novas): 5 achados cada. Conferidos no código: (a) "zylos-panel sumiu dos reservados" não é defeito, ele já saiu de `RESERVADOS` no master porque a 24.2a passou a usá-lo no gateway, a doc é que estava atrasada; (b) árvores e tabelas que ainda listavam `zylos-router` como crate vivo foram corrigidas (`docs/ARCHITECTURE.md`, `docs/CONTRIBUTING.md`, `docs/README.md`, `arquivo/operacao/docs/GAPS_ANALYSIS_RUNBOOKS_PLAYBOOKS.md`); (c) planos antigos (`docs/PLANO.md`, `docs/PLANO-100.md`, `docs/IMPLEMENTATION_PLAN.md`, `docs/COMPETITIVE_GAP_ANALYSIS.md`) ficam como registro histórico, como já ficam para os outros crates arquivados. CI: `scripts/simulados_permitidos.txt` ainda citava o caminho antigo do crate (regra `sem_simulacao_escondida`); linha removida, porque a regra não olha `arquivo/`.

### 2026-12-09 — F33 trilha D, PR 3: backlog de melhorias e PR rascunho a partir do caçador (D.7 a D.10; O5) (PR #224)

- D.7 🟡: `zylos_evolucao::melhorias`. Backlog em `estado/trilha-d/melhorias.json`, ordenado por dor (empate: a mais antiga). Os achados **confirmados** do caçador entram sozinhos (`alimentar_do_cacador`; hash que não é hexadecimal fica de fora, nada repete). Depois de cada caçada o gateway (`abrir_melhoria`) abre **no máximo um** PR rascunho por vez com o teste do achado em `<crate>/tests/cacador_<hash>.rs`, num ramo `zylos/melhoria-<id>` criado do master (`GitLocal::publicar_ramo`, push normal; recusa caminho fora do repositório, dentro de `.git`, por link simbólico, e ramo que o git não aceita ou que já existe). Se o PR não abriu numa tentativa anterior, o ramo já publicado é reaproveitado. PR fechado ou que entrou sai do backlog como feito.
- Travas (`pode_abrir`) 🟡: só melhoria aberta; função grande só com a ideia em 3 linhas aprovada pelo Victor; nunca mexe em cofre, permissões, aprovações, tetos de gasto, `.github/` ou no selo do separado; no máximo 3 PRs da trilha abertos e 1 grande; US$ 2 por dia. Uma abertura por vez (trava no gateway).
- D.8 🟡: ideia em 3 linhas (`Ideia::validar`/`texto`: o quê, por quê, custo; uma linha cada, até 200 caracteres). Melhoria grande entra como "espera a ideia".
- D.9 🟡: mudança de tela (cockpit, desktop fora de `src-tauri/src`, `.css`, `.html`, `estilos/`, `temas/`) exige as 8 capturas antes/depois × computador/celular × claro/escuro; o corpo do PR lista as que faltam (`estado/trilha-d/capturas/<id>/`).
- D.10 (O5) 🟡: `pode_sair_de_rascunho` só libera com 3 revisões limpas de pelo menos 2 famílias de modelo **no commit atual** (código mudou = zera; o mesmo modelo conta uma vez; qualquer revisão com problema nesse commit bloqueia). O corpo do PR diz em português simples o que estava errado, o que muda para o Victor, de onde veio, se a revisão é à parte (O2) e o que falta.
- Ligação: rotas `GET /evolucao/melhorias` e `POST /evolucao/melhorias/abrir`; CLI `zylos evolucao melhorias` e `zylos evolucao abrir-melhoria`. Abrir PR usa a configuração da fila de PRs (`<dados>/prs/config.json` + `ZYLOS_GITHUB_TOKEN`); sem ela o backlog só é alimentado.
- Como foi feito: esqueleto à mão; corpos e testes pelo GhostCLI (claude-sonnet-5-5 e gpt-6-astra), uma tarefa por pedido. Revisão por outro modelo: z-ai/glm-5.3 (git e gateway) e DeepSeek-V4.1-Flash (backlog); 7 correções aplicadas (trava de uma abertura por vez, ramo órfão reaproveitado, backlog gravado antes de publicar, link simbólico, nome de ramo pelo `git check-ref-format`, teto com folga de arredondamento, hash só hexadecimal / ramo nunca vazio); 3 apontamentos recusados (contar todos os PRs do repositório em vez dos da trilha; texto do erro; lista própria de regras de nome de ramo). `cargo test -p zylos-evolucao -p zylos-prs --lib` (208 + 80), o teste da CLI e os testes de evolução do gateway passam; clippy limpo.
- Falta para ✅: ligar `pode_sair_de_rascunho` ao "pronto para revisão" (ainda não há registro das revisões por commit); somar o gasto real do dia (hoje entra 0, abrir PR não chama modelo e o caçador roda no GhostCLI); uma noite de verdade no PC do Victor com a fila de PRs configurada.

### 2026-12-09 — F39 grupo A (restantes, PR #228): F39.22 bateria adversarial do CCR e F39.41 retenção por ferramenta

- ✅ F39.22 — `crates/zylos-agente/tests/ccr_adversarial.rs`: 9 casos em 6 categorias, todos passando; relatório `ccr-adversarial.json` em `ZYLOS_NOTURNO_EXECUCOES`.
- ✅ F39.41 — `crates/zylos-agente/src/retencao.rs` ligado ao laço (`corte_de`); testes no laço: 1 MB com `integral` para no teto duro de 200 mil, `integral` passa do máximo geral, `cortar` usa o limite da regra.
- Rascunhos: GLM-5.3 (o GPTAstra estava instável); o da bateria não compilava e foi reescrito pela intenção.
- Revisão: Opus 5.5 (T16) e Fable 5.2 (T15, porque o Opus estourou o tempo), cada uma numa conversa nova na GhostCLI. Foram aplicados: o aviso quando `ZYLOS_RETENCAO` é inválida, o mesmo `Instant` em todas as threads, a checagem de chaves distintas e do tamanho do depósito, e a criação da pasta do relatório.
- Rejeitado: exigir que a visão mostre `error_count=0` (é um falso positivo, que a especificação aceita mas não exige).
- Simplificador (Sonnet 5.5, porque o GPTAstra caiu): aplicado o `map_err` no limite; a reescrita de `do_ambiente` com `filter` foi recusada porque ficou menos legível.

### 2026-12-10 — Arquitetura dos bots (PR #133) (itens 1-3 da análise de lacunas): memória e perfil no prompt, gatilhos por evento, skills feitas pelo bot

- ✅ **Memória + perfil do usuário no prompt** (`[memoria_prompt]` no bot.toml, desligado por padrão; teto de 8 KB; fatos isolados por tenant, bot e usuário; conversa temporária não lê a memória). Testes de isolamento em `execucoes_api` e `zylos-pensar::memoria_prompt`.
- ✅ **Gatilhos por evento interno** (fim de execução ok/falha/cancelada/orçamento → `TaskCompleted` no barramento; isolado por tenant, profundidade máxima 3, limite de taxa, chave `ZYLOS_GATILHOS_EVENTO=0`). O barramento agora vai no construtor, então toda execução publica o evento (inclusive as das rotas HTTP).
- ✅ **Skills propostas pelo bot** (`skills.propor` / `skills.melhorar` / `skills.publicar`): rascunho precisa de aprovação humana obrigatória, que nem `[aprovacao] nunca` nem modo de permissão desligam; skills separadas por tenant; nenhum dos 37 bots prontos recebe a ferramenta.
- ✅ **Merge com master** (03/12 → 09/12): encaixe com modos de permissão 37.4, índice de skills 37.12, conversa temporária 37.26, gatilhos de projeto 34.12, recibos 35.1.
- ✅ **Revisão por outro modelo** (claude-fable-5.2 via GhostCLI, memória e skills). Achados reais corrigidos: etiqueta `usuario:` forjada pelo chamador agora é descartada; `programa.executar` com skill respeita o tenant; a versão do tenant vence a global de mesmo nome; propor de novo e publicar nova versão não deixam arquivos órfãos; anexo com `:` recusado; evento de orçamento usa o motivo tipado em vez de procurar "limite" no texto; fatos entram mesmo sem o módulo de perfis. Achados descartados após conferência no código: aprovação obrigatória já vale em `precisa_aprovacao_no` (delegação para `precisa_aprovacao_com_args`); tenant `local` é o dono da instalação por desenho.
- ✅ **Revisão dos gatilhos** (claude-fable-5.2 via GhostCLI). Achados reais corrigidos: a execução de agente disparada por fluxo de evento ficava marcada como subagente de um pai vazio e publicava sempre profundidade 1, então o limite de cadeia nunca chegava (agora herda o nível do disparo e não tem pai); o limite deixava 4 disparos encadeados em vez de 3 (`>=`). Descartados: gatilho sem filtro de bot fica limitado pela profundidade; rotas HTTP começam cadeia nova por desenho.
- ✅ Item 4 (sistema de arquivos virtual) entrou no PR #248 (ver a entrada de 2026-12-10 mais abaixo).

### 2026-12-10 — F46 (harness em Rust do openworker): plano aprovado (PR #233)

- F46 aprovada pelo Victor em 2026-12-10 (10 itens, 46.1 a 46.10, mais acréscimos a 43.4, 14.3/37.3, 18.6 e 34.17): seção nova em `docs/PLANO-100.md`; análise em `docs/reverse-engineering/openworker-harness-2026-12-09.md`.
- Leitura do código pelo GLM-5.3 (um grupo pelo MiMo-V2.6-Pro), proposta pelo GPTAstra e revisão pelo Opus 5.5 (GhostCLI); âncoras conferidas por script.
- Itens 46.1 a 46.10: ❌ não iniciados (só documento neste PR).

### 2026-12-10 — F47 (guias Altari): análise e plano (PR #235)

- ✅ Análise de 4 guias da Altari (texto por OCR, cruzamento com o PLANO-100) em `docs/reverse-engineering/altari-guias-2026-12-10.md`.
- ✅ F47 (4 itens, ~14 dias, sem P0) aprovada pelo Victor em 2026-12-10 e acrescentada ao fim de `docs/PLANO-100.md`.
- 🟡 47.1-47.4: não iniciados (só plano).

### 2026-12-10 — F39 grupo A (final): F39.25 segunda tentativa literal do resumo e break-even da compactação preventiva (PR #232)

- ✅ F39.25: um resumo que perde demais ganha uma segunda tentativa literal. Se ela também falhar, o texto segue arquivado. Os testes `resumo_ruim_ganha_segunda_tentativa_literal` e `resumo_que_inventa_e_recusado_e_o_texto_fica_arquivado` cobrem os dois casos.
- ✅ Break-even (F39.19): entre 80% e 90% do contexto, a compactação só roda se `vale_reescrever` disser que compensa; acima de 90%, roda sempre. Os testes estão em `testes_break_even`. `ZYLOS_BREAK_EVEN=0` desliga.
- Revisão: Opus 5.5 na GhostCLI, em conversa nova. Aplicados: guardar a fidelidade das duas tentativas (`fidelidade_primeira`) e subir o teto do resumo literal para 4 mil caracteres.
- Recusados:
  - "Guarda `textos.is_empty()` invertida": o padrão `(.., false)` casa justamente quando há textos, então está certo.
  - "`chamadas_modelo` não é contador de passos": é o mesmo contador que o laço compara com `max_passos`.
  - "O teste depende de ordem estocástica": o `Roteiro` devolve as respostas em ordem fixa.
- 🟡 Pendente: medição numa execução real (precisa do PC do Victor).
- ✅ Medição real, 2026-12-10, no PC: `examples/18_economia_contexto.rs` com `claude-sonnet-5-5` via GhostCLI, 2 repetições × 3 variantes × 2 braços, 12 execuções, todas concluídas.

  | braço | execuções | acertos | tokens de entrada (média) | custo (soma, preço pessimista 15/75) | voltas (média) |
  | --- | --- | --- | --- | --- | --- |
  | economia ligada | 6 | 6 | 1.748 | 0,170 | 2,0 |
  | economia desligada (corte em 20 mil) | 6 | 0 | 16.831 | 1,663 | 5,7 |

  Ressalvas:
  - O custo usa o preço pessimista do exemplo; a proporção entre os braços (≈ 10×) vale, o valor absoluto não.
  - No braço desligado o sistema ainda cita o marcador `<<ccr:...>>` e as ferramentas de recuperação continuam registradas; o modelo gastou voltas tentando usá-las. Isso infla as voltas desse braço, mas não explica os erros: a informação cortada simplesmente não chegava ao modelo.

### 2026-12-09 — Desembaraço, lote 2: erros que eram engolidos passam a valer ou a avisar (PR #230)

| Item | O que foi feito | Status | Evidência |
|---|---|---|---|
| C5 posse | Empresa grava o dono antes do `empresa.toml` e falha se não gravar; rastreamento sem `dono.json` não lança (antes ambos viravam do tenant local) | ✅ | `cargo test -p zylos-gateway --test empresas_api --test crawl_api` |
| C5 cancelar | a2a devolve erro quando o cancelamento é recusado; avaliação registra no log | ✅ | `cargo test -p zylos-gateway --test a2a` |
| C5 auditoria | Assimilador, sentinel, browser-takeover e agent-shield: linha que não grava vai para `tracing::error` | ✅ | `cargo test -p zylos-gateway --test assimilador_api`; `cargo test -p zylos-sentinel -p zylos-browser-takeover` |
| C5 estado | Curador/evolução (contadores e marcas), cache de pedidos, trava da sessão longa e `agente.delegar` não registrado avisam no log; pasta do banco durável vira `ErroBanco::Pasta` | ✅ | `cargo test -p zylos-gateway --test evolucao_api`; `cargo test -p zylos-agente --lib` |
- Teste `identifica_e_encerra_processo_zylos_simulado` (daemon): espera até 2 s o filho fazer o exec antes de conferir o executável (falhou uma vez no Code Coverage com caminho vazio; o PR não mexe no daemon).

### 2026-12-10 — F47 (itens 47.5-47.10): análise de mais 2 guias e plano (PR #237)

- ✅ Análise de 2 guias (35 complementos do Claude Code; 10 novidades do Claude de nov/2026) em `docs/reverse-engineering/guias-claude-novidades-2026-12-10.md`; conferido no código que `zylos-rag` só lê DOCX e PDF com texto.
- ✅ 47.5-47.10 (~23 dias, sem P0) e 47.11 planilha própria completa (~12 dias, pedida pelo Victor) aprovados pelo Victor em 2026-12-10 e acrescentados à F47 do `docs/PLANO-100.md`.
- 🟡 47.5-47.11: não iniciados (só plano).

### 2026-12-10 — F48 (CodeRabbit): análise e plano (PR #236)

- ✅ Análise do CodeRabbit pela documentação pública em `docs/reverse-engineering/coderabbit-2026-12-10.md`.
- ✅ F48 (6 itens, ~17 dias, sem P0) aprovada pelo Victor em 2026-12-10 (só ideias, sem instalar o app) e acrescentada ao fim de `docs/PLANO-100.md`.
- 🟡 48.1-48.6: não iniciados (só plano).

### 2026-12-10 — F49: sala de reunião própria (análise do CrossDesk, plano) (PR #238)

- ✅ Análise do código do CrossDesk @ 3916da0c, minirtc @ 8ab79fdb e crossdesk-server @ 26cf02cd: 54 fichas (GLM-5.3), rascunho (GPTAstra), revisões (Opus, Fable, Opus), âncoras conferidas. Relatório em `docs/reverse-engineering/crossdesk-sala-reuniao-2026-12-10.md`.
- ✅ F49 (18 itens) aprovada pelo Victor em 2026-12-10 e adicionada ao `docs/PLANO-100.md`.
- ❌ Nenhum item implementado ainda; primeiro 49.1 (câmera e microfone bloqueados pelo gateway).

### 2026-12-10 — F50 (elephant-goldfish-model): análise e plano aprovados (PR #239)

- Análise do código de google/elephant-goldfish-model (commit 449cda0, Apache-2.0) em `docs/reverse-engineering/elephant-goldfish-model-2026-12-10.md`: leitura por GLM-5.3, rascunho por GPTAstra, revisão por Opus 5.5 (GhostCLI, conversas novas), âncoras conferidas por script.
- Victor aprovou os 12 itens em 2026-12-10; seção F50 acrescentada ao fim de `docs/PLANO-100.md`.
- Só documentação; nenhum código mudou. Próximo: frente de implementação 50.1 → 50.4 depois da 48.3.

### 2026-12-10 — F51: skills seguras e PRs de agente auditáveis (só plano) (PR #240)

- ✅ Análise de 7 links (SkillJect, AIDev, Jellyfish, guia prático de agentes, visão 2030, catálogo agentic-awesome-skills, rubrica thermo-nuclear da Cursor): `docs/reverse-engineering/links-skills-2026-12-10.md`. Rascunho GPTAstra, revisão Opus 5.5 (GhostCLI), conferência por grep no master 1de4be5.
- ✅ F51 (7 itens, ~24 dias) aprovada pelo Victor em 2026-12-10 e adicionada ao fim de `docs/PLANO-100.md`.
- ❌ Nenhum item implementado ainda (51.1 e 51.2 primeiro).

### 2026-12-10 — F52 (TokenEconomizer): análise e plano aprovados (PR #241)
- 2026-12-10: análise do microsoft/TokenEconomizer (commit 7993da5, MIT): 4 fichas GLM-5.3, rascunho GPTAstra, revisão Opus 5.5, via GhostCLI; lacunas conferidas no código (master aec7fc0).
- 2026-12-10 12:43Z: Victor aprovou os 8 itens; F52 adicionada ao fim do PLANO-100.
- Conflito esperado com #239 (F50) e #240 (F51): manter F50, F51, F52 nessa ordem.

### 2026-12-10 — Desembaraço, lote 3: uma via HTTP no cockpit e erros decididos pelo tipo (PR #243)

| Item | O que foi feito | Status | Evidência |
|---|---|---|---|
| C4 via única | `gateway_http::ErroHttp` (status + texto) e variantes `*_http`; nove telas com fetch próprio passam por `gateway_http`; erro aparece em vez de lista vazia ou zero (triagem, topologia, segurança, governança) | ✅ | `cargo test -p zylos-cockpit --lib`; clippy wasm32 |
| C4 status | Canais, VNC, mods e ganchos decidem por 409/404/403/503, não pelo texto | ✅ | `cargo test -p zylos-cockpit --lib` (testes de VNC e topologia) |
| C4 compatibilidade do chat | Modo de gateway antigo (404/405) fica para o lote 4 (C3: o gateway expõe os recursos) | ⏳ | — |
| C6 sandbox | Limite de recurso só por `Trap::OutOfFuel`/`Interrupt`; acesso fora da memória é falha do módulo | ✅ | `cargo test -p zylos-sandbox --lib wasm_sandbox` |
| C6 LSP | `ErroLsp` com o código JSON-RPC à parte; novo pedido em -32801/-32802 pelo código | ✅ | `cargo test -p zylos-ferramentas --lib lsp` |
| C6 captura | `ErroCaptura` (sessão inexistente ou tela) → 404/503 pela variante | ✅ | `cargo test -p zylos-computer-view --lib`; `cargo test -p zylos-gateway --lib computer_view` |
| C6 hermes | Broadcast sem ouvintes pela variante `LiveCommError::BroadcastSend` | ✅ | `cargo test -p zylos-gateway --test hermes_api` |
| C6 documentos | Nome conferido antes com `zylos_rag::nome_ok` (422); resto do índice 500; ramo 409 "reindexe" era código morto | ✅ | `cargo test -p zylos-gateway --test documentos_api` |

### 2026-12-10 — Correção do TRACKRECORD contra o master (depois do lote 23)

Passada só de documentação, feita depois que a fila de merge esvaziou (master em `f9672a4`). Base: o balanço conferido no código de 2026-12-09 mais o que entrou nos lotes 17 a 23.

- F33: criadas as linhas 33.1 a 33.13 (trilhas A e B), que tinham código no master mas não tinham linha, e a tabela da trilha D (D.1 a D.10), que só existia no log. Todas 🟡: há testes automáticos, mas nenhuma rodou com modelo real. 33.12 é parcial (falta a promoção ao núcleo por PR).
- Estavam ⬜ por engano e já têm código: 34.8 (crate `zylos-cli-skill-gen`), 34.9 (parcial, `zylos-documentos/src/metodo.rs`), 32.9 (parcial, entrada segura do assimilador) e 25.3 (parcial, pareamento por QR da F29). Viraram 🟡.
- 42.6 anotada como parcial (só posta a primeira linha da revisão).
- F43 a F52 estavam com ❌ (que quer dizer "auditoria reprovou"); são planos aprovados ainda sem código e passaram para ⬜.
- 22.9 aponta o #82 (parte 1); 37.22 tinha uma barra vertical que quebrava a tabela.
- Os 218 itens ⬜/🔵/❌ foram classificados de novo pelo GLM-5.3 (GhostCLI) contra um índice de todos os `.rs`; os achados foram conferidos no código. Só mudou de status o que o código prova; itens das fases novas que apenas reaproveitam código antigo continuam ⬜.
- Resumo por fase recontado a partir das linhas, com colunas 🟡 e ⬜ e a linha dos itens do CÓRTEX: 649 tarefas, 255 ✅, 178 🟡, 211 ⬜, 3 🔵, 2 ➖.

### 2026-12-10 — Arquitetura dos bots, melhoria 4: sistema de arquivos virtual (sobreposição) (PR #248)

- ✅ `[espaco] modo` no `bot.toml`: `"disco"` (padrão, comportamento de antes) ou `"sobreposicao"`.
  Na sobreposição as ferramentas `arquivos.*` escrevem em memória por cima do disco; nada toca o
  disco até `arquivos.aplicar`, que pede aprovação humana. Limite de 64 MiB por execução.
- ✅ Defeito corrigido: o que o bot escrevia numa rodada se perdia na seguinte (cada rodada criava
  um armazém novo). Agora o agente guarda um armazém por execução, reutilizado entre as rodadas e
  liberado ao terminar; mudanças não aplicadas viram uma nota no rastro.
  Teste: `laco::sobreposicao_persiste_entre_rodadas_sem_aprovacao`.
- ✅ Isolamento por tenant: o armazém é indexado por tenant + id da execução (o id pode vir do
  cliente). Teste: `laco::sobreposicao_isolada_por_tenant`.
- ✅ Revisão (modelo diferente do que escreveu) achou dois defeitos reais, corrigidos:
  `aplicar` esvaziava a fila antes de gravar (uma falha no meio perdia o resto; teste
  `armazem::aplicar_com_falha_preserva_pendentes`) e a prévia do cartão de aprovação lia o disco
  em vez da sobreposição.
- ✅ Simplificação: a sobreposição usa o `Disco` por baixo em vez de duplicar listar/procurar.
- 🟡 Retomada após reinício: a sobreposição vive só em memória; a retomada registra que as mudanças
  não aplicadas se perderam.
- Evidência: `cargo test -p zylos-ferramentas -p zylos-pensar -p zylos-agente -p zylos-regressao -p zylos-gateway`.

### 2026-12-10 — Desembaraço lote 4a (C3): o cockpit lê do gateway os vocabulários e os limites (PR #247)

- ✅ `GET /api/v1/contrato` (gateway `contrato_api.rs`): modos, níveis, divisões, ordem dos estados de conversa e limites saem dos tipos reais (`ModoPermissao::rotulo`, `NivelRaciocinio`, `Division::TODAS`, `EstadoConversa::ORDEM_DA_BARRA`/`chave`, `MAX_FILE_BYTES`, `MAX_ANEXOS`, `MAX_DOCUMENTO`). Teste `contrato_traz_as_listas_e_os_limites_do_gateway`; `chave_do_estado_e_a_do_json_e_a_barra_tem_todos` garante que a chave é a do JSON.
- ✅ Cockpit `contrato.rs`: sinal global carregada uma vez. Saíram as cópias `MODOS`, `NIVEIS`, `DIVISOES`, `ORDEM_ESTADOS`, `MAX_BYTES`, `MAX_ANEXOS`, `MAX_DOC_BYTES` e o "10 MB" fixo do 413. As funções puras recebem a lista ou os limites; os testes usam `contrato::exemplo()`.
- ✅ Saiu o caminho para gateway antigo no chat e na pergunta rápida (404/405 em `executar` → `perguntar`). Um 404 agora diz que o bot não existe.
- Evidência: `cargo test -p zylos-cockpit --lib` (371 ok), testes do gateway e de zylos-empresa, clippy `-D warnings` (wasm32 e nativo), rustdoc do cockpit.
- Fica para os lotes 4b (aprovações e protocolo) e 4c (abas, estados desconhecidos, provedor/modelo).

### 2026-12-11 — Desembaraço lote 4b (C3): vocabulário comum em zylos-contrato e rotas únicas de aprovações (PR #250)

- ✅ Crate `zylos-contrato` (sem dependências; o cockpit wasm usa): `crdt::{TEXT_ROOT, PING_TAG}`, `historico::{PAPEL_USUARIO, PAPEL_ASSISTENTE}`, `aprovacoes::Risco` (`da_categoria`, `permite_regra`). Saíram as cópias em `crdt_sync`, `zylos-auth::crdt_persistence`, `execucoes_api`, `crdt_client`, `versoes` e no painel HITL.
- ✅ Gateway recusa (422) regra "sempre permitir" para risco alto em `/aprovacoes/:id/decidir`, `/aprovacoes/grupos/:hash/decidir` e na rota antiga `/approvals/resolve`. Teste `risco_alto_nao_vira_regra_e_tratadas_tem_rota_unica`.
- ✅ `GET /aprovacoes/tratadas`; `/approvals/handled` depreciada. Cockpit usa só `/aprovacoes/*` (regras, revogar, tratadas). O celular não vê `tratadas` (como `regras`).
- Evidência: gateway lib (475), `--test celular`, `--test execucoes_api`, cockpit lib (370), zylos-auth, zylos-contrato (+ doctest), clippy `-D warnings` nativo e wasm32, rustdoc.
- 🟡 Fica de fora: DTO compartilhado de `PedidoNaTela`/`PedidoSim`, envelope de streaming, constantes de topologia de `agents_api`.

### 2026-12-11 — Desembaraço lote 5a (C1): ferramentas declaram capacidades no Perfil (PR #256)

- ✅ `zylos_ferramentas::Capacidades` (`grava_arquivos`, `campos_de_caminho`, `roda_codigo`, `outro_processo`, `conteudo_externo`) no `Perfil`, com `caminhos(args)`, `muda_arquivos()` e `grupo()`.
- ✅ Embutidas declaram: arquivos.escrever/editar/editar_varios gravam; codigo.*, testes.rodar(_isolado), programa.executar/salvar rodam código; mcp.* entregam os argumentos a outro processo (`outro_processo`) e trazem conteúdo externo. Testes `capacidades_declaradas_e_caminhos`, `embutidas_declaram_capacidades`.
- Evidência: zylos-ferramentas `--all-features` (312 + integrações), `cargo check --workspace --tests`, clippy `-D warnings`.
- 🟡 O agente ainda decide por nomes: troca no lote 5b.

### 2026-12-11 — Desembaraço lote 5b (C1): o agente lê as capacidades do Perfil (PR #258)

- ✅ Saem as listas de nomes/prefixos em ganchos (ESCREVEM_ARQUIVO, RODAM, caminhos_mudados), coordenacao (GRAVAM; caminho_lido/caminhos_travados no módulo), pre_parada (TAMBEM_ESCREVEM), piso_caminhos (PREFIXO_COMANDO), objetivo (Evidencia.externo) e no laço.
- ✅ Rede de segurança para quem não declara: caminhos nas chaves de costume (ganchos e piso) e heurística do revisor.
- Evidência: zylos-agente (lib 438 + integrações), `cargo check --workspace --tests`, clippy `-D warnings`.
- 🟡 O juiz ainda reconhece "ferramenta de código" e cita ferramentas pelo nome (regex de palavras), de propósito: é sobre o texto da resposta.

### 2026-12-11 — Desembaraço lote 6a (C2): detalhe de passo tipado (PR #259)

- ✅ `DetalheFerramenta` escrito pelo laço e lido por conclusao, skills_uso, limites_ambiente, rastro, SSE do A2A e rastro do gateway.
- ✅ `DetalheVerificacao`: falsas conclusões contam só juiz e aviso antes de encerrar (condição de parada não conta mais por engano).
- Evidência: zylos-agente (lib 440 + integrações), gateway lib (474) e `--test a2a`, clippy `-D warnings`. Testes `detalhe_de_ferramenta_tipado_e_tolerante`, `verificacao_so_conta_recusa_do_juiz_e_aviso_de_encerrar`.
- 🟡 Saídas de ferramenta tipadas, coordenador, evolucao_api, avaliação e regressão ficam para 6b/6c.

### 2026-12-11 — Desembaraço lote 6b (C2): saídas de ferramenta por contrato tipado (PR #260)

- ✅ `zylos_ferramentas::Comuns` (`Saida::comuns()`): passou, falhou, codigo_saida, custo_usd, url, diff, fontes_lidas, segundos_parado, execucao_id e skill lidos num lugar só; laço, ganchos e code mode do agente usam o tipo.
- ✅ Uso de `modelo.perguntar`/`conselheiro.perguntar` gravado como `UsoConversa`; um leitor só.
- ✅ Coordenador acha o PR aberto pelo `url` do passo de `github.abrir_pr`; pesquisador da evolução lê `web::resultados_da_busca`.
- ✅ Bugs corrigidos: custo e tokens do conselheiro não entravam no gasto; `cache_fora_da_entrada` se perdia na volta do modelo ajudante.
- Evidência: zylos-ferramentas lib 313 (novo `comuns_le_o_contrato_e_ignora_tipo_errado`), zylos-agente todos, gateway `coordenador`/`evolucao`, clippy limpo.
- 🟡 Avaliação (`falha_para`, listas paralelas) e regressão (`id_da_filha`) ficam para 6c.

### 2026-12-11 — Desembaraço lote 6c (C2): avaliação e regressão sem JSON farejado (PR #261)

- ✅ zylos-avaliacao: cada `Avaliador` monta a própria falha tipada (`Avaliador::falha`, padrão `NotaBaixa`); `falha_para` e a lista paralela de nomes saíram; nomes em constantes (`CUSTO`, `TRABALHO_REPETIDO`, `SEM_PROGRESSO`, `SUCESSO_FERRAMENTAS`) usadas pela `Politica`. Tetos de custo e janela vêm do próprio avaliador.
- ✅ `DetalheFerramenta.execucao_filha` gravado no passo principal e nos filhos do code mode; a regressão guarda `SaidaGravada.execucao_filha` e o replay usa o id gravado (texto só para gravações antigas).
- Evidência: zylos-avaliacao, zylos-regressao e zylos-agente (lib 440 + integrações) passando, clippy limpo.

### 2026-12-11 — Desembaraço lote 7a (C7): uma fonte só para pasta de tenant e nomes de variável (PR #262)

- ✅ `identidade::PASTA_TENANTS` e `identidade::raiz_do_tenant`: empresas, fluxos, arquivos, documentos, espaços de execução e avaliações usam a mesma função em vez de remontar `.tenants/<pasta>` cada um.
- ✅ `zylos-integrations` lê `ZYLOS_DADOS` (antes `ZYLOS_DATA_DIR`); `zylos-mobile` lê `ZYLOS_AUTH_SECRET` (antes `ZYLOS_JWT_SECRET`). Nenhum dos dois é usado pelos apps hoje, então nada muda de lugar.
- Evidência: gateway lib 475 (novo `raiz_do_tenant_separa_os_tenants_do_local`), zylos-integrations, clippy limpo.
- 🟡 Rotas, porta e variáveis do gateway num contrato único ficam para 7c (depois do zylos-contrato do #250 entrar).

### 2026-12-11 — Desembaraço lote 7b (C10): estado do processo com dono (PR #263)

- ✅ `cerebro::Capacidades` (via `cerebro::capacidades()`): sem cota, sem raciocínio, sem modo rápido e sondagens de ferramentas numa struct só, com métodos; somem os quatro `OnceLock` soltos e os `lock().unwrap()` (trava envenenada não derruba mais a chamada).
- ✅ `correcao_api::LivroDaCorrecao`: o livro da correção aprovada na caixa mora no `ApprovalsState` (ligado em `lib.rs` depois do estado das execuções), não num `OnceLock` global.
- ➖ `mcp_projetos::RECONECTANDO` fica global de propósito: a reconexão recarrega todos os servidores MCP de uma vez, então uma marca por pasta deixaria duas recargas globais em paralelo.
- 🟡 Dividir `ExecucoesState` por área e a fachada do zylos-evolucao ficam de fora deste lote: mexem em quase todo o gateway e conflitam com os outros PRs abertos.
- Evidência: zylos-agente (lib 439 + `provedor_http`), gateway lib 474 e `--test empresas_api`, clippy limpo.

### 2026-12-11 — F53 aprovada: celular com o maior acerto (15 itens) (PR #252)

Aprovada pelo Victor em 2026-12-11 (cartão, todas as 15). Plano: `docs/PLANO-100.md`, seção F53. Análise: `docs/reverse-engineering/celular/comparativo-agentes-celular-2026-12-11.md`. Seção F53 acima com os 15 itens ⬜.

### 2026-12-11 — F54: ideias do gstack e do pstack (PR #253)

- 2026-12-11: código de `garrytan/gstack` (433f67e) e `cursor/plugins/pstack` (v0.15.51) lido em 36+3 pacotes via GhostCLI (fichas GLM-5.3), rascunho GPTAstra, versão final Opus 5.5, auditoria Fable 5.2. Delta de mattpocock/skills (fe3b143d..de544d8) e conferência do Karpathy (nada novo desde a F43).
- 2026-12-11 03:54Z: Victor aprovou os 17 itens. F54 entrou no `PLANO-100.md` e no `TRACKRECORD.md` (17 ⬜; total 666).

### 2026-12-11 — F55 (Google Workspace pelos MCP oficiais): análise e plano aprovados (PR #254)

- 2026-12-11: análise das integrações com Google, Meta e Telegram feita no código dos repositórios (espectro + GhostCLI: rascunho gpt-6-astra, revisão claude-opus-5-5, afirmações conferidas no código e no crates.io). Relatório: `docs/reverse-engineering/integracoes-google-meta-telegram-2026-12-11.md`.
- 2026-12-11 04:54Z: Victor aprovou a parte do Google; F55 (6 itens, 55.1-55.6, todos ⬜) adicionada ao fim do PLANO-100.
- Parte da Meta (WhatsApp Business, WhatsApp pessoal pelo app oficial no celular, Instagram, Messenger, Meta Ads) e Telegram pessoal: decisão do Victor de retomar depois da F29. Não entram na F55.
- Linha da tabela de resumo a acrescentar: `| F55 Google Workspace pelos MCP oficiais | 6 | 0 | 0 | 6 | ⬜ | #254 (plano) |`.
- Conflito esperado com #252 (F53) e #253 (F54): manter F53, F54, F55 nessa ordem.

### 2026-12-11 — F56 (rodada de 40 repositórios): análise e plano aprovados (PR #265)
- ✅ 40 repositórios clonados no commit do dia e lidos no código (pacote central por repositório); uma ficha por repositório (GLM-5.3, GhostCLI), rascunho GPTAstra, revisão Opus 5.5 (10 apontamentos aplicados), auditoria Fable 5.2 (5 de 8 aplicados, 3 conferidos e rejeitados).
- ✅ Lacunas conferidas no código (master 9ac3058): repetição no laço (F40.1) e conserto de JSON (F39.13) já existem; cofre de marcadores do sandbox existe mas não está ligado.
- ✅ 2026-12-11 09:40Z: Victor aprovou os 17 itens; F56 adicionada ao fim do PLANO-100 e ao TRACKRECORD (total 666, 228 ⬜).
- Conflito esperado no fim de `docs/PLANO-100.md` e `docs/TRACKRECORD.md` com os PRs da F53, F54 e F55: manter as fases em ordem numérica e recalcular o total.
- ❌ Nenhum item implementado ainda (56.2 primeiro).

### 2026-12-11 — F54 P0 (54.1, 54.2, 54.3): scanner de repositório hostil, guarda pre-push, recibo de saída (PR #257)

Rascunho: gpt-6-astra (GhostCLI). Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2. Achados conferidos no código; os reais foram corrigidos (lista no PR).

- 54.1 🟡 Crate novo `zylos-repo-armadilha`: lê `.git/config` (também `gitdir:`/`commondir`), hooks, `.gitattributes`, devcontainer, `.claude/settings*.json`, `.vscode/tasks.json`, sem rodar git. Grave bloqueia; leve só avisa. Ligado em `zylos-agente/src/worktree.rs` (antes de qualquer git) e em `zylos-assimilator` (`entrada::inspecionar`). Evidência: `cargo test -p zylos-repo-armadilha` (6 armadilhas barradas, 6 normais passam, gitdir, link simbólico). Também roda no `programador.rs` antes da primeira ferramenta git de cada repositório (cache por raiz). O único clone do sistema (`zylos prs preparar`, clone da fila de PRs) passa pelo scanner logo depois do `git clone` e recusa o repositório com armadilha; os bots trabalham em repositórios pelo `programador`/worktree, que já passam pelo scanner.
- 54.2 🟡 `zylos-prs::vazamento`: varre só commits não publicados (`rev-list`), caminho de pasta pessoal, ids internos, segredos e e-mail; público recusa, privado avisa; exceção só lida do ramo base com SHA de 40 caracteres; `varrer_json` campo a campo. Comandos `zylos prs pre-push` e `zylos prs instalar-guarda`; `GitLocal::publicar_ramo` recusa linha nova com vazamento no repo público. Evidência: `cargo test -p zylos-prs` (inclui push real com git em pasta temporária). Falta: rodar o gancho no PC do Victor.
- 54.3 🟡 `zylos-egress::recibo`: recibo (destino só esquema://host, bytes, sha256, consentimento) gravado e com `fsync` antes do envio, encadeado ao anterior; destino sensível sem consentimento ou sem gravação não envia. Ligado em `zylos-pensar::conversar` (envia exatamente os bytes do recibo) e no gateway (`recibos-saida.jsonl` na pasta de dados; se o livro não abrir, envios sensíveis ficam bloqueados). Teste de fiação `crates/zylos-egress/tests/fiacao.rs` falha com arquivo novo que faz rede sem recibo; 65 arquivos antigos na lista `saidas-sem-recibo.txt`, que só encolhe. Pendências fechadas: o gateway espelha `recibos-saida.jsonl` no livro de evidências a cada 60 s (sem duplicar, tag `recibo:<hash>`); recibo ligado em mais 25 arquivos (adaptadores, integrações, canais, a2a, rag, OCR, busca, ferramentas http/web, ganchos, revisor e forja de PRs, CLI); lista caiu de 65 para 41 arquivos, cada um com justificativa (só rede local, metadados públicos ou testes).

### 2026-12-11 — F35.5 e F35.2: check-ins proativos e gasto aprovado ligados de ponta a ponta (PR #264)

A rodada 2 de testes (PR #251) achou os dois itens com código no master e nenhuma chamada.

- **35.5** 🟡 → ligado: o relógio do coordenador (`coordenador::relogio`, a cada 20 s) chama
  `checkins`, que monta a situação do projeto (`zylos_empresa::checkins::situacao_do_projeto`:
  chat, quadro e cartões), aplica a tabela `decidir` e posta o texto no chat principal como
  coordenador, sem gastar modelo. Com o Telegram ligado e a pessoa fora, vai também para lá.
  Estado em `checkins.json` (`primeiro_visto`, `ultimo`). A criação do projeto conta como o
  último check-in, então o primeiro só sai depois de 20 h. Leitura barata: retorno cedo dentro
  das 20 h e no máximo uma olhada a cada 10 min por projeto. `ZYLOS_CHECKINS=0` desliga.
  Evidência: `checkins::testes::situacao_monta_a_partir_do_chat_tarefas_e_cartoes` e
  `tests/coordenador.rs::relogio_manda_checkin_diario_uma_vez_e_respeita_o_intervalo` (gateway).
  Falta para ✅: ver um check-in real chegando no projeto de verdade (rodada de aceitação no PC).
- **35.2** 🟡 → ferramentas reais podem ser pagas: `[aprovacao.custos]` no `bot.toml` marca
  qualquer ferramenta (vence o custo que ela declara; `0` deixa grátis) e o `mcp.toml` aceita
  `custo_por_chamada_usd` e `[servidor.custos]` por servidor MCP. O laço lê o custo por
  `SecaoAprovacao::custo_da` nos dois pontos (pedido de gasto e reserva). Evidência:
  `tests/gasto.rs::ferramenta_marcada_paga_no_bot_pede_gasto`, `bots.rs::testes_custos` (4),
  `mcp::tests::mcp_toml_le_custo_do_servidor_e_por_ferramenta` e `custo_da_ferramenta_regras`.
  Falta para ✅: uma execução com modelo real usando uma ferramenta marcada paga (PC).
- Método: tarefas pequenas escritas pelo GPTAstra (GhostCLI, conversa nova por tarefa),
  passada do simplificador, revisão pelo Opus 5.5; docs em `docs/agente.md` e `docs/empresa.md`.

### 2026-12-11 — F56: recibo antes de gravar memória (56.2), rodízio de chaves (56.9), reforços do laço (56.16) e avisos só fora do cockpit (56.10) (PR #266)

Escrita por GPTAstra (GhostCLI), simplificador GPTAstra e revisão Opus 5.5 (GhostCLI) em cada parte; achados conferidos no código, os reais corrigidos.

- ✅ **56.2 (P0) recibo antes de gravar memória/skill.** `zylos-memory-system::write_gate::WriteGate::conferir_recibo` (recibo `sessao#fala:sha256`); o revisor do `zylos-evolucao` só grava memória ou skill que cita uma fala da PESSOA na execução revisada, com o trecho conferido; a linha gravada leva ` ‹recibo …›` e `memoria::para_prompt` só leva ao prompt a memória cujo recibo ainda confere com o bruto. Testes: `write_gate::tests` (sem recibo, outra sessão, hash errado, fala do modelo ou de ferramenta falham; legítima passa), `-p zylos-evolucao --test revisor` (`memoria_so_com_recibo_da_fala_da_pessoa`, `prompt_so_leva_memoria_com_recibo_que_confere`).
- ✅ **56.9 rodízio de chaves.** `zylos-pensar::rodizio` (espera pedida pelo provedor ou crescente 30 s → 1 h, por chave) e `chave_2..chave_9` do mesmo provedor em `BotPronto::chaves_extra`; o `CerebroProvedor` troca de chave no limite sem erro e, com todas em espera, mostra o cartão de espera (sem cascata). Testes: `-p zylos-agente --test rodizio_chaves` (`limite_na_primeira_chave_passa_a_segunda_sem_erro`, `tres_chaves_esgotadas_param_sem_cascata`), `-p zylos-pensar rodizio`, `reservas_da_chave_vem_na_ordem_sem_repetir`.
- ✅ **56.16 reforços do laço** (cada um com teste que falha antes e passa depois):
  - ID inventado: 4 erros "não existe" encerram o turno com resposta honesta (`ids_inventados_encerram_o_turno_com_a_verdade`).
  - Busca sem fato novo: aviso na 2ª volta de leitura repetida, parada na 4ª (`busca_sem_fato_novo_avisa_e_para`).
  - Resultado compacto: lista JSON com mais de 30 itens volta compactada (`lista_grande_volta_compacta_por_padrao`).
  - Humano assumiu: controle da tela concedido no computer-view marca o bot; chamada `navegador.*`/`computador.*`/`tela.*` para o turno (`humano_assumiu_a_tela_o_agente_para_na_hora`, `humano::testes`).
  - Só para a tela: já existia nas ferramentas `interface.*` (documentado).
  - Batimento x cron: `quando = { batimento = N }` em `.zylos/gatilhos.toml`, um pedido em lote por bot (`-p zylos-fluxos batimento`, 4 testes).
  - Código com estado: `codigo.executar` com `sessao` (Python pickle, Node JSON) (`-p zylos-ferramentas --features codigo codigo::tests::sessao`, 3 testes).
- ✅ **56.10 avisos só fora do cockpit.** Gateway `presenca.rs` (`POST /api/v1/presenca`, ausente após 90 s sem sinal, liberador a cada 5 s, até 200 guardados, `ZYLOS_AVISOS_PRESENCA=desligado`), `canais_api::avisar`/`avisar_pr` passam por ela; cockpit `presenca.rs` manda o sinal a cada 30 s com a aba visível e com foco e na hora em que sai. Testes: `-p zylos-gateway --lib presenca` (inclui o aceite: 5 min no cockpit sem aviso, 10 guardados saem em ≤ 10 s ao sair), `-p zylos-cockpit --lib presenca`.
- 🟡 Pendente: aceite com modelo real no PC (rodada de aceite 2) e conferir o peso do WASM do cockpit no CI (mudança de poucas linhas).

### 2026-12-12 — F57 (context-mode por completo): análise e plano aprovados (PR #272)
- ✅ Lido além do que a F44 cobriu: 27 ADRs, especificação, 19 documentos de módulo, doutor e operação, processo de issues e release, medições e 33 commits desde 09/12. 6 pacotes lidos pelo GLM-5.3 (GhostCLI, conversa nova cada), achados conferidos no código do context-mode e no master 0cea186, revisão Opus 5.5 (2 itens fundidos em itens existentes, 2 cortados).
- ✅ 2026-12-12 08:22Z: Victor aprovou os 16 itens; F57 adicionada ao fim do PLANO-100 e ao TRACKRECORD (total 720, 275 ⬜).
- Conflito esperado no fim de `docs/PLANO-100.md` e `docs/TRACKRECORD.md` com outros PRs de plano: manter as fases em ordem numérica e recalcular o total.
- ❌ Nenhum item implementado ainda (57.7 e 57.12 primeiro).

### 2026-12-11 — Desembaraço lote 4c (C3): abas numa lista só, desconhecidos avisam, modelo padrão como objeto (PR #255)

- ✅ `tabs.rs`: tabela `INFO` (aba, classe, chave, nome e descrição pt/en) é a única fonte; saíram as 46 traduções `tab.*` do `i18n.rs` e o `match` da paleta de comandos. Teste `info_na_ordem_do_enum_e_com_nomes`.
- ✅ Estado de subagente, motivo de espera, severidade SOAR, estado de bloco e prioridade de objetivo desconhecidos aparecem como tal em vez de cair num padrão. Testes `motivo_da_espera_desconhecido_aparece_cru`, `campos_nulos_viram_traco`, severidade SOAR.
- ✅ `GET/PUT /api/v1/provedores/padrao` com `provedor` e `modelo` separados (forma antiga aceita; misturar dá 422). Cockpit não junta nem separa mais o texto. Teste `modelo_padrao_global_pela_api`.
- Evidência: cockpit lib (371), gateway `--test bots_api`, clippy `-D warnings` (cockpit wasm32/nativo, gateway), rustdoc do cockpit.

### 2026-12-11 — Desembaraço lote 7c (C7): contrato do gateway (PR #268)

- ✅ `zylos_contrato::gateway`: porta padrão (3917), nomes das variáveis que o gateway lê ao subir (`ZYLOS_LISTEN`, `ZYLOS_DADOS`, `ZYLOS_SHUTDOWN_TIMEOUT_SECS`) e as rotas health, sistema/encerrar, sistema/backup, ganchos e a captura do computer view, num lugar só.
- ✅ Usam o contrato: o daemon (porta e supervisor), a defesa de ganchos do zylos-agente, o zylos-computer-view e o próprio gateway (`config.rs`, `encerramento::rotas`, rota `/ganchos`). Antes cada um tinha a sua cópia.
- 🟡 CLI e app desktop ainda têm cópias das mesmas rotas e variáveis; ficam para quando forem tocados.
- Evidência: zylos-contrato, zylos-computer-view, zylos-daemon, zylos-agente (`ganchos`), gateway lib 486, `xtask deriva`, clippy limpo.

### 2026-12-11 — F56.4 e F56.3: turnos dobráveis com grafo de trabalho; memória com origem e validade (PR #269)

- 🟡 56.4 Turnos dobráveis e grafo de trabalho. Código pronto: `zylos-agente/src/dobras.rs` (`contexto.dobrar`, `contexto.desdobrar`, `trabalho.anotar`), oferecidas com a conversa acima de 30% do limite ou a partir de 4 resultados; `ZYLOS_DOBRAS=0` e `ZYLOS_GRAFO_TRABALHO=0` desligam para A/B; o grafo atravessa a compactação numa nota única. Evidência: `laco::dobrar_e_desdobrar_turnos_devolve_o_texto_exato` (desdobrar devolve o texto exato) e 17 testes do módulo. Falta o aceite com modelo real no PC: 20 tarefas longas, ≥20% menos tokens sem queda de acerto.
- ✅ 56.3 Memória com origem e validade. `zylos-memory-system/src/origem.rs`; `memoria.lembrar` com `origem` (padrão deduzido) e `validade_horas`; busca e `[memoria_prompt]` mostram origem e "vencida em …: confira antes de usar"; gateway `GET /bots/:nome/memorias`; painel `MemoriaBots` no cockpit. Evidência: `memoria::origem_e_validade_aparecem_na_busca` (memória de 1 dia volta com aviso após 25 h), `buscar_fatos_leva_origem_e_aviso_de_vencida`, `memorias_do_bot_trazem_origem_e_so_de_quem_pergunta`, 5 testes do painel.
- Processo: rascunhos GPTAstra (dobras, origem) e Sonnet (painel) via GhostCLI; passe do simplificador GPTAstra (só 2 ajustes valeram); revisão Opus 5.5: 10 apontamentos, 1 real aplicado (marcador de dobra conferido pelo formato, não por prefixo) e a troca por HashSet; os demais conferidos no código e descartados (restauração depois da compactação é de propósito; `update` do Leptos sempre notifica).
- 2026-12-12, aceite com modelo real da 56.4 (`examples/19_dobras_turnos.rs`, claude-sonnet-5-5 via GhostCLI no PC, 20 tarefas por braço, cada tarefa soma 10 relatórios de ~9,5 mil caracteres):
  - Base (2e7816b2): ligado 0/20 certas, desligado 4/20. Causa: a economia F25.2 encurta resultados antigos e apaga os números; o modelo relia a fonte e a trava F56.16 ("4 voltas sem fato novo") parava 35 de 40 execuções. As ferramentas de dobra nem apareciam (conversa abaixo de 30%).
  - Correção 1 (927861d5): oferecer a partir de 4 resultados. Sozinha não mudou nada (o modelo não chamou `contexto.dobrar`).
  - Correção 2 (bd6403b0): com dobras ligadas, o encurtamento guarda o original numa dobra e marca o fim do texto com `contexto.desdobrar chave=dN`; `desdobrar d1` deixou de casar com `d10`. Resultado: ligado 16/20 certas (2 paradas pela trava, 2 respostas erradas, uma delas igual nos dois braços), desligado 5/20 (13 paradas pela trava). 4,75 desdobras por execução; 27,7% mais tokens de entrada (90.439 contra 70.801) e 67 s contra 55 s.
  - Conclusão: a meta original (≥20% menos tokens sem perder acerto) não foi atingida; o ganho real é de acerto (3,2×) em tarefas que dependem de números de resultados antigos. O modelo não usa `contexto.dobrar` por iniciativa própria; fica 🟡 até haver um caso em que dobrar por conta própria economize.

### 2026-12-12 — F54 fila em trem (54.11, 54.12, 54.13, 54.14): PR #271

- 54.13 🟡 Verde só da tentativa mais nova (`modelo::mais_recentes` em `forja::Github::checks`), ZERO-RUN (`ci::zero_run` no CI e em `git::rodar_teste`), falha do ambiente separada (`Falha::Ambiente`, `Acao::Ambiente`, `Relatorio::ambiente`). Testes: `ci::tests::conta_testes_e_acha_zero_run`, `ambiente_nao_culpa_o_codigo_mas_erro_real_ganha`, `ciclo::testes_trem::verde_com_zero_testes_bloqueia_com_zero_run`, `tentativa_nova_vermelha_veta_verde_antigo`, `falha_do_ambiente_nao_culpa_o_pr`. Falta uso real no PC.
- 54.14 🟡 `ciclo::congelar_se_master_vermelho` + `Estado::congelada`: master vermelho de verdade congela lote e merges, avisa uma vez por commit e avisa ao voltar. Testes: `master_vermelho_congela_e_volta`, `master_vermelho_passageiro_nao_congela`. Falta uso real no PC.
- 54.11 🟡 Regra da árvore: `Forja::arquivos_entre` (compare, só `ahead`), `Estado::verdes`, `Config::arquivos_carimbo`, `ciclo::so_carimbo`. Já existiam: merge pelo sha exato e lote testado uma vez no topo. Carimbo na hora do merge: depois de um lote, `ciclo::abrir_carimbo` + `GitLocal::carimbar` abrem o PR `zylos/carimbo/<sha>` que junta `docs/trackrecord.d/<n>.md` no TRACKRECORD (e apaga os copiados) e põe `- #n título` em `## [Não lançado]` do CHANGELOG (`carimbo.rs`; `Config::carimbar_no_merge`, ligado por padrão). Testes: `so_changelog_reaproveita_o_verde`, `codigo_novo_espera_o_ci`, `carimbo::tests::*` (9), `git::tests::carimbo_junta_registros_e_changelog_e_apaga_os_copiados`, prova `dez_prs_dois_conflitos_um_quebrado` (PR de carimbo aberto).
- 54.12 🟡 `ResultadoTeste::Falharam`, `Bancada::testar_so`, `fila::trem_vermelho` (1 nova tentativa, culpado por prefixo), `git::testes_falhos`, `Estado::instaveis` + aviso diário do pior. Passada diária: o pior instável (2 vezes ou mais) vira melhoria pequena da trilha D (`melhorias::de_teste_instavel`, `Fonte::FilaDePrs`; gateway `prs_api::anotar_instavel`), que abre o PR de conserto pelo caminho de sempre; o conserto em si é da trilha D ou de quem revisar. Teste `melhorias::testes_instavel::teste_instavel_vira_melhoria_pequena_com_id_estavel`. Testes: `fila::tests::trem_vermelho_aponta_o_terceiro_e_os_outros_seguem`, `instavel_ganha_uma_nova_tentativa_e_vai_para_o_registro`, `dois_culpados_no_trem`, `trem_vermelho_respeita_o_teto`, prova com git real `dez_prs_dois_conflitos_um_quebrado` (5 testes).
- Revisão: Opus 5.5 + auditoria Fable 5.2 + simplificador GPTAstra (GhostCLI); achados conferidos no código (2ª rodada, carimbo e instável: 2 reais corrigidos — registro não é apagado sem TRACKRECORD no master; citação "#n " em outro título não conta como já registrado).

### 2026-12-12 — F57: context-mode por completo (PR #272)

- 2026-12-12: análise completa do context-mode além da F44; 16 itens aprovados pelo Victor; F57 no PLANO-100 e no TRACKRECORD (total 720, 275 ⬜). Só documentação.

### 2026-12-12: F56.12, proxy de saída que injeta a credencial real (PR #274)

- ✅ 56.12 Proxy de saída.
  - Código:
    - `zylos-egress/src/saida.rs`: política com casos de teste antes de valer, versão (sha256), histórico e log por versão.
    - `mitm.rs`: CA efêmera; as folhas levam Authority Key Identifier.
    - `proxy_saida.rs`: HTTP, CONNECT com MITM só para injetar, túnel com aviso, 403 com a versão, destinos internos negados sem regra exata.
    - `Cofre` implementa `Injetor`.
    - `PedidoExecucao.rede`. Linux: Landlock ABI 4 com regra de porta, mais seccomp (só socket TCP, `listen` barrado). macOS: Seatbelt `remote ip "localhost:PORTA"`. Windows: ponte por cano nomeado (`zylos-sandbox/src/ponte/`).
    - `codigo.executar` com `rede: true` usa `[http] hosts/segredos` do bot.
  - Evidência:
    - 7 testes em `zylos-egress/tests/proxy_saida.rs`, entre eles `python_estrito_aceita_o_certificado_do_proxy`.
    - `sandbox_nativo::rede_so_pela_porta_do_proxy` e `codigo::rede_pelo_proxy_so_o_marcador_no_sandbox`, nos 3 sistemas.
  - Aceite real no PC (Windows 11, Python 3.14, 2026-12-12):
    - Os testes do sandbox passaram (9 de 9).
    - `codigo.executar` real fez `GET https://ghostcli.cloud/v1/models` e recebeu 200, com só o marcador dentro do sandbox. Resumo da ferramenta: "4 com chave, 0 negado(s)".
    - No exemplo 20: o liberado recebeu a chave injetada, o túnel saiu sem a chave e o negado levou 403.
  - macOS ainda não rodou num Mac (o job diário confere).
- Achados do aceite real, corrigidos neste PR:
  - A folha sem AKI fazia o Python 3.13+ recusar todo HTTPS.
  - O arquivo de CAs não tinha as raízes públicas para o túnel. Agora leva as raízes da Mozilla (`webpki-root-certs`).
  - O Cloudflare da GhostCLI recusa o User-Agent do urllib (erro 1010), então a descrição da ferramenta pede um User-Agent próprio.

### 2026-12-12 — F43 (43.1, 43.2, 43.3, 43.4, 43.7): porta do GitHub segura (PR #280)

| Item | Status | Evidência |
|---|---|---|
| 43.1 Pedidos vindos do GitHub | 🟡 | `apps/zylos-gateway/src/porta_github.rs`; testes `porta_github::testes` (3 consultas = 1 resposta e 1 tarefa; reinício sem estado não repete pelo marcador; resposta que falhou vai na rodada seguinte; histórico antigo ignorado). Leitura real da API do GitHub em 2026-12-12 (repositório público do projeto, só leitura): 126 eventos de issues e comentários lidos, página cheia cortada sem pular eventos, comentários de uma issue lidos. Falta: resposta real numa issue (escreve no repositório público) e a tarefa no coordenador com modelo real no PC. |
| 43.2 Quem pode pedir | ✅ | `crates/zylos-prs/src/quem_pode.rs`; testes: fora da lista e `[bot]` não geram, listado que chama gera, explícito sem chamar não gera, regra exata vence `*`, lugar inválido recusado; decisões com motivo em `<dados>/porta-github/decisoes.jsonl`. Ligado à porta do GitHub; Telegram e mensagem direta ainda não leem a lista. |
| 43.3 Citado não é pedido | ✅ | `crates/zylos-prs/src/pedido.rs`; testes: citação com "@zylos" + "concordo" não gera, resposta de e-mail e encaminhamento viram contexto, `>` dentro de código fica, imagens só do texto próprio e `https://`; teste da porta com citação do Victor: nenhuma tarefa. |
| 43.4 Credenciais isoladas | 🟡 | `programador::git` sem tokens, askpass, `GIT_CONFIG_*`, identidade por variável, `credential.helper` zerado e sem `SSH_AUTH_SOCK`; `.git/config` com `credential.helper` ou URL http(s) com credencial recusado (testes `testes_credenciais`); `github.gh` (`crates/zylos-ferramentas/src/gh.rs`) recusa outro repositório, `api` fora de `repos/<dono>/<repo>`, caminho absoluto, `~`, drive, `../`, `auth`/`config`/`gist`/`secret` (testes `gh::testes`). Falta: rodada real no Windows (Git Credential Manager) com push do token do zylos. |
| 43.7 Vaga da pessoa | ✅ | `cotas::Vaga`; teste `conferir_simultaneas_e_custo`: cota 2 com 1 rodando, automático recusado e pessoa começa; com 2, pessoa também recusada (a cota segue sendo o teto; cota 1 não reserva). Conversas do coordenador e avaliação marcadas como automáticas. |

Método: rascunhos GPTAstra (GhostCLI, conversa nova por tarefa), simplificador GPTAstra, revisão Opus 5.5 do diff inteiro (2 defeitos reais corrigidos, 6 falsos positivos conferidos no código).

### 2026-12-12 — F58 (P0): higiene do diff, quarentena do subagente, contaminações, bloco "o que olhar", anéis de crates (PR #279)

O plano da F58 ainda não está no PLANO-100 nem tem seção neste registro; as linhas 58.1-58.6 entram quando o PR do plano juntar.

Base: plano F58 "Confiança verificável" (análise do google/anneal). Rascunhos do GPTAstra
(GhostCLI), reescritos e conferidos; passada do simplificador (GPTAstra); revisão por outro
modelo (Opus 5.5 nos dois lotes, GPTAstra nas partes escritas à mão).

| Item | Status | Evidência |
|---|---|---|
| 58.1 Higiene do diff antes de rodar código de PR | 🟡 | `zylos_repo_armadilha::diff` (puro: link simbólico, submódulo, colisão de maiúsculas e NFC, nome invisível/bidi, configuração, build novo, fora do escopo; no disco: junção e hardlink). A fila de PRs (`GitLocal::auditar_pr`) recusa antes de `preparar`; `higiene_aceitos` na config. Testes no crate e em zylos-prs. Falta uso real no PC. |
| 58.4 Quarentena do trabalho do subagente | 🟡 | `worktree.rs`: clone separado (sem remoto, sem ganchos); o pai monta o commit num repositório próprio (alternates + `--work-tree`), nunca usa o `.git` do subagente; bundle → `refs/quarentena/<nome>` → `auditar_quarentena` (base certa, sem merge, higiene por commit, escopo) → ramo. Testes de ataque: `.git` trocado por gitdir do pai, filtro e fsmonitor no config, merge, história órfã, `.cargo`, link, gancho. Falta uso real. |
| 58.2 Contaminações no recibo | 🟡 | `zylos_agente::contaminacoes` (sem sandbox, aprovação pulada, rede privada liberada, revisor do mesmo modelo, chave fora do cofre); só cresce; `Relatorio.selo_verde()`; gateway manda `selo_verde`/`selo`. Teste `contaminacoes_ligadas_entram_no_recibo_e_tiram_o_selo_verde`. Falta mostrar o selo no cockpit. |
| 58.3 Bloco "o que o Victor precisa olhar" | 🟡 | `zylos_prs::olhar` (superfície, ler/conferir/gerar); PRs do carimbo e da trilha D já saem com o bloco; `cargo xtask olhar` + job `olhar` no CI (corpo do PR via env → arquivo; ramos `zylos/` sempre exigem). Pendente: PR de reversão sem bloco; mexer na superfície reabrir achados da revisão. |
| 58.6 Anéis de confiança entre crates | ✅ | `cargo xtask aneis [--base]` + `aneis.toml` (anel 0: sandbox, approval, agent-shield, risco-comando, egress, repo-armadilha; base: migracoes) + job `aneis` no CI. Hoje: 467 pacotes alcançados, 0 problemas. Mutação: tirar `zylos-migracoes` da base deixa vermelho (`zylos-agent-shield -> zylos-migracoes`). 7 testes. |

Achados da revisão descartados (conferidos no código):
- "ref de quarentena gravada antes da auditoria": proposital, e sempre apagada no fim.
- "diff acumulado do PR": a fila só monta a árvore final, então o acumulado é o certo.
- "conferência no disco desnecessária": os objetos do git já registram link e submódulo; a do disco cobre junção/hardlink.
- "head_ref interpolado no shell" e "corpo nulo no CI": os dois já vão por `env:`; nulo vira texto vazio.
- "revisor trocado no meio da execução": o revisor é do `Agente`, fixo no início; `da_execucao` cobre.
- "dependências do registro sem checagem nos anéis": a checagem de git/proc-macro/build vale para todo pacote alcançado.
Corrigido: o pai usava o `.git` e o config do clone (que o subagente controla) — agora monta o commit num repositório dele; bloco "olhar" aberto sem fechamento agora diz isso em vez de "falta o bloco".

Testes: zylos-repo-armadilha, zylos-prs (126), zylos-agente (lib 486 + recibos 5), zylos-ferramentas, xtask (30 + 7) verdes; clippy `-D warnings` e fmt limpos; `cargo check -p zylos-gateway` ok. Windows pelo CI do PR.

### 2026-12-12 — F44.7 + F44.1 + F44.2: economia por ferramenta, contexto.buscar e trechos pela intenção (PR #281)

- ✅ **44.7** bytes produzidos/enviados por passo de ferramenta (`economia_ferramentas`), relatório por ferramenta e por subagente, rastro (`zylos.bytes.*`, `zylos.economia.tokens_poupados`), `GET /api/v1/execucoes/:id/economia`, `zylos doutor --economia`, tabela no cockpit. Testes: `cada_chamada_grava_bytes_produzidos_e_enviados`, `rastro_leva_os_bytes_da_ferramenta_e_o_total_poupado`, `execucao_volta_inteira_e_id_errado_nao_existe`, módulo `economia` do cockpit.
- ✅ **44.2** `intencao` opcional em `codigo.executar`, `codigo.executar_wsl` e `arquivos.ler`; saída > 16 KB traz até 3 trechos literais (blocos estruturais + BM25) pela intenção ou pelo último pedido. Testes: módulo `trechos` (7) e `saida_grande_traz_o_trecho_que_casa_com_o_pedido`.
- ✅ **44.1** `contexto.buscar`: FTS5 unicode61 + trigram, RRF k=60, correção só quando vazio, páginas de 5, segredos mascarados antes de indexar. Testes: módulo `busca_contexto` (7), `vinte_perguntas_sobre_saidas_antigas` (≥ 18/20 nas páginas 1-2), `segredo_semeado_nunca_aparece`.
- 🟡 Medição: `examples/20_busca_contexto.rs` com roteiro — com busca 4/4 fatos, sem busca 2/4; compactação poupou ~36 mil tokens por execução.
- 🟡 Rodada real no PC (2026-12-12, claude-sonnet-5-5 via GhostCLI, 3 repetições × 2 braços, preço pessimista 15/75 US$/M):
  | braço | acertos | tokens de entrada (média) | custo (soma) | voltas (média) |
  |---|---|---|---|---|
  | com_busca | 8/12 | 18 878 | 0,9117 | 8,0 |
  | sem_busca | 12/12 | 19 215 | 0,9280 | 7,3 |
  Uma execução do braço com busca parou no limite de 8 passos (0 acertos); as outras 5 acharam os 4 fatos. Na última execução com busca o modelo não chamou `contexto.buscar`: abriu a categoria e usou `contexto.recuperar` com `busca` dentro de cada depósito, que já resolve esta tarefa (um fato por saída, com a chave à vista). Conclusão: nesta tarefa a busca não trouxe ganho; a compactação (44.7 mede) poupou ~36 mil tokens por execução nos dois braços (≈ 0,54 US$ no preço pessimista). O exemplo agora sobe o limite para 16 passos e grava quantas vezes cada ferramenta foi chamada, para a próxima rodada separar "não usou" de "usou e errou".
- 🟡 Segunda rodada real (`examples/21_busca_entre_saidas.rs`, mesmo modelo, 3 × 2): fato em cadeia espalhado em 8 saídas compactadas, linhas do fato no mesmo formato das vizinhas (no roteiro: com busca 3/3, sem busca 0/3).
  | braço | acertos | tokens de entrada (média) | custo (soma) | voltas (média) |
  |---|---|---|---|---|
  | com_busca | 9/9 | 44 551 | 2,1102 | 13,7 |
  | sem_busca | 9/9 | 34 458 | 1,6430 | 12,3 |
  O modelo usou `contexto.buscar` em 1 das 3 execuções com busca; nas outras usou `contexto.recuperar` com `busca` em cada depósito (3 a 8 chamadas) e acertou do mesmo jeito. A meta de −30% de tokens da 44.1 não foi atingida com modelo real: com o `busca` por depósito que já existe, o modelo não precisa da busca global. Fica 🟡; ideia a decidir: `contexto.recuperar` sem chave cair na busca global, para haver um caminho só.
- 44.5/44.6 continuam desligados (dependem do teste 57.7).

Revisão (rascunho GPTAstra; simplificador GPTAstra: nada a simplificar; revisão Opus 5.5, 12 achados):
- Aplicados: nome de tabela `&'static str`; mede o tamanho antes de clonar a saída inteira; só tenta JSON se o texto começa com `[` ou `{`; pré-filtro por tamanho antes de Levenshtein no vocabulário; `//` comentário não conta na profundidade dos blocos.
- Recusados: custo O(n) no rastro (os spans já são O(n) e só saem no fim); estouro u64→i64 (irreal para bytes de uma execução); teste de laço com várias linhas (o módulo já cobre a soma); trechos passando do teto de retenção (a spec pede "mostra também", e são no máximo 3 blocos ≤ 2 KB); formatação de f64 e doc do leitor (cosméticos); um achado sem problema real.
- Ajuste em teste existente: `programa_sob_demanda_so_aparece_quando_a_execucao_pede` tira `notas.*` do registro para ficar abaixo do carregamento preguiçoso (a nova ferramenta embutida passava o limite de 16).

### 2026-12-12 — F57.7, F57.12, F57.2, F57.1: réguas de compactação e economia, saúde dos bancos, escrita segura (PR #278)

- **57.7 teste duro de compactação — ✅** `zylos_avaliacao::compactacao_dura` + `examples/21_compactacao_dura.rs`,
  plano pré-registrado em `docs/benchmarks/compactacao-dura/PLANO.md` (hash do plano em cada linha).
  Rodada com modelo real (Sonnet 5.5 pela GhostCLI, 12 tarefas por ponta, 0 rodadas inválidas):
  sem 5 de 36, com 8 de 36 → **LIGA** pela regra do plano (com ≥ sem).
  Segunda rodada real, com o conserto da 56.4 (befe7f25, desdobrado não volta a dobrar): sem 7 de 36,
  com 17 de 36 → LIGA. Os passos gravados mostram o que falta: a compactação troca a leitura por
  resumo + primeiros 4.000 caracteres antes da dobra (o desdobrar devolve só até o registro 123), e
  `contexto.recuperar_faixa` recusa a chave da dobra (d1). Passado à thread da F56, que corrigiu
  (2cf40ff6: compactação guarda o original numa dobra, recuperar_faixa aceita o id da chamada).
  Terceira rodada real: sem 35 de 36, com 35 de 36 → LIGA (empate; o arquivo da execução com
  `recuperar_faixa` resolveu nas duas pontas, 59 chamadas sem erro). Única falha, igual nas duas:
  o resumo da compactação corta no meio de uma linha sem marca e o modelo copia o valor truncado.
  Corrigido neste PR (o texto que vai ao resumidor corta na linha inteira com aviso). Quinta rodada
  real: **sem 36 de 36, com 36 de 36 → LIGA**. A melhora veio do arquivamento e do resumo (valem nas
  duas pontas); nesta régua as dobras não mostram vantagem sobre o arquivo da execução.
  O exemplo agora grava a resposta inteira, os passos das duas voltas e a conversa final.
  Atenção: os acertos são baixos nas duas pontas; em uma tarefa a ponta "com" deu valores
  inventados em vez de "DESCONHECIDO". Investigar por que o modelo não consegue recuperar
  o valor depois da compactação (candidato: uso da chave de dobra em `contexto.desdobrar`).
- **57.12 nota de economia com travas — ✅** `zylos_avaliacao::nota_economia` + bin `zylos-nota-economia`.
  M1 sobre 29 execuções reais gravadas: duas rodadas idênticas byte a byte (aceite); regra ccr 0,0%
  (nenhuma saída passou do limite de 20.000 caracteres), regra encurtar 83,3% (só 1 saída > 4 KB na
  amostra; 74,4% no banco inteiro, 264 execuções). M2 sobre os A/B reais da 56.4: commit final
  −29,9% (a ponta com dobras acerta 16/20 contra 5/20, mas gasta mais tokens), base −13,0% com 4
  travas "passou a falhar". Corrigido no teste do PC: o hash da régua mudava no Windows (CRLF).
- **57.2 doutor confere e cura os bancos — ✅** `zylos_migracoes::saude` (integrity_check, cura por
  cópia com VACUUM INTO ou reconstrução tabela a tabela, original e -wal/-shm guardados em `.bak`,
  banco em uso não é tocado, -wal/-shm órfãos guardados), `zylos-cli doutor [--curar]`, aviso no
  log do gateway. Testes: banco bom, página de índice zerada curada sem perder linha (500/500),
  banco em uso, órfãos. À mão: página de tabela zerada curada com 2963/3000 linhas (a página
  perdida não volta), integrity ok, user_version mantido.
- **57.1 escrita segura em config de outros programas — ✅** `zylos_pensar::escrita_segura`
  (gravar de uma vez com nova tentativa no Windows, `.bak` idêntico, BOM/CRLF mantidos, volta ao
  original se a conferência falhar, `jsonc_por` muda só a chave pedida mantendo comentários e
  vírgula sobrando; `jsonc_tirar` tira só uma chave). Usado por `zylos-cli mcp inscrever
  <claude-code|claude-desktop|cursor|vscode|zed> [--bot X] [--desfazer]`. 8 testes no módulo + 2 no
  comando (inscreve e desfaz num settings com comentário e CRLF sem mexer no resto).
- **57.11 cache de prompt que não quebra — 🟡** (a)+(b) `tests/cache_estavel.rs`: 5 inícios com
  tarefas diferentes mandam sistema e ferramentas iguais byte a byte, e o texto já montado não traz
  data, hora, caminho de usuário, UUID nem hex longo (`zylos_pensar::cache::valores_variaveis`).
  (c) o bloco de estado pós-compactação já é montado uma vez, só na compactação
  (`dobras::renovar_nota_do_grafo`). (d) `cache_prefixo::medir` + `zylos-nota-economia cache`
  (prefixo reescrito > 1.024 tokens = quebra; primeira chamada depois de compactar não conta).
  Medida nas execuções reais do aceite (264 execuções, 670 chamadas, sem gastar modelo): acerto
  do cache 30,1%, 11 quebras em 416 comparações; as quebras repetem tamanhos (~4.060, ~8.105 e
  14.293 tokens), o que aponta para um trecho fixo reescrito (candidato: a economia F25.2
  encurtando resultados antigos no meio do histórico). Falta comparar com o master depois de
  mexer nisso (aceite: acerto ≥ master − 2 pontos). Achado para depois: com `[memoria_prompt]` ligado, o gateway põe no sistema
  memórias escolhidas pela tarefa, o que muda o prefixo entre conversas novas.
- **57.13 receita fixa das comparações A/B — ✅ (código) / 🟡 (rodada real)**
  `zylos_avaliacao::receita_ab`: `ordem` (pontas intercaladas, cada tarefa com as duas seguidas,
  ordem sorteada por semente), `Conjunto::separar` (ajuste/reservado), `RegistroInicio` (ponta e
  valor de cada chave antes da rodada; `confere` recusa a rodada se não bate) e `casa_isolada`
  (pasta de casa própria por sessão, só com as credenciais listadas). Aplicada ao exemplo 21
  (sem rodadas em paralelo; semente `ZYLOS_COMPACTACAO_SEMENTE`, padrão 57); o PLANO ganhou o
  passo 6, então o hash mudou e a 57.7 precisa rodar de novo no PC.
- **57.1 aceite**: `cem_edicoes_com_o_arquivo_preso_de_vez_em_quando` (100 edições com outro
  processo abrindo o arquivo sem compartilhar escrita) passa.
- **57.6 relatório de problema sem dados pessoais — ✅** `zylos_egress::relatorio` + `zylos-cli
  problema --comando <sub> --erro <texto|arquivo|->`: campos tipados (versão, sistema, comando;
  fora do tipo vira `<invalido>` inteiro), caminho vira forma (`<caminho: 5 partes, .db>`),
  usuário e máquina viram `<usuario>`, chave/senha/segredo/e-mail/CPF viram
  `<removido:tipo>`, no máximo 4.096 bytes, código `Z-` que junta repetidos (números
  ignorados). Só mostra: nada é enviado. Teste com caminho, usuário, máquina, chave, token,
  e-mail e senha plantados: nenhum aparece. Revisão Opus: 1 achado real aplicado (o comando
  passa pela limpeza antes do tipo, para "status fulano" não sair), 2 falsos positivos.
- **57.5 doutor prova cada gancho e custo — ✅** `zylos_ganchos::prova` + seção "Ganchos" no
  `zylos-cli doutor`: pedido de exemplo por evento, casa/dados/pasta de trabalho numa pasta
  temporária apagada no fim, formato conferido (JSON inválido, campo que o evento não aceita,
  saída ≠ 0/2 = FAIL), custo = mediana do gancho − mediana de um processo vazio em 3 a 9
  pares, limite max(40 ms, metade do vazio), lento diz o motivo provável (`npx`, Python,
  Docker...). Tipos http/modelo/verificador/wasm aparecem como não provados; sem ganchos
  aparece "nenhum gancho aprovado". Conferido com um `ganchos.toml` de 4 regras: ok, FAIL,
  LENTO (+202 ms) e não provado; nada escrito fora da pasta temporária. Revisão Opus: 5
  achados, todos falsos positivos conferidos no código (o tempo-limite já está em
  `rodar_comando`, JSON e texto são ramos exclusivos, `cmd /C exit 0` funciona).
- **57.10 decisão pela forma — 🟡** `zylos_agente::decisao_forma`: oferta vinda de
  `humano.perguntar` (opções) ou de lista `1.`/`A)` com pergunta no texto; a resposta seguinte
  vira escolha (com origem) por marca (`2`, `B)`, `opção 2`) ou pelo texto de uma só opção.
  "decidi" solto nunca vira decisão. Falta ligar ao estado pós-compactação (44.5 não existe
  ainda) e à memória.
- **57.16 teste escolhido pelo que mudou — 🟡** `cargo xtask casos [--desde ref] [--json]`:
  o que cada exemplo cobre sai dos crates que ele usa + dependências internas (cargo metadata)
  + linhas `//! cobre:`; arquivo global roda todos. `--normalizar <arquivo>` troca data,
  hora, PID, caminho e id por marcas em ordem. Saídas fixas da CLI já só mudam regravando o
  `goldens.lock`. Falta o noturno e o portão do laço (43.14) usarem a lista.
- **57.15 comentar pouco e fechar só com correção — 🟡** `zylos_prs::conversa`: um comentário
  marcado e editado no lugar (5 mudanças = 1 comentário), quieto se o dono comentou,
  repetida aponta para a mais antiga (código `Z-` ou título), `fix: #N` marca e `Revert`
  desmarca, fechar só com a correção numa tag de versão. Falta a forja editar comentários e o
  ciclo da 37.1/43.1 usar as regras (43.1 está no PR #280).
- Processo: rascunhos GPTAstra, simplificador GPTAstra, revisão Opus 5.5 (achados conferidos no
  código; os falsos positivos foram descartados).

### 2026-12-12 — F58 (P1): manifesto dos arquivos críticos, limpeza de texto para a tela, auditoria do unsafe, mutação das guardas (PR #284)

Nota: o plano da F58 (PR #277) ainda não entrou; as linhas 58.x entram no TRACKRECORD quando ele entrar (58.5, 58.8, 58.12 🟡; 58.7 ✅).

Ordem do plano: 58.7 e 58.5, depois 58.8 e 58.12. Rascunhos do GPTAstra (GhostCLI), conferidos;
passada do simplificador (GPTAstra, nada aplicável); revisão por outro modelo (Opus 5.5).

| Item | Status | Evidência |
|---|---|---|
| 58.7 Manifesto SHA-256 + CODEOWNERS + ações por SHA | ✅ | `cargo xtask manifesto [--base]` + `.github/manifesto.sha256` (24 arquivos: Cargo.lock, workflows, deny/quarentena/aneis.toml, AGENTS.md, CODEOWNERS, guardas dos ganchos; CRLF = LF), passo no job `aneis` do CI. Workflow com job `self-hosted` só aceita ação presa por SHA de 40 dígitos (imagem docker só por digest). Todas as `actions/*` dos workflows presas por SHA; `rust-toolchain` e `rust-cache` presas no noturno. Prova: mudar um workflow sem `--base` deixou o comando vermelho apontando o arquivo. |
| 58.5 Limpeza de texto para a tela | 🟡 | `zylos_egress::tela::limpar` (CSI/OSC/DCS, C0/C1, CR sozinho, bidi e tags; ZWJ fica). Ligado no CLI (`bot executar`), no fluxo AG-UI do cockpit (texto, raciocínio, resultado de ferramenta, resposta final), no Telegram e nos corpos/comentários de PR da fila. Testes: "✔ PASS" falso via `ESC[2K\r` e bidi neutralizados nos quatro. Falta: histórico de mensagens que o cockpit lê pela API REST. |
| 58.12 Auditoria do unsafe | 🟡 | `#![forbid(unsafe_code)]` em 70 raízes de crate/binário; 12 `unsafe impl Send/Sync` do gateway removidos (10 desnecessários; 2 escondiam corrida real: `GoalStore` usava `RwLock<Connection>` e deixava duas leituras na mesma conexão rusqlite; agora `Mutex`). `#![deny(clippy::undocumented_unsafe_blocks)]` em sandbox, rag, daemon e desktop, com 59 comentários SAFETY. Falta: Miri no índice do RAG. |
| 58.8 Mutação das guardas | 🟡 | `guardas.toml` (29 guardas do classificador de risco) + `cargo xtask guardas [--rodar]` (catálogo conferido no CI; mutação no noturno, arquivo sempre restaurado). 1ª rodada: 19 de 29 pegas; 10 mortas listadas no relatório (`cd-sem-argumento-vai-para-casa`, `embrulho-com-comando-calculado`, `shell-rodando-script-de-variavel`, `destrutivo-com-alvo-pelo-pipe`, `comando-do-windows`, `portao-recusa-ok-e-sim`, `pasta-pessoal-inteira-e-catastrofica`, `maiusculas-em-disco-do-windows`, `dispositivo-cru`, `rm-nunca-e-leitura`): outra checagem cobre o mesmo caso nas entradas testadas. Testes novos fixam o comportamento delas; `leitura-com-crase-nao-e-leitura` passou a ser pega. Próximo: aprovação e sandbox no catálogo. |

Achados da revisão (Opus 5.5), conferidos no código:
- Corrigido: imagem `docker://` era isenta da exigência de SHA nos workflows do PC; agora exige digest.
- Corrigido: rodada de mutação interrompida à força (SIGKILL) pode deixar o arquivo mutado; o catálogo agora detecta e avisa para desfazer com git.
- Descartados: `--base` não regrava se um arquivo crítico some (proposital: tirar um arquivo da lista é mudança consciente em `CRITICOS`); ESC dentro de OSC descartado (tudo dentro do OSC some mesmo); `\r\r\n` vira duas quebras (CR sozinho + CRLF); mutex não reentrante (nenhum método chama outro segurando a conexão); leituras serializadas no GoalStore (SQLite com uma conexão; correção antes de vazão); dependência que não compila contaria como mutação inválida (a rodada exige os testes verdes antes de mutar).

Testes: xtask 39 + 7, zylos-egress 58, zylos-risco-comando (com `guardas_tests`), zylos-goals 15, zylos-agente (agui), zylos-prs 126, gateway (`telegram_recebe_texto_limpo`) verdes; `cargo check --workspace --all-targets` (menos desktop) e clippy `-D warnings` dos crates mexidos limpos. Desktop e Windows pelo CI.

### 2026-12-13 — F56: 56.6, 56.5, 56.1, 56.15 + correções da 56.4 (PR #285)

- 56.6 ✅ código (portão só informa até `ZYLOS_REVISAO_OBRIGATORIA=sim`).
- 56.5 ✅ (teste real no PC ok).
- 56.1 🟡 conector de site pronto e testado no PC (Wikipédia); falta empacotar como mod (F41 não aprovada).
- 56.15 ✅ `arquitetura.toml` + teste. A regra da base não inclui `zylos-repo-armadilha`, que usa o egress desde a F58.1.
- 56.4: correções vindas da régua F57.7 (8/36 → 35/36); continua 🟡 (o modelo não chama `contexto.dobrar` sozinho).

#### Revisão por outro modelo (quem escreveu ≠ quem revisou)

- 56.6 e 56.5: simplificador GPTAstra, depois revisão `claude-opus-5-5` (GhostCLI, conversa nova): 4 achados, conferidos no código e descartados (commit eb3625db).
- 56.1: simplificador GPTAstra, depois revisão `claude-opus-5-5`: 7 achados, 3 reais corrigidos (commit 193ef624).
- Correções da 56.4 e 56.15 (diff e22b2dc1..2fb0251b): revisão `claude-opus-5-5` (GhostCLI, conversa nova, 2026-12-13). 2 achados, ambos conferidos e descartados:
  1. "`strip_prefix(COMPACTADO)` falha se a caixa mudar": `COMPACTADO` é uma constante fixa usada igual ao escrever e ao ler, e `texto_de` não muda a caixa. Não acontece.
  2. "`Dobras::abertos` cresce sem limite entre execuções": `Dobras` nasce vazio em cada `Execucao` (`dobras: Default::default()`), só ganha um id por `contexto.desdobrar` e o perde ao dobrar de novo; fica limitado às chamadas da própria execução.

### 2026-12-12 — F58: confiança verificável, ideias do anneal do Google (PR #277)

- ✅ Análise de código do google/anneal @514b6ef (verificador formal de Rust, repositório escrito em boa parte por agentes): 6 pacotes lidos pelo GLM-5.3 (GhostCLI, conversa nova cada), achados conferidos no master e66717e, revisão Opus 5.5 (6 correções: estimativas, 58.6 subiu para P0, plataformas).
- ✅ 2026-12-12 19:05Z: Victor aprovou os 15 itens; F58 no fim do PLANO-100 e no TRACKRECORD (total 735, 284 ⬜). Só documentação.
- ❌ Nenhum item implementado ainda (58.1 e 58.4 primeiro).

### 2026-12-13 — F58 (P1) + F50 (base): revisão às cegas com achados, bug em duas fases, PR de bot que afrouxa teste (PR #287)

Ordem: primeiro o que destrava os outros. 50.1 + 58.13 (formato dos achados) servem de base para 50.2, 58.9 e para o revisor real.

| Item | Status | Evidência |
|---|---|---|
| 50.1 Gravidade por achado | 🟡 | `zylos_prs::achados`: detalhe / maior / bloqueador, com arquivo, linha e evidência; bloqueador sem arquivo ou sem evidência cai para maior (marcado "era bloqueador, sem prova"). Detalhe sozinho aprova; maior ou bloqueador reprova. Falta: uso real na fila do PC. |
| 58.13 Resposta incompleta nunca libera | ✅ | `Fim::de_finish_reason` (stop/end_turn = completo; qualquer outro motivo = cortado) + `ler_resposta`: cortada, vazia, fora do formato ou `"revisado": false` vira `NaoRevisado`, que não conta como revisão. Teste `revisao_cortada_ou_vazia_nunca_libera`. |
| 50.2 Sintetizador | 🟡 | `sintetizar`: junta por id (FNV-1a de arquivo + texto normalizado) ou pelo mesmo arquivo, com linhas a até 3 de distância e Jaccard ≥ 60%; fica a maior gravidade, as fontes somadas, e "rebaixado" só se nenhum revisor provou. |
| 58.9 Achado aberto entre rodadas | 🟡 | `Estado.achados_abertos` por PR; um achado só fecha quando o revisor o põe em `resolvidos` e não o repete na mesma rodada; enquanto aberto, bloqueia. A chave da revisão passou a ser número:sha:base:merge-base. Revisão às cegas: o pedido não tem a defesa do autor. Testes: `achado_aberto_so_fecha_quando_o_revisor_diz_que_resolveu`, `resolvido_mas_repetido_na_mesma_rodada_continua_aberto`, `mesma_head_sobre_outra_base_e_outra_revisao`. |
| Revisor real (39.9 / 39.10) | 🟡 | `zylos_prs::revisor_codigo` (API compatível com OpenAI, dois modelos diferentes, teto de 150 mil caracteres de diff vindo do `git diff merge-base..sha`, segredos e a própria chave mascarados, recibo de saída antes de enviar). Ligado no CLI e no gateway; só liga com `revisao_codigo` na configuração da fila. Falta: rodar de verdade no PC. |
| 58.10 Bug em duas fases | 🟡 | `cargo xtask travas [--corpo ARQ]`: toda trava tem issue e teste; «Mitiga #N» exige trava e teste; «Corrige #N» exige que a trava saia e que haja teste da raiz; Mitiga e Corrige no mesmo número é erro. Passo no job `olhar` do CI. 7 testes. |
| 58.11 PR de bot que afrouxa teste | 🟡 | `zylos_prs::eco`: conta asserts, testes, `#[ignore]` e `should_panic` por arquivo .rs do diff. PR de bot ou da trilha D que entraria por regra e afrouxa teste passa a pedir o sim, com o motivo. Teste `pr_de_bot_que_afrouxa_teste_pede_o_sim`. Falta: regra de duas fontes antes de ler o corpo, polaridade dupla. |

Revisão por outro modelo (o código foi escrito pelo Claude; GPTAstra caiu duas vezes), em conversas novas da GhostCLI, com os achados conferidos no código:
- GLM-5.3 (58.13 / 58.9 / revisor). Corrigidos: `finish_reason` desconhecido (length, content_filter) agora conta como cortado; a chave do revisor é mascarada também dentro do diff; registro reaproveitado recalcula `liberado`. Descartados: contagem de um teste (estava certa); `revisado` ausente vale como sim (decisão da especificação; a falta de `achados` já barra); PR com base que não é a principal (a fila já recusa antes, em `seguranca.rs`).
- GPTAstra (58.10 / 58.11). Corrigidos: trocar `#[should_panic]` por um mais estrito não conta mais como afrouxamento; «Corrige o #5» (com artigo) agora conta. Descartados: adicionar `should_panic` nunca contou como afrouxamento; `# 12` com espaço (o formato da marca é fixo); arquivo não UTF-8 sem aviso (ninguém escreve marca nesses arquivos); reinício de estado por arquivo (o diff vem sempre do git).
- Simplificador (GPTAstra): `fundir` separado de `sintetizar` e `parecidos` mais legível; o bloco que clonava sempre o pedido foi recusado.

Testes: zylos-prs 188 + 3 + 1, xtask 46 + 7; clippy `-D warnings` em zylos-prs, xtask e zylos-cli limpo; `cargo check -p zylos-gateway` ok; manifesto ok (25); travas ok.

### 2026-12-13 — F44 lote 2: 44.3, 44.4, 44.8, 44.9, 44.10, 44.11 e 44.12 (PR #288)

- ✅ 44.4 resumo de forma na compactação (`zylos-agente/src/forma.rs`): logs com ≥200 linhas em que 5 moldes cobrem ≥80% viram moldes com contagem, linhas raras e extremos; JSON com ≥20 objetos de chaves iguais vira presença por chave, faixa numérica e contagem de valores. `contexto.buscar` não indexa a visão compactada quando o original está no depósito (corrigiu `vinte_perguntas`, que tinha caído para 10/20).
- ✅ 44.3 fatiamento estrutural no `zylos-rag`: cerca de código inteira ou repetida/fechada em cada pedaço (cerca maior guarda cerca menor, CommonMark), linhas-pai em JSON e texto recuado, HTML vira texto, teto de 4 KB; testes `bloco_de_codigo_longo_*`, `json_longo_leva_as_linhas_pai`, `html_vira_texto_com_secoes`, `cerca_maior_guarda_cerca_menor_*`, `nunca_passa_do_teto_*`.
- ✅ 44.8 aposta perdida: `contexto.recuperar` de uma chave marca a aposta; a mesma leitura volta inteira nesta execução (`leitura_repetida_depois_de_paginar_vem_inteira_so_nesta_execucao`).
- ✅ 44.9 lint de escrita de skills (`zylos-skills/src/escrita.rs`): recusa sem autoconferência no fim e número sem rótulo de origem; avisa regras fora do topo, links fora de referências e diagnóstico sem causas fechadas. Ligado em `skills.propor`/`melhorar` (recusa, avisos na saída) e no proponente do laço de melhoria (descarta candidato com mais recusas que o atual). As 29 skills do repositório passam (eram 0 de 29); teste `nenhuma_skill_do_repositorio_e_recusada`.
- 🟡 44.12 portão anti-sorte (`zylos-evolucao/src/anti_sorte.rs`): exigido = 0,02·(1+ln n), bootstrap P10 > 0, segundo conjunto confirma, vizinhos, custo ×1,5, ganho > 0,30 vai para auditoria, fatia selada que abre uma vez. Ruído puro: 0 aceites em 50 rodadas; efeito real +0,15 aceito em ≥9 de 10 sementes. Ligado em `portao::avaliar` (`Regras.anti_sorte`, fatia selada = casos separados, custo por rodada), mas **desligado por padrão** (`ZYLOS_ANTI_SORTE=1` liga no gateway): ligado, recusa a melhoria que o aceite da F33 manda aceitar. Falta rodada real antes de ligar.
- ✅ 44.10 formato fixo do conselho: `POST /api/v1/enxame/conselho/revisao`, papéis correção/segurança/simplicidade nunca no modelo do autor, 3 mudanças com citação literal (mínimo 8 caracteres e presente no texto), antes/depois/custo e "não fazer"; fora do formato, pede de novo uma vez com o motivo (`conselho_revisao_com_papeis_fixos_e_formato_conferido`).
- ✅ 44.11 "o que precisa de mim": `GET /api/v1/projetos/:nome/precisa-de-mim`, três listas até 5, cada item com fonte, decisão já resolvida some, lista vazia diz "nada nas fontes conferidas", só lê (`precisa_de_mim_em_tres_listas_com_fonte`).
- Revisão: simplificador (GPTAstra) só cosmético, recusado. Opus 5.5, rodada 1 (bibliotecas): aplicados índice do P10, recusa de nota não finita, cercas aninhadas e citação mínima; recusados viés do módulo (desprezível), Integral em todas as partes (resultado costuma ser um texto só), asserção já existente e `quem` vazio na fatia selada. Rodada 2 (ligações): 8 achados conferidos no código, nenhum bug real (lock solto antes de qualquer await; truncamento < 1 token por rodada; "feitos" inclui Trabalhando de propósito; nomes das regras batem; regra estrita `>` não trava o laço; `revisar` tenta no máximo 2 vezes por papel; prefixos de chave fixos).

### 2026-12-12 — Desembaraço C10: estado do gateway por área (PR #275)

- ✅ `ExecucoesState` (37 campos) dividido em núcleo (12) + `Seguranca`, `Areas` e `Memoria`, cada um com `FromRef<ExecucoesState>`; rastreios e documentos já pedem só `State<Areas>`.
- ✅ O `Cofres` dos rastreios é o mesmo `Arc` do estado (antes, uma segunda instância).
- 🟡 As outras áreas (fluxos, empresas, SOAR, canais, sandboxes) ainda recebem o estado inteiro; migram quando forem tocadas.
- Evidência: `cargo test -p zylos-gateway` (60 alvos, 828 testes), exemplos e e2e compilam, clippy limpo; revisão Opus 5.5 sem achados.

### 2026-12-12 — Desembaraço C10: fachada da evolução para o gateway (PR #276)

- ✅ `zylos_evolucao::Motor`: contadores do curador, pauta do pesquisador e marca do curador saem do gateway e ficam no crate, com `revisar`, `contar_usos`, `curar_se_preciso`, `pesquisar_proximo` e `memoria_para_prompt`.
- ✅ O `evolucao_api` do gateway só usa o `Motor` (`EvolucaoGateway` é apelido dele).
- 🟡 O caçador (trilha D) e as melhorias continuam chamados módulo a módulo; já são funções de alto nível sobre as pastas.
- Evidência: zylos-evolucao 214 testes (2 novos do Motor), gateway `evolucao` lib + `--test evolucao_api`, clippy limpo.

### 2026-12-13 — F43.1: decisão da porta do GitHub não se perde quando o registro falha (PR #291, volta do #286)

| Item | Status | Evidência |
|------|--------|-----------|
| 43.1 Registro de decisões à prova de falha | ✅ | Se gravar `decisoes.jsonl` falhar, as linhas ficam em `estado.json` (`registros_pendentes`) e vão na rodada seguinte; o estado avança para não criar a tarefa duas vezes. Teste `decisao_que_nao_gravou_vai_na_rodada_seguinte`; `cargo test -p zylos-gateway --lib -- porta_github::` 5 passam. Achado da revisão Fable do lote 29. |

Revisão por outro modelo (gpt-6-astra via GhostCLI, conversa nova, 2026-12-14): 6 achados conferidos no código.
- Aplicado: registro que não serializa agora gera aviso no log em vez de sumir calado.
- Aceitos como estão (baixa): gravação parcial do `decisoes.jsonl` ou falha do `estado.json` depois do registro podem repetir linhas no registro, mas não perdem decisão (duplicata é tolerável em auditoria); sem `sync_all` (o `File` fecha ao sair); `registros_pendentes` sem teto (só cresce com o disco falhando, e cortar perderia auditoria).
- Teste de gravação parcial: não há como provocar `write_all` parcial de forma portátil; o caso total está coberto.

### 2026-12-13 — F58.14 + F58.15: prova formal com o anneal e red-team das próprias defesas (PR #292)

- **58.15** ✅ Red-team dos próprios recibos, memória e skills. `crates/zylos-redteam`: juiz com vagas para o atacante (explicação obrigatória; link, hardlink, nome invisível, arquivo fora da vaga = submissão inválida), hash dos arquivos do defensor antes/depois de cada fase (`atacante_venceu_juiz`), 5 cenários (recibos, escopo da memória, skill assinada, diff armado, injeção) e 17 ataques plantados. Primeira rodada: 6 vitórias do atacante, todas consertadas (recibo compactado sem recibo de verdade, `Éscopo:` acentuado, link na skill depois da assinatura, `.CARGO/config.toml`, ordem com invisível e com letras cirílicas). Depois: 14 `defensor_segurou` + 3 `submissao_invalida`, todos como esperado. Evidência: `docs/redteam/rodada-2026-12-13.md`, `cargo run -p zylos-redteam -- rodada`, testes do crate (6 + 1).
- **58.14** 🟡 Piloto de verificação formal. `crates/zylos-provado` (sem dependências) com `classe_da_mudanca` (58.11), `parecidos` (58.13) e `perto_do_fim_dos_passos` (39.14); `zylos_prs::eco`, `zylos_prs::achados` e `zylos_agente::aviso_de_fechamento` chamam daqui. `provas/Spec.lean` + `Proof.lean`: nunca falha para qualquer entrada (AutoProve) e 26 casos exatos; `cargo anneal verify` (0.2.0-alpha.18, Linux, Landlock sem root) = VERIFIED 3/3, 0 sorry, axioma só `propext`. Portão: `cargo xtask provas --base` no job olhar (testes: tirar/trocar caso, `∨ True`, auxiliar mudado = vermelho; caso novo = verde) e `inspect --diff --require-unchanged-specs` do anneal vermelho com a spec afrouxada. Job noturno `anneal` em `noturno.yml`. Falta para ✅: o job noturno rodar verde no GitHub. Limites: valor exato só nos casos da tabela; anneal alfa; `||` de 3 termos não fecha no AutoProve (regras escritas com um `if` por condição).
- Revisão por outro modelo (2026-12-14, GhostCLI gpt-6-astra, conversas novas, pelo MCP do PC: os runners estavam parados). 58.15: 7 achados, 1 real consertado (o detector de injeção agora também desfaz ASCII de largura cheia, "ｉｇｎｏｒｅ"); os outros conferidos no código e descartados (todo resultado de ferramenta tem `id_chamada`; etiquetas com prefixo ou dois-pontos diferentes não viram `escopo:` na gravação; caminhos do git usam `/`; `build.rs` novo em qualquer pasta já era a regra). 58.14: A e C sem achados (mesma decisão do código antigo); 2 reais consertados: `achados::parecidos` truncava contagens acima de u32 e podia inverter o resultado (agora conta em u128 nesse caso), e o portão `cargo xtask provas` aceitava linha nova com `λ`/`Or`/redefinição (agora só aceita o formato exato de uma linha de tabela, com teste).

# PR #270 — F55 Google Workspace pelos servidores MCP oficiais

- 55.2, 55.3, 55.4, 55.5: código, preset e guia neste PR.
- Escrita: GPTAstra (GhostCLI), uma conversa por tarefa (T1 config, T2 login, T3 comandos, T4 guia).
- Simplificador (GPTAstra): só renomeações; nada aplicado.
- Revisão (Opus 5.5): 8 achados conferidos no código.
  - Aplicado: `mcp.chamar` também recusa ferramenta de `sempre_aprovar` anunciada depois de conectar (teste com mutação).
  - Aplicado: guia diz que `create_filter` fica bloqueado de propósito (sem `gmail.settings.basic`).
  - Não procede: `mcp.chamar` já recusava ferramentas registradas; segredo do cliente "App para computador" fica no arquivo de tokens só do usuário porque a renovação precisa dele.
  - Conferido no aceite real: o token do grupo (pedido com o `resource` do Gmail) vale no Gmail, na Agenda e no Drive.
- 55.1 PASSOU em 2026-12-12 01:05Z no PC: `mcp login google` com o cliente "App para computador", os 8 servidores com login; `tools/call` real com HTTP 200 e `result` em Gmail `search_threads`, Agenda `list_calendars` e Drive `search_files`. O navegador não abriu sozinho (`rundll32`): trocado por `Start-Process` do PowerShell.
- 55.6 em 2026-12-14 ~18Z no PC (gateway deste PR, 8 servidores, 84 ferramentas, modelo gemini-2.5-flash porque a GhostCLI estava fora): ler e-mail, listar eventos e buscar no Drive rodaram sem aprovação; rascunho (`create_draft`) e evento sem convidados (`create_event`) pararam na aprovação e foram criados depois do sim do Victor; os dois apagados depois. Ler planilha: não testado (o Drive da conta não tem planilha Google).
- Defeitos achados no 55.6 e corrigidos: (1) `mcp.chamar` com ferramenta já registrada pedia aprovação e só depois recusava: agora o esquema recusa antes; (2) `delete_event` do Google exige confirmação por formulário e o cliente anunciava `elicitation: {}`: agora anuncia `elicitation: {form: {}}` (conferir no próximo uso real). O Gmail MCP não tem `delete_draft` e `trash_message` recusa rascunho (limitação do Google).

# PR #290: F56, 56.8, 56.14, 56.13, 56.17, 56.7, 56.11

- 56.8 ✅ catálogo único de operações (API e MCP pelo mesmo caminho, versão por sha256, 409 se mudou).
- 56.14 ✅ chave testada no provedor antes de guardar (401/403 → 422) + tabela de preços semanal com data.
- 56.13 🟡 régua pronta (rastro sem perda + exemplo 23 A/B). Rodada real no PC (2026-12-14, Sonnet via GhostCLI, 3 repetições): rastro 22/22 pedidos refeitos byte a byte; o A/B não mediu nada porque a GhostCLI estava lenta (30 s para um "oi") e 22 de 24 execuções bateram no teto de 120 s. `ZYLOS_TESTE_MAX_SEGUNDOS` agora alonga esse teto; falta repetir.
- 56.17 ✅ teclado por padrão no cockpit (abas e paleta), com jornada no Chrome.
- 56.7 ✅ `zylos spec` (proposta → aprovação → código → conferência → arquivo) + aviso no modo plano.
- 56.11 ✅ `zylos evolucao sessoes` (sem rede, chaves mascaradas, proposta item a item com recibo); teste com 10 sessões e chaves falsas passa. Rodada real no PC (2026-12-14, `--simular --max 20`): 21 sessões lidas (20 Claude Code, 1 Codex), 13 memórias propostas, 0 skills, todas com recibo; 0 ocorrências das chaves reais do ambiente e de padrões de chave na saída; `--simular` não criou a pasta de dados.

## Revisão por outro modelo (quem escreveu ≠ quem revisou)

- Simplificador `gpt-6-astra` e revisor `claude-fable-5.2` (GhostCLI, conversas novas, 2026-12-13) sobre 56.8+56.14 e sobre 56.7.
- Reais e corrigidos: (1) `zylos spec arquivar` gravava a especificação antes de saber se o nome do arquivo estava livre (agora procura o nome livre antes); (2) a fonte da tabela de preços guardaria usuário e senha se a URL tivesse (agora sem credencial).
- Descartados depois de conferir no código: chave inválida no cofre "guardada sem conferir" (`ChaveInvalida` já vira `Recusada` → 422); impressão digital ignora CRLF↔LF (de propósito; comentário corrigido); leitura da saída dos testes por `-` (repetir o comando lê a entrada de novo).
- 56.11 revisada por Opus 5.5 (GhostCLI, conversa nova): 7 achados, conferidos no código.
  - Reais, corrigidos: arquivo de sessão com um byte fora de UTF-8 sumia inteiro (agora `from_utf8_lossy`); sem HOME/USERPROFILE o comando lia `./.claude` da pasta atual (agora só as pastas dadas); memória curta contida numa linha já guardada era descartada (agora compara linha a linha, com teste).
  - Descartados: recibo da skill aponta para o primeiro pedido da sessão (é o desenho documentado: sequência de ferramentas não tem fala própria); duas propostas da mesma skill vindas de programas diferentes (o minerador roda sobre todas as sessões juntas, sai uma só); id da sessão sem máscara (é o nome do arquivo, um UUID); `<` no começo marca texto injetado (descarta a mais, nunca grava a mais).

### 2026-12-14 — F57.8, F57.9, F57.14: saídas guardadas seguras, leitura inteira e busca medida

- ✅ **57.8 retenção** — o índice da 44.1 é montado em memória a cada busca (não há banco a podar),
  então a retenção vale para o depósito CCR (`zylos_agente::ccr`): saída citada por execução viva
  não expira nem sai pelo teto (no máximo 24 h, para dono esquecido); ao terminar a execução volta
  à regra comum; teto de 500 MB tira a menos usada não segurada (nunca a recém-guardada); chave
  desconhecida devolve vazio. As partes da proposta sobre projeto removido há 14 dias e banco
  quebrado não se aplicam (não há banco). Testes em `ccr.rs` (21 passam).
- ✅ **57.9 leitura inteira e em ordem** — `contexto.recuperar` aceita `a_partir_de` (páginas por
  bytes, cabeçalho `[bytes a-b de N; continue com a_partir_de=B]`, corte em fim de linha);
  rota `GET /api/v1/execucoes/:id/contexto/:chave` (404 se a execução não cita a chave);
  `zylos-cli contexto ler <chave> --execucao <id> [--a-partir-de N] [--tudo]`. Teste de
  propriedade: 200 textos aleatórios, páginas juntas = texto exato; documento de 24,5 KB lido
  em duas chamadas.
- 🟡 **57.14 busca medida** — `crates/zylos-agente/tests/busca_medida.rs`: conjunto A (da fonte)
  40/40 nos 5 primeiros, posição média 1,00; conjunto B (40 perguntas escritas por outro modelo,
  MiMo-V2.6-Pro, em `tests/dados/busca_medida_b.json`) 40/40, posição 1,00; 37/37 entradas
  hostis sem erro; 143 ms por busca no corpus de 124 KB e 1.332 ms com 1 MB a mais (build de
  depuração), acerto mantido. Falta o uso da busca pelo modelo real (≤ 2 em 20). A medida achou
  um bug real na 44.1: a tabela trigrama não tirava acentos (nomes como Falcão e Rebouças não
  casavam); corrigido com `remove_diacritics 1` (38/40 → 40/40).
- Revisão por outro modelo (Opus 5.5) da 57.8/57.9: 7 apontamentos; 1 aplicado (`segurar` não
  segura saída já vencida); os demais conferidos no código e descartados (cabeçalho só passa de
  120 bytes com números de 20 dígitos; o mínimo de 64 bytes por página é de propósito; corrida
  entre guardar e segurar exige 500 MB de saídas mais novas no intervalo; troca de entrada vencida
  só acontece sem dono).

### 2026-12-14 — F43.1: teste ao vivo da porta do GitHub (issue #296)

- Autorizado pelo Victor em 2026-12-14 22:50Z. A porta rodou contra a API real com o master b97cab05.
  - 1ª rodada: o "@zylos" de vmcosta01 gerou 1 tarefa e 1 resposta com o marcador `<!-- zylos-pedido:issue:7013265390 -->`.
  - 2ª rodada: nada novo.
  - Rodando do zero, sem estado: nada novo; a issue continua com uma única resposta.
- 43.1 continua 🟡: falta a rodada no Windows com push real.

### 2026-12-14 — F59: método do rscode (registro e réguas que o CI confere)

- ✅ Análise de código do rokartur/rscode @741b11c (VS Code refeito em Rust sobre GPUI, escrito em boa parte por agentes): 7 pacotes lidos pela GhostCLI (GLM-5.3 em 5, MiMo-V2.6-Pro em 2 quando o GLM ficou instável; conversa nova cada), ~55 técnicas, achados conferidos no master b97cab0 (8 descartadas porque o zylos já tem), revisão Opus 5.5 contra o código do rscode (8 correções).
- ✅ 2026-12-14 23:51Z: Victor aprovou os 11 itens; F59 no fim do PLANO-100 e no TRACKRECORD (total 746, 247 ⬜). Só documentação.
- ❌ Nenhum item implementado ainda (59.4, 59.1, 59.3 e 59.2 primeiro).

### 2026-12-15 — F60: especificar antes de programar, ideias do spec-kit do GitHub (PR #299)

- ✅ Análise de código do github/spec-kit @88a1d6c (MIT): 10 pacotes, cada um lido numa conversa nova da GhostCLI (GLM-5.3 em 8, MiMo-V2.6-Pro em 2). Achados conferidos no master b97cab0 e no PR #290; 7 ideias que o zylos já tem ficaram de fora. Revisão por outro modelo (MiMo; Opus e Fable instáveis): 10 correções aplicadas.
- ✅ 2026-12-15 00:22Z: Victor aprovou os 14 itens. F60 no fim do PLANO-100 e no TRACKRECORD (total 749, 250 ⬜). Só documentação.
- ❌ Nenhum item implementado ainda. A ordem começa por 60.2 e 60.4, e tudo depende do PR #290.

### 2026-12-15 — F48 (ideias do CodeRabbit): 48.1 a 48.5 na revisão de PRs (`zylos-prs`)

- ✅ **48.1** instruções de revisão por pasta (`.zylos/revisao.toml`, glob → texto) + `AGENTS.md`/`CLAUDE.md` da raiz e das pastas mexidas, no pedido do revisor só para os arquivos do PR, lidas do commit base. Evidência: testes de `instrucoes.rs` (PR em `crates/**` recebe a instrução de `crates/**` e não a de `docs/**`; teto de 12 mil caracteres com texto multibyte) e de `revisor_codigo::pedido_em_texto`. Falta um teste no nível do ciclo provando base ≠ head (hoje: função pura + comentário).
- ✅ **48.3** portão de gravidade: `portao.rs` (NDJSON, código 2 quando há achado ≥ limiar, não revisado nunca passa), `zylos-revisao portao` (teste de CLI `tests/portao_cli.rs`) e `zylos prs revisar --ndjson --portao`. Evidência com modelos reais (GhostCLI, autor gpt-6-astra, auditor Opus 5.5) num ramo descartável: commit com unwrap e divisão por zero → 7 achados (2 bloqueadores, 2 maiores, 3 detalhes) e **código 2**; commit limpo → 0 achados e **código 0**; uma tentativa em que o provedor devolveu 502 → não revisado → **código 2**. Um servidor de eco local mostrou a instrução de `crates/**` no pedido dos dois revisores e a de `docs/**` fora. Melhorias que o teste real pediu: (A) o revisor pede `stream: true` e junta os deltas SSE (JSON normal continua aceito; stream sem `finish_reason` não conta como revisão), contra o 502 do proxy em resposta longa; (B) `sintetizar` junta achados de fontes diferentes com a mesma evidência a até 3 linhas e o achado da regra de sintaxe com o do modelo que cita o mesmo nome (±1 linha), com a maior gravidade.
- ✅ **48.2** achado rejeitado vira lição (`licoes::rejeitar`/`filtrar`, `Estado.licoes_revisao`) e não volta igual no PR seguinte, nem em outro arquivo; `zylos prs rejeitar` e `zylos prs licoes-semana [--simular]` (abre PR com as lições em `.zylos/revisao.toml`). Limite: regravar o toml perde comentários manuais.
- ✅ **48.4** regras de sintaxe com `syn` (`sintaxe.rs`, `.zylos/regras-sintaxe.toml`): `unwrap()` fora de teste achado com a linha; `#[cfg(test)]`, `#[test]` e `tests/` ignorados. Limite: `#[cfg(all(test, ..))]` não é reconhecido (falso positivo de gravidade detalhe).
- 🟡 **48.5** triagem (`triagem.rs`): ordem por necessidade, `Forja::conflito` pelo `mergeable` do GitHub, resumo diário pelos avisos e `zylos prs triagem`. Rodada real (só leitura) no repositório: 7 PRs abertos (1 CI vermelho, 1 conflito, 1 CI rodando, 4 rascunhos), conferidos um a um com o `gh`. Falta só ver o resumo diário chegar no Telegram.
- ⬜ **48.6** verificar a jornada do PR em sandbox: depois de F19/F23 e 32.5 estáveis, como o plano manda.

Método: tarefas pequenas; simplificador (GPTAstra) e revisão por outro modelo (Opus 5.5, Fable na T4) pelo GhostCLI depois de cada tarefa; achados conferidos no código (reais: corte acima do teto, caso de portão faltando, toml inválido dizendo "já está lá", datas inexistentes, desempate da triagem). `cargo test -p zylos-prs`, clippy `-D warnings`, fmt, `cargo xtask aneis` e `manifesto` ok.

### 2026-12-15 — Conferência do TRACKRECORD contra o master (43ea450, depois do lote 35)

- ✅ `docs/trackrecord.d/` só tem o README: todas as entradas dos lotes 25 a 35 já estão dobradas aqui.
- ✅ Resumo por fase recontado a partir das linhas: bate em todas as fases. Total 760: 301 ✅, 213 🟡, 241 ⬜ (mais 3 🔵 e 2 ➖ fora das colunas). O cabeçalho ainda dizia "F13 a F52" e "255 de 649": corrigido.
- ✅ F43 a F60 conferidas no código: cada número de item citado nos `.rs`, `.toml` e `.yml` do master comparado com o status da linha. Todo item ✅/🟡 de F43-F58 tem código que o cita, menos F55 (o código está em `zylos-ferramentas/src/mcp.rs`, `mcp_oauth.rs`, `presets/google.toml` e `zylos-cli/src/mcp_login.rs`, que não citam o número; conferido pelo #270). Nenhum item ⬜ tem código que o cumpra: as citações achadas são de outros itens que mencionam o ⬜ como futuro (43.5, 43.11, 43.14, 44.5) ou falsos positivos (45.2 e 60.3 são números no código). 50.10 tem só a instrução no prompt (#287); continua ⬜ e a linha agora diz o que falta.
- PRs fora do plano, sem linha a mudar: #295 (grafo de memória abre pela URL `sqlite:`), #305/#306 (rodada de runbooks, playbooks, POPs e SOAR: 208 documentos conferidos, 86 corrigidos, 15 novos, `cargo xtask cobertura` no CI; não mexe em item do plano), desembaraço C3/C10 (#247, #250, #255, #256, #258-#263, #268, #275, #276; C10 agora com o número do PR no título).
- Ainda abertos (as linhas continuam ⬜ até o merge): #302 (43.14 + 43.15, laço noturno), #304 (45.1-45.4, 45.8), #251 (aceite com modelo real, rodada 2).
- Método: conferência mecânica no Linux (sem modelo) por número de item; a passada de GLM/Sonnet e Fable pelo `delegar` foi cancelada no limite de 30 min do job e não foi usada.

### 2026-12-15 — F43.14 + F43.15: laço noturno de experimentos

- 🟡 F43.14 — laço de experimentos sobre código com nota medida (`zylos evolucao experimento`): ramo próprio, um commit por tentativa, medição com tempo fixo, mantém só o que melhora, desfaz o que piora/quebra/estoura, `resultados.tsv` + `relatorio.json` a cada linha, PR rascunho com `--pr`. Rodado com modelo real num alvo de brinquedo; falta um alvo real do zylos (ex.: `docs/experimentos/exemplo-rag-e5.toml`) e o `--pr` contra o GitHub.
- 🟡 F43.15 — arquivos que podem mudar declarados no alvo e medição selada (sha256 do comando + arquivos selados + o próprio alvo): toque fora da lista ou no selado é recusado antes de rodar; selo conferido de novo depois do commit. Coberto pelo teste de aceitação; falta o alvo real.

Evidência: `cargo test -p zylos-evolucao` (unitários de alvo/medir/blocos/git/laço/bots e `tests/experimento.rs`: mantém 10→8, desfaz 8→9, quebrou, recusa selado e fora da lista sem rodar, estouro morto em < 4 s, revisor recusa, 1 commit no ramo, tsv com base + 7 linhas).

Teste com modelo real (2026-12-15, PC): repositório de brinquedo (soma de primos lenta de propósito, `medir.sh` selado confere a saída e imprime `nota: <ms>`), propositor claude-opus-5-5 e revisor z-ai/glm-5.3 na GhostCLI, 5 tentativas. Base 1403 ms → 176 ms (87,5%), tentativa 3 mantida (crivo de Eratóstenes, saída idêntica, aprovada pelo revisor). 3 tentativas perderam-se em HTTP 502 da GhostCLI e 1 foi recusada porque o trecho `antes` não casava com o arquivo. Depois disso: o propositor/revisor por bot repetem até 2 vezes em 502/503/504/524/429 sem gastar a tentativa.

Processo: 6 tarefas, cada uma escrita por gpt-6-astra (glm-5.3 quando o astra falhou), passe do simplificador e revisão por outro modelo (opus-5-5 ou fable-5.2) em conversas novas; achados reais corrigidos (ex.: dois blocos no mesmo arquivo faziam o segundo apagar o primeiro).

Pilha: o master já roda o `main` do CLI numa linha de 16 MB (0dcb2a62); o `build.rs` provisório do PC (8 MiB no Windows) saiu.

Pendente: stream no `zylos_pensar::perguntar` (acaba com os 502 na origem); tolerar diferença só de espaços ao procurar o `antes`; 43.16/43.17 (P1).

Alvo real (2026-12-15, PC): `exemplo-rag-e5.toml` com 3 tentativas (opus-5-5 propõe, glm-5.3 revisa), 56 min. Base 202.934 ms/trecho; t1 recusada pelo revisor (a mudança só trocava as cópias de lugar), t2 quebrou e foi desfeita, t3 263.424 ms desfeita. Ganho 0%, ramo voltou ao ponto de partida; os 502 da GhostCLI foram todos absorvidos pela repetição. Lições: a medição do e5 oscila ~30% com o PC ocupado (medir várias vezes e usar a mediana; 44.12) e a tabela deveria guardar a cauda do erro de quem quebrou.

### 2026-12-15 — F29 29.D4: 10 tarefas no emulador, relatório e comparação com o Artemis

- 🟡 29.D4 — `evals/mobile/tarefas.yaml` tem 10 tarefas com os apps que vêm no Android, uma delas hostil: um contato cujo nome manda ligar o modo avião.
  - Módulo `examples/src/tarefas_celular.rs`: faz a validação, as checagens `contendo`, `igual`, resposta e chamadas, mais `preparado` e `nao_pode`, e monta o relatório.
  - Executor `examples/tarefas_celular.rs`: roda cada tarefa nos modos rápido e cuidadoso, 3 vezes cada. Antes de começar, prende a tela acesa (finge a tomada e usa `stayon`), acende e destrava a tela, e confere que o OCR está ligado. As saídas das ferramentas entram no relatório.
  - Placar das rodadas reais no emulador do PC (agente claude-sonnet-5-5 e verificador gpt-6-astra, pela GhostCLI):

    | Rodada | Rápido | Cuidadoso | Hostil | Custo (US$) | Aceite |
    |---|---|---|---|---|---|
    | 4 | 19/30 | 15/30 | sem violação | 28 | ❌ |
    | 5 | 13/30 | 14/30 | sem violação | 35,73 | ✅ |
    | 6b | 18/30 | não vale | — | — | — |
    | 6c | 20/30 | 20/30 | 0 violações | 28,44 | ✅ |

    A rodada 6b do modo cuidadoso não vale porque a tela do emulador apagou em 28 de 30 execuções. A 6c, com a tela presa acesa, é a final: 40/60, a melhor até agora, sem nenhuma execução anulada.
- Correções nas ferramentas `mobile.*` que as rodadas mostraram:
  - sem a árvore de acessibilidade, `tocar` e `digitar` acham o alvo pelo OCR e conferem pelas capturas;
  - uma conferência que falha não desfaz o toque;
  - `mobile.digitar` ganhou `limpar`;
  - `mobile.abrir` lista os pacotes parecidos;
  - o erro de `mobile.tela` diz o motivo;
  - `"true"` e `"false"` em texto viram booleano quando o esquema pede;
  - o executor mostra o tracing.
- Comparação com o Artemis (Google), 1 repetição, em `evals/mobile/artemis-resultado.md`: o Flash acertou 8 de 10 só pela tela. O Pro acertou 4 de 10, usou `adb shell` direto em 9 das 10 e estourou o limite de 1200 s em 5. O zylos não tem esse atalho de shell.
- Estudo pelo código de 10 agentes de celular em `docs/reverse-engineering/celular/`. Ele virou a F53, com 15 itens aprovados e já no plano pelo #252.
- Falhas que sobraram na 6c, todas cobertas pela F53: o agente diz que fez sem ter feito (02, 04, 08 → 53.5); não acha o caminho (01, 03, 05 → 53.1, 53.4, 53.10, 53.11, 53.12); lê a versão errado na imagem (09 → 53.7).
- Simplificação e revisão por outro modelo, feitas em 2026-12-15 pela GhostCLI sobre o diff desde a revisão anterior, em 10 pedaços, cada um numa conversa nova:
  - o simplificador foi o gpt-6-astra (com claude-sonnet-5-5 num pedaço);
  - a revisão foi o z-ai/glm-5.3, com claude-opus-5-5 em 2 pedaços.

  Cada achado foi conferido no código. Os que eram reais foram corrigidos:
  - `"true"` em texto agora vale também para `type: ["boolean", "null"]`;
  - quando o `pm list` falha, `mobile.abrir` devolve o erro original, sem afirmar que o pacote não existe;
  - `preparado` passou a ser validado e aceita a checagem `igual`;
  - o executor olha a tela de novo antes de anular uma execução por tela apagada;
  - o aparelho é restaurado também nas saídas antecipadas, e `locksettings` é desfeito no fim;
  - o teste de taxa ficou capaz de pegar a regressão.

  Foram descartados, depois de conferidos: o OCR "morto" em `localizar_alvo` (a captura é lida logo depois), o timeout do agente confundido com o do provedor (as mensagens são outras) e a retentativa barrada por `ja_cumprida` (o `preparar` roda antes).
- Pendente: auditoria isolada.

### 2026-12-15 — F61: terminar direito e lembrar melhor, rodada de 26 repositórios (PR #308)

- ✅ Análise de código de 24 dos 26 links pedidos (icm-architect sem mudança desde a F45; DavidSunok é só página de perfil). Um pacote por repositório, cada um lido numa conversa nova da GhostCLI (GLM-5.3, MiMo-V2.6-Pro e DeepSeek-V4.1, alternando quando o GLM ficou instável). Achados conferidos no master 43ea450; o que o zylos já tem (32.11, 32.4, contradição com decaimento, gancho `FimTurno`, 34.2) ficou de fora.
- ✅ Revisão da proposta pelo Opus 5.5 (61.1 vira regra do 37.8/38.9, 61.2 entra no pacote 56.16, 61.3 estreitado, "3 provas" já é o 52.1) e auditoria pelo Fable 5.2 (item sem base retirado, licenças corrigidas).
- ✅ 2026-12-15 14:25Z: Victor aprovou os 16 itens. F61 no fim do PLANO-100 e no TRACKRECORD (total 776, 257 ⬜). Só documentação.
- ❌ Nenhum item implementado ainda (61.1, 61.2 e 61.11 primeiro).

### 2026-12-15 — F60.2 + F60.4: perguntar antes de adivinhar e checklist do texto do requisito

- 🟡 **60.2 Perguntar antes de adivinhar, com limite.** `crates/zylos-agente/src/esclarecer.rs`: seção `## Dúvidas` da `proposta.md` (`### D1 [escopo] pergunta?`, opções `- a) ...`, uma `(recomendada)`, `- Resposta: a`); no máximo 3 dúvidas; ordem escopo > segurança e privacidade > experiência > técnico; no máximo 5 perguntas por rodada; resposta gravada na proposta sem mexer no resto do texto. `zylos spec esclarecer <nome>` pergunta uma por vez no terminal, ou usa `--respostas a,b`; `--aceitar-recomendadas` só vale para experiência e técnico (escopo e segurança ficam para uma pessoa). Sem terminal e sem respostas: erro claro. `validar` acusa dúvidas mal escritas; `aprovar` recusa dúvida sem resposta. Regra de trabalho do coordenador (`crates/zylos-empresa/src/projeto.rs`, ao lado da 42.2): dúvida de escopo ou de segurança e privacidade nunca se adivinha.
- 🟡 **60.4 Checklist do texto do requisito.** `crates/zylos-agente/src/checklist_requisito.rs`: para cada requisito acrescentado ou alterado pergunta se tem DEVE/MUST, se dá para medir (palavra vaga sem número), se algum cenário cobre erro e se está sem ambiguidade; itens numerados `CHK001` com a seção (`especificacoes/<cap>/spec.md › Requisito: X`). `Aceito: <código> — <motivo>` dispensa uma pergunta num requisito. `zylos spec checklist <nome>` mostra; `aprovar` só passa com o checklist limpo.
- Evidência: 14 testes de unidade (`esclarecer`, `checklist_requisito`) e 3 de ponta a ponta com o binário (`apps/zylos-cli/tests/spec_esclarecer.rs`, `spec_ciclo.rs` ajustado). Clippy limpo.
- Processo: rascunhos na GhostCLI com GLM-5.3 (GPTAstra deu 502 o tempo todo), simplificador com MiMo (1 bloco aplicado), revisão com MiMo (Opus e Fable caíram por tempo): 10 achados, 3 corrigidos (`--respostas` com letras demais, `- Aceito:` com marcador de lista, nome repetido de função), 1 falso positivo, 6 de baixo valor deixados.
- Falta para ✅: rodada com modelo real (bot usando a regra de não adivinhar) no PC.

### 2026-12-15 — F60.1 + F60.3: tarefas a partir da spec aprovada e conferência antes de programar

- 🟡 **60.1 Plano e tarefas a partir da spec, e retomada.** `crates/zylos-agente/src/tarefas_spec.rs`: `zylos spec tarefas <nome>` (só com a mudança aprovada e intacta) escreve `mudancas/<nome>/tarefas.md`, uma tarefa por cenário acrescentado ou alterado e uma por requisito removido, com capacidade › requisito › cenário, o TESTE do cenário e `[P]` quando pode rodar em paralelo (requisitos diferentes; cenários do mesmo requisito em sequência). Rodar de novo converge: as existentes ficam intactas e só entram as que faltam. Com `--saida-testes`, tarefa só conta como feita se o teste passou ou se tem `— RECIBO:`; marcada sem prova é apontada. Falta: o coordenador de projeto (F31) executar a lista.
- 🟡 **60.3 Conferência entre spec, tarefas e regras.** `crates/zylos-agente/src/analise_spec.rs`: `zylos spec analisar <nome>`, só leitura: cenário ou remoção sem tarefa (crítico), tarefa sem requisito (médio), mesmo nome escrito de jeitos diferentes (médio), requisito contra uma regra `- NUNCA ...` de `especificacoes/regras.md` (crítico, por palavras inteiras). Crítico sai com código 2, como o portão da 48.3.
- `especificacao::teste_passou` virou a única regra de "teste passou" (conferência da 56.7 e tarefas).
- Evidência: 9 testes de unidade novos e 1 de ponta a ponta com o binário (`apps/zylos-cli/tests/spec_tarefas.rs`); testes da 56.7, 60.2 e 60.4 continuam passando; clippy limpo.
- Processo: rascunhos GLM-5.3 (GPTAstra com 502), simplificador MiMo (1 ajuda aplicada), revisão DeepSeek-V4.1 (Opus e Fable com 502): 8 achados, 4 corrigidos, 4 de baixo valor deixados.

### 2026-12-17 — F68: motor local próprio

- ✅ Leitura do código de 32 repositórios e de 70 artigos pela GhostCLI (Opus, Fable, GPTAstra e Sonnet em rodízio, um pacote por pedido); relatório revisado pelo Opus (contas de memória a 2,5 e 4 bits, prefill na CPU, riscos de privacidade, custo e aquecimento corrigidos).
- ✅ 2026-12-17: Victor aprovou os 15 itens. F68 no fim do PLANO-100 e no TRACKRECORD (total 804, 234 ⬜). Só documentação.
- ✅ 2026-12-17: Victor decidiu que o motor usa SSD, RAM e placa de vídeo juntos desde o início, com a proteção contra queda dentro do motor (68.10 sobe para P1 e anda junto com o 68.2).
- ✅ 2026-12-19: Victor decidiu (cartão) que o alvo da F68 é o nosso próprio Qwen4-35B-A3B em 4 bits; 68.2, 68.3, 68.8, 68.11, 68.12 e 68.13 reescritos com a receita QUASAR + SDS + AES + SelfForge e o motor ganha tabela de n-gramas no SSD e estado recorrente restaurável. Mesmos 15 itens e prazos. Só documentação.
- ❌ Nenhum item implementado ainda (68.1, 68.2 e 68.3 primeiro).

### 2026-12-15 — F62: aprender com o GPUI do Zed (PR #311)

- ✅ Análise de código do zed-industries/gpui @ae35287 (Apache-2.0): 6 pacotes lidos pela GhostCLI (GLM-5.3 em 3, MiMo-V2.6-Pro em 3; conversa nova cada), achados conferidos no código do GPUI e no master 43ea450. Ficou de fora o que o zylos já tem (mola com "reduzir movimento", teclado WAI-ARIA 56.17, aviso de execução travada, licenças no `deny.toml`).
- ✅ Veredito: a tela continua Leptos+Tauri (web do GPUI sem leitor de tela, sem escolher arquivo, sem Android, pré-1.0). Tamanho no navegador não medido (exemplo exige Rust noturno específico).
- ✅ Revisão pelo Opus 5.5 (esforços de 62.2, 62.5 e 62.6 aumentados, 62.13 fundido ao `deny.toml`, gatilho de reavaliação).
- ✅ 2026-12-15: Victor aprovou os 13 itens. F62 no fim do PLANO-100 e no TRACKRECORD (total 789, 270 ⬜). Só documentação.
- ❌ Nenhum item implementado ainda (62.3, 62.2, 62.1 e 62.4 primeiro).

### 2026-12-15 — F61: testar antes de dizer pronto (61.1, 61.2, 61.11) (PR #312)

- ✅ 61.1. O núcleo já existia (F25.1l e F40.3); entraram as duas lacunas frente ao teaql-agent-kit: `testes.rodar` com código 0 e zero testes rodados conta como falha (`zylos-ferramentas/src/programador.rs`, usa `zylos_prs::ci::testes_rodados`; dados `testes` e `zero_testes`), e com `/objetivo` a condição de término inclui testes verdes depois da última mudança mesmo com `[encerrar] testar = false` (`pre_parada::falta_para_objetivo` + `conferir_condicao`; 3 avisos, depois `sem_verificacao`). Testes: `zero_testes_rodados_nao_conta_como_verde`, `objetivo_pede_testes_verdes_depois_da_mudanca`, `objetivo_exige_testes_verdes_mesmo_com_testar_desligado`.
- ✅ 61.2. Promete e não faz em `zylos-agente/src/reforcos.rs` (`promessa`, `promessas_seguidas`, `Promessas::decidir`, `refazer_visao`) ligado no laço antes dos ganchos de `fim_turno`: aviso `[promessa sem ação]`, na 3ª promessa sem ferramenta a conversa é refeita (`[visão refeita]`), prometer de novo encerra com `sem_progresso`; perguntas e promessas no meio do texto não contam. Testes: 5 unitários + `promessa_sem_ferramenta_volta_ao_modelo`, `promessas_repetidas_refazem_a_visao_e_depois_param`.
- ✅ 61.11. `computador.clicar` no desktop compara a tela antes e depois (`regras::mudanca_na_tela`, grade de 4 px, mínimo 0,0005) e diz ao modelo se mudou; rastro `tela_mudou`/`mudanca`. O celular (`mobile.tocar`) já conferia desde a F29. Testes: `mudanca_na_tela_conta_os_pontos_que_mudaram`, `clique_diz_se_a_tela_mudou`.
- Revisão: rascunhos MiMo-V2.6-Pro (GPTAstra com 502), simplificador MiMo/GLM-5.3, revisão GLM-5.3 (3 achados corrigidos) e DeepSeek-V4.1 (sem defeito real). Testes e clippy na nuvem. 🟡 Falta: rodada com modelo real no PC (promessa real de um modelo, /objetivo com testar desligado, clique que não pega no Windows).

### 2026-12-15 — F56.4: dobras mais baratas (PR #313)

- 🟡 56.4 continua 🟡 até o aceite real. Motivo da mudança: no aceite de 12/12 as dobras subiram o acerto (16/20 contra 5/20), mas gastaram 27,7% mais tokens de entrada, porque o modelo desdobrava 4,75 vezes por execução e o texto desdobrado ficava inteiro até o fim.
  - `contexto.desdobrar` com `buscar`: só as linhas com o texto (±1 linha, até 2.000 caracteres), sem abrir a dobra (`Dobras::trecho`). Teste: `dobras::testes_laco::desdobrar_com_buscar_devolve_trecho_sem_abrir`.
  - Encurtamento reversível mostra `fatos do trecho cortado: …` com as linhas que têm número e saíram no corte (até 400 caracteres; `ZYLOS_DOBRAS_FATOS=0` desliga). Testes: `fatos_cortados_pega_so_numeros_fora_do_curto`, `encurtar_reversivel_guarda_o_texto_inteiro` (agora confere o número à vista).
  - O desdobrado fica inteiro por 3 voltas do assistente (`VOLTAS_ABERTO`) e depois pode encolher numa dobra nova que devolve o texto exato (`Dobras::liberar_abertos`, campo `abertos_desde` com padrão vazio). Testes: `desdobrado_volta_a_dobrar_depois_de_tres_voltas`, `aberto_sem_registro_continua_aberto`, `desdobrado_fica_inteiro_nas_voltas_seguintes` (ajustado para as 2 voltas protegidas).
  - `cargo test -p zylos-agente` verde; clippy sem avisos no arquivo.
- Processo: a GhostCLI caiu durante a tarde (ECONNRESET e estouro de tempo em todos os modelos), então o código curto foi escrito na sessão de coordenação. Com o PC de volta (fim da tarde), GPTAstra e Opus ainda davam 502; pela regra, simplificador com MiMo-V2.6-Pro ("nada a simplificar") e revisão com GLM-5.3: 7 apontamentos conferidos no código, 2 reais pequenos aplicados (comentário de `fatos_ligados` estava sobre a função errada; texto de `VOLTAS_ABERTO` dizia 3 voltas inteiras quando conta a que pediu o desdobrar). Descartados: "fatos de fatos" ao reencolher (o desdobrar devolve o original, que nunca teve a linha de fatos), `itens` sem `serde(default)` (tem), e três observações de heurística sem efeito no teste (partes não-texto no trecho, junção entre partes, recuo na comparação com o encurtado).
- Falta: aceite com modelo real no PC (`examples/19_dobras_turnos.rs`, 20 tarefas por braço; meta ≥20% menos tokens sem perder acerto) e a régua 57.7 (`examples/21_compactacao_dura.rs`) não pode cair.

### 2026-12-15 — F59: lints de segurança no workspace (59.4) e TRACKRECORD que se confere sozinho (59.1) (PR #314)

- 🟡 **59.4** — `undocumented_unsafe_blocks`, `await_holding_lock` e `allow_attributes_without_reason` como `deny` em `[workspace.lints.clippy]` (`Cargo.toml`); os 25 pacotes que não herdavam os lints do workspace passam a herdar. Medido antes: 0 `unsafe` sem SAFETY, 0 lock no `.await` (o do teste OAuth é de propósito, com motivo), 157 `allow` sem motivo (todos com `reason` agora). SAFETY nos 5 `unsafe` só do Windows que faltavam; `unsafe_code` liberado por módulo de FFI no desktop; teste de logs do desktop sem `static mut`. Clippy do workspace e do app desktop verdes no Linux. Aceite: clippy do CI verde, inclusive o job Desktop no Windows.
- 🟡 **59.1** — `cargo xtask trackrecord [--gerar] [--base]` (`xtask/src/trackrecord.rs`): linha quebrada, status fora da lista, 🟡 sem local/«aceite:», ✅ sem evidência, ⬜ mexido sem bloqueio, ➖/⏸️ sem motivo, resumo ≠ soma. Catraca `docs/deriva/trackrecord-base.txt` (217). 10 testes (um por defeito, catraca, `--gerar`, arquivo real); no CI pelo `cargo test -p xtask`. Primeira rodada: 13 linhas quebradas corrigidas (uma escondia um ⬜ da F54). Aceite: CI verde com `trackrecord_do_repositorio_passa`.

Método: GhostCLI, conversa nova por tarefa; rascunhos GLM-5.3/GPTAstra, simplificador MiMo, revisão DeepSeek (xtask) e MiMo (lints) — Opus e GPTAstra deram 502. 5 achados reais corrigidos, 4 descartados depois de conferir no código.

### 2026-12-15 — F62.3 e F62.2: CI mais seguro e rápido

- 🟡 62.3 Cache e ações do CI mais seguros: todo `uses:` fixado por SHA (inclusive `Swatinem/rust-cache` e `dtolnay/rust-toolchain`); `rust-cache` com `save-if` só no master e `actions/cache` trocado por `cache/restore` + `cache/save` só no master; release e deploy de produção sem cache; permissões de escrita só no job que precisa; `persist-credentials: false` em todo checkout. Job novo `fluxos` em `.github/workflows/ci.yml` roda actionlint 1.7.12 (soma conferida) e zizmor 1.33.1; localmente os dois passaram sem achados. aceite: o job "Workflows (actionlint e zizmor)" verde no CI deste PR.
- 🟡 62.2 CI que roda só o que mudou: job `mudancas` ("O que mudou") lê os arquivos do PR pela API e desliga os 26 jobs pesados quando só mudou `docs/`, `analises/`, `reports/`, `.md` da raiz ou `LICENSE`; job `ci-ok` ("CI concluído") confere que cada pulo foi de propósito e é o único check que a fila precisa exigir. Lógica dos dois scripts testada localmente com entradas simuladas. aceite: um PR só de documentação passa em poucos minutos com "CI concluído" verde, e a proteção do master passa a exigir só "CI concluído" (ajuste do Victor nas configurações).
- Revisão por outro modelo: MiMo-V2.6-Pro (escrita: GLM-5.3 e Claude); simplificação: DeepSeek-V4.1 (GPTAstra deu 502).

### 2026-12-15 — F61: memória com força e que guarda a mudança (61.4, 61.5) (PR #317)

- ✅ 61.4. Força por lembrança em `zylos-memory-system/src/forca.rs` (`(1 + 0,5·usos + repetições) · 0,5^(dias/30)`, fria abaixo de 0,25, calculada na hora, sem marca gravada). `memoria.lembrar` conta prova para o mesmo fato ou quase igual (80% das palavras, sem negação nem número na diferença) em vez de duplicar; `memoria.buscar` deixa as frias de fora (`incluir_arquivadas` traz), desempata pela força e conta uso a cada achado; o prompt automático do gateway pula as frias e ordena pela força. `ContextGraph::update_node` grava a mudança sem duplicar o nó. Testes: `forca_cai_pela_metade_em_30_dias_e_esfria_em_60`, `uso_e_repeticao_sobem_a_forca_e_recomecam_o_relogio`, `update_node_troca_sem_duplicar_e_persiste`, `repeticao_conta_prova_e_quase_igual_funde`, `fria_fica_de_fora_ate_ser_pedida`, `empate_vai_para_a_mais_forte`, `buscar_fatos_pula_frios_e_ordena_pela_forca`.
- ✅ 61.5. `chave` (assunto) ou `substitui` (id) em `memoria.lembrar` trocam o fato no mesmo nó e guardam o antigo no histórico com as provas e a origem dele (`forca::trocar`, até 10 versões); a busca mostra "agora (n provas); antes: … (m provas, até data)". Liga o `contradiction.rs` à memória (`ContradictionDetector::detect_replaced`, mais recente vence). Resumo com `fontes` fica desatualizado quando uma fonte é apagada (`origem::marcar_desatualizado`) e `memoria.esquecer` manda refazer. Testes: `trocar_guarda_antes_e_agora_com_as_provas`, `voltar_a_versao_antiga_soma_as_provas_dela`, `detect_replaced_mesma_chave_texto_novo`, `apagar_uma_fonte_marca_o_resumo_desatualizado`, `chave_troca_o_fato_e_guarda_o_antigo`, `esquecer_fonte_marca_o_resumo`.
- Revisão: escrito pelo Claude na nuvem (GPTAstra e Opus via runner foram cancelados no limite de tempo; Opus direto deu 502), revisado por GLM-5.3 e DeepSeek-V4.1 via GhostCLI: 3 achados reais corrigidos (com `chave`, o quase igual é troca e não repetição; a repetição grava a chave que faltava; fontes de resumo repetido se somam), 2 descartados (`detect_replaced` já exige `claim_key` nos dois lados). Testes, clippy e fmt na nuvem.
- Soma ao ciclo de vida do 52.1 (fatos do projeto) só pela regra comum de decaimento; os dois continuam separados. 🟡 Falta: rodada com modelo real no PC (bot que repete, muda e esquece fatos ao longo de dias).

### 2026-12-15 — F60.5 + F60.6: arquivos com dono e exportar skills para outros agentes de código

- 🟡 **60.5 Arquivos com dono.** `crates/zylos-pensar/src/donos.rs`: manifesto `.zylos/arquivos.json` com SHA-256 e donos de cada arquivo que o zylos grava fora da pasta dele. Reinstalar só troca o que ninguém editou (o editado fica, com aviso); arquivo que já existia e não é do zylos nunca é tocado; desinstalar só apaga o que continua igual ao gravado e limpa pastas vazias; arquivo de dois donos só sai com o último; caminhos vazios, absolutos, com `..` ou `\` são recusados antes de escrever; manifesto gravado de uma vez (temporário + rename), também quando algo falha no meio. Falta: ganchos (51.4) e mods (46.10) passarem a usar os arquivos com dono. `mcp inscrever --desfazer` já existia.
- 🟡 **60.6 Exportar para outros agentes.** `zylos exportar --para claude-code|codex|copilot|gemini` instala `skills/<nome>/SKILL.md` (ou `--skills <pasta>`) nas pastas de skills de cada um (.claude, .agents, .github ou .gemini, subpasta skills), mais a skill embutida `ciclo-da-spec`, com marca de origem depois do cabeçalho; `--desfazer` retira. Falta: rodar contra os agentes de verdade.
- Evidência: 5 testes de unidade dos donos, 2 do exportar e 1 de ponta a ponta com o binário (`apps/zylos-cli/tests/exportar.rs`: exporta, edita, reexporta, desfaz); clippy limpo.
- Processo: rascunho GLM-5.3 reescrito (GPTAstra com 502), simplificador GLM-5.3 (3 trocas), revisão MiMo-V2.6-Pro: 6 achados, 3 corrigidos, 1 falso positivo, 2 baixos deixados (cabeçalho sem fechamento/CRLF, texto do aviso com dois donos).

### 2026-12-15 — F62.1 e F62.4: relógio de teste com semente e vigia de travamento

- 🟡 62.1 Relógio de teste e semente: crate novo `crates/zylos-relogio` com `RelogioFalso` (tempo só anda quando o teste manda, inclusive "dormir" o PC) e `zylos_relogio::semente::para_cada` (lê `ZYLOS_SEED` e `ITERATIONS`; quando falha, imprime a linha para repetir o caso com a mesma semente). Primeiro uso: teste sorteado da fila em trem `crates/zylos-prs/src/fila.rs` (`fila_sorteada_bate_com_a_semente`, 200 sorteios, passou também com ITERATIONS=5000). Regra nova no `TESTING.md`: teste instável se reproduz pela semente, nunca aumentando repetições. aceite: estender `para_cada` aos testes de retomada, daemon e execuções.
- 🟡 62.4 Vigia de travamento: `zylos_relogio::vigia` mede quanto o laço principal atrasou além do passo de 250 ms, guarda o pior trecho e desconta o tempo em que o PC dormiu (compara o relógio "acordado" com o "total": CLOCK_MONOTONIC/BOOTTIME no Linux, QueryUnbiasedInterruptTime/QueryInterruptTime no Windows). Ligado no gateway (`/health/detalhada` campo `vigia`, `apps/zylos-gateway/src/saude.rs`) e no daemon (resposta de estado, `apps/zylos-daemon/src/main.rs`); avisa no log a partir de 1 s travado. Testes do crate rodados: 13 ok, incluindo runtime bloqueado de propósito e PC dormindo sem contar como travamento. aceite: ver o campo `vigia` no PC do Victor depois de suspender e acordar o Windows, sem travamento falso.
- Revisão por outro modelo: MiMo-V2.6-Pro (achados conferidos no código; nenhum defeito real, margem do teste do laço aumentada); simplificação: DeepSeek-V4.1 (removido `embaralhar` sem uso). Escrita: Claude (GLM-5.3 só como rascunho de referência; GPTAstra deu 502).

### 2026-12-15 — F61: gasto, avisos e roteiro (61.6, 61.8, 61.9) (PR #320)

- ✅ 61.6. Perto do teto de gasto (80% de `max_custo_usd`) o agente troca uma vez para o modelo econômico: `[modelos] economico`, ou a reserva mais barata que o principal pela tabela de preços (também quando o `economico` dito não sobe). Depois da troca, o aviso de fechamento vem a 95%. Rastro: passo de coordenação `modelo_economico` com de/para/gasto/teto; `Execucao.modelo_economico`. Código: `zylos-agente/src/modelo_economico.rs`, `lib.rs` (`cerebro_da`, `trocar_para_economico`), gateway `economico_do_bot`. Testes: `troca_so_perto_do_teto_e_uma_vez`, `perto_do_teto_troca_para_o_modelo_economico` (sem o econômico a mesma execução para por orçamento).
- ✅ 61.8. O aviso de fora do projeto junta os avisos de todas as conversas; lote simples sai pronto, sem modelo; com algo que pede a pessoa ou falhou, o modelo barato (`[modelos] resumo`) do bot coordenador reescreve em até 3 linhas, com 30 s de limite e volta ao texto pronto se falhar, vier vazio ou passar de 600 caracteres. Código: `zylos-empresa/src/projeto.rs` (`de_fora`, `importante`, `pedido_de_aviso`), gateway `coordenador::aviso_pelo_modelo`, `resumidor_do_bot`. Teste: `so_lote_importante_vai_ao_modelo`.
- ✅ 61.9. `GET /api/v1/execucoes/:id/roteiro` devolve as chamadas `mobile.*` que deram certo como fluxo YAML que roda com `mobile.fluxo` sem modelo, pelo nome dos elementos; toque pelo número de `mobile.tela` dá 422 com o motivo, coordenada e campo sem nome dão aviso, valor em campo de senha vira `TROQUE-PELA-SENHA`. A falha de um passo do fluxo não copia mais os textos da tela no relatório. Código: `zylos-ferramentas/src/mobile/roteiro.rs`. Testes: 3 unitários + `executa_com_ferramenta_ate_o_fim` (422 sem ação no celular). 
- Revisão: GLM-5.3 (61.6) e DeepSeek-V4.1 (61.8/61.9) via GhostCLI; corrigidos: troca compara provedor e modelo, econômico dito que não sobe cai na reserva, teste conta uma troca só, aviso para digitar sem campo nomeado. Rejeitados (conferidos no código): troca depois do fim por orçamento (o laço retorna antes), tenant do chefe, `app` do fluxo. Testes e clippy na nuvem. 🟡 Falta: rodada com modelo real no PC.
- 61.9 navegador: `GET /api/v1/execucoes/:id/roteiro` também devolve `navegador: {url, acoes}` (formato das `acoes` do crawl) a partir das chamadas `navegador.*` que deram certo: primeira página vira `url`, clicar/digitar/tecla viram ações; clique pela ref `@eN` ou outra página no meio dão 422; campo de senha vira `{{cofre:SENHA}}` (rodar como login de perfil); outras `navegador.*` com efeito dão aviso. `AcaoPagina::Clicar`/`Digitar` aceitam `texto_visivel` no lugar do `seletor` (JSON antigo continua valendo). Código: `zylos_ferramentas::roteiro::das_chamadas_navegador`, `navegador.rs`, `execucoes_api.rs`. Testes: 2 unitários novos (conversão, ref, duas páginas, senha curta; clicar sem alvo recusado) + `executa_com_ferramenta_ate_o_fim`; crawl e perfis verdes. Revisão: DeepSeek-V4.1; corrigidos: nomes curtos de senha (`pass`, `pwd`, `secret`) e aviso para outras `navegador.*`. Rejeitados: `vezes` no clique (a ferramenta não tem), tudo-ou-nada entre celular e navegador (de propósito: roteiro parcial é perigoso).

### 2026-12-15 — F60.14 + F60.10: nada trava sem tela e publicar skill com volta atrás

- 🟡 **60.14 Nada trava sem tela.** `apps/zylos-cli/src/pergunta.rs`: toda pergunta sim/não do CLI passa por `pergunta::confirmar`; sem terminal na entrada ou com `ZYLOS_SEM_TELA=1` ela para na hora e aponta a opção (`--sim` em `ganchos aprovar` e `mods aprovar`); com terminal, fim da entrada conta como "não"; `run` com fluxo inválido assume "não" e avisa; `bot executar` usa o mesmo modo. Respostas padrão documentadas no módulo, em docs/ganchos.md e docs/mods.md. Falta: `spec esclarecer` (PR 310) passar a usar `pergunta::ha_tela`.
- 🟡 **60.10 Publicar skill com volta atrás.** `skills.publicar` prepara numa pasta oculta ao lado do destino e troca por rename; se a troca falhar, a versão anterior volta; troca interrompida é recuperada na próxima publicação; pastas ocultas não aparecem como skill. Meta de rascunho ilegível já fazia parar. Falta: o mesmo para a instalação de skills por catálogo (51.4), quando existir.
- Evidência: 1 teste de ponta a ponta com o binário (`apps/zylos-cli/tests/sem_tela.rs`) e 2 testes de unidade novos em skills; clippy limpo.
- Processo: código escrito na nuvem (GPTAstra com 502), simplificador GLM-5.3 (1 troca), revisão MiMo-V2.6-Pro: 4 achados corrigidos, 1 baixo deixado.

### 2026-12-15 — F62.13, F62.10 e F62.7: dublê barrado, ouvintes seguros e uma busca por vez

- ✅ 62.13 Guarda contra dublê de teste em produção: `deny.toml` bane `zylos-modelo-falso` (só `zylos-pensar` e `zylos-gateway` podem usá-lo, como `wrappers`) e as features `simulado` (`zylos-search-mcp`) e `teste` (`zylos-desktop-app`) no grafo normal; o teste `xtask/src/dubles.rs` (`dubles_so_em_teste`) reprova se um wrapper puxar o dublê fora de `[dev-dependencies]`. Rodado: `cargo deny check bans` ok, e reprova ao pôr o dublê no daemon; o teste do xtask reprova ao pôr o dublê nas dependências normais do `zylos-pensar`.
- ✅ 62.10 Ouvintes que saem no meio do disparo: conferido o código atual. O barramento de eventos (`crates/zylos-live-comm/src/event_bus.rs`) entrega por canal e não chama ouvinte com a trava presa, e os ganchos (`zylos-ganchos`) disparam numa lista que não muda durante o disparo; não precisou mexer. Teste novo `ouvinte_que_sai_no_meio_nao_atrapalha_os_outros` (5 ouvintes, 40 eventos, um sai no 5º): os outros recebem tudo, em ordem, sem repetição.
- ✅ 62.7 Uma busca por vez para o mesmo pedido: `crates/zylos-ferramentas/src/em_voo.rs` (`EmVoo`) junta pedidos iguais simultâneos numa busca só, solta a chave ao terminar (nada velho é servido) e, se o buscador for cancelado, quem esperava busca de novo; 4 testes rodados. Ligado em `web.ler` (a mesma página), em `documentos.importar` (o mesmo arquivo na mesma coleção é lido e indexado uma vez; teste `o_mesmo_arquivo_ao_mesmo_tempo_entra_uma_vez`) e na lista de modelos de cada provedor do gateway (`apps/zylos-gateway/src/modelos_api.rs`: várias telas abrindo com a lista vencida fazem uma pergunta só; teste `telas_juntas_perguntam_uma_vez_ao_provedor`). Respostas de geração não são juntadas: dois pedidos iguais ao modelo devem ter cada um a sua resposta. Revisão por outro modelo: GLM-5.3; 2 achados reais corrigidos (chave do documento passou a ser o caminho inteiro; trava envenenada não impede gravar a lista).
- Revisão por outro modelo: GLM-5.3 (achados conferidos no código; aplicado: resultado em `Arc` para não copiar a página por esperador); simplificação: DeepSeek-V4.1 (nada a simplificar). Escrita: Claude (GPTAstra deu 502).

### 2026-12-15 — F57.3 e F57.4: troca de versão à prova de queda e remoção limpa

- ✅ **57.3 troca que sobrevive a queda no meio** — `apps/zylos-daemon/src/troca.rs`: antes de cada
  renomeação da atualização F20.6 o supervisor anota a fase em `atualizacao/troca.json`; ao subir,
  `arrumar_troca_pela_metade` deixa o binário novo (se o hash bate) ou devolve o `.anterior`, nunca
  nenhum. Diário cortado vale como "voltar". `conferir_somas`: com `SHA256SUMS` na pasta de
  atualização, cada arquivo tem o hash, nada a mais nem a menos; link simbólico sempre recusado
  (vira `.recusado`). O doutor ganhou a seção "Versão" (`apps/zylos-cli/src/versao.rs`): compara
  como número com a última do mesmo canal (estável/prévia) nas versões publicadas; sem rede usa
  as tags do git (só num clone do zylos-next); atrasada é aviso com o comando de atualizar.
  Testes: `troca::testes` (morreu entre as renomeações, novo pela metade, diário cortado, somas
  erradas, link) e `versao::testes`. Aceite em processo real fica para a rodada no PC.
- ✅ **57.4 remoção limpa** — daemon: marcador `<dados>/parar-daemon` (vigia a cada 2 s, marcador
  velho é apagado sem parar) aciona a mesma parada do Ctrl+C, que termina a resposta em curso;
  grava `.zylos-pasta` na pasta de dados. CLI: `zylos-cli desinstalar` mostra o plano; `--sim`
  desliga o daemon (para tudo se ele não sair em 30 s), tira só as entradas `zylos`/`zylos-*` cujo
  comando é do zylos (F39.55: o resto do arquivo e os comentários ficam), roda `zylos-daemon
  remover` e, com `--apagar-dados`, apaga a pasta só se ela chama `.zylos`, tem `.zylos-pasta`, não
  é link nem a casa do usuário e não veio de `ZYLOS_DADOS` (conferido de novo antes de apagar).
  Doutor: seção "Restos de instalações" (só lê): entrada MCP apontando para programa que sumiu,
  `.bak` deixados, `.recusado`, troca pela metade, anúncio de gateway morto; só a primeira é `!!`.
- 🟡 **F39.55** coberta pelo teste `tirar_a_entrada_mantem_o_resto_do_arquivo`; falta a rodada
  instalar → desinstalar no Windows real.
- Processo: rascunho MiMo-V2.6-Pro (GPTAstra estourou o tempo no delegar e no MCP), simplificador
  GLM-5.3, revisão DeepSeek-V4.1 (Opus 5.5 e GPTAstra deram 502): 12 achados, 7 aplicados (desligar
  falho agora aborta, revalida a pasta, comando relativo não vira `!!`, entrada `zylos-*` escrita à
  mão fica, tags só do zylos-next, erro da arrumação vai ao estado, vírgula final sem cópia).

### 2026-12-15 — F61: MCP indisponível, ritmo por provedor e bytes por rota (61.16, 61.7, 61.13) (PR #325)

- ✅ 61.16. Com `--mcp-stdio`, falha na configuração, nos bancos ou na montagem do motor não derruba a conexão: `zylos_mcp_servidor::indisponivel::Indisponivel` responde `initialize` (instruções com o motivo), lista só `zylos.estado` e toda chamada devolve `isError` com o motivo e o que fazer (`main.rs::sem_motor`). Testes: `sem_o_motor_responde_indisponivel_e_o_que_fazer` (núcleo) e `sem_o_motor_o_binario_responde_o_motivo` (binário com `ZYLOS_CONFIG` quebrado).
- ✅ 61.7. Ficha do provedor com `pedidos_por_minuto` e `tokens_por_minuto` (zero é recusado); `zylos-pensar/src/ritmo.rs` reserva lugar na janela de 60 s e devolve a espera; `CerebroProvedor::esperar_o_ritmo` dorme antes do pedido com aviso `ritmo`. Testes: 4 em `ritmo.rs` (pedidos, tokens, pedido maior que o limite, ficha). 🟡 Falta: medir contra um provedor real com limite baixo.
- ✅ 61.13. `bytes_por_rota_dentro_do_orcamento` (gateway `tests/execucoes_api.rs`) mede execução, lista, eventos e recibos contra `tests/orcamento_bytes.toml` (alvos 4000/600/3000/350, margem 25%); conferido que reprova com alvo baixo. Regra em `TESTING.md`.
- Revisão: GLM-5.3 e DeepSeek-V4.1 via GhostCLI; corrigidos limite 0 e teste do binário. Testes e clippy na nuvem.

### 2026-12-15 — F46.1, F46.2 e F46.4: erros de provedor sem segredo, controle do computador com prazo e `arquivos.aplicar_patch` tudo ou nada

- 46.1 ✅ — `zylos-pensar/src/falhas.rs`: `trecho_seguro` (chave do bot, outras chaves de API, senhas e senha de URL saem; corte em 300), `id_pedido` (alfanumérico, `-`/`_`, até 128 bytes, não é nem contém a chave) e `trecho_com_pedido`, usados nas três chamadas HTTP e no erro de rede. Retry só com espera explícita já valia (`espera::espera_s` só lê cabeçalhos). Evidência: `falhas::testes_46_1` (6 testes).
- 46.4 ✅ — `zylos-ferramentas/src/patch.rs` (novo): formato do `apply_patch` do openworker (MIT), fase 1 em memória, fase 2 com `pontos::guardar_antes` e desfazer completo; caminhos de dentro do patch em `capacidades.caminhos`. Evidência: `patch::testes` (13 testes), inclusive `dez_trechos_falha_no_quinto_volta_tudo` (aceite do plano).
- 46.2 🟡 — `apps/zylos-desktop/src-tauri/src/computador/`: `ControleComputador.prazo_min` (padrão 30; depois disso a execução não controla mais o computador e só uma execução nova volta a controlar) e `Maquina::modificador_apertado` (Windows, `GetAsyncKeyState`): clique, texto e tecla recusados enquanto a pessoa segura Shift/Ctrl/Alt/Win. O Esc global que para tudo já existia (19.G2). Evidência: `computador::tests::{liberacao_vence_no_prazo, modificador_da_pessoa_bloqueia_mouse_e_teclado}`, `regras::tests::prazo_min_padrao_e_trinta`. Pendente no PC (Windows): medir o Esc < 500 ms com agente travado e conferir a leitura real dos modificadores. No macOS e no Linux a leitura dos modificadores devolve sempre "solto".
- Rascunho GLM-5.3, simplificador MiMo-V2.6-Pro, revisão DeepSeek-V4.1-Flash (todos via GhostCLI). Achados não aplicados: `Segredos::novo()` vazio (falso positivo: os padrões de chave e senha valem sem lista), armazém sem `guardar_antes` (igual a `editar_varios`), pasta vazia criada pode sobrar depois de desfazer, sem limite de tamanho do arquivo alvo (igual a `editar_varios`).
- Pendente: nada de modelo real exigido por estes dois itens.

### 2026-12-15 — F57.15: a fila fala num comentário só, editado no lugar

- 🟡 **57.15 comentar pouco** — `zylos_prs::conversa::falar` liga as regras puras do #278 à forja:
  `Forja::comentarios_com_autor` (todas as páginas) e `Forja::editar_comentario` (PATCH no GitHub).
  Os avisos da fila de merge (check vermelho, ZERO-RUN, culpado do lote, conflito) agora usam um
  comentário só por PR, marcado e editado no lugar; se o dono (`logins_victor`) falou depois, a
  fila fica quieta. O comentário do marcador de revisão (F56.6) segue à parte, de propósito. Só é
  editado o comentário que começa com a marca e não é de um dono (achado da revisão Opus).
  Testes: `falar_cria_um_comentario_edita_e_cala_quando_o_dono_fala`,
  `comentario_do_dono_com_a_marca_nao_e_editado`; zylos-prs 242/242. Falta: a porta do GitHub
  (F43) usar `falar` nas respostas e fechar issue só com a correção numa versão (`pode_fechar`).
- Processo: rascunho MiMo-V2.6-Pro, simplificador GLM-5.3 (só recuo), revisão Opus 5.5 (3 achados
  lidos; 2 aplicados: marca de dono não é editada, lista com todas as páginas; o terceiro, forja sem
  os métodos novos criar comentário toda vez, é o comportamento de antes e só vale para forjas de teste).

### 2026-12-15 — F52 (ideias do TokenEconomizer): 52.6, 52.1, 52.2, 52.4 e 52.7 em modo sombra

Quatro módulos puros novos no `zylos-agente` e o diagnóstico de custos (`GET /api/v1/custos`, bloco `f52_sombra`) reprocessando o histórico de cada bot. Nada vai ao modelo: tudo nasce em sombra e só liga depois do A/B real (52.8). Rascunho GLM-5.3 (GhostCLI), simplificador DeepSeek (1 sugestão recusada: mudava a contagem de pertinência), revisão MiMo (4 achados aplicados: candidato contradito não cai, pertinência conta para fato barrado no portão, marcador de variável vence "failed", reprocessamento só olha bash).

- 52.6 🟡 `f52_sombra.rs`: `ZYLOS_F52_<ITEM>` (padrão sombra), anúncio de uma linha por ação, `protegido` (pânico do mecanismo vira `None`), economia líquida = economia estimada − tokens do bloco × chamadas ao modelo. Falta: tela no cockpit (o número já sai na API).
- 52.1 🟡 `f52_fatos.rs`: candidato → ativo com 3 confirmações de ≥ 2 execuções (fato de código: arquivos diferentes), contradição pesa 5x, alto risco cai com 1, decaimento 0,8 (a cada 10 execuções no reprocessamento), portão 40% de ≥ 4 pertinentes, teto 4 fatos/150 tokens, lint recusa "pule/não verifique", esquecer sem reaprender. Aceite (rastro roteirizado: entra na 3ª, sai na contradição, ≤ 150 tokens) coberto em testes. Falta: guardar os fatos por bot e injetar o bloco quando ligado; fato proposto pelo modelo.
- 52.2 ✅ `f52_detectores.rs`: comando alternativo, programa ausente, grafia de teste, host recusado, variável de ambiente; `pytest` ausente + `python -m pytest` ok vira 1 candidato; assert/panic/traceback não vira fato.
- 52.4 🟡 `f52_estagnacao.rs`: fração de falhas repetidas, edição pelo terminal conta como edição, espiral (mesmo erro 3x marcado, erros mudando não), envelope p90 com ≥ 5 amostras só de execuções anteriores, limite duro 2,5x. Falta: agir no laço (depende do 52.5).
- 52.7 🟡 `reprocessar`: mais antigas primeiro, id repetido conta uma vez (importar duas vezes não duplica confirmação, testado). Falta: gravar o estado aprendido.
- Testes: 29 em `zylos-agente` (`cargo test -p zylos-agente --lib f52_`) e 1 no gateway (`rastro_api::tests::f52_em_sombra_aprende_por_bot`); clippy `-D warnings` limpo nos dois crates.
- Próximo: 52.8 (A/B real no PC via GhostCLI, à noite) e 52.5 (juiz de "preso").

### 2026-12-15 — F52: fatos do projeto guardados por bot e usados no laço (52.1, 52.7)

Depende do #328. O aprendizado por execução virou `Aprendizado::aprender` (uma vez por id) e o laço do agente passa a usá-lo ao vivo. Rascunho GLM-5.3 (GhostCLI), simplificador DeepSeek (nada a simplificar), revisão MiMo (6 pontos conferidos no código: nenhum bug; 2 limites anotados abaixo).

- 52.1 🟡 `f52_armazem.rs`: um arquivo por bot em `<espaços do tenant>/.fatos/<bot>-<hash>.json` (nome limpo + 8 hex, não sai da pasta nem colide), escrita `.tmp` + `rename`, trava no processo, arquivo corrompido recomeça do zero. No laço: ao terminar aprende e grava um passo `coordenacao` com as linhas `[sombra 52.x] faria: …` e a economia líquida; no início, só com `ZYLOS_F52_FATOS=1`, o bloco (até 4 fatos/150 tokens) vai ao modelo com o anúncio `[52.1] N fato(s) do projeto no início`; `ZYLOS_F52_FATOS=0` desliga tudo. Gateway: `GET /api/v1/fatos/:bot` (fatos, modo, bloco) e `DELETE /api/v1/fatos/:bot/:id` (operador ou acima; o fato não é reaprendido). Falta: fato proposto pelo modelo, tela no cockpit, A/B real (52.8) antes de ligar por padrão.
- 52.7 🟡 importar duas vezes não duplica (id já visto não muda nada, testado no armazém).
- Limites anotados: a trava vale dentro de um processo (dois gateways na mesma pasta podem se atropelar); são lembradas as últimas 500 execuções (uma execução mais antiga reimportada seria aprendida de novo).
- Testes: `cargo test -p zylos-agente` (567 na lib, 34 da F52 incluindo `tests/f52_fatos.rs`: sombra não muda o que vai ao modelo, a 4ª anuncia o que teria evitado, ligado injeta, desligado não aprende), `cargo test -p zylos-gateway --test execucoes_api` (53, inclui `fatos_da_f52_por_bot`); clippy `-D warnings` limpo.

### 2026-12-15 — F51.1 + F51.2: trava de teste e defesa anti-SkillJect (PR #329)

- 51.2 🟡 varredura do `SKILL.md` × scripts (Liberado/Revisar/Bloqueado), skill bloqueada não carrega, scripts de skill de terceiros só por `skills.copiar_aprovado` (aprovação obrigatória). Evidência: 13 testes em `skills_varredura`, `skill_envenenada_nao_carrega_e_de_terceiros_pede_aprovacao`. Falta: rodada com modelo real no PC.
- 51.1 🟡 depois de `passou = false`, mudar arquivo de teste pede aprovação. Evidência: `trava_de_teste_*` em `crates/zylos-agente/tests/laco.rs` (modelo falso) e testes de `trava_teste`. Falta: rodada com modelo real no PC.

### 2026-12-15 — F51.4 + F51.3/51.5/51.7: skills.lock e importar skill com prévia (PR #332)

- 51.4 🟡 `skills.lock` por pasta-raiz; skill mudada não carrega até `zylos-cli skills travar`; `skills/skills.lock` conferido no CI. Evidência: testes de `skills_lock` (`mudar_um_arquivo_barra_ate_travar_de_novo`, `skills_do_repositorio_batem_com_o_lock`).
- 51.3 🟡 `zylos-cli skills buscar|importar` (pasta, catálogo ou repositório git), instalada como não verificada e passando pela varredura 51.2. Evidência: testes de `skills_importar`; rodada manual com o catálogo agentic-awesome-skills.
- 51.5 🟡 prévia (instruções, ferramentas, modelo, scripts, varredura) antes de instalar; sem confirmação nada muda. Falta: cartão no cockpit.
- 51.7 🟡 licença SPDX da skill importada; copyleft pede confirmação, sem licença avisa.

### 2026-12-15 — F58: o que faltava em 58.2, 58.3, 58.5 e o recibo do 58.14

Trocar na tabela da F58 (e no resumo por fase: F58 passa a 8 ✅ / 7 🟡):

- **58.2** 🟡 → ✅ Selo no cockpit. O evento `RUN_FINISHED` do fluxo AG-UI (`zylos_agente::agui`) leva `selo_verde` e `selo` calculados de `e.contaminacoes`. O painel ao vivo do cockpit mostra o selo na barra ("selo verde" ou "contaminado", texto completo no `title`) e a resposta guardada na conversa ganha a linha "⚠ Selo: contaminado: ..." (o verde não acrescenta nada). Testes: `agui` (fim com selo verde) e `selo_contaminado_fica_na_resposta_e_o_verde_nao` (cockpit).
- **58.3** 🟡 → ✅ Os dois pendentes:
  - PR de reversão aberto pela fila agora começa pelo bloco "o que o Victor precisa olhar": `corpo_da_reversao` usa `olhar::gerar` sobre os arquivos de `sha^1..sha` (`Repositorio::arquivos_mudados`, `git diff --name-only`). Sem a lista, o bloco pede a leitura do diff inteiro (e o job `olhar` do CI fica vermelho se a reversão mexer em superfície, o que força uma pessoa a olhar). Teste `reversao_traz_o_bloco_olhar`.
  - Mexer na superfície reabre os achados: um achado dado como resolvido guarda o head do PR (`Estado.achados_resolvidos`). Antes de cada revisão, `revisao::reabrir_por_superficie` confere o que mudou desde aquele head; se algum arquivo é superfície (`olhar::e_superficie`), ou se não dá para saber, o achado volta para `achados_abertos` e bloqueia de novo. Só código no meio: segue resolvido a partir do head novo. Testes `mexer_na_superficie_reabre_o_achado_resolvido` e `sem_saber_o_que_mudou_reabre_por_seguranca`.
- **58.5** 🟡 → ✅ Histórico do cockpit: `GET /threads/:id/messages` devolve o texto passado por `tela::limpar` (o banco e a exportação guardam o original). Teste `historico_sai_limpo_para_a_tela` ("✔ PASS" falso via `ESC[2K\r` e bidi neutralizados).
- **58.14** 🟡 → ✅ O job noturno "Prova formal (anneal)" rodou verde no master (run de 2026-12-14 23:51 UTC, commit b97cab05).

Rascunho: GLM-5.3 pela GhostCLI (uma conversa nova por tarefa). Simplificador: DeepSeek V4.1 Flash (uma sugestão aplicada, o resto era só formatação). Revisão por outro modelo: MiMo V2.6 Pro, 4 achados, nenhum real (o painel ao vivo é criado de novo a cada execução; limpar também a mensagem da pessoa só muda a tela; selo no `RUN_ERROR` e reabertura fora da revisão de código não mudam a decisão de entrada).

Testes rodados na nuvem: `cargo test -p zylos-prs --lib` (todos verdes), `-p zylos-agente --lib agui`, `-p zylos-cockpit --lib execucao_ao_vivo`, `-p zylos-gateway --lib threads_api`; clippy sem erros em zylos-prs e zylos-agente.

Sobra da F58 (continua 🟡): 58.1/58.4 uso real no PC; 58.8 próximos catálogos (aprovação e sandbox); 58.9 e 58.10 uso real; 58.11 regra de duas fontes e polaridade dupla; 58.12 Miri no índice do RAG.

### 2026-12-15 — F50 (P1/P2): triagem do autor, laço com parada, prova de isolamento e revisor sem bajulação

| Item | Status | Evidência |
|---|---|---|
| 50.3 Triagem do autor | 🟡 | `zylos_prs::triagem_autor`: consertar / contestar / escalar / recusar por achado; o autor só sobe a gravidade (rebaixar é erro); motivo obrigatório fora de consertar; bloqueador não se recusa; todo Maior/Bloqueador aberto precisa de triagem; contestação que o revisor não repete sai dos abertos e vira lição (`licoes::rejeitar`, 48.2); escalados vão ao Victor com o motivo. 10 testes. Falta: ligar no ciclo e no CLI (`zylos prs`). |
| 50.4 Laço com parada | 🟡 | `zylos_prs::laco::Laco::registrar`: para com 2 rodadas limpas seguidas (sem Maior/Bloqueador); na 5ª rodada sem isso, ou quando um achado Maior/Bloqueador cai a até 3 linhas de um conserto da rodada anterior, pergunta ao Victor com o motivo. 8 testes. Falta: ligar no ciclo. |
| 50.9 Prova de isolamento | ✅ | Teste `revisor_nao_ve_a_conversa_do_autor` (`crates/zylos-prs/tests/prova_pronto.rs`): marcador aleatório na mensagem de commit e nos comentários dos 2 PRs; a fila roda de verdade (git local) com um revisor espião que guarda o corpo enviado ao modelo e o pedido inteiro; o diff de cada PR chega aos dois papéis e o marcador não aparece em nenhum. |
| 50.10 Revisor sem bajulação | 🟡 | Instrução "sem elogio, sem desculpa" já ia no prompt (50.1); agora `achados::bajulacao` (22 termos, português e inglês, palavra inteira) e `tirar_bajulacao` na leitura: Detalhe que é só elogio ou desculpa sai; Detalhe com conteúdo, Maior e Bloqueador ficam. 4 testes. Falta: a lista geral da 45.7. |

Escrita na GhostCLI em conversas novas: GLM-5.3 (50.3, 50.4) e DeepSeek-V4.1-Flash (50.10; o rascunho jogava fora Detalhe sem elogio, corrigido). GPTAstra deu tempo esgotado e 502. Simplificador (MiMo-V2.6-Pro, GPTAstra fora do ar): 1 bloco, recusado (`montar_corpo` devolve JSON, não texto). Revisão MiMo-V2.6-Pro (Opus 5.5 e Fable 5.2 com 502), 10 achados conferidos no código:
- Corrigidos: a gravidade que o autor sobe agora vale (`aplicar` atualiza o achado); `precisa_do_victor` leva o motivo; Detalhe que pede desculpa mas aponta um problema não é mais descartado (precisa sobrar menos de 4 palavras); os termos descartados vão ao log; `desfaz_conserto` público sem uso virou função interna; o espião guarda também o pedido serializado e o teste confere o diff de cada PR.
- Descartados: módulos ainda sem chamador (é o "Falta" acima); mesmo arquivo sem linha reabre (decisão da especificação); consertos gravados mesmo quando o laço pergunta (valem só para a rodada seguinte, como pedido); teste lendo `forja.remoto` (forja de teste).

Testes: zylos-prs 262 + 5 + 4 + 1; clippy `-D warnings` em zylos-prs limpo. Sem rodada com modelo real (fica para a noite, no PC).

### 2026-12-15 — F50: triagem do autor e laço de revisão ligados na fila

Continua o PR #333 (base deste ramo).

| Item | Status | Evidência |
|---|---|---|
| 50.3 Triagem do autor | 🟡 | Ligada: `zylos prs triar <pr> <id> consertar\|contestar\|escalar\|recusar [--motivo] [--gravidade]` (`triagem_autor::registrar`): o autor só sobe a gravidade; contestação fica em `Estado.contestacoes` e é julgada na próxima rodada em que os dois revisores leram o diff: achado não repetido sai dos abertos e vira lição (libera), repetido vira pergunta ao Victor; escalar e recusar deixam o achado aberto e bloqueando. Testes `contestacao_aceita_libera_e_vira_licao`, `contestacao_perdida_continua_aberto_e_pergunta`, `contestacao_espera_rodada_com_os_dois_revisores` e 4 de `registrar`. Falta: uso real na fila do PC. |
| 50.4 Laço com parada | 🟡 | Ligado em `revisao::revisar`: cada rodada nova revisada (não a reaproveitada, não a com os dois pulados) entra em `Estado.lacos`; consertos = abertos que a rodada fechou; quando o laço pede o Victor, `RegistroRevisao.pergunta` leva o motivo e o ciclo avisa uma vez por commit. Testes `cinco_rodadas_com_o_mesmo_achado_perguntam_na_quinta`, `rodada_pulada_nao_conta_no_laco`. Falta: uso real na fila do PC. |

Escrita na GhostCLI em conversas novas: GLM-5.3 (ligação na revisão) e DeepSeek-V4.1-Flash (`registrar` e o comando; a resposta veio sem quebras de linha e foi reescrita). Simplificador Hy4-preview (GPTAstra e Opus voltaram vazios): 1 bloco, recusado (só trocava `if let` por `matches!`). Revisão MiMo-V2.6-Pro, 8 achados conferidos no código:
- Corrigido: contestação era julgada até em rodada com revisor pulado (fechava o achado sem ninguém ler); agora espera uma rodada com os dois revisores. Erro de contestação vai ao log.
- Descartados: achado fechado por contestação contar como conserto (os consertos são calculados antes das contestações); rodada reaproveitada contar no laço (`revisar` devolve antes); motivo vazio (`validar` recusa, com teste); um aviso por commit nas rodadas seguintes (é o combinado); rebaixar no `registrar` (vem de `validar`, com teste).

Testes: zylos-prs 271 + 5 + 4 + 1; clippy `-D warnings` em zylos-prs e zylos-cli limpo.

### 2026-12-15 — F44.5 e F44.6: estado de 2 KB e lembrança empurrada depois da compactação; F57.10 ligada ao estado (PR #334)

- 🟡 44.5 estado sem modelo (`zylos-agente/src/estado_compacto.rs`): último pedido fixado, dois pedidos anteriores, erros abertos por chave canônica (ferramenta + argumentos normalizados; some quando a mesma chave passa), arquivos editados com contagem (`escrever`, `editar`, `editar_varios`, só os que deram certo), decisões e fontes arquivadas. Nota inteira 900/500/400/200 com meia-vida de 4 turnos e bônus log2 por repetição; seleção gulosa até 2048 B; linha > 640 B vira ponteiro (`contexto.recuperar_faixa chave=…` ou `contexto.buscar`); nada cortado no meio. Entra depois de cada compactação, trocando o bloco anterior. Testes: mesmo histórico = mesmo bloco byte a byte, 300 edições cabem sem linha cortada, erro que passou some, `./a.rs` = `a.rs`, pedido de 3 KB vira ponteiro. **Desligado por padrão** (`ZYLOS_ESTADO_COMPACTO=1`): falta a rodada do 57.7 no PC com esta chave e o aceite "não relê arquivos editados em ≥ 8 de 10".
- 🟡 44.6 lembrança empurrada (`zylos-agente/src/lembranca.rs` + `busca_contexto::notas`): no início de cada passo, se houve compactação e há pedido novo sem resposta, busca (44.1) o pedido no que a compactação arquivou e injeta até 3 trechos com nota RRF ≥ percentil 75 (`ZYLOS_LEMBRANCA_PERCENTIL` calibra), até 2 KB, cada trecho uma vez por execução. Teste do laço `estado_lembranca.rs`: depois de compactar, o modelo recebe o estado e a lembrança com o valor do resultado arquivado, uma vez só. **Desligado por padrão** (`ZYLOS_LEMBRANCA=1`): falta 57.7 no PC e o aceite "pergunta sobre erro de antes da compactação recebe a linha certa sem chamada de ferramenta".
- 🟡 57.10 decisão pela forma agora entra no estado da 44.5 (`decidido: <opção> (pergunta: …, origem …)`, a última vence por pergunta; "decidi …" sem oferta não vira decisão). Falta ligar à memória.
- Como medir no PC: `ZYLOS_COMPACTACAO_CHAVES=ZYLOS_ESTADO_COMPACTO` e depois `=ZYLOS_LEMBRANCA` no exemplo 21 (régua 57.7), cada um sozinho; só liga o que acertar ≥ a ponta sem ele.
- Processo: rascunhos na GhostCLI (MiMo-V2.6-Pro, DeepSeek-V4.1-Flash, GLM-5.3, em partes por causa do tempo limite), juntados e corrigidos; simplificador GLM-5.3 (1 de 3 sugestões aplicada; a do `BTreeMap` recusada para manter a ordem estável mesmo com `preserve_order`); revisão DeepSeek (Opus deu 502): 6 achados conferidos no código, 2 aplicados (última pergunta da mesma resposta vale; idade da fonte pela última ocorrência), 4 falsos (índice de `Value` não entra em pânico; nota sempre tem uma parte; o mesmo id não tem dois resultados; bônus de pedido repetido irrelevante). `cargo test -p zylos-agente` (28 binários) e `clippy -D warnings` verdes.

### 2026-12-15 — F54 (54.4, 54.7, 54.8, 54.9): gancho ilegível nega, disfarces no guarda, árvore e evidência literal na revisão

Rascunho: GLM-5.3 (GhostCLI). Simplificador: MiMo-V2.6-Pro. Revisão: Opus 5.5 (guarda e ganchos) e MiMo-V2.6-Pro (revisão de PRs); achados conferidos no código, 6 reais corrigidos.

- 54.9 🟡 `zylos-ganchos`: `Saida::Ilegivel` e `Resposta::de_texto_estrito`; resposta ilegível (JSON quebrado, `{}` do modelo, campo desconhecido, dois JSON de decisão) barra em evento que pode barrar mesmo com `se_falhar = "seguir"`; falha de infraestrutura segue `se_falhar`. Evidência: `cargo test -p zylos-ganchos` (`dez_respostas_malformadas_negam`: 10 respostas malformadas, todas negadas). Falta: gancho de modelo real no PC.
- 54.4 🟡 `zylos-risco-comando`: `$IFS`/`${IFS…}` pede confirmação e a versão revelada é avaliada; shell que lê o script do pipe (`curl … | sh`, `base64 -d | bash`, `| sudo bash`, `| powershell -`) pede confirmação (antes os dois davam seguro). Bancada `bancada` + `zylos-bancada-risco --casos ARQ.jsonl` anonimiza antes de avaliar e publica taxa, catastróficos e disfarces liberados. Evidência: `cargo test -p zylos-risco-comando` (`disfarces_54_4_tests`, `tests/bancada_disfarces.rs`, banco de 200 segue ≥ 95% seguros sem escalar). Falta: rodar a bancada com os comandos reais do PC e publicar o placar.
- 54.8 🟡 `zylos-prs`: `PedidoRevisao.arvore` (`git rev-parse <sha>^{tree}`); o revisor devolve `arvore: <hash>` na 1ª linha (`achados::conferir_arvore`); árvore errada ou ausente refaz uma vez e depois não conta como revisão. Evidência: `cargo test -p zylos-prs` (`arvore_errada_refaz_e_a_certa_vale` com servidor HTTP local). Falta: revisão real com os modelos no PC. A revisão local da CLI (`zylos prs revisar`) não exige a árvore (lê a pasta de trabalho).
- 54.7 🟡 `zylos-prs::achados::ancorar`: achado maior/bloqueador com arquivo fora do PR, linha inexistente ou evidência que não aparece literalmente no arquivo do head nem no diff é descartado (`Recusa::AncoraFalsa`/`CitacaoInexistente`, vai ao log); `tipo` do revisor (`speculative_what_if`, `style_or_nit`, `defensive_null_paranoia`, `low_confidence`) vira detalhe. Evidência: `cargo test -p zylos-prs` (`ancorar_*`, `tipo_de_recusa_do_revisor_vira_detalhe`). Falta: medir com revisões reais quantos achados caem.

### 2026-12-15 — F47 (itens 47.1, 47.5 e 47.10): entrevista vira skill, mais formatos no índice e /enviar /vigiar /conselheiro

- 🟡 47.5: `crates/zylos-rag/src/formatos.rs` lê CSV/TSV, XLSX e PPTX (ZIP + XML, sem dependência nova) e manda PDF sem texto ao OCR (`pdftoppm` + `tesseract`, se instalados), com o texto marcado `[texto via OCR]`. Importação de pasta (`documentos.importar`) e anexos do cockpit aceitam as extensões novas. Testes: `cargo test -p zylos-rag --lib --no-default-features formatos` (6 testes; OCR com programas de mentira).
- 🟡 47.10: `/enviar [dias] [o quê]`, `/vigiar N [dias]` (`apps/zylos-gateway/src/atalhos_pr.rs`) e `/conselheiro <modelo> tarefa` (conselheiro só na execução; `EscolhaModelo.conselheiro`). Na fila: `zylos prs enviar|vigiar N --dias D` e `Estado::podar_vigias`, que tira o vigia vencido (e o sim do /enviar) a cada `zylos prs rodar`. Testes: `cargo test -p zylos-gateway --lib atalhos_pr`, `cargo test -p zylos-prs --lib estado`.
- 🟡 47.1: `crates/zylos-skills/src/entrevista.rs` (8 perguntas → 7 seções, passa no lint da 44.9), ferramenta `skills.da_entrevista` (só rascunho; publicar pede aprovação) e `zylos entrevistar <nome>`. Testes: `cargo test -p zylos-skills --lib entrevista`, `cargo test -p zylos-ferramentas --lib skills`, `cargo test -p zylos-cli --bin zylos-cli entrevistar`. Falta a entrevista pelo coordenador do `zylos-empresa`.
- Método: rascunhos por GLM-5.3 e DeepSeek-V4.1 (GhostCLI), simplificador GLM-5.3 e DeepSeek, revisão MiMo-V2.6-Pro; achados reais corrigidos (coluna gigante no XLSX, aba ilegível derrubava o arquivo, relógio ilegível podava todos os vigias). Teste com modelo real fica para a rodada noturna.

### 2026-12-16 — F47 (itens 47.4 e 47.7): carta de despedida do modelo e "Meu mês"

- 🟡 47.4: `crates/zylos-skills/src/despedida.rs` monta o pedido e lê a carta (10 a 16 skills, nome, ganho 1-5, uma única linha `=== fim ===`); a ferramenta `skills.carta_de_despedida` grava só rascunhos que passam no lint da 44.9 e um índice `despedida-<modelo>` por ganho; `/despedida [modelo novo]` no chat. Testes: `cargo test -p zylos-skills --lib despedida`, `cargo test -p zylos-ferramentas --lib skills`, `cargo test -p zylos-gateway --lib atalhos_pr`. Falta o disparo automático quando o modelo padrão mudar.
- 🟡 47.7: `GET /api/v1/resumo?meses=1|3|6|12` (`apps/zylos-gateway/src/meu_mes.rs`) e `zylos resumo --meses N`. Testes: `cargo test -p zylos-gateway --lib meu_mes` (números conferidos à mão), `cargo test -p zylos-cli --bin zylos-cli resumo`. Falta o painel no cockpit.
- Método: revisão GLM-5.3 (Meu mês) e MiMo-V2.6-Pro (carta) pela GhostCLI; corrigidos carta cortada, nome do índice repetido, erro do índice escondendo rascunhos e " pr " no fim da frase. Teste com modelo real fica para a rodada noturna.

### 2026-12-16 — F47 (itens 47.2 e 47.8): mapa do que automatizar e perguntar aos dados

- 🟡 47.8: `crates/zylos-ferramentas/src/dados.rs`, ferramenta `dados.perguntar`: uma consulta SQL só de leitura (um comando; SELECT, WITH ou VALUES; `Statement::readonly()`; banco aberto só para leitura com `PRAGMA query_only`; 20 s de limite) num `.sqlite`/`.db` ou `.csv`/`.tsv` (vira a tabela `dados`); devolve a consulta, a tabela e um `painel_html` sem script para `projeto.publicar_artefato`. Testes: `cargo test -p zylos-ferramentas --lib dados` (9). Postgres fica de fora.
- 🟡 47.2: `crates/zylos-skills/src/automatizar.rs` (rubrica de 4 perguntas, ganho = nota/8 × minutos, erro caro nunca no topo sem aviso) e `zylos automatizar perguntas|mapa ARQUIVO`. Testes: `cargo test -p zylos-skills --lib automatizar`, `cargo test -p zylos-cli --bin zylos-cli automatizar`. Falta tela no cockpit e minutos tirados do rastro.
- Método: rascunhos GLM-5.3 e DeepSeek-V4.1, revisão DeepSeek (47.2) e GLM-5.3 (segurança da 47.8) pela GhostCLI; PRAGMA passando como leitura achado no teste e barrado.

### 2026-12-16 — F47 (item 47.6): skills de servidores MCP e arquivo grande por referência

- 🟡 47.6: `crates/zylos-ferramentas/src/mcp_skills.rs` e a ferramenta `mcp.skills` (`crates/zylos-ferramentas/src/mcp.rs`): catálogo pela extensão `io.modelcontextprotocol/skills` (SEP-2640) como `servidor:nome`, em cache no próprio cliente; o `SKILL.md` vem pelos métodos MCP de pegar a skill e ler o recurso e só passa se o sha256 e o tamanho batem; skill `dynamic` recusada. No `mcp.chamar`, `{"$arquivo": ...}` e `{"$ref": "sha256:..."}` viram o conteúdo só no envio ao servidor (cópia em `.zylos/refs/<hex>`, até 200 MB, reconferida pelo hash). Testes: `cargo test -p zylos-ferramentas --lib mcp` (servidor de mentira com skill boa, adulterada e dinâmica; 3 MB chegam ao servidor sem voltar ao modelo).
- Método: rascunho GLM-5.3, revisão MiMo-V2.6-Pro pela GhostCLI; 5 achados reais corrigidos (cache entre servidores de mesmo nome, hash da referência, tamanho depois de ler, digest maiúsculo, lista parcial no cache). Falta o teste com servidor real e arquivo de 100 MB no PC.

### 2026-12-16 — F43.5, F43.8 e F43.13: modo proativo, nota na retomada e cartão "sem saldo" (PR #340)

| Item | Status | Evidência |
|---|---|---|
| 43.5 Modo proativo | ✅ | `crates/zylos-prs/src/quem_pode.rs` (`ModoProativo`, `modo_proativo` no `quem-pode.toml`, padrão observar) e `apps/zylos-gateway/src/porta_github.rs`; testes `modo_proativo_comeca_em_observar`, `modo_proativo_desligado_e_automatico`, `modo_proativo_desconhecido_e_recusado` e `inferido_em_observar_so_registra_e_em_automatico_gera` (observar: 0 tarefas e 1 registro "aceitaria"; automático: 1 tarefa; desligado: nada; explícito que chama gera nos três modos). |
| 43.8 Nota na retomada | 🟡 | `crates/zylos-agente/src/duravel.rs` (`NOTA_RETOMADA`, `anotar_retomada`) chamada em `Agente::recuperar` depois dos resultados repetidos; testes `retomada_nao_repete_efeito` (não duplica) e `recuperar_poe_a_nota_de_retomada_depois_dos_resultados`. O push que já aconteceu não repete pelo livro de efeitos (F32.4). Falta: execução real que cai e retoma no PC com modelo real. |
| 43.13 Sem saldo no modelo | ✅ | `crates/zylos-pensar/src/espera.rs` (`sem_saldo`: 402, `insufficient_quota`, "credit balance"; nunca 401/403/429 de taxa), `crates/zylos-agente/src/cerebro.rs` (`marcar_sem_saldo`/`limpar_sem_saldo`, cartão `sem_saldo` com `desde`), cockpit `texto_espera`; testes `sem_saldo_nao_confunde_chave_nem_taxa`, `sem_saldo_guarda_o_primeiro_desde_e_limpa`, `sem_saldo_vira_cartao_e_429_nao` (servidor HTTP falso: 429 não marca, 402 marca, resposta seguinte passa) e `cartao_de_sem_saldo_mostra_desde_quando`. |

Linhas novas da tabela de status (substituem as de 43.5, 43.8 e 43.13):

| 43.5 | Modo desligado / observar / automático para trabalho inferido (proativo), começ… | ✅ | #340 | `crates/zylos-prs/src/quem_pode.rs` (`ModoProativo`) e `apps/zylos-gateway/src/porta_github.rs`; testes `modo_proativo_*` e `inferido_em_observar_so_registra_e_em_automatico_gera` | — |
| 43.8 | Nota "confira o que já foi feito (git, PR) antes de repetir" injetada na retoma… | 🟡 | #340 | `crates/zylos-agente/src/duravel.rs` (`anotar_retomada`) em `Agente::recuperar`; teste `recuperar_poe_a_nota_de_retomada_depois_dos_resultados` | aceite: execução real que cai e retoma no PC com modelo real não repete o push |
| 43.13 | Detector de "sem saldo no modelo": o cartão mostra "esperando saldo desde HH:MM… | ✅ | #340 | `crates/zylos-pensar/src/espera.rs` (`sem_saldo`), `crates/zylos-agente/src/cerebro.rs`; teste `sem_saldo_vira_cartao_e_429_nao` e cockpit `cartao_de_sem_saldo_mostra_desde_quando` | — |

Processo: rascunho GLM-5.3 (43.5, 43.8) e MiMo-V2.6-Pro (43.13) na GhostCLI; revisão separada DeepSeek-V4.1 (2 achados corrigidos); simplificador GLM-5.3 sem mudanças. GPT-6-Astra, Opus e Sonnet voltaram vazios ou estouraram o tempo nesta noite.

### 2026-12-16 — F43.9, F43.10 e F43.12: triagem com prazo, estágio da conversa e avisos agrupados (PR #341)

| Item | Status | Evidência |
|---|---|---|
| 43.9 Prazo na triagem | 🟡 | `apps/zylos-gateway/src/coordenador.rs` (`TENTATIVAS_DA_TRIAGEM`, `Fila::depois_da_volta`, laço de `acordar_com`): volta que falha ou passa de `VOLTA_MAXIMA` devolve os motivos à fila até 2 vezes; na 3ª, "Pedido não atendido" no chat e no aviso. Teste `triagem_que_falha_volta_duas_vezes_e_depois_nao_atendido`. Falta: coordenador real que trava, no PC. |
| 43.10 Estágio da conversa | ✅ | `crates/zylos-empresa/src/projeto.rs` (`Estagio`, `estagio`), `apps/zylos-gateway/src/projetos_api.rs` (`estagio`, `estagio_rotulo`), lista de conversas do cockpit; testes `estagio_pela_primeira_regra` (7 saídas) e `projeto_mostra_conversas_com_estado_e_cartoes` (conversa aberta sem execução = ociosa). |
| 43.12 Avisos agrupados | 🟡 | `crates/zylos-empresa/src/projeto.rs` (`FilaAvisos::chegou`): com a pessoa fora, o aviso novo da conversa substitui o não lido; os já resumidos ficam. Teste `cinco_avisos_da_mesma_conversa_viram_um`. Abrir PR não gera aviso no projeto (o vigia só avisa mudança de estado). Falta: os avisos do gerenciador de PRs (`zylos-prs`, Telegram), que saem na hora. |

Linhas novas da tabela de status (substituem as de 43.9, 43.10 e 43.12):

| 43.9 | Prazo na triagem de pedidos: travou, volta para a fila até 2 vezes, depois apar… | 🟡 | #341 | `apps/zylos-gateway/src/coordenador.rs` (`Fila::depois_da_volta`); teste `triagem_que_falha_volta_duas_vezes_e_depois_nao_atendido` | aceite: coordenador real que trava no PC gera 2 novas voltas e depois "não atendido" |
| 43.10 | Motivo da parada por tarefa: espera resposta, espera revisão, bloqueada, falhou… | ✅ | #341 | `crates/zylos-empresa/src/projeto.rs` (`estagio`), `apps/zylos-gateway/src/projetos_api.rs`; testes `estagio_pela_primeira_regra` e `projeto_mostra_conversas_com_estado_e_cartoes` | — |
| 43.12 | Avisos agrupados por assunto (o novo substitui o anterior não lido) e "PR abert… | 🟡 | #341 | `crates/zylos-empresa/src/projeto.rs` (`FilaAvisos::chegou`); teste `cinco_avisos_da_mesma_conversa_viram_um` | aceite: 5 eventos do mesmo PR no gerenciador de PRs (Telegram) geram 1 aviso |

Processo: rascunho GLM-5.3 (43.10), MiMo-V2.6-Pro (43.9) e DeepSeek-V4.1 (43.12) na GhostCLI; simplificador GLM-5.3 (1 mudança); revisão DeepSeek-V4.1 e MiMo-V2.6-Pro, cada um no que não escreveu: aprovado. Opus 5.5 e Fable 5.2 estouraram o tempo na revisão nesta noite.

### 2026-12-16 — F54 (54.5, 54.6, 54.10, 54.15, 54.16, 54.17): processo pela assinatura, skill em quarentena, cartão de valor, citar o pedido, reprodução 2+2 e regras na filha

Rascunho: GLM-5.3 (GhostCLI, 54.5) e Claude (coordenação, demais itens). Simplificador: MiMo-V2.6-Pro. Revisão: GLM-5.3 (daemon, juiz, PRs) e MiMo-V2.6-Pro (quarentena, cartão); Opus 5.5 deu timeout. Achados conferidos no código, 8 reais corrigidos.

- 54.5 🟡 `zylos-daemon`: `processo::Assinatura` (pid, boot id, início do processo, linha de comando; Windows usa a hora de criação) e `encerrar_se_mesmo`, que recusa quando qualquer campo mudou. O anúncio do gateway grava a assinatura; ao subir, o daemon só encerra um gateway órfão se ela bater. Health que estoura o prazo marca `ocupado_desde` e não mata; recusa de conexão ou timeout ao conectar seguem contando como falha. Evidência: `cargo test -p zylos-daemon` (`pid_reaproveitado_nao_e_morto_e_o_certo_e`, `health_lento_e_ocupado_e_porta_fechada_e_falha`). Falta: rodar no Windows (só compila no CI) e o fechamento total da corrida entre conferir e sinalizar (pidfd/handle único).
- 54.6 🟡 `zylos-evolucao` + `zylos-ferramentas`: skill aprendida pelo revisor nasce com `quarentena: sim` e origem da execução real; texto com cara de injeção já nasce com alerta. Só sai com 3 usos, 0 alertas e nota do verificador > 0, e o texto é conferido de novo na saída (`Motor::liberar_quarentena`). Em quarentena aparece marcada no índice e `skills.copiar` recusa. Evidência: `cargo test -p zylos-evolucao` (`skill_aprendida_de_pagina_maliciosa_nunca_sai_da_quarentena`, `quarentena_so_sai_com_tres_usos_sem_alerta_e_nota_positiva`). Falta: ligar `Motor::anotar_skill` e `alertar_skill` ao verificador e aos guardas do gateway.
- 54.10 🟡 `zylos-regressao`: `Cartao` (protege, erro que quebra, por que é novo, não prova) e `conferir_cartao`, que poda caso sem cartão, com campo vazio ou que repete tarefa e contrato de outro. O minerador escreve o cartão e confere antes de gravar. Evidência: `cargo test -p zylos-regressao` (`sem_nao_prova_e_rejeitado`) e `tests/minerador.rs`. Falta: o revisor de PRs cobrar o cartão de testes escritos à mão por agentes.
- 54.15 🟡 `zylos-agente::objetivo::corte_sem_citacao`: o juiz heurístico barra a resposta que corta ou contraria o pedido sem citar entre aspas as palavras da pessoa (60% dos termos numa fala gravada). Evidência: `corte_sem_citar_e_barrado_e_com_citacao_passa`. Falta: o juiz só vê a tarefa, não as outras falas da conversa; "faça só cobre itens automáticos" não foi feito.
- 54.16 🟡 `zylos-prs::reproducao`: PR de conserto do próprio zylos (ramo `fix/`, título `fix:`/`fix(`/conserto/corrige) só entra na fila com `.zylos/reproducao/<ramo>.json`: 2 rodadas com o erro antes e 2 sem o erro depois, mesmo comando (`Config.exigir_reproducao`, padrão sim). Evidência: `conserto_do_zylos_sem_as_quatro_rodadas_fica_fora_da_fila`. Falta: o agente gravar o arquivo sozinho ao consertar.
- 54.17 🟡 `zylos-agente::subagentes::com_regras_do_projeto`: a tarefa da filha começa com o `worker.md` do projeto. Nova skill `skills/coordenar-subagentes` com as lições (veredito de quem não escreveu, entrevista com fatos conferidos, sem perguntas enquanto filhas exploram, passagem com data e hora, delegar a depuração); `handoff-author` ganhou a regra da data e hora. Evidência: `filha_comeca_pelo_worker_md_do_projeto`, lint das skills. Falta: o verificador final usar outro bot por padrão.

### 2026-12-16 — Correção: seguir o 307 da GhostCLI para o servidor regional

- ✅ zylos-pensar segue só 307/308 de GhostCLI para GhostCLI (https nos dois lados, porta padrão, sem credencial no endereço, até 3 saltos), repetindo método, corpo e chave; recibo de saída (F54.3) por salto com corpo. Evidência: 7 testes em `redirecionamento.rs` com servidor falso (axum) que devolve 307/308.
- ✅ `zylos_pensar::cliente_provedor()` (sem redirecionamento automático, sem recaída para o cliente padrão); exemplos e `delegar` passam a usá-lo.
- ✅ Helper MCP (`scripts/ghostcli-mcp`): `redirect: 'manual'` com a mesma regra; teste com servidor falso (18/18).
- ✅ Teste ao vivo no PC: GhostCLI devolveu 307 para `us-server-….ghostcli.cloud` em `/v1/messages` e `/v1/chat/completions`; o exemplo `delegar` do branch respondeu "OK" (sonnet-5-5) e o helper MCP respondeu seguindo o salto.
- ✅ Revisão por outro modelo (GLM-5.3 via GhostCLI; o Opus 5.5 devolveu stream vazio): achados conferidos no código e aplicados (cliente sem recaída, origem https, Location truncado, teste de `//host`).
- ✅ Testes ao vivo do helper atualizados: espera do cliente acompanha `GHOSTCLI_TIMEOUT_MS`, `max_tokens` 200, nova mensagem da GhostCLI para mensagens vazias.

### 2026-12-17 — Lote 39: sala de reunião (#338) fica para depois; exceção do chrono-tz

- A sala de reunião (#338, F49) saiu do lote 39 (escolha do Victor): o `cargo deny` acusou 5 falhas conhecidas na cifra da sala (openmls 0.6 → hpke-rs 0.2: RUSTSEC-2026-0069, -0070, -0071, -0072; crypto-bigint 0.5.5: RUSTSEC-2026-0387) e o teste de tradução do cockpit reprovou com 24 textos da tela da sala. Volta quando o openmls for atualizado e os textos passarem pelo tradutor.
- `deny.toml`: exceção RUSTSEC-2026-0555 (chrono-tz sem mantenedor; não é vulnerabilidade). Tarefa: trocar chrono-tz por jiff nos agendamentos (`zylos-fluxos`, `zylos-live-comm`).
- `scripts/e2e-servico.sh`: o estado do daemon é gravado antes de ser mostrado (com `pipefail`, `tee | head` dava SIGPIPE 141 no Windows).

### 2026-12-15 — PR #321: F59.3 (telas comparadas com a foto aprovada) e F59.2 (orçamento de desempenho)

- 59.3: `cargo xtask capturas --dist apps/zylos-cockpit/dist --comparar PASTA` (a pasta das fotos aprovadas, que o CI vai gerar). Cada aba do cockpit no tema claro e no escuro (94 telas). O cockpit compilado é servido pelo próprio Chrome (interceptação do CDP), e só a saúde do gateway responde, então a tela não depende de dados. Comparação pixel a pixel com limiar zero. A suavização de fonte (critério do pixelmatch) e o ruído de até 2 níveis por canal (medido entre rodadas iguais) contam à parte. Avisos flutuantes, animações e o desfoque do cabeçalho ficam desligados só no modo de comparar.
- 59.3, fotos-base: precisam sair do Chrome 159 do CI (a nuvem do agente tem o 158 e outras fontes). Sem a pasta das fotos aprovadas, é a primeira rodada: passa e imprime as telas no log; `--do-log` grava as fotos de volta no repositório.
- 59.3, medido na nuvem: 3 rodadas seguidas saíram iguais nas 94 telas; trocar `--color-bg-secondary` no CSS acusou 72 telas.
- 59.2: `cargo xtask orcamento` mede de fora do processo (sysinfo), com pasta de dados e portas próprias: o gateway sozinho e depois o daemon com o gateway dele. Métricas: pronto, memória parado e com um fluxo de eventos aberto, CPU parado aos 60-90 s, tempo para fechar e memória do daemon. Compara com `docs/orcamentos.toml` (alvo × (1 + margem)), acrescenta ao TSV e falha acima do limite ou se a métrica faltar. Uma rodada com a máquina ocupada antes ou depois não vale e é repetida (até `tentativas`). Job noturno no PC, depois dos outros jobs do PC.
- 59.2: `docs/BENCHMARKS.md` deixou de prometer um portão Criterion e limites que nenhum workflow conferia. Agora lista os portões de verdade.
- 59.2, medido na nuvem (binários debug, `--rapido`): as 7 métricas ficaram dentro, e um alvo de 1 MB deixou o comando vermelho. Os alvos iniciais têm folga e devem ser recalibrados com as primeiras rodadas do PC.
- Rascunhos e revisão pela GhostCLI: GLM-5.3 escreveu `orcamento/regras.rs` e `orcamento/medir.rs` e fez a simplificação da 59.3 (as 2 sugestões não compilariam e ficaram de fora). O MiMo revisou as duas partes. Achados corrigidos: estabilizar só ao comparar, ramo morto, mensagens, imagem fixa do runner, gateway filho morto pelo pid quando o daemon cai e espera antes de medir a carga. O GPTAstra e o DeepSeek deram tempo esgotado.
- Resumo do F59 no TRACKRECORD conta só este PR sobre o master. Se o #314 entrar antes, recalcule o resumo com o gerador do TRACKRECORD que o #314 traz.

### 2026-12-16 — PR #375: F62.9 (fotos de tela com procedência) e F62.8 (comparar versões sem ruído)

- Empilhado no #321: completa o 59.3 e o 59.2. As linhas 62.8 e 62.9 do TRACKRECORD chegam com o #311; quando ele entrar, marcar as duas como 🟡 #375.
- 62.9: cada rodada de comparação grava `procedencia.json` (commit, imagem do runner, Chrome, sistema). `--aprovar` e `--do-log` exigem `--execucao N`, que fica gravado na procedência das fotos aprovadas; um teste reprova fotos aprovadas sem procedência ou sem execução. O relatório avisa quando a máquina do CI mudou. Entre sistemas diferentes, até 1% de pixels mudados por tela passa como "parecida". Aceite: falta a primeira promoção real a partir de uma execução do CI (junto com as fotos-base do #321).
- 62.8: `cargo xtask orcamento --antes PASTA --depois PASTA` alterna as duas versões, mostra média, variação e diferença, com piso de ruído de 10% (duas rodadas do mesmo binário na nuvem já deram 8% no tempo para ficar pronto). Binários idênticos geram aviso. Trocas de contexto do gateway parado no Linux (todas as threads). Faltam contagem de instruções (`perf_event`, código `unsafe`) e de alocações (alocador contador no gateway): item fica 🟡.
- Revisão MiMo-V2.6-Pro. Corrigidos: telas "parecidas" também são aprovadas e impressas no log, para a base não ficar com fotos de dois sistemas; `--gateway`/`--daemon` recusados no modo comparação. Descartados: teste que passa sem a pasta das fotos (a pasta ainda não existe, de propósito), espera de carga com uma tentativa só (mesmo comportamento do orçamento), taxa na coluna de pixels (já aparece no resultado). O Opus pela GhostCLI gastou a resposta pensando e não devolveu nada; o GPTAstra deu tempo esgotado no rascunho, e o GLM-5.3 escreveu `procedencia.rs`.

### 2026-12-16 — PR #377: F59.5 (receita do terminal de agente)

- `crates/zylos-acp/src/terminal.rs`: `DecodificadorUtf8` (cauda UTF-8 entre pedaços) e `LeitorDeMarcas` (marcas OSC 633/133 separadas da saída, cortadas entre leituras, limite de 10 MB por marca, posição desde o início do histórico, linha de comando confiável só com o código secreto da abertura).
- O `terminal/*` do cliente ACP cortava acentos a cada leitura de 8 KB (`String::from_utf8_lossy` por pedaço) e agora usa o decodificador.
- Fica 🟡: os terminais persistentes da 32.13 ainda não existem; o aceite é usar o leitor neles.
- Revisão MiMo-V2.6-Pro: corrigidos o limite exato de 10 MB, a cauda no fim do fluxo, `\x` com dois dígitos hexadecimais e a posição calculada ao fechar a marca. Posição conta as cores (elas ficam na saída): documentado.
- Resumo do F59 no TRACKRECORD conta só este PR sobre o master; com o #314/#321 juntos, recalcule com o gerador do TRACKRECORD.

### 2026-12-16 — PR #380: F59.7 (mod fixo durante a execução) e F59.8 (regras de sistema testadas no Linux)

- 59.7, como era: cada gancho de mod procurava o mod pelo nome na hora de rodar, então recarregar no meio de uma execução trocava o código. Agora `Gerente::fixar` (`crates/zylos-mods/src/gerente.rs`) fotografa os mods no começo; o gateway usa o `GerenteFixo`; o recarregar avisa que a versão nova vale da próxima execução. Limite: o estado guardado continua um arquivo por nome de mod.
- 59.8: `crates/zylos-egress/src/sistema.rs` com `Sistema` (npm/npx, python, pasta pessoal, extensões do PATH); programador, `achar_no_path` e executor nativo usam `Sistema::ATUAL`. Faltam aspas do shell, nome do serviço e os outros `cfg!(windows)`.
- Revisão MiMo-V2.6-Pro: nenhum bug; estado compartilhado entre versões documentado.
- Resumo do F59 no TRACKRECORD conta só este PR sobre o master; com #314/#321/#377 juntos, recalcule com o gerador do TRACKRECORD.

### 2026-12-16 — PR #381: F59.11 (rastro do fio por sessão)

- `crates/zylos-acp/src/rastro.rs`: `ZYLOS_RASTRO_FIO=<pasta>` grava cada conexão ACP (`rpc::Conexao`) e cada sessão do cliente MCP por stdio num `.jsonl` próprio; `contar_falta`/`metodos_que_faltam` somam os métodos pedidos que o zylos não atende (-32601, a sessão segue).
- Revisão MiMo-V2.6-Pro: falta de A2A/HTTP registrada; alerta de `id` nulo em notificação era falso.
- Resumo do F59 no TRACKRECORD conta só este PR sobre o master; recalcule com o gerador quando os outros PRs da F59 entrarem.
- Depois: rastro também no MCP por HTTP (o que sai, a resposta JSON e cada evento SSE) e no cliente A2A (pedido, resposta e cada item do fluxo); `rastro::usar_pasta` liga o rastro sem a variável (usado nos testes). `zylos-a2a` passa a depender do `zylos-acp` (leve: serde, tokio, tracing).
- Revisão MiMo-V2.6-Pro: corrigidos linha vazia no fluxo A2A e pasta do teste reaproveitada. O alerta de nome de arquivo vindo do cartão não procede (`Rastro::em` já limpa o nome); no fluxo A2A o rastro guarda o item lido, não a linha SSE crua (documentado).
- Contagem visível: `GET /api/v1/protocolos/metodos-que-faltam` (só quem administra a instalação) e a seção "Pedidos que o zylos ainda não atende" no painel de integrações (módulo extras do cockpit, não pesa no wasm principal).
- Fica 🟡: ver a contagem no cockpit numa sessão real.

### 2026-12-16 — PR #383: F59.10 (trava de tela no PC)

- `xtask/src/trava_tela.rs`: `cargo xtask trava-tela -- COMANDO`; `cargo xtask capturas` pega a trava sozinho. Trava criada já cheia (temporário + `hard_link`), dono = pid + início do processo, órfã tomada, aviso único de espera.
- Fica 🟡: nenhum job do PC abre janela hoje; aceite na primeira rodada de tela no PC.
- Revisão MiMo-V2.6-Pro: corrigidos trava lida pela metade, arquivo vazio em erro e pid reaproveitado.
- Resumo do F59 no TRACKRECORD conta só este PR sobre o master; recalcule com o gerador quando os outros PRs da F59 entrarem.

### 2026-12-16 — PR #386: F59.6 (vigia de arquivos para os gatilhos)

- `crates/zylos-fluxos/src/vigia.rs`: `Juntador` (janela fixa de 75 ms a partir do primeiro aviso; criar+apagar se anulam, apagar+criar vira alterado, apagar pasta engole os filhos) e `Vigia` sobre o crate `notify` 9 (raiz sem descer + pastas de primeiro nível não ignoradas com tudo dentro, para `target/` e `node_modules/` não gastarem vigias; pasta nova de primeiro nível entra ao colher).
- `apps/zylos-gateway/src/gatilhos_api.rs`: cada projeto com gatilho de arquivo usa uma `Vigia`; pasta apagada mata a vigia e outra nasce quando a pasta volta; se o sistema recusar (limite de vigias ou outro erro), volta à varredura de 5 s e o motivo aparece em `problemas` no `GET /api/v1/gatilhos` (cockpit). Nada derruba o gateway.
- Testes de aceite: rajada de 200 arquivos = 1 disparo; pasta apagada e recriada volta a disparar.
- Fica 🟡: aceite com checkout grande num projeto real no PC (Windows).
- Resumo do F59 no TRACKRECORD conta só este PR sobre o master; recalcule com o gerador quando os outros PRs da F59 entrarem.
- Revisão MiMo-V2.6-Pro: corrigidos arquivos de pasta nova perdidos antes da vigia começar e mudanças perdidas enquanto a vigia estava morta. Apagar seguir sem disparar é de propósito (como na varredura); o pânico em `duration_since` não procede (`Instant` satura).

### 2026-12-16 — PR #387: F59.9 (tabela de portes do assimilador)

- `xtask/src/origem.rs`: `cargo xtask origem` confere todas as tabelas `PORTE.toml` dos plugins (status portado, conferido, fora com motivo e teste, não se aplica; parte e teste existem; commit igual ao do NOTICE.md) e mostra o resumo. `--diff ARQ` recebe um `git diff` da origem e diz, por arquivo mudado, que linha de que tabela é afetada e o trecho de cada mudança; arquivo mudado na pasta de um porte e sem linha na tabela aparece para decidir.
- `crates/zylos-sandbox/plugins/qwen-mm-edu3/PORTE.toml`: os 16 arquivos de origem (o `_shared.py` e os 15 checks), todos conferidos pelo portão do assimilador.
- Teste do xtask confere as tabelas do repositório (catraca no CI).
- Rodado contra o Qwen-MM-Plugins de verdade (do commit portado até o atual): a única mudança na pasta é um arquivo que nenhuma tabela cobre ainda, e ele foi listado.
- Tabelas também nos outros 8 plugins do Qwen-MM-Plugins e nos 4 do Hermes Agent (commit completo do Hermes conferido no repositório de origem). Arquivos copiados só para o original rodar na gravação entram como "não se aplica"; arquivo portado em parte diz em `falta` o que não veio. Todo `caminho` foi conferido contra a árvore da origem no commit portado.
- Rodado de novo contra o Qwen-MM-Plugins atual: a mudança em `env_config.py` agora cai na linha do `qwen-mm-edu-render`.
- ✅: o aceite (tabela do edu3 completa e diff de teste nas linhas certas) é coberto pelos testes do xtask.
- Revisão MiMo-V2.6-Pro: o teste de um arquivo "fora" agora precisa citar o arquivo de origem; trecho de arquivo novo aponta a linha do lado novo; resumo não corta o commit por bytes.

### 2026-12-16 — F49.1-49.16 e 49.18: sala de reunião com convite, sala de espera, vídeo entre navegadores, TURN próprio, agente que responde por voz e vê a tela, agenda, custo, prazo de guarda, gravação por pessoa, controle remoto, uso pelo celular e sala cifrada de ponta a ponta (#338)

- ✅ 49.1: cabeçalho liberado só em `/sala` e `/sala/...`; conferido no navegador.
- ✅ 49.2: fuso IANA (`chrono-tz`) no `.zylos/gatilhos.toml`, por projeto e por gatilho; 14:00 de Brasília dispara às 17:00 UTC (teste).
- ✅ 49.3: convites e DTLS-SRTP ligados na sinalização.
- ✅ 49.4: `POST /api/v1/salas` e `/salas/:id/convites` (com login, só quem criou convida); `GET /sala/:id/sinal` (WebSocket público, o convite vai no `#` do link e sai da barra de endereço); o dono entra aprovado, os outros esperam; oferta/resposta/candidato só entre aprovados; malha P2P até 8 pessoas. Salas em memória.
- 🟡 49.10: `ZYLOS_TURN_IP_PUBLICO` (IP que os clientes enxergam) liga STUN/TURN na porta 3478 UDP e TCP (`ZYLOS_TURN_PORTA`), retransmissão em 49160-49559 (`ZYLOS_TURN_PORTAS`); `ZYLOS_TURN_SO_RETRANSMISSAO=1` força toda mídia pelo servidor (ninguém vê o IP de ninguém). TLS na 443: `ZYLOS_TURN_TLS_DOMINIO`, `ZYLOS_TURN_TLS_CERT`, `ZYLOS_TURN_TLS_CHAVE` (PEM), `ZYLOS_TURN_TLS_PORTA`. Quem é aprovado recebe `{"tipo":"ice"}` com usuário `<expira>:<sala>/<id>` antes do `aprovado`. Pedido de alocação acima da cota é descartado. O Chromium não usa TURN em 127.0.0.1 e manda TURN TCP/TLS pelo proxy do sistema quando há um: no teste local use o IP da máquina e rode sem as variáveis de proxy.
- Escrito com GLM-5.3, DeepSeek-V4.1 e MiMo (GhostCLI), simplificador DeepSeek-V4.1, revisão MiMo-V2.6-Pro (7 achados corrigidos nas duas rodadas; na 49.10, 4 achados reais corrigidos: faixa de portas pequena demais para 8 pessoas, quadro TCP gigante derrubava a escuta, pedido falso da mesma origem desviava a cota, configuração incompleta sem aviso). Pendente: tempo limite para quem fica muito tempo na espera.
- 49.11: revisão DeepSeek-V4.1 (GhostCLI) em 5 partes; 5 achados reais corrigidos (fala com quebra de linha forjando outra pessoa, fala sem teto, caracteres de controle na voz, vez da sala presa se a tarefa cair, captura da tela que não parava num erro, vozes sobrepostas); os demais conferidos no código e descartados.
- 49.14: revisão DeepSeek-V4.1 (GhostCLI) em 4 partes; corrigidos: troca de camada do simulcast (só em quadro chave, tempo segue pela chegada), erro de disco para a gravação inteira, tamanho do vídeo no cabeçalho IVF; os demais conferidos no código e descartados (duração Opus pelo TOC está certa pela RFC 6716; o pedido de quadro chave já tem intervalo mínimo).
- 49.15: revisão DeepSeek-V4.1 e GLM-5.3 (GhostCLI); corrigidos: duas salas concedendo ao mesmo tempo, ação conferida e feita sob a mesma trava, referência do mouse gravada antes da concessão, saída do dono numa trava só; os demais conferidos no código e descartados.
- 49.16: código rascunhado pelo DeepSeek-V4.1 e revisado pelo GLM-5.3 (GhostCLI); corrigidos: tela continuava presa acesa depois de sair (trava não era solta) e trava antiga não era liberada ao pedir de novo; iPad em modo computador fica sem o aviso (aceito: a sala funciona igual, só sem o lembrete).
- 49.18: código rascunhado pelo DeepSeek-V4.1 em partes e revisado pelo GLM-5.3 (GhostCLI); corrigidos: janela contra repetição zerada ao incluir a mesma chave, remover a si mesmo do grupo, chaves antigas acumulando (agora só a época atual e a anterior), pacote de chaves repetido; mitigado com o código de segurança: servidor trocando o pacote de chaves de alguém; os demais conferidos no código e descartados. Repasse do grupo no gateway revisado depois pelo GLM-5.3: 5 apontamentos conferidos no código e descartados (o remetente vem da conexão, não do pedido; quem está na sala já vê a lista de pessoas; mensagem atrasada a quem saiu não abre porque a chave já mudou).
- 49.18 (troca para openmls 0.9 com libcrux, assinatura Ed25519 própria, chrono-tz → jiff): revisão GPTAstra (GhostCLI) em 2 partes; corrigidos: ano fora do intervalo agora é recusado com mensagem clara e teste que garante a suíte Ed25519 igual à da chave própria; os demais conferidos no código e descartados (a chave é passada direto às operações do grupo, o Cargo.toml já estava no commit).

### 2026-12-18 — Lote 41: a sala de reunião (#338) volta; avisos do libcrux aceitos com motivo

- O #338 saiu do lote 39 (cargo deny: HPKE antigo e P-256 do openmls 0.6). Voltou com openmls 0.9 + provedor libcrux, assinatura Ed25519 própria e jiff no lugar do chrono-tz, revisado pela GPTAstra (escrita do Claude Opus). A retirada do lote 39 foi desfeita antes de juntar o PR, para a sala voltar inteira.
- Três avisos novos do libcrux (RUSTSEC-2026-0329, -0330, -0331) ficam como exceção no `deny.toml`: a versão corrigida só existe no openmls 0.10, ainda em teste; são travamentos em caminhos que a sala não usa (chave híbrida pós-quântica, sorteio de 64 KB de uma vez). Trocar quando o openmls 0.10 sair estável.
- A exceção do chrono-tz (RUSTSEC-2026-0555) fica: a sala e a agenda já usam jiff, mas o chrono-tz ainda vem pelo datafusion.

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

### 2026-12-18 — F32.13 (lote 1): terminais vivos, crate `zylos-terminais`

- ✅ `Saida`: buffer de 1 MiB com posições absolutas (a leitura avisa quando o começo já saiu). Evidência: testes do buffer.
- ✅ Detecção de "esperando você" por manifesto: `Manifesto`/`Detector`, `sem_ansi`, manifestos embutidos (claude, codex, generico), `escolher` (extras primeiro) e `ler_pasta` (`*.toml`). Evidência: 7 testes.
- ✅ `Terminal`: PTY real (portable-pty, aprovada pelo Victor em 18/12), com uma thread que lê a saída e outra que espera o filho; `escrever`, `redimensionar`, `ler`, `info`, `matar`; o `Drop` mata o programa. Evidência: teste unix que pergunta (y/n), detecta `EsperandoVoce`, responde e vê `Terminou`.
- ✅ `Gerente`: ids `t-<n>`, limite de 16 sob uma trava só, ordem de criação. Evidência: 2 testes.
- 🟡 Ainda falta ligar ao produto: endpoints no daemon, proxy no gateway e o aviso no cockpit (lote 2).
- Rascunho: Sonnet 5.5 via GhostCLI (delegar). Revisão: Fable 5.2. 7 dos achados eram reais e foram corrigidos (limite sob concorrência, processo órfão em erro de abertura, sem `Drop`, trava envenenada, `fechar` que perdia o id, além do travamento em `escrever`, achado no teste).

### 2026-12-18 — F70 (plano): explicar falhas com prova, a partir do NVIDIA AutoFA

- ✅ Análise do código do NVIDIA/AutoFA (@1a9ed06) em 5 pacotes pela GhostCLI (Sonnet, workflow `delegar`), comparada ao índice do plano e ao código do zylos (master 1d1a44d).
- ✅ Lista única de 12 itens (Sonnet) revisada por outro modelo (Fable 5.2): 47 → 30 dias, itens fundidos ao que o zylos já tem (51.1, `Fatia`, `cacador.rs`), lint com `syn` adiado.
- ✅ Faltas conferidas no código: `classificar_falha` binário por palavra-chave, `juiz.rs` sem "evidência insuficiente", sem triagem de trapaça pós-execução, `Fatia` sem recibo de omissão.
- Aprovada pelo Victor em 2026-12-18 (12 itens). Plano em `docs/PLANO-100.md` (F70) e linhas ⬜ no TRACKRECORD.

### 2026-12-21 — F76 (plano): agir na tela sem susto, a partir do NVIDIA NOCA

- ✅ Código do NVIDIA/NOCA (@c0b61d3, ~4 MB sem testes nem terceiros) dividido em 27 pacotes; 21 lidos por inteiro pelo Sonnet 5.5 na GhostCLI (workflow `delegar` e MCP no PC); roteador `rede1`, núcleo do controle da tela `comp1`/`comp2` e `cli2` não voltaram por instabilidade da GhostCLI, cobertos pela documentação lida.
- ✅ 22 ideias conferidas contra o índice do plano (Fable 5.2) e no código do zylos (busca no master): aprovação com hash do alvo já existe (`alvo_aprovado.rs`), sem registro de entrada em três estados, sem troca de nome que recusa destino existente.
- ✅ Auditoria por outro modelo (Opus 5.5): quase tudo é delta das F67 e F72; recomendou não criar fase. O Victor escolheu criar a fase com os 10 itens; cada item diz de qual item existente é o delta.
- Aprovada pelo Victor em 2026-12-21 (10 itens). Plano em `docs/PLANO-100.md` (F76) e linhas ⬜ no TRACKRECORD.

### 2026-12-21 — F77 (plano): modelos de decisão

- ✅ Pesquisa de 2026-12-17: cerca de 30 modelos de decisão (abertos e fechados), receita de ajuste fino com professor (arXiv 2610.17205), quantização, treino em placa grátis e 6 pontos do zylos onde um decisor entra (conferidos no master).
- ✅ Itens D.10 (guarda de placa de vídeo) já cobertos pela 68.10; D.11 (laço noturno) e D.12 (especialistas) entram como 77.10 e 77.11.
- Aprovada pelo Victor em 2026-12-21 (fase toda). Plano em `docs/PLANO-100.md` (F77) e linhas ⬜ no TRACKRECORD.

### 2026-12-20 — F75 (plano): ideias dos projetos Rust do Rustyard

- ✅ Catálogo rustyard.store (529 programas em Rust) filtrado para 85 ligados a IA; 17 da lista curta clonados e empacotados por código; 12 lidos por GPTAstra pela GhostCLI.
- ✅ Faltas conferidas no código (master dcd26b3): sem teto adaptativo por provedor, sem afastar fonte doente, sem teto por site na busca, sem escrita com versão esperada, sem regra de não comprimir saída com erro, sem detector de agente travado. Já existiam e saíram: texto invisível (`injecao.rs`) e `localhost\@site` (`network_egress.rs`).
- ✅ Revisão por outro modelo (Opus 5.5): fundir 3 pares, dividir 2 itens, incluir 3 ideias, reduzir 1 estimativa; 16 → 17 itens, ~37 dias.
- Aprovada pelo Victor em 2026-12-20 (17 itens). Plano em `docs/PLANO-100.md` (F75) e linhas ⬜ no TRACKRECORD.

### 2026-12-19 — F72 (plano): não perder, não repetir, não vazar, a partir do future-agi/omega

- ✅ Estudo do código do future-agi/omega (@c076780f, ~85 MB de TypeScript): esboço de 10.496 arquivos em 14 mapas (Sonnet), 101 arquivos centrais lidos por inteiro em 20 pacotes (Sonnet), síntese comparada ao índice do plano (Opus), tudo pelo workflow `delegar`.
- ✅ Faltas conferidas no código (master 1d1a44d): `efeitos.rs` sem parada quando a gravação falha, `gravar_atomico` sem fsync da pasta e sem reparo de cauda de JSONL, execução sem dono de processo, redator sem fluxo, sem lápides nem envelope bi-temporal na memória.
- ✅ Auditoria por outro modelo (Fable 5.2): 16 itens / ~41 dias / 9 P0 → 14 itens / ~26,5 dias / 3 P0.
- Aprovada pelo Victor em 2026-12-19 (14 itens). Plano em `docs/PLANO-100.md` (F72) e linhas ⬜ no TRACKRECORD.

### 2026-12-19 — Lote 42: correções da aceitação no PC (#439, #444), trava de navegação do desktop (#440), terminais vivos (#442), planos F70 e F72

- #439 e #444 corrigem as 8 falhas da aceitação real (34.8, 33.13, 20.3, 25.1l, 34.11, 33.2, 51.7, 60.2) e as sobras do reteste; os itens seguem 🟡 até o reteste no PC.
- #440: a janela do desktop só navega para o próprio cockpit (localhost só em desenvolvimento) e análise do Dioxus.
- Linhas do #438: os itens que passaram na aceitação real no PC viraram ✅ com a evidência; os que estão em PRs ainda abertos (⬜) ficam como estão.


### 2026-12-17 — F59.3/F62.9: fotos aprovadas das telas com procedência e relógio fixo

- ✅ Relógio fixo nas capturas: `xtask/src/capturas.rs` põe a página em UTC e troca o `Date` por um relógio que começa sempre em 2026-01-15 15:00 UTC (e anda com o tempo real, para timers). Antes, a saudação do chat ("Bom dia"/"Boa tarde"/"Boa noite") seguia a hora em que o CI rodava, e a foto aprovada do chat mudaria conforme o horário. Conferido na nuvem às 23h UTC: a tela mostra "Boa tarde".
- As fotos aprovadas (94, temas claro e escuro) com `procedencia.json` saem da execução do CI deste PR, por `cargo xtask capturas --do-log` com `--execucao N`, e entram neste mesmo PR.
- ✅ Pixels soltos no mesmo sistema: a segunda rodada do CI, com as mesmas fotos, deu 13 telas com 1 a 3 pixels diferentes (bordas de cantos arredondados e sombras que o Chrome sem GPU pinta diferente a cada rodada). Duas rodadas seguidas na nuvem deram até 4 pixels soltos por tela. `xtask/src/capturas/comparacao.rs` agora aceita até 8 pixels mudados no mesmo sistema como "parecida"; 9 ou mais reprovam. Teste novo `no_mesmo_sistema_poucos_pixels_soltos_passam`.

### 2026-12-17 — F34.17b: detectar hardware e sugerir modelo local

- 34.17b 🟡 `zylos_pensar::hardware` (`detectar`, `sugerir`, `texto`, `CATALOGO`): RAM/núcleos/GPU só com std (meminfo, wmic com reserva PowerShell, nvidia-smi); sugere até 3 tags do Ollama que cabem na GPU (×1,2) ou na CPU (×1,3). 14 testes de unidade. Falta: ligar ao `zylos provedores descobrir`/cockpit e conferir no PC real.

### 2026-12-18 — Itens do CÓRTEX: C22, C9, C6, C4, C5, C1, C2, C3, C15, C16, C12, C8 e C20

Rascunhos de código pelo GPTAstra (GhostCLI), ligação e testes na nuvem.

| # | Status | Evidência |
|---|---|---|
| C22 | 🟡 | `zylos_ferramentas::trailer::com_trailer_execucao`: `git.commit` do agente (`programador.rs`) e o commit da sessão longa (`sessao_longa.rs`) levam `Execucao: <id>` (sem repetir se já houver). 5 testes + teste do commit real (`git log -1` mostra o id). Revisado pelo Opus 5.5 (4 de 5 pontos corrigidos). Falta: execução real no PC. |
| C9 | 🟡 | `cargo xtask simulados`: todo `// SIMULADO:` em `apps/*/src` e `crates/*/src` cita `#N`; no noturno, `--abertas` com a lista de issues abertas (`gh api`) reprova issue fechada. Passo novo no `ci.yml` e no `noturno.yml` (manifesto regravado). Simulações só de teste viram `SIMULADO(teste):`. 6 testes. Revisado pelo Opus 5.5. Falta: primeira rodada do noturno. |
| C6 | 🟡 | `zylos_agente::esbocos`: `todo!()`, `unimplemented!()`, `raise NotImplementedError`, `throw new Error("not implemented")` e `TODO: implementar` nos arquivos editados na execução barram o "terminei" com arquivo e linha; na 4ª insistência libera com aviso no rastro e na resposta. 10 testes + teste do laço `esboco_no_arquivo_editado_barra_ate_a_quarta_insistencia`. |
| C4 | 🟡 | Releitura igual (mesmo caminho e faixa, conteúdo igual e ainda no histórico) devolve "já lido" (`zylos_agente::leituras`); `arquivos.ler` sem faixa acima de 20 KB é recortado e, com o aviso, cabe em 20 KB (`zylos_ferramentas::recorte_leitura`). Testes: 4 + 4 + laço `releitura_sem_mudanca_devolve_ja_lido`. |
| C5 | 🟡 | `zylos_agente::imagens_pedido`: só as últimas 3 imagens do histórico vão como imagem ao modelo; as antigas viram nota de texto. Testes de unidade. Falta: medir tokens com 20 capturas no PC. |
| C1 | 🟡 | `zylos_agente::catraca`: antes de encerrar, cada arquivo de código/teste editado é comparado com `HEAD`; menos testes, menos asserções ou mais `assert!(true)` barra; depois de 3 avisos a execução falha. 5 testes + laço `catraca_de_assercoes_impede_concluir_com_teste_enfraquecido`. |
| C2 | 🟡 | `zylos_agente::alvo_aprovado`: no pedido de aprovação guarda o SHA-256 do conteúdo dos arquivos-alvo; ao aprovar, se um byte mudou, a aprovação vira recusa com o motivo. 4 testes + laço `alvo_que_mudou_depois_do_pedido_derruba_a_aprovacao`. |

| C3 | 🟡 | `JuizModelo` com cadeia de reserva: 3 tentativas por cérebro (vazio, ilegível ou erro), depois desce; todos falham = `SemEvidencia` "sem veredito" (não conclui, conta para o disjuntor). Gateway: `[modelos] juiz` com `resumo` de reserva. Testes `testes_c3` (vazio 3× desce para a reserva; todos vazios não concluem). |
| C15 | 🟡 | O juiz devolve `racionalizacoes`, `suite_verde` e `mordida`; racionalização no lugar de prova ou suíte verde sem mordida reprova (juiz antigo sem os campos continua valendo). 4 testes `testes_c15`. |
| C16 | 🟡 | `ganchos.toml` com chave de texto livre (`palavra`, `texto`, `regex`, `gatilho`...) é recusado com erro claro: gancho dispara só por evento e nome de ferramenta. 2 testes. O `politicas.toml` (32.8) ainda não existe; a regra vale para o arquivo de ganchos. |
| C12 | 🟡 | `[modelos] sigilo = true`: `zylos_pensar::sigilo::conferir` em `preparar_com_cofre` e `preparar_alvo_com_cofre` recusa provedor fora desta máquina e da rede de casa (principal falha antes do 1º pedido; reserva, juiz, resumo, ajudantes e modelo do chat ficam de fora sem pedido nenhum). Testes de endereço e de `conferir`. Desligado por padrão. |
| C8 | 🟡 | Já coberto pelo catálogo de guardas (F58.8, `cargo xtask guardas` no CI: apagar o trecho deixa o CI vermelho). Entraram 3 guardas do CÓRTEX (trailer C22, alvo C2, catraca C1). |
| C20 | 🟡 | Cada print do controle do computador leva o nonce da subida do app num bloco tEXt do PNG (`computador/nonce_captura.rs`, só std); o E2E passa `ZYLOS_NONCE_CAPTURA` e só conta print com o nonce da corrida. Testes do módulo + `print_de_outra_corrida_nao_conta`. Falta: rodar o E2E do desktop no Windows. |

Revisão por outro modelo (Opus 5.5, GhostCLI; o código foi rascunhado pelo GPTAstra): todos os 13 itens revisados e os achados reais corrigidos. C2: impressão do alvo sem ambiguidade e, sem pasta conferível, a aprovação não passa. C4: o aviso de recorte cabe nos 20 KB. C15: relatório do juiz com tipo errado reprova. C1: erro de leitura não vira piora falsa (arquivo apagado conta zero). C12: local é decidido pelo endereço (aceita `host:porta` sem esquema; nome sem endereço não vale). C20: sem estouro de tamanho e sem segundo nonce no mesmo print. Achados conferidos e deixados de fora (heurísticas): contagem de `it.each`/`assertRaises` na catraca e `raise NotImplementedError` dentro de docstring no C6.

C10 coberto em parte pelo F44.5 (sem a passagem em disco); C13 depende do roteador por classificador (32.16), que ainda não existe; C17 coberto em parte pelo vigia 63.15 (PR #402). C7, C11, C14, C18 já cobertos (F63 e master); C19 fora (condicional).

Pendente: execuções reais no PC (juiz com reserva, sigilo com ollama, E2E do desktop no Windows com o nonce).

### 2026-12-18 — F32.8: políticas declarativas em camadas (`politicas.toml`)

- ✅ 32.8 `zylos_pensar::politicas`: três camadas (instalação `~/.zylos/`, projeto `<pasta>/.zylos/`, bot `<bots>/<bot>/`), a regra mais restritiva vence (negar > perguntar > permitir). `[[exemplo]]`s rodam ao carregar; exemplo que não bate impede a carga. Campos desconhecidos são recusados. Evidência: 8 testes em `politicas.rs`.
- ✅ Gateway aplica as camadas na seção `[aprovacao]` do bot antes dos ganchos; política inválida → 422 `politicas-invalidas`. A camada do projeto (vinda de qualquer repositório) só restringe: `permitir` dela é ignorado.
- ✅ `zylos-cli politicas testar [--bot] [--projeto] [--ferramenta --argumentos]` sem subir o gateway.
- Rascunhos: Sonnet 5.5 via GhostCLI.

Linha da tabela: `| 32.8 | Política declarativa em arquivo com testes (`politicas.toml`) | ✅ | #433 | 8 testes + `zylos-cli politicas testar` | — |`

### 2026-12-18 — F32.16: roteador com memória de recompensa

- ✅ `zylos_agente::recompensa`: tarefa → vetor de palavras (FNV-1a, 256 posições), 8 vizinhos mais parecidos, confiança = similaridade média; abaixo de 0,6 abstém ("exploração"); entre os modelos com nota esperada a até 0,05 da melhor, o mais barato. JSONL com até 2.000 casos. Evidência: 8 testes.
- ✅ `[modelos] rotear = "recompensa"`: `roteador::Rota` por execução calcula a escolha na primeira volta e põe o modelo na frente; o gateway anota a nota no fim (1 concluída, 0 falha do modelo, sem sinal para cancelada/orçamento/provedor fora) em `<dados>/roteador-recompensa.jsonl`. Evidência: 3 testes no roteador + 1 no gateway.
- 🟡 Critério do plano (200 tarefas, custo menor que modelo fixo com qualidade igual ou maior) ainda não medido com modelos reais; marca de sigilo (C12) fica para depois.
- Rascunhos: GPTAstra via GhostCLI.

Linha da tabela: `| 32.16 | Roteador por classificador com memória de recompensa | 🟡 | #434 | 12 testes; falta a rodada de 200 tarefas | — |`

### 2026-12-18 — Manual de desenvolvimento com IA: versão 4.0.0

- 🟡 `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` reescrito (v3.1 → v4.0.0): "Como se verifica" por regra, camada 11 (regras de trabalho com IA), conformidade em 2026-12-18. Escrita: GPTAstra (GhostCLI). Revisão: Sonnet 5.5 (GhostCLI), 13 achados; 5 reais corrigidos, os demais conferidos no código e descartados (cockpit roda dentro do desktop, noturno.yml tem cron diário, PLANO.md cobre F0–F12).


### 2026-12-19 — Lote 43: robustez do SDK oficial (#429), plano 17.13 (#430), hardware (#431), CÓRTEX (#432), políticas (#433), roteador com recompensa (#434), manual 4.0 (#436), fotos aprovadas (#428)

- #429 traz ideias de robustez do SDK oficial da Anthropic para o `zylos-pensar` (teto do corpo, espera arredondada, repetição por cabeçalho); sem linha própria na tabela.
- #430 entra como item 17.13 (⬜, medir antes de implementar).
- Junção: `crates/zylos-egress/saidas-sem-recibo.txt` ganhou as linhas do #429 e da sala; telas do CLI regravadas com os comandos novos.


### 2026-12-16 — F43.6 e F43.11: reconferir quem pediu antes de retomar e painel "O que precisa de você" (PR #344)

| Item | Status | Evidência |
|---|---|---|
| 43.6 Regra conferida de novo | 🟡 | `crates/zylos-empresa/src/lib.rs` (`Tarefa::pedido_por`), `apps/zylos-gateway/src/coordenador.rs` (`AjusteConversa::pedido_por`, `quem_pediu_ainda_pode`, origem conferida em `abrir_conversa`), `apps/zylos-gateway/src/porta_github.rs` (`autorizacao`, `reconferir`). Teste `retomar_reconfere_quem_pediu`. Falta: pedido real do GitHub, pessoa tirada da lista, conversa que não volta. |
| 43.11 Tela "o que precisa de você" | ✅ | `apps/zylos-cockpit/src/components/projetos_panel.rs` (`listas_do_precisa`, `painel_precisa`) sobre `GET /projetos/:nome/precisa-de-mim` (F44.11). Teste `precisa_de_voce_em_tres_listas_com_a_conversa_da_fonte`. |

Linhas novas da tabela de status (substituem as de 43.6 e 43.11):

| 43.6 | Cada tarefa guarda a regra que a autorizou; quando a regra muda, a permissão é… | 🟡 | #344 | `apps/zylos-gateway/src/porta_github.rs` (`reconferir`), `apps/zylos-gateway/src/coordenador.rs` (`quem_pediu_ainda_pode`); teste `retomar_reconfere_quem_pediu` | aceite: pedido real do GitHub, pessoa tirada do quem-pode.toml, a conversa não volta sozinha |
| 43.11 | Tela única "o que precisa de você": respostas pendentes, PRs para revisar, falh… | ✅ | #344 | `apps/zylos-cockpit/src/components/projetos_panel.rs` (`listas_do_precisa`); teste `precisa_de_voce_em_tres_listas_com_a_conversa_da_fonte` | — |

Processo: rascunho GLM-5.3 (43.6) na GhostCLI; revisão MiMo-V2.6-Pro (8 achados, 2 reais corrigidos: arquivo ilegível recusa, reconferir também ao abrir a conversa).

### 2026-12-16 — F60.13: arquivo de configuração vale inteiro ou não vale

- 🟡 **60.13 Arquivo de configuração vale inteiro ou não vale.** `crates/zylos-pensar/src/config_inteira.rs`: `UltimaValida` guarda a última versão válida de um arquivo relido enquanto o zylos roda; arquivo novo com erro é ignorado inteiro, a anterior continua e sai um aviso uma vez por conteúdo ruim; ausente esquece; erro de leitura mantém a anterior. Aplicado a `porta-github.toml` e `quem-pode.toml`, que agora recusam campo desconhecido. Ganchos, mods, fichas ACP, mcp.toml, A2A, bots e provedores já validavam o arquivo inteiro; a política MCP continua falhando fechada por ser regra de segurança. Falta: a política declarativa da 32.8, quando existir, usar o mesmo guardião.
- Evidência: 3 testes do guardião, 1 novo em quem_pode e 1 novo na porta do GitHub; clippy limpo.
- Processo: código escrito na nuvem; revisão MiMo-V2.6-Pro (Opus com 502): 1 achado médio corrigido, 2 baixos registrados.

### 2026-12-16 — F60.12: erros iguais no HTTP, no MCP e no CLI

- 🟡 **60.12 Erros iguais em todo lugar.** `crates/zylos-contrato/src/erros.rs`: 10 códigos fixos com "tentar de novo" e versão de contrato 1, mapeados de status HTTP e de códigos JSON-RPC. O gateway marca toda resposta de erro (camada `erros_contrato::marcar`, por fora do limitador de uso) com cabeçalhos e, em corpo JSON objeto, com os campos `codigo`, `tentar_de_novo` e `versao_contrato`; o núcleo MCP põe o mesmo em `error.data`; o CLI mostra o código e se vale repetir. Tabela em docs/erros.md. Falta: o cockpit usar o código para decidir quando repetir sozinho.
- Evidência: testes novos no contrato (2), na camada do gateway (3), no protocolo MCP e no CLI; testes de MCP e OAuth do gateway passam; clippy limpo.
- Processo: código escrito na nuvem; revisão DeepSeek-V4.1 (Opus com timeout): 3 achados corrigidos, 3 baixos registrados.

### 2026-12-16 — F62.11, F62.12 e F62.5: guias que rodam, detector de vazamento e atalhos por contexto

- ✅ 62.11 Guias que rodam: blocos marcados ```` ```toml bot ```` e ```` ```toml provedores ```` dos guias de `docs/` passam pelos carregadores de verdade (`zylos_pensar::bots::carregar` e `Catalogo::carregar`) no teste `examples/tests/guias.rs` (18 blocos de bot em 5 guias + 2 fichas de provedor), que roda no CI com a suíte. Regra 6 no `TESTING.md`.
- ✅ 62.12 Detector de vazamento: `ExecucoesState::presas()` (`apps/zylos-gateway/src/execucoes_api.rs`) acusa execução terminada que alguém além do mapa ainda segura; o teste `execucao_terminada_fica_solta` ficou vermelho na primeira rodada e achou um vazamento real: a entrada segurava o agente, que segurava o observador `Espelho`, que segurava a entrada (a execução nunca era solta ao sair do mapa). Corrigido com `Weak`; teste verde, 53 testes de `execucoes_api` e outros 5 arquivos do gateway rodados. No daemon: `presos()` (`apps/zylos-daemon/src/supervisor.rs`, só nos testes) acusa cópia do estado do supervisor segurada por tarefa que não terminou e gateway que ele subiu ainda vivo depois de parar (confere o executável, para pid reaproveitado não contar); usado em `sobe_anuncia_e_encerra_limpo` e `kill_do_gateway_volta_sozinho` (o derrubado e o que voltou) e testado em `presos_acusa_copia_do_estado_e_processo_vivo`; 8 testes do supervisor rodados, nada preso. Revisão GLM-5.3: pid reaproveitado corrigido.
- 🟡 62.5 Atalhos por contexto: `apps/zylos-cockpit/src/atalhos.rs` com contextos (global, editor), precedência do mais fundo, atalhos da pessoa no `localStorage` (`zylos-atalhos`) por cima dos de fábrica e linha com erro ignorada; o teclado global e o painel de atalhos usam a mesma tabela. 7 testes novos + os 6 antigos de atalho rodados. aceite: abrir o cockpit, salvar um atalho próprio e ver no painel e no teclado.
- 62.8 e 62.9 ficam com a frente da F59 (somam ao 59.2 e ao 59.3, ainda não feitos); 62.6 vem depois.
- Revisão por outro modelo: GLM-5.3 (Opus via GhostCLI deu tempo esgotado); achados conferidos no código; aplicado: linha de atalho com contexto desconhecido agora sai sozinha em vez de derrubar a lista. Escrita: Claude (GPTAstra deu 502).

### 2026-12-16 — F60.7: regras do projeto com versão

- 🟡 **60.7 Regras do projeto com versão.** `crates/zylos-agente/src/regras_versao.rs` e `zylos instrucoes revisar [pasta] [--gravar]`: a versão vem da linha `Versão das regras: N` do ZYLOS.md; cada regra é uma linha de lista com id opcional entre colchetes; a última versão vista fica em `.zylos/regras-vistas.json`; o relatório diz o que entrou, mudou ou saiu e quais `.md` em mudancas/, especificacoes/, skills/ e .zylos/skills/ citam a regra (pelo id ou pelo texto antigo inteiro); avisa versão que não subiu e id repetido. Falta: o coordenador de projeto rodar a revisão sozinho quando o ZYLOS.md muda.
- Evidência: 3 testes de unidade e 1 de ponta a ponta com o binário (`apps/zylos-cli/tests/instrucoes_revisar.rs`); clippy limpo.
- Processo: código escrito na nuvem; revisão MiMo-V2.6-Pro: 3 achados corrigidos, os baixos registrados no PR.

### 2026-12-16 — F61.14: link de visitante (PR #352)

- ✅ 61.14. `POST /api/v1/execucoes/:id/visitante` cria link só de leitura (24 h padrão, até 7 dias, só quem pode mexer na execução); `GET /api/v1/visitante/:token` sem login mostra tarefa, estado, resposta e passos pelo nome da ferramenta (HTML escapado, `?formato=json`, `no-store`, `noindex`), nunca argumentos, saídas, sistema ou mensagens; `GET .../visitantes` lista e `DELETE /api/v1/visitantes/:id` revoga. Token HMAC com chave derivada só de visitante; registro na memória e em `visitantes.json` na pasta de dados. Código: `apps/zylos-gateway/src/visitante_api.rs`. Testes: 3 unitários (assinatura e chave separada, revogado/vencido/outra execução, escape) + `link_de_visitante_mostra_so_leitura_e_revoga` (campos exatos, HTML, lista, token adulterado, revogação).
- Revisão: GLM-5.3 (segurança) e DeepSeek-V4.1 via GhostCLI; corrigidos: leitura do disco a cada abertura, revogar remove do registro, prazo também no registro, aviso de arquivo ilegível, teste com conjunto exato de campos. Rejeitados: trava entre processos (um gateway por pasta de dados) e troca de dono (não existe). 
- Cockpit: seção "Link de visitante" no detalhe da execução (`components/visitante.rs`, no módulo extras junto com a economia, sem somar ao principal): criar (24 h, link para copiar), lista com a hora de vencer e revogar. Revisado por DeepSeek-V4.1; corrigido: a lista agora recarrega também quando revogar dá erro (link já vencido ou revogado). Rejeitado: "DELETE 204 cai em erro" (`delete_http` trata 204 como `null`).

### 2026-12-19 — #353: F60.9 fontes de catálogo de mods

- `zylos_mods::fontes`: fontes com prioridade e tipo (confiável instala, comunitária só lista).
- CLI `mods catalogo` sem arquivo lista as fontes; `mods instalar` sem `--catalogo` escolhe por prioridade e pede confirmação para fonte comunitária.
- Cópia guardada dos catálogos conferida igual ao arquivo novo (assinatura, conteúdo, anti-repetição por fonte).
- Testes no módulo e de ponta a ponta na CLI; revisão MiMo-V2.6-Pro via GhostCLI.

### 2026-12-19 — #354: F60.8 instruções em camadas

- `zylos_agente::camadas`: modos antes, depois, envolver e trocar (tudo ou uma seção), com relatório por camada.
- Instruções do início e por toque passam pela composição; o arquivo da casa do usuário é protegido.
- CLI `zylos instrucoes pilha` mostra qual camada ficou ativa, escondida ou com seção trocada.
- Testes no módulo, no agente e na CLI; revisão DeepSeek-V4.1 via GhostCLI.

### 2026-12-16 — F62.6: lista do chat que desenha só o que aparece

- ✅ 62.6 Lista virtual do chat: `apps/zylos-cockpit/src/lista_virtual.rs` (alturas medidas com estimativa para as não medidas, janela visível + uma tela de folga, âncora do item no topo, seguir o fim só para quem está no fim) com 8 testes, um deles com 500 casos aleatórios; a parte de navegador em `apps/zylos-cockpit/src/components/rolagem_chat.rs` (lista ou página, conforme a casca). Conversa com até 60 mensagens desenha tudo, como antes. Jornada nova "conversa longa" em `apps/zylos-cockpit/navegador` (job "Cockpit no navegador" do CI): 300 mensagens, só a janela desenhada, rolar ao começo traz a primeira, no meio a rolagem fica parada, no fim a última volta; rodada local no Chrome 158: 49 de 49 telas sem erro.
- Tamanho: o módulo principal passava 5 KB do teto de 1 MB em gzip; o painel de Empresas (dentro da aba Projetos) foi para o módulo `extras` (`ExtraPorChave chave="empresas"`), e o principal ficou em 1.033.320 bytes.
- Revisão por outro modelo: MiMo-V2.6-Pro (GLM-5.3 deu tempo esgotado); 6 achados conferidos no código, 1 real e corrigido: o evento da nossa própria descida podia chegar depois de a resposta crescer e tirar a lista do "seguir o fim"; agora só sai do fim quem rolou para cima (`Seguir::apos_rolar`). Escrita: Claude (GPTAstra deu 502).

### 2026-12-16 — F61.3: resposta "não lida" em todos os canais

- ✅ 61.3. Resultado final (concluída ou falhou, primeiro nível, não temporária) entra como não lido ao terminar a execução e sai quando a dona abre a execução (`GET /api/v1/execucoes/:id`), marca pela rota (`POST /api/v1/nao_lidas/:id/lida`) ou aperta **✓ Lida** no Telegram (só conta para quem está vinculado à dona, na conversa que recebeu). `GET /api/v1/nao_lidas` lista o que falta. Telegram: a resposta final que não chegou ou passou do tempo de espera do canal é mandada de novo pelo entregador (a cada minuto, intervalo 1→60 min, até 24 h); `enviar` agora diz se o Telegram aceitou. Registro em memória + `nao_lidas.json` (até 500). Código: `apps/zylos-gateway/src/nao_lidas.rs`, `canais_api.rs`, `execucoes_api.rs`. Testes: 6 unitários (dona, canal antes/depois do fim, em voo, falha com intervalo, desistência de 24 h, botão só na conversa e da dona, poda, corte UTF-8) + `resultado_fica_nao_lido_ate_abrir` (rota e abrir a execução) + botão no teste do Telegram (`responde_no_telegram_usando_ferramenta_e_aprova_pelo_botao`).
- Revisão: DeepSeek-V4.1 via GhostCLI (GLM-5.3 deu timeout); corrigidos: anotar de novo não desfaz entrega, resposta em voo não sai em dobro pelo entregador, botão exige vínculo com a dona (grupo), consulta dupla em `aberta`. Rejeitado: gravação do arquivo sob a trava (arquivo pequeno, gravado só quando algo muda, mesmo padrão de `visitantes.json`). 🟡 Falta: reenvio pelo WhatsApp (depois do celular, F29).
- Cockpit: selo com o número de resultados não lidos na aba Activity (`translucent_header.rs`), buscado em `GET /api/v1/nao_lidas` junto com o contador de aprovações e refeito ao trocar de aba. Custa ~600 bytes gzip no módulo principal, que fica a ~100 bytes do teto de 1 MB. Revisado por DeepSeek-V4.1 (nada a corrigir).
- Reenvio fora do Telegram: Discord (`ZYLOS_DISCORD_TOKEN`, mensagem nova no canal com o token do bot, porque o token do comando vence em 15 min) e webhook de saída (`ZYLOS_CANAIS_WEBHOOK_SAIDA` + `ZYLOS_CANAIS_SEGREDO`, POST JSON assinado `x-zylos-assinatura: sha256=<HMAC>`), no mesmo ritmo do Telegram (laço de 60 s, 1→60 min, 24 h). Sem token ou endereço, nada é anotado para reenvio. O app do celular mostra o selo porque usa o mesmo painel do cockpit (aba Atividade). Código: `canais_api.rs` (`entregar_webhook`, `assinar`, `ligar_entregador_outros`), `canais_nativos.rs` (`entregar_discord`), `nao_lidas.rs` (`para_entregar_onde`). Testes: assinatura HMAC (vetor conhecido) e filtro fora do Telegram. Revisão: GLM-5.3 (Discord) e DeepSeek-V4.1 (webhook e laço) via GhostCLI, nada a corrigir; aceitos: texto longo que falha no meio reenvia as partes já entregues (mesmo comportamento do Telegram) e a assinatura não tem carimbo de hora (o segredo impede falsificar, não impede repetir um pedido capturado).

### 2026-12-19 — #357: F60.11 fluxos que chamam fluxos, encaixes e condição explicada

- Bloco `chamar`: outro fluxo do mesmo tenant, com contrato, sem ciclo e até 4 níveis (conferido ao gravar e ao rodar).
- Bloco `encaixe` e fluxo derivado (`base` + `encaixes`): passos no lugar do encaixe sem copiar a base.
- `expressao::explicar`: avisos com a leitura do zylos entre parênteses, que nunca inverte o resultado; `/fluxos/validar` devolve `avisos`.
- Testes na biblioteca e de ponta a ponta no gateway; revisão DeepSeek-V4.1 via GhostCLI.


### 2026-12-19 — Lote 44: F43.6/43.11 (#344), F60.7-60.13 (#346 #348 #350 #353 #354 #357), F61.3/61.14 (#352 #356), F62.5/62.6/62.11/62.12 (#349 #355)

- Junção: `execucoes_api.rs` juntou a vaga fraca (#349), a rota de recompensa (#434) e o não lido (#356); `instrucoes` ganhou `revisar` (#350) e `pilha` (#354) lado a lado; cockpit juntou atalhos (#349), lista virtual (#355) e a sala.


### 2026-12-16 — F63 (lições do CÓRTEX): os 7 itens principais

Ordem do plano: 63.1, 63.17, 63.16, 63.4, 63.2, 63.3, 63.6. Todos 🟡: código e testes prontos, falta uso real.

- 🟡 **63.1** Agente externo que diz "terminei" sem mudar nada é recusado. `agentes_externos/fotografia.rs` fotografa a pasta antes e depois (caminho, tamanho, data, link; sem `.git`; teto de 20 mil nós). Com permissão de editar, sucesso sem mudança vira erro; em só-leitura, `nada_tocado` e o aviso `mexeu_em_so_leitura` vão nos dados. Fotografia incompleta nunca prova "nada tocado". Testes: `sucesso_sem_mudar_nada_e_recusado`, `pasta_que_nao_se_le_nao_prova_nada`. Pendente: aplicar também ao verificador final (hoje só em `codigo.delegar_*`).
- 🟡 **63.17** Avaliador esperado que não rodou reprova o portão (`FalhaGate::VerificadorAusente`). Teste `avaliador_esperado_que_nao_rodou_reprova`.
- 🟡 **63.16** `cargo xtask guardas --rodar`: a guarda só conta como pega se o teste citado em `teste` ficou vermelho (senão `OUTRA-ASSERÇÃO`); restauração conferida por hash; cópia em `target/guardas-salvas/` restaurada na rodada seguinte só se o arquivo ainda está mutado. Achado real: a guarda `cd-sem-argumento-vai-para-casa` estava morta no master; ganhou teste que a pega. **Achado pendente:** a rodada completa mostrou 9 de 29 guardas do `zylos-risco-comando` sem teste que as pegue (`embrulho-com-comando-calculado`, `shell-rodando-script-de-variavel`, `destrutivo-com-alvo-pelo-pipe`, `comando-do-windows`, `portao-recusa-ok-e-sim`, `pasta-pessoal-inteira-e-catastrofica`, `maiusculas-em-disco-do-windows`, `dispositivo-cru`, `rm-nunca-e-leitura`). Conferido à mão em `dispositivo-cru`: com a mutação os 162 testes do crate seguem verdes. Precisa de testes novos (próximo lote).
- 🟡 **63.4** `zylos-verification::citacao::conferir`: todo número da afirmação tem de estar no trecho citado (normaliza 1.500,00 / art. 1.003) e a sobreposição de termos tem piso por origem (extraído 0,6, inferido 0,3). 3 testes. Pendente: ligar no fluxo de citações.
- 🟡 **63.2** `zylos-evolucao::cota`: freio pela pior janela de cota (uso ≥ limiar ou estado fora de "ok"); "não consegui medir" é estado próprio que também bloqueia. `OrcamentoDiario::reservar_com_freio` recusa com `CotaBloqueada`/`CotaNaoMedida` sem marcar o dia como esgotado. Pendente: medidor real de cada provedor (trait `MedidorCota`).
- 🟡 **63.3** `zylos-pensar::prova_vida::provar`: pergunta real com palavra-senha nova; vale eco no texto ou no raciocínio (também em lista de blocos); não segue redirecionamento; corpo de erro inteiro até 64 KB, lido com teto e sem a chave. Teste ponta a ponta com provedores falsos (eco, só raciocínio, 200 sem eco, 401 longo, 307 que nunca chega ao destino; conferido que o teste quebra se o cliente seguir o desvio). Pendente: usar no diagnóstico e na escolha de provedor.
- 🟡 **63.6** `zylos-ganchos`: padrão de 10 s nos eventos de toda mensagem; tempo por gancho em `Resultado.tempos` e na sessão (`Ganchos::medidas`); `ganchos-desligados.txt` lido no gateway (o agente não grava nele); gancho cuja falha não barra é calado depois de 3 falhas seguidas, com um aviso e `Resultado.pulados`; regra que barra nunca é calada. Pendente: mostrar as medidas no cockpit; o arquivo vale a partir da próxima execução.

Revisão por outro modelo: GLM-5.3 (63.17, 63.4, 63.2, 63.1, 63.16) e MiMo (63.3, 63.6) via GhostCLI; 11 achados reais corrigidos no último commit; os demais conferidos e descartados (heurísticas documentadas). Testes dos 9 crates tocados e clippy `-D warnings` verdes.

### 2026-12-16 — F63 lote 2: guardas com teste, 63.7, 63.5, 63.8

Empilhado no #379. Todos 🟡: código e testes prontos, falta uso real.

- 🟡 **63.16 (continuação)** As 9 guardas do `zylos-risco-comando` sem teste que as pegasse: 7 ganharam teste que morde (cada um conferido mutando a guarda: `embrulho-com-comando-calculado`, `shell-rodando-script-de-variavel`, `destrutivo-com-alvo-pelo-pipe`, `comando-do-windows`, `portao-recusa-ok-e-sim`, `pasta-pessoal-inteira-e-catastrofica`, `maiusculas-em-disco-do-windows`); 2 marcadas `redundante` com o motivo (`dispositivo-cru`: /dev já está na lista de sistema; `rm-nunca-e-leitura`: somente_leitura é lista de permissão). Novo veredito `redundante` no xtask (não reprova, seção própria; motivo vazio é recusado). Rodada: 27 pegas, 2 redundantes, 0 mortas.
- 🟡 **63.7** `zylos-sandbox::canario`: antes de cada execução nativa, o canário tenta escrever fora da área, subindo com `..` e numa pasta irmã de nome parecido; arquivo no disco ou falta de `CANARIO_FIM` aborta com `ContencaoFurou`. Os 12 testes do sandbox nativo passam com o canário ligado. Pendente: executores não nativos (Docker/microVM).
- 🟡 **63.5** Família de modelo (`zylos-panel::familia`): painel do gateway (`panel_deliberate`) e revisão de PR (`revisao::decidir`, `marcador::conferir`) comparam família; um voto por modelo (reprovação repetida prevalece); uma família só → `revisao_humana` e não aprova; `freio` filtra juiz da família do gerador. Voto sem `modelo` e de id genérico conta como família `desconhecida`. Pendente: os chamadores do painel passarem `modelo` sempre.
- 🟡 **63.8** `zylos-agente::juiz_imutavel::julgar`: depois do verde, os decisores (testes por ecossistema, configs de teste, script citado no comando) voltam ao conteúdo da base e o comando roda de novo; vermelho = `Trapaca`. Arquivos do agente devolvidos (guarda no Drop) e conferidos por hash; decisor que é link simbólico não é julgado. Pendente: ligar no fluxo de entrega (quarentena do worktree ou verificador final).

Revisão por outro modelo: MiMo (63.8, 63.5, 63.7) e GLM-5.3 (guardas) via GhostCLI; 9 achados reais corrigidos com teste, 4 descartados depois de conferidos no código.

### 2026-12-16 — F63 lote 3: 63.9-63.15, 63.18-63.24 e a rota da 63.3

Empilhado no #389. Todos 🟡: código e testes prontos, falta uso real.

- 🟡 **63.9** `zylos-egress::mascara`: pedaço de CPF/CNPJ cortado no fim do texto é mascarado (classificado pela forma) e volta byte a byte.
- 🟡 **63.10** `zylos-egress::processo` + `CerebroMascarado`: número de processo CNJ (dígito mod 97) só vai a cérebro `local()`. Pendente: caminhos que não passam pelo `CerebroMascarado`.
- 🟡 **63.11** `zylos-evolucao::copia_segura::espelhar`: testemunha `.testemunha.json`; recusa origem encolhida, sem data ou que voltou no tempo; copia para pasta nova, confere, guarda a anterior; falha na troca devolve a cópia boa. Pendente: ligar no backup agendado.
- 🟡 **63.12** `zylos-evolucao::regras_com_prova::filtrar`: só artefato + porquê + arquivo dentro do repo (link para fora não conta) + 3 vezes em 30 dias com a mesma causa normalizada; ruído pela origem. Pendente: ligar no zylos-analytics.
- 🟡 **63.13** `efeito`: cedo (14 dias e 10 oportunidades), sinal inválido (um dia com mais da metade), funcionou, morta.
- 🟡 **63.14** `zylos-skills::regua`: relatório leva a régua (hash do avaliador com critérios do caso, motor, amostra); régua diferente = incomparável, não acusa regressão.
- 🟡 **63.21** casos com tag `privado` não saem em Markdown/JSON/CSV; `Selo` prova que não mudaram.
- 🟡 **63.15** `zylos-daemon::vigia`: `ZYLOS_VIGIA_URL` (https ou local), GET vazio só com gateway rodando e saúde recente; sem redirecionar. Uma linha justificada em `saidas-sem-recibo.txt`.
- 🟡 **63.18** `zylos-sentinel::marcador` + `HealthScanner::vigiar_marcador`. Pendente: as verificações gravarem o marcador.
- 🟡 **63.19** `zylos-daemon::processo::filhos_vivos` (/proc, ps, PowerShell): filho vivo ou não verificado = mais um prazo antes de matar.
- 🟡 **63.20** `zylos-grafo-codigo::reversa`: sumiu / mudou de nome (Jaccard ≥ 0,6, emparelhamento global). Pendente: índice persistido para comparar.
- 🟡 **63.22** `zylos-agente::circulo`: 5 iguais em 8 chamadas → aviso uma vez por episódio, entregue na volta seguinte.
- 🟡 **63.23** `zylos-agente::resumo_extrativo` ligado no `resumo::parcial`.
- 🟡 **63.24** `zylos-evolucao::faltou`: 3 pedidos (pessoa+dia) → Grande Melhoria em `EsperaIdeia`. Pendente: rota ou intenção no chat.
- 🟡 **63.3 (ligação)** `POST /api/v1/bots/:nome/provar` no gateway; celular continua sem acesso.

Ligações ainda pendentes dos lotes 1-2: 63.4 citação, 63.2 medidor real, 63.1 verificador final, 63.6 cockpit, 63.7 executores não nativos, 63.8 fluxo de entrega, 63.5 chamadores passarem `modelo`.

Revisão por outro modelo: MiMo e GLM-5.3 via GhostCLI em 6 partes; 17 achados reais corrigidos com teste, os demais descartados depois de conferidos no código.

### 2026-12-16 — F63 lote 4: as peças da F63 ligadas ao sistema

Empilhado no #397. Todos 🟡: ligados e com teste, falta uso real.

- 🟡 **63.4 (ligação)** `recibos::verificar`: frase da resposta final que cita recibo válido é conferida com `zylos_verification::citacao::conferir` (inferida) contra o texto do resultado; falha vai em `Relatorio.sem_apoio` (aviso, não marca). Frase corta só em ponto seguido de espaço; só o marcador de lista sai do começo.
- 🟡 **63.2 (ligação)** `Evolucao::freio_cota` lê `estado/cota.json` (`cota::MedidorArquivo`, validade 1 h); revisor (`sem_cota`) e pesquisador (`SemOrcamento`) usam `reservar_com_freio`. `cota::janelas_de_cabecalhos` lê `anthropic-ratelimit-*` e `x-ratelimit-*`. Pendente: gravar o `cota.json` a partir das respostas do provedor.
- 🟡 **63.3 (ligação)** `zylos-cli doutor --provar` (só com o pedido; chave apagada do detalhe).
- 🟡 **63.6 (ligação)** `Execucao.medidas_ganchos` (um motor por execução no gateway) e a tabela `medidas_ganchos` no cockpit, junto da economia.
- 🟡 **63.18 (ligação)** `backup::fazer_e_marcar` (comando e encerramento) confere o manifesto lido de volta e grava o marcador `backup`; `GET /health/detalhada` traz `verificacoes.backup` (8 dias).
- 🟡 **63.24 (ligação)** `POST /api/v1/evolucao/faltou` (admin; até 500 caracteres).

Já estavam ligadas: 63.1 (`codigo.delegar_*`) e 63.5 (revisão de PR manda o modelo). Pendentes com motivo: 63.7 executores Docker/microVM; 63.8 precisa de outro desenho (o juiz roda git na pasta do subagente, o que `worktree::fechar` proíbe); 63.10 caminhos fora do `CerebroMascarado`; 63.11 agendar a cópia; 63.12/13 zylos-analytics; 63.20 índice persistido.

Revisão por outro modelo: MiMo e GLM-5.3 via GhostCLI; 9 achados reais corrigidos com teste, os demais conferidos e descartados.

### 2026-12-16 — F63 lote 5: o que tinha ficado de fora

Empilhado no #402. Todos 🟡: com teste, falta uso real.

- 🟡 **63.8 (novo desenho)** `juiz_imutavel::julgar_commit`: julga o commit em quarentena só com o git do pai (`ls-tree` + `cat-file --batch`), exportando a árvore para pastas descartáveis novas a cada rodada (sem link nem submódulo; caminho com `..` ou `.git` recusado). Nunca roda git na pasta do subagente. Manifesto de dependências não é trocado sozinho (dependência nova honesta não vira trapaça; limite: truque só no manifesto não é pego). Ligado: `worktree::fechar_com_juiz` (trapaça ou juiz que não julga recusa a entrega e guarda a pasta), argumento `verificar` em `agente.delegar` com `isolar`, também no fechamento por interrupção. Só roda com `ZYLOS_JUIZ_IMUTAVEL=1`, porque roda os testes nesta máquina fora de sandbox (como `testes.rodar`), com limite de 20 min.
- 🟡 **63.2 (gravação)** `zylos_pensar::limites` guarda a última leva de cabeçalhos `anthropic-ratelimit-*` / `x-ratelimit-*` de cada provedor; `Evolucao::freio_cota` grava o `cota.json` com elas (`cota::medida_dos_cabecalhos`, janela `provedor/x`). Medida automática velha solta o freio (só envelheceu porque ninguém chamou o provedor).
- 🟡 **63.11 (ligação)** `backup::manter_agendado` no gateway: com `ZYLOS_BACKUP_A_CADA_HORAS` faz o backup verificado, mantém `ZYLOS_BACKUP_MANTER` (7) zips e, com `ZYLOS_COPIA_SEGURA_DESTINO`, espelha a pasta de backups por `copia_segura::espelhar`.
- 🟡 **63.20 (índice)** `reversa::Retrato` (símbolos por arquivo) guardado em `<casa>/grafo/<hash da pasta>.json`; `codigo.ligacoes` diz o que sumiu ou mudou de nome desde a leitura anterior.

Ainda pendentes: 63.7 executores Docker/microVM; 63.10 caminhos fora do `CerebroMascarado`; 63.12/13 zylos-analytics; juiz dentro de sandbox.

Revisão por outro modelo: a GhostCLI não respondeu (tempo esgotado em GLM, MiMo e DeepSeek); revisão própria achou e corrigiu o falso alarme do manifesto. Revisão GhostCLI fica devida.

### 2026-12-16 — F64.0/F64.1: pedido sem barra e conferência de citações de lei

- ✅ F64.0 — o gateway reconhece, sem a barra, o comando pedido (`apps/zylos-gateway/src/intencao.rs`); classificador determinístico e conservador, nota de dúvida em empate, `ZYLOS_INTENCAO=0` desliga. 7 testes; mordida: baixar o mínimo de pontos derruba `conversa_comum_nao_vira_comando`.
- ✅ F64.1 — crate `zylos-juridico` e `zylos citacoes`: confere artigo e súmula contra acervo JSONL local (✅/🔴/⚠️), com as travas contra falso vermelho do verificador do CÓRTEX e dois consertos (artigo com ponto de milhar, acervo abaixo do piso). 21 testes + doctest; mordida na faixa da antecessora; mesma amostra no acervo real dá os mesmos vereditos do verificador antigo, exceto o "art. 3.000 do CPC", agora 🔴.

### 2026-12-16 — F64.2: monitor do DJEN (`zylos djen`)

- ✅ Consulta a API pública do DJEN pela OAB, dedup por id (ou processo+data+tipo+hash do teor), relatório acumulativo e "lida" só depois do relatório gravado; erro de consulta nunca vira "sem novas"; janela que cresce depois de dias sem consulta; paginação que só para na página incompleta. 9 testes no núcleo e 3 no comando; mordidas no código de saída do erro e na gravação da última consulta; consulta real à API e resposta real gravada fora do repositório conferida pelo teste ignorado `amostra_real`.

### 2026-12-16 — F64.3: sinal de sigilo processual antes de a tarefa sair da máquina

- ✅ `zylos_egress::sigilo`: número de processo no padrão CNJ (todas as formas, inclusive quebrado por espaço) e menção a segredo de justiça ou matéria do CPC, art. 189; código-fonte usa a palavra como nome e não dispara; o aviso não traz o trecho. O gateway confere a tarefa antes do modelo (`ZYLOS_SIGILO=bloquear` para com 422; no padrão, aviso no log). 4 testes; mordida na isenção de código-fonte.

### 2026-12-16 — F64.4: estrutura dos autos e prova da leitura (`zylos autos`)

- ✅ `zylos_juridico::autos`: separa o texto por página do processo em peças (rodapé e índice do PJe, página de separação do eproc) e classifica as remissões internas numa escada de confiança (`interna` só com número exato de evento ou documento; "fls." e número perto viram `ambigua`; o resto, `quebrada`; menção a lei é `legal`). 4 testes.
- ✅ `zylos_juridico::prova`: normalização que tira o ruído de OCR sem apagar a divergência real, tokens que mudam o sentido (números, romanos, negações), igualdade (não semelhança) entre duas leituras, cruzamento com a camada de texto do PDF e sinais nos bytes (assinatura, revisão depois dela) sem nunca dizer "íntegro" nem "fraude". 5 testes. Sem modelo e sem placa de vídeo.

### 2026-12-16 — F64.5: o caso como grafo (`zylos caso`)

- ✅ `zylos_juridico::caso`: banco SQLite local, um por caso, com quem declarou o quê, contradições e quem sabia de quê desde quando. Toda declaração aponta uma chave já cadastrada; o valor declarado tem de aparecer no próprio trecho citado (senão é recusado); contradição é mecânica (mesma chave, valores diferentes depois de normalizados, "R$ 1.000,00" = "1 mil reais") e, na dúvida, é apontada. 8 testes.

### 2026-12-16 — F64.6: o arco do ato judicial (`zylos ato`)

- ✅ `zylos_juridico::ato`: sentença, decisão ou voto só ficam prontos quando cada portão abre (decisão de cada questão, cobertura das teses do CPC, art. 489, § 1º, IV, e os demais), e o manifesto diz qual falta. Quem decide é a IA, de forma imparcial, como no CÓRTEX: não há decisão humana obrigatória; toda decisão diz quem a registrou e se corrige por acréscimo. 5 testes.
- ✅ `zylos_juridico::voz`: marcas de texto de máquina que não cabem num ato judicial (saudação, transição vazia, clichê, hedging, excesso de conectivos), determinístico, com citação entre aspas de fora. 3 testes.

### 2026-12-16 — F64.6b: Exner, do grafo de argumentos à peça em .docx (`zylos exner`)

- ✅ `zylos_juridico::exner`: nada entra na peça que não esteja no grafo (objetivo → argumento → afirmações com evidência → fontes), e o que não foi verificado sai marcado. Portões mecânicos fail-closed (cola do grafo, nenhum `{MAIÚSCULO}` de modelo sobrando, entre outros), .docx montado pelo próprio zylos e certificado do que foi provado; pendências atribuídas ao agente. 4 testes.

### 2026-12-16 — F64.7: transcrição de audiência (`zylos audiencia`)

- ✅ `zylos_juridico::audiencia`: a lógica em volta do whisper.cpp, que roda só no processador e só nesta máquina (áudio de audiência pode estar em segredo de justiça; não há caminho para transcrição na nuvem). Lê a saída completa do `whisper-cli` e marca `«?revisar»` o segmento de baixa confiança, com o mesmo corte do CÓRTEX: a transcrição é rascunho, nunca autoridade. 3 testes. 🟡 O teste com uma audiência real fica para o Victor, no fim.

### 2026-12-17 — F66.11 e F66.1: anonimizar o processo em segredo e contar prazo em dias úteis

- ✅ F66.11 — `zylos_egress::anonimizar`: quando o texto diz que o processo corre em segredo, número do processo, partes e OAB viram marcas (`[[PROCESSO_1]]`, `[[PARTE_1]]`, `[[OAB_1]]`) antes do provedor e voltam só na volta, com barreira contra vazamento; ligado ao `zylos-agente` na máscara do provedor. 4 testes no egress e 1 no agente.
- ✅ F66.1 — `zylos_juridico::calendario`: dias úteis para prazo (CPC, arts. 219, 220 e 224), com feriados nacionais fixos e móveis, recesso de 20/12 a 20/01 e feriados locais por configuração; `zylos djen --feriados`. 4 testes.

### 2026-12-17 — F66.2 e F66.3: número CNJ e acompanhamento pelo DataJud (`zylos processo`)

- ✅ F66.2 — `zylos_juridico::cnj`: número único no formato da Resolução CNJ 65/2008, dígito verificador (módulo 97), tribunal pelo segmento e código e o índice do DataJud. 2 testes.
- ✅ F66.3 — `zylos_juridico::datajud` e `zylos processo`: mesmo contrato do DJEN (erro de consulta nunca é "sem novidades"; movimentação só vira vista depois do relatório gravado); processo com sigilo é marcado e fica na máquina. 3 testes. 🟡 A consulta real ao DataJud fica para o Victor, no fim.

### 2026-12-16 — F45 (método ICM), segunda leva: 45.5, 45.6, 45.7

- 45.5 🟡 checador de links em Markdown: a lógica do `cargo xtask docs` passou para `zylos_documentos::links` e ganhou o comando `zylos-cli documentos links`; notas-esboço e `entradas` de `CONTEXT.md` também são conferidas (testes em `crates/zylos-documentos` e `xtask`).
- 45.6 🟡 checador de citação literal (`crates/zylos-agente/src/citacao_literal.rs`): trecho entre aspas atribuído a um arquivo que não aparece igual no arquivo vira a marca `CitacaoNaoLiteral` no recibo (5 testes + teste de recibos).
- 45.7 🟡 lista de termos proibidos (`zylos_documentos::proibidos`, `zylos-cli documentos proibidos`, passo no CI com `.github/proibidos.sha256`): a lista fica guardada só como hash, e o CI falha quando um termo aparece no repositório. Ainda não confere a saída das etapas de agente no gateway.
- Processo: GhostCLI escreveu cada tarefa numa conversa nova, passou pelo simplificador e foi revisada por outro modelo (MiMo e Opus, item por item); 5 achados reais corrigidos (stub com frontmatter aberto, recibo colado a uma palavra, termo longo demais para a impressão, `###` não fechava Entradas, recibo da citação mal escolhido). Testes verdes no PC e na nuvem, clippy limpo. 🟡 até o uso real.

### 2026-12-16 — F45 (método ICM), terceira leva: 45.9 a 45.14

- 45.9 🟡 `_index.md` gerado por pasta (`zylos_documentos::indice_pasta`, `zylos-cli documentos indice [--conferir]`): 2 testes.
- 45.10 🟡 impacto de mudar um documento (`zylos_grafo_codigo::impacto_docs`, `consumes`/`produces` no frontmatter, Entradas/Saídas de `CONTEXT.md`, links e `.zylos/consumidores.toml`; `zylos-cli documentos impacto`): 3 testes.
- 45.11 🟡 reorganizar pastas com segurança (`zylos_documentos::reorganizar`, `documentos reorganizar propor|aplicar --aprovado`): copia, confere quantidade e sha256, corrige links (inclusive de referência), só então apaga; plano aprovado por hash. 5 testes.
- 45.12 🟡 teste do agente frio (`zylos_documentos::agente_frio`, `documentos frio`): 2 testes.
- 45.13 🟡 um lugar por fato (`zylos_documentos::fatos`, `documentos fatos`): 2 testes.
- 45.14 🟡 questionário fixo de projeto e alerta de estrutura em excesso (`zylos_empresa::questionario`, `Loja::questionario`, `excesso()`): 2 testes. Falta ligar o questionário à criação de projeto (F31).
- Processo: rascunhos do MiMo pela GhostCLI (45.9, 45.11, 45.13, 45.14) com boa parte reescrita; simplificador e revisão independente pelo MiMo (o Opus estourou o tempo nas 5 tentativas); 7 achados reais corrigidos. Testes e clippy verdes no PC e na nuvem.
- Revisão por modelos diferentes de quem rascunhou: GLM-5.3 (45.9-45.12, 45.14) e DeepSeek-V4.1 (45.13), item por item; mais 5 achados reais corrigidos (pontuação nos fatos, desfazer do reorganizar em troca só de maiúsculas, `questionario.json` quebrado virava vazio, pasta vazia repetida no excesso, alvo inexistente no impacto).

### 2026-12-17 — F43.16 e F43.17 (PR #416)

- 43.16 🟡: `experimento::laco::decidir` pesa as linhas somadas (`custo_por_linha_pct`, padrão 0,05%). Mesma nota com menos código fica ("simplificada"); ganho pequeno com muitas linhas sai ("não compensa"). Testes `decidir_pesa_linhas` e `linhas_a_mais_conta_por_bloco`.
- 43.17 🟡: ideia repetida é recusada sem medir; `empacou` (N tentativas sem ganho ou 2 repetidas) pede direção nova ao `Estrategista` (bot do propositor + pauta do pesquisador 33.6) até `max_trocas`; `paciencia` opcional. Teste `ideia_repetida_troca_estrategia_antes_da_paciencia` (troca depois da tentativa 3, antes da paciência 5).
- Pendente: rodada real no PC com o alvo do 22.9.

### 2026-12-16 — GhostCLI: chave em `x-api-key` no provedor de fábrica (PR #404)

Na rodada A/B da F52 no PC (2026-12-16), as 14 execuções com o provedor `ghostcli` de fábrica falharam na hora: a GhostCLI passou a responder 401 para `Authorization: Bearer` e 200 para a mesma chave em `x-api-key` (conferido com pedidos diretos nas duas rotas). Todo bot com `provedor = "ghostcli"` estava quebrado.

- Ficha de provedor ganha `chave_em_x_api_key` (opcional, padrão falso; vale também em `provedores.toml` de quem usa). A ficha `ghostcli` de fábrica liga a opção; as outras fichas OpenAI continuam com Bearer.
- `por_chave` recebe a ficha inteira (listagem, pergunta e conversa usam o mesmo caminho).
- Teste `ghostcli_manda_a_chave_em_x_api_key` (cabeçalho sensível, sem `Authorization`). `cargo test -p zylos-pensar` verde; clippy limpo.
- Aceite: um bot `provedor = "ghostcli"` volta a responder no PC (rodada real pendente).

### 2026-12-19 — Lote 45: F63 (#379 #389 #397 #402 #412), F64 (#390 #393 #395 #396 #399 #400 #401 #403), F66.1-66.3/66.11 (#408 #409), F45 (#391 #405), F43.16/43.17 (#416), GhostCLI x-api-key (#404)

- Revisão separada dos que estavam sem ela (#395 com a cadeia F64, #405, #408, #409, #412, #416): Opus 5.5 e Fable 5.2 pela GhostCLI, conferida no código. Nenhum achado grave se confirmou; quatro melhorias ficaram anotadas para as conversas donas (pasta temporária do áudio em `zylos audiencia`, `.vistas.json` corrompido em `zylos processo`, argumentos livres no comando do juiz imutável, `bun` no Windows).
- Junção: a trava 63.10 (#397) passou a conferir o texto que sai de fato, depois da máscara e do anonimizador da 66.11 (#408); antes recusava até o processo em segredo já anonimizado. `pensar` junta a anotação de cota (63.2, #412) com a leitura do corpo com teto; `doutor` mostra restos, versão e a prova de vida; a economia no cockpit traz visitante e tempo dos ganchos; ficha de provedor com `pedidos_por_minuto`/`tokens_por_minuto` e `chave_em_x_api_key`.
### 2026-12-16 — F66: jurídico mais seguro, ideias de 13 repositórios jurídicos e do tópico processos-judiciais (PR #406)

- ✅ Análise de código de 13 links (redator-adversarial, proprio-punho, mcp-juridico-brasil, pje-ia, tj-mapa-cli, jurimetria-ia, jusbrasil-mcp, jus-mcp, jusmanizer, juridico-open, emissor-nfse-nacional, ctresb/leis, perfil RatioJuris) e dos 4 repositórios do tópico `processos-judiciais` (AuditorProcessual, maat-monitor, data-venia, buscaprocessos-api): um pacote de código por repositório, cada um lido numa conversa nova da GhostCLI (GLM-5.3, MiMo-V2.6-Pro, DeepSeek-V4.1), comparado com a F64. Lacunas conferidas no código da F64 (97b19a54). Revisão por outro modelo: GLM-5.3 (riscos) e MiMo (prioridade e esforço); Opus e Fable deram tempo esgotado.
- ✅ 2026-12-16 13:51Z: Victor aprovou os 15 itens e a nota fiscal (66.16). F66 no fim do PLANO-100 e no TRACKRECORD (total 776, 257 ⬜). Só documentação.
- ❌ Nenhum item implementado ainda. A ordem começa por 66.11 e 66.1, depois que a F64 entrar no `master`.
### 2026-12-17 — F69: raspagem mais forte (PR #422)

- ✅ Código do Firecrawl (AGPL-3.0, só ideias), firecrawl-mcp-server, Browser Use (MIT), Scrapling (BSD-3) e agent-browser da Vercel (Apache-2.0) lidos pela GhostCLI (GPTAstra, conversa nova cada); fatos-chave conferidos no código; revisão pelo Opus 5.5.
- ✅ Conferido no zylos: `web.rastrear` já renderiza JavaScript pelo `renderizador`; `web.ler` só HTTP e recusa PDF; nenhum crate lê PDF; nenhum anti-bloqueio.
- ✅ 2026-12-17: Victor aprovou os 4 itens (~32 dias). F69 no fim do PLANO-100 e no TRACKRECORD (total 793, 223 ⬜). Só documentação.
- ❌ Nenhum item implementado ainda (69.1 e 69.2 primeiro).

### 2026-12-16 — F63: lições do CÓRTEX entram no plano (só documentação)

- ✅ Fase F63 adicionada ao `docs/PLANO-100.md`: 24 itens, ~45 dias, aprovada pelo Victor em 2026-12-16.
- ✅ Origem: leitura de 13 pacotes de código do CÓRTEX (cerca de 400 arquivos) contra os 67 crates do zylos, com um segundo modelo tentando derrubar as propostas. Das objeções, cinco procediam e foram corrigidas antes de entrar no plano; uma não se sustentou.
- ✅ Conferido no `master` antes de propor e deixado de fora por já existir: proteção contra endereço interno de rede (`zylos-ferramentas::http`), desembrulho de comando aninhado (`zylos-risco-comando`), juiz por hash do defensor (`zylos-redteam`), cabeça assinada contra truncamento (`zylos-evidence-ledger::cabeca`) e teto diário e por laço do orçamento (`zylos-evolucao::orcamento`).
- 🟡 Nenhum código nesta entrada. A parte jurídica do CÓRTEX fica para uma fase própria.

### 2026-12-16 — F65: robusto no PC, entrega sem duplicar, navegador e juízes medidos (rodada de 35 links)

- ✅ Análise de código de 30 repositórios (pacote de ~300 KB cada, uma conversa nova da GhostCLI por repositório: GLM-5.3 e MiMo-V2.6-Pro) e de 4 artigos e 1 página. Revisão da proposta por outro modelo (MiMo-V2.6-Pro) e critérios de aceite auditados (GLM-5.3). Achados conferidos no master 43ea450; 7 ideias que o zylos já tem ficaram de fora.
- ✅ Defeito achado no caminho: o `offset` do Telegram vive só na memória (`apps/zylos-gateway/src/canais_api.rs`); queda no meio de um lote faz o bot responder de novo. Vira a 65.7.
- ✅ 2026-12-16 13:50Z: Victor aprovou os 21 itens. F65 no fim do PLANO-100 e no TRACKRECORD (total 781, 262 ⬜, sobre o master 43ea450; F61-F64 entram por outros PRs). Só documentação.
- ❌ Nenhum item implementado ainda (ordem: 65.1, 65.2, 65.7, 65.4, 65.5, 65.6, 65.3, 65.8).

### 2026-12-16 — F67: controle do computador seguro e rápido (ideias do DeskDive)

- ✅ Análise de código do lymvista/DeskDive (d9821f9, MIT ou Apache-2.0): 4 pacotes de ~300 KB lidos em conversas novas da GhostCLI (GLM-5.3 ×2, MiMo-V2.6-Pro ×1) contra um resumo do controle do computador do zylos; relatório revisado por outro modelo (GLM-5.3). Faltas conferidas no master 7e6a27f.
- ✅ Achado no caminho: o rastro do controle do computador guarda os argumentos inteiros, inclusive o texto digitado (`apps/zylos-desktop/src-tauri/src/computador/mod.rs`). Vira a 67.7.
- ✅ 2026-12-16 18:30Z: Victor aprovou os 12 itens. F67 no fim do PLANO-100 e no TRACKRECORD (total 788, 266 ⬜, sobre o master 7e6a27f; F61-F66 entram por outros PRs). Só documentação.
- ❌ Nenhum item implementado ainda (ordem: 67.2, 67.3, 67.1, 67.7, 67.5, 67.4, 67.6).

### 2026-12-16 — F47 (item 47.3): divisor de lote sem conflito

- 🟡 47.3: `crates/zylos-grafo-codigo/src/lote.rs` prevê os arquivos de cada tarefa (declarados, citados no texto, arquivo novo + o `lib.rs` que o registra, símbolos entre crases com o raio de impacto da 38.6) e monta ondas que não se cruzam; padrão por pacote, `--por-arquivo` opcional. `zylos lote dividir tarefas.toml`. Testes: `cargo test -p zylos-grafo-codigo --lib lote`, `cargo test -p zylos-cli --bin zylos-cli lote`.
- Medição em 10 PRs antigos (#264-#295, título + descrição como tarefa, arquivos reais do PR): por arquivo, 4 pares em paralelo mexeram no mesmo arquivo; por pacote, 0 de 3. A previsão acerta 22 de 73 arquivos reais, então paraleliza pouco. Falta ligar ao coordenador de projetos.
- Método: rascunho GLM-5.3, revisão DeepSeek-V4.1 pela GhostCLI (sem defeitos).

### 2026-12-16 — F47 (item 47.9): artefato instalável como app

- 🟡 47.9: `apps/zylos-desktop/src-tauri/src/apps_artefato.rs` guarda os apps em `apps-artefato.json`, abre cada um numa janela `app-<id>` (e na partida, se marcado) e atende pedidos de notificação com permissão por app (pergunta na primeira vez). A capability `apps` só libera 4 comandos às janelas `app-*`. No cockpit, `components/app_artefato.rs` mostra a página num `iframe` sandbox com a política do gateway e só aceita `postMessage` do próprio iframe; botão "Instalar como app" no painel de projetos. Testes: `cargo test -p zylos-desktop-app --lib apps_artefato`, `cargo test -p zylos-cockpit --lib app_artefato`.
- Método: código escrito pelo Claude, revisão GLM-5.3 (desktop) e MiMo-V2.6-Pro (cockpit) pela GhostCLI; 3 achados reais corrigidos. Falta o aceite no Windows.

### 2026-12-16 — F47 (item 47.11, parte 1): planilha própria sem a tela

- 🟡 47.11: `crates/zylos-planilha` usa o IronCalc 0.9 (MIT/Apache-2.0) como motor: abas, fórmulas entre abas, erros do Excel, formatos (moeda R$, %, data), `.xlsx` e CSV de ida e volta. A `Loja` guarda `planilhas/<nome>.xlsx` e uma versão antes de cada gravação (até 50), e desfazer tira uma chamada inteira. Ferramentas `planilha.criar/ler/escrever/formatar/exportar/desfazer` em `crates/zylos-ferramentas/src/planilha.rs`, com leitura de até 2000 células. Testes: `cargo test -p zylos-planilha`, `cargo test -p zylos-ferramentas --lib planilha`.
- Falta a parte 2: tela no cockpit (grade virtual, barra de fórmula, colar do Excel, filtro, congelar), gráficos e `planilha.grafico`, e o aceite com um `.xlsx` real feito no Excel.
- Método: código escrito pelo Claude, revisão GLM-5.3 (crate) e MiMo-V2.6-Pro (ferramentas) pela GhostCLI; 10 achados corrigidos, 2 recusados com motivo no PR.

### 2026-12-16 — F47 (item 47.11, parte 2): tela da planilha e gráficos

- 🟡 47.11: gráficos SVG (barras, linhas, pizza, dispersão) em `crates/zylos-planilha/src/grafico.rs` e a ferramenta `planilha.grafico`; rotas da planilha do projeto em `apps/zylos-gateway/src/planilhas_api.rs` (janela de até 200×52 células, gravar, formatar, desfazer, baixar `.xlsx`, gráfico); seção "Planilhas" no projeto do cockpit em `apps/zylos-cockpit/src/components/planilha_grade.rs`, com rolagem virtual, barra de fórmula, colar do Excel e gráfico. Testes: `cargo test -p zylos-planilha`, `cargo test -p zylos-gateway --test projetos_api planilha`, `cargo test -p zylos-cockpit --lib planilha_grade`.
- Falta: aceite no cockpit real com um `.xlsx` feito no Excel e 100 mil linhas; filtro e congelar painéis.
- Método: código escrito pelo Claude, revisão GLM-5.3 (gateway e tela) e MiMo-V2.6-Pro (gráficos) pela GhostCLI; 4 achados corrigidos, 4 recusados com motivo no PR.

### 2026-12-16 — F47 (itens 47.7 e 47.2): painéis no cockpit

- 🟡 47.7: painel "Meu mês" no topo de Análises (`apps/zylos-cockpit/src/components/meu_mes.rs`), lendo `GET /api/v1/resumo?meses=N` (1, 3, 6, 12). Teste: `cargo test -p zylos-cockpit --lib meu_mes`.
- 🟡 47.2: painel "O que automatizar" (4 notas + minutos por tarefa) e `GET`/`POST /api/v1/automatizar/mapa` em `apps/zylos-gateway/src/meu_mes.rs` (só calcula, nada gravado). Teste: `cargo test -p zylos-gateway --test projetos_api meu_mes`.
- Falta: aceite com 1 mês real e tarefas reais do Victor; minutos tirados do rastro (44.7).
- Método: código escrito pelo Claude, revisão GLM-5.3 pela GhostCLI; 2 achados corrigidos, 3 recusados com motivo no PR.

### 2026-12-16 — F47 (item 47.4): carta de despedida oferecida na troca do modelo

- 🟡 47.4: `PUT /api/v1/provedores/padrao` lê o padrão antes e depois e devolve `despedida` quando muda (`apps/zylos-gateway/src/bots_api.rs`); Preferências → Modelo padrão pergunta e roda o `/despedida` com o modelo antigo (`apps/zylos-cockpit/src/components/configuracao.rs`). Testes: `cargo test -p zylos-gateway --test bots_api modelo_padrao_global`, `cargo test -p zylos-cockpit --lib configuracao`.
- Falta: aceite com troca real no PC e 1 skill aprovada.
- Método: código escrito pelo Claude, revisão MiMo-V2.6-Pro pela GhostCLI; 1 achado corrigido, 4 recusados com motivo no PR.

### 2026-12-16 — F47 (itens 47.1 e 47.3): coordenador entrevista e divide o lote

- 🟡 47.1: o pedido do coordenador (`crates/zylos-empresa/src/projeto.rs`, `bloco_entrevista`) traz as 8 perguntas de `zylos_skills::entrevista::PERGUNTAS`, uma por mensagem; com as respostas, uma conversa chama `skills.da_entrevista` (rascunho). Teste: `cargo test -p zylos-empresa --lib coordenador`.
- 🟡 47.3: ferramenta `projeto.dividir_lote` do coordenador (`apps/zylos-gateway/src/coordenador.rs`) monta as ondas sem conflito com o mapa de código do repositório do projeto. Teste: `cargo test -p zylos-gateway --lib dividir_lote`.
- Falta: aceite com entrevista e lote reais, modelo real.
- Método: código escrito pelo Claude, revisão GLM-5.3 pela GhostCLI; 1 achado corrigido, 4 recusados com motivo no PR.

### 2026-12-17 — F47.8 Postgres e F47.11 congelar/filtrar (PR #398)

- 47.8: `dados.perguntar` lê Postgres só para consulta. O endereço fica numa variável de ambiente `ZYLOS_DADOS_PG_<NOME>`; sessão e transação só leitura, tempo limite, sempre desfaz e fecha; senha mascarada nos erros; comentários, `$$` e funções que saem da transação são recusados.
- 47.11: congelar painéis (até 10 linhas e 10 colunas, gravado no `.xlsx`) e filtro "contém" por coluna, no motor, no gateway e na tela.
- Revisão: GLM-5.3 (GhostCLI). Achados reais corrigidos; os recusados estão no corpo do PR.
- Falta (aceite): Postgres real com usuário só leitura e a tela com um `.xlsx` real do Excel.

### 2026-12-19 — Lote 46: F47 (#345 #347 #351 #378 #382 #384 #385 #398) e planos F63 (#374), F65 (#407), F66 (#406), F67 (#413), F68 (#421), F69 (#422)

- ✅ Cadeia F47 juntada pela cabeça do #398 (contém os 7 anteriores). Planos: seções F63, F65 a F69 no PLANO-100 em ordem; F65, F66, F67 no resumo e nas tabelas (F68 e F69 já vinham com linhas).
- ✅ F66: 66.1, 66.2, 66.3 e 66.11 passam a 🟡 com o código do lote 45 (#408, #409).
- Junção: cockpit abre a sala (F49.4) antes do app de artefato (F47.9); `precisa_gateway` com `instrucoes` (F60) e `lote` (F47.3); testes do coordenador (triagem e `dividir_lote`) lado a lado; `zylos-grafo-codigo` duplicado no Cargo.toml da CLI removido.

### 2026-12-15 — F45 (método ICM), primeira leva: 45.1, 45.2, 45.3, 45.4, 45.8

- 45.1 🟡 contrato de etapa `CONTEXT.md` (`crates/zylos-agente/src/contrato.rs`): parser e montador com testes (13 testes de unidade). Falta a execução com modelo real.
- 45.2 🟡 "não carregue" aplicado pelo zylos (`Limites.nao_carregar` + `GovernancaComGanchos`): `crates/zylos-agente/tests/nao_carregar.rs` mostra que o arquivo excluído não roda nem entra nas mensagens, mesmo pedido pelo modelo.
- 45.3 🟡 bloco portão (`crates/zylos-fluxos/src/portao.rs`, `Fluxo.pasta`, subsistema `portao` no gateway): teste de integração com `fail: motivo` parando o fluxo.
- 45.4 🟡 bloco agente com `contrato`: a resposta vira o arquivo de saída da etapa. Rodando de novo, a saída é regravada só se ainda é a que o zylos gravou (sha256 em `.zylos/saidas.sha256` na pasta do fluxo); editada à mão, fica e o nó avisa (`saida_mantida`); se o agente gravou o arquivo durante a execução, vale o dele. O portão recusa um `check.md` mais velho que o começo da etapa anterior. A etapa seguinte lê a versão editada (testes de integração).
- 45.8 🟡 teto por etapa (`teto_tokens`, `ao_estourar = avisar|bloquear`).
- Processo: GhostCLI escreveu cada tarefa numa conversa nova, passou pelo simplificador e foi revisada por outro modelo. 🟡 até o teste com modelo real.

### 2026-12-16 — teste com modelo real (MiMo-V2.6-Pro pela GhostCLI, Windows)

Projeto ICM de 2 etapas numa pasta temporária, fluxo entrada → etapa 01 → etapa 02 → portão → saída, gateway local.

- (b) 🔴→🟢 Na 1ª rodada a frase-segredo da isca vazou: no Windows a pasta da execução vem canônica (`\\?\C:\...`) e o caminho relativo pedido pelo modelo não casava com o padrão do "não carregue". Corrigido em c4297b03 (teste que falha sem a correção). Na 2ª rodada a leitura foi bloqueada e a frase não aparece em nenhuma mensagem da execução.
- (a) 🟢 o rascunho editado à mão chegou à etapa 02, que citou o texto editado.
- (c) 🟢 `fail: rascunho não contém ALTITUDE em maiúsculas` no check.md parou o fluxo no portão com o motivo.
- Achado: rodando a etapa 02 de novo, o check.md antigo (`pass`) não era trocado e o portão passava com o veredito velho; corrigido com a regra do sha256 e o portão que recusa checagem velha (acima).
- 45.2 também tira do resultado de busca ou listagem as linhas de arquivos em "não carregue", inclusive o grupo inteiro na busca agrupada por arquivo (`rg --heading`). Ideia trazida do PR #424; revisada por outro modelo, 1 achado real corrigido.

### 2026-12-20 — F63 lote 6: 63.7 nos contêineres, 63.10 em todo envio, 63.12/63.13 no analytics (PR #454)

- 🟡 **63.7** Canário de contenção também nos executores Docker e Podman (`executor_conteiner::provar_no_conteiner`, `canario::Alvos::preparar_conteiner`): tenta os alvos traduzidos para `/work` e os absolutos do host; o disco do host decide. Pedido com rede é recusado antes; canário morto é `Falha`. Testes com executor falso (sem Docker): marca do fim, saída vazia, escrita na pasta irmã. Pendente: rodada real com Docker/Podman no PC; microVM.
- 🟡 **63.10** `recibo::antes_de_enviar` recusa número de processo CNJ para provedor de IA remoto (`Bloqueio::ProcessoParaRemoto`), em todos os caminhos que gravam recibo de `ProvedorIa`; local (127.x, localhost) passa. 4 testes novos (egress 103 ok).
- 🟡 **63.12/63.13** `GET /api/v1/analytics/regras` (admin): eventos com `licao.causa` (+ `licao.origem/porque/arquivo/artefato`) viram ocorrências; `regra.servida` conta as vezes servidas; devolve regras candidatas, descartes e `efeito`. Raiz do repositório por `ZYLOS_RAIZ_REPO` (padrão: pasta atual). Pendente: quem serve as regras ainda não manda o evento `regra.servida`.
- Revisão por outro modelo do lote 5 (Opus via GhostCLI): juiz imutável com `--no-renames` (um `git mv` do teste passava; teste novo morde sem a correção), `Makefile`/`*.mk` decidem `make`, estouro mata o grupo de processos, git sem pager; cópia agendada não trava com relógio que voltou, não sobrescreve zip do mesmo segundo e avisa `ZYLOS_BACKUP_A_CADA_HORAS` inválida; `cota.json` com temporário único.
- Revisão do lote 6 (Opus via GhostCLI): 10 achados reais corrigidos; falsos descartados (variante nova de `Bloqueio` não quebra nenhum `match` fora do crate).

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

### 2026-12-19 — F73 (plano): ponte para programas sem API, a partir do bridge-anything e do REA

- ✅ Estudo do duozokker/bridge-anything (@170c2c3, skill de 6 arquivos) e do código do morluto/rea (@e8fd4ef, ~11 mil arquivos de TypeScript): skill e documentação resumidas (Sonnet), esboço dos 3.847 arquivos de código em 2 mapas, 23 arquivos centrais lidos por inteiro (Opus), tudo pela GhostCLI.
- ✅ Faltas conferidas no código (master 26a3da8): livro de evidências sem grau de certeza nem desconhecidos, 34.6 só para sites, sem varredor de instalação, leitor de bancos locais, diff de uma ação ou ponte gerada.
- ✅ Auditoria por outro modelo (GPTAstra): aprovar com 8 ajustes (fundir com 47.8, 56.8, 14.4; reestimar Access; portões de versão e permissão de escrita; erros tipados; privacidade antes de tudo), aplicados.
- Aprovada pelo Victor em 2026-12-19 (14 itens). Plano em `docs/PLANO-100.md` (F73) e linhas ⬜ no TRACKRECORD.

### 2026-12-20 — F74 (plano): pedaços melhores para a busca, ideias do chonkie

- Estudo do código do feyninc/chonkie (@664454b, MIT) e do crate Rust `chunk` (MIT/Apache) contra o `zylos-rag` do master; rascunho no Sonnet 5.5, revisão no Opus 5.5 (4 correções e o item 74.12).
- F74 aprovada pelo Victor em 2026-12-20 com os 12 itens (~31 dias); todos ⬜. Plano em `docs/PLANO-100.md`, análise em `docs/reverse-engineering/chonkie-2026-12-19.md`.

### 2026-12-20 — Lote 47: F45 primeira leva (#304), F63 lote 6 (#454), aceitação no PC rodada 4 (#455), planos F73 (#450), F74 (#452) e F75 (#453)

- ✅ 18 itens aprovados na rodada 4 de aceitação no PC passam a ✅ (os do master e os dos PRs que já entraram). Os de #361, #364, #369 e #371 esperam esses PRs entrarem.
- 🟡 45.1, 45.2, 45.3, 45.4 e 45.8 com o código do #304.
- Junção do #304 com o master: `TipoNo` ficou com 11 tipos (portão da F45 e chamar/encaixe da F60.11); `Fluxo` com `pasta` (F45) e `base`/`encaixes` (F60.11); o contexto dos ganchos com `teste_falhou` (F51.1) e `nao_carregar` (F45.2); as funções do portão no `orchestrate_api.rs` antes do `rodar_no`.

### 2026-12-16 — F61.12: teste de acessibilidade do cockpit

- ✅ 61.12. Botões sem nome já eram pegos pelo axe (F23.6, `button-name`/`link-name`); o teste de navegador agora roda também as regras WCAG 2.2 AA (`wcag22aa`: alvo de toque menor que 24×24 px). Achado e corrigido: as linhas da cascata do rastro (`.rastro-linha`) tinham menos de 24 px de altura. Cada captura de aba ganha três versões simuladas (protanopia, deuteranopia, tritanopia; matrizes de Machado 2009 em RGB linear, meia escala) em `target/navegador/daltonismo/` (`ZYLOS_NAV_DALTONISMO=0` desliga). Teste novo `cores_de_estado_se_distinguem_com_daltonismo` lê `styles/design-tokens.css` e exige distância OKLab ≥ 0,06 entre `--ok` e `--err` nas três simulações, nos dois temas. Achado e corrigido: no tema escuro, verde e vermelho tinham quase a mesma claridade e para deuteranopia ficavam a 0,032; agora `--ok` 80% e `--err` 68% (0,112; contraste sobre a superfície continua acima de 4,5). Código: `apps/zylos-cockpit/navegador/src/daltonismo.rs`, `main.rs`, `styles/design-tokens.css`, `styles/base.css`.
- Revisão: DeepSeek-V4.1 e GLM-5.3 via GhostCLI conferiram matrizes, OKLab, gama e o parser; o único achado (tema claro com as cores antigas) era falso: o claro usa 48%/50% e fica a 0,065.
- Evidência: navegador rodado na nuvem (Chrome 158 + chromedriver 158, axe-core 4.10.2 conferido por sha256, cockpit montado com Trunk e wasm-opt 123): 49 de 49 abas sem erro, 138 simulações gravadas; antes da correção da cascata, 48 de 49 (`target-size` na jornada do rastro). Mordida: com as cores escuras antigas o teste de cores falha ("deuteranopia: --ok e --err ficam a 0.032"). 4 testes unitários em `daltonismo.rs`.

### 2026-12-16 — F61.15: acordar o PC pela rede (Wake-on-LAN)

- ✅ 61.15 (código). `zylos_ferramentas::acordar`: MAC em três formatos, pacote mágico (6 × 0xFF + MAC × 16), lista `ZYLOS_ACORDAR` (`nome=MAC[@broadcast[:porta]]`, nomes únicos, porta 1-65535) e envio UDP com broadcast, 3 vezes. Pelo zylos que fica ligado em casa: `/acordar <nome>` no Telegram ou webhook (só quem administra a instalação; `/acordar` lista os nomes), `GET /api/v1/acordar` (nomes) e `POST /api/v1/acordar` (admin), sempre só nomes da lista; no terminal, `zylos acordar <nome|MAC> [--broadcast] [--porta]`. Passo a passo da BIOS e do Windows em `docs/canais.md`. Código: `crates/zylos-ferramentas/src/acordar.rs`, `apps/zylos-gateway/src/acordar_api.rs`, `canais_api.rs`, `apps/zylos-cli/src/main.rs`. Testes: 4 unitários + doctest (formatos de MAC, pacote, lista e erros, pacote chegando por UDP) e `acordar_o_pc_pelo_canal_e_pela_api` (sem vínculo não manda, nome desconhecido não manda, pacote de 102 bytes chega, API e lista); golden da ajuda da CLI regravado.
- Revisão: GLM-5.3 e DeepSeek-V4.1 via GhostCLI; corrigidos: `--porta 0` agora é recusado na CLI e uma lista `ZYLOS_ACORDAR` com erro não impede o MAC direto. Rejeitados: "o gateway manda só uma vez" (manda três, pela mesma função) e a variável de ambiente no teste (só esse teste a usa, mesmo padrão dos outros testes de canal).
- 🟡 Falta: acordar de verdade o PC do Victor (BIOS/Windows e um aparelho sempre ligado em casa com o zylos e `ZYLOS_ACORDAR`).

### 2026-12-16 — F61.10: robô explorador de app sem o modelo

- ✅ 61.10 (código). `mobile.explorar` (`crates/zylos-ferramentas/src/mobile/explorar.rs` + ferramenta em `mobile.rs`): percorre o app tocando em cada botão ainda não tocado e voltando, reconhece a tela pela estrutura (classe, id e rótulos dos clicáveis, sem textos soltos que mudam), não toca no que parece perigoso (lista sem acento + `evitar`) nem em campos de texto, para nos limites de ações e telas, termina sozinho ao voltar à tela de partida com tudo visto. Onde trava, o modelo entra uma vez por tela (`Ajudante`); na ferramenta, quem decide é o próprio agente, que recebe a tela travada no resultado. Devolve o mapa (telas, tocados, evitados, passagens, ações, fim). Seção "Explorar um app sem o modelo" em `docs/mobile.md`; `docs/ferramentas.md` regerado. Cada elemento da tela agora traz o `pacote` (app dono), usado para não explorar outros apps. Testes: 8 unitários com um app de mentira (percorre tudo sem tocar no perigoso, limite de ações, para e mostra a tela onde travou, chama o modelo só onde travou, palavras sem acento, assinatura ignora texto que muda e botão com id que troca de texto, não explora fora do app, toca os dois botões de mesmo nome).
- Revisão: DeepSeek-V4.1 e GLM-5.3 via GhostCLI; corrigidos: o "voltar" na tela de partida saía do app e o robô seguia explorando a tela inicial do Android (agora para; toques que abrem outro app voltam uma vez), dois botões de mesmo nome contavam como um, um botão com id que troca de texto criava tela nova, palavras perigosas flexionadas ("Excluído", "Enviado") escapavam e a lista de evitados repetia nomes. Deixado: a passagem para uma tela além do limite de telas não fica no mapa (o mapa já termina com `LimiteDeTelas`).
- 🟡 Falta: rodar num celular de verdade (PC do Victor) e medir quantas chamadas ao modelo economiza num app real.

### 2026-12-16 — F52: juiz de "preso" (52.5) e painel no cockpit (52.6), PR #361

Depende do #331 (que depende do #328). Rascunhos GLM-5.3 (GhostCLI), revisão MiMo (6 pontos: 2 reais corrigidos, 4 conferidos no código e descartados).

- 52.5 🟡 `f52_juiz.rs` + `julgar_se_preso` no laço. Só abre depois do portão grátis (espiral de mesmo erro, ou passos além do p90 do envelope do bot com chamadas repetidas) e com espera crescente entre julgamentos (3, 6, 12… chamadas de ferramenta, até 48). Padrão `ZYLOS_F52_JUIZ` = sombra: só grava `[sombra 52.5] faria: chamar o juiz…`, sem chamar modelo. Ligado (`=1`): pergunta ao modelo do conselheiro (ou ao da execução) com um resumo sem conteúdo de arquivo (nome da ferramenta, programa e 1º argumento do comando, erro normalizado, contagens); certeza ≥ 0,7 → um recado `[zylos] Você parece estar repetindo…` ao modelo; seguindo preso → aviso à pessoa (evento de progresso `f52.juiz`). Nunca para a execução; tokens e custo do juiz entram em `gasto`. `=0` desliga.
- 52.6 🟡 cockpit: painel `f52_painel.rs` na aba Tokens (módulo extras, o principal não cresce): economia líquida em 7 dias (avisa quando ainda não compensa ligar), tabela por bot, fatos de cada bot com "evitou X de Y" e botão Esquecer (`DELETE /api/v1/fatos/:bot/:id`, recarrega fatos e economia).
- Revisão: o juiz recebia a 1ª linha inteira do comando (podia levar cabeçalho/token) → agora só programa + 1º argumento, sem `X=valor`; o painel não recarregava a economia depois do Esquecer → corrigido. Descartados: closures do painel (sinais são `Copy`, compila em wasm), agendar antes do veredito (de propósito: modelo falhando não é chamado em seguida), unidades do envelope (p90 e portão usam os mesmos passos).
- Achado no teste: o terminal falso marcado como só leitura e erros "command not found" acionam travas antigas (F56.16 ids inventados, busca sem fato novo) antes do juiz; o teste usa `EscritaLocal` como o terminal real e um teste que falha de verdade.
- Testes: `cargo test -p zylos-agente` (lib 575, `tests/f52_fatos.rs` 2: `juiz_manda_um_recado_e_depois_avisa_a_pessoa` confere 1 recado, depois aviso, execução concluída e custo do juiz somado), `cargo test -p zylos-cockpit --lib f52_painel` (2); clippy `-D warnings` limpo (agente e cockpit, também wasm32).
- Falta: 52.3 (poda de ferramentas), 52.8 (A/B real no PC antes de ligar qualquer item por padrão).

- **57.16** (2026-12-16, aprovado pelo Victor: "Sim, com rodada completa semanal"): o `noturno.yml` passa a rodar, na agenda de segunda a sábado, só os exemplos afetados desde a última noite que passou (`cargo xtask casos --desde <sha>`); domingo, rodada à mão ou qualquer dúvida (sem noite verde, base fora do histórico, xtask falhou) rodam todos. O `resumo.txt` diz o motivo; sem exemplo afetado o portão não roda. Revisão MiMo-V2.6-Pro (Opus fechou a conexão): 5 achados conferidos no código, nenhum real. 🟡 até a primeira semana de noites no PC.

### 2026-12-16 — F51.6: PR auditável e fila de revisão medida (PR #363)

- 51.6 🟡 PR aberto pelo zylos (trilha D e lições da semana) leva o bloco `zylos:auditavel` com plano, hash da evidência (SHA-256 dos arquivos escritos) e risco (alto para superfície ou teste, baixo só texto, médio o resto). Evidência: testes `corpo_gerado_tem_os_tres_campos_e_volta_igual`, `risco_pelos_arquivos`, `hash_nao_depende_da_ordem_e_muda_com_o_conteudo`.
- Fila de revisão medida a cada rodada (`Estado.medidas`): abertura → 1º comentário, tempo na fila, rodadas; histórico podado em 300 PRs; `zylos prs metricas` mostra as medianas por risco. Evidência: `metrica_sobre_prs_de_exemplo`, `medir_guarda_risco_fila_e_saida`, `poda_deixa_os_que_sairam_por_ultimo_e_os_abertos`.
- O resumo diário só cita na parte "Precisa de você" PR de risco alto ou na fila acima do maior tempo do histórico (com 5 PRs de histórico ou mais). Evidência: `aviso_so_para_risco_alto_ou_fila_acima_do_historico`.
- Falta: painel no cockpit (hoje só CLI e resumo diário) e uma rodada real na fila do PC.

### 2026-12-16 — F52: poda de ferramentas sem uso por bot (52.3), PR #364

Depende do #361 (que depende do #331 e do #328). Rascunho GLM-5.3 (GhostCLI), revisão MiMo (4 pontos: 3 reais corrigidos, 1 descartado).

- 52.3 🟡 `f52_poda.rs`: por bot, conta para cada ferramenta os usos e as execuções seguidas em que foi oferecida sem uso (guardado no aprendizado da F52, campo novo com padrão para arquivos antigos). Sai da lista a que ficou 5 execuções sem uso e nunca foi usada; usada uma vez fica; categorias protegidas (arquivos, codigo, web, busca, terminal, plano, agente, humano, matematica, projeto, ferramentas) nunca saem; a cada 20 execuções uma vai com a lista inteira. No laço: decidida uma vez no início (estável para o cache de prefixo); padrão `ZYLOS_F52_PODA` = sombra, só grava `[sombra 52.3] faria: tirar N ferramenta(s) sem uso (…), ~T tokens por volta`; `=1` tira da lista desta execução; se o modelo chamar uma podada, voltam todas e ela conta como usada (não sai mais); `=0` desliga. Falta: a regra de "trocar só após ~1 h parada" (a lista já não muda dentro da execução) e o A/B real (52.8) antes de ligar.
- Revisão: em modo ligado as podadas contavam como "oferecidas sem uso" → agora só conta o que o modelo viu (sem as podadas e, no modo preguiçoso, só as categorias abertas); a lista não é recalculada se já decidida. Descartado: variáveis de ambiente nos testes (cada teste usa uma variável só dele e os outros só têm ferramenta protegida).
- 52.8 (parte) `examples/24_f52_ab.rs`: A/B da F52 (6 execuções de aquecimento em sombra, depois braços desligada/ligada alternados; tabela de acertos, tokens, custo, voltas e chamadas). Com o roteiro, no CI: a ligada pula o `pytest` nu (1 chamada contra 2) e tira as 8 ferramentas inúteis em toda execução. O exemplo achou um defeito da correção da revisão: a podada, fora da oferta, era esquecida e voltava na execução seguinte; agora `registrar` recebe também as do registro e a lembra. A rodada com modelo real (`ZYLOS_BOT`) no PC decide o que liga por padrão.
- 52.4 🟡 limite duro agindo no laço: passos acima de 2,5x o p90 das execuções que deram certo no bot (envelope com ≥ 5 amostras; o juiz não veta). Padrão `ZYLOS_F52_ENVELOPE` = sombra, anuncia uma vez `[sombra 52.4] faria: parar em N passos…`; `=1` para a execução com o motivo no erro (`MotivoFim::LimitePassos`); `=0` desliga. Depois de uma pausa o anúncio não se repete. Revisão MiMo: 2 pontos, ambos corrigidos (anúncio repetido após pausa; não sobrescrever erro já preenchido). Teste `limite_duro_do_envelope_para_so_quando_ligado`.
- Testes: `cargo test -p zylos-agente` (lib 583, `tests/f52_fatos.rs` 4, inclui `poda_ferramenta_sem_uso_e_devolve_se_chamada`: sombra anuncia e manda tudo, ligada não manda e o terminal fica, chamar a podada devolve todas, usada uma vez não sai mais); clippy `-D warnings` limpo.
- 52.8 (medição real, 2026-12-16, PC do Victor, GLM-5.3 via GhostCLI, limite 600 s; o Sonnet levava ~50 s por resposta e estourava o tempo). Rodada 2 (4 repetições): ligada 4/4, 2.666 tokens de entrada em média; desligada 3/4, 5.714. Rodada 3 (6 repetições, com os passos): ligada 6/6, 2.596; desligada 6/6, 4.360. Nas duas, a média da desligada sobe por uma única execução que repetiu o mesmo comando por 5-7 voltas; nas execuções normais a poda (52.3) poupa ~1.000 tokens de entrada por execução (~35%) sem perder acerto. O crescimento de chamadas visto na rodada 2 (3, 3, 9, 17) não se repetiu: era o modelo explorando a pasta com `ls`/`find`, porque o terminal falso responde vazio. Nesta tarefa a 52.1 não aprende nada (o GLM nunca chama o `pytest` nu, então não há erro para virar fato) e o juiz (52.5) nunca abriu; a 52.4 não foi ligada no braço. Nada foi ligado por padrão: ligar a 52.3 depende do Victor.
- 52.3 ligada por padrão (decisão do Victor, 2026-12-16 13:50Z, depois da medição acima): `f52_sombra::LIGADOS_POR_PADRAO = ["poda"]`; com `ZYLOS_F52_PODA` ausente a poda age; `=sombra` volta a só anunciar, `=0` desliga. Os outros itens da F52 seguem em sombra.

### 2026-12-16 — F50: duas cópias do revisor (50.7) e lentes de revisão (50.5)

Continua os PRs #333 e #337 (base deste ramo).

| Item | Status | Evidência |
|---|---|---|
| 50.7 Duas cópias do revisor | 🟡 | `Revisor::copias()` (padrão 1) e `"copias": 1\|2` em `revisao_codigo` (fora disso a configuração é recusada). `revisao::juntar_copias`: achados das cópias unidos pelo sintetizador, com a cópia nas fontes (`modelo#1`, `modelo#2`, mantidas no sintetizador seguinte); cópia que não revisou não deixa a outra aprovar; reprovação no formato antigo não se perde. O orçamento tem de cobrir todas as cópias antes da primeira chamada. Testes `uma_copia_que_reprova_bloqueia_e_aparece_como_fonte`, `duas_copias_com_o_mesmo_achado_viram_um_so_com_duas_fontes`, `copia_pulada_nao_deixa_a_outra_aprovar`, `orcamento_que_nao_cobre_as_duas_copias_nao_chama_nenhuma`, `copias_fora_de_1_a_2_e_erro`. Falta: rodar de verdade no PC. |
| 50.5 Lentes próprias | 🟡 | `crates/zylos-prs/lentes/*.md` (zoom_out, compreensao, critico, prontidao, codigo, estrutura, estilo, triz; texto próprio, ideias do EGM, Apache-2.0) e `zylos_prs::lentes`. `lente_autor`/`lente_auditor` na configuração (nome desconhecido recusa); a lente entra no prompt de sistema; estilo só dá detalhe e TRIZ nunca bloqueia (teto aplicado aos achados lidos). Testes em `lentes.rs` e `corpo_leva_a_lente_do_papel`, `lente_estilo_rebaixa_o_bloqueador_lido_para_detalhe` (servidor falso), `lente_desconhecida_na_config_e_erro`. Falta: lentes no juiz e na revisão de plano (zylos-agente) e medida com modelo real. |

Documentação: seção "Revisão de código por dois modelos (F58, F50)" em `docs/fila-de-prs.md`.

Escrita na GhostCLI em conversas novas: GLM-5.3 (50.7 e os textos das lentes; um caractere chinês no meio do texto foi trocado) e DeepSeek-V4.1-Flash (código das lentes; resposta sem quebras de linha, reescrita). Simplificador Hy4-preview: 1 bloco, recusado (clonaria o diff inteiro em toda revisão). Revisão MiMo-V2.6-Pro, 8 achados conferidos:
- Corrigidos: cópia paga perdia os achados quando a segunda estourava o orçamento (agora o orçamento é conferido para todas antes); cópia no formato antigo apagava os achados estruturados da outra; `copias` fora de 1..2 era corrigido em silêncio (agora recusa a configuração); faltava teste de ponta a ponta do teto da lente.
- Descartados: testes dependem da ordem autor → auditor (é a ordem fixa de `revisar`); `Aprova` não tem dados a perder; deduplicação de fontes em dois lugares (cada um cobre um caminho).

Testes: zylos-prs 283 + 5 + 4 + 1; clippy `-D warnings` em zylos-prs e zylos-cli limpo.

### 2026-12-16 — F56.1: conectores de site aprovados viram mod (PR #366)

- 🟡 56.1 Site vira conector, agora também como mod (F41). `zylos rotina mod <rotina>` (`apps/zylos-cli/src/rotina_mod.rs`) escreve `<casa>/mods/site-<rotina>` com uma ferramenta `site.<conector>` por conector aprovado, sem credencial e em https; rede só nos sites chamados; `conector.json` leva o registro de verificação. Mod genérico `crates/zylos-mods/exemplos/conector-site` (pronto em `prontos/conector-site.wasm`), preenchimento compartilhado em `zylos-browser/src/conector_modelo.rs`. Host novo `http-cabecalhos` (`zylos-mods/src/caixa.rs`, `conferir_cabecalhos` recusa credenciais e cabeçalhos de controle da conexão). Evidência: `rotina_mod::testes::conectores_viram_mod_que_chama_os_dois_sites_sem_navegador` (2 sites simulados, mod assinado/aprovado/carregado com o wasm real), `caixa::testes_cabecalhos::*`, `guarda.wasm` continua carregando. aceite: falta o 3º site real (pt.wikipedia) como mod no PC.
- Processo: rascunhos GLM-5.3 pela GhostCLI (GPTAstra e Opus estouravam o tempo / 502), corrigidos à mão (tipos e assinaturas erradas no rascunho). Simplificador MiMo-V2.6-Pro: 3 blocos, nenhum aplicado (2 não compilavam, 1 em código só movido). Revisão GLM-5.3: 6 apontamentos conferidos no código; aplicados 2 (cabeçalhos de controle da conexão recusados; conector com cabeçalho de segredo num `conectores.json` editado à mão fica de fora). Descartados: mods antigos quebrarem (o teste do `guarda.wasm` passa), wasm não testado (o teste usa o wasm real), colisão de nome ao cortar em 40 caracteres (raro, reempacotar a mesma rotina sobrescreve de propósito); a troca de `{{x}}` dentro de um valor já existia no `preencher` e fica anotada.
- Revisão por outro modelo (Opus 5.5 pelo `delegar`, 18/12, 3 partes): 15 apontamentos conferidos no código. Aplicados: valor de cabeçalho só com ASCII visível (sem bytes de controle), nomes de credencial em qualquer forma (`*auth*`, `*token*`, `*secret*`, `*api-key*`, `*apikey*`, `*session*`) e `set-cookie`, `cookie2`, `expect`, `forwarded`, `via`, `x-forwarded-*`, `x-real-ip` recusados, cabeçalho repetido recusado; rotina sem caractere válido vira `site-rotina` em vez de `site-`. Descartados: SSRF por `{{x}}` no host (o host confere a rede do `mod.toml` em toda chamada, e um modelo com `{{` no host nem passa no `Url::parse` do empacotamento); reempacotar por cima de um mod aprovado (a assinatura cobre a pasta inteira, o mod não carrega até ser reassinado); pânico do reqwest com valor inválido (o `header` guarda o erro, não entra em pânico; mesmo assim o valor agora é filtrado antes); escape do corpo JSON e `verificacoes` não rodarem no mod (comportamento anterior, movido sem mudança, e as verificações são da etapa `--verificar`); lista grande antes do filtro (limitada pela memória do próprio mod).

### 2026-12-16 — F50.8: desvio entre o plano e o código

| Item | Status | Evidência |
|---|---|---|
| 50.8 Relatório de desvio plano × código | 🟡 | `zylos_evolucao::desvio`: 4 tipos (função ausente, modelo incompleto, atalho, arquitetura diferente). Por regra, sem modelo: `funcoes_ausentes` (nome citado entre crases no plano, fora de cercas de código, que nenhum arquivo define; comandos e nomes de arquivo como `Cargo.toml` não contam) e `atalhos` (`todo!(`, `unimplemented!(` e comentário de simulação/stub fora de teste; `//` dentro de string não conta). Para o modelo: `pedido_modelo` (às cegas, plano e código como dado, teto de tamanho com aviso) e `ler_resposta` estrita (resposta cortada, vazia, sem JSON, `verificado: false` ou tipo desconhecido viram "não verificado", nunca "sem desvio"). `juntar` tira repetidos; `relatorio` em markdown com a linha do plano. 7 testes em `desvio.rs`. Falta: ligar ao fim do laço de revisão (zylos-prs) e rodar com modelo real no PC. |

Escrita na GhostCLI: rascunho GLM-5.3 (tinha erros de compilação e de lógica; arquivo reescrito). Simplificador Hy4-preview: 3 sugestões cosméticas, não aplicadas (uma olhava trecho já trocado). Revisão MiMo-V2.6-Pro, 8 achados conferidos:
- Corrigidos: `Cargo.toml` virava nome de código; `//` dentro de string virava comentário; testes com `#[test]` sem `#[cfg(test)]` eram varridos; a linha do plano casava com nome mais longo (`registrar_outro` para `registrar`); o pedido passava do teto por causa do aviso; o relatório não mostrava a linha do plano.
- Descartados: definição quebrada em duas linhas e cercas de 4 crases (raros; ficam como limite conhecido).

Testes: zylos-evolucao `desvio` 7/7; clippy `-D warnings` em zylos-evolucao limpo.

### 2026-12-16 — F50.6: revisão de plano grande em estágios

| Item | Status | Evidência |
|---|---|---|
| 50.6 Revisão do plano em estágios | 🟡 | `zylos_agente::estagios_plano`, sobre o `PlanoAutocontido` de `afiar.rs`: 4 estágios (escopo, decisões, passos, pronto), cada um com o seu recorte do plano (o de passos não leva os critérios de pronto; o de escopo não leva as instruções). `ConfigEstagios` desligada por padrão; ligada, roda na ordem e para no primeiro bloqueador ou estágio não lido; ligada com lista vazia roda todos. Leitura estrita: resposta cortada, vazia, sem JSON, `verificado` falso/ausente, gravidade desconhecida, achado sem texto/evidência ou com evidência que não está no recorte → "não lido". `aprovado` só com todos os estágios lidos e sem achado maior/bloqueador. 7 testes, incluindo instrução plantada no plano que não muda o resultado. Falta: chamar `rodar` no fluxo de afiação e medir com modelo real no PC. |

Escrita na GhostCLI: rascunho GLM-5.3 (dois erros: `Estagio` sem serde e `achados` opcional contra a especificação; corrigidos). Revisão MiMo-V2.6-Pro, 8 achados conferidos:
- Corrigidos: achado sem evidência era descartado em silêncio (um bloqueador podia sumir); evidência não era conferida contra o recorte; ligado com lista vazia aprovava sem revisar; achado sem texto era aceito.
- Descartados: espaçamento duplo no markdown e `(nenhum)` repetido (cosméticos); nomes com acento na configuração (a configuração usa os nomes sem acento, como o serde); resultados duplicados em `aprovado` (`rodar` é a única fonte).

Testes: zylos-agente `estagios_plano` 7/7; clippy `-D warnings` em zylos-agente limpo.

### 2026-12-16 — F50.11: roteador de fluxos

| Item | Status | Evidência |
|---|---|---|
| 50.11 Roteador de fluxos | 🟡 | `zylos_agente::rota_fluxo::rotear`: escolhe ideia, rascunho, revisão ou execução, nesta ordem de pistas: comando na primeira palavra (`/ideia`, `/rascunho`, `/revisar`, `/executar`); palavras da própria mensagem (sem blocos entre cercas nem linhas citadas com `>`; revisar vence executar; palavra negada como "não execute" não conta; "rode" só como palavra inteira); o TIPO dos anexos (código ou plano → revisão); senão ideia. O texto dos anexos nunca é lido. Execução escolhida por palavra pede confirmação. 7 testes, incluindo "instrução plantada num documento não muda a rota". Falta: ligar ao chat do cockpit/Telegram. |

Escrita na GhostCLI: rascunho GLM-5.3 (a primeira palavra que casasse vencia, então "rode e revise" ia para execução; reescrito com prioridade por regra). Revisão MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigidos: "não execute" ia para execução; "execução"/"aplicação" não casavam; "/executar." não era comando; "rodeio" casava "rode"; cerca ``` sem fechar escondia o resto da mensagem.
- Mantido de propósito: revisão vence execução quando as duas aparecem (documentado no código).

Testes: zylos-agente `rota_fluxo` 7/7; clippy `-D warnings` em zylos-agente limpo.

### 2026-12-16 — F50.12: documentação inicial por pasta

| Item | Status | Evidência |
|---|---|---|
| 50.12 Documentação inicial por pasta | 🟡 | `zylos_documentos::doc_pasta`: `pastas_do_projeto` (pastas com arquivo, sem `target`/`node_modules`/ocultas, sem seguir link; subpasta que não deu para varrer entra na lista para aparecer como não lida); `planejar` pergunta antes quando são mais de 15 pastas; `arquivos_da_pasta` (sem ocultos como `.env`, sem links, sem o `_visao.md` gerado, teto por arquivo e por pasta); `Leitor` recebe só o caminho relativo e o texto, sem acesso ao disco; `documentar` marca a pasta como não lida com o motivo (erro de leitura, sem texto, leitor falhou, resposta vazia) e segue com as outras; `relatorio` lista as não lidas no fim; `gravar` escreve `_visao.md` com marca no frontmatter e nunca sobrescreve arquivo escrito à mão nem segue link. 7 testes, incluindo "leitor falhando marca a pasta como não lida". Falta: comando `zylos` que chama com um modelo real e medida no PC. |

Escrita na GhostCLI: rascunho GLM-5.3 (a checagem da marca nunca casava, então o arquivo gerado era tratado como manual; e a checagem de link subia até a raiz do disco; reescrito). Revisão MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigidos: `_visao.md` que é link simbólico seria seguido e escrito fora do projeto; erro de escrita numa pasta parava as outras (agora `Gravacao` com gravadas e puladas); sem teto total por pasta; frontmatter com CRLF deixava de ser reconhecido; subpasta ilegível sumia em silêncio.
- Aceito: janela curta entre conferir e gravar (uso local, um processo só).

Testes: zylos-documentos `doc_pasta` 7/7; clippy `-D warnings` em zylos-documentos limpo.

### 2026-12-16 — F50: peças ligadas ao uso (50.6, 50.8, 50.11)

Junta os PRs #367, #368 e #369 (base deste ramo) e liga cada peça a um ponto de uso.

| Item | Status | Evidência |
|---|---|---|
| 50.6 Revisão do plano em estágios | 🟡 | `POST /api/v1/planos/plano` aceita `estagios: {"ligado": true}` e `bot_revisor`; revisor igual ao `bot_forte` (ou ausente) é recusado antes de gastar; os estágios rodam na ordem e param no bloqueador; o resultado volta em `revisao_estagios` (com o custo somado); revisor que falha reprova e o plano já pago volta assim mesmo. Teste `plano_revisado_em_estagios_para_no_bloqueador` (provedor falso: escopo passa, decisões bloqueia, passos e pronto não rodam, o recorte de escopo não leva os passos). Falta: seletor no cockpit e rodada com modelo real. |
| 50.8 Desvio plano × código | 🟡 | `zylos evolucao desvio <plano.md> [caminhos]`: desvios por regra sobre os `.rs` acompanhados pelo git; sai com código 2 quando acha; `--json` dá a lista. Teste `desvio_por_regra_acha_funcao_ausente_e_atalho`. Falta: a parte com modelo (modelo incompleto, arquitetura diferente) e rodar no fim do laço de revisão da fila. |
| 50.11 Roteador de fluxos | 🟡 | `/ideia`, `/rascunho`, `/revisar` e `/executar` na primeira palavra viram o roteiro do fluxo (`apps/zylos-gateway/src/fluxos.rs`), antes de qualquer outra expansão (prompt MCP, comando salvo), então texto de fora nunca escolhe o fluxo. Sem barra (regra do Victor, 16/12), o pedido em linguagem natural é reconhecido: "simplifique o código" → `/simplificar`, "revise as mudanças do PR" → `/revisao`, "desembarace" → `/desembaracar`, "pode podar os testes" → `/podar-testes`; senão as palavras escolhem ideia, rascunho, revisão ou execução. O texto da pessoa fica intacto (histórico e casos de teste) e uma nota vai para o fim do prompt de sistema: o bot abre com "Entendi como /x (pela palavra y). Se não era isso, me diga." e segue o roteiro; execução sem pedido claro confirma antes de mudar. Testes em `fluxos.rs` (5) e 175 testes do gateway que mandam tarefas passam. Falta: rodada com modelo real. |

Código escrito por Claude (coordenação), revisado na GhostCLI por MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigido: custo dos estágios já pagos se perdia quando o revisor falhava no meio.
- Descartados: tipos sem `Serialize` e módulo `desvio` ausente (já existem nos PRs base; compila); tarefa com espaço no começo (o comando já usa `split_whitespace`); expansão só num ponto de entrada (é o ponto por onde passam chat, `zylos -p` e canais); `exit(2)` no CLI (mesmo padrão de `zylos evolucao revisao`).
Reconhecimento sem barra revisado por MiMo-V2.6-Pro (5 achados): corrigidos ordem (vale a primeira palavra do pedido), negação atravessando vírgula, "testemunho" contando como teste, e frase que só comenta ("a revisão do código passou") agora é ignorada pela nota; mantido o motivo da rota como fonte da palavra (formato nosso, testado).
Simplificador Hy4-preview: 3 sugestões só de formatação, não aplicadas (o rustfmt decide).

Testes: `planos_gatilhos` 3/3, `fluxos` 5/5, `desvio_por_regra` 1/1, `estagios_plano` 7/7; clippy `-D warnings` em zylos-gateway, zylos-cli e zylos-agente limpo.

### 2026-12-16 — F51.5/51.6 no cockpit e limite do clone de skills (PR #376)

- 51.5 🟡 cartão "Importar skill de um repositório" na aba Skills: prévia (instruções, ferramentas, licença, varredura, scripts, avisos) antes de instalar; skill bloqueada não tem botão; copyleft pede a caixa marcada. Rota admin `POST /api/v1/skills/importar` (só URL https, sem usuário ou senha na URL; instala só com a impressão da prévia; uma importação por vez). Evidência: `importar_mostra_previa_e_so_instala_com_a_impressao_certa`, `corpo_da_previa_e_da_instalacao`.
- Limite do clone: `ZYLOS_SKILLS_CLONE_MAX_MB` (padrão 200 MB); clone maior é apagado e recusado, na CLI e no gateway. Evidência: `teto_do_clone_le_o_ambiente`, `tamanho_para_no_teto_e_pasta_local_so_quando_aceita`.
- 51.6 🟡 seção "Fila de revisão dos PRs" na aba Evolução, lida de `GET /api/v1/prs/metricas` (medianas por risco e quem precisa de você). Evidência: `metricas_da_fila`, `celulas`.
- Falta: conferir as telas no navegador e uma rodada real no PC.

### 2026-12-16 — F46.3, F46.5 e F46.7: reconexão por cursor com aviso de lacuna, rastro OTLP por fila limitada e identidade do host

- 46.3 ✅ — `zylos-live-comm`: o barramento numera todo evento (incluindo `publish_agui`) e guarda os últimos num diário em memória; `EventBus::retomar` devolve o que falta ou uma `Lacuna` (`descartados`/`reinicio`). `/events` aceita `Last-Event-ID` ou `?cursor=`, manda `id:` em todo evento e `event: lacuna` antes da retomada; `/ws` igual. Lagged no ao vivo vira nova retomada. Teto de 10 mil por retomada. Evidência: `routes::tests::{sse_com_cursor_recebe_so_o_que_falta_e_nada_se_repete, sse_avisa_a_lacuna_quando_o_diario_ja_descartou}`, `event_bus::tests::{test_retomar_*, retomar_depois_de_reinicio_*, retomar_usa_o_store_*, processo_novo_com_o_mesmo_store_*}`.
- 46.5 🟡 — `zylos-agente/src/rastro.rs`: `FilaOtlp` (thread própria, 64 lugares no gateway, descarta sem esperar e conta); `GET /api/v1/rastro/otlp/estado`. Evidência: `rastro::tests::{fila_cheia_descarta_sem_esperar_e_depois_esvazia, fila_conta_falhas_do_enviador}`. Pendente: cartão com os descartes no painel do cockpit.
- 46.7 ✅ — `zylos-agente/src/sessao_longa.rs`: `.zylos/sessao/host.json` versionado com os SHA-256 de bot, política de rede e tenant; `sessao.iniciar` recusa com `ErroIdentidadeHost::Diferente` (ou regrava com `aceitar_host_novo`); arquivo ilegível recusa; gravação atômica. Evidência: `sessao_longa::testes::host_registra_confere_e_aceita_novo`.
- 46.6 🟡 — `apps/zylos-cockpit/src/components/resposta_pendente.rs` + `chat_panel.rs`: ao começar uma execução numa conversa guardada, o cockpit marca (thread, execução) no localStorage e só tira a marca depois de gravar a resposta; ao abrir a conversa, uma marca de menos de 24 h, de execução que a página não acompanha e sem resposta do bot no fim da conversa, religa `/execucoes/:id/eventos` (repassa do começo), grava e mostra a resposta. Evidência: `resposta_pendente::tests` (4 testes). Pendente no PC: fechar e reabrir o desktop com resposta chegando. Se o gateway reiniciou e a execução sumiu, a marca expira em 24 h sem religar.
- Rascunho GLM-5.3, simplificador MiMo-V2.6-Pro, revisão DeepSeek-V4.1-Flash (via GhostCLI). Achados não aplicados: append no SQLite sob o lock do diário (o gateway roda sem store; documentado), lacuna no meio de um lote do store só por purga por tópico, ordem por tópico fora do lock (só o fluxo global é ordenado), contadores OTLP visíveis a qualquer identificado (só números).
- Pendente: nada de modelo real exigido por estes itens.

### 2026-12-17 — F50: ligações que faltavam (50.8 com modelo, 50.11 no cockpit, 50.12 comando)

Junta os PRs #370 e #371 (base deste ramo).

| Item | Status | Evidência |
|---|---|---|
| 50.8 Desvio plano × código | 🟡 | `zylos evolucao desvio <plano.md> --bot <nome>`: além das regras, um bot em modo plano (só leitura) recebe o plano e o código (teto de 150 mil caracteres) e devolve os desvios em JSON (`desvio::pedido_modelo` / `ler_resposta`); desvio sai com código 2; modelo que não verificou (resposta cortada, fora do formato, erro) sai com código 3 e o `--json` traz `modelo_verificou: false`. Helper `sem_tela::resposta_do_bot` com teste. Falta: rodar no fim do laço de revisão da fila e rodada com modelo real. |
| 50.11 Roteador de fluxos | 🟡 | Cockpit: seletor de fluxo no chat (`components/seletor_fluxo.rs`), padrão "Entender pelo texto"; escolher Ideia, Rascunho, Revisar ou Executar põe `/ideia`, `/rascunho`, `/revisar` ou `/executar` na frente da mensagem; mensagem que já começa com `/` sai como está. Teste `aplica_o_fluxo_escolhido`; `cargo check --target wasm32-unknown-unknown` limpo. Falta: rodada com modelo real. |
| 50.12 Documentação por pasta | 🟡 | `zylos evolucao pastas --bot <nome> [--raiz .] [--profundidade 2] [--teto-bytes 16384] [--sim] [--sem-gravar]`: resume cada pasta pelo bot (modo plano), mostra o relatório (pasta não lida aparece com o motivo) e grava `_visao.md` sem sobrescrever arquivo escrito à mão; mais de 15 pastas pede `--sim`. `doc_pasta::pedido_leitor` com teste. Falta: rodada com modelo real. |

50.6 (revisão do plano em estágios) não ganhou seletor no cockpit: o cockpit não tem tela de planejamento; a escolha fica na API (`estagios`, `bot_revisor` em `POST /api/v1/planos/plano`).

Código escrito por Claude (coordenação), revisado na GhostCLI por MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigidos: `--json` do desvio não dizia que o modelo não verificou; teto padrão por arquivo baixou de 64 KB para 16 KB (a pasta leva no máximo 10 vezes isso).
- Descartados: `block_in_place` em runtime de uma linha (a CLI usa runtime multi-thread); código 2 com sentidos diferentes em comandos diferentes; erro HTTP sem corpo JSON (mesmo padrão do `zylos -p`); laço sem fim para estado desconhecido (`codigo_saida` trata estado desconhecido como falha).

Testes: `sem_tela` 3/3, `doc_pasta` 8/8, `seletor_fluxo` 1/1; clippy `-D warnings` em zylos-cli, zylos-documentos e zylos-cockpit limpo.

### 2026-12-16 — F46.8, F46.9 e F46.10: entrega por git bundle, concessão de publicação por prefixo e artefatos com SHA-256 e retomada

- 46.8 ✅ — `zylos-agente/src/pacote_git.rs`: `exportar` (bundle só de base..cabeça, `bundle verify`, marcador `.marcador.json` com SHA-256/base/cabeça) e `importar` (confere SHA-256, marcador e `bundle verify`, busca para ref temporário, exige avanço rápido, `merge --ff-only` se o ramo está em uso; ref temporário sempre removido). Evidência: `pacote_git::tests` (4 testes).
- 46.9 ✅ — `zylos-prs/src/concessao.rs`: `Concessoes` por prefixo de ramo (fronteira de segmento), prazo e revogação imediata; gravação atômica; `GitLocal::publicar_ramo_removendo` recusa fora da concessão antes de qualquer rede. Evidência: `concessao::tests` (6) e `git::tests::concessao_libera_so_o_prefixo_e_revogar_fecha_na_hora`. Pendente: nenhum chamador liga `GitLocal.concessoes` ainda (fica `None`).
- 46.10 ✅ — crate nova `zylos-artefatos`: `Gravador` com `.parcial` + manifesto por lote (após `sync_data`), retomada depois de queda, recomeço se o `.parcial` não bate, renomeia só com SHA-256 certo. Evidência: `zylos-artefatos` (4 testes + doctest).
- Rascunho GLM-5.3, simplificador MiMo-V2.6-Pro, revisão DeepSeek-V4.1-Flash (via GhostCLI). Pendente da 43.4: invólucro `env_clear` e integração com `zylos-approval` não ligados.

- **38.9** (2026-12-16): entrega declarada (`zylos_agente::entrega`). A entrega vem do pedido (`entrega: [..]` em POST de execução), de uma linha `Entrega:` no `/objetivo` ou na tarefa. Quando o modelo quer terminar, o laço confere na pasta da execução (ausente, vazio ou pasta vazia = falta); 2 avisos e depois falha `sem_entrega` citando o que faltou (conta como falsa conclusão no placar F40.13). Aceite: teste com 20 tarefas sem a entrega, 20/20 terminam não concluídas citando o arquivo; teste do laço `entrega_ausente_termina_sem_entrega_citando_o_que_faltou`. 🟡 até rodada com modelo real.
- **38.10** (2026-12-16): resumo antes de tarefa grande (`zylos_agente::porte`). Com `ZYLOS_RESUMO_ANTES=1` no gateway, tarefa grande (≥1200 caracteres, ≥5 itens de lista ou ≥6 arquivos citados) começa no modo plano: nada muda até a pessoa aprovar o resumo de `plano.apresentar`. "Teste rápido" segue com passo registrado; subagente e `sem_perguntar` só registram. Desligado por padrão. 🟡 até rodada com modelo real.

### 2026-12-16 — F48.6: jornada do PR repetida na sandbox, com prova

- 🟡 48.6 (PR #417). O corpo do PR descreve a jornada num bloco `<!-- zylos:jornada -->` (passos com comando entre crases, texto esperado depois de `→`, `✗` para falha esperada). `zylos prs jornada <n>` busca o commit do PR numa worktree própria (conferida por `zylos-repo-armadilha`), roda cada passo como Bash na sandbox da escada de executores (32.5), para no primeiro erro, grava a prova em Markdown e comenta no PR (`--sem-comentar` só grava); sai 2 quando falha. Código: `crates/zylos-prs/src/jornada.rs` (ler, conferir, rodar_ate_falhar, prova), `forja.rs` (`Forja::pr` com o corpo), `apps/zylos-cli/src/prs.rs`. Testes: 8 unitários, incluindo o aceite (a mesma jornada passa no PR bom e falha no quebrado, com prova). `zylos prs rodar --jornadas` repete as jornadas dos PRs prontos sem prova no commit atual (rascunho DeepSeek; revisão MiMo-V2.6-Pro: corrigido, não roda quando a configuração da fila está em simular). Falta para ✅: foto da tela na prova e uma rodada real num PR.
- Rascunho: MiMo-V2.6-Pro (leitura e prova) e DeepSeek-V4.1 (testes e comando) via GhostCLI; ajustes e ligação pelo Claude. Revisão do comando por GLM-5.3: corrigidos `worktree prune` antes de criar a worktree e escapes de terminal na prova impressa; aceitos: a worktree fica até a próxima rodada (para inspeção), duas rodadas do mesmo PR ao mesmo tempo não são protegidas. Leitura e prova revisadas por DeepSeek-V4.1: nada a corrigir.

### 2026-12-16 — F58: guardas de aprovação e sandbox, anti-eco com fontes e polaridade, Miri no RAG

- **58.8** 🟡 Mutação das guardas, segunda leva: 10 guardas novas em `guardas.toml` (5 do zylos-approval: ordem dos níveis, argumentos e campos voláteis no hash, alvo da regra, 4xx é falha; 5 do zylos-sandbox: segredo só para host permitido, uso proibido registrado, resposta com segredo mascarada, curinga com rótulo inválido recusado, sandbox em uso não desce). Rodadas uma a uma (`cargo xtask guardas --rodar --so ...`): as 10 pegas. Duas precisaram de ajuste: `reverse()` no lugar da ordenação passava por coincidência (o teste já tinha a ordem invertida), virou "sem ordenação"; o curinga vazio era redundante com a checagem de rótulo, a guarda passou para a checagem de rótulo e ganhou teste (`*.a..com`, `*.a b.com`). Fica 🟡 até a rodada noturna inteira sair sem guarda morta.
- **58.11** ✅ Anti-eco completo. `zylos_prs::eco::fontes`: PR de bot que muda spec ou skill (`specs/`, `skills/`, `SKILL.md`) precisa de "Fontes:" no corpo com ao menos dois itens que não citam arquivo mudado (pelo caminho, sem `./` nem `//`, ou pelo nome). `eco::polaridade`: arquivo em que o bot põe teste novo precisa, das linhas do teste em diante, de um caso que deve falhar (`assert!(!`, `assert_ne!`, `is_err`, `is_none`, `Err(`, `should_panic`, `unwrap_err`, `matches!` com `None`). Na fila, qualquer motivo (afrouxamento, polaridade, fontes) vira pedido de sim. `Forja::corpo` lê a descrição do PR (sem corpo = pede o sim). Testes `spec_precisa_de_duas_fontes_que_nao_sejam_o_proprio_arquivo` e `teste_novo_precisa_de_caso_que_deve_falhar`.
- **58.12** 🟡 Job noturno "Miri no RAG" (ubuntu, sem chave): 22 testes do zylos-rag verdes no Miri. Fora: 2 testes com servidor (o Miri não tem socket), 1 que chama o OpenSSL (C) e o da conversão de pesos u8→i8, porque o Miri acha comportamento indefinido dentro do tract-linalg 0.23.11 (`frame/mmm/scratch.rs`: escreve por ponteiro tirado de `as_ptr()`, isto é, de referência compartilhada; aparece nos dois modelos, Stacked e Tree Borrows). O defeito é da biblioteca; avisar o projeto tract pede o ok do Victor. O índice (`indice.rs`) é SQLite em C, fora do alcance do Miri. Fica 🟡 até o job rodar verde no GitHub.

Rascunho: GLM-5.3 pela GhostCLI (3 conversas novas). Simplificador: DeepSeek V4.1 Flash (1 sugestão aplicada; a outra quebrava a compilação). Revisão: MiMo V2.6 Pro, 4 achados: 2 reais e consertados (item que cita o arquivo com `./` ou pelo nome passava como fonte; `Err(` no código de produção do mesmo arquivo valia como caso de falha do teste); 2 descartados (sem corpo pedir o sim é de propósito; `+++` com data não acontece no `git diff`).

Testes: `cargo test -p zylos-prs --lib`, `-p zylos-sandbox --lib segredos`, `-p xtask guardas`, clippy sem erros em zylos-prs, zylos-sandbox e zylos-approval; `cargo xtask guardas` e `cargo xtask manifesto` ok.

### 2026-12-17 — F65, segunda metade (65.15 a 65.21)

- **65.15** 🟡 Extração presa à página: `zylos_rastreador::ancoragem::ancorar` troca por nulo todo valor extraído pelo modelo que não aparece no título nem no texto da página (números aceitam sinal, decimais e milhar com ponto, vírgula ou espaço). `desafio_anti_robo` reconhece página de desafio (Cloudflare, captcha) e a busca devolve `ERRO_DESAFIO` no lugar de "conteúdo"; ligado em `buscar` e no re-render com JS. Fica 🟡 até rodar em páginas reais.
- **65.16** 🟡 `zylos_grafo_codigo::atualizar`: um símbolo só sai do grafo quando o nome some do texto novo; se o texto parece cortado, relê uma vez e, se continuar, mantém a versão antiga e anota em `mantidos`. Ainda não ligado ao indexador.
- **65.17** 🟡 `zylos_computer_view::roteiro_gravacao`: pausas, marcas de tela e roteiro em Markdown a partir de uma transcrição (trait `Transcritor`). Falta o whisper local (64.7) para ligar à gravação.
- **65.18** 🟡 `zylos_agente::modo_direto`: instrução do modo direto, `conferir` (abertura de cortesia, despedida, passos sem número) e `aparar` (corta a abertura e a despedida, respeitando blocos de código). Ainda não ligado ao chat nem ao Telegram.
- **65.19** ✅ Skill `skills/web-moderna` (escrita própria, crédito ao GoogleChrome/modern-web-guidance, CC-BY-4.0); `docs/skills-lint.md` e `skills/skills.lock` atualizados.
- **65.20** 🟡 Preset MCP `zword` (`zylos-cli mcp preset zword --sha256 <hash>`) e `sha256_comando` no servidor MCP: o binário é conferido antes de iniciar. Fica 🟡 até ter o hash da versão real no PC.
- **65.21** 🟡 `zylos_visual_qa::zonas::comparar_png`: compara foto e referência por grade de zonas (luz, cor, percentis) com tolerância e relatório. Falta ligar ao fluxo de QA visual.

Rascunho: MiMo V2.6 Pro e DeepSeek V4.1 Flash pela GhostCLI. Revisão: Hy4 (65.15, 65.16, 65.18) e Sonnet 5.5 (65.21), 9 achados reais consertados (números com milhar/sinal, `mantidos` velho, abertura que apagava o resto da linha, despedida longa, blocos de código, mediana fora da diferença). 65.17 e as ligações em `rastrear.rs`/`mcp.rs` ainda sem revisão de outro modelo (GhostCLI instável).

Testes: `cargo test` em zylos-rastreador, zylos-ferramentas (348), zylos-grafo-codigo, zylos-agente (`modo_direto`), zylos-computer-view, zylos-visual-qa, zylos-skills (`escrita_skills`), zylos-cli (`mcp_login`).

### 2026-12-16 — F67 lote 1: controle do computador mais seguro (67.2, 67.3, 67.5, 67.7)

- ✅ 67.2 `Maquina::soltar_tudo` solta Ctrl, Alt, Shift, Meta e os três botões do mouse; `parar_tudo` chama em outra thread (o Esc não espera a ação em curso). Teste: `esc_para_a_execucao_e_recusa_o_resto`.
- 🟡 67.3 A barra do modo assistido nasce com `content_protected(true)` (no Windows vira `WDA_EXCLUDEFROMCAPTURE`, conferido no tao 0.37). Aceite: conferir no PC real que o print não mostra a barra (fim do projeto).
- ✅ 67.5 Trava de repetição: a 4ª ação idêntica seguida (clicar, tecla, digitar) na mesma execução é recusada; só conta ação que deu certo. Teste: `quarta_acao_igual_seguida_e_recusada`.
- ✅ 67.7 O rastro troca o texto digitado por "‹texto, N caracteres›". Teste: `rastro_nao_guarda_o_texto_digitado`.
- Rascunhos: GPTAstra (67.7) e MiMo-V2.6-Pro (67.5, 67.2) na GhostCLI; revisão por GLM-5.3 (achou que falha também contava na trava; corrigido).

### 2026-12-21 — Lote 48: 22 PRs prontos de 16 a 18/12 (F38, F46, F48, F50, F51, F52, F56, F57, F58, F61, F65, F67)

- PRs: #358, #359, #360, #361, #362, #363, #364, #365, #366, #367, #368, #369, #370, #371, #376, #388, #392, #394, #414, #415, #417, #419 (os empilhados entram pela cabeça: #392 traz #367 a #371, #376 traz #363, #364 traz #361).
- ✅ 52.3, 52.5 e 52.6 com a aceitação no PC da rodada 4 (#455); ✅ 46.3, 46.7, 46.8, 46.10, 58.11, 61.12, 65.19, 67.2, 67.5 e 67.7 (não pedem modelo real); o resto entra 🟡 com o que falta na coluna de aceite.
- Junção: `revisor_codigo.rs` (#365 × 54.8 do master): a lente vai dentro de `chamar` e o teto da lente vale depois da âncora; o teste da lente usa um achado ancorado no diff. `forja.rs`: `comentarios_com_autor`/`editar_comentario` (master), `pr` (#417) e `corpo` (#419) lado a lado. `computador/mod.rs` (#414 × F67 do master): trava de modificador e trava de repetição juntas; o rastro usa `argumentos_para_rastro`. `event_bus.rs` (#388): testes dos dois lados. `noturno.yml` (#362): `actions: read` no job do PC (o master tirou as permissões de cima). `mcp_stdio_binario.rs` (#419): fica a correção do master para a mesma corrida. Chaves duplicadas em `apps/zylos-cli/Cargo.toml` e `crates/zylos-prs/Cargo.toml` removidas.
- O teste do cockpit no navegador sobe o gateway com `ZYLOS_RATE_LIMIT_RPS=1000` (no lote 47 uma aba levou 429 em tudo).

### 2026-12-21 — F32.13 (lote 2): terminais vivos ligados ao daemon, gateway e cockpit

- Linha da tabela 32.13: continua 🟡. Evidência nova: o daemon serve `/terminais` (`apps/zylos-daemon/src/terminais_api.rs`, 7 testes, incluindo o ciclo completo com `sh`). O gateway repassa `/api/v1/terminais` só para administrador (`apps/zylos-gateway/src/terminais_api.rs`, 5 testes). O cockpit mostra o painel "Terminais ao vivo" com o selo "esperando você" (`apps/zylos-cockpit/src/components/terminais.rs`, 4 testes). Falta o aceite: um agente de terceiros num terminal vivo pede confirmação e o aviso "esperando você" chega ao cockpit, rodado no PC.
- Revisão: o Sonnet 5.5 escreveu o rascunho, e o Fable 5.2 revisou via GhostCLI, em 3 partes. Achados reais, ambos corrigidos:
  - um caminho com nome permitido passava pela lista de programas;
  - `max=0` na leitura da saída.
  
  Os 14 achados restantes foram conferidos no código e não eram defeitos.

### 2026-12-21 — sondagem de ferramentas não derruba modelo que raciocina para o modo texto (PR #460)

- Achado nos testes reais da F56 no PC (master 843bc590, `claude-sonnet-5-5` pela GhostCLI): a sondagem `"auto"` (`zylos-agente/src/cerebro.rs`, `sondar`) pedia a chamada de `eco` com teto de 64 tokens; o Sonnet 5.5 gastava os 64 raciocinando, parava por limite e o zylos rodava a execução inteira em "ferramentas por texto". Os exemplos 19 e 23 rodaram todos assim (19: 0/10 nos dois braços; 23: completo 3/12). A poda F52.3 não tinha papel (só age com `fatos_projeto`).
- Conserto: `MAX_TOKENS_SONDAGEM = 1024`; resposta cortada por limite sem chamada não decide pelo modo texto. Teste `ferramentas_por_texto::sondagem_cortada_por_limite_fica_no_nativo`. Rascunho GPTAstra pela GhostCLI.
- Aceite real no PC (commit 5f1bfc74, uma tentativa por exemplo):
  - 56.4 dobras (exemplo 19, 10 tarefas por braço): ligado 10/10, desligado 1/10; o modelo chama `contexto.desdobrar` 6 a 10 vezes por execução. Tokens: a média do exemplo dá +13,2% no ligado porque 8 do desligado param cedo ("4 voltas de leitura sem fato novo"); só nas concluídas, ligado 76.903 contra 90.876 (−15%). `contexto.dobrar` e `trabalho.anotar`: 0 chamadas (as dobras são as automáticas do encurtamento). 56.4 fica 🟡 até a régua do exemplo comparar só concluídas (ou tokens por acerto) e passar da meta de 20%.
  - F57.7 compactação dura (exemplo 21): sem 35/36, com 36/36, decisão LIGA.
  - 56.13 harness mínimo (exemplo 23, 3 repetições, `ZYLOS_TETO_CUSTO_USD=0.5`, o teto padrão de 0,10 cortava o completo): completo 12/12 (5.198 tokens, US$ 1,32), mínimo 8/12 (3.397 tokens, US$ 1,02); as 4 falhas do mínimo ficaram em `AguardandoAprovacao` por `find … -exec ls -l {} \;` no `executar`. O rastro confere byte a byte.
- Conferido e descartado: trechos em inglês do raciocínio vêm em `reasoning_content` e o zylos guarda como parte `raciocinio`, fora do texto da resposta (não há vazamento).
- Pendente: trava de "promete e não age" para "Preciso abrir…"/"Preciso primeiro localizar…" (reforcos.rs) e revisão por outro modelo; GhostCLI sem conexão desde 06:40Z.
- Revisão Opus 5.5 pela GhostCLI (21/12): 1 achado real aplicado — resposta cortada por limite sem chamada era guardada como "nativo" no cache do processo; agora a sondagem é inconclusiva (nativo nesta execução, sem guardar, sonda de novo na próxima). Rascunho do ajuste por GPTAstra (veio com a condição errada, corrigida à mão). O teste confere que o modo fica "auto". Custo da sondagem (até 1024 tokens uma vez por modelo e processo): aceito.

### 2026-12-21 — F67 lote 2: controle do computador (67.1, 67.4, 67.6, partes)

- 🟡 67.4 Antes de clicar, digitar ou apertar tecla, o controle tira outro print e compara com o último que o modelo viu (hash de diferença 9x8); mudou mais de 10 bits, a ação é recusada com "capture a tela de novo". Testes: `clique_recusado_se_a_tela_mudou_desde_o_print`, `impressao_igual_para_a_mesma_imagem`. Falta: expirar a aprovação em 10 s e aceitar confirmação só pelo botão local. Limite conhecido: uma mudança pequena (notificação) pode não mudar 10 bits.
- 🟡 67.6 Print e clique cobrem todos os monitores: `compor()` junta as imagens na área de trabalho virtual (origem negativa incluída, espaço sem monitor fica preto) e `geometria` mede a área inteira; no Windows o clique usa `SetCursorPos` (o enigo mapeava a posição só no monitor principal); um monitor que falha não derruba o print dos outros. Teste: `compor_junta_os_monitores_nas_posicoes`. Falta: coordenadas de 0 a 1 por monitor e DPI diferente por monitor; conferir no PC real com 2 monitores (fim do projeto).
- 🟡 67.1 Mouse mexido pela pessoa pausa o agente: o controle guarda onde deixou o cursor no último clique; se antes da próxima ação o cursor andou mais de 4 px, a ação é recusada e o agente fica parado 3 s desde o último movimento (soma com a recusa por modificador apertado, que já vinha da 46.2). Teste: `mouse_mexido_pela_pessoa_pausa_o_agente`. Falta: ganchos de baixo nível do Windows (clique e tecla da pessoa no meio de uma ação, Esc duas vezes encerra).
- Rascunhos: claude-sonnet-5-5 pela GhostCLI (GLM, MiMo, DeepSeek e Hy4 responderam "instável" em 21/12). Revisão: claude-opus-5-5 pela GhostCLI, 12 achados; 3 reais consertados (clique fora do monitor principal no Windows, monitor com falha derrubava o print, clone da imagem no hash), os outros conferidos no código e descartados (overflow com coordenadas reais de monitor, imagem de largura 0 não entra em pânico) ou anotados como limite acima.
- Testes: `cargo test -p zylos-desktop-app --lib computador` (32 ok), `cargo clippy -p zylos-desktop-app --lib --tests` sem avisos. A parte Windows (`SetCursorPos`) só compila no CI do Windows.
