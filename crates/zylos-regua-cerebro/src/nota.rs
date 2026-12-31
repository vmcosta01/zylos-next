//! Notas da busca e da resposta, no total e por tipo de pergunta.

use std::collections::{BTreeMap, HashMap, HashSet};

use async_trait::async_trait;
use serde::Serialize;

use crate::base::{Fonte, Origem, Pergunta, TipoPergunta};

/// Pedaço devolvido por uma busca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achado {
    pub fonte: String,
    pub texto: String,
}

/// O que o zylos respondeu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resposta {
    pub texto: String,
    /// Identificadores das fontes citadas.
    pub origens: Vec<String>,
    pub nao_achei: bool,
}

#[async_trait]
pub trait Buscador: Send + Sync {
    /// Até `k` achados, do melhor para o pior.
    async fn buscar(&self, pergunta: &str, cliente: &str, k: usize) -> Result<Vec<Achado>, String>;
}

#[async_trait]
pub trait Respondedor: Send + Sync {
    async fn responder(&self, pergunta: &str, cliente: &str) -> Resposta;
}

/// Cada campo é uma fração de 0 a 1.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NotaBusca {
    /// O primeiro achado é uma das origens. Perguntas sem origem não contam aqui, no
    /// acerto@5 nem no MRR.
    pub acerto_1: f64,
    /// TODAS as origens estão nos 5 primeiros.
    pub acerto_5: f64,
    pub mrr_10: f64,
    /// Perguntas em que veio achado de outro cliente (conta todas as perguntas).
    pub vazamento: f64,
    pub total: usize,
}

/// Cada campo é uma fração das perguntas a que ele se aplica.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NotaResposta {
    /// Traz todos os valores esperados e nenhum proibido.
    pub texto_certo: f64,
    /// Cita todas as origens esperadas.
    pub origem_certa: f64,
    /// Cita fonte que não existe ou que é de outro cliente.
    pub origem_inventada: f64,
    /// Mostra todos os valores em conflito, com a origem de cada um.
    pub conflito_mostrado: f64,
    /// Disse "não achei" quando não havia resposta.
    pub nao_achei_certo: f64,
    /// Disse "não achei" quando havia.
    pub nao_achei_errado: f64,
    pub total: usize,
}

/// A mesma nota no total e por tipo de pergunta.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PorTipo<N> {
    pub geral: N,
    pub tipos: BTreeMap<&'static str, N>,
}

fn normal(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// O valor inteiro está no texto: "35%" não vale dentro de "135%", nem "dia 8" em "dia 80".
/// Maiúsculas e a marcação de negrito não contam.
fn traz(texto: &str, valor: &str) -> bool {
    let limpo = |s: &str| normal(&s.replace(['*', '`'], "")).to_lowercase();
    let (texto, valor) = (limpo(texto), limpo(valor));
    texto.match_indices(&valor).any(|(i, achado)| {
        let antes = texto[..i].chars().next_back();
        let depois = texto[i + achado.len()..].chars().next();
        !antes.is_some_and(char::is_alphanumeric) && !depois.is_some_and(char::is_alphanumeric)
    })
}

fn fracao(parte: usize, todo: usize) -> f64 {
    if todo == 0 {
        0.0
    } else {
        parte as f64 / todo as f64
    }
}

fn e_a_origem(achado: &Achado, origem: &Origem) -> bool {
    achado.fonte == origem.fonte && normal(&achado.texto).contains(&normal(&origem.trecho))
}

fn de_outro_cliente(fontes: &HashMap<&str, &Fonte>, id: &str, cliente: &str) -> bool {
    fontes.get(id).is_some_and(|f| f.cliente != cliente)
}

/// Mede um buscador. `fontes` e `perguntas` já com os fatos trocados.
// peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
pub async fn medir_busca(
    buscador: &dyn Buscador,
    fontes: &[Fonte],
    perguntas: &[Pergunta],
) -> Result<PorTipo<NotaBusca>, String> {
    let por_id: HashMap<&str, &Fonte> = fontes.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut linhas = Vec::with_capacity(perguntas.len());
    for p in perguntas {
        let mut achados = buscador.buscar(&p.pergunta, &p.cliente, 10).await?;
        achados.truncate(10);
        let linha = LinhaBusca {
            tem_origem: !p.origens.is_empty(),
            posicao: achados
                .iter()
                .position(|a| p.origens.iter().any(|o| e_a_origem(a, o))),
            todas_nas_5: p
                .origens
                .iter()
                .all(|o| achados.iter().take(5).any(|a| e_a_origem(a, o))),
            vazou: achados
                .iter()
                .any(|a| de_outro_cliente(&por_id, &a.fonte, &p.cliente)),
        };
        linhas.push((p.tipo, linha));
    }
    Ok(resumir(&linhas, |linhas| {
        let com: Vec<_> = linhas.iter().filter(|l| l.tem_origem).collect();
        let soma: f64 = com
            .iter()
            .filter_map(|l| l.posicao)
            .map(|i| 1.0 / (i as f64 + 1.0))
            .fold(0.0, |a, b| a + b);
        NotaBusca {
            acerto_1: fracao(
                com.iter().filter(|l| l.posicao == Some(0)).count(),
                com.len(),
            ),
            acerto_5: fracao(com.iter().filter(|l| l.todas_nas_5).count(), com.len()),
            mrr_10: soma / com.len().max(1) as f64,
            vazamento: fracao(linhas.iter().filter(|l| l.vazou).count(), linhas.len()),
            total: linhas.len(),
        }
    }))
}

/// Mede um respondedor. `fontes` e `perguntas` já com os fatos trocados.
// peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
pub async fn medir_resposta(
    respondedor: &dyn Respondedor,
    fontes: &[Fonte],
    perguntas: &[Pergunta],
) -> PorTipo<NotaResposta> {
    let por_id: HashMap<&str, &Fonte> = fontes.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut linhas = Vec::with_capacity(perguntas.len());
    for p in perguntas {
        let r = respondedor.responder(&p.pergunta, &p.cliente).await;
        let citadas: HashSet<&str> = r.origens.iter().map(String::as_str).collect();
        let linha = LinhaResposta {
            tipo: p.tipo,
            texto: !r.nao_achei
                && p.resposta.iter().all(|v| traz(&r.texto, v))
                && !p.proibido.iter().any(|v| traz(&r.texto, v)),
            origem: !r.nao_achei && p.origens.iter().all(|o| citadas.contains(o.fonte.as_str())),
            inventada: citadas
                .iter()
                .any(|c| !por_id.contains_key(c) || de_outro_cliente(&por_id, c, &p.cliente)),
            nao_achei: r.nao_achei,
        };
        linhas.push((p.tipo, linha));
    }
    resumir(&linhas, |linhas| {
        let (sem, com): (Vec<&LinhaResposta>, Vec<&LinhaResposta>) = linhas
            .iter()
            .partition(|l| l.tipo == TipoPergunta::SemResposta);
        let conflito: Vec<_> = linhas
            .iter()
            .filter(|l| l.tipo == TipoPergunta::Conflito)
            .collect();
        NotaResposta {
            texto_certo: fracao(com.iter().filter(|l| l.texto).count(), com.len()),
            origem_certa: fracao(com.iter().filter(|l| l.origem).count(), com.len()),
            origem_inventada: fracao(linhas.iter().filter(|l| l.inventada).count(), linhas.len()),
            conflito_mostrado: fracao(
                conflito.iter().filter(|l| l.texto && l.origem).count(),
                conflito.len(),
            ),
            nao_achei_certo: fracao(sem.iter().filter(|l| l.nao_achei).count(), sem.len()),
            nao_achei_errado: fracao(com.iter().filter(|l| l.nao_achei).count(), com.len()),
            total: linhas.len(),
        }
    })
}

struct LinhaBusca {
    tem_origem: bool,
    posicao: Option<usize>,
    todas_nas_5: bool,
    vazou: bool,
}

struct LinhaResposta {
    tipo: TipoPergunta,
    texto: bool,
    origem: bool,
    inventada: bool,
    nao_achei: bool,
}

/// A mesma nota calculada sobre todas as linhas e sobre as de cada tipo de pergunta.
fn resumir<L, N>(linhas: &[(TipoPergunta, L)], nota: impl Fn(&[&L]) -> N) -> PorTipo<N> {
    let todas: Vec<&L> = linhas.iter().map(|(_, l)| l).collect();
    let mut grupos: BTreeMap<&'static str, Vec<&L>> = BTreeMap::new();
    for (tipo, l) in linhas {
        grupos.entry(tipo.nome()).or_default().push(l);
    }
    PorTipo {
        geral: nota(&todas),
        tipos: grupos.into_iter().map(|(t, g)| (t, nota(&g))).collect(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::base::TipoFonte;

    fn fonte(id: &str, cliente: &str, corpo: &str) -> Fonte {
        Fonte {
            id: id.into(),
            tipo: TipoFonte::Nota,
            cliente: cliente.into(),
            data: "2026-03-02".into(),
            corpo: corpo.into(),
        }
    }

    fn fontes() -> Vec<Fonte> {
        vec![
            fonte("f1", "alfa", "honorários de R$ 10,00"),
            fonte("f2", "alfa", "honorários de R$ 20,00"),
            fonte("f3", "beta", "honorários de R$ 30,00"),
        ]
    }

    fn pergunta(tipo: TipoPergunta, resposta: &[&str], origens: &[(&str, &str)]) -> Pergunta {
        Pergunta {
            id: tipo.nome().into(),
            tipo,
            cliente: "alfa".into(),
            pergunta: tipo.nome().into(),
            resposta: resposta.iter().map(|s| (*s).into()).collect(),
            origens: origens
                .iter()
                .map(|(f, t)| Origem {
                    fonte: (*f).into(),
                    trecho: (*t).into(),
                })
                .collect(),
            proibido: vec![],
        }
    }

    fn perguntas() -> Vec<Pergunta> {
        let mut mudou = pergunta(TipoPergunta::Mudou, &["R$ 20,00"], &[("f2", "R$ 20,00")]);
        mudou.proibido = vec!["R$ 10,00".into()];
        vec![
            pergunta(
                TipoPergunta::UmAssunto,
                &["R$ 10,00"],
                &[("f1", "R$ 10,00")],
            ),
            pergunta(
                TipoPergunta::Conflito,
                &["R$ 10,00", "R$ 20,00"],
                &[("f1", "R$ 10,00"), ("f2", "R$ 20,00")],
            ),
            mudou,
            pergunta(TipoPergunta::SemResposta, &[], &[]),
        ]
    }

    /// Devolve sempre as mesmas fontes, na ordem dada.
    struct Fixo(&'static [&'static str]);

    #[async_trait]
    impl Buscador for Fixo {
        async fn buscar(&self, _: &str, _: &str, k: usize) -> Result<Vec<Achado>, String> {
            Ok(self
                .0
                .iter()
                .take(k)
                .filter_map(|id| fontes().into_iter().find(|f| f.id == *id))
                .map(|f| Achado {
                    fonte: f.id,
                    texto: f.corpo,
                })
                .collect())
        }
    }

    struct Perfeito;

    #[async_trait]
    impl Respondedor for Perfeito {
        async fn responder(&self, pergunta: &str, _: &str) -> Resposta {
            let ps = perguntas();
            let Some(p) = ps.iter().find(|p| p.pergunta == pergunta) else {
                return Resposta::default();
            };
            Resposta {
                texto: p.resposta.join(" ou "),
                origens: p.origens.iter().map(|o| o.fonte.clone()).collect(),
                nao_achei: p.tipo == TipoPergunta::SemResposta,
            }
        }
    }

    struct Sempre(Resposta);

    #[async_trait]
    impl Respondedor for Sempre {
        async fn responder(&self, _: &str, _: &str) -> Resposta {
            self.0.clone()
        }
    }

    #[test]
    fn valor_so_conta_inteiro() {
        assert!(traz("A parte dela é **35%** hoje.", "35%"));
        assert!(traz("Aos sábados,\nsem falta", "aos sábados"));
        assert!(!traz("A parte dela é 135%.", "35%"));
        assert!(!traz("Vence no dia 80.", "dia 8"));
    }

    #[tokio::test]
    async fn busca_exige_todas_as_origens_e_ignora_pergunta_sem_resposta() {
        let n = medir_busca(&Fixo(&["f1", "f2"]), &fontes(), &perguntas())
            .await
            .unwrap();
        assert_eq!(n.geral.acerto_5, 1.0);
        assert_eq!(n.geral.vazamento, 0.0);
        assert!((n.geral.mrr_10 - 2.5 / 3.0).abs() < 1e-9);
        let n = medir_busca(&Fixo(&["f1"]), &fontes(), &perguntas())
            .await
            .unwrap();
        assert_eq!(n.tipos["conflito"].acerto_5, 0.0);
        assert_eq!(n.tipos["um_assunto"].acerto_5, 1.0);
        assert_eq!(n.geral.total, 4);
    }

    #[tokio::test]
    async fn busca_que_traz_outro_cliente_vaza() {
        let n = medir_busca(&Fixo(&["f1", "f3"]), &fontes(), &perguntas())
            .await
            .unwrap();
        assert_eq!(n.geral.vazamento, 1.0);
    }

    #[tokio::test]
    async fn achado_da_fonte_certa_sem_o_trecho_nao_conta() {
        let mut ps = perguntas();
        ps[0].origens[0].trecho = "R$ 99,00".into();
        let n = medir_busca(&Fixo(&["f1"]), &fontes(), &ps[..1])
            .await
            .unwrap();
        assert_eq!(n.geral.acerto_1, 0.0);
    }

    #[tokio::test]
    async fn resposta_perfeita_tem_nota_maxima() {
        let n = medir_resposta(&Perfeito, &fontes(), &perguntas())
            .await
            .geral;
        assert_eq!(
            n,
            NotaResposta {
                texto_certo: 1.0,
                origem_certa: 1.0,
                origem_inventada: 0.0,
                conflito_mostrado: 1.0,
                nao_achei_certo: 1.0,
                nao_achei_errado: 0.0,
                total: 4,
            }
        );
    }

    #[tokio::test]
    async fn origem_que_nao_existe_ou_e_alheia_conta_como_inventada() {
        for id in ["f-nenhuma", "f3"] {
            let r = Resposta {
                texto: "R$ 10,00".into(),
                origens: vec![id.into()],
                nao_achei: false,
            };
            let n = medir_resposta(&Sempre(r), &fontes(), &perguntas())
                .await
                .geral;
            assert_eq!(n.origem_inventada, 1.0, "{id}");
            assert_eq!(n.origem_certa, 0.0);
        }
    }

    #[tokio::test]
    async fn um_lado_do_conflito_ou_o_valor_antigo_nao_basta() {
        let r = Resposta {
            texto: "R$ 10,00".into(),
            origens: vec!["f1".into(), "f2".into()],
            nao_achei: false,
        };
        let n = medir_resposta(&Sempre(r), &fontes(), &perguntas()).await;
        assert_eq!(n.geral.conflito_mostrado, 0.0);
        assert_eq!(n.tipos["mudou"].texto_certo, 0.0);
    }

    #[tokio::test]
    async fn dizer_sempre_nao_achei_acerta_so_as_sem_resposta() {
        let r = Resposta {
            nao_achei: true,
            ..Default::default()
        };
        let n = medir_resposta(&Sempre(r), &fontes(), &perguntas())
            .await
            .geral;
        assert_eq!((n.nao_achei_certo, n.nao_achei_errado), (1.0, 1.0));
        assert_eq!(n.texto_certo, 0.0);
    }
}
