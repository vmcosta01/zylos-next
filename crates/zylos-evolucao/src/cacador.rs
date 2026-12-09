//! Trilha D, PR 2: o caçador noturno de falhas (D.3 a D.6, requisitos O1, O3, O4 e O7 do córtex).
//!
//! Toda noite um modelo (o caçador) lê um crate que tem testes e aponta falhas, cada uma com
//! um teste que a mostra. Um modelo de **outra família** (o juiz) confere cada achado. Regras:
//!
//! - **O1.** Juiz e caçador da mesma família: a caçada nem começa ([`ConfigCacada::validar`]).
//!   O juiz responde numa linha só, `VEREDITO-ACHADO: CONFIRMA <hash>` ou
//!   `VEREDITO-ACHADO: REFUTA <hash>`, presa ao hash do achado ([`ler_veredito`]). Achado mal
//!   formado cai sozinho, sem derrubar os outros ([`ler_achados`]). Só crates com testes
//!   ([`crates_com_testes`]). Noite sem caçada fica gravada como falha, com o motivo.
//! - **O3.** A mesma assinatura de erro duas vezes para a caçada ([`Repeticoes`]).
//! - **O4.** O relatório lista o que não rodou e por quê ([`NaoRodou`]), não só "deu certo".
//! - **O7.** O que o caçador afirma ("o arquivo existe", "a linha diz isso", "compila") é
//!   conferido no disco e com `cargo check` antes de gastar o juiz ([`conferir_afirmacoes`]).
//!
//! Achado confirmado vira uma proposta de PR rascunho em `estado/cacador/propostas/<hash>/`
//! (teste novo + explicação). Quem abre o PR é a trilha D (PR 3); aqui só se grava a proposta.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_agente::Cerebro;
use zylos_pensar::conversa::Mensagem;

use crate::evolucao::Pastas;

/// Pasta dos relatórios e propostas do caçador.
pub fn pasta_do_cacador(p: &Pastas) -> PathBuf {
    p.estado.join("cacador")
}

/// Família de um modelo, pelo id (`claude-sonnet-5-5` → `anthropic`, `z-ai/glm-5.3[1m]` →
/// `glm`). Id desconhecido devolve o próprio id sem prefixo de dono, em minúsculas.
pub fn familia_do_modelo(id: &str) -> String {
    let mut nome = id;
    if let Some(p) = nome.find('[') {
        nome = &nome[..p];
    }
    if let Some(p) = nome.rfind('/') {
        nome = &nome[p + 1..];
    }
    let nome = nome.trim().to_lowercase();
    let partes: Vec<&str> = nome.split(['-', '_', '.', ' ']).collect();
    let contem = |s: &str| partes.iter().any(|x| x.starts_with(s));
    let parte_comeca = |p: &str| partes.iter().any(|x| x.starts_with(p));
    let familia = if ["claude", "fable", "opus", "sonnet", "haiku"]
        .iter()
        .any(|s| contem(s))
    {
        "anthropic"
    } else if contem("gpt")
        || contem("astra")
        || partes
            .iter()
            .any(|x| ["o1", "o3", "o4"].iter().any(|o| x == o))
    {
        "openai"
    } else if contem("glm") {
        "glm"
    } else if contem("mimo") {
        "mimo"
    } else if contem("deepseek") {
        "deepseek"
    } else if contem("qwen") {
        "qwen"
    } else if partes.iter().any(|x| {
        x.strip_prefix("hy")
            .is_some_and(|r| r.chars().next().is_some_and(|c| c.is_ascii_digit()))
    }) {
        "hunyuan"
    } else if parte_comeca("gemini") {
        "google"
    } else if parte_comeca("llama") {
        "meta"
    } else if parte_comeca("mistral") {
        "mistral"
    } else {
        return nome;
    };
    familia.to_string()
}

/// Configuração de uma noite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigCacada {
    pub modelo_cacador: String,
    pub modelo_juiz: String,
    /// Quantos crates caçar por noite (os mais antigos sem caçada primeiro).
    pub crates_por_noite: usize,
    /// Quantos achados no máximo por crate vão ao juiz.
    pub achados_por_crate: usize,
}

impl Default for ConfigCacada {
    fn default() -> Self {
        Self {
            modelo_cacador: "claude-sonnet-5-5".into(),
            modelo_juiz: "gpt-6-astra".into(),
            crates_por_noite: 3,
            achados_por_crate: 5,
        }
    }
}

impl ConfigCacada {
    /// O1: recusa juiz da mesma família do caçador, e zeros em `crates_por_noite` ou
    /// `achados_por_crate`.
    pub fn validar(&self) -> Result<(), String> {
        if self.modelo_cacador.trim().is_empty() || self.modelo_juiz.trim().is_empty() {
            return Err("o modelo do caçador e o do juiz precisam estar preenchidos".into());
        }
        let fc = familia_do_modelo(&self.modelo_cacador);
        let fj = familia_do_modelo(&self.modelo_juiz);
        if fc == fj {
            return Err(format!(
                "juiz e caçador são da mesma família ({fc}): caçador {}, juiz {}; o juiz tem de \
                 ser de outra família",
                self.modelo_cacador, self.modelo_juiz
            ));
        }
        if self.crates_por_noite == 0 || self.achados_por_crate == 0 {
            return Err("crates_por_noite e achados_por_crate precisam ser maiores que 0".into());
        }
        Ok(())
    }
}

/// Crates da raiz do repositório (`crates/*` e `apps/*`) que têm testes: pasta `tests/` com
/// algum `.rs`, ou `#[test]`/`#[tokio::test]` em algum `.rs` de `src/`. Devolve caminhos
/// relativos (`crates/zylos-evolucao`), em ordem.
/// Lista os `.rs` de uma pasta, recursivo, com `/` como separador. Erro de leitura = vazio.
fn arquivos_rs(pasta: &Path, prefixo: &str, saida: &mut Vec<String>) {
    let entradas = match std::fs::read_dir(pasta) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let nome = match entrada.file_name().into_string() {
            Ok(n) => n,
            Err(_) => continue,
        };
        let relativo = if prefixo.is_empty() {
            nome.clone()
        } else {
            format!("{prefixo}/{nome}")
        };
        if caminho.is_dir() {
            arquivos_rs(&caminho, &relativo, saida);
        } else if relativo.ends_with(".rs") {
            saida.push(relativo);
        }
    }
}

/// Tem testes: `tests/` com algum `.rs`, ou algum `.rs` de `src/` com `#[test]` ou
/// `#[tokio::test]`.
fn crate_tem_testes(pasta: &Path) -> bool {
    let mut rs_de_tests = vec![];
    arquivos_rs(&pasta.join("tests"), "", &mut rs_de_tests);
    if !rs_de_tests.is_empty() {
        return true;
    }
    let mut rs_de_src = vec![];
    arquivos_rs(&pasta.join("src"), "", &mut rs_de_src);
    rs_de_src.iter().any(|rel| {
        std::fs::read_to_string(
            pasta
                .join("src")
                .join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)),
        )
        .map(|c| c.contains("#[test]") || c.contains("#[tokio::test]"))
        .unwrap_or(false)
    })
}

pub fn crates_com_testes(raiz: &Path) -> Vec<String> {
    let mut achados = vec![];
    for grupo in ["crates", "apps"] {
        let pasta_grupo = raiz.join(grupo);
        let entradas = match std::fs::read_dir(&pasta_grupo) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entrada in entradas.flatten() {
            let pasta = entrada.path();
            if !pasta.is_dir() || !pasta.join("Cargo.toml").is_file() {
                continue;
            }
            let nome = match entrada.file_name().into_string() {
                Ok(n) => n,
                Err(_) => continue,
            };
            let relativo = format!("{grupo}/{nome}");
            if crate_tem_testes(&pasta) {
                achados.push(relativo);
            }
        }
    }
    achados.sort();
    achados
}

/// Uma coisa que o caçador afirma e que dá para conferir sem modelo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Afirmacao {
    /// O arquivo (relativo à raiz) existe.
    ArquivoExiste { arquivo: String },
    /// A linha `linha` (a partir de 1) do arquivo contém `trecho`.
    LinhaContem {
        arquivo: String,
        linha: usize,
        trecho: String,
    },
    /// O crate compila (`cargo check -p <crate>`).
    Compila { crate_: String },
}

/// Um achado do caçador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achado {
    /// Caminho do crate (`crates/zylos-x`).
    pub crate_: String,
    pub arquivo: String,
    pub linha: usize,
    /// O que está errado, em uma ou duas frases.
    pub descricao: String,
    /// Um teste Rust novo que falha hoje e passa com a correção.
    pub teste: String,
    #[serde(default)]
    pub afirmacoes: Vec<Afirmacao>,
}

impl Achado {
    /// sha256 (hex, 64 caracteres) de crate, arquivo, linha, descrição e teste, separados por
    /// byte zero. As afirmações não entram.
    pub fn hash(&self) -> String {
        let mut h = Sha256::new();
        h.update(self.crate_.as_bytes());
        h.update([0u8]);
        h.update(self.arquivo.as_bytes());
        h.update([0u8]);
        h.update(self.linha.to_string().as_bytes());
        h.update([0u8]);
        h.update(self.descricao.as_bytes());
        h.update([0u8]);
        h.update(self.teste.as_bytes());
        hex::encode(h.finalize())
    }
}

/// Por que um item da resposta do caçador foi descartado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Descartado {
    /// Posição do item na lista (a partir de 0).
    pub posicao: usize,
    pub motivo: String,
}

/// Lê a resposta do caçador: uma lista JSON de achados, talvez dentro de um bloco ```json.
/// Cada item mal formado (JSON que não vira [`Achado`], campo de texto vazio, linha 0, crate
/// diferente de `crate_esperado`, arquivo fora do crate, teste sem `#[test]`) cai sozinho em
/// `Descartado`; os bons seguem. Resposta sem lista nenhuma = `Err`.
/// Extrai a lista JSON da resposta: conteúdo do primeiro bloco ```json ... ``` ou, na
/// falta dele, o trecho do primeiro '[' ao último ']'.
fn extrair_lista(texto: &str) -> Option<&str> {
    if let Some(inicio) = texto.find("```json") {
        let depois = &texto[inicio + 7..];
        if let Some(fim) = depois.find("```") {
            return Some(depois[..fim].trim());
        }
    }
    let ini = texto.find('[')?;
    let fim = texto.rfind(']')?;
    if fim < ini {
        return None;
    }
    Some(&texto[ini..=fim])
}

pub fn ler_achados(
    texto: &str,
    crate_esperado: &str,
) -> Result<(Vec<Achado>, Vec<Descartado>), String> {
    let lista = match extrair_lista(texto) {
        Some(l) if !l.is_empty() => l,
        _ => return Err("a resposta não contém uma lista JSON de achados".into()),
    };
    let valores: Vec<serde_json::Value> = serde_json::from_str(lista)
        .map_err(|e| format!("a resposta não é uma lista JSON válida: {e}"))?;
    let crate_norm = crate_esperado.trim_end_matches('/');
    let mut achados = Vec::new();
    let mut descartados = Vec::new();
    let mut vistos: Vec<String> = Vec::new();
    for (posicao, v) in valores.into_iter().enumerate() {
        match serde_json::from_value::<Achado>(v) {
            Err(e) => descartados.push(Descartado {
                posicao,
                motivo: format!("achado mal formado: {e}"),
            }),
            Ok(a) => {
                let motivo = if a.crate_.trim().is_empty() {
                    Some("crate_ vazio")
                } else if a.arquivo.trim().is_empty() {
                    Some("arquivo vazio")
                } else if a.descricao.trim().is_empty() {
                    Some("descrição vazia")
                } else if a.teste.trim().is_empty() {
                    Some("teste vazio")
                } else if a.linha == 0 {
                    Some("linha 0")
                } else if a.crate_.trim_end_matches('/') != crate_norm {
                    Some("crate diferente do esperado")
                } else if !a.arquivo.starts_with(&format!("{crate_norm}/")) {
                    Some("arquivo fora do crate")
                } else if a.arquivo.contains("..") {
                    Some("arquivo com ..")
                } else if !a.teste.contains("#[test]") && !a.teste.contains("#[tokio::test]") {
                    Some("teste sem #[test]")
                } else if vistos.contains(&a.hash()) {
                    Some("achado repetido")
                } else {
                    None
                };
                match motivo {
                    None => {
                        vistos.push(a.hash());
                        achados.push(a);
                    }
                    Some(m) => descartados.push(Descartado {
                        posicao,
                        motivo: m.into(),
                    }),
                }
            }
        }
    }
    Ok((achados, descartados))
}

/// O veredito do juiz sobre um achado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Veredito {
    Confirma,
    Refuta,
}

/// Lê o veredito: tem de haver **exatamente uma** linha que, sem espaços nas pontas, seja
/// `VEREDITO-ACHADO: CONFIRMA <hash>` ou `VEREDITO-ACHADO: REFUTA <hash>`, com `<hash>` igual
/// a `hash_esperado`. Zero linhas, duas ou mais, palavra diferente ou hash de outro achado =
/// `Err` com o motivo (o achado conta como sem veredito, nunca como confirmado).
pub fn ler_veredito(texto: &str, hash_esperado: &str) -> Result<Veredito, String> {
    const PREFIXO: &str = "VEREDITO-ACHADO";
    let esperado = hash_esperado.trim().to_ascii_lowercase();
    let mut achadas = 0usize;
    let mut veredito_unico = Veredito::Confirma;
    for bruta in texto.lines() {
        // Tira espaços das pontas, crases envolventes e marcadores de negrito ** nas pontas.
        let mut linha = bruta.trim();
        loop {
            match linha
                .strip_prefix('`')
                .and_then(|l| l.strip_suffix('`'))
                .map(str::trim)
            {
                Some(l) if !l.is_empty() => linha = l,
                _ => break,
            }
        }
        while let Some(l) = linha.strip_prefix("**").map(str::trim) {
            linha = l;
        }
        while let Some(l) = linha.strip_suffix("**").map(str::trim) {
            linha = l;
        }
        if !linha.starts_with(PREFIXO) {
            continue;
        }
        // Qualquer linha que começa com VEREDITO-ACHADO é linha de veredito; mal formada = Err.
        let resto = match linha
            .strip_prefix(PREFIXO)
            .and_then(|r| r.strip_prefix(':'))
        {
            Some(r) => r.trim(),
            None => {
                return Err(format!(
                    "linha de veredito mal formada (faltou ':' depois de {PREFIXO}): {linha}"
                ))
            }
        };
        let mut partes = resto.split_whitespace();
        let palavra = partes.next().unwrap_or("");
        let v = match palavra {
            "CONFIRMA" => Veredito::Confirma,
            "REFUTA" => Veredito::Refuta,
            _ => {
                return Err(format!(
                    "linha de veredito mal formada: palavra `{palavra}` não é CONFIRMA nem REFUTA"
                ))
            }
        };
        let hash = match partes.next() {
            Some(h) => h.trim().to_ascii_lowercase(),
            None => {
                return Err(format!(
                    "linha de veredito mal formada: faltou o hash depois de `{palavra}`"
                ))
            }
        };
        if partes.next().is_some() {
            return Err(format!(
                "linha de veredito mal formada: sobrou conteúdo depois do hash: {linha}"
            ));
        }
        if hash != esperado {
            return Err(format!(
                "o hash da linha de veredito ({hash}) não é o do achado esperado ({esperado})"
            ));
        }
        achadas += 1;
        veredito_unico = v;
        if achadas > 1 {
            return Err(format!(
                "mais de uma linha de veredito na resposta (pelo menos {achadas} linhas com {PREFIXO})"
            ));
        }
    }
    if achadas == 0 {
        return Err("nenhuma linha de veredito na resposta do juiz".into());
    }
    Ok(veredito_unico)
}

/// Quem roda `cargo check`. No teste, um falso.
pub trait Checador: Send + Sync {
    /// `Ok(())` se compila; `Err(saída)` se não.
    fn cargo_check(&self, raiz: &Path, crate_: &str) -> Result<(), String>;
}

/// O checador de verdade: `cargo check -p <nome do pacote> --quiet` na raiz.
pub struct CargoDeVerdade;

impl Checador for CargoDeVerdade {
    fn cargo_check(&self, raiz: &Path, crate_: &str) -> Result<(), String> {
        caminho_seguro(crate_).map_err(|e| format!("caminho recusado: {e}"))?;
        let toml_caminho = raiz.join(crate_).join("Cargo.toml");
        let texto = std::fs::read_to_string(&toml_caminho)
            .map_err(|e| format!("{}: {e}", toml_caminho.display()))?;
        let valor: toml::Value = texto
            .parse()
            .map_err(|e| format!("{}: {e}", toml_caminho.display()))?;
        let nome = valor
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
            .ok_or_else(|| format!("{}: [package] sem `name`", toml_caminho.display()))?
            .to_string();
        let saida = std::process::Command::new("cargo")
            .args(["check", "-p", &nome, "--quiet", "--message-format=short"])
            .current_dir(raiz)
            .output()
            .map_err(|e| format!("cargo check: {e}"))?;
        if saida.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&saida.stderr);
            let linhas: Vec<&str> = stderr.lines().collect();
            let inicio = linhas.len().saturating_sub(40);
            Err(linhas[inicio..].join("\n"))
        }
    }
}

/// O7: confere as afirmações do achado no disco e com o checador. Também confere sempre que
/// `achado.arquivo` existe e tem pelo menos `achado.linha` linhas. Caminho com `..` ou
/// absoluto é recusado. Devolve a primeira afirmação falsa como `Err`.
/// Caminho relativo seguro: sem "..", sem "\\", não absoluto (nem `/` nem letra de unidade).
fn caminho_seguro(c: &str) -> Result<(), String> {
    if c.starts_with('/') || c.starts_with('\\') || Path::new(c).is_absolute() {
        return Err(format!("caminho absoluto recusado: {c}"));
    }
    if c.contains('\\') {
        return Err(format!("caminho com \"\\\" recusado: {c}"));
    }
    if c.split('/').any(|p| p == "..") {
        return Err(format!("caminho com \"..\" recusado: {c}"));
    }
    let bytes = c.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        return Err(format!("caminho com letra de unidade recusado: {c}"));
    }
    Ok(())
}

/// O caminho real (links seguidos) de `arquivo`, recusado se sair da raiz ou não existir.
fn dentro_da_raiz(raiz: &Path, arquivo: &str) -> Result<PathBuf, String> {
    let c = raiz.join(arquivo);
    let real =
        std::fs::canonicalize(&c).map_err(|_| format!("o arquivo {} não existe", c.display()))?;
    let base = std::fs::canonicalize(raiz).map_err(|e| format!("{}: {e}", raiz.display()))?;
    if !real.starts_with(&base) {
        return Err(format!("caminho que escapa da raiz recusado: {arquivo}"));
    }
    Ok(real)
}

/// Lê o arquivo e devolve as linhas (sem o terminador).
fn linhas_de(raiz: &Path, arquivo: &str) -> Result<Vec<String>, String> {
    let c = dentro_da_raiz(raiz, arquivo)?;
    let texto = std::fs::read_to_string(&c)
        .map_err(|_| format!("afirmação falsa: o arquivo {} não existe", c.display()))?;
    Ok(texto.lines().map(|l| l.to_string()).collect())
}

pub fn conferir_afirmacoes(
    raiz: &Path,
    achado: &Achado,
    checador: &dyn Checador,
) -> Result<(), String> {
    caminho_seguro(&achado.arquivo).map_err(|e| format!("achado recusado: {e}"))?;
    let linhas = linhas_de(raiz, &achado.arquivo).map_err(|e| format!("afirmação falsa: {e}"))?;
    if linhas.len() < achado.linha {
        return Err(format!(
            "afirmação falsa: {} tem {} linhas, menos que a linha {} citada",
            achado.arquivo,
            linhas.len(),
            achado.linha
        ));
    }
    // Checador chamado no máximo uma vez por crate nesta chamada.
    let mut ja_checados: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for a in &achado.afirmacoes {
        match a {
            Afirmacao::ArquivoExiste { arquivo } => {
                caminho_seguro(arquivo)
                    .map_err(|e| format!("afirmação ArquivoExiste recusada: {e}"))?;
                let c = dentro_da_raiz(raiz, arquivo)
                    .map_err(|e| format!("afirmação ArquivoExiste falsa: {e}"))?;
                if !c.is_file() {
                    return Err(format!(
                        "afirmação ArquivoExiste falsa: {arquivo} não é um arquivo"
                    ));
                }
            }
            Afirmacao::LinhaContem {
                arquivo,
                linha,
                trecho,
            } => {
                caminho_seguro(arquivo)
                    .map_err(|e| format!("afirmação LinhaContem recusada: {e}"))?;
                if *linha == 0 {
                    return Err(format!(
                        "afirmação LinhaContem falsa: linha 0 não existe em {arquivo}"
                    ));
                }
                let ls = linhas_de(raiz, arquivo)
                    .map_err(|e| format!("afirmação LinhaContem falsa: {e}"))?;
                match ls.get(linha - 1) {
                    Some(l) => {
                        if !l.trim().contains(trecho.trim()) {
                            return Err(format!(
                                "afirmação LinhaContem falsa: a linha {linha} de {arquivo} não contém \"{trecho}\""
                            ));
                        }
                    }
                    None => {
                        return Err(format!(
                            "afirmação LinhaContem falsa: {arquivo} não tem a linha {linha}"
                        ));
                    }
                }
            }
            Afirmacao::Compila { crate_ } => {
                caminho_seguro(crate_).map_err(|e| format!("afirmação Compila recusada: {e}"))?;
                if ja_checados.insert(crate_.clone()) {
                    checador.cargo_check(raiz, crate_).map_err(|e| {
                        format!("afirmação Compila falsa: o crate {crate_} não compila: {e}")
                    })?;
                }
            }
        }
    }
    Ok(())
}

/// O3: guarda as assinaturas de erro da noite. A segunda vez da mesma assinatura manda parar.
#[derive(Debug, Default, Clone)]
pub struct Repeticoes {
    vistas: BTreeMap<String, u32>,
}

impl Repeticoes {
    /// Normaliza a mensagem (minúsculas, dígitos viram `#`, espaços juntados) e conta.
    /// Devolve `true` se a caçada deve parar (segunda vez da mesma assinatura).
    pub fn registrar(&mut self, erro: &str) -> bool {
        // Normaliza: minúsculas, dígitos viram `#`, espaços em branco juntados, cortado em 300.
        let mut normalizado = String::new();
        let mut ultimo_foi_espaco = true;
        let mut digitos = false;
        for c in erro.chars().flat_map(|c| c.to_lowercase()) {
            if c.is_whitespace() {
                if digitos {
                    normalizado.push('#');
                    digitos = false;
                }
                if !ultimo_foi_espaco && !normalizado.is_empty() {
                    normalizado.push(' ');
                    ultimo_foi_espaco = true;
                }
            } else if c.is_ascii_digit() {
                digitos = true;
                ultimo_foi_espaco = false;
            } else {
                if digitos {
                    normalizado.push('#');
                    digitos = false;
                }
                normalizado.push(c);
                ultimo_foi_espaco = false;
            }
        }
        if digitos {
            normalizado.push('#');
        }
        let normalizado = normalizado.trim_end().to_string();
        let normalizado = if normalizado.is_empty() {
            "(vazio)".to_string()
        } else {
            normalizado.chars().take(300).collect::<String>()
        };
        let contagem = self.vistas.entry(normalizado).or_insert(0);
        *contagem += 1;
        *contagem == 2
    }
}

/// Uma etapa que não rodou (O4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NaoRodou {
    /// `crate:<caminho>`, `juiz:<hash>`, `check:<crate>` etc.
    pub etapa: String,
    pub motivo: String,
}

/// Um achado e o que aconteceu com ele.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AchadoJulgado {
    pub hash: String,
    pub achado: Achado,
    /// `None` = sem veredito (juiz falhou ou respondeu fora do formato).
    pub veredito: Option<Veredito>,
}

/// O relatório de uma noite, gravado em `estado/cacador/<dia>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelatorioCacada {
    pub dia: NaiveDate,
    /// `false` = a noite não caçou; `motivo` diz por quê.
    pub cacou: bool,
    pub motivo: Option<String>,
    pub modelo_cacador: String,
    pub modelo_juiz: String,
    pub crates: Vec<String>,
    pub julgados: Vec<AchadoJulgado>,
    pub descartados: Vec<NaoRodou>,
    pub nao_rodou: Vec<NaoRodou>,
    /// A caçada parou por erro repetido (O3).
    pub parou_por_repeticao: bool,
}

impl RelatorioCacada {
    /// Relatório de noite sem caçada.
    pub fn sem_cacada(dia: NaiveDate, cfg: &ConfigCacada, motivo: impl Into<String>) -> Self {
        Self {
            dia,
            cacou: false,
            motivo: Some(motivo.into()),
            modelo_cacador: cfg.modelo_cacador.clone(),
            modelo_juiz: cfg.modelo_juiz.clone(),
            crates: vec![],
            julgados: vec![],
            descartados: vec![],
            nao_rodou: vec![],
            parou_por_repeticao: false,
        }
    }

    pub fn confirmados(&self) -> impl Iterator<Item = &AchadoJulgado> {
        self.julgados
            .iter()
            .filter(|j| j.veredito == Some(Veredito::Confirma))
    }

    /// Uma linha para o resumo diário. Noite sem caçada começa com "FALHA:".
    pub fn linha_de_resumo(&self) -> String {
        if !self.cacou {
            let motivo = self.motivo.as_deref().unwrap_or("sem motivo");
            return format!(
                "FALHA: o caçador não caçou na noite de {}: {motivo}",
                self.dia
            );
        }
        let n = self.crates.len();
        let c = self.confirmados().count();
        let r = self
            .julgados
            .iter()
            .filter(|j| j.veredito == Some(Veredito::Refuta))
            .count();
        let s = self
            .julgados
            .iter()
            .filter(|j| j.veredito.is_none())
            .count();
        let d = self.descartados.len();
        let mut linha = format!(
            "Caçador ({}): {n} crate(s), {c} achado(s) confirmado(s), {r} refutado(s), \
             {s} sem veredito, {d} descartado(s)",
            self.dia
        );
        if !self.nao_rodou.is_empty() {
            let k = self.nao_rodou.len();
            linha.push_str(&format!(" | não rodou: {k} etapa(s)"));
        }
        if self.parou_por_repeticao {
            linha.push_str(" | parou por erro repetido");
        }
        linha
    }
}

/// Grava o relatório em `estado/cacador/<dia>.json`.
pub fn gravar_relatorio(p: &Pastas, r: &RelatorioCacada) -> Result<PathBuf, String> {
    let pasta = pasta_do_cacador(p);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    let c = pasta.join(format!("{}.json", r.dia));
    let json = serde_json::to_string_pretty(r).map_err(|e| e.to_string())?;
    std::fs::write(&c, json).map_err(|e| format!("{}: {e}", c.display()))?;
    Ok(c)
}

/// Lê o relatório do dia; `None` se não há.
pub fn ler_relatorio(p: &Pastas, dia: NaiveDate) -> Option<RelatorioCacada> {
    let c = pasta_do_cacador(p).join(format!("{dia}.json"));
    serde_json::from_str(&std::fs::read_to_string(c).ok()?).ok()
}

/// Situação de uma noite para o resumo: sem relatório também é falha ("o caçador não rodou").
pub fn situacao_da_noite(p: &Pastas, dia: NaiveDate) -> String {
    match ler_relatorio(p, dia) {
        Some(r) => r.linha_de_resumo(),
        None => format!("FALHA: o caçador não rodou na noite de {dia} (nenhum relatório)"),
    }
}

/// Grava a proposta de PR de um achado confirmado em `estado/cacador/propostas/<hash>/`:
/// `achado.json` e `teste.rs`. Devolve a pasta.
pub fn gravar_proposta(p: &Pastas, j: &AchadoJulgado) -> Result<PathBuf, String> {
    let pasta = pasta_do_cacador(p).join("propostas").join(&j.hash);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    let json = serde_json::to_string_pretty(j).map_err(|e| e.to_string())?;
    std::fs::write(pasta.join("achado.json"), json).map_err(|e| e.to_string())?;
    std::fs::write(pasta.join("teste.rs"), &j.achado.teste).map_err(|e| e.to_string())?;
    Ok(pasta)
}

/// Instrução de sistema do caçador.
pub const SISTEMA_CACADOR: &str = "Você caça falhas reais em código Rust. Leia o crate abaixo e \
devolva SÓ uma lista JSON de achados. Cada achado: {\"crate_\": caminho do crate, \"arquivo\": \
caminho relativo à raiz do repositório, \"linha\": número, \"descricao\": o erro em uma ou duas \
frases, \"teste\": um teste Rust novo com #[test] que falha hoje e passa com a correção, \
\"afirmacoes\": [{\"tipo\":\"arquivo_existe\",\"arquivo\":...} | {\"tipo\":\"linha_contem\",\
\"arquivo\":...,\"linha\":n,\"trecho\":...} | {\"tipo\":\"compila\",\"crate_\":...}]}. \
Nada de estilo, nomes ou opinião: só comportamento errado que um teste mostra. Sem achado, \
devolva [].";

/// Instrução de sistema do juiz.
pub const SISTEMA_JUIZ: &str = "Você confere um achado de falha em código Rust. Leia o trecho e o \
teste. Pense o quanto precisar, mas termine com UMA linha exatamente assim: \
`VEREDITO-ACHADO: CONFIRMA <hash>` se o teste falha hoje por causa do erro descrito e o erro é \
real, ou `VEREDITO-ACHADO: REFUTA <hash>` se não. Use o hash dado. Nenhuma outra linha pode \
começar com VEREDITO-ACHADO.";

/// Texto que vai ao caçador: o código do crate (arquivos `.rs` de `src/`, com caminho e
/// número de linha), cortado em `limite` bytes.
pub fn texto_do_crate(raiz: &Path, crate_: &str, limite: usize) -> Result<String, String> {
    caminho_seguro(crate_).map_err(|e| format!("caminho recusado: {e}"))?;
    let src = raiz.join(crate_).join("src");
    if !src.is_dir() {
        return Err(format!("{crate_}: sem pasta src"));
    }
    let mut rels = vec![];
    arquivos_rs(&src, "", &mut rels);
    rels.sort();
    if rels.is_empty() {
        return Err(format!("{crate_}/src: nenhum arquivo .rs"));
    }
    let mut saida = String::new();
    for rel in &rels {
        let caminho = src.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
        let texto =
            std::fs::read_to_string(&caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
        let cabecalho = format!("=== {crate_}/src/{rel}\n");
        if saida.len() + cabecalho.len() > limite {
            saida.push_str(&format!("\n[... cortado em {limite} bytes]\n"));
            return Ok(saida);
        }
        saida.push_str(&cabecalho);
        for (n, linha) in texto.lines().enumerate() {
            let pedaco = format!("{:>5} | {linha}\n", n + 1);
            if saida.len() + pedaco.len() > limite {
                saida.push_str(&format!("\n[... cortado em {limite} bytes]\n"));
                return Ok(saida);
            }
            saida.push_str(&pedaco);
        }
    }
    Ok(saida)
}

/// Texto que vai ao juiz: hash, achado em JSON e as 40 linhas em volta de `achado.linha`.
pub fn texto_para_juiz(raiz: &Path, hash: &str, achado: &Achado) -> Result<String, String> {
    let json = serde_json::to_string_pretty(achado).map_err(|e| e.to_string())?;
    let linhas = linhas_de(raiz, &achado.arquivo)?;
    let a = achado.linha.saturating_sub(20).max(1);
    let b = (achado.linha + 20).min(linhas.len());
    let mut saida = format!(
        "HASH: {hash}\n\nACHADO:\n{json}\n\nTRECHO ({}, linhas {a}-{b}):\n",
        achado.arquivo
    );
    for n in a..=b {
        saida.push_str(&format!("{:>5} | {}\n", n, linhas[n - 1]));
    }
    Ok(saida)
}

/// Monta a lista de crates da noite: os de `ordem` que têm testes, na ordem de `ordem`,
/// depois os demais em ordem alfabética; cortado em `limite`.
fn selecionar_crates(ordem: &[String], com_testes: &[String], limite: usize) -> Vec<String> {
    let mut vistos = std::collections::BTreeSet::new();
    let mut escolhidos: Vec<String> = ordem
        .iter()
        .filter(|c| com_testes.contains(c) && vistos.insert(c.as_str()))
        .cloned()
        .collect();
    let mut demais: Vec<String> = com_testes
        .iter()
        .filter(|c| !ordem.contains(c))
        .cloned()
        .collect();
    demais.sort();
    escolhidos.extend(demais);
    escolhidos.truncate(limite);
    escolhidos
}

/// Uma noite de caçada. Nunca devolve erro: tudo vira relatório (gravado pelo chamador).
///
/// 1. `cfg.validar()`; falhou = `sem_cacada`.
/// 2. `crates_com_testes(raiz)`; nenhum = `sem_cacada`. Pega os `crates_por_noite` primeiros
///    de `ordem` (o chamador ordena pelos menos caçados).
/// 3. Para cada crate: `texto_do_crate` → caçador → `ler_achados`. Erro do modelo ou do texto
///    vai para `nao_rodou` e para [`Repeticoes`]; repetição = para tudo.
/// 4. Para cada achado (até `achados_por_crate`): `conferir_afirmacoes`; falsa = descartado
///    com motivo. Verdadeira = juiz → `ler_veredito`; erro = `veredito: None` e `nao_rodou`.
/// 5. `cacou = true` se pelo menos um crate foi lido pelo caçador sem erro.
pub async fn cacar(
    dia: NaiveDate,
    cfg: &ConfigCacada,
    raiz: &Path,
    ordem: &[String],
    cacador: &dyn Cerebro,
    juiz: &dyn Cerebro,
    checador: &dyn Checador,
) -> RelatorioCacada {
    if let Err(e) = cfg.validar() {
        return RelatorioCacada::sem_cacada(dia, cfg, e);
    }
    let com_testes = crates_com_testes(raiz);
    if com_testes.is_empty() {
        return RelatorioCacada::sem_cacada(dia, cfg, "nenhum crate com testes");
    }
    let selecionados = selecionar_crates(ordem, &com_testes, cfg.crates_por_noite);
    let mut r = RelatorioCacada {
        dia,
        cacou: false,
        motivo: None,
        modelo_cacador: cfg.modelo_cacador.clone(),
        modelo_juiz: cfg.modelo_juiz.clone(),
        crates: selecionados.clone(),
        julgados: vec![],
        descartados: vec![],
        nao_rodou: vec![],
        parou_por_repeticao: false,
    };
    let mut repeticoes = Repeticoes::default();
    let mut parou = false;
    let mut indice_parado: Option<usize> = None;
    for (indice, crate_) in selecionados.iter().enumerate() {
        let etapa = format!("crate:{crate_}");
        let texto = match texto_do_crate(raiz, crate_, 120_000) {
            Ok(t) => t,
            Err(e) => {
                if repeticoes.registrar(&e) {
                    parou = true;
                    indice_parado = Some(indice);
                }
                r.nao_rodou.push(NaoRodou { etapa, motivo: e });
                if parou {
                    break;
                }
                continue;
            }
        };
        let resposta = cacador
            .pensar(SISTEMA_CACADOR, &[Mensagem::usuario(texto)], &[])
            .await;
        let texto_resposta = match resposta {
            Ok(rc) => rc.texto(),
            Err(e) => {
                let motivo = format!("{e:?}");
                if repeticoes.registrar(&motivo) {
                    parou = true;
                    indice_parado = Some(indice);
                }
                r.nao_rodou.push(NaoRodou { etapa, motivo });
                if parou {
                    break;
                }
                continue;
            }
        };
        let (achados, descartados) = match ler_achados(&texto_resposta, crate_) {
            Ok(t) => t,
            Err(e) => {
                if repeticoes.registrar(&e) {
                    parou = true;
                    indice_parado = Some(indice);
                }
                r.nao_rodou.push(NaoRodou { etapa, motivo: e });
                if parou {
                    break;
                }
                continue;
            }
        };
        r.cacou = true;
        for d in descartados {
            r.descartados.push(NaoRodou {
                etapa: format!("achado:{crate_}#{}", d.posicao),
                motivo: d.motivo,
            });
        }
        for (posicao, _) in achados.iter().enumerate().skip(cfg.achados_por_crate) {
            r.nao_rodou.push(NaoRodou {
                etapa: format!("achado:{crate_}#{posicao}"),
                motivo: "limite de achados por crate".into(),
            });
        }
        let julgar: Vec<Achado> = achados.into_iter().take(cfg.achados_por_crate).collect();
        for (pos_j, a) in julgar.iter().enumerate() {
            let hash = a.hash();
            if let Err(e) = conferir_afirmacoes(raiz, a, checador) {
                r.descartados.push(NaoRodou {
                    etapa: format!("achado:{hash}"),
                    motivo: e,
                });
                continue;
            }
            let etapa_juiz = format!("juiz:{hash}");
            let texto_juiz = match texto_para_juiz(raiz, &hash, a) {
                Ok(t) => t,
                Err(e) => {
                    if repeticoes.registrar(&e) {
                        parou = true;
                        indice_parado = Some(indice);
                    }
                    r.nao_rodou.push(NaoRodou {
                        etapa: etapa_juiz,
                        motivo: e,
                    });
                    if parou {
                        for resto in julgar.iter().skip(pos_j + 1) {
                            r.nao_rodou.push(NaoRodou {
                                etapa: format!("achado:{}", resto.hash()),
                                motivo: "parou por erro repetido".into(),
                            });
                        }
                        break;
                    }
                    continue;
                }
            };
            let resposta_juiz = juiz
                .pensar(SISTEMA_JUIZ, &[Mensagem::usuario(texto_juiz)], &[])
                .await;
            let veredito = match resposta_juiz {
                Ok(rc) => match ler_veredito(&rc.texto(), &hash) {
                    Ok(v) => Some(v),
                    Err(e) => {
                        r.nao_rodou.push(NaoRodou {
                            etapa: etapa_juiz,
                            motivo: e,
                        });
                        None
                    }
                },
                Err(e) => {
                    let motivo = format!("{e:?}");
                    if repeticoes.registrar(&motivo) {
                        parou = true;
                        indice_parado = Some(indice);
                    }
                    r.nao_rodou.push(NaoRodou {
                        etapa: etapa_juiz,
                        motivo,
                    });
                    if parou {
                        for resto in julgar.iter().skip(pos_j + 1) {
                            r.nao_rodou.push(NaoRodou {
                                etapa: format!("achado:{}", resto.hash()),
                                motivo: "parou por erro repetido".into(),
                            });
                        }
                        break;
                    }
                    None
                }
            };
            r.julgados.push(AchadoJulgado {
                hash,
                achado: a.clone(),
                veredito,
            });
        }
        if parou {
            break;
        }
    }
    if parou {
        r.parou_por_repeticao = true;
        if let Some(i) = indice_parado {
            for c in selecionados.iter().skip(i + 1) {
                r.nao_rodou.push(NaoRodou {
                    etapa: format!("crate:{c}"),
                    motivo: "parou por erro repetido".into(),
                });
            }
        }
    }
    if !r.cacou {
        let motivo = r
            .nao_rodou
            .first()
            .map(|n| n.motivo.clone())
            .unwrap_or_else(|| "nenhum crate pôde ser caçado".into());
        r.motivo = Some(format!("nenhum crate caçado: {motivo}"));
    }
    r
}

#[cfg(test)]
mod testes_t1 {
    use super::*;

    fn cfg(c: &str, j: &str) -> ConfigCacada {
        ConfigCacada {
            modelo_cacador: c.into(),
            modelo_juiz: j.into(),
            ..Default::default()
        }
    }

    #[test]
    fn mesma_familia_e_recusada() {
        let e = cfg("claude-sonnet-5-5", "claude-fable-5.2")
            .validar()
            .unwrap_err();
        assert!(e.contains("anthropic"), "{e}");
        assert!(cfg("claude-sonnet-5-5", "gpt-6-astra").validar().is_ok());
        assert!(cfg("z-ai/glm-5.3[1m]", "zai-org/GLM-5.3-Flash")
            .validar()
            .is_err());
    }

    #[test]
    fn familias() {
        for (id, f) in [
            ("z-ai/glm-5.3[1m]", "glm"),
            ("XiaomiMiMo/MiMo-V2.6-Pro[1m]", "mimo"),
            ("deepseek-ai/DeepSeek-V4.1-Flash-1017", "deepseek"),
            ("tencent/Hy4-preview", "hunyuan"),
            ("gpt-6-astra", "openai"),
            ("o3-mini", "openai"),
            ("claude-fable-5.2[1m]", "anthropic"),
            ("modelo-x", "modelo-x"),
            ("Dono/Modelo-Y[1m]", "modelo-y"),
            ("hyper-1", "hyper-1"),
            ("foo-o3bar", "foo-o3bar"),
        ] {
            assert_eq!(familia_do_modelo(id), f, "{id}");
        }
    }

    #[test]
    fn zeros_e_vazios_recusados() {
        let c = ConfigCacada {
            crates_por_noite: 0,
            ..Default::default()
        };
        assert!(c.validar().is_err());
        let c = ConfigCacada {
            achados_por_crate: 0,
            ..Default::default()
        };
        assert!(c.validar().is_err());
        assert!(cfg("", "gpt-6-astra").validar().is_err());
        assert!(ConfigCacada::default().validar().is_ok());
    }
}

#[cfg(test)]
mod testes_t2 {
    use super::*;

    const HASH: &str = "a1b2c3d4e5f6a7b8a1b2c3d4e5f6a7b8a1b2c3d4e5f6a7b8a1b2c3d4e5f6a7b8";

    #[test]
    fn confirma() {
        let v = ler_veredito(&format!("VEREDITO-ACHADO: CONFIRMA {HASH}"), HASH).unwrap();
        assert_eq!(v, Veredito::Confirma);
    }

    #[test]
    fn refuta() {
        let v = ler_veredito(&format!("VEREDITO-ACHADO: REFUTA {HASH}"), HASH).unwrap();
        assert_eq!(v, Veredito::Refuta);
    }

    #[test]
    fn sem_linha() {
        let e = ler_veredito("pensei muito e o teste falha mesmo.", HASH).unwrap_err();
        assert!(e.contains("nenhuma linha de veredito"), "{e}");
    }

    #[test]
    fn duas_linhas_mesmo_iguais() {
        let l = format!("VEREDITO-ACHADO: CONFIRMA {HASH}");
        let texto = format!("{l}\n\n{l}");
        let e = ler_veredito(&texto, HASH).unwrap_err();
        assert!(e.contains("mais de uma"), "{e}");
    }

    #[test]
    fn hash_errado() {
        let texto = "VEREDITO-ACHADO: CONFIRMA ffff0000eeee1111dddd2222cccc3333bbbb4444aaaa5555cccc6666dddd7777";
        let e = ler_veredito(texto, HASH).unwrap_err();
        assert!(e.contains("não é o do achado esperado"), "{e}");
    }

    #[test]
    fn palavra_talvez() {
        let texto = format!("VEREDITO-ACHADO: TALVEZ {HASH}");
        let e = ler_veredito(&texto, HASH).unwrap_err();
        assert!(e.contains("TALVEZ"), "{e}");
    }

    #[test]
    fn linha_com_crases() {
        let texto = format!("`VEREDITO-ACHADO: CONFIRMA {HASH}`");
        let v = ler_veredito(&texto, HASH).unwrap();
        assert_eq!(v, Veredito::Confirma);
    }

    #[test]
    fn raciocinio_longo_antes_da_linha() {
        let texto = format!(
            "Vamos analisar...\n- o teste falha\n- por causa do índice\n\nVEREDITO-ACHADO: REFUTA {HASH}"
        );
        let v = ler_veredito(&texto, HASH).unwrap();
        assert_eq!(v, Veredito::Refuta);
    }

    #[test]
    fn linha_sem_hash() {
        let e = ler_veredito("VEREDITO-ACHADO: CONFIRMA", HASH).unwrap_err();
        assert!(e.contains("mal formada"), "{e}");
    }

    #[test]
    fn hash_em_maiusculas_aceito() {
        let texto = format!("VEREDITO-ACHADO: CONFIRMA {}", HASH.to_ascii_uppercase());
        let v = ler_veredito(&texto, HASH).unwrap();
        assert_eq!(v, Veredito::Confirma);
    }

    #[test]
    fn linha_invalida_mesmo_com_outra_valida() {
        let texto = format!("VEREDITO-ACHADO: TALVEZ {HASH}\nVEREDITO-ACHADO: CONFIRMA {HASH}");
        let e = ler_veredito(&texto, HASH).unwrap_err();
        assert!(e.contains("mal formada"), "{e}");
    }

    #[test]
    fn negrito_nas_pontas() {
        let texto = format!("**VEREDITO-ACHADO: CONFIRMA {HASH}**");
        let v = ler_veredito(&texto, HASH).unwrap();
        assert_eq!(v, Veredito::Confirma);
    }
}

#[cfg(test)]
mod testes_t3 {
    use super::*;

    fn achado_bom(linha: usize) -> Achado {
        Achado {
            crate_: "crates/zylos-x".into(),
            arquivo: "crates/zylos-x/src/lib.rs".into(),
            linha,
            descricao: "erro real".into(),
            teste: "#[test]\nfn mostra() { assert!(false); }".into(),
            afirmacoes: vec![Afirmacao::ArquivoExiste {
                arquivo: "crates/zylos-x/src/lib.rs".into(),
            }],
        }
    }

    fn json_do(a: &Achado) -> String {
        serde_json::to_string(a).unwrap()
    }

    #[test]
    fn lista_boa_com_dois_achados() {
        let t = format!("[{}, {}]", json_do(&achado_bom(3)), json_do(&achado_bom(7)));
        let (achados, desc) = ler_achados(&t, "crates/zylos-x").unwrap();
        assert_eq!(achados.len(), 2);
        assert!(desc.is_empty());
    }

    #[test]
    fn mal_formado_vira_descartado_o_bom_segue() {
        let t = format!("[{}, {}]", json_do(&achado_bom(3)), "{\"crate_\": 42}");
        let (achados, desc) = ler_achados(&t, "crates/zylos-x").unwrap();
        assert_eq!(achados.len(), 1);
        assert_eq!(desc.len(), 1);
        assert_eq!(desc[0].posicao, 1);
    }

    #[test]
    fn bloco_json_e_usado() {
        let t = format!("```json\n[{}]\n```", json_do(&achado_bom(3)));
        let (achados, _) = ler_achados(&t, "crates/zylos-x").unwrap();
        assert_eq!(achados.len(), 1);
    }

    #[test]
    fn resposta_sem_lista_e_erro() {
        assert!(ler_achados("nada aqui", "crates/zylos-x").is_err());
        assert!(ler_achados("[sem fechar", "crates/zylos-x").is_err());
        assert!(ler_achados("{\"a\": 1}", "crates/zylos-x").is_err());
    }

    #[test]
    fn crate_errado_descartado() {
        let mut a = achado_bom(3);
        a.crate_ = "crates/outro".into();
        let (_, desc) = ler_achados(&format!("[{}]", json_do(&a)), "crates/zylos-x").unwrap();
        assert_eq!(desc[0].motivo, "crate diferente do esperado");
        // crate com barra final no esperado também passa na comparação
        let (_, desc2) =
            ler_achados(&format!("[{}]", json_do(&achado_bom(3))), "crates/zylos-x/").unwrap();
        assert!(desc2.is_empty());
    }

    #[test]
    fn arquivo_fora_do_crate_descartado() {
        let mut a = achado_bom(3);
        a.arquivo = "apps/y/src/main.rs".into();
        let (_, desc) = ler_achados(&format!("[{}]", json_do(&a)), "crates/zylos-x").unwrap();
        assert_eq!(desc[0].motivo, "arquivo fora do crate");
    }

    #[test]
    fn teste_sem_atributo_descartado() {
        let mut a = achado_bom(3);
        a.teste = "fn mostra() {}".into();
        let (_, desc) = ler_achados(&format!("[{}]", json_do(&a)), "crates/zylos-x").unwrap();
        assert_eq!(desc[0].motivo, "teste sem #[test]");
    }

    #[test]
    fn linha_zero_e_campo_vazio_descartados() {
        let mut a = achado_bom(0);
        let (_, d1) = ler_achados(&format!("[{}]", json_do(&a)), "crates/zylos-x").unwrap();
        assert_eq!(d1[0].motivo, "linha 0");
        a = achado_bom(3);
        a.descricao = "  ".into();
        let (_, d2) = ler_achados(&format!("[{}]", json_do(&a)), "crates/zylos-x").unwrap();
        assert_eq!(d2[0].motivo, "descrição vazia");
    }

    #[test]
    fn hash_estavel_e_de_64_caracteres() {
        let a = achado_bom(3);
        let h1 = a.hash();
        let h2 = a.hash();
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
        assert!(h1
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }

    #[test]
    fn hash_muda_se_a_linha_muda() {
        let a1 = achado_bom(3);
        let a2 = achado_bom(4);
        assert_ne!(a1.hash(), a2.hash());
    }

    #[test]
    fn afirmacoes_nao_mudam_o_hash() {
        let mut a = achado_bom(3);
        let h1 = a.hash();
        a.afirmacoes.push(Afirmacao::Compila {
            crate_: "crates/zylos-x".into(),
        });
        a.afirmacoes.clear();
        assert_eq!(h1, a.hash());
    }

    #[test]
    fn duplicado_e_descartado() {
        let t = format!("[{}, {}]", json_do(&achado_bom(3)), json_do(&achado_bom(3)));
        let (achados, desc) = ler_achados(&t, "crates/zylos-x").unwrap();
        assert_eq!(achados.len(), 1);
        assert_eq!(desc.len(), 1);
        assert_eq!(desc[0].posicao, 1);
        assert_eq!(desc[0].motivo, "achado repetido");
    }
}

#[cfg(test)]
mod testes_t4 {
    use super::*;
    use std::sync::Mutex;

    /// Checador falso: registra os crates pedidos e devolve Ok ou Err conforme `falha`.
    struct ChecadorFalso {
        chamadas: Mutex<Vec<String>>,
        falha: bool,
    }

    impl ChecadorFalso {
        fn novo(falha: bool) -> Self {
            Self {
                chamadas: Mutex::new(Vec::new()),
                falha,
            }
        }
    }

    impl Checador for ChecadorFalso {
        fn cargo_check(&self, _raiz: &Path, crate_: &str) -> Result<(), String> {
            self.chamadas
                .lock()
                .expect("mutex envenenado")
                .push(crate_.to_string());
            if self.falha {
                Err("erro de compilação inventado".to_string())
            } else {
                Ok(())
            }
        }
    }

    fn achado_base(arquivo: &str, linha: usize) -> Achado {
        Achado {
            crate_: "crates/x".into(),
            arquivo: arquivo.into(),
            linha,
            descricao: "falha inventada".into(),
            teste: "#[test] fn t() {}".into(),
            afirmacoes: vec![],
        }
    }

    #[test]
    fn arquivo_existe_ok() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::write(tmp.path().join("a.rs"), "linha um\n").expect("write");
        let a = achado_base("a.rs", 1);
        let falso = ChecadorFalso::novo(false);
        assert!(conferir_afirmacoes(tmp.path(), &a, &falso).is_ok());
    }

    #[test]
    fn arquivo_some_erro() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let a = achado_base("a.rs", 1);
        let falso = ChecadorFalso::novo(false);
        let r = conferir_afirmacoes(tmp.path(), &a, &falso);
        assert!(r.is_err());
        assert!(r.expect_err("err").contains("não existe"));
    }

    #[test]
    fn linha_alem_do_fim_erro() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::write(tmp.path().join("a.rs"), "só uma\n").expect("write");
        let a = achado_base("a.rs", 5);
        let falso = ChecadorFalso::novo(false);
        assert!(conferir_afirmacoes(tmp.path(), &a, &falso).is_err());
    }

    #[test]
    fn linha_contem_certo_e_errado() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::write(tmp.path().join("a.rs"), "  let x = 42;\n").expect("write");
        let falso = ChecadorFalso::novo(false);
        let bom = Achado {
            afirmacoes: vec![Afirmacao::LinhaContem {
                arquivo: "a.rs".into(),
                linha: 1,
                trecho: "x = 42".into(),
            }],
            ..achado_base("a.rs", 1)
        };
        assert!(conferir_afirmacoes(tmp.path(), &bom, &falso).is_ok());
        let ruim = Achado {
            afirmacoes: vec![Afirmacao::LinhaContem {
                arquivo: "a.rs".into(),
                linha: 1,
                trecho: "x = 43".into(),
            }],
            ..achado_base("a.rs", 1)
        };
        let r = conferir_afirmacoes(tmp.path(), &ruim, &falso);
        assert!(r.is_err());
        assert!(r.expect_err("err").contains("LinhaContem"));
    }

    #[test]
    fn linha_inexistente_na_linha_contem_e_falsa() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::write(tmp.path().join("a.rs"), "um\n").expect("write");
        let falso = ChecadorFalso::novo(false);
        let a = Achado {
            afirmacoes: vec![Afirmacao::LinhaContem {
                arquivo: "a.rs".into(),
                linha: 9,
                trecho: "um".into(),
            }],
            ..achado_base("a.rs", 1)
        };
        assert!(conferir_afirmacoes(tmp.path(), &a, &falso).is_err());
    }

    #[test]
    fn compila_falso_err_propaga() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::write(tmp.path().join("a.rs"), "x\n").expect("write");
        let falso = ChecadorFalso::novo(true);
        let a = Achado {
            afirmacoes: vec![Afirmacao::Compila {
                crate_: "crates/x".into(),
            }],
            ..achado_base("a.rs", 1)
        };
        let r = conferir_afirmacoes(tmp.path(), &a, &falso);
        assert!(r.is_err());
        assert!(r.expect_err("err").contains("Compila"));
    }

    #[test]
    fn caminho_com_dois_pontos_recusado() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let a = achado_base("../fora.rs", 1);
        let falso = ChecadorFalso::novo(false);
        let r = conferir_afirmacoes(tmp.path(), &a, &falso);
        assert!(r.is_err());
        assert!(r.expect_err("err").contains(".."));
    }

    #[test]
    fn caminho_absoluto_recusado() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let a = achado_base("/etc/passwd", 1);
        let falso = ChecadorFalso::novo(false);
        assert!(conferir_afirmacoes(tmp.path(), &a, &falso).is_err());
    }

    #[test]
    fn duas_afirmacoes_compila_do_mesmo_crate_chama_uma_vez() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::write(tmp.path().join("a.rs"), "x\n").expect("write");
        let falso = ChecadorFalso::novo(false);
        let a = Achado {
            afirmacoes: vec![
                Afirmacao::Compila {
                    crate_: "crates/x".into(),
                },
                Afirmacao::Compila {
                    crate_: "crates/x".into(),
                },
            ],
            ..achado_base("a.rs", 1)
        };
        assert!(conferir_afirmacoes(tmp.path(), &a, &falso).is_ok());
        assert_eq!(falso.chamadas.lock().expect("mutex envenenado").len(), 1);
    }
}

#[cfg(test)]
mod testes_t5 {
    use super::*;

    #[test]
    fn lista_crates_com_testes_em_ordem() {
        let tmp = tempfile::tempdir().unwrap();
        let raiz = tmp.path();
        std::fs::create_dir_all(raiz.join("crates/a/tests")).unwrap();
        std::fs::write(raiz.join("crates/a/Cargo.toml"), "[package]\n").unwrap();
        std::fs::write(raiz.join("crates/a/tests/x.rs"), "#[test]\nfn t() {}\n").unwrap();
        std::fs::create_dir_all(raiz.join("crates/b/src")).unwrap();
        std::fs::write(raiz.join("crates/b/Cargo.toml"), "[package]\n").unwrap();
        std::fs::write(raiz.join("crates/b/src/lib.rs"), "#[test]\nfn t() {}\n").unwrap();
        std::fs::create_dir_all(raiz.join("crates/c/src")).unwrap();
        std::fs::write(raiz.join("crates/c/Cargo.toml"), "[package]\n").unwrap();
        std::fs::write(raiz.join("crates/c/src/lib.rs"), "fn nada() {}\n").unwrap();
        std::fs::create_dir_all(raiz.join("apps/d/src")).unwrap();
        std::fs::write(raiz.join("apps/d/Cargo.toml"), "[package]\n").unwrap();
        std::fs::write(
            raiz.join("apps/d/src/main.rs"),
            "#[tokio::test]\nasync fn t() {}\n",
        )
        .unwrap();
        std::fs::create_dir_all(raiz.join("crates/e/src")).unwrap();
        std::fs::write(raiz.join("crates/e/src/lib.rs"), "#[test]\nfn t() {}\n").unwrap();

        let achados = crates_com_testes(raiz);
        assert_eq!(achados, vec!["apps/d", "crates/a", "crates/b"]);
    }

    #[test]
    fn segunda_vez_da_mesma_assinatura_para() {
        let mut rep = Repeticoes::default();
        assert!(!rep.registrar("erro 502 em 10s"));
        assert!(rep.registrar("Erro 503 em 9s"));
    }

    #[test]
    fn assinaturas_diferentes_nao_param() {
        let mut rep = Repeticoes::default();
        assert!(!rep.registrar("erro 502 em 10s"));
        assert!(!rep.registrar("falha de rede ao conectar"));
    }

    #[test]
    fn mensagem_vazia_vira_vazio() {
        let mut rep = Repeticoes::default();
        assert!(!rep.registrar("   "));
        assert!(rep.registrar("\t"));
    }

    #[test]
    fn linha_sem_cacada_comeca_com_falha() {
        let dia = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        let cfg = ConfigCacada::default();
        let r = RelatorioCacada::sem_cacada(dia, &cfg, "juiz da mesma família");
        let linha = r.linha_de_resumo();
        assert!(linha.starts_with("FALHA:"));
        assert!(linha.contains(&format!("na noite de {dia}: juiz da mesma família")));
    }

    #[test]
    fn linha_sem_cacada_sem_motivo() {
        let dia = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
        let cfg = ConfigCacada::default();
        let mut r = RelatorioCacada::sem_cacada(dia, &cfg, "x");
        r.motivo = None;
        assert!(r.linha_de_resumo().ends_with(": sem motivo"));
    }

    #[test]
    fn linha_com_contagens() {
        let dia = NaiveDate::from_ymd_opt(2026, 3, 3).unwrap();
        let achado = Achado {
            crate_: "crates/a".into(),
            arquivo: "crates/a/src/lib.rs".into(),
            linha: 1,
            descricao: "d".into(),
            teste: "#[test]".into(),
            afirmacoes: vec![],
        };
        let r = RelatorioCacada {
            dia,
            cacou: true,
            motivo: None,
            modelo_cacador: "c".into(),
            modelo_juiz: "j".into(),
            crates: vec!["crates/a".into()],
            julgados: vec![
                AchadoJulgado {
                    hash: "h1".into(),
                    achado: achado.clone(),
                    veredito: Some(Veredito::Confirma),
                },
                AchadoJulgado {
                    hash: "h2".into(),
                    achado: achado.clone(),
                    veredito: Some(Veredito::Refuta),
                },
                AchadoJulgado {
                    hash: "h3".into(),
                    achado,
                    veredito: None,
                },
            ],
            descartados: vec![NaoRodou {
                etapa: "crate:crates/b".into(),
                motivo: "m".into(),
            }],
            nao_rodou: vec![
                NaoRodou {
                    etapa: "check:crates/b".into(),
                    motivo: "m".into(),
                },
                NaoRodou {
                    etapa: "juiz:h3".into(),
                    motivo: "m".into(),
                },
            ],
            parou_por_repeticao: true,
        };
        assert_eq!(
            r.linha_de_resumo(),
            "Caçador (2026-03-03): 1 crate(s), 1 achado(s) confirmado(s), 1 refutado(s), \
             1 sem veredito, 1 descartado(s) | não rodou: 2 etapa(s) | parou por erro repetido"
        );
    }
}

#[cfg(test)]
mod testes_revisao {
    use super::*;

    struct Sempre;
    impl Checador for Sempre {
        fn cargo_check(&self, _: &Path, _: &str) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn digitos_no_meio_viram_cerquilha() {
        let mut r = Repeticoes::default();
        assert!(!r.registrar("timeout 30 ao conectar"));
        assert!(!r.registrar("timeout ao conectar"));
        assert!(r.registrar("timeout 45 ao conectar"));
    }

    #[test]
    fn palavra_do_veredito_so_em_maiusculas() {
        let h = "ab".repeat(32);
        assert!(ler_veredito(&format!("VEREDITO-ACHADO: confirma {h}"), &h).is_err());
    }

    #[test]
    fn familia_nao_casa_por_pedaco_de_palavra() {
        assert_eq!(familia_do_modelo("acme-wrappergpt"), "acme-wrappergpt");
        assert_eq!(familia_do_modelo("replay-sonnet-bridge"), "anthropic");
    }

    #[test]
    fn arquivo_com_pontos_dentro_do_crate_e_descartado() {
        let a = Achado {
            crate_: "crates/zylos-x".into(),
            arquivo: "crates/zylos-x/../../apps/y/src/main.rs".into(),
            linha: 1,
            descricao: "d".into(),
            teste: "#[test] fn t() {}".into(),
            afirmacoes: vec![],
        };
        let t = serde_json::to_string(&vec![a]).unwrap_or_default();
        let (bons, ruins) = ler_achados(&t, "crates/zylos-x").unwrap_or_default();
        assert!(bons.is_empty());
        assert_eq!(ruins.len(), 1);
    }

    #[test]
    fn compila_com_caminho_malicioso_e_recusado() -> Result<(), String> {
        let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
        std::fs::write(tmp.path().join("a.rs"), "x\n").map_err(|e| e.to_string())?;
        let a = Achado {
            crate_: "crates/x".into(),
            arquivo: "a.rs".into(),
            linha: 1,
            descricao: "d".into(),
            teste: "#[test] fn t() {}".into(),
            afirmacoes: vec![Afirmacao::Compila {
                crate_: "../fora".into(),
            }],
        };
        assert!(conferir_afirmacoes(tmp.path(), &a, &Sempre).is_err());
        assert!(CargoDeVerdade.cargo_check(tmp.path(), "C:/x").is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn link_para_fora_da_raiz_e_recusado() -> Result<(), String> {
        let fora = tempfile::tempdir().map_err(|e| e.to_string())?;
        let raiz = tempfile::tempdir().map_err(|e| e.to_string())?;
        std::fs::write(fora.path().join("segredo.rs"), "x\n").map_err(|e| e.to_string())?;
        std::os::unix::fs::symlink(fora.path().join("segredo.rs"), raiz.path().join("link.rs"))
            .map_err(|e| e.to_string())?;
        let a = Achado {
            crate_: "c".into(),
            arquivo: "link.rs".into(),
            linha: 1,
            descricao: "d".into(),
            teste: "#[test] fn t() {}".into(),
            afirmacoes: vec![],
        };
        let e = conferir_afirmacoes(raiz.path(), &a, &Sempre)
            .err()
            .unwrap_or_default();
        assert!(e.contains("escapa da raiz"), "{e}");
        Ok(())
    }
}

#[cfg(test)]
mod testes_t6a {
    use super::*;
    use tempfile::tempdir;

    /// Raiz de exemplo: crates/x com src/a.rs e src/sub/b.rs.
    fn raiz_de_exemplo() -> tempfile::TempDir {
        let d = tempdir().expect("tempdir");
        let src = d.path().join("crates").join("x").join("src");
        std::fs::create_dir_all(src.join("sub")).expect("mkdir");
        std::fs::write(src.join("a.rs"), "fn um() {}\nfn dois() {}\n").expect("escrever a.rs");
        std::fs::write(src.join("sub").join("b.rs"), "// b\n").expect("escrever b.rs");
        d
    }

    #[test]
    fn texto_do_crate_lista_tudo_ordenado_e_numerado() {
        let d = raiz_de_exemplo();
        let t = texto_do_crate(d.path(), "crates/x", 10_000).expect("texto");
        let esperado = "=== crates/x/src/a.rs\n    1 | fn um() {}\n    2 | fn dois() {}\n\
                        === crates/x/src/sub/b.rs\n    1 | // b\n";
        assert_eq!(t, esperado);
    }

    #[test]
    fn texto_do_crate_corta_no_limite_com_marcador() {
        let d = raiz_de_exemplo();
        let t = texto_do_crate(d.path(), "crates/x", 45).expect("texto");
        // Cabeçalho de a.rs (23 bytes) + primeira linha (19) = 42 <= 45; a segunda linha estoura.
        assert!(t.starts_with("=== crates/x/src/a.rs\n    1 | fn um() {}\n"));
        assert!(!t.contains("fn dois"));
        assert!(t.ends_with("\n[... cortado em 45 bytes]\n"));
    }

    #[test]
    fn texto_do_crate_sem_rs_da_erro() {
        let d = tempdir().expect("tempdir");
        let src = d.path().join("crates").join("vazio").join("src");
        std::fs::create_dir_all(&src).expect("mkdir");
        assert!(texto_do_crate(d.path(), "crates/vazio", 1_000).is_err());
    }

    #[test]
    fn texto_do_crate_sem_src_da_erro() {
        let d = tempdir().expect("tempdir");
        std::fs::create_dir_all(d.path().join("crates").join("fantasma")).expect("mkdir");
        assert!(texto_do_crate(d.path(), "crates/fantasma", 1_000).is_err());
    }

    fn achado_de_exemplo(arquivo: &str, linha: usize) -> Achado {
        Achado {
            crate_: "crates/x".into(),
            arquivo: arquivo.into(),
            linha,
            descricao: "contador errado".into(),
            teste: "#[test]\nfn falha_hoje() {\n    assert_eq!(1, 2);\n}\n".into(),
            afirmacoes: vec![],
        }
    }

    #[test]
    fn texto_para_juiz_traz_hash_json_e_as_41_linhas() {
        let d = tempdir().expect("tempdir");
        let src = d.path().join("crates").join("x").join("src");
        std::fs::create_dir_all(&src).expect("mkdir");
        let conteudo: String = (1..=50).map(|n| format!("linha {n}\n")).collect();
        std::fs::write(src.join("a.rs"), &conteudo).expect("escrever");
        let achado = achado_de_exemplo("crates/x/src/a.rs", 10);
        let t = texto_para_juiz(d.path(), "cafe123", &achado).expect("texto");
        assert!(t.starts_with("HASH: cafe123\n\nACHADO:\n"));
        assert!(t.contains("\"descricao\": \"contador errado\""));
        // linha 10: janela é 1..=30 (linha-20 satura em 1, linha+20 = 30).
        assert!(t.contains("TRECHO (crates/x/src/a.rs, linhas 1-30):\n"));
        assert!(t.contains("    1 | linha 1\n"));
        assert!(t.contains("   30 | linha 30\n"));
        assert!(!t.contains("linha 31"));
    }

    #[test]
    fn texto_para_juiz_limita_a_janela_ao_fim_do_arquivo() {
        let d = tempdir().expect("tempdir");
        let src = d.path().join("crates").join("x").join("src");
        std::fs::create_dir_all(&src).expect("mkdir");
        let conteudo: String = (1..=50).map(|n| format!("linha {n}\n")).collect();
        std::fs::write(src.join("a.rs"), &conteudo).expect("escrever");
        let achado = achado_de_exemplo("crates/x/src/a.rs", 40);
        let t = texto_para_juiz(d.path(), "h", &achado).expect("texto");
        // linha 40: janela é 20..=50 (linha+20 passa do fim do arquivo).
        assert!(t.contains("TRECHO (crates/x/src/a.rs, linhas 20-50):\n"));
        assert!(t.contains("   50 | linha 50\n"));
        assert!(!t.contains("linha 51"));
    }

    #[test]
    fn texto_para_juiz_com_arquivo_inexistente_da_erro() {
        let d = tempdir().expect("tempdir");
        let achado = achado_de_exemplo("crates/x/src/nada.rs", 1);
        assert!(texto_para_juiz(d.path(), "h", &achado).is_err());
    }
}

#[cfg(test)]
mod testes_t6c2 {
    use super::*;
    use async_trait::async_trait;
    use std::sync::Mutex;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, Parte, RespostaConversa};
    use zylos_pensar::linguas::ErroProvedor;

    /// Cérebro falso: devolve os textos de uma fila, um por chamada de `pensar`.
    struct Fila {
        modelo: String,
        textos: Mutex<Vec<Result<String, String>>>,
    }

    impl Fila {
        fn novo(textos: Vec<Result<String, String>>) -> Self {
            Self {
                modelo: "falso".into(),
                textos: Mutex::new(textos),
            }
        }
    }

    #[async_trait]
    impl Cerebro for Fila {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            &self.modelo
        }
        async fn pensar(
            &self,
            _s: &str,
            _m: &[Mensagem],
            _f: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            let mut f = self.textos.lock().unwrap_or_else(|e| e.into_inner());
            if f.is_empty() {
                return Err(ErroProvedor::Rede {
                    motivo: "fila vazia".into(),
                });
            }
            match f.remove(0) {
                Ok(t) => Ok(RespostaConversa {
                    partes: vec![Parte::texto(t)],
                    chamadas: vec![],
                    motivo_parada: MotivoParada::Fim,
                    uso: None,
                }),
                Err(m) => Err(ErroProvedor::Rede { motivo: m }),
            }
        }
    }

    /// Checador falso: tudo compila.
    struct ChecaSempre;

    impl Checador for ChecaSempre {
        fn cargo_check(&self, _raiz: &Path, _crate_: &str) -> Result<(), String> {
            Ok(())
        }
    }

    fn dia() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 10).unwrap()
    }

    fn cfg_exemplo() -> ConfigCacada {
        ConfigCacada {
            modelo_cacador: "claude-sonnet-5-5".into(),
            modelo_juiz: "gpt-6-astra".into(),
            crates_por_noite: 3,
            achados_por_crate: 5,
        }
    }

    /// Cria `crates/<nome>` com Cargo.toml e um `src/lib.rs` com `#[test]`.
    fn crate_com_testes(raiz: &Path, nome: &str) {
        let pasta = raiz.join("crates").join(nome);
        std::fs::create_dir_all(pasta.join("src")).unwrap();
        std::fs::write(
            pasta.join("Cargo.toml"),
            format!("[package]\nname = \"{nome}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        )
        .unwrap();
        std::fs::write(
            pasta.join("src").join("lib.rs"),
            "pub fn soma(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n#[test]\nfn t() {}\n",
        )
        .unwrap();
    }

    fn achado_exemplo(crate_: &str) -> Achado {
        Achado {
            crate_: crate_.into(),
            arquivo: format!("{crate_}/src/lib.rs"),
            linha: 1,
            descricao: "a soma devolve a - b em vez de a + b".into(),
            teste: "#[test]\nfn falha_hoje() {\n    assert_eq!(soma(2, 3), 5);\n}".into(),
            afirmacoes: vec![],
        }
    }

    #[tokio::test]
    async fn cacou_com_um_achado_confirmado() {
        let tmp = tempfile::tempdir().unwrap();
        let raiz = tmp.path();
        crate_com_testes(raiz, "a");
        let a = achado_exemplo("crates/a");
        let json = serde_json::to_string(&a).unwrap();
        let cacador = Fila::novo(vec![Ok(format!("[{json}]"))]);
        let juiz = Fila::novo(vec![Ok(format!("VEREDITO-ACHADO: CONFIRMA {}", a.hash()))]);
        let r = cacar(
            dia(),
            &cfg_exemplo(),
            raiz,
            &["crates/a".to_string()],
            &cacador,
            &juiz,
            &ChecaSempre,
        )
        .await;
        assert!(r.cacou);
        assert_eq!(r.julgados.len(), 1);
        assert_eq!(r.julgados[0].hash, a.hash());
        assert_eq!(r.julgados[0].veredito, Some(Veredito::Confirma));
        assert_eq!(r.confirmados().count(), 1);
        assert!(r.nao_rodou.is_empty());
        assert!(!r.parou_por_repeticao);
    }

    #[tokio::test]
    async fn juiz_sem_veredito_fica_none_e_nao_rodou() {
        let tmp = tempfile::tempdir().unwrap();
        let raiz = tmp.path();
        crate_com_testes(raiz, "a");
        let a = achado_exemplo("crates/a");
        let json = serde_json::to_string(&a).unwrap();
        let cacador = Fila::novo(vec![Ok(format!("[{json}]"))]);
        let juiz = Fila::novo(vec![Ok("li o trecho e não tenho certeza.".to_string())]);
        let r = cacar(
            dia(),
            &cfg_exemplo(),
            raiz,
            &["crates/a".to_string()],
            &cacador,
            &juiz,
            &ChecaSempre,
        )
        .await;
        assert!(r.cacou);
        assert_eq!(r.julgados.len(), 1);
        assert_eq!(r.julgados[0].veredito, None);
        assert_eq!(r.confirmados().count(), 0);
        let etapa = format!("juiz:{}", a.hash());
        assert!(r.nao_rodou.iter().any(|n| n.etapa == etapa));
        assert!(!r.parou_por_repeticao);
    }

    #[tokio::test]
    async fn juiz_da_mesma_familia_nao_caca() {
        let tmp = tempfile::tempdir().unwrap();
        let raiz = tmp.path();
        crate_com_testes(raiz, "a");
        let cfg = ConfigCacada {
            modelo_juiz: "claude-opus-5-5".into(),
            ..cfg_exemplo()
        };
        let cacador = Fila::novo(vec![]);
        let juiz = Fila::novo(vec![]);
        let r = cacar(
            dia(),
            &cfg,
            raiz,
            &["crates/a".to_string()],
            &cacador,
            &juiz,
            &ChecaSempre,
        )
        .await;
        assert!(!r.cacou);
        let motivo = r.motivo.unwrap_or_default();
        assert!(motivo.contains("mesma família"), "motivo: {motivo}");
        assert!(r.julgados.is_empty());
        assert!(r.crates.is_empty());
        assert!(!r.parou_por_repeticao);
    }

    #[tokio::test]
    async fn erro_repetido_para_a_cacada() {
        let tmp = tempfile::tempdir().unwrap();
        let raiz = tmp.path();
        crate_com_testes(raiz, "a");
        crate_com_testes(raiz, "b");
        let cfg = ConfigCacada {
            crates_por_noite: 2,
            ..cfg_exemplo()
        };
        // Mensagens diferentes, mesma assinatura depois de normalizar (dígitos viram `#`).
        let cacador = Fila::novo(vec![
            Err("o modelo caiu: limite de 500 tokens".into()),
            Err("o modelo caiu: limite de 900 tokens".into()),
        ]);
        let juiz = Fila::novo(vec![]);
        let r = cacar(
            dia(),
            &cfg,
            raiz,
            &["crates/a".to_string(), "crates/b".to_string()],
            &cacador,
            &juiz,
            &ChecaSempre,
        )
        .await;
        assert!(!r.cacou);
        assert!(r.parou_por_repeticao);
        assert!(r.julgados.is_empty());
        assert!(r
            .nao_rodou
            .iter()
            .any(|n| n.etapa == "crate:crates/a" && n.motivo.contains("o modelo caiu")));
        assert!(r
            .nao_rodou
            .iter()
            .any(|n| n.etapa == "crate:crates/b" && n.motivo.contains("o modelo caiu")));
    }
}

#[cfg(test)]
mod testes_revisao_t6 {
    use super::*;

    #[test]
    fn crate_repetido_na_ordem_entra_uma_vez() {
        let ordem: Vec<String> = ["crates/a", "crates/a", "crates/b"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let com: Vec<String> = ["crates/a", "crates/b", "crates/c"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            selecionar_crates(&ordem, &com, 2),
            vec!["crates/a", "crates/b"]
        );
        assert_eq!(
            selecionar_crates(&ordem, &com, 9),
            vec!["crates/a", "crates/b", "crates/c"]
        );
    }
}
