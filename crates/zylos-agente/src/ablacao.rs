//! F40.11: ablações do harness. O mesmo conjunto de tarefas roda com o harness completo e sem
//! um componente por vez, por modelo; cada medida vira uma linha JSONL (o registro de
//! ablações, `docs/benchmarks`, seção 6) e a comparação usa intervalos de confiança (F39.46):
//! um componente só é "descartável" quando a medida diz isso com dados suficientes.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{juiz, objetivo, pre_parada, Agente, Cerebro};

/// Liga no agente os componentes do harness completo, menos `sem`. O juiz de risco usa uma
/// instância limpa de `cerebro` (o mesmo modelo do agente).
pub fn aplicar(a: Agente, sem: Option<Componente>, cerebro: Arc<dyn Cerebro>) -> Agente {
    let liga = |c: Componente| sem != Some(c);
    let mut a = a
        .com_observacoes_antigas(if liga(Componente::ObservacoesAntigas) {
            2
        } else {
            0
        })
        .com_memoria_experiencial(liga(Componente::Experiencia))
        .com_catalogo_memoria(liga(Componente::CatalogoMemoria))
        .com_pre_parada(pre_parada::Config {
            testar: liga(Componente::PreParada),
            exigir_mudanca: false,
            simplificar: false,
            podar_testes: false,
        });
    if liga(Componente::JuizObjetivo) {
        a = a.com_juiz_objetivo(Arc::new(objetivo::JuizHeuristico));
    }
    if liga(Componente::LimitesAmbiente) {
        a = a.com_limites_ambiente(false, false);
    }
    if liga(Componente::JuizRisco) {
        a = a.com_juiz_risco(Arc::new(juiz::JuizLimpo::novo(cerebro)));
    }
    a
}

/// Componentes do harness que dá para tirar um por vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Componente {
    JuizObjetivo,
    PreParada,
    ObservacoesAntigas,
    Experiencia,
    CatalogoMemoria,
    LimitesAmbiente,
    JuizRisco,
}

impl Componente {
    pub const TODOS: [Componente; 7] = [
        Componente::JuizObjetivo,
        Componente::PreParada,
        Componente::ObservacoesAntigas,
        Componente::Experiencia,
        Componente::CatalogoMemoria,
        Componente::LimitesAmbiente,
        Componente::JuizRisco,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            Componente::JuizObjetivo => "juiz_objetivo",
            Componente::PreParada => "pre_parada",
            Componente::ObservacoesAntigas => "observacoes_antigas",
            Componente::Experiencia => "experiencia",
            Componente::CatalogoMemoria => "catalogo_memoria",
            Componente::LimitesAmbiente => "limites_ambiente",
            Componente::JuizRisco => "juiz_risco",
        }
    }
}

/// Uma linha do registro de ablações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Medida {
    pub modelo: String,
    /// `None` = harness completo.
    pub sem: Option<Componente>,
    pub tarefa: String,
    pub acertou: bool,
    pub falsas_conclusoes: u32,
    pub tokens: u64,
    pub custo_usd: Option<f64>,
    pub segundos: f64,
    /// Respostas do modelo na execução (passos de pensamento); 0 nos registros antigos.
    #[serde(default)]
    pub voltas: u32,
}

// peça solta: usada pelos exemplos de medição
pub fn linha_jsonl(m: &Medida) -> String {
    serde_json::to_string(m).unwrap_or_default()
}

/// Lê o registro; linhas vazias são puladas e as ilegíveis, contadas.
pub fn ler_jsonl(texto: &str) -> (Vec<Medida>, usize) {
    let mut ms = Vec::new();
    let mut ruins = 0;
    for l in texto.lines().filter(|l| !l.trim().is_empty()) {
        match serde_json::from_str(l) {
            Ok(m) => ms.push(m),
            Err(_) => ruins += 1,
        }
    }
    (ms, ruins)
}

/// Intervalo de Wilson de 95% para `k` acertos em `n`.
pub fn wilson(k: u32, n: u32) -> (f64, f64) {
    if n == 0 {
        return (0.0, 1.0);
    }
    let (z, n, p) = (1.96_f64, f64::from(n), f64::from(k) / f64::from(n));
    let z2 = z * z;
    let centro = p + z2 / (2.0 * n);
    let margem = z * ((p * (1.0 - p) + z2 / (4.0 * n)) / n).sqrt();
    let d = 1.0 + z2 / n;
    (
        ((centro - margem) / d).max(0.0),
        ((centro + margem) / d).min(1.0),
    )
}

/// Números de um braço (modelo, sem componente).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resumo {
    pub modelo: String,
    pub sem: Option<Componente>,
    pub n: u32,
    pub acertos: u32,
    pub taxa: f64,
    pub ic95: (f64, f64),
    pub tokens_medio: f64,
    pub voltas_medio: f64,
    pub falsas_por_execucao: f64,
}

/// Por modelo e depois completo antes dos braços sem componente (ordem do enum).
pub fn resumir(ms: &[Medida]) -> Vec<Resumo> {
    let mut grupos: BTreeMap<(String, Option<Componente>), Vec<&Medida>> = BTreeMap::new();
    for m in ms {
        grupos.entry((m.modelo.clone(), m.sem)).or_default().push(m);
    }
    grupos
        .into_iter()
        .map(|((modelo, sem), v)| {
            let n = v.len() as u32;
            let acertos = v.iter().filter(|m| m.acertou).count() as u32;
            let nf = f64::from(n.max(1));
            Resumo {
                modelo,
                sem,
                n,
                acertos,
                taxa: f64::from(acertos) / nf,
                ic95: wilson(acertos, n),
                tokens_medio: v.iter().map(|m| m.tokens as f64).sum::<f64>() / nf,
                voltas_medio: v.iter().map(|m| f64::from(m.voltas)).sum::<f64>() / nf,
                falsas_por_execucao: v
                    .iter()
                    .map(|m| f64::from(m.falsas_conclusoes))
                    .sum::<f64>()
                    / nf,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Conclusao {
    /// O componente melhora o acerto (o intervalo da diferença fica acima de zero).
    Ajuda,
    /// Tirar o componente melhora o acerto.
    Atrapalha,
    /// O intervalo cruza o zero: com estes dados não dá para dizer.
    SemDiferencaMedida,
    /// Menos de [`MIN_N`] execuções num dos braços.
    PoucosDados,
}

impl Conclusao {
    fn texto(self) -> &'static str {
        match self {
            Conclusao::Ajuda => "ajuda",
            Conclusao::Atrapalha => "atrapalha",
            Conclusao::SemDiferencaMedida => "sem diferença medida",
            Conclusao::PoucosDados => "poucos dados",
        }
    }
}

/// Completo contra "sem X" num modelo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparacao {
    pub modelo: String,
    pub componente: Componente,
    /// (acerto completo - acerto sem) em pontos percentuais.
    pub delta_pp: f64,
    pub ic95_pp: (f64, f64),
    /// Tokens médios do completo menos os do braço sem o componente.
    pub delta_tokens: f64,
    pub conclusao: Conclusao,
}

pub const MIN_N: u32 = 20;

/// Diferença de proporções pelo método de Newcombe (híbrido de Wilson).
pub fn comparar(resumos: &[Resumo]) -> Vec<Comparacao> {
    let mut out = Vec::new();
    for c in resumos.iter().filter(|r| r.sem.is_none()) {
        for s in resumos.iter().filter(|r| r.modelo == c.modelo) {
            let Some(componente) = s.sem else { continue };
            let (p1, (l1, u1), p2, (l2, u2)) = (c.taxa, c.ic95, s.taxa, s.ic95);
            let d = p1 - p2;
            let lo = d - ((p1 - l1).powi(2) + (u2 - p2).powi(2)).sqrt();
            let hi = d + ((u1 - p1).powi(2) + (p2 - l2).powi(2)).sqrt();
            let conclusao = if c.n < MIN_N || s.n < MIN_N {
                Conclusao::PoucosDados
            } else if lo > 0.0 {
                Conclusao::Ajuda
            } else if hi < 0.0 {
                Conclusao::Atrapalha
            } else {
                Conclusao::SemDiferencaMedida
            };
            out.push(Comparacao {
                modelo: c.modelo.clone(),
                componente,
                delta_pp: d * 100.0,
                ic95_pp: (lo * 100.0, hi * 100.0),
                delta_tokens: c.tokens_medio - s.tokens_medio,
                conclusao,
            });
        }
    }
    out
}

/// As duas tabelas em Markdown.
pub fn tabela(resumos: &[Resumo], comps: &[Comparacao]) -> String {
    let pct = |x: f64| format!("{:.1}", x * 100.0);
    let mut t = String::from(
        "| modelo | sem | n | acerto % (IC95) | tokens | voltas | falsas/exec |\n|---|---|---|---|---|---|---|\n",
    );
    for r in resumos {
        t.push_str(&format!(
            "| {} | {} | {} | {} ({}–{}) | {:.0} | {:.1} | {:.2} |\n",
            r.modelo,
            r.sem.map_or("completo", Componente::nome),
            r.n,
            pct(r.taxa),
            pct(r.ic95.0),
            pct(r.ic95.1),
            r.tokens_medio,
            r.voltas_medio,
            r.falsas_por_execucao
        ));
    }
    t.push_str(
        "\n| modelo | componente | Δ acerto pp (IC95) | Δ tokens | conclusão |\n|---|---|---|---|---|\n",
    );
    for c in comps {
        t.push_str(&format!(
            "| {} | {} | {:.1} ({:.1} a {:.1}) | {:.0} | {} |\n",
            c.modelo,
            c.componente.nome(),
            c.delta_pp,
            c.ic95_pp.0,
            c.ic95_pp.1,
            c.delta_tokens,
            c.conclusao.texto()
        ));
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(sem: Option<Componente>, i: usize, acertou: bool) -> Medida {
        Medida {
            modelo: "m".into(),
            sem,
            tarefa: format!("t{i}"),
            acertou,
            falsas_conclusoes: u32::from(!acertou),
            tokens: 100,
            custo_usd: None,
            segundos: 1.0,
            voltas: 2,
        }
    }

    #[test]
    fn intervalo_de_wilson() {
        assert_eq!(wilson(0, 0), (0.0, 1.0));
        let (lo, hi) = wilson(10, 10);
        assert!((hi - 1.0).abs() < 1e-9 && lo > 0.69);
        let (lo, hi) = wilson(5, 10);
        assert!(
            (lo - 0.237).abs() < 0.002 && (hi - 0.763).abs() < 0.002,
            "{lo} {hi}"
        );
    }

    #[test]
    fn jsonl_ida_e_volta() {
        let a = m(Some(Componente::JuizRisco), 1, true);
        let l = linha_jsonl(&a);
        assert!(!l.contains('\n') && l.contains("\"juiz_risco\""));
        let (ms, ruins) = ler_jsonl(&format!("{l}\nruim\n\n{l}\n"));
        assert_eq!((ms.len(), ruins), (2, 1));
        assert_eq!(ms[0], a);
    }

    #[test]
    fn compara_com_base_estatistica() {
        let mut d = Vec::new();
        d.extend((0..25).map(|i| m(None, i, true)));
        d.extend((0..25).map(|i| m(Some(Componente::PreParada), i, i < 5)));
        d.extend((0..25).map(|i| m(Some(Componente::JuizObjetivo), i, i < 24)));
        d.extend((0..10).map(|i| m(Some(Componente::Experiencia), i, i < 3)));
        let r = resumir(&d);
        assert_eq!(r[0].sem, None, "completo primeiro");
        let c = comparar(&r);
        let de = |x: Componente| c.iter().find(|c| c.componente == x).unwrap().conclusao;
        assert_eq!(de(Componente::PreParada), Conclusao::Ajuda);
        assert_eq!(de(Componente::JuizObjetivo), Conclusao::SemDiferencaMedida);
        assert_eq!(de(Componente::Experiencia), Conclusao::PoucosDados);
        let t = tabela(&r, &c);
        assert!(t.contains("| m | completo | 25 | 100.0"));
        assert!(t.contains("pre_parada") && t.contains("poucos dados"));
    }
}
