# F45.9 — `_index.md` por pasta, gerado do frontmatter, nunca editado à mão

Onde: `crates/zylos-documentos/src/indice_pasta.rs` (novo) + ação `zylos-cli documentos indice [PASTA] [--conferir]` em `apps/zylos-cli/src/documentos.rs` (já existe, com as ações links, proibidos e impressao).

- Para cada pasta (recursivo, pulando `catalogo::PASTAS_IGNORADAS` ou equivalente, `.git`, `target`, `node_modules`) que tenha pelo menos um `.md` além do `_index.md`: gera `_index.md` com cabeçalho fixo `<!-- gerado por zylos-cli documentos indice: não edite à mão -->`, título `# <nome da pasta>`, e uma linha por arquivo `.md` (ordem alfabética, sem o próprio `_index.md`): `- [<title do frontmatter ou primeiro # título ou nome>](<arquivo>) — <description do frontmatter, se houver>` + ` (rascunho)` se `status: stub`; e uma linha por subpasta com `_index.md`: `- [<sub>/](<sub>/_index.md)`.
- `gerar(raiz) -> Vec<(PathBuf, String)>` (puro), `aplicar(raiz) -> usize` (grava só os que mudaram; um `_index.md` editado à mão é sobrescrito), `conferir(raiz) -> Vec<PathBuf>` (os desatualizados; o `--conferir` sai com erro se houver, para CI).
- Testes com tempdir: gera para pasta com 2 notas e 1 subpasta; edição manual é sobrescrita por `aplicar`; `conferir` acusa índice velho e passa depois de `aplicar`; frontmatter com title/description usado; sem frontmatter usa o `#` título.
