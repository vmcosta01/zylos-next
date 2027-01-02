//! `servico.iniciar` (F80.5): sobe um servidor (uma API, um banco) que continua de pé entre
//! os passos da execução.
//!
//! Roda no mesmo sandbox nativo de `codigo.executar`, sem internet: a única rede é escutar em
//! 127.0.0.1, na porta pedida. Sempre pede aprovação. Aparece em `processo.listar` como
//! qualquer processo em segundo plano e morre no fim da execução, salvo `manter`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_sandbox::executor::{ErroExecucao, Linguagem, PedidoExecucao, ResultadoExecucao};
use zylos_sandbox::servico::Servico;

use crate::codigo::{recusar_catastrofico, OpcoesCodigo};
use crate::fundo::{self, Processo};
use crate::pacotes_comando::recusar_pacote_falso;
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const TEMPO_PADRAO_S: u64 = 1800;
const TEMPO_MAXIMO_S: u64 = 14_400;
const ESPERA_PADRAO_S: u64 = 20;
const ESPERA_MAXIMA_S: u64 = 60;

pub struct Iniciar {
    perfil: Perfil,
    op: OpcoesCodigo,
}

impl Iniciar {
    pub fn novo(op: OpcoesCodigo) -> Self {
        let perfil = Perfil::novo(
            "servico.iniciar",
            "Sobe um servidor (uma API, um banco) em Python, Node ou Bash que continua de pé \
             entre os passos. Escuta só em 127.0.0.1, na porta pedida, sem internet e com o \
             isolamento de codigo.executar. Volta quando ele responde. Para usar, chame \
             codigo.executar com `servico` igual ao id devolvido e conecte em 127.0.0.1:porta. \
             Veja a saída com processo.ler e pare com processo.parar. Pede aprovação e morre no \
             fim da execução; `manter` só quando a pessoa pediu para ele continuar.",
            json!({
                "type": "object",
                "properties": {
                    "linguagem": {"type": "string", "enum": ["python", "node", "javascript", "bash"]},
                    "codigo": {"type": "string", "minLength": 1, "maxLength": 200_000},
                    "porta": {"type": "integer", "minimum": 1024, "maximum": 65535},
                    "tempo_limite_s": {"type": "integer", "minimum": 10, "maximum": TEMPO_MAXIMO_S, "description": "Por quanto tempo fica de pé. Padrão: 1800."},
                    "espera_s": {"type": "integer", "minimum": 1, "maximum": ESPERA_MAXIMA_S, "description": "Quanto esperar ele responder. Padrão: 20."},
                    "manter": {"type": "boolean", "description": "Continua depois do fim da execução, até tempo_limite_s."}
                },
                "required": ["linguagem", "codigo", "porta"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        )
        .que_roda_codigo()
        .com_aprovacao_obrigatoria(true)
        .com_tempo_limite(Duration::from_secs(ESPERA_MAXIMA_S + 60));
        Iniciar { perfil, op }
    }
}

#[async_trait]
impl Ferramenta for Iniciar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        if !self.op.executores.iter().any(|n| n == "nativo") {
            return Err(ErroFerramenta::Negada(
                "serviço só pelo executor nativo, que está fora de ZYLOS_CODIGO_EXECUTORES".into(),
            ));
        }
        let raiz = arquivos::raiz(ctx)?;
        let nome = a["linguagem"].as_str().unwrap_or("python");
        let linguagem = Linguagem::de_nome(nome).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos(format!("linguagem desconhecida: {nome}"))
        })?;
        let codigo = a["codigo"].as_str().unwrap_or_default().to_string();
        recusar_catastrofico(linguagem.nome(), &codigo, &raiz)?;
        recusar_pacote_falso(linguagem.nome(), &codigo, &raiz).await?;
        let porta = a["porta"]
            .as_u64()
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p >= 1024)
            .ok_or_else(|| {
                ErroFerramenta::ArgumentosInvalidos("porta: use um número de 1024 a 65535".into())
            })?;
        let segundos = |campo: &str, padrao, minimo, maximo| {
            let s = a[campo].as_u64().unwrap_or(padrao);
            Duration::from_secs(s.clamp(minimo, maximo))
        };
        let tempo = segundos("tempo_limite_s", TEMPO_PADRAO_S, 10, TEMPO_MAXIMO_S);
        let espera = segundos("espera_s", ESPERA_PADRAO_S, 1, ESPERA_MAXIMA_S);
        let manter = a["manter"].as_bool() == Some(true);
        if let Err(e) = std::net::TcpListener::bind(("127.0.0.1", porta)) {
            return Err(ErroFerramenta::falhou(format!(
                "a porta {porta} não está livre ({e}); escolha outra"
            )));
        }
        let pedido = PedidoExecucao {
            linguagem,
            codigo,
            pasta_trabalho: raiz,
            tempo_limite: tempo,
            memoria_bytes: self.op.memoria_bytes,
            rede: None,
        };
        let p = self.subir(pedido, porta, manter, ctx)?;
        self.esperar(&p, linguagem, porta, espera, ctx).await?;
        Ok(
            Saida::texto(texto_de_pe(&p.id, porta, tempo, manter)).com_dados(json!({
                "id": p.id,
                "porta": porta,
                "manter": manter,
            })),
        )
    }
}

impl Iniciar {
    /// Põe o serviço para rodar em segundo plano, com a saída indo linha a linha ao processo.
    fn subir(
        &self,
        pedido: PedidoExecucao,
        porta: u16,
        manter: bool,
        ctx: &Contexto,
    ) -> Result<Arc<Processo>, ErroFerramenta> {
        let comando = format!("serviço em {} na porta {porta}", pedido.linguagem.nome());
        let p = fundo::registrar_servico(comando, porta, manter, ctx)?;
        let parar = Arc::new(AtomicBool::new(false));
        let saida = p.clone();
        let servico = Servico {
            porta,
            parar: parar.clone(),
            ao_vivo: Arc::new(move |linha| saida.linha(linha)),
        };
        let nativo = self.op.nativo.clone();
        let processo = p.clone();
        tokio::spawn(async move {
            let roda = nativo.servir(&pedido, servico);
            tokio::pin!(roda);
            let r = tokio::select! {
                r = &mut roda => r,
                () = processo.pediram_para_parar() => {
                    // O sandbox vê o aviso, mata o grupo inteiro e só então volta.
                    parar.store(true, Ordering::SeqCst);
                    roda.await
                }
            };
            encerrar(&processo, r, parar.load(Ordering::SeqCst));
        });
        Ok(p)
    }

    /// Espera o serviço aceitar conexão; se ele cair ou demorar, para tudo e mostra a saída.
    async fn esperar(
        &self,
        p: &Arc<Processo>,
        linguagem: Linguagem,
        porta: u16,
        espera: Duration,
        ctx: &Contexto,
    ) -> Result<(), ErroFerramenta> {
        let fim = Instant::now() + espera;
        loop {
            if ctx.cancelar.is_cancelled() {
                p.parar();
                return Err(ErroFerramenta::Cancelada);
            }
            let respondeu = self.responde(linguagem, porta, ctx).await;
            if !p.rodando() {
                p.marcar_visto();
                return Err(ErroFerramenta::falhou(format!(
                    "o serviço terminou antes de responder na porta {porta}:\n{}",
                    p.saida()
                )));
            }
            if respondeu {
                return Ok(());
            }
            if Instant::now() >= fim {
                p.parar();
                p.esperar(Duration::from_secs(5)).await;
                p.marcar_visto();
                return Err(ErroFerramenta::falhou(format!(
                    "o serviço não respondeu em 127.0.0.1:{porta} em {} s e foi parado; ele \
                     precisa escutar nessa porta. Saída:\n{}",
                    espera.as_secs(),
                    p.saida()
                )));
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    #[cfg(not(windows))]
    async fn responde(&self, _: Linguagem, porta: u16, _: &Contexto) -> bool {
        tokio::net::TcpStream::connect(("127.0.0.1", porta))
            .await
            .is_ok()
    }

    /// No Windows, de fora do AppContainer ninguém alcança a porta: quem testa é um código
    /// no mesmo sandbox.
    #[cfg(windows)]
    async fn responde(&self, linguagem: Linguagem, porta: u16, ctx: &Contexto) -> bool {
        use zylos_sandbox::executor::Executor;
        let codigo = match linguagem {
            Linguagem::Javascript => format!(
                "require('net').connect({porta}, '127.0.0.1', () => process.exit(0)).on('error', () => process.exit(1));"
            ),
            _ => format!("import socket\nsocket.create_connection(('127.0.0.1', {porta}), 2).close()"),
        };
        let Ok(pasta_trabalho) = arquivos::raiz(ctx) else {
            return false;
        };
        let pedido = PedidoExecucao {
            linguagem,
            codigo,
            pasta_trabalho,
            tempo_limite: Duration::from_secs(5),
            memoria_bytes: self.op.memoria_bytes,
            rede: Some(rede_do(porta)),
        };
        matches!(self.op.nativo.executar(&pedido).await, Ok(r) if r.codigo_saida == 0)
    }
}

/// A rede de quem usa o serviço: conectar em 127.0.0.1, só na porta dele.
pub(crate) fn rede_do(porta: u16) -> zylos_sandbox::executor::RedeProxy {
    zylos_sandbox::executor::RedeProxy {
        porta,
        direta: true,
        ambiente: Vec::new(),
    }
}

fn encerrar(p: &Arc<Processo>, r: Result<ResultadoExecucao, ErroExecucao>, pedido: bool) {
    match r {
        Ok(_) if pedido => p.terminar(None, "parado"),
        Ok(r) if r.morto => {
            let motivo = r.motivo_morte.unwrap_or_default();
            p.linha(&format!("[parado pelo zylos: {motivo}]"));
            p.terminar(None, "erro");
        }
        Ok(r) => p.terminar(i32::try_from(r.codigo_saida).ok(), "terminou"),
        Err(e) => {
            p.linha(&format!("[{e}]"));
            p.terminar(None, "erro");
        }
    }
}

fn texto_de_pe(id: &str, porta: u16, tempo: Duration, manter: bool) -> String {
    let quando = if manter {
        format!(
            "Ele continua depois do fim da execução, por até {} min.",
            tempo.as_secs().div_ceil(60)
        )
    } else {
        "Ele morre no fim da execução.".to_string()
    };
    let alcance = if cfg!(windows) {
        " No Windows só o código do zylos alcança a porta; o navegador não."
    } else {
        ""
    };
    format!(
        "Serviço {id} de pé em 127.0.0.1:{porta}. Para falar com ele, chame codigo.executar com \
         servico=\"{id}\". {quando}{alcance}"
    )
}

/// A porta de um serviço que está de pé nesta execução.
pub(crate) fn porta_do(ctx: &Contexto, id: &str) -> Result<u16, ErroFerramenta> {
    let falhou = |motivo: &str| {
        ErroFerramenta::falhou(format!(
            "{id:?} {motivo} (processo.listar mostra os desta execução)"
        ))
    };
    let p = fundo::achar(&ctx.id_execucao, id).ok_or_else(|| falhou("não existe"))?;
    let porta = p.porta.ok_or_else(|| falhou("não é um serviço"))?;
    if !p.rodando() {
        return Err(falhou("já parou"));
    }
    Ok(porta)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use crate::codigo::Executar;

    const ECO: &str = "import socket\ns = socket.socket()\ns.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\ns.bind((HOST, PORTA))\ns.listen()\nprint('escutando', flush=True)\nwhile True:\n    c, _ = s.accept()\n    c.sendall(b'oi')\n    c.close()\n";

    fn preparar(id: &str) -> (tempfile::TempDir, OpcoesCodigo, Contexto) {
        let d = tempfile::tempdir().unwrap();
        let op = OpcoesCodigo {
            executores: vec!["nativo".into()],
            casa: d.path().join("casa"),
            ..Default::default()
        };
        let raiz = d.path().join("espaco");
        std::fs::create_dir(&raiz).unwrap();
        let ctx = Contexto {
            id_execucao: id.into(),
            pasta_trabalho: Some(raiz),
            ..Default::default()
        };
        (d, op, ctx)
    }

    fn porta_livre() -> u16 {
        let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        s.local_addr().unwrap().port()
    }

    fn eco(host: &str, porta: u16) -> String {
        ECO.replace("HOST", &format!("{host:?}"))
            .replace("PORTA", &porta.to_string())
    }

    fn sem_landlock_de_rede() -> bool {
        zylos_sandbox::executor_nativo::abi_landlock() < 4
    }

    #[test]
    fn sempre_pede_aprovacao() {
        assert!(
            Iniciar::novo(OpcoesCodigo::default())
                .perfil
                .aprovacao_obrigatoria
        );
    }

    #[tokio::test]
    async fn fica_de_pe_atende_o_codigo_e_morre_com_a_execucao() {
        if sem_landlock_de_rede() {
            return;
        }
        let (_d, op, ctx) = preparar("servico-t1");
        let porta = porta_livre();
        let s = Iniciar::novo(op.clone())
            .executar(
                json!({"linguagem": "python", "codigo": eco("127.0.0.1", porta), "porta": porta}),
                &ctx,
            )
            .await
            .unwrap();
        let id = s.dados.unwrap()["id"].as_str().unwrap().to_string();
        let usar = |argumentos: Value| {
            let f = Executar::novo(op.clone());
            let ctx = &ctx;
            async move { f.executar(argumentos, ctx).await.unwrap().dados.unwrap() }
        };
        let codigo = format!("import socket\nc = socket.create_connection(('127.0.0.1', {porta}), 3)\nassert c.recv(2) == b'oi'");
        let com = json!({"linguagem": "python", "codigo": codigo, "servico": id});
        assert_eq!(usar(com).await["codigo_saida"], 0);
        let sem = json!({"linguagem": "python", "codigo": codigo});
        assert_ne!(usar(sem).await["codigo_saida"], 0);

        fundo::parar_todos("servico-t1");
        let p = fundo::achar("servico-t1", &id).unwrap();
        assert!(p.esperar(Duration::from_secs(5)).await);
        assert_eq!(p.fim().unwrap().como, "parado");
        assert!(std::net::TcpStream::connect(("127.0.0.1", porta)).is_err());
        assert!(porta_do(&ctx, &id).is_err());
    }

    #[tokio::test]
    async fn manter_sobrevive_ao_fim_da_execucao_ate_alguem_parar() {
        if sem_landlock_de_rede() {
            return;
        }
        let (_d, op, ctx) = preparar("servico-t2");
        let porta = porta_livre();
        let a = json!({"linguagem": "python", "codigo": eco("127.0.0.1", porta), "porta": porta, "manter": true});
        Iniciar::novo(op).executar(a, &ctx).await.unwrap();
        fundo::parar_todos("servico-t2");
        let p = fundo::da_execucao("servico-t2").remove(0);
        assert!(!p.esperar(Duration::from_millis(500)).await);
        p.parar();
        assert!(p.esperar(Duration::from_secs(5)).await);
    }

    #[tokio::test]
    async fn aberto_para_a_rede_e_derrubado() {
        if sem_landlock_de_rede() {
            return;
        }
        let (_d, op, ctx) = preparar("servico-t3");
        let porta = porta_livre();
        let a = json!({"linguagem": "python", "codigo": eco("0.0.0.0", porta), "porta": porta});
        // Pode responder antes da conferência; o que importa é não ficar de pé.
        let _ = Iniciar::novo(op).executar(a, &ctx).await;
        let p = fundo::da_execucao("servico-t3").remove(0);
        assert!(p.esperar(Duration::from_secs(5)).await);
        assert!(
            p.saida().contains("só pode escutar em 127.0.0.1"),
            "{}",
            p.saida()
        );
    }

    #[tokio::test]
    async fn quem_cai_mostra_o_erro_e_porta_ocupada_e_recusada() {
        if sem_landlock_de_rede() {
            return;
        }
        let (_d, op, ctx) = preparar("servico-t4");
        let f = Iniciar::novo(op);
        let porta = porta_livre();
        let a = json!({"linguagem": "python", "codigo": "raise SystemExit('faltou a tabela')", "porta": porta});
        let e = f.executar(a, &ctx).await.unwrap_err().to_string();
        assert!(e.contains("faltou a tabela"), "{e}");
        let dono = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = dono.local_addr().unwrap().port();
        let a = json!({"linguagem": "python", "codigo": "pass", "porta": porta});
        let e = f.executar(a, &ctx).await.unwrap_err().to_string();
        assert!(e.contains("não está livre"), "{e}");
    }
}
