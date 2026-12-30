//! F60.5: arquivos com dono.
//!
//! Tudo que o zylos grava fora da pasta dele (skills exportadas para outros agentes de código,
//! e depois ganchos e arquivos de mods) entra num manifesto em `<raiz>/.zylos/arquivos.json`
//! com a impressão digital (SHA-256) e os donos de cada arquivo:
//!
//! - instalar de novo só troca o que ninguém mexeu; o que a pessoa editou fica e gera aviso;
//! - arquivo que já existia e não é do zylos nunca é tocado;
//! - desinstalar só apaga o que é do zylos e continua igual ao que ele gravou;
//! - arquivo de dois donos só sai com o último.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A impressão digital de um conteúdo (SHA-256 em hex minúsculo).
pub fn impressao(conteudo: &[u8]) -> String {
    format!("{:x}", Sha256::digest(conteudo))
}

/// O que uma instalação ou desinstalação fez, em caminhos relativos à raiz.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Relatorio {
    pub escritos: Vec<String>,
    pub iguais: Vec<String>,
    /// Ficaram como estavam (editados pela pessoa, de outro dono ou que não são do zylos).
    pub mantidos: Vec<String>,
    pub apagados: Vec<String>,
    /// Por que algo ficou, em português.
    pub avisos: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Manifesto {
    arquivos: BTreeMap<String, Entrada>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entrada {
    sha256: String,
    donos: BTreeSet<String>,
}

fn caminho_manifesto(raiz: &Path) -> PathBuf {
    raiz.join(".zylos").join("arquivos.json")
}

fn invalido(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg)
}

fn ler_manifesto(raiz: &Path) -> io::Result<Manifesto> {
    let p = caminho_manifesto(raiz);
    if !p.is_file() {
        return Ok(Manifesto::default());
    }
    serde_json::from_str(&fs::read_to_string(&p)?)
        .map_err(|e| invalido(format!("{} inválido: {e}", p.display())))
}

/// Grava o manifesto; sem arquivos, apaga o manifesto.
fn gravar_manifesto(raiz: &Path, m: &Manifesto) -> io::Result<()> {
    let p = caminho_manifesto(raiz);
    if m.arquivos.is_empty() {
        if p.is_file() {
            fs::remove_file(&p)?;
        }
        return Ok(());
    }
    fs::create_dir_all(raiz.join(".zylos"))?;
    let texto = serde_json::to_string_pretty(m).map_err(|e| invalido(e.to_string()))?;
    // Grava ao lado e troca de uma vez: uma queda no meio não deixa o manifesto pela metade.
    let temporario = p.with_extension("json.tmp");
    fs::write(&temporario, texto)?;
    fs::rename(temporario, p)
}

/// O caminho no disco; recusa vazio, absoluto, com `..` ou com prefixo de unidade.
fn no_disco(raiz: &Path, relativo: &str) -> io::Result<PathBuf> {
    let p = Path::new(relativo);
    let so_normais = p.components().all(|c| matches!(c, Component::Normal(_)));
    if relativo.is_empty() || relativo.contains('\\') || !so_normais {
        return Err(invalido(format!("caminho recusado: \"{relativo}\"")));
    }
    Ok(raiz.join(p))
}

/// A impressão do arquivo no disco, se ele existe.
fn impressao_no_disco(p: &Path) -> io::Result<Option<String>> {
    if !p.is_file() {
        return Ok(None);
    }
    Ok(Some(impressao(&fs::read(p)?)))
}

/// Apaga as pastas que ficaram vazias, de `pasta` até a raiz (sem apagar a raiz).
fn limpar_pastas(raiz: &Path, mut pasta: &Path) {
    while pasta != raiz && pasta.starts_with(raiz) && fs::remove_dir(pasta).is_ok() {
        let Some(mae) = pasta.parent() else { return };
        pasta = mae;
    }
}

/// Os caminhos relativos, ordenados, do que a pessoa mexeu em `pasta`: arquivo registrado
/// de `dono` que existe no disco com outra impressão, e arquivo dentro de `pasta` que não
/// está no manifesto. Se `dono` não tem nada registrado, lista vazia.
pub fn mexidos(raiz: &Path, dono: &str, pasta: &str) -> io::Result<Vec<String>> {
    let m = ler_manifesto(raiz)?;
    let registrados: Vec<(&String, &Entrada)> = m
        .arquivos
        .iter()
        .filter(|(_, e)| e.donos.contains(dono))
        .collect();
    if registrados.is_empty() {
        return Ok(Vec::new());
    }
    let mut achados: BTreeSet<String> = BTreeSet::new();
    for (relativo, entrada) in registrados {
        let Some(atual) = impressao_no_disco(&no_disco(raiz, relativo)?)? else {
            continue;
        };
        if atual != entrada.sha256 {
            achados.insert(relativo.to_string());
        }
    }
    let base = no_disco(raiz, pasta)?;
    if !base.is_dir() {
        return Ok(achados.into_iter().collect());
    }
    let mut pilha = vec![base];
    while let Some(dir) = pilha.pop() {
        for entrada in fs::read_dir(&dir)? {
            let caminho = entrada?.path();
            if caminho.is_dir() {
                pilha.push(caminho);
                continue;
            }
            let relativo = caminho
                .strip_prefix(raiz)
                .map_err(|e| invalido(e.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            if !m.arquivos.contains_key(&relativo) {
                achados.insert(relativo);
            }
        }
    }
    Ok(achados.into_iter().collect())
}

/// Grava `arquivos` (caminho relativo com `/`, conteúdo) em nome de `dono`. O que este dono
/// gravou antes e não veio agora é retirado como em [`desinstalar`].
pub fn instalar(raiz: &Path, dono: &str, arquivos: &[(String, Vec<u8>)]) -> io::Result<Relatorio> {
    for (relativo, _) in arquivos {
        no_disco(raiz, relativo)?;
    }
    let mut m = ler_manifesto(raiz)?;
    let mut r = Relatorio::default();
    // O manifesto é gravado mesmo se algo falhar no meio, para refletir o que já foi feito.
    let feito = instalar_em(raiz, &mut m, &mut r, dono, arquivos);
    gravar_manifesto(raiz, &m)?;
    feito.map(|()| r)
}

fn instalar_em(
    raiz: &Path,
    m: &mut Manifesto,
    r: &mut Relatorio,
    dono: &str,
    arquivos: &[(String, Vec<u8>)],
) -> io::Result<()> {
    for (relativo, conteudo) in arquivos {
        let p = no_disco(raiz, relativo)?;
        let nova = impressao(conteudo);
        let atual = impressao_no_disco(&p)?;
        let registrada = m.arquivos.get(relativo).map(|e| e.sha256.clone());
        let pode_gravar = match &atual {
            None => true,
            Some(a) => registrada.as_ref() == Some(a) && *a != nova,
        };
        if pode_gravar {
            if let Some(pasta) = p.parent() {
                fs::create_dir_all(pasta)?;
            }
            fs::write(&p, conteudo)?;
            r.escritos.push(relativo.clone());
        } else if atual.as_ref() == Some(&nova) {
            r.iguais.push(relativo.clone());
        } else {
            r.mantidos.push(relativo.clone());
            r.avisos.push(match registrada {
                Some(_) => format!("{relativo} foi editado por você: fica como está"),
                None => format!("{relativo} já existia e não é do zylos: fica como está"),
            });
            if registrada.is_none() {
                continue;
            }
        }
        let sha = if pode_gravar || atual.as_ref() == Some(&nova) {
            nova
        } else {
            registrada.unwrap_or(nova)
        };
        let e = m
            .arquivos
            .entry(relativo.clone())
            .or_insert_with(|| Entrada {
                sha256: sha.clone(),
                donos: BTreeSet::new(),
            });
        e.sha256 = sha;
        e.donos.insert(dono.to_string());
    }
    let vieram: BTreeSet<&String> = arquivos.iter().map(|(c, _)| c).collect();
    let sobras: Vec<String> = m
        .arquivos
        .iter()
        .filter(|(c, e)| e.donos.contains(dono) && !vieram.contains(c))
        .map(|(c, _)| c.clone())
        .collect();
    for relativo in sobras {
        retirar(raiz, m, r, dono, &relativo)?;
    }
    Ok(())
}

/// Tira `dono` de um arquivo do manifesto e, se era o último, apaga o arquivo quando ninguém
/// mexeu nele.
fn retirar(
    raiz: &Path,
    m: &mut Manifesto,
    r: &mut Relatorio,
    dono: &str,
    relativo: &str,
) -> io::Result<()> {
    let Some(e) = m.arquivos.get_mut(relativo) else {
        return Ok(());
    };
    e.donos.remove(dono);
    if let Some(outro) = e.donos.first() {
        r.mantidos.push(relativo.to_string());
        r.avisos
            .push(format!("{relativo} ainda é usado por {outro}"));
        return Ok(());
    }
    let registrada = e.sha256.clone();
    m.arquivos.remove(relativo);
    let p = no_disco(raiz, relativo)?;
    let Some(atual) = impressao_no_disco(&p)? else {
        return Ok(());
    };
    if atual == registrada {
        fs::remove_file(&p)?;
        if let Some(pasta) = p.parent() {
            limpar_pastas(raiz, pasta);
        }
        r.apagados.push(relativo.to_string());
    } else {
        r.mantidos.push(relativo.to_string());
        r.avisos
            .push(format!("{relativo} foi editado por você: não apaguei"));
    }
    Ok(())
}

/// Retira tudo de `dono`: apaga o que é só dele e continua como ele gravou.
pub fn desinstalar(raiz: &Path, dono: &str) -> io::Result<Relatorio> {
    let mut m = ler_manifesto(raiz)?;
    let mut r = Relatorio::default();
    let dele: Vec<String> = m
        .arquivos
        .iter()
        .filter(|(_, e)| e.donos.contains(dono))
        .map(|(c, _)| c.clone())
        .collect();
    let feito = dele
        .iter()
        .try_for_each(|relativo| retirar(raiz, &mut m, &mut r, dono, relativo));
    gravar_manifesto(raiz, &m)?;
    feito.map(|()| r)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn um(c: &str, t: &str) -> (String, Vec<u8>) {
        (c.to_string(), t.as_bytes().to_vec())
    }

    #[test]
    fn instala_e_reinstalar_igual_nao_regrava() {
        let d = tempfile::tempdir().unwrap();
        let r = instalar(d.path(), "a", &[um("x/SKILL.md", "v1")]).unwrap();
        assert_eq!(r.escritos, vec!["x/SKILL.md"]);
        assert_eq!(
            fs::read_to_string(d.path().join("x/SKILL.md")).unwrap(),
            "v1"
        );
        let r = instalar(d.path(), "a", &[um("x/SKILL.md", "v1")]).unwrap();
        assert!(r.escritos.is_empty());
        assert_eq!(r.iguais, vec!["x/SKILL.md"]);
    }

    #[test]
    fn atualiza_o_intocado_e_guarda_o_editado() {
        let d = tempfile::tempdir().unwrap();
        instalar(d.path(), "a", &[um("a.md", "v1"), um("b.md", "v1")]).unwrap();
        fs::write(d.path().join("b.md"), "meu").unwrap();
        let r = instalar(d.path(), "a", &[um("a.md", "v2"), um("b.md", "v2")]).unwrap();
        assert_eq!(r.escritos, vec!["a.md"]);
        assert_eq!(r.mantidos, vec!["b.md"]);
        assert!(r.avisos[0].contains("editado por você"));
        assert_eq!(fs::read_to_string(d.path().join("b.md")).unwrap(), "meu");
        // Desinstalar também não apaga o editado.
        let r = desinstalar(d.path(), "a").unwrap();
        assert_eq!(r.apagados, vec!["a.md"]);
        assert!(d.path().join("b.md").is_file());
    }

    #[test]
    fn arquivo_da_pessoa_nunca_e_tocado() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("dela.md"), "dela").unwrap();
        let r = instalar(d.path(), "a", &[um("dela.md", "nosso")]).unwrap();
        assert_eq!(r.mantidos, vec!["dela.md"]);
        assert!(r.avisos[0].contains("não é do zylos"));
        let r = desinstalar(d.path(), "a").unwrap();
        assert!(r.apagados.is_empty());
        assert_eq!(
            fs::read_to_string(d.path().join("dela.md")).unwrap(),
            "dela"
        );
        assert!(!caminho_manifesto(d.path()).exists());
    }

    #[test]
    fn dois_donos_so_sai_com_o_ultimo() {
        let d = tempfile::tempdir().unwrap();
        instalar(d.path(), "a", &[um("p/q/c.md", "c")]).unwrap();
        instalar(d.path(), "b", &[um("p/q/c.md", "c")]).unwrap();
        let r = desinstalar(d.path(), "a").unwrap();
        assert_eq!(r.mantidos, vec!["p/q/c.md"]);
        assert!(d.path().join("p/q/c.md").is_file());
        let r = desinstalar(d.path(), "b").unwrap();
        assert_eq!(r.apagados, vec!["p/q/c.md"]);
        assert!(!d.path().join("p").exists());
        assert!(d.path().exists());
    }

    #[test]
    fn lista_menor_tira_a_sobra_e_caminho_ruim_falha() {
        let d = tempfile::tempdir().unwrap();
        instalar(d.path(), "a", &[um("1.md", "1"), um("2.md", "2")]).unwrap();
        let r = instalar(d.path(), "a", &[um("1.md", "1")]).unwrap();
        assert_eq!(r.apagados, vec!["2.md"]);
        assert!(!d.path().join("2.md").exists());
        for ruim in ["../fora.md", "/abs.md", "", "a\\b.md", "./x.md"] {
            assert!(instalar(d.path(), "a", &[um(ruim, "x")]).is_err(), "{ruim}");
        }
    }

    #[test]
    fn mexidos_acha_editado_e_criado_e_ignora_intocado() {
        let d = tempfile::tempdir().unwrap();
        instalar(
            d.path(),
            "mod:clima",
            &[um("mods/clima/a.md", "v1"), um("mods/clima/b.md", "v1")],
        )
        .unwrap();
        fs::write(d.path().join("mods/clima/b.md"), "meu").unwrap();
        fs::create_dir_all(d.path().join("mods/clima/sub")).unwrap();
        fs::write(d.path().join("mods/clima/sub/novo.md"), "novo").unwrap();
        let achados = mexidos(d.path(), "mod:clima", "mods/clima").unwrap();
        assert_eq!(achados, vec!["mods/clima/b.md", "mods/clima/sub/novo.md"]);
    }

    #[test]
    fn mexidos_sem_registro_devolve_vazio() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("mods/clima")).unwrap();
        fs::write(d.path().join("mods/clima/a.md"), "v1").unwrap();
        assert!(mexidos(d.path(), "mod:clima", "mods/clima")
            .unwrap()
            .is_empty());
    }
}
