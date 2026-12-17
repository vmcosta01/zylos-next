//! F62.9: de onde veio cada foto aprovada. `PROCEDENCIA.tsv`, na pasta das fotos, guarda
//! para cada uma o sha256, o commit, a máquina do CI, o navegador e o número da execução de
//! onde ela saiu. A foto só muda por promoção (`--do-log LOG --execucao N` ou `--aprovar
//! --execucao N`), que reescreve a linha; foto trocada à mão, sem linha ou com linha
//! sobrando reprova a comparação.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};

pub const ARQUIVO: &str = "PROCEDENCIA.tsv";
const CABECALHO: &str = "foto\tsha256\tcommit\tmaquina\tnavegador\texecucao";
/// Marca da linha de procedência que `--imprimir-novas` escreve no log.
pub const MARCA_LOG: &str = "=== zylos-procedencia ";

/// Onde as capturas foram tiradas (vale para a rodada inteira).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origem {
    pub commit: String,
    pub maquina: String,
    pub navegador: String,
}

impl Origem {
    /// A desta máquina: no CI, o commit e a imagem do runner (variáveis do GitHub Actions);
    /// fora dele, "local" e o sistema.
    pub fn daqui(navegador: &str) -> Self {
        let var = |n: &str| std::env::var(n).ok().filter(|v| !v.trim().is_empty());
        let maquina = match (var("ImageOS"), var("ImageVersion")) {
            (Some(os), Some(v)) => format!("{os} {v}"),
            _ => format!("local {}", std::env::consts::OS),
        };
        Origem {
            commit: var("GITHUB_SHA").unwrap_or_else(|| "local".into()),
            maquina,
            navegador: limpar(navegador),
        }
    }

    /// Linha para o log (`--imprimir-novas`).
    pub fn para_log(&self) -> String {
        format!(
            "{MARCA_LOG}commit={}\tmaquina={}\tnavegador={}",
            self.commit, self.maquina, self.navegador
        )
    }

    /// Lê a linha do log (com ou sem a hora do GitHub na frente).
    pub fn do_log(linha: &str) -> Option<Self> {
        let resto = &linha[linha.find(MARCA_LOG)? + MARCA_LOG.len()..];
        let mut campos = BTreeMap::new();
        for c in resto.split('\t') {
            let (k, v) = c.split_once('=')?;
            campos.insert(k.trim(), limpar(v));
        }
        Some(Origem {
            commit: campos.remove("commit")?,
            maquina: campos.remove("maquina")?,
            navegador: campos.remove("navegador")?,
        })
    }
}

/// Uma linha do `PROCEDENCIA.tsv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linha {
    pub sha256: String,
    pub origem: Origem,
    pub execucao: u64,
}

/// Sem tabulação nem quebra de linha (o TSV não teria como guardar).
fn limpar(v: &str) -> String {
    v.replace(['\t', '\r', '\n'], " ").trim().to_string()
}

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `PROCEDENCIA.tsv` da pasta, por foto; vazio se o arquivo não existe.
pub fn ler(base: &Path) -> Result<BTreeMap<String, Linha>> {
    let arquivo = base.join(ARQUIVO);
    if !arquivo.exists() {
        return Ok(BTreeMap::new());
    }
    let texto =
        std::fs::read_to_string(&arquivo).with_context(|| format!("ler {}", arquivo.display()))?;
    let mut mapa = BTreeMap::new();
    for (n, l) in texto.lines().enumerate().skip(1) {
        if l.trim().is_empty() {
            continue;
        }
        let c: Vec<&str> = l.split('\t').collect();
        let [foto, sha, commit, maquina, navegador, execucao] = c[..] else {
            bail!("{} linha {}: esperava 6 colunas", arquivo.display(), n + 1);
        };
        let execucao = execucao
            .parse()
            .with_context(|| format!("{} linha {}: execução", arquivo.display(), n + 1))?;
        mapa.insert(
            foto.to_string(),
            Linha {
                sha256: sha.to_string(),
                origem: Origem {
                    commit: commit.into(),
                    maquina: maquina.into(),
                    navegador: navegador.into(),
                },
                execucao,
            },
        );
    }
    Ok(mapa)
}

pub fn gravar(base: &Path, mapa: &BTreeMap<String, Linha>) -> Result<()> {
    let mut s = format!("{CABECALHO}\n");
    for (foto, l) in mapa {
        s.push_str(&format!(
            "{foto}\t{}\t{}\t{}\t{}\t{}\n",
            l.sha256, l.origem.commit, l.origem.maquina, l.origem.navegador, l.execucao
        ));
    }
    std::fs::write(base.join(ARQUIVO), s)?;
    Ok(())
}

/// Fotos da pasta sem procedência, com o arquivo diferente do registrado (trocada sem
/// promoção) e linhas de fotos que não existem mais.
pub fn problemas(base: &Path, fotos: &[String]) -> Result<Vec<String>> {
    let mapa = ler(base)?;
    let mut v = Vec::new();
    for foto in fotos {
        match mapa.get(foto) {
            None => v.push(format!("{foto}: foto aprovada sem procedência")),
            Some(l) => {
                let atual = sha256(&std::fs::read(base.join(foto))?);
                if atual != l.sha256 {
                    v.push(format!(
                        "{foto}: foto aprovada mudou sem promoção (a procedência é da execução {})",
                        l.execucao
                    ));
                }
            }
        }
    }
    for foto in mapa.keys() {
        if !fotos.contains(foto) {
            v.push(format!("{foto}: procedência de uma foto que não existe"));
        }
    }
    Ok(v)
}

/// Registra (ou tira, com `None`) a procedência das fotos promovidas.
pub fn promover(
    base: &Path,
    fotos: &[(String, Option<Vec<u8>>)],
    origem: &Origem,
    execucao: u64,
) -> Result<()> {
    let mut mapa = ler(base)?;
    for (foto, png) in fotos {
        match png {
            Some(png) => {
                mapa.insert(
                    foto.clone(),
                    Linha {
                        sha256: sha256(png),
                        origem: origem.clone(),
                        execucao,
                    },
                );
            }
            None => {
                mapa.remove(foto);
            }
        }
    }
    gravar(base, &mapa)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn origem() -> Origem {
        Origem {
            commit: "abc123".into(),
            maquina: "ubuntu24 20261129.29.1".into(),
            navegador: "Chrome/159.0.8154.107".into(),
        }
    }

    #[test]
    fn origem_vai_e_volta_pelo_log_com_a_hora_na_frente() {
        let o = origem();
        let linha = format!("2026-12-16T01:20:00.1Z {}", o.para_log());
        assert_eq!(Origem::do_log(&linha), Some(o));
        assert_eq!(Origem::do_log("qualquer coisa"), None);
    }

    #[test]
    fn foto_trocada_sem_promocao_ou_sem_linha_reprova() {
        let dir = std::env::temp_dir().join(format!("zylos-procedencia-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("chat-claro.png"), b"foto 1").unwrap();
        std::fs::write(dir.join("chat-escuro.png"), b"foto 2").unwrap();
        let fotos = vec!["chat-claro.png".to_string(), "chat-escuro.png".to_string()];
        promover(
            &dir,
            &[("chat-claro.png".into(), Some(b"foto 1".to_vec()))],
            &origem(),
            49690462192,
        )
        .unwrap();
        let p = problemas(&dir, &fotos).unwrap();
        assert_eq!(p, vec!["chat-escuro.png: foto aprovada sem procedência"]);

        // Trocada à mão: o sha256 não bate.
        std::fs::write(dir.join("chat-claro.png"), b"foto mexida").unwrap();
        let p = problemas(&dir, &fotos[..1]).unwrap();
        assert!(p[0].contains("mudou sem promoção"), "{p:?}");
        assert!(p[0].contains("49690462192"), "{p:?}");

        // Promovida de novo, a linha acompanha; foto removida tira a linha.
        promover(
            &dir,
            &[
                ("chat-claro.png".into(), Some(b"foto mexida".to_vec())),
                ("chat-escuro.png".into(), None),
            ],
            &origem(),
            7,
        )
        .unwrap();
        assert!(problemas(&dir, &fotos[..1]).unwrap().is_empty());
        assert_eq!(ler(&dir).unwrap()["chat-claro.png"].execucao, 7);
        std::fs::remove_dir_all(dir).ok();
    }
}
