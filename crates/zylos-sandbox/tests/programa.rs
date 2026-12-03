//! Code mode (F30): programas em JavaScript e Python chamando ferramentas pela ponte.
//!
//! Usa os runtimes WASM (baixados para `target/tmp/zylos-runtimes` na primeira vez, ou
//! `ZYLOS_RUNTIMES_DIR`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_sandbox::executor::Linguagem;
use zylos_sandbox::executor_wasm::OpcoesWasm;
use zylos_sandbox::programa::{
    executar_programa, LimitesPrograma, PedidoPrograma, Ponte, ResultadoPrograma,
};

fn pasta_runtimes() -> std::path::PathBuf {
    std::env::var_os("ZYLOS_RUNTIMES_DIR")
        .map(Into::into)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("zylos-runtimes"))
}

/// Ferramentas falsas: `mat.somar`, `web.ler` (texto grande), `falha.sempre`, `lento.dormir`.
#[derive(Default)]
struct Falsa {
    agora: AtomicUsize,
    pico: AtomicUsize,
    nomes: Mutex<Vec<String>>,
}

#[async_trait]
impl Ponte for Falsa {
    async fn chamar(&self, nome: &str, a: Value) -> Result<Value, String> {
        self.nomes.lock().unwrap().push(nome.to_string());
        let n = self.agora.fetch_add(1, Ordering::SeqCst) + 1;
        self.pico.fetch_max(n, Ordering::SeqCst);
        let r = match nome {
            "mat.somar" => Ok(json!(
                a["a"].as_f64().unwrap_or(0.0) + a["b"].as_f64().unwrap_or(0.0)
            )),
            "web.ler" => {
                tokio::time::sleep(Duration::from_millis(100)).await;
                let url = a["url"].as_str().unwrap_or("");
                Ok(
                    json!({"url": url, "texto": format!("{} preço: {}", "lorem ipsum ".repeat(2000), url.len())}),
                )
            }
            "lento.dormir" => {
                tokio::time::sleep(Duration::from_millis(a["ms"].as_u64().unwrap_or(0))).await;
                Ok(json!("acordei"))
            }
            "mcp.github.create_issue" => Ok(json!({"numero": 7, "titulo": a["title"]})),
            _ => Err(format!("ferramenta {nome} falhou de propósito")),
        };
        self.agora.fetch_sub(1, Ordering::SeqCst);
        r
    }
}

async fn rodar(
    l: Linguagem,
    codigo: &str,
    lim: LimitesPrograma,
) -> (ResultadoPrograma, Arc<Falsa>) {
    let ponte = Arc::new(Falsa::default());
    let pasta = tempfile::tempdir().unwrap();
    let r = executar_programa(
        &OpcoesWasm::em(pasta_runtimes()),
        PedidoPrograma {
            linguagem: l,
            codigo: codigo.into(),
            pasta_trabalho: pasta.path().to_path_buf(),
            limites: lim,
        },
        ponte.clone(),
    )
    .await
    .expect("programa rodou");
    // A pasta de trabalho fica limpa (só a .zylos vazia).
    let sobrou: Vec<_> = std::fs::read_dir(pasta.path().join(".zylos"))
        .unwrap()
        .collect();
    assert!(sobrou.is_empty(), "sobrou arquivo do programa: {sobrou:?}");
    (r, ponte)
}

fn lim() -> LimitesPrograma {
    LimitesPrograma::default()
}

#[tokio::test(flavor = "multi_thread")]
async fn js_chama_ferramenta_e_devolve_so_o_resultado() {
    let (r, p) = rodar(
        Linguagem::Javascript,
        r#"
const s = await zylos.mat.somar({ a: 2, b: 40 });
console.log("parcial", s);
const pag = await zylos.web.ler({ url: "https://exemplo.com/abc" });
return { soma: s, tamanho: pag.texto.length, preco: pag.texto.match(/preço: (\d+)/)[1] };
"#,
        lim(),
    )
    .await;
    assert!(r.ok(), "{r:?}");
    assert_eq!(r.valor.as_ref().unwrap()["soma"].as_f64(), Some(42.0));
    assert_eq!(r.valor.as_ref().unwrap()["preco"], json!("23"));
    assert!(r.valor.as_ref().unwrap()["tamanho"].as_u64().unwrap() > 20_000);
    assert_eq!(r.saida.trim(), "parcial 42");
    assert_eq!(r.chamadas.len(), 2);
    assert_eq!(*p.nomes.lock().unwrap(), vec!["mat.somar", "web.ler"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn js_promise_all_vai_em_lote_paralelo() {
    let (r, p) = rodar(
        Linguagem::Javascript,
        r#"
const urls = [1,2,3,4,5,6].map(i => "https://x/" + i);
const pags = await Promise.all(urls.map(url => zylos.web.ler({ url })));
const via = await zylos.paralelo([() => zylos.mat.somar({a: 1, b: 1}), zylos.mat.somar({a: 2, b: 2})]);
return { n: pags.length, via };
"#,
        lim(),
    )
    .await;
    assert!(r.ok(), "{r:?}");
    assert_eq!(r.valor.as_ref().unwrap()["n"], json!(6));
    assert_eq!(r.valor.as_ref().unwrap()["via"], json!([2, 4]));
    assert!(
        p.pico.load(Ordering::SeqCst) >= 4,
        "as leituras não rodaram em paralelo"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn js_erro_de_ferramenta_vira_excecao() {
    let (r, _) = rodar(
        Linguagem::Javascript,
        r#"
let pego = null;
try { await zylos.falha.sempre({}); } catch (e) { pego = e.name + "|" + e.ferramenta; }
const gh = await zylos.mcp.github.create_issue({ title: "oi" });
if (pego) await zylos.outra.quebrada();
return pego;
"#,
        lim(),
    )
    .await;
    let e = r.erro.as_ref().expect("erro não tratado chega ao host");
    assert_eq!(e.nome, "ErroFerramenta");
    assert!(e.mensagem.contains("outra.quebrada"), "{e:?}");
    assert!(
        e.pilha.contains("programa.js:5"),
        "linha errada na pilha: {}",
        e.pilha
    );
    assert_eq!(r.chamadas.iter().filter(|c| !c.ok).count(), 2);
    assert!(r.valor.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn js_erro_de_sintaxe_explica() {
    let (r, _) = rodar(Linguagem::Javascript, "return (;", lim()).await;
    assert!(!r.ok());
    assert!(r.erros.contains("SyntaxError") || r.erro.is_some(), "{r:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn python_chama_em_serie_e_em_paralelo() {
    let (r, p) = rodar(
        Linguagem::Python,
        r#"
s = zylos.mat.somar(a=2, b=40)
print("parcial", s)
pags = zylos.paralelo([zylos.web.ler.pedido(url=f"https://x/{i}") for i in range(6)])
try:
    zylos.falha.sempre()
except ErroFerramenta as e:
    pego = e.ferramenta
resultado = {"soma": s, "n": len(pags), "pego": pego, "gh": zylos.mcp.github.create_issue({"title": "oi"})["numero"]}
"#,
        lim(),
    )
    .await;
    assert!(r.ok(), "{r:?}");
    let v = r.valor.unwrap();
    assert_eq!(v["soma"], json!(42.0));
    assert_eq!(v["n"], json!(6));
    assert_eq!(v["pego"], json!("falha.sempre"));
    assert_eq!(v["gh"], json!(7));
    assert_eq!(r.saida.trim(), "parcial 42.0");
    assert!(p.pico.load(Ordering::SeqCst) >= 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn python_excecao_volta_com_a_linha() {
    let (r, _) = rodar(Linguagem::Python, "x = 1\ny = x / 0\n", lim()).await;
    let e = r.erro.expect("erro");
    assert_eq!(e.nome, "ZeroDivisionError");
    assert!(e.pilha.contains("programa.py\", line 2"), "{}", e.pilha);
    assert!(!e.pilha.contains("<string>"));
}

#[tokio::test(flavor = "multi_thread")]
async fn limite_de_chamadas() {
    let l = LimitesPrograma {
        max_chamadas: 3,
        ..lim()
    };
    let (r, p) = rodar(
        Linguagem::Javascript,
        r#"
const r = await Promise.allSettled([1,2,3,4,5].map(i => zylos.mat.somar({a: i, b: 0})));
return r.map(x => x.status);
"#,
        l,
    )
    .await;
    assert_eq!(
        r.valor.unwrap(),
        json!([
            "fulfilled",
            "fulfilled",
            "fulfilled",
            "rejected",
            "rejected"
        ])
    );
    assert_eq!(p.nomes.lock().unwrap().len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn tempo_das_ferramentas_nao_conta_mas_laco_infinito_morre() {
    // Ferramenta de 1,5 s com o programa limitado a 1 s: termina.
    let l = LimitesPrograma {
        tempo: Duration::from_secs(1),
        ..lim()
    };
    let (r, _) = rodar(
        Linguagem::Javascript,
        "return await zylos.lento.dormir({ ms: 1500 });",
        l.clone(),
    )
    .await;
    assert_eq!(r.valor, Some(json!("acordei")), "{r:?}");
    assert!(r.ferramentas_ms >= 1400);

    let (r, _) = rodar(Linguagem::Javascript, "for(;;){}", l.clone()).await;
    assert!(r.morto, "{r:?}");

    let (r, _) = rodar(Linguagem::Python, "while True:\n    pass\n", l).await;
    assert!(r.morto, "{r:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn tempo_total_corta_ferramenta_lenta() {
    let l = LimitesPrograma {
        tempo_total: Duration::from_secs(1),
        ..lim()
    };
    let (r, _) = rodar(
        Linguagem::Javascript,
        "return await zylos.lento.dormir({ ms: 10000 });",
        l,
    )
    .await;
    assert!(!r.ok());
    assert!(r.duracao_ms < 5000, "{r:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn saida_impressa_e_cortada() {
    let l = LimitesPrograma {
        max_saida: 1000,
        ..lim()
    };
    let (r, _) = rodar(
        Linguagem::Javascript,
        "for (let i = 0; i < 500; i++) console.log('linha ' + i); return 1;",
        l,
    )
    .await;
    assert!(r.ok());
    assert!(r.saida_cortada);
    assert!(r.saida.len() <= 1000);
}
