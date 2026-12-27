//! 33.2 — Memórias por tenant em `memoria/<tenant>/memorias.md` e o trecho que entra no
//! começo de cada conversa.
//!
//! Formato: uma linha por memória, `- [tipo 0.NN] texto (AAAA-MM-DD)` (confiança do
//! classificador, 1.00 quando o revisor já veio com o tipo) e, quando o revisor a tirou de uma
//! conversa, ` ‹recibo SESSAO#POSICAO:HASH›` no fim (F56.2). Linhas antigas (`- [tipo] texto
//! (data)`) continuam lidas. O arquivo é texto puro de propósito: a pessoa pode ler e corrigir
//! no cockpit, e o diff no git é legível.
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
use crate::tipo_memoria::{self, TipoMemoria};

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
        "preferencia" | "preferência" => Some(TipoMemoria::Preferencia),
        "decisao" | "decisão" => Some(TipoMemoria::Decisao),
        "correcao" | "correção" => Some(TipoMemoria::Correcao),
        "descoberta" => Some(TipoMemoria::Descoberta),
        "problema" => Some(TipoMemoria::Problema),
        "fato" => Some(TipoMemoria::Fato),
        _ => None,
    }
}

/// Só o texto da memória numa linha de lista: sem `- `, tipo, data e recibo.
pub(crate) fn texto_da_linha(linha: &str) -> &str {
    let l = linha.strip_prefix("- ").unwrap_or(linha);
    let l = match l.strip_prefix('[').and_then(|r| r.split_once("] ")) {
        Some((_, resto)) => resto,
        None => l,
    };
    let l = separar_recibo(l).0;
    match l.rsplit_once(" (") {
        Some((texto, data))
            if data
                .strip_suffix(')')
                .is_some_and(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()) =>
        {
            texto
        }
        _ => l,
    }
}

/// Extrai `(tipo_sem_acento_ou_none, texto_normalizado)` de uma linha `- [...]`.
fn parse_linha(linha: &str) -> Option<(Option<TipoMemoria>, String)> {
    let sem_prefixo = linha.strip_prefix("- ")?;
    let (bloco_tipo, depois_do_tipo) = sem_prefixo.split_once("] ")?;
    // `[tipo]` (formato antigo) ou `[tipo 0.NN]` (novo).
    let nome = bloco_tipo
        .trim_start_matches('[')
        .split_whitespace()
        .next()
        .unwrap_or("");
    let depois_do_tipo = separar_recibo(depois_do_tipo).0;
    let texto = depois_do_tipo
        .rsplit_once(" (")
        .map_or(depois_do_tipo, |(t, _)| t);
    Some((tipo_valido(nome), normal(texto)))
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
            "- [{} {:.2}] {} ({})",
            tipo.as_str(),
            conf,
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
    // Do fim para o começo: no empate de tipo e dia, a mais nova (mais abaixo no arquivo)
    // vem primeiro, porque a ordenação abaixo é estável.
    for &l in linhas.iter().rev() {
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
        let colchete = sem_prefixo.split_once("]").map_or("", |(t, _)| t);
        let tipo_str = colchete.strip_prefix('[').unwrap_or(colchete);
        let tipo_nome = tipo_str.split_whitespace().next().unwrap_or("");
        let tipo = tipo_valido(tipo_nome).unwrap_or(TipoMemoria::Fato);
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
    let mut brutos = HashMap::new();
    let conferidas: Vec<&str> = linhas
        .into_iter()
        .filter(|l| match recibo_confere(c, tenant, l, &mut brutos) {
            Ok(()) => true,
            Err(motivo) => {
                tracing::warn!(%motivo, "memória com recibo que não confere fica fora do prompt");
                false
            }
        })
        .map(|l| separar_recibo(l).0)
        .collect();
    let escolhidas = escolher(&conferidas, LIMITE_PROMPT);
    if escolhidas.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "\n\n## O que você já aprendeu com esta pessoa\n\nMemórias de conversas anteriores (preferências e decisões primeiro; as mais novas valem mais; a pessoa pode corrigi-las):\n{}\n",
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

    fn m(tipo: &str, texto: &str) -> MemoriaAchada {
        MemoriaAchada {
            tipo: tipo.into(),
            texto: texto.into(),
            fala: None,
            recibo: None,
        }
    }

    #[test]
    fn junta_grava_o_recibo_sem_duplicar() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let com = |r: &str| MemoriaAchada {
            recibo: Some(r.into()),
            ..m("correcao", "A pessoa prefere respostas curtas")
        };
        let a = juntar("", &[com("s1#0:abcdef0123456789")], dia);
        assert!(a.contains(
            "- [correcao 1.00] A pessoa prefere respostas curtas (2026-12-02) ‹recibo s1#0:abcdef0123456789›"
        ));
        let b = juntar(&a, &[com("s2#1:1234567890abcdef")], dia);
        assert_eq!(b, a);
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
        let r = juntar(
            "",
            &[m("preferencia", "A pessoa prefere respostas curtas")],
            dia,
        );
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
        let linha = r.lines().find(|l| l.starts_with("- [")).expect("tem linha");
        assert!(!linha.contains("[fato "));
        assert!(linha.contains("[preferencia 0."));
    }

    #[test]
    fn formato_antigo_continua_deduplicando() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap_or_default();
        let antigo = "- [preferencia] A pessoa prefere respostas curtas (2026-12-01)\n";
        let r = juntar(
            antigo,
            &[m("preferencia", "A pessoa prefere respostas curtas")],
            dia,
        );
        assert_eq!(r.matches("- [").count(), 1);
    }

    #[test]
    fn escolher_prioriza_preferencia_antiga_sobre_fatos_novos() {
        let linhas = [
            "- [fato 1.00] fato novo 1 (2026-12-05)",
            "- [fato 1.00] fato novo 2 (2026-12-05)",
            "- [fato 1.00] fato novo 3 (2026-12-05)",
            "- [preferencia 1.00] pref antiga (2026-11-01)",
        ];
        let refs: Vec<&str> = linhas.to_vec();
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

    #[test]
    fn no_mesmo_dia_a_mais_nova_vem_primeiro_e_tipo_com_acento_vale() {
        let linhas = [
            "- [fato 1.00] primeira do dia (2026-12-05)",
            "- [fato 1.00] segunda do dia (2026-12-05)",
        ];
        let e = escolher(&linhas, LIMITE_PROMPT);
        assert!(e[0].contains("segunda"), "{e:?}");
        assert_eq!(tipo_valido("Preferência"), Some(TipoMemoria::Preferencia));
    }
}
