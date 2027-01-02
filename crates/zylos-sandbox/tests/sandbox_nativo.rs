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
#[cfg(target_os = "linux")]
use zylos_sandbox::executor_nativo::PedidoPrograma;

/// Um teste por vez. No Linux e no macOS o `RLIMIT_NPROC` é do usuário, não da execução: o
/// teto de cada sandbox é o que o usuário já tem mais `MAX_PROCESSOS`, medido na largada.
/// Com a fork bomb rodando ao lado, outro teste que abre subprocessos pode receber `EAGAIN`
/// (falhou assim no CI do #97). A vez fica com o teste até ele terminar.
static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn nativo(teste: &str) -> Option<(ExecutorNativo, tokio::sync::MutexGuard<'static, ()>)> {
    let vez = VEZ.lock().await;
    let e = ExecutorNativo::do_ambiente(&|k| std::env::var(k).ok());
    let d = e.verificar().await;
    if d.disponivel {
        eprintln!("nativo: {}", d.detalhe);
        return Some((e, vez));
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
        rede: None,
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
    let Some((e, _vez)) = nativo("arquivos_fora_da_pasta_ficam_fechados").await else {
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
    let Some((e, _vez)) = nativo("um_agente_nao_le_a_pasta_do_outro").await else {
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
    let Some((e, _vez)) = nativo("rede_fechada_inclusive_localhost").await else {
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
        "import socket, sys, time\n\
         sys.stdout.reconfigure(line_buffering=True)\n\
         inicio = time.time()\n\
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
         \x20   print('dns FECHADA', type(e).__name__)\n\
         print('levou', round(time.time() - inicio, 1), 's')\n"
    );
    // Folga larga: num PC ocupado o connect para 127.0.0.1 dentro do AppContainer já
    // passou de 60 s somando as tentativas (a saída linha a linha mostra onde parou).
    let r = py(&e, d.path(), &codigo, 180).await;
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
    let Some((e, _vez)) = nativo("segredos_do_processo_nao_passam").await else {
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

/// A pessoa para a conversa: a espera é largada no meio, e o programa não pode continuar usando
/// o computador até o limite de tempo.
#[tokio::test(flavor = "multi_thread")]
async fn desistir_mata_o_programa_e_limpa_os_temporarios() {
    let Some((e, _vez)) = nativo("desistir_mata_o_programa_e_limpa_os_temporarios").await else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let pasta = d.path().to_path_buf();
    let bate = pasta.join("bate.txt");
    let codigo = "n = 0\nwhile True:\n    n += 1\n    if n % 20000 == 0:\n        \
                  open('bate.txt', 'a').write('x')\n";
    let tarefa = tokio::spawn(async move { py(&e, &pasta, codigo, 120).await });
    let comeco = std::time::Instant::now();
    while !bate.exists() {
        assert!(!tarefa.is_finished(), "o programa nem começou");
        assert!(comeco.elapsed() < Duration::from_secs(90), "não começou");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tarefa.abort();
    let _ = tarefa.await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let antes = std::fs::metadata(&bate).unwrap().len();
    tokio::time::sleep(Duration::from_secs(1)).await;
    let depois = std::fs::metadata(&bate).unwrap().len();
    assert_eq!(antes, depois, "o programa continuou depois da desistência");
    let sobras: Vec<_> = std::fs::read_dir(d.path().join(".zylos"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert!(sobras.is_empty(), "ficou em .zylos: {sobras:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn nenhum_processo_sobrevive_ao_fim() {
    let Some((e, _vez)) = nativo("nenhum_processo_sobrevive_ao_fim").await else {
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
    let Some((e, _vez)) = nativo("fork_bomb_e_contida").await else {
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
    let Some((e, _vez)) = nativo("sem_python_no_path_bash_e_node_explicam").await else {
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
            rede: None,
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

/// O limite de memória vale para o grupo inteiro, não por processo: 4 filhos com 150 MB
/// cada (limite de 256 MB) não alocam todos. Também cobre memória compartilhada (`mmap`
/// anônimo compartilhado), que o `RLIMIT_DATA` do Linux não conta. Linux e macOS matam o
/// grupo; no Windows o Job Object recusa a memória (`MemoryError` nos filhos).
#[tokio::test(flavor = "multi_thread")]
async fn memoria_somada_dos_processos_e_cortada() {
    let Some((e, _vez)) = nativo("memoria_somada_dos_processos_e_cortada").await else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let codigo = "import subprocess, sys\n\
         filho = \"import mmap, time\\nm = mmap.mmap(-1, 150*1024*1024)\\nm.write(b'x' * (150*1024*1024))\\nprint('ALOCOU', flush=True)\\ntime.sleep(5)\"\n\
         ps = [subprocess.Popen([sys.executable, '-c', filho]) for _ in range(4)]\n\
         for p in ps:\n\
         \x20   p.wait()\n\
         print('FIM')\n";
    let inicio = std::time::Instant::now();
    let r = py(&e, d.path(), codigo, 60).await;
    eprintln!("{r:?} em {:?}", inicio.elapsed());
    let alocaram = r.saida.matches("ALOCOU").count();
    assert!(
        alocaram <= 1,
        "{alocaram} filhos alocaram 150 MB com limite de 256 MB: {r:?}"
    );
    assert!(r.morto || r.erros.contains("MemoryError"), "{r:?}");
    assert!(inicio.elapsed() < Duration::from_secs(30), "{r:?}");
}

/// Linux: o código não mexe nos limites nem na prioridade de outros processos do mesmo
/// usuário, não cria memória anônima por `memfd`, não vê os terminais do usuário.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn nao_mexe_em_outros_processos() {
    let Some((e, _vez)) = nativo("nao_mexe_em_outros_processos").await else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let host = std::process::id();
    let fora = tempfile::tempdir().unwrap();
    let alvo = fora.path().join("segredo");
    std::fs::write(&alvo, "x").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&alvo, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let codigo = format!(
        "import os, resource\n\
         def tenta(nome, f):\n\
         \x20   try:\n\
         \x20       f()\n\
         \x20       print(nome, 'ABERTO')\n\
         \x20   except Exception as e:\n\
         \x20       print(nome, 'FECHADO', type(e).__name__)\n\
         tenta('prlimit', lambda: resource.prlimit({host}, resource.RLIMIT_NOFILE, (0, 0)))\n\
         tenta('setpriority', lambda: os.setpriority(os.PRIO_USER, 0, 19))\n\
         tenta('memfd', lambda: os.memfd_create('x'))\n\
         tenta('pts', lambda: os.listdir('/dev/pts'))\n\
         tenta('tty', lambda: open('/dev/tty'))\n\
         resource.prlimit(0, resource.RLIMIT_CORE, (0, 0))\n\
         os.chmod({alvo}, 0o666)\n\
         print('proprio ok')\n",
        alvo = lit(&alvo)
    );
    let r = py(&e, d.path(), &codigo, 30).await;
    eprintln!("{r:?}");
    assert!(!r.saida.contains("ABERTO"), "{r:?}");
    assert_eq!(r.saida.matches("FECHADO").count(), 5, "{r:?}");
    assert!(r.saida.contains("proprio ok"), "{r:?}");
    // O processo de teste continua com os limites dele.
    {
        use std::os::unix::fs::PermissionsExt;
        let modo = std::fs::metadata(&alvo).unwrap().permissions().mode() & 0o777;
        assert_eq!(modo, 0o600, "chmod fora da pasta passou");
    }
    let lim = limite_de_arquivos();
    assert!(lim.0 > 0, "RLIMIT_NOFILE do host foi zerado: {lim:?}");
}

#[cfg(target_os = "linux")]
fn limite_de_arquivos() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/self/limits").unwrap();
    let linha = s.lines().find(|l| l.starts_with("Max open files")).unwrap();
    let v: Vec<&str> = linha.split_whitespace().collect();
    (
        v[3].parse().unwrap_or(u64::MAX),
        v[4].parse().unwrap_or(u64::MAX),
    )
}

/// O código troca `.zylos` por um link para fora da pasta; o zylos (sem sandbox) não pode
/// gravar nem apagar através dele, nem nesta execução nem na próxima.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn link_em_zylos_nao_leva_o_host_para_fora() {
    let Some((e, _vez)) = nativo("link_em_zylos_nao_leva_o_host_para_fora").await else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let fora = tempfile::tempdir().unwrap();
    std::fs::write(fora.path().join("importante.txt"), "fica").unwrap();
    let codigo = format!(
        "import os\nos.rename('.zylos', '.velha')\nos.symlink({}, '.zylos')\nprint('trocou')\n",
        lit(fora.path())
    );
    let r = py(&e, d.path(), &codigo, 30).await;
    assert!(r.saida.contains("trocou"), "{r:?}");
    let r = py(&e, d.path(), "print('segunda')", 30).await;
    assert!(r.saida.contains("segunda"), "{r:?}");
    let em_fora: Vec<_> = std::fs::read_dir(fora.path())
        .unwrap()
        .flatten()
        .map(|x| x.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        em_fora,
        vec!["importante.txt".to_string()],
        "o host gravou fora"
    );
    let z = std::fs::symlink_metadata(d.path().join(".zylos")).unwrap();
    assert!(z.is_dir() && !z.file_type().is_symlink());
}

/// Um filho que tenta sair do grupo (`setsid`) e segurar a saída aberta também morre no
/// fim, e o zylos não fica preso esperando a saída dele.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn filho_que_sai_do_grupo_tambem_morre() {
    let Some((e, _vez)) = nativo("filho_que_sai_do_grupo_tambem_morre").await else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let codigo = "import os, time, pathlib\n\
         if os.fork() == 0:\n\
         \x20   try:\n\
         \x20       os.setsid()\n\
         \x20   except Exception as e:\n\
         \x20       print('setsid', type(e).__name__, flush=True)\n\
         \x20   time.sleep(4)\n\
         \x20   pathlib.Path('vivo.txt').write_text('x')\n\
         \x20   os._exit(0)\n\
         time.sleep(0.5)\n\
         print('pai saiu')\n";
    let inicio = std::time::Instant::now();
    let r = py(&e, d.path(), codigo, 30).await;
    eprintln!("{r:?} em {:?}", inicio.elapsed());
    assert!(r.saida.contains("pai saiu"), "{r:?}");
    assert!(
        inicio.elapsed() < Duration::from_secs(4),
        "o zylos esperou o filho"
    );
    tokio::time::sleep(Duration::from_secs(6)).await;
    assert!(
        !d.path().join("vivo.txt").exists(),
        "o filho fora do grupo sobreviveu"
    );
}

/// F56.12: com `rede`, o código só conecta no proxy (Linux com Landlock ABI 4; macOS com
/// Seatbelt; Windows pela ponte de cano nomeado, que troca a porta do `HTTPS_PROXY`).
#[tokio::test]
async fn rede_so_pela_porta_do_proxy() {
    let Some((e, _vez)) = nativo("rede_so_pela_porta_do_proxy").await else {
        return;
    };
    let proxy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let outro = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let (pp, po) = (
        proxy.local_addr().unwrap().port(),
        outro.local_addr().unwrap().port(),
    );
    // O "proxy" responde `pong` a cada `ping`: prova que o caminho vai até o fim.
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        for c in proxy.incoming().flatten() {
            let mut c = c;
            let mut b = [0u8; 4];
            if c.read_exact(&mut b).is_ok() && &b == b"ping" {
                let _ = c.write_all(b"pong");
            }
        }
    });
    let pasta = tempfile::tempdir().unwrap();
    let codigo = format!(
        "import os, socket\n\
         def tenta(porta):\n    s = socket.socket()\n    s.settimeout(5)\n    try:\n        s.connect(('127.0.0.1', porta)); s.sendall(b'ping'); return s.recv(4).decode() or 'vazio'\n    except OSError as e:\n        return 'nao:' + str(e.errno)\n\
         def udp():\n    try:\n        socket.socket(socket.AF_INET, socket.SOCK_DGRAM); return 'ok'\n    except OSError as e:\n        return 'nao'\n\
         def servidor():\n    try:\n        s = socket.socket(); s.listen(1); return 'ok'\n    except OSError:\n        return 'nao'\n\
         px = os.environ.get('HTTPS_PROXY', '')\n\
         print(tenta(int(px.rsplit(':', 1)[1])), tenta({po}), udp(), px, servidor())\n"
    );
    let r = e
        .executar(&PedidoExecucao {
            linguagem: Linguagem::Python,
            codigo,
            pasta_trabalho: pasta.path().to_path_buf(),
            tempo_limite: Duration::from_secs(20),
            memoria_bytes: 256 * 1024 * 1024,
            rede: Some(zylos_sandbox::executor::RedeProxy {
                porta: pp,
                direta: false,
                ambiente: vec![("HTTPS_PROXY".into(), format!("http://127.0.0.1:{pp}"))],
            }),
        })
        .await;
    #[cfg(target_os = "linux")]
    if zylos_sandbox::executor_nativo::abi_landlock() < 4 {
        assert!(r.is_err(), "sem ABI 4 precisa recusar: {r:?}");
        eprintln!("pulando o resto: Landlock ABI < 4");
        return;
    }
    let r = r.expect("executar");
    let linha = r.saida.trim();
    let partes: Vec<&str> = linha.split(' ').collect();
    assert_eq!(partes.len(), 5, "{r:?}");
    assert_eq!(partes[0], "pong", "proxy: {r:?}");
    assert!(partes[1].starts_with("nao"), "outra porta conectou: {r:?}");
    assert!(partes[3].starts_with("http://127.0.0.1:"), "{r:?}");
    // No Linux o seccomp nem cria socket UDP nem deixa `listen`; no macOS o Seatbelt barra
    // o envio e o bind; no Windows a própria ponte escuta lá dentro (o AppContainer só
    // alcança o loopback de dentro), então só a conexão conta.
    #[cfg(target_os = "linux")]
    {
        assert_eq!(partes[3], format!("http://127.0.0.1:{pp}"));
        assert_eq!(partes[2], "nao", "UDP abriu: {r:?}");
        assert_eq!(partes[4], "nao", "listen sem bind abriu uma porta: {r:?}");
    }
    // Sem `rede`, nem a porta do proxy.
    let r = py(&e, pasta.path(), &format!("import socket\ntry:\n    s = socket.socket(); s.settimeout(5); s.connect(('127.0.0.1', {pp})); s.sendall(b'ping'); print(s.recv(4).decode() or 'nao')\nexcept OSError:\n    print('nao')\n"), 20).await;
    assert_eq!(r.saida.trim(), "nao", "{r:?}");
}

/// 93.3: um programa instalado roda com as mesmas travas do código do bot.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn programa_instalado_fica_preso_na_pasta() {
    let Some((e, _g)) = nativo("programa").await else {
        return;
    };
    let pasta = tempfile::tempdir().unwrap();
    let fora = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(fora.path(), "segredo").unwrap();
    let roteiro = format!(
        "echo dentro > novo.txt; cat {0}; echo x > {0}; exec 3<>/dev/tcp/127.0.0.1/9",
        fora.path().display()
    );
    let r = e
        .rodar_programa(&PedidoPrograma {
            programa: "/bin/bash".into(),
            argumentos: vec!["-c".into(), roteiro.into()],
            pasta_trabalho: pasta.path().into(),
            tempo_limite: Duration::from_secs(20),
            memoria_bytes: 512 * 1024 * 1024,
        })
        .await
        .unwrap();
    assert_ne!(r.codigo_saida, 0);
    assert!(!r.saida.contains("segredo"), "{}", r.saida);
    assert_eq!(std::fs::read_to_string(fora.path()).unwrap(), "segredo");
    let novo = std::fs::read_to_string(pasta.path().join("novo.txt")).unwrap();
    assert_eq!(novo, "dentro\n");
    let sobras = std::fs::read_dir(pasta.path().join(".zylos"))
        .unwrap()
        .count();
    assert_eq!(sobras, 0);
}
