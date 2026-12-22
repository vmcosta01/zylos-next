//! 63.2 — Freio de gasto pelas janelas de cota do provedor.
//!
//! O [`crate::orcamento::OrcamentoDiario`] conta dólares que nós estimamos; o provedor conta
//! a cota dele em janelas próprias (5 h, semana, mês). Este módulo decide se a evolução pode
//! gastar olhando essas janelas: bloqueia pela **pior** janela (uso ≥ limiar ou estado
//! diferente de "ok") e trata "não consegui medir" como estado próprio, que também bloqueia
//! e não se confunde com "gastei demais".

use serde::{Deserialize, Serialize};

/// Uma janela de cota como o provedor informou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Janela {
    /// Nome legível ("5h", "semana", "mes").
    pub nome: String,
    /// Fração usada (0.0 a 1.0). `None` = o provedor não informou o uso desta janela.
    pub usado_fracao: Option<f64>,
    /// Estado que o provedor declarou ("ok", "limitado", ...).
    pub estado: String,
}

/// Decisão do freio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Freio {
    /// Todas as janelas abaixo do limiar e em "ok".
    Livre,
    /// A pior janela passou do limiar ou não está "ok".
    PorJanela { nome: String, fracao: Option<f64> },
    /// Não deu para medir a cota: bloqueia, mas não é "gastei demais".
    NaoMedido { motivo: String },
}

impl Freio {
    pub fn livre(&self) -> bool {
        matches!(self, Freio::Livre)
    }
}

/// Quem sabe ler a cota de um provedor.
pub trait MedidorCota {
    fn medir(&self) -> Result<Vec<Janela>, String>;
}

/// Arquivo da última medida, dentro da pasta de estado da evolução.
pub const ARQUIVO: &str = "cota.json";
/// Medida mais velha que isto não vale: a janela pode ter virado.
pub const VALIDADE_MINUTOS: i64 = 60;

/// A última medida gravada: as janelas e quando foram lidas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Medida {
    pub medido_em: chrono::DateTime<chrono::Utc>,
    pub janelas: Vec<Janela>,
    /// Gravada sozinha a partir dos cabeçalhos das respostas (não por alguém que mediu).
    #[serde(default)]
    pub automatica: bool,
}

/// A medida a partir das últimas respostas dos provedores ([`zylos_pensar::limites`]), só
/// com as levas dentro da validade. Janela com o nome do provedor na frente
/// (`anthropic/tokens`). `None`: nenhuma leva recente com cota legível.
pub fn medida_dos_cabecalhos(
    levas: &[zylos_pensar::limites::Leva],
    agora: chrono::DateTime<chrono::Utc>,
) -> Option<Medida> {
    let mut janelas = Vec::new();
    let mut mais_velha: Option<chrono::DateTime<chrono::Utc>> = None;
    for l in levas {
        let idade = agora - l.quando;
        if idade > chrono::Duration::minutes(VALIDADE_MINUTOS)
            || idade < -chrono::Duration::minutes(5)
        {
            continue;
        }
        let js = janelas_de_cabecalhos(&l.cabecalhos);
        if js.is_empty() {
            continue;
        }
        mais_velha = Some(mais_velha.map_or(l.quando, |m| m.min(l.quando)));
        janelas.extend(js.into_iter().map(|mut j| {
            j.nome = format!("{}/{}", l.provedor, j.nome);
            j
        }));
    }
    Some(Medida {
        medido_em: mais_velha?,
        janelas,
        automatica: true,
    })
}

/// Grava a medida (temporário + troca, para quem lê nunca pegar meio arquivo).
pub fn gravar(caminho: &std::path::Path, m: &Medida) -> Result<(), String> {
    if let Some(d) = caminho.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    // Nome temporário único também entre threads do mesmo processo.
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = caminho.with_extension(format!("json.{}.{n}.tmp", std::process::id()));
    let corpo = serde_json::to_vec_pretty(m).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, corpo).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })?;
    std::fs::rename(&tmp, caminho).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

/// Medidor que lê a última medida gravada em [`ARQUIVO`]. Ilegível ou velha = não medido.
pub struct MedidorArquivo {
    pub caminho: std::path::PathBuf,
    pub agora: chrono::DateTime<chrono::Utc>,
}

impl MedidorCota for MedidorArquivo {
    fn medir(&self) -> Result<Vec<Janela>, String> {
        let b = std::fs::read(&self.caminho)
            .map_err(|e| format!("não li {}: {e}", self.caminho.display()))?;
        let m: Medida =
            serde_json::from_slice(&b).map_err(|e| format!("medida de cota ilegível: {e}"))?;
        let idade = self.agora - m.medido_em;
        if idade > chrono::Duration::minutes(VALIDADE_MINUTOS)
            || idade < -chrono::Duration::minutes(5)
        {
            return Err(format!(
                "a medida de cota é de {}; velha demais para valer",
                m.medido_em
            ));
        }
        Ok(m.janelas)
    }
}

/// Janelas a partir dos cabeçalhos de limite que o provedor devolve em cada resposta
/// (`anthropic-ratelimit-<x>-limit/remaining` e `x-ratelimit-limit/remaining-<x>`).
/// Só entra a janela que tem os dois números, com limite maior que zero.
pub fn janelas_de_cabecalhos(cab: &[(String, String)]) -> Vec<Janela> {
    let valor = |nome: &str| {
        cab.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(nome))
            .and_then(|(_, v)| v.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v >= 0.0)
    };
    let mut v = Vec::new();
    for x in ["requests", "tokens", "input-tokens", "output-tokens"] {
        for (limite, resta) in [
            (
                format!("anthropic-ratelimit-{x}-limit"),
                format!("anthropic-ratelimit-{x}-remaining"),
            ),
            (
                format!("x-ratelimit-limit-{x}"),
                format!("x-ratelimit-remaining-{x}"),
            ),
        ] {
            if let (Some(l), Some(r)) = (valor(&limite), valor(&resta)) {
                if l > 0.0 {
                    v.push(Janela {
                        nome: x.to_string(),
                        usado_fracao: Some((1.0 - r / l).clamp(0.0, 1.0)),
                        estado: "ok".into(),
                    });
                }
            }
        }
    }
    v
}

/// Limiar padrão: a partir de 90% de uso numa janela, para.
pub const LIMIAR_PADRAO: f64 = 0.9;

/// Decide o freio a partir da medida. Erro, lista vazia ou janela sem uso informado viram
/// [`Freio::NaoMedido`]; janela fora de "ok" ou com uso ≥ `limiar` vira [`Freio::PorJanela`]
/// (a pior delas).
pub fn decidir(medida: Result<Vec<Janela>, String>, limiar: f64) -> Freio {
    let janelas = match medida {
        Err(motivo) => return Freio::NaoMedido { motivo },
        Ok(j) if j.is_empty() => {
            return Freio::NaoMedido {
                motivo: "o provedor não informou nenhuma janela".into(),
            }
        }
        Ok(j) => j,
    };
    let limiar = if limiar.is_finite() { limiar } else { 0.0 };
    let uso = |j: &Janela| j.usado_fracao.filter(|f| f.is_finite());
    // O provedor já disse que uma janela não está "ok": isso manda, mesmo sem uso informado.
    // Entre várias assim, a de maior uso.
    let fora_de_ok = janelas
        .iter()
        .filter(|j| !j.estado.trim().eq_ignore_ascii_case("ok"))
        .max_by(|a, b| uso(a).unwrap_or(1.0).total_cmp(&uso(b).unwrap_or(1.0)));
    if let Some(j) = fora_de_ok {
        return Freio::PorJanela {
            nome: j.nome.clone(),
            fracao: j.usado_fracao,
        };
    }
    let mut pior: Option<(&Janela, f64)> = None;
    for j in &janelas {
        let Some(fracao) = uso(j) else {
            return Freio::NaoMedido {
                motivo: format!("a janela {} veio sem uso medido", j.nome),
            };
        };
        if pior.is_none_or(|(_, p)| fracao > p) {
            pior = Some((j, fracao));
        }
    }
    match pior {
        Some((j, fracao)) if fracao >= limiar => Freio::PorJanela {
            nome: j.nome.clone(),
            fracao: Some(fracao),
        },
        _ => Freio::Livre,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cabecalhos_viram_janelas_e_arquivo_velho_nao_vale() {
        let cab: Vec<(String, String)> = [
            ("anthropic-ratelimit-tokens-limit", "1000"),
            ("anthropic-ratelimit-tokens-remaining", "50"),
            ("x-ratelimit-limit-requests", "100"),
            ("x-ratelimit-remaining-requests", "90"),
            ("anthropic-ratelimit-requests-limit", "0"),
            ("anthropic-ratelimit-requests-remaining", "0"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        let j = janelas_de_cabecalhos(&cab);
        assert_eq!(j.len(), 2, "{j:?}");
        assert!(matches!(
            decidir(Ok(j.clone()), LIMIAR_PADRAO),
            Freio::PorJanela { ref nome, .. } if nome == "tokens"
        ));

        let d = tempfile::tempdir().unwrap();
        let c = d.path().join(ARQUIVO);
        let agora = chrono::Utc::now();
        gravar(
            &c,
            &Medida {
                medido_em: agora,
                janelas: j.clone(),
                automatica: false,
            },
        )
        .unwrap();
        let m = MedidorArquivo {
            caminho: c.clone(),
            agora,
        };
        assert_eq!(m.medir().unwrap(), j);
        let velho = MedidorArquivo {
            caminho: c.clone(),
            agora: agora + chrono::Duration::hours(2),
        };
        assert!(matches!(
            decidir(velho.medir(), LIMIAR_PADRAO),
            Freio::NaoMedido { .. }
        ));
        std::fs::write(&c, "{meio").unwrap();
        assert!(matches!(
            decidir(m.medir(), LIMIAR_PADRAO),
            Freio::NaoMedido { .. }
        ));
    }

    fn j(nome: &str, f: Option<f64>, estado: &str) -> Janela {
        Janela {
            nome: nome.into(),
            usado_fracao: f,
            estado: estado.into(),
        }
    }

    #[test]
    fn todas_abaixo_do_limiar_e_ok_libera() {
        let f = decidir(
            Ok(vec![j("5h", Some(0.2), "ok"), j("semana", Some(0.5), "ok")]),
            0.9,
        );
        assert_eq!(f, Freio::Livre);
    }

    #[test]
    fn a_pior_janela_manda() {
        let f = decidir(
            Ok(vec![
                j("5h", Some(0.3), "ok"),
                j("semana", Some(0.95), "ok"),
                j("mes", Some(0.91), "ok"),
            ]),
            0.9,
        );
        assert_eq!(
            f,
            Freio::PorJanela {
                nome: "semana".into(),
                fracao: Some(0.95)
            }
        );
    }

    #[test]
    fn estado_diferente_de_ok_bloqueia_mesmo_com_uso_baixo() {
        let f = decidir(Ok(vec![j("5h", Some(0.1), "limitado")]), 0.9);
        assert!(matches!(f, Freio::PorJanela { ref nome, .. } if nome == "5h"));
    }

    #[test]
    fn estado_limitado_sem_uso_informado_e_bloqueio_por_janela() {
        let f = decidir(
            Ok(vec![j("5h", None, "ok"), j("mes", None, "limitado")]),
            0.9,
        );
        assert!(
            matches!(f, Freio::PorJanela { ref nome, .. } if nome == "mes"),
            "{f:?}"
        );
    }

    #[test]
    fn nao_medir_bloqueia_como_estado_proprio() {
        for medida in [
            Err("timeout".to_string()),
            Ok(vec![]),
            Ok(vec![j("5h", Some(0.1), "ok"), j("mes", None, "ok")]),
            Ok(vec![j("5h", Some(f64::NAN), "ok")]),
        ] {
            let f = decidir(medida, 0.9);
            assert!(matches!(f, Freio::NaoMedido { .. }), "{f:?}");
            assert!(!f.livre());
        }
    }

    #[test]
    fn medida_dos_cabecalhos_so_com_levas_recentes() {
        use zylos_pensar::limites::Leva;
        let agora = chrono::Utc::now();
        let leva = |p: &str, min: i64, resta: &str| Leva {
            provedor: p.into(),
            quando: agora - chrono::Duration::minutes(min),
            cabecalhos: vec![
                ("anthropic-ratelimit-tokens-limit".into(), "100".into()),
                ("anthropic-ratelimit-tokens-remaining".into(), resta.into()),
            ],
        };
        assert_eq!(medida_dos_cabecalhos(&[leva("a", 90, "1")], agora), None);
        let m = medida_dos_cabecalhos(&[leva("a", 10, "40"), leva("b", 90, "1")], agora).unwrap();
        assert!(m.automatica);
        assert_eq!(m.janelas.len(), 1);
        assert_eq!(m.janelas[0].nome, "a/tokens");
        assert!((m.janelas[0].usado_fracao.unwrap() - 0.6).abs() < 1e-9);
        assert_eq!(m.medido_em, agora - chrono::Duration::minutes(10));
    }
}
