//! Políticas declarativas em `politicas.toml` (F32.8).
//!
//! Três camadas, da mais geral à mais específica: instalação (`~/.zylos/politicas.toml`),
//! projeto (`<projeto>/.zylos/politicas.toml`) e bot (`<bot>/politicas.toml`). A regra mais
//! restritiva vence (negar > perguntar > permitir), venha de qual camada vier. Cada arquivo
//! pode trazer `[[exemplo]]`s: no carregamento eles rodam contra o conjunto inteiro, e um
//! exemplo que não bate impede o carregamento (a política vem com o próprio teste).
//! `zylos-cli politicas testar` mostra o resultado sem subir nada.

/// Efeito de uma regra. A ordem dá a restrição: Negar > Perguntar > Permitir.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Efeito {
    Permitir,
    Perguntar,
    Negar,
}

/// Camada de origem da regra, da mais geral à mais específica.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Camada {
    Instalacao,
    Projeto,
    Bot,
}

/// Regra já lida, com a camada que a trouxe.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Regra {
    pub efeito: Efeito,
    pub ferramenta: String,
    pub motivo: Option<String>,
    pub camada: Camada,
}

/// Resultado de [`Politicas::avaliar`]: o efeito e a regra que o decidiu.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Decisao {
    pub efeito: Efeito,
    pub regra: Regra,
}

/// Falhas do carregamento.
#[derive(Debug, thiserror::Error)]
pub enum ErroPolitica {
    #[error("{arquivo}: {erro}")]
    Leitura { arquivo: String, erro: String },
    #[error("{arquivo}: regra inválida `{regra}`: {erro}")]
    Regra {
        arquivo: String,
        regra: String,
        erro: String,
    },
    #[error("{arquivo}: exemplo `{chamada}` esperava {esperado}, deu {obtido}")]
    Exemplo {
        arquivo: String,
        chamada: String,
        esperado: String,
        obtido: String,
    },
}

/// As regras de todas as camadas, já conferidas pelos exemplos.
#[derive(Debug, Clone, Default)]
pub struct Politicas {
    pub regras: Vec<Regra>,
}

/// O que um exemplo espera; `nenhum` exige que nenhuma regra case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Espera {
    Nenhum,
    Permitir,
    Perguntar,
    Negar,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RegraToml {
    efeito: Efeito,
    ferramenta: String,
    #[serde(default)]
    motivo: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ExemploToml {
    chamada: String,
    #[serde(default)]
    argumentos: serde_json::Value,
    espera: Espera,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ArquivoToml {
    #[serde(default, rename = "regra")]
    regras: Vec<RegraToml>,
    #[serde(default, rename = "exemplo")]
    exemplos: Vec<ExemploToml>,
}

impl Politicas {
    /// Lê as camadas na ordem dada; arquivo ausente é pulado. Depois de juntar todas, roda os
    /// exemplos de cada arquivo contra o conjunto inteiro; o primeiro que não bate é erro.
    pub fn carregar(camadas: &[(Camada, std::path::PathBuf)]) -> Result<Self, ErroPolitica> {
        let mut textos: Vec<(Camada, String, String)> = Vec::with_capacity(camadas.len());
        for (camada, caminho) in camadas {
            let arquivo = caminho.to_string_lossy().into_owned();
            match std::fs::read_to_string(caminho) {
                Ok(texto) => textos.push((*camada, arquivo, texto)),
                // Camada sem política é normal.
                Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => {}
                Err(erro) => {
                    return Err(ErroPolitica::Leitura {
                        arquivo,
                        erro: erro.to_string(),
                    })
                }
            }
        }
        let refs: Vec<(Camada, &str, &str)> = textos
            .iter()
            .map(|(c, a, t)| (*c, a.as_str(), t.as_str()))
            .collect();
        Self::de_textos(&refs)
    }

    /// Igual, a partir de textos: (camada, nome do arquivo, conteúdo).
    pub fn de_textos(camadas: &[(Camada, &str, &str)]) -> Result<Self, ErroPolitica> {
        let mut regras = Vec::new();
        // Os exemplos só valem com todas as camadas dentro: ficam guardados até o fim.
        let mut exemplos: Vec<(&str, ExemploToml)> = Vec::new();
        for &(camada, arquivo, texto) in camadas {
            let (r, e) = ler(camada, arquivo, texto)?;
            regras.extend(r);
            exemplos.extend(e.into_iter().map(|x| (arquivo, x)));
        }
        let politicas = Politicas { regras };
        for (arquivo, exemplo) in &exemplos {
            let esperado = match exemplo.espera {
                Espera::Nenhum => "nenhum",
                Espera::Permitir => "permitir",
                Espera::Perguntar => "perguntar",
                Espera::Negar => "negar",
            };
            let obtido = match politicas.avaliar(&exemplo.chamada, &exemplo.argumentos) {
                None => "nenhum",
                Some(d) => nome_efeito(d.efeito),
            };
            if esperado != obtido {
                return Err(ErroPolitica::Exemplo {
                    arquivo: arquivo.to_string(),
                    chamada: exemplo.chamada.clone(),
                    esperado: esperado.into(),
                    obtido: obtido.into(),
                });
            }
        }
        Ok(politicas)
    }

    /// A regra mais restritiva que casa com a chamada; empate de efeito vai para a camada mais
    /// específica (Bot > Projeto > Instalacao). `None` quando nenhuma casa.
    pub fn avaliar(&self, nome: &str, argumentos: &serde_json::Value) -> Option<Decisao> {
        self.regras
            .iter()
            .filter(|r| crate::permissoes::casa_regra_restritiva(&r.ferramenta, nome, argumentos))
            .max_by_key(|r| (r.efeito, r.camada))
            .map(|r| Decisao {
                efeito: r.efeito,
                regra: r.clone(),
            })
    }

    /// Joga as regras numa seção de aprovação: negar → `negar`, perguntar → `sempre`,
    /// permitir → `nunca`, sem repetir o que já está lá.
    pub fn aplicar(&self, aprov: &mut crate::bots::SecaoAprovacao) {
        for regra in &self.regras {
            // O projeto vem de um repositório alheio: um `permitir` dele nunca afrouxa a
            // aprovação (só restringe). `avaliar` continua mostrando o que o arquivo diz.
            if regra.efeito == Efeito::Permitir && regra.camada == Camada::Projeto {
                continue;
            }
            let lista = match regra.efeito {
                Efeito::Negar => &mut aprov.negar,
                Efeito::Perguntar => &mut aprov.sempre,
                Efeito::Permitir => &mut aprov.nunca,
            };
            if !lista.contains(&regra.ferramenta) {
                lista.push(regra.ferramenta.clone());
            }
        }
    }
}

/// O efeito como aparece no arquivo.
pub fn nome_efeito(e: Efeito) -> &'static str {
    match e {
        Efeito::Permitir => "permitir",
        Efeito::Perguntar => "perguntar",
        Efeito::Negar => "negar",
    }
}

/// Lê um arquivo: toml (campo desconhecido é erro) e cada regra por `validar_regra`, para
/// regra mal escrita nunca virar regra muda.
fn ler(
    camada: Camada,
    arquivo: &str,
    texto: &str,
) -> Result<(Vec<Regra>, Vec<ExemploToml>), ErroPolitica> {
    let lido: ArquivoToml = toml::from_str(texto).map_err(|erro| ErroPolitica::Leitura {
        arquivo: arquivo.to_string(),
        erro: erro.to_string(),
    })?;
    let mut regras = Vec::with_capacity(lido.regras.len());
    for r in lido.regras {
        crate::permissoes::validar_regra(&r.ferramenta).map_err(|erro| ErroPolitica::Regra {
            arquivo: arquivo.to_string(),
            regra: r.ferramenta.clone(),
            erro,
        })?;
        regras.push(Regra {
            efeito: r.efeito,
            ferramenta: r.ferramenta,
            motivo: r.motivo,
            camada,
        });
    }
    Ok((regras, lido.exemplos))
}

#[cfg(test)]
mod tests {
    use super::*;

    const F: &str = "executar";

    fn json() -> serde_json::Value {
        serde_json::json!({})
    }

    #[test]
    fn negar_na_instalacao_vence_permitir_no_bot() {
        let p = Politicas::de_textos(&[
            (
                Camada::Instalacao,
                "inst.toml",
                r#"[[regra]]
efeito = "negar"
ferramenta = "executar"
motivo = "proibido"
"#,
            ),
            (
                Camada::Bot,
                "bot.toml",
                r#"[[regra]]
efeito = "permitir"
ferramenta = "executar"
"#,
            ),
        ])
        .unwrap();
        let d = p.avaliar(F, &json()).unwrap();
        assert_eq!(d.efeito, Efeito::Negar);
        assert_eq!(d.regra.camada, Camada::Instalacao);
    }

    #[test]
    fn sem_regra_devolve_none() {
        let p = Politicas::de_textos(&[(Camada::Bot, "vazio.toml", "")]).unwrap();
        assert!(p.avaliar(F, &json()).is_none());
    }

    #[test]
    fn exemplo_errado_falha_na_carga() {
        let r = Politicas::de_textos(&[(
            Camada::Bot,
            "bot.toml",
            r#"[[regra]]
efeito = "negar"
ferramenta = "executar"

[[exemplo]]
chamada = "executar"
espera = "permitir"
"#,
        )]);
        assert!(matches!(r, Err(ErroPolitica::Exemplo { .. })), "{r:?}");
    }

    #[test]
    fn exemplo_nenhum_passa() {
        let r = Politicas::de_textos(&[(
            Camada::Bot,
            "bot.toml",
            r#"[[exemplo]]
chamada = "executar"
espera = "nenhum"
"#,
        )]);
        assert!(r.is_ok(), "{:?}", r.err());
    }

    #[test]
    fn campo_desconhecido_falha() {
        let r = Politicas::de_textos(&[(
            Camada::Bot,
            "bot.toml",
            r#"[[regra]]
efeito = "negar"
ferramenta = "executar"
extra = 1
"#,
        )]);
        assert!(r.is_err());
    }

    #[test]
    fn aplicar_nao_duplica() {
        let p = Politicas::de_textos(&[
            (
                Camada::Instalacao,
                "inst.toml",
                r#"[[regra]]
efeito = "negar"
ferramenta = "executar"
"#,
            ),
            (
                Camada::Bot,
                "bot.toml",
                r#"[[regra]]
efeito = "perguntar"
ferramenta = "navegar"
"#,
            ),
        ])
        .unwrap();
        let mut aprov = crate::bots::SecaoAprovacao::default();
        p.aplicar(&mut aprov);
        p.aplicar(&mut aprov);
        assert_eq!(aprov.negar.iter().filter(|n| *n == "executar").count(), 1);
        assert_eq!(aprov.sempre.iter().filter(|n| *n == "navegar").count(), 1);
        assert!(aprov.nunca.is_empty());
    }

    #[test]
    fn arquivo_ausente_e_ignorado() {
        let caminho = std::env::temp_dir().join("zylos_politicas_ausente_f32_8.toml");
        let p = Politicas::carregar(&[(Camada::Instalacao, caminho)]).unwrap();
        assert!(p.regras.is_empty());
        assert!(p.avaliar(F, &json()).is_none());
    }

    #[test]
    fn permitir_do_projeto_nao_afrouxa() {
        let p = Politicas::de_textos(&[(
            Camada::Projeto,
            "projeto.toml",
            r#"[[regra]]
efeito = "permitir"
ferramenta = "executar"
"#,
        )])
        .unwrap();
        let mut aprov = crate::bots::SecaoAprovacao::default();
        p.aplicar(&mut aprov);
        assert!(aprov.nunca.is_empty());
    }
}
