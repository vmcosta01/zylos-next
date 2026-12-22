//! Leitura e validação de temas (TOML) e estilos de resposta (Markdown com
//! cabeçalho TOML) vindos de mods.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Chaves de cor aceitas em `[cores]`.
const CHAVES_CORES: [&str; 8] = [
    "fundo",
    "superficie",
    "texto",
    "texto_suave",
    "destaque",
    "perigo",
    "sucesso",
    "borda",
];

/// Chaves de fonte aceitas em `[fontes]`.
const CHAVES_FONTES: [&str; 2] = ["texto", "codigo"];

/// Tema visual declarado em um arquivo TOML do mod.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tema {
    pub nome: String,
    #[serde(default)]
    pub cores: BTreeMap<String, String>,
    #[serde(default)]
    pub fontes: BTreeMap<String, String>,
}

/// Estilo de resposta declarado no cabeçalho TOML de um arquivo Markdown do mod.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Estilo {
    pub nome: String,
    pub descricao: String,
    pub instrucoes: String,
    pub tokens_por_turno: u32,
}

/// Cabeçalho TOML de um estilo (uso interno da leitura).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CabecalhoEstilo {
    nome: String,
    descricao: String,
}

/// Valida um valor de cor: apenas `#rgb` ou `#rrggbb` em hexadecimal.
fn cor_valida(valor: &str) -> bool {
    let bytes = valor.as_bytes();
    if bytes.first() != Some(&b'#') {
        return false;
    }
    let resto = &bytes[1..];
    if resto.len() != 3 && resto.len() != 6 {
        return false;
    }
    resto.iter().all(|b| b.is_ascii_hexdigit())
}

/// Valida um nome de fonte: 1..=60 chars, apenas letras, dígitos, espaço, `-` e `_`.
fn fonte_valida(valor: &str) -> bool {
    let len = valor.chars().count();
    (1..=60).contains(&len)
        && valor
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_')
}

/// Lê e valida o conteúdo de um arquivo de tema.
pub fn ler_tema(texto: &str) -> Result<Tema, String> {
    let tema: Tema = toml::from_str(texto).map_err(|e| format!("toml invalido: {e}"))?;

    let len = tema.nome.chars().count();
    if !(1..=60).contains(&len) {
        return Err(format!("nome do tema fora do tamanho (1..=60): {len}"));
    }

    for chave in tema.cores.keys() {
        if !CHAVES_CORES.contains(&chave.as_str()) {
            return Err(format!("chave de cor desconhecida: {chave}"));
        }
    }
    for (chave, valor) in &tema.cores {
        if !cor_valida(valor) {
            return Err(format!("cor invalida em `{chave}`: {valor}"));
        }
    }

    for chave in tema.fontes.keys() {
        if !CHAVES_FONTES.contains(&chave.as_str()) {
            return Err(format!("chave de fonte desconhecida: {chave}"));
        }
    }
    for (chave, valor) in &tema.fontes {
        if !fonte_valida(valor) {
            return Err(format!("fonte invalida em `{chave}`: {valor}"));
        }
    }

    Ok(tema)
}

/// Estima a quantidade de tokens de um texto: teto de caracteres / 4,
/// mínimo 1 para texto não vazio e 0 para texto vazio.
pub fn estimar_tokens(texto: &str) -> u32 {
    let chars = texto.chars().count() as u32;
    if chars == 0 {
        return 0;
    }
    chars.div_ceil(4).max(1)
}

/// Lê e valida o conteúdo de um arquivo de estilo (Markdown com cabeçalho TOML).
pub fn ler_estilo(texto: &str) -> Result<Estilo, String> {
    let Some(resto) = texto.strip_prefix("+++") else {
        return Err("cabeçalho ausente: arquivo deve comecar com `+++`".to_string());
    };
    let Some((cabecalho, instrucoes)) = resto.split_once("+++") else {
        return Err("cabeçalho nao fechado: falta o `+++` final".to_string());
    };

    let cab: CabecalhoEstilo =
        toml::from_str(cabecalho).map_err(|e| format!("toml invalido no cabeçalho: {e}"))?;

    let nome_len = cab.nome.chars().count();
    if !(1..=60).contains(&nome_len) {
        return Err(format!(
            "nome do estilo fora do tamanho (1..=60): {nome_len}"
        ));
    }
    let desc_len = cab.descricao.chars().count();
    if desc_len > 200 {
        return Err(format!("descricao muito longa (>200): {desc_len}"));
    }

    let instrucoes = instrucoes.trim();
    let inst_len = instrucoes.chars().count();
    if inst_len == 0 {
        return Err("instrucoes vazias".to_string());
    }
    if inst_len > 8000 {
        return Err(format!("instrucoes muito longas (>8000): {inst_len}"));
    }

    let tokens_por_turno = estimar_tokens(instrucoes);
    Ok(Estilo {
        nome: cab.nome,
        descricao: cab.descricao,
        instrucoes: instrucoes.to_string(),
        tokens_por_turno,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tema_valido() {
        let texto = "nome = \"Escuro azul\"\n[cores]\nfundo = \"#0b1020\"\ntexto = \"#abc\"\n[fontes]\ntexto = \"Inter\"\n";
        let tema = ler_tema(texto).expect("tema valido");
        assert_eq!(tema.nome, "Escuro azul");
        assert_eq!(tema.cores.get("fundo").unwrap(), "#0b1020");
        assert_eq!(tema.fontes.get("texto").unwrap(), "Inter");
    }

    #[test]
    fn cor_invalida_por_nome() {
        let texto = "nome = \"X\"\n[cores]\nfundo = \"red\"\n";
        assert!(ler_tema(texto).is_err());
    }

    #[test]
    fn chave_de_cor_desconhecida() {
        let texto = "nome = \"X\"\n[cores]\nrealce = \"#ffffff\"\n";
        assert!(ler_tema(texto).is_err());
    }

    #[test]
    fn fonte_com_ponto_e_virgula() {
        let texto = "nome = \"X\"\n[fontes]\ntexto = \"a; b\"\n";
        assert!(ler_tema(texto).is_err());
    }

    #[test]
    fn estilo_valido_com_tokens() {
        let texto = "+++\nnome = \"Curto\"\ndescricao = \"Respostas curtas e diretas\"\n+++\nResponda em no maximo 3 frases.";
        let estilo = ler_estilo(texto).expect("estilo valido");
        assert_eq!(estilo.nome, "Curto");
        assert_eq!(estilo.instrucoes, "Responda em no maximo 3 frases.");
        // 30 caracteres -> teto(30/4) = 8
        assert_eq!(estilo.tokens_por_turno, 8);
    }

    #[test]
    fn estilo_sem_cabecalho() {
        assert!(ler_estilo("Responda curto.").is_err());
    }

    #[test]
    fn instrucoes_vazias() {
        let texto = "+++\nnome = \"X\"\ndescricao = \"d\"\n+++\n   \n";
        assert!(ler_estilo(texto).is_err());
    }
}
