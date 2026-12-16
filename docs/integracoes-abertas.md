# Integrações abertas: HTTP, OpenAPI e Composio

Três jeitos de um bot usar uma API que não tem servidor MCP. Em todos, a chave fica no cofre e
o modelo só vê o nome dela.

## `http.ler` e `http.requisitar`

- `http.ler`: GET. Não pede aprovação.
- `http.requisitar`: POST, PUT, PATCH, DELETE (corpo `json`, `formulario` ou `texto`). Pede
  aprovação por padrão.

Segredo vai por nome: `{"Authorization": "Bearer {{cofre:GITHUB_TOKEN}}"}`. O zylos troca pelo
valor só na hora de mandar, depois do egress, e troca de volta se a resposta ecoar o valor.

```toml bot
# bot.toml
[ferramentas]
permitidas = ["http.*"]

[http]
hosts = ["api.github.com", "*.minhaempresa.com"]  # sem isto: qualquer host público, sem segredo
segredos = ["GITHUB_TOKEN"]                       # "*" = todos do cofre
```

Um segredo só vai para host de `hosts`, por HTTPS. Endereços internos são bloqueados (igual ao
`web.ler`; `ZYLOS_WEB_PERMITIR_PRIVADOS=1` libera). Redirecionamento não é seguido.

## Importar uma API por OpenAPI

```bash
# o que a especificação oferece
curl -X POST localhost:3000/api/v1/ferramentas/openapi/previa \
  -H 'content-type: application/json' -d '{"url": "https://exemplo.com/openapi.json"}'

# importar (escolha as operações se forem mais de 40)
curl -X POST localhost:3000/api/v1/ferramentas/openapi -H 'content-type: application/json' -d '{
  "nome": "loja", "url": "https://exemplo.com/openapi.json",
  "operacoes": ["listPets", "createPet"],
  "autenticacao": {"tipo": "cabecalho", "nome": "X-API-Key", "segredo": "LOJA_KEY"},
  "efeitos": {"createPet": "escrita_externa"}
}'
```

Cada operação vira `api.<nome>.<operationId>` (ex.: `api.loja.list_pets`). GET e HEAD são
leitura, DELETE é irreversível, o resto é escrita externa (pede aprovação); `efeitos` troca.
A autenticação pode ser `bearer`, `cabecalho` ou `consulta`, e o segredo só vai para o host da
API. Fica gravado em `~/.zylos/apis/<nome>.json` (`ZYLOS_APIS_DIR`). `GET` lista, `DELETE
/ferramentas/openapi/<nome>` apaga.

## Composio

Guarde `COMPOSIO_API_KEY` no cofre (Preferências → Cofre). Conecte os apps (OAuth) em
app.composio.dev. Depois:

```bash
curl localhost:3000/api/v1/integracoes/composio/contas
curl 'localhost:3000/api/v1/integracoes/composio/ferramentas?toolkit=github'
curl -X POST localhost:3000/api/v1/integracoes/composio/acoes \
  -H 'content-type: application/json' -d '{"slugs": ["GITHUB_LIST_ISSUES", "GITHUB_CREATE_ISSUE"]}'
```

As ações viram `composio.github_list_issues` etc. em cada execução de um tenant com a chave.
O efeito vem das marcas do Composio (`readOnlyHint`, `destructiveHint`) ou do verbo no nome, e
pode ser trocado com `efeitos`. Arquivo: `~/.zylos/composio.json` (`ZYLOS_COMPOSIO_ARQUIVO`).

## Testar

Todos respondem `{ok, status, latencia_ms, detalhe}`, sem a chave:

- `POST /api/v1/ferramentas/openapi/<nome>/testar` (a primeira GET sem parâmetro obrigatório,
  ou `{"operacao": "..."}`)
- `POST /api/v1/ferramentas/http/testar` `{"url": ..., "cabecalhos": {...}}`
- `POST /api/v1/integracoes/composio/testar`
