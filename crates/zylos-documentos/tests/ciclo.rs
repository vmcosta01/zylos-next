//! Aceite da F33 trilha C: "Um runbook que falhou na execução gera pós-incidente e correção do
//! `.md` e do `.yaml` que passa no esquema e no ensaio." Executor, juiz, redator e ensaio são
//! falsos; o índice, a busca, o portão (esquema real do repositório), a gravação e o log de
//! decisões são os de verdade.

use std::path::Path;
use std::sync::Mutex;

use zylos_documentos::correcao::{
    Ciclo, Ensaio, Execucao, Executor, Juiz, PassoExecutado, PedidoCorrecao, Redator, SemEnsaio,
    Situacao, Veredito,
};
use zylos_documentos::metodo::{Achado, Fase, RegistroEmMemoria};
use zylos_documentos::portao::Correcao;
use zylos_documentos::{Documento, Incidente, Indice};

fn escrever(raiz: &Path, rel: &str, c: &str) {
    let p = raiz.join(rel);
    std::fs::create_dir_all(p.parent().expect("pai")).expect("pasta");
    std::fs::write(p, c).expect("gravar");
}

const YAML_VELHO: &str = r#"metadata:
  name: zylos-backup
  version: "1.0"
  trigger: backup_falhou
  audience: ["sre"]
  estimated_duration_minutes: 5
  tags: ["backup"]
preconditions: []
steps:
  - id: copiar
    action: execute
    command: "cargo run -p zylos-cli --bin backup-velho"
validation: []
rollback: []
"#;

fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().expect("tmp");
    let r = d.path();
    let esq = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/soar/runbook-schema.yaml"),
    )
    .expect("esquema");
    escrever(r, "docs/soar/runbook-schema.yaml", &esq);
    escrever(
        r,
        "Cargo.toml",
        "[workspace]\nmembers = [\"apps/zylos-cli\"]\n",
    );
    escrever(
        r,
        "apps/zylos-cli/Cargo.toml",
        "[package]\nname = \"zylos-cli\"\n",
    );
    escrever(r, "apps/zylos-cli/src/main.rs", "fn main() {}\n");
    escrever(
        r,
        "runbooks/rb-zylos-backup.md",
        "# Backup do zylos\n\n## Backup falhou\n\n```\ncargo run -p zylos-cli --bin backup-velho\n```\n",
    );
    escrever(
        r,
        "docs/soar/runbooks/zylos-backup.runbook.yaml",
        YAML_VELHO,
    );
    escrever(
        r,
        "PRD.md",
        "# PRD\n\n## Login falhou por senha\n\nA tela de login aceita senha.\n",
    );
    d
}

struct ExecutorFalso {
    ok: bool,
}
impl Executor for ExecutorFalso {
    async fn executar(&self, _d: &Documento, _i: &Incidente) -> Execucao {
        Execucao {
            ok: self.ok,
            resumo: if self.ok {
                "tudo certo".into()
            } else {
                "passo copiar falhou".into()
            },
            passos: vec![PassoExecutado {
                id: "copiar".into(),
                comando: "cargo run -p zylos-cli --bin backup-velho".into(),
                saida: if self.ok {
                    "ok".into()
                } else {
                    "error: no bin target named `backup-velho`".into()
                },
                codigo: Some(if self.ok { 0 } else { 101 }),
                ok: self.ok,
            }],
        }
    }
}

struct JuizFalso {
    achado_sem_prova: bool,
}
impl Juiz for JuizFalso {
    async fn julgar(&self, _d: &Documento, _i: &Incidente, e: &Execucao) -> Veredito {
        let mut achados = Vec::new();
        if self.achado_sem_prova {
            achados.push(Achado {
                titulo: "acho que falta um passo".into(),
                comando: String::new(),
                saida: String::new(),
                codigo: None,
            });
        }
        Veredito {
            resolvido: e.ok,
            motivo: if e.ok {
                "resolvido".into()
            } else {
                "o binário não existe mais".into()
            },
            achados,
        }
    }
}

/// Redator que na primeira tentativa só corrige o `.md` (o portão recusa: par fora) e na
/// segunda corrige os dois.
struct RedatorFalso {
    tentativas: Mutex<usize>,
    so_md_primeiro: bool,
}
impl Redator for RedatorFalso {
    async fn propor(&self, p: &PedidoCorrecao<'_>) -> Option<Vec<Correcao>> {
        let n = {
            let mut t = self.tentativas.lock().expect("lock");
            *t += 1;
            *t
        };
        let mut v = Vec::new();
        for (caminho, atual) in &p.atuais {
            let novo = atual.replace("--bin backup-velho", "--bin zylos-cli -- backup");
            if caminho.ends_with(".md") || !(self.so_md_primeiro && n == 1) {
                v.push(Correcao {
                    caminho: caminho.clone(),
                    novo: if caminho == "PRD.md" {
                        atual.replace("aceita senha", "aceita senha e chave de acesso")
                    } else {
                        novo
                    },
                });
            }
        }
        Some(v)
    }
}

struct EnsaioQueFalha;
impl Ensaio for EnsaioQueFalha {
    async fn ensaiar(&self, _d: &Documento, _c: &[Correcao]) -> Result<String, String> {
        Err("o passo copiar saiu com 2 no sandbox".into())
    }
}

fn inc_backup() -> Incidente {
    Incidente {
        id: "inc-42".into(),
        titulo: "Backup noturno falhou".into(),
        categoria: "backup_falhou".into(),
        origem: "monitor".into(),
        severidade: "alta".into(),
        descricao: String::new(),
    }
}

#[tokio::test]
async fn runbook_que_falhou_e_corrigido_md_e_yaml_juntos_com_pos_incidente() {
    let d = repo();
    let r = d.path();
    let indice = Indice::montar(r);
    let reg = RegistroEmMemoria::default();
    let redator = RedatorFalso {
        tentativas: Mutex::new(0),
        so_md_primeiro: true,
    };
    let ciclo = Ciclo {
        raiz: r,
        indice: &indice,
        executor: &ExecutorFalso { ok: false },
        juiz: &JuizFalso {
            achado_sem_prova: true,
        },
        redator: &redator,
        ensaio: &SemEnsaio,
        registro: &reg,
        gravar: true,
    };
    let rel = ciclo.rodar(&inc_backup()).await;
    assert_eq!(
        rel.documento.as_deref(),
        Some("docs/soar/runbooks/zylos-backup.runbook.yaml")
    );
    assert_eq!(
        rel.situacao,
        Situacao::Corrigido {
            arquivos: vec![
                "docs/soar/runbooks/zylos-backup.runbook.yaml".into(),
                "runbooks/rb-zylos-backup.md".into()
            ]
        },
        "{rel:#?}"
    );
    // A primeira proposta (só o .md) foi recusada pelo portão; a segunda passou.
    assert_eq!(*redator.tentativas.lock().expect("lock"), 2);
    // Interrogate: o achado sem execução foi recusado; o passo que falhou ficou.
    assert_eq!(rel.recusados.len(), 1);
    assert_eq!(rel.veredito.as_ref().expect("veredito").achados.len(), 1);
    // Os dois arquivos mudaram juntos e o YAML novo passa no esquema.
    let y = std::fs::read_to_string(r.join("docs/soar/runbooks/zylos-backup.runbook.yaml"))
        .expect("yaml");
    let m = std::fs::read_to_string(r.join("runbooks/rb-zylos-backup.md")).expect("md");
    assert!(y.contains("--bin zylos-cli -- backup") && m.contains("--bin zylos-cli -- backup"));
    assert_eq!(
        zylos_documentos::portao::conferir_runbook_yaml(r, &y),
        Ok(())
    );
    // Pós-incidente gravado, com o log de decisões em TSV.
    let pos = rel.pos_incidente.as_deref().expect("pós-incidente");
    assert!(pos.starts_with("docs/pos-incidentes/") && pos.ends_with("-inc-42.md"));
    let pm = std::fs::read_to_string(r.join(pos)).expect("pós");
    assert!(pm.contains("corrigido sozinho"));
    assert!(pm.contains("ts\tciclo\tfase"));
    // Toda fase deixou decisão registrada.
    let fases: Vec<Fase> = reg.decisoes().iter().map(|d| d.fase).collect();
    for f in [
        Fase::Achar,
        Fase::Executar,
        Fase::Verificar,
        Fase::Corrigir,
        Fase::Portao,
        Fase::Aplicar,
        Fase::PosIncidente,
    ] {
        assert!(fases.contains(&f), "falta {f:?} em {fases:?}");
    }
    assert!(rel.decisoes.iter().all(|d| d.entrada.is_some()));
}

#[tokio::test]
async fn documento_que_funcionou_nao_muda() {
    let d = repo();
    let r = d.path();
    let indice = Indice::montar(r);
    let reg = RegistroEmMemoria::default();
    let ciclo = Ciclo {
        raiz: r,
        indice: &indice,
        executor: &ExecutorFalso { ok: true },
        juiz: &JuizFalso {
            achado_sem_prova: false,
        },
        redator: &RedatorFalso {
            tentativas: Mutex::new(0),
            so_md_primeiro: false,
        },
        ensaio: &SemEnsaio,
        registro: &reg,
        gravar: true,
    };
    let rel = ciclo.rodar(&inc_backup()).await;
    assert_eq!(rel.situacao, Situacao::Resolvido);
    let y = std::fs::read_to_string(r.join("docs/soar/runbooks/zylos-backup.runbook.yaml"))
        .expect("yaml");
    assert_eq!(y, YAML_VELHO);
}

#[tokio::test]
async fn ensaio_que_falha_nao_grava() {
    let d = repo();
    let r = d.path();
    let indice = Indice::montar(r);
    let ciclo = Ciclo {
        raiz: r,
        indice: &indice,
        executor: &ExecutorFalso { ok: false },
        juiz: &JuizFalso {
            achado_sem_prova: false,
        },
        redator: &RedatorFalso {
            tentativas: Mutex::new(0),
            so_md_primeiro: false,
        },
        ensaio: &EnsaioQueFalha,
        registro: &RegistroEmMemoria::default(),
        gravar: true,
    };
    let rel = ciclo.rodar(&inc_backup()).await;
    assert!(
        matches!(rel.situacao, Situacao::NaoCorrigido { ref motivo } if motivo.contains("ensaio")),
        "{:?}",
        rel.situacao
    );
    let y = std::fs::read_to_string(r.join("docs/soar/runbooks/zylos-backup.runbook.yaml"))
        .expect("yaml");
    assert_eq!(y, YAML_VELHO);
}

#[tokio::test]
async fn sem_documento_vira_lacuna_no_pos_incidente() {
    let d = repo();
    let r = d.path();
    let indice = Indice::montar(r);
    let ciclo = Ciclo {
        raiz: r,
        indice: &indice,
        executor: &ExecutorFalso { ok: false },
        juiz: &JuizFalso {
            achado_sem_prova: false,
        },
        redator: &RedatorFalso {
            tentativas: Mutex::new(0),
            so_md_primeiro: false,
        },
        ensaio: &SemEnsaio,
        registro: &RegistroEmMemoria::default(),
        gravar: true,
    };
    let inc = Incidente {
        id: "inc-7".into(),
        titulo: "Impressora sem papel".into(),
        ..Default::default()
    };
    let rel = ciclo.rodar(&inc).await;
    assert_eq!(rel.situacao, Situacao::SemDocumento);
    let pm = std::fs::read_to_string(r.join(rel.pos_incidente.expect("pós"))).expect("pós");
    assert!(pm.contains("Lacuna"));
}

/// Um contrato (PRD) nunca muda sozinho: a correção passa no portão e espera a pessoa.
#[tokio::test]
async fn contrato_espera_aprovacao_da_pessoa() {
    let d = repo();
    let r = d.path();
    let indice = Indice::montar(r);
    let ciclo = Ciclo {
        raiz: r,
        indice: &indice,
        executor: &ExecutorFalso { ok: false },
        juiz: &JuizFalso {
            achado_sem_prova: false,
        },
        redator: &RedatorFalso {
            tentativas: Mutex::new(0),
            so_md_primeiro: false,
        },
        ensaio: &SemEnsaio,
        registro: &RegistroEmMemoria::default(),
        gravar: true,
    };
    let inc = Incidente {
        id: "inc-9".into(),
        titulo: "Login falhou".into(),
        ..Default::default()
    };
    let rel = ciclo.rodar_em(&inc, Some("PRD.md")).await;
    assert_eq!(rel.situacao, Situacao::AguardandoAprovacao, "{rel:#?}");
    assert_eq!(rel.correcoes.len(), 1);
    let prd = std::fs::read_to_string(r.join("PRD.md")).expect("prd");
    assert!(
        !prd.contains("chave de acesso"),
        "o PRD mudou sem aprovação"
    );
}
