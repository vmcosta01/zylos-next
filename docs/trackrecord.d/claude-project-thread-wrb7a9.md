### 2026-12-28 — F32.9 e F33.12: pacote malicioso não entra e promoção ao núcleo por PR

- 🟡 **32.9** Integridade de skills e conectores MCP. Consulta ao OSV antes de importar skill, de
  gravar uma assimilação e de abrir conector por `npx`/`uvx` (`crates/zylos-ferramentas/src/osv.rs`,
  `mcp_pacote.rs`): aviso `MAL-*` barra; os outros avisos aparecem. A versão do pacote do conector
  fica fixada em `mcp-pacotes.json` e só muda com `zylos-cli mcp pacotes NOME --aceitar`. Skill
  importada que muda no disco para de carregar até ser importada de novo (`skills_lock.rs`).
  Testes: `osv::`, `mcp_pacote::`, `skills_lock::`, `skills_importar::`, todos com OSV e registros
  falsos. Limites: não confere os pacotes que o pacote puxa; git, pasta, registro particular e faixa
  de versão não dão para fixar; sem resposta do OSV segue com aviso, a menos que
  `ZYLOS_OSV_EXIGIR=1`. Falta: conector real no PC.
- 🟡 **33.12** Promoção ao núcleo por PR (`apps/zylos-gateway/src/promocao_nucleo.rs`): recebe o
  código-fonte do porte, roda autoteste e portão, procura segredo e dado pessoal, pede aprovação e só
  então abre um PR em rascunho. O teste `promovidos.rs` roda de novo o portão de cada plugin
  promovido, inclusive recompilado do código-fonte. Passos 5 e 6 no painel do cockpit. Falta: uma
  promoção de verdade, do painel ao PR.
