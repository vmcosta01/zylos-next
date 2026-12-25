//! Versão de um assunto da memória: o sha256 (16 primeiros hexadecimais) do
//! conteúdo lido. Quem grava diz a versão que leu; se o texto mudou desde
//! então, a gravação é recusada em vez de sobrescrever sem aviso.

use std::fmt;

use sha2::{Digest, Sha256};

/// A versão de um texto: os 16 primeiros hexadecimais do sha256.
pub fn de(texto: &str) -> String {
    let mut h = Sha256::new();
    h.update(texto.as_bytes());
    let hex = format!("{:x}", h.finalize());
    hex[..16].to_string()
}
/// O que quem grava leu antes de gravar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Esperada {
    /// Não importa o que estava lá (ou o assunto ainda não existia).
    Qualquer,
    /// O assunto não existia quando foi lido.
    Ausente,
    /// A versão do texto lido.
    Versao(String),
}

impl Esperada {
    /// Interpreta o que veio da leitura: `None` ou `""` é [`Esperada::Qualquer`],
    /// `"nova"` é [`Esperada::Ausente`], o resto é a versão lida.
    pub fn de_texto(s: Option<&str>) -> Self {
        match s {
            None | Some("") => Esperada::Qualquer,
            Some("nova") => Esperada::Ausente,
            Some(v) => Esperada::Versao(v.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroEscrita {
    /// O texto atual não é o que quem gravou leu.
    Conflito { atual: Option<String> },
    /// A seção pedida não existe.
    SecaoAusente(String),
    /// O título aparece mais de uma vez.
    SecaoRepetida(String),
    /// Qualquer outro erro (projeto inexistente, texto vazio, tamanho, disco).
    Outro(String),
}

impl fmt::Display for ErroEscrita {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroEscrita::Conflito { atual } => {
                let versao = atual.as_deref().map_or_else(|| "nova".to_string(), de);
                write!(f, "outra conversa gravou isto depois que você leu (versão atual: {versao}). Junte as mudanças e grave de novo com essa versão.")?;
                match atual {
                    Some(t) => write!(f, "\n{t}"),
                    None => Ok(()),
                }
            }
            ErroEscrita::SecaoAusente(t) => write!(f, "não há a seção {t}"),
            ErroEscrita::SecaoRepetida(t) => write!(f, "a seção {t} aparece mais de uma vez"),
            ErroEscrita::Outro(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for ErroEscrita {}

/// Confere a versão esperada contra o texto atual (`None` = assunto ausente).
pub fn conferir(esperada: &Esperada, atual: Option<&str>) -> Result<(), ErroEscrita> {
    match esperada {
        Esperada::Qualquer => Ok(()),
        Esperada::Ausente => match atual {
            None => Ok(()),
            Some(t) => Err(ErroEscrita::Conflito {
                atual: Some(t.to_string()),
            }),
        },
        Esperada::Versao(v) => match atual {
            None => Err(ErroEscrita::Conflito { atual: None }),
            Some(t) if de(t) == *v => Ok(()),
            Some(t) => Err(ErroEscrita::Conflito {
                atual: Some(t.to_string()),
            }),
        },
    }
}

/// Nível de um título Markdown (`#` a `######` no começo da linha), ou `None`.
fn nivel(linha: &str) -> Option<usize> {
    let hashes = linha.bytes().take_while(|b| *b == b'#').count();
    if (1..=6).contains(&hashes) && linha[hashes..].starts_with(' ') {
        Some(hashes)
    } else {
        None
    }
}

/// Cerca de bloco de código: o sinal e quantos há (3 ou mais).
fn cerca(linha: &str) -> Option<(char, usize)> {
    let linha = linha.trim_start();
    let sinal = linha.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let quantos = linha.chars().take_while(|c| *c == sinal).count();
    (quantos >= 3).then_some((sinal, quantos))
}

/// Onde começa e termina cada seção: do título até o próximo título de nível igual ou menor.
/// Títulos dentro de bloco de código (``` ou ~~~) não contam.
fn trechos(texto: &str) -> Vec<&str> {
    let mut titulos: Vec<(usize, usize)> = Vec::new();
    // A cerca aberta: só fecha com o mesmo sinal, em número igual ou maior.
    let mut aberta: Option<(char, usize)> = None;
    let mut pos = 0;
    for linha in texto.split_inclusive('\n') {
        if let Some((sinal, quantos)) = cerca(linha) {
            match aberta {
                None => aberta = Some((sinal, quantos)),
                Some((s, n)) if s == sinal && quantos >= n => aberta = None,
                Some(_) => {}
            }
        } else if let Some(n) = nivel(linha).filter(|_| aberta.is_none()) {
            titulos.push((pos, n));
        }
        pos += linha.len();
    }
    titulos
        .iter()
        .enumerate()
        .map(|(i, (ini, n))| {
            let fim = titulos[i + 1..]
                .iter()
                .find(|(_, outro)| outro <= n)
                .map_or(texto.len(), |(p, _)| *p);
            &texto[*ini..fim]
        })
        .collect()
}

fn titulo_de(trecho: &str) -> &str {
    trecho.lines().next().unwrap_or_default()
}

/// As seções do texto: (linha do título inteira, versão do trecho).
pub fn secoes(texto: &str) -> Vec<(String, String)> {
    trechos(texto)
        .into_iter()
        .map(|t| (titulo_de(t).to_string(), de(t)))
        .collect()
}

/// Troca o trecho inteiro de uma seção (título incluído) pela `nova`, só se a versão do
/// trecho atual é `versao_da_secao`. O resto do texto não muda.
pub fn trocar_secao(
    texto: &str,
    titulo: &str,
    versao_da_secao: &str,
    nova: &str,
) -> Result<String, ErroEscrita> {
    let mut achados = trechos(texto)
        .into_iter()
        .filter(|t| titulo_de(t) == titulo);
    let Some(atual) = achados.next() else {
        return Err(ErroEscrita::SecaoAusente(titulo.to_string()));
    };
    if achados.next().is_some() {
        return Err(ErroEscrita::SecaoRepetida(titulo.to_string()));
    }
    if de(atual) != versao_da_secao {
        return Err(ErroEscrita::Conflito {
            atual: Some(atual.to_string()),
        });
    }
    let ini = atual.as_ptr() as usize - texto.as_ptr() as usize;
    let resto = &texto[ini + atual.len()..];
    // Sem quebra no fim, o título seguinte grudaria no trecho novo.
    let quebra = if resto.is_empty() || nova.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    Ok(format!("{}{nova}{quebra}{resto}", &texto[..ini]))
}

/// O texto que o agente lê: o assunto e, no fim, as versões para gravar de volta.
pub fn com_rodape(texto: &str) -> String {
    let mut saida = format!("{texto}{RODAPE}{}]", de(texto));
    let lista: Vec<String> = secoes(texto)
        .iter()
        .map(|(titulo, v)| format!("\"{titulo}\" = {v}"))
        .collect();
    if !lista.is_empty() {
        saida.push_str(&format!("{RODAPE_SECOES}{}]", lista.join("; ")));
    }
    saida
}

const RODAPE: &str = "\n\n[versão: ";
const RODAPE_SECOES: &str = "\n[seções: ";

/// Tira o rodapé de [`com_rodape`] que o agente copiou junto ao gravar de volta.
pub fn sem_rodape(texto: &str) -> &str {
    let Some(i) = texto.rfind(RODAPE) else {
        return texto;
    };
    let mut linhas = texto[i..].trim().lines();
    let so_rodape = linhas.next().is_some_and(|l| l.ends_with(']'))
        && linhas.all(|l| l.starts_with(RODAPE_SECOES.trim_start()) && l.ends_with(']'));
    if so_rodape {
        &texto[..i]
    } else {
        texto
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn rodape_copiado_nao_entra_na_memoria() {
        for t in ["sem seção", "# A\ntexto\n## B\nmais"] {
            assert_eq!(sem_rodape(&com_rodape(t)), t);
            assert_eq!(sem_rodape(t), t);
        }
        let citado = "a\n\n[versão: x]\nresto do texto";
        assert_eq!(sem_rodape(citado), citado);
    }

    #[test]
    fn cerca_maior_e_til_escondem_titulos() {
        for t in [
            "````\n```\n## Falso\n````\n## B\n",
            "~~~\n## Falso\n~~~\n## B\n",
        ] {
            let s = secoes(t);
            assert_eq!(s.len(), 1, "{t}");
            assert_eq!(s[0].0, "## B");
        }
    }
    #[test]
    fn conferir_qualquer_e_ausente() {
        assert_eq!(conferir(&Esperada::Qualquer, None), Ok(()));
        assert_eq!(conferir(&Esperada::Qualquer, Some("x")), Ok(()));
        assert_eq!(conferir(&Esperada::Ausente, None), Ok(()));
        assert!(matches!(
            conferir(&Esperada::Ausente, Some("x")),
            Err(ErroEscrita::Conflito { .. })
        ));
    }
    #[test]
    fn conferir_versao() {
        let v = de("texto");
        assert_eq!(
            conferir(&Esperada::Versao(v.clone()), Some("texto")),
            Ok(())
        );
        assert!(matches!(
            conferir(&Esperada::Versao(v), Some("outro")),
            Err(ErroEscrita::Conflito { .. })
        ));
        assert!(matches!(
            conferir(&Esperada::Versao(de("texto")), None),
            Err(ErroEscrita::Conflito { atual: None })
        ));
    }
    #[test]
    fn de_texto_interpreta() {
        assert_eq!(Esperada::de_texto(None), Esperada::Qualquer);
        assert_eq!(Esperada::de_texto(Some("")), Esperada::Qualquer);
        assert_eq!(Esperada::de_texto(Some("nova")), Esperada::Ausente);
        assert_eq!(
            Esperada::de_texto(Some("abc")),
            Esperada::Versao("abc".into())
        );
    }
    #[test]
    fn trocar_secao_no_meio_preserva_o_resto() {
        let texto = "# A\nconteúdo A\n## B\nconteúdo B\n## C\nconteúdo C\n";
        let v = de("## B\nconteúdo B\n");
        let novo = trocar_secao(texto, "## B", &v, "## B\nconteúdo novo\n").unwrap();
        assert_eq!(
            novo,
            "# A\nconteúdo A\n## B\nconteúdo novo\n## C\nconteúdo C\n"
        );
    }
    #[test]
    fn titulo_dentro_de_codigo_nao_conta() {
        let texto = "# A\n```\n## Falso\n```\n## B\nconteúdo\n";
        let v = de("## B\nconteúdo\n");
        let novo = trocar_secao(texto, "## B", &v, "## B\nnovo\n").unwrap();
        assert_eq!(novo, "# A\n```\n## Falso\n```\n## B\nnovo\n");
        assert_eq!(secoes(texto).len(), 2);
    }
    #[test]
    fn secao_repetida_e_ausente() {
        let texto = "## B\num\n## B\ndois\n";
        assert!(matches!(
            trocar_secao(texto, "## B", "x", "## B\nnovo\n"),
            Err(ErroEscrita::SecaoRepetida(_))
        ));
        assert!(matches!(
            trocar_secao(texto, "## Z", "x", "## Z\nnovo\n"),
            Err(ErroEscrita::SecaoAusente(_))
        ));
    }
    #[test]
    fn conflito_de_secao() {
        let texto = "## B\nconteúdo\n";
        assert!(matches!(
            trocar_secao(texto, "## B", "errada", "## B\nnovo\n"),
            Err(ErroEscrita::Conflito { .. })
        ));
    }

    #[test]
    fn secao_inclui_as_subsecoes() {
        let texto = "# A\na\n## B\nb\n### C\nc\n## D\nd\n";
        let nomes: Vec<_> = secoes(texto).into_iter().map(|(t, _)| t).collect();
        assert_eq!(nomes, ["# A", "## B", "### C", "## D"]);
        let v = de("## B\nb\n### C\nc\n");
        let novo = trocar_secao(texto, "## B", &v, "## B\nx").unwrap();
        assert_eq!(novo, "# A\na\n## B\nx\n## D\nd\n");
    }

    #[test]
    fn conflito_diz_a_versao_atual() {
        let e = conferir(&Esperada::Versao("x".into()), Some("texto")).unwrap_err();
        assert!(e.to_string().contains(&de("texto")), "{e}");
    }
}
