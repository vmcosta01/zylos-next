//! F52.6: modo sombra da F52. Cada item lê `ZYLOS_F52_<ITEM>` (`0`/`desligado`, `1`/`ligado`;
//! o resto, ou nada, é sombra): em sombra o item calcula e anuncia o que faria, sem mudar o
//! que vai ao modelo. Uma falha do mecanismo nunca quebra a execução ([`protegido`]), e o custo
//! do próprio mecanismo sai da economia mostrada ([`Balanco::liquida`]).
//!
//! [`reprocessar`] passa execuções gravadas (das mais antigas para as mais novas, cada uma uma
//! vez) pelos itens 52.1, 52.2 e 52.4 e devolve o [`Relatorio`] que o diagnóstico de custos
//! mostra: fatos aprendidos, o bloco que iria ao modelo, espirais, envelope e economia
//! líquida estimada. Nada é ligado aqui: ligar por padrão depende do A/B real (52.8).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::panic::{self, AssertUnwindSafe};

use serde::{Deserialize, Serialize};

use crate::f52_detectores::{self as detectores, Detector, Tipo};
use crate::f52_estagnacao::{self as estagnacao, Envelope};
use crate::f52_fatos::{Estado, Fato, Fatos};
use crate::tipos::{EstadoExecucao, Execucao, TipoPasso};

/// Os pesos decaem uma vez a cada tantas execuções reprocessadas.
pub const DECAIR_A_CADA: usize = 10;
/// Anúncios guardados no relatório (os mais recentes).
pub const MAX_ANUNCIOS: usize = 30;
/// Tamanho máximo da ação num anúncio.
const MAX_ACAO: usize = 160;

/// Como um item da F52 roda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    Desligado,
    Sombra,
    Ligado,
}

/// O modo a partir do valor da variável (`None` = ausente). Padrão: sombra.
pub fn modo_de(valor: Option<&str>) -> Modo {
    match valor.map(|v| v.trim().to_lowercase()).as_deref() {
        Some("0" | "desligado") => Modo::Desligado,
        Some("1" | "ligado") => Modo::Ligado,
        _ => Modo::Sombra,
    }
}

/// Itens ligados quando a variável está ausente, porque a medição real (52.8) mostrou ganho:
/// a poda (52.3) poupou ~35% da entrada sem perder acerto (decisão do Victor, 2026-12-16).
pub const LIGADOS_POR_PADRAO: &[&str] = &["poda"];

/// O modo do item, lido de `ZYLOS_F52_<ITEM>` (ex.: `ZYLOS_F52_FATOS`). Ausente: sombra, ou
/// ligado para os itens de [`LIGADOS_POR_PADRAO`]; `sombra` explícito volta à sombra.
pub fn modo(item: &str) -> Modo {
    let nome = format!("ZYLOS_F52_{}", item.to_uppercase());
    match std::env::var(nome).ok() {
        None if LIGADOS_POR_PADRAO.contains(&item) => Modo::Ligado,
        v => modo_de(v.as_deref()),
    }
}

/// Uma ação de um item, anunciada em uma linha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Anuncio {
    pub item: &'static str,
    pub acao: String,
    /// `false` em sombra (só calculou).
    pub agiu: bool,
}

impl Anuncio {
    pub fn linha(&self) -> String {
        let acao: String = self.acao.chars().take(MAX_ACAO).collect();
        if self.agiu {
            format!("[{}] {acao}", self.item)
        } else {
            format!("[sombra {}] faria: {acao}", self.item)
        }
    }
}

/// Economia estimada e custo do próprio mecanismo, em tokens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Balanco {
    pub economia_tokens: u64,
    pub custo_tokens: u64,
}

impl Balanco {
    /// Economia menos custo (pode ser negativa: aí o item não compensa).
    pub fn liquida(&self) -> i64 {
        let e = i64::try_from(self.economia_tokens).unwrap_or(i64::MAX);
        let c = i64::try_from(self.custo_tokens).unwrap_or(i64::MAX);
        e.saturating_sub(c)
    }

    pub fn somar(&mut self, outro: &Balanco) {
        self.economia_tokens = self.economia_tokens.saturating_add(outro.economia_tokens);
        self.custo_tokens = self.custo_tokens.saturating_add(outro.custo_tokens);
    }
}

/// Roda `f`; se entrar em pânico, avisa no log e devolve `None` em vez de derrubar a execução.
pub fn protegido<T>(item: &'static str, f: impl FnOnce() -> T) -> Option<T> {
    match panic::catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => Some(v),
        Err(_) => {
            tracing::warn!(item, "mecanismo da F52 falhou; a execução segue sem ele");
            None
        }
    }
}

/// O que o reprocessamento em sombra encontrou.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Relatorio {
    pub execucoes: usize,
    pub modo_fatos: Option<Modo>,
    /// Fatos por estado.
    pub candidatos: usize,
    pub ativos: usize,
    pub aposentados: usize,
    /// O bloco que iria ao modelo agora (52.1), se houver.
    pub bloco: Option<String>,
    /// Execuções marcadas como espiral (52.4).
    pub espirais: u32,
    /// Execuções que passaram do limite duro do envelope de então (52.4).
    pub alem_do_envelope: u32,
    pub envelope: Option<Envelope>,
    pub balanco: Balanco,
    pub economia_liquida: i64,
    /// Linhas de anúncio, as mais recentes.
    pub anuncios: Vec<String>,
}

/// Execuções lembradas para não aprender a mesma duas vezes.
pub const MAX_VISTAS: usize = 500;
/// Execuções concluídas lembradas para o envelope.
pub const MAX_SUCESSOS: usize = 200;

/// O que a F52 aprendeu de um bot: fatos com seus detectores (para conferir sem modelo),
/// execuções já vistas e passos das que deram certo. Guardado por bot em [`crate::f52_armazem`].
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Aprendizado {
    pub fatos: Fatos,
    pub detectores: BTreeMap<String, (Tipo, Detector)>,
    pub execucoes: u64,
    pub vistas: VecDeque<String>,
    pub sucessos: VecDeque<u32>,
    /// Uso de cada ferramenta nas execuções do bot (52.3).
    #[serde(default)]
    pub uso: crate::f52_poda::Uso,
}

/// O que aprender uma execução rendeu.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct Passo52 {
    pub anuncios: Vec<Anuncio>,
    pub balanco: Balanco,
    pub espiral: bool,
    pub alem_do_envelope: bool,
}

/// Uma chamada bash (comando e erro em minúsculas) com o custo do pensamento seguinte.
struct Chamada {
    texto: String,
    erro: bool,
    ok_comando: String,
    custo_seguinte: u64,
}

fn chamadas(e: &Execucao) -> Vec<Chamada> {
    let mut v: Vec<Chamada> = Vec::new();
    for (i, p) in e.passos.iter().enumerate() {
        let d = &p.detalhe;
        if p.tipo != TipoPasso::Ferramenta
            || !d["pai"].is_null()
            || !d["nome"]
                .as_str()
                .unwrap_or("")
                .starts_with("codigo.executar")
            || d["argumentos"]["linguagem"].as_str() != Some("bash")
        {
            continue;
        }
        let codigo = d["argumentos"]["codigo"]
            .as_str()
            .unwrap_or("")
            .to_lowercase();
        let erro = d["erro"].as_bool().unwrap_or(false);
        // O pensamento depois de uma falha é o que a falha custou (relido o contexto).
        let custo_seguinte = e.passos[i + 1..]
            .iter()
            .find(|q| q.tipo == TipoPasso::Pensamento)
            .and_then(|q| q.uso.as_ref())
            .map(|u| u.entrada + u.cache_lido + u.saida)
            .unwrap_or(0);
        v.push(Chamada {
            texto: format!(
                "{codigo}\n{}",
                d["erro_texto"].as_str().unwrap_or("").to_lowercase()
            ),
            erro,
            ok_comando: if erro { String::new() } else { codigo },
            custo_seguinte,
        });
    }
    v
}

fn chamadas_modelo(e: &Execucao) -> u64 {
    e.passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Pensamento)
        .count() as u64
}

/// O fato contradiz a execução? Programa ou host que o fato diz faltar funcionou.
fn contradiz(tipo: Tipo, det: &Detector, cs: &[Chamada]) -> bool {
    matches!(
        tipo,
        Tipo::FerramentaAusente | Tipo::HostRecusado | Tipo::ComandoAlternativo
    ) && cs.iter().any(|c| {
        !c.erro
            && match tipo {
                Tipo::HostRecusado => c.ok_comando.contains(&det.falha),
                _ => c.ok_comando.split_whitespace().next() == Some(det.falha.as_str()),
            }
    })
}

impl Aprendizado {
    /// Aprende uma execução (uma vez por id: repetir não muda nada) e diz o que a F52 faria.
    pub fn aprender(&mut self, e: &Execucao) -> Passo52 {
        let mut p = Passo52::default();
        if self.vistas.contains(&e.id) {
            return p;
        }
        self.vistas.push_back(e.id.clone());
        if self.vistas.len() > MAX_VISTAS {
            self.vistas.pop_front();
        }
        if self.execucoes > 0 && self.execucoes.is_multiple_of(DECAIR_A_CADA as u64) {
            self.fatos.decair();
        }
        self.execucoes += 1;
        let Some(cs) = protegido("52.6", || chamadas(e)) else {
            return p;
        };
        // 52.1 em sombra: o bloco que teria ido ao modelo nesta execução e o que teria
        // evitado. A pertinência conta para todo fato ativo (também os barrados no portão,
        // senão um fato barrado nunca mais teria amostras para voltar).
        let injetados: BTreeSet<String> = self
            .fatos
            .injetar()
            .into_iter()
            .map(|f| f.id.clone())
            .collect();
        if !injetados.is_empty() {
            let tokens: u64 = self.fatos.injetar().iter().map(|f| f.tokens() as u64).sum();
            p.balanco.custo_tokens += tokens * chamadas_modelo(e).max(1);
        }
        let ativos: Vec<Fato> = self
            .fatos
            .itens
            .values()
            .filter(|f| f.estado == Estado::Ativo)
            .cloned()
            .collect();
        for f in &ativos {
            let Some((_, det)) = self.detectores.get(&f.id) else {
                continue;
            };
            if !cs.iter().any(|c| c.texto.contains(&det.falha)) {
                continue;
            }
            let evitadas: Vec<&Chamada> = cs
                .iter()
                .filter(|c| c.erro && c.texto.contains(&det.falha))
                .collect();
            self.fatos
                .registrar_pertinencia(&f.id, !evitadas.is_empty());
            if !evitadas.is_empty() && injetados.contains(&f.id) {
                p.balanco.economia_tokens += evitadas.iter().map(|c| c.custo_seguinte).sum::<u64>();
                p.anuncios.push(Anuncio {
                    item: "52.1",
                    acao: format!(
                        "avisar \"{}\" em {} e poupar {} falha(s)",
                        f.texto,
                        e.id,
                        evitadas.len()
                    ),
                    agiu: false,
                });
            }
        }
        // 52.2: aprender com esta execução.
        for c in protegido("52.2", || detectores::detectar(e)).unwrap_or_default() {
            let risco = c.tipo == Tipo::HostRecusado;
            if let Some(id) = self.fatos.propor(&c.chave, &c.texto, risco) {
                self.detectores
                    .insert(id.clone(), (c.tipo, c.detector.clone()));
                if self.fatos.confirmar(&id, &e.id, None) {
                    p.anuncios.push(Anuncio {
                        item: "52.1",
                        acao: format!("ativar o fato \"{}\"", c.texto),
                        agiu: false,
                    });
                }
            }
        }
        let ativos: Vec<String> = self
            .fatos
            .itens
            .values()
            .filter(|f| f.estado == Estado::Ativo)
            .map(|f| f.id.clone())
            .collect();
        for id in ativos {
            let Some((tipo, det)) = self.detectores.get(&id) else {
                continue;
            };
            if contradiz(*tipo, det, &cs) && self.fatos.contradizer(&id) {
                p.anuncios.push(Anuncio {
                    item: "52.1",
                    acao: format!("aposentar o fato {id}: {} desmentiu", e.id),
                    agiu: false,
                });
            }
        }
        // 52.4: espiral e envelope (o envelope só usa execuções anteriores).
        if let Some(m) = protegido("52.4", || estagnacao::medir(e)) {
            if m.espiral {
                p.espiral = true;
                p.anuncios.push(Anuncio {
                    item: "52.4",
                    acao: format!(
                        "marcar espiral em {} ({} de {} falhas repetidas)",
                        e.id, m.repetidas, m.falhas
                    ),
                    agiu: false,
                });
            }
        }
        let passos = e.passos.len() as u32;
        let env = estagnacao::envelope(self.sucessos.make_contiguous());
        if estagnacao::passou_limite_duro(&env, passos) {
            p.alem_do_envelope = true;
            p.anuncios.push(Anuncio {
                item: "52.4",
                acao: format!("parar {} no limite duro ({passos} passos)", e.id),
                agiu: false,
            });
        }
        if e.estado == EstadoExecucao::Concluida {
            self.sucessos.push_back(passos);
            if self.sucessos.len() > MAX_SUCESSOS {
                self.sucessos.pop_front();
            }
        }
        p
    }
}

/// Passa execuções gravadas pela F52 em sombra (mais antigas primeiro; ids repetidos contam
/// uma vez, então reimportar não duplica confirmação).
pub fn reprocessar<'a>(execucoes: impl IntoIterator<Item = &'a Execucao>) -> Relatorio {
    let mut execs: Vec<&Execucao> = execucoes.into_iter().collect();
    execs.sort_by(|a, b| a.criada_em.cmp(&b.criada_em).then(a.id.cmp(&b.id)));
    let mut vistos = BTreeSet::new();
    execs.retain(|e| vistos.insert(e.id.clone()));

    let mut r = Relatorio {
        modo_fatos: Some(modo("fatos")),
        ..Default::default()
    };

    let mut ap = Aprendizado::default();
    let mut anuncios: Vec<Anuncio> = Vec::new();
    for e in &execs {
        let p = ap.aprender(e);
        r.balanco.somar(&p.balanco);
        r.espirais += u32::from(p.espiral);
        r.alem_do_envelope += u32::from(p.alem_do_envelope);
        anuncios.extend(p.anuncios);
    }

    r.execucoes = execs.len();
    for f in ap.fatos.itens.values() {
        match f.estado {
            Estado::Candidato => r.candidatos += 1,
            Estado::Ativo => r.ativos += 1,
            Estado::Aposentado => r.aposentados += 1,
        }
    }
    r.bloco = ap.fatos.bloco();
    r.envelope =
        Some(estagnacao::envelope(ap.sucessos.make_contiguous())).filter(|e| e.amostras > 0);
    r.economia_liquida = r.balanco.liquida();
    let pular = anuncios.len().saturating_sub(MAX_ANUNCIOS);
    r.anuncios = anuncios.iter().skip(pular).map(Anuncio::linha).collect();
    r
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::{json, Value};
    use zylos_pensar::conversa::UsoConversa;

    #[test]
    fn modo_de_cada_valor() {
        assert_eq!(modo_de(None), Modo::Sombra);
        assert_eq!(modo_de(Some("0")), Modo::Desligado);
        assert_eq!(modo_de(Some(" Desligado ")), Modo::Desligado);
        assert_eq!(modo_de(Some("1")), Modo::Ligado);
        assert_eq!(modo_de(Some("ligado")), Modo::Ligado);
        assert_eq!(modo_de(Some("talvez")), Modo::Sombra);
        assert_eq!(modo_de(Some("sombra")), Modo::Sombra);
        assert!(LIGADOS_POR_PADRAO.contains(&"poda"));
    }

    #[test]
    fn linha_do_anuncio() {
        let mut a = Anuncio {
            item: "52.1",
            acao: "x".repeat(300),
            agiu: false,
        };
        assert!(a.linha().starts_with("[sombra 52.1] faria: x"));
        assert_eq!(
            a.linha().chars().count(),
            "[sombra 52.1] faria: ".len() + MAX_ACAO
        );
        a.agiu = true;
        a.acao = "ativou".into();
        assert_eq!(a.linha(), "[52.1] ativou");
    }

    #[test]
    fn liquida_pode_ser_negativa() {
        let mut b = Balanco {
            economia_tokens: 10,
            custo_tokens: 30,
        };
        assert_eq!(b.liquida(), -20);
        b.somar(&Balanco {
            economia_tokens: 25,
            custo_tokens: 0,
        });
        assert_eq!(b.liquida(), 5);
    }

    #[test]
    fn panico_do_mecanismo_vira_none() {
        assert_eq!(protegido("52.6", || 7), Some(7));
        let r: Option<u8> = protegido("52.6", || panic!("quebrou"));
        assert!(r.is_none());
    }

    pub(crate) fn exec(id: &str, minuto: i64, passos: &[(TipoPasso, Value)]) -> Execucao {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.id = id.into();
        e.criada_em =
            chrono::DateTime::from_timestamp(1_800_000_000 + minuto * 60, 0).unwrap_or_default();
        e.estado = EstadoExecucao::Concluida;
        for (tipo, d) in passos {
            let i = e.novo_passo(*tipo, d.clone());
            if *tipo == TipoPasso::Pensamento {
                e.passos[i].uso = Some(UsoConversa {
                    entrada: 1_000,
                    ..Default::default()
                });
            }
            e.fechar_passo(i);
        }
        e
    }

    pub(crate) fn bash(codigo: &str, erro: Option<&str>) -> (TipoPasso, Value) {
        let mut d = json!({
            "nome": "codigo.executar",
            "argumentos": {"linguagem": "bash", "codigo": codigo},
            "erro": erro.is_some(),
        });
        if let Some(t) = erro {
            d["erro_texto"] = json!(t);
        }
        (TipoPasso::Ferramenta, d)
    }

    pub(crate) fn pensar() -> (TipoPasso, Value) {
        (TipoPasso::Pensamento, json!({}))
    }

    /// Uma execução que tropeça no `pytest` ausente e depois acerta com `python -m pytest`.
    pub(crate) fn tropeco(id: &str, minuto: i64) -> Execucao {
        exec(
            id,
            minuto,
            &[
                pensar(),
                bash("pytest tests/", Some("bash: pytest: command not found")),
                pensar(),
                bash("python -m pytest tests/", None),
                pensar(),
            ],
        )
    }

    #[test]
    fn fato_entra_na_terceira_e_a_quarta_mostraria_economia() {
        let es: Vec<Execucao> = (0..4).map(|i| tropeco(&format!("e{i}"), i)).collect();
        let r = reprocessar(es.iter().take(2));
        assert_eq!((r.candidatos, r.ativos), (1, 0));
        let r = reprocessar(es.iter().take(3));
        assert_eq!(r.ativos, 1);
        assert!(r
            .bloco
            .as_deref()
            .is_some_and(|b| b.contains("python -m pytest")));
        assert_eq!(
            r.balanco.economia_tokens, 0,
            "o fato ainda não tinha ido a nenhuma"
        );
        let r = reprocessar(es.iter());
        // Na 4ª o fato teria evitado a falha: poupa o pensamento seguinte (1 000) e custa o
        // bloco nas 3 chamadas ao modelo.
        assert_eq!(r.balanco.economia_tokens, 1_000);
        assert!(r.balanco.custo_tokens > 0 && r.economia_liquida > 0);
        assert!(r.anuncios.iter().all(|l| l.starts_with("[sombra 52.")));
        assert!(r
            .bloco
            .as_deref()
            .is_some_and(|b| b.split('\n').count() <= 5));
    }

    #[test]
    fn reimportar_nao_conta_duas_vezes() {
        let es: Vec<Execucao> = (0..2).map(|i| tropeco(&format!("e{i}"), i)).collect();
        let dobrado: Vec<&Execucao> = es.iter().chain(es.iter()).collect();
        let r = reprocessar(dobrado);
        assert_eq!(r.execucoes, 2);
        assert_eq!(r.ativos, 0);
    }

    #[test]
    fn contradicao_aposenta_o_fato() {
        let mut es: Vec<Execucao> = (0..3).map(|i| tropeco(&format!("e{i}"), i)).collect();
        es.push(exec("e9", 9, &[pensar(), bash("pytest tests/", None)]));
        let r = reprocessar(es.iter());
        assert_eq!((r.ativos, r.aposentados), (0, 1));
        assert!(r.bloco.is_none());
    }

    #[test]
    fn espiral_e_anunciada() {
        let erro = Some("error[E0425]: cannot find value `x`");
        let e = exec(
            "s",
            0,
            &[
                bash("cargo build", erro),
                bash("cargo build", erro),
                bash("cargo build", erro),
            ],
        );
        let r = reprocessar([&e]);
        assert_eq!(r.espirais, 1);
        assert!(r.anuncios.iter().any(|l| l.starts_with("[sombra 52.4]")));
    }
}
