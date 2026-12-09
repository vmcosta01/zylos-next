### 2026-12-09 — F28.8: aba de APIs por OpenAPI no cockpit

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
