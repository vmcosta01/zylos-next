### 2027-01-01 — F102: falar por cima dos bots, na conversa por voz e na sala

- 🟡 102.1 Microfone aberto durante a fala (`apps/zylos-cockpit/src/components/conversa_ao_vivo.rs`, `ouvir.rs`, `apps/zylos-gateway/src/ouvir_api.rs`, `crates/zylos-fala/src/motor.rs`).
- 🟡 102.2 Baixar a voz e calar (`apps/zylos-cockpit/src/components/turnos.rs`, `boca.rs`).
- 🟡 102.3 Calar, corrigir e cancelar (`crates/zylos-contrato/src/conversa_voz.rs`, `conversa_ao_vivo.rs`).
- 🟡 102.4 Perceber que a pessoa terminou (`turnos.rs`, `frase_aberta`).
- 🟡 102.5 Falar enquanto escreve (`conversa_voz.rs`, `Frases`; `boca.rs`).
- 🟡 102.6 O mesmo na sala (`apps/zylos-gateway/src/sala_vez.rs`, `sala_api.rs`, `sala_escuta.rs`).
- ⬜ 102.7 Prova com a voz real do Victor: fica para o fim do projeto.

Prova em 2027-01-01 no navegador, com microfone e caixa virtuais: a voz baixou em 0,4 s, "para" calou em 0,5 s, a correção calou em 1,5 a 1,9 s, e o cancelamento só valeu depois do sim. Na sala, com duas pessoas, "Zylos, chega" calou o agente nas duas telas.

Defeitos antigos da sala corrigidos no caminho: pacote de som vazio, que o navegador manda para medir a rede, cortava a fala no meio (`sala_sfu.rs`); na compilação de testes, uma conta do `opus-decoder` derrubava a escuta (`Cargo.toml`, perfil `dev`).
