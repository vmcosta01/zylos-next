//! Ciclo de vida do gateway embutido contra um processo de verdade (o gateway falso).
//! `cargo test -p zylos-desktop-app --features teste`

#![allow(
    unsafe_code,
    reason = "kill com sinal 0 do libc para ver se o processo vive; o bloco tem SAFETY"
)]

use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use zylos_desktop_app::config::{Caminhos, ConfigDesktop};
use zylos_desktop_app::estado::{cliente_http, AppState};
use zylos_desktop_app::gateway::{escolher_porta, Aviso, Fase, GatewayControle, Opcoes, Origem};

fn falso() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_gateway-falso"))
}

fn rapidas() -> Opcoes {
    Opcoes {
        prazo_partida: Duration::from_secs(5),
        esperas: [200, 400, 800].map(Duration::from_millis).to_vec(),
        maximo_falhas_partida: 3,
        prazo_encerrar: Duration::from_secs(3),
        zera_quedas_apos: Duration::from_secs(60),
        intervalo_externo: Duration::from_millis(200),
        intervalo_sinal: Duration::from_millis(200),
        versao_gateway: "1.0.0".into(),
    }
}

struct Cena {
    _dir: tempfile::TempDir,
    caminhos: Caminhos,
    porta: u16,
}

fn cena() -> Cena {
    let dir = tempfile::tempdir().unwrap();
    let caminhos = Caminhos::em(dir.path().to_path_buf());
    caminhos.criar().unwrap();
    // Porta livre qualquer (testes em paralelo não podem disputar a 3917).
    let porta = escolher_porta(Some(
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port(),
    ));
    Cena {
        _dir: dir,
        caminhos,
        porta,
    }
}

fn embutido(c: &Cena, binario: PathBuf) -> Origem {
    Origem::Embutido {
        binario,
        porta: c.porta,
        dados: c.caminhos.dados.clone(),
        logs: c.caminhos.logs.clone(),
    }
}

/// Espera a fase (ou estoura o prazo).
async fn ate(g: &GatewayControle, fase: Fase, prazo: Duration) {
    let fim = Instant::now() + prazo;
    while g.situacao().fase != fase {
        assert!(
            Instant::now() < fim,
            "esperava {fase:?}, ficou em {:?}: {:?}\nlog: {:?}",
            g.situacao().fase,
            g.situacao().mensagem,
            g.log_final(20)
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[cfg(unix)]
fn vivo(pid: u32) -> bool {
    // SAFETY: sinal 0 só pergunta se o processo existe; não mexe em memória.
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

/// Os testes mudam variáveis do processo (lidas pelo filho na criação): um por vez.
static EM_SERIE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn limpar_env() {
    for v in [
        "FALSO_ARQUIVO_PIDS",
        "FALSO_MORRER_APOS_MS",
        "FALSO_NUNCA_OUVE",
        "FALSO_ATRASO_RESPOSTA_MS",
        "FALSO_ROTA_ENCERRAR",
        "FALSO_IGNORA_SINAL",
        "FALSO_CALA_COM_ARQUIVO",
    ] {
        std::env::remove_var(v);
    }
}

#[tokio::test]
async fn sobe_fica_pronto_escreve_log_e_encerra_sem_deixar_processo() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let g = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    let s = g.situacao();
    assert_eq!(s.url, format!("http://127.0.0.1:{}", c.porta));
    let pid = s.pid.expect("pid");
    assert!(g.saudavel().await);

    // stdout do gateway vai para a memória e para logs/gateway-AAAA-MM-DD.log (19.E4).
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(g.log_final(50).iter().any(|l| l.contains("falso: ouvindo")));
    let linhas = zylos_desktop_app::logs::ultimas_linhas(&c.caminhos.logs, "gateway", 100);
    assert!(linhas.iter().any(|l| l.contains("falso: ouvindo")));
    // E ficou na pasta de dados (diretório de trabalho do gateway).
    assert!(c.caminhos.dados.join("data").is_dir());

    let t = Instant::now();
    g.encerrar().await;
    assert_eq!(g.situacao().fase, Fase::Encerrado);
    // Sem a rota F18.7, o Ctrl+C (SIGINT) encerra antes do prazo. No Windows não há Ctrl+C
    // para processo sem console: vence o prazo e o processo é morto.
    #[cfg(unix)]
    {
        assert!(t.elapsed() < Duration::from_secs(3), "{:?}", t.elapsed());
        assert!(!vivo(pid), "o gateway ficou rodando depois de sair");
    }
    #[cfg(windows)]
    {
        let _ = (t, pid);
        assert!(
            !g.saudavel().await,
            "o gateway ficou respondendo depois de sair"
        );
    }
}

#[tokio::test]
async fn usa_a_rota_de_encerrar_quando_existe() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    std::env::set_var("FALSO_ROTA_ENCERRAR", "1");
    std::env::set_var("FALSO_IGNORA_SINAL", "1");
    let c = cena();
    let g = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    let t = Instant::now();
    g.encerrar().await;
    // Ignora SIGINT, então só saiu rápido porque a rota foi usada.
    assert!(t.elapsed() < Duration::from_secs(2), "{:?}", t.elapsed());
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(g
        .log_final(50)
        .iter()
        .any(|l| l.contains("encerrando pela rota")));
    limpar_env();
}

#[cfg(unix)]
#[tokio::test]
async fn mata_depois_do_prazo_quando_nao_sai() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    std::env::set_var("FALSO_IGNORA_SINAL", "1");
    let c = cena();
    let g = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    let pid = g.situacao().pid.unwrap();
    let t = Instant::now();
    g.encerrar().await;
    assert!(t.elapsed() >= Duration::from_secs(3));
    assert!(!vivo(pid));
    assert!(g.log_final(20).iter().any(|l| l.contains("matando")));
    limpar_env();
}

#[tokio::test]
async fn reinicia_sozinho_quando_cai_e_avisa_depois_de_tres_quedas() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let pids = c.caminhos.dados.join("pids.txt");
    std::env::set_var("FALSO_ARQUIVO_PIDS", &pids);
    std::env::set_var("FALSO_MORRER_APOS_MS", "600");
    let g = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    let mut avisos = g.assinar_avisos();
    let n = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            if let Ok(Aviso::QuedasRepetidas(n)) = avisos.recv().await {
                return n;
            }
        }
    })
    .await
    .expect("devia avisar depois de 3 quedas");
    assert_eq!(n, 3);
    let subidas = std::fs::read_to_string(&pids).unwrap().lines().count();
    assert!(subidas >= 3, "subiu {subidas} vezes");
    assert!(g.situacao().quedas_seguidas >= 3);
    // Volta a ficar pronto depois da espera.
    std::env::remove_var("FALSO_MORRER_APOS_MS");
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    g.encerrar().await;
    limpar_env();
}

#[tokio::test]
async fn desiste_depois_de_tres_partidas_ruins_e_mostra_a_causa_e_tenta_de_novo() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    std::env::set_var("FALSO_NUNCA_OUVE", "1");
    let c = cena();
    let pids = c.caminhos.dados.join("pids.txt");
    std::env::set_var("FALSO_ARQUIVO_PIDS", &pids);
    let g = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    ate(&g, Fase::Falhou, Duration::from_secs(15)).await;
    let s = g.situacao();
    assert!(
        s.mensagem
            .as_deref()
            .unwrap_or("")
            .contains("fechou logo ao iniciar"),
        "{s:?}"
    );
    assert!(g
        .log_final(40)
        .iter()
        .any(|l| l.contains("banco corrompido")));
    assert_eq!(std::fs::read_to_string(&pids).unwrap().lines().count(), 3);

    // "Tentar de novo" depois de corrigir a causa.
    std::env::remove_var("FALSO_NUNCA_OUVE");
    g.reiniciar();
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    g.encerrar().await;
    limpar_env();
}

#[tokio::test]
async fn versao_nova_que_nao_sobe_devolve_os_bancos_de_antes() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let bancos = c.caminhos.dados.join("data");
    std::fs::create_dir_all(&bancos).unwrap();
    std::fs::write(bancos.join("memory.db"), "dados da 1.0.0").unwrap();
    std::fs::write(c.caminhos.dados.join("versao-do-gateway"), "1.0.0").unwrap();

    // A 1.1.0 "migra" o banco e não sobe.
    std::fs::write(bancos.join("memory.db"), "dados da 1.0.0").unwrap();
    std::env::set_var("FALSO_NUNCA_OUVE", "1");
    let mut op = rapidas();
    op.versao_gateway = "1.1.0".into();
    let g = GatewayControle::iniciar(embutido(&c, falso()), op, cliente_http());
    // Simula a migração assim que a cópia termina. A pasta `backups` aparece antes de os
    // bancos serem copiados (no Windows, mais lento, a "migração" chegava a entrar na cópia);
    // o arquivo de versão dentro dela é a última coisa escrita.
    let copias = c.caminhos.dados.join("backups");
    let copia_pronta = || {
        std::fs::read_dir(&copias).is_ok_and(|it| {
            it.filter_map(Result::ok)
                .any(|e| e.path().join("versao-do-gateway").is_file())
        })
    };
    let inicio = Instant::now();
    while !copia_pronta() && inicio.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(copia_pronta(), "a cópia dos bancos não terminou em 5 s");
    std::fs::write(bancos.join("memory.db"), "migrado pela 1.1.0").unwrap();
    ate(&g, Fase::Falhou, Duration::from_secs(15)).await;
    let msg = g.situacao().mensagem.unwrap_or_default();
    assert!(
        msg.contains("cópia de antes da atualização (versão 1.0.0)"),
        "{msg}"
    );
    assert_eq!(
        std::fs::read_to_string(bancos.join("memory.db")).unwrap(),
        "dados da 1.0.0"
    );

    // Corrigida a causa, a 1.1.0 sobe e fica anotada.
    std::env::remove_var("FALSO_NUNCA_OUVE");
    g.reiniciar();
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    assert_eq!(
        std::fs::read_to_string(c.caminhos.dados.join("versao-do-gateway")).unwrap(),
        "1.1.0"
    );
    g.encerrar().await;
    limpar_env();
}

#[tokio::test]
async fn binario_ausente_falha_na_hora_com_mensagem_clara() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let g = GatewayControle::iniciar(
        embutido(&c, c.caminhos.dados.join("nao-existe")),
        rapidas(),
        cliente_http(),
    );
    ate(&g, Fase::Falhou, Duration::from_secs(3)).await;
    assert!(g
        .situacao()
        .mensagem
        .unwrap()
        .contains("não foi encontrado"));
    g.encerrar().await;
}

#[tokio::test]
async fn gateway_externo_so_e_vigiado_nunca_encerrado() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let dono = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    ate(&dono, Fase::Pronto, Duration::from_secs(10)).await;

    let externo = GatewayControle::iniciar(
        Origem::Externo {
            url: format!("http://127.0.0.1:{}/", c.porta),
        },
        rapidas(),
        cliente_http(),
    );
    ate(&externo, Fase::Pronto, Duration::from_secs(5)).await;
    assert!(!externo.situacao().embutido);
    externo.encerrar().await;
    // Quem é dono continua de pé.
    assert!(dono.saudavel().await);
    dono.encerrar().await;

    let longe = GatewayControle::iniciar(
        Origem::Externo {
            url: format!("http://127.0.0.1:{}", c.porta),
        },
        rapidas(),
        cliente_http(),
    );
    ate(&longe, Fase::Falhou, Duration::from_secs(5)).await;
    assert!(longe.situacao().mensagem.unwrap().contains("não responde"));
    longe.encerrar().await;
}

/// Próximo aviso dentro do prazo.
async fn proximo(rx: &mut tokio::sync::broadcast::Receiver<Aviso>) -> Aviso {
    tokio::time::timeout(Duration::from_secs(10), rx.recv())
        .await
        .expect("devia avisar")
        .unwrap()
}

/// C17: o processo vive, mas não responde: um aviso só, sem matar nem reiniciar.
#[tokio::test]
async fn embutido_que_cala_avisa_uma_vez_e_avisa_quando_volta() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let calado = c.caminhos.dados.join("calado");
    std::env::set_var("FALSO_CALA_COM_ARQUIVO", &calado);
    let g = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    let pid = g.situacao().pid;
    let mut avisos = g.assinar_avisos();

    std::fs::write(&calado, "").unwrap();
    assert!(matches!(proximo(&mut avisos).await, Aviso::SemSinal(_)));
    assert!(g.situacao().mensagem.is_some());
    // Mais umas cinco checagens caladas: nada de aviso repetido.
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(avisos.try_recv().is_err());

    std::fs::remove_file(&calado).unwrap();
    assert_eq!(proximo(&mut avisos).await, Aviso::SinalVoltou);
    assert_eq!(g.situacao().mensagem, None);
    assert_eq!(g.situacao().pid, pid);
    g.encerrar().await;
    limpar_env();
}

/// C17: o serviço que o app só acompanha também avisa uma vez, e volta sozinho.
#[tokio::test]
async fn externo_que_cala_avisa_uma_vez_e_volta_a_ficar_pronto() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let calado = c.caminhos.dados.join("calado");
    std::env::set_var("FALSO_CALA_COM_ARQUIVO", &calado);
    let mut op = rapidas();
    op.intervalo_sinal = Duration::from_secs(60);
    let dono = GatewayControle::iniciar(embutido(&c, falso()), op, cliente_http());
    ate(&dono, Fase::Pronto, Duration::from_secs(10)).await;
    let externo = GatewayControle::iniciar(
        Origem::Externo {
            url: format!("http://127.0.0.1:{}", c.porta),
        },
        rapidas(),
        cliente_http(),
    );
    ate(&externo, Fase::Pronto, Duration::from_secs(5)).await;
    let mut avisos = externo.assinar_avisos();

    std::fs::write(&calado, "").unwrap();
    assert!(matches!(proximo(&mut avisos).await, Aviso::SemSinal(_)));
    assert_eq!(externo.situacao().fase, Fase::Falhou);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(avisos.try_recv().is_err());

    std::fs::remove_file(&calado).unwrap();
    assert_eq!(proximo(&mut avisos).await, Aviso::Pronto);
    externo.encerrar().await;
    dono.encerrar().await;
    limpar_env();
}

/// F19.A2: 20 `status` ao mesmo tempo com o gateway levando 2 s para responder terminam
/// em ~2 s, não em 40 s (nenhum lock preso durante a chamada de rede).
#[tokio::test]
async fn vinte_status_em_paralelo_nao_fazem_fila() {
    let _g = EM_SERIE.lock().await;
    limpar_env();
    let c = cena();
    let g = GatewayControle::iniciar(embutido(&c, falso()), rapidas(), cliente_http());
    ate(&g, Fase::Pronto, Duration::from_secs(10)).await;
    g.encerrar().await;

    std::env::set_var("FALSO_ATRASO_RESPOSTA_MS", "2000");
    let mut op = rapidas();
    op.prazo_partida = Duration::from_secs(15);
    let lento = GatewayControle::iniciar(embutido(&c, falso()), op, cliente_http());
    ate(&lento, Fase::Pronto, Duration::from_secs(20)).await;

    let estado = Arc::new(AppState {
        gateway: lento.clone(),
        ouvinte: zylos_desktop_app::eventos::Ouvinte::novo(),
        http: cliente_http(),
        config: Arc::new(RwLock::new(ConfigDesktop::default())),
        caminhos: c.caminhos.clone(),
        token: None,
    });
    let t = Instant::now();
    let tarefas: Vec<_> = (0..20)
        .map(|_| {
            let e = estado.clone();
            tokio::spawn(async move { e.status().await })
        })
        .collect();
    for t in tarefas {
        let s = t.await.unwrap();
        assert!(s.saudavel);
        assert_eq!(s.versao_gateway.as_deref(), Some("9.9.9"));
    }
    let gasto = t.elapsed();
    assert!(
        gasto < Duration::from_secs(5),
        "20 status levaram {gasto:?}"
    );
    lento.encerrar().await;
    limpar_env();
}
