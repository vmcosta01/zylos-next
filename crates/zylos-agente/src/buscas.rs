//! 104.6 e 104.12: pesquisa na web sem resultado repetido e sem a mesma busca de novo.
//!
//! O resultado que diz o mesmo que outro já mostrado sai antes de o modelo ler; fica só o
//! endereço. A busca já feita com outras palavras é reconhecida de dois jeitos: pelos termos
//! (ordem, acento, plural e palavras de ligação não contam) ou pelos resultados, quando quase
//! todos já tinham vindo numa busca anterior. Na primeira vez ela roda e avisa; depois não roda.
//!
//! 104.10 e 104.11: no limite de voltas o modelo ainda escreve o que achou, e um pedido de
//! pesquisa não é respondido de memória sem o modelo ter tentado buscar.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use zylos_ferramentas::web::{resultados_da_busca, texto_dos_resultados, SearchResult};
use zylos_ferramentas::Saida;
use zylos_pensar::bots::SecaoPesquisa;
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::Execucao;

pub const BUSCAR: &str = "web.buscar";

/// Semelhança (termos em comum sobre o total) para dois resultados dizerem o mesmo.
const IGUAL: f64 = 0.8;
/// Com menos termos que isto, só é repetido o resultado do mesmo endereço.
const MIN_TERMOS: usize = 6;
/// Parte dos resultados já vista numa busca anterior para as duas serem a mesma.
const MESMA_BUSCA: f64 = 0.8;
/// Quantos endereços a busca barrada lembra.
const MAX_LISTA: usize = 20;
/// Com menos resultados que isto, a coincidência não prova nada.
const MIN_RESULTADOS: usize = 3;

/// Buscas que são a mesma com outras palavras.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Grupo {
    consultas: Vec<BTreeSet<String>>,
    /// Título e endereço do que a busca trouxe.
    achados: Vec<(String, String)>,
    avisou: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Mostrado {
    url: String,
    termos: BTreeSet<String>,
}

/// O que esta execução já buscou e já mostrou ao modelo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buscas {
    #[serde(default)]
    grupos: Vec<Grupo>,
    #[serde(default)]
    mostrados: Vec<Mostrado>,
}

impl Buscas {
    pub fn vazia(&self) -> bool {
        self.grupos.is_empty() && self.mostrados.is_empty()
    }

    /// A resposta pronta para uma busca já feita e já avisada; ela não roda.
    pub(crate) fn barrar(&self, p: Option<&SecaoPesquisa>, consulta: &str) -> Option<String> {
        if !p.is_some_and(|p| p.buscas_parecidas) {
            return None;
        }
        let termos = termos(consulta);
        let g = self
            .grupos
            .iter()
            .find(|g| g.avisou && g.consultas.contains(&termos))?;
        let achados: Vec<String> = g
            .achados
            .iter()
            .take(MAX_LISTA)
            .map(|(titulo, url)| format!("- {titulo}: {url}"))
            .collect();
        Some(format!(
            "Não executada: esta busca já foi feita, com as mesmas palavras ou outras, e trouxe:\n\
             {}\nLeia uma destas páginas, busque outro aspecto do assunto ou responda com o que já tem.",
            achados.join("\n")
        ))
    }

    /// Anota a busca. Devolve a saída que o modelo vai ler e, se ela repete outra, o aviso, que
    /// é do zylos e fica fora da cerca do conteúdo da web.
    pub(crate) fn depois(
        &mut self,
        p: Option<&SecaoPesquisa>,
        consulta: &str,
        mut s: Saida,
    ) -> (Saida, Option<&'static str>) {
        let itens = resultados_da_busca(&s);
        let Some(p) = p.filter(|_| !itens.is_empty()) else {
            return (s, None);
        };
        let repete = p.buscas_parecidas && {
            let achados = itens.iter().map(|x| (x.title.clone(), x.url.clone()));
            self.anotar(termos(consulta), achados.collect())
        };
        if p.sem_repetidos {
            self.tirar_repetidos(itens, &mut s);
        }
        (s, repete.then_some(REPETE))
    }

    fn tirar_repetidos(&mut self, itens: Vec<SearchResult>, s: &mut Saida) {
        let mut novos = Vec::new();
        let mut repetidos = Vec::new();
        for x in itens {
            let este = Mostrado {
                url: x.url.clone(),
                termos: termos(&format!("{} {}", x.title, x.snippet)),
            };
            if self.mostrados.iter().any(|m| diz_o_mesmo(m, &este)) {
                repetidos.push(x.url);
            } else {
                self.mostrados.push(este);
                novos.push(x);
            }
        }
        if repetidos.is_empty() {
            return;
        }
        let lista = if novos.is_empty() {
            "nenhum resultado novo".to_string()
        } else {
            texto_dos_resultados(&novos)
        };
        s.partes = vec![Parte::texto(format!(
            "{lista}\n\nFora da lista, porque dizem o mesmo que um resultado já mostrado: {}",
            repetidos.join(", ")
        ))];
    }

    /// Junta a busca ao grupo dela. `true` quando ela repete uma anterior.
    fn anotar(&mut self, consulta: BTreeSet<String>, achados: Vec<(String, String)>) -> bool {
        let mesma = |g: &Grupo| {
            let vistos = achados
                .iter()
                .filter(|(_, url)| g.achados.iter().any(|(_, u)| u == url))
                .count();
            g.consultas.contains(&consulta)
                || (achados.len() >= MIN_RESULTADOS
                    && vistos as f64 >= MESMA_BUSCA * achados.len() as f64)
        };
        let Some(i) = self.grupos.iter().position(mesma) else {
            self.grupos.push(Grupo {
                consultas: vec![consulta],
                achados,
                avisou: false,
            });
            return false;
        };
        let g = &mut self.grupos[i];
        g.avisou = true;
        if !g.consultas.contains(&consulta) {
            g.consultas.push(consulta);
        }
        for a in achados {
            if !g.achados.iter().any(|(_, url)| *url == a.1) {
                g.achados.push(a);
            }
        }
        true
    }
}

/// O aviso da busca repetida, antes de ela deixar de rodar.
const REPETE: &str =
    "Aviso: esta busca repete uma anterior e trouxe quase os mesmos endereços. Da \
    próxima vez ela não roda: busque outro aspecto ou leia uma das páginas.";

/// O pedido da última volta, sem ferramentas.
pub(crate) const SO_RESPONDER: &str = "[aviso do zylos] Acabaram as voltas: esta é a última, e \
    nela você não chama ferramenta. Responda ao pedido com o que já foi comprovado, com as fontes, \
    e diga com clareza o que faltou descobrir. Não complete de memória.";

/// O que o modelo lê quando responde a uma pesquisa sem ter buscado.
pub(crate) const PESQUISE_ANTES: &str = "[aviso do zylos] Este pedido é de pesquisa e você \
    respondeu sem buscar. Busque na web, pense se o que leu responde mesmo ao pedido e só então \
    escreva a resposta, com as fontes.";

/// Chegou agora ao limite de passos, com algo feito para contar?
pub(crate) fn responde_no_limite(e: &Execucao) -> bool {
    e.pesquisa.as_ref().is_some_and(|p| p.responder_no_limite)
        && e.gasto.chamadas_modelo == e.limites.max_passos
        && e.gasto.chamadas_ferramenta > 0
}

/// A pessoa pediu pesquisa, e nesta tarefa o modelo ainda não tentou ferramenta nem foi lembrado?
pub(crate) fn falta_pesquisar(e: &Execucao) -> bool {
    if !e.pesquisa.as_ref().is_some_and(|p| p.buscar_antes) || e.gasto.chamadas_ferramenta > 0 {
        return false;
    }
    let pedidos: Vec<String> = e
        .mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::Usuario { partes } => Some(crate::resumo::texto_de(partes)),
            _ => None,
        })
        .collect();
    !pedidos.iter().any(|t| t == PESQUISE_ANTES) && pedidos.last().is_some_and(|t| pede_pesquisa(t))
}

/// Palavras de quem quer um fato que está fora da conversa.
const DE_PESQUISA: &[&str] = &[
    "pesquise",
    "pesquisar",
    "pesquisa",
    "busque",
    "buscar",
    "procure",
    "procurar",
    "descubra",
    "ache",
    "encontre",
    "investigue",
    "compare",
    "levante",
    "qual",
    "quais",
    "quem",
    "quando",
    "quanto",
    "quantos",
    "quanta",
    "quantas",
    "onde",
    "noticia",
    "noticias",
];

/// Pedido de pesquisa: pergunta por um fato ou manda procurar, e não dispensa a busca.
fn pede_pesquisa(texto: &str) -> bool {
    let limpo = sem_sinais(texto);
    let palavras: Vec<&str> = limpo.split_whitespace().collect();
    let dispensa = palavras.iter().zip(palavras.iter().skip(1)).any(|(a, b)| {
        ["nao", "sem"].contains(a) && (b.starts_with("pesquis") || b.starts_with("busc"))
    });
    palavras.len() >= 3 && !dispensa && palavras.iter().any(|p| DE_PESQUISA.contains(p))
}

/// Número ou negação diferente muda o que o texto diz, por mais parecido que seja o resto.
fn diz_o_mesmo(a: &Mostrado, b: &Mostrado) -> bool {
    let exatos = |m: &Mostrado| -> BTreeSet<String> {
        m.termos
            .iter()
            .filter(|t| {
                t.contains(|c: char| c.is_ascii_digit())
                    || ["nao", "sem", "nem", "nunca", "not", "no"].contains(&t.as_str())
            })
            .cloned()
            .collect()
    };
    let comuns = a.termos.intersection(&b.termos).count();
    let total = a.termos.len() + b.termos.len() - comuns;
    (comuns >= MIN_TERMOS || a.url == b.url)
        && comuns as f64 >= IGUAL * total as f64
        && exatos(a) == exatos(b)
}

/// Palavras de ligação: não mudam o que se procura.
const LIGACAO: &[&str] = &[
    "a", "o", "as", "os", "um", "uma", "de", "da", "do", "das", "dos", "e", "em", "na", "nos",
    "nas", "por", "para", "pelo", "pela", "com", "que", "se", "ao", "aos", "qual", "quai", "the",
    "and", "for", "of", "to", "in", "on", "is", "what",
];

/// Termos sem acento, sem plural simples e sem palavra de ligação.
pub(crate) fn termos(texto: &str) -> BTreeSet<String> {
    sem_sinais(texto)
        .split_whitespace()
        .map(|t| match t.strip_suffix('s') {
            Some(r) if t.len() > 4 => r,
            _ => t,
        })
        .filter(|t| !LIGACAO.contains(t))
        .map(str::to_string)
        .collect()
}

/// Minúsculas, sem acento e com espaço no lugar de pontuação.
fn sem_sinais(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(sem_acento)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect()
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c => c,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    const LIGADA: Option<&SecaoPesquisa> = Some(&SecaoPesquisa {
        min_fontes: None,
        responder_no_limite: false,
        buscar_antes: false,
        trechos: false,
        conferir_a_parte: false,
        max_rodadas: None,
        sem_repetidos: true,
        buscas_parecidas: true,
    });

    fn saida(itens: &[(&str, &str)]) -> Saida {
        let r: Vec<_> = itens
            .iter()
            .map(|(url, texto)| {
                json!({"title": "T", "url": url, "snippet": texto, "provider": "p", "score": 1.0})
            })
            .collect();
        Saida::texto("original").com_dados(json!({ "resultados": r }))
    }

    fn lido(s: &Saida) -> String {
        s.partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn repetido_sai_e_numero_ou_negacao_diferente_fica() {
        let base = "O prazo para contestar a ação de cobrança é de 15 dias úteis na vara cível";
        let mut b = Buscas::default();
        let (s, _) = b.depois(
            LIGADA,
            "prazo contestar",
            saida(&[
                ("https://a/1", base),
                ("https://b/2", &base.to_uppercase()),
                ("https://c/3", &base.replace("15", "30")),
                ("https://d/4", &base.replace("é de", "não é de")),
            ]),
        );
        let t = lido(&s);
        assert!(t.contains("1. T\n   https://a/1"), "{t}");
        assert!(t.contains("2. T\n   https://c/3"), "{t}");
        assert!(t.contains("3. T\n   https://d/4"), "{t}");
        assert!(t.contains("já mostrado: https://b/2"), "{t}");
        // O mesmo resultado, numa busca seguinte, também sai.
        let t = lido(
            &b.depois(LIGADA, "outra coisa", saida(&[("https://a/1", base)]))
                .0,
        );
        assert!(
            t.contains("já mostrado: https://a/1") && t.starts_with("nenhum resultado novo"),
            "{t}"
        );
    }

    #[test]
    fn texto_curto_so_repete_no_mesmo_endereco() {
        let mut b = Buscas::default();
        let s = saida(&[("https://a/1", "capa"), ("https://b/2", "capa")]);
        assert_eq!(lido(&b.depois(LIGADA, "x", s).0), "original");
    }

    #[test]
    fn mesma_busca_avisa_uma_vez_e_depois_nao_roda() {
        let achou = || {
            saida(&[
                ("https://a/1", "u"),
                ("https://b/2", "v"),
                ("https://c/3", "x"),
            ])
        };
        let so_buscas = SecaoPesquisa {
            buscas_parecidas: true,
            ..Default::default()
        };
        let p = Some(&so_buscas);
        let mut b = Buscas::default();
        assert_eq!(b.depois(p, "prazos da contestação", achou()).1, None);
        assert!(
            b.barrar(p, "prazos da contestação").is_none(),
            "ainda não avisou"
        );
        // Sinônimo: as palavras mudam, os endereços não.
        let (s, aviso) = b.depois(p, "tempo de defesa do réu", achou());
        assert_eq!((lido(&s).as_str(), aviso), ("original", Some(REPETE)));
        for q in ["Contestação: prazo", "defesa do réu, tempo"] {
            let t = b.barrar(p, q).expect(q);
            assert!(t.contains("- T: https://b/2"), "{t}");
        }
        assert!(b
            .barrar(Some(&SecaoPesquisa::default()), "contestação prazo")
            .is_none());
    }

    #[test]
    fn reconhece_pedido_de_pesquisa() {
        for (t, sim) in [
            ("Qual é a população de Vitória?", true),
            ("pesquise o preço do cobre hoje", true),
            ("Obrigado, ficou ótimo!", false),
            ("Quem é?", false),
            ("traduza este parágrafo para o inglês", false),
            ("Sem pesquisar: qual sua opinião?", false),
        ] {
            assert_eq!(pede_pesquisa(t), sim, "{t}");
        }
    }

    #[test]
    fn so_cobra_a_busca_uma_vez_por_execucao() {
        let pedido = json!({"bot": "b", "sistema": "", "tarefa": "qual a população de Vitória?"});
        let mut e = Execucao::nova(serde_json::from_value(pedido).unwrap());
        assert!(!falta_pesquisar(&e), "sem a opção");
        e.pesquisa = Some(SecaoPesquisa {
            buscar_antes: true,
            ..Default::default()
        });
        assert!(falta_pesquisar(&e));
        e.mensagens.push(Mensagem::usuario(PESQUISE_ANTES));
        e.mensagens
            .push(Mensagem::usuario("e qual a área da cidade?"));
        assert!(!falta_pesquisar(&e));
    }

    #[test]
    fn busca_vizinha_nao_e_a_mesma() {
        let p = LIGADA;
        let mut b = Buscas::default();
        for (q, u) in [
            ("preço iphone 15", "https://a/1"),
            ("preço iphone 16", "https://a/2"),
            ("preço iphone 15 pro", "https://a/3"),
        ] {
            b.depois(p, q, saida(&[(u, q)]));
        }
        assert!(b.grupos.len() == 3 && b.grupos.iter().all(|g| !g.avisou));
        // Dois resultados iguais em dois não provam a mesma busca.
        b.depois(
            p,
            "capa",
            saida(&[("https://a/1", "k"), ("https://a/1", "k")]),
        );
        assert_eq!(b.grupos.len(), 4);
    }
}
