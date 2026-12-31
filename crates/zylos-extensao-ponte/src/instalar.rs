//! Põe a extensão no computador e diz ao Chrome e ao Edge onde está a ponte.

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;
use zylos_extensao_nucleo::identidade::{ID_DA_EXTENSAO, NOME_DO_CANAL};

use crate::integridade::{registrada, registrar, resumo_da_pasta};
use crate::repasse::Pastas;

/// Começo do nome da cópia da ponte; o resto muda a cada versão.
pub(crate) const PROGRAMA: &str = "zylos-ponte-";

/// Quanto esperar por um arquivo que outro programa está usando.
const ESPERA: Duration = Duration::from_secs(2);

/// O que vem junto do zylos para instalar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pacote {
    /// A extensão montada.
    pub arquivos: PathBuf,
    /// O programa da ponte.
    pub programa: PathBuf,
}

/// Onde os navegadores procuram a ponte.
pub trait Registro {
    /// Aponta os navegadores para `canal`.
    fn por(&self, canal: &Path) -> io::Result<()>;
    /// Desfaz o que `por` fez; o que já não existe não é erro.
    fn tirar(&self) -> io::Result<()>;
}

impl Pacote {
    /// O pacote que veio com o programa que está em `pasta`: a ponte ao lado dele, a extensão ali
    /// mesmo ou, no Linux instalado, em `../lib/Zylos`.
    pub fn ao_lado_de(pasta: &Path) -> Self {
        let aqui = pasta.join("extensao");
        let arquivos = if aqui.is_dir() {
            aqui
        } else {
            pasta.join("../lib/Zylos/extensao")
        };
        Self {
            arquivos,
            programa: pasta.join(format!("zylos-extensao-ponte{EXE_SUFFIX}")),
        }
    }

    /// Diz se o pacote está inteiro.
    pub fn existe(&self) -> bool {
        self.arquivos.join("manifest.json").is_file() && self.programa.is_file()
    }

    /// Diz se a extensão está instalada, mas de outra versão. Compara com o que foi registrado
    /// na instalação, e não com a pasta: arquivo trocado por fora tem de continuar aparecendo.
    pub fn e_outra_versao(&self, pastas: &Pastas) -> io::Result<bool> {
        let Some(registrada) = registrada(&pastas.registro)? else {
            return Ok(false);
        };
        Ok(registrada != resumo_da_pasta(&self.arquivos)?)
    }
}

/// Instala ou atualiza. A versão antiga só sai depois de a nova estar inteira no lugar.
pub fn instalar(pacote: &Pacote, pastas: &Pastas, registro: &dyn Registro) -> io::Result<()> {
    if !pacote.existe() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "o pacote da extensão está incompleto",
        ));
    }
    trocar_pasta(&pacote.arquivos, &pastas.arquivos)?;
    registrar(&pastas.arquivos, &pastas.registro)?;
    let programa = copiar_programa(&pacote.programa, pastas)?;
    let canal = json!({
        "name": NOME_DO_CANAL,
        "description": "Liga a extensão do navegador ao zylos",
        "path": std::path::absolute(&programa)?,
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{ID_DA_EXTENSAO}/")],
    });
    fs::write(&pastas.canal, canal.to_string())?;
    registro.por(&pastas.canal)?;
    apagar_programas(pastas, Some(&programa));
    Ok(())
}

/// Tira a extensão do computador. A decisão da pessoa e os sites ficam.
pub fn remover(pastas: &Pastas, registro: &dyn Registro) -> io::Result<()> {
    registro.tirar()?;
    insistir(|| se_existir(fs::remove_file(&pastas.canal)))?;
    insistir(|| se_existir(fs::remove_dir_all(&pastas.arquivos)))?;
    insistir(|| se_existir(fs::remove_file(&pastas.registro)))?;
    apagar_programas(pastas, None);
    Ok(())
}

fn se_existir(feito: io::Result<()>) -> io::Result<()> {
    match feito {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        outro => outro,
    }
}

/// Repete enquanto outro programa segura o arquivo. No Windows, um só arquivo aberto pelo
/// navegador, pela ponte ou pelo antivírus impede mexer na pasta inteira, e isso costuma passar
/// logo.
fn insistir<T>(mut tentar: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let limite = Instant::now() + ESPERA;
    loop {
        match tentar() {
            Err(erro) if em_uso(&erro) && Instant::now() < limite => {
                std::thread::sleep(Duration::from_millis(50));
            }
            feito => return feito,
        }
    }
}

/// Acesso negado, arquivo em uso, trecho travado e pasta que ainda não acabou de esvaziar.
fn em_uso(erro: &io::Error) -> bool {
    cfg!(windows) && matches!(erro.raw_os_error(), Some(5 | 32 | 33 | 145))
}

fn trocar_pasta(origem: &Path, destino: &Path) -> io::Result<()> {
    let nova = destino.with_extension("nova");
    let antiga = destino.with_extension("antiga");
    insistir(|| se_existir(fs::remove_dir_all(&nova)))?;
    // Queda no meio da troca anterior: a antiga é a única inteira.
    if antiga.exists() && !destino.exists() {
        insistir(|| fs::rename(&antiga, destino))?;
    }
    insistir(|| se_existir(fs::remove_dir_all(&antiga)))?;
    copiar(origem, &nova)?;
    match insistir(|| se_existir(fs::rename(destino, &antiga))) {
        Err(erro) if em_uso(&erro) => {
            trocar_por_dentro(&nova, destino)?;
            let _ = fs::remove_dir_all(&nova);
            return Ok(());
        }
        feito => feito?,
    }
    if let Err(erro) = insistir(|| fs::rename(&nova, destino)) {
        insistir(|| se_existir(fs::rename(&antiga, destino)))?;
        return Err(erro);
    }
    // A nova já está no lugar. O que sobrar da antiga sai na próxima vez.
    let _ = insistir(|| se_existir(fs::remove_dir_all(&antiga)));
    Ok(())
}

/// Deixa `destino` igual a `nova` sem trocar a pasta de lugar, para quando alguém a mantém
/// aberta. Uma queda no meio deixa a impressão diferente da registrada, e o painel pede para
/// reinstalar.
fn trocar_por_dentro(nova: &Path, destino: &Path) -> io::Result<()> {
    for entrada in fs::read_dir(destino)? {
        let entrada = entrada?;
        let caminho = entrada.path();
        let na_nova = nova.join(entrada.file_name());
        if entrada.file_type()?.is_dir() {
            if !na_nova.is_dir() {
                insistir(|| fs::remove_dir_all(&caminho))?;
            }
        } else if !na_nova.is_file() {
            insistir(|| fs::remove_file(&caminho))?;
        }
    }
    for entrada in fs::read_dir(nova)? {
        let entrada = entrada?;
        let (de, para) = (entrada.path(), destino.join(entrada.file_name()));
        if entrada.file_type()?.is_dir() {
            fs::create_dir_all(&para)?;
            trocar_por_dentro(&de, &para)?;
        } else {
            insistir(|| fs::copy(&de, &para))?;
        }
    }
    Ok(())
}

fn copiar(origem: &Path, destino: &Path) -> io::Result<()> {
    fs::create_dir_all(destino)?;
    for entrada in fs::read_dir(origem)? {
        let entrada = entrada?;
        let (de, para) = (entrada.path(), destino.join(entrada.file_name()));
        let tipo = entrada.file_type()?;
        if tipo.is_dir() {
            copiar(&de, &para)?;
        } else if tipo.is_file() {
            insistir(|| fs::copy(&de, &para))?;
        } else {
            let motivo = format!("{} não é arquivo comum", de.display());
            return Err(io::Error::new(io::ErrorKind::InvalidInput, motivo));
        }
    }
    Ok(())
}

/// Copia a ponte com nome próprio da versão: no Windows não dá para trocar um programa que o
/// navegador está usando.
fn copiar_programa(programa: &Path, pastas: &Pastas) -> io::Result<PathBuf> {
    use sha2::{Digest, Sha256};
    let resumo = format!("{:x}", Sha256::digest(fs::read(programa)?));
    let nome = format!("{PROGRAMA}{}{EXE_SUFFIX}", &resumo[..16]);
    let copia = pastas.canal.with_file_name(nome);
    // Já copiado é a mesma versão, e pode estar em uso.
    if !copia.exists() {
        let parcial = copia.with_extension("nova");
        fs::copy(programa, &parcial)?;
        fs::rename(&parcial, &copia)?;
    }
    Ok(copia)
}

/// Apaga as cópias da ponte menos `fica`. A que ainda está em uso sai na próxima vez.
fn apagar_programas(pastas: &Pastas, fica: Option<&Path>) {
    let Some(Ok(entradas)) = pastas.canal.parent().map(fs::read_dir) else {
        return;
    };
    for caminho in entradas.flatten().map(|e| e.path()) {
        let nome = caminho.file_name().unwrap_or_default().to_string_lossy();
        if nome.starts_with(PROGRAMA) && Some(caminho.as_path()) != fica {
            let _ = fs::remove_file(&caminho);
        }
    }
}

/// O registro de verdade, do usuário que está usando o computador.
pub struct DoSistema;

#[cfg(windows)]
impl Registro for DoSistema {
    fn por(&self, canal: &Path) -> io::Result<()> {
        for chave in chaves() {
            let mut comando = reg("add", &chave);
            comando.args(["/ve", "/t", "REG_SZ", "/f", "/d"]).arg(canal);
            rodar(&mut comando)?;
        }
        Ok(())
    }

    fn tirar(&self) -> io::Result<()> {
        for chave in chaves() {
            // Sem a chave, a consulta falha e não há o que tirar.
            if rodar(&mut reg("query", &chave)).is_ok() {
                rodar(reg("delete", &chave).arg("/f"))?;
            }
        }
        Ok(())
    }
}

#[cfg(windows)]
fn chaves() -> [String; 2] {
    ["Google\\Chrome", "Microsoft\\Edge"]
        .map(|n| format!("HKCU\\Software\\{n}\\NativeMessagingHosts\\{NOME_DO_CANAL}"))
}

#[cfg(windows)]
fn reg(acao: &str, chave: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    const SEM_JANELA: u32 = 0x0800_0000;
    let sistema = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut comando = std::process::Command::new(Path::new(&sistema).join("System32\\reg.exe"));
    comando.args([acao, chave]).creation_flags(SEM_JANELA);
    comando
}

#[cfg(windows)]
fn rodar(comando: &mut std::process::Command) -> io::Result<()> {
    let saida = comando.output()?;
    if saida.status.success() {
        return Ok(());
    }
    let motivo = String::from_utf8_lossy(&saida.stderr).trim().to_string();
    Err(io::Error::other(motivo))
}

#[cfg(not(windows))]
impl Registro for DoSistema {
    fn por(&self, canal: &Path) -> io::Result<()> {
        for navegador in navegadores().into_iter().filter(|n| n.is_dir()) {
            let pasta = navegador.join("NativeMessagingHosts");
            fs::create_dir_all(&pasta)?;
            fs::copy(canal, pasta.join(format!("{NOME_DO_CANAL}.json")))?;
        }
        Ok(())
    }

    fn tirar(&self) -> io::Result<()> {
        for navegador in navegadores() {
            let pasta = navegador.join("NativeMessagingHosts");
            se_existir(fs::remove_file(pasta.join(format!("{NOME_DO_CANAL}.json"))))?;
        }
        Ok(())
    }
}

/// As pastas de usuário do Chrome, do Chromium e do Edge.
#[cfg(not(windows))]
fn navegadores() -> Vec<PathBuf> {
    let Some(casa) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Vec::new();
    };
    let (base, nomes) = if cfg!(target_os = "macos") {
        let nomes = ["Google/Chrome", "Chromium", "Microsoft Edge"];
        (casa.join("Library/Application Support"), nomes)
    } else {
        let nomes = ["google-chrome", "chromium", "microsoft-edge"];
        let base = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty());
        (
            base.map_or_else(|| casa.join(".config"), PathBuf::from),
            nomes,
        )
    };
    nomes.iter().map(|nome| base.join(nome)).collect()
}

#[cfg(test)]
mod testes {
    use std::cell::RefCell;

    use super::*;
    use crate::integridade::{conferir, Conferencia};

    #[derive(Default)]
    struct Falso(RefCell<Vec<String>>);

    impl Registro for Falso {
        fn por(&self, canal: &Path) -> io::Result<()> {
            self.0.borrow_mut().push(fs::read_to_string(canal)?);
            Ok(())
        }

        fn tirar(&self) -> io::Result<()> {
            self.0.borrow_mut().push("tirou".into());
            Ok(())
        }
    }

    fn pacote(raiz: &Path, versao: &str, arquivos: &[&str]) -> Pacote {
        fs::create_dir_all(raiz.join(versao).join("extensao")).unwrap();
        let pacote = Pacote::ao_lado_de(&raiz.join(versao));
        for nome in arquivos {
            fs::write(pacote.arquivos.join(nome), versao).unwrap();
        }
        fs::write(&pacote.programa, versao).unwrap();
        pacote
    }

    fn programas(pastas: &Pastas) -> Vec<String> {
        fs::read_dir(pastas.canal.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap())
            .filter(|e| e.file_name().to_string_lossy().starts_with(PROGRAMA))
            .map(|e| fs::read_to_string(e.path()).unwrap())
            .collect()
    }

    #[test]
    fn instala_e_atualiza_sem_sobrar_nada_da_versao_antiga() {
        let raiz = tempfile::tempdir().unwrap();
        let pastas = Pastas::em(raiz.path().join("dados"));
        let v1 = pacote(raiz.path(), "v1", &["manifest.json", "velho.js"]);
        let v2 = pacote(raiz.path(), "v2", &["manifest.json"]);
        assert!(!v1.e_outra_versao(&pastas).unwrap(), "nada instalado");

        instalar(&v1, &pastas, &Falso::default()).unwrap();
        assert!(!v1.e_outra_versao(&pastas).unwrap());
        assert!(v2.e_outra_versao(&pastas).unwrap());

        instalar(&v2, &pastas, &Falso::default()).unwrap();
        let igual = conferir(&pastas.arquivos, &pastas.registro).unwrap();
        assert_eq!(igual, Conferencia::Igual);
        assert!(!pastas.arquivos.join("velho.js").exists());
        assert_eq!(programas(&pastas), ["v2"]);
    }

    #[test]
    fn o_canal_so_aceita_a_nossa_extensao_e_aponta_para_a_copia_da_ponte() {
        let raiz = tempfile::tempdir().unwrap();
        let pastas = Pastas::em(raiz.path().join("dados"));
        let registro = Falso::default();
        let v1 = pacote(raiz.path(), "v1", &["manifest.json"]);
        instalar(&v1, &pastas, &registro).unwrap();
        let canal: serde_json::Value = serde_json::from_str(&registro.0.borrow()[0]).unwrap();
        assert_eq!(canal["name"], "com.zylos.ponte");
        assert_eq!(canal["type"], "stdio");
        assert_eq!(
            canal["allowed_origins"],
            json!(["chrome-extension://jldbenfpjgooaogmpangpfipfaeakjfk/"])
        );
        let programa = Path::new(canal["path"].as_str().unwrap());
        assert!(programa.is_absolute());
        assert_eq!(fs::read_to_string(programa).unwrap(), "v1");
        let achadas = Pastas::do_programa(programa).unwrap();
        assert_eq!(achadas.ponte, pastas.ponte);
    }

    #[cfg(unix)]
    #[test]
    fn falha_na_copia_deixa_a_versao_antiga_inteira() {
        let raiz = tempfile::tempdir().unwrap();
        let pastas = Pastas::em(raiz.path().join("dados"));
        let v1 = pacote(raiz.path(), "v1", &["manifest.json"]);
        instalar(&v1, &pastas, &Falso::default()).unwrap();
        let v2 = pacote(raiz.path(), "v2", &["manifest.json"]);
        std::os::unix::fs::symlink("/etc/hostname", v2.arquivos.join("atalho.js")).unwrap();
        instalar(&v2, &pastas, &Falso::default()).unwrap_err();
        let igual = conferir(&pastas.arquivos, &pastas.registro).unwrap();
        assert_eq!(igual, Conferencia::Igual);
        assert_eq!(programas(&pastas), ["v1"]);
    }

    #[test]
    fn troca_por_dentro_deixa_a_pasta_igual_a_nova() {
        let raiz = tempfile::tempdir().unwrap();
        let (nova, destino) = (raiz.path().join("nova"), raiz.path().join("destino"));
        for (caminho, texto) in [
            ("nova/manifest.json", "v2"),
            ("nova/icones/a.png", "v2"),
            ("nova/icones/novo.png", "v2"),
            ("destino/manifest.json", "v1, mais comprido"),
            ("destino/icones/a.png", "v1"),
            ("destino/icones/velho.png", "v1"),
            ("destino/velha/b.js", "v1"),
            ("destino/velho.js", "v1"),
        ] {
            let caminho = raiz.path().join(caminho);
            fs::create_dir_all(caminho.parent().unwrap()).unwrap();
            fs::write(caminho, texto).unwrap();
        }
        trocar_por_dentro(&nova, &destino).unwrap();
        let resumo = |pasta: &Path| resumo_da_pasta(pasta).unwrap();
        assert_eq!(resumo(&destino), resumo(&nova));
        assert!(!destino.join("velha").exists());
    }

    #[test]
    fn remover_tira_tudo_menos_a_decisao_da_pessoa_e_pode_repetir() {
        let raiz = tempfile::tempdir().unwrap();
        let pastas = Pastas::em(raiz.path().join("dados"));
        let v1 = pacote(raiz.path(), "v1", &["manifest.json"]);
        instalar(&v1, &pastas, &Falso::default()).unwrap();
        let estado = pastas.canal.with_file_name("estado.json");
        fs::write(&estado, "{}").unwrap();
        let registro = Falso::default();
        remover(&pastas, &registro).unwrap();
        remover(&pastas, &registro).unwrap();
        let sobrou: Vec<PathBuf> = fs::read_dir(estado.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert_eq!(sobrou, [estado]);
        assert_eq!(*registro.0.borrow(), ["tirou", "tirou"]);
    }
}
