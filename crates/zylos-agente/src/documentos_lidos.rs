//! 68.15: antes de entregar a resposta, o código confere quais partes de um documento grande
//! ficaram sem leitura, pelo rastro que `documentos.*` deixa em cada passo. O que um programa lê
//! com `arquivos.ler` conta por linhas.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use zylos_ferramentas::recorte_leitura::linhas_mostradas;

/// O que uma chamada de `documentos.*` deixou no passo.
pub struct Leitura<'a> {
    pub rastro: &'a serde_json::Value,
    pub no_programa: bool,
}

/// Resumo do que foi lido de um documento.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Documento {
    pub nome: String,
    /// Zero quando nenhuma `documentos.*` o abriu: aí só há linhas.
    pub partes: u32,
    pub pelo_modelo: BTreeSet<u32>,
    pub pelo_programa: BTreeSet<u32>,
    pub procurou: bool,
    /// O que programas leram com `arquivos.ler`.
    pub linhas: Option<Linhas>,
    /// Código solto abriu o arquivo: não há como saber quanto leu.
    pub por_fora: bool,
}

/// Linhas de um arquivo de texto lidas por programas.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Linhas {
    pub total: u32,
    /// Faixas `(de, até)`, em ordem e sem se encostar.
    pub lidas: Vec<(u32, u32)>,
}

impl Linhas {
    fn somar(&mut self, de: u32, ate: u32) {
        self.lidas.push((de, ate));
        self.lidas.sort_unstable();
        let mut juntas: Vec<(u32, u32)> = Vec::new();
        for &(a, b) in &self.lidas {
            match juntas.last_mut() {
                Some((_, fim)) if a <= *fim + 1 => *fim = b.max(*fim),
                _ => juntas.push((a, b)),
            }
        }
        self.lidas = juntas;
    }

    /// As faixas que nenhum programa leu.
    pub fn faltam(&self) -> Vec<(u32, u32)> {
        let mut faltam = Vec::new();
        let mut proxima = 1;
        for &(a, b) in &self.lidas {
            if a > proxima {
                faltam.push((proxima, a - 1));
            }
            proxima = b + 1;
        }
        if proxima <= self.total {
            faltam.push((proxima, self.total));
        }
        faltam
    }
}

impl Documento {
    /// Só o nome do arquivo, sem as pastas.
    pub fn arquivo(&self) -> &str {
        self.nome.rsplit('/').next().unwrap_or(&self.nome)
    }

    /// Partes que não estão em nenhum dos dois conjuntos.
    pub fn faltam(&self) -> Vec<u32> {
        (1..=self.partes)
            .filter(|n| !self.pelo_modelo.contains(n) && !self.pelo_programa.contains(n))
            .collect()
    }

    /// Lido até o fim por algum caminho, ou por um que não dá para medir.
    fn completo(&self) -> bool {
        self.por_fora
            || (self.partes > 0 && self.faltam().is_empty())
            || self.linhas.as_ref().is_some_and(|l| l.faltam().is_empty())
    }

    /// A conta a mostrar: por linhas, se foi assim que ele foi lido; senão, por partes.
    fn conta(&self) -> Conta {
        let por_partes = !self.pelo_modelo.is_empty() || !self.pelo_programa.is_empty();
        match &self.linhas {
            Some(l) if !por_partes => Conta {
                lidas: l.lidas.iter().map(|(a, b)| b - a + 1).sum(),
                total: l.total,
                faltam: l.faltam(),
                unidade: ["linha", "linhas"],
            },
            _ => {
                let faltam = self.faltam();
                Conta {
                    lidas: self.partes - faltam.len() as u32,
                    total: self.partes,
                    faltam: agrupar(&faltam),
                    unidade: ["parte", "partes"],
                }
            }
        }
    }

    /// O que falta, em faixas para gente ler; vazio se está completo.
    pub fn resumo_do_que_falta(&self) -> String {
        if self.completo() {
            return String::new();
        }
        let c = self.conta();
        format!("{} {}", c.unidade[1], c.texto())
    }
}

struct Conta {
    lidas: u32,
    total: u32,
    faltam: Vec<(u32, u32)>,
    /// Singular e plural.
    unidade: [&'static str; 2],
}

impl Conta {
    fn texto(&self) -> String {
        faixas(&self.faltam, self.unidade)
    }
}

/// Mais que isso não é documento: é rastro estragado.
const MAX_PARTES: u64 = 1_000_000;

/// Arquivo de texto com menos linhas que isto não é documento grande.
const LINHAS_DE_DOCUMENTO: u32 = 1_000;

/// O caminho como o rastro o guarda, para dois jeitos de escrever o mesmo arquivo casarem.
fn normal(caminho: &str) -> String {
    let c = caminho.replace('\\', "/");
    c.strip_prefix("./").unwrap_or(&c).to_string()
}

/// O rastro de um `arquivos.ler` feito por programa: que linhas de quantas. `None` se não veio
/// linha nenhuma, ou se não é texto. Sem faixa, o que passa de 20 KB vem recortado.
pub fn rastro_de_linhas(
    argumentos: &serde_json::Value,
    dados: &serde_json::Value,
    trecho: &str,
) -> Option<serde_json::Value> {
    let total = dados["linhas"].as_u64()?;
    let inicio = argumentos["inicio_linha"].as_u64();
    let max = argumentos["max_linhas"].as_u64();
    let de = inicio.unwrap_or(1).max(1);
    let ate = match max {
        Some(m) => de.saturating_add(m).saturating_sub(1).min(total),
        None if de > 1 => total,
        None => linhas_mostradas(trecho).unwrap_or(total),
    };
    (de <= ate).then(|| {
        serde_json::json!({
            "documento": normal(argumentos["caminho"].as_str().unwrap_or_default()),
            "linhas": total,
            "de": de,
            "ate": ate,
        })
    })
}

/// Põe em `docs` as linhas lidas por programas. Arquivo que nenhuma `documentos.*` abriu só entra
/// se for texto corrido e grande: código e tabela se leem aos pedaços sem que falte nada.
pub fn juntar_linhas(docs: &mut Vec<Documento>, rastros: &[&serde_json::Value]) {
    let mut arquivos: Vec<(String, Linhas)> = Vec::new();
    for r in rastros {
        let n = |campo: &str| r[campo].as_u64().and_then(|n| u32::try_from(n).ok());
        let (Some(nome), Some(total), Some(de), Some(ate)) =
            (r["documento"].as_str(), n("linhas"), n("de"), n("ate"))
        else {
            continue;
        };
        if de == 0 || de > ate || ate > total || total == u32::MAX {
            continue;
        }
        let i = match arquivos.iter().position(|(a, _)| a == nome) {
            Some(i) => i,
            None => {
                let lidas = Vec::new();
                arquivos.push((nome.to_string(), Linhas { total, lidas }));
                arquivos.len() - 1
            }
        };
        let linhas = &mut arquivos[i].1;
        // Outro total: o arquivo mudou, e o que se leu dele não vale mais.
        if linhas.total != total {
            *linhas = Linhas {
                total,
                lidas: Vec::new(),
            };
        }
        linhas.somar(de, ate);
    }
    for (nome, linhas) in arquivos {
        if let Some(d) = docs.iter_mut().find(|d| normal(&d.nome) == nome) {
            d.linhas = Some(linhas);
        } else if linhas.total >= LINHAS_DE_DOCUMENTO && texto_corrido(&nome) {
            docs.push(Documento {
                nome,
                partes: 0,
                pelo_modelo: BTreeSet::new(),
                pelo_programa: BTreeSet::new(),
                procurou: false,
                linhas: Some(linhas),
                por_fora: false,
            });
        }
    }
}

fn texto_corrido(nome: &str) -> bool {
    let extensao = nome.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    matches!(
        extensao.as_deref(),
        Some("txt" | "md" | "markdown" | "html" | "htm")
    )
}

static RE_ABRE_ARQUIVO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(open|read_text|read_bytes|readFile|readFileSync|loadFile)\s*\(").expect("regex")
});

/// O código abre este arquivo sem passar por ferramenta (o `open()` do Python, por exemplo)?
pub fn abre_direto(codigo: &str, arquivo: &str) -> bool {
    codigo.contains(arquivo) && RE_ABRE_ARQUIVO.is_match(codigo)
}

/// Junta as leituras por documento, na ordem em que apareceram.
pub fn juntar(leituras: &[Leitura]) -> Vec<Documento> {
    let mut docs: Vec<(String, Documento)> = Vec::new();
    for l in leituras {
        let r = l.rastro;
        let (Some(nome), Some(impressao), Some(partes)) = (
            r["documento"].as_str(),
            r["impressao"].as_str(),
            r["partes"]
                .as_u64()
                .filter(|n| (1..=MAX_PARTES).contains(n)),
        ) else {
            continue;
        };

        let novo = || {
            let d = Documento {
                nome: nome.to_string(),
                partes: partes as u32,
                pelo_modelo: BTreeSet::new(),
                pelo_programa: BTreeSet::new(),
                procurou: false,
                linhas: None,
                por_fora: false,
            };
            (impressao.to_string(), d)
        };

        let i = match docs.iter().position(|(_, d)| d.nome == nome) {
            Some(i) => {
                // Outra impressão: o arquivo mudou, e o que se leu dele não vale mais.
                if docs[i].0 != impressao {
                    docs[i] = novo();
                }
                i
            }
            None => {
                docs.push(novo());
                docs.len() - 1
            }
        };

        let d = &mut docs[i].1;
        match r["acao"].as_str() {
            Some("procurar") => d.procurou = true,
            Some("ler") => {
                let ate = &r[if l.no_programa { "ate" } else { "mostrou_ate" }];
                let (Some(de), Some(ate)) = (r["de"].as_u64(), ate.as_u64()) else {
                    continue;
                };
                let cortada = !l.no_programa && r["cortada"].as_bool() == Some(true);
                if de == 0 || ate > partes || cortada {
                    continue;
                }
                let lidas = if l.no_programa {
                    &mut d.pelo_programa
                } else {
                    &mut d.pelo_modelo
                };
                lidas.extend(de as u32..=ate as u32);
            }
            _ => {}
        }
    }
    docs.into_iter().map(|(_, d)| d).collect()
}

/// Começo da nota que volta ao modelo.
pub const NOTA: &str = "[documento sem ler]";

/// Decisão do laço: entregar ou voltar para ler o que falta.
pub enum Decisao {
    Entregar(Option<String>),
    Voltar(String),
}

static RE_QUER_TUDO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(resuma|resumo|resumir|todos|todas|tudo|inteiro|inteira|completo|completa|integral|na\s+íntegra|na\s+integra|liste|listar|enumere|analise|analisar|análise|revise|revisar|compare|comparar|quantos|quantas|nenhum|do\s+começo\s+ao\s+fim|do\s+comeco\s+ao\s+fim|sem\s+perder\s+nada|cada)\b",
    )
    .expect("regex")
});

/// O pedido exige o documento inteiro?
pub fn quer_tudo(tarefa: &str) -> bool {
    RE_QUER_TUDO.is_match(tarefa)
}

/// Números seguidos viram faixas `(de, até)`.
fn agrupar(ns: &[u32]) -> Vec<(u32, u32)> {
    let mut grupos: Vec<(u32, u32)> = Vec::new();
    for &n in ns {
        match grupos.last_mut() {
            Some((_, fim)) if *fim + 1 == n => *fim = n,
            _ => grupos.push((n, n)),
        }
    }
    grupos
}

/// Faixas para gente ler: `1 a 3, 7, 9 e 10`.
fn faixas(grupos: &[(u32, u32)], [singular, plural]: [&str; 2]) -> String {
    const MAX: usize = 12;
    let mut pedacos: Vec<(String, u32)> = Vec::new();
    for &(a, b) in grupos {
        if b - a >= 2 {
            pedacos.push((format!("{a} a {b}"), b - a + 1));
        } else {
            pedacos.extend((a..=b).map(|n| (n.to_string(), 1)));
        }
    }
    let resto: u32 = pedacos.iter().skip(MAX).map(|(_, n)| n).sum();
    let mut textos: Vec<String> = pedacos.into_iter().take(MAX).map(|(t, _)| t).collect();
    if resto > 0 {
        let nome = if resto == 1 { singular } else { plural };
        textos.push(format!("mais {resto} {nome}"));
    }
    match textos.split_last() {
        Some((fim, [])) => fim.clone(),
        Some((fim, comeco)) => format!("{} e {fim}", comeco.join(", ")),
        None => String::new(),
    }
}

/// Decide se entrega a resposta ou volta para ler o que falta.
pub fn decidir(docs: &[Documento], tarefa: &str, ja_voltou: &mut bool) -> Decisao {
    let quer_tudo = quer_tudo(tarefa);
    let pendentes: Vec<&Documento> = docs
        .iter()
        .filter(|d| !d.completo())
        // Quem só abriu (para fazer o PDF dele, por exemplo) não disse nada do conteúdo.
        .filter(|d| quer_tudo || (d.partes > 0 && !d.procurou && d.conta().lidas > 0))
        .collect();
    if pendentes.is_empty() {
        return Decisao::Entregar(None);
    }
    if quer_tudo && !*ja_voltou {
        *ja_voltou = true;
        return Decisao::Voltar(nota(&pendentes));
    }
    Decisao::Entregar(Some(aviso(&pendentes)))
}

/// Quanto foi lido de cada documento, para o resumo de quem parou no meio. Vazio se nada foi
/// lido ou se não dá para medir.
pub fn situacao(docs: &[Documento]) -> Vec<String> {
    docs.iter()
        .filter(|d| !d.por_fora)
        .filter_map(|d| {
            let c = d.conta();
            let nome = nome_limpo(&d.nome);
            let plural = c.unidade[1];
            if c.lidas == 0 {
                None
            } else if d.completo() {
                Some(format!(
                    "\"{nome}\" foi lido inteiro ({} {plural})",
                    c.total
                ))
            } else {
                Some(format!(
                    "de \"{nome}\" foram lidas {} de {} {plural}; faltam {}",
                    c.lidas,
                    c.total,
                    c.texto()
                ))
            }
        })
        .collect()
}

fn nota(docs: &[&Documento]) -> String {
    let mut s = String::from(NOTA);
    s.push_str(" A pessoa pediu o documento inteiro, e sobrou parte sem leitura:\n");
    for d in docs {
        let c = d.conta();
        s.push_str(&format!(
            "- \"{}\": lidas {} de {} {}; faltam {}\n",
            nome_limpo(&d.nome),
            c.lidas,
            c.total,
            c.unidade[1],
            c.texto()
        ));
    }
    s.push_str(
        "Leia o que falta com documentos.ler (de, ate, em partes) ou, se a conta é em linhas, com arquivos.ler (inicio_linha, max_linhas). Num programa, uma chamada só de documentos.ler, sem de nem ate, traz o documento inteiro, e dá para mandar pedaços a modelo.perguntar, se existir. O que não der para ler, diga na resposta. Devolva a resposta inteira de novo, sem comentar esta conferência.",
    );
    s
}

fn aviso(docs: &[&Documento]) -> String {
    let avisos: Vec<String> = docs
        .iter()
        .map(|d| {
            let c = d.conta();
            let nome = nome_limpo(&d.nome);
            let [singular, plural] = c.unidade;
            if c.lidas == 0 && c.total == 1 {
                return format!("⚠️ Aviso: não li \"{nome}\".");
            }
            if c.lidas == 0 {
                return format!(
                    "⚠️ Aviso: não li nenhuma das {} {plural} de \"{nome}\".",
                    c.total
                );
            }
            let falta = if c.lidas + 1 == c.total {
                format!("Ficou sem leitura a {singular} {}", c.texto())
            } else {
                format!("Ficaram sem leitura as {plural} {}", c.texto())
            };
            format!(
                "⚠️ Aviso: li {} das {} {plural} de \"{nome}\". {falta}.",
                c.lidas, c.total
            )
        })
        .collect();
    avisos.join("\n\n")
}

fn nome_limpo(nome: &str) -> String {
    nome.chars()
        .filter(|c| !matches!(c, '"' | '“' | '”'))
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(120)
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn rastro(
        impressao: &str,
        partes: u64,
        acao: &str,
        de: u64,
        ate: u64,
        mostrou_ate: Option<u64>,
        cortada: Option<bool>,
    ) -> serde_json::Value {
        let mut v = serde_json::json!({
            "documento": "autos.pdf",
            "impressao": impressao,
            "partes": partes,
            "acao": acao,
            "de": de,
            "ate": ate,
        });
        if let Some(m) = mostrou_ate {
            v["mostrou_ate"] = serde_json::json!(m);
        }
        if let Some(c) = cortada {
            v["cortada"] = serde_json::json!(c);
        }
        v
    }

    #[test]
    fn leitura_direta_conta_so_o_mostrado_e_cortada_nao_conta() {
        let r1 = rastro("ab12", 40, "ler", 1, 40, Some(2), None);
        let r2 = rastro("ab12", 40, "ler", 3, 40, Some(5), Some(true));
        let docs = juntar(&[
            Leitura {
                rastro: &r1,
                no_programa: false,
            },
            Leitura {
                rastro: &r2,
                no_programa: false,
            },
        ]);
        assert_eq!(docs.len(), 1);
        assert_eq!(
            docs[0].pelo_modelo,
            [1, 2].into_iter().collect::<BTreeSet<_>>()
        );
        assert!(docs[0].pelo_programa.is_empty());
    }

    #[test]
    fn programa_conta_a_faixa_pedida() {
        let r = rastro("ab12", 40, "ler", 5, 9, None, None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: true,
        }]);
        assert_eq!(
            docs[0].pelo_programa,
            [5, 6, 7, 8, 9].into_iter().collect::<BTreeSet<_>>()
        );
        assert!(docs[0].pelo_modelo.is_empty());
    }

    #[test]
    fn documento_que_mudou_zera() {
        let r1 = rastro("ab12", 40, "ler", 1, 40, Some(2), None);
        let r2 = rastro("cd34", 50, "ler", 1, 50, Some(1), None);
        let docs = juntar(&[
            Leitura {
                rastro: &r1,
                no_programa: false,
            },
            Leitura {
                rastro: &r2,
                no_programa: false,
            },
        ]);
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].partes, 50);
        assert_eq!(
            docs[0].pelo_modelo,
            [1].into_iter().collect::<BTreeSet<_>>()
        );
    }

    #[test]
    fn faixas_varios_casos() {
        let faixas = |ns: &[u32]| faixas(&agrupar(ns), ["parte", "partes"]);
        assert_eq!(faixas(&[1, 2, 3, 7, 9, 10]), "1 a 3, 7, 9 e 10");
        assert_eq!(faixas(&[1]), "1");
        assert_eq!(faixas(&[1, 2]), "1 e 2");
        assert_eq!(faixas(&[1, 2, 3]), "1 a 3");
        assert_eq!(faixas(&[1, 3, 5]), "1, 3 e 5");
        assert_eq!(faixas(&[1, 2, 4, 5, 6]), "1, 2 e 4 a 6");
        assert_eq!(faixas(&[]), "");
        let muitos: Vec<u32> = (1..=20).collect();
        assert_eq!(faixas(&muitos), "1 a 20");
        let isolados: Vec<u32> = (1..=20).map(|n| n * 2).collect();
        assert_eq!(
            faixas(&isolados),
            "2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24 e mais 8 partes"
        );
    }

    #[test]
    fn decidir_volta_uma_vez_e_depois_avisa() {
        let r = rastro("ab12", 40, "ler", 1, 40, Some(2), None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: false,
        }]);
        let mut ja_voltou = false;
        match decidir(&docs, "resuma o documento", &mut ja_voltou) {
            Decisao::Voltar(nota) => {
                assert!(nota.starts_with(NOTA));
                assert!(nota.contains("autos.pdf"));
            }
            Decisao::Entregar(_) => panic!("esperava Voltar"),
        }
        assert!(ja_voltou);
        match decidir(&docs, "resuma o documento", &mut ja_voltou) {
            Decisao::Entregar(Some(aviso)) => {
                assert!(aviso.contains("li 2 das 40 partes"));
            }
            _ => panic!("esperava Entregar com aviso"),
        }
    }

    #[test]
    fn busca_sem_quer_tudo_nao_avisa() {
        let r = rastro("ab12", 40, "procurar", 1, 40, None, None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: false,
        }]);
        assert!(docs[0].procurou);
        let mut ja_voltou = false;
        match decidir(&docs, "o que diz o documento?", &mut ja_voltou) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava Entregar(None)"),
        }
    }

    #[test]
    fn documento_so_aberto_nao_avisa_sem_pedido_do_inteiro() {
        for partes in [1, 40] {
            let r = rastro("ab12", partes, "abrir", 1, partes, None, None);
            let docs = juntar(&[Leitura {
                rastro: &r,
                no_programa: false,
            }]);
            let d = decidir(&docs, "Faça o PDF do contrato.", &mut false);
            assert!(matches!(d, Decisao::Entregar(None)));
            let Decisao::Entregar(Some(aviso)) = decidir(&docs, "resuma", &mut true) else {
                panic!("esperava o aviso");
            };
            assert!(!aviso.contains("das 1 partes"), "{aviso}");
            assert!(aviso.contains("não li"), "{aviso}");
        }
    }

    #[test]
    fn situacao_diz_o_que_foi_lido_e_cala_sobre_o_que_so_foi_aberto() {
        let de = |acao: &str, ate: Option<u64>| {
            let r = rastro("ab12", 40, acao, 1, 40, ate, None);
            situacao(&juntar(&[Leitura {
                rastro: &r,
                no_programa: false,
            }]))
        };
        assert!(de("ler", Some(40))[0].contains("foi lido inteiro (40 partes)"));
        assert!(de("ler", Some(2))[0].contains("lidas 2 de 40 partes; faltam 3 a 40"));
        assert!(de("abrir", None).is_empty());
    }

    #[test]
    fn tudo_lido_nao_diz_nada() {
        let r = rastro("ab12", 3, "ler", 1, 3, Some(3), None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: false,
        }]);
        let mut ja_voltou = false;
        match decidir(&docs, "resuma", &mut ja_voltou) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava Entregar(None)"),
        }
    }

    #[test]
    fn rastro_estranho_nao_quebra() {
        let r1 = serde_json::json!({"documento": "x.pdf"});
        let r2 = serde_json::json!({"documento": "x.pdf", "impressao": "a", "partes": 2000000, "acao": "ler", "de": 1, "ate": 10, "mostrou_ate": 2});
        let r3 = serde_json::json!({"documento": "x.pdf", "impressao": "a", "partes": 10, "acao": "ler", "de": 5, "ate": 3, "mostrou_ate": 2});
        let docs = juntar(&[
            Leitura {
                rastro: &r1,
                no_programa: false,
            },
            Leitura {
                rastro: &r2,
                no_programa: false,
            },
            Leitura {
                rastro: &r3,
                no_programa: false,
            },
        ]);
        // A faixa ao contrário não conta como leitura, mas o documento foi aberto.
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].faltam().len(), 10);
    }

    fn linhas(caminho: &str, inicio: u64, max: u64, total: u64) -> serde_json::Value {
        rastro_de_linhas(
            &serde_json::json!({"caminho": caminho, "inicio_linha": inicio, "max_linhas": max}),
            &serde_json::json!({ "linhas": total }),
            "",
        )
        .unwrap()
    }

    #[test]
    fn metade_lida_por_linhas_e_acusada_e_a_leitura_inteira_nao() {
        let (a, b) = (
            linhas("./autos.txt", 1, 2000, 4000),
            linhas("autos.txt", 2001, 5000, 4000),
        );
        let mut docs = Vec::new();
        juntar_linhas(&mut docs, &[&a]);
        let mut ja_voltou = false;
        let Decisao::Voltar(n) = decidir(&docs, "resuma tudo", &mut ja_voltou) else {
            panic!("esperava Voltar");
        };
        assert!(
            n.contains("lidas 2000 de 4000 linhas; faltam 2001 a 4000"),
            "{n}"
        );
        let Decisao::Entregar(Some(aviso)) = decidir(&docs, "resuma tudo", &mut ja_voltou) else {
            panic!("esperava aviso");
        };
        assert!(aviso.contains("li 2000 das 4000 linhas"), "{aviso}");
        // Pergunta pontual não exige o arquivo inteiro.
        assert!(matches!(
            decidir(&docs, "qual é a multa?", &mut false),
            Decisao::Entregar(None)
        ));

        let mut docs = Vec::new();
        juntar_linhas(&mut docs, &[&b, &a]);
        assert!(matches!(
            decidir(&docs, "resuma tudo", &mut false),
            Decisao::Entregar(None)
        ));
    }

    #[test]
    fn codigo_e_arquivo_pequeno_lidos_aos_pedacos_nao_entram() {
        let (a, b) = (
            linhas("src/lib.rs", 1, 50, 9000),
            linhas("leia.md", 1, 50, 300),
        );
        let mut docs = Vec::new();
        juntar_linhas(&mut docs, &[&a, &b]);
        assert!(docs.is_empty());
    }

    #[test]
    fn leitura_sem_faixa_conta_so_o_que_veio_no_recorte() {
        let texto = "uma linha qualquer dos autos\n".repeat(2000);
        let recorte = zylos_ferramentas::recorte_leitura::recortar_sem_faixa(&texto, 20_000);
        let args = serde_json::json!({"caminho": "a.txt"});
        let dados = serde_json::json!({"linhas": 2000});
        let r = rastro_de_linhas(&args, &dados, &recorte.unwrap()).unwrap();
        assert_eq!(r["ate"], 19_800 / 29);
        let r = rastro_de_linhas(&args, &dados, &texto).unwrap();
        assert_eq!(r["ate"], 2000);
        // Depois do fim, ou imagem: nada foi lido.
        let depois = serde_json::json!({"caminho": "a.txt", "inicio_linha": 2001, "max_linhas": 5});
        assert_eq!(rastro_de_linhas(&depois, &dados, ""), None);
        assert_eq!(rastro_de_linhas(&args, &serde_json::json!({}), ""), None);
    }

    #[test]
    fn abre_direto_pede_o_nome_e_a_abertura() {
        assert!(abre_direto(
            "t = open('/work/autos.txt').read()",
            "autos.txt"
        ));
        assert!(!abre_direto(
            "zylos.documentos.abrir({caminho: 'autos.txt'})",
            "autos.txt"
        ));
        assert!(!abre_direto("open('outro.txt')", "autos.txt"));
    }
}
