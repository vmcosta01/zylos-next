//! Pacote de contexto por papel: cada peça entra com o limite do seu papel e o que
//! ficou de fora é listado, nunca some em silêncio.

use serde::{Deserialize, Serialize};

/// Limite de caracteres de uma peça de que o papel depende.
pub const DEPENDE_MAX: usize = 2_000;
/// Limite de caracteres das demais peças.
pub const RESTO_MAX: usize = 240;
/// Acima deste número de omitidos, a lista resume com "e mais N".
const MAX_LISTA_OMITIDOS: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peca {
    pub id: String,
    pub titulo: String,
    pub texto: String,
    pub erro: bool,
    /// Página ou trecho cortado de algo maior: não vale como prova.
    pub parcial: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Omitido {
    pub id: String,
    pub titulo: String,
    /// Quantos caracteres da peça ficaram fora do pacote.
    pub caracteres_fora: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pacote {
    pub texto: String,
    pub omitidos: Vec<Omitido>,
    pub desconhecidos: Vec<String>,
}

/// Marcas de corte que o laço já usa: qualquer uma delas, o resultado é parcial.
const MARCAS_CORTADAS: &[&str] = &[
    "[resposta cortada:",
    "[resposta cortada;",
    "[cortado",
    "[mostrando as linhas ",
    "[mostrando até ",
    "[saída cortada]",
    "[página cortada]",
    "[mapa cortado em ",
];

/// Reconhece um resultado cortado/paginado pelas marcas que o laço já usa.
pub fn eh_parcial(texto: &str) -> bool {
    if MARCAS_CORTADAS.iter().any(|m| texto.contains(m)) {
        return true;
    }
    // "[a linha N foi cortada em": o número fica no meio da marca.
    texto.contains("[a linha ") && texto.contains(" foi cortada em ")
}

/// Monta o pacote: dependências primeiro (na ordem pedida), com o limite maior; o resto, com
/// o menor. Se passar de `max`, saem primeiro as que não são dependência, da mais antiga
/// para a mais nova. Toda peça cortada ou fora aparece em `omitidos` e na lista do fim.
pub fn montar(pecas: &[Peca], depende: &[String], max: usize) -> Pacote {
    let lugar = |p: &Peca| depende.iter().position(|d| *d == p.id);
    let mut ordem: Vec<&Peca> = pecas.iter().collect();
    // Ordenação estável: quem não é dependência fica no fim, na ordem recebida.
    ordem.sort_by_key(|p| lugar(p).unwrap_or(usize::MAX));
    let dependencias = ordem.iter().filter(|p| lugar(p).is_some()).count();
    let mut desconhecidos: Vec<String> = depende
        .iter()
        .filter(|d| !pecas.iter().any(|p| p.id == **d))
        .cloned()
        .collect();
    desconhecidos.sort();
    desconhecidos.dedup();

    // Quantos caracteres de cada peça entram; `None` = a peça ficou fora.
    let mut limites: Vec<Option<usize>> = (0..ordem.len())
        .map(|i| {
            Some(if i < dependencias {
                DEPENDE_MAX
            } else {
                RESTO_MAX
            })
        })
        .collect();
    let mut a_sair = (dependencias..ordem.len()).chain((0..dependencias).rev());
    loop {
        let omitidos = omitidos(&ordem, &limites);
        let texto = montar_texto(&ordem, &limites, &omitidos, &desconhecidos);
        let sai = (texto.chars().count() > max)
            .then(|| a_sair.next())
            .flatten();
        match sai {
            Some(i) => limites[i] = None,
            None => {
                return Pacote {
                    texto,
                    omitidos,
                    desconhecidos,
                }
            }
        }
    }
}

fn omitidos(ordem: &[&Peca], limites: &[Option<usize>]) -> Vec<Omitido> {
    ordem
        .iter()
        .zip(limites)
        .filter_map(|(p, limite)| {
            let fora = p.texto.chars().count().saturating_sub(limite.unwrap_or(0));
            (fora > 0).then(|| Omitido {
                id: p.id.clone(),
                titulo: p.titulo.clone(),
                caracteres_fora: fora,
            })
        })
        .collect()
}

fn montar_texto(
    ordem: &[&Peca],
    limites: &[Option<usize>],
    omitidos: &[Omitido],
    desconhecidos: &[String],
) -> String {
    let mut s = String::new();
    for (p, limite) in ordem.iter().zip(limites) {
        let Some(limite) = limite else { continue };
        s.push_str(&format!("## {} ({})\n", p.titulo, p.id));
        if p.parcial {
            s.push_str("[trecho: não vale como prova]\n");
        }
        if p.erro {
            s.push_str("(erro)\n");
        }
        s.extend(p.texto.chars().take(*limite));
        s.push_str("\n\n");
    }
    if !desconhecidos.is_empty() {
        s.push_str("Dependências pedidas que não existem: ");
        s.push_str(&desconhecidos.join(", "));
        s.push_str("\n\n");
    }
    if !omitidos.is_empty() {
        s.push_str("Ficou de fora: ");
        let mut partes: Vec<String> = omitidos
            .iter()
            .take(MAX_LISTA_OMITIDOS)
            .map(|o| {
                format!(
                    "{} ({}): {} caracteres fora",
                    o.titulo, o.id, o.caracteres_fora
                )
            })
            .collect();
        if omitidos.len() > MAX_LISTA_OMITIDOS {
            partes.push(format!("e mais {}", omitidos.len() - MAX_LISTA_OMITIDOS));
        }
        s.push_str(&partes.join("; "));
        s.push_str(". Se precisar, leia a fonte; não suponha.\n");
    }
    s.trim_end().to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn peca(id: &str, texto: String) -> Peca {
        Peca {
            id: id.into(),
            titulo: format!("título {id}"),
            texto,
            erro: false,
            parcial: false,
        }
    }

    #[test]
    fn limites_exatos_com_acentos() {
        let dep = peca("d1", "é".repeat(2_500));
        let resto = peca("r1", "á".repeat(300));
        let pacote = montar(&[dep, resto], &["d1".to_string()], 100_000);
        assert_eq!(pacote.omitidos.len(), 2);
        assert_eq!(pacote.omitidos[0].id, "d1");
        assert_eq!(pacote.omitidos[0].caracteres_fora, 500);
        assert_eq!(pacote.omitidos[1].id, "r1");
        assert_eq!(pacote.omitidos[1].caracteres_fora, 60);
        assert!(pacote.texto.contains(&"é".repeat(2_000)));
        assert!(!pacote.texto.contains(&"é".repeat(2_001)));
        assert!(pacote.texto.contains(&"á".repeat(240)));
        assert!(!pacote.texto.contains(&"á".repeat(241)));
        assert!(pacote.texto.contains("Ficou de fora:"));
        assert!(pacote
            .texto
            .contains("Se precisar, leia a fonte; não suponha."));
    }

    #[test]
    fn tudo_que_falta_esta_listado() {
        let pecas = vec![
            peca("a", "x".repeat(10)),
            peca("b", "y".repeat(500)),
            peca("c", "z".repeat(500)),
        ];
        let pacote = montar(&pecas, &[], 100_000);
        assert_eq!(pacote.omitidos.len(), 2);
        assert!(pacote.texto.contains("título b (b): 260 caracteres fora"));
        assert!(pacote.texto.contains("título c (c): 260 caracteres fora"));
    }

    #[test]
    fn teto_respeitado_e_sai_o_mais_antigo_nao_dependente() {
        let pecas: Vec<Peca> = (0..10)
            .map(|i| peca(&format!("p{i}"), "x".repeat(300)))
            .collect();
        let pacote = montar(&pecas, &["p9".to_string()], 1_000);
        assert!(
            pacote.texto.chars().count() <= 1_000,
            "{}",
            pacote.texto.len()
        );
        // A dependência p9 entra com 2.000 (a peça tem 300, então entra inteira).
        assert!(pacote.texto.contains("## título p9 (p9)"));
        // As mais antigas saem primeiro.
        assert!(!pacote.texto.contains("## título p0 (p0)"));
        assert!(pacote.omitidos.iter().any(|o| o.id == "p0"));
    }

    #[test]
    fn dependencia_desconhecida() {
        let pacote = montar(&[peca("a", "ok".into())], &["fantasma".to_string()], 10_000);
        assert_eq!(pacote.desconhecidos, vec!["fantasma".to_string()]);
        assert!(pacote.texto.contains("fantasma"));
    }

    #[test]
    fn toda_marca_de_corte_e_parcial() {
        for marca in MARCAS_CORTADAS {
            assert!(eh_parcial(&format!("começo\n{marca}")), "{marca}");
        }
        assert!(eh_parcial("x\n[a linha 3 foi cortada em 2000 caracteres]"));
        assert!(!eh_parcial("a linha 3 está inteira [a linha 4 também]"));
    }

    #[test]
    fn parcial_leva_aviso() {
        let mut p = peca("a", "trecho".into());
        p.parcial = true;
        let pacote = montar(&[p], &[], 10_000);
        assert!(pacote.texto.contains("[trecho: não vale como prova]"));
    }

    #[test]
    fn lista_acima_de_20_resume() {
        let pecas: Vec<Peca> = (0..25)
            .map(|i| peca(&format!("p{i}"), "x".repeat(300)))
            .collect();
        let pacote = montar(&pecas, &[], 100_000);
        assert_eq!(pacote.omitidos.len(), 25);
        assert!(pacote.texto.contains("e mais 5"));
    }
}
