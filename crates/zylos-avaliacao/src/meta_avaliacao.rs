//! F71 — mede se o juiz serve: correlação com o rótulo humano e viés de autoria.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Amostra {
    pub documento: String,
    pub humano: f64,
    pub juiz: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pulado {
    PoucasAmostras,
    HumanoConstante,
    JuizConstante,
    ValorInvalido,
}

impl Pulado {
    fn explicar(self) -> &'static str {
        match self {
            Pulado::PoucasAmostras => "só há uma nota, e comparar pede pelo menos duas",
            Pulado::HumanoConstante => "a pessoa deu a mesma nota a todas as respostas",
            Pulado::JuizConstante => "o juiz deu a mesma nota a todas as respostas",
            Pulado::ValorInvalido => "há nota que não é número",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Correlacao {
    pub documento: String,
    pub amostras: usize,
    pub spearman: f64,
    pub kendall: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelatorioJuiz {
    pub por_documento: Vec<Correlacao>,
    pub pulados: Vec<(String, Pulado)>,
    pub spearman_medio: Option<f64>,
    pub kendall_medio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParAutoria {
    pub id: String,
    pub nota_humano: f64,
    pub nota_modelo: f64,
    #[serde(default)]
    pub preferido: Option<Autor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Autor {
    Humano,
    Modelo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViesAutoria {
    pub pares: usize,
    pub media_humano: f64,
    pub media_modelo: f64,
    pub vies: f64,
    pub prefere_modelo: f64,
    pub contra_pessoas: usize,
}

fn postos_medios(valores: &[f64]) -> Vec<f64> {
    let mut ordem: Vec<usize> = (0..valores.len()).collect();
    ordem.sort_by(|a, b| {
        valores[*a]
            .partial_cmp(&valores[*b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut postos = vec![0.0; valores.len()];
    let mut inicio = 0;
    while inicio < ordem.len() {
        let mut fim = inicio;
        while fim + 1 < ordem.len() && valores[ordem[fim + 1]] == valores[ordem[inicio]] {
            fim += 1;
        }
        let medio = (inicio as f64 + fim as f64) / 2.0 + 1.0;
        for pos in inicio..=fim {
            postos[ordem[pos]] = medio;
        }
        inicio = fim + 1;
    }
    postos
}

fn pearson(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }
    let mut soma_x = 0.0;
    let mut soma_y = 0.0;
    for i in 0..x.len() {
        if !x[i].is_finite() || !y[i].is_finite() {
            return None;
        }
        soma_x += x[i];
        soma_y += y[i];
    }
    let media_x = soma_x / x.len() as f64;
    let media_y = soma_y / y.len() as f64;
    let mut num = 0.0;
    let mut den_x = 0.0;
    let mut den_y = 0.0;
    for (x, y) in x.iter().zip(y.iter()) {
        let dx = x - media_x;
        let dy = y - media_y;
        num += dx * dy;
        den_x += dx * dx;
        den_y += dy * dy;
    }
    if den_x <= 0.0 || den_y <= 0.0 {
        return None;
    }
    Some(num / (den_x * den_y).sqrt())
}

/// Calcula o coeficiente de Spearman entre duas séries de valores.
pub fn spearman(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }
    for i in 0..x.len() {
        if !x[i].is_finite() || !y[i].is_finite() {
            return None;
        }
    }
    let postos_x = postos_medios(x);
    let postos_y = postos_medios(y);
    pearson(&postos_x, &postos_y)
}

/// Calcula o coeficiente de Kendall tau-b entre duas séries de valores.
pub fn kendall(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }
    for i in 0..x.len() {
        if !x[i].is_finite() || !y[i].is_finite() {
            return None;
        }
    }
    let n = x.len();
    let mut concordantes = 0.0;
    let mut discordantes = 0.0;
    let mut empates_x = 0.0;
    let mut empates_y = 0.0;
    let mut empates_xy = 0.0;
    for i in 0..n {
        for j in (i + 1)..n {
            let dx = x[i] - x[j];
            let dy = y[i] - y[j];
            if dx == 0.0 && dy == 0.0 {
                empates_xy += 1.0;
            } else if dx == 0.0 {
                empates_x += 1.0;
            } else if dy == 0.0 {
                empates_y += 1.0;
            } else if (dx > 0.0) == (dy > 0.0) {
                concordantes += 1.0;
            } else {
                discordantes += 1.0;
            }
        }
    }
    let total = (n * (n - 1) / 2) as f64;
    let den_x = total - empates_x - empates_xy;
    let den_y = total - empates_y - empates_xy;
    if den_x <= 0.0 || den_y <= 0.0 {
        return None;
    }
    Some((concordantes - discordantes) / (den_x * den_y).sqrt())
}

fn constante(valores: &[f64]) -> bool {
    if valores.is_empty() {
        return false;
    }
    let primeiro = valores[0];
    valores.iter().all(|v| *v == primeiro)
}

/// Mede a correlação do juiz com o rótulo humano, agrupada por documento.
pub fn medir(amostras: &[Amostra]) -> RelatorioJuiz {
    let mut nomes: Vec<String> = amostras
        .iter()
        .map(|amostra| amostra.documento.clone())
        .collect();
    nomes.sort();
    nomes.dedup();
    let mut por_documento = Vec::new();
    let mut pulados = Vec::new();
    for nome in &nomes {
        let grupo: Vec<&Amostra> = amostras.iter().filter(|a| &a.documento == nome).collect();
        if grupo.len() < 2 {
            pulados.push((nome.clone(), Pulado::PoucasAmostras));
            continue;
        }
        let humano: Vec<f64> = grupo.iter().map(|a| a.humano).collect();
        let juiz: Vec<f64> = grupo.iter().map(|a| a.juiz).collect();
        if humano.iter().any(|v| !v.is_finite()) || juiz.iter().any(|v| !v.is_finite()) {
            pulados.push((nome.clone(), Pulado::ValorInvalido));
            continue;
        }
        if constante(&humano) {
            pulados.push((nome.clone(), Pulado::HumanoConstante));
            continue;
        }
        if constante(&juiz) {
            pulados.push((nome.clone(), Pulado::JuizConstante));
            continue;
        }
        let rho = match spearman(&humano, &juiz) {
            Some(v) => v,
            None => {
                pulados.push((nome.clone(), Pulado::ValorInvalido));
                continue;
            }
        };
        let tau = match kendall(&humano, &juiz) {
            Some(v) => v,
            None => {
                pulados.push((nome.clone(), Pulado::ValorInvalido));
                continue;
            }
        };
        por_documento.push(Correlacao {
            documento: nome.clone(),
            amostras: grupo.len(),
            spearman: rho,
            kendall: tau,
        });
    }
    let media = |valores: Vec<f64>| -> Option<f64> {
        if valores.is_empty() {
            return None;
        }
        Some(valores.iter().sum::<f64>() / valores.len() as f64)
    };
    RelatorioJuiz {
        spearman_medio: media(por_documento.iter().map(|c| c.spearman).collect()),
        kendall_medio: media(por_documento.iter().map(|c| c.kendall).collect()),
        por_documento,
        pulados,
    }
}

/// Calcula o viés de autoria a partir dos pares válidos.
pub fn vies_autoria(pares: &[ParAutoria]) -> Option<ViesAutoria> {
    let validos: Vec<&ParAutoria> = pares
        .iter()
        .filter(|p| p.nota_humano.is_finite() && p.nota_modelo.is_finite())
        .collect();
    if validos.is_empty() {
        return None;
    }
    let n = validos.len() as f64;
    let soma_humano: f64 = validos.iter().map(|p| p.nota_humano).sum();
    let soma_modelo: f64 = validos.iter().map(|p| p.nota_modelo).sum();
    let media_humano = soma_humano / n;
    let media_modelo = soma_modelo / n;
    let prefere_modelo = validos
        .iter()
        .filter(|p| p.nota_modelo > p.nota_humano)
        .count() as f64
        / n;
    let contra_pessoas = validos
        .iter()
        .filter(|p| p.preferido == Some(Autor::Humano) && p.nota_modelo > p.nota_humano)
        .count();
    Some(ViesAutoria {
        pares: validos.len(),
        media_humano,
        media_modelo,
        vies: media_modelo - media_humano,
        prefere_modelo,
        contra_pessoas,
    })
}

impl RelatorioJuiz {
    /// Formata o relatório como texto Markdown.
    pub fn para_markdown(&self) -> String {
        let mut texto = String::from("# Relatório do juiz\n\n");
        texto.push_str("## Correlação por documento\n\n");
        if self.por_documento.is_empty() {
            texto.push_str("Nenhum documento com correlação calculada.\n");
        } else {
            texto.push_str("| Documento | Amostras | Spearman | Kendall |\n");
            texto.push_str("| --- | ---: | ---: | ---: |\n");
            for c in &self.por_documento {
                texto.push_str(&format!(
                    "| {} | {} | {:.6} | {:.6} |\n",
                    c.documento, c.amostras, c.spearman, c.kendall
                ));
            }
        }
        if !self.pulados.is_empty() {
            texto.push_str("\n## Documentos pulados\n\n");
            for (nome, motivo) in &self.pulados {
                texto.push_str(&format!("- {nome}: {}\n", motivo.explicar()));
            }
        }
        if let Some(v) = self.spearman_medio {
            texto.push_str(&format!("\nSpearman médio: {:.6}\n", v));
        }
        if let Some(v) = self.kendall_medio {
            texto.push_str(&format!("Kendall médio: {:.6}\n", v));
        }
        texto
    }
}

impl ViesAutoria {
    /// Formata o viés de autoria como texto Markdown.
    pub fn para_markdown(&self) -> String {
        [
            "# Viés de autoria\n".to_string(),
            format!("- Pares: {}", self.pares),
            format!("- Média humano: {:.6}", self.media_humano),
            format!("- Média modelo: {:.6}", self.media_modelo),
            format!("- Viés (modelo - humano): {:.6}", self.vies),
            format!("- Prefere modelo: {:.6}", self.prefere_modelo),
            format!("- Contra as pessoas: {}\n", self.contra_pessoas),
        ]
        .join("\n")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quase(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn spearman_com_empates() {
        let v = spearman(&[1.0, 2.0, 2.0, 3.0], &[1.0, 2.0, 3.0, 4.0]);
        assert!(v.is_some());
        assert!(quase(v.unwrap(), 0.948683));
    }

    #[test]
    fn kendall_com_empates() {
        let v = kendall(&[1.0, 2.0, 2.0, 3.0], &[1.0, 2.0, 3.0, 4.0]);
        assert!(v.is_some());
        assert!(quase(v.unwrap(), 0.912871));
    }

    #[test]
    fn spearman_perfeito_e_inverso() {
        assert!(quase(
            spearman(&[1.0, 2.0, 3.0], &[10.0, 20.0, 30.0]).unwrap(),
            1.0
        ));
        assert!(quase(
            spearman(&[1.0, 2.0, 3.0], &[30.0, 20.0, 10.0]).unwrap(),
            -1.0
        ));
    }

    #[test]
    fn spearman_erros() {
        assert_eq!(spearman(&[1.0, 2.0], &[1.0]), None);
        assert_eq!(spearman(&[1.0], &[1.0]), None);
        assert_eq!(spearman(&[1.0, f64::NAN], &[1.0, 2.0]), None);
        assert_eq!(spearman(&[1.0, 1.0], &[1.0, 2.0]), None);
    }

    #[test]
    fn kendall_erros() {
        assert_eq!(kendall(&[1.0, 2.0], &[1.0]), None);
        assert_eq!(kendall(&[1.0], &[1.0]), None);
        assert_eq!(kendall(&[1.0, f64::INFINITY], &[1.0, 2.0]), None);
        assert_eq!(kendall(&[1.0, 1.0], &[1.0, 2.0]), None);
    }

    #[test]
    fn medir_humano_constante_nao_derruba_outros() {
        let amostras = vec![
            Amostra {
                documento: "a".into(),
                humano: 2.0,
                juiz: 1.0,
            },
            Amostra {
                documento: "a".into(),
                humano: 2.0,
                juiz: 2.0,
            },
            Amostra {
                documento: "b".into(),
                humano: 1.0,
                juiz: 1.0,
            },
            Amostra {
                documento: "b".into(),
                humano: 2.0,
                juiz: 2.0,
            },
            Amostra {
                documento: "b".into(),
                humano: 3.0,
                juiz: 3.0,
            },
        ];
        let rel = medir(&amostras);
        assert_eq!(
            rel.pulados,
            vec![("a".to_string(), Pulado::HumanoConstante)]
        );
        assert_eq!(rel.por_documento.len(), 1);
        assert_eq!(rel.por_documento[0].documento, "b");
        assert!(quase(rel.por_documento[0].spearman, 1.0));
        assert!(quase(rel.por_documento[0].kendall, 1.0));
        assert!(quase(rel.spearman_medio.unwrap(), 1.0));
        assert!(quase(rel.kendall_medio.unwrap(), 1.0));
    }

    #[test]
    fn medir_ordem_e_pulados() {
        let amostras = vec![
            Amostra {
                documento: "z".into(),
                humano: 1.0,
                juiz: 1.0,
            },
            Amostra {
                documento: "m".into(),
                humano: 1.0,
                juiz: 1.0,
            },
            Amostra {
                documento: "m".into(),
                humano: 2.0,
                juiz: 2.0,
            },
            Amostra {
                documento: "m".into(),
                humano: 3.0,
                juiz: 3.0,
            },
            Amostra {
                documento: "a".into(),
                humano: 1.0,
                juiz: 1.0,
            },
            Amostra {
                documento: "a".into(),
                humano: 2.0,
                juiz: 2.0,
            },
            Amostra {
                documento: "a".into(),
                humano: 3.0,
                juiz: 3.0,
            },
        ];
        let rel = medir(&amostras);
        assert_eq!(rel.por_documento.len(), 2);
        assert_eq!(rel.por_documento[0].documento, "a");
        assert_eq!(rel.por_documento[1].documento, "m");
        assert_eq!(rel.pulados, vec![("z".to_string(), Pulado::PoucasAmostras)]);
    }

    #[test]
    fn medir_juiz_constante_e_valor_invalido() {
        let amostras = vec![
            Amostra {
                documento: "j".into(),
                humano: 1.0,
                juiz: 5.0,
            },
            Amostra {
                documento: "j".into(),
                humano: 2.0,
                juiz: 5.0,
            },
            Amostra {
                documento: "v".into(),
                humano: 1.0,
                juiz: 1.0,
            },
            Amostra {
                documento: "v".into(),
                humano: f64::NAN,
                juiz: 2.0,
            },
        ];
        let rel = medir(&amostras);
        assert!(rel.por_documento.is_empty());
        assert_eq!(rel.pulados.len(), 2);
        assert_eq!(rel.pulados[0], ("j".to_string(), Pulado::JuizConstante));
        assert_eq!(rel.pulados[1], ("v".to_string(), Pulado::ValorInvalido));
        assert_eq!(rel.spearman_medio, None);
        assert_eq!(rel.kendall_medio, None);
    }

    #[test]
    fn vies_autoria_media_e_prefere_modelo() {
        let pares = vec![
            ParAutoria {
                id: "1".into(),
                nota_humano: 1.0,
                nota_modelo: 3.0,
                preferido: Some(Autor::Humano),
            },
            ParAutoria {
                id: "2".into(),
                nota_humano: 2.0,
                nota_modelo: 2.0,
                preferido: Some(Autor::Modelo),
            },
            ParAutoria {
                id: "3".into(),
                nota_humano: 4.0,
                nota_modelo: 5.0,
                preferido: None,
            },
        ];
        let v = vies_autoria(&pares).unwrap();
        assert_eq!(v.pares, 3);
        assert!(quase(v.media_humano, 7.0 / 3.0));
        assert!(quase(v.media_modelo, 10.0 / 3.0));
        assert!(quase(v.vies, 1.0));
        assert!(quase(v.prefere_modelo, 2.0 / 3.0));
        assert_eq!(v.contra_pessoas, 1);
    }

    #[test]
    fn vies_autoria_sem_pares_validos() {
        assert_eq!(vies_autoria(&[]), None);
        let pares = vec![ParAutoria {
            id: "1".into(),
            nota_humano: f64::NAN,
            nota_modelo: 1.0,
            preferido: None,
        }];
        assert_eq!(vies_autoria(&pares), None);
    }

    #[test]
    fn markdown_relatorio() {
        let rel = medir(&[
            Amostra {
                documento: "b".into(),
                humano: 1.0,
                juiz: 1.0,
            },
            Amostra {
                documento: "b".into(),
                humano: 2.0,
                juiz: 2.0,
            },
        ]);
        let md = rel.para_markdown();
        assert!(md.contains("b"));
        assert!(md.contains("Spearman"));
    }

    #[test]
    fn markdown_vies() {
        let v = vies_autoria(&[ParAutoria {
            id: "1".into(),
            nota_humano: 1.0,
            nota_modelo: 2.0,
            preferido: None,
        }])
        .unwrap();
        let md = v.para_markdown();
        assert!(md.contains("Viés"));
        assert!(md.contains("1.000000"));
    }

    #[test]
    fn serializacao_pulado() {
        let texto = serde_json::to_string(&Pulado::HumanoConstante).unwrap();
        assert_eq!(texto, "\"humano_constante\"");
        let v: Pulado = serde_json::from_str("\"juiz_constante\"").unwrap();
        assert_eq!(v, Pulado::JuizConstante);
    }
}
