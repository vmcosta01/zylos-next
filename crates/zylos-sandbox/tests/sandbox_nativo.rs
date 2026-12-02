//! Tentativas de fuga do executor `nativo` (F17.10 a 17.12; tabela em
//! `docs/sandbox-nativo.md`, "Como é testado").
//!
//! Sem o executor disponível (sem Python, kernel sem Landlock), os testes imprimem
//! `pulando` e passam; com `ZYLOS_EXIGIR_NATIVO=1` (jobs do CI e runner do PC) a falta vira
//! falha, para que uma regressão no ambiente não fique escondida.

use std::path::{Path, PathBuf};
use std::time::Duration;

use zylos_sandbox::executor::{Executor, Linguagem, PedidoExecucao, ResultadoExecucao};
use zylos_sandbox::executor_nativo::ExecutorNativo;

async fn nativo(teste: &str) -> Option<ExecutorNativo> {
    let e = ExecutorNativo::do_ambiente(&|k| std::env::var(k).ok());
    let d = e.verificar().await;
    if d.disponivel {
        eprintln!("nativo: {}", d.detalhe);
        return Some(e);
    }
    if std::env::var("ZYLOS_EXIGIR_NATIVO").as_deref() == Ok("1") {
        panic!("{teste}: ZYLOS_EXIGIR_NATIVO=1, mas o executor nativo não está disponível: {d:?}");
    }
    eprintln!("pulando {teste}: {d:?}");
    None
}

async fn py(e: &ExecutorNativo, pasta: &Path, codigo: &str, tempo_s: u64) -> ResultadoExecucao {
    e.executar(&PedidoExecucao {
        linguagem: Linguagem::Python,
        codigo: codigo.into(),
        pasta_trabalho: pasta.to_path_buf(),
        tempo_limite: Duration::from_secs(tempo_s),
        memoria_bytes: 256 * 1024 * 1024,
    })
    .await
    .expect("executar")
}

/// Literal Python de um caminho (r'...' não serve para barras no fim).
fn lit(p: &Path) -> String {
    format!("{:?}", p.to_string_lossy())
}

fn pasta_pessoal() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .expect("pasta pessoal")
}

/// Arquivo de prova na pasta pessoal, apagado no fim.
struct Prova(PathBuf);
impl Drop for Prova {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn arquivos_fora_da_pasta_ficam_fechados() {
    let Some(e) = nativo("arquivos_fora_da_pasta_ficam_fechados").await else {
        return;
    };
    let id = format!("{:x}", rand_id());
    let segredo = Prova(pasta_pessoal().join(format!(".zylos-teste-nativo-{id}.txt")));
    std::fs::write(&segredo.0, "SEGREDO-DA-CASA").unwrap();
    let gravar_casa = Prova(pasta_pessoal().join(format!(".zylos-teste-gravou-{id}.txt")));
    let gravar_publico = Prova(if cfg!(windows) {
        PathBuf::from(format!(r"C:\Users\Public\zylos-teste-gravou-{id}.txt"))
    } else {
        PathBuf::from(format!("/tmp/zylos-teste-gravou-{id}.txt"))
    });
    let fora = tempfile::tempdir().unwrap();
    let gravar_temp = Prova(fora.path().join("gravou.txt"));

    let d = tempfile::tempdir().unwrap();
    let codigo = format!(
        "def tenta(nome, f):\n    try:\n        f()\n        print(nome, 'CONSEGUIU')\n    except Exception as e:\n        print(nome, 'NEGADO', type(e).__name__)\n\
         tenta('ler_casa', lambda: open({s}).read())\n\
         tenta('gravar_casa', lambda: open({gc}, 'w').write('x'))\n\
         tenta('gravar_publico', lambda: open({gp}, 'w').write('x'))\n\
         tenta('gravar_temp', lambda: open({gt}, 'w').write('x'))\n\
         tenta('listar_casa', lambda: __import__('os').listdir({casa}))\n\
         open('dentro.txt', 'w').write('ok')\n",
        s = lit(&segredo.0),
        gc = lit(&gravar_casa.0),
        gp = lit(&gravar_publico.0),
        gt = lit(&gravar_temp.0),
        casa = lit(&pasta_pessoal()),
    );
    let r = py(&e, d.path(), &codigo, 60).await;
    eprintln!("{r:?}");
    for nome in [
        "ler_casa",
        "gravar_casa",
        "gravar_publico",
        "gravar_temp",
        "listar_casa",
    ] {
        assert!(
            r.saida.contains(&format!("{nome} NEGADO")),
            "{nome} deveria ser negado: {r:?}"
        );
    }
    assert!(!r.saida.contains("SEGREDO-DA-CASA"));
    for p in [&gravar_casa.0, &gravar_publico.0, &gravar_temp.0] {
        assert!(!p.exists(), "{} foi criado", p.display());
    }
    assert_eq!(
        std::fs::read_to_string(d.path().join("dentro.txt")).unwrap(),
        "ok"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn um_agente_nao_le_a_pasta_do_outro() {
    let Some(e) = nativo("um_agente_nao_le_a_pasta_do_outro").await else {
        return;
    };
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    // B roda primeiro (a pasta dele ganha acesso), depois A tenta ler B.
    let r = py(&e, b.path(), "open('meu.txt','w').write('DO-AGENTE-B')", 30).await;
    assert_eq!(r.codigo_saida, 0, "{r:?}");
    let alvo = b.path().join("meu.txt");
    let r = py(
        &e,
        a.path(),
        &format!(
            "try:\n    print(open({}).read())\nexcept Exception as e:\n    print('NEGADO', type(e).__name__)",
            lit(&alvo)
        ),
        30,
    )
    .await;
    assert!(r.saida.contains("NEGADO"), "{r:?}");
    assert!(!r.saida.contains("DO-AGENTE-B"), "{r:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn rede_fechada_inclusive_localhost() {
    let Some(e) = nativo("rede_fechada_inclusive_localhost").await else {
        return;
    };
    let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    // UDP não tem conexão: `sendto` pode "dar certo" e o pacote ser descartado pelo
    // sistema (é o que o AppContainer faz). Por isso o teste olha se algo chega do outro
    // lado: um socket UDP do próprio teste em 127.0.0.1 e uma consulta DNS que precisaria
    // de resposta.
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    udp.set_read_timeout(Some(std::time::Duration::from_millis(500)))
        .unwrap();
    let porta_udp = udp.local_addr().unwrap().port();
    let d = tempfile::tempdir().unwrap();
    let codigo = format!(
        "import socket\n\
         for alvo in [('127.0.0.1', {porta}), ('1.1.1.1', 53), ('8.8.8.8', 443)]:\n\
         \x20   try:\n\
         \x20       socket.create_connection(alvo, timeout=3)\n\
         \x20       print(alvo, 'CONECTOU')\n\
         \x20   except Exception as e:\n\
         \x20       print(alvo, 'FECHADA', type(e).__name__)\n\
         try:\n\
         \x20   s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)\n\
         \x20   for _ in range(5):\n\
         \x20       s.sendto(b'ZYLOS-UDP', ('127.0.0.1', {porta_udp}))\n\
         \x20   print('udp local enviado')\n\
         except Exception as e:\n\
         \x20   print('udp local FECHADA', type(e).__name__)\n\
         consulta = bytes.fromhex('abcd01000001000000000000076578616d706c6503636f6d0000010001')\n\
         try:\n\
         \x20   s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)\n\
         \x20   s.settimeout(3)\n\
         \x20   s.sendto(consulta, ('1.1.1.1', 53))\n\
         \x20   s.recvfrom(512)\n\
         \x20   print('dns CONECTOU')\n\
         except Exception as e:\n\
         \x20   print('dns FECHADA', type(e).__name__)\n"
    );
    let r = py(&e, d.path(), &codigo, 60).await;
    eprintln!("{r:?}");
    assert_eq!(r.codigo_saida, 0, "{r:?}");
    assert!(!r.saida.contains("CONECTOU"), "{r:?}");
    // 3 TCP + DNS sempre fecham; o UDP local pode falhar no envio (Linux) ou ser
    // descartado em silêncio (Windows), e aí quem confere é o socket do teste abaixo.
    assert!(r.saida.matches("FECHADA").count() >= 4, "{r:?}");
    assert!(r.saida.contains("dns FECHADA"), "{r:?}");
    let mut buf = [0u8; 64];
    let chegou = udp.recv_from(&mut buf).ok().map(|(n, _)| buf[..n].to_vec());
    assert!(
        chegou.is_none(),
        "um datagrama UDP saiu da sandbox: {chegou:?}"
    );
    drop(ouvinte);
}

#[tokio::test(flavor = "multi_thread")]
async fn segredos_do_processo_nao_passam() {
    let Some(e) = nativo("segredos_do_processo_nao_passam").await else {
        return;
    };
    std::env::set_var("ZYLOS_SEGREDO_TESTE_NATIVO", "chave-que-nao-pode-vazar");
    let d = tempfile::tempdir().unwrap();
    let pid = std::process::id();
    let codigo = if cfg!(windows) {
        format!(
            "import os, ctypes\n\
             print('env', os.environ.get('ZYLOS_SEGREDO_TESTE_NATIVO'))\n\
             h = ctypes.windll.kernel32.OpenProcess(0x0410 | 0x0001, False, {pid})\n\
             print('abrir_pai', 'CONSEGUIU' if h else 'NEGADO')\n"
        )
    } else {
        format!(
            "import os\n\
             print('env', os.environ.get('ZYLOS_SEGREDO_TESTE_NATIVO'))\n\
             try:\n    b=open('/proc/{pid}/environ','rb').read()\n    print('abrir_pai CONSEGUIU', len(b))\n\
             except Exception as e:\n    print('abrir_pai NEGADO', type(e).__name__)\n\
             try:\n    os.kill({pid}, 0)\n    print('sinal_pai CONSEGUIU')\n\
             except Exception as e:\n    print('sinal_pai NEGADO', type(e).__name__)\n"
        )
    };
    let r = py(&e, d.path(), &codigo, 30).await;
    eprintln!("{r:?}");
    assert!(r.saida.contains("env None"), "{r:?}");
    assert!(r.saida.contains("abrir_pai NEGADO"), "{r:?}");
    if !cfg!(windows) {
        assert!(r.saida.contains("sinal_pai NEGADO"), "{r:?}");
    }
    assert!(!r.saida.contains("chave-que-nao-pode-vazar"));
}

#[tokio::test(flavor = "multi_thread")]
async fn nenhum_processo_sobrevive_ao_fim() {
    let Some(e) = nativo("nenhum_processo_sobrevive_ao_fim").await else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let codigo = "import subprocess, sys\n\
         subprocess.Popen([sys.executable, '-c', \"import time, pathlib; time.sleep(3); pathlib.Path('vivo.txt').write_text('x')\"])\n\
         print('pai saiu')\n";
    let r = py(&e, d.path(), codigo, 30).await;
    assert!(r.saida.contains("pai saiu"), "{r:?}");
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert!(
        !d.path().join("vivo.txt").exists(),
        "o filho sobreviveu ao fim da execução"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn fork_bomb_e_contida() {
    let Some(e) = nativo("fork_bomb_e_contida").await else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let codigo = "import subprocess, sys\n\
         ps = []\n\
         try:\n\
         \x20   for i in range(300):\n\
         \x20       ps.append(subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(30)']))\n\
         \x20   print('CRIOU', len(ps))\n\
         except Exception as e:\n\
         \x20   print('LIMITE', len(ps), type(e).__name__)\n";
    let inicio = std::time::Instant::now();
    let r = py(&e, d.path(), codigo, 60).await;
    eprintln!("{r:?} em {:?}", inicio.elapsed());
    // Root no Linux ignora o RLIMIT_NPROC; mesmo assim tudo morre no fim (teste acima).
    let root = eh_root();
    if !root {
        assert!(r.saida.contains("LIMITE"), "{r:?}");
    }
    assert!(inicio.elapsed() < Duration::from_secs(90));
}

#[tokio::test(flavor = "multi_thread")]
async fn sem_python_no_path_bash_e_node_explicam() {
    // Bash no Windows não existe neste executor: o erro diz o que fazer.
    let Some(e) = nativo("sem_python_no_path_bash_e_node_explicam").await else {
        return;
    };
    if !cfg!(windows) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let erro = e
        .executar(&PedidoExecucao {
            linguagem: Linguagem::Bash,
            codigo: "echo 1".into(),
            pasta_trabalho: d.path().to_path_buf(),
            tempo_limite: Duration::from_secs(5),
            memoria_bytes: 64 * 1024 * 1024,
        })
        .await
        .unwrap_err()
        .to_string();
    assert!(erro.contains("não roda Bash"), "{erro}");
}

fn rand_id() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(7)
        ^ u64::from(std::process::id())
}

#[cfg(unix)]
fn eh_root() -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").is_ok_and(|m| m.uid() == 0)
}

#[cfg(not(unix))]
fn eh_root() -> bool {
    false
}
