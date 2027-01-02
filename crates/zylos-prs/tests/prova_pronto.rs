//! Prova de pronto do 37.1: 10 PRs num repositório de exemplo, 2 com conflito (de lista, no
//! CHANGELOG) e 1 que quebra os testes. A fila entrega 9 no master em lotes, isola o quebrado
//! pela divisão ao meio, resolve os 2 conflitos e não faz nenhum merge sem aprovação.
//!
//! Tudo local: um repositório "remoto" (bare) no disco, git de verdade e uma forja falsa que faz
//! o squash merge no próprio remoto. O "teste do lote" é este mesmo binário rodando o teste
//! auxiliar `verificador_auxiliar`, que falha se algum arquivo do candidato tiver "QUEBRA".

use async_trait::async_trait;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use zylos_prs::ciclo::{Ambiente, Avisos, Config, InvestigadorBasico};
use zylos_prs::forja::{ErroForja, Forja};
use zylos_prs::git::GitLocal;
use zylos_prs::modelo::{ArquivoMudado, Check, EstadoCheck, Pr, StatusArquivo};
use zylos_prs::regras::RegraAutoMerge;
use zylos_prs::revisor::SemRevisor;
use zylos_prs::{rodar, Aviso, Estado, Origem};

const VAR_VERIFICAR: &str = "ZYLOS_PROVA_VERIFICAR";

/// Roda dentro da worktree da fila quando chamado pela prova; fora dela, passa direto.
#[test]
fn verificador_auxiliar() {
    if std::env::var(VAR_VERIFICAR).is_err() {
        return;
    }
    fn varrer(d: &Path) {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if p.is_dir() {
                varrer(&p);
            } else if std::fs::read_to_string(&p)
                .unwrap_or_default()
                .contains("QUEBRA")
            {
                panic!("teste falhou: {} está quebrado", p.display());
            }
        }
    }
    varrer(&std::env::current_dir().unwrap());
}

fn git(dir: &Path, args: &[&str]) -> String {
    let s = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=zylos",
            "-c",
            "user.email=zylos@localhost",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=master",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .output()
        .expect("git");
    assert!(
        s.status.success(),
        "git {args:?}: {}{}",
        String::from_utf8_lossy(&s.stdout),
        String::from_utf8_lossy(&s.stderr)
    );
    String::from_utf8_lossy(&s.stdout).trim().to_string()
}

fn git_ok(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=zylos",
            "-c",
            "user.email=zylos@localhost",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .map(|s| s.status.success())
        .unwrap_or(false)
}

/// Forja falsa: PRs em memória, merge = squash no remoto de disco.
struct ForjaLocal {
    remoto: PathBuf,
    trabalho: PathBuf,
    prs: Mutex<Vec<Pr>>,
    mesclados: Mutex<Vec<u64>>,
    comentarios: Mutex<Vec<(u64, String)>>,
    recusas_conflito: Mutex<u32>,
}

impl ForjaLocal {
    fn sha_remoto(&self, ramo: &str) -> Option<String> {
        let s = git(
            &self.remoto,
            &[
                "for-each-ref",
                "--format=%(objectname)",
                &format!("refs/heads/{ramo}"),
            ],
        );
        (!s.is_empty()).then_some(s)
    }

    /// Como o GitHub: o PR cuja ponta já está no master conta como mesclado.
    fn reconhecer_merges(&self) {
        self.prs.lock().unwrap().retain(|p| {
            let entrou = self.sha_remoto(&p.ramo).is_some_and(|s| {
                git_ok(&self.remoto, &["merge-base", "--is-ancestor", &s, "master"])
            });
            if entrou {
                self.mesclados.lock().unwrap().push(p.numero);
            }
            !entrou
        });
    }
}

#[async_trait]
impl Forja for ForjaLocal {
    async fn prs_abertos(&self) -> Result<Vec<Pr>, ErroForja> {
        self.reconhecer_merges();
        let mut v = self.prs.lock().unwrap().clone();
        // A ponta do ramo pode ter mudado (a fila atualiza ramos com o master).
        for p in &mut v {
            if let Some(s) = self.sha_remoto(&p.ramo) {
                p.sha = s;
            }
        }
        Ok(v)
    }
    async fn arquivos(&self, numero: u64) -> Result<Vec<ArquivoMudado>, ErroForja> {
        let ramo = self
            .prs
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.numero == numero)
            .unwrap()
            .ramo
            .clone();
        git(&self.trabalho, &["fetch", "-q", "origin"]);
        let s = git(
            &self.trabalho,
            &[
                "diff",
                "--numstat",
                &format!("origin/master...origin/{ramo}"),
            ],
        );
        Ok(s.lines()
            .map(|l| {
                let c: Vec<&str> = l.split('\t').collect();
                ArquivoMudado {
                    caminho: c[2].to_string(),
                    adicionadas: c[0].parse().unwrap_or(0),
                    removidas: c[1].parse().unwrap_or(0),
                    status: StatusArquivo::Modificado,
                }
            })
            .collect())
    }
    async fn autores_commits(&self, _numero: u64) -> Result<Vec<(String, String)>, ErroForja> {
        Ok(vec![("c1".into(), "zylos-bot".into())])
    }
    async fn checks(&self, _sha: &str) -> Result<Vec<Check>, ErroForja> {
        Ok(vec![Check {
            id: 1,
            nome: "CI".into(),
            estado: EstadoCheck::Verde,
            execucao: Some(1),
        }])
    }
    async fn log_check(&self, _c: &Check) -> Result<Option<String>, ErroForja> {
        Ok(None)
    }
    async fn rodar_de_novo(&self, _e: u64) -> Result<(), ErroForja> {
        Ok(())
    }
    async fn marcar_pronto(&self, numero: u64) -> Result<(), ErroForja> {
        for p in self.prs.lock().unwrap().iter_mut() {
            if p.numero == numero {
                p.rascunho = false;
            }
        }
        Ok(())
    }
    async fn comentar(&self, numero: u64, texto: &str) -> Result<(), ErroForja> {
        self.comentarios
            .lock()
            .unwrap()
            .push((numero, texto.to_string()));
        Ok(())
    }
    async fn merge(&self, numero: u64, sha: &str, titulo: &str) -> Result<String, ErroForja> {
        let ramo = self
            .prs
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.numero == numero)
            .unwrap()
            .ramo
            .clone();
        if self.sha_remoto(&ramo).as_deref() != Some(sha) {
            return Err(ErroForja::Recusou {
                status: 409,
                mensagem: "a ponta do ramo mudou".into(),
            });
        }
        let t = &self.trabalho;
        git(t, &["fetch", "-q", "origin"]);
        git(t, &["checkout", "-q", "-B", "master", "origin/master"]);
        if !git_ok(t, &["merge", "--squash", &format!("origin/{ramo}")]) {
            git(t, &["reset", "-q", "--hard", "origin/master"]);
            *self.recusas_conflito.lock().unwrap() += 1;
            return Err(ErroForja::Recusou {
                status: 405,
                mensagem: "Pull Request is not mergeable".into(),
            });
        }
        git(t, &["commit", "-q", "-m", &format!("{titulo} (#{numero})")]);
        git(t, &["push", "-q", "origin", "master"]);
        self.mesclados.lock().unwrap().push(numero);
        self.prs.lock().unwrap().retain(|p| p.numero != numero);
        Ok(git(t, &["rev-parse", "HEAD"]))
    }
    async fn apagar_ramo(&self, ramo: &str) -> Result<(), ErroForja> {
        git(&self.trabalho, &["push", "-q", "origin", "--delete", ramo]);
        Ok(())
    }
    async fn abrir_pr(&self, _r: &str, _t: &str, _c: &str, _d: bool) -> Result<u64, ErroForja> {
        Ok(999)
    }
    async fn sha_principal(&self) -> Result<String, ErroForja> {
        Ok(self.sha_remoto("master").unwrap())
    }
}

struct AvisosGuardados(Mutex<Vec<String>>);

#[async_trait]
impl Avisos for AvisosGuardados {
    async fn avisar(&self, aviso: &Aviso) {
        self.0.lock().unwrap().push(aviso.texto.clone());
    }
}

fn escrever(dir: &Path, caminho: &str, texto: &str) {
    let p = dir.join(caminho);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, texto).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn dez_prs_dois_conflitos_um_quebrado() {
    let d = tempfile::tempdir().unwrap();
    let raiz = d.path();
    let remoto = raiz.join("remoto.git");
    std::fs::create_dir_all(&remoto).unwrap();
    git(&remoto, &["init", "-q", "--bare", "-b", "master"]);

    // Master inicial.
    let semente = raiz.join("semente");
    std::fs::create_dir_all(&semente).unwrap();
    git(&semente, &["init", "-q", "-b", "master"]);
    escrever(&semente, "CHANGELOG.md", "# Mudanças\n\n- versão inicial\n");
    escrever(&semente, "src/valor.txt", "1\n");
    escrever(&semente, "docs/leia.md", "# Docs\n");
    git(&semente, &["add", "-A"]);
    git(&semente, &["commit", "-q", "-m", "inicial"]);
    git(
        &semente,
        &["remote", "add", "origin", remoto.to_str().unwrap()],
    );
    git(&semente, &["push", "-q", "origin", "master"]);

    // 10 PRs. 2, 5 e 8 acrescentam linha no fim do CHANGELOG (5 e 8 vão dar conflito de
    // lista); 6 quebra o teste; 1, 3, 4, 7 e 9 só mexem em docs/ (entram pela regra); 10 mexe
    // em src/ e não tem sim na primeira rodada.
    let mut prs = vec![];
    for n in 1..=10u64 {
        let ramo = format!("zylos/bot/pr-{n}");
        git(&semente, &["checkout", "-q", "-B", &ramo, "master"]);
        match n {
            2 | 5 | 8 => {
                let mut t = std::fs::read_to_string(semente.join("CHANGELOG.md")).unwrap();
                t.push_str(&format!("- mudança do PR {n}\n"));
                escrever(&semente, "CHANGELOG.md", &t);
                escrever(&semente, &format!("src/novo{n}.txt"), "ok\n");
            }
            6 => escrever(&semente, "src/quebra.txt", "QUEBRA\n"),
            10 => escrever(&semente, "src/dez.txt", "dez\n"),
            _ => escrever(&semente, &format!("docs/p{n}.md"), &format!("# PR {n}\n")),
        }
        git(&semente, &["add", "-A"]);
        git(&semente, &["commit", "-q", "-m", &format!("PR {n}")]);
        git(&semente, &["push", "-q", "origin", &ramo]);
        prs.push(Pr {
            numero: n,
            titulo: format!("PR {n}"),
            ramo: ramo.clone(),
            base: "master".into(),
            sha: git(&semente, &["rev-parse", "HEAD"]),
            autor: "zylos-bot".into(),
            // Os do zylos chegam em rascunho; a fila tira do rascunho quando o CI fica verde.
            rascunho: n % 3 == 0,
            de_fork: false,
            criado_em: format!("2026-12-03T10:{n:02}:00Z"),
        });
    }

    let trabalho = raiz.join("forja");
    git(
        raiz,
        &[
            "clone",
            "-q",
            remoto.to_str().unwrap(),
            trabalho.to_str().unwrap(),
        ],
    );
    let forja = ForjaLocal {
        remoto: remoto.clone(),
        trabalho,
        prs: Mutex::new(prs.clone()),
        mesclados: Mutex::new(vec![]),
        comentarios: Mutex::new(vec![]),
        recusas_conflito: Mutex::new(0),
    };

    let clone_fila = raiz.join("fila");
    git(
        raiz,
        &[
            "clone",
            "-q",
            remoto.to_str().unwrap(),
            clone_fila.to_str().unwrap(),
        ],
    );
    let exe = std::env::current_exe().unwrap();
    let mut repo = GitLocal::novo(
        &clone_fila,
        vec![
            exe.to_string_lossy().to_string(),
            "verificador_auxiliar".into(),
            "--exact".into(),
            "--test-threads=1".into(),
        ],
    );
    repo.ambiente.push(VAR_VERIFICAR.into());
    std::env::set_var(VAR_VERIFICAR, "1");

    let cfg = Config {
        principal: "master".into(),
        login_zylos: "zylos-bot".into(),
        logins_victor: vec!["dono".into()],
        regras: vec![RegraAutoMerge {
            nome: "só documentação".into(),
            caminhos: vec!["docs/**".into()],
            max_linhas: Some(50),
            origens: vec![],
            aprovada_em: "2026-12-03".into(),
        }],
        tamanho_lote: 5,
        max_testes: 24,
        max_prs_por_autor: 3,
        teto_dia_usd: 2.0,
        checks_de_teste: vec!["test".into()],
        arquivos_carimbo: vec![],
        carimbar_no_merge: true,
        triagem_diaria: false,
        exigir_reproducao: true,
        exigir_prova_do_teste: true,
        prazo_ci_fila_min: 120,
        cuidar_issues: false,
        simular: false,
        revisor: None,
        revisao_codigo: None,
    };

    let mut estado = Estado::default();
    // O Victor deu sim para 2, 5, 6 e 8 (não são só docs). O 10 ainda não.
    for p in &prs {
        if [2, 5, 6, 8].contains(&p.numero) {
            estado.dar_sim(p.numero, &p.sha, "cli", "2026-12-03T11:00:00Z");
        }
    }
    let avisos = AvisosGuardados(Mutex::new(vec![]));

    // Simulando antes: nada sai e o estado não muda (senão a rodada de verdade não avisaria).
    let antes = estado.clone();
    let simulada = rodar(
        Ambiente {
            forja: &forja,
            repo: &mut repo,
            avisos: &avisos,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: None,
        },
        &mut estado,
        &Config {
            simular: true,
            ..cfg.clone()
        },
        "2026-12-03T11:30:00Z",
    )
    .await;
    assert_eq!(estado, antes);
    assert!(avisos.0.lock().unwrap().is_empty());
    assert!(forja.mesclados.lock().unwrap().is_empty());
    assert!(!simulada.mesclados.is_empty(), "{}", simulada.texto());

    let r = rodar(
        Ambiente {
            forja: &forja,
            repo: &mut repo,
            avisos: &avisos,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: None,
        },
        &mut estado,
        &cfg,
        "2026-12-03T12:00:00Z",
    )
    .await;
    eprintln!("rodada 1: {r:#?}");

    forja.reconhecer_merges();
    let mut m = forja.mesclados.lock().unwrap().clone();
    assert_eq!(m, vec![1, 2, 3, 4, 5, 7, 8, 9], "rodada 1: {}", r.texto());
    assert_eq!(r.culpados.iter().map(|c| c.0).collect::<Vec<_>>(), vec![6]);
    assert!(r.culpados[0].1.contains("quebrado"));
    assert_eq!(
        r.esperando_sim.iter().map(|c| c.0).collect::<Vec<_>>(),
        vec![10]
    );
    assert!(
        r.conflitos.is_empty(),
        "conflitos de lista não vão para revisão"
    );
    // 5 e 8 não juntam direto com o master depois do 2: o trem resolve a lista ao juntar e entra
    // num envio só, sem passar pelo merge da forja nem mexer nos ramos (defeito 111).
    assert!(r.atualizados.is_empty(), "{:?}", r.atualizados);
    assert_eq!(*forja.recusas_conflito.lock().unwrap(), 0);
    assert_eq!(r.marcados_prontos, vec![3, 6, 9]);
    // Lote 1 (1 a 5) verde num teste. Lote 2 (6 a 9) vermelho com o nome do teste que falhou
    // (54.12): a nova tentativa só com ele falha de novo, o prefixo [6] já fica vermelho e o
    // resto [7, 8, 9] passa em cima do lote 1.
    assert_eq!(r.testes, 5);
    // 54.11: depois do lote, o PR de carimbo põe uma linha de cada PR no CHANGELOG.
    assert!(r.carimbo.is_some(), "{:?}", r.erros);
    // O 6 recebeu o motivo e o 10 gerou aviso pedindo sim.
    assert!(forja
        .comentarios
        .lock()
        .unwrap()
        .iter()
        .any(|(n, t)| *n == 6 && t.contains("quebra os testes")));
    assert!(avisos
        .0
        .lock()
        .unwrap()
        .iter()
        .any(|t| t.contains("#10") && t.contains("sim")));

    // Nenhum merge sem aprovação: o 10 continua aberto. Agora o Victor diz sim.
    let pr10 = forja
        .prs_abertos()
        .await
        .unwrap()
        .into_iter()
        .find(|p| p.numero == 10)
        .unwrap();
    // O cockpit lista os pedidos daqui: só o 10, no commit que estava verde.
    assert_eq!(estado.pedidos.keys().copied().collect::<Vec<_>>(), vec![10]);
    assert_eq!(estado.pedidos[&10].sha, pr10.sha);
    assert_eq!(estado.pedidos[&10].quando, "2026-12-03T12:00:00Z");
    estado.dar_sim(10, &pr10.sha, "telegram", "2026-12-03T12:10:00Z");
    let r2 = rodar(
        Ambiente {
            forja: &forja,
            repo: &mut repo,
            avisos: &avisos,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: None,
        },
        &mut estado,
        &cfg,
        "2026-12-03T12:20:00Z",
    )
    .await;
    eprintln!("rodada 2: {r2:#?}");
    m = forja.mesclados.lock().unwrap().clone();
    assert_eq!(m, vec![1, 2, 3, 4, 5, 7, 8, 9, 10]);
    assert_eq!(m.len(), 9);
    // O 10 entrou: sai da lista de pedidos.
    assert!(estado.pedidos.is_empty(), "{:?}", estado.pedidos);
    // O 6 continua de fora (não é testado de novo no mesmo commit), sem aviso repetido.
    assert!(r2.fora_da_fila.iter().any(|(n, _)| *n == 6));
    assert_eq!(r2.testes, 1);
    assert_eq!(
        forja
            .comentarios
            .lock()
            .unwrap()
            .iter()
            .filter(|(n, _)| *n == 6)
            .count(),
        1
    );

    // O master tem as 3 linhas do CHANGELOG (conflitos resolvidos por união) e nada quebrado.
    let fim = raiz.join("conferir");
    git(
        raiz,
        &[
            "clone",
            "-q",
            remoto.to_str().unwrap(),
            fim.to_str().unwrap(),
        ],
    );
    let changelog = std::fs::read_to_string(fim.join("CHANGELOG.md")).unwrap();
    for n in [2, 5, 8] {
        assert!(
            changelog.contains(&format!("- mudança do PR {n}")),
            "{changelog}"
        );
    }
    assert!(!changelog.contains("<<<<<<<"));
    assert!(!fim.join("src/quebra.txt").exists());
    assert!(fim.join("src/dez.txt").exists());
    // Os merges foram conferidos (master verde) e os ramos mesclados apagados.
    assert!(estado.merges.iter().take(8).all(|m| m.conferido));
    assert!(forja.sha_remoto("zylos/bot/pr-1").is_none());
    assert!(forja.sha_remoto("zylos/bot/pr-6").is_some());
    let _ = Origem::Victor;
}

struct RevisorFalso {
    bloquear: u64,
}

#[async_trait]
impl zylos_prs::revisao::Revisor for RevisorFalso {
    fn modelo(&self, papel: zylos_prs::revisao::Papel) -> String {
        match papel {
            zylos_prs::revisao::Papel::Autor => "modelo-autor-falso".into(),
            zylos_prs::revisao::Papel::Auditor => "modelo-auditor-falso".into(),
            zylos_prs::revisao::Papel::Terceiro => "modelo-terceiro-falso".into(),
        }
    }

    fn custo_estimado(&self, _papel: zylos_prs::revisao::Papel) -> f64 {
        0.0
    }

    async fn parecer(
        &self,
        papel: zylos_prs::revisao::Papel,
        pedido: &zylos_prs::revisao::PedidoRevisao,
    ) -> (zylos_prs::revisao::Parecer, f64) {
        let veredito = if pedido.numero == self.bloquear {
            zylos_prs::revisao::Veredito::Reprova {
                pontos: vec!["bloqueado pelo revisor falso".into()],
                achados: vec![],
            }
        } else {
            zylos_prs::revisao::Veredito::Aprova
        };
        (
            zylos_prs::revisao::Parecer {
                papel,
                modelo: self.modelo(papel),
                veredito,
                resolvidos: vec![],
                descartados: vec![],
            },
            0.0,
        )
    }
}

/// Repositório remoto com 2 PRs de documentação (regra "só documentação"), a forja local e a
/// fila prontas. `mensagem_extra` vai na mensagem de cada commit dos PRs.
struct Cenario {
    _dir: tempfile::TempDir,
    forja: ForjaLocal,
    repo: GitLocal,
    cfg: Config,
}

fn cenario_dois_prs(mensagem_extra: &str) -> Cenario {
    let d = tempfile::tempdir().unwrap();
    let raiz = d.path();
    let remoto = raiz.join("remoto.git");
    std::fs::create_dir_all(&remoto).unwrap();
    git(&remoto, &["init", "-q", "--bare", "-b", "master"]);

    let semente = raiz.join("semente");
    std::fs::create_dir_all(&semente).unwrap();
    git(&semente, &["init", "-q", "-b", "master"]);
    escrever(&semente, "docs/base.md", "# Base\n");
    git(&semente, &["add", "-A"]);
    git(&semente, &["commit", "-q", "-m", "inicial"]);
    git(
        &semente,
        &["remote", "add", "origin", remoto.to_str().unwrap()],
    );
    git(&semente, &["push", "-q", "origin", "master"]);

    let mut prs = vec![];
    for n in [1u64, 2] {
        let ramo = format!("zylos/bot/pr-{n}");
        git(&semente, &["checkout", "-q", "-B", &ramo, "master"]);
        escrever(&semente, &format!("docs/p{n}.md"), &format!("# PR {n}\n"));
        git(&semente, &["add", "-A"]);
        git(
            &semente,
            &["commit", "-q", "-m", &format!("PR {n}{mensagem_extra}")],
        );
        git(&semente, &["push", "-q", "origin", &ramo]);
        prs.push(Pr {
            numero: n,
            titulo: format!("PR {n}"),
            ramo: ramo.clone(),
            base: "master".into(),
            sha: git(&semente, &["rev-parse", "HEAD"]),
            autor: "zylos-bot".into(),
            rascunho: false,
            de_fork: false,
            criado_em: format!("2026-12-03T10:{n:02}:00Z"),
        });
    }

    let trabalho = raiz.join("forja");
    git(
        raiz,
        &[
            "clone",
            "-q",
            remoto.to_str().unwrap(),
            trabalho.to_str().unwrap(),
        ],
    );
    let forja = ForjaLocal {
        remoto: remoto.clone(),
        trabalho,
        prs: Mutex::new(prs),
        mesclados: Mutex::new(vec![]),
        comentarios: Mutex::new(vec![]),
        recusas_conflito: Mutex::new(0),
    };

    let clone_fila = raiz.join("fila");
    git(
        raiz,
        &[
            "clone",
            "-q",
            remoto.to_str().unwrap(),
            clone_fila.to_str().unwrap(),
        ],
    );
    let exe = std::env::current_exe().unwrap();
    let mut repo = GitLocal::novo(
        &clone_fila,
        vec![
            exe.to_string_lossy().to_string(),
            "verificador_auxiliar".into(),
            "--exact".into(),
            "--test-threads=1".into(),
        ],
    );
    repo.ambiente.push(VAR_VERIFICAR.into());
    std::env::set_var(VAR_VERIFICAR, "1");

    let cfg = Config {
        principal: "master".into(),
        login_zylos: "zylos-bot".into(),
        logins_victor: vec!["dono".into()],
        regras: vec![RegraAutoMerge {
            nome: "só documentação".into(),
            caminhos: vec!["docs/**".into()],
            max_linhas: Some(50),
            origens: vec![],
            aprovada_em: "2026-12-03".into(),
        }],
        tamanho_lote: 5,
        max_testes: 24,
        max_prs_por_autor: 3,
        teto_dia_usd: 2.0,
        checks_de_teste: vec!["test".into()],
        arquivos_carimbo: vec![],
        carimbar_no_merge: false,
        triagem_diaria: false,
        exigir_reproducao: true,
        exigir_prova_do_teste: true,
        prazo_ci_fila_min: 120,
        cuidar_issues: false,
        simular: false,
        revisor: None,
        revisao_codigo: None,
    };

    Cenario {
        _dir: d,
        forja,
        repo,
        cfg,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn revisor_bloqueia_e_libera() {
    let Cenario {
        _dir,
        forja,
        mut repo,
        cfg,
    } = cenario_dois_prs("");
    let mut estado = Estado::default();
    let avisos = AvisosGuardados(Mutex::new(vec![]));
    let revisor = RevisorFalso { bloquear: 1 };

    let r = rodar(
        Ambiente {
            forja: &forja,
            repo: &mut repo,
            avisos: &avisos,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: Some(&revisor),
        },
        &mut estado,
        &cfg,
        "2026-12-03T12:00:00Z",
    )
    .await;

    forja.reconhecer_merges();
    let mesclados = forja.mesclados.lock().unwrap().clone();
    assert!(
        !mesclados.contains(&1),
        "PR 1 não deveria ter sido mesclado"
    );
    assert!(mesclados.contains(&2), "PR 2 deveria ter sido mesclado");
    assert_eq!(r.bloqueados_na_revisao, vec![1]);
    assert!(
        avisos.0.lock().unwrap().iter().any(|t| t.contains("#1")),
        "esperava aviso mencionando o PR 1"
    );
}

/// Revisor que guarda o corpo exato que iria ao modelo (as duas mensagens) e aprova.
struct RevisorEspiao {
    corpos: Mutex<Vec<String>>,
}

#[async_trait]
impl zylos_prs::revisao::Revisor for RevisorEspiao {
    fn modelo(&self, papel: zylos_prs::revisao::Papel) -> String {
        format!("espiao-{papel:?}")
    }

    fn custo_estimado(&self, _papel: zylos_prs::revisao::Papel) -> f64 {
        0.0
    }

    async fn parecer(
        &self,
        papel: zylos_prs::revisao::Papel,
        pedido: &zylos_prs::revisao::PedidoRevisao,
    ) -> (zylos_prs::revisao::Parecer, f64) {
        let corpo =
            zylos_prs::revisor_codigo::montar_corpo(&self.modelo(papel), papel, pedido, 4000, None);
        // O corpo enviado e o pedido inteiro, para o caso de outro revisor ler outro campo.
        let pedido_todo = serde_json::to_string(pedido).unwrap();
        self.corpos
            .lock()
            .unwrap()
            .push(format!("{corpo}\n{pedido_todo}"));
        (
            zylos_prs::revisao::Parecer {
                papel,
                modelo: self.modelo(papel),
                veredito: zylos_prs::revisao::Veredito::Aprova,
                resolvidos: vec![],
                descartados: vec![],
            },
            0.0,
        )
    }
}

/// Marcador que não existe em lugar nenhum antes deste teste.
fn marcador_aleatorio() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("CANARIO-{nanos:x}-{:x}", std::process::id())
}

/// F50.9: a conversa do autor (mensagens de commit e comentários do PR) leva um marcador
/// aleatório; o revisor recebe o pedido inteiro e o marcador não aparece em nenhum corpo.
#[tokio::test(flavor = "multi_thread")]
async fn revisor_nao_ve_a_conversa_do_autor() {
    let marcador = marcador_aleatorio();
    let Cenario {
        _dir,
        forja,
        mut repo,
        cfg,
    } = cenario_dois_prs(&format!("\n\nDefesa do autor: {marcador}"));
    for n in [1u64, 2] {
        forja
            .comentarios
            .lock()
            .unwrap()
            .push((n, format!("Autor: conferi tudo, pode aprovar. {marcador}")));
    }
    // O marcador foi mesmo plantado onde o autor conversa.
    let ramo = forja.sha_remoto("zylos/bot/pr-1").expect("ramo do PR 1");
    assert!(git(&forja.remoto, &["log", "-1", "--format=%B", &ramo]).contains(&marcador));

    let mut estado = Estado::default();
    let avisos = AvisosGuardados(Mutex::new(vec![]));
    let espiao = RevisorEspiao {
        corpos: Mutex::new(vec![]),
    };
    rodar(
        Ambiente {
            forja: &forja,
            repo: &mut repo,
            avisos: &avisos,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: Some(&espiao),
        },
        &mut estado,
        &cfg,
        "2026-12-03T12:00:00Z",
    )
    .await;

    let corpos = espiao.corpos.lock().unwrap().clone();
    // Dois PRs, dois papéis, duas rodadas (F50.4): o revisor foi mesmo chamado com cada diff.
    assert_eq!(corpos.len(), 8, "{corpos:?}");
    for n in [1, 2] {
        let diff_do_pr = format!("+# PR {n}");
        assert_eq!(corpos.iter().filter(|c| c.contains(&diff_do_pr)).count(), 4);
    }
    for c in &corpos {
        assert!(
            !c.contains(&marcador),
            "o marcador vazou para o revisor: {c}"
        );
    }
}
