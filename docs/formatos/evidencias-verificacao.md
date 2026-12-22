# Como conferir o livro de evidências sem o zylos (F39.32)

O livro de evidências (`zylos-evidence-ledger`) pode ser exportado em JSONL, uma entrada
por linha. Qualquer programa consegue conferir cada entrada com sha256 e Ed25519, sem o
banco e sem o zylos. Os campos que importam são `sequence`, `payload`, `payload_hash`,
`previous_hash`, `entry_hash`, `signature` e `signer_public_key`.

## As três contas

1. **`payload_hash`** = `jcs1:` + sha256 (hex minúsculo) do `payload` escrito no JSON
   canônico da RFC 8785 (JCS): sem espaços, chaves dos objetos em ordem pelas unidades
   UTF-16 do nome, strings com só os escapes mínimos, números no formato do JavaScript
   (`1e+21`, `0.000001`, `-0` vira `0`).
   Entradas sem o prefixo `jcs1:` são do formato antigo (antes do F39.32): o hash é o
   sha256 do JSON como o `serde_json` do Rust escreve, que outras linguagens nem sempre
   reproduzem.
2. **`entry_hash`** = sha256 (hex) dos bytes de: o texto do `payload_hash` (com o prefixo),
   um byte `0x00`, o texto do `previous_hash`, um byte `0x00` e o `sequence` em 8 bytes
   little-endian.
3. **`signature`** = assinatura Ed25519 (hex) feita pela chave `signer_public_key` (hex)
   sobre os bytes do texto `entry_hash`.

O `previous_hash` da entrada 0 é `0` repetido 64 vezes. O de cada entrada seguinte é o
`entry_hash` da anterior; se uma entrada some do meio, essa ligação quebra.

## Exemplo em Python 3 (só biblioteca padrão)

Para os dois hashes, quando o `payload` só tem textos, inteiros, booleanos, `null`, listas
e objetos (o caso comum), o `json` do Python já dá o JSON canônico:

```python
import hashlib, json

def jcs(valor):
    # Vale para payloads sem números fracionários; com frações, use uma biblioteca JCS.
    return json.dumps(valor, ensure_ascii=False, separators=(",", ":"),
                      sort_keys=True).encode("utf-8")

def confere(e):
    ph = "jcs1:" + hashlib.sha256(jcs(e["payload"])).hexdigest()
    eh = hashlib.sha256(
        ph.encode() + b"\x00" + e["previous_hash"].encode() + b"\x00"
        + e["sequence"].to_bytes(8, "little")).hexdigest()
    return ph == e["payload_hash"] and eh == e["entry_hash"]

for linha in open("evidencias.jsonl", encoding="utf-8"):
    e = json.loads(linha)
    print(e["sequence"], "ok" if confere(e) else "FALHOU")
```

O `sort_keys` do Python ordena por ponto de código, que coincide com a ordem UTF-16 da RFC
exceto para caracteres fora do plano básico (emojis) misturados com caracteres entre
U+E000 e U+FFFF nas chaves. Para a assinatura, use `cryptography`
(`Ed25519PublicKey.from_public_bytes(...).verify(...)`) ou `pynacl`.

O binário `zylos-verificar` faz tudo isso, inclusive a assinatura e a troca de chaves.
