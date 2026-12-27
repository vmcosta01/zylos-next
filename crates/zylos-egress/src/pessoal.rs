//! Dado pessoal etiquetado pela ponte: `[[pessoal:nome|Maria Souza]]`.
//!
//! A pessoa sempre vê o valor de verdade; só o que vai ao modelo é trocado por uma
//! marca `[[NOME_1]]`. A etiqueta é o que a ponte devolve pelo histórico; a `Mascara`
//! aprende o valor e troca também as outras ocorrências dele no texto.

pub use crate::checker::{validate_cnpj, validate_cpf};

use std::ops::Range;

/// Categoria de um dado pessoal etiquetado.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Categoria {
    Nome,
    Documento,
    Telefone,
    Email,
    Endereco,
    Nascimento,
    Saude,
    Outro,
}

impl Categoria {
    /// Prefixo da marca que o provedor vê: `[[NOME_1]]`, `[[TEL_2]]`, etc.
    pub fn prefixo(self) -> &'static str {
        match self {
            Categoria::Nome => "NOME",
            Categoria::Documento => "DOCUMENTO",
            Categoria::Telefone => "TEL",
            Categoria::Email => "MAIL",
            Categoria::Endereco => "ENDERECO",
            Categoria::Nascimento => "NASCIMENTO",
            Categoria::Saude => "SAUDE",
            Categoria::Outro => "PESSOAL",
        }
    }

    /// Nome da categoria em minúsculas, como aparece na etiqueta.
    pub fn nome(self) -> &'static str {
        match self {
            Categoria::Nome => "nome",
            Categoria::Documento => "documento",
            Categoria::Telefone => "telefone",
            Categoria::Email => "email",
            Categoria::Endereco => "endereco",
            Categoria::Nascimento => "nascimento",
            Categoria::Saude => "saude",
            Categoria::Outro => "outro",
        }
    }

    /// Categoria pelo nome da etiqueta; `None` se desconhecida.
    pub fn do_nome(s: &str) -> Option<Self> {
        match s {
            "nome" => Some(Categoria::Nome),
            "documento" => Some(Categoria::Documento),
            "telefone" => Some(Categoria::Telefone),
            "email" => Some(Categoria::Email),
            "endereco" => Some(Categoria::Endereco),
            "nascimento" => Some(Categoria::Nascimento),
            "saude" => Some(Categoria::Saude),
            "outro" => Some(Categoria::Outro),
            _ => None,
        }
    }
}

const ABRE: &str = "[[pessoal:";

/// Etiqueta `[[pessoal:<categoria>|<valor>]]`. Valor vazio ou só espaços volta igual. Colchete
/// dobrado ou no fim ganha um espaço e controle vira espaço, para não quebrar a etiqueta.
pub fn etiquetar(c: Categoria, valor: &str) -> String {
    if valor.trim().is_empty() {
        return valor.to_string();
    }
    let mut limpo = String::with_capacity(valor.len());
    for ch in valor.chars() {
        if matches!(ch, '[' | ']') && limpo.ends_with(ch) {
            limpo.push(' ');
        }
        limpo.push(if ch.is_control() { ' ' } else { ch });
    }
    if limpo.ends_with(']') {
        limpo.push(' ');
    }
    format!("{ABRE}{}|{limpo}]]", c.nome())
}

/// As etiquetas do texto, na ordem. Uma etiqueta cortada ao meio (sem `]]` antes do fim da
/// linha ou da próxima etiqueta) vale pelo pedaço que sobrou; categoria desconhecida não conta.
pub fn etiquetas(texto: &str) -> Vec<(Range<usize>, Categoria, &str)> {
    let mut achadas = Vec::new();
    let mut base = 0;
    while let Some(inicio) = texto[base..].find(ABRE).map(|i| base + i) {
        let depois = inicio + ABRE.len();
        base = depois;
        let Some((nome, resto)) = texto[depois..].split_once('|') else {
            break;
        };
        let Some(categoria) = Categoria::do_nome(nome) else {
            continue;
        };
        let valor = depois + nome.len() + 1;
        let tamanho = [
            resto.find("]]"),
            resto.find(ABRE),
            resto.find(char::is_control),
        ]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(resto.len());
        let fim = valor + tamanho;
        base = fim + if texto[fim..].starts_with("]]") { 2 } else { 0 };
        if tamanho > 0 {
            achadas.push((inicio..base, categoria, &texto[valor..fim]));
        }
    }
    achadas
}

/// Tira as etiquetas, deixando os valores. Texto sem etiqueta não muda.
pub fn revelar(texto: &str) -> String {
    let achadas = etiquetas(texto);
    if achadas.is_empty() {
        return texto.to_string();
    }
    let mut saida = String::with_capacity(texto.len());
    let mut pos = 0;
    for (r, _, valor) in achadas {
        saida.push_str(&texto[pos..r.start]);
        saida.push_str(valor);
        pos = r.end;
    }
    saida.push_str(&texto[pos..]);
    saida
}

/// [`revelar`] em todas as strings de um JSON (chaves incluídas).
pub fn revelar_json(v: &serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::String(s) => serde_json::Value::String(revelar(s)),
        serde_json::Value::Array(a) => {
            serde_json::Value::Array(a.iter().map(revelar_json).collect())
        }
        serde_json::Value::Object(o) => serde_json::Value::Object(
            o.iter()
                .map(|(k, x)| (revelar(k), revelar_json(x)))
                .collect(),
        ),
        outro => outro.clone(),
    }
}

/// Esconde sem volta: `[NOME]`, `[TEL]`, etc. Para quem está fora da máquina.
pub fn esconder(texto: &str) -> String {
    let achadas = etiquetas(texto);
    if achadas.is_empty() {
        return texto.to_string();
    }
    let mut saida = String::with_capacity(texto.len());
    let mut pos = 0;
    for (r, categoria, _) in achadas {
        saida.push_str(&texto[pos..r.start]);
        saida.push_str(&format!("[{}]", categoria.nome().to_uppercase()));
        pos = r.end;
    }
    saida.push_str(&texto[pos..]);
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn etiquetar_e_revelar() {
        let t = etiquetar(Categoria::Nome, "Maria Souza");
        assert_eq!(t, "[[pessoal:nome|Maria Souza]]");
        assert_eq!(revelar(&t), "Maria Souza");
    }

    #[test]
    fn etiquetar_vazio_volta_igual() {
        assert_eq!(etiquetar(Categoria::Nome, ""), "");
        assert_eq!(etiquetar(Categoria::Nome, " "), " ");
    }

    #[test]
    fn etiquetar_escapa_quebras() {
        let t = etiquetar(Categoria::Nome, "A [[B]] | C\nD");
        assert_eq!(t, "[[pessoal:nome|A [ [B] ] | C D]]");
        assert_eq!(revelar(&t), "A [ [B] ] | C D");
    }

    #[test]
    fn etiqueta_cortada_conta_e_desconhecida_nao() {
        let texto = "[[pessoal:nome|Ana]] [[pessoal:zzz|Bob]] [[pessoal:nome|Sem fim";
        let achadas = etiquetas(texto);
        let valores: Vec<_> = achadas.iter().map(|a| a.2).collect();
        assert_eq!(valores, ["Ana", "Sem fim"]);
    }

    #[test]
    fn revelar_sem_etiqueta_nao_muda() {
        assert_eq!(revelar("Maria Souza"), "Maria Souza");
        assert_eq!(revelar("[[NOME_1]]"), "[[NOME_1]]");
    }

    #[test]
    fn esconder_sem_volta() {
        assert_eq!(
            esconder("[[pessoal:nome|Maria Souza]] ligue [[pessoal:telefone|11 9999]]"),
            "[NOME] ligue [TELEFONE]"
        );
        assert_eq!(esconder("texto comum"), "texto comum");
    }

    #[test]
    fn prefixos_e_nomes() {
        assert_eq!(Categoria::Nome.prefixo(), "NOME");
        assert_eq!(Categoria::Telefone.prefixo(), "TEL");
        assert_eq!(Categoria::Email.prefixo(), "MAIL");
        assert_eq!(Categoria::Outro.prefixo(), "PESSOAL");
        assert_eq!(Categoria::Saude.nome(), "saude");
        assert_eq!(Categoria::do_nome("endereco"), Some(Categoria::Endereco));
        assert_eq!(Categoria::do_nome("zzz"), None);
    }

    #[test]
    fn revelar_em_json() {
        let v = serde_json::json!({ "nome": "[[pessoal:nome|Maria Souza]]", "lista": ["[[pessoal:telefone|11 9999]]"] });
        assert_eq!(
            revelar_json(&v),
            serde_json::json!({ "nome": "Maria Souza", "lista": ["11 9999"] })
        );
    }
}
