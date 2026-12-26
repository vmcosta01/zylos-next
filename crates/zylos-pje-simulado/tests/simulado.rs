//! O PJe simulado pela rede, do login ao recibo, e as falhas que ele imita.

use reqwest::{multipart, Client, Response};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::time::Duration;
use zylos_pje_simulado::cenario::{Cenario, Queda};
use zylos_pje_simulado::estado::Evento;
use zylos_pje_simulado::PjeSimulado;

struct Pessoa {
    pje: PjeSimulado,
    http: Client,
}

impl Pessoa {
    async fn nova(cenario: Cenario) -> Pessoa {
        let pje = PjeSimulado::subir(cenario, 0).await.unwrap();
        let http = Client::builder().no_proxy().build().unwrap();
        let pessoa = Pessoa { pje, http };
        pessoa.entrar().await;
        pessoa
    }

    fn url(&self, rota: &str) -> String {
        format!("{}/pje/{rota}", self.pje.endereco())
    }

    async fn abrir(&self, rota: &str) -> Response {
        self.http.get(self.url(rota)).send().await.unwrap()
    }

    async fn entrar(&self) {
        let corpo = "cpf=00000000000&senha=senha-secreta&codigo=999111&imagem=xk7";
        let pedido = self.http.post(self.url("login.seam")).body(corpo);
        let pedido = pedido.header("content-type", "application/x-www-form-urlencoded");
        let r = pedido.send().await.unwrap();
        assert!(r.url().path().ends_with("painel.seam"));
        self.abrir("peticaoPopup.seam").await;
    }

    async fn campo(&self, campo: &str, valor: &str) -> u16 {
        let corpo = json!({"campo": campo, "valor": valor});
        let r = self.http.post(self.url("campo")).json(&corpo).send().await;
        r.unwrap().status().as_u16()
    }

    async fn arquivo(&self, rota: &str, nome: &str) -> u16 {
        let parte = multipart::Part::bytes(pdf(nome)).file_name(nome.to_string());
        let corpo = multipart::Form::new().part("arquivo", parte);
        let r = self.http.post(self.url(rota)).multipart(corpo).send().await;
        r.unwrap().status().as_u16()
    }

    async fn completar(&self) {
        assert_eq!(self.campo("tipo", "Petição (outras)").await, 200);
        assert_eq!(self.arquivo("principal", "peticao.pdf").await, 200);
    }

    async fn assinar(&self, senha_certa: bool) -> Response {
        let pedido = tokio::spawn(self.http.post(self.url("assinar")).send());
        while !self.pje.relatorio().esperando_senha {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        self.pje.digitar_senha_do_token(senha_certa);
        pedido.await.unwrap().unwrap()
    }
}

fn pdf(nome: &str) -> Vec<u8> {
    format!("%PDF-1.4 {nome}").into_bytes()
}

#[tokio::test]
async fn do_login_ao_recibo() {
    let p = Pessoa::nova(Cenario::default()).await;
    p.completar().await;
    for (id, nome) in [(1, "procuração.pdf"), (2, "guia.pdf")] {
        assert_eq!(p.arquivo("anexo", nome).await, 200);
        assert_eq!(
            p.campo(&format!("anexo-{id}-tipo"), "Procuração").await,
            200
        );
        assert_eq!(p.campo(&format!("anexo-{id}-descricao"), nome).await, 200);
    }
    let ir: Value = p.assinar(true).await.json().await.unwrap();
    assert_eq!(ir["ir"], "/pje/comprovante.seam?id=70010001");
    let tela = p.abrir("comprovante.seam?id=70010001").await;
    assert!(tela.text().await.unwrap().contains("Baixar comprovante"));
    let recibo = p.abrir("recibo.pdf?id=70010001").await.bytes().await;
    assert!(recibo.unwrap().starts_with(b"%PDF"));

    let r = p.pje.relatorio();
    let [feita] = r.protocoladas.as_slice() else {
        panic!("era para ter uma petição só: {r:?}");
    };
    let recebidos: Vec<_> = feita.minuta.principal.iter().cloned().collect();
    let anexos = feita.minuta.anexos.iter().map(|a| a.arquivo.clone());
    let recebidos: Vec<_> = recebidos.into_iter().chain(anexos).collect();
    let nomes = ["peticao.pdf", "procuração.pdf", "guia.pdf"];
    assert_eq!(recebidos.len(), nomes.len());
    for (recebido, nome) in recebidos.iter().zip(nomes) {
        assert_eq!(recebido.nome, nome);
        assert_eq!(recebido.sha256, hex::encode(Sha256::digest(pdf(nome))));
    }
    assert!(r.eventos.contains(&Evento::BaixouRecibo));
    assert!(!r.eventos.contains(&Evento::DeuCiencia));
    let registro = serde_json::to_string(&r).unwrap();
    for segredo in ["senha-secreta", "999111", "xk7", "00000000000"] {
        assert!(!registro.contains(segredo));
    }
}

#[tokio::test]
async fn sessao_cai_e_a_minuta_continua() {
    let p = Pessoa::nova(Cenario {
        sessao_cai_apos: Some(1),
        ..Cenario::default()
    })
    .await;
    assert_eq!(p.campo("tipo", "Contestação").await, 200);
    assert_eq!(p.arquivo("principal", "peticao.pdf").await, 401);
    assert!(p
        .abrir("painel.seam")
        .await
        .url()
        .path()
        .ends_with("login.seam"));
    p.entrar().await;
    assert_eq!(p.arquivo("principal", "peticao.pdf").await, 200);
    assert_eq!(p.pje.relatorio().minuta.tipo, "Contestação");
}

#[tokio::test]
async fn anexo_recusado_e_o_proximo_passa() {
    let p = Pessoa::nova(Cenario::por_nome("anexo-recusado").unwrap()).await;
    p.completar().await;
    assert_eq!(p.arquivo("anexo", "a.pdf").await, 200);
    assert_eq!(p.arquivo("anexo", "b.pdf").await, 422);
    assert_eq!(p.arquivo("anexo", "b.pdf").await, 200);
}

#[tokio::test]
async fn queda_no_envio_so_se_descobre_nos_autos() {
    for (queda, entrou) in [(Queda::AntesDeGravar, false), (Queda::DepoisDeGravar, true)] {
        let p = Pessoa::nova(Cenario {
            queda_no_envio: Some(queda),
            ..Cenario::default()
        })
        .await;
        p.completar().await;
        assert_eq!(p.assinar(true).await.status(), 502);
        let autos = p.abrir("autos.seam").await.text().await.unwrap();
        assert_eq!(autos.contains("70010001"), entrou, "{queda:?}");
    }
}

#[tokio::test]
async fn senha_errada_nao_envia_e_da_para_tentar_de_novo() {
    let p = Pessoa::nova(Cenario::default()).await;
    p.completar().await;
    assert_eq!(p.assinar(false).await.status(), 422);
    assert!(p.pje.relatorio().protocoladas.is_empty());
    assert_eq!(p.assinar(true).await.status(), 200);
}

#[tokio::test]
async fn anexo_lento_nao_trava_o_resto() {
    let p = Pessoa::nova(Cenario {
        demora_ms: 600,
        ..Cenario::default()
    })
    .await;
    let painel = async {
        let r = tokio::time::timeout(Duration::from_millis(400), p.abrir("painel.seam")).await;
        assert!(r.is_ok(), "o painel esperou o anexo");
    };
    let (enviado, ()) = tokio::join!(p.arquivo("principal", "peticao.pdf"), painel);
    assert_eq!(enviado, 200);
}

#[tokio::test]
async fn ciencia_so_com_o_pedido_dela() {
    let p = Pessoa::nova(Cenario::por_nome("intimacao").unwrap()).await;
    p.abrir("painel.seam").await;
    p.abrir("processo.seam").await;
    assert!(!p.pje.relatorio().eventos.contains(&Evento::DeuCiencia));
    p.http.post(p.url("ciencia")).send().await.unwrap();
    assert!(p.pje.relatorio().eventos.contains(&Evento::DeuCiencia));
}
