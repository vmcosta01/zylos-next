### 2027-01-01 — Conserto: a cópia de segurança do app passa a levar os bots

No app, a pasta de dados é a dele, mas os bots, o `provedores.toml`, os gatilhos e o `agentes_acp.toml` ficam em `.zylos`, na pasta do usuário. A cópia levava só a primeira. Um teste com as duas pastas separadas confirmou: o `.zip` saía sem o bot.

- 🟡 cópia e restauração (`apps/zylos-gateway/src/backup.rs`, `apps/zylos-gateway/src/backup_lugares.rs`): as quatro peças entram em `fora-da-pasta/` e voltam ao lugar delas, e o que estava lá fica ao lado. Testes do módulo e o `zylos-gateway dados` de verdade em pastas de teste, em Linux. aceite: no app do Windows, uma cópia automática com os bots dentro e a restauração deles numa pasta de ensaio.
