//! `scripts/delegar-programa.sh`: um pedido do `delegar` não espera compilação quando o PC já tem
//! um programa guardado, e dois runners não compilam ao mesmo tempo. O `cargo` daqui é de mentira:
//! só conta as compilações e escreve um programa que sai com 101, como o de verdade sem bot.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Pc {
    pasta: tempfile::TempDir,
}

fn escrever(caminho: &Path, texto: &str) {
    fs::create_dir_all(caminho.parent().unwrap()).unwrap();
    fs::write(caminho, texto).unwrap();
}

impl Pc {
    fn novo() -> Self {
        let pc = Pc {
            pasta: tempfile::tempdir().unwrap(),
        };
        let cargo = pc.em("bin/cargo");
        escrever(
            &cargo,
            "#!/bin/sh\necho x >> \"$CONTADOR\"\nsleep \"${DEMORA:-0}\"\n\
             mkdir -p \"$CARGO_TARGET_DIR/debug/examples\"\n\
             printf '#!/bin/sh\\nexit %s\\n' \"${SAIDA_DO_PROGRAMA:-101}\" \
             > \"$CARGO_TARGET_DIR/debug/examples/delegar.exe\"\n\
             chmod +x \"$CARGO_TARGET_DIR/debug/examples/delegar.exe\"\n",
        );
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        pc.git(&["init", "-q"]);
        escrever(&pc.em("repo/examples/src/lib.rs"), "");
        pc.mudar("examples/delegar.rs", "1");
        pc.mudar("crates/zylos-pensar/lib.rs", "1");
        pc
    }

    fn em(&self, rel: &str) -> PathBuf {
        self.pasta.path().join(rel)
    }

    fn git(&self, args: &[&str]) {
        fs::create_dir_all(self.em("repo")).unwrap();
        let ok = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(self.em("repo"))
            .status()
            .unwrap();
        assert!(ok.success(), "git {args:?}");
    }

    fn mudar(&self, arquivo: &str, texto: &str) {
        escrever(&self.em("repo").join(arquivo), texto);
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "x"]);
    }

    fn comando(&self, runner: &str, ramo: &str, args: &[&str]) -> Command {
        let roteiro = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/delegar-programa.sh");
        let caminho = format!(
            "{}:{}",
            self.em("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let mut c = Command::new("bash");
        c.arg(roteiro)
            .args(args)
            .current_dir(self.em("repo"))
            .env("PATH", caminho)
            .env("CONTADOR", self.em("contador"))
            .env("CARGO_TARGET_DIR", self.em(runner))
            .env("ZYLOS_DELEGAR_COFRE", self.em("perfil do usuário/cofre"))
            .env("ZYLOS_DELEGAR_PAUSA_S", "0.1")
            .env("GITHUB_REF", format!("refs/heads/{ramo}"));
        c
    }

    fn rodar(&self, runner: &str, ramo: &str, args: &[&str]) -> String {
        saida(self.comando(runner, ramo, args).output().unwrap())
    }

    /// Prepara e confere que nenhum caminho do PC saiu no log, que é público.
    fn preparar(&self, runner: &str, ramo: &str, args: &[&str]) {
        let args = [&["preparar"], args].concat();
        let log = self.rodar(runner, ramo, &args);
        assert!(!log.contains(self.pasta.path().to_str().unwrap()), "{log}");
    }

    fn achar(&self, runner: &str, ramo: &str) -> PathBuf {
        let p = PathBuf::from(self.rodar(runner, ramo, &["achar"]).trim());
        assert!(p.is_file(), "{}", p.display());
        p
    }

    fn compilacoes(&self) -> usize {
        fs::read_to_string(self.em("contador")).map_or(0, |t| t.lines().count())
    }
}

fn saida(o: Output) -> String {
    let tudo = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.status.success(), "{tudo}");
    tudo
}

#[test]
fn mudanca_no_master_nao_faz_o_pedido_compilar_e_a_noite_refaz() {
    let pc = Pc::novo();
    pc.preparar("r1", "master", &[]);
    assert_eq!(pc.compilacoes(), 1);
    let antigo = pc.achar("r1", "master");

    pc.mudar("crates/zylos-pensar/lib.rs", "2");
    pc.mudar("examples/delegar.rs", "2");
    // O outro runner também se serve do guardado.
    pc.preparar("r2", "master", &[]);
    assert_eq!(pc.compilacoes(), 1);
    assert_eq!(pc.achar("r2", "master"), antigo);

    pc.preparar("r1", "master", &["--novo"]);
    pc.preparar("r1", "master", &["--novo"]);
    assert_eq!(pc.compilacoes(), 2);
    assert_ne!(pc.achar("r2", "master"), antigo);
    assert!(antigo.is_file(), "um pedido pode estar usando o anterior");
}

#[test]
fn dois_runners_sem_programa_compilam_uma_vez_so() {
    let pc = Pc::novo();
    let filhos: Vec<_> = ["r1", "r2"]
        .map(|r| {
            pc.comando(r, "master", &["preparar"])
                .env("DEMORA", "1")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .into_iter()
        .collect();
    for f in filhos {
        saida(f.wait_with_output().unwrap());
    }
    assert_eq!(pc.compilacoes(), 1);
    assert_eq!(pc.achar("r1", "master"), pc.achar("r2", "master"));
}

#[test]
fn trava_de_um_job_que_morreu_nao_segura_a_fila() {
    let pc = Pc::novo();
    let trava = pc.em("perfil do usuário/cofre/compilando");
    fs::create_dir_all(&trava).unwrap();
    let antes = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    fs::File::open(&trava).unwrap().set_modified(antes).unwrap();
    pc.preparar("r1", "master", &[]);
    assert_eq!(pc.compilacoes(), 1);
    assert!(!trava.exists());
}

#[test]
fn ramo_que_muda_o_delegar_usa_o_seu_e_nao_guarda() {
    let pc = Pc::novo();
    pc.preparar("r1", "master", &[]);
    let do_master = pc.achar("r1", "master");
    // Ramo que não mexeu no delegar: o programa do master serve.
    pc.mudar("crates/zylos-pensar/lib.rs", "ramo");
    pc.preparar("r1", "ramo", &[]);
    assert_eq!(pc.compilacoes(), 1);
    assert_eq!(pc.achar("r1", "ramo"), do_master);

    pc.mudar("examples/delegar.rs", "ramo");
    pc.preparar("r1", "ramo", &[]);
    assert_eq!(pc.compilacoes(), 2);
    assert!(pc.achar("r1", "ramo").starts_with(pc.em("r1")));
    assert_eq!(pc.achar("r1", "master"), do_master);
}

#[test]
fn programa_que_nao_abre_nao_fica_guardado() {
    let pc = Pc::novo();
    let o = pc
        .comando("r1", "master", &["preparar"])
        .env("SAIDA_DO_PROGRAMA", "127")
        .output()
        .unwrap();
    assert!(saida(o).contains("não guardei"));
    assert!(pc.achar("r1", "master").starts_with(pc.em("r1")));

    pc.preparar("r1", "master", &[]);
    assert_eq!(pc.compilacoes(), 2);
    pc.rodar("r1", "master", &["descartar"]);
    pc.preparar("r1", "master", &[]);
    assert_eq!(pc.compilacoes(), 3);
}
