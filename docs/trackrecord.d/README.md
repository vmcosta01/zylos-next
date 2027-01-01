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
- Três linhas dizem como foi feito, uma vez por arquivo. `cargo xtask trackrecord` avisa, sem
  reprovar, quando falta uma ou quando o revisor é quem escreveu:
  - `- escrito por:` o modelo que escreveu;
  - `- revisado por:` outro modelo, e quantos achados se confirmaram;
  - `- mordida:` o teste que falhou antes do conserto e a mensagem dele, ou por que não se aplica.
  Com partes de autores diferentes, repita o par escrito/revisado, uma vez por parte e na ordem.
- Não edite `docs/TRACKRECORD.md` direto no seu PR.
- Nada de segredos nem caminhos do PC pessoal: o repositório é público.

## Quem junta

A fila de merge junta os PRs em lotes. A cada lote ela copia os arquivos daqui para o fim
de `docs/TRACKRECORD.md`, na ordem do merge, e apaga os arquivos copiados no mesmo commit.
