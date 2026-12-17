### 2026-12-17 — F59.3/F62.9: fotos aprovadas das telas com procedência e relógio fixo

- ✅ Relógio fixo nas capturas: `xtask/src/capturas.rs` põe a página em UTC e troca o `Date` por um relógio que começa sempre em 2026-01-15 15:00 UTC (e anda com o tempo real, para timers). Antes, a saudação do chat ("Bom dia"/"Boa tarde"/"Boa noite") seguia a hora em que o CI rodava, e a foto aprovada do chat mudaria conforme o horário. Conferido na nuvem às 23h UTC: a tela mostra "Boa tarde".
- As fotos aprovadas (94, temas claro e escuro) com `procedencia.json` saem da execução do CI deste PR, por `cargo xtask capturas --do-log LOG --comparar docs/capturas-base --execucao N`, e entram neste mesmo PR.
