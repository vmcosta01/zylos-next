//! Fichas por tipo de peça (F82.4): quando usar, o que ter em mãos, os artigos, a estrutura, a
//! conferência e quando parar. Resumidas dos módulos de redação de `sensdiego/codigo-aberto`, de
//! Diego Sens (commit 4d712eb, Apache-2.0).
//! As de contratos e de família por escritura (F83.6) são próprias: `acordo-socios`,
//! `confidencialidade`, `contrato-social`, `divorcio`, `guarda`, `partilha`, `pensao` e
//! `prestacao-servicos`.
//!
//! Item de conferência que começa com `{termo|termo}` é conferido por palavra; os outros só a
//! leitura confere.
//!
//! O texto de cada artigo do CPC é o da própria lei (Planalto, conferido em 2027-01-02), cortado
//! com `[...]` quando é longo. `fichas/cpc.txt` guarda a cópia conferida: artigo novo numa ficha
//! entra também lá, e o teste barra descrição trocada.

use crate::normas::sem_acento;
use serde::Serialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Ficha {
    pub arquivo: String,
    pub titulo: String,
    pub nomes: Vec<String>,
    pub quando_usar: Vec<String>,
    pub ter_em_maos: Vec<String>,
    pub artigos: Vec<String>,
    pub estrutura: Vec<String>,
    pub conferencia: Vec<Item>,
    pub quando_parar: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Item {
    pub termos: Vec<String>,
    pub texto: String,
}

const ARQUIVOS: &[(&str, &str)] = &[
    ("acao-monitoria", include_str!("fichas/acao-monitoria.md")),
    ("acao-rescisoria", include_str!("fichas/acao-rescisoria.md")),
    ("acoes-familia", include_str!("fichas/acoes-familia.md")),
    (
        "acoes-possessorias",
        include_str!("fichas/acoes-possessorias.md"),
    ),
    (
        "acordo-homologacao",
        include_str!("fichas/acordo-homologacao.md"),
    ),
    ("acordo-socios", include_str!("fichas/acordo-socios.md")),
    (
        "agravo-instrumento",
        include_str!("fichas/agravo-instrumento.md"),
    ),
    ("agravo-interno", include_str!("fichas/agravo-interno.md")),
    (
        "alegacoes-finais",
        include_str!("fichas/alegacoes-finais.md"),
    ),
    ("apelacao", include_str!("fichas/apelacao.md")),
    (
        "confidencialidade",
        include_str!("fichas/confidencialidade.md"),
    ),
    (
        "consignacao-pagamento",
        include_str!("fichas/consignacao-pagamento.md"),
    ),
    ("contestacao", include_str!("fichas/contestacao.md")),
    ("contrato-social", include_str!("fichas/contrato-social.md")),
    (
        "cumprimento-sentenca",
        include_str!("fichas/cumprimento-sentenca.md"),
    ),
    (
        "demarcacao-divisao",
        include_str!("fichas/demarcacao-divisao.md"),
    ),
    (
        "dissolucao-parcial-sociedade",
        include_str!("fichas/dissolucao-parcial-sociedade.md"),
    ),
    ("divorcio", include_str!("fichas/divorcio.md")),
    (
        "embargos-declaracao",
        include_str!("fichas/embargos-declaracao.md"),
    ),
    (
        "embargos-terceiro",
        include_str!("fichas/embargos-terceiro.md"),
    ),
    (
        "especificacao-provas",
        include_str!("fichas/especificacao-provas.md"),
    ),
    (
        "excecao-pre-executividade",
        include_str!("fichas/excecao-pre-executividade.md"),
    ),
    (
        "execucao-titulo-extrajudicial",
        include_str!("fichas/execucao-titulo-extrajudicial.md"),
    ),
    (
        "exibicao-documento-coisa",
        include_str!("fichas/exibicao-documento-coisa.md"),
    ),
    ("exigir-contas", include_str!("fichas/exigir-contas.md")),
    ("guarda", include_str!("fichas/guarda.md")),
    (
        "habilitacao-impugnacao-credito",
        include_str!("fichas/habilitacao-impugnacao-credito.md"),
    ),
    (
        "homologacao-penhor-legal",
        include_str!("fichas/homologacao-penhor-legal.md"),
    ),
    (
        "incidente-desconsideracao-personalidade-juridica",
        include_str!("fichas/incidente-desconsideracao-personalidade-juridica.md"),
    ),
    (
        "inventario-partilha",
        include_str!("fichas/inventario-partilha.md"),
    ),
    (
        "jurisdicao-voluntaria",
        include_str!("fichas/jurisdicao-voluntaria.md"),
    ),
    (
        "liquidacao-sentenca",
        include_str!("fichas/liquidacao-sentenca.md"),
    ),
    (
        "manifestacao-generica",
        include_str!("fichas/manifestacao-generica.md"),
    ),
    ("oposicao", include_str!("fichas/oposicao.md")),
    ("partilha", include_str!("fichas/partilha.md")),
    ("pensao", include_str!("fichas/pensao.md")),
    ("peticao-inicial", include_str!("fichas/peticao-inicial.md")),
    (
        "prestacao-servicos",
        include_str!("fichas/prestacao-servicos.md"),
    ),
    (
        "producao-antecipada-prova",
        include_str!("fichas/producao-antecipada-prova.md"),
    ),
    ("prova-pericial", include_str!("fichas/prova-pericial.md")),
    (
        "recurso-especial-extraordinario",
        include_str!("fichas/recurso-especial-extraordinario.md"),
    ),
    (
        "regulacao-avaria-grossa",
        include_str!("fichas/regulacao-avaria-grossa.md"),
    ),
    ("replica", include_str!("fichas/replica.md")),
    (
        "restauracao-autos",
        include_str!("fichas/restauracao-autos.md"),
    ),
    (
        "tutela-urgencia-evidencia",
        include_str!("fichas/tutela-urgencia-evidencia.md"),
    ),
];

fn secao<'a>(linhas: &[&'a str], cabecalho: &str) -> Vec<&'a str> {
    let mut dentro = false;
    let mut saida = Vec::new();
    for linha in linhas {
        let t = linha.trim();
        if t.starts_with("## ") {
            dentro = t.get(3..).is_some_and(|c| c.trim() == cabecalho);
            continue;
        }
        if let (true, Some(item)) = (dentro, t.strip_prefix("- ")) {
            saida.push(item.trim());
        }
    }
    saida
}

/// "a | b" vira a lista, sem vazios.
fn separar(s: &str) -> Vec<String> {
    s.split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn ler_item(linha: &str) -> Item {
    match linha.strip_prefix('{').and_then(|r| r.split_once('}')) {
        Some((termos, texto)) => Item {
            termos: separar(termos),
            texto: texto.trim().to_string(),
        },
        None => Item {
            termos: Vec::new(),
            texto: linha.to_string(),
        },
    }
}

/// Lê uma ficha; `None` se faltar o título, os nomes ou alguma seção.
fn ler(arquivo: &str, texto: &str) -> Option<Ficha> {
    let linhas: Vec<&str> = texto.lines().collect();
    let titulo = linhas
        .iter()
        .find_map(|l| l.strip_prefix("# "))?
        .trim()
        .to_string();
    let nomes = separar(linhas.iter().find_map(|l| l.strip_prefix("nomes:"))?);
    let itens = |nome: &str| {
        secao(&linhas, nome)
            .into_iter()
            .map(str::to_string)
            .collect()
    };
    let f = Ficha {
        arquivo: arquivo.to_string(),
        titulo,
        nomes,
        quando_usar: itens("Quando usar"),
        ter_em_maos: itens("Ter em mãos"),
        artigos: itens("Artigos"),
        estrutura: itens("Estrutura"),
        conferencia: secao(&linhas, "Conferência")
            .into_iter()
            .map(ler_item)
            .collect(),
        quando_parar: itens("Quando parar"),
    };
    let vazia = [
        &f.nomes,
        &f.quando_usar,
        &f.ter_em_maos,
        &f.artigos,
        &f.estrutura,
        &f.quando_parar,
    ]
    .iter()
    .any(|s| s.is_empty());
    if f.titulo.is_empty() || vazia || f.conferencia.is_empty() {
        return None;
    }
    Some(f)
}

/// Todas as fichas.
pub fn todas() -> &'static [Ficha] {
    static TODAS: OnceLock<Vec<Ficha>> = OnceLock::new();
    TODAS.get_or_init(|| ARQUIVOS.iter().filter_map(|(a, t)| ler(a, t)).collect())
}

/// Sem acento, com os espaços e as quebras de linha virando um espaço só.
fn corrido(s: &str) -> String {
    sem_acento(s)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// O termo no começo de uma palavra: "valor" acha "valores", e não "desvalorizar".
fn comeca_palavra(texto: &str, termo: &str) -> bool {
    texto.match_indices(termo).any(|(i, _)| {
        !texto[..i].ends_with(char::is_alphanumeric) || !termo.starts_with(char::is_alphanumeric)
    })
}

fn normalizar(s: &str) -> String {
    corrido(&s.replace(['-', '_'], " "))
}

/// A ficha pelo nome do arquivo, pelo título ou por um dos nomes da peça.
pub fn achar(nome: &str) -> Option<&'static Ficha> {
    let alvo = normalizar(nome);
    todas().iter().find(|f| {
        [&f.arquivo, &f.titulo]
            .into_iter()
            .chain(&f.nomes)
            .any(|n| normalizar(n) == alvo)
    })
}

/// A ficha da peça, pelo nome dela no começo do texto. Vence o nome mais longo da primeira linha
/// que começa com algum.
pub fn da_peca(peca: &str) -> Option<&'static Ficha> {
    let linhas = peca
        .lines()
        .map(normalizar)
        .filter(|l| !l.is_empty())
        .take(40);
    linhas.filter(|l| l.chars().count() <= 120).find_map(|l| {
        let l = l.trim_start_matches(['#', '*', ' ']);
        let casa = |n: &str| {
            l.strip_prefix(n)
                .is_some_and(|r| !r.starts_with(char::is_alphanumeric))
        };
        todas()
            .iter()
            .flat_map(|f| f.nomes.iter().map(move |n| (f, normalizar(n))))
            .filter(|(_, n)| casa(n))
            .max_by_key(|(_, n)| n.len())
            .map(|(f, _)| f)
    })
}

impl Ficha {
    /// O que a peça não traz, entre os itens que dá para conferir por palavra.
    pub fn faltam(&self, peca: &str) -> Vec<&str> {
        let peca = corrido(peca);
        let mecanicos = self.conferencia.iter().filter(|i| !i.termos.is_empty());
        mecanicos
            .filter(|i| !i.termos.iter().any(|t| comeca_palavra(&peca, &corrido(t))))
            .map(|i| i.texto.as_str())
            .collect()
    }

    /// A ficha em Markdown, para quem redige ler.
    pub fn texto(&self) -> String {
        let conferencia: Vec<String> = self.conferencia.iter().map(|i| i.texto.clone()).collect();
        let mut saida = format!("# {}\n", self.titulo);
        for (nome, itens) in [
            ("Quando usar", &self.quando_usar),
            ("Ter em mãos", &self.ter_em_maos),
            ("Artigos", &self.artigos),
            ("Estrutura", &self.estrutura),
            ("Conferência", &conferencia),
            ("Quando parar", &self.quando_parar),
        ] {
            saida.push_str(&format!("\n## {nome}\n"));
            for i in itens {
                saida.push_str(&format!("- {i}\n"));
            }
        }
        saida
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const EX: &str = r#"# Contestação
nomes: contestacao | defesa do reu
## Quando usar
- quando o réu responde à inicial
## Ter em mãos
- petição inicial
## Artigos
- art. 335 do CPC: prazo
## Estrutura
- qualificação das partes
## Conferência
- {tempestiv|no prazo de} a peça diz que está no prazo
- item que só a leitura confere
## Quando parar
- se faltar a inicial
"#;

    #[test]
    fn le_todas_as_secoes() {
        let Some(f) = ler("x", EX) else {
            panic!("ficha de exemplo")
        };
        assert_eq!(f.titulo, "Contestação");
        assert_eq!(f.nomes, vec!["contestacao", "defesa do reu"]);
        assert_eq!(f.quando_usar.len(), 1);
        assert_eq!(f.ter_em_maos.len(), 1);
        assert_eq!(f.artigos.len(), 1);
        assert_eq!(f.estrutura.len(), 1);
        assert_eq!(f.conferencia.len(), 2);
        assert_eq!(f.quando_parar.len(), 1);
        assert_eq!(f.conferencia[0].termos, vec!["tempestiv", "no prazo de"]);
        assert_eq!(f.conferencia[0].texto, "a peça diz que está no prazo");
    }

    /// As fichas já vieram com a descrição de um artigo no número de outro (a decadência da
    /// rescisória no 967). Cada citação do CPC tem de ser igual à cópia conferida da lei.
    #[test]
    fn artigo_do_cpc_traz_o_texto_da_lei() {
        let lei: std::collections::HashSet<&str> = include_str!("fichas/cpc.txt").lines().collect();
        let artigos = todas().iter().flat_map(|f| {
            let nome = f.arquivo.as_str();
            f.artigos.iter().map(move |a| (nome, a.as_str()))
        });
        let do_cpc: Vec<_> = artigos.filter(|(_, a)| a.contains(" do CPC")).collect();
        assert!(do_cpc.len() > 300, "só {} artigos lidos", do_cpc.len());
        let trocados: Vec<_> = do_cpc.iter().filter(|(_, a)| !lei.contains(a)).collect();
        assert!(trocados.is_empty(), "fora do texto da lei: {trocados:#?}");
    }

    #[test]
    fn recurso_especial_cobra_a_relevancia() {
        let Some(f) = achar("recurso especial") else {
            panic!("ficha do recurso especial")
        };
        let cobra = |peca: &str| f.faltam(peca).iter().any(|i| i.contains("relevância"));
        assert!(cobra(
            "recurso no prazo, com prequestionamento, art. 105, pede provimento"
        ));
        assert!(!cobra(
            "DA RELEVÂNCIA DA QUESTÃO FEDERAL: a causa passa de 500 salários"
        ));
        assert!(!cobra("a repercussão geral está demonstrada"));
    }

    #[test]
    fn secao_vazia_da_none() {
        let vazio = EX.replace("- quando o réu responde à inicial\n", "");
        assert!(ler("x", &vazio).is_none());
    }

    #[test]
    fn faltam_aponta_item_ausente() {
        let Some(f) = ler("x", EX) else {
            panic!("ficha de exemplo")
        };
        let ausentes = f.faltam("peça sem nenhum termo de prazo");
        assert_eq!(ausentes, vec!["a peça diz que está no prazo"]);
    }

    #[test]
    fn faltam_aceita_acento_e_quebra() {
        let Some(f) = ler("x", EX) else {
            panic!("ficha de exemplo")
        };
        let peca = "a peça está no\nprazo de quinze dias";
        let ausentes = f.faltam(peca);
        assert!(ausentes.is_empty());
    }

    #[test]
    fn texto_sem_chaves() {
        let Some(f) = ler("x", EX) else {
            panic!("ficha de exemplo")
        };
        let t = f.texto();
        assert!(!t.contains('{'));
        assert!(!t.contains("nomes:"));
        assert!(t.contains("# Contestação"));
    }

    #[test]
    fn as_45_fichas_abrem_e_nenhum_nome_se_repete() {
        assert_eq!(todas().len(), 45);
        let mut vistos = std::collections::HashSet::new();
        for f in todas() {
            for n in &f.nomes {
                assert!(vistos.insert(normalizar(n)), "nome em duas fichas: {n}");
            }
        }
    }

    #[test]
    fn acha_pela_peca_e_pelo_nome() {
        let achada = |p: &str| da_peca(p).map(|f| f.arquivo.as_str());
        assert_eq!(
            achada("Excelentíssimo Senhor Juiz\n\n**IMPUGNAÇÃO À CONTESTAÇÃO**\n"),
            Some("replica")
        );
        assert_eq!(achada("# Agravo interno\n"), Some("agravo-interno"));
        assert_eq!(achada("# Apelação\n"), Some("apelacao"));
        assert_eq!(achada("Bom dia"), None);
        assert!(achar("agravo_de-instrumento").is_some());
    }

    #[test]
    fn ficha_de_contrato_nao_toma_o_lugar_da_acao() {
        for (inicio, arquivo) in [
            ("AÇÃO DE DIVÓRCIO LITIGIOSO", "acoes-familia"),
            ("DIVÓRCIO CONSENSUAL", "acoes-familia"),
            ("ESCRITURA DE DIVÓRCIO", "divorcio"),
            ("CONTRATO DE PRESTAÇÃO DE SERVIÇOS", "prestacao-servicos"),
            ("ALTERAÇÃO DE CONTRATO SOCIAL", "contrato-social"),
        ] {
            let ficha = da_peca(&format!("{inicio}\n\nAs partes...")).unwrap();
            assert_eq!(ficha.arquivo, arquivo, "{inicio}");
        }
    }

    #[test]
    fn contestacao_sem_prazo_diz_o_que_falta() {
        let Some(f) = achar("contestação") else {
            panic!("ficha da contestação")
        };
        let faltam = f.faltam("CONTESTAÇÃO\n\nImpugna os fatos e requer a improcedência.");
        assert_eq!(faltam, vec!["a peça diz por que está no prazo"]);
    }
}
