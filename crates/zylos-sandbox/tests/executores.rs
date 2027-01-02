//! Os mesmos casos contra cada executor disponível nesta máquina (F17 do PLANO-100).
//!
//! O WASM roda sempre (baixa os runtimes para `target/tmp/zylos-runtimes` na primeira vez,
//! com hash conferido). Docker e Podman entram quando respondem. No job do Windows sem
//! Docker, é este arquivo que prova que o agente executa Python e JavaScript. O WSL entra
//! quando a distro `zylos-sandbox` existe (`zylos-cli sandbox preparar-wsl`). O `nativo`
//! (F17.10 a 17.12) entra quando o teste de fumaça dele passa; com `ZYLOS_EXIGIR_NATIVO=1`
//! a falta dele vira falha.

use std::sync::Arc;
use std::time::Duration;

use zylos_sandbox::executor::{Executor, Linguagem, PedidoExecucao, ResultadoExecucao};
use zylos_sandbox::executor_conteiner::{ExecutorDocker, ExecutorPodman};
use zylos_sandbox::executor_nativo::ExecutorNativo;
use zylos_sandbox::executor_wasm::{ExecutorWasm, OpcoesWasm};
use zylos_sandbox::executor_wsl::ExecutorWsl;

fn pasta_runtimes() -> std::path::PathBuf {
    std::env::var_os("ZYLOS_RUNTIMES_DIR")
        .map(Into::into)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("zylos-runtimes"))
}

/// O WASM com os runtimes já baixados e compilados: o preparo conta no tempo limite (N1) e
/// leva minutos na primeira vez.
async fn wasm() -> Arc<dyn Executor> {
    let e = ExecutorWasm::novo(OpcoesWasm::em(pasta_runtimes()));
    e.preparar().await.expect("runtimes wasm");
    Arc::new(e)
}

/// `ZYLOS_TESTE_EXECUTORES=nativo,wasm` limita os executores testados (o job do sandbox
/// nativo no Linux não deve baixar imagens do Docker Hub).
fn pedido(nome: &str) -> bool {
    std::env::var("ZYLOS_TESTE_EXECUTORES")
        .map(|l| l.split(',').any(|x| x.trim() == nome))
        .unwrap_or(true)
}

async fn disponiveis() -> Vec<Arc<dyn Executor>> {
    let mut v: Vec<Arc<dyn Executor>> = Vec::new();
    if pedido("wasm") {
        v.push(wasm().await);
    }
    for e in [
        Arc::new(ExecutorDocker::default()) as Arc<dyn Executor>,
        Arc::new(ExecutorPodman::default()),
        Arc::new(ExecutorWsl::novo(std::env::temp_dir())),
        Arc::new(ExecutorNativo::do_ambiente(&|k| std::env::var(k).ok())),
    ] {
        if !pedido(e.nome()) {
            continue;
        }
        if e.disponivel().await {
            v.push(e);
        } else if e.nome() == "nativo" && std::env::var("ZYLOS_EXIGIR_NATIVO").as_deref() == Ok("1")
        {
            panic!(
                "ZYLOS_EXIGIR_NATIVO=1, mas o nativo não está disponível: {:?}",
                e.verificar().await
            );
        } else {
            eprintln!("{}: indisponível, pulado", e.nome());
        }
    }
    v
}

async fn rodar(
    e: &Arc<dyn Executor>,
    d: &tempfile::TempDir,
    l: Linguagem,
    codigo: &str,
    tempo_s: u64,
) -> ResultadoExecucao {
    let p = PedidoExecucao {
        linguagem: l,
        codigo: codigo.into(),
        pasta_trabalho: d.path().to_path_buf(),
        tempo_limite: Duration::from_secs(tempo_s),
        memoria_bytes: 256 * 1024 * 1024,
        rede: None,
    };
    let r = e
        .executar(&p)
        .await
        .unwrap_or_else(|x| panic!("{}: {x}", e.nome()));
    assert_eq!(r.executor, e.nome());
    r
}

fn suporta(e: &Arc<dyn Executor>, l: Linguagem) -> bool {
    e.capacidades().linguagens.contains(&l)
}

#[tokio::test(flavor = "multi_thread")]
async fn casos_comuns_em_todos_os_executores() {
    for e in disponiveis().await {
        let n = e.nome();
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("numeros.txt"), "4\n8\n15\n16\n23\n42\n").unwrap();

        // 1. Python soma
        let r = rodar(&e, &d, Linguagem::Python, "print(17*23)", 120).await;
        assert_eq!((r.codigo_saida, r.saida.trim()), (0, "391"), "{n}: {r:?}");

        // 2. Python lê arquivo do espaço (caminho relativo) e calcula a média
        let r = rodar(
            &e,
            &d,
            Linguagem::Python,
            "import statistics\nv=[int(x) for x in open('numeros.txt')]\nprint(statistics.mean(v))",
            60,
        )
        .await;
        assert_eq!(r.saida.trim(), "18", "{n}: {r:?}");

        // 3. Python grava em /work e o arquivo aparece no host (no nativo não há montagem:
        // a pasta de trabalho é a pasta atual e está em ZYLOS_WORK)
        let grava = if n == "nativo" {
            "import os\nopen(os.path.join(os.environ['ZYLOS_WORK'],'saida.txt'),'w').write('oi')"
        } else {
            "open('/work/saida.txt','w').write('oi')"
        };
        let r = rodar(&e, &d, Linguagem::Python, grava, 60).await;
        assert_eq!(r.codigo_saida, 0, "{n}: {r:?}");
        assert_eq!(
            std::fs::read_to_string(d.path().join("saida.txt")).unwrap(),
            "oi",
            "{n}"
        );

        // 4. Sem rede
        let r = rodar(
            &e,
            &d,
            Linguagem::Python,
            "import urllib.request\nurllib.request.urlopen('http://1.1.1.1', timeout=3)",
            30,
        )
        .await;
        assert_ne!(r.codigo_saida, 0, "{n}: rede deveria falhar: {r:?}");

        // 5. Loop infinito é cortado
        let r = rodar(&e, &d, Linguagem::Python, "while True: pass", 2).await;
        assert!(r.morto, "{n}: {r:?}");

        // 6. Memória excessiva é cortada (ou vira MemoryError)
        let r = rodar(
            &e,
            &d,
            Linguagem::Python,
            "x = bytearray(1024*1024*1024)\nprint('alocou')",
            30,
        )
        .await;
        assert_ne!(r.codigo_saida, 0, "{n}: {r:?}");
        assert!(!r.saida.contains("alocou"), "{n}: {r:?}");

        // 7. Gravar fora de /work é recusado
        let r = rodar(
            &e,
            &d,
            Linguagem::Python,
            "open('/etc/zylos-teste','w').write('x')",
            30,
        )
        .await;
        assert_ne!(r.codigo_saida, 0, "{n}: {r:?}");

        // 8. Código de saída e stderr
        let r = rodar(
            &e,
            &d,
            Linguagem::Python,
            "import sys\nprint('ops', file=sys.stderr)\nsys.exit(3)",
            30,
        )
        .await;
        assert_eq!(r.codigo_saida, 3, "{n}: {r:?}");
        assert!(r.erros.contains("ops"), "{n}: {r:?}");

        // 9. Exceção mostra o traceback
        let r = rodar(&e, &d, Linguagem::Python, "1/0", 30).await;
        assert!(r.erros.contains("ZeroDivisionError"), "{n}: {r:?}");

        // 10. JavaScript console.log
        if suporta(&e, Linguagem::Javascript) {
            let r = rodar(
                &e,
                &d,
                Linguagem::Javascript,
                "console.log([1,2,3].map(x=>x*2).join(','))",
                120,
            )
            .await;
            assert_eq!((r.codigo_saida, r.saida.trim()), (0, "2,4,6"), "{n}: {r:?}");
            // 11. Loop infinito em JS é cortado
            let r = rodar(&e, &d, Linguagem::Javascript, "for(;;){}", 2).await;
            assert!(r.morto, "{n}: {r:?}");
        }

        // 12. Bash echo (onde existe)
        if suporta(&e, Linguagem::Bash) {
            let r = rodar(&e, &d, Linguagem::Bash, "echo ola $((2+3))", 60).await;
            assert_eq!(r.saida.trim(), "ola 5", "{n}: {r:?}");
        }

        // 13. Procurar na pasta do projeto acha só os arquivos dele (defeito 264)
        if ["docker", "podman"].contains(&n) {
            let r = rodar(&e, &d, Linguagem::Bash, "grep -rl '4' .", 60).await;
            assert_eq!(
                (r.codigo_saida, r.saida.trim()),
                (0, "./numeros.txt"),
                "{n}: {r:?}"
            );
        }

        // Nada de lixo do zylos fica no espaço.
        let sobras: Vec<_> = std::fs::read_dir(d.path().join(".zylos"))
            .map(|r| r.filter_map(Result::ok).map(|e| e.file_name()).collect())
            .unwrap_or_default();
        assert!(sobras.is_empty(), "{n}: sobrou {sobras:?}");
        eprintln!("{n}: 13 casos ok");
    }
}

/// A pessoa para a conversa no meio de um laço sem fim: o código para de mexer na pasta logo, e
/// não só no limite de tempo.
#[tokio::test(flavor = "multi_thread")]
async fn desistir_para_o_codigo_em_todos_os_executores() {
    for e in disponiveis().await {
        if !suporta(&e, Linguagem::Python) {
            continue;
        }
        let nome = e.nome();
        let d = tempfile::tempdir().unwrap();
        let bate = d.path().join("bate.txt");
        let p = PedidoExecucao {
            linguagem: Linguagem::Python,
            codigo: "n = 0\nwhile True:\n    n += 1\n    if n % 20000 == 0:\n        \
                     open('bate.txt', 'a').write('x')\n"
                .into(),
            pasta_trabalho: d.path().to_path_buf(),
            tempo_limite: Duration::from_secs(120),
            memoria_bytes: 256 * 1024 * 1024,
            rede: None,
        };
        let tarefa = tokio::spawn(async move { e.executar(&p).await });
        let comeco = std::time::Instant::now();
        while !bate.exists() {
            assert!(!tarefa.is_finished(), "{nome}: o código nem começou");
            assert!(comeco.elapsed() < Duration::from_secs(110), "{nome}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        tarefa.abort();
        let _ = tarefa.await;
        // Tirar um contêiner leva alguns segundos.
        let tamanho = || std::fs::metadata(&bate).unwrap().len();
        let mut parou = false;
        for _ in 0..20 {
            let antes = tamanho();
            tokio::time::sleep(Duration::from_secs(1)).await;
            if tamanho() == antes {
                parou = true;
                break;
            }
        }
        assert!(parou, "{nome}: o código continuou depois da desistência");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn wasm_explica_o_que_nao_roda() {
    let e = wasm().await;
    let d = tempfile::tempdir().unwrap();
    let p = |l, c: &str| PedidoExecucao {
        linguagem: l,
        codigo: c.into(),
        pasta_trabalho: d.path().to_path_buf(),
        tempo_limite: Duration::from_secs(30),
        memoria_bytes: 256 * 1024 * 1024,
        rede: None,
    };
    let erro = e
        .executar(&p(Linguagem::Python, "import numpy as np"))
        .await
        .unwrap_err()
        .to_string();
    assert!(
        erro.contains("numpy não está disponível neste executor"),
        "{erro}"
    );
    assert!(erro.contains("preparar-wsl"), "{erro}");
    let erro = e
        .executar(&p(Linguagem::Bash, "echo 1"))
        .await
        .unwrap_err()
        .to_string();
    assert!(erro.contains("não roda bash"), "{erro}");
    // Módulo de fora da biblioteca padrão que não está na lista: a dica vem depois.
    let r = e
        .executar(&p(Linguagem::Python, "import requests"))
        .await
        .unwrap();
    assert!(
        r.erros.contains("não está disponível no executor WASM"),
        "{r:?}"
    );
}
