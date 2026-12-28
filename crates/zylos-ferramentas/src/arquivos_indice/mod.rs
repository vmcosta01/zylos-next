//! Acha arquivos pelo nome, dentro de uma pasta, na hora.
//!
//! Quase toda pasta de projeto é pequena, e andar por ela resolve em menos de meio segundo. No
//! Windows, quando não resolve, o zylos monta um índice dos nomes na memória e o mantém em dia pelo
//! diário de mudanças do disco (USN):
//!
//! - com direito de administrador (por exemplo, quando o zylos roda como serviço), o índice vem da
//!   tabela de arquivos do NTFS (MFT), em segundos, e vale para o disco inteiro;
//! - sem administrador, ele nasce andando uma vez pela pasta, e vale só para ela. O diário é lido
//!   pela porta que o Windows abre a qualquer pessoa, que diz em que pasta algo mudou, mas não o
//!   nome: a pasta é lida de novo.
//!
//! O zylos nunca pede elevação. O índice não vai para o disco e some depois de 10 minutos sem uso.
//! Nos outros sistemas a busca só anda pelas pastas.

#[cfg(any(windows, test))]
mod indice;
#[cfg(windows)]
mod ntfs;
#[cfg(windows)]
mod pelo_indice;
mod procura;
#[cfg(any(windows, test))]
mod usn;

pub(crate) use procura::{ordenar, Achado, Procura};

use std::path::Path;
use std::time::{Duration, Instant};

/// Andar por mais tempo que isto só vale a pena se não houver índice.
#[cfg(windows)]
const PASSADA_RAPIDA: Duration = Duration::from_millis(400);
const PASSADA_LONGA: Duration = Duration::from_secs(20);
/// Quantos achados a passada guarda antes de ficar só com os melhores.
const MAX_GUARDADOS: usize = 20_000;

#[derive(Debug, thiserror::Error)]
pub(crate) enum ErroBusca {
    #[error("a busca foi cancelada")]
    Cancelada,
    #[error("não deu para abrir a pasta: {0}")]
    Pasta(#[from] std::io::Error),
}

#[derive(Debug)]
pub(crate) struct Busca {
    /// Os melhores primeiro.
    pub(crate) achados: Vec<Achado>,
    /// Quantos casaram, contando os que não couberam em `achados`.
    pub(crate) total: usize,
    /// `false` quando o tempo acabou antes de ver tudo.
    pub(crate) completa: bool,
}

/// Bloqueia: chame fora do laço do tokio. `parar` é conferido o tempo todo.
pub(crate) fn achar(
    base: &Path,
    procura: &Procura,
    teto: usize,
    parar: &dyn Fn() -> bool,
) -> Result<Busca, ErroBusca> {
    std::fs::read_dir(base)?;
    #[cfg(windows)]
    {
        use pelo_indice::Montar;
        let pelo_indice = |montar| pelo_indice::achar(base, procura, teto, parar, montar, true);
        if let Some(busca) = pelo_indice(Montar::Nao)? {
            return Ok(busca);
        }
        let busca = andar(base, procura, teto, parar, PASSADA_RAPIDA)?;
        if busca.completa {
            return Ok(busca);
        }
        if let Some(busca) = pelo_indice(Montar::SeFaltar)? {
            return Ok(busca);
        }
    }
    andar(base, procura, teto, parar, PASSADA_LONGA)
}

fn andar(
    base: &Path,
    procura: &Procura,
    teto: usize,
    parar: &dyn Fn() -> bool,
    prazo: Duration,
) -> Result<Busca, ErroBusca> {
    let comeco = Instant::now();
    let mut busca = Busca {
        achados: Vec::new(),
        total: 0,
        completa: true,
    };
    // Pasta sem permissão de leitura fica de fora, como em `arquivos.procurar`.
    let itens = walkdir::WalkDir::new(base)
        .min_depth(1)
        .into_iter()
        .flatten();
    for item in itens {
        if parar() {
            return Err(ErroBusca::Cancelada);
        }
        if comeco.elapsed() >= prazo {
            busca.completa = false;
            break;
        }
        if !procura.casa(&item.file_name().to_string_lossy()) {
            continue;
        }
        busca.total += 1;
        let relativo = item.path().strip_prefix(base).unwrap_or(item.path());
        busca.achados.push(Achado {
            caminho: relativo.to_string_lossy().replace('\\', "/"),
            pasta: item.file_type().is_dir(),
        });
        if busca.achados.len() >= MAX_GUARDADOS.max(teto * 2) {
            ordenar(&mut busca.achados, procura);
            busca.achados.truncate(teto);
        }
    }
    ordenar(&mut busca.achados, procura);
    busca.achados.truncate(teto);
    Ok(busca)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_nas_subpastas_e_o_total_passa_do_teto() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(pasta.path().join("a/b")).unwrap();
        for nome in [
            "z contrato.txt",
            "a/contrato.txt",
            "a/b/meu contrato.txt",
            "a/outro.txt",
        ] {
            std::fs::write(pasta.path().join(nome), "").unwrap();
        }
        let procura = Procura::nova("contrato").unwrap();
        let busca = achar(pasta.path(), &procura, 2, &|| false).unwrap();
        let caminhos: Vec<&str> = busca.achados.iter().map(|a| a.caminho.as_str()).collect();
        assert_eq!(caminhos, ["a/contrato.txt", "z contrato.txt"]);
        assert_eq!(busca.total, 3);
        assert!(busca.completa);
    }

    #[test]
    fn cancelar_para_a_busca() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::write(pasta.path().join("a.txt"), "").unwrap();
        let busca = achar(pasta.path(), &Procura::nova("a").unwrap(), 10, &|| true);
        assert!(matches!(busca, Err(ErroBusca::Cancelada)));
    }

    #[test]
    fn pasta_que_nao_existe_da_erro() {
        let pasta = tempfile::tempdir().unwrap();
        let busca = achar(
            &pasta.path().join("nada"),
            &Procura::nova("a").unwrap(),
            10,
            &|| false,
        );
        assert!(matches!(busca, Err(ErroBusca::Pasta(_))));
    }
}
