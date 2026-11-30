//! "Mover dados" (19.C2): trocar a pasta de dados do desktop de lugar.
//!
//! A pasta padrão (`%APPDATA%\Zylos` e equivalentes, ou `ZYLOS_DESKTOP_DADOS`) é a **base**.
//! Quando os dados moram em outro lugar, a base guarda só `pasta-de-dados.txt` com o caminho
//! deles. Mover é: parar o gateway, copiar tudo para o destino, conferir a cópia (arquivos e
//! bytes), gravar o endereço e reabrir o app. A pasta antiga só é apagada na partida seguinte,
//! já com os dados abertos do lugar novo (`limpar_pendente`), porque o próprio app ainda tem
//! arquivos abertos nela (o log do dia).

use std::path::{Path, PathBuf};

/// Na base: o caminho absoluto da pasta de dados, quando ela não é a própria base.
pub const ENDERECO: &str = "pasta-de-dados.txt";
/// Na pasta de dados nova: a pasta antiga, para apagar na próxima partida.
pub const LIMPAR: &str = "limpar-pasta-antiga.txt";

/// A pasta de dados a partir da base: a do `pasta-de-dados.txt`, se ele aponta para uma pasta
/// que existe; senão a própria base.
pub fn resolver(base: &Path) -> PathBuf {
    std::fs::read_to_string(base.join(ENDERECO))
        .ok()
        .map(|t| PathBuf::from(t.trim()))
        .filter(|p| p.is_absolute() && p.is_dir())
        .unwrap_or_else(|| base.to_path_buf())
}

fn normal(p: &Path) -> PathBuf {
    // `canonicalize` só vale para o que existe: um destino novo é normalizado pelo pai.
    if let Ok(c) = p.canonicalize() {
        return c;
    }
    match (p.parent(), p.file_name()) {
        (Some(pai), Some(nome)) => normal(pai).join(nome),
        _ => p.to_path_buf(),
    }
}

/// A pasta só tem o `pasta-de-dados.txt` (ou nada)?
fn so_endereco(p: &Path) -> bool {
    std::fs::read_dir(p)
        .map(|it| it.filter_map(Result::ok).all(|e| e.file_name() == ENDERECO))
        .unwrap_or(true)
}

/// Confere se dá para mover `atual` para `destino`. Devolve o destino como veio: a forma
/// normalizada só serve para comparar (no Windows ela vira `\\?\C:\...`).
pub fn conferir_destino(base: &Path, atual: &Path, destino: &Path) -> Result<PathBuf, String> {
    if !destino.is_absolute() {
        return Err("escolha uma pasta com o caminho completo".into());
    }
    let (atual, destino_n, base_n) = (normal(atual), normal(destino), normal(base));
    if destino_n == atual {
        return Err("os dados já estão nessa pasta".into());
    }
    if destino_n.starts_with(&atual) {
        return Err("a pasta nova não pode ficar dentro da pasta de dados atual".into());
    }
    if atual.starts_with(&destino_n) {
        return Err("a pasta nova não pode conter a pasta de dados atual".into());
    }
    if destino_n.exists() {
        if !destino_n.is_dir() {
            return Err("o destino existe e não é uma pasta".into());
        }
        // Voltar para a base vale com ela só guardando o endereço.
        let vazia = if destino_n == base_n {
            so_endereco(&destino_n)
        } else {
            std::fs::read_dir(&destino_n)
                .map(|mut it| it.next().is_none())
                .unwrap_or(false)
        };
        if !vazia {
            return Err("escolha uma pasta vazia (ou que ainda não existe)".into());
        }
    }
    Ok(destino.to_path_buf())
}

/// Quantos arquivos e bytes há em `p` (sem o `pasta-de-dados.txt`). Links simbólicos não são
/// seguidos.
pub fn medir(p: &Path) -> std::io::Result<(u64, u64)> {
    let mut n = 0;
    let mut bytes = 0;
    for e in std::fs::read_dir(p)? {
        let e = e?;
        let t = e.file_type()?;
        if t.is_dir() {
            let (a, b) = medir(&e.path())?;
            n += a;
            bytes += b;
        } else if t.is_file() && e.file_name() != ENDERECO {
            n += 1;
            bytes += e.metadata()?.len();
        }
    }
    Ok((n, bytes))
}

/// Copia `de` para `para` e devolve quantos arquivos e bytes foram copiados.
fn copiar_pasta(de: &Path, para: &Path) -> std::io::Result<(u64, u64)> {
    std::fs::create_dir_all(para)?;
    let (mut n, mut bytes) = (0, 0);
    for e in std::fs::read_dir(de)? {
        let e = e?;
        let t = e.file_type()?;
        let alvo = para.join(e.file_name());
        if t.is_dir() {
            let (a, b) = copiar_pasta(&e.path(), &alvo)?;
            n += a;
            bytes += b;
        } else if t.is_file() && e.file_name() != ENDERECO {
            bytes += std::fs::copy(e.path(), &alvo)?;
            n += 1;
        }
    }
    Ok((n, bytes))
}

/// Copia os dados de `atual` para `destino` e confere a cópia: o destino tem que ter
/// exatamente os arquivos e bytes copiados, e pelo menos os arquivos que a origem tinha antes.
/// (O log do dia ainda cresce durante a cópia, então os bytes da origem não servem de régua.)
/// Em erro, o que foi copiado é apagado e nada muda.
pub fn copiar(atual: &Path, destino: &Path) -> Result<(u64, u64), String> {
    let antes = medir(atual).map_err(|e| format!("não deu para ler a pasta de dados: {e}"))?;
    let feito = copiar_pasta(atual, destino)
        .map_err(|e| format!("a cópia falhou: {e}"))
        .and_then(|copiado| {
            let depois =
                medir(destino).map_err(|e| format!("não deu para conferir a cópia: {e}"))?;
            if depois != copiado || depois.0 < antes.0 {
                return Err(format!(
                    "a cópia não confere: {} arquivos e {} bytes copiados, {} e {} no destino \
                     ({} arquivos na origem)",
                    copiado.0, copiado.1, depois.0, depois.1, antes.0
                ));
            }
            Ok(depois)
        });
    if feito.is_err() {
        desfazer_copia(destino);
    }
    feito
}

/// Apaga uma cópia que não deu certo, sem tocar no `pasta-de-dados.txt` (a base pode ser o
/// destino).
fn desfazer_copia(destino: &Path) {
    if let Ok(it) = std::fs::read_dir(destino) {
        for e in it.filter_map(Result::ok) {
            if e.file_name() == ENDERECO {
                continue;
            }
            let p = e.path();
            let _ = if p.is_dir() {
                std::fs::remove_dir_all(&p)
            } else {
                std::fs::remove_file(&p)
            };
        }
    }
}

fn gravar(caminho: &Path, texto: &str) -> std::io::Result<()> {
    let tmp = caminho.with_extension("novo");
    std::fs::write(&tmp, texto)?;
    std::fs::rename(&tmp, caminho)
}

/// Depois da cópia conferida: a base passa a apontar para o destino (ou deixa de apontar, se
/// o destino é a própria base) e o destino anota a pasta antiga para limpar.
pub fn trocar_endereco(base: &Path, atual: &Path, destino: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(base)?;
    gravar(&destino.join(LIMPAR), &atual.display().to_string())?;
    let endereco = base.join(ENDERECO);
    if normal(destino) == normal(base) {
        match std::fs::remove_file(&endereco) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        gravar(&endereco, &destino.display().to_string())
    }
}

/// Na partida: apaga a pasta antiga anotada em `<dados>/limpar-pasta-antiga.txt`. Se a pasta
/// antiga é a base, fica só o `pasta-de-dados.txt`. Devolve a pasta limpa.
pub fn limpar_pendente(base: &Path, dados: &Path) -> Option<PathBuf> {
    let marca = dados.join(LIMPAR);
    let antiga = PathBuf::from(std::fs::read_to_string(&marca).ok()?.trim());
    let _ = std::fs::remove_file(&marca);
    if !antiga.is_absolute() || normal(&antiga) == normal(dados) || !antiga.is_dir() {
        return None;
    }
    // Nunca apaga uma pasta que contém os dados atuais.
    if normal(dados).starts_with(normal(&antiga)) {
        return None;
    }
    if normal(&antiga) == normal(base) {
        desfazer_copia(&antiga);
    } else {
        std::fs::remove_dir_all(&antiga).ok()?;
    }
    Some(antiga)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arquivo(p: &Path, conteudo: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, conteudo).unwrap();
    }

    #[test]
    fn mover_ida_e_volta_com_limpeza() {
        let t = tempfile::tempdir().unwrap();
        let base = t.path().join("Zylos");
        arquivo(&base.join("desktop.json"), "{}");
        arquivo(&base.join("dados/memory.db"), "banco");
        arquivo(&base.join("logs/desktop.log"), "linha");
        assert_eq!(resolver(&base), base);

        // Ida para outro disco.
        let novo = t.path().join("D").join("ZylosDados");
        let destino = conferir_destino(&base, &base, &novo).unwrap();
        assert_eq!(copiar(&base, &destino).unwrap(), (3, 12));
        trocar_endereco(&base, &base, &destino).unwrap();
        assert_eq!(resolver(&base), destino);
        assert_eq!(
            std::fs::read_to_string(destino.join("dados/memory.db")).unwrap(),
            "banco"
        );
        // Partida seguinte: a base fica só com o endereço.
        assert_eq!(limpar_pendente(&base, &destino), Some(base.clone()));
        let sobrou: Vec<_> = std::fs::read_dir(&base)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(sobrou, vec![std::ffi::OsString::from(ENDERECO)]);
        assert!(!destino.join(LIMPAR).exists());
        assert_eq!(limpar_pendente(&base, &destino), None, "só uma vez");

        // Volta para a base: o endereço some e a pasta de fora é apagada depois.
        let volta = conferir_destino(&base, &destino, &base).unwrap();
        copiar(&destino, &volta).unwrap();
        trocar_endereco(&base, &destino, &volta).unwrap();
        assert_eq!(resolver(&base), base);
        assert_eq!(limpar_pendente(&base, &base), Some(destino.clone()));
        assert!(!destino.exists());
        assert_eq!(
            std::fs::read_to_string(base.join("dados/memory.db")).unwrap(),
            "banco"
        );
    }

    #[test]
    fn destinos_ruins_sao_recusados() {
        let t = tempfile::tempdir().unwrap();
        let base = t.path().join("Zylos");
        arquivo(&base.join("desktop.json"), "{}");
        let cheia = t.path().join("cheia");
        arquivo(&cheia.join("x"), "x");
        for (destino, trecho) in [
            (PathBuf::from("relativo"), "caminho completo"),
            (base.clone(), "já estão"),
            (base.join("sub"), "dentro"),
            (t.path().to_path_buf(), "conter"),
            (cheia.clone(), "vazia"),
            (cheia.join("x"), "não é uma pasta"),
        ] {
            let e = conferir_destino(&base, &base, &destino).unwrap_err();
            assert!(e.contains(trecho), "{destino:?}: {e}");
        }
        // Pasta vazia e pasta que ainda não existe servem.
        let vazia = t.path().join("vazia");
        std::fs::create_dir_all(&vazia).unwrap();
        assert!(conferir_destino(&base, &base, &vazia).is_ok());
        assert!(conferir_destino(&base, &base, &t.path().join("nova/funda")).is_ok());
    }

    #[test]
    fn endereco_quebrado_volta_para_a_base() {
        let t = tempfile::tempdir().unwrap();
        let base = t.path().join("Zylos");
        arquivo(&base.join(ENDERECO), "/nao/existe/mais");
        assert_eq!(resolver(&base), base);
        arquivo(&base.join(ENDERECO), "relativo/x");
        assert_eq!(resolver(&base), base);
    }

    #[test]
    fn limpeza_nunca_apaga_quem_contem_os_dados() {
        let t = tempfile::tempdir().unwrap();
        let base = t.path().join("Zylos");
        let dados = t.path().join("fora/dados");
        std::fs::create_dir_all(&base).unwrap();
        arquivo(
            &dados.join(LIMPAR),
            &t.path().join("fora").display().to_string(),
        );
        assert_eq!(limpar_pendente(&base, &dados), None);
        assert!(dados.is_dir());
    }
}
