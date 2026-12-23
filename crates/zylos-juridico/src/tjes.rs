//! Busca de jurisprudência do TJES com o inteiro teor (F78.1): consultas e respostas, sem rede.
//!
//! Ideia de hebervalverde/mcp-consulta-processual-tjes (MIT), escrita do zero;
//! aqui certificado inválido nunca é aceito e erro nunca vira 'nada encontrado'.

mod repetidas;
mod resposta;
mod texto;

pub use repetidas::juntar_repetidas;
pub use resposta::ler_resposta;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::cnj::Numero;
use crate::divisao::Janela;

/// A consulta pública, sem login.
pub const URL: &str = "https://sistemas.tjes.jus.br/consulta-jurisprudencia/api/search";
pub const POR_PAGINA: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Base {
    Pje1g,
    Pje2g,
    Pje2gMono,
    Legado,
    TurmaRecursalLegado,
}

impl Base {
    pub const TODAS: [Base; 5] = [
        Base::Pje1g,
        Base::Pje2g,
        Base::Pje2gMono,
        Base::Legado,
        Base::TurmaRecursalLegado,
    ];

    pub fn codigo(self) -> &'static str {
        match self {
            Base::Pje1g => "pje1g",
            Base::Pje2g => "pje2g",
            Base::Pje2gMono => "pje2g_mono",
            Base::Legado => "legado",
            Base::TurmaRecursalLegado => "turma_recursal_legado",
        }
    }

    pub fn descricao(self) -> &'static str {
        match self {
            Base::Pje1g => "1º grau (sentenças e decisões)",
            Base::Pje2g => "2º grau (acórdãos)",
            Base::Pje2gMono => "2º grau (decisões monocráticas)",
            Base::Legado => "sistemas antigos",
            Base::TurmaRecursalLegado => "turmas recursais (sistema antigo)",
        }
    }

    pub fn ler(codigo: &str) -> Option<Base> {
        Self::TODAS.iter().copied().find(|b| b.codigo() == codigo)
    }

    pub fn campo_data(self) -> &'static str {
        match self {
            Base::Pje1g | Base::Pje2g | Base::Pje2gMono => "dt_juntada",
            Base::Legado | Base::TurmaRecursalLegado => "data_julgamento",
        }
    }

    pub fn campo_numero(self) -> &'static str {
        match self {
            Base::Pje1g | Base::Pje2g | Base::Pje2gMono => "nr_processo",
            Base::Legado => "numero_processo_legado",
            Base::TurmaRecursalLegado => "num_processo",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decisao {
    pub base: Base,
    pub id: String,
    pub numero: String,
    pub classe: String,
    pub orgao: String,
    pub relator: String,
    pub data: Option<NaiveDate>,
    pub ementa: String,
    pub inteiro_teor: String,
    /// Outras publicações do mesmo texto no mesmo processo, juntadas a esta.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repetidas: Vec<Repetida>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repetida {
    pub id: String,
    pub data: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pagina {
    pub total: u64,
    pub decisoes: Vec<Decisao>,
}

/// O que a pessoa digitou, como consulta do tribunal. Lá uma consulta malformada não dá erro:
/// vira outra busca, calada. Por isso ela é conferida aqui.
pub fn por_palavras(termos: &str) -> Result<String, String> {
    let limpar = |t: &str| {
        t.replace(|c: char| !c.is_alphanumeric(), " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    // Aspas sem par não marcam expressão nenhuma.
    let aspas_em_par = termos.matches('"').count().is_multiple_of(2);
    let partes: Vec<String> = if aspas_em_par {
        termos.split('"').map(limpar).collect()
    } else {
        vec![limpar(termos)]
    };
    let mut pedacos: Vec<String> = Vec::new();
    for (i, parte) in partes.iter().enumerate() {
        if i % 2 == 1 && !parte.is_empty() {
            pedacos.push(format!("\"{parte}\""));
        } else {
            pedacos.extend(parte.split_whitespace().map(String::from));
        }
    }
    if pedacos.is_empty() {
        return Err("diga ao menos uma palavra para buscar".into());
    }
    // AND e OR ligam dois termos; NOT vem antes de um.
    let mut espera_termo = true;
    for p in &pedacos {
        let liga = matches!(p.as_str(), "AND" | "OR");
        if liga && espera_termo {
            return Err(format!("{p} precisa de um termo antes e outro depois"));
        }
        espera_termo = liga || p == "NOT";
    }
    if espera_termo {
        return Err("a busca termina em AND, OR ou NOT, sem o termo seguinte".into());
    }
    Ok(pedacos.join(" "))
}

/// Nos sistemas antigos o campo traz dois números juntos (o antigo e o do CNJ).
pub fn por_numero(base: Base, numero: &Numero) -> String {
    let (campo, n) = (base.campo_numero(), numero.formatado());
    match base {
        Base::Pje1g | Base::Pje2g | Base::Pje2gMono => format!("{campo}:\"{n}\""),
        Base::Legado | Base::TurmaRecursalLegado => format!("{campo}:(\"{n}\" OR *{n}*)"),
    }
}

/// A decisão é do processo pedido?
pub fn e_do_processo(d: &Decisao, numero: &Numero) -> bool {
    let digitos = |t: &str| t.chars().filter(char::is_ascii_digit).collect::<String>();
    digitos(&d.numero).contains(&digitos(&numero.formatado()))
}

pub fn no_periodo(base: Base, consulta: &str, janela: Janela) -> String {
    format!(
        "({consulta}) AND {}:[{}T00:00:00Z TO {}T23:59:59.999Z]",
        base.campo_data(),
        janela.inicio,
        janela.fim
    )
}

pub fn parametros(base: Base, consulta: &str, pagina: u32) -> [(&'static str, String); 4] {
    [
        ("core", base.codigo().to_string()),
        ("q", consulta.to_string()),
        ("page", pagina.to_string()),
        ("per_page", POR_PAGINA.to_string()),
    ]
}

/// Uma decisão em Markdown, com a fonte e a data da consulta.
pub fn em_markdown(d: &Decisao, consultado_em: NaiveDate) -> String {
    let data = d.data.map(|x| x.format("%d/%m/%Y").to_string());
    let campos = [
        ("Base", d.base.descricao()),
        ("Classe", &d.classe),
        ("Órgão", &d.orgao),
        ("Relator", &d.relator),
        ("Data", data.as_deref().unwrap_or_default()),
    ];
    let mut saida = format!("## {}\n\n", d.numero);
    for (nome, valor) in campos.iter().filter(|(_, v)| !v.is_empty()) {
        saida.push_str(&format!("- {nome}: {valor}\n"));
    }
    if !d.ementa.is_empty() {
        saida.push_str(&format!("\n### Ementa\n\n{}\n", d.ementa));
    }
    if d.inteiro_teor.is_empty() {
        saida.push_str("\nO tribunal não publicou o inteiro teor nesta base.\n");
    } else {
        saida.push_str(&format!("\n### Inteiro teor\n\n{}\n", d.inteiro_teor));
    }
    saida.push_str(&format!(
        "\nFonte: consulta pública de jurisprudência do TJES (base {}, id {}), consultada em {}.\n",
        d.base.codigo(),
        d.id,
        consultado_em.format("%d/%m/%Y")
    ));
    for r in &d.repetidas {
        let data = r.data.map(|x| x.format(" de %d/%m/%Y").to_string());
        saida.push_str(&format!(
            "O tribunal repete este mesmo texto no id {}{}.\n",
            r.id,
            data.unwrap_or_default()
        ));
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::*;

    type Teste = Result<(), Box<dyn std::error::Error>>;

    fn marco() -> Result<Janela, &'static str> {
        let dia = |d| NaiveDate::from_ymd_opt(2024, 3, d);
        dia(1)
            .zip(dia(31))
            .and_then(|(a, b)| Janela::nova(a, b))
            .ok_or("janela")
    }

    #[test]
    fn consulta_malformada_nao_sai_daqui() {
        assert_eq!(
            por_palavras("  dano moral AND \"plano de saúde\" (NOT) reajuste? "),
            Ok("dano moral AND \"plano de saúde\" NOT reajuste".into())
        );
        assert_eq!(por_palavras("a:b \"c"), Ok("a b c".into()));
        for ruim in ["", " (*) ", "\"\"", "AND a", "a OR", "a AND OR b", "NOT"] {
            assert!(por_palavras(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn periodo_e_numero_na_sintaxe_do_tribunal() -> Teste {
        assert_eq!(
            no_periodo(Base::Pje1g, "a OR b", marco()?),
            "(a OR b) AND dt_juntada:[2024-03-01T00:00:00Z TO 2024-03-31T23:59:59.999Z]"
        );
        let n = crate::cnj::ler("0000001-45.2024.8.08.0024").ok_or("número")?;
        assert_eq!(
            por_numero(Base::Pje2g, &n),
            "nr_processo:\"0000001-45.2024.8.08.0024\""
        );
        assert_eq!(
            por_numero(Base::Legado, &n),
            "numero_processo_legado:(\"0000001-45.2024.8.08.0024\" OR *0000001-45.2024.8.08.0024*)"
        );
        Ok(())
    }

    #[test]
    fn le_cada_base_e_guarda_a_fonte() -> Teste {
        let corpo = r#"{"core_used":"legado","page":1,"per_page":20,"total":1,"docs":[{
            "id":"abc","numero_processo_legado":"024.00.000001-1 | 0000001-45.2024.8.08.0024",
            "data_julgamento":"2024-03-05T00:00:00Z","nome_desembargador":["FULANO"],
            "orgao_julgador":"CÂMARA","conteudo_decisao_completa_html":"",
            "conteudo_decisao_html":"<p>D&aacute;-se provimento.</p>"}]}"#;
        let p = ler_resposta(corpo, Base::Legado, 1, Some(marco()?))?;
        let d = p.decisoes.first().ok_or("decisão")?;
        assert_eq!((p.total, d.relator.as_str()), (1, "FULANO"));
        let n = crate::cnj::ler("0000001-45.2024.8.08.0024").ok_or("número")?;
        let outro = crate::cnj::ler("0000002-45.2024.8.08.0024").ok_or("número")?;
        assert!(e_do_processo(d, &n) && !e_do_processo(d, &outro));
        let texto = em_markdown(d, NaiveDate::from_ymd_opt(2026, 12, 22).ok_or("data")?);
        assert_eq!(
            texto,
            "## 024.00.000001-1 | 0000001-45.2024.8.08.0024\n\n- Base: sistemas antigos\n\
             - Órgão: CÂMARA\n- Relator: FULANO\n- Data: 05/03/2024\n\n### Inteiro teor\n\n\
             Dá-se provimento.\n\nFonte: consulta pública de jurisprudência do TJES (base \
             legado, id abc), consultada em 22/12/2026.\n"
        );
        Ok(())
    }

    #[test]
    fn resposta_que_nao_e_a_do_pedido_e_erro_e_nunca_lista_vazia() -> Teste {
        let ler = |c: &str, j| {
            let c = format!(r#"{{"core_used":"pje1g","page":1,"per_page":20,{c}}}"#);
            ler_resposta(&c, Base::Pje1g, 1, j)
        };
        let antiga = r#""total":1,"docs":[{"id":1,"dt_juntada":"2020-01-01T00:00:00Z"}]"#;
        assert_eq!(ler(r#""total":0,"docs":[]"#, None)?.total, 0);
        assert!(ler(antiga, None).is_ok());
        let ruins = [
            ("bloqueado", None),
            (r#""docs":[]"#, None),
            (r#""total":0"#, None),
            (r#""total":5,"docs":[]"#, None),
            (r#""total":1,"docs":[{}]"#, None),
            (r#""total":0,"docs":[],"core_used":"legado""#, None),
            (r#""total":0,"docs":[],"page":2"#, None),
            (r#""total":0,"docs":[],"per_page":10"#, None),
            (antiga, Some(marco()?)),
            (r#""total":1,"docs":[{"id":1}]"#, Some(marco()?)),
        ];
        for (corpo, janela) in ruins {
            assert!(ler(corpo, janela).is_err(), "{corpo}");
        }
        assert!(ler_resposta(r#"{"total":0,"docs":[]}"#, Base::Pje1g, 1, None).is_err());
        Ok(())
    }
}
