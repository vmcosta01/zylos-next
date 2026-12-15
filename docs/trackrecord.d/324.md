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
