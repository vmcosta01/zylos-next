# Registros de trilha por PR

Para evitar conflito em `docs/TRACKRECORD.md` (todo PR mexia no fim do mesmo arquivo),
cada frente agora escreve o seu registro num arquivo próprio:

```
docs/trackrecord.d/<número-do-PR>.md
```

Se o PR ainda não tem número, use o nome do branch (`docs/trackrecord.d/<branch>.md`)
e renomeie quando o PR abrir.

## Regras

- O arquivo segue o mesmo formato das entradas do TRACKRECORD: um título `### AAAA-MM-DD — <fase/item>: <resumo>`
  e os itens com o status (✅ / 🟡 / ❌) e a evidência (testes, medições).
- Não edite `docs/TRACKRECORD.md` direto no seu PR.
- Nada de segredos nem caminhos do PC pessoal: o repositório é público.

## Quem junta

A fila de merge junta os PRs em lotes. A cada lote ela copia os arquivos daqui para o fim
de `docs/TRACKRECORD.md`, na ordem do merge, e apaga os arquivos copiados no mesmo commit.
