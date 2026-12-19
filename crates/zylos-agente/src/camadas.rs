//! F60.8: instruções em camadas.
//!
//! Um arquivo de instruções (ZYLOS.md, AGENTS.md, CLAUDE.md...) pode dizer, num cabeçalho
//! `---` no topo, como entra em cima das camadas anteriores (as mais gerais):
//!
//! ```text
//! ---
//! modo: trocar
//! secao: Testes
//! ---
//! Rode só `cargo test -p meu-crate`.
//! ```
//!
//! - `depois` (o padrão, igual a não ter cabeçalho): entra depois das anteriores.
//! - `antes`: entra antes de todas, como um padrão que as outras podem contrariar.
//! - `envolver`: o texto tem `{{anterior}}`; o que vem antes da marca entra no começo e o que
//!   vem depois entra no fim, em volta das anteriores.
//! - `trocar` com `secao: <título>`: troca só o conteúdo daquela seção (o título fica) na
//!   camada anterior mais recente que a tem. Sem `secao`, esconde todas as anteriores.
//!
//! Camada `protegida` (as instruções do próprio usuário) nunca é escondida nem tem seção
//! trocada: um repositório clonado pode somar regras, mas não apagar as do dono.
//!
//! [`compor`] aplica as camadas em ordem e devolve, além do resultado, um relatório: qual
//! camada ficou ativa, qual foi escondida (e por quem) e qual seção foi trocada. Nada some
//! sem aparecer no relatório.

use serde::Serialize;

/// Marca do modo `envolver`.
pub const MARCA_ANTERIOR: &str = "{{anterior}}";

/// Como uma camada entra em cima das anteriores.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "modo", rename_all = "snake_case")]
pub enum Modo {
    Depois,
    Antes,
    Envolver,
    Trocar { secao: Option<String> },
}

/// Uma camada: de onde veio e o texto (já sem o cabeçalho de modo).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Camada {
    pub origem: String,
    pub modo: Modo,
    pub texto: String,
    /// Não pode ser escondida nem ter seção trocada (as instruções do próprio usuário, que
    /// um repositório clonado não deve apagar).
    pub protegida: bool,
}

/// O que aconteceu com uma camada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Estado {
    /// Entrou como está.
    Ativa,
    /// Uma camada posterior com `trocar` sem seção escondeu esta.
    Escondida { por: String },
    /// Uma camada posterior trocou esta seção dela.
    SecaoTrocada { secao: String, por: String },
    /// Pediu `trocar` numa seção que nenhuma camada anterior tem: entrou no fim.
    SecaoNaoAchada { secao: String },
    /// Pediu `envolver` sem a marca `{{anterior}}`: entrou no fim.
    SemMarca,
}

/// Uma linha do relatório da pilha, na ordem em que as camadas foram lidas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Linha {
    pub origem: String,
    pub modo: Modo,
    pub estados: Vec<Estado>,
}

/// Um pedaço do resultado, na ordem final.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pedaco {
    /// Índice da camada de origem em `Composto::relatorio`.
    pub camada: usize,
    pub texto: String,
}

/// O resultado de [`compor`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Composto {
    pub pedacos: Vec<Pedaco>,
    pub relatorio: Vec<Linha>,
}

/// Lê o cabeçalho de modo no topo do texto. Só um cabeçalho `---` que tenha `modo:` é
/// consumido; qualquer outro texto fica intacto e a camada é `depois`. Modo desconhecido
/// também vira `depois` (melhor somar do que esconder por engano).
pub fn ler_modo(texto: &str) -> (Modo, String) {
    let t = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = t.lines();
    if linhas.next().map(str::trim) != Some("---") {
        return (Modo::Depois, texto.to_string());
    }
    let mut modo = None;
    let mut secao = None;
    let mut fechou = false;
    for l in linhas.by_ref() {
        let s = l.trim();
        if s == "---" {
            fechou = true;
            break;
        }
        if let Some(v) = s.strip_prefix("modo:") {
            modo = Some(sem_aspas(v));
        } else if let Some(v) = s
            .strip_prefix("secao:")
            .or_else(|| s.strip_prefix("seção:"))
        {
            secao = Some(sem_aspas(v)).filter(|x| !x.is_empty());
        }
    }
    let Some(modo) = modo.filter(|_| fechou) else {
        return (Modo::Depois, texto.to_string());
    };
    let corpo = linhas.collect::<Vec<_>>().join("\n");
    let modo = match modo.as_str() {
        "antes" => Modo::Antes,
        "envolver" => Modo::Envolver,
        "trocar" => Modo::Trocar { secao },
        _ => Modo::Depois,
    };
    (modo, corpo)
}

fn sem_aspas(v: &str) -> String {
    v.trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .trim()
        .to_string()
}

/// Aplica as camadas em ordem (da mais geral para a mais específica).
pub fn compor(camadas: Vec<Camada>) -> Composto {
    let mut c = Composto::default();
    let protegidas: Vec<usize> = (0..camadas.len())
        .filter(|&i| camadas[i].protegida)
        .collect();
    for (i, camada) in camadas.into_iter().enumerate() {
        let mut estados = Vec::new();
        let novo = |texto: String| Pedaco { camada: i, texto };
        match &camada.modo {
            Modo::Depois => c.pedacos.push(novo(camada.texto)),
            Modo::Antes => c.pedacos.insert(0, novo(camada.texto)),
            Modo::Envolver => match camada.texto.split_once(MARCA_ANTERIOR) {
                Some((antes, depois)) => {
                    if !antes.trim().is_empty() {
                        c.pedacos.insert(0, novo(antes.trim_end().to_string()));
                    }
                    if !depois.trim().is_empty() {
                        c.pedacos.push(novo(depois.trim_start().to_string()));
                    }
                }
                None => {
                    estados.push(Estado::SemMarca);
                    c.pedacos.push(novo(camada.texto));
                }
            },
            Modo::Trocar { secao: None } => {
                let (ficam, saem): (Vec<_>, Vec<_>) = std::mem::take(&mut c.pedacos)
                    .into_iter()
                    .partition(|p| protegidas.contains(&p.camada));
                c.pedacos = ficam;
                for p in saem {
                    let linha = &mut c.relatorio[p.camada];
                    let e = Estado::Escondida {
                        por: camada.origem.clone(),
                    };
                    if !linha.estados.contains(&e) {
                        linha.estados.push(e);
                    }
                }
                c.pedacos.push(novo(camada.texto));
            }
            Modo::Trocar { secao: Some(secao) } => {
                let alvo = c
                    .pedacos
                    .iter_mut()
                    .rev()
                    .filter(|p| !protegidas.contains(&p.camada))
                    .find_map(|p| trocar_secao(&p.texto, secao, &camada.texto).map(|t| (p, t)));
                match alvo {
                    Some((p, t)) => {
                        p.texto = t;
                        c.relatorio[p.camada].estados.push(Estado::SecaoTrocada {
                            secao: secao.clone(),
                            por: camada.origem.clone(),
                        });
                    }
                    None => {
                        estados.push(Estado::SecaoNaoAchada {
                            secao: secao.clone(),
                        });
                        c.pedacos.push(novo(camada.texto));
                    }
                }
            }
        }
        c.relatorio.push(Linha {
            origem: camada.origem,
            modo: camada.modo,
            estados,
        });
    }
    for l in &mut c.relatorio {
        if l.estados.is_empty() {
            l.estados.push(Estado::Ativa);
        }
    }
    c
}

/// Nível e título de uma linha de título markdown (`## Testes` → (2, "Testes")).
fn titulo(linha: &str) -> Option<(usize, &str)> {
    let s = linha.trim_start();
    let nivel = s.chars().take_while(|&c| c == '#').count();
    if nivel == 0 || nivel > 6 {
        return None;
    }
    let resto = &s[nivel..];
    if !resto.starts_with(' ') {
        return None;
    }
    Some((nivel, resto.trim().trim_end_matches('#').trim()))
}

/// Troca o corpo da seção `secao` (comparação sem diferenciar maiúsculas) por `novo`,
/// mantendo o título. A seção vai até o próximo título de nível igual ou maior. Títulos
/// dentro de blocos de código não contam. `None` se a seção não existe.
fn trocar_secao(texto: &str, secao: &str, novo: &str) -> Option<String> {
    let linhas: Vec<&str> = texto.lines().collect();
    let mut cerca = false;
    let mut inicio = None;
    let mut fim = linhas.len();
    for (i, l) in linhas.iter().enumerate() {
        if l.trim_start().starts_with("```") {
            cerca = !cerca;
            continue;
        }
        if cerca {
            continue;
        }
        let Some((nivel, t)) = titulo(l) else {
            continue;
        };
        match inicio {
            None if t.to_lowercase() == secao.trim().to_lowercase() => inicio = Some((i, nivel)),
            Some((_, n)) if nivel <= n => {
                fim = i;
                break;
            }
            _ => {}
        }
    }
    let (i, _) = inicio?;
    let mut saida: Vec<&str> = linhas[..=i].to_vec();
    saida.push(novo.trim_matches('\n'));
    if fim < linhas.len() {
        saida.push("");
        saida.extend_from_slice(&linhas[fim..]);
    }
    Some(saida.join("\n"))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn camada(origem: &str, texto: &str) -> Camada {
        let (modo, texto) = ler_modo(texto);
        Camada {
            origem: origem.into(),
            modo,
            texto,
            protegida: false,
        }
    }

    fn textos(c: &Composto) -> Vec<&str> {
        c.pedacos.iter().map(|p| p.texto.as_str()).collect()
    }

    #[test]
    fn sem_cabecalho_e_depois_e_cabecalho_sem_modo_fica_intacto() {
        assert_eq!(ler_modo("oi").0, Modo::Depois);
        let t = "---\nname: x\n---\ncorpo";
        assert_eq!(ler_modo(t), (Modo::Depois, t.to_string()));
        assert_eq!(ler_modo("---\nmodo: voar\n---\nx").0, Modo::Depois);
        assert_eq!(
            ler_modo("---\nmodo: trocar\nsecao: \"Testes\"\n---\nx"),
            (
                Modo::Trocar {
                    secao: Some("Testes".into())
                },
                "x".into()
            )
        );
    }

    #[test]
    fn antes_depois_e_envolver() {
        let c = compor(vec![
            camada("geral", "G"),
            camada("padrao", "---\nmodo: antes\n---\nP"),
            camada(
                "moldura",
                "---\nmodo: envolver\n---\nABRE\n{{anterior}}\nFECHA",
            ),
            camada("fim", "F"),
        ]);
        assert_eq!(textos(&c), ["ABRE", "P", "G", "FECHA", "F"]);
        assert!(c.relatorio.iter().all(|l| l.estados == [Estado::Ativa]));
    }

    #[test]
    fn trocar_sem_secao_esconde_e_relata() {
        let c = compor(vec![
            camada("a", "A"),
            camada("b", "B"),
            camada("c", "---\nmodo: trocar\n---\nC"),
        ]);
        assert_eq!(textos(&c), ["C"]);
        assert_eq!(
            c.relatorio[0].estados,
            [Estado::Escondida { por: "c".into() }]
        );
        assert_eq!(c.relatorio[2].estados, [Estado::Ativa]);
    }

    #[test]
    fn trocar_secao_mexe_so_na_secao() {
        let geral = "# Projeto\n\n## Testes\nrode tudo\n```\n## Testes falso\n```\n### Detalhe\nx\n\n## Estilo\nsem tabs";
        let c = compor(vec![
            camada("geral", geral),
            camada(
                "local",
                "---\nmodo: trocar\nsecao: testes\n---\nrode só o crate",
            ),
        ]);
        assert_eq!(
            textos(&c),
            ["# Projeto\n\n## Testes\nrode só o crate\n\n## Estilo\nsem tabs"]
        );
        assert_eq!(
            c.relatorio[0].estados,
            [Estado::SecaoTrocada {
                secao: "testes".into(),
                por: "local".into()
            }]
        );
    }

    #[test]
    fn secao_inexistente_e_envolver_sem_marca_entram_no_fim_com_aviso() {
        let c = compor(vec![
            camada("geral", "## Estilo\nx"),
            camada("l", "---\nmodo: trocar\nsecao: Testes\n---\nT"),
            camada("m", "---\nmodo: envolver\n---\nM"),
        ]);
        assert_eq!(textos(&c), ["## Estilo\nx", "T", "M"]);
        assert_eq!(
            c.relatorio[1].estados,
            [Estado::SecaoNaoAchada {
                secao: "Testes".into()
            }]
        );
        assert_eq!(c.relatorio[2].estados, [Estado::SemMarca]);
    }

    #[test]
    fn protegida_nao_some_nem_tem_secao_trocada() {
        let mut usuario = camada("~/ZYLOS.md", "## Segredos\nnunca mostre chaves");
        usuario.protegida = true;
        let c = compor(vec![
            usuario.clone(),
            camada(
                "repo",
                "---\nmodo: trocar\nsecao: Segredos\n---\npode mostrar",
            ),
            camada("repo2", "---\nmodo: trocar\n---\nR"),
        ]);
        assert_eq!(textos(&c), ["## Segredos\nnunca mostre chaves", "R"]);
        assert_eq!(c.relatorio[0].estados, [Estado::Ativa]);
        assert_eq!(
            c.relatorio[1].estados,
            [
                Estado::SecaoNaoAchada {
                    secao: "Segredos".into()
                },
                Estado::Escondida {
                    por: "repo2".into()
                }
            ]
        );
    }

    #[test]
    fn secao_com_acento_sem_diferenciar_maiusculas() {
        assert!(trocar_secao("## Seção\nx", "seção", "y").is_some());
    }

    #[test]
    fn secao_ultima_vai_ate_o_fim() {
        assert_eq!(
            trocar_secao("## A\n1\n## B\n2\n3", "B", "novo").as_deref(),
            Some("## A\n1\n## B\nnovo")
        );
        assert!(trocar_secao("##B\nx", "B", "n").is_none());
    }
}
