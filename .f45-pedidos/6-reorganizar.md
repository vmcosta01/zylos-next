# F45.11 — reorganizar pastas com segurança

Onde: `crates/zylos-documentos/src/reorganizar.rs` (novo) + ações `zylos-cli documentos reorganizar propor <PLANO.toml>` e `... aplicar <PLANO.toml> --aprovado <HASH>`.

- Plano TOML: `[[mover]] de = "a/x.md" para = "b/X.md"` (também pastas inteiras).
- `inventario(raiz) -> Vec<Item{caminho, tamanho, sha256}>`; `propor(raiz, plano) -> Proposta { movimentos, links_a_atualizar: Vec<(arquivo, de, para)>, hash: String }` (o hash cobre plano + inventário: se algo mudou no disco, o hash muda e a aprovação não vale).
- `aplicar(raiz, plano, hash_aprovado)`: recusa se o hash não bate; COPIA para o destino (nunca move direto); confere contagem e sha256 de cada arquivo copiado; reescreve os links markdown relativos afetados (nos arquivos movidos e nos que apontam para eles); roda `links::conferir` e só então apaga as origens. Qualquer falha antes de apagar: remove as cópias e deixa tudo como estava.
- Troca só de maiúsculas (`a/x.md` → `a/X.md`), que no Windows/macOS é o mesmo arquivo: faça em dois passos via nome temporário.
- Testes: reorganização com 3 arquivos e links entre eles, sem perda (mesmos sha256) e sem link quebrado; hash errado recusa sem tocar em nada; falha simulada na cópia não apaga nada; troca de maiúsculas funciona.
