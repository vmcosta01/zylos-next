//! Refletor de adoção: transforma diferenças entre placares (base × novo)
//! em lições sobre edições, com evidência e confiança.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::portao::{Candidato, Placar};

/// Efeito de uma edição sobre o desempenho observado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Efeito {
    /// A edição resolveu casos que a base errava.
    Ajudou,
    /// A edição quebrou casos que a base acertava.
    Atrapalhou,
    /// Sem mudança observável (ambos passaram).
    SemEfeito,
    /// Ambos erram os mesmos casos: sem sinal útil.
    Confundido,
}

/// Evidência agregada de um efeito, em número de casos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contagem {
    pub ajudou: u32,
    pub atrapalhou: u32,
    pub sem_efeito: u32,
    pub confundido: u32,
}

impl Contagem {
    /// Total de casos presentes nos dois placares.
    pub fn total(&self) -> u32 {
        self.ajudou + self.atrapalhou + self.sem_efeito + self.confundido
    }
}

/// Uma lição extraída da comparação entre base e candidato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Licao {
    pub dominio: String,
    /// Identidade da edição (portao::chave).
    pub chave: String,
    pub componente: String,
    pub gatilho: String,
    pub licao: String,
    pub evidencia: Contagem,
    pub confianca: f64,
    pub veredito: Efeito,
}

/// Confiança mínima para uma lição ser mantida.
pub const CONFIANCA_MINIMA: f64 = 0.3;

/// Conta o efeito caso a caso (só casos presentes nos dois placares) e dá o veredito.
pub fn classificar(base: &Placar, novo: &Placar) -> (Contagem, Efeito) {
    let mut ev = Contagem::default();
    // Conta apenas casos presentes nos dois placares.
    for (caso, passou_base) in &base.passou {
        if let Some(&passou_novo) = novo.passou.get(caso) {
            match (passou_base, passou_novo) {
                (false, true) => ev.ajudou += 1,
                (true, false) => ev.atrapalhou += 1,
                (true, true) => ev.sem_efeito += 1,
                (false, false) => ev.confundido += 1,
            }
        }
    }

    // Sinal líquido: só é dano se quebrou pelo menos tanto quanto consertou.
    let veredito = if ev.atrapalhou > 0 && ev.atrapalhou >= ev.ajudou {
        Efeito::Atrapalhou
    } else if ev.ajudou > 0 {
        Efeito::Ajudou
    } else if ev.confundido > 0 && ev.sem_efeito == 0 {
        Efeito::Confundido
    } else {
        Efeito::SemEfeito
    };
    (ev, veredito)
}

/// Compara os placares e produz a lição correspondente, se houver.
pub fn refletir(dominio: &str, c: &Candidato, base: &Placar, novo: &Placar) -> Option<Licao> {
    let (ev, veredito) = classificar(base, novo);
    let total = ev.total();
    let confianca = if veredito == Efeito::Confundido || total == 0 {
        0.0
    } else {
        (ev.ajudou as f64 - ev.atrapalhou as f64).abs() / total as f64
    };

    // Lições fracas são descartadas; dano (Atrapalhou) sempre fica.
    if confianca < CONFIANCA_MINIMA && veredito != Efeito::Atrapalhou {
        return None;
    }

    let chave = crate::portao::chave(c);
    let componente = c
        .componente
        .clone()
        .unwrap_or_else(|| nome_componente(&c.superficie));
    let gatilho = format!("falha alvo {} em {}", c.falha_alvo, componente);
    let licao = frase_licao(veredito, &componente);

    Some(Licao {
        dominio: dominio.to_string(),
        chave,
        componente,
        gatilho,
        licao,
        evidencia: ev,
        confianca,
        veredito,
    })
}

/// Nome snake_case da superfície, usado quando o candidato não declara componente.
fn nome_componente(s: &crate::portao::Superficie) -> String {
    match s {
        crate::portao::Superficie::Skill => "skill".to_string(),
        crate::portao::Superficie::Contexto => "contexto".to_string(),
        crate::portao::Superficie::Instrucao => "instrucao".to_string(),
        crate::portao::Superficie::Ferramentas => "ferramentas".to_string(),
        crate::portao::Superficie::Verificacao => "verificacao".to_string(),
    }
}

/// Frase curta em português descrevendo a lição.
fn frase_licao(v: Efeito, componente: &str) -> String {
    match v {
        Efeito::Ajudou => format!("a edição em {} resolve casos que a base errava", componente),
        Efeito::Atrapalhou => format!(
            "a edição em {} quebrou casos que a base acertava; não repetir",
            componente
        ),
        Efeito::SemEfeito => format!("a edição em {} não mudou nada observável", componente),
        Efeito::Confundido => format!(
            "base e edição erram juntos em {}; sem sinal útil",
            componente
        ),
    }
}

/// Saneia o domínio para uso em caminho de arquivo.
fn sanear(dominio: &str) -> String {
    dominio
        .chars()
        .map(|ch| {
            if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
                ch
            } else if ch.is_ascii_uppercase() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .map(|ch| {
            if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

/// Caminho do arquivo de experiência do domínio.
pub fn caminho(dominio: &str) -> String {
    format!("wiki/experiencia/{}.md", sanear(dominio))
}

impl Licao {
    /// Uma linha de markdown com a lição e sua evidência.
    pub fn para_markdown(&self) -> String {
        let veredito = match self.veredito {
            Efeito::Ajudou => "ajudou",
            Efeito::Atrapalhou => "atrapalhou",
            Efeito::SemEfeito => "sem_efeito",
            Efeito::Confundido => "confundido",
        };
        let e = &self.evidencia;
        let mut linha = String::new();
        let _ = write!(
            linha,
            "- [{}] chave=`{}` confiança={:.2} | {} | {} | evidência {}/{}/{}/{}",
            veredito,
            self.chave,
            self.confianca,
            self.gatilho,
            self.licao,
            e.ajudou,
            e.atrapalhou,
            e.sem_efeito,
            e.confundido
        );
        linha
    }
}

/// Extrai as chaves das linhas marcadas como `[atrapalhou]`.
pub fn prejudiciais(md: &str) -> BTreeSet<String> {
    let mut chaves = BTreeSet::new();
    for linha in md.lines() {
        let linha = linha.trim();
        if let Some(resto) = linha.strip_prefix("- [atrapalhou]") {
            if let Some(ini) = resto.find("chave=`") {
                let resto = &resto[ini + "chave=`".len()..];
                if let Some(fim) = resto.find('`') {
                    chaves.insert(resto[..fim].to_string());
                }
            }
        }
    }
    chaves
}

/// Carrega as chaves prejudiciais no laço, para o proponente não repetir o dano.
pub fn carregar_no_laco(laco: &mut crate::portao::Laco, md: &str) {
    for chave in prejudiciais(md) {
        laco.recusados.insert(chave);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::portao::{Laco, Superficie};

    fn candidato() -> Candidato {
        Candidato {
            id: "c1".to_string(),
            superficie: Superficie::Instrucao,
            modulo: "mod".to_string(),
            texto: "novo texto".to_string(),
            falha_alvo: "resumo errado".to_string(),
            proponente: "teste".to_string(),
            tokens: 100,
            rodada: 1,
            linhas_mudadas: 5,
            componente: Some("extracao".to_string()),
        }
    }

    fn placar(passou: &[(&str, bool)]) -> Placar {
        Placar {
            passou: passou
                .iter()
                .map(|(k, v)| (k.to_string(), *v))
                .collect::<std::collections::BTreeMap<_, _>>(),
            tokens: 0,
            prontos_sem_prova: 0,
            indisponiveis: BTreeSet::new(),
        }
    }

    #[test]
    fn contagem_cobre_exatamente_os_casos_comuns() {
        let c = candidato();
        let base = placar(&[("a", false), ("b", true), ("c", true), ("só_base", false)]);
        let novo = placar(&[("a", true), ("b", false), ("c", true), ("só_novo", true)]);
        let l = refletir("dom", &c, &base, &novo).expect("lição");
        // só_base e só_novo não contam.
        assert_eq!(l.evidencia.total(), 3);
        assert_eq!(l.evidencia.ajudou, 1);
        assert_eq!(l.evidencia.atrapalhou, 1);
        assert_eq!(l.evidencia.sem_efeito, 1);
        assert_eq!(l.evidencia.confundido, 0);
        assert_eq!(l.veredito, Efeito::Atrapalhou);
    }

    #[test]
    fn confundido_so_quando_ambos_erram_os_mesmos() {
        let c = candidato();
        let base = placar(&[("a", false), ("b", false)]);
        let novo = placar(&[("a", false), ("b", false)]);
        let (ev, v) = classificar(&base, &novo);
        assert_eq!(v, Efeito::Confundido);
        assert_eq!(ev.confundido, 2);
        // Sem sinal útil: a lição é descartada (confiança 0).
        assert!(refletir("dom", &c, &base, &novo).is_none());
        // Se também há casos sem efeito, o veredito muda para SemEfeito.
        let base2 = placar(&[("a", false), ("c", true)]);
        let novo2 = placar(&[("a", false), ("c", true)]);
        assert_eq!(classificar(&base2, &novo2).1, Efeito::SemEfeito);
    }

    #[test]
    fn licao_fracas_sao_descartadas() {
        let c = candidato();
        // ajudou=1, sem_efeito=3 → confiança = 1/4 = 0,25 < 0,3.
        let base = placar(&[("a", false), ("b", true), ("c", true), ("d", true)]);
        let novo = placar(&[("a", true), ("b", true), ("c", true), ("d", true)]);
        assert!(refletir("dom", &c, &base, &novo).is_none());
        // Mas dano com confiança 0,25 fica mesmo assim.
        let base2 = placar(&[("a", true), ("b", true), ("c", true), ("d", true)]);
        let novo2 = placar(&[("a", false), ("b", true), ("c", true), ("d", true)]);
        let l = refletir("dom", &c, &base2, &novo2).expect("dano sempre fica");
        assert_eq!(l.veredito, Efeito::Atrapalhou);
    }

    #[test]
    fn markdown_devolve_chave_prejudicial() {
        let c = candidato();
        let base = placar(&[("a", true)]);
        let novo = placar(&[("a", false)]);
        let l = refletir("dom", &c, &base, &novo).expect("lição");
        let md = l.para_markdown();
        assert!(md.contains("[atrapalhou]"));
        let chaves = prejudiciais(&md);
        assert_eq!(chaves.len(), 1);
        assert!(chaves.contains(&l.chave));
    }

    #[tokio::test]
    async fn cinco_lacos_sem_reincidencia() {
        let c = candidato();
        let base = placar(&[("a", true)]);
        let novo = placar(&[("a", false)]);
        let licao = refletir("dom", &c, &base, &novo).expect("lição de dano");
        let md = licao.para_markdown();

        let mut laco = Laco::default();
        carregar_no_laco(&mut laco, &md);
        assert!(laco.recusados.contains(&licao.chave));

        let casos = vec![crate::portao::CasoAval {
            id: "a".to_string(),
            grupo: "g".to_string(),
            separado: false,
            marcas: vec![],
        }];
        for _ in 2..=5 {
            let decisao = crate::portao::decidir(
                &c,
                &casos,
                &base,
                &novo,
                "juiz",
                1,
                &laco.recusados,
                &crate::portao::Regras::default(),
            );
            match &decisao {
                crate::portao::Decisao::Recusado { motivo } => {
                    assert!(motivo.contains("já foi recusada"), "motivo: {motivo}");
                }
                outro => panic!("esperava recusa, veio: {outro:?}"),
            }
            laco.registrar(&c, &decisao);
        }
        // A chave só entrou uma vez: nenhuma reincidência.
        assert_eq!(
            laco.recusados.iter().filter(|k| **k == licao.chave).count(),
            1
        );
    }
}
