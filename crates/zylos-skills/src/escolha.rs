//! Banco de prova da escolha de skills (F78.9): mede, sem rede e sem modelo, se cada pedido de
//! exemplo acha a skill certa, e avisa quando duas descrições se confundem.
//!
//! É uma busca por palavras (BM25), mais simples que o modelo que escolhe de verdade. Serve
//! para comparar antes e depois: se a skill nova passa na frente aqui, a descrição dela está
//! roubando pedidos. Ideia de lov-alt/skill-distill (MIT), escrita do zero.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Os pedidos de exemplo de uma pasta de skills, um JSON por linha.
pub const ARQUIVO_EXEMPLOS: &str = "exemplos-escolha.jsonl";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub nome: String,
    pub descricao: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoExemplo {
    pub pedido: String,
    pub certa: String,
}

/// Lê o conteúdo de um [`ARQUIVO_EXEMPLOS`].
pub fn ler_exemplos(texto: &str) -> Result<Vec<PedidoExemplo>, String> {
    texto
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("linha {}: {e}", n + 1)))
        .collect()
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'ê' | 'è' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        _ => c,
    }
}

const VAZIAS: &[&str] = &[
    "para", "com", "que", "uma", "por", "dos", "das", "nos", "nas", "sem", "ser", "quando", "usar",
    "use", "skill",
];

/// Minúsculas, sem acento, sem palavra vazia e sem o "s" do plural.
fn palavras(texto: &str) -> Vec<String> {
    let limpo: String = texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(sem_acento)
        .collect();
    limpo
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() > 2 && !VAZIAS.contains(p))
        .map(|p| match p.strip_suffix('s') {
            Some(raiz) if p.chars().count() > 4 => raiz.to_string(),
            _ => p.to_string(),
        })
        .collect()
}

fn frequencias(palavras: Vec<String>) -> BTreeMap<String, f64> {
    let mut mapa = BTreeMap::new();
    for p in palavras {
        *mapa.entry(p).or_insert(0.0) += 1.0;
    }
    mapa
}

/// Peso da palavra: quanto menos skills a usam, mais ela vale.
fn peso(palavra: &str, docs: &[BTreeMap<String, f64>]) -> f64 {
    let com = docs.iter().filter(|d| d.contains_key(palavra)).count() as f64;
    (1.0 + (docs.len() as f64 - com + 0.5) / (com + 0.5)).ln()
}

/// As skills que casam com o pedido e a nota de cada uma, da maior para a menor. O nome vale
/// em dobro.
pub fn ordenar<'a>(pedido: &str, skills: &'a [Skill]) -> Vec<(&'a str, f64)> {
    const K1: f64 = 1.2;
    const B: f64 = 0.75;
    let docs: Vec<_> = skills
        .iter()
        .map(|s| frequencias(palavras(&format!("{0} {0} {1}", s.nome, s.descricao))))
        .collect();
    let tamanhos: Vec<f64> = docs.iter().map(|d| d.values().sum()).collect();
    let medio = (tamanhos.iter().sum::<f64>() / tamanhos.len().max(1) as f64).max(1.0);
    let termos: BTreeSet<String> = palavras(pedido).into_iter().collect();
    let mut notas: Vec<(&str, f64)> = skills
        .iter()
        .zip(docs.iter().zip(&tamanhos))
        .map(|(s, (doc, tamanho))| {
            let nota = termos
                .iter()
                .filter_map(|t| doc.get(t).map(|tf| (t, tf)))
                .map(|(t, tf)| {
                    peso(t, &docs) * tf * (K1 + 1.0) / (tf + K1 * (1.0 - B + B * tamanho / medio))
                })
                .sum();
            (s.nome.as_str(), nota)
        })
        .filter(|(_, nota)| *nota > 0.0)
        .collect();
    notas.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    notas
}

/// Onde a certa ficou num pedido (1 = primeira) e quem ficou na frente ou empatada com ela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Colocacao {
    pub pedido: String,
    pub certa: String,
    pub lugar: Option<usize>,
    pub na_frente: Option<String>,
}

fn colocar(skills: &[Skill], exemplo: &PedidoExemplo) -> Colocacao {
    let notas = ordenar(&exemplo.pedido, skills);
    let nota = notas
        .iter()
        .find(|(n, _)| *n == exemplo.certa)
        .map(|(_, nota)| *nota);
    // Empate conta contra a certa: quem escolhe pode pegar a outra.
    let rivais: Vec<&str> = notas
        .iter()
        .filter(|(n, x)| *n != exemplo.certa && nota.is_none_or(|certa| *x >= certa))
        .map(|(n, _)| *n)
        .collect();
    Colocacao {
        pedido: exemplo.pedido.clone(),
        certa: exemplo.certa.clone(),
        lugar: nota.map(|_| rivais.len() + 1),
        na_frente: rivais.first().map(|n| n.to_string()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Placar {
    pub colocacoes: Vec<Colocacao>,
}

impl Placar {
    fn ate(&self, lugar: usize) -> usize {
        self.colocacoes
            .iter()
            .filter(|c| c.lugar.is_some_and(|l| l <= lugar))
            .count()
    }

    /// Pedidos em que a certa veio em primeiro.
    pub fn primeira(&self) -> usize {
        self.ate(1)
    }

    /// Pedidos em que a certa veio entre as cinco primeiras.
    pub fn entre_cinco(&self) -> usize {
        self.ate(5)
    }

    pub fn relatorio(&self) -> String {
        let mut linhas = vec![format!(
            "Escolha certa: {} de {} em primeiro, {} entre as cinco primeiras.",
            self.primeira(),
            self.colocacoes.len(),
            self.entre_cinco()
        )];
        for c in self.colocacoes.iter().filter(|c| c.lugar != Some(1)) {
            let motivo = match (c.lugar, &c.na_frente) {
                (Some(_), Some(outra)) => format!("veio antes {outra}"),
                _ => "que não apareceu".to_string(),
            };
            linhas.push(format!(
                "- \"{}\": a certa é {}, {motivo}",
                c.pedido, c.certa
            ));
        }
        linhas.join("\n")
    }
}

pub fn medir(skills: &[Skill], exemplos: &[PedidoExemplo]) -> Placar {
    Placar {
        colocacoes: exemplos.iter().map(|e| colocar(skills, e)).collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Parecidas {
    pub a: String,
    pub b: String,
    pub semelhanca: f64,
}

/// A partir daqui duas descrições se confundem.
pub const LIMITE_PARECIDAS: f64 = 0.6;

/// Pares de skills com descrição parecida (0 a 1), do mais parecido para o menos.
pub fn parecidas(skills: &[Skill], limite: f64) -> Vec<Parecidas> {
    let docs: Vec<_> = skills
        .iter()
        .map(|s| frequencias(palavras(&s.descricao)))
        .collect();
    let vetores: Vec<BTreeMap<&str, f64>> = docs
        .iter()
        .map(|d| {
            let v: BTreeMap<&str, f64> = d
                .iter()
                .map(|(p, tf)| (p.as_str(), tf * peso(p, &docs)))
                .collect();
            let norma = v.values().map(|x| x * x).sum::<f64>().sqrt();
            v.into_iter().map(|(p, x)| (p, x / norma)).collect()
        })
        .collect();
    let mut pares = Vec::new();
    for (i, (a, va)) in skills.iter().zip(&vetores).enumerate() {
        for (b, vb) in skills.iter().zip(&vetores).skip(i + 1) {
            let semelhanca = va.iter().filter_map(|(p, x)| Some(x * vb.get(p)?)).sum();
            if semelhanca >= limite {
                pares.push(Parecidas {
                    a: a.nome.clone(),
                    b: b.nome.clone(),
                    semelhanca,
                });
            }
        }
    }
    pares.sort_by(|x, y| y.semelhanca.total_cmp(&x.semelhanca));
    pares
}

/// O que a skill nova estraga: o primeiro pedido em que a certa vinha em primeiro, ou entre as
/// cinco, e deixa de vir. A nova substitui a de mesmo nome.
pub fn nova_piora(skills: &[Skill], nova: &Skill, exemplos: &[PedidoExemplo]) -> Option<String> {
    let mut com_nova: Vec<Skill> = skills
        .iter()
        .filter(|s| s.nome != nova.nome)
        .cloned()
        .collect();
    com_nova.push(nova.clone());
    let faixa = |c: &Colocacao| match c.lugar {
        Some(1) => 0,
        Some(2..=5) => 1,
        _ => 2,
    };
    let antes = medir(skills, exemplos).colocacoes;
    let depois = medir(&com_nova, exemplos).colocacoes;
    antes
        .iter()
        .zip(&depois)
        .find(|(a, d)| faixa(d) > faixa(a))
        .map(|(_, d)| {
            format!(
                "no pedido \"{}\", a skill certa é {}, mas {} passou na frente",
                d.pedido,
                d.certa,
                d.na_frente.as_deref().unwrap_or("nenhuma")
            )
        })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn skill(nome: &str, descricao: &str) -> Skill {
        Skill {
            nome: nome.into(),
            descricao: descricao.into(),
        }
    }

    fn catalogo() -> Vec<Skill> {
        vec![
            skill("resumo", "Faz resumo de textos longos"),
            skill("traduzir", "Traduz documentos para outros idiomas"),
            skill("planilha", "Monta planilhas com gráficos mensais"),
        ]
    }

    fn exemplos() -> Vec<PedidoExemplo> {
        ler_exemplos(
            r#"{"pedido": "um RESUMO deste texto", "certa": "resumo"}

{"pedido": "grafico mensal na planilha", "certa": "planilha"}"#,
        )
        .unwrap()
    }

    #[test]
    fn acento_caixa_e_plural_nao_atrapalham() {
        let p = medir(&catalogo(), &exemplos());
        assert_eq!((p.primeira(), p.entre_cinco()), (2, 2));
    }

    #[test]
    fn copia_e_recusada_e_skill_sem_relacao_passa() {
        let copia = skill("resumo-texto", "Faz resumo de textos longos");
        let motivo = nova_piora(&catalogo(), &copia, &exemplos()).unwrap();
        assert!(motivo.contains("resumo-texto passou na frente"), "{motivo}");
        let outra = skill("agenda", "Marca reuniões no calendário");
        assert_eq!(nova_piora(&catalogo(), &outra, &exemplos()), None);
    }

    #[test]
    fn melhorar_a_propria_skill_tambem_e_medido() {
        let pior = skill("resumo", "Ajuda com coisas");
        let melhor = skill("resumo", "Faz resumo de textos, artigos e livros");
        assert_eq!(nova_piora(&catalogo(), &melhor, &exemplos()), None);
        // O nome ainda casa com o pedido, então a certa continua em primeiro.
        assert_eq!(nova_piora(&catalogo(), &pior, &exemplos()), None);
    }

    #[test]
    fn empate_conta_contra_a_certa() {
        let duas = [skill("aa", "envia carta"), skill("bb", "envia carta")];
        let e = [PedidoExemplo {
            pedido: "enviar carta".into(),
            certa: "aa".into(),
        }];
        let p = medir(&duas, &e);
        assert_eq!((p.primeira(), p.entre_cinco()), (0, 1));
        assert!(p.relatorio().contains("veio antes bb"));
    }

    #[test]
    fn parecidas_acha_so_o_par_copiado() {
        let mut v = catalogo();
        v.push(skill("resumir", "Faz resumos de texto longo"));
        let pares = parecidas(&v, LIMITE_PARECIDAS);
        assert_eq!(pares.len(), 1);
        assert_eq!((&*pares[0].a, &*pares[0].b), ("resumo", "resumir"));
    }

    #[test]
    fn vazio_nao_quebra() {
        assert_eq!(medir(&[], &[]).primeira(), 0);
        assert!(ordenar("algo", &[]).is_empty());
        assert!(parecidas(&[skill("a", ""), skill("b", "")], 0.1).is_empty());
        assert!(ler_exemplos("{}").is_err());
    }
}
