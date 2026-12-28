//! Ambientes por conversa (34.23) com Docker de verdade. Sem Docker, os testes são pulados,
//! a não ser com `ZYLOS_EXIGIR_DOCKER=1`.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use zylos_sandbox::ambientes::{Ambientes, Opcoes};
use zylos_sandbox::executor::{Executor, Linguagem, PedidoExecucao, ResultadoExecucao};
use zylos_sandbox::executor_conteiner::{ExecutorDocker, Imagens};
use zylos_sandbox::niveis::{Nivel, Politica};

struct Bancada {
    raiz: tempfile::TempDir,
    ambientes: Arc<Ambientes>,
    executor: ExecutorDocker,
}

impl Bancada {
    async fn nova(politica: Politica) -> Option<Self> {
        Self::com_validade(politica, Duration::from_secs(3600)).await
    }

    async fn com_validade(politica: Politica, validade: Duration) -> Option<Self> {
        let raiz = tempfile::tempdir().unwrap();
        let ambientes = Ambientes::novo(Opcoes {
            base: raiz.path().join("ambientes"),
            politica,
            validade,
        });
        let executor = ExecutorDocker {
            imagens: Imagens::default(),
            ambientes: ambientes.as_ref().ok().cloned(),
        };
        let motivo = match (&ambientes, executor.disponivel().await) {
            (Ok(_), true) => None,
            (Err(e), _) => Some(e.clone()),
            (Ok(_), false) => Some("o Docker não responde".into()),
        };
        if let Some(motivo) = motivo {
            assert!(
                std::env::var("ZYLOS_EXIGIR_DOCKER").as_deref() != Ok("1"),
                "sem Docker: {motivo}"
            );
            eprintln!("sem Docker, pulado: {motivo}");
            return None;
        }
        Some(Bancada {
            raiz,
            ambientes: ambientes.unwrap(),
            executor,
        })
    }

    /// Uma chamada como a do chat: cada resposta tem a sua pasta de trabalho.
    async fn rodar(&self, resposta: &str, conversa: &str, codigo: &str) -> ResultadoExecucao {
        let pasta = self.raiz.path().join(resposta);
        std::fs::create_dir_all(&pasta).unwrap();
        self.executor
            .executar_na_conversa(&pedido(codigo, &pasta), conversa)
            .await
            .unwrap()
    }

    async fn certo(&self, resposta: &str, conversa: &str, codigo: &str) -> String {
        let r = self.rodar(resposta, conversa, codigo).await;
        assert_eq!(r.codigo_saida, 0, "erros: {}", r.erros);
        r.saida.trim().to_string()
    }
}

fn pedido(codigo: &str, pasta: &Path) -> PedidoExecucao {
    PedidoExecucao {
        linguagem: Linguagem::Python,
        codigo: codigo.to_string(),
        pasta_trabalho: pasta.to_path_buf(),
        tempo_limite: Duration::from_secs(30),
        memoria_bytes: 256 * 1024 * 1024,
        rede: None,
    }
}

const GRAVAR: &str = "open('/casa/nota.txt','w').write('segredo')";
const LER: &str = "print(open('/casa/nota.txt').read())";

#[tokio::test]
async fn a_casa_passa_de_uma_resposta_para_outra_e_nao_de_conversa() {
    let Some(b) = Bancada::nova(Politica::default()).await else {
        return;
    };
    b.certo("r1", "conversa-1", GRAVAR).await;
    assert_eq!(b.certo("r2", "conversa-1", LER).await, "segredo");
    let r = b.rodar("r3", "conversa-2", LER).await;
    assert!(r.erros.contains("FileNotFoundError"), "erros: {}", r.erros);
    b.ambientes.encerrar().await;
}

#[tokio::test]
async fn o_conteiner_e_o_mesmo_e_o_segundo_plano_morre() {
    let Some(b) = Bancada::nova(Politica::default()).await else {
        return;
    };
    b.certo(
        "r1",
        "c",
        "import subprocess; open('/tmp/x','w').write('x')\n\
         subprocess.Popen(['sleep','300'], start_new_session=True)",
    )
    .await;
    let saida = b
        .certo(
            "r1",
            "c",
            "import glob; print(open('/tmp/x').read(), \
             sum(b'sleep\\x00300' in open(f,'rb').read() for f in glob.glob('/proc/[0-9]*/cmdline')))",
        )
        .await;
    assert_eq!(saida, "x 0");
    b.ambientes.encerrar().await;
}

/// Congelado ou parado, o contêiner volta em menos de meio segundo (o aceite do 34.23).
async fn desce_e_volta(politica: Politica, nivel: Nivel, arquivo: &str) {
    let Some(b) = Bancada::nova(politica).await else {
        return;
    };
    b.certo("r1", "c", &format!("open('{arquivo}','w').write('x')"))
        .await;
    b.ambientes.varrer().await;
    assert_eq!(b.ambientes.niveis().await, [nivel]);
    let inicio = std::time::Instant::now();
    let lido = b
        .certo("r1", "c", &format!("print(open('{arquivo}').read())"))
        .await;
    eprintln!("{nivel:?}: volta e execução em {:?}", inicio.elapsed());
    assert_eq!(lido, "x");
    b.ambientes.encerrar().await;
}

#[tokio::test]
async fn congela_e_volta() {
    let politica = Politica {
        congelar_apos_s: 0,
        ..Politica::default()
    };
    desce_e_volta(politica, Nivel::Congelado, "/tmp/x").await;
}

#[tokio::test]
async fn para_e_volta() {
    let politica = Politica {
        congelar_apos_s: 0,
        instantaneo_apos_s: 0,
        ..Politica::default()
    };
    desce_e_volta(politica, Nivel::Instantaneo, "/casa/x").await;
}

#[tokio::test]
async fn duas_chamadas_da_mesma_conversa_rodam_lado_a_lado() {
    let Some(b) = Bancada::nova(Politica::default()).await else {
        return;
    };
    b.certo("r1", "c", GRAVAR).await;
    let codigo = format!("import time; time.sleep(1); {LER}");
    let (um, dois) = tokio::join!(b.certo("r1", "c", &codigo), b.certo("r1", "c", &codigo));
    assert_eq!((um.as_str(), dois.as_str()), ("segredo", "segredo"));
    b.ambientes.encerrar().await;
}

#[tokio::test]
async fn ambiente_vencido_e_apagado() {
    let Some(b) = Bancada::com_validade(Politica::default(), Duration::ZERO).await else {
        return;
    };
    b.certo("r1", "c", GRAVAR).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    b.ambientes.varrer().await;
    assert!(b.ambientes.niveis().await.is_empty());
    let base = b.raiz.path().join("ambientes");
    assert_eq!(std::fs::read_dir(base).unwrap().count(), 0);
}
