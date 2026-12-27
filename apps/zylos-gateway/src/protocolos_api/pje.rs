//! O preenchimento assistido (86.6) e o sim para assinar e enviar (86.8), pela extensão.
//!
//! A extensão lê a aba do PJe depois do clique da pessoa e pergunta o que fazer. Estas rotas só
//! atendem pela porta dela: chave de acesso, bot e a tela do zylos não passam, porque o sim é um
//! clique de verdade no painel da extensão.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::extract::{Extension, Path};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::{Deserialize, Serialize};
use zylos_extensao_nucleo::acao::{Passo, Proposta, Tela, TipoControle};
use zylos_juridico::hashes::sha256_hex;
use zylos_juridico::pasta_protocolo::{Protocolo, Situacao};
use zylos_juridico::recibo_pje::quanto_falta;
use zylos_juridico::tela_pje::{itens, proximo, tipo_do_arquivo, Feito, Proximo};

use super::{com_guarda, exigir, Casa, Falha};
use crate::extensao::acesso::PelaPortaDaExtensao;
use crate::identidade::Identidade;

const VALIDADE_DO_SIM: Duration = Duration::from_secs(10 * 60);

/// Uma assinatura oferecida à pessoa, à espera do clique dela.
struct Oferta {
    sim: String,
    quem: Identidade,
    /// Selo da pasta conferida que a pessoa viu no resumo.
    selo: String,
    botao: String,
    quando: Instant,
}

/// Uma oferta viva por petição: a nova derruba a anterior.
#[derive(Clone, Default)]
struct Ofertas(Arc<Mutex<HashMap<String, Oferta>>>);

impl Ofertas {
    fn travar(&self) -> MutexGuard<'_, HashMap<String, Oferta>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn oferecer(&self, id: &str, quem: Identidade, selo: String, botao: String) -> String {
        let sim = uuid::Uuid::new_v4().to_string();
        let oferta = Oferta {
            sim: sim.clone(),
            quem,
            selo,
            botao,
            quando: Instant::now(),
        };
        self.travar().insert(id.to_string(), oferta);
        sim
    }

    /// Tira a oferta de vez: um sim recusado não serve para tentar de novo.
    fn gastar(&self, id: &str, sim: &str, quem: &Identidade) -> Result<Oferta, Falha> {
        let mut ofertas = self.travar();
        let confere = ofertas
            .get(id)
            .is_some_and(|o| o.sim == sim && o.quem == *quem);
        if !confere {
            return Err(recusa("este sim não vale mais; confira a petição de novo"));
        }
        let Some(oferta) = ofertas.remove(id) else {
            return Err(recusa("este sim não vale mais; confira a petição de novo"));
        };
        if oferta.quando.elapsed() > VALIDADE_DO_SIM {
            return Err(recusa("o sim venceu depois de 10 minutos; confira de novo"));
        }
        Ok(oferta)
    }
}

fn recusa(texto: &str) -> Falha {
    Falha::Recusa(texto.to_string())
}

pub(super) fn rotas<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/peticoes/:id/pje", post(volta))
        .route("/peticoes/:id/pje/sim", post(sim))
        .route("/peticoes/:id/pje/recibo", post(recibo))
        .route("/peticoes/:id/prontos/:nome/texto", get(pronto_em_texto))
        .layer(Extension(Ofertas::default()))
}

type Porta = Option<Extension<PelaPortaDaExtensao>>;

fn so_pela_extensao(porta: &Porta) -> Result<(), Falha> {
    porta.as_ref().map(drop).ok_or(Falha::SemAcesso)
}

#[derive(Deserialize)]
struct Volta {
    tela: Tela,
    #[serde(default)]
    feitos: Vec<Feito>,
}

async fn volta(
    porta: Porta,
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Extension(ofertas): Extension<Ofertas>,
    Path(id): Path<String>,
    Json(v): Json<Volta>,
) -> Result<Json<Proposta>, Falha> {
    so_pela_extensao(&porta)?;
    let dona = quem.clone();
    com_guarda(casa, quem, move |guarda, _| {
        exigir(guarda, &id)?;
        let p = guarda.abrir(&id)?;
        let proposta = match p.situacao {
            Situacao::Protocolado => fim("Protocolada. O recibo está guardado na aba Protocolos."),
            Situacao::NaoConfirmado => depois_do_envio(&id, &v),
            Situacao::Conferido if p.conferencia_vale() => preencher(&p, &v, dona, &ofertas),
            _ => fim("confira a petição no zylos antes de preencher o PJe"),
        };
        Ok(Json(proposta))
    })
    .await
}

fn fim(texto: &str) -> Proposta {
    Proposta {
        fim: Some(texto.to_string()),
        ..Proposta::default()
    }
}

fn preencher(p: &Protocolo, v: &Volta, quem: Identidade, ofertas: &Ofertas) -> Proposta {
    match proximo(p, &v.tela, &v.feitos, &rota_de(&p.id)) {
        Proximo::Fazer(passos) => Proposta {
            passos,
            ..Proposta::default()
        },
        Proximo::Parar { motivo, ja, falta } => Proposta {
            resumo: [("Já está no PJe", ja), ("Ainda falta", falta)]
                .iter()
                .filter(|(_, nomes)| !nomes.is_empty())
                .map(|(titulo, nomes)| format!("{titulo}: {}", nomes.join(", ")))
                .collect(),
            ..fim(&motivo)
        },
        Proximo::Pronta { assinar, avisos } => Proposta {
            resumo: resumo(p, avisos),
            sim: Some(ofertas.oferecer(&p.id, quem, p.selo(), assinar.clone())),
            passos: vec![Passo::Clicar { selo: assinar }],
            fim: None,
        },
    }
}

fn rota_de(id: &str) -> impl Fn(&str) -> String {
    let id = id.to_string();
    move |nome| format!("/api/v1/peticoes/{id}/prontos/{nome}/texto")
}

/// O que a pessoa lê antes de dizer sim.
fn resumo(p: &Protocolo, avisos: Vec<String>) -> Vec<String> {
    let mut linhas = vec![
        format!("Processo {}", p.dados.numero),
        format!("Parte: {}", p.dados.representado),
    ];
    linhas.extend(
        itens(p)
            .into_iter()
            .enumerate()
            .map(|(i, a)| format!("{}. {} ({}: {})", i + 1, a.nome, a.tipo, a.descricao)),
    );
    linhas.push(linha_de_prazo(p));
    linhas.extend(avisos);
    linhas
}

fn linha_de_prazo(p: &Protocolo) -> String {
    match p.dados.prazo {
        Some(prazo) => {
            let agora = chrono::Local::now().naive_local();
            let falta = quanto_falta(prazo, agora);
            format!("Prazo {}: {falta}", prazo.format("%d/%m/%Y"))
        }
        None if p.dados.sem_prazo => "Sem prazo".to_string(),
        None => "Prazo não informado".to_string(),
    }
}

/// Depois do sim nunca há outra assinatura: ou a tela mostra o comprovante, ou a pessoa olha os
/// autos.
fn depois_do_envio(id: &str, v: &Volta) -> Proposta {
    let olhe = "Não dá para confirmar o envio. Abra o processo no PJe e veja se a petição está \
                lá antes de tentar de novo.";
    let mut links = v.tela.controles.iter().filter(|c| {
        c.tipo == TipoControle::Link && c.rotulo.trim().eq_ignore_ascii_case("Baixar comprovante")
    });
    let (Some(link), None) = (links.next(), links.next()) else {
        return fim(olhe);
    };
    let baixar = Passo::Baixar {
        selo: link.selo.clone(),
        rota: format!("/api/v1/peticoes/{id}/pje/recibo"),
    };
    if v.feitos.iter().any(|f| f.passo == baixar) {
        return fim("O recibo não entrou. Baixe o comprovante no PJe e junte na aba Protocolos.");
    }
    Proposta {
        passos: vec![baixar],
        ..Proposta::default()
    }
}

#[derive(Deserialize)]
struct CorpoDoSim {
    sim: String,
    tela: Tela,
}

/// O clique da pessoa no painel. Só depois do 200 a extensão clica em assinar.
async fn sim(
    porta: Porta,
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Extension(ofertas): Extension<Ofertas>,
    Path(id): Path<String>,
    Json(c): Json<CorpoDoSim>,
) -> Result<Json<serde_json::Value>, Falha> {
    so_pela_extensao(&porta)?;
    let dona = quem.clone();
    com_guarda(casa, quem, move |guarda, dono| {
        exigir(guarda, &id)?;
        let oferta = ofertas.gastar(&id, &c.sim, &dona)?;
        let p = guarda.abrir(&id)?;
        match proximo(&p, &c.tela, &[], &rota_de(&id)) {
            Proximo::Pronta { assinar, .. } if assinar == oferta.botao => {}
            Proximo::Parar { motivo, .. } => return Err(Falha::Recusa(motivo)),
            _ => return Err(recusa("a tela do PJe mudou depois da conferência")),
        }
        guarda.enviar_com_sim(&id, dono, &oferta.selo)?;
        Ok(Json(serde_json::json!({ "ok": true })))
    })
    .await
}

#[derive(Serialize, Deserialize)]
struct ArquivoEmTexto {
    nome: String,
    tipo: String,
    sha256: String,
    base64: String,
}

async fn recibo(
    porta: Porta,
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(id): Path<String>,
    Json(corpo): Json<ArquivoEmTexto>,
) -> Result<Json<serde_json::Value>, Falha> {
    so_pela_extensao(&porta)?;
    com_guarda(casa, quem, move |guarda, dono| {
        exigir(guarda, &id)?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&corpo.base64)
            .map_err(|_| recusa("o recibo chegou estragado"))?;
        if sha256_hex(&bytes) != corpo.sha256.to_ascii_lowercase() {
            return Err(recusa("o recibo chegou estragado"));
        }
        let problema = guarda.recibo(&id, dono, &bytes)?.err();
        let problema = problema.map(|e| e.to_string());
        Ok(Json(serde_json::json!({ "problema": problema })))
    })
    .await
}

/// A parte pronta em JSON, porque a ponte da extensão só leva texto. A marca sai dos bytes lidos
/// agora: se o arquivo mudou no disco, ela não bate com a do passo e a extensão não anexa.
async fn pronto_em_texto(
    porta: Porta,
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path((id, nome)): Path<(String, String)>,
) -> Result<Json<ArquivoEmTexto>, Falha> {
    so_pela_extensao(&porta)?;
    com_guarda(casa, quem, move |guarda, _| {
        let caminho = guarda
            .caminho_da_parte(&id, &nome)
            .map_err(|_| Falha::NaoAchei)?;
        let bytes = std::fs::read(caminho).map_err(|_| Falha::NaoAchei)?;
        Ok(Json(ArquivoEmTexto {
            tipo: tipo_do_arquivo(&nome).to_string(),
            sha256: sha256_hex(&bytes),
            base64: base64::engine::general_purpose::STANDARD.encode(&bytes),
            nome,
        }))
    })
    .await
}

#[cfg(test)]
#[path = "pje_testes.rs"]
mod testes;
