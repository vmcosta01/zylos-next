//! O rascunho de aviso ao cliente (F91.7), entre o painel e o modelo: prepara o pedido sem os
//! nomes e guarda a resposta que passou na conferência. Quem chama o modelo é o gateway; a
//! pessoa revisa e copia, e nada aqui envia.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use zylos_egress::anonimizar::Anonimizador;
use zylos_juridico::aviso_cliente::{self, Andamento};
use zylos_juridico::movimentacoes::{self, Tipo};
use zylos_juridico::painel_dia::Aviso;

use super::entrada::texto_comparavel;
use super::{guarda, Acontecimento, Dia, Registro};
use crate::pje::{self, acervo, estado};

/// Do lançamento no PJe à publicação no Diário.
const DIAS_ATE_PUBLICAR: i64 = 5;

/// Por item, em `avisos.json`, com o que diz se outro item é o mesmo andamento.
pub(super) type Avisos = BTreeMap<String, Guardado>;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Guardado {
    #[serde(flatten)]
    ato: Ato,
    aviso: Aviso,
}

#[derive(Debug, Serialize, Deserialize)]
struct Ato {
    processo: String,
    tipo: Tipo,
    data: NaiveDate,
    nome: String,
    /// Pronto para comparar, sem espaço nem marcação. O PJe não traz.
    texto: Option<String>,
}

impl Ato {
    fn de(r: &Registro) -> Self {
        Self {
            processo: r.processo.clone(),
            tipo: movimentacoes::classificar(&r.nome),
            data: r.data,
            nome: r.nome.clone(),
            texto: r.texto.as_deref().map(texto_comparavel),
        }
    }

    /// A republicação traz o mesmo texto em outro dia. O PJe traz o ato sem texto, e o Diário o
    /// publica no mesmo dia ou poucos dias depois.
    fn mesmo(&self, outro: &Self) -> bool {
        if self.processo != outro.processo || self.tipo != outro.tipo {
            return false;
        }
        let ate_publicar = |pje: &Self, diario: &Self| {
            (0..=DIAS_ATE_PUBLICAR).contains(&(diario.data - pje.data).num_days())
        };
        match (&self.texto, &outro.texto) {
            (Some(a), Some(b)) => a == b,
            (None, None) => self.data == outro.data && self.nome == outro.nome,
            (None, Some(_)) => ate_publicar(self, outro),
            (Some(_), None) => ate_publicar(outro, self),
        }
    }
}

/// O que vai ao modelo, já sem nome, OAB e número de processo, e o que confere a volta.
pub struct Pedido {
    pub mensagem: String,
    id: String,
    data: NaiveDate,
    fatos: String,
    mascara: Anonimizador,
}

impl Pedido {
    /// Para o gateway repetir ao modelo, sem nome de ninguém, por que recusou.
    pub fn mascarar(&mut self, texto: &str) -> String {
        self.mascara.mascarar(texto)
    }
}

pub enum Preparo {
    SemItem,
    Recusado(String),
    Pronto(Aviso),
    Escrever(Box<Pedido>),
}

impl Dia {
    pub fn preparar_aviso(&self, id: &str, hoje: NaiveDate) -> Result<Preparo> {
        let Some(r) = self.registro(id)? else {
            return Ok(Preparo::SemItem);
        };
        let digitos: String = r.processo.chars().filter(char::is_ascii_digit).collect();
        let do_pje = match digitos.len() {
            20 => acervo::guardado(&estado::Estado::novo(&self.casa, &self.tenant), &digitos)?,
            _ => Vec::new(),
        };
        let sugestao = r.sugestao(&self.calendario());
        let teor = r.texto.as_deref().map(pje::html::texto);
        let andamento = Andamento {
            tipo: sugestao.tipo,
            nome: &r.titulo,
            data: r.data,
            orgao: &r.orgao,
            classe: &r.classe,
            teor: teor.as_deref(),
            audiencias: &sugestao.audiencias,
            // Liberar a leitura para o bot não é liberar para o cliente.
            sigiloso: do_pje.iter().any(|g| g.processo.sigiloso()),
            cancelada: r.cancelada,
        };
        if let Some(motivo) = aviso_cliente::recusa(&andamento, hoje) {
            return Ok(Preparo::Recusado(motivo));
        }
        if let Some(pronto) = do_item(&ler(&self.pasta)?, &r) {
            return Ok(Preparo::Pronto(pronto.clone()));
        }
        let fatos = aviso_cliente::fatos(&andamento);
        let mut mascara = Anonimizador::sempre();
        mascara.observar(&fatos);
        for parte in do_pje.iter().flat_map(|g| &g.processo.partes) {
            mascara.com_nome(&parte.nome);
        }
        Ok(Preparo::Escrever(Box::new(Pedido {
            mensagem: format!("<fatos>\n{}\n</fatos>", mascara.mascarar(&fatos)),
            id: r.id,
            data: r.data,
            fatos,
            mascara,
        })))
    }

    /// `Err`: por que o rascunho foi recusado. O recusado não fica guardado.
    pub fn guardar_aviso(
        &self,
        pedido: &Pedido,
        resposta: &str,
        quem: &str,
    ) -> Result<Result<Aviso, Vec<String>>> {
        let texto = pedido.mascara.desmascarar(resposta.trim());
        let problemas = aviso_cliente::conferir(&texto, &pedido.fatos);
        if !problemas.is_empty() {
            return Ok(Err(problemas));
        }
        let aviso = Aviso {
            data: pedido.data,
            texto,
            por: quem.to_string(),
            em: Utc::now(),
        };
        guarda::mudar(&self.pasta, |dados| {
            let mut avisos = ler(&self.pasta)?;
            let Some(r) = dados.registros.iter().find(|r| r.id == pedido.id) else {
                anyhow::bail!("o item saiu do painel enquanto o rascunho era escrito");
            };
            // Dois pedidos ao mesmo tempo: vale o primeiro que ficou pronto.
            if let Some(pronto) = do_item(&avisos, r) {
                return Ok(Ok(pronto.clone()));
            }
            let guardado = Guardado {
                ato: Ato::de(r),
                aviso: aviso.clone(),
            };
            avisos.insert(r.id.clone(), guardado);
            avisos.retain(|id, _| dados.registros.iter().any(|r| r.id == *id));
            estado::gravar_json(&self.pasta.join("avisos.json"), &avisos)?;
            guarda::anotar(
                &self.pasta,
                &Acontecimento {
                    quando: aviso.em,
                    quem: quem.to_string(),
                    acao: "aviso".to_string(),
                    id: pedido.id.clone(),
                    vencimento: None,
                },
            )?;
            Ok(Ok(aviso))
        })
    }
}

pub(super) fn ler(pasta: &Path) -> Result<Avisos> {
    Ok(estado::ler_json(&pasta.join("avisos.json"))?.unwrap_or_default())
}

/// O rascunho deste andamento, mesmo que tenha sido pedido por outro item.
pub(super) fn do_item<'a>(avisos: &'a Avisos, r: &Registro) -> Option<&'a Aviso> {
    if avisos.is_empty() {
        return None;
    }
    let ato = Ato::de(r);
    let achado = avisos
        .get(&r.id)
        .or_else(|| avisos.values().find(|g| g.ato.mesmo(&ato)));
    achado.map(|g| &g.aviso)
}
