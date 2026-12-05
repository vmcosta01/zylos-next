### ARQUIVO: crates/zylos-evolucao/src/memoria.rs
```rust
//! 33.2 — Memórias por tenant em `memoria/<tenant>/memorias.md` e o trecho que entra no
//! começo de cada conversa.
//!
//! Formato novo: `- [tipo 0.NN] texto (AAAA-MM-DD)` (confiança do classificador, 1.00
//! quando o revisor já veio com o tipo). O parser de linhas antigas (`- [tipo] texto
//! (data)`) continua funcionando para dedupe e migração gradual.
//!
//! Só a camada de memória vai para o prompt do executor; a wiki fica com quem propõe
//! (34.20, refinamento §4.12: o executor não lê a wiki).

use chrono::NaiveDate;

use crate::conhecimento::Conhecimento;
use crate::erro::Resultado;
use crate::revisor::MemoriaAchada;
use crate::tipo_memoria::{self, TipoMemoria};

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

/// Tenta reconhecer um tipo válido (com ou sem acento). Retorna o nome sem acento.
fn tipo_valido(s: &str) -> Option<TipoMemoria> {
    let limpo = s.trim().to_lowercase();
    let sem_acento: String = limpo.chars().filter(|c| c.is_alphanumeric()).collect();
    match sem_acento.as_str() {
        "preferencia" => Some(TipoMemoria::Preferencia),
        "decisao" | "decisão" => Some(TipoMemoria::Decisao),
        "correcao" | "correção" => Some(TipoMemoria::Correcao),
        "descoberta" => Some(TipoMemoria::Descoberta),
        "problema" => Some(TipoMemoria::Problema),
        "fato" => Some(TipoMemoria::Fato),
        _ => None,
    }
}

/// Extrai `(tipo_sem_acento_ou_none, texto_normalizado)` de uma linha `- [...]`.
fn parse_linha(linha: &str) -> Option<(Option<TipoMemoria>, String)> {
    let sem_prefixo = linha.strip_prefix("- ")?;
    let (_, depois_do_tipo) = sem_prefixo.split_once("] ")?;
    let texto = depois_do_tipo
        .rsplit_once(" (")
        .map_or(depois_do_tipo, |(t, _)| t);
    let tipo = tipo_valido(texto);
    // Se for o formato antigo `[tipo]`, o tipo pode estar no início do texto antes do espaço real.
    // Para o formato novo `[tipo 0.NN]`, o tipo já foi consumido pelo split_once("] ").
    Some((tipo, normal(texto)))
}

/// Resolve o tipo final de uma memória nova vinda do revisor.
fn tipo_final(m: &MemoriaAchada) -> (TipoMemoria, f32) {
    match tipo_valido(&m.tipo) {
        Some(TipoMemoria::Fato) | None => {
            // Classifica; se cair em fato, mantém fato.
            let c = tipo_memoria::classificar(&m.texto);
            (c.tipo, c.confianca)
        }
        Some(t) => (t, 1.00),
    }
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
        .filter_map(|l| {
            if !l.starts_with("- ") {
                return None;
            }
            let (_, texto_n) = parse_linha(l)?;
            Some(texto_n)
        })
        .collect();
    let mut vistas = existentes;
    for m in novas {
        let n = normal(&m.texto);
        if n.is_empty() || vistas.contains(&n) {
            continue;
        }
        let (tipo, conf) = tipo_final(m);
        s.push_str(&format!(
            "- [{} {:.2}] {} ({})\n",
            tipo.as_str(),
            conf,
            m.texto.trim(),
            dia.format("%Y-%m-%d")
        ));
        vistas.push(n);
    }
    s
}

/// Escolhe as linhas de memória que entrarão no prompt, ordenadas por (prioridade do
/// tipo, mais nova primeiro), respeitando o orçamento de caracteres. Tipo desconhecido
/// conta como fato. Função pura (não lê disco) para facilitar testes.
pub fn escolher(linhas: &[&str], limite: usize) -> Vec<String> {
    #[derive(Clone, Copy)]
    struct Item<'a> {
        original: &'a str,
        tipo: TipoMemoria,
        data: &'a str,
    }

    let mut itens: Vec<Item> = Vec::with_capacity(linhas.len());
    for &l in linhas {
        let Some(sem_prefixo) = l.strip_prefix("- ") else {
            continue;
        };
        let Some((_, depois)) = sem_prefixo.split_once("] ") else {
            continue;
        };
        // data = último bloco `(AAAA-MM-DD)`
        let data = depois
            .rsplit_once(" (")
            .map(|(_, d)| d.strip_suffix(')').unwrap_or(""))
            .unwrap_or("");
        // tipo: preferencialmente o que veio no colchete (antigo: `- [tipo]`; novo: `- [tipo 0.NN]`).
        let colchete = sem_prefixo
            .split_once("]")
            .map_or("", |(t, _)| t);
        let tipo = tipo_valido(colchete).unwrap_or(TipoMemoria::Fato);
        itens.push(Item {
            original: l,
            tipo,
            data,
        });
    }

    // ordena: prioridade do tipo ASC, data DESC (mais nova primeiro), estável.
    itens.sort_by(|a, b| {
        let pa = tipo_memoria::prioridade(a.tipo);
        let pb = tipo_memoria::prioridade(b.tipo);
        pa.cmp(&pb).then_with(|| b.data.cmp(a.data))
    });

    let mut escolhidas: Vec<String> = Vec::new();
    let mut total = 0usize;
    for it in &itens {
        let ganho = it.original.len() + 1;
        if total + ganho > limite {
            continue;
        }
        total += ganho;
        escolhidas.push(it.original.to_string());
    }
    escolhidas
}

/// O trecho para o fim da mensagem de sistema, ou `None` se não há memórias.
pub fn para_prompt(c: &Conhecimento, tenant: &str) -> Resultado<Option<String>> {
    let Some(texto) = c.ler(&caminho(tenant))? else {
        return Ok(None);
    };
    let linhas: Vec<&str> = texto.lines().filter(|l| l.starts_with("- ")).collect();
    if linhas.is_empty() {
        return Ok(None);
    }
    let escolhidas = escolher(&linhas, LIMITE_PROMPT);
    if escolhidas.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "\n\n## O que você já aprendeu com esta pessoa\n\nMemórias de conversas anteriores (preferências e decisões primeiro; as mais novas valem mais; a pessoa pode corrigi-las):\n{}\n",
        escolhidas.join("\n")
    )))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn m(tipo: &str, texto: &str) -> MemoriaAchada {
        MemoriaAchada {
            tipo: tipo.into(),
            texto: texto.into(),
        }
    }

    #[test]
    fn junta_sem_repetir() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let a = juntar("", &[m("correcao", "A pessoa usa vírgula decimal.")], dia);
        let b = juntar(
            &a,
            &[
                m("correcao", "a pessoa usa vírgula decimal"),
                m("correcao", "A pessoa mora em Recife"),
            ],
            dia,
        );
        assert_eq!(b.matches("- [").count(), 2);
        assert!(b.contains("- [correcao 1.00] A pessoa mora em Recife (2026-12-02)"));
    }

    #[test]
    fn tipo_do_revisor_eh_respeitado() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let r = juntar("", &[m("preferencia", "A pessoa prefere respostas curtas")], dia);
        assert!(r.contains("- [preferencia 1.00] A pessoa prefere respostas curtas"));
        let r = juntar("", &[m("decisão", "Escolheu Postgres")], dia);
        assert!(r.contains("- [decisao 1.00] Escolheu Postgres"));
    }

    #[test]
    fn classificador_substitui_fato() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        // texto que o classificador real deve reconhecer como preferência.
        let r = juntar("", &[m("fato", "A pessoa prefere respostas curtas")], dia);
        // aceita qualquer confiança entre 0 e 1, mas o tipo não pode ser "fato".
        let linha = r
            .lines()
            .find(|l| l.starts_with("- ["))
            .expect("tem linha");
        assert!(!linha.contains("[fato "));
        assert!(linha.contains("[preferencia 0."));
    }

    #[test]
    fn formato_antigo_continua_deduplicando() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap_or_default();
        let antigo = "- [preferencia] A pessoa prefere respostas curtas (2026-12-01)\n";
        let r = juntar(antigo, &[m("preferencia", "A pessoa prefere respostas curtas")], dia);
        assert_eq!(r.matches("- [").count(), 1);
    }

    #[test]
    fn escolher_prioriza_preferencia_antiga_sobre_fatos_novos() {
        let linhas = vec![
            "- [fato 1.00] fato novo 1 (2026-12-05)",
            "- [fato 1.00] fato novo 2 (2026-12-05)",
            "- [fato 1.00] fato novo 3 (2026-12-05)",
            "- [preferencia 1.00] pref antiga (2026-11-01)",
        ];
        let refs: Vec<&str> = linhas.iter().map(|s| s.as_str()).collect();
        // orçamento cabe só uma linha longa: preferencia precisa entrar antes dos fatos.
        let esc = escolher(&refs, 60);
        assert!(!esc.is_empty());
        assert!(esc[0].contains("pref antiga"));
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
**Notas:**
- `tipo_valido` normaliza acentos para aceitar `decisão`/`correção` vindos do revisor e devolve `TipoMemoria` canônico sem acento (o `as_str()` do enum).
- `escolher` é pura (não lê disco) e ordena por `(prioridade, data DESC)`; linhas que não cabem no orçamento são simplesmente puladas, preservando a ordem de prioridade.
- `classificar` só é chamado quando o revisor não trouxe tipo ou trouxe "fato"; se cair em fato, o tipo fica fato com a confiança do classificador.
- Ajustei `junta_sem_repetir` para esperar `- [correcao 1.00]` (formato novo com confiança).
- Assumi que `tipo_memoria::classificar` está disponível conforme descrito e que `MemoriaAchada.texto` pode ser passado por referência.