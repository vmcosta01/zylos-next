//! `/api/v1/cerebro/ficha` (F89.10) em três casos fictícios: tudo bate com a base.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::{Extension, Router};
use chrono::{Days, Local, NaiveDate};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Nova};
use zylos_ferramentas::Registro;
use zylos_gateway::busca_conversas::BuscaConversas;
use zylos_gateway::cerebro_ficha::{rotas, Fichario};
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_gateway::identidade::{Identidade, Papel};
use zylos_gateway::precos::Precos;
use zylos_gateway::threads_api::ThreadsStore;
use zylos_juridico::caso::{Caso, Lote};
use zylos_juridico::cnj;
use zylos_pensar::Config;

fn numero(sequencial: u32) -> String {
    let s = format!("{sequencial:07}");
    let dv = cnj::digito(&s, "2026", 8, "08", "0001").unwrap();
    format!("{s}-{dv}.2026.8.08.0001")
}

fn digitos(numero: &str) -> String {
    numero.chars().filter(char::is_ascii_digit).collect()
}

fn hoje() -> NaiveDate {
    Local::now().date_naive()
}

fn daqui_a(dias: u64) -> String {
    hoje()
        .checked_add_days(Days::new(dias))
        .unwrap()
        .to_string()
}

fn gravar(caminho: &Path, v: &Value) {
    std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
    std::fs::write(caminho, v.to_string()).unwrap();
}

/// Um processo como o leitor do PJe guarda. `guardadas`: (id, texto de cada página).
fn no_pje(casa: &Path, numero: &str, sigilo: u8, processo: Value, guardadas: &[(&str, &[&str])]) {
    let pasta = casa
        .join("pje/local/processos")
        .join(digitos(numero))
        .join("1g");
    let mut p = json!({
        "numero": digitos(numero), "classe": 7, "orgao": "1ª Vara Cível de Exemplo",
        "ajuizamento": "2026-01-10T10:00:00", "nivel_sigilo": sigilo,
        "partes": [], "movimentos": [], "documentos": [],
    });
    for (campo, valor) in processo.as_object().unwrap() {
        p[campo] = valor.clone();
    }
    gravar(&pasta.join("processo.json"), &p);
    let entradas: Vec<Value> = guardadas
        .iter()
        .map(|(id, paginas)| {
            gravar(&pasta.join(format!("{id}.paginas.json")), &json!(paginas));
            std::fs::write(pasta.join(format!("{id}.pdf")), format!("%PDF {id}")).unwrap();
            json!({
                "id": id, "descricao": null, "data": null, "arquivo": format!("{id}.pdf"),
                "sha256": id, "paginas": paginas.len(), "paginado": true,
                "sem_texto": paginas.iter().filter(|p| p.is_empty()).count(),
            })
        })
        .collect();
    gravar(&pasta.join("indice.json"), &json!({ "entradas": entradas }));
}

fn parte(polo: &str, nome: &str) -> Value {
    json!({"polo": polo, "nome": nome, "advogados": []})
}

fn documento(id: &str, descricao: &str, data: &str) -> Value {
    json!({"id": id, "descricao": descricao, "data": data, "mimetype": "application/pdf", "nivel_sigilo": 0})
}

fn movimento(data: &str, descricao: &str) -> Value {
    json!({"data": data, "codigo": null, "descricao": descricao})
}

fn publicacao(id: &str, processo: &str, texto: &str, conferido: Option<&str>) -> Value {
    json!({
        "id": id, "origem": "djen", "processo": processo, "tribunal": "TJES",
        "orgao": "1ª Vara Cível de Exemplo", "classe": "Procedimento Comum Cível",
        "titulo": "Intimação", "nome": "Despacho", "texto": texto, "link": null,
        "data": hoje(), "hash": null, "id_djen": null, "cancelada": false,
        "chegou_em": chrono::Utc::now(), "visto": conferido.is_some(),
        "conferido": conferido.map(|v| json!({"vencimento": v, "por": "local", "em": chrono::Utc::now()})),
        "concluido_em": null,
    })
}

struct Cena {
    pasta: tempfile::TempDir,
    fichario: Fichario,
}

impl Cena {
    fn nova() -> Self {
        let pasta = tempfile::tempdir().unwrap();
        let d = pasta.path();
        let cfg = Config {
            pasta_bots: d.join("bots"),
            arquivo_chaves: d.join(".env"),
            provedores_extra: None,
            tempo_limite: Duration::from_secs(5),
        };
        let precos = Precos::de_json("{\"modelos\":{}}").unwrap();
        let execucoes = ExecucoesState::novo(cfg, precos, Registro::novo())
            .com_espacos(d.join("espacos"))
            .com_rastreios(d.join("rastreios"), true)
            .com_empresas(d.join("empresas"))
            .com_cadernos(d.join("cerebro"));
        let fichario = Fichario {
            execucoes,
            threads: ThreadsStore::open(":memory:").unwrap(),
            busca: BuscaConversas::open(":memory:").unwrap(),
            casa: d.to_path_buf(),
            ambiente: Arc::new(|_| None),
        };
        Self { pasta, fichario }
    }

    fn casa(&self) -> &Path {
        self.pasta.path()
    }

    fn pagina(&self, tipo: Tipo, cliente: Option<&str>, titulo: &str, corpo: &str) -> String {
        let cadernos = &self.fichario.execucoes.areas.cadernos;
        let nova = Nova {
            autor: Autor::Zylos,
            tipo,
            cliente,
            caderno: "",
            titulo,
            corpo,
        };
        cadernos
            .do_tenant(zylos_agente::TENANT_LOCAL)
            .unwrap()
            .criar(&nova)
            .unwrap()
            .id
    }

    /// Os registros do painel do dia e a última movimentação de cada processo deles.
    fn painel(&self, registros: Vec<Value>) {
        let pasta = self.casa().join("painel-dia/local");
        let processos: serde_json::Map<String, Value> = registros
            .iter()
            .map(|r| {
                let v = json!({"tribunal": "TJES", "ultima": hoje(), "baixado": false, "ignorado": false});
                (r["processo"].as_str().unwrap().to_string(), v)
            })
            .collect();
        gravar(&pasta.join("registros.json"), &json!(registros));
        gravar(&pasta.join("processos.json"), &json!(processos));
    }

    async fn bruto(&self, papel: Papel, uri: &str) -> (StatusCode, Vec<u8>) {
        let quem = Identidade {
            papeis: vec![papel],
            ..Identidade::local()
        };
        let app: Router = rotas(self.fichario.clone()).layer(Extension(quem));
        let pedido = Request::get(uri).body(Body::empty()).unwrap();
        let r = app.oneshot(pedido).await.unwrap();
        let status = r.status();
        let corpo = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
        (status, corpo.to_vec())
    }

    async fn ler(&self, uri: &str) -> Value {
        let (status, corpo) = self.bruto(Papel::DonoTenant, uri).await;
        let v = serde_json::from_slice(&corpo).unwrap_or(Value::Null);
        assert_eq!(status, StatusCode::OK, "{uri}: {v}");
        v
    }
}

/// Os `que` de `falta`, com a quantidade de cada um.
fn falta(ficha: &Value) -> Vec<(String, u64)> {
    let itens = ficha["falta"].as_array().unwrap().iter();
    itens
        .map(|f| {
            let que = f["situacao"].as_str().or(f["que"].as_str()).unwrap();
            (que.to_string(), f["n"].as_u64().unwrap_or(1))
        })
        .collect()
}

fn pares(v: &[(&str, u64)]) -> Vec<(String, u64)> {
    v.iter().map(|(q, n)| (q.to_string(), *n)).collect()
}

#[tokio::test]
async fn caso_1_processo_lido_com_prazo_conferido_e_sugerido() {
    let cena = Cena::nova();
    let n = numero(1);
    no_pje(
        cena.casa(),
        &n,
        0,
        json!({
            "partes": [parte("AT", "Ana Exemplo"), parte("PA", "Loja Modelo Ltda")],
            "movimentos": [
                movimento("2026-01-10T10:00:00", "Distribuído por sorteio"),
                movimento("2026-05-04T15:00:00", "Julgado procedente o pedido"),
                movimento("2026-05-20T09:00:00", "Juntada de petição de apelação"),
            ],
            "documentos": [
                documento("101", "Petição inicial", "2026-01-10T10:00:00"),
                documento("102", "Sentença", "2026-05-04T15:00:00"),
                documento("103", "Contestação", "2026-03-01T10:00:00"),
                documento("104", "Mandado de intimação", "2026-02-01T10:00:00"),
                documento("105", "Laudo", "2026-04-01T10:00:00"),
            ],
        }),
        &[
            ("101", &["Dos fatos."]),
            ("102", &["Vistos.", "Julgo procedente."]),
            ("105", &["", "Conclusão."]),
        ],
    );
    let vencimento = daqui_a(9);
    cena.painel(vec![
        publicacao("a", &n, "Despacho.", Some(&vencimento)),
        publicacao(
            "b",
            &n,
            "Manifeste-se o autor no prazo de 15 (quinze) dias.",
            None,
        ),
        publicacao(
            "c",
            &numero(9),
            "Manifeste-se no prazo de 5 (cinco) dias.",
            None,
        ),
    ]);
    let id = cena.pagina(Tipo::Processo, Some("Ana Exemplo"), &n, "");

    let v = cena.ler(&format!("/cerebro/ficha?pagina={id}")).await;
    assert_eq!(v["fichas"].as_array().unwrap().len(), 1, "{v}");
    let f = &v["fichas"][0];
    assert_eq!(f["processo"], n);
    assert_eq!(f["tribunal"], "TJES");
    assert_eq!(f["leitura"], "lido");
    assert_eq!(f["pelo_nome"], false);
    assert_eq!(f["pagina"]["id"], id);
    let g = &f["graus"][0];
    assert_eq!(g["orgao"], "1ª Vara Cível de Exemplo");
    assert_eq!(g["partes"][0]["nome"], "Ana Exemplo");
    assert_eq!(g["partes"][1]["polo"], "PA");
    assert_eq!(
        g["fase"],
        json!({"nome": "sentenciado", "movimento": "Julgado procedente o pedido", "data": "2026-05-04T15:00:00", "peca": "102"})
    );
    let pecas = g["pecas"].as_array().unwrap().iter();
    let pecas: Vec<_> = pecas
        .map(|p| (p["id"].as_str().unwrap(), p["situacao"].as_str().unwrap()))
        .collect();
    assert_eq!(
        pecas,
        [
            ("102", "guardada"),
            ("105", "sem_texto"),
            ("103", "falta_baixar"),
            ("104", "so_no_pje"),
            ("101", "guardada"),
        ]
    );
    // O conferido e o sugerido não se misturam, e o do outro processo não aparece.
    assert_eq!(f["conferidos"].as_array().unwrap().len(), 1);
    assert_eq!(f["conferidos"][0]["data"], vencimento.as_str());
    assert_eq!(f["sugeridos"].as_array().unwrap().len(), 1, "{f}");
    assert_eq!(f["sugeridos"][0]["item"]["id"], "b");
    assert_eq!(
        falta(f),
        pares(&[
            ("conferir_prazos", 1),
            ("so_no_pje", 1),
            ("falta_baixar", 1),
            ("sem_texto", 1),
        ])
    );

    // Cada linha abre a peça: o texto lido e o arquivo do tribunal.
    let peca = format!("/cerebro/ficha/peca?processo={n}&grau=1&id=102");
    let v = cena.ler(&peca).await;
    assert_eq!(v["paginas"], json!(["Vistos.", "Julgo procedente."]));
    let (_, arquivo) = cena
        .bruto(Papel::DonoTenant, &format!("{peca}&original=true"))
        .await;
    assert_eq!(arquivo, b"%PDF 102");
    let (status, _) = cena
        .bruto(Papel::DonoTenant, &peca.replace("102", "103"))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn caso_2_cliente_com_caso_conversa_e_processo_achado_pelo_nome() {
    let cena = Cena::nova();
    let (com_pagina, pelo_nome, so_no_diario, alheio) =
        (numero(1), numero(2), numero(3), numero(4));
    let partes = |nome| json!({"partes": [parte("AT", nome)]});
    no_pje(cena.casa(), &pelo_nome, 0, partes("BRUNO EXEMPLO"), &[]);
    no_pje(cena.casa(), &alheio, 0, partes("Bruno Exemplo Filho"), &[]);
    cena.painel(vec![publicacao(
        "a",
        &so_no_diario,
        "Ciência às partes.",
        None,
    )]);
    let cliente = Some("Bruno Exemplo");
    let id = cena.pagina(Tipo::Cliente, cliente, "Bruno Exemplo", "");
    cena.pagina(Tipo::Processo, cliente, &com_pagina, "");
    cena.pagina(
        Tipo::Nota,
        cliente,
        &format!("Audiência {so_no_diario}"),
        "",
    );
    cena.pagina(Tipo::Processo, Some("Carla Exemplo"), &alheio, "");

    let banco = cena.casa().join("espacos/exec-1/caso.db");
    std::fs::create_dir_all(banco.parent().unwrap()).unwrap();
    let mut caso = Caso::abrir(&banco).unwrap();
    caso.adicionar_chave("valor", "valor do contrato").unwrap();
    let lote = |fonte: &str, pessoa: &str, valor: &str, trecho: &str| -> Lote {
        serde_json::from_value(json!({
            "fonte": {"id": fonte, "descricao": format!("{fonte} de {com_pagina}"), "data": "2026-02-01"},
            "pessoas": [{"id": pessoa, "nome": pessoa}],
            "declaracoes": [{"id": fonte, "pessoa_id": pessoa, "chave": "valor", "valor": valor, "trecho": trecho, "pagina": 3}],
        }))
        .unwrap()
    };
    caso.ingerir(&lote(
        "inicial",
        "Bruno",
        "R$ 1.000,00",
        "paguei R$ 1.000,00",
    ))
    .unwrap();
    caso.ingerir(&lote(
        "contestação",
        "Loja",
        "R$ 500,00",
        "recebeu R$ 500,00",
    ))
    .unwrap();
    drop(caso);

    let quem = Identidade::local();
    let threads = &cena.fichario.threads;
    let t = threads.create(&quem, "Ligação", "bot").unwrap();
    threads
        .add_message(&quem, &t.id, "user", &format!("Veja o {com_pagina} hoje."))
        .unwrap();
    let outra = threads.create(&quem, "Outra", "bot").unwrap();
    threads
        .add_message(&quem, &outra.id, "user", &format!("E o {alheio}?"))
        .unwrap();

    let v = cena.ler(&format!("/cerebro/ficha?pagina={id}")).await;
    assert_eq!(v["cliente"], "Bruno Exemplo");
    let fichas = v["fichas"].as_array().unwrap();
    let mut achados: Vec<_> = fichas
        .iter()
        .map(|f| (f["processo"].as_str().unwrap(), f["pelo_nome"] == true))
        .collect();
    achados.sort_unstable();
    assert_eq!(
        achados,
        [
            (com_pagina.as_str(), false),
            (pelo_nome.as_str(), true),
            (so_no_diario.as_str(), false),
        ]
    );
    let ficha = |n: &str| fichas.iter().find(|f| f["processo"] == n).unwrap();
    let f = ficha(&com_pagina);
    assert_eq!(f["leitura"], "nao_lido");
    let c = &f["casos"][0]["contradicoes"][0];
    assert_eq!(c["sobre"], "valor do contrato");
    let mut valores = [&c["um"], &c["outro"]].map(|d| d["valor"].as_str().unwrap());
    valores.sort_unstable();
    assert_eq!(valores, ["R$ 1.000,00", "R$ 500,00"]);
    assert_eq!(c["um"]["pagina"], 3);
    assert_eq!(falta(f), pares(&[("ler_no_pje", 1), ("contradicoes", 1)]));
    assert_eq!(
        falta(ficha(&so_no_diario)),
        pares(&[("ler_no_pje", 1), ("ler_publicacoes", 1)])
    );
    let conversas = v["conversas"].as_array().unwrap();
    assert_eq!(conversas.len(), 1, "{conversas:?}");
    assert_eq!(conversas[0]["thread"], t.id.as_str());

    // O mesmo cliente pelo nome, sem abrir a página dele.
    let pelo_cliente = cena.ler("/cerebro/ficha?cliente=Bruno%20Exemplo").await;
    assert_eq!(pelo_cliente["fichas"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn caso_3_segredo_de_justica_so_aparece_depois_de_liberado() {
    let cena = Cena::nova();
    let n = numero(5);
    no_pje(
        cena.casa(),
        &n,
        1,
        json!({
            "partes": [parte("AT", "Dora Exemplo")],
            "movimentos": [movimento("2026-03-01T10:00:00", "Distribuído por sorteio")],
            "documentos": [documento("201", "Petição inicial", "2026-03-01T10:00:00")],
        }),
        &[("201", &["Segredo."])],
    );
    let ficha = format!("/cerebro/ficha?processo={n}");
    let peca = format!("/cerebro/ficha/peca?processo={n}&grau=1&id=201");

    let mapa = format!("/cerebro/ficha/mapa?processo={n}");

    let v = cena.ler(&ficha).await;
    assert_eq!(v["fichas"][0]["leitura"], "sigiloso");
    assert_eq!(falta(&v["fichas"][0]), pares(&[("liberar_sigilo", 1)]));
    let lista = cena.ler("/cerebro/processos").await;
    assert_eq!(lista["processos"][0]["processo"], n);
    for texto in [v.to_string(), lista.to_string()] {
        assert!(!texto.contains("Dora"), "{texto}");
    }
    for uri in [&peca, &mapa] {
        let (status, _) = cena.bruto(Papel::DonoTenant, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    zylos_juridico_ferramentas::pje::estado::Estado::novo(cena.casa(), "local")
        .liberar(&n, "local", "sou o advogado")
        .unwrap();
    let v = cena.ler(&ficha).await;
    assert_eq!(
        v["fichas"][0]["graus"][0]["partes"][0]["nome"],
        "Dora Exemplo"
    );
    assert_eq!(v["fichas"][0]["graus"][0]["fase"]["nome"], "em_andamento");
    assert_eq!(cena.ler(&peca).await["paginas"], json!(["Segredo."]));
    assert_eq!(cena.ler(&mapa).await["pontos"][0]["peca"], "1g-201");
}

#[tokio::test]
async fn o_mapa_liga_o_que_tem_origem_e_cada_ponto_abre_a_pagina() {
    let mut cena = Cena::nova();
    let n = numero(6);
    no_pje(
        cena.casa(),
        &n,
        0,
        json!({"documentos": [
            documento("301", "Petição inicial", "2026-03-01T10:00:00"),
            documento("302", "Contestação", "2026-04-01T10:00:00"),
        ]}),
        &[
            (
                "301",
                &["Dos fatos.", "O autor pagou R$ 1.000,00 em março."],
            ),
            ("302", &["O autor pagou R$ 500,00 apenas."]),
        ],
    );
    let banco = cena.casa().join("espacos/exec-1/caso.db");
    std::fs::create_dir_all(banco.parent().unwrap()).unwrap();
    let mut caso = Caso::abrir(&banco).unwrap();
    caso.adicionar_chave("pago", "valor pago").unwrap();
    for (fonte, pessoa, valor, trecho) in [
        (
            "1g-301",
            "Ana Exemplo",
            "R$ 1.000,00",
            "O autor pagou R$ 1.000,00 em março",
        ),
        (
            "1g-302",
            "Loja Exemplo",
            "R$ 500,00",
            "O autor pagou R$ 500,00 apenas",
        ),
        (
            "1g-303",
            "Loja Exemplo",
            "R$ 7,00",
            "trecho inventado com R$ 7,00",
        ),
    ] {
        let lote: Lote = serde_json::from_value(json!({
            "fonte": {"id": fonte, "descricao": n, "data": "2026-04-01"},
            "pessoas": [{"id": pessoa, "nome": pessoa}],
            "declaracoes": [{"id": fonte, "pessoa_id": pessoa, "chave": "pago", "valor": valor, "trecho": trecho}],
        }))
        .unwrap();
        caso.ingerir(&lote).unwrap();
    }
    drop(caso);

    // O bot com pasta própria guarda o caso nela (defeito 320): o mapa é o mesmo, e só com a pasta
    // aprovada.
    let mapa = format!("/cerebro/ficha/mapa?processo={n}");
    let v = cena.ler(&mapa).await;
    let propria = cena.casa().join("pasta-do-bot");
    std::fs::rename(banco.parent().unwrap(), &propria).unwrap();
    let bot = cena.casa().join("bots/autos");
    std::fs::create_dir_all(&bot).unwrap();
    std::fs::write(bot.join("ALMA.md"), "Lê autos.").unwrap();
    let toml = format!(
        "provedor = \"falso\"\nmodelo = \"m\"\n\n[espaco]\npasta = '{}'\n",
        propria.display()
    );
    std::fs::write(bot.join("bot.toml"), toml).unwrap();
    let sem_aprovar = cena.ler(&mapa).await;
    assert_eq!(sem_aprovar["pontos"].as_array().unwrap().len(), 2);
    let aprovadas = propria.display().to_string();
    cena.fichario.ambiente =
        Arc::new(move |n| (n == "ZYLOS_PASTAS_APROVADAS").then(|| aprovadas.clone()));
    assert_eq!(cena.ler(&mapa).await, v);

    let pontos = v["pontos"].as_array().unwrap();
    assert_eq!(pontos.len(), 6, "{v}");
    for p in pontos.iter().filter(|p| p["tipo"] == "fato") {
        let id = p["peca"].as_str().unwrap().strip_prefix("1g-").unwrap();
        let peca = cena
            .ler(&format!("/cerebro/ficha/peca?processo={n}&grau=1&id={id}"))
            .await;
        let pagina = p["pagina"].as_u64().unwrap() as usize;
        let texto = peca["paginas"][pagina - 1].as_str().unwrap();
        assert!(texto.contains(p["detalhe"].as_str().unwrap()), "{p}");
    }
    let contradiz = |l: &&Value| l["laco"] == "contradiz";
    let ligacoes = v["ligacoes"].as_array().unwrap();
    assert_eq!(ligacoes.iter().filter(contradiz).count(), 1);
    assert_eq!(v["sem_origem"].as_array().unwrap().len(), 1);
    assert_eq!(v["sem_origem"][0]["valor"], "R$ 7,00");
}

#[tokio::test]
async fn nota_sem_processo_nao_tem_ficha_e_so_o_dono_ve() {
    let cena = Cena::nova();
    let id = cena.pagina(Tipo::Nota, None, "Receita", "Bolo.");
    let v = cena.ler(&format!("/cerebro/ficha?pagina={id}")).await;
    assert_eq!(v["fichas"], json!([]));
    let n = numero(1);
    for uri in [
        format!("/cerebro/ficha?processo={n}"),
        "/cerebro/processos".into(),
        format!("/cerebro/ficha/peca?processo={n}&grau=1&id=1"),
        format!("/cerebro/ficha/mapa?processo={n}"),
    ] {
        let (status, _) = cena.bruto(Papel::Operador, &uri).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
}
