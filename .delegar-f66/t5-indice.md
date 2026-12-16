Você escreve Rust para o projeto zylos (item F66.6 "busca por texto no acervo e referência auditável"). Nomes e comentários em português do Brasil. Dependências do crate `zylos-juridico`: rusqlite 0.43 (feature bundled, com FTS5), serde, serde_json, sha2 0.10, hex 0.4, thiserror, std. A CLI (`apps/zylos-cli`) usa clap derive e anyhow.

O acervo é a pasta `<acervo>/jsonl/<categoria>/<id>.jsonl`, uma linha por dispositivo: `{"artigo","texto","revogada"?,"versao_texto"?,"fonte"?,"caminho"?,"linhas"?:[ini,fim],"sha256"?}`; `<acervo>/ctresb-commit.txt` guarda o commit do clone ctresb/leis de onde veio. Outra tarefa acrescenta em `crate::verificar`: `pub struct Referencia { pub caminho: String, pub linhas: (usize, usize), pub sha256: String, pub commit: Option<String> }` (Serialize/Deserialize/Clone/PartialEq) e `Item.referencia: Option<Referencia>` preenchido nas citações ✅.

## Parte A — arquivo NOVO `crates/zylos-juridico/src/indice.rs` (inteiro)
```rust
#[derive(Debug, thiserror::Error)] pub enum ErroIndice { Banco(#[from] rusqlite::Error), Io(#[from] std::io::Error) }
#[derive(Debug, Clone, Default)] pub struct Filtro { pub norma: Option<String>, pub categoria: Option<String>, pub so_vigentes: bool }
#[derive(Debug, Clone, serde::Serialize)] pub struct Achado { pub norma: String, pub categoria: String, pub artigo: String, pub trecho: String, pub revogada: bool, pub referencia: Option<crate::verificar::Referencia> }
pub struct Indice { db: rusqlite::Connection }
impl Indice {
  /// Abre (ou cria) `<acervo>/indice.sqlite`. Reconstrói quando algum .jsonl é mais novo que o banco ou quando não há banco.
  pub fn abrir(acervo: &Path) -> Result<Self, ErroIndice>;
  pub fn em_memoria_de(acervo: &Path) -> Result<Self, ErroIndice>; // para testes
  /// Busca FTS5 por artigo (bm25), até `limite`. A consulta do usuário vira termos entre aspas duplas unidos por espaço (nunca sintaxe FTS crua: aspas internas dobradas), para "dano moral" achar os dois termos. `trecho` = snippet(…, '[', ']', '…', 12).
  pub fn buscar(&self, consulta: &str, filtro: &Filtro, limite: usize) -> Result<Vec<Achado>, ErroIndice>;
  pub fn quantos(&self) -> Result<usize, ErroIndice>;
}
/// Confere uma referência contra o clone local do ctresb/leis: o arquivo existe, o SHA-256 do arquivo inteiro bate e as linhas existem. Se a referência tem commit e o clone é git, compara também com `git -C <clone> rev-parse HEAD` (commit diferente com hash igual ainda vale; hash diferente reprova). Devolve Ok(None) se tudo bate, Ok(Some(motivo)) se não.
pub fn conferir_referencia(clone: &Path, r: &crate::verificar::Referencia) -> Result<Option<String>, ErroIndice>;
```
Esquema: tabela `dispositivos(id INTEGER PRIMARY KEY, norma, categoria, artigo, texto, revogada INTEGER, caminho, linha_ini, linha_fim, sha256)` e `CREATE VIRTUAL TABLE busca USING fts5(texto, content='dispositivos', content_rowid='id', tokenize='unicode61 remove_diacritics 2')`; reconstruir = apagar e reinserir numa transação, depois `INSERT INTO busca(busca) VALUES('rebuild')`. Categoria = nome da subpasta (ou "" se o .jsonl está solto em jsonl/). Linhas inválidas são puladas. Testes com tempfile: acervo com 3 dispositivos; "dano moral" acha o certo; filtro por norma; so_vigentes tira revogada; consulta com aspas não quebra; conferir_referencia: hash certo → None, arquivo mudado → Some.

## Parte B — CLI `apps/zylos-cli/src/citacoes.rs` (arquivo atual abaixo). Edições em JSONL:
- `arquivo` vira `Option<String>` (sem ele, exige `--buscar` ou `--importar`).
- `#[arg(long)] buscar: Option<String>` → usa `Indice::abrir(&acervo)` e imprime os achados (`norma art. N — trecho` + `   └─ caminho:ini-fim` quando houver referência) ou JSON; sai 0.
- `#[arg(long)] norma: Option<String>`, `#[arg(long)] categoria: Option<String>`, `#[arg(long)] so_vigentes: bool`, `#[arg(long, default_value_t = 10)] limite: usize` (filtros do buscar).
- `#[arg(long)] importar: Option<PathBuf>` (clone do ctresb/leis) e `#[arg(long, value_delimiter = ',', default_value = "constituicao,codigos,sumulas")] recortes: Vec<String>` ("constituicao","codigos","federais","sumulas" → `zylos_juridico::acervo_ctresb::Recorte`; outro valor = erro) → chama `zylos_juridico::importar::importar(&clone, &acervo, &recortes)`, imprime o resumo e sai 0.
- `#[arg(long)] conferir_referencia: bool` e `#[arg(long, env = "ZYLOS_LEIS_CLONE")] clone: Option<PathBuf>`: depois de verificar o texto, para cada item com `referencia`, imprime `🔗 <citação> → <caminho>:<ini>-<fim> sha256 <12 primeiros> @<commit 10 primeiros>`; com `clone`, chama `conferir_referencia` e, se algum reprovar, imprime `❌ <citação>: <motivo>` e sai 1 (além do 1 por 🔴). Sem `clone`, só imprime as referências.
- O módulo: `pub mod indice;` e `pub mod importar;` e `pub mod acervo_ctresb;` em `crates/zylos-juridico/src/lib.rs` (a linha `pub mod extrair;` existe; acrescente depois dela, em ordem alfabética os três já podem estar lá — escreva a edição que acrescenta só `pub mod indice;` depois de `pub mod exner;`).

PROTOCOLO DE RESPOSTA (obrigatório): primeiro o arquivo novo indice.rs, cada linha começando com "¦ " e cada espaço de indentação inicial escrito como "·"; depois uma linha só com "=====EDICOES=====" e as edições, uma por linha em JSONL {"arquivo":"...","antes":"<trecho exato atual e único>","depois":"<novo>"}. Para citacoes.rs pode trocar o arquivo inteiro com "antes" = a primeira linha `//! \`zylos citacoes\`: confere as citações de lei de um texto contra o acervo local (F64.1).` e um bloco "depois" com o arquivo inteiro novo… NÃO: mande o citacoes.rs novo inteiro como uma segunda seção depois de uma linha "=====CITACOES=====", no mesmo protocolo "¦ "/"·". Ordem final: indice.rs, =====CITACOES=====, citacoes.rs, =====EDICOES=====, JSONL.

## apps/zylos-cli/src/citacoes.rs (atual)
//! `zylos citacoes`: confere as citações de lei de um texto contra o acervo local (F64.1).
//!
//! Sai com 1 quando alguma citação aponta artigo que não existe, para servir de portão antes de
//! mandar uma peça. Nada de rede nem de modelo; o acervo é só lido.

use std::io::Read;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Args;

#[derive(Args)]
pub struct ArgsCitacoes {
    /// O arquivo com o texto, ou `-` para ler da entrada padrão
    pub arquivo: String,
    /// Pasta do acervo de normas (a que tem `jsonl/`)
    #[arg(long, env = "ZYLOS_CORPUS_LEIS")]
    pub acervo: PathBuf,
}

/// Roda a conferência e devolve o código de saída (0 sem 🔴, 1 com 🔴).
pub fn rodar(a: ArgsCitacoes, json: bool) -> Result<i32> {
    let texto = if a.arquivo == "-" {
        let mut t = String::new();
        std::io::stdin()
            .read_to_string(&mut t)
            .context("lendo o texto da entrada padrão")?;
        t
    } else {
        std::fs::read_to_string(&a.arquivo).with_context(|| format!("lendo {}", a.arquivo))?
    };
    let acervo = zylos_juridico::Acervo::carregar(&a.acervo).context("lendo o acervo de normas")?;
    let r = zylos_juridico::verificar(&texto, &acervo);
    if json {
        println!("{}", serde_json::to_string(&r)?);
    } else {
        print!("{}", zylos_juridico::relatorio_texto(&r));
    }
    // Quem chama sai com `process::exit`, que não esvazia a saída padrão.
    std::io::Write::flush(&mut std::io::stdout())?;
    Ok(i32::from(r.tem_inexistente()))
}
## lib.rs (mods)
33:pub mod ato;
34:pub mod audiencia;
35:pub mod autos;
36:pub mod calendario;
37:pub mod caso;
38:pub mod cnj;
39:pub mod datajud;
40:pub mod djen;
41:pub mod exner;
42:pub mod extrair;
43:pub mod normas;
44:pub mod prova;
45:pub mod verificar;
46:pub mod voz;
