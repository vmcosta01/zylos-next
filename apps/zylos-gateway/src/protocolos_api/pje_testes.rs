//! Uma aba do PJe de mentira faz o que a proposta manda, até o sim e o recibo.

use super::super::rotas_em;
use super::*;
use crate::identidade::Papel;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_extensao_nucleo::acao::{montar_tela, ControleBruto, Desfecho};

const NUMERO: &str = "1234567-48.2024.8.08.0024";

fn tem_pdftotext() -> bool {
    let feito = std::process::Command::new("pdftotext").arg("-v").output();
    feito.is_ok_and(|s| s.status.success())
}

fn pdf(linhas: &[&str]) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let fonte = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let mut operations = vec![
        Operation::new("BT", vec![]),
        Operation::new("Tf", vec!["F1".into(), 12.into()]),
        Operation::new("TL", vec![16.into()]),
        Operation::new("Td", vec![72.into(), 720.into()]),
    ];
    for linha in linhas {
        operations.push(Operation::new("Tj", vec![Object::string_literal(*linha)]));
        operations.push(Operation::new("T*", vec![]));
    }
    operations.push(Operation::new("ET", vec![]));
    let texto = Content { operations }.encode().unwrap();
    let conteudo = doc.add_object(Stream::new(dictionary! {}, texto));
    let paginas = doc.new_object_id();
    let pagina = doc.add_object(dictionary! {
        "Type" => "Page", "Parent" => paginas, "Contents" => conteudo,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } },
    });
    let arvore = dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 };
    doc.set_object(paginas, arvore);
    let raiz = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => paginas });
    doc.trailer.set("Root", raiz);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

struct Zylos {
    app: Router,
    _casa: tempfile::TempDir,
    peticao: String,
}

fn ana() -> Identidade {
    Identidade {
        tenant: "a".into(),
        dono: "a:ana".into(),
        papeis: vec![Papel::DonoTenant],
    }
}

impl Zylos {
    /// Uma petição com um anexo, já conferida.
    async fn com_peticao_conferida() -> Zylos {
        let casa = tempfile::tempdir().unwrap();
        let mut z = Zylos {
            app: rotas_em(casa.path().to_path_buf()),
            _casa: casa,
            peticao: String::new(),
        };
        let dados = json!({"numero": NUMERO, "grau": 1, "representado": "Fulana de Teste",
            "partes": [], "prazo": null, "sem_prazo": true, "procuracao_nos_autos": true});
        let v = z.certo("POST", "/peticoes", dados).await;
        z.peticao = format!("/peticoes/{}", v["protocolo"]["id"].as_str().unwrap());
        let limites = z.certo("GET", "/peticoes-limites", Value::Null).await;
        z.certo("PUT", "/peticoes-limites", limites["limites"].clone())
            .await;
        for (papel, tipo, nome) in [
            ("peticao", "Manifesta%C3%A7%C3%A3o", "peca.pdf"),
            ("anexo", "Procura%C3%A7%C3%A3o", "mandato.pdf"),
        ] {
            let rota = format!(
                "{}/arquivos?papel={papel}&tipo={tipo}&descricao=Doc%20{papel}&nome={nome}",
                z.peticao
            );
            let texto = format!("Processo {NUMERO}. Fulana de Teste. {nome}");
            let (st, v) = z.pedir("POST", &rota, pdf(&[&texto]), true).await;
            assert_eq!(st, StatusCode::OK, "{v}");
        }
        let rota = format!("{}/conferido", z.peticao);
        z.certo("POST", &rota, json!({"motivo": "teste"})).await;
        z
    }

    async fn pedir(
        &self,
        metodo: &str,
        rota: &str,
        corpo: Vec<u8>,
        extensao: bool,
    ) -> (StatusCode, Value) {
        let mut pedido = Request::builder()
            .method(metodo)
            .uri(rota)
            .header("content-type", "application/json")
            .body(Body::from(corpo))
            .unwrap();
        pedido.extensions_mut().insert(ana());
        if extensao {
            pedido.extensions_mut().insert(PelaPortaDaExtensao);
        }
        let r = self.app.clone().oneshot(pedido).await.unwrap();
        let status = r.status();
        let corpo = axum::body::to_bytes(r.into_body(), usize::MAX).await;
        let valor = serde_json::from_slice(&corpo.unwrap()).unwrap_or(Value::Null);
        (status, valor)
    }

    async fn certo(&self, metodo: &str, rota: &str, corpo: Value) -> Value {
        let (st, v) = self.enviar(metodo, rota, &corpo).await;
        assert_eq!(st, StatusCode::OK, "{rota}: {v}");
        v
    }

    async fn enviar(&self, metodo: &str, rota: &str, corpo: &Value) -> (StatusCode, Value) {
        let corpo = corpo.to_string().into_bytes();
        self.pedir(metodo, rota, corpo, true).await
    }

    async fn volta(&self, tela: &Tela, feitos: &[Feito]) -> Proposta {
        let corpo = json!({ "tela": tela, "feitos": feitos });
        let rota = format!("{}/pje", self.peticao);
        serde_json::from_value(self.certo("POST", &rota, corpo).await).unwrap()
    }

    async fn sim(&self, sim: &str, tela: &Tela) -> StatusCode {
        let corpo = json!({ "sim": sim, "tela": tela });
        let rota = format!("{}/pje/sim", self.peticao);
        self.enviar("POST", &rota, &corpo).await.0
    }

    /// Preenche a aba até o zylos oferecer a assinatura.
    async fn preencher(&self, aba: &mut Aba) -> Proposta {
        let mut feitos = Vec::new();
        for _ in 0..6 {
            let proposta = self.volta(&aba.tela(), &feitos).await;
            if proposta.fim.is_some() || proposta.sim.is_some() {
                return proposta;
            }
            feitos = aba.fazer(proposta.passos);
        }
        panic!("o preenchimento não terminou");
    }

    async fn situacao(&self) -> Value {
        let v = self.certo("GET", &self.peticao, Value::Null).await;
        v["protocolo"]["situacao"].clone()
    }
}

/// Tipo, descrição e nome da petição e dos anexos que a aba já recebeu.
#[derive(Default)]
struct Aba {
    tipo: String,
    descricao: String,
    peticao: Option<String>,
    anexos: Vec<[String; 3]>,
}

fn controle(etiqueta: &str, tipo: &str, rotulo: &str, grupo: &str, valor: &str) -> ControleBruto {
    ControleBruto {
        etiqueta: etiqueta.into(),
        tipo: tipo.into(),
        rotulo: rotulo.into(),
        grupo: grupo.into(),
        valor: valor.into(),
        opcoes: ["Selecione", "Manifestação", "Procuração"]
            .map(String::from)
            .to_vec(),
        ..Default::default()
    }
}

impl Aba {
    fn tela(&self) -> Tela {
        let mut cs = vec![
            controle("select", "", "Tipo de documento", "", &self.tipo),
            controle("input", "text", "Descrição", "", &self.descricao),
        ];
        let mut texto = format!("Número do processo: {NUMERO}");
        match &self.peticao {
            None => cs.push(controle("input", "file", "Arquivo da petição", "", "")),
            Some(nome) => {
                texto += &format!(" Petição: {nome}");
                cs.push(controle("button", "button", "Remover", "", ""));
                cs.push(controle("input", "file", "Adicionar", "Anexos", ""));
            }
        }
        for [nome, tipo, descricao] in &self.anexos {
            cs.push(controle("select", "", "Tipo de documento", nome, tipo));
            cs.push(controle("input", "text", "Descrição", nome, descricao));
            cs.push(controle("button", "button", "Remover", nome, ""));
        }
        cs.push(controle("button", "button", "Assinar documento(s)", "", ""));
        montar_tela("http://pje.test/pje/juntar", "", &texto, &cs, false).0
    }

    fn fazer(&mut self, passos: Vec<Passo>) -> Vec<Feito> {
        let tela = self.tela();
        for passo in &passos {
            let grupo = tela.controles.iter().find(|c| c.selo == passo.selo());
            let grupo = grupo.unwrap().grupo.clone();
            let anexo = self.anexos.iter_mut().find(|a| a[0] == grupo);
            match (passo, anexo) {
                (Passo::Escolher { valor, .. }, Some(a)) => a[1] = valor.clone(),
                (Passo::Preencher { valor, .. }, Some(a)) => a[2] = valor.clone(),
                (Passo::Escolher { valor, .. }, None) => self.tipo = valor.clone(),
                (Passo::Preencher { valor, .. }, None) => self.descricao = valor.clone(),
                (Passo::Anexar { arquivos, .. }, _) if self.peticao.is_none() => {
                    self.peticao = Some(arquivos[0].nome.clone());
                }
                (Passo::Anexar { arquivos, .. }, _) => {
                    let novos = arquivos.iter();
                    self.anexos
                        .extend(novos.map(|a| [a.nome.clone(), String::new(), String::new()]));
                }
                outro => panic!("passo inesperado: {outro:?}"),
            }
        }
        let lido = String::new();
        let desfecho = Desfecho::Feito { lido };
        let feito = |passo| Feito {
            passo,
            desfecho: desfecho.clone(),
        };
        passos.into_iter().map(feito).collect()
    }
}

#[tokio::test]
async fn preenche_pede_o_sim_assina_uma_vez_e_guarda_o_recibo() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext: teste pulado");
        return;
    }
    let z = Zylos::com_peticao_conferida().await;
    let mut aba = Aba::default();
    let pronta = z.preencher(&mut aba).await;
    let sim = pronta.sim.unwrap();
    assert!(matches!(pronta.passos[..], [Passo::Clicar { .. }]));
    assert_eq!(pronta.resumo[0], format!("Processo {NUMERO}"));
    assert!(pronta.resumo.iter().any(|l| l.contains("Doc anexo")));
    assert_eq!(z.situacao().await, "conferido");

    let tela = aba.tela();
    assert_eq!(z.sim(&sim, &tela).await, StatusCode::OK);
    assert_eq!(z.situacao().await, "nao_confirmado");
    assert_eq!(z.sim(&sim, &tela).await, StatusCode::BAD_REQUEST);
    let depois = z.volta(&tela, &[]).await;
    assert!(depois.passos.is_empty() && depois.fim.is_some());

    let link = ControleBruto {
        destino: "http://pje.test/pje/recibo.pdf".into(),
        ..controle("a", "", "Baixar comprovante", "", "")
    };
    let tela = montar_tela("http://pje.test/pje/fim", "", "", &[link], false).0;
    let baixar = z.volta(&tela, &[]).await.passos;
    let [Passo::Baixar { rota, .. }] = &baixar[..] else {
        panic!("era para baixar o recibo: {baixar:?}");
    };
    let amanha = chrono::Local::now().naive_local() + chrono::Duration::days(1);
    let data = amanha.format("Data do protocolo: %d/%m/%Y %H:%M:%S");
    let processo = format!("Processo: {NUMERO}");
    let bytes = pdf(&["Comprovante de protocolo", &processo, &data.to_string()]);
    let corpo = json!({"nome": "r.pdf", "tipo": "application/pdf", "sha256": sha256_hex(&bytes),
        "base64": base64::engine::general_purpose::STANDARD.encode(&bytes)});
    let rota = rota.strip_prefix("/api/v1").unwrap();
    let v = z.certo("POST", rota, corpo).await;
    assert_eq!(v["problema"], Value::Null);
    assert_eq!(z.situacao().await, "protocolado");
}

#[tokio::test]
async fn sim_cai_se_a_tela_ou_a_pasta_muda() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext: teste pulado");
        return;
    }
    let z = Zylos::com_peticao_conferida().await;
    let mut aba = Aba::default();
    let sim = z.preencher(&mut aba).await.sim.unwrap();
    let certa = aba.tela();
    aba.anexos[0][2] = "outra descrição".into();
    assert_eq!(z.sim(&sim, &aba.tela()).await, StatusCode::BAD_REQUEST);
    // Um sim recusado foi gasto: nem com a tela certa ele volta a valer.
    assert_eq!(z.sim(&sim, &certa).await, StatusCode::BAD_REQUEST);

    let sim = z.volta(&certa, &[]).await.sim.unwrap();
    let dados = json!({"numero": NUMERO, "grau": 1, "representado": "Beltrana de Teste",
        "partes": [], "prazo": null, "sem_prazo": true, "procuracao_nos_autos": true});
    z.certo("PUT", &z.peticao, dados).await;
    assert_eq!(z.sim(&sim, &certa).await, StatusCode::BAD_REQUEST);
    assert_eq!(z.situacao().await, "preparando");
}

#[tokio::test]
async fn so_a_porta_da_extensao_entra() {
    let casa = tempfile::tempdir().unwrap();
    let z = Zylos {
        app: rotas_em(casa.path().to_path_buf()),
        _casa: casa,
        peticao: String::new(),
    };
    let tela = montar_tela("http://pje.test/", "", "", &[], false).0;
    let base64 = json!({"nome": "", "tipo": "", "sha256": "", "base64": ""});
    for (metodo, rota, corpo) in [
        ("POST", "pje", json!({ "tela": tela })),
        ("POST", "pje/sim", json!({ "sim": "x", "tela": tela })),
        ("POST", "pje/recibo", base64),
        ("GET", "prontos/a.pdf/texto", Value::Null),
    ] {
        let rota = format!("/peticoes/0123456789ab/{rota}");
        let corpo = corpo.to_string().into_bytes();
        let (st, _) = z.pedir(metodo, &rota, corpo, false).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "{rota}");
    }
}

#[test]
fn sim_vence_e_so_vale_para_quem_o_recebeu() {
    let ofertas = Ofertas::default();
    let nova = || ofertas.oferecer("p", ana(), "selo".into(), "botao".into());
    let sim = nova();
    let outra = Identidade {
        dono: "a:bia".into(),
        ..ana()
    };
    assert!(ofertas.gastar("p", &sim, &outra).is_err());
    assert!(ofertas.gastar("outra", &sim, &ana()).is_err());
    assert!(ofertas.gastar("p", &sim, &ana()).is_ok());

    let velho = nova();
    assert!(ofertas.gastar("p", &sim, &ana()).is_err());
    let passou = VALIDADE_DO_SIM + Duration::from_secs(1);
    if let Some(antes) = Instant::now().checked_sub(passou) {
        ofertas.travar().get_mut("p").unwrap().quando = antes;
        assert!(ofertas.gastar("p", &velho, &ana()).is_err());
    }
}
