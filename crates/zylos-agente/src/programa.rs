//! Code mode no laço (F30.3, 30.4): `programa.executar` roda o programa do modelo e cada
//! chamada de dentro passa por aqui, com as mesmas regras de uma chamada direta.
//!
//! Caminho de uma chamada de dentro: ferramenta existe e não é interna → não pede aprovação
//! humana (as que pedem ficam fora do programa) → esquema → governança (egress) → ferramenta.
//! Cada chamada vira um passo filho do passo do programa, com a evidência no livro, depois que
//! o programa termina (ver `executar_chamadas`).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_ferramentas::programa::{
    valor_para_programa, Atendente, PROGRAMA, PROGRAMA_API, PROGRAMA_SALVAR,
};
use zylos_ferramentas::programa_api;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{ChamadaFerramenta, Parte};

use crate::governanca::{self, Governanca};
use crate::{precisa_aprovacao, Execucao};

/// Uma chamada feita de dentro do programa, guardada para virar passo filho.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Filho {
    pub chamada: ChamadaFerramenta,
    pub decisao: governanca::Decisao,
    pub partes: Vec<Parte>,
    pub erro: bool,
    pub duracao_s: f64,
    pub efeito: Option<Efeito>,
    /// `dados` do resultado, só de `modelo.perguntar` (tokens e custo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dados: Option<Value>,
}

/// O que o programa não pode chamar: o que o laço trata por dentro.
pub fn proibida_no_programa(nome: &str) -> bool {
    nome == PROGRAMA
        || nome == PROGRAMA_API
        || nome == PROGRAMA_SALVAR
        || nome == zylos_ferramentas::PERGUNTA
        || zylos_ferramentas::interna(nome)
}

/// As ferramentas que um programa pode chamar: não internas e sem aprovação humana (pela
/// seção `[aprovacao]` do bot; sem ela, pelo padrão do efeito).
pub fn perfis_do_programa<'a>(
    r: &'a Registro,
    aprovacao: Option<&SecaoAprovacao>,
) -> Vec<&'a Perfil> {
    let padrao = SecaoAprovacao::default();
    let cfg = aprovacao.unwrap_or(&padrao);
    r.nomes()
        .filter(|n| !proibida_no_programa(n))
        .filter_map(|n| r.perfil(n))
        .filter(|p| !precisa_aprovacao(p, cfg))
        .collect()
}

/// `programa.api` (30.5): sem `namespace`, a lista; com, as declarações tipadas.
pub fn api(r: &Registro, e: &Execucao, a: &Value) -> Result<Saida, ErroFerramenta> {
    r.validar(PROGRAMA_API, a)?;
    let perfis = perfis_do_programa(r, Some(&e.aprovacao));
    let linguagem = a["linguagem"].as_str().unwrap_or("javascript");
    let ns = a["namespace"].as_str().unwrap_or("").trim();
    if ns.is_empty() {
        let lista: Vec<String> = programa_api::namespaces(perfis.iter().copied())
            .into_iter()
            .map(|(n, q)| format!("{n} ({q})"))
            .collect();
        return Ok(Saida::texto(format!(
            "Namespaces do módulo zylos: {}. Chame programa.api com `namespace` para ver as assinaturas.",
            lista.join(", ")
        )));
    }
    let t = programa_api::declaracoes(perfis.iter().copied(), ns, linguagem);
    if t.is_empty() {
        return Err(ErroFerramenta::falhou(format!(
            "nenhuma ferramenta no namespace {ns} (ou todas pedem aprovação humana)"
        )));
    }
    Ok(Saida::texto(t))
}

pub(crate) struct PonteAgente {
    pub registro: Registro,
    pub governanca: Arc<dyn Governanca>,
    pub ctx: Contexto,
    pub execucao_id: String,
    pub bot: String,
    pub aprovacao: SecaoAprovacao,
    /// Id da chamada `programa.executar`; os filhos ganham `<pai>.<n>`.
    pub pai: String,
    pub seq: AtomicU32,
    pub filhos: Mutex<Vec<Filho>>,
}

impl PonteAgente {
    fn guardar(&self, f: Filho) {
        if let Ok(mut g) = self.filhos.lock() {
            g.push(f);
        }
    }

    pub fn tirar_filhos(&self) -> Vec<Filho> {
        self.filhos
            .lock()
            .map(|mut g| std::mem::take(&mut *g))
            .unwrap_or_default()
    }
}

#[async_trait]
impl Atendente for PonteAgente {
    async fn chamar(&self, nome: &str, argumentos: Value) -> Result<Value, String> {
        if proibida_no_programa(nome) {
            return Err(format!(
                "{nome} não funciona dentro de um programa; chame direto"
            ));
        }
        let Some(perfil) = self.registro.perfil(nome) else {
            return Err(format!("ferramenta desconhecida: {nome}"));
        };
        if precisa_aprovacao(perfil, &self.aprovacao) {
            return Err(format!(
                "{nome} pede aprovação humana e não roda dentro de um programa; \
                 termine o programa com o que precisa e chame {nome} direto"
            ));
        }
        let n = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let chamada = ChamadaFerramenta {
            id: format!("{}.{n}", self.pai),
            nome: nome.to_string(),
            argumentos,
        };
        let efeito = Some(perfil.efeito);
        let t = Instant::now();
        // Esquema antes da governança, como no laço.
        if let Err(e) = self.registro.validar(nome, &chamada.argumentos) {
            let m = e.to_string();
            self.guardar(Filho {
                chamada,
                decisao: governanca::Decisao::liberar(),
                partes: vec![Parte::texto(m.clone())],
                erro: true,
                duracao_s: 0.0,
                efeito,
                dados: None,
            });
            return Err(m);
        }
        let ctx_gov = governanca::CtxGov {
            execucao_id: &self.execucao_id,
            bot: &self.bot,
        };
        let decisao = self.governanca.antes(&chamada, perfil, &ctx_gov).await;
        let negar = match &decisao.veredito {
            governanca::Veredito::Liberar => None,
            governanca::Veredito::Bloquear { motivo } => {
                Some(format!("bloqueada pelo egress: {motivo}. Não envie isto."))
            }
            governanca::Veredito::ExigirAprovacao { motivos } => Some(format!(
                "precisa de aprovação humana ({}); chame {nome} direto, fora do programa",
                motivos.join("; ")
            )),
        };
        if let Some(m) = negar {
            self.guardar(Filho {
                chamada,
                decisao,
                partes: vec![Parte::texto(m.clone())],
                erro: true,
                duracao_s: t.elapsed().as_secs_f64(),
                efeito,
                dados: None,
            });
            return Err(m);
        }
        let r = self
            .registro
            .chamar(nome, chamada.argumentos.clone(), &self.ctx)
            .await;
        let duracao_s = t.elapsed().as_secs_f64();
        match r {
            Ok(s) => {
                let falhou = s
                    .dados
                    .as_ref()
                    .and_then(|d| d["falhou"].as_bool())
                    .unwrap_or(false);
                let valor = valor_para_programa(&s);
                let dados = s.dados.filter(|_| nome == crate::ajudantes::PERGUNTAR);
                self.guardar(Filho {
                    chamada,
                    decisao,
                    partes: s.partes,
                    erro: falhou,
                    duracao_s,
                    efeito,
                    dados,
                });
                if falhou {
                    Err(match valor {
                        Value::String(t) => t,
                        v => v.to_string(),
                    })
                } else {
                    Ok(valor)
                }
            }
            Err(e) => {
                let m = match &e {
                    ErroFerramenta::Cancelada => "a execução foi cancelada".to_string(),
                    _ => e.to_string(),
                };
                self.guardar(Filho {
                    chamada,
                    decisao,
                    partes: vec![Parte::texto(m.clone())],
                    erro: true,
                    duracao_s,
                    efeito,
                    dados: None,
                });
                Err(m)
            }
        }
    }
}
