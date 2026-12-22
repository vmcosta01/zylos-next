# Erros iguais em todo lugar (F60.12)

A mesma falha recebe o mesmo código fixo no HTTP do gateway, no MCP e no CLI. Junto dele
vem a informação de que vale ou não tentar de novo, e a versão do contrato. A lista fica em
`crates/zylos-contrato/src/erros.rs` e está na versão 1.

| Código | HTTP | MCP (JSON-RPC) | Tentar de novo |
|---|---|---|---|
| `pedido_invalido` | 400, 422 e outros 4xx | -32700, -32600, -32602 | não |
| `nao_autenticado` | 401 | | não |
| `sem_permissao` | 403 | | não |
| `nao_encontrado` | 404, 405, 410 | -32601, -32002 | não |
| `conflito` | 409, 412 | | não |
| `muito_grande` | 413 | | não |
| `limite_de_uso` | 429 | | sim |
| `interno` | 500 e outros | -32603 e outros | não |
| `indisponivel` | 502, 503 | | sim |
| `tempo_esgotado` | 408, 504 | | sim |

- **HTTP:** toda resposta de erro leva os cabeçalhos `x-zylos-erro`, `x-zylos-tentar-de-novo`
  (`sim` ou `nao`) e `x-zylos-contrato-erros`. Se o corpo é um objeto JSON, ele também ganha
  `codigo`, `tentar_de_novo` e `versao_contrato`. Um código que o próprio handler já tenha posto
  é mantido. Os outros corpos não mudam.
- **MCP:** `error.data` leva `codigo`, `tentar_de_novo` e `versao_contrato`.
- **CLI:** a linha de erro mostra o código e se vale repetir, por exemplo
  `Error (429) [limite_de_uso; pode tentar de novo]: ...`.

A versão do contrato só sobe quando um código muda de sentido ou é retirado. Um código novo
não muda a versão.
