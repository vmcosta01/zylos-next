# API de sandbox

Sandboxes de vida longa para rodar código não confiável pela API, no estilo do
[vercel/sandbox](https://github.com/vercel/sandbox), mas na sua máquina e com o Docker que
você já tem (F25.1f). Cada sandbox é um contêiner que fica de pé entre comandos, com
arquivos, instantâneos, portas publicadas para pré-visualizar apps, tempo de vida e cota
por tenant. O motor fica em `crates/zylos-sandbox/src/sandboxes.rs` e as rotas em
`apps/zylos-gateway/src/sandboxes_api.rs`.

## Rotas

| Método e rota | O que faz |
| --- | --- |
| `POST /api/v1/sandboxes` | Cria. Corpo: `{imagem?, instantaneo?, rede?, portas?, cpus?, memoria_mb?, ttl_s?, env?}`. Responde `201` com `id`, `portas[].url` e `expira_em` |
| `GET /api/v1/sandboxes` | Os sandboxes do seu tenant |
| `GET /api/v1/sandboxes/:id` | Um sandbox |
| `POST /api/v1/sandboxes/:id/exec` | Roda `{comando, pasta?, env?, prazo_s?, segundo_plano?}` com `sh -lc`. Devolve `{codigo, stdout, stderr, ms, tempo_esgotado, segundo_plano}` |
| `PUT /api/v1/sandboxes/:id/arquivos?caminho=app.py` | Escreve o corpo no arquivo (caminho relativo vai para `/work`; até 50 MB) |
| `GET /api/v1/sandboxes/:id/arquivos?caminho=app.py` | Lê o arquivo |
| `POST /api/v1/sandboxes/:id/instantaneo` | Guarda o estado numa imagem; devolve `{instantaneo}` para criar outro igual |
| `POST /api/v1/sandboxes/:id/renovar` | `{ttl_s}`: estende o tempo de vida |
| `DELETE /api/v1/sandboxes/:id` | Apaga |

## Exemplo com curl

```bash
S=$(curl -s -X POST localhost:3000/api/v1/sandboxes -H 'content-type: application/json' \
  -d '{"imagem":"python:3.12-slim","portas":[8000]}')
ID=$(echo "$S" | jq -r .id); URL=$(echo "$S" | jq -r '.portas[0].url')
curl -s -X POST localhost:3000/api/v1/sandboxes/$ID/exec -H 'content-type: application/json' \
  -d '{"comando":"pip install flask"}'
curl -s -X PUT "localhost:3000/api/v1/sandboxes/$ID/arquivos?caminho=app.py" --data-binary @app.py
curl -s -X POST localhost:3000/api/v1/sandboxes/$ID/exec -H 'content-type: application/json' \
  -d '{"comando":"flask --app app run --host 0.0.0.0 --port 8000","segundo_plano":true}'
curl -s "$URL"            # a pré-visualização
curl -s -X DELETE localhost:3000/api/v1/sandboxes/$ID
```

## SDKs

- **Rust:** `zylos_sandbox::cliente::Cliente` (`crates/zylos-sandbox/src/cliente.rs`).
- **TypeScript:** `sdk/typescript/sandbox` (`@zylos/sandbox`), sem dependências, só `fetch`.

Os dois são clientes finos da API; a lógica fica no gateway.

## Segurança e limites

- **Imagens:** só as da lista `ZYLOS_SANDBOX_IMAGENS` (padrão `python:3.12-slim`,
  `node:22-slim`, `alpine:3.19`; a primeira é a padrão) e os instantâneos do próprio tenant
  (`zylos-instantaneo/<tenant>:...`).
- **Contêiner:** CPU (padrão 1, até 2), memória (padrão 512 MB, até 2 GB, sem swap), até 512
  processos, `no-new-privileges`, sem `NET_RAW` e `MKNOD`.
- **Rede:** ligada por padrão (para instalar pacotes, como no vercel/sandbox). `rede: false`
  deixa o contêiner sem rede nenhuma; portas publicadas exigem rede.
- **Portas:** publicadas só em `127.0.0.1`, numa porta livre do host. `ZYLOS_SANDBOX_HOST`
  troca o endereço que aparece na URL (quando há um proxy na frente).
- **Tempo de vida:** padrão 15 min, máximo `ZYLOS_SANDBOX_TTL_MAX_S` (padrão 2 h). O gateway
  apaga os vencidos a cada 30 s e, na partida, as sobras de um gateway que caiu.
- **Prazo de comando:** padrão 60 s, máximo 10 min; quem passa volta com `tempo_esgotado`.
- **Tenant:** o sandbox é de quem criou; outro tenant recebe 404. Criar, rodar e escrever
  pedem papel de dono, admin ou operador.
- **Cota:** `max_sandboxes` na cota do tenant (`PUT /api/v1/cotas/:tenant`,
  `ZYLOS_COTA_SANDBOXES` para todos), senão `ZYLOS_SANDBOX_MAX_POR_TENANT` (padrão 5).
- `ZYLOS_SANDBOX_API=0` desliga a API (503).

## Medida

`apps/zylos-gateway/tests/sandboxes_api.rs` cria o sandbox, instala um pacote do PyPI,
escreve um site, sobe `python -m http.server` em segundo plano e abre a URL de
pré-visualização, tudo pela API: **2,4 s** (0,4 s para criar) com a imagem já baixada, contra
o limite de 5 s do plano. No CI roda no job "Test Docker" com `ZYLOS_EXIGIR_DOCKER=1`.
