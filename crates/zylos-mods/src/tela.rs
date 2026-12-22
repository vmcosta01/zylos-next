//! Descrição declarativa de tela dos mods.
//!
//! O mod nunca envia HTML: devolve JSON com blocos simples que o
//! cockpit sabe desenhar com componentes próprios.

use serde::{Deserialize, Serialize};

/// Máximo de blocos por tela.
pub const MAX_BLOCOS: usize = 30;
/// Máximo de caracteres em qualquer texto.
pub const MAX_TEXTO: usize = 2000;
/// Máximo de itens numa lista.
pub const MAX_ITENS: usize = 100;
/// Máximo de colunas numa tabela.
pub const MAX_COLUNAS: usize = 10;
/// Máximo de linhas numa tabela.
pub const MAX_LINHAS: usize = 200;
/// Máximo de pontos num gráfico.
pub const MAX_PONTOS: usize = 500;
/// Máximo de botões numa tela.
pub const MAX_BOTOES: usize = 8;
/// Tamanho máximo, em bytes, do JSON de uma tela (conferido antes de ler).
pub const MAX_BYTES_TELA: usize = 256 * 1024;

/// Um botão que o cockpit desenha; `acao` é um id curto que volta ao mod.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Botao {
    pub rotulo: String,
    pub acao: String,
}

/// Um bloco que o cockpit sabe desenhar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case", deny_unknown_fields)]
pub enum Bloco {
    Texto {
        texto: String,
        #[serde(default)]
        destaque: bool,
    },
    Lista {
        itens: Vec<String>,
    },
    Tabela {
        colunas: Vec<String>,
        linhas: Vec<Vec<String>>,
    },
    Progresso {
        rotulo: String,
        valor: f64,
        maximo: f64,
    },
    /// Linha simples de pontos.
    Grafico {
        rotulo: String,
        pontos: Vec<f64>,
    },
    Botoes {
        botoes: Vec<Botao>,
    },
}

/// Descrição completa de uma tela de mod.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tela {
    pub titulo: String,
    #[serde(default)]
    pub blocos: Vec<Bloco>,
}

/// Confere que o texto não é vazio quando exigido, cabe no limite
/// e não tem caracteres de controle fora `\n` e `\t`.
fn conferir_texto(texto: &str, nome: &str, pode_vazio: bool) -> Result<(), String> {
    if !pode_vazio && texto.is_empty() {
        return Err(format!("{} não pode ser vazio", nome));
    }
    if texto.chars().count() > MAX_TEXTO {
        return Err(format!("{} passa de {} caracteres", nome, MAX_TEXTO));
    }
    if texto
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(format!("{} tem caractere de controle proibido", nome));
    }
    Ok(())
}

/// Valida a tela inteira, bloco por bloco.
fn validar(tela: &Tela) -> Result<(), String> {
    conferir_texto(&tela.titulo, "título", false)?;
    if tela.titulo.chars().count() > 120 {
        return Err("título passa de 120 caracteres".to_string());
    }
    if tela.blocos.len() > MAX_BLOCOS {
        return Err(format!("tela tem mais de {} blocos", MAX_BLOCOS));
    }
    for (i, bloco) in tela.blocos.iter().enumerate() {
        validar_bloco(i, bloco)?;
    }
    Ok(())
}

/// Valida um bloco pela posição e conteúdo.
fn validar_bloco(i: usize, bloco: &Bloco) -> Result<(), String> {
    match bloco {
        Bloco::Texto { texto, .. } => conferir_texto(texto, "texto do bloco", false),
        Bloco::Lista { itens } => {
            if itens.len() > MAX_ITENS {
                return Err(format!("lista do bloco {} passa de {} itens", i, MAX_ITENS));
            }
            for (j, item) in itens.iter().enumerate() {
                conferir_texto(item, &format!("item {} da lista do bloco {}", j, i), true)?;
            }
            Ok(())
        }
        Bloco::Tabela { colunas, linhas } => {
            if colunas.is_empty() || colunas.len() > MAX_COLUNAS {
                return Err(format!(
                    "tabela do bloco {} precisa de 1 a {} colunas",
                    i, MAX_COLUNAS
                ));
            }
            for (j, coluna) in colunas.iter().enumerate() {
                conferir_texto(
                    coluna,
                    &format!("coluna {} da tabela do bloco {}", j, i),
                    true,
                )?;
            }
            if linhas.len() > MAX_LINHAS {
                return Err(format!(
                    "tabela do bloco {} passa de {} linhas",
                    i, MAX_LINHAS
                ));
            }
            for (j, linha) in linhas.iter().enumerate() {
                if linha.len() != colunas.len() {
                    return Err(format!(
                        "linha {} da tabela do bloco {} tem {} células, esperava {}",
                        j,
                        i,
                        linha.len(),
                        colunas.len()
                    ));
                }
                for (k, celula) in linha.iter().enumerate() {
                    conferir_texto(
                        celula,
                        &format!("célula {} da linha {} da tabela do bloco {}", k, j, i),
                        true,
                    )?;
                }
            }
            Ok(())
        }
        Bloco::Progresso {
            rotulo,
            valor,
            maximo,
        } => {
            conferir_texto(rotulo, &format!("rótulo do progresso do bloco {}", i), true)?;
            if !valor.is_finite() || !maximo.is_finite() {
                return Err(format!("progresso do bloco {} tem valor não finito", i));
            }
            if *maximo <= 0.0 {
                return Err(format!(
                    "progresso do bloco {} precisa de máximo maior que zero",
                    i
                ));
            }
            if *valor < 0.0 || *valor > *maximo {
                return Err(format!(
                    "progresso do bloco {} tem valor {} fora de 0 a {}",
                    i, valor, maximo
                ));
            }
            Ok(())
        }
        Bloco::Grafico { rotulo, pontos } => {
            conferir_texto(rotulo, &format!("rótulo do gráfico do bloco {}", i), true)?;
            if pontos.is_empty() || pontos.len() > MAX_PONTOS {
                return Err(format!(
                    "gráfico do bloco {} precisa de 1 a {} pontos",
                    i, MAX_PONTOS
                ));
            }
            if pontos.iter().any(|p| !p.is_finite()) {
                return Err(format!("gráfico do bloco {} tem ponto não finito", i));
            }
            Ok(())
        }
        Bloco::Botoes { botoes } => {
            if botoes.is_empty() || botoes.len() > MAX_BOTOES {
                return Err(format!("bloco {} precisa de 1 a {} botões", i, MAX_BOTOES));
            }
            for (j, botao) in botoes.iter().enumerate() {
                if botoes[..j].iter().any(|b| b.acao == botao.acao) {
                    return Err(format!("ação '{}' repetida no bloco {}", botao.acao, i));
                }
                conferir_texto(
                    &botao.rotulo,
                    &format!("rótulo do botão {} do bloco {}", j, i),
                    false,
                )?;
                if botao.rotulo.chars().count() > 40 {
                    return Err(format!(
                        "rótulo do botão {} do bloco {} passa de 40 caracteres",
                        j, i
                    ));
                }
                if botao.acao.is_empty() || botao.acao.chars().count() > 40 {
                    return Err(format!(
                        "ação do botão {} do bloco {} precisa de 1 a 40 caracteres",
                        j, i
                    ));
                }
                if !botao
                    .acao
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
                {
                    return Err(format!(
                        "ação do botão {} do bloco {} só pode ter a-z, 0-9, _ ou -",
                        j, i
                    ));
                }
            }
            Ok(())
        }
    }
}

/// Lê e valida o JSON de descrição de tela enviado pelo mod.
pub fn ler_tela(json: &str) -> Result<Tela, String> {
    if json.len() > MAX_BYTES_TELA {
        return Err(format!(
            "descrição de tela passa de {} bytes",
            MAX_BYTES_TELA
        ));
    }
    let tela: Tela =
        serde_json::from_str(json).map_err(|e| format!("descrição de tela inválida: {}", e))?;
    validar(&tela)?;
    Ok(tela)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn json_valido_com_todos_os_tipos() {
        let json = r#"{
            "titulo": "Painel do mod",
            "blocos": [
                {"tipo": "texto", "texto": "olá", "destaque": true},
                {"tipo": "lista", "itens": ["um", "dois"]},
                {"tipo": "tabela", "colunas": ["nome", "valor"], "linhas": [["a", "1"]]},
                {"tipo": "progresso", "rotulo": "disco", "valor": 1.5, "maximo": 10.0},
                {"tipo": "grafico", "rotulo": "cpu", "pontos": [1.0, 2.0, 3.0]},
                {"tipo": "botoes", "botoes": [{"rotulo": "Parar", "acao": "parar"}]}
            ]
        }"#;
        let tela = ler_tela(json).expect("deveria validar");
        assert_eq!(tela.blocos.len(), 6);
        assert_eq!(tela.titulo, "Painel do mod");
    }

    #[test]
    fn tipo_desconhecido_rejeitado() {
        let json = r#"{"titulo": "x", "blocos": [{"tipo": "video", "url": "a"}]}"#;
        let err = ler_tela(json).expect_err("deveria falhar");
        assert!(
            err.starts_with("descrição de tela inválida"),
            "erro: {}",
            err
        );
    }

    #[test]
    fn campo_extra_rejeitado() {
        let json = r#"{"titulo": "x", "blocos": [], "cor": "azul"}"#;
        let err = ler_tela(json).expect_err("deveria falhar");
        assert!(
            err.starts_with("descrição de tela inválida"),
            "erro: {}",
            err
        );
    }

    #[test]
    fn tabela_com_linha_torta_rejeitada() {
        let json = r#"{
            "titulo": "t",
            "blocos": [{"tipo": "tabela", "colunas": ["a", "b"], "linhas": [["só um"]]}]
        }"#;
        let err = ler_tela(json).expect_err("deveria falhar");
        assert!(err.contains("células"), "erro: {}", err);
    }

    #[test]
    fn progresso_acima_do_maximo_rejeitado() {
        let json = r#"{
            "titulo": "t",
            "blocos": [{"tipo": "progresso", "rotulo": "r", "valor": 5.0, "maximo": 4.0}]
        }"#;
        let err = ler_tela(json).expect_err("deveria falhar");
        assert!(err.contains("fora de 0 a"), "erro: {}", err);
    }

    #[test]
    fn maximo_zero_rejeitado() {
        let json = r#"{
            "titulo": "t",
            "blocos": [{"tipo": "progresso", "rotulo": "r", "valor": 0.0, "maximo": 0.0}]
        }"#;
        let err = ler_tela(json).expect_err("deveria falhar");
        assert!(err.contains("máximo maior que zero"), "erro: {}", err);
    }

    #[test]
    fn botao_com_acao_invalida_rejeitado() {
        let json = r#"{
            "titulo": "t",
            "blocos": [{"tipo": "botoes", "botoes": [{"rotulo": "Ok", "acao": "rm -rf"}]}]
        }"#;
        let err = ler_tela(json).expect_err("deveria falhar");
        assert!(err.contains("só pode ter"), "erro: {}", err);
    }

    #[test]
    fn texto_com_controle_rejeitado() {
        let json_final = "{\"titulo\": \"t\", \"blocos\": [{\"tipo\": \"texto\", \"texto\": \"bad\\u0007bell\"}]}";
        let err = ler_tela(json_final).expect_err("deveria falhar");
        assert!(err.contains("controle"), "erro: {}", err);
    }

    #[test]
    fn recusa_acao_repetida_e_json_grande() {
        let repetida = r#"{"titulo": "t", "blocos": [{"tipo": "botoes", "botoes": [
            {"rotulo": "A", "acao": "x"}, {"rotulo": "B", "acao": "x"}]}]}"#;
        let err = ler_tela(repetida).expect_err("deveria falhar");
        assert!(err.contains("repetida"), "erro: {}", err);

        let grande = format!(
            "{{\"titulo\": \"t\", \"blocos\": [], \"x\": \"{}\"}}",
            "a".repeat(MAX_BYTES_TELA)
        );
        let err = ler_tela(&grande).expect_err("deveria falhar");
        assert!(err.contains("bytes"), "erro: {}", err);
    }
}
