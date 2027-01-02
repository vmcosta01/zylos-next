//! Orquestrador do laço de melhoria (34.18 + F36): liga portão, modos (36.8), teto por laço
//! (36.5), conferência contábil (36.6), refletor (36.4) e retomada (36.9).
//!
//! Quem propõe (um modelo, na prática) e quem avalia entram por traits ([`Proponente`] e
//! [`Avaliador`]); este módulo não chama modelo nenhum.
//!
//! Uma volta de [`rodar_laco`]:
//! 1. retoma o checkpoint do laço, se o heldout não mudou (hash dos casos);
//! 2. lê as lições do domínio (`wiki/experiencia/<dominio>.md`) e põe as edições que
//!    atrapalharam em `recusados` (o proponente recebe a lista para não repetir);
//! 3. abre o sub-teto do laço uma vez e o fecha em todos os caminhos;
//! 4. a cada rodada: propõe, roda o modo, confere a contabilidade, grava as lições e o
//!    checkpoint; para por paciência/rodadas, por orçamento ou por contabilidade errada.

use std::panic::AssertUnwindSafe;

use futures::FutureExt;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use async_trait::async_trait;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::autonomia::Acao;
use crate::conhecimento::{Escrita, Mudanca, Origem};
use crate::contabilidade::{
    conferir, hash_casos, registrar_incompleto, EsperadoLaco, RelatorioLaco,
};
use crate::erro::Resultado;
use crate::evolucao::Evolucao;
use crate::modos::{self, ModoLaco};
use crate::orcamento::OrcamentoLaco;
use crate::portao::{self, Avaliador, Candidato, CasoAval, Decisao, Laco, Placar, Regras};
use crate::refletor;
use crate::retomada::{self, Checkpoint};
use crate::seletor;
use crate::superficie;

/// Quem propõe os candidatos de uma rodada.
#[async_trait]
pub trait Proponente: Send + Sync {
    /// `prejudiciais` = chaves ([`crate::portao::chave`]) de edições que já atrapalharam.
    async fn propor(&self, rodada: u32, prejudiciais: &BTreeSet<String>) -> Vec<Candidato>;
}

/// Configuração de um laço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigLaco {
    /// Identidade do laço (nome do checkpoint).
    pub id: String,
    /// Domínio das lições (`wiki/experiencia/<dominio>.md`).
    pub dominio: String,
    pub modo: ModoLaco,
    /// Sub-teto do laço inteiro (36.5).
    pub sub_teto_usd: f64,
    pub usd_por_milhao: f64,
    pub suporte_do_alvo: usize,
    pub regras: Regras,
}

/// Por que o laço terminou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "fim", content = "problemas", rename_all = "snake_case")]
pub enum FimLaco {
    /// Paciência esgotada, fim das rodadas ou proponente sem ideias.
    Parou,
    /// O sub-teto do laço acabou.
    OrcamentoEsgotado,
    /// A conferência contábil falhou (36.6): nada desta rodada vale.
    Incompleto(Vec<String>),
}

/// O que o laço fez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelatorioFinal {
    pub fim: FimLaco,
    /// `Laco::rodada` ao parar: o portão conta uma rodada por candidato decidido (as de antes
    /// da retomada entram).
    pub rodadas: u32,
    pub aceitos: Vec<String>,
    /// Lições gravadas.
    pub licoes: usize,
    /// Gasto real do laço (confirmado no diário).
    pub gasto_usd: f64,
    /// Continuou de um checkpoint.
    pub retomado: bool,
}

/// Roda o laço até parar. Erro no meio deixa o checkpoint da última rodada completa para
/// retomar; fim normal apaga o checkpoint.
pub async fn rodar_laco(
    ev: &Evolucao,
    cfg: &ConfigLaco,
    prop: &dyn Proponente,
    av: &dyn Avaliador,
    casos: &[CasoAval],
    hoje: NaiveDate,
    adotar: &mut (dyn FnMut(&Candidato) + Send),
) -> Resultado<RelatorioFinal> {
    let hash = hash_casos(casos);
    let pasta = ev.pastas().lacos();
    let (mut laco, base, retomado) = match retomada::retomar(&pasta, &cfg.id, &hash)? {
        Some(cp) => (cp.laco, cp.placar_base, true),
        None => (Laco::default(), None, false),
    };
    // 71.33: o conjunto sem a skill é medido uma vez; a retomada traz a medida pronta.
    if cfg.regras.exigir_ganho_sobre_vazio && laco.vazio.is_none() {
        laco.vazio = portao::medir_vazio(av, casos, &cfg.regras).await;
    }

    let mut prejudiciais = BTreeSet::new();
    if let Some(md) = ev.conhecimento().ler(&refletor::caminho(&cfg.dominio))? {
        prejudiciais = refletor::prejudiciais(&md);
        refletor::carregar_no_laco(&mut laco, &md);
    }
    // 36.7: a superfície editável vale para o laço inteiro; erro no manifesto para o laço.
    let manifesto = superficie::carregar(&ev.pastas().superficie())?;

    let mut orc = OrcamentoLaco::abrir(ev.orcamento(), cfg.sub_teto_usd, hoje)?;
    let mut estado = Estado {
        laco,
        base,
        prejudiciais,
        aceitos: Vec::new(),
        licoes: 0,
    };
    // Um pânico dentro das rodadas não pode deixar a reserva presa no diário até o dia virar.
    let resultado = AssertUnwindSafe(rodadas(
        ev,
        cfg,
        prop,
        av,
        casos,
        &pasta,
        &hash,
        &manifesto,
        &mut estado,
        &mut orc,
        adotar,
    ))
    .catch_unwind()
    .await;
    let resultado = match resultado {
        Ok(r) => r,
        Err(painel) => {
            let _ = orc.fechar(ev.orcamento(), hoje);
            std::panic::resume_unwind(painel);
        }
    };
    let gasto_usd = orc.gasto_usd();
    let fechou = orc.fechar(ev.orcamento(), hoje);
    let fim = resultado?;
    gravar_auditoria(ev, &cfg.id, hoje, &mut estado.laco).await;
    fechou?;
    Ok(RelatorioFinal {
        fim,
        rodadas: estado.laco.rodada,
        aceitos: estado.aceitos,
        licoes: estado.licoes,
        gasto_usd,
        retomado,
    })
}

/// Por que cada proposta foi aceita ou recusada, em [`portao::CAMINHO_AUDITORIA`] (352). Não
/// gravar só deixa um aviso: o que o laço aceitou continua valendo.
async fn gravar_auditoria(ev: &Evolucao, id: &str, hoje: NaiveDate, laco: &mut Laco) {
    if laco.auditoria.is_empty() {
        return;
    }
    laco.auditoria.insert(
        0,
        format!("\n## {} · laço `{id}`\n", hoje.format("%d/%m/%Y")),
    );
    let Some(mut m) = laco.mudanca_de_auditoria() else {
        return;
    };
    m.motivo = format!("por que o laço {id} aceitou ou recusou cada proposta");
    if let Err(e) = ev.propor(Acao::Wiki, m).await {
        tracing::warn!(erro = %e, laco = %id, "os motivos do laço não foram gravados");
    }
}

struct Estado {
    laco: Laco,
    base: Option<Placar>,
    prejudiciais: BTreeSet<String>,
    aceitos: Vec<String>,
    licoes: usize,
}

#[allow(
    clippy::too_many_arguments,
    reason = "rodadas recebe evolução, config, proponente, casos e regras"
)]
async fn rodadas(
    ev: &Evolucao,
    cfg: &ConfigLaco,
    prop: &dyn Proponente,
    av: &dyn Avaliador,
    casos: &[CasoAval],
    pasta: &Path,
    hash: &str,
    manifesto: &superficie::ManifestoSuperficie,
    e: &mut Estado,
    orc: &mut OrcamentoLaco,
    adotar: &mut (dyn FnMut(&Candidato) + Send),
) -> Resultado<FimLaco> {
    while !e.laco.deve_parar(&cfg.regras) {
        // 71.33: com todos os casos passando não há o que ganhar.
        if cfg.regras.exigir_ganho_sobre_vazio
            && e.base
                .as_ref()
                .is_some_and(|b| !b.passou.is_empty() && b.taxa(|_| true) >= 1.0)
        {
            retomada::encerrar(pasta, &cfg.id)?;
            return Ok(FimLaco::Parou);
        }
        let rodada = e.laco.rodada;
        let cands = prop.propor(rodada, &e.prejudiciais).await;
        if cands.is_empty() {
            break;
        }
        // 36.7: fora da superfície editável, o candidato nem é avaliado.
        let cands: Vec<Candidato> = cands
            .into_iter()
            .filter(|c| match superficie::validar(manifesto, c) {
                Ok(()) => true,
                Err(motivo) => {
                    tracing::warn!(id = %c.id, %motivo, "candidato fora da superfície editável");
                    e.laco.auditoria.push(format!(
                        "- recusado `{}` {:?}/{}: fora do que pode ser editado: {motivo}",
                        c.id, c.superficie, c.modulo
                    ));
                    false
                }
            })
            .collect();
        if cands.is_empty() {
            // A rodada conta (o portão para por paciência/rodadas); sem isso, travaria.
            e.laco.rodada += 1;
            continue;
        }
        // 36.1: o avaliador só vê ids anônimos e proponente "cego"; a ordem é a embaralhada.
        let (cegos, por_id) = as_cegas(&cands, &seletor::semente(&cfg.id, rodada, &cfg.dominio));
        let ja_anotadas = e.laco.auditoria.len();
        let res = modos::rodar_com_base(
            cfg.modo,
            e.base.take(),
            av,
            &cegos,
            casos,
            cfg.suporte_do_alvo,
            &mut e.laco,
            &cfg.regras,
            orc,
            cfg.usd_por_milhao,
            &mut |c: &Candidato| {
                if let Some(original) = por_id.get(&c.id) {
                    adotar(original);
                }
            },
        )
        .await;
        // Volta aos ids originais antes de contabilidade, lições e relatório.
        let res = de_volta(res, &por_id);
        for linha in &mut e.laco.auditoria[ja_anotadas..] {
            for (cego, original) in &por_id {
                *linha = linha.replace(&format!("`{cego}`"), &format!("`{}`", original.id));
            }
        }

        // 36.6: todos os candidatos decididos, sem rótulo repetido, heldout intacto.
        // A contabilidade conta quem foi à avaliação (o cego tira repetidos).
        let composicoes = match cfg.modo {
            ModoLaco::Paralelo => 1,
            ModoLaco::Sequencial => cegos.len() as u32,
        };
        let esperado = EsperadoLaco {
            candidatos: cegos.len() as u32,
            composicoes,
            heldout_hash: hash.to_string(),
        };
        let feito = RelatorioLaco {
            rotulos: res.decisoes.iter().map(|(id, _)| id.clone()).collect(),
            composicoes: if res.decisoes.len() == cegos.len() {
                composicoes
            } else {
                0
            },
            heldout_hash: hash_casos(casos),
        };
        if let Err(problemas) = conferir(&esperado, &feito) {
            registrar_incompleto(&mut e.laco, &problemas);
            retomada::encerrar(pasta, &cfg.id)?;
            return Ok(FimLaco::Incompleto(problemas));
        }

        // 36.4: uma lição por candidato julgado, gravada na wiki do domínio.
        let mut linhas = String::new();
        for (id, b, n) in &res.placares {
            let Some(c) = cands.iter().find(|c| &c.id == id) else {
                continue;
            };
            if let Some(l) = refletor::refletir(&cfg.dominio, c, b, n) {
                if l.veredito == refletor::Efeito::Atrapalhou {
                    e.prejudiciais.insert(l.chave.clone());
                }
                let md = l.para_markdown();
                linhas.push_str(&md);
                if !md.ends_with('\n') {
                    linhas.push('\n');
                }
                e.licoes += 1;
            }
        }
        if !linhas.is_empty() {
            ev.propor(
                Acao::Wiki,
                Mudanca {
                    origem: Origem::automatica("laco-melhoria"),
                    motivo: format!("lições do laço {} na rodada {rodada}", cfg.id),
                    acao: Some("wiki".into()),
                    escritas: vec![Escrita::acrescentar(
                        refletor::caminho(&cfg.dominio),
                        linhas,
                    )],
                },
            )
            .await?;
        }

        e.aceitos.extend(res.aceitos.iter().cloned());
        let esgotou = res.decisoes.iter().any(
            |(_, d)| matches!(d, Decisao::Recusado { motivo } if motivo == modos::MOTIVO_SUB_TETO),
        );
        if esgotou {
            retomada::encerrar(pasta, &cfg.id)?;
            return Ok(FimLaco::OrcamentoEsgotado);
        }

        // 36.9: checkpoint da rodada completa (a base vai junto: a retomada não a roda).
        retomada::salvar(
            pasta,
            &Checkpoint {
                id: cfg.id.clone(),
                laco: e.laco.clone(),
                heldout_hash: hash.to_string(),
                semente_hex: None,
                placar_base: Some(res.base_final.clone()),
                atualizado: Utc::now(),
            },
        )?;
        e.base = Some(res.base_final);
    }
    retomada::encerrar(pasta, &cfg.id)?;
    Ok(FimLaco::Parou)
}

/// 36.1: anonimiza os candidatos para a avaliação e guarda o original por id cego.
fn as_cegas(
    cands: &[Candidato],
    semente: &[u8; 32],
) -> (Vec<Candidato>, BTreeMap<String, Candidato>) {
    let originais: BTreeMap<String, &Candidato> =
        cands.iter().map(|c| (portao::chave(c), c)).collect();
    let mut por_id = BTreeMap::new();
    let mut cegos = Vec::new();
    for (id, cego) in seletor::anonimizar(cands, None, semente) {
        if let Some(original) = originais.get(&portao::chave(&cego)) {
            por_id.insert(id.0, (*original).clone());
            cegos.push(cego);
        }
    }
    (cegos, por_id)
}

/// Devolve os ids originais a um resultado avaliado com ids cegos.
fn de_volta(
    res: modos::ResultadoModo,
    por_id: &BTreeMap<String, Candidato>,
) -> modos::ResultadoModo {
    let voltar = |id: &str| {
        por_id
            .get(id)
            .map(|c| c.id.clone())
            .unwrap_or_else(|| id.to_string())
    };
    modos::ResultadoModo {
        aceitos: res.aceitos.iter().map(|id| voltar(id)).collect(),
        decisoes: res
            .decisoes
            .into_iter()
            .map(|(id, d)| (voltar(&id), d))
            .collect(),
        placares: res
            .placares
            .into_iter()
            .map(|(id, b, n)| (voltar(&id), b, n))
            .collect(),
        ..res
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::autonomia::Politica;
    use crate::evolucao::{LivroEmMemoria, Pastas};
    use crate::portao::{AvaliadorIndisponivel, Rodagem, Superficie};
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    const HOJE: (i32, u32, u32) = (2026, 12, 4);

    fn hoje() -> NaiveDate {
        NaiveDate::from_ymd_opt(HOJE.0, HOJE.1, HOJE.2).expect("data")
    }

    fn casos() -> Vec<CasoAval> {
        ["c1", "c2", "c3", "c4"]
            .iter()
            .map(|id| CasoAval {
                id: (*id).into(),
                grupo: "g".into(),
                separado: false,
                marcas: vec![],
            })
            .collect()
    }

    fn cand(id: &str, texto: &str, rodada: u32) -> Candidato {
        Candidato {
            id: id.into(),
            superficie: Superficie::Skill,
            modulo: "relatorio".into(),
            texto: texto.into(),
            falha_alvo: "g".into(),
            proponente: "proponente".into(),
            tokens: 10,
            rodada,
            linhas_mudadas: 2,
            componente: None,
        }
    }

    /// Candidato de skill válido no manifesto padrão: frontmatter com name e description.
    fn cand_skill(id: &str, rodada: u32) -> Candidato {
        let texto = format!("---\nname: relatorio\ndescription: gera relatórios\n---\n{id}");
        cand(id, &texto, rodada)
    }

    /// Volta v (rodada 2v, o portão conta uma rodada por candidato): "conserta-2v" conserta
    /// c{v+3} (c3, c4); "quebra" quebra c1.
    struct Prop;
    #[async_trait]
    impl Proponente for Prop {
        async fn propor(&self, rodada: u32, _p: &BTreeSet<String>) -> Vec<Candidato> {
            vec![
                cand_skill(&format!("conserta-{rodada}"), rodada),
                cand_skill(&format!("quebra-{rodada}"), rodada),
            ]
        }
    }

    /// A base passa c1, c2 e o que já foi adotado; conta chamadas sem candidato.
    struct Aval {
        adotados: Arc<Mutex<BTreeSet<String>>>,
        sem_candidato: AtomicUsize,
        sem_skill: AtomicUsize,
    }

    impl Aval {
        fn novo() -> Self {
            Self {
                adotados: Arc::new(Mutex::new(BTreeSet::new())),
                sem_candidato: AtomicUsize::new(0),
                sem_skill: AtomicUsize::new(0),
            }
        }
        fn conserta(id: &str) -> Option<String> {
            let r: u32 = id.strip_prefix("conserta-")?.parse().ok()?;
            Some(format!("c{}", r / 2 + 3))
        }
    }

    #[async_trait]
    impl Avaliador for Aval {
        fn nome(&self) -> &str {
            "juiz"
        }
        async fn rodar(
            &self,
            caso: &CasoAval,
            c: Option<&Candidato>,
        ) -> Result<Rodagem, AvaliadorIndisponivel> {
            let adotados = self.adotados.lock().expect("trava").clone();
            let mut passa: BTreeSet<String> = ["c1".to_string(), "c2".to_string()].into();
            passa.extend(adotados.iter().filter_map(|a| Self::conserta(a)));
            match c {
                None => {
                    self.sem_candidato.fetch_add(1, Ordering::SeqCst);
                }
                Some(c) => {
                    // O avaliador só vê o id cego: o que conserta é o texto, não o id.
                    if c.texto.contains("quebra") {
                        passa.remove("c1");
                    }
                    passa.extend(c.texto.lines().last().and_then(Self::conserta));
                }
            }
            Ok(Rodagem {
                passou: passa.contains(&caso.id),
                tokens: 10,
                pronto_sem_prova: false,
                contaminada: false,
            })
        }
        async fn rodar_vazio(&self, _: &CasoAval) -> Result<Rodagem, AvaliadorIndisponivel> {
            self.sem_skill.fetch_add(1, Ordering::SeqCst);
            Ok(Rodagem {
                passou: true,
                tokens: 10,
                pronto_sem_prova: false,
                contaminada: false,
            })
        }
    }

    #[tokio::test]
    async fn avaliador_so_ve_id_cego_e_proponente_cego() {
        struct Espiao {
            vistos: Arc<Mutex<Vec<(String, String)>>>,
        }
        #[async_trait]
        impl Avaliador for Espiao {
            fn nome(&self) -> &str {
                "espiao"
            }
            async fn rodar(
                &self,
                _caso: &CasoAval,
                c: Option<&Candidato>,
            ) -> Result<Rodagem, AvaliadorIndisponivel> {
                if let Some(c) = c {
                    self.vistos
                        .lock()
                        .expect("trava")
                        .push((c.id.clone(), c.proponente.clone()));
                }
                Ok(rodagem_falsa())
            }
            async fn rodar_vazio(&self, _: &CasoAval) -> Result<Rodagem, AvaliadorIndisponivel> {
                Ok(rodagem_falsa())
            }
        }

        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let vistos = Arc::new(Mutex::new(Vec::new()));
        let av = Espiao {
            vistos: vistos.clone(),
        };
        let mut adotar = |_c: &Candidato| {};
        rodar_laco(
            &ev,
            &cfg("cego", 1, 0.25),
            &Prop,
            &av,
            &casos(),
            hoje(),
            &mut adotar,
        )
        .await
        .expect("laço");
        let vistos = vistos.lock().expect("trava");
        assert!(!vistos.is_empty());
        for (id, proponente) in vistos.iter() {
            assert!(id.starts_with("c-"), "id não cego: {id}");
            assert_eq!(proponente, "cego");
        }
    }

    /// Defeito 271: pelo laço inteiro, o ganho que só aparece nos casos comuns é aceito com o
    /// portão anti-sorte desligado e recusado com ele ligado.
    #[tokio::test]
    async fn anti_sorte_recusa_o_ganho_so_nos_casos_comuns() {
        for ligado in [false, true] {
            let dir = tempfile::tempdir().expect("tempdir");
            let ev = abrir(dir.path());
            let av = Aval::novo();
            let mut casos = casos();
            casos[1].separado = true;
            let mut c = cfg("s", 2, 0.25);
            c.regras.anti_sorte = ligado.then(Default::default);
            let adotados = av.adotados.clone();
            let mut adotar = |c: &Candidato| {
                let linha = c.texto.lines().last().unwrap().into();
                adotados.lock().expect("trava").insert(linha);
            };
            let r = rodar_laco(&ev, &c, &Prop, &av, &casos, hoje(), &mut adotar)
                .await
                .expect("laço");
            assert_eq!(r.aceitos.is_empty(), ligado);
        }
    }

    fn rodagem_falsa() -> Rodagem {
        Rodagem {
            passou: false,
            tokens: 10,
            pronto_sem_prova: false,
            contaminada: false,
        }
    }

    #[tokio::test]
    async fn candidato_acima_do_limite_do_manifesto_nao_e_avaliado() {
        struct PropGrande;
        #[async_trait]
        impl Proponente for PropGrande {
            async fn propor(&self, rodada: u32, _p: &BTreeSet<String>) -> Vec<Candidato> {
                let mut c = cand_skill(&format!("grande-{rodada}"), rodada);
                c.texto.push_str(&"x".repeat(12_001));
                vec![c]
            }
        }

        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let av = Aval::novo();
        let mut adotar = |_c: &Candidato| {};
        let r = rodar_laco(
            &ev,
            &cfg("grande", 2, 0.25),
            &PropGrande,
            &av,
            &casos(),
            hoje(),
            &mut adotar,
        )
        .await
        .expect("laço");
        assert_eq!(r.fim, FimLaco::Parou);
        assert_eq!(r.rodadas, 2);
        assert!(r.aceitos.is_empty());
        assert_eq!(av.sem_candidato.load(Ordering::SeqCst), 0);
        let t = ev
            .conhecimento()
            .ler(portao::CAMINHO_AUDITORIA)
            .expect("ler")
            .expect("motivos gravados");
        assert!(
            t.contains("`grande-0`") && t.contains("fora do que pode ser editado"),
            "{t}"
        );
    }

    #[tokio::test]
    async fn todos_recusados_termina_sem_travar() {
        struct PropVazia;
        #[async_trait]
        impl Proponente for PropVazia {
            async fn propor(&self, _rodada: u32, _p: &BTreeSet<String>) -> Vec<Candidato> {
                vec![cand("sem-frontmatter", "texto sem frontmatter", 0)]
            }
        }

        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let av = Aval::novo();
        let mut adotar = |_c: &Candidato| {};
        let r = rodar_laco(
            &ev,
            &cfg("recusados", 3, 0.25),
            &PropVazia,
            &av,
            &casos(),
            hoje(),
            &mut adotar,
        )
        .await
        .expect("laço");
        assert_eq!(r.fim, FimLaco::Parou);
        assert_eq!(r.rodadas, 3);
        assert!(r.aceitos.is_empty());
    }

    #[tokio::test]
    async fn quem_nao_supera_o_vazio_e_recusado_e_nada_e_adotado() {
        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let av = Aval::novo();
        let mut c = cfg("vazio", 4, 0.25);
        c.regras.exigir_ganho_sobre_vazio = true;
        let r = rodar(&ev, &c, &av).await;
        assert!(r.aceitos.is_empty(), "{:?}", r.aceitos);
        assert!(av.adotados.lock().expect("trava").is_empty());
        // O vazio é medido uma vez por laço, não uma por rodada.
        assert!(r.rodadas > 1);
        assert_eq!(av.sem_skill.load(Ordering::SeqCst), casos().len());
        // 352: o motivo de cada recusa fica gravado, com o nome que a proposta tinha.
        let t = ev
            .conhecimento()
            .ler(portao::CAMINHO_AUDITORIA)
            .expect("ler")
            .expect("motivos gravados");
        assert!(t.contains("· laço `vazio`"), "{t}");
        assert!(t.contains("não supera o conjunto vazio"), "{t}");
        assert!(t.contains("- recusado `conserta-"), "{t}");
    }

    fn cfg(id: &str, rodadas: u32, sub_teto: f64) -> ConfigLaco {
        ConfigLaco {
            id: id.into(),
            dominio: "relatorios".into(),
            modo: ModoLaco::Sequencial,
            sub_teto_usd: sub_teto,
            usd_por_milhao: 1000.0,
            suporte_do_alvo: 2,
            regras: Regras {
                k: 1,
                rodadas_total: rodadas,
                paciencia: 10,
                ..Regras::default()
            },
        }
    }

    fn abrir(dir: &Path) -> Evolucao {
        Evolucao::abrir(
            Pastas::na_casa(dir),
            Politica::default(),
            Arc::new(LivroEmMemoria::default()),
        )
        .expect("evolução")
    }

    async fn rodar(ev: &Evolucao, c: &ConfigLaco, av: &Aval) -> RelatorioFinal {
        let adotados = av.adotados.clone();
        let mut adotar = move |c: &Candidato| {
            adotados.lock().expect("trava").insert(c.id.clone());
        };
        rodar_laco(ev, c, &Prop, av, &casos(), hoje(), &mut adotar)
            .await
            .expect("laço")
    }

    #[tokio::test]
    async fn laco_completo_para_grava_licoes_e_nao_deixa_checkpoint() {
        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let av = Aval::novo();
        let r = rodar(&ev, &cfg("l1", 4, 0.25), &av).await;
        assert_eq!(r.fim, FimLaco::Parou);
        assert_eq!(
            r.aceitos,
            vec!["conserta-0".to_string(), "conserta-2".to_string()]
        );
        assert!(r.gasto_usd > 0.0);
        assert!(retomada::listar(&ev.pastas().lacos())
            .expect("listar")
            .is_empty());
        let md = ev
            .conhecimento()
            .ler(&refletor::caminho("relatorios"))
            .expect("ler")
            .expect("lições gravadas");
        assert!(md.contains("[atrapalhou]"), "{md}");
        // A edição que atrapalhou na rodada 0 vai para a próxima volta como prejudicial.
        let chave = crate::portao::chave(&cand_skill("quebra-0", 0));
        assert!(refletor::prejudiciais(&md).contains(&chave));
        // E o gasto confirmado saiu do diário, com a sobra do sub-teto devolvida.
        let s = ev.orcamento().situacao(hoje()).expect("situação");
        assert!((s.gasto_usd - r.gasto_usd).abs() < 1e-9 && s.reservado_usd.abs() < 1e-9);
    }

    #[tokio::test]
    async fn retomada_continua_da_rodada_sem_rodar_a_base_de_novo() {
        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        // "Caiu" depois da rodada 2: checkpoint com a base daquele ponto.
        let base = Placar {
            passou: BTreeMap::from([
                ("c1".to_string(), true),
                ("c2".to_string(), true),
                ("c3".to_string(), false),
                ("c4".to_string(), false),
            ]),
            ..Placar::default()
        };
        let cp = Checkpoint {
            id: "l2".into(),
            laco: Laco {
                rodada: 2,
                ..Laco::default()
            },
            heldout_hash: hash_casos(&casos()),
            semente_hex: None,
            placar_base: Some(base),
            atualizado: Utc::now(),
        };
        retomada::salvar(&ev.pastas().lacos(), &cp).expect("salvar");
        let av = Aval::novo();
        let r = rodar(&ev, &cfg("l2", 4, 0.25), &av).await;
        assert!(r.retomado);
        assert_eq!(r.rodadas, 4);
        assert_eq!(
            av.sem_candidato.load(Ordering::SeqCst),
            0,
            "a base não rodou de novo"
        );
    }

    #[tokio::test]
    async fn checkpoint_de_outro_heldout_e_ignorado() {
        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let cp = Checkpoint {
            id: "l3".into(),
            laco: Laco {
                rodada: 5,
                ..Laco::default()
            },
            heldout_hash: "outro".into(),
            semente_hex: None,
            placar_base: None,
            atualizado: Utc::now(),
        };
        retomada::salvar(&ev.pastas().lacos(), &cp).expect("salvar");
        let av = Aval::novo();
        let r = rodar(&ev, &cfg("l3", 2, 0.25), &av).await;
        assert!(!r.retomado);
        assert_eq!(r.rodadas, 2);
        assert!(av.sem_candidato.load(Ordering::SeqCst) > 0);
    }

    #[tokio::test]
    async fn sub_teto_pequeno_para_o_laco_e_o_dia_segue_com_saldo() {
        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let av = Aval::novo();
        // Base 4 casos × 10 tokens = US$ 0,04; cada candidato custa 0,05: só o 1º cabe.
        let r = rodar(&ev, &cfg("l4", 5, 0.10), &av).await;
        assert_eq!(r.fim, FimLaco::OrcamentoEsgotado);
        assert!(r.gasto_usd <= 0.10 + 1e-9);
        let s = ev.orcamento().situacao(hoje()).expect("situação");
        assert!(s.restante_usd >= 0.20 - 1e-9, "{s:?}");
        assert!(retomada::listar(&ev.pastas().lacos())
            .expect("listar")
            .is_empty());
    }

    #[tokio::test]
    async fn panico_no_proponente_libera_a_reserva() {
        struct PropPanico;

        #[async_trait]
        impl Proponente for PropPanico {
            async fn propor(&self, _rodada: u32, _p: &BTreeSet<String>) -> Vec<Candidato> {
                panic!("x")
            }
        }

        let dir = tempfile::tempdir().expect("tempdir");
        let ev = abrir(dir.path());
        let av = Aval::novo();
        let c = cfg("panico", 1, 0.25);
        let h = hoje();
        let antes = ev.orcamento().situacao(h).expect("situação antes");
        let mut adotar = |_c: &Candidato| {};
        let r = AssertUnwindSafe(rodar_laco(
            &ev,
            &c,
            &PropPanico,
            &av,
            &casos(),
            h,
            &mut adotar,
        ))
        .catch_unwind()
        .await;
        assert!(r.is_err(), "esperava pânico");
        let depois = ev.orcamento().situacao(h).expect("situação depois");
        assert_eq!(antes, depois);
    }
}
