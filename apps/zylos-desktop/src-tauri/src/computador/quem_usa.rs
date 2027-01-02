//! Quais programas estão com um arquivo aberto (105.3), perguntado ao Gerenciador de
//! Reinicialização do Windows. Só informa: nenhum programa é fechado por aqui.

use std::path::{Path, PathBuf};

/// Até quantos arquivos de uma pasta entram na pergunta.
const MAX_ARQUIVOS: usize = 500;
#[cfg(windows)]
const MAX_PROGRAMAS: usize = 5;

/// O arquivo, ou os arquivos dentro da pasta (sem seguir links). `true` = a lista foi cortada.
pub fn arquivos_de(p: &Path) -> (Vec<PathBuf>, bool) {
    if !p.is_dir() {
        return (vec![p.to_path_buf()], false);
    }
    let (mut achados, mut pastas) = (Vec::new(), vec![p.to_path_buf()]);
    while let Some(pasta) = pastas.pop() {
        for e in std::fs::read_dir(&pasta).into_iter().flatten().flatten() {
            let Ok(tipo) = e.file_type() else { continue };
            if tipo.is_dir() {
                pastas.push(e.path());
            } else if tipo.is_file() {
                if achados.len() == MAX_ARQUIVOS {
                    return (achados, true);
                }
                achados.push(e.path());
            }
        }
    }
    (achados, false)
}

/// Fora do Windows, arquivo aberto não impede mover nem apagar.
#[cfg(not(windows))]
pub fn programas(_arquivos: &[PathBuf]) -> Result<Vec<String>, String> {
    Err("só o Windows diz quem está com um arquivo aberto".into())
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "Gerenciador de Reinicialização do Windows por FFI; cada bloco tem SAFETY"
)]
pub fn programas(arquivos: &[PathBuf]) -> Result<Vec<String>, String> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
    use windows_sys::Win32::System::RestartManager::{
        RmEndSession, RmGetList, RmRegisterResources, RmStartSession, CCH_RM_SESSION_KEY,
        RM_PROCESS_INFO,
    };

    struct Sessao(u32);
    impl Drop for Sessao {
        fn drop(&mut self) {
            // SAFETY: só existe depois de um RmStartSession que deu certo.
            unsafe { RmEndSession(self.0) };
        }
    }

    if arquivos.is_empty() {
        return Ok(Vec::new());
    }
    let falha = |codigo: u32| {
        format!(
            "o Windows não disse quem usa o arquivo: {}",
            std::io::Error::from_raw_os_error(codigo as i32)
        )
    };
    let mut id = 0u32;
    // A chave tem CCH_RM_SESSION_KEY letras mais o zero do fim.
    let mut chave = [0u16; CCH_RM_SESSION_KEY as usize + 1];
    // SAFETY: `id` e `chave` vivem até a chamada acabar, e a chave tem o tamanho pedido.
    let r = unsafe { RmStartSession(&mut id, 0, chave.as_mut_ptr()) };
    if r != ERROR_SUCCESS {
        return Err(falha(r));
    }
    let sessao = Sessao(id);
    let nomes: Vec<Vec<u16>> = arquivos
        .iter()
        .map(|p| p.as_os_str().encode_wide().chain(Some(0)).collect())
        .collect();
    let ponteiros: Vec<*const u16> = nomes.iter().map(|n| n.as_ptr()).collect();
    // SAFETY: cada ponteiro é um texto terminado em zero, e todos vivem até a chamada acabar.
    let r = unsafe {
        RmRegisterResources(
            sessao.0,
            ponteiros.len() as u32,
            ponteiros.as_ptr(),
            0,
            null(),
            0,
            null(),
        )
    };
    if r != ERROR_SUCCESS {
        return Err(falha(r));
    }
    let mut lista: Vec<RM_PROCESS_INFO> = Vec::new();
    // A lista pode crescer entre a contagem e a leitura.
    for _ in 0..4 {
        let (mut precisa, mut cabem, mut motivo) = (0u32, lista.len() as u32, 0u32);
        let destino = if lista.is_empty() {
            null_mut()
        } else {
            lista.as_mut_ptr()
        };
        // SAFETY: `destino` tem `cabem` itens; os contadores vivem até a chamada acabar.
        let r = unsafe { RmGetList(sessao.0, &mut precisa, &mut cabem, destino, &mut motivo) };
        match r {
            ERROR_SUCCESS => {
                lista.truncate(cabem as usize);
                let mut achados: Vec<String> = Vec::new();
                for p in &lista {
                    let fim = p.strAppName.iter().position(|u| *u == 0);
                    let nome = String::from_utf16_lossy(
                        &p.strAppName[..fim.unwrap_or(p.strAppName.len())],
                    );
                    if !nome.is_empty() && !achados.contains(&nome) {
                        achados.push(nome);
                    }
                }
                achados.truncate(MAX_PROGRAMAS);
                return Ok(achados);
            }
            ERROR_MORE_DATA => {
                // SAFETY: RM_PROCESS_INFO só tem números e textos de tamanho fixo: zero vale.
                lista = vec![unsafe { std::mem::zeroed() }; precisa as usize + 4];
            }
            outro => return Err(falha(outro)),
        }
    }
    Err(falha(ERROR_MORE_DATA))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasta_vira_os_arquivos_de_dentro() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("b")).unwrap();
        std::fs::write(d.path().join("a.txt"), "a").unwrap();
        std::fs::write(d.path().join("b").join("c.txt"), "c").unwrap();
        assert_eq!(arquivos_de(d.path()).0.len(), 2);
        let so_um = d.path().join("a.txt");
        assert_eq!(arquivos_de(&so_um), (vec![so_um.clone()], false));
    }

    #[test]
    fn pasta_enorme_e_cortada_e_avisa() {
        let d = tempfile::tempdir().unwrap();
        for i in 0..=MAX_ARQUIVOS {
            std::fs::write(d.path().join(i.to_string()), "").unwrap();
        }
        let (achados, cortada) = arquivos_de(d.path());
        assert!(cortada && achados.len() == MAX_ARQUIVOS);
    }

    #[cfg(windows)]
    #[test]
    fn diz_quem_esta_com_o_arquivo_aberto() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("aberto.txt");
        let aberto = std::fs::File::create(&p).unwrap();
        assert!(!programas(std::slice::from_ref(&p)).unwrap().is_empty());
        drop(aberto);
        assert!(programas(&[p]).unwrap().is_empty());
    }
}
