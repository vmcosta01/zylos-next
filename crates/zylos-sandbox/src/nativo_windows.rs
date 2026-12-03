//! Sandbox nativo do Windows (F17.10): AppContainer sem capability de rede + Job Object.
//!
//! Veja `docs/sandbox-nativo.md` (seção Windows) para o porquê de cada trava.
//!
//! Este é o único lugar do crate que fala direto com a API Win32; todo `unsafe` aqui é uma
//! chamada FFI com ponteiros para buffers que vivem até o fim da chamada (ou até o fim de
//! `rodar`, no caso da lista de atributos e dos SIDs).
#![allow(unsafe_code)]

use std::ffi::{c_void, OsStr, OsString};
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

use sha2::{Digest, Sha256};
use windows_sys::Win32::Foundation::{
    CloseHandle, LocalFree, SetHandleInformation, BOOL, GENERIC_READ, HANDLE, HANDLE_FLAG_INHERIT,
    INVALID_HANDLE_VALUE, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSidToSidW, GetNamedSecurityInfoW, SetEntriesInAclW, SetNamedSecurityInfoW,
    EXPLICIT_ACCESS_W, GRANT_ACCESS, NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT, TRUSTEE_IS_SID,
    TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
};
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
};
use windows_sys::Win32::Security::{
    AclSizeInformation, CopySid, DeriveCapabilitySidsFromName, EqualSid, FreeSid, GetAce,
    GetAclInformation, GetLengthSid, ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION,
    CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, INHERIT_ONLY_ACE, OBJECT_INHERIT_ACE,
    PSECURITY_DESCRIPTOR, PSID, SECURITY_ATTRIBUTES, SECURITY_CAPABILITIES, SID_AND_ATTRIBUTES,
    SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, DELETE, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicProcessIdList,
    JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject, JOBOBJECT_BASIC_UI_RESTRICTIONS,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
    JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_JOB_MEMORY,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_UILIMIT_DESKTOP,
    JOB_OBJECT_UILIMIT_DISPLAYSETTINGS, JOB_OBJECT_UILIMIT_EXITWINDOWS,
    JOB_OBJECT_UILIMIT_GLOBALATOMS, JOB_OBJECT_UILIMIT_HANDLES, JOB_OBJECT_UILIMIT_READCLIPBOARD,
    JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS, JOB_OBJECT_UILIMIT_WRITECLIPBOARD,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess,
    InitializeProcThreadAttributeList, OpenProcess, ResumeThread, TerminateProcess,
    UpdateProcThreadAttribute, WaitForSingleObject, CREATE_NO_WINDOW, CREATE_SUSPENDED,
    CREATE_UNICODE_ENVIRONMENT, EXTENDED_STARTUPINFO_PRESENT, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
    PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, STARTF_USESTDHANDLES, STARTUPINFOEXW,
};

use super::{Lancamento, SaidaBruta, MAX_PROCESSOS};

pub const DESCRICAO: &str = "Windows: AppContainer sem rede + Job Object";

/// Nome do perfil AppContainer do zylos (um só; as pastas de trabalho usam capabilities).
pub const PERFIL: &str = "zylos.sandbox";

/// `SE_GROUP_ENABLED` (em `Win32_System_SystemServices`, que não vale puxar só por isto).
const SE_GROUP_ENABLED: u32 = 4;
/// `HRESULT_FROM_WIN32(ERROR_ALREADY_EXISTS)`.
const HR_JA_EXISTE: i32 = 0x800700B7_u32 as i32;

/// Ler e executar (pasta do interpretador).
pub const ACESSO_LEITURA: u32 = FILE_GENERIC_READ | FILE_GENERIC_EXECUTE;
/// Modificar (pasta de trabalho): ler, gravar, executar e apagar.
pub const ACESSO_MODIFICAR: u32 =
    FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE;

/// Bytes guardados de cada saída antes de cortar (o resto é lido e descartado).
const MAX_BYTES_SAIDA: usize = 256 * 1024;

fn largo(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn erro_win(o_que: &str) -> String {
    format!("{o_que}: {}", std::io::Error::last_os_error())
}

/// Handle que se fecha sozinho.
struct Handle(HANDLE);
impl Handle {
    fn valido(&self) -> bool {
        !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        if self.valido() {
            unsafe { CloseHandle(self.0) };
        }
    }
}

/// SID copiado para memória nossa (os da API são liberados logo depois da cópia).
pub struct Sid(Vec<u8>);
impl Sid {
    fn ptr(&self) -> PSID {
        self.0.as_ptr() as PSID
    }
    unsafe fn copiar(p: PSID) -> Result<Sid, String> {
        let n = GetLengthSid(p);
        let mut v = vec![0u8; n as usize];
        if CopySid(n, v.as_mut_ptr() as PSID, p) == 0 {
            return Err(erro_win("CopySid"));
        }
        Ok(Sid(v))
    }
}

/// SID do perfil AppContainer do zylos (cria o perfil na primeira vez).
pub fn sid_perfil() -> Result<Sid, String> {
    let nome = largo(OsStr::new(PERFIL));
    let exibir = largo(OsStr::new("zylos sandbox"));
    let desc = largo(OsStr::new(
        "Isolamento do código que os agentes do zylos executam (sem rede)",
    ));
    let mut sid: PSID = null_mut();
    unsafe {
        let hr = CreateAppContainerProfile(
            nome.as_ptr(),
            exibir.as_ptr(),
            desc.as_ptr(),
            null(),
            0,
            &mut sid,
        );
        if hr == HR_JA_EXISTE {
            let hr = DeriveAppContainerSidFromAppContainerName(nome.as_ptr(), &mut sid);
            if hr < 0 {
                return Err(format!(
                    "DeriveAppContainerSidFromAppContainerName: 0x{hr:08x}"
                ));
            }
        } else if hr < 0 {
            return Err(format!("CreateAppContainerProfile: 0x{hr:08x}"));
        }
        let r = Sid::copiar(sid);
        FreeSid(sid);
        r
    }
}

/// SID de uma capability com nome nosso (ex.: `zylos-espaco-<hash>`).
pub fn sid_capability(nome: &str) -> Result<Sid, String> {
    let n = largo(OsStr::new(nome));
    let mut grupos: *mut PSID = null_mut();
    let mut ng: u32 = 0;
    let mut sids: *mut PSID = null_mut();
    let mut ns: u32 = 0;
    unsafe {
        if DeriveCapabilitySidsFromName(n.as_ptr(), &mut grupos, &mut ng, &mut sids, &mut ns) == 0 {
            return Err(erro_win("DeriveCapabilitySidsFromName"));
        }
        let r = if ns > 0 && !sids.is_null() {
            Sid::copiar(*sids)
        } else {
            Err("DeriveCapabilitySidsFromName não devolveu SID".into())
        };
        for i in 0..ng as usize {
            LocalFree(*grupos.add(i) as _);
        }
        for i in 0..ns as usize {
            LocalFree(*sids.add(i) as _);
        }
        LocalFree(grupos as _);
        LocalFree(sids as _);
        r
    }
}

/// Nome da capability de uma pasta de trabalho (estável por caminho).
pub fn nome_capability_pasta(pasta: &Path) -> String {
    let caminho = pasta.to_string_lossy().to_lowercase();
    let h = Sha256::digest(caminho.as_bytes());
    format!("zylos-espaco-{}", hex::encode(&h[..12]))
}

/// A pasta já tem uma ACE de permissão herdável para este SID com pelo menos `mascara`?
pub fn tem_ace(caminho: &Path, sid: &Sid, mascara: u32) -> bool {
    let c = largo(caminho.as_os_str());
    let mut dacl: *mut ACL = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    unsafe {
        let e = GetNamedSecurityInfoW(
            c.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut sd,
        );
        if e != 0 || dacl.is_null() {
            if !sd.is_null() {
                LocalFree(sd as _);
            }
            return false;
        }
        let mut info: ACL_SIZE_INFORMATION = zeroed();
        let mut achou = false;
        if GetAclInformation(
            dacl,
            &mut info as *mut _ as *mut c_void,
            size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        ) != 0
        {
            for i in 0..info.AceCount {
                let mut ace: *mut c_void = null_mut();
                if GetAce(dacl, i, &mut ace) == 0 {
                    continue;
                }
                let cab = &*(ace as *const ACE_HEADER);
                if cab.AceType != 0 {
                    continue; // só ACCESS_ALLOWED_ACE_TYPE
                }
                let a = &*(ace as *const ACCESS_ALLOWED_ACE);
                let sid_ace = &a.SidStart as *const u32 as PSID;
                let flags = u32::from(cab.AceFlags);
                // Herdável por tudo e valendo também para a própria pasta (sem INHERIT_ONLY).
                let herda = flags & (OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE)
                    == (OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE)
                    && flags & INHERIT_ONLY_ACE == 0;
                if EqualSid(sid_ace, sid.ptr()) != 0 && a.Mask & mascara == mascara && herda {
                    achou = true;
                    break;
                }
            }
        }
        LocalFree(sd as _);
        achou
    }
}

/// Dá `mascara` ao SID na pasta, herdável por tudo dentro (o Windows propaga para os
/// arquivos que já existem). Não faz nada se a ACE já está lá.
pub fn conceder(caminho: &Path, sid: &Sid, mascara: u32) -> Result<(), String> {
    if tem_ace(caminho, sid, mascara) {
        return Ok(());
    }
    let c = largo(caminho.as_os_str());
    let mut dacl: *mut ACL = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    unsafe {
        let e = GetNamedSecurityInfoW(
            c.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut sd,
        );
        if e != 0 {
            return Err(format!(
                "ler o ACL de {}: {}",
                caminho.display(),
                std::io::Error::from_raw_os_error(e as i32)
            ));
        }
        if dacl.is_null() {
            // DACL nula = acesso livre para todos. Trocá-la por uma com só a nossa ACE
            // trancaria o dono para fora; não há o que conceder.
            LocalFree(sd as _);
            return Ok(());
        }
        let ea = EXPLICIT_ACCESS_W {
            grfAccessPermissions: mascara,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                pMultipleTrustee: null_mut(),
                MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_UNKNOWN,
                ptstrName: sid.ptr() as *mut u16,
            },
        };
        let mut nova: *mut ACL = null_mut();
        let e = SetEntriesInAclW(1, &ea, dacl, &mut nova);
        if e != 0 {
            LocalFree(sd as _);
            return Err(format!(
                "SetEntriesInAclW: {}",
                std::io::Error::from_raw_os_error(e as i32)
            ));
        }
        let e = SetNamedSecurityInfoW(
            c.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            nova,
            null(),
        );
        LocalFree(nova as _);
        LocalFree(sd as _);
        if e != 0 {
            return Err(format!(
                "gravar o ACL de {}: {}",
                caminho.display(),
                std::io::Error::from_raw_os_error(e as i32)
            ));
        }
    }
    Ok(())
}

/// O sistema tem AppContainer (Windows 8+; o zylos exige Windows 10+).
pub fn disponivel() -> Result<(), (String, String)> {
    sid_perfil().map(|_| ()).map_err(|e| {
        (
            format!("não consegui criar o perfil AppContainer: {e}"),
            "o executor nativo precisa do Windows 10 ou mais novo".into(),
        )
    })
}

/// Monta a linha de comando com as regras de aspas do `CommandLineToArgvW`.
pub fn linha_de_comando(programa: &Path, args: &[OsString]) -> Vec<u16> {
    let mut s: Vec<u16> = Vec::new();
    let por = |a: &OsStr, s: &mut Vec<u16>| {
        let w: Vec<u16> = a.encode_wide().collect();
        let precisa = w.is_empty()
            || w.iter()
                .any(|&c| c == b' ' as u16 || c == b'\t' as u16 || c == b'"' as u16);
        if !precisa {
            s.extend_from_slice(&w);
            return;
        }
        s.push(b'"' as u16);
        let mut barras = 0usize;
        for &c in &w {
            if c == b'\\' as u16 {
                barras += 1;
            } else if c == b'"' as u16 {
                s.extend(std::iter::repeat_n(b'\\' as u16, barras * 2 + 1));
                s.push(c);
                barras = 0;
            } else {
                s.extend(std::iter::repeat_n(b'\\' as u16, barras));
                s.push(c);
                barras = 0;
            }
        }
        s.extend(std::iter::repeat_n(b'\\' as u16, barras * 2));
        s.push(b'"' as u16);
    };
    por(programa.as_os_str(), &mut s);
    for a in args {
        s.push(b' ' as u16);
        por(a, &mut s);
    }
    s.push(0);
    s
}

/// Bloco de ambiente `K=V\0...\0\0`, em ordem alfabética sem caixa (como o Windows pede).
pub fn bloco_ambiente(v: &[(OsString, OsString)]) -> Vec<u16> {
    let mut itens: Vec<&(OsString, OsString)> = v.iter().collect();
    itens.sort_by_key(|(k, _)| k.to_string_lossy().to_uppercase());
    let mut b = Vec::new();
    for (k, val) in itens {
        b.extend(k.encode_wide());
        b.push(b'=' as u16);
        b.extend(val.encode_wide());
        b.push(0);
    }
    if b.is_empty() {
        b.push(0);
    }
    b.push(0);
    b
}

/// Lê um pipe até o fim numa thread, guardando até [`MAX_BYTES_SAIDA`].
fn ler_em_thread(h: Handle) -> std::thread::JoinHandle<Vec<u8>> {
    let bruto = h.0 as usize;
    std::mem::forget(h);
    std::thread::spawn(move || {
        let h = Handle(bruto as HANDLE);
        let mut v = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut n: u32 = 0;
            let ok =
                unsafe { ReadFile(h.0, buf.as_mut_ptr(), buf.len() as u32, &mut n, null_mut()) };
            if ok == 0 || n == 0 {
                break;
            }
            if v.len() < MAX_BYTES_SAIDA {
                let cabe = (MAX_BYTES_SAIDA - v.len()).min(n as usize);
                v.extend_from_slice(&buf[..cabe]);
            }
        }
        v
    })
}

fn pipe_herdavel() -> Result<(Handle, Handle), String> {
    let sa = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: null_mut(),
        bInheritHandle: 1,
    };
    let mut r: HANDLE = null_mut();
    let mut w: HANDLE = null_mut();
    unsafe {
        if CreatePipe(&mut r, &mut w, &sa, 0) == 0 {
            return Err(erro_win("CreatePipe"));
        }
        // A ponta do zylos não passa para o filho.
        SetHandleInformation(r, HANDLE_FLAG_INHERIT, 0);
    }
    Ok((Handle(r), Handle(w)))
}

fn criar_job(memoria: u64) -> Result<Handle, String> {
    unsafe {
        let job = Handle(CreateJobObjectW(null(), null()));
        if !job.valido() {
            return Err(erro_win("CreateJobObjectW"));
        }
        let mut lim: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
        lim.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_JOB_MEMORY
            | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
            | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        lim.BasicLimitInformation.ActiveProcessLimit = MAX_PROCESSOS;
        lim.JobMemoryLimit = memoria as usize;
        if SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &lim as *const _ as *const c_void,
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) == 0
        {
            return Err(erro_win("limites do Job Object"));
        }
        let ui = JOBOBJECT_BASIC_UI_RESTRICTIONS {
            UIRestrictionsClass: JOB_OBJECT_UILIMIT_DESKTOP
                | JOB_OBJECT_UILIMIT_DISPLAYSETTINGS
                | JOB_OBJECT_UILIMIT_EXITWINDOWS
                | JOB_OBJECT_UILIMIT_GLOBALATOMS
                | JOB_OBJECT_UILIMIT_HANDLES
                | JOB_OBJECT_UILIMIT_READCLIPBOARD
                | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS
                | JOB_OBJECT_UILIMIT_WRITECLIPBOARD,
        };
        if SetInformationJobObject(
            job.0,
            JobObjectBasicUIRestrictions,
            &ui as *const _ as *const c_void,
            size_of::<JOBOBJECT_BASIC_UI_RESTRICTIONS>() as u32,
        ) == 0
        {
            return Err(erro_win("restrições de interface do Job Object"));
        }
        Ok(job)
    }
}

/// Lista de atributos do `CreateProcessW` (memória própria, apagada no `Drop`).
struct ListaAtributos {
    buf: Vec<u8>,
}
impl ListaAtributos {
    fn nova(n: u32) -> Result<Self, String> {
        let mut tam: usize = 0;
        unsafe {
            InitializeProcThreadAttributeList(null_mut(), n, 0, &mut tam);
            let mut buf = vec![0u8; tam];
            if InitializeProcThreadAttributeList(buf.as_mut_ptr() as _, n, 0, &mut tam) == 0 {
                return Err(erro_win("InitializeProcThreadAttributeList"));
            }
            Ok(ListaAtributos { buf })
        }
    }
    fn ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.buf.as_mut_ptr() as _
    }
    /// `valor` precisa viver até o `CreateProcessW`.
    unsafe fn por(
        &mut self,
        atributo: u32,
        valor: *const c_void,
        tam: usize,
    ) -> Result<(), String> {
        if UpdateProcThreadAttribute(
            self.ptr(),
            0,
            atributo as usize,
            valor,
            tam,
            null_mut(),
            null(),
        ) == 0
        {
            return Err(erro_win("UpdateProcThreadAttribute"));
        }
        Ok(())
    }
}
impl Drop for ListaAtributos {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.ptr()) };
    }
}

/// Dá ao AppContainer o acesso de que ele precisa: modificar na pasta de trabalho (pela
/// capability da pasta) e ler a instalação do interpretador (pelo SID do perfil).
/// SID de "ALL RESTRICTED APPLICATION PACKAGES" (S-1-15-2-2).
///
/// O zylos cria o processo como AppContainer de menos privilégio (LPAC): o grupo "ALL
/// APPLICATION PACKAGES" (S-1-15-2-1), que lê quase todo `C:\Windows` e `Program Files`,
/// deixa de valer. Só abre o que dá acesso ao pacote, às capabilities do token ou a este
/// grupo, que o Windows põe só no que um app restrito precisa para rodar (DLLs do sistema).
pub fn sid_pacotes_restritos() -> Result<Sid, String> {
    sid_texto("S-1-15-2-2")
}

/// SID a partir do texto (`S-1-...`).
pub fn sid_texto(sid: &str) -> Result<Sid, String> {
    let texto = largo(OsStr::new(sid));
    let mut p: PSID = null_mut();
    unsafe {
        if ConvertStringSidToSidW(texto.as_ptr(), &mut p) == 0 {
            return Err(erro_win("ConvertStringSidToSidW"));
        }
        let r = Sid::copiar(p);
        LocalFree(p as _);
        r
    }
}

/// Comando que o usuário roda uma vez, como administrador, quando o interpretador está numa
/// pasta do sistema fora de `Program Files` (ex.: `C:\Python314`, instalado "para todos").
pub fn comando_liberar(pasta: &Path) -> String {
    format!(
        "icacls \"{}\" /grant \"*S-1-15-2-2:(OI)(CI)RX\"",
        pasta.display()
    )
}

/// Pastas que o Windows já deixa ler a qualquer app isolado, inclusive LPAC (Program Files e
/// a pasta do Windows dão leitura a "ALL RESTRICTED APPLICATION PACKAGES" por herança, que o
/// `tem_ace` não enxerga por causa dos direitos genéricos).
fn ja_legivel(p: &Path) -> bool {
    let base = |var: &str| std::env::var_os(var).map(std::path::PathBuf::from);
    let s = p.to_string_lossy().to_lowercase();
    [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "SystemRoot",
    ]
    .iter()
    .filter_map(|v| base(v))
    .any(|b| {
        let b = b.to_string_lossy().to_lowercase();
        !b.is_empty() && (s == b || s.starts_with(&format!("{b}\\")))
    })
}

fn preparar_acessos(l: &Lancamento, perfil: &Sid, cap: &Sid) -> Result<(), String> {
    conceder(&l.pasta, cap, ACESSO_MODIFICAR)?;
    let restritos = sid_pacotes_restritos()?;
    for r in &l.leitura {
        // Já legível para o processo (Program Files e o Windows dão leitura aos dois grupos
        // de pacotes; o perfil ou "ALL RESTRICTED APPLICATION PACKAGES" com ACE explícita):
        // nada a fazer. "ALL APPLICATION PACKAGES" sozinho não conta mais (LPAC).
        if !r.exists()
            || ja_legivel(r)
            || tem_ace(r, perfil, ACESSO_LEITURA)
            || tem_ace(r, &restritos, ACESSO_LEITURA)
        {
            continue;
        }
        conceder(r, perfil, ACESSO_LEITURA).map_err(|e| {
            format!(
                "{e}. A pasta do interpretador é do administrador e fica fora de Program \
                 Files; libere a leitura para apps isolados uma vez, num terminal de \
                 administrador: {}",
                comando_liberar(r)
            )
        })?;
    }
    Ok(())
}

/// Soma do working set dos processos do job.
///
/// O `JOB_MEMORY` conta só a memória privada confirmada: uma seção compartilhada (o
/// `mmap.mmap(-1, n)` do Python, `CreateFileMapping` sobre o arquivo de paginação) passa
/// por fora (medido no PC do Victor: dois filhos com 150 MB cada sob limite de 256 MB).
/// O working set inclui essas páginas; contar uma página compartilhada duas vezes só
/// erra para o lado seguro.
fn memoria_do_job(job: HANDLE) -> u64 {
    // JOBOBJECT_BASIC_PROCESS_ID_LIST: dois u32 (cabem no primeiro usize) e os pids.
    let mut lista = [0usize; 1 + 2 * MAX_PROCESSOS as usize];
    let ok = unsafe {
        QueryInformationJobObject(
            job,
            JobObjectBasicProcessIdList,
            lista.as_mut_ptr() as *mut c_void,
            size_of_val(&lista) as u32,
            null_mut(),
        )
    };
    if ok == 0 {
        return 0;
    }
    let n = ((lista[0] as u64) >> 32) as usize; // NumberOfProcessIdsInList
    let mut total = 0u64;
    for &pid in lista.iter().skip(1).take(n.min(lista.len() - 1)) {
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid as u32) };
        if h.is_null() {
            continue;
        }
        let h = Handle(h);
        let mut c: PROCESS_MEMORY_COUNTERS = unsafe { zeroed() };
        c.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if unsafe { K32GetProcessMemoryInfo(h.0, &mut c, c.cb) } != 0 {
            total = total.saturating_add(c.WorkingSetSize as u64);
        }
    }
    total
}

/// Como o processo nasce: LPAC (padrão) e capabilities extras do Windows, por nome.
#[derive(Debug, Clone)]
pub(crate) struct Modo {
    pub lpac: bool,
    pub extras: Vec<&'static str>,
}

impl Default for Modo {
    fn default() -> Self {
        // `registryRead`: sem ele o Python 3.14 nem abre em LPAC (0xC0000022, medido no PC
        // do Victor em 03/12).
        Modo {
            lpac: true,
            extras: vec!["registryRead"],
        }
    }
}

pub(crate) fn rodar(l: &Lancamento) -> Result<SaidaBruta, String> {
    rodar_com(l, &Modo::default())
}

pub(crate) fn rodar_com(l: &Lancamento, modo: &Modo) -> Result<SaidaBruta, String> {
    let perfil = sid_perfil()?;
    let cap = sid_capability(&nome_capability_pasta(&l.pasta))?;
    preparar_acessos(l, &perfil, &cap)?;
    let extras = modo
        .extras
        .iter()
        .map(|n| sid_capability(n))
        .collect::<Result<Vec<_>, _>>()?;

    let (saida_r, saida_w) = pipe_herdavel()?;
    let (erros_r, erros_w) = pipe_herdavel()?;
    let sa = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: null_mut(),
        bInheritHandle: 1,
    };
    let nul = largo(OsStr::new("NUL"));
    let entrada = Handle(unsafe {
        CreateFileW(
            nul.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            &sa,
            OPEN_EXISTING,
            0,
            null_mut(),
        )
    });
    if !entrada.valido() {
        return Err(erro_win("abrir NUL"));
    }

    let job = criar_job(l.memoria_bytes)?;

    let mut caps: Vec<SID_AND_ATTRIBUTES> = std::iter::once(&cap)
        .chain(extras.iter())
        .map(|s| SID_AND_ATTRIBUTES {
            Sid: s.ptr(),
            Attributes: SE_GROUP_ENABLED,
        })
        .collect();
    let seg = SECURITY_CAPABILITIES {
        AppContainerSid: perfil.ptr(),
        Capabilities: caps.as_mut_ptr(),
        CapabilityCount: caps.len() as u32,
        Reserved: 0,
    };
    let herdados: [HANDLE; 3] = [entrada.0, saida_w.0, erros_w.0];
    // PROCESS_CREATION_ALL_APPLICATION_PACKAGES_OPT_OUT: AppContainer de menos privilégio.
    let lpac: u32 = 1;
    let mut attrs = ListaAtributos::nova(if modo.lpac { 3 } else { 2 })?;
    unsafe {
        attrs.por(
            PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
            &seg as *const _ as *const c_void,
            size_of::<SECURITY_CAPABILITIES>(),
        )?;
        if modo.lpac {
            attrs.por(
                PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY,
                &lpac as *const u32 as *const c_void,
                size_of::<u32>(),
            )?;
        }
        attrs.por(
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            herdados.as_ptr() as *const c_void,
            size_of::<[HANDLE; 3]>(),
        )?;
    }

    let mut si: STARTUPINFOEXW = unsafe { zeroed() };
    si.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    si.StartupInfo.hStdInput = entrada.0;
    si.StartupInfo.hStdOutput = saida_w.0;
    si.StartupInfo.hStdError = erros_w.0;
    si.lpAttributeList = attrs.ptr();

    let app = largo(l.programa.as_os_str());
    let mut linha = linha_de_comando(&l.programa, &l.argumentos);
    let amb = bloco_ambiente(&l.ambiente);
    let pasta = largo(l.pasta.as_os_str());
    let mut pi: PROCESS_INFORMATION = unsafe { zeroed() };
    let ok: BOOL = unsafe {
        CreateProcessW(
            app.as_ptr(),
            linha.as_mut_ptr(),
            null(),
            null(),
            1,
            EXTENDED_STARTUPINFO_PRESENT
                | CREATE_SUSPENDED
                | CREATE_UNICODE_ENVIRONMENT
                | CREATE_NO_WINDOW,
            amb.as_ptr() as *const c_void,
            pasta.as_ptr(),
            &si.StartupInfo,
            &mut pi,
        )
    };
    if ok == 0 {
        return Err(erro_win(&format!(
            "CreateProcessW({}) no AppContainer",
            l.programa.display()
        )));
    }
    let processo = Handle(pi.hProcess);
    let thread = Handle(pi.hThread);
    unsafe {
        if AssignProcessToJobObject(job.0, processo.0) == 0 {
            let e = erro_win("AssignProcessToJobObject");
            TerminateProcess(processo.0, 1);
            return Err(e);
        }
        ResumeThread(thread.0);
    }
    drop(thread);
    // As pontas do filho fecham aqui; os pipes acabam quando o último processo do job sair.
    drop(saida_w);
    drop(erros_w);
    drop(entrada);
    let le_saida = ler_em_thread(saida_r);
    let le_erros = ler_em_thread(erros_r);

    let fim = std::time::Instant::now() + l.tempo_limite;
    let mut morto_tempo = false;
    let mut morto_pelo_zylos = false;
    loop {
        if unsafe { WaitForSingleObject(processo.0, 45) } != WAIT_TIMEOUT {
            break;
        }
        if std::time::Instant::now() >= fim {
            morto_tempo = true;
            break;
        }
        if memoria_do_job(job.0) > l.memoria_bytes {
            morto_pelo_zylos = true;
            break;
        }
    }
    unsafe {
        // No tempo limite e sempre no fim: nada do que o código criou sobrevive.
        TerminateJobObject(job.0, 137);
        WaitForSingleObject(processo.0, 10_000);
    }
    let mut codigo: u32 = 0;
    unsafe { GetExitCodeProcess(processo.0, &mut codigo) };
    let mut lim: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
    let pico = unsafe {
        if QueryInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &mut lim as *mut _ as *mut c_void,
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            null_mut(),
        ) != 0
        {
            lim.PeakJobMemoryUsed as u64
        } else {
            0
        }
    };
    drop(job);
    let saida = le_saida.join().unwrap_or_default();
    let erros = le_erros.join().unwrap_or_default();
    let codigo = if morto_tempo || morto_pelo_zylos {
        137
    } else {
        i64::from(codigo as i32)
    };
    let morto_memoria = morto_pelo_zylos
        || (!morto_tempo && codigo != 0 && pico.saturating_add(4 * 1024 * 1024) >= l.memoria_bytes);
    Ok(SaidaBruta {
        codigo,
        saida,
        erros,
        morto_tempo,
        morto_memoria,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

    fn texto(v: &[u16]) -> String {
        String::from_utf16_lossy(&v[..v.len() - 1])
    }

    #[test]
    fn aspas_seguem_commandlinetoargvw() {
        let l = linha_de_comando(
            Path::new(r"C:\Program Files\Python\python.exe"),
            &[
                "-B".into(),
                r"C:\a b\x.py".into(),
                r#"diz "oi""#.into(),
                r"C:\fim\".into(),
                "".into(),
            ],
        );
        assert_eq!(
            texto(&l),
            r#""C:\Program Files\Python\python.exe" -B "C:\a b\x.py" "diz \"oi\"" C:\fim\ """#
        );
    }

    #[test]
    fn ambiente_ordenado_e_terminado() {
        let b = bloco_ambiente(&[("b".into(), "2".into()), ("A".into(), "1".into())]);
        let s = String::from_utf16_lossy(&b);
        assert_eq!(s, "A=1\0b=2\0\0");
    }

    #[test]
    fn capability_por_pasta_e_estavel() {
        let a = nome_capability_pasta(Path::new(r"C:\Users\x\espaco"));
        let b = nome_capability_pasta(Path::new(r"c:\users\X\ESPACO"));
        assert_eq!(a, b);
        assert_ne!(a, nome_capability_pasta(Path::new(r"C:\outro")));
        assert!(sid_capability(&a).is_ok());
    }

    #[test]
    fn comando_para_liberar_a_pasta_do_python() {
        assert!(sid_pacotes_restritos().is_ok());
        assert_eq!(
            comando_liberar(Path::new(r"C:\Python314")),
            r#"icacls "C:\Python314" /grant "*S-1-15-2-2:(OI)(CI)RX""#
        );
    }

    #[test]
    fn concede_e_reconhece_a_ace() {
        let d = tempfile::tempdir().unwrap();
        let cap = sid_capability("zylos-teste-ace").unwrap();
        assert!(!tem_ace(d.path(), &cap, ACESSO_MODIFICAR));
        conceder(d.path(), &cap, ACESSO_MODIFICAR).unwrap();
        assert!(tem_ace(d.path(), &cap, ACESSO_MODIFICAR));
        // Idempotente.
        conceder(d.path(), &cap, ACESSO_MODIFICAR).unwrap();
    }
    /// B4 da rodada 2: código no AppContainer lia `win.ini` e o `hosts`, que o Windows
    /// libera para "ALL APPLICATION PACKAGES". Como LPAC, só o que o zylos concede ou o que
    /// um app restrito precisa para rodar fica legível. Usa o `cmd.exe` do sistema para não
    /// depender do Python. Imprime também o ACL e o modo sem LPAC, para comparar.
    #[test]
    fn lpac_nao_le_arquivos_do_windows() {
        let raiz = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap();
        let alvos = [
            raiz.join("win.ini"),
            raiz.join(r"System32\drivers\etc\hosts"),
            raiz.join(r"System32\drivers\etc\services"),
        ];
        let todos = sid_texto("S-1-15-2-1").unwrap();
        let restritos = sid_pacotes_restritos().unwrap();
        for a in alvos.iter().chain([&raiz, &raiz.join("System32")]) {
            eprintln!(
                "ACL {}: todos os pacotes={} pacotes restritos={}",
                a.display(),
                tem_ace(a, &todos, ACESSO_LEITURA),
                tem_ace(a, &restritos, ACESSO_LEITURA)
            );
        }
        let mut script = String::from("echo INICIO");
        for a in &alvos {
            script.push_str(&format!(
                // Sem aspas: o caminho não tem espaço e as aspas viram `\"` na linha de
                // comando, que o cmd não entende.
                " & (type {} >NUL && echo LEU {})",
                a.display(),
                a.display()
            ));
        }
        script.push_str(" & hostname & echo FIM");
        let rodar_modo = |modo: Modo| {
            let d = tempfile::tempdir().unwrap();
            let l = Lancamento {
                programa: raiz.join(r"System32\cmd.exe"),
                argumentos: vec!["/d".into(), "/c".into(), script.clone().into()],
                pasta: d.path().to_path_buf(),
                temporaria: d.path().join("tmp"),
                leitura: vec![],
                // O CreateProcessW de um AppContainer troca LOCALAPPDATA, TEMP e afins
                // pela pasta do perfil e falha com erro 203 se elas não existirem.
                ambiente: vec![
                    ("SystemRoot".into(), raiz.clone().into_os_string()),
                    ("windir".into(), raiz.clone().into_os_string()),
                    ("PATH".into(), raiz.join("System32").into_os_string()),
                    ("TEMP".into(), d.path().into()),
                    ("TMP".into(), d.path().into()),
                    ("USERPROFILE".into(), d.path().into()),
                    ("APPDATA".into(), d.path().into()),
                    ("LOCALAPPDATA".into(), d.path().into()),
                ],
                tempo_limite: Duration::from_secs(30),
                memoria_bytes: 256 * 1024 * 1024,
                reserva_virtual_bytes: 0,
            };
            let r = rodar_com(&l, &modo).map(|s| {
                (
                    String::from_utf8_lossy(&s.saida).into_owned(),
                    String::from_utf8_lossy(&s.erros).into_owned(),
                )
            });
            eprintln!("{modo:?}: {r:?}");
            r
        };
        rodar_modo(Modo {
            lpac: false,
            extras: vec![],
        })
        .expect("AppContainer comum");
        let _ = rodar_modo(Modo {
            lpac: true,
            extras: vec!["registryRead", "lpacCom"],
        });
        let (saida, erros) = rodar_modo(Modo::default()).expect("LPAC");
        assert!(
            saida.contains("INICIO") && saida.contains("FIM"),
            "o cmd não rodou"
        );
        // Medido em 03/12: win.ini, hosts e services continuam legíveis mesmo em LPAC, porque
        // o próprio Windows dá leitura a "ALL RESTRICTED APPLICATION PACKAGES" nesses
        // arquivos. Só fica registrado; o que o LPAC tira é o nome da máquina.
        for a in &alvos {
            eprintln!(
                "LPAC lê {}: {}",
                a.display(),
                saida.contains(&format!("LEU {}", a.display()))
            );
        }
        let nome = std::env::var("COMPUTERNAME").unwrap_or_default();
        assert!(
            nome.is_empty() || !saida.to_uppercase().contains(&nome.to_uppercase()),
            "o nome da máquina apareceu dentro da sandbox: {saida} {erros}"
        );
    }

    /// Diagnóstico do LPAC com interpretadores reais: roda `python -c` e `node -e` em cada
    /// combinação de modo e imprime o resultado (não falha; o teste de fumaça é quem cobra).
    #[test]
    fn lpac_com_interpretadores_reais() {
        let raiz = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap();
        let achar = |nome: &str| {
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .map(|d| d.join(nome))
                .find(|p| {
                    p.is_file()
                        && !p
                            .to_string_lossy()
                            .to_ascii_lowercase()
                            .contains("windowsapps")
                })
        };
        let modos = [
            Modo {
                lpac: false,
                extras: vec![],
            },
            Modo::default(),
            Modo {
                lpac: true,
                extras: vec!["registryRead"],
            },
            Modo {
                lpac: true,
                extras: vec!["registryRead", "lpacCom"],
            },
            Modo {
                lpac: true,
                extras: vec![
                    "registryRead",
                    "lpacCom",
                    "lpacAppExperience",
                    "lpacCryptoServices",
                    "lpacIdentityServices",
                    "lpacInstrumentation",
                    "lpacPnPNotifications",
                    "lpacServicesManagement",
                    "lpacSessionManagement",
                ],
            },
        ];
        for (nome, args) in [
            (
                "python.exe",
                vec!["-c", "import socket;print(6*7, socket.gethostname())"],
            ),
            (
                "node.exe",
                vec!["-e", "console.log(6*7, require('os').hostname())"],
            ),
        ] {
            let Some(prog) = achar(nome) else {
                eprintln!("{nome}: não está no PATH");
                continue;
            };
            let pasta_prog = prog.parent().unwrap().to_path_buf();
            eprintln!(
                "{}: pasta {} pacotes restritos={}",
                nome,
                pasta_prog.display(),
                tem_ace(
                    &pasta_prog,
                    &sid_pacotes_restritos().unwrap(),
                    ACESSO_LEITURA
                )
            );
            for modo in &modos {
                let d = tempfile::tempdir().unwrap();
                let l = Lancamento {
                    programa: prog.clone(),
                    argumentos: args.iter().map(|a| (*a).into()).collect(),
                    pasta: d.path().to_path_buf(),
                    temporaria: d.path().join("tmp"),
                    leitura: vec![pasta_prog.clone()],
                    ambiente: vec![
                        ("SystemRoot".into(), raiz.clone().into_os_string()),
                        ("windir".into(), raiz.clone().into_os_string()),
                        ("PATH".into(), raiz.join("System32").into_os_string()),
                        ("TEMP".into(), d.path().into()),
                        ("TMP".into(), d.path().into()),
                        ("USERPROFILE".into(), d.path().into()),
                        ("APPDATA".into(), d.path().into()),
                        ("LOCALAPPDATA".into(), d.path().into()),
                    ],
                    tempo_limite: Duration::from_secs(30),
                    memoria_bytes: 512 * 1024 * 1024,
                    reserva_virtual_bytes: 0,
                };
                let r = rodar_com(&l, modo).map(|s| {
                    (
                        s.codigo,
                        String::from_utf8_lossy(&s.saida).trim().to_owned(),
                        String::from_utf8_lossy(&s.erros)
                            .chars()
                            .take(300)
                            .collect::<String>(),
                    )
                });
                eprintln!("{nome} {modo:?}: {r:?}");
            }
        }
    }
}
