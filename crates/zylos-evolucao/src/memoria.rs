//! 33.2 — Memórias por tenant em `memoria/<tenant>/memorias.md` e o trecho que entra no
//! começo de cada conversa.
//!
//! Formato: uma linha por memória, `- [tipo] texto (AAAA-MM-DD)` e, quando o revisor a tirou de
//! uma conversa, ` ‹recibo SESSAO#POSICAO:HASH›` no fim (F56.2). O arquivo é texto puro de
//! propósito: a pessoa pode ler e corrigir no cockpit, e o diff no git é legível.
//!
//! O recibo aponta a fala da pessoa que justifica a memória. Na leitura ([`para_prompt`]) ele é
//! conferido de novo contra o rastro bruto da conversa: recibo que não bate deixa a linha fora do
//! prompt. Linha sem recibo (escrita pela pessoa no cockpit, ou de antes da 56.2) continua valendo.
//!
//! Só a camada de memória vai para o prompt do executor; a wiki fica com quem propõe
//! (34.20, refinamento §4.12: o executor não lê a wiki).

use std::collections::HashMap;

use chrono::NaiveDate;
use zylos_memory_system::write_gate::ReciboDeTrecho;

use crate::conhecimento::Conhecimento;
use crate::erro::Resultado;
use crate::revisor::{Conversa, MemoriaAchada};

/// Começo do sufixo do recibo numa linha de memória.
const MARCA_RECIBO: &str = " ‹recibo ";

/// A linha sem o sufixo do recibo, e o recibo (texto entre a marca e `›`), se houver.
fn separar_recibo(linha: &str) -> (&str, Option<&str>) {
    match linha.rsplit_once(MARCA_RECIBO) {
        Some((resto, r)) => (resto, Some(r.strip_suffix('›').unwrap_or(r))),
        None => (linha, None),
    }
}

/// Teto do trecho de memória no prompt, em caracteres.
pub const LIMITE_PROMPT: usize = 4_000;

/// Nome de pasta seguro (tenant, id de execução).
pub fn seguro(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    if t.is_empty() || t.chars().all(|c| c == '_') {
        "_".to_string()
    } else {
        t
    }
}

/// O arquivo de memórias de um tenant.
pub fn caminho(tenant: &str) -> String {
    format!("memoria/{}/memorias.md", seguro(tenant))
}

/// Uma memória pode ser guardada? Recusa vazio, longo e o que parece segredo.
pub fn aceitavel(texto: &str) -> bool {
    let t = texto.trim();
    if t.len() < 8 || t.chars().count() > 300 || t.contains('\n') {
        return false;
    }
    let baixo = t.to_lowercase();
    let palavras_segredo = [
        "senha",
        "password",
        "api key",
        "api_key",
        "apikey",
        "token",
        "secret",
        "cartão",
        "cartao",
        "cvv",
        "-----begin",
    ];
    if palavras_segredo.iter().any(|p| baixo.contains(p)) {
        return false;
    }
    // Sequência longa sem espaço com letras e dígitos (chave, hash, token).
    !t.split_whitespace().any(|w| {
        w.len() >= 24
            && w.chars().any(|c| c.is_ascii_digit())
            && w.chars().any(|c| c.is_ascii_alphabetic())
    })
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Junta memórias novas às atuais, sem repetir (compara o texto sem pontuação).
pub fn juntar(atual: &str, novas: &[MemoriaAchada], dia: NaiveDate) -> String {
    let mut s = if atual.trim().is_empty() {
        "# Memórias\n\n".to_string()
    } else {
        let mut a = atual.to_string();
        if !a.ends_with('\n') {
            a.push('\n');
        }
        a
    };
    let existentes: Vec<String> = atual
        .lines()
        .filter_map(|l| l.strip_prefix("- "))
        .map(|l| {
            let sem_tipo = l.split_once("] ").map_or(l, |(_, r)| r);
            let sem_tipo = separar_recibo(sem_tipo).0;
            let sem_data = sem_tipo.rsplit_once(" (").map_or(sem_tipo, |(t, _)| t);
            normal(sem_data)
        })
        .collect();
    let mut vistas = existentes;
    for m in novas {
        let n = normal(&m.texto);
        if n.is_empty() || vistas.contains(&n) {
            continue;
        }
        let tipo = match m.tipo.as_str() {
            "correcao" | "preferencia" | "fato" => m.tipo.as_str(),
            _ => "fato",
        };
        s.push_str(&format!(
            "- [{tipo}] {} ({})",
            m.texto.trim(),
            dia.format("%Y-%m-%d")
        ));
        if let Some(r) = &m.recibo {
            s.push_str(&format!("{MARCA_RECIBO}{r}›"));
        }
        s.push('\n');
        vistas.push(n);
    }
    s
}

/// O trecho para o fim da mensagem de sistema, ou `None` se não há memórias.
/// Quando passa do limite, ficam as mais novas (o fim do arquivo).
pub fn para_prompt(c: &Conhecimento, tenant: &str) -> Resultado<Option<String>> {
    let Some(texto) = c.ler(&caminho(tenant))? else {
        return Ok(None);
    };
    let linhas: Vec<&str> = texto.lines().filter(|l| l.starts_with("- ")).collect();
    if linhas.is_empty() {
        return Ok(None);
    }
    let mut escolhidas: Vec<&str> = Vec::new();
    let mut total = 0;
    let mut brutos = HashMap::new();
    for l in linhas.iter().rev() {
        if let Err(motivo) = recibo_confere(c, tenant, l, &mut brutos) {
            tracing::warn!(%motivo, "memória com recibo que não confere fica fora do prompt");
            continue;
        }
        let l = separar_recibo(l).0;
        if total + l.len() + 1 > LIMITE_PROMPT {
            break;
        }
        total += l.len() + 1;
        escolhidas.push(l);
    }
    if escolhidas.is_empty() {
        return Ok(None);
    }
    escolhidas.reverse();
    Ok(Some(format!(
        "\n\n## O que você já aprendeu com esta pessoa\n\nMemórias de conversas anteriores (as mais novas valem mais; a pessoa pode corrigi-las):\n{}\n",
        escolhidas.join("\n")
    )))
}

/// Confere o recibo de uma linha contra o rastro bruto da conversa (F56.2). Sem recibo = Ok.
/// `brutos` guarda as conversas já lidas nesta chamada (várias memórias da mesma execução).
fn recibo_confere(
    c: &Conhecimento,
    tenant: &str,
    linha: &str,
    brutos: &mut HashMap<String, Result<Conversa, String>>,
) -> Result<(), String> {
    let (sem_recibo, Some(texto)) = separar_recibo(linha) else {
        return Ok(());
    };
    let recibo = ReciboDeTrecho::de_texto(texto).ok_or("recibo ilegível")?;
    let mes = sem_recibo
        .rsplit_once(" (")
        .and_then(|(_, d)| d.get(..7))
        .ok_or("linha sem data")?;
    let bruto = format!(
        "bruto/{}/{mes}/{}.json",
        seguro(tenant),
        seguro(&recibo.sessao)
    );
    let conversa = brutos
        .entry(bruto)
        .or_insert_with_key(|caminho| ler_bruto(c, caminho))
        .as_ref()
        .map_err(Clone::clone)?;
    conversa.conferir_recibo(Some(&recibo))
}

fn ler_bruto(c: &Conhecimento, caminho: &str) -> Result<Conversa, String> {
    let json = c
        .ler(caminho)
        .map_err(|e| format!("rastro bruto ilegível: {e}"))?
        .ok_or("rastro bruto ausente")?;
    serde_json::from_str(&json).map_err(|e| format!("rastro bruto ilegível: {e}"))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn m(t: &str) -> MemoriaAchada {
        MemoriaAchada {
            tipo: "correcao".into(),
            texto: t.into(),
            fala: None,
            recibo: None,
        }
    }

    #[test]
    fn junta_grava_o_recibo_sem_duplicar() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let com = |r: &str| MemoriaAchada {
            recibo: Some(r.into()),
            ..m("A pessoa prefere respostas curtas")
        };
        let a = juntar("", &[com("s1#0:abcdef0123456789")], dia);
        assert!(a.contains(
            "- [correcao] A pessoa prefere respostas curtas (2026-12-02) ‹recibo s1#0:abcdef0123456789›"
        ));
        let b = juntar(&a, &[com("s2#1:1234567890abcdef")], dia);
        assert_eq!(b, a);
    }

    #[test]
    fn junta_sem_repetir() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let a = juntar("", &[m("A pessoa usa vírgula decimal.")], dia);
        let b = juntar(
            &a,
            &[
                m("a pessoa usa vírgula decimal"),
                m("A pessoa mora em Recife"),
            ],
            dia,
        );
        assert_eq!(b.matches("- [").count(), 2);
        assert!(b.contains("- [correcao] A pessoa mora em Recife (2026-12-02)"));
    }

    #[test]
    fn recusa_segredos_e_lixo() {
        assert!(aceitavel("A pessoa prefere respostas curtas"));
        assert!(!aceitavel("A senha do banco é 1234"));
        assert!(!aceitavel("A chave é sk-abc123def456ghi789jkl012mno"));
        assert!(!aceitavel("curto"));
        assert!(!aceitavel("linha\nquebrada aqui"));
    }

    #[test]
    fn tenant_seguro() {
        assert_eq!(caminho("../../x"), "memoria/______x/memorias.md");
        assert_eq!(caminho(""), "memoria/_/memorias.md");
        assert_eq!(caminho("acme-01"), "memoria/acme-01/memorias.md");
    }
}
