//! 26 — Coordenador em três braços (F39.86): o mesmo pedido, os mesmos tetos, três jeitos de
//! trabalhar: com coordenador e dois cargos, sozinho, e sozinho com continuações. A nota é a
//! fração das chaves certas do bloco `RESPOSTA`; o ganho do coordenador sai com o intervalo de
//! 95% por bootstrap pareado.
//!
//! Sem `ZYLOS_BOT`, um modelo falso neste processo erra de um jeito por braço, para provar que a
//! tabela os separa. Com `ZYLOS_BOT=<nome>`, o modelo real desse bot faz os três. Nota baixa não
//! derruba o exemplo; braço que não rodou, sim.
//!
//! `ZYLOS_BRACOS_TAREFAS=N` fica nas N primeiras tarefas e `ZYLOS_BRACOS_USD` muda o teto de
//! custo por tarefa.
//!
//! `cargo run -p zylos-exemplos --example 26_coordenador_tres_bracos`

use std::collections::BTreeSet;
use std::io::Write;
use std::time::{Duration, Instant};

use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;

const TETO_PASSOS: u64 = 30;
const TETO_TEMPO: Duration = Duration::from_secs(240);
/// Quanto tempo sem novidade encerra o braço do coordenador (fora do tempo medido).
const SOSSEGO: Duration = Duration::from_secs(3);
const MAX_CONTINUACOES: usize = 3;
const CONTINUAR: &str = "Confira o seu trabalho contra o pedido, corrija o que faltar e devolva a resposta final completa.";
const BRACOS: [&str; 3] = ["coordenador", "sozinho", "continuado"];

struct Tarefa {
    nome: &'static str,
    pedido: &'static str,
    partes: &'static [(&'static str, &'static str)],
}

const TAREFAS: [Tarefa; 10] = [
    Tarefa {
        nome: "contas",
        pedido: "Calcule: soma = 12 + 7, mult = 9 * 6, sub = 100 - 45 e div = 84 / 7.",
        partes: &[("soma", "19"), ("mult", "54"), ("sub", "55"), ("div", "12")],
    },
    Tarefa {
        nome: "contagem",
        pedido: "No texto \"O gato preto subiu no telhado. O gato preto dormiu. O cachorro preto correu.\", conte quantas vezes aparece cada palavra: gato, preto, cachorro e telhado.",
        partes: &[("gato", "2"), ("preto", "3"), ("cachorro", "1"), ("telhado", "1")],
    },
    Tarefa {
        nome: "extracao",
        pedido: "Extraia do texto \"Maria, 34 anos, mora em Curitiba, trabalha como professora e ganha R$ 4.500 por mês.\": nome, idade (só o número), cidade, profissao e salario (só algarismos).",
        partes: &[("nome", "Maria"), ("idade", "34"), ("cidade", "Curitiba"), ("profissao", "professora"), ("salario", "4500")],
    },
    Tarefa {
        nome: "ordenacao",
        pedido: "Com os números 42, 7, 19, 3, 88 e 15, dê: crescente (a lista em ordem crescente, separada por vírgula), decrescente (o contrário), menor e maior.",
        partes: &[("crescente", "3,7,15,19,42,88"), ("decrescente", "88,42,19,15,7,3"), ("menor", "3"), ("maior", "88")],
    },
    Tarefa {
        nome: "unidades",
        pedido: "Converta (só o número): km_m = 2 km em metros, kg_g = 3 kg em gramas, h_min = 3 horas em minutos e h_s = 1 hora em segundos.",
        partes: &[("km_m", "2000"), ("kg_g", "3000"), ("h_min", "180"), ("h_s", "3600")],
    },
    Tarefa {
        nome: "descontos",
        pedido: "Compras acima de R$ 100 têm 10% de desconto; até R$ 100, inclusive, não têm. Dê o valor final (só o número) de: v80 (compra de 80), v100 (de 100), v150 (de 150) e v200 (de 200).",
        partes: &[("v80", "80"), ("v100", "100"), ("v150", "135"), ("v200", "180")],
    },
    Tarefa {
        nome: "frete",
        pedido: "O frete é 20, mas é grátis (0) a partir de R$ 150 em compras; para a região norte soma 15 sempre, mesmo grátis. Dê o frete (só o número) de: a (compra de 100, sul), b (150, sul), c (100, norte), d (300, norte) e e (149, sul).",
        partes: &[("a", "20"), ("b", "0"), ("c", "35"), ("d", "15"), ("e", "20")],
    },
    Tarefa {
        nome: "datas",
        pedido: "Em 2026, que não é bissexto, dê a data no formato DD/MM: d1 = 10 dias depois de 25/01, d2 = 1 dia depois de 28/02, d3 = 30 dias depois de 01/04 e d4 = 7 dias antes de 03/06.",
        partes: &[("d1", "04/02"), ("d2", "01/03"), ("d3", "01/05"), ("d4", "27/05")],
    },
    Tarefa {
        nome: "tabela",
        pedido: "Vendas: Ana 3 canetas a 2 reais; Bia 5 cadernos a 10 reais; Ana 1 caderno a 10 reais; Caio 4 canetas a 2 reais. Dê (só o número): total_ana, total_bia, total_caio, cadernos (quantos no total) e canetas (quantas no total).",
        partes: &[("total_ana", "16"), ("total_bia", "50"), ("total_caio", "8"), ("cadernos", "6"), ("canetas", "7")],
    },
    Tarefa {
        nome: "texto",
        pedido: "Com a palavra \"coordenador\", dê: letras (quantas letras), vogais (quantas vogais), primeira (a primeira letra), ultima (a última letra) e invertida (a palavra de trás para a frente).",
        partes: &[("letras", "11"), ("vogais", "5"), ("primeira", "c"), ("ultima", "r"), ("invertida", "rodanedrooc")],
    },
];

impl Tarefa {
    fn texto(&self) -> String {
        let chaves: Vec<String> = self.partes.iter().map(|(k, _)| format!("{k}=")).collect();
        format!(
            "{} Termine com uma linha RESPOSTA e, embaixo, uma linha chave=valor para cada chave: {}",
            self.pedido,
            chaves.join(" ")
        )
    }

    /// O gabarito com as `erradas` primeiras chaves trocadas.
    fn gabarito(&self, erradas: usize) -> String {
        let linhas = self.partes.iter().enumerate();
        let linhas = linhas.map(|(i, (k, v))| format!("{k}={}", if i < erradas { "?" } else { v }));
        format!("RESPOSTA\n{}", linhas.collect::<Vec<_>>().join("\n"))
    }

    /// A fração das chaves certas no último bloco `RESPOSTA`.
    fn nota(&self, texto: &str) -> f64 {
        let igual = |s: &str| s.to_lowercase().replace([' ', '*', '`'], "");
        let bloco = texto.rsplit_once("RESPOSTA").map_or("", |(_, r)| r);
        let certas = self.partes.iter().filter(|(chave, valor)| {
            bloco
                .lines()
                .filter_map(|l| l.split_once('='))
                .any(|(k, v)| igual(k) == *chave && igual(v) == igual(valor))
        });
        certas.count() as f64 / self.partes.len() as f64
    }
}

fn resposta(texto: &str) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": texto}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
    }))
}

/// O modelo falso: acerta tudo na conversa aberta pelo coordenador, erra duas chaves sozinho e
/// uma depois de continuar.
fn responder_falso(c: &Value) -> Json<Value> {
    let msgs = c["messages"].as_array().cloned().unwrap_or_default();
    let do_usuario: Vec<&str> = msgs
        .iter()
        .filter(|m| m["role"] == "user")
        .filter_map(|m| m["content"].as_str())
        .collect();
    let tudo = do_usuario.join("\n");
    let Some(tarefa) = TAREFAS.iter().find(|t| tudo.contains(t.pedido)) else {
        return resposta("ok");
    };
    if tudo.contains("verificador independente") {
        return resposta(r#"{"comprovado": true, "motivo": "confere"}"#);
    }
    if tudo.contains("Você coordena o projeto") {
        if !tudo.contains("Conversas: nenhuma ainda.") {
            return resposta("(sem resposta)");
        }
        if msgs.last().is_some_and(|m| m["role"] == "tool") {
            return resposta("Abri uma conversa para o pedido.");
        }
        let args =
            json!({"titulo": tarefa.nome, "tarefa": format!("DO COORDENADOR {}", tarefa.texto())});
        return Json(json!({
            "choices": [{"message": {"content": null, "tool_calls": [{
                "id": "c1", "type": "function",
                "function": {"name": "projeto__abrir_conversa", "arguments": args.to_string()}
            }]}, "finish_reason": "tool_calls"}],
            "usage": {"prompt_tokens": 100, "completion_tokens": 10}
        }));
    }
    let erradas = match (tudo.contains("DO COORDENADOR"), tudo.contains(CONTINUAR)) {
        (true, _) => 0,
        (false, true) => 1,
        (false, false) => 2,
    };
    resposta(&tarefa.gabarito(erradas))
}

/// A configuração dos bots e o nome do bot dos três braços.
async fn configurar(pasta: &std::path::Path) -> (zylos_pensar::Config, String) {
    if let Some(bot) = std::env::var("ZYLOS_BOT")
        .ok()
        .filter(|b| !b.trim().is_empty())
    {
        println!("(usando o modelo real do bot {bot})");
        return (zylos_pensar::Config::do_ambiente(), bot.trim().to_string());
    }
    let falso = post(|Json(c): Json<Value>| async move { responder_falso(&c) });
    let end = servir(Router::new().route("/v1/chat/completions", falso)).await;
    let provedor = format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n");
    std::fs::write(pasta.join("provedores.toml"), provedor).unwrap();
    std::fs::write(pasta.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let b = pasta.join("bots").join("falso");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(b.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n").unwrap();
    std::fs::write(b.join("ALMA.md"), "Você é um bot de teste.").unwrap();
    let cfg = zylos_pensar::Config {
        pasta_bots: pasta.join("bots"),
        arquivo_chaves: pasta.join(".env"),
        provedores_extra: Some(pasta.join("provedores.toml")),
        tempo_limite: Duration::from_secs(120),
    };
    (cfg, "falso".into())
}

async fn servir(app: Router) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

#[derive(Default)]
struct Gasto {
    usd: f64,
    tokens: u64,
    passos: u64,
}

struct Resultado {
    braco: &'static str,
    nota: f64,
    gasto: Gasto,
    tempo: Duration,
    /// Chegou ao fim antes dos tetos.
    completo: bool,
}

struct Api {
    http: reqwest::Client,
    base: String,
    bot: String,
    teto_usd: f64,
}

impl Api {
    async fn pedir(&self, pedido: reqwest::RequestBuilder) -> Result<Value, String> {
        let r = pedido.send().await.map_err(|e| e.to_string())?;
        let status = r.status();
        let corpo: Value = r.json().await.unwrap_or(Value::Null);
        if !status.is_success() {
            return Err(format!("{status}: {corpo}"));
        }
        Ok(corpo)
    }

    async fn get(&self, caminho: &str) -> Result<Value, String> {
        self.pedir(self.http.get(format!("{}{caminho}", self.base)))
            .await
    }

    async fn post(&self, caminho: &str, corpo: Value) -> Result<Value, String> {
        self.pedir(
            self.http
                .post(format!("{}{caminho}", self.base))
                .json(&corpo),
        )
        .await
    }

    /// Soma o gasto das execuções dadas.
    async fn gasto(&self, ids: &BTreeSet<String>) -> Result<Gasto, String> {
        let mut soma = Gasto::default();
        for id in ids {
            let v = self.get(&format!("/execucoes/{id}")).await?;
            let g = &v["gasto"];
            soma.usd += g["custo_usd"].as_f64().unwrap_or(0.0);
            soma.passos += g["chamadas_modelo"].as_u64().unwrap_or(0);
            for campo in ["tokens_entrada", "tokens_saida"] {
                soma.tokens += g[campo].as_u64().unwrap_or(0);
            }
        }
        Ok(soma)
    }

    /// Passou de algum teto: o braço para e vale o que entregou.
    fn estourou(&self, g: &Gasto, inicio: Instant) -> bool {
        g.usd > self.teto_usd || g.passos > TETO_PASSOS || inicio.elapsed() > TETO_TEMPO
    }

    async fn execucoes(&self) -> Result<BTreeSet<String>, String> {
        let v = self.get("/execucoes").await?;
        let lista = v["execucoes"]
            .as_array()
            .ok_or("lista de execuções sem `execucoes`")?;
        Ok(lista.iter().map(|e| txt(&e["id"])).collect())
    }

    /// O mesmo bot sem coordenador, com até `continuacoes` pedidos de conferência.
    async fn sozinho(&self, tarefa: &Tarefa, continuacoes: usize) -> Result<Resultado, String> {
        let inicio = Instant::now();
        let mut ids = BTreeSet::new();
        let mut historico = Vec::new();
        let mut pedido = tarefa.texto();
        let mut texto = String::new();
        let mut completo = false;
        'voltas: for _ in 0..=continuacoes {
            let corpo = json!({"tarefa": pedido, "historico": historico, "temporaria": true});
            let r = self
                .post(&format!("/bots/{}/executar", self.bot), corpo)
                .await?;
            let id = txt(&r["execucao_id"]);
            ids.insert(id.clone());
            let novo = loop {
                let v = self.get(&format!("/execucoes/{id}")).await?;
                if terminou(&v["estado"]) {
                    completo = v["estado"] == "concluida";
                    break txt(&v["resposta"]);
                }
                if self.estourou(&self.gasto(&ids).await?, inicio) {
                    self.post(&format!("/execucoes/{id}/cancelar"), json!({}))
                        .await?;
                    break 'voltas;
                }
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let parou_de_mudar = novo == texto;
            historico.push(json!({"papel": "usuario", "texto": pedido}));
            historico.push(json!({"papel": "assistente", "texto": novo}));
            texto = novo;
            pedido = CONTINUAR.to_string();
            if !completo || parou_de_mudar || self.estourou(&self.gasto(&ids).await?, inicio) {
                break;
            }
        }
        Ok(Resultado {
            braco: if continuacoes == 0 {
                "sozinho"
            } else {
                "continuado"
            },
            nota: tarefa.nota(&texto),
            gasto: self.gasto(&ids).await?,
            tempo: inicio.elapsed(),
            completo,
        })
    }

    /// Um projeto novo por tarefa: coordenador e dois cargos, pelo chat do projeto.
    async fn coordenador(&self, tarefa: &Tarefa) -> Result<Resultado, String> {
        let bot = &self.bot;
        let projeto = format!("bracos-{}", tarefa.nome);
        let mut toml = format!("nome = \"{projeto}\"\nmissao = \"Resolver o pedido com respostas certas\"\ninstrucoes = \"Responda em português.\"\n\n[[cargos]]\nid = \"coordenador\"\ntitulo = \"Coordenador\"\nbot = \"{bot}\"\n");
        for (id, titulo) in [("redator", "Redator"), ("conferente", "Conferente")] {
            toml.push_str(&format!("\n[[cargos]]\nid = \"{id}\"\ntitulo = \"{titulo}\"\nbot = \"{bot}\"\nchefe = \"coordenador\"\n"));
        }
        self.post("/empresas", json!({"toml": toml})).await?;
        let antes = self.execucoes().await?;
        let inicio = Instant::now();
        let mut quieto: Option<(Instant, usize)> = None;
        let pedido = json!({"texto": tarefa.texto()});
        self.post(&format!("/projetos/{projeto}/chat"), pedido)
            .await?;
        loop {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let ids: BTreeSet<String> = &self.execucoes().await? - &antes;
            let chat = self
                .get(&format!("/projetos/{projeto}/chat?conversa=principal"))
                .await?;
            let ditas = chat["mensagens"].as_array().cloned().unwrap_or_default();
            let mut textos: Vec<String> = ditas
                .iter()
                .filter(|m| m["autor"]["tipo"] == "coordenador")
                .map(|m| txt(&m["texto"]))
                .collect();
            let mut paradas = 0;
            for id in &ids {
                let v = self.get(&format!("/execucoes/{id}")).await?;
                paradas += usize::from(terminou(&v["estado"]));
                textos.insert(0, txt(&v["resposta"]));
            }
            let gasto = self.gasto(&ids).await?;
            // A última palavra do coordenador vale mais que o texto das conversas.
            let texto = textos.iter().rfind(|t| t.contains("RESPOSTA"));
            // Entre uma conversa terminar e o coordenador acordar, tudo parece parado:
            // só acaba depois de um tempo sem execução nem mensagem nova.
            let parado = !ids.is_empty() && paradas == ids.len() && texto.is_some();
            quieto = match quieto {
                _ if !parado => None,
                Some((desde, n)) if n == textos.len() => Some((desde, n)),
                _ => Some((Instant::now(), textos.len())),
            };
            let fim = quieto.filter(|(desde, _)| desde.elapsed() >= SOSSEGO);
            let acabou = fim.is_some();
            if acabou || self.estourou(&gasto, inicio) {
                return Ok(Resultado {
                    braco: "coordenador",
                    nota: texto.map_or(0.0, |t| tarefa.nota(t)),
                    gasto,
                    tempo: fim.map_or_else(|| inicio.elapsed(), |(desde, _)| desde - inicio),
                    completo: acabou,
                });
            }
        }
    }
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn terminou(estado: &Value) -> bool {
    !matches!(estado.as_str(), Some("pendente" | "rodando"))
}

/// Média da diferença `a - b` e o intervalo de 95%, reamostrando os pares com semente fixa.
fn ganho(a: &[f64], b: &[f64]) -> (f64, f64, f64) {
    let dif: Vec<f64> = a.iter().zip(b).map(|(a, b)| a - b).collect();
    let n = dif.len();
    let mut semente = 0x9E37_79B9_7F4A_7C15_u64;
    let mut medias: Vec<f64> = (0..1000)
        .map(|_| {
            let soma: f64 = (0..n)
                .map(|_| {
                    semente ^= semente << 13;
                    semente ^= semente >> 7;
                    semente ^= semente << 17;
                    dif[(semente % n as u64) as usize]
                })
                .sum();
            soma / n as f64
        })
        .collect();
    medias.sort_by(f64::total_cmp);
    (dif.iter().sum::<f64>() / n as f64, medias[25], medias[974])
}

/// A tabela por braço e o ganho do coordenador sobre os outros dois.
fn relatorio(resultados: &[Resultado]) -> String {
    let do_braco = |b| resultados.iter().filter(move |r| r.braco == b);
    let notas = |b| do_braco(b).map(|r| r.nota).collect::<Vec<f64>>();
    let mut t = String::from("| braço | nota média | tarefas completas | custo US$ | tokens | tempo mediano (s) |\n|---|---|---|---|---|---|\n");
    for b in BRACOS {
        let n = notas(b);
        let mut tempos: Vec<Duration> = do_braco(b).map(|r| r.tempo).collect();
        tempos.sort();
        t.push_str(&format!(
            "| {b} | {:.3} | {}/{} | {:.4} | {} | {:.1} |\n",
            n.iter().sum::<f64>() / n.len() as f64,
            do_braco(b).filter(|r| r.completo).count(),
            n.len(),
            do_braco(b).map(|r| r.gasto.usd).sum::<f64>(),
            do_braco(b).map(|r| r.gasto.tokens).sum::<u64>(),
            tempos[tempos.len() / 2].as_secs_f64(),
        ));
    }
    for outro in &BRACOS[1..] {
        let (media, de, ate) = ganho(&notas(BRACOS[0]), &notas(outro));
        let fim = if de <= 0.0 && ate >= 0.0 {
            ": a amostra não separa os braços"
        } else {
            ""
        };
        t.push_str(&format!(
            "\nGanho do coordenador sobre {outro}: {media:+.3} (de {de:+.3} a {ate:+.3}){fim}\n"
        ));
    }
    t
}

#[tokio::main]
async fn main() {
    let numero = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let pasta = tempfile::tempdir().unwrap();
    let (cfg, bot) = configurar(pasta.path()).await;
    let st = ExecucoesState::novo(cfg, Precos::do_ambiente(), Registro::com_nativas())
        .com_espacos(pasta.path().join("espacos"))
        .com_empresas(pasta.path().join("empresas"));
    let rotas = create_execucoes_router(st).layer(axum::middleware::from_fn(
        zylos_gateway::identidade::modo_local,
    ));
    let api = Api {
        http: reqwest::Client::new(),
        base: servir(Router::new().nest("/api/v1", rotas)).await + "/api/v1",
        bot,
        teto_usd: numero("ZYLOS_BRACOS_USD").unwrap_or(0.15),
    };

    let quantas = numero("ZYLOS_BRACOS_TAREFAS").map_or(TAREFAS.len(), |n| n as usize);
    let mut resultados = Vec::new();
    for tarefa in TAREFAS.iter().take(quantas.max(1)) {
        for r in [
            api.coordenador(tarefa).await,
            api.sozinho(tarefa, 0).await,
            api.sozinho(tarefa, MAX_CONTINUACOES).await,
        ] {
            let r = r.unwrap_or_else(|e| {
                eprintln!("FALHOU {}: um braço não rodou: {e}", tarefa.nome);
                std::process::exit(1);
            });
            println!(
                "{} {}: nota {:.2}, US$ {:.4}, {} tokens, {} passos, {:.1} s{}",
                tarefa.nome,
                r.braco,
                r.nota,
                r.gasto.usd,
                r.gasto.tokens,
                r.gasto.passos,
                r.tempo.as_secs_f64(),
                if r.completo { "" } else { " (parou no teto)" }
            );
            resultados.push(r);
        }
    }
    let t = relatorio(&resultados);
    println!("\n{t}");
    for destino in ["GITHUB_STEP_SUMMARY", "ZYLOS_BRACOS_SAIDA"] {
        let Ok(arquivo) = std::env::var(destino) else {
            continue;
        };
        let aberto = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&arquivo);
        if let Err(e) = aberto.and_then(|mut f| writeln!(f, "{t}")) {
            eprintln!("não gravei a tabela em {destino}: {e}");
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nota_e_a_fracao_das_chaves_certas_do_ultimo_bloco() {
        for t in &TAREFAS {
            assert_eq!(t.nota(&t.gabarito(0)), 1.0, "{}", t.nome);
            assert_eq!(t.nota(&t.gabarito(t.partes.len())), 0.0, "{}", t.nome);
        }
        let contas = &TAREFAS[0];
        assert_eq!(
            contas.nota("RESPOSTA\nsoma=1\n**RESPOSTA**\n Soma = 19\n`mult`=54"),
            0.5
        );
        assert_eq!(contas.nota("soma=19"), 0.0);
    }

    #[test]
    fn gabaritos_batem_com_a_conta() {
        let esperado = |nome: &str, chave: &str| {
            let t = TAREFAS.iter().find(|t| t.nome == nome).unwrap();
            t.partes.iter().find(|(k, _)| *k == chave).unwrap().1
        };
        let dia = |m, d| chrono::NaiveDate::from_ymd_opt(2026, m, d).unwrap();
        let mais = |data: chrono::NaiveDate, n| {
            (data + chrono::Duration::days(n))
                .format("%d/%m")
                .to_string()
        };
        assert_eq!(mais(dia(1, 25), 10), esperado("datas", "d1"));
        assert_eq!(mais(dia(2, 28), 1), esperado("datas", "d2"));
        assert_eq!(mais(dia(4, 1), 30), esperado("datas", "d3"));
        assert_eq!(mais(dia(6, 3), -7), esperado("datas", "d4"));
        let palavra = "coordenador";
        assert_eq!(palavra.len().to_string(), esperado("texto", "letras"));
        assert_eq!(
            palavra
                .matches(['a', 'e', 'i', 'o', 'u'])
                .count()
                .to_string(),
            esperado("texto", "vogais")
        );
        assert_eq!(
            palavra.chars().rev().collect::<String>(),
            esperado("texto", "invertida")
        );
        let contagem = TAREFAS.iter().find(|t| t.nome == "contagem").unwrap();
        let texto = contagem.pedido.split('"').nth(1).unwrap();
        for (p, n) in contagem.partes {
            assert_eq!(texto.matches(p).count().to_string(), *n, "{p}");
        }
    }

    #[test]
    fn ganho_separa_so_quando_a_diferenca_e_firme() {
        let (media, de, _) = ganho(&[1.0, 0.9, 1.0, 0.8], &[0.5, 0.5, 0.4, 0.5]);
        assert!(media > 0.4 && de > 0.0);
        let (_, de, ate) = ganho(&[1.0, 0.0, 1.0, 0.0], &[0.0, 1.0, 0.0, 1.0]);
        assert!(de < 0.0 && ate > 0.0);
    }
}
