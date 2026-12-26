### 2026-12-26 — F39.7, .36, .66, .67, .70, .71, .82, .83, .90 e 17.13: provas e agentes externos, lote 1

- 🟡 **F39.7** memória proposta sozinha passa por um portão: linha boa grava, parecida ou de pouca confiança espera o sim, recusada não volta nem por reescrita do arquivo (`crates/zylos-evolucao/src/aceitacao.rs`, `tests/aceitacao.rs`). aceite: uma conversa real no PC que gere uma memória parecida com outra e mostre o pedido.
- ✅ **F39.36** novidades por versão no README e no release, geradas de `docs/NOVIDADES.md` e conferidas (`xtask/src/novidades.rs`).
- 🟡 **F39.66** piso de glibc e libstdc++ dos pacotes Linux conferido no ELF (`xtask/src/piso_elf.rs`, `deploy/piso-linux.toml`). aceite: um release com o passo verde.
- 🟡 **F39.67** suíte que some do CI derruba o CI, e o lixo deixado na pasta temporária tem teto (`xtask/src/rodaram.rs`, `docs/testes-minimos.toml`). Conferido com um log real do CI: passa inteiro e falha sem a suíte `caos`. aceite: a primeira rodada no CI, que diz quanto baixar `max_sobras`.
- 🟡 **F39.70** o pedido ao Claude Code, ao Codex e aos agentes ACP leva os `ZYLOS.md` do espaço e até 8 fatos da memória, com segredo mascarado, uma vez por sessão (`crates/zylos-ferramentas/src/agentes_externos/envelope.rs`). aceite: uma delegação real no PC.
- 🟡 **F39.71** custo do que um agente pediu sai separado do custo da pessoa, no gateway e na tela de custos (`crates/zylos-processos/src/ninhada.rs`, `apps/zylos-gateway/src/rastro_api.rs`). aceite: um agente externo que chame o `zylos-cli -p` de verdade.
- ✅ **F39.82** já existia; só faltava o documento.
- ✅ **F39.83** os formatos do modo sem tela (`texto`, `json`, `fluxo`) testados com o binário de verdade, inclusive queda no meio (`apps/zylos-cli/tests/sem_tela_fluxo.rs`).
- ✅ **F39.90** as listas de estado do README e de `docs/estado.md` são conferidas com o código (`xtask/src/estado_real.rs`); a lista estava velha.
- 🟡 **17.13** medição refeita (`crates/zylos-sandbox/benches/sandbox.rs`), Linux na nuvem, 4 núcleos, programa médio em Python: nativo abre em 0,04 s (21,5% do tempo), WASM em 0,06 s (3,2%), Docker em 0,47 s (67%). Achado no caminho: o Docker esperava 10 s duas vezes por execução, porque o `sleep` do contêiner ignora o pedido de parada; consertado. aceite: a mesma medição no PC; se passar de 20% lá também, manter a sandbox quente por conversa.
