Você escreve Rust para o crate `zylos-juridico` do projeto zylos (item F66.5, parte 2). Nomes e comentários em português do Brasil. Dependências disponíveis: serde, serde_json, regex, sha2 0.10, hex 0.4, thiserror, std (inclusive std::process::Command para chamar `git`).

Já existe (escrito em outra tarefa) o módulo `crate::acervo_ctresb` com esta API:
```rust
pub struct Dispositivo { pub artigo: String, pub texto: String, pub revogada: bool, pub versao_texto: Option<String>, pub fonte: Option<String>, pub caminho: Option<String>, pub linhas: Option<(usize, usize)>, pub sha256: Option<String> } // Serialize+Deserialize, campos opcionais com serde(default)
pub enum Recorte { Constituicao, Codigos, LeisFederais, Sumulas }
pub fn destino(caminho: &str, recortes: &[Recorte]) -> Option<(&'static str /*categoria*/, String /*id*/)>;
pub fn converter(caminho: &str, md: &str) -> Vec<(String /*id*/, Vec<Dispositivo>)>;
```

## Parte A — arquivo NOVO `crates/zylos-juridico/src/importar.rs` (inteiro)
Importa um clone local do ctresb/leis para a pasta do acervo (a que o `zylos citacoes` lê: `<acervo>/jsonl/<categoria>/<id>.jsonl`).
```rust
#[derive(Debug, thiserror::Error)] pub enum ErroImportar { #[error("...")] Io(#[from] std::io::Error), #[error("git: {0}")] Git(String) }
#[derive(Debug, Default, serde::Serialize)] pub struct Resumo { pub arquivos_lidos: usize, pub normas_escritas: usize, pub dispositivos: usize, pub commit: Option<String>, pub incremental: bool }
/// Importa. Se `<acervo>/ctresb-commit.txt` existe e o clone é git, só relê os .md que mudaram entre aquele commit e o HEAD (`git -C <clone> diff --name-only <antigo> HEAD`), mais as normas cujo arquivo jsonl não existe; senão percorre tudo. No fim grava o HEAD (`git -C <clone> rev-parse HEAD`) em ctresb-commit.txt e regrava `corpus-baseline.json` = {"normas": {"<id>": <quantos dispositivos>}} juntando o que já havia (só aumenta ou troca as normas regravadas).
pub fn importar(clone: &Path, acervo: &Path, recortes: &[Recorte]) -> Result<Resumo, ErroImportar>;
```
Regras: percorra o clone recursivamente (função própria com std::fs::read_dir, sem walkdir), pulando pastas que começam com "." ou "_" ; caminho relativo com "/" mesmo no Windows; só `.md`; use `destino` para decidir; uma norma pode vir de um arquivo só, então escreva cada `<id>.jsonl` inteiro (uma linha JSON por Dispositivo, com `serde_json::to_string`). Grave primeiro num arquivo `.tmp` e renomeie (escrita atômica). Clone sem git: importação completa, `commit: None`. Testes com tempfile (dev-dependency já existe): monta um clone falso com `constituicao.md` e `federal/leis-ordinarias/1990/lei-8078-1990-09-11.md` (cabeçalho YAML curto + dois artigos) e confere os jsonl e o baseline; um segundo teste sem git confere `incremental == false`.

## Parte B — edições em `crates/zylos-juridico/src/verificar.rs` (JSONL)
1. `LinhaJsonl` ganha `#[serde(default)] revogada: bool`, `#[serde(default)] versao_texto: Option<String>`, `#[serde(default)] fonte: Option<String>`, `#[serde(default)] caminho: Option<String>`, `#[serde(default)] linhas: Option<(usize, usize)>`, `#[serde(default)] sha256: Option<String>`.
2. `Acervo` ganha `meta: HashMap<String, MetaNorma>` (id → metadados) e `refs: HashMap<(String, String), Referencia>` ((id, chave) → referência). Novos tipos públicos:
```rust
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)] pub struct MetaNorma { pub revogada: bool, pub versao_texto: Option<String>, pub fonte: Option<String> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct Referencia { pub caminho: String, pub linhas: (usize, usize), pub sha256: String, #[serde(default, skip_serializing_if = "Option::is_none")] pub commit: Option<String> }
```
Em `absorver`, guarde a meta da norma (a primeira linha que tiver os campos) e a referência quando `caminho`, `linhas` e `sha256` vierem. Em `carregar`, leia `<pasta>/ctresb-commit.txt` (se existir, trim) e ponha em `commit` de todas as referências. Novos métodos: `pub fn meta(&self, id: &str) -> Option<&MetaNorma>` e `pub fn referencia(&self, id: &str, chave: &str) -> Option<&Referencia>`.
3. `Item` ganha `#[serde(skip_serializing_if = "Option::is_none")] pub referencia: Option<Referencia>`: preenchido quando o veredito é Confirmada e o acervo tem a referência (para artigo: a chave efetivamente achada entre as `variantes_milhar`; para súmula: a chave SUM-/SV-).
4. Rebaixar 🔴 para ⚠️ em `veredito_do_artigo`: antes de virar `Inexistente`, se a meta da norma diz `revogada == true` → ⚠️ "a norma <id> está marcada como revogada no acervo; conferir na fonte"; se `versao_texto` existe e não contém "vigente" nem "compilad" (sem caixa) → ⚠️ "o acervo guarda a redação \"<versao>\" de <id>, não o texto compilado vigente; conferir na fonte".
5. Testes novos no mod de testes do arquivo: (a) acervo com linha `{"artigo":"1","texto":"x","revogada":true}` e mais 100 verbetes de outra norma: citação do art. 999 dessa norma dá ⚠️ e não 🔴; (b) `versao_texto: "original"` também rebaixa; (c) confirmada traz referência com caminho/linhas/sha256 e o commit lido de ctresb-commit.txt (use tempfile).
Não quebre os testes atuais (padrões `Veredito::Confirmada { trecho }` continuam valendo; não mude o enum Veredito).

PROTOCOLO DE RESPOSTA (obrigatório): primeiro o arquivo novo importar.rs, cada linha começando com "¦ " e cada espaço de indentação inicial escrito como "·"; depois uma linha só com "=====EDICOES=====" e as edições de verificar.rs, uma por linha em JSONL {"arquivo":"crates/zylos-juridico/src/verificar.rs","antes":"<trecho exato atual e único>","depois":"<novo>"}. Nada além disso.

## crates/zylos-juridico/src/verificar.rs (linhas 1-360 atuais)
//! Confere cada citação contra o acervo de normas e dá o veredito.
//!
//! O acervo é uma pasta só de leitura: `jsonl/<categoria>/<norma>.jsonl` (ou o `.jsonl` solto em
//! `jsonl/`), uma linha por dispositivo com `{"artigo": "...", "texto": "..."}`. O id da norma é
//! o nome do arquivo. Opcional: `corpus-baseline.json` com `{"normas": {"<id>": <verbetes>}}`, a
//! contagem de quando a coleção estava completa.
//!
//! 🔴 afirma "a norma está aqui e o artigo não existe nela". Essa negativa só vale com a norma
//! completa, então perde o direito de acusar: acervo abaixo do piso, norma abaixo da linha de
//! base, edição datada (constituição estadual, lei orgânica), artigo na faixa da norma que esta
//! substituiu, e súmula (as compilações são parciais). Nesses casos o veredito é ⚠️.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::extrair::{extrair_citacoes, mencoes_nao_classificadas, primeiros, Citacao, Tipo};
use crate::normas::{
    antecessora, eh_edicao_datada, normalizar_artigo, numero_do_artigo, resolver_alias,
    variantes_milhar,
};

/// Abaixo disto o acervo está ausente ou vazio: nada vira 🔴.
pub const PISO_ACERVO: usize = 100;

/// Erro ao ler o acervo.
#[derive(Debug, thiserror::Error)]
pub enum ErroAcervo {
    #[error("não consegui ler o acervo: {0}")]
    Io(#[from] std::io::Error),
    #[error("linha {linha} de {arquivo} inválida: {motivo}")]
    Linha {
        arquivo: String,
        linha: usize,
        motivo: String,
    },
}

/// As normas do acervo: id → (chave do artigo → texto).
#[derive(Debug, Default, Clone)]
pub struct Acervo {
    normas: HashMap<String, HashMap<String, String>>,
    linha_de_base: HashMap<String, usize>,
    linhas_invalidas: Vec<(String, usize)>,
}

#[derive(Deserialize)]
struct LinhaJsonl {
    artigo: serde_json::Value,
    // Dispositivo sem texto (`null`) conta como ausente.
    texto: Option<String>,
}

#[derive(Deserialize)]
struct LinhaDeBase {
    #[serde(default)]
    normas: HashMap<String, usize>,
}

fn chave_do_acervo(artigo: &serde_json::Value) -> String {
    match artigo {
        serde_json::Value::String(s) => s.to_uppercase(),
        outro => outro.to_string().to_uppercase(),
    }
}

impl Acervo {
    /// Lê o acervo da pasta (só leitura). Pastas que começam com "." são descarte e ficam de
    /// fora. Linha que não é JSON válido não derruba a leitura: fica de fora e é contada em
    /// [`Acervo::linhas_invalidas`], para o relatório dizer que o acervo tem defeito.
    pub fn carregar(pasta: &Path) -> Result<Self, ErroAcervo> {
        let mut acervo = Self::default();
        for entrada in fs::read_dir(pasta.join("jsonl"))? {
            let entrada = entrada?;
            let caminho = entrada.path();
            let nome = entrada.file_name().to_string_lossy().into_owned();
            if nome.starts_with('.') {
                continue;
            }
            if entrada.file_type()?.is_dir() {
                for sub in fs::read_dir(&caminho)? {
                    let sub = sub?;
                    let nome_sub = sub.file_name().to_string_lossy().into_owned();
                    if let Some(id) = nome_sub.strip_suffix(".jsonl") {
                        acervo.absorver(&sub.path(), id, &nome_sub)?;
                    }
                }
            } else if let Some(id) = nome.strip_suffix(".jsonl") {
                acervo.absorver(&caminho, id, &nome)?;
            }
        }
        match fs::read_to_string(pasta.join("corpus-baseline.json")) {
            Ok(t) => {
                let base: LinhaDeBase =
                    serde_json::from_str(&t).map_err(|e| ErroAcervo::Linha {
                        arquivo: "corpus-baseline.json".into(),
                        linha: e.line(),
                        motivo: e.to_string(),
                    })?;
                acervo.linha_de_base = base.normas;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        Ok(acervo)
    }

    fn absorver(&mut self, arquivo: &Path, id: &str, nome: &str) -> Result<(), ErroAcervo> {
        let texto = fs::read_to_string(arquivo)?;
        let mut invalidas = Vec::new();
        let mapa = self.normas.entry(id.to_string()).or_default();
        for (i, ln) in texto.lines().enumerate() {
            if ln.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<LinhaJsonl>(ln) {
                Ok(LinhaJsonl {
                    artigo,
                    texto: Some(t),
                }) if !t.is_empty() => {
                    mapa.insert(chave_do_acervo(&artigo), t);
                }
                Ok(_) => {}
                Err(_) => invalidas.push((nome.to_string(), i + 1)),
            }
        }
        self.linhas_invalidas.extend(invalidas);
        Ok(())
    }

    /// As linhas do acervo que não são JSON válido: (arquivo, número da linha).
    pub fn linhas_invalidas(&self) -> &[(String, usize)] {
        &self.linhas_invalidas
    }

    /// Acervo montado na memória (testes, ou um acervo vindo de outro lugar).
    pub fn de_memoria(normas: Vec<(&str, Vec<(&str, &str)>)>) -> Self {
        let normas = normas
            .into_iter()
            .map(|(id, arts)| {
                let mapa = arts
                    .into_iter()
                    .map(|(a, t)| (a.to_uppercase(), t.to_string()))
                    .collect();
                (id.to_string(), mapa)
            })
            .collect();
        Self {
            normas,
            ..Self::default()
        }
    }

    /// Troca a linha de base (norma → verbetes de quando estava completa).
    pub fn com_linha_de_base(mut self, base: HashMap<String, usize>) -> Self {
        self.linha_de_base = base;
        self
    }

    /// Quantos dispositivos o acervo tem.
    pub fn total_verbetes(&self) -> usize {
        self.normas.values().map(HashMap::len).sum()
    }

    /// Quantas normas o acervo tem.
    pub fn total_normas(&self) -> usize {
        self.normas.len()
    }

    /// As normas abaixo da linha de base: (id, tem, esperado).
    pub fn abaixo_da_base(&self) -> Vec<(String, usize, usize)> {
        let mut v: Vec<_> = self
            .linha_de_base
            .iter()
            .filter_map(|(id, &esperado)| {
                let tem = self.normas.get(id).map_or(0, HashMap::len);
                (tem < esperado).then(|| (id.clone(), tem, esperado))
            })
            .collect();
        v.sort();
        v
    }

    /// Acervo abaixo do piso ou com alguma norma abaixo da linha de base.
    pub fn degradado(&self) -> bool {
        self.total_verbetes() < PISO_ACERVO || !self.abaixo_da_base().is_empty()
    }
}

/// O veredito de uma citação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Veredito {
    /// O dispositivo está no acervo. Não atesta que a frase ao redor diz o que ele diz.
    Confirmada { trecho: String },
    /// A norma está completa no acervo e o artigo não existe nela.
    Inexistente { motivo: String },
    /// Não dá para afirmar nem negar: conferir na fonte.
    ForaDoCorpus { motivo: String },
}

/// Uma citação e o seu veredito.
#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub citacao: Citacao,
    /// O id da norma no acervo, quando o nome foi reconhecido.
    pub norma_id: Option<String>,
    #[serde(flatten)]
    pub veredito: Veredito,
}

/// O resultado da conferência de um texto.
#[derive(Debug, Clone, Serialize)]
pub struct Relatorio {
    pub itens: Vec<Item>,
    pub confirmadas: usize,
    pub inexistentes: usize,
    pub fora: usize,
    /// Menções com cara de citação que o extrator não leu: não foram conferidas.
    pub nao_classificadas: Vec<String>,
    pub acervo_degradado: bool,
    pub verbetes: usize,
    pub normas: usize,
    /// Normas abaixo da linha de base: (id, tem, esperado).
    pub abaixo_da_base: Vec<(String, usize, usize)>,
    /// Linhas do acervo que não são JSON válido e ficaram de fora.
    pub linhas_invalidas: usize,
}

impl Relatorio {
    /// Alguma citação de artigo que não existe (o portão deve reprovar).
    pub fn tem_inexistente(&self) -> bool {
        self.inexistentes > 0
    }
}

fn fora(motivo: impl Into<String>) -> Veredito {
    Veredito::ForaDoCorpus {
        motivo: motivo.into(),
    }
}

fn veredito_da_sumula(c: &Citacao, acervo: &Acervo) -> Veredito {
    let num = c.artigo.as_deref().unwrap_or_default();
    let tribunal = c.norma.as_deref().unwrap_or_default();
    let (alvo, chave) = if c.vinculante {
        ("stf-sumulas-vinculantes-pdf", format!("SV-{num}"))
    } else if tribunal == "STJ" {
        ("stj-sumulas-anotadas", format!("SUM-{num}"))
    } else if tribunal == "TST" {
        ("tst-livro-completo", format!("SUM-{num}"))
    } else {
        return fora("súmula sem tribunal identificável (ou do STF e não vinculante)");
    };
    let mapa = acervo.normas.get(alvo);
    if let Some(t) = mapa.and_then(|m| m.get(&chave)) {
        return Veredito::Confirmada {
            trecho: primeiros(t, 220),
        };
    }
    // Compilação de súmulas é uma fotografia parcial: a ausência nunca acusa.
    let prefixo = chave.trim_end_matches(|c: char| c.is_ascii_digit());
    let teto = mapa
        .into_iter()
        .flat_map(HashMap::keys)
        .filter_map(|k| k.strip_prefix(prefixo)?.parse::<u64>().ok())
        .max();
    let teto = teto.map_or_else(|| "?".to_string(), |t| t.to_string());
    fora(format!(
        "{chave} não consta na compilação coletada (teto {prefixo}{teto}; pode ser recente, \
         cancelada ou fora da cobertura); conferir na fonte"
    ))
}

fn veredito_do_artigo(
    c: &Citacao,
    acervo: &Acervo,
    abaixo: &[(String, usize, usize)],
) -> (Option<String>, Veredito) {
    let bruto = c.norma.as_deref().unwrap_or_default();
    let Some(id) = resolver_alias(bruto) else {
        return (None, fora(format!("norma não reconhecida: \"{bruto}\"")));
    };
    let Some(mapa) = acervo.normas.get(&id) else {
        return (
            Some(id.clone()),
            fora(format!("norma reconhecida ({id}) mas fora do acervo")),
        );
    };
    let chave = normalizar_artigo(c.artigo.as_deref().unwrap_or_default());
    if let Some(t) = variantes_milhar(&chave).iter().find_map(|v| mapa.get(v)) {
        return (
            Some(id),
            Veredito::Confirmada {
                trecho: primeiros(t, 220),
            },
        );
    }
    let motivo = if eh_edicao_datada(&id) {
        Some(format!(
            "art. {chave} não consta na edição coletada de {id} (edição datada: pode ser emenda \
             recente ou trecho fora do PDF); conferir na fonte"
        ))
    } else if let Some((_, tem, esperado)) = abaixo.iter().find(|(n, _, _)| *n == id) {
        Some(format!(
            "a coleção de {id} está incompleta ({tem} de {esperado} verbetes da linha de base): \
             não sei dizer se o art. {chave} existe; conferir na fonte"
        ))
    } else if acervo.total_verbetes() < PISO_ACERVO {
        Some(format!(
            "acervo abaixo do piso ({} de {PISO_ACERVO} verbetes): sem acervo não há como \
             negar o art. {chave}; conferir na fonte",
            acervo.total_verbetes()
        ))
    } else if let Some(ant) = antecessora(&id) {
        let teto = mapa
            .keys()
            .filter_map(|k| numero_do_artigo(k))
            .max()
            .unwrap_or(0);
        let na_faixa = chave.contains('-')
            || numero_do_artigo(&chave)
                .is_some_and(|n| n.saturating_mul(10) <= teto.saturating_mul(12));
        na_faixa.then(|| {
            format!(
                "art. {chave} não consta na redação vigente de {id}, mas esta norma substituiu \
                 {ant}, cuja redação o acervo não guarda; conferir na fonte"
            )
        })
    } else {
        None
    };
    let veredito = match motivo {
        Some(m) => fora(m),
        None => Veredito::Inexistente {
            motivo: format!("art. {chave} não consta em {id} (redação vigente)"),
        },
    };
    (Some(id), veredito)
}

/// Confere todas as citações do texto contra o acervo.
pub fn verificar(texto: &str, acervo: &Acervo) -> Relatorio {
    let abaixo = acervo.abaixo_da_base();
    let citacoes = extrair_citacoes(texto);
    let nao_classificadas = mencoes_nao_classificadas(texto, &citacoes);
    let itens: Vec<Item> = citacoes
        .into_iter()
        .map(|c| {
            let (norma_id, veredito) = match c.tipo {
                Tipo::Generica => (
                    None,
                    fora("menção genérica, sem artigo específico; conferir na fonte"),
                ),
                Tipo::Sumula => (None, veredito_da_sumula(&c, acervo)),
                Tipo::Artigo => veredito_do_artigo(&c, acervo, &abaixo),
            };
            Item {
