//! `cargo xtask origem [--diff ARQ]`: tabelas de porte do assimilador (F59.9).
//!
//! Cada plugin portado de outro projeto tem um `PORTE.toml` na pasta dele
//! (`crates/zylos-sandbox/plugins/<plugin>/PORTE.toml`): por arquivo de origem, o que foi
//! feito com ele.
//!
//! ```toml
//! origem = "https://github.com/dono/projeto"
//! commit = "<40 hex do commit portado>"
//!
//! [[arquivo]]
//! caminho = "src/a.py"                     # na raiz do projeto de origem
//! status = "conferido"                     # portado | conferido | fora | nao_se_aplica
//! parte = ["crates/.../src/a.rs"]          # onde ficou no zylos
//! teste = "crates/.../tests/a.rs::nome"    # o teste que prova (arquivo, ou arquivo::fn)
//! falta = "o que ainda falta, se faltar"
//! motivo = "por que ficou de fora"         # obrigatório em fora e nao_se_aplica
//! ```
//!
//! - `portado`: reescrito, sem conferência contra o original; `conferido`: o portão do
//!   assimilador compara com a gravação do original; `fora`: ficou de fora por decisão (motivo
//!   e um teste que prova que a parte não existe no porte e cita o `caminho`); `nao_se_aplica`: não é código que
//!   rode no zylos (motivo).
//! - Sem argumentos: confere todas as tabelas e mostra o resumo. Erro de tabela = saída ≠ 0.
//! - `--diff ARQ`: um `git diff` do projeto de origem (ex.: `git diff <commit>..HEAD`); diz,
//!   para cada arquivo mudado, que linha de que tabela ele afeta, com o trecho (`@@ ... @@`)
//!   de cada mudança, e lista os arquivos mudados que nenhuma tabela cobre na mesma pasta.
//!
//! Ideia de rokartur/rscode (Apache-2.0), sem código copiado.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Deserialize;

use crate::{opcao, raiz};

/// Onde ficam os plugins portados.
const PLUGINS: &str = "crates/zylos-sandbox/plugins";
/// Nome da tabela dentro da pasta do plugin.
pub const ARQUIVO: &str = "PORTE.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Portado,
    Conferido,
    Fora,
    NaoSeAplica,
}

impl Status {
    fn nome(self) -> &'static str {
        match self {
            Self::Portado => "portado",
            Self::Conferido => "conferido",
            Self::Fora => "fora",
            Self::NaoSeAplica => "não se aplica",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Linha {
    pub caminho: String,
    pub status: Status,
    #[serde(default)]
    pub parte: Vec<String>,
    #[serde(default)]
    pub teste: Option<String>,
    #[serde(default)]
    pub falta: Option<String>,
    #[serde(default)]
    pub motivo: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tabela {
    pub origem: String,
    pub commit: String,
    #[serde(default, rename = "arquivo")]
    pub arquivos: Vec<Linha>,
}

/// Uma tabela lida do repositório, com o nome do plugin.
#[derive(Debug, Clone)]
pub struct Porte {
    pub plugin: String,
    pub tabela: Tabela,
}

/// Uma mudança (`@@ ... @@`) num arquivo do diff da origem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trecho {
    /// Linha inicial no arquivo antigo (no novo, quando o arquivo é novo).
    pub linha: usize,
    /// O texto depois do segundo `@@` (o git põe ali a função em volta).
    pub contexto: String,
}

/// Arquivos mudados num diff: caminho → trechos. Arquivo renomeado entra pelos dois nomes.
pub fn ler_diff(diff: &str) -> BTreeMap<String, Vec<Trecho>> {
    let mut m: BTreeMap<String, Vec<Trecho>> = BTreeMap::new();
    let mut atuais: Vec<String> = Vec::new();
    for l in diff.lines() {
        if l.starts_with("diff --git ") {
            atuais.clear();
        } else if let Some(c) = l.strip_prefix("--- ").or_else(|| l.strip_prefix("+++ ")) {
            let c = c.split('\t').next().unwrap_or(c);
            let c = c
                .strip_prefix("a/")
                .or_else(|| c.strip_prefix("b/"))
                .unwrap_or(c);
            if c != "/dev/null" && !atuais.iter().any(|a| a == c) {
                atuais.push(c.to_string());
                m.entry(c.to_string()).or_default();
            }
        } else if let Some(resto) = l.strip_prefix("@@ -") {
            // Arquivo novo (`-0,0`): vale a linha do lado novo.
            let numero = |lado: Option<&str>| -> usize {
                lado.and_then(|n| n.split(',').next())
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(0)
            };
            let mut lados = resto.split(' ');
            let antiga = numero(lados.next());
            let nova = numero(lados.next().map(|n| n.trim_start_matches('+')));
            let linha = if antiga == 0 { nova } else { antiga };
            let contexto = resto
                .split_once("@@")
                .map(|(_, c)| c.trim().to_string())
                .unwrap_or_default();
            for a in &atuais {
                m.entry(a.clone()).or_default().push(Trecho {
                    linha,
                    contexto: contexto.clone(),
                });
            }
        }
    }
    m
}

/// Os problemas de uma tabela (vazio = ok). `raiz` resolve `parte` e `teste`.
pub fn conferir(porte: &Porte, raiz: &Path) -> Vec<String> {
    let t = &porte.tabela;
    let mut v = Vec::new();
    let p = &porte.plugin;
    if t.commit.len() != 40 || !t.commit.chars().all(|c| c.is_ascii_hexdigit()) {
        v.push(format!("{p}: commit precisa ter os 40 caracteres hex"));
    }
    if t.arquivos.is_empty() {
        v.push(format!("{p}: tabela sem nenhum arquivo"));
    }
    let aviso = raiz.join(PLUGINS).join(p).join("NOTICE.md");
    if let Ok(texto) = std::fs::read_to_string(&aviso) {
        if !texto.contains(&t.commit) {
            v.push(format!("{p}: o NOTICE.md cita outro commit da origem"));
        }
    }
    let mut vistos = std::collections::BTreeSet::new();
    for l in &t.arquivos {
        let c = &l.caminho;
        if !vistos.insert(c.as_str()) {
            v.push(format!("{p}: {c} aparece duas vezes"));
        }
        let vazio = |o: &Option<String>| o.as_deref().is_none_or(|s| s.trim().is_empty());
        match l.status {
            Status::Portado | Status::Conferido => {
                if l.parte.is_empty() {
                    v.push(format!("{p}: {c} ({}) sem `parte`", l.status.nome()));
                }
                if l.teste.is_none() {
                    v.push(format!("{p}: {c} ({}) sem `teste`", l.status.nome()));
                }
            }
            Status::Fora => {
                if vazio(&l.motivo) || l.teste.is_none() {
                    v.push(format!(
                        "{p}: {c} fora precisa de `motivo` e do `teste` que prova a ausência"
                    ));
                }
            }
            Status::NaoSeAplica => {
                if vazio(&l.motivo) {
                    v.push(format!("{p}: {c} não se aplica precisa de `motivo`"));
                }
            }
        }
        for parte in &l.parte {
            if !raiz.join(parte).exists() {
                v.push(format!("{p}: {c}: parte {parte} não existe"));
            }
        }
        if let Some(teste) = &l.teste {
            let (arq, func) = match teste.split_once("::") {
                Some((a, f)) => (a, Some(f)),
                None => (teste.as_str(), None),
            };
            match std::fs::read_to_string(raiz.join(arq)) {
                Err(_) => v.push(format!("{p}: {c}: teste {arq} não existe")),
                Ok(texto) => {
                    if l.status == Status::Fora && !texto.contains(c.as_str()) {
                        v.push(format!(
                            "{p}: {c}: o teste da ausência ({arq}) precisa citar o arquivo de origem"
                        ));
                    }
                    if let Some(f) = func {
                        if !texto.contains(&format!("fn {f}(")) {
                            v.push(format!("{p}: {c}: {arq} não tem `fn {f}`"));
                        }
                    }
                }
            }
        }
    }
    v
}

/// Lê todas as tabelas `PORTE.toml` dos plugins.
pub fn ler_tabelas(raiz: &Path) -> Result<Vec<Porte>> {
    let mut v = Vec::new();
    let pasta = raiz.join(PLUGINS);
    let mut pastas: Vec<PathBuf> = std::fs::read_dir(&pasta)
        .with_context(|| format!("lendo {}", pasta.display()))?
        .flatten()
        .map(|e| e.path())
        .collect();
    pastas.sort();
    for d in pastas {
        let arq = d.join(ARQUIVO);
        let Ok(texto) = std::fs::read_to_string(&arq) else {
            continue;
        };
        let tabela: Tabela =
            toml::from_str(&texto).with_context(|| format!("lendo {}", arq.display()))?;
        let plugin = d
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        v.push(Porte { plugin, tabela });
    }
    Ok(v)
}

/// O relatório de um diff da origem contra as tabelas.
pub fn mapear(portes: &[Porte], diff: &BTreeMap<String, Vec<Trecho>>) -> String {
    let mut s = String::new();
    let mut sem_dono = Vec::new();
    for (caminho, trechos) in diff {
        let donos: Vec<(&Porte, &Linha)> = portes
            .iter()
            .flat_map(|p| p.tabela.arquivos.iter().map(move |l| (p, l)))
            .filter(|(_, l)| &l.caminho == caminho)
            .collect();
        if donos.is_empty() {
            let pasta = caminho.rsplit_once('/').map_or("", |(d, _)| d);
            let vizinhos: Vec<&str> = portes
                .iter()
                .filter(|p| {
                    p.tabela
                        .arquivos
                        .iter()
                        .any(|l| l.caminho.rsplit_once('/').map_or("", |(d, _)| d) == pasta)
                })
                .map(|p| p.plugin.as_str())
                .collect();
            if !vizinhos.is_empty() {
                sem_dono.push(format!(
                    "  {caminho} (na pasta de {}): decida e ponha na tabela",
                    vizinhos.join(", ")
                ));
            }
            continue;
        }
        s.push_str(&format!("{caminho}\n"));
        for (p, l) in donos {
            s.push_str(&format!(
                "  {} [{}] → {}",
                p.plugin,
                l.status.nome(),
                if l.parte.is_empty() {
                    "-".to_string()
                } else {
                    l.parte.join(", ")
                }
            ));
            if let Some(t) = &l.teste {
                s.push_str(&format!("; teste: {t}"));
            }
            s.push('\n');
        }
        for t in trechos {
            if t.contexto.is_empty() {
                s.push_str(&format!("    linha {}\n", t.linha));
            } else {
                s.push_str(&format!("    linha {}: {}\n", t.linha, t.contexto));
            }
        }
    }
    if !sem_dono.is_empty() {
        s.push_str("Mudou na origem e não está em nenhuma tabela:\n");
        for l in sem_dono {
            s.push_str(&l);
            s.push('\n');
        }
    }
    if s.is_empty() {
        s.push_str("Nenhuma parte portada é afetada por este diff.\n");
    }
    s
}

fn resumo(portes: &[Porte]) -> String {
    let mut s = String::new();
    for p in portes {
        let mut conta: BTreeMap<Status, usize> = BTreeMap::new();
        for l in &p.tabela.arquivos {
            *conta.entry(l.status).or_default() += 1;
        }
        let partes: Vec<String> = conta
            .iter()
            .map(|(st, n)| format!("{n} {}", st.nome()))
            .collect();
        s.push_str(&format!(
            "{} ({} @ {}): {}\n",
            p.plugin,
            p.tabela.origem,
            p.tabela.commit.get(..7).unwrap_or(&p.tabela.commit),
            partes.join(", ")
        ));
        for l in &p.tabela.arquivos {
            if let Some(f) = l.falta.as_deref().filter(|f| !f.trim().is_empty()) {
                s.push_str(&format!("  falta em {}: {f}\n", l.caminho));
            }
        }
    }
    s
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let diff = opcao(&mut args, "--diff")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a} (uso: cargo xtask origem [--diff ARQ])");
    }
    let raiz = raiz();
    let portes = ler_tabelas(&raiz)?;
    let problemas: Vec<String> = portes.iter().flat_map(|p| conferir(p, &raiz)).collect();
    if !problemas.is_empty() {
        for p in &problemas {
            eprintln!("- {p}");
        }
        bail!("{} problema(s) nas tabelas de porte", problemas.len());
    }
    match diff {
        Some(arq) => {
            let texto =
                std::fs::read_to_string(&arq).with_context(|| format!("lendo o diff {arq}"))?;
            print!("{}", mapear(&portes, &ler_diff(&texto)));
        }
        None => print!("{}", resumo(&portes)),
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    const EDU: &str = "src/capabilities/edu-agent/skill/scripts";

    /// A catraca no CI: toda tabela do repositório confere.
    #[test]
    fn tabelas_do_repositorio_conferem() {
        let raiz = crate::raiz();
        let portes = ler_tabelas(&raiz).unwrap();
        assert!(portes.iter().any(|p| p.plugin == "qwen-mm-edu3"));
        let problemas: Vec<String> = portes.iter().flat_map(|p| conferir(p, &raiz)).collect();
        assert!(problemas.is_empty(), "{problemas:#?}");
    }

    /// Aceite do 59.9: a tabela do qwen-mm-edu3 cobre todo arquivo de origem gravado.
    #[test]
    fn tabela_do_edu3_completa() {
        let raiz = crate::raiz();
        let portes = ler_tabelas(&raiz).unwrap();
        let edu3 = portes.iter().find(|p| p.plugin == "qwen-mm-edu3").unwrap();
        let original = raiz.join("crates/zylos-assimilator/tests/fixtures/qwen_mm_edu3/original");
        for e in std::fs::read_dir(original).unwrap().flatten() {
            let nome = e.file_name().to_string_lossy().into_owned();
            if !nome.ends_with(".py") {
                continue;
            }
            let caminho = format!("{EDU}/{nome}");
            assert!(
                edu3.tabela.arquivos.iter().any(|l| l.caminho == caminho),
                "{caminho} fora da tabela"
            );
        }
    }

    /// Aceite do 59.9: um diff de origem de teste cai nas linhas certas.
    #[test]
    fn diff_de_origem_cai_nas_linhas_certas() {
        let diff = format!(
            "diff --git a/{EDU}/check_caption_size.py b/{EDU}/check_caption_size.py\n\
             index 1..2 100644\n\
             --- a/{EDU}/check_caption_size.py\n\
             +++ b/{EDU}/check_caption_size.py\n\
             @@ -40,6 +40,7 @@ def main() -> int:\n\
             -    x\n\
             +    y\n\
             diff --git a/{EDU}/_shared.py b/{EDU}/_shared.py\n\
             --- a/{EDU}/_shared.py\n\
             +++ b/{EDU}/_shared.py\n\
             @@ -19,3 +19,3 @@\n\
             -a\n\
             +b\n\
             diff --git a/{EDU}/check_novo.py b/{EDU}/check_novo.py\n\
             new file mode 100644\n\
             --- /dev/null\n\
             +++ b/{EDU}/check_novo.py\n\
             @@ -0,0 +1,2 @@\n\
             +novo\n\
             diff --git a/README.md b/README.md\n\
             --- a/README.md\n\
             +++ b/README.md\n\
             @@ -1 +1 @@\n"
        );
        let m = ler_diff(&diff);
        assert_eq!(m[&format!("{EDU}/check_caption_size.py")][0].linha, 40);
        assert_eq!(
            m[&format!("{EDU}/check_caption_size.py")][0].contexto,
            "def main() -> int:"
        );
        let raiz = crate::raiz();
        let r = mapear(&ler_tabelas(&raiz).unwrap(), &m);
        let bloco = |arq: &str| -> String {
            let inicio = r.find(&format!("{EDU}/{arq}\n")).unwrap();
            r[inicio..]
                .lines()
                .skip(1)
                .take_while(|l| l.starts_with(' '))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let tamanho = bloco("check_caption_size.py");
        assert!(tamanho.contains("qwen-mm-edu3 [conferido]"), "{r}");
        assert!(tamanho.contains("checks_a.rs"), "{r}");
        assert!(tamanho.contains("linha 40: def main() -> int:"), "{r}");
        let comum = bloco("_shared.py");
        assert!(comum.contains("qwen-mm-edu/src/dist.rs"), "{r}");
        assert!(
            comum.contains("qwen-mm-edu2 [conferido]"),
            "um arquivo, vários portes: {r}"
        );
        assert!(
            r.contains(&format!("{EDU}/check_novo.py (na pasta de "))
                && r.contains("qwen-mm-edu3): decida"),
            "{r}"
        );
        assert!(!r.contains("README.md"), "{r}");
        assert_eq!(
            m[&format!("{EDU}/check_novo.py")][0].linha,
            1,
            "arquivo novo: linha do lado novo"
        );
    }

    #[test]
    fn fora_sem_motivo_nem_teste_e_problema() {
        let porte = Porte {
            plugin: "x".into(),
            tabela: Tabela {
                origem: "o".into(),
                commit: "a".repeat(40),
                arquivos: vec![Linha {
                    caminho: "a.py".into(),
                    status: Status::Fora,
                    parte: vec![],
                    teste: None,
                    falta: None,
                    motivo: None,
                }],
            },
        };
        let v = conferir(&porte, &crate::raiz());
        assert!(v.iter().any(|p| p.contains("motivo")), "{v:?}");
    }

    #[test]
    fn renomeado_entra_pelos_dois_nomes() {
        let m = ler_diff(
            "diff --git a/velho.py b/novo.py\nsimilarity index 90%\nrename from velho.py\nrename to novo.py\n--- a/velho.py\n+++ b/novo.py\n@@ -3,2 +3,2 @@ def f():\n",
        );
        assert_eq!(m.len(), 2);
        assert_eq!(m["velho.py"][0].linha, 3);
        assert_eq!(m["novo.py"][0].contexto, "def f():");
    }
}
