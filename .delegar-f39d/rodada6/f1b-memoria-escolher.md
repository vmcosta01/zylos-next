Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório, o transporte perde linhas curtas, por isso cada edição vai numa linha só):
Responda SÓ com linhas JSON (JSONL), uma por edição, sem cerca de código, sem texto antes ou depois:
{"arquivo":"caminho/do/arquivo.rs","antes":"trecho EXATO do arquivo atual","depois":"trecho novo"}
- "antes": linhas inteiras copiadas exatamente (espaços inclusive), o menor trecho que seja ÚNICO no arquivo; quebras de linha como \n dentro da string JSON.
- "depois": o trecho novo completo, sem omitir linhas.
- Para criar um arquivo novo: {"arquivo":"caminho","novo":"conteúdo completo"}.
- Para acrescentar no fim de um arquivo: {"arquivo":"caminho","fim":"texto"}.
- Na última linha, opcional: {"notas":"até 3 frases"}.

=== ESPECIFICAÇÃO ORIGINAL ===
TAREFA:
Item F39.61, parte 2: ligar o classificador de tipo de memória no arquivo de memórias do bot. Já existe `crates/zylos-evolucao/src/tipo_memoria.rs` com `pub enum TipoMemoria { Preferencia, Decisao, Correcao, Descoberta, Problema, Fato }` (`as_str()` dá "preferencia", "decisao", "correcao", "descoberta", "problema", "fato"; `FromStr`), `pub fn classificar(texto: &str) -> Classificacao` (`Classificacao { tipo, confianca: f32 }`) e `pub fn prioridade(t: TipoMemoria) -> u8` (0 = vem primeiro).
Reescreva `crates/zylos-evolucao/src/memoria.rs` (abaixo, completo) mudando só:
1. `juntar`: o tipo vem do revisor (`m.tipo`); se for um dos seis tipos (aceite também com acento) usa esse; se for vazio, desconhecido ou "fato", usa `classificar(&m.texto)` (se o classificador der Fato, fica fato). A linha passa a ser `- [tipo 0.NN] texto (AAAA-MM-DD)` com a confiança em duas casas (1.00 quando veio do revisor com tipo explícito diferente de fato). O parser de linhas existentes (dedupe) tem de continuar funcionando com o formato antigo `- [tipo] texto (data)` e com o novo.
2. `para_prompt`: em vez de pegar só as mais novas, ordena as linhas por (prioridade do tipo, mais nova primeiro) e enche até `LIMITE_PROMPT`; linha de tipo desconhecido conta como fato. A saída lista as escolhidas agrupadas na ordem de prioridade (preferências e decisões primeiro). Mude o texto do cabeçalho para "Memórias de conversas anteriores (preferências e decisões primeiro; as mais novas valem mais; a pessoa pode corrigi-las):".
3. Testes novos: tipo vindo do revisor é respeitado; "fato" que o classificador reconhece como preferência vira `[preferencia 0.NN]`; formato antigo continua deduplicando; com o orçamento apertado, uma preferência antiga entra no prompt antes de vários fatos novos (monte o texto à mão e use uma função auxiliar pura `escolher(linhas: &[&str], limite: usize) -> Vec<String>` que `para_prompt` usa, para testar sem `Conhecimento`). Mantenha os testes atuais passando (ajuste o esperado do teste `junta_sem_repetir` para o formato novo).


=== PROBLEMAS A CORRIGIR ===
1. O teste `escolher_prioriza_preferencia_antiga_sobre_fatos_novos` falha (`assertion failed: esc[0].contains("pref antiga")`). Com orçamento de 60 chars, `escolher` tem de pôr a preferência antiga primeiro: ordenar por (prioridade do tipo, data mais nova primeiro), pular linha que não cabe e seguir tentando as próximas. O parse do tipo aceita `[tipo]` e `[tipo 0.NN]`. Corrija `escolher`, não o teste.

=== crates/zylos-evolucao/src/memoria.rs (atual) ===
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
}
