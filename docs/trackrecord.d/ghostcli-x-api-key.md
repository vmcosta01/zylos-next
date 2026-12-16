### 2026-12-16 — GhostCLI: chave em `x-api-key` no provedor de fábrica

Na rodada A/B da F52 no PC (2026-12-16), as 14 execuções com o provedor `ghostcli` de fábrica falharam na hora: a GhostCLI passou a responder 401 para `Authorization: Bearer` e 200 para a mesma chave em `x-api-key` (conferido com pedidos diretos nas duas rotas). Todo bot com `provedor = "ghostcli"` estava quebrado.

- Ficha de provedor ganha `chave_em_x_api_key` (opcional, padrão falso; vale também em `provedores.toml` de quem usa). A ficha `ghostcli` de fábrica liga a opção; as outras fichas OpenAI continuam com Bearer.
- `por_chave` recebe a ficha inteira (listagem, pergunta e conversa usam o mesmo caminho).
- Teste `ghostcli_manda_a_chave_em_x_api_key` (cabeçalho sensível, sem `Authorization`). `cargo test -p zylos-pensar` verde; clippy limpo.
- Aceite: um bot `provedor = "ghostcli"` volta a responder no PC (rodada real pendente).
