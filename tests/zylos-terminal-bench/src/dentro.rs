//! O lado de dentro: roda no contêiner da tarefa, com o zylos usando o terminal dele.

use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;

use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::{
    Agente, CerebroProvedor, Decisao, EstadoExecucao, Execucao, Limites, PedidoExecucao,
};
use zylos_ferramentas::codigo::{Executar, OpcoesCodigo};
use zylos_ferramentas::{arquivos, Registro};
use zylos_sandbox::executor::{
    Capacidades, Disponibilidade, ErroExecucao, Executor, Isolamento, Linguagem,
    PedidoExecucao as PedidoCodigo, ResultadoExecucao,
};

const SISTEMA: &str = "Você resolve tarefas num computador Linux descartável, como root e com \
internet. Use codigo.executar com bash para instalar, compilar, rodar e conferir. Aqui o código \
roda direto nesse computador: programas deixados em segundo plano (nohup programa &) continuam \
ligados depois da chamada. Faça o trabalho todo sem perguntar nada: ninguém vai responder. \
Antes de terminar, confira o resultado do jeito que um teste conferiria.";

/// O terminal do contêiner. Só o estouro de tempo mata os filhos: várias tarefas pedem um
/// servidor que ainda precisa estar de pé quando o teste rodar.
struct Terminal;

#[async_trait::async_trait]
impl Executor for Terminal {
    fn nome(&self) -> &'static str {
        "conteiner"
    }

    fn capacidades(&self) -> Capacidades {
        Capacidades {
            linguagens: vec![Linguagem::Bash, Linguagem::Python],
            pacotes_nativos: true,
            rede_possivel: true,
            isolamento: Isolamento::Forte,
            observacao: "o próprio contêiner da tarefa, com rede".into(),
        }
    }

    async fn verificar(&self) -> Disponibilidade {
        Disponibilidade::sim("dentro do contêiner da tarefa")
    }

    async fn executar(&self, p: &PedidoCodigo) -> Result<ResultadoExecucao, ErroExecucao> {
        let programa = match p.linguagem {
            Linguagem::Bash => "bash",
            Linguagem::Python => "python3",
            outra => {
                return Err(ErroExecucao::LinguagemNaoSuportada {
                    executor: self.nome().into(),
                    linguagem: format!("{outra:?}"),
                    dica: "use bash ou python".into(),
                })
            }
        };
        let falha = |e: std::io::Error| ErroExecucao::Falha(format!("{programa}: {e}"));
        // Saída em arquivo: um pipe só fecha quando o programa em segundo plano acaba.
        let pasta = tempfile::tempdir().map_err(falha)?;
        let (saida, erros) = (pasta.path().join("saida"), pasta.path().join("erros"));
        let mut filho = tokio::process::Command::new(programa)
            .arg("-c")
            .arg(&p.codigo)
            .current_dir(&p.pasta_trabalho)
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(&saida).map_err(falha)?)
            .stderr(std::fs::File::create(&erros).map_err(falha)?)
            .process_group(0)
            .spawn()
            .map_err(falha)?;
        let grupo = filho.id();
        let fim = tokio::time::timeout(p.tempo_limite, filho.wait()).await;
        let morto = fim.is_err();
        let codigo_saida = match fim {
            Ok(status) => status.map_err(falha)?.code().unwrap_or(-1).into(),
            Err(_) => {
                if let Some(grupo) = grupo {
                    let matar = format!("kill -9 -- -{grupo}");
                    let _ = tokio::process::Command::new("bash")
                        .args(["-c", &matar])
                        .status()
                        .await;
                }
                137
            }
        };
        let ler = |c: &Path| {
            std::fs::read(c)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default()
        };
        Ok(ResultadoExecucao {
            executor: self.nome().into(),
            codigo_saida,
            saida: ler(&saida),
            erros: ler(&erros),
            morto,
            motivo_morte: morto
                .then(|| format!("passou do limite de {} s", p.tempo_limite.as_secs())),
        })
    }
}

/// Roda até o fim; tudo o que pede aprovação é aprovado (o contêiner é descartável).
async fn executar_aprovando(a: &Agente, p: PedidoExecucao) -> Execucao {
    let mut e = a.executar(p, CancellationToken::new()).await;
    while e.estado == EstadoExecucao::AguardandoAprovacao {
        let decisao = Decisao {
            aprovar: true,
            motivo: None,
            quem: Some("terminal-bench".into()),
            resposta: None,
            valor_usd: None,
            pedido: None,
            automatica: false,
        };
        a.retomar(&mut e, decisao, CancellationToken::new())
            .await
            .expect("estava aguardando");
    }
    e
}

/// Lê `/tarefa/instruction.md`, trabalha na pasta atual e anota o gasto em `/saida/zylos.json`.
pub async fn rodar() {
    let tarefa =
        std::fs::read_to_string("/tarefa/instruction.md").expect("ler a instrução da tarefa");
    let pasta = std::env::current_dir().expect("pasta da tarefa");
    let op = OpcoesCodigo {
        tempo_padrao_s: 120,
        tempo_maximo_s: 900,
        ..Default::default()
    };
    // Só o que serve a uma tarefa sem ninguém por perto: acima de 16 ferramentas, `codigo`
    // ficaria escondida atrás de `ferramentas.abrir`.
    let mut registro = Registro::com_embutidas().filtrar(|n| !n.starts_with("humano."));
    let terminal = Arc::new(Executar::com_executor(op, Arc::new(Terminal)));
    for f in arquivos::todas().into_iter().chain([terminal as _]) {
        registro.registrar_arc(f).expect("ferramenta repetida");
    }
    let variavel = |n: &str| std::env::var(n).ok();
    let bot = zylos_pensar::preparar(&zylos_pensar::Config::do_ambiente(), &variavel, "tb")
        .expect("ficha do modelo");
    let cliente = zylos_pensar::cliente_provedor().expect("cliente HTTP");
    let agente = Agente::novo(Arc::new(CerebroProvedor::novo(cliente, &bot)), registro)
        .com_pasta_fixa(&pasta);
    let segundos = variavel("ZYLOS_TB_SEGUNDOS").and_then(|s| s.parse().ok());
    let pedido = PedidoExecucao {
        espaco_modo: Default::default(),
        bot: "tb".into(),
        sistema: SISTEMA.into(),
        tarefa,
        historico: vec![],
        limites: Limites {
            max_passos: 200,
            max_segundos: segundos.expect("ZYLOS_TB_SEGUNDOS"),
            ..Default::default()
        },
        aprovacao: Default::default(),
        conversa_id: None,
    };
    let e = executar_aprovando(&agente, pedido).await;
    let g = &e.gasto;
    let mensagens = serde_json::to_value(&e.mensagens).expect("mensagens em JSON");
    // As proteções de fábrica ficam ligadas (não gravar em /etc, por exemplo); uma tarefa que
    // precise disso erra por elas, e a conta separa esses casos.
    let bloqueios = mensagens.to_string().matches("ERRO: Bloqueada").count();
    let resumo = json!({
        "estado": format!("{:?}", e.estado),
        "erro": e.erro,
        "resposta": e.resposta,
        "voltas": g.chamadas_modelo,
        "tokens_entrada": g.tokens_entrada_total.max(g.tokens_entrada),
        "tokens_saida": g.tokens_saida,
        "segundos": g.segundos_ativos,
        "bloqueios": bloqueios,
        "mensagens": mensagens,
    });
    std::fs::write("/saida/zylos.json", resumo.to_string()).expect("gravar o resumo");
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::{Duration, Instant};

    async fn bash(codigo: &str, segundos: u64) -> ResultadoExecucao {
        let pedido = PedidoCodigo {
            linguagem: Linguagem::Bash,
            codigo: codigo.into(),
            pasta_trabalho: std::env::temp_dir(),
            tempo_limite: Duration::from_secs(segundos),
            memoria_bytes: 0,
            rede: None,
        };
        Terminal.executar(&pedido).await.expect("rodar o bash")
    }

    #[tokio::test]
    async fn segundo_plano_nao_prende_a_chamada_e_continua_ligado() {
        let inicio = Instant::now();
        let r = bash("sleep 30 & echo $!; exit 3", 20).await;
        assert!(inicio.elapsed() < Duration::from_secs(10));
        assert_eq!((r.codigo_saida, r.morto), (3, false));
        let vivo = bash(&format!("kill -0 {p} && kill {p}", p = r.saida.trim()), 5).await;
        assert_eq!(vivo.codigo_saida, 0, "{}", vivo.erros);
    }

    #[tokio::test]
    async fn estouro_mata_os_filhos_e_guarda_o_que_saiu() {
        let r = bash("sleep 30 & echo $!; wait", 1).await;
        assert!(r.morto);
        let olhar = format!("sleep 0.3; ps -o stat= -p {} | grep -v Z", r.saida.trim());
        assert_eq!(bash(&olhar, 5).await.saida.trim(), "");
    }
}
