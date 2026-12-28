//! As chamadas ao Windows: a tabela de arquivos do NTFS, o diário de mudanças (USN) e a lista de
//! uma pasta com os ids.
#![allow(unsafe_code, reason = "chamadas ao NTFS pela API do Windows")]

use super::indice::ItemLido;
use super::usn::{ler_bloco, ler_u32, ler_u64, ler_utf16, Registro};
use std::fs::{File, OpenOptions};
use std::io::{Error, ErrorKind, Result};
use std::mem::{offset_of, size_of, size_of_val, MaybeUninit};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::Path;
use std::ptr;
use windows_sys::Win32::Foundation::{
    ERROR_HANDLE_EOF, ERROR_JOURNAL_DELETE_IN_PROGRESS, ERROR_JOURNAL_NOT_ACTIVE,
    ERROR_NO_MORE_FILES, GENERIC_READ, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    FileIdBothDirectoryInfo, FileIdType, GetFileInformationByHandle, GetFileInformationByHandleEx,
    GetVolumeInformationW, GetVolumeNameForVolumeMountPointW, GetVolumePathNameW, OpenFileById,
    BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_ID_BOTH_DIR_INFO, FILE_ID_DESCRIPTOR, FILE_ID_DESCRIPTOR_0,
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, FILE_TRAVERSE, SYNCHRONIZE,
};
use windows_sys::Win32::System::Ioctl::{
    FSCTL_ENUM_USN_DATA, FSCTL_QUERY_USN_JOURNAL, FSCTL_READ_UNPRIVILEGED_USN_JOURNAL,
    FSCTL_READ_USN_JOURNAL, MFT_ENUM_DATA_V0, READ_USN_JOURNAL_DATA_V0, USN_REASON_FILE_CREATE,
    USN_REASON_FILE_DELETE, USN_REASON_HARD_LINK_CHANGE, USN_REASON_RENAME_NEW_NAME,
    USN_REASON_RENAME_OLD_NAME,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

const MOTIVOS: u32 = USN_REASON_FILE_CREATE
    | USN_REASON_FILE_DELETE
    | USN_REASON_RENAME_OLD_NAME
    | USN_REASON_RENAME_NEW_NAME
    | USN_REASON_HARD_LINK_CHANGE;

/// Na marca de um REPARSE_POINT, diz que ele é um atalho para outro nome (link ou junção). As
/// pastas do OneDrive são REPARSE_POINT sem isto.
const MARCA_DE_ATALHO: u32 = 0x2000_0000;

pub(crate) struct Volume {
    arquivo: File,
    nome: String,
    administrador: bool,
}

impl Volume {
    /// O volume NTFS onde a pasta está; `None` se não é NTFS local ou não tem diário ativo.
    pub(crate) fn da_pasta(pasta: &Path, tentar_administrador: bool) -> Result<Option<Self>> {
        let Some(nome) = nome_do_volume(pasta)? else {
            return Ok(None);
        };
        let aberto = if tentar_administrador {
            match abrir(Path::new(&nome), GENERIC_READ) {
                Err(erro) if erro.kind() == ErrorKind::PermissionDenied => None,
                resultado => Some(resultado?),
            }
        } else {
            None
        };
        let administrador = aberto.is_some();
        let arquivo = match aberto {
            Some(arquivo) => arquivo,
            None => abrir(Path::new(&nome), FILE_TRAVERSE)?,
        };
        let volume = Self {
            arquivo,
            nome,
            administrador,
        };
        match volume.diario() {
            Ok(_) => Ok(Some(volume)),
            Err(erro)
                if e_o_erro(&erro, ERROR_JOURNAL_NOT_ACTIVE)
                    || e_o_erro(&erro, ERROR_JOURNAL_DELETE_IN_PROGRESS) =>
            {
                Ok(None)
            }
            Err(erro) => Err(erro),
        }
    }

    /// `\\?\Volume{...}`: não muda quando a letra do disco muda.
    pub(crate) fn nome(&self) -> &str {
        &self.nome
    }

    /// Aberto com direito de ler a tabela de arquivos inteira.
    pub(crate) fn administrador(&self) -> bool {
        self.administrador
    }

    /// O identificador do diário e a posição em que entra a próxima mudança.
    pub(crate) fn diario(&self) -> Result<(u64, i64)> {
        // USN_JOURNAL_DATA_V0 são sete números de 64 bits: UsnJournalID, FirstUsn, NextUsn...
        let mut dados = [0; 7];
        pedir(&self.arquivo, FSCTL_QUERY_USN_JOURNAL, &(), &mut dados)?;
        Ok((dados[0], dados[2].cast_signed()))
    }

    /// Um bloco de mudanças a partir de `desde`, e de onde continuar. Sem administrador, os
    /// registros vêm sem o nome.
    pub(crate) fn mudancas(&self, diario: u64, desde: i64) -> Result<(i64, Vec<Registro>)> {
        let codigo = if self.administrador {
            FSCTL_READ_USN_JOURNAL
        } else {
            FSCTL_READ_UNPRIVILEGED_USN_JOURNAL
        };
        let pedido = READ_USN_JOURNAL_DATA_V0 {
            StartUsn: desde,
            ReasonMask: MOTIVOS,
            ReturnOnlyOnClose: 0,
            Timeout: 0,
            BytesToWaitFor: 0,
            UsnJournalID: diario,
        };
        let mut memoria = vec![0; 256 * 1024 / 8];
        let bloco = pedir(&self.arquivo, codigo, &pedido, &mut memoria)?;
        let (proxima, registros) = ler_bloco(bloco).map_err(Error::other)?;
        Ok((proxima.cast_signed(), registros))
    }

    /// Passa pela tabela de arquivos inteira, um bloco por vez. Só com administrador.
    pub(crate) fn enumerar(&self, mut cada: impl FnMut(Vec<Registro>)) -> Result<()> {
        let mut pedido = MFT_ENUM_DATA_V0 {
            StartFileReferenceNumber: 0,
            LowUsn: 0,
            HighUsn: i64::MAX,
        };
        let mut memoria = vec![0; 1024 * 1024 / 8];
        loop {
            let bloco = match pedir(&self.arquivo, FSCTL_ENUM_USN_DATA, &pedido, &mut memoria) {
                Err(erro) if e_o_erro(&erro, ERROR_HANDLE_EOF) => return Ok(()),
                resultado => resultado?,
            };
            let (proxima, registros) = ler_bloco(bloco).map_err(Error::other)?;
            cada(registros);
            pedido.StartFileReferenceNumber = proxima;
        }
    }
}

fn e_o_erro(erro: &Error, codigo: u32) -> bool {
    erro.raw_os_error() == Some(codigo.cast_signed())
}

fn abrir(caminho: &Path, acesso: u32) -> Result<File> {
    OpenOptions::new()
        .access_mode(acesso)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(caminho)
}

/// `None` se a pasta não está num volume NTFS deste computador.
fn nome_do_volume(pasta: &Path) -> Result<Option<String>> {
    let pasta: Vec<u16> = pasta.as_os_str().encode_wide().chain([0]).collect();
    let mut montagem = vec![0_u16; pasta.len().max(261)];
    // SAFETY: `pasta` termina em zero e `montagem` tem o tamanho informado; as duas vivem até o
    // fim da chamada.
    let deu =
        unsafe { GetVolumePathNameW(pasta.as_ptr(), montagem.as_mut_ptr(), montagem.len() as u32) };
    if deu == 0 {
        return Err(Error::last_os_error());
    }
    let mut nome = [0_u16; 64];
    // SAFETY: a chamada anterior deixou `montagem` terminada em zero e `nome` tem o tamanho
    // informado.
    let deu = unsafe {
        GetVolumeNameForVolumeMountPointW(montagem.as_ptr(), nome.as_mut_ptr(), nome.len() as u32)
    };
    if deu == 0 {
        // Pasta de rede, por exemplo.
        return Ok(None);
    }
    let mut sistema = [0_u16; 32];
    // SAFETY: `nome` termina em zero, `sistema` tem o tamanho informado, e a documentação aceita
    // nulo em tudo o que não se quer saber.
    let deu = unsafe {
        GetVolumeInformationW(
            nome.as_ptr(),
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            sistema.as_mut_ptr(),
            sistema.len() as u32,
        )
    };
    if deu == 0 {
        return Err(Error::last_os_error());
    }
    // Com a barra do fim, abriria a pasta raiz no lugar do volume.
    let nome = ate_o_zero(&nome).trim_end_matches('\\').to_owned();
    Ok((ate_o_zero(&sistema) == "NTFS").then_some(nome))
}

fn ate_o_zero(texto: &[u16]) -> String {
    let fim = texto.iter().position(|&u| u == 0).unwrap_or(texto.len());
    String::from_utf16_lossy(&texto[..fim])
}

/// Faz o pedido ao volume e devolve a parte da memória que o Windows preencheu. `P` é a estrutura
/// que o código pede, ou `()`.
fn pedir<'m, P>(
    volume: &File,
    codigo: u32,
    pedido: &P,
    memoria: &'m mut [u64],
) -> Result<&'m [u8]> {
    let mut preenchidos = 0;
    // SAFETY: os dois ponteiros vêm de referências vivas, com o tamanho exato de cada uma; a
    // memória é alinhada em 8, como os registros USN pedem; e, sem OVERLAPPED, a chamada só volta
    // quando acabou de usar tudo.
    let deu = unsafe {
        DeviceIoControl(
            volume.as_raw_handle(),
            codigo,
            ptr::from_ref(pedido).cast(),
            size_of::<P>() as u32,
            memoria.as_mut_ptr().cast(),
            size_of_val(memoria) as u32,
            &mut preenchidos,
            ptr::null_mut(),
        )
    };
    if deu == 0 {
        return Err(Error::last_os_error());
    }
    let bytes = em_bytes(memoria);
    Ok(&bytes[..bytes.len().min(preenchidos as usize)])
}

fn em_bytes(memoria: &[u64]) -> &[u8] {
    // SAFETY: é a mesma memória, com o mesmo tamanho e a mesma vida; todo byte de um `u64` é um
    // `u8` válido.
    unsafe { std::slice::from_raw_parts(memoria.as_ptr().cast(), size_of_val(memoria)) }
}

pub(crate) fn id_da_pasta(pasta: &Path) -> Result<u64> {
    let arquivo = abrir(pasta, FILE_READ_ATTRIBUTES)?;
    let mut dados = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // SAFETY: o arquivo está aberto e `dados` tem o tamanho da estrutura que a chamada preenche.
    let deu = unsafe { GetFileInformationByHandle(arquivo.as_raw_handle(), dados.as_mut_ptr()) };
    if deu == 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: a chamada deu certo, então preencheu a estrutura inteira.
    let dados = unsafe { dados.assume_init() };
    Ok(u64::from(dados.nFileIndexHigh) << 32 | u64::from(dados.nFileIndexLow))
}

/// Abre uma pasta para ler a lista dela.
pub(super) fn abrir_pasta(pasta: &Path) -> Result<File> {
    abrir(pasta, FILE_LIST_DIRECTORY)
}

/// O mesmo, pelo id. `vizinha` é qualquer pasta aberta do mesmo volume.
pub(super) fn abrir_pasta_por_id(vizinha: &File, id: u64) -> Result<File> {
    let qual = FILE_ID_DESCRIPTOR {
        dwSize: size_of::<FILE_ID_DESCRIPTOR>() as u32,
        Type: FileIdType,
        Anonymous: FILE_ID_DESCRIPTOR_0 {
            FileId: id.cast_signed(),
        },
    };
    // SAFETY: `vizinha` está aberta, `qual` vive até o fim da chamada, e a documentação aceita
    // nulo nos atributos de segurança.
    let aberta = unsafe {
        OpenFileById(
            vizinha.as_raw_handle(),
            &qual,
            FILE_LIST_DIRECTORY | SYNCHRONIZE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            ptr::null(),
            FILE_FLAG_BACKUP_SEMANTICS,
        )
    };
    if aberta == INVALID_HANDLE_VALUE {
        return Err(Error::last_os_error());
    }
    // SAFETY: a pasta acabou de ser aberta e ninguém mais a fecha.
    Ok(unsafe { File::from_raw_handle(aberta) })
}

pub(super) fn listar_com_id(pasta: &File) -> Result<Vec<ItemLido>> {
    let mut memoria = vec![0_u64; 64 * 1024 / 8];
    let mut itens = Vec::new();
    loop {
        // SAFETY: a pasta está aberta e a memória, alinhada em 8, tem o tamanho informado.
        let deu = unsafe {
            GetFileInformationByHandleEx(
                pasta.as_raw_handle(),
                FileIdBothDirectoryInfo,
                memoria.as_mut_ptr().cast(),
                size_of_val(memoria.as_slice()) as u32,
            )
        };
        if deu == 0 {
            let erro = Error::last_os_error();
            return if e_o_erro(&erro, ERROR_NO_MORE_FILES) {
                Ok(itens)
            } else {
                Err(erro)
            };
        }
        ler_lista(em_bytes(&memoria), &mut itens)
            .ok_or_else(|| Error::other("lista de pasta cortada"))?;
    }
}

/// Lê um bloco de FILE_ID_BOTH_DIR_INFO; `None` se algum registro sai da memória.
fn ler_lista(bloco: &[u8], itens: &mut Vec<ItemLido>) -> Option<()> {
    let mut resto = bloco;
    loop {
        let atributos = ler_u32(resto, offset_of!(FILE_ID_BOTH_DIR_INFO, FileAttributes))?;
        let tamanho_nome = ler_u32(resto, offset_of!(FILE_ID_BOTH_DIR_INFO, FileNameLength))?;
        // Num REPARSE_POINT, este campo traz a marca dele.
        let marca = ler_u32(resto, offset_of!(FILE_ID_BOTH_DIR_INFO, EaSize))?;
        let nome = ler_utf16(
            resto,
            offset_of!(FILE_ID_BOTH_DIR_INFO, FileName),
            tamanho_nome as usize,
        )?;
        if nome != "." && nome != ".." {
            itens.push(ItemLido {
                id: ler_u64(resto, offset_of!(FILE_ID_BOTH_DIR_INFO, FileId))?,
                nome,
                pasta: atributos & FILE_ATTRIBUTE_DIRECTORY != 0,
                link: atributos & FILE_ATTRIBUTE_REPARSE_POINT != 0 && marca & MARCA_DE_ATALHO != 0,
            });
        }
        match ler_u32(resto, offset_of!(FILE_ID_BOTH_DIR_INFO, NextEntryOffset))? {
            0 => return Some(()),
            proximo => resto = resto.get(proximo as usize..)?,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::os::windows::io::OwnedHandle;
    use windows_sys::Win32::Security::{
        CreateRestrictedToken, CreateWellKnownSid, ImpersonateLoggedOnUser, RevertToSelf,
        WinBuiltinAdministratorsSid, DISABLE_MAX_PRIVILEGE, SECURITY_MAX_SID_SIZE,
        SID_AND_ATTRIBUTES, TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_IMPERSONATE, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    #[test]
    fn a_lista_traz_nomes_e_ids() {
        let pasta = tempfile::tempdir().unwrap();
        let subpasta = pasta.path().join("sub");
        std::fs::create_dir(&subpasta).unwrap();
        std::fs::write(pasta.path().join("petição.txt"), "").unwrap();

        let aberta = abrir_pasta(pasta.path()).unwrap();
        let mut itens = listar_com_id(&aberta).unwrap();
        itens.sort_by(|a, b| a.nome.cmp(&b.nome));
        let resumo: Vec<_> = itens
            .iter()
            .map(|i| (i.nome.as_str(), i.pasta, i.link))
            .collect();
        assert_eq!(
            resumo,
            [("petição.txt", false, false), ("sub", true, false)]
        );
        assert_eq!(itens[1].id, id_da_pasta(&subpasta).unwrap());

        std::fs::write(subpasta.join("dentro.txt"), "").unwrap();
        let pelo_id = abrir_pasta_por_id(&aberta, itens[1].id).unwrap();
        assert_eq!(listar_com_id(&pelo_id).unwrap()[0].nome, "dentro.txt");
    }

    #[test]
    fn a_lista_marca_o_link_para_outra_pasta() {
        let destino = tempfile::tempdir().unwrap();
        let pasta = tempfile::tempdir().unwrap();
        let link = pasta.path().join("atalho");
        if let Err(erro) = std::os::windows::fs::symlink_dir(destino.path(), link) {
            eprintln!("pulado: esta pessoa não pode criar links ({erro})");
            return;
        }
        let itens = listar_com_id(&abrir_pasta(pasta.path()).unwrap()).unwrap();
        assert_eq!(itens.len(), 1);
        assert!(itens[0].pasta && itens[0].link);
    }

    #[test]
    fn a_tabela_de_arquivos_traz_o_que_existe() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::write(pasta.path().join("na tabela.txt"), "").unwrap();
        let Some(volume) = Volume::da_pasta(pasta.path(), true).unwrap() else {
            eprintln!("pulado: a pasta temporária não está num NTFS com diário");
            return;
        };
        if !volume.administrador() {
            eprintln!("pulado: precisa de administrador");
            return;
        }
        let mut pais = Vec::new();
        volume
            .enumerar(|registros| {
                pais.extend(
                    registros
                        .iter()
                        .filter(|r| r.nome == "na tabela.txt")
                        .map(|r| r.pai),
                );
            })
            .unwrap();
        assert!(pais.contains(&id_da_pasta(pasta.path()).unwrap()));
    }

    #[test]
    fn sem_administrador_o_diario_diz_em_que_pasta_mudou() {
        let pasta = tempfile::tempdir().unwrap();
        sem_administrador(|| {
            let Some(volume) = Volume::da_pasta(pasta.path(), true).unwrap() else {
                eprintln!("pulado: a pasta temporária não está num NTFS com diário");
                return;
            };
            assert!(!volume.administrador());
            let (diario, mut posicao) = volume.diario().unwrap();
            std::fs::write(pasta.path().join("novo.txt"), "").unwrap();
            let (_, fim) = volume.diario().unwrap();

            let mut pais = Vec::new();
            while posicao < fim {
                let (proxima, registros) = volume.mudancas(diario, posicao).unwrap();
                assert!(proxima > posicao);
                posicao = proxima;
                pais.extend(registros.iter().map(|r| r.pai));
            }
            let id = id_da_pasta(pasta.path()).unwrap();
            assert!(pais.contains(&id));

            let vizinha = abrir_pasta(pasta.path()).unwrap();
            let aberta = abrir_pasta_por_id(&vizinha, id).unwrap();
            assert_eq!(listar_com_id(&aberta).unwrap()[0].nome, "novo.txt");
        });
    }

    /// Roda `f` como a mesma pessoa, mas fora do grupo de administradores e sem privilégios.
    fn sem_administrador(f: impl FnOnce()) {
        struct Volta;
        impl Drop for Volta {
            fn drop(&mut self) {
                // SAFETY: não recebe nada; só desfaz o ImpersonateLoggedOnUser desta thread.
                assert_ne!(unsafe { RevertToSelf() }, 0);
            }
        }

        let mut sid = [0_u64; (SECURITY_MAX_SID_SIZE as usize).div_ceil(8)];
        let mut tamanho = size_of_val(&sid) as u32;
        // SAFETY: `sid` tem o tamanho informado, que é o maior que um SID pode ter.
        let deu = unsafe {
            CreateWellKnownSid(
                WinBuiltinAdministratorsSid,
                ptr::null_mut(),
                sid.as_mut_ptr().cast(),
                &mut tamanho,
            )
        };
        assert_ne!(deu, 0, "{}", Error::last_os_error());

        let acesso = TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY | TOKEN_IMPERSONATE;
        let mut token = ptr::null_mut();
        // SAFETY: GetCurrentProcess sempre vale, e `token` recebe o resultado.
        let deu = unsafe { OpenProcessToken(GetCurrentProcess(), acesso, &mut token) };
        assert_ne!(deu, 0, "{}", Error::last_os_error());
        // SAFETY: o token acabou de ser aberto e ninguém mais o fecha.
        let token = unsafe { OwnedHandle::from_raw_handle(token) };

        let administradores = SID_AND_ATTRIBUTES {
            Sid: sid.as_mut_ptr().cast(),
            Attributes: 0,
        };
        let mut restrito = ptr::null_mut();
        // SAFETY: o token está aberto, a lista tem um item, vivo até o fim da chamada, e as outras
        // duas listas são vazias.
        let deu = unsafe {
            CreateRestrictedToken(
                token.as_raw_handle(),
                DISABLE_MAX_PRIVILEGE,
                1,
                &administradores,
                0,
                ptr::null(),
                0,
                ptr::null(),
                &mut restrito,
            )
        };
        assert_ne!(deu, 0, "{}", Error::last_os_error());
        // SAFETY: o token acabou de ser criado e ninguém mais o fecha.
        let restrito = unsafe { OwnedHandle::from_raw_handle(restrito) };
        // SAFETY: o token está aberto; `Volta` desfaz a troca mesmo se `f` entrar em pânico.
        let deu = unsafe { ImpersonateLoggedOnUser(restrito.as_raw_handle()) };
        assert_ne!(deu, 0, "{}", Error::last_os_error());
        let _volta = Volta;
        f();
    }
}
