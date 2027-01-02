//! `codigo.executar_comparado` (F98.7): o bot só diz "mais rápido" com prova. Roda o código antigo
//! e o novo em rodadas sorteadas, no mesmo isolamento do `codigo.executar`, e confere a saída.

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::sync::Mutex;
use zylos_medicao::disputa::{Amostra, Ate, Comparacao, Disputa, Passo, Vez};
use zylos_medicao::prova::{Parecer, Regras, Sentido};
use zylos_sandbox::executor::{Escada, Executor, Linguagem, PedidoExecucao, ResultadoExecucao};
use zylos_sandbox::saida::MAX_GUARDADA;

use crate::arquivos::{self, conteudo_mudou, retrato};
use crate::codigo::{recusar_catastrofico, OpcoesCodigo};
use crate::pacotes_comando::recusar_pacote_falso;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// O nome que o modelo vê.
const COMPARADO: &str = "codigo.executar_comparado";
/// Tempo de uma execução quando ninguém pede outro.
const TEMPO_PADRAO_S: u64 = 20;
const TEMPO_MAXIMO_S: u64 = 60;
/// A comparação inteira: passou disto, acaba sem prova.
const TUDO: Duration = Duration::from_secs(20 * 60);

pub struct Comparar {
    perfil: Perfil,
    op: OpcoesCodigo,
    escada: Escada,
    /// Uma comparação por vez: duas juntas atrapalham a medida uma da outra.
    fila: Mutex<()>,
}

impl Comparar {
    pub fn novo(op: OpcoesCodigo) -> Self {
        let perfil = Perfil::novo(
            COMPARADO,
            "Prova se um código ficou mais rápido. Roda o `original` e o `codigo` novo, isolados \
             como em codigo.executar, em 7 a 21 rodadas sorteadas, e exige a mesma saída. Use \
             antes de dizer que algo ficou mais rápido. Os dois têm de imprimir o resultado (ou \
             um resumo dele), porque só a saída é conferida, e levar pelo menos uns 10 ms, \
             repetindo o trabalho se preciso. Não imprima tempos nem valores sorteados. Devolve \
             o ganho provado ou por que não há prova.",
            json!({
                "type": "object",
                "properties": {
                    "linguagem": {"type": "string", "enum": ["python", "node", "javascript", "bash"]},
                    "original": {"type": "string", "minLength": 1, "maxLength": 200000, "description": "O código de antes."},
                    "codigo": {"type": "string", "minLength": 1, "maxLength": 200000, "description": "O código novo."},
                    "tempo_limite_s": {"type": "integer", "minimum": 1, "maximum": TEMPO_MAXIMO_S, "description": "De cada execução. Padrão: 20."},
                    "tolerancia": {"type": "number", "minimum": 0, "maximum": 0.1, "description": "Folga dos números da saída: 0.001 é 0,1%. Padrão: 0."}
                },
                "required": ["linguagem", "original", "codigo"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        )
        .que_roda_codigo()
        .com_tempo_limite(TUDO + Duration::from_secs(300));
        Comparar {
            perfil,
            escada: op.escada(),
            op,
            fila: Mutex::new(()),
        }
    }
}

#[async_trait]
impl Ferramenta for Comparar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = arquivos::raiz(ctx)?;
        let nome = a["linguagem"].as_str().unwrap_or_default();
        let linguagem = Linguagem::de_nome(nome).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos(format!("linguagem desconhecida: {nome}"))
        })?;
        let textos = [&a["original"], &a["codigo"]].map(|v| v.as_str().unwrap_or_default());
        for t in textos {
            recusar_catastrofico(linguagem.nome(), t, &raiz)?;
            recusar_pacote_falso(linguagem.nome(), t, &raiz).await?;
        }
        let tempo = a["tempo_limite_s"].as_u64().unwrap_or(TEMPO_PADRAO_S);
        let tolerancia = a["tolerancia"].as_f64().unwrap_or(0.0);
        let executor = self
            .escada
            .escolher(linguagem)
            .await
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        let _vez = self.fila.lock().await;
        let _vaga =
            crate::fundo::vaga_pesada(format!("{COMPARADO} ({})", executor.nome()), ctx).await?;

        let marca = format!("zylos-tempo-{}", uuid::Uuid::new_v4().simple());
        let [original, mudanca] = textos.map(|t| PedidoExecucao {
            linguagem,
            codigo: cronometrado(linguagem, t, &marca),
            pasta_trabalho: raiz.clone(),
            tempo_limite: Duration::from_secs(tempo.clamp(1, TEMPO_MAXIMO_S)),
            memoria_bytes: self.op.memoria_bytes,
            rede: None,
        });
        let antes = retrato(&raiz);
        let fim = disputar(&executor, &original, &mudanca, &marca, tolerancia).await?;
        let (provado, texto, comparacao) = match fim {
            Fim::Decidido(c) => (c.parecer == Parecer::Provada, relato(&c), Some(c)),
            Fim::SemProva(motivo) => (false, format!("NÃO PROVADO: {motivo}"), None),
        };
        Ok(Saida::texto(texto).com_dados(json!({
            "executor": executor.nome(),
            "linguagem": linguagem.nome(),
            "provado": provado,
            "comparacao": comparacao,
            "mudou_arquivos": conteudo_mudou(&antes, &retrato(&raiz)),
        })))
    }
}

enum Fim {
    Decidido(Comparacao),
    SemProva(String),
}

async fn disputar(
    executor: &Arc<dyn Executor>,
    original: &PedidoExecucao,
    mudanca: &PedidoExecucao,
    marca: &str,
    tolerancia: f64,
) -> Result<Fim, ErroFerramenta> {
    let inicio = Instant::now();
    let semente = uuid::Uuid::new_v4().as_u64_pair().0;
    let mut regua = None;
    // Código de bot dura milissegundos: um soluço da máquina na primeira rodada não pode decidir.
    let ate = Ate::DecidirSemDesistirCedo;
    let mut d = Disputa::nova(Regras::default(), Sentido::Menor, semente, ate)
        .conferindo(&mut regua, tolerancia);
    loop {
        if inicio.elapsed() > TUDO {
            return Ok(Fim::SemProva(format!(
                "a comparação passou de {} minutos; use uma entrada menor",
                TUDO.as_secs() / 60
            )));
        }
        let (quem, pedido) = match d.vez() {
            Vez::Original => ("original", original),
            Vez::Mudanca => ("codigo", mudanca),
        };
        let r = executor
            .executar(pedido)
            .await
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        let amostra = ler(r, marca).map_err(|e| ErroFerramenta::falhou(format!("`{quem}` {e}")))?;
        match d.anotar(amostra).map_err(ErroFerramenta::falhou)? {
            Passo::Segue => {}
            Passo::ResultadoMudou(m) => {
                return Ok(Fim::SemProva(format!(
                    "a saída do código novo é diferente da do original. {m}"
                )))
            }
            Passo::Fim(c) => return Ok(Fim::Decidido(c)),
        }
    }
}

/// Separa o tempo, que o cronômetro escreve nos erros, da saída do código.
fn ler(r: ResultadoExecucao, marca: &str) -> Result<Amostra, String> {
    if r.morto {
        return Err(format!(
            "foi cortado: {}",
            r.motivo_morte.as_deref().unwrap_or("tempo ou memória")
        ));
    }
    if r.codigo_saida != 0 {
        let linhas: Vec<&str> = r.erros.lines().filter(|l| !l.contains(marca)).collect();
        return Err(format!(
            "falhou (código de saída {}):\n{}",
            r.codigo_saida,
            linhas[linhas.len().saturating_sub(10)..].join("\n")
        ));
    }
    if r.saida.trim().is_empty() {
        return Err("não imprimiu nada: imprima o resultado, para conferir que é o mesmo".into());
    }
    if r.saida.len() >= MAX_GUARDADA {
        return Err("imprimiu demais para conferir: imprima um resumo do resultado".into());
    }
    let nota = r
        .erros
        .lines()
        .rev()
        .find_map(|l| tempo_ms(l.split_once(marca)?.1))
        .ok_or("terminou sem marcar o tempo")?;
    Ok(Amostra {
        nota,
        pico_kb: None,
        resultado: r.saida,
    })
}

/// O `time` do Bash só dá segundos, com três casas e vírgula em alguns idiomas; abaixo de 1 ms ele
/// diz zero, que vale 1 ms, para não inventar ganho. Os outros dão milissegundos.
fn tempo_ms(texto: &str) -> Option<f64> {
    let texto = texto.trim().replace(',', ".");
    match texto.strip_suffix(" s") {
        Some(segundos) => segundos.parse::<f64>().ok().map(|s| (s * 1000.0).max(1.0)),
        None => texto.parse().ok(),
    }
}

/// O código com um cronômetro em volta: mede por dentro, para a abertura do contêiner e do
/// interpretador não esconder o ganho.
fn cronometrado(linguagem: Linguagem, codigo: &str, marca: &str) -> String {
    // Uma string JSON também é literal válido em Python e em JavaScript.
    let literal = Value::from(codigo).to_string();
    match linguagem {
        Linguagem::Python => format!(
            r#"import sys as _zs, time as _zt
_zi = _zt.perf_counter()
try:
    exec(compile({literal}, "<codigo>", "exec"), globals())
finally:
    _zs.stdout.flush()
    print("\n{marca}", (_zt.perf_counter() - _zi) * 1000, file=_zs.stderr)
"#
        ),
        Linguagem::Javascript => format!(
            r#"const _za = typeof performance === "object" ? () => performance.now() : () => Date.now();
const _zi = _za();
const _zf = () => console.error("\n{marca} " + (_za() - _zi));
const _zp = typeof process === "object" && !!process.on;
if (_zp) process.on("exit", _zf);
const _zm = {{ exports: {{}} }};
new Function("require", "module", "exports", {literal}).call(
  _zm.exports, typeof require === "function" ? require : undefined, _zm, _zm.exports);
if (!_zp) _zf();
"#
        ),
        Linguagem::Bash => {
            let codigo = codigo.replace('\'', r"'\''");
            format!("TIMEFORMAT='\n{marca} %3R s'\ntime ( eval '{codigo}' )\n")
        }
    }
}

fn relato(c: &Comparacao) -> String {
    let r = &c.resumo;
    let notas = format!(
        "Tempo típico: original {:.1} ms, novo {:.1} ms. O novo venceu {} de {} rodadas.",
        c.nota_original, c.nota, r.vitorias, r.rodadas
    );
    match &c.parecer {
        Parecer::NaoProvada { motivo } => {
            format!("NÃO PROVADO: {motivo}. Não diga que ficou mais rápido.\n{notas}")
        }
        _ => format!(
            "PROVADO: mais rápido em {:.1}%, pelo menos {:.1}%, com a mesma saída.\n{notas}",
            r.ganho * 100.0,
            r.ganho_piso * 100.0
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_sandbox::executor::{Capacidades, Disponibilidade, ErroExecucao};

    fn resultado(saida: &str, erros: &str, codigo_saida: i64) -> ResultadoExecucao {
        ResultadoExecucao {
            executor: "fixo".into(),
            codigo_saida,
            saida: saida.into(),
            erros: erros.into(),
            morto: false,
            motivo_morte: None,
        }
    }

    #[test]
    fn le_o_tempo_e_recusa_o_que_nao_da_para_conferir() {
        let a = ler(resultado("42", "aviso\nM 12.5\n", 0), "M").unwrap();
        assert_eq!((a.nota, a.resultado.as_str()), (12.5, "42"));
        let a = ler(resultado("42", "M 0,250 s", 0), "M").unwrap();
        assert_eq!(a.nota, 250.0);
        let a = ler(resultado("42", "M 0.000 s", 0), "M").unwrap();
        assert_eq!(a.nota, 1.0);
        assert!(ler(resultado("  ", "M 1", 0), "M").is_err());
        assert!(ler(resultado("42", "", 0), "M").is_err());
        let e = ler(resultado("", "Traceback\nM 1", 1), "M").unwrap_err();
        assert!(e.contains("Traceback") && !e.contains("M 1"), "{e}");
    }

    /// Roda os programas inofensivos dos testes com o que a máquina tem, sem isolamento: aqui
    /// importa o cronômetro. Sem programa (`None`), nunca roda nada.
    struct Direto(Option<&'static str>);

    #[async_trait]
    impl Executor for Direto {
        fn nome(&self) -> &'static str {
            "direto"
        }
        fn capacidades(&self) -> Capacidades {
            Capacidades {
                linguagens: vec![Linguagem::Python, Linguagem::Javascript, Linguagem::Bash],
                pacotes_nativos: false,
                rede_possivel: false,
                isolamento: zylos_sandbox::executor::Isolamento::Fraco,
                observacao: String::new(),
            }
        }
        async fn verificar(&self) -> Disponibilidade {
            Disponibilidade::sim("teste")
        }
        async fn executar(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
            let programa = self.0.expect("nada devia rodar");
            let chave = if programa == "node" { "-e" } else { "-c" };
            let o = tokio::process::Command::new(programa)
                .args([chave, &p.codigo])
                .current_dir(&p.pasta_trabalho)
                .output()
                .await
                .unwrap();
            Ok(resultado(
                &String::from_utf8_lossy(&o.stdout),
                &String::from_utf8_lossy(&o.stderr),
                o.status.code().unwrap_or(-1).into(),
            ))
        }
    }

    fn tem(programa: &str) -> bool {
        std::process::Command::new(programa)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    }

    async fn comparar(
        programa: Option<&'static str>,
        linguagem: &str,
        original: &str,
        codigo: &str,
    ) -> Result<Saida, ErroFerramenta> {
        let d = tempfile::tempdir().unwrap();
        let mut f = Comparar::novo(OpcoesCodigo::default());
        f.escada = Escada::nova(vec![Arc::new(Direto(programa))]);
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().to_path_buf()),
            ..Default::default()
        };
        let a = json!({"linguagem": linguagem, "original": original, "codigo": codigo});
        f.executar(a, &ctx).await
    }

    #[tokio::test]
    async fn so_diz_mais_rapido_com_prova_e_a_mesma_saida() {
        for (linguagem, programa, lento, rapido, errado) in [
            (
                "python",
                "python3",
                "import time\ntime.sleep(0.1)\nprint('it\\'s 42')",
                "import time, pickle\ndef f(): pass\npickle.dumps(f)\ntime.sleep(0.01)\nprint('it\\'s 42')",
                "print(41)",
            ),
            (
                "node",
                "node",
                "setTimeout(() => console.log('it\\'s 42'), 100)",
                "this.a = require('os'); setTimeout(() => console.log('it\\'s 42'), 10)",
                "console.log(41)",
            ),
            (
                "bash",
                "bash",
                "sleep 0.1; echo 'é 42'",
                "sleep 0.01; echo 'é 42'",
                "echo 41",
            ),
        ] {
            if !tem(programa) {
                eprintln!("pulando {linguagem}");
                continue;
            }
            let s = comparar(Some(programa), linguagem, lento, rapido)
                .await
                .unwrap();
            let dados = s.dados.unwrap();
            assert_eq!(dados["provado"], json!(true), "{linguagem}: {dados}");
            let s = comparar(Some(programa), linguagem, lento, errado)
                .await
                .unwrap();
            let dados = s.dados.unwrap();
            assert_eq!(dados["provado"], json!(false), "{linguagem}: {dados}");
            assert!(dados["comparacao"].is_null(), "{linguagem}: {dados}");
        }
    }

    #[tokio::test]
    async fn codigo_que_falha_volta_como_erro() {
        if tem("python3") {
            let e = comparar(
                Some("python3"),
                "python",
                "print(1)",
                "raise ValueError('xi')",
            )
            .await
            .unwrap_err()
            .to_string();
            assert!(e.contains("`codigo`") && e.contains("xi"), "{e}");
        }
    }

    /// O executor deste teste não roda nada: se a recusa falhar, ele só quebra o teste.
    #[tokio::test]
    async fn o_catastrofico_e_recusado_nos_dois_lados() {
        let ruim = "rm -rf ~";
        for (a, b) in [(ruim, "echo 1"), ("echo 1", ruim)] {
            assert!(matches!(
                comparar(None, "bash", a, b).await,
                Err(ErroFerramenta::Negada(_))
            ));
        }
    }
}
