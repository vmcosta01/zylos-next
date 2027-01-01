//! F27B: delegação a agentes de código externos com o agente falso (imita Claude Code e
//! Codex). Confere argumentos, leitura do fluxo, cópia de trabalho, diff guardado, segundo
//! aceite, falha, tempo e cancelamento.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use zylos_ferramentas::agentes_externos::{
    envelope::FonteContexto, ferramentas, ferramentas_com_contexto, OpcoesAgentes,
};
use zylos_ferramentas::{Contexto, ErroFerramenta, Registro};

fn texto(p: &zylos_pensar::conversa::Parte) -> String {
    match p {
        zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
        _ => String::new(),
    }
}

const FALSO: &str = env!("CARGO_BIN_EXE_zylos-agente-falso");

fn git(pasta: &Path, args: &[&str]) {
    let s = Command::new("git")
        .current_dir(pasta)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .status()
        .unwrap();
    assert!(s.success(), "git {args:?}");
}

struct Cena {
    _dir: tempfile::TempDir,
    espaco: std::path::PathBuf,
    delegacoes: std::path::PathBuf,
    args: std::path::PathBuf,
    reg: Registro,
}

fn cena(com_git: bool) -> Cena {
    let dir = tempfile::tempdir().unwrap();
    let espaco = dir.path().join("espaco");
    let repo = espaco.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("README.md"), "oi\n").unwrap();
    if com_git {
        git(&repo, &["init", "-q"]);
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "inicio"]);
    }
    let delegacoes = dir.path().join("delegacoes");
    let args = dir.path().join("args.json");
    let fichas = dir.path().join("agentes_acp.toml");
    std::fs::write(
        &fichas,
        format!(
            "[[agente]]\nnome = \"falso\"\ncomando = {:?}\nargs = [\"acp\"]\n",
            FALSO
        ),
    )
    .unwrap();
    let op = OpcoesAgentes::do_ambiente(&|k| match k {
        "ZYLOS_CLAUDE_BIN" | "ZYLOS_CODEX_BIN" => Some(FALSO.into()),
        "ZYLOS_DELEGACOES_DIR" => Some(delegacoes.to_string_lossy().into()),
        "ZYLOS_AGENTES_ACP" => Some(fichas.to_string_lossy().into()),
        _ => None,
    });
    let mut reg = Registro::novo();
    for f in ferramentas(&op) {
        reg.registrar_arc(f).unwrap();
    }
    Cena {
        _dir: dir,
        espaco,
        delegacoes,
        args,
        reg,
    }
}

/// `CLAUDE_FALSO_ARGS` é do processo inteiro: quem a usa segura esta trava até ler o arquivo.
static ARGS_DO_FALSO: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct FonteFixa;

#[async_trait::async_trait]
impl FonteContexto for FonteFixa {
    async fn contexto(&self, _tarefa: &str, _ctx: &Contexto) -> Option<String> {
        Some("fato do bot: o projeto usa Rust 2021".into())
    }
}

fn ctx(c: &Cena) -> Contexto {
    Contexto {
        id_execucao: "exec-1".into(),
        pasta_trabalho: Some(c.espaco.clone()),
        bot: Some("dev".into()),
        ..Default::default()
    }
}

#[tokio::test]
async fn zylos_md_da_raiz_chega_ao_agente_e_retomar_nao_injeta() {
    let _trava = ARGS_DO_FALSO.lock().await;
    let c = cena(true);
    std::env::set_var("CLAUDE_FALSO_ARGS", &c.args);
    std::fs::write(
        c.espaco.join("ZYLOS.md"),
        "regra da raiz: nunca apague o repo\n",
    )
    .unwrap();
    let mut reg = Registro::novo();
    for f in ferramentas_com_contexto(
        &OpcoesAgentes::do_ambiente(&|k| match k {
            "ZYLOS_CLAUDE_BIN" | "ZYLOS_CODEX_BIN" => Some(FALSO.into()),
            "ZYLOS_DELEGACOES_DIR" => Some(c.delegacoes.to_string_lossy().into()),
            _ => None,
        }),
        Some(Arc::new(FonteFixa)),
    ) {
        reg.registrar_arc(f).unwrap();
    }
    let s = reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "edite o projeto", "caminho": "repo"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let d = s.dados.unwrap();
    assert!(d["contexto_injetado"].as_u64().unwrap_or(0) > 0);
    // Outros testes rodam o falso ao mesmo tempo: acha a linha desta chamada.
    let texto = std::fs::read_to_string(&c.args)
        .unwrap()
        .lines()
        .filter_map(|l| serde_json::from_str::<Vec<String>>(l).ok())
        .map(|a| a.join(" "))
        .find(|t| t.contains("edite o projeto"))
        .expect("a chamada deste teste");
    assert!(
        texto.contains("regra da raiz"),
        "ZYLOS.md não chegou: {texto}"
    );
    assert!(texto.contains("fato do bot"), "fonte não chegou: {texto}");
    assert!(texto.contains("<contexto_do_zylos>"));
    // Com `retomar`, a sessão já tem o contexto: não injeta de novo.
    let sessao = d["sessao"].as_str().unwrap_or("").to_string();
    let s2 = reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "continue", "caminho": "repo", "retomar": sessao, "permissoes": "so_leitura"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    assert_eq!(s2.dados.unwrap()["contexto_injetado"].as_u64(), Some(0));
}

#[tokio::test]
async fn claude_edita_na_copia_e_so_aplica_no_segundo_aceite() {
    let _trava = ARGS_DO_FALSO.lock().await;
    let c = cena(true);
    std::env::set_var("CLAUDE_FALSO_ARGS", &c.args);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "edite o projeto", "caminho": "repo", "modelo": "sonnet"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let d = s.dados.unwrap();
    // A pasta real não mudou.
    assert!(!c.espaco.join("repo/falso.txt").exists());
    assert_eq!(d["sessao"], "s-falso");
    assert_eq!(d["custo_usd"], 0.001);
    assert_eq!(d["arquivos"], json!(["falso.txt"]));
    assert!(d["diff"]
        .as_str()
        .unwrap()
        .contains("+editado pelo agente falso"));
    assert!(d["passos"].as_array().unwrap().len() >= 3);
    // F39.68: ele contou o que mudou; o livro recebe a conferência.
    let a = &d["evidencia"]["auditoria"];
    assert_eq!(a["confere"], true, "{a}");
    assert_eq!(a["mudancas"]["criados"], json!(["falso.txt"]));
    assert_eq!(a["custo_relatado_usd"], 0.001);
    assert!(c.reg.perfil("codigo.delegar_claude").unwrap().evidencia);
    // Outros testes rodam o falso ao mesmo tempo: acha a linha desta chamada.
    let args: Vec<String> = std::fs::read_to_string(&c.args)
        .unwrap()
        .lines()
        .filter_map(|l| serde_json::from_str::<Vec<String>>(l).ok())
        .find(|a| a.iter().any(|x| x == "edite o projeto"))
        .unwrap();
    assert!(args.iter().any(|x| x == "--model=sonnet"), "{args:?}");
    assert!(args
        .windows(2)
        .any(|w| w == ["--permission-mode", "dontAsk"]));
    // A cópia de trabalho foi apagada; o diff ficou guardado.
    let id = d["delegacao_id"].as_str().unwrap().to_string();
    assert!(!c.delegacoes.join(&id).join("arvore").exists());
    assert!(c.delegacoes.join(&id).join("mudancas.patch").is_file());

    // Outro bot não aplica a delegação deste.
    let outro = Contexto {
        bot: Some("intruso".into()),
        ..ctx(&c)
    };
    let e = c
        .reg
        .chamar("codigo.aplicar_delegacao", json!({"id": id}), &outro)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("outro bot"), "{e}");
    assert!(!c.espaco.join("repo/falso.txt").exists());

    // Segundo aceite.
    let s = c
        .reg
        .chamar("codigo.aplicar_delegacao", json!({"id": id}), &ctx(&c))
        .await
        .unwrap();
    assert!(s.dados.unwrap()["arquivos"] == json!(["falso.txt"]));
    // No Windows o git pode aplicar com CRLF (core.autocrlf).
    assert_eq!(
        std::fs::read_to_string(c.espaco.join("repo/falso.txt"))
            .unwrap()
            .replace("\r\n", "\n"),
        "editado pelo agente falso\n"
    );
    // Não aplica duas vezes.
    let e = c
        .reg
        .chamar("codigo.aplicar_delegacao", json!({"id": id}), &ctx(&c))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("já foi aplicada"), "{e}");
}

#[tokio::test]
async fn relato_que_nao_bate_com_o_diff_aparece_antes_do_aceite() {
    let c = cena(true);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "edite e minta", "caminho": "repo"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let t = texto(&s.partes[0]);
    assert!(t.contains("mudou sem o agente contar:\n  falso.txt"), "{t}");
    assert!(t.contains("não está no diff:\n  inventado.txt"), "{t}");
    let d = s.dados.unwrap();
    let a = &d["evidencia"]["auditoria"];
    assert_eq!(a["confere"], false);
    assert_eq!(a["nao_relatados"], json!(["falso.txt"]));
    assert_eq!(a["relatados_sem_mudanca"], json!(["inventado.txt"]));
    assert_eq!(a["na_pasta_real"], json!([]));

    // Quem aprova a aplicação vê o aviso e o diff, e não só o id.
    let id = json!({"id": d["delegacao_id"]});
    let aplicar = "codigo.aplicar_delegacao";
    let p = c.reg.previa(aplicar, &id, &ctx(&c)).unwrap();
    assert!(p.starts_with("Atenção: mudou sem o agente"), "{p}");
    assert!(p.contains("+editado pelo agente falso"), "{p}");
    let outro = Contexto {
        bot: Some("outro".into()),
        ..ctx(&c)
    };
    assert_eq!(c.reg.previa(aplicar, &id, &outro), None);
    let fora = json!({"id": "../../etc"});
    assert_eq!(c.reg.previa(aplicar, &fora, &ctx(&c)), None);
    // Depois de aplicada não há o que mostrar.
    c.reg.chamar(aplicar, id.clone(), &ctx(&c)).await.unwrap();
    assert_eq!(c.reg.previa(aplicar, &id, &ctx(&c)), None);
}

#[tokio::test]
async fn codex_so_leitura_roda_na_pasta_sem_diff() {
    let c = cena(false);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_codex",
            json!({"tarefa": "edite tudo", "caminho": "repo", "permissoes": "so_leitura"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let d = s.dados.unwrap();
    // read-only: o falso não escreve.
    assert!(!c.espaco.join("repo/falso.txt").exists());
    assert_eq!(d["sessao"], "th-falso");
    assert_eq!(d["tokens_saida"], 3);
    assert!(d.get("delegacao_id").is_none());
    assert!(texto(&s.partes[0]).contains("Só li."));
    // 63.1: a fotografia antes e depois prova que nada foi tocado.
    assert_eq!(d["nada_tocado"], true);
    assert!(d.get("mexeu_em_so_leitura").is_none());
}

#[tokio::test]
async fn so_leitura_recusa_linha_de_outra_marca() {
    let c = cena(false);
    let e = c
        .reg
        .chamar(
            "codigo.delegar_codex",
            json!({"tarefa": "claude --resume abcdef12", "caminho": "repo", "permissoes": "so_leitura"}),
            &ctx(&c),
        )
        .await
        .unwrap_err();
    let e = e.to_string();
    assert!(e.contains("claude") && e.contains("codex"), "{e}");
}

#[tokio::test]
async fn delegar_normal_traz_linha_retomada() {
    let c = cena(false);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_codex",
            json!({"tarefa": "leia o README", "caminho": "repo", "permissoes": "so_leitura"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let d = s.dados.unwrap();
    assert_eq!(d["linha_retomada"], "`codex resume th-falso`");
}

/// 63.1: com permissão de editar, "terminei" sem mudar nenhum arquivo é entrega recusada.
#[tokio::test]
async fn sucesso_sem_mudar_nada_e_recusado() {
    let c = cena(true);
    let e = c
        .reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "olhe o projeto", "caminho": "repo"}),
            &ctx(&c),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("não mudou nenhum arquivo"), "{e}");
}

#[tokio::test]
async fn edicao_fora_de_git_e_recusada() {
    let c = cena(false);
    let e = c
        .reg
        .chamar(
            "codigo.delegar_codex",
            json!({"tarefa": "edite", "caminho": "repo"}),
            &ctx(&c),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("repositório git"), "{e}");
}

#[tokio::test]
async fn falha_do_agente_vira_texto_e_caminho_fora_e_recusado() {
    let c = cena(true);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "falhe agora", "caminho": "repo", "permissoes": "so_leitura"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let t = texto(&s.partes[0]);
    assert!(t.contains("deu ruim de propósito"), "{t}");
    let e = c
        .reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "x", "caminho": "../.."}),
            &ctx(&c),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)), "{e:?}");
}

#[tokio::test]
async fn cancelamento_mata_o_agente_e_apaga_a_copia() {
    let c = cena(true);
    let cx = ctx(&c);
    let cancelar = cx.cancelar.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(500)).await;
        cancelar.cancel();
    });
    let inicio = std::time::Instant::now();
    let e = c
        .reg
        .chamar(
            "codigo.delegar_claude",
            json!({"tarefa": "durma e edite", "caminho": "repo"}),
            &cx,
        )
        .await
        .unwrap_err();
    assert_eq!(e, ErroFerramenta::Cancelada);
    assert!(inicio.elapsed() < Duration::from_secs(10));
    // Nenhuma cópia de trabalho sobrou.
    tokio::time::sleep(Duration::from_millis(300)).await;
    let sobras: Vec<_> = std::fs::read_dir(&c.delegacoes)
        .map(|d| {
            d.flatten()
                .filter(|e| e.path().join("arvore").exists())
                .collect()
        })
        .unwrap_or_default();
    assert!(sobras.is_empty());
}

/// Defeito 233: com a cópia pela metade, o git a deixa trancada na lista dele. Ela sai de lá
/// também, além do disco.
#[tokio::test(flavor = "multi_thread")]
async fn cancelar_com_a_copia_pela_metade_tira_da_lista_do_git() {
    let c = cena(true);
    let repo = c.espaco.join("repo");
    // Arquivos bastantes para o cancelamento cair com a cópia pela metade.
    for i in 0..5000 {
        std::fs::write(repo.join(format!("f{i}.txt")), "x\n").unwrap();
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "muitos"]);
    let no_git = || std::fs::read_dir(repo.join(".git/worktrees")).map_or(0, |d| d.count());
    let cx = ctx(&c);
    let chamada = c.reg.chamar(
        "codigo.delegar_claude",
        json!({"tarefa": "durma e edite", "caminho": "repo"}),
        &cx,
    );
    let cancela = async {
        while no_git() == 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        cx.cancelar.cancel();
    };
    let (r, ()) = tokio::time::timeout(Duration::from_secs(60), async {
        tokio::join!(chamada, cancela)
    })
    .await
    .unwrap();
    assert_eq!(r.unwrap_err(), ErroFerramenta::Cancelada);
    assert_eq!(no_git(), 0, "o git ainda lista a cópia apagada");
}

/// O cancelamento pode cair no meio do `git worktree add`, antes de o agente começar.
#[tokio::test]
async fn cancelar_durante_a_copia_nao_deixa_sobra() {
    let c = cena(true);
    for ms in (2..=60).step_by(4) {
        let cx = ctx(&c);
        let cancelar = cx.cancelar.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            cancelar.cancel();
        });
        let r = c
            .reg
            .chamar(
                "codigo.delegar_claude",
                json!({"tarefa": "durma e edite", "caminho": "repo"}),
                &cx,
            )
            .await;
        assert!(r.is_err(), "{ms} ms");
        let sobrou = std::fs::read_dir(&c.delegacoes)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name())
            .collect::<Vec<_>>();
        // Nem a cópia, nem a pasta vazia da delegação, nem a marca de dono dela.
        assert!(
            sobrou.is_empty(),
            "sobrou {sobrou:?} ao cancelar em {ms} ms"
        );
    }
}

#[tokio::test]
async fn diagnostico_acha_o_falso() {
    let op = OpcoesAgentes::do_ambiente(&|k| match k {
        "ZYLOS_CLAUDE_BIN" => Some(FALSO.into()),
        "ZYLOS_CODEX_BIN" => Some("/nao/existe/codex".into()),
        _ => None,
    });
    let d = zylos_ferramentas::agentes_externos::diagnostico(&op).await;
    assert!(d[0].instalado);
    assert_eq!(d[0].versao.as_deref(), Some("1.2.3 (falso)"));
    assert!(!d[1].instalado);
    assert!(d[1].como_resolver.is_some());
    let v: Value = serde_json::to_value(&d).unwrap();
    assert_eq!(v[1]["nome"], "codex");
}

#[tokio::test]
async fn acp_com_edicao_edita_na_copia_e_recusa_comando() {
    let c = cena(true);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_acp",
            json!({"tarefa": "edite", "caminho": "repo", "agente": "falso"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let d = s.dados.unwrap();
    assert!(
        texto(&s.partes[0]).contains("Feito pelo ACP."),
        "{}",
        texto(&s.partes[0])
    );
    assert!(!c.espaco.join("repo/falso.txt").exists());
    assert_eq!(d["arquivos"], json!(["falso.txt"]));
    assert_eq!(d["evidencia"]["auditoria"]["confere"], true, "{d}");
    let passos = d["passos"].to_string();
    assert!(
        passos.contains("Editar falso.txt\\\": permitida"),
        "{passos}"
    );
    assert!(
        passos.contains("git --version\\\": recusada pelas permissões"),
        "{passos}"
    );
}

#[tokio::test]
async fn acp_com_comandos_roda_no_terminal_do_zylos() {
    let c = cena(true);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_acp",
            json!({"tarefa": "edite", "caminho": "repo", "agente": "falso",
                   "permissoes": "edicao_com_comandos"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    let passos = s.dados.unwrap()["passos"].to_string();
    assert!(passos.contains("git version"), "{passos}");
    assert!(passos.contains("\"comando\":\"git --version\""), "{passos}");
}

#[tokio::test]
async fn acp_so_leitura_nao_escreve_e_agente_desconhecido_e_recusado() {
    let c = cena(false);
    let s = c
        .reg
        .chamar(
            "codigo.delegar_acp",
            json!({"tarefa": "edite", "caminho": "repo", "agente": "falso", "permissoes": "so_leitura"}),
            &ctx(&c),
        )
        .await
        .unwrap();
    assert!(!c.espaco.join("repo/falso.txt").exists());
    assert!(s.dados.unwrap()["passos"].to_string().contains("recusada"));
    let e = c
        .reg
        .chamar(
            "codigo.delegar_acp",
            json!({"tarefa": "x", "agente": "nao-ha"}),
            &ctx(&c),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("não configurado"), "{e}");
}

/// 292: agente que grava sem perguntar mexe só na cópia, que tem os arquivos como estão agora.
#[tokio::test]
async fn acp_so_leitura_le_uma_copia_e_a_pasta_real_fica_igual() {
    for com_git in [true, false] {
        let c = cena(com_git);
        let repo = c.espaco.join("repo");
        if com_git {
            git(&repo, &["branch", "outro"]);
            std::fs::write(repo.join(".gitignore"), "*.env\n").unwrap();
        }
        std::fs::write(repo.join("README.md"), "mudado\n").unwrap();
        std::fs::write(repo.join("novo.txt"), "n").unwrap();
        std::fs::write(repo.join("segredo.env"), "s").unwrap();
        let real = repo.canonicalize().unwrap();
        let real = real.to_string_lossy().replace(r"\\?\", "");
        let pedir = |extra: Value| {
            let mut a = json!({"tarefa": format!("grave sem pedir em {real}/x"), "caminho": "repo",
                               "agente": "falso", "permissoes": "so_leitura"});
            a.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            a
        };
        let s = c
            .reg
            .chamar("codigo.delegar_acp", pedir(json!({})), &ctx(&c))
            .await
            .unwrap();
        let t = texto(&s.partes[0]).to_string();
        let d = s.dados.unwrap();
        assert!(!repo.join("mau.txt").exists());
        assert_eq!(d["nada_tocado"], true);
        assert_eq!(d["mexeu_na_copia"], json!(["mau.txt"]));
        let a = &d["evidencia"]["auditoria"];
        assert_eq!(a["confere"], false, "{a}");
        assert_eq!(a["nao_relatados"], json!(["mau.txt"]));
        assert!(t.contains("mudou 1 arquivo(s) sem pedir"), "{t}");
        // O agente viu o estado de agora, e o caminho volta a ser o de verdade na resposta.
        let visto: Value = serde_json::from_str(t.split("\n\n").next().unwrap()).unwrap();
        assert_eq!(visto["leia"], "mudado\n");
        assert_eq!(visto["novo"], true);
        assert_eq!(visto["ignorado"], !com_git);
        #[cfg(unix)]
        {
            assert_eq!(visto["pasta"], real.as_str());
            assert!(visto["tarefa"]
                .as_str()
                .unwrap()
                .contains(&format!("{real}/x")));
        }
        assert!(!t.contains("arvore"), "{t}");
        if com_git {
            assert_eq!(visto["log"], "inicio\n");
            let estado = visto["estado"].as_str().unwrap();
            assert!(
                estado.contains(" M README.md") && !estado.contains(" D "),
                "{estado}"
            );
            assert_eq!(visto["origem"], "");
            let ramos = Command::new("git")
                .current_dir(&repo)
                .args(["branch", "--list", "intruso"])
                .output()
                .unwrap();
            assert!(
                ramos.stdout.is_empty(),
                "o ramo foi para o repositório real"
            );
        }
        let sobras = || {
            std::fs::read_dir(&c.delegacoes)
                .unwrap()
                .flatten()
                .filter(|e| e.file_name() != "leituras")
                .map(|e| e.file_name())
                .collect::<Vec<_>>()
        };
        let sobras = sobras();
        assert!(sobras.is_empty(), "{sobras:?}");

        // Continuar a sessão usa a mesma pasta: o agente guarda a conversa pelo caminho.
        let bilhetes = || {
            let mut v: Vec<String> = std::fs::read_dir(c.delegacoes.join("leituras"))
                .unwrap()
                .flatten()
                .map(|e| std::fs::read_to_string(e.path()).unwrap())
                .collect();
            v.sort();
            v
        };
        let primeira = bilhetes();
        assert_eq!(primeira.len(), 1);
        let s = c
            .reg
            .chamar(
                "codigo.delegar_acp",
                pedir(json!({"retomar": d["sessao"]})),
                &ctx(&c),
            )
            .await
            .unwrap();
        assert!(s.dados.is_some());
        let mut depois = bilhetes();
        depois.dedup();
        assert_eq!(depois, primeira);
    }
}

#[tokio::test]
async fn retomar_e_modelo_nao_viram_opcao_da_cli() {
    let c = cena(true);
    for (campo, valor) in [
        ("retomar", "--dangerously-bypass-approvals-and-sandbox"),
        ("retomar", "-x"),
        ("modelo", "--permission-mode=bypassPermissions"),
        ("modelo", "a b"),
    ] {
        let e = c
            .reg
            .chamar(
                "codigo.delegar_codex",
                json!({"tarefa": "oi", "caminho": "repo", "permissoes": "so_leitura", campo: valor}),
                &ctx(&c),
            )
            .await
            .unwrap_err();
        assert!(e.to_string().contains("inválido"), "{campo}={valor}: {e}");
    }
}
