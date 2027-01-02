//! 93.4: publicar com os programas das lojas trocados por um roteiro que anota o que recebeu.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_ferramentas::http::Segredos;
use zylos_ferramentas::{loja, Contexto};

/// O programa da loja é achado por variável de ambiente: um teste por vez.
static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Mesa {
    trabalho: tempfile::TempDir,
    programas: tempfile::TempDir,
    _vez: tokio::sync::MutexGuard<'static, ()>,
}

impl Mesa {
    /// `fala` é o que o programa da loja imprime, no ensaio e no envio; `codigo`, a saída do
    /// ensaio.
    async fn nova(fala: &str, codigo: i32) -> Self {
        Self::com_ensaio(fala, codigo, fala).await
    }

    async fn com_ensaio(ensaio: &str, codigo: i32, fala: &str) -> Self {
        let vez = VEZ.lock().await;
        let m = Mesa {
            trabalho: tempfile::tempdir().unwrap(),
            programas: tempfile::tempdir().unwrap(),
            _vez: vez,
        };
        std::fs::create_dir_all(m.trabalho.path().join("jogo/dados")).unwrap();
        std::fs::write(m.trabalho.path().join("jogo/jogo.exe"), "binário").unwrap();
        std::fs::write(m.trabalho.path().join("jogo/dados/fase.txt"), "fase 1").unwrap();
        let programa = m.programas.path().join("programa.sh");
        let nota = m.nota();
        let nota = nota.display();
        std::fs::write(
            &programa,
            format!(
                "#!/bin/sh\necho \"$@\" >> {nota}\nenv >> {nota}\n\
                 for a in \"$@\"; do case \"$a\" in *.vdf) cat \"$a\" >> {nota};; esac; done\n\
                 [ -d \"$2\" ] && find \"$2\" -type f >> {nota}\n\
                 [ -e {nota}.ensaio ] || {{ touch {nota}.ensaio; echo '{ensaio}'; exit {codigo}; }}\n\
                 echo '{fala}'\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&programa, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::env::set_var("ZYLOS_BUTLER", &programa);
        std::env::set_var("ZYLOS_STEAMCMD", &programa);
        m
    }

    fn nota(&self) -> PathBuf {
        self.programas.path().join("nota.txt")
    }

    fn anotado(&self) -> Option<String> {
        std::fs::read_to_string(self.nota()).ok()
    }

    async fn rodar(&self, nome: &str, a: Value) -> Result<Value, String> {
        let ctx = Contexto {
            pasta_trabalho: Some(self.trabalho.path().to_path_buf()),
            segredos: Segredos::de_pares(&[
                ("ITCH_CHAVE", "chave-do-itch"),
                ("STEAM_USUARIO", "conta-steam"),
            ]),
            ..Default::default()
        };
        let todas = loja::ferramentas();
        let f = todas.iter().find(|f| f.perfil().nome == nome).unwrap();
        match f.executar(a, &ctx).await {
            Ok(s) => Ok(s.dados.unwrap()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn resumo(&self) -> Value {
        let c = self
            .rodar("loja.conferir", json!({ "pasta": "jogo" }))
            .await;
        c.unwrap()["resumo"].clone()
    }

    async fn publicar(&self, loja: &str, destino: &str, resumo: Value) -> Result<Value, String> {
        self.rodar(
            "loja.publicar",
            json!({ "loja": loja, "pasta": "jogo", "destino": destino, "versao": "1.0.2", "resumo": resumo }),
        )
        .await
    }

    fn recibo(&self) -> Value {
        let mut pasta = std::fs::read_dir(self.trabalho.path().join(".zylos/lojas")).unwrap();
        let caminho = pasta.next().unwrap().unwrap().path();
        serde_json::from_str(&std::fs::read_to_string(caminho).unwrap()).unwrap()
    }
}

#[tokio::test]
async fn itch_sobe_so_a_versao_aprovada_e_deixa_recibo() {
    let m = Mesa::nova("enviado com chave-do-itch", 0).await;
    let publicar = &loja::ferramentas()[1];
    assert!(publicar.perfil().aprovacao_obrigatoria);
    let resumo = m.resumo().await;

    std::fs::write(m.trabalho.path().join("jogo/dados/fase.txt"), "fase 2").unwrap();
    let e = m
        .publicar("itch", "ana/jogo:windows", resumo)
        .await
        .unwrap_err();
    assert!(e.contains("nada foi enviado"), "{e}");
    assert!(m.anotado().is_none());

    let resumo = m.resumo().await;
    m.publicar("itch", "ana/jogo:windows", resumo.clone())
        .await
        .unwrap();
    let nota = m.anotado().unwrap();
    assert!(
        nota.contains("ana/jogo:windows --userversion 1.0.2"),
        "{nota}"
    );
    assert!(nota.contains("BUTLER_API_KEY=chave-do-itch"), "{nota}");
    assert!(nota.contains("jogo/dados/fase.txt"), "{nota}");
    assert!(!nota.contains("ZYLOS_BUTLER"), "{nota}");
    // O ensaio vem primeiro, sem a chave.
    let (antes, _) = nota.split_once("BUTLER_API_KEY").unwrap();
    assert!(antes.contains("--userversion 1.0.2 --dry-run"), "{nota}");
    assert_eq!(nota.matches("--dry-run").count(), 1, "{nota}");
    let r = m.recibo();
    assert_eq!(r["loja"], "itch");
    assert_eq!(r["versao"], "1.0.2");
    assert_eq!(r["resumo"], resumo);
    assert_eq!(r["situacao"], "enviado");
    assert!(!r.to_string().contains("chave-do-itch"), "{r}");
}

#[tokio::test]
async fn steam_monta_sem_por_no_ar() {
    let m = Mesa::nova("Successfully finished AppID 1000 build", 0).await;
    let resumo = m.resumo().await;
    m.publicar("steam", "1000/1001", resumo).await.unwrap();
    let nota = m.anotado().unwrap();
    assert!(
        nota.starts_with("+login conta-steam +run_app_build "),
        "{nota}"
    );
    assert!(
        nota.contains("\"AppID\" \"1000\"") && nota.contains("\"1001\""),
        "{nota}"
    );
    assert!(!nota.to_lowercase().contains("setlive"), "{nota}");
    let ensaio = nota.find("\"Preview\" \"1\"").unwrap();
    assert!(ensaio < nota.find("\"Preview\" \"0\"").unwrap(), "{nota}");
}

#[tokio::test]
async fn ensaio_que_falha_nao_envia_nada() {
    let m = Mesa::com_ensaio("sem espaço", 1, "enviado").await;
    let resumo = m.resumo().await;
    let e = m.publicar("itch", "ana/jogo:windows", resumo).await;
    let e = e.unwrap_err();
    assert!(
        e.contains("nada foi enviado") && e.contains("sem espaço"),
        "{e}"
    );
    assert!(!m.anotado().unwrap().contains("BUTLER_API_KEY"));
    assert_eq!(m.recibo()["situacao"], "falhou no ensaio");
}

#[tokio::test]
async fn pacote_que_nao_abre_e_recusado() {
    let m = Mesa::nova("", 0).await;
    let jogo = m.trabalho.path().join("jogo");
    let conferir = || m.rodar("loja.conferir", json!({ "pasta": "jogo" }));
    std::fs::remove_file(jogo.join("jogo.exe")).unwrap();
    let e = conferir().await.unwrap_err();
    assert!(e.contains("não há jogo para abrir"), "{e}");
    let dentro = jogo.join("dados/jogo.exe");
    std::fs::write(&dentro, "binário").unwrap();
    conferir().await.unwrap();
    std::fs::remove_file(dentro).unwrap();
    for nome in ["index.html", "index.js", "index.wasm"] {
        std::fs::write(jogo.join(nome), "const GODOT_CONFIG = {}").unwrap();
    }
    let e = conferir().await.unwrap_err();
    assert!(e.contains("falta index.pck"), "{e}");
    std::fs::write(jogo.join("index.pck"), "x").unwrap();
    conferir().await.unwrap();
}

#[tokio::test]
async fn steam_sem_login_ensina_a_entrar_e_o_recibo_diz_que_falhou() {
    let m = Mesa::nova("Logging in user conta-steam: FAILED (Invalid Password)", 0).await;
    let resumo = m.resumo().await;
    let e = m.publicar("steam", "1000/1001", resumo).await.unwrap_err();
    assert!(
        e.contains("Falta o login") && !e.contains("conta-steam"),
        "{e}"
    );
    assert_eq!(m.recibo()["situacao"], "falhou no ensaio");
}

#[tokio::test]
async fn o_que_nao_devia_sair_e_destino_errado_param_antes() {
    let m = Mesa::nova("", 0).await;
    let resumo = m.resumo().await;
    for (loja, destino) in [
        ("itch", "Ana/jogo"),
        ("steam", "1000/x"),
        ("itch", "ana/a:b/c"),
    ] {
        let e = m.publicar(loja, destino, resumo.clone()).await.unwrap_err();
        assert!(e.contains("destino"), "{e}");
    }
    let jogo = m.trabalho.path().join("jogo");
    std::fs::write(jogo.join("dados/.env.local"), "SENHA=1").unwrap();
    let e = m
        .rodar("loja.conferir", json!({ "pasta": "jogo" }))
        .await
        .unwrap_err();
    assert!(e.contains("dados/.env.local"), "{e}");
    std::fs::remove_file(jogo.join("dados/.env.local")).unwrap();
    std::os::unix::fs::symlink("/etc/hostname", jogo.join("atalho")).unwrap();
    let e = m
        .rodar("loja.conferir", json!({ "pasta": "jogo" }))
        .await
        .unwrap_err();
    assert!(e.contains("atalho"), "{e}");
    assert!(m.anotado().is_none());
}
