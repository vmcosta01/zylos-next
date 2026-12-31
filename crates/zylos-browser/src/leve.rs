//! Motor leve opcional (F34.24): o navegador Obscura (Rust, sem Chromium), aberto como programa
//! separado e controlado por CDP. Só é usado se a pessoa ligar com `ZYLOS_NAVEGADOR_LEVE`.

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::process::Command;
use uuid::Uuid;

use crate::cdp::{ErroCdp, Resultado};

/// Procura o executável do navegador leve conforme `ZYLOS_NAVEGADOR_LEVE`.
///
/// Vazio, `"0"` ou ausente desliga; `"1"` procura `obscura` no PATH; outro valor é o caminho
/// do executável. Só devolve arquivo que existe.
pub fn achar(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let valor = ambiente("ZYLOS_NAVEGADOR_LEVE")?;
    let valor = valor.trim();
    if valor.is_empty() || valor == "0" {
        return None;
    }
    if valor == "1" {
        return procurar_no_path("obscura");
    }
    Some(PathBuf::from(valor)).filter(|p| p.is_file())
}

/// O programa aberto e o endereço dele. Quem chama liga o CDP.
pub(crate) struct Processo {
    pub(crate) filho: tokio::process::Child,
    pub(crate) ws: String,
    pub(crate) senha: String,
}

/// Abre o navegador leve como programa separado e espera o ready-file.
pub(crate) async fn abrir(
    exe: &Path,
    proxy: &str,
    pasta: &Path,
    limite: Duration,
) -> Resultado<Processo> {
    if proxy.trim().is_empty() {
        return Err(ErroCdp::NaoAbriu(
            "proxy vazio: sem a trava de rede o navegador leve não abre".to_string(),
        ));
    }
    tokio::fs::create_dir_all(pasta).await.map_err(|e| {
        ErroCdp::NaoAbriu(format!(
            "não consegui criar a pasta {}: {e}",
            pasta.display()
        ))
    })?;

    // Dois uuid v4 `simple()` concatenados: 64 caracteres hexadecimais.
    let senha = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let ready_file = pasta.join("obscura-ready.txt");

    let mut cmd = Command::new(exe);
    cmd.arg("serve")
        .arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg("0")
        .arg("--ready-file")
        .arg(&ready_file)
        .arg("--quiet")
        .arg("--proxy")
        .arg(proxy)
        // Limpa antes: nenhuma OBSCURA_* de fora chega a ele, como a que libera a rede interna.
        .env_clear()
        .env("OBSCURA_CDP_TOKEN", &senha)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);

    for nome in [
        "PATH",
        "SYSTEMROOT",
        "SystemRoot",
        "TEMP",
        "TMP",
        "TMPDIR",
        "HOME",
        "USERPROFILE",
    ] {
        if let Some(valor) = std::env::var_os(nome) {
            cmd.env(nome, valor);
        }
    }

    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);

    let mut filho = cmd
        .spawn()
        .map_err(|e| ErroCdp::NaoAbriu(format!("não consegui abrir {}: {e}", exe.display())))?;

    let inicio = tokio::time::Instant::now();
    loop {
        if let Some(status) = filho
            .try_wait()
            .map_err(|e| ErroCdp::NaoAbriu(format!("não consegui verificar o processo: {e}")))?
        {
            return Err(ErroCdp::NaoAbriu(format!(
                "o navegador leve saiu antes de ficar pronto: {status}"
            )));
        }
        // Ele só publica o arquivo inteiro (grava ao lado e renomeia): conteúdo ruim não melhora.
        if let Ok(texto) = tokio::fs::read_to_string(&ready_file).await {
            let endereco = ler_endereco(&texto).ok_or_else(|| {
                ErroCdp::NaoAbriu("o navegador leve anunciou um endereço que não entendi".into())
            })?;
            let ws = format!("ws://{endereco}/devtools/browser");
            return Ok(Processo { filho, ws, senha });
        }
        if inicio.elapsed() >= limite {
            return Err(ErroCdp::TempoEsgotado(format!(
                "o navegador leve não ficou pronto em {:?}",
                limite
            )));
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// O que interessa do JSON do ready-file (`pid` e `websocket_path` ficam de fora).
#[derive(serde::Deserialize)]
struct Pronto {
    host: IpAddr,
    port: u16,
}

/// Lê o endereço do ready-file. Só aceita loopback.
fn ler_endereco(texto: &str) -> Option<SocketAddr> {
    let p: Pronto = serde_json::from_str(texto).ok()?;
    (p.host.is_loopback() && p.port != 0).then(|| SocketAddr::new(p.host, p.port))
}

/// Procura `nome` no PATH, devolvendo o primeiro arquivo que existe.
fn procurar_no_path(nome: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for diretorio in std::env::split_paths(&path) {
        let candidato = diretorio.join(nome);
        if candidato.is_file() {
            return Some(candidato);
        }
        #[cfg(windows)]
        if candidato.with_extension("exe").is_file() {
            return Some(candidato.with_extension("exe"));
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn achar_desligado() {
        assert_eq!(achar(&|_| None), None);
        for v in ["", " ", "0"] {
            assert_eq!(achar(&|_| Some(v.into())), None);
        }
    }

    #[test]
    fn achar_ligado_por_caminho() {
        let pasta = std::env::temp_dir().join(format!("zylos-teste-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&pasta).unwrap();
        let exe = pasta.join("obscura-falso");
        std::fs::write(&exe, "#!/bin/sh\n").unwrap();
        let resultado =
            achar(&|n| (n == "ZYLOS_NAVEGADOR_LEVE").then(|| exe.display().to_string()));
        assert_eq!(resultado, Some(exe.clone()));
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn achar_caminho_que_nao_existe() {
        let resultado = achar(&|_| Some("/caminho/que/nao/existe/obscura".into()));
        assert_eq!(resultado, None);
    }

    /// O ready-file como o Obscura grava.
    fn pronto(host: &str, porta: u16) -> String {
        format!(
            r#"{{"pid":77,"host":"{host}","port":{porta},"websocket_path":"/devtools/browser"}}"#
        )
    }

    #[test]
    fn ler_endereco_aceita_loopback() {
        assert_eq!(
            ler_endereco(&pronto("127.0.0.1", 4321)),
            Some("127.0.0.1:4321".parse().unwrap())
        );
        assert_eq!(
            ler_endereco(&pronto("::1", 4321)),
            Some("[::1]:4321".parse().unwrap())
        );
    }

    #[test]
    fn ler_endereco_recusa_nao_loopback_e_lixo() {
        for host in ["0.0.0.0", "10.0.0.1", "192.168.1.10", "exemplo.com", ""] {
            assert_eq!(ler_endereco(&pronto(host, 4321)), None, "{host}");
        }
        assert_eq!(ler_endereco(&pronto("127.0.0.1", 0)), None);
        for texto in ["", "lixo", "{}", "127.0.0.1:4321"] {
            assert_eq!(ler_endereco(texto), None, "{texto}");
        }
    }

    #[tokio::test]
    async fn abrir_com_proxy_vazio_e_erro() {
        let pasta = std::env::temp_dir().join(format!("zylos-teste-{}", Uuid::new_v4().simple()));
        let resultado = abrir(Path::new("/bin/true"), "", &pasta, Duration::from_secs(1)).await;
        assert!(matches!(resultado, Err(ErroCdp::NaoAbriu(_))));
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn endereco_estranho_falha_na_hora() {
        use std::os::unix::fs::PermissionsExt;
        let pasta = std::env::temp_dir().join(format!("zylos-teste-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&pasta).unwrap();
        let exe = pasta.join("obscura-falso");
        let script = format!(
            "#!/bin/sh\nprintf lixo > '{}'\nexec sleep 30\n",
            pasta.join("obscura-ready.txt").display()
        );
        std::fs::write(&exe, script).unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let limite = Duration::from_secs(20);
        let resultado = abrir(&exe, "http://127.0.0.1:9999", &pasta, limite).await;
        assert!(matches!(resultado, Err(ErroCdp::NaoAbriu(_))));
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn abrir_com_script_falso() {
        let pasta = std::env::temp_dir().join(format!("zylos-teste-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&pasta).unwrap();
        let exe = pasta.join("obscura-falso");
        let ready = pasta.join("obscura-ready.txt");
        let env_arq = pasta.join("env.txt");
        let script = format!(
            "#!/bin/sh\nenv > '{1}'\nprintf '%s' '{2}' > '{0}'\nexec sleep 30\n",
            ready.display(),
            env_arq.display(),
            pronto("127.0.0.1", 4321)
        );
        std::fs::write(&exe, script).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();

        // Guarda o valor anterior para restaurar depois.
        let anterior = std::env::var("OBSCURA_ALLOW_PRIVATE_NETWORK").ok();
        std::env::set_var("OBSCURA_ALLOW_PRIVATE_NETWORK", "1");

        let resultado = abrir(
            &exe,
            "http://127.0.0.1:9999",
            &pasta,
            Duration::from_secs(5),
        )
        .await;

        match anterior {
            Some(v) => std::env::set_var("OBSCURA_ALLOW_PRIVATE_NETWORK", v),
            None => std::env::remove_var("OBSCURA_ALLOW_PRIVATE_NETWORK"),
        }

        let processo = resultado.unwrap();
        assert_eq!(processo.ws, "ws://127.0.0.1:4321/devtools/browser");
        assert!(processo.senha.len() >= 32);

        let env_texto = std::fs::read_to_string(&env_arq).unwrap();
        assert!(
            !env_texto.contains("OBSCURA_ALLOW_PRIVATE_NETWORK"),
            "a variável OBSCURA_ALLOW_PRIVATE_NETWORK vazou para o processo: {env_texto}"
        );
        assert!(
            env_texto.contains("OBSCURA_CDP_TOKEN="),
            "a senha não chegou ao processo: {env_texto}"
        );

        drop(processo);
        std::fs::remove_dir_all(&pasta).unwrap();
    }
}
