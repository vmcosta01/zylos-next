//! F56.12 no Windows: ponte entre o sandbox e o proxy de saída.
//!
//! O AppContainer não conecta no 127.0.0.1 de fora (isolamento de loopback do Windows; a
//! isenção pede administrador e abriria todas as portas locais). Mas dentro dele o código
//! pode escutar e conectar no próprio 127.0.0.1 (medido no PC do Victor, Windows 11 26300).
//! Então: aqui fora, um cano nomeado que só a capability deste sandbox abre, ligado à porta
//! do proxy; lá dentro, um prelúdio da linguagem (`sitecustomize.py` ou `--require` no Node)
//! escuta numa porta local e leva cada conexão pelo cano. O código só vê o endereço local.
#![allow(unsafe_code, reason = "o cano nomeado do Windows exige FFI")]

use std::ffi::c_void;
use std::path::Path;

use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use tokio::net::TcpStream;
use tokio::task::JoinHandle;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};

use crate::executor::Linguagem;

const SITECUSTOMIZE: &str = include_str!("sitecustomize.py");
const PONTE_JS: &str = include_str!("ponte.js");

/// Descritor de segurança do cano (memória do `LocalAlloc`, solta no `Drop`).
struct Descritor(PSECURITY_DESCRIPTOR);
// SAFETY: o ponteiro só é lido pelo `CreateNamedPipeW`, de uma tarefa de cada vez.
unsafe impl Send for Descritor {}
// SAFETY: idem; ninguém escreve no descritor depois de criado.
unsafe impl Sync for Descritor {}
impl Drop for Descritor {
    fn drop(&mut self) {
        // SAFETY: `self.0` veio do `LocalAlloc` do Windows e é solto só aqui, uma vez.
        unsafe { LocalFree(self.0 as _) };
    }
}

impl Descritor {
    fn de_sddl(sddl: &str) -> Result<Self, String> {
        let largo: Vec<u16> = sddl.encode_utf16().chain(std::iter::once(0)).collect();
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        // SAFETY: `largo` termina em zero e vive até o fim da chamada; `sd` é saída.
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                largo.as_ptr(),
                SDDL_REVISION_1,
                &mut sd,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(format!(
                "descritor do cano: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(Descritor(sd))
    }

    fn criar(&self, nome: &str, primeiro: bool) -> std::io::Result<NamedPipeServer> {
        let mut sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        };
        // `first_pipe_instance`: se outro processo já criou um cano com esse nome, falha em
        // vez de dividir o nome com ele.
        // SAFETY: `sa` e o descritor que ele aponta vivem até o fim da chamada.
        unsafe {
            ServerOptions::new()
                .first_pipe_instance(primeiro)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(nome, &mut sa as *mut _ as *mut c_void)
        }
    }
}

/// A ponte de uma execução: o cano aberto até `Drop`.
pub(crate) struct Ponte {
    tarefa: JoinHandle<()>,
    /// Variáveis para o processo do sandbox.
    pub ambiente: Vec<(String, String)>,
    /// Argumentos que vão antes do script (o `--require` do Node).
    pub argumentos: Vec<std::ffi::OsString>,
}

impl Drop for Ponte {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}

/// Abre o cano `zylos-ponte-<id>` ligado a `127.0.0.1:porta_proxy` e grava o prelúdio da
/// linguagem em `temporaria`. `porta_local` é a porta em que o prelúdio vai escutar dentro
/// do sandbox (o ambiente que aponta para o proxy precisa trocar a porta por ela).
pub(crate) fn abrir(
    id: &str,
    pasta: &Path,
    temporaria: &Path,
    linguagem: Linguagem,
    porta_proxy: u16,
) -> Result<(Ponte, u16), String> {
    let nome = format!(r"\\.\pipe\zylos-ponte-{id}");
    let sddl = super::plataforma::sddl_cano(pasta)?;
    let descritor = Descritor::de_sddl(&sddl)?;
    let primeiro = descritor
        .criar(&nome, true)
        .map_err(|e| format!("criar o cano da ponte: {e}"))?;
    let porta_local = porta_livre()?;
    let mut argumentos = Vec::new();
    match linguagem {
        Linguagem::Python => {
            std::fs::write(temporaria.join("sitecustomize.py"), SITECUSTOMIZE)
                .map_err(|e| e.to_string())?;
        }
        Linguagem::Javascript => {
            let js = temporaria.join("zylos-ponte.js");
            std::fs::write(&js, PONTE_JS).map_err(|e| e.to_string())?;
            argumentos.push("--require".into());
            argumentos.push(js.into_os_string());
        }
        Linguagem::Bash => return Err("o Windows não roda Bash no sandbox nativo".into()),
    }
    let mut ambiente = vec![
        ("ZYLOS_PONTE_CANO".to_string(), nome.clone()),
        ("ZYLOS_PONTE_PORTA".to_string(), porta_local.to_string()),
    ];
    if linguagem == Linguagem::Python {
        ambiente.push((
            "PYTHONPATH".to_string(),
            temporaria.to_string_lossy().into_owned(),
        ));
    }
    let tarefa = tokio::spawn(servir(descritor, nome, primeiro, porta_proxy));
    Ok((
        Ponte {
            tarefa,
            ambiente,
            argumentos,
        },
        porta_local,
    ))
}

/// Porta livre no 127.0.0.1 agora (a ponte de dentro escuta nela logo em seguida).
fn porta_livre() -> Result<u16, String> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    l.local_addr().map(|a| a.port()).map_err(|e| e.to_string())
}

async fn servir(descritor: Descritor, nome: String, mut servidor: NamedPipeServer, porta: u16) {
    loop {
        if servidor.connect().await.is_err() {
            return;
        }
        let cliente = servidor;
        servidor = match descritor.criar(&nome, false) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!("ponte F56.12: nova instância do cano: {e}");
                return;
            }
        };
        tokio::spawn(async move {
            let mut cliente = cliente;
            if let Ok(mut tcp) = TcpStream::connect(("127.0.0.1", porta)).await {
                let _ = tokio::io::copy_bidirectional(&mut cliente, &mut tcp).await;
            }
        });
    }
}
