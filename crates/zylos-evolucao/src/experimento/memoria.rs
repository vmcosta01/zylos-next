//! F65.9: memória das tentativas do laço noturno.
//!
//! Cada tentativa guarda o problema que ataca, o porquê, a nota prevista e a medida, com o
//! nome de quem propôs. O arquivo (`memoria.jsonl`) fica na pasta de saída do alvo, que é a
//! mesma de uma noite para outra: trocar de modelo ou de teste não começa do zero, porque o
//! laço lê a memória **antes da primeira ação** e a mostra ao propositor.
//!
//! O relatório da manhã ([`relatorio_manha`]) lista primeiro o que foi palpite (tentativa sem
//! porquê ou sem previsão), para a pessoa ver o que não tinha hipótese antes do que tinha.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Nome do arquivo da memória na pasta de saída do alvo.
pub const ARQUIVO: &str = "memoria.jsonl";
/// Quantas tentativas antigas vão para a pergunta do propositor.
pub const MAX_NA_PERGUNTA: usize = 20;

/// Uma tentativa lembrada.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tentativa {
    /// Quando terminou (RFC 3339).
    pub quando: String,
    /// Ramo do experimento (uma noite).
    pub ramo: String,
    /// Quem propôs (bot/modelo).
    pub propositor: String,
    pub n: u32,
    /// O problema que a tentativa ataca.
    #[serde(default)]
    pub problema: String,
    /// Por que a mudança deveria resolver.
    #[serde(default)]
    pub porque: String,
    /// Nota que o propositor previu.
    #[serde(default)]
    pub previsao: Option<f64>,
    /// Nota medida (vazia se não chegou a medir).
    #[serde(default)]
    pub medido: Option<f64>,
    /// Como terminou (texto curto do diário).
    pub desfecho: String,
    pub descricao: String,
    /// Selo da medição que deu a nota (70.5). Vazio nas tentativas de antes de ele existir.
    #[serde(default)]
    pub selo: String,
}

impl Tentativa {
    /// Sem porquê ou sem previsão: foi palpite.
    pub fn palpite(&self) -> bool {
        self.porque.trim().is_empty() || self.previsao.is_none()
    }
}

/// Caminho da memória na pasta de saída.
pub fn arquivo(pasta: &Path) -> PathBuf {
    pasta.join(ARQUIVO)
}

/// Lê a memória; linha estragada é pulada (uma queda no meio de uma gravação não apaga o resto).
pub fn ler(pasta: &Path) -> Vec<Tentativa> {
    let Ok(texto) = std::fs::read_to_string(arquivo(pasta)) else {
        return Vec::new();
    };
    texto
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Regra de migração (70.5): nota medida com outra régua não se compara com a de agora. A ideia
/// tentada continua na pergunta, sem os números; o arquivo não muda.
pub fn tirar_notas_de_outra_medicao(memoria: &mut [Tentativa], selo: &str) {
    for t in memoria.iter_mut().filter(|t| t.selo != selo) {
        t.previsao = None;
        t.medido = None;
        t.desfecho = "tentada com outra medição: a nota não se compara".into();
    }
}

/// Acrescenta uma tentativa (uma linha JSON).
pub fn anotar(pasta: &Path, t: &Tentativa) -> Result<(), String> {
    let linha = serde_json::to_string(t).map_err(|e| e.to_string())?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo(pasta))
        .map_err(|e| format!("não deu para abrir a memória: {e}"))?;
    writeln!(f, "{linha}").map_err(|e| format!("não deu para gravar a memória: {e}"))
}

fn numero(v: Option<f64>) -> String {
    v.map_or_else(|| "-".into(), |x| x.to_string())
}

fn uma_linha(t: &str) -> String {
    t.replace(['\t', '\n', '\r', '|'], " ")
}

/// O trecho da pergunta do propositor com as últimas tentativas lembradas.
pub fn para_a_pergunta(memoria: &[Tentativa]) -> String {
    if memoria.is_empty() {
        return String::new();
    }
    let inicio = memoria.len().saturating_sub(MAX_NA_PERGUNTA);
    let mut s = String::from(
        "Memória das tentativas anteriores (também de outras noites e de outros modelos; não \
         repita o que já falhou pelo mesmo porquê):\n\
         | propositor | problema | porquê | previsto | medido | desfecho |\n",
    );
    for t in &memoria[inicio..] {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            uma_linha(&t.propositor),
            uma_linha(if t.problema.is_empty() {
                &t.descricao
            } else {
                &t.problema
            }),
            uma_linha(if t.porque.is_empty() {
                "(palpite)"
            } else {
                &t.porque
            }),
            numero(t.previsao),
            numero(t.medido),
            uma_linha(&t.desfecho),
        ));
    }
    s.push('\n');
    s
}

/// Relatório da manhã: palpites primeiro, depois as tentativas com hipótese.
pub fn relatorio_manha(memoria: &[Tentativa], ramo: &str) -> String {
    let desta: Vec<&Tentativa> = memoria.iter().filter(|t| t.ramo == ramo).collect();
    let (palpites, hipoteses): (Vec<&Tentativa>, Vec<&Tentativa>) =
        desta.iter().partition(|t| t.palpite());
    let mut s = format!("# Experimento da noite ({ramo})\n\n");
    let mut secao = |titulo: &str, lista: &[&Tentativa]| {
        s.push_str(&format!("## {titulo} ({})\n\n", lista.len()));
        if lista.is_empty() {
            s.push_str("Nenhuma.\n\n");
            return;
        }
        s.push_str("| n | propositor | problema | porquê | previsto | medido | desfecho |\n|---|---|---|---|---|---|---|\n");
        for t in lista {
            s.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} |\n",
                t.n,
                uma_linha(&t.propositor),
                uma_linha(if t.problema.is_empty() {
                    &t.descricao
                } else {
                    &t.problema
                }),
                uma_linha(&t.porque),
                numero(t.previsao),
                numero(t.medido),
                uma_linha(&t.desfecho)
            ));
        }
        s.push('\n');
    };
    secao("Palpites (sem porquê ou sem previsão)", &palpites);
    secao("Com hipótese", &hipoteses);
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn t(n: u32, porque: &str, previsao: Option<f64>) -> Tentativa {
        Tentativa {
            ramo: "experimento/x".into(),
            propositor: "bot-a".into(),
            n,
            problema: format!("problema {n}"),
            porque: porque.into(),
            previsao,
            medido: Some(9.0),
            desfecho: "desfeita".into(),
            descricao: "troca".into(),
            ..Default::default()
        }
    }

    #[test]
    fn grava_le_e_pula_linha_estragada() {
        let d = tempfile::tempdir().unwrap();
        anotar(d.path(), &t(1, "cache quente", Some(8.0))).unwrap();
        std::fs::OpenOptions::new()
            .append(true)
            .open(arquivo(d.path()))
            .unwrap()
            .write_all(b"{meia linha\n")
            .unwrap();
        anotar(d.path(), &t(2, "", None)).unwrap();
        let m = ler(d.path());
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].previsao, Some(8.0));
        assert!(m[1].palpite());
    }

    #[test]
    fn nota_de_outra_medicao_nao_chega_ao_propositor() {
        let mut antiga = t(1, "cache quente", Some(8.0));
        antiga.selo = "regua-velha".into();
        antiga.desfecho = "aceita: 9".into();
        let mut atual = t(2, "menos cópias", Some(7.0));
        atual.selo = "regua-nova".into();
        let mut m = vec![antiga, atual.clone()];
        tirar_notas_de_outra_medicao(&mut m, "regua-nova");
        assert_eq!((m[0].medido, m[0].previsao), (None, None));
        assert!(!para_a_pergunta(&m[..1]).contains('9'));
        assert!(para_a_pergunta(&m[..1]).contains("cache quente"));
        assert_eq!(m[1], atual);
    }

    #[test]
    fn relatorio_da_manha_poe_palpites_primeiro() {
        let m = vec![
            t(1, "cache quente", Some(8.0)),
            t(2, "", Some(7.0)),
            t(3, "x", None),
        ];
        let r = relatorio_manha(&m, "experimento/x");
        let palpites = r.find("## Palpites").unwrap();
        let hipoteses = r.find("## Com hipótese").unwrap();
        assert!(palpites < hipoteses);
        assert!(
            r.contains("## Palpites (sem porquê ou sem previsão) (2)"),
            "{r}"
        );
        assert!(r.contains("## Com hipótese (1)"), "{r}");
        // A de hipótese aparece depois do título dela.
        assert!(r.find("problema 1").unwrap() > hipoteses);
        assert!(r.find("problema 2").unwrap() < hipoteses);
    }

    #[test]
    fn pergunta_leva_o_que_outros_modelos_tentaram() {
        let mut velho = t(1, "cache quente", Some(8.0));
        velho.propositor = "modelo-antigo".into();
        let p = para_a_pergunta(&[velho]);
        assert!(
            p.contains("modelo-antigo") && p.contains("cache quente"),
            "{p}"
        );
        assert_eq!(para_a_pergunta(&[]), "");
    }
}
