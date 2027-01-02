### 2027-01-02 — F106 (aprovada pelo Victor em 2027-01-02, 6 itens): documentos tratados como conteúdo de fora e Telegram sem prévia

Plano: `docs/PLANO-100.md`, seção F106.

- 106.1 ✅ Em `crates/zylos-ferramentas/src/documento_inteiro.rs`, `documentos.rs`, `leitura_office.rs`, `photoshop_indesign.rs`, `planilha.rs` e `crates/zylos-juridico-ferramentas/src/caso.rs`: o texto de PDF, Word, Excel, PowerPoint, Photoshop, InDesign, planilha e autos entra na cerca e passa pelo classificador, também quando um programa lê por dentro. Ler documento não conta como prova de que o bot agiu (`crates/zylos-agente/src/objetivo.rs`). Prova: `crates/zylos-agente/tests/documentos_de_fora.rs` e o gateway ligado com um modelo de mentira: o PDF e o Word com ordem saíram marcados, e os limpos não.
- 106.2 ✅ Em `apps/zylos-gateway/src/canais_api.rs`: um só lugar monta a mensagem, com a prévia desligada. Prova: `apps/zylos-gateway/tests/canais_api.rs` confere toda mensagem, e o gateway ligado a um Telegram de mentira mandou a mensagem sem prévia.
- 106.3 a 106.6 ⬜ não começaram.

Fica de fora: `arquivos.ler` (texto puro) segue só com as regras, para o bot que programa não gastar um modelo por arquivo lido.
