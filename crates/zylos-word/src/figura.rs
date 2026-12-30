//! As figuras (34.7): a imagem, o texto alternativo e, nos gráficos e diagramas, os números e
//! textos que o próprio arquivo guarda. Serve ao Word, às apresentações e às planilhas.

use crate::xml::Elemento;
use std::collections::HashMap;

/// Pontos de um gráfico que entram no texto.
const MAX_PONTOS: usize = 200;

/// Figura lida de um `w:drawing`, `w:pict` ou `w:object`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Figura {
    /// Caminho da imagem no pacote, ex.: `word/media/image1.png`.
    pub parte: Option<String>,
    /// O que o próprio arquivo diz dela, em texto.
    pub alternativo: String,
}

/// Mapa `Id` → caminho no pacote, a partir da raiz de um `.rels`; `pasta` é onde fica o
/// arquivo dono das relações, ex.: `word` ou `ppt/slides`.
pub fn relacoes(raiz: Option<&Elemento>, pasta: &str) -> HashMap<String, String> {
    let filhos = raiz.into_iter().flat_map(Elemento::elementos);
    filhos
        .filter(|e| e.nome == "Relationship")
        .filter(|e| e.attr("TargetMode").as_deref() != Some("External"))
        .filter_map(|e| Some((e.attr("Id")?, caminho(&e.attr("Target")?, pasta))))
        .collect()
}

/// O alvo contado a partir de `pasta`, onde fica o arquivo dono das relações; com `/` no
/// começo, da raiz.
fn caminho(alvo: &str, pasta: &str) -> String {
    let mut partes: Vec<&str> = if alvo.starts_with('/') {
        Vec::new()
    } else {
        pasta.split('/').collect()
    };
    for p in alvo.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                partes.pop();
            }
            _ => partes.push(p),
        }
    }
    partes.join("/")
}

/// O elemento e tudo que há dentro dele, na ordem do arquivo.
fn todos(raiz: &Elemento) -> Vec<&Elemento> {
    let mut out = Vec::new();
    let mut pilha = vec![raiz];
    while let Some(e) = pilha.pop() {
        out.push(e);
        let filhos: Vec<&Elemento> = e.elementos().collect();
        pilha.extend(filhos.into_iter().rev());
    }
    out
}

fn com_nome<'a>(raiz: &'a Elemento, nome: &'a str) -> impl Iterator<Item = &'a Elemento> {
    todos(raiz).into_iter().filter(move |e| e.nome == nome)
}

/// Lê a figura de um desenho; `parte` abre outro XML do pacote. `None` quando não há imagem,
/// gráfico nem diagrama (uma forma, uma caixa de texto).
pub fn ler(
    desenho: &Elemento,
    relacoes: &HashMap<String, String>,
    parte: &dyn Fn(&str) -> Option<Elemento>,
) -> Option<Figura> {
    let mut figura = Figura::default();
    let mut dados = Vec::new();
    for e in todos(desenho) {
        let alvo = |attr: &str| relacoes.get(&e.attr(attr)?);
        match e.nome.as_str() {
            "a:blip" if figura.parte.is_none() => figura.parte = alvo("r:embed").cloned(),
            "v:imagedata" if figura.parte.is_none() => figura.parte = alvo("r:id").cloned(),
            "wp:docPr" | "v:shape" | "p:cNvPr" if figura.alternativo.is_empty() => {
                let nomes = ["descr", "title", "alt"];
                let mut textos = nomes.iter().filter_map(|n| e.attr(n));
                figura.alternativo = textos.find(|t| !t.trim().is_empty()).unwrap_or_default();
            }
            "c:chart" => dados.extend(alvo("r:id").and_then(|c| parte(c)).map(|r| grafico(&r))),
            "dgm:relIds" => {
                let raiz = alvo("r:dm").and_then(|c| parte(c));
                dados.extend(raiz.and_then(|r| diagrama(&r)));
            }
            _ => {}
        }
    }
    if figura.parte.is_none() && dados.is_empty() {
        return None;
    }
    dados.insert(0, std::mem::take(&mut figura.alternativo));
    dados.retain(|d| !d.trim().is_empty());
    figura.alternativo = dados.join(" ");
    Some(figura)
}

/// `Gráfico de barras "Vendas". 2025: Jan = 12; Fev = 30.`
pub fn grafico(raiz: &Elemento) -> String {
    let tipo = todos(raiz).into_iter().find_map(|e| {
        Some(match e.nome.as_str() {
            "c:barChart" | "c:bar3DChart" => " de barras",
            "c:lineChart" | "c:line3DChart" => " de linhas",
            "c:pieChart" | "c:pie3DChart" | "c:doughnutChart" => " de pizza",
            "c:areaChart" | "c:area3DChart" => " de área",
            "c:scatterChart" | "c:bubbleChart" => " de dispersão",
            _ => return None,
        })
    });
    let mut out = format!("Gráfico{}", tipo.unwrap_or_default());
    let titulo = raiz.filho("c:chart").and_then(|c| c.filho("c:title"));
    let titulo = titulo.map(|t| textos(t, "")).unwrap_or_default();
    if !titulo.is_empty() {
        out += &format!(" \"{titulo}\"");
    }
    out.push('.');
    let (mut livres, mut fora) = (MAX_PONTOS, 0);
    for serie in com_nome(raiz, "c:ser") {
        let nome = serie.filho("c:tx").and_then(|t| com_nome(t, "c:v").next());
        let nome = nome.map(Elemento::texto).filter(|n| !n.is_empty());
        let nome = nome.map(|n| format!("{n}: ")).unwrap_or_default();
        let lado = |a: &str, b: &str| {
            let e = serie.filho(a).or_else(|| serie.filho(b));
            e.map(pontos).unwrap_or_default()
        };
        let rotulos: HashMap<usize, String> = lado("c:cat", "c:xVal").into_iter().collect();
        let valores = lado("c:val", "c:yVal");
        let cabem = valores.len().min(livres);
        livres -= cabem;
        fora += valores.len() - cabem;
        let ditos: Vec<String> = valores[..cabem]
            .iter()
            .map(|(i, v)| match rotulos.get(i) {
                Some(r) => format!("{r} = {v}"),
                None => v.clone(),
            })
            .collect();
        if !ditos.is_empty() {
            out += &format!(" {nome}{}.", ditos.join("; "));
        }
    }
    if fora > 0 {
        out += &format!(" Mais {fora} pontos no arquivo.");
    }
    out
}

/// Os pontos guardados de uma série, com o índice de cada um.
fn pontos(e: &Elemento) -> Vec<(usize, String)> {
    com_nome(e, "c:pt")
        .filter_map(|p| {
            Some((
                p.attr("idx")?.parse().ok()?,
                numero(&p.filho("c:v")?.texto()),
            ))
        })
        .collect()
}

/// O Excel guarda `0.1` como `0.10000000000000001`: até 6 casas, com vírgula.
fn numero(t: &str) -> String {
    match t.parse::<f64>() {
        // Menor que isso, arredondar viraria zero.
        Ok(n) if t.contains('.') && n.is_finite() && (n == 0.0 || n.abs() >= 1e-6) => {
            let n = format!("{n:.6}");
            n.trim_end_matches('0')
                .trim_end_matches('.')
                .replace('.', ",")
        }
        Ok(_) => t.replace('.', ","),
        Err(_) => t.to_string(),
    }
}

/// `Diagrama: Pedido; Análise; Resposta`. A ordem é a do arquivo.
fn diagrama(raiz: &Elemento) -> Option<String> {
    let caixas = com_nome(raiz, "dgm:pt").map(|p| textos(p, ""));
    let caixas: Vec<String> = caixas.filter(|t| !t.is_empty()).collect();
    (!caixas.is_empty()).then(|| format!("Diagrama: {}", caixas.join("; ")))
}

/// Os `a:t` de dentro, unidos por `entre`: o Word parte uma palavra em vários.
fn textos(e: &Elemento, entre: &str) -> String {
    let partes: Vec<String> = com_nome(e, "a:t").map(Elemento::texto).collect();
    partes.join(entre).trim().to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn xml(texto: &str) -> Elemento {
        crate::xml::ler(texto.as_bytes()).unwrap().raiz
    }

    fn rels(alvo: &str) -> HashMap<String, String> {
        HashMap::from([("r1".to_string(), alvo.to_string())])
    }

    #[test]
    fn imagem_com_texto_alternativo() {
        let d = xml(
            r#"<w:drawing><wp:inline><wp:docPr id="1" name="Imagem 1" descr="Logo da empresa"/><a:graphic><a:blip r:embed="r1"/></a:graphic></wp:inline></w:drawing>"#,
        );
        let f = ler(&d, &rels("word/media/image1.png"), &|_| None).unwrap();
        assert_eq!(f.parte.as_deref(), Some("word/media/image1.png"));
        assert_eq!(f.alternativo, "Logo da empresa");
    }

    #[test]
    fn grafico_do_word_vira_numeros() {
        let d = xml(r#"<w:drawing><c:chart r:id="r1"/></w:drawing>"#);
        let c = xml(
            r#"<c:chartSpace><c:chart><c:title><c:tx><c:rich><a:p><a:r><a:t>Ven</a:t></a:r><a:r><a:t>das</a:t></a:r></a:p></c:rich></c:tx></c:title><c:plotArea><c:barChart>
            <c:ser><c:tx><c:strRef><c:strCache><c:pt idx="0"><c:v>2025</c:v></c:pt></c:strCache></c:strRef></c:tx>
            <c:cat><c:strRef><c:strCache><c:pt idx="0"><c:v>Jan</c:v></c:pt><c:pt idx="1"><c:v>Fev</c:v></c:pt></c:strCache></c:strRef></c:cat>
            <c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>0.30000000000000004</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser>
            </c:barChart></c:plotArea></c:chart></c:chartSpace>"#,
        );
        let f = ler(&d, &rels("word/charts/chart1.xml"), &|_| Some(c.clone())).unwrap();
        assert_eq!(f.parte, None);
        assert_eq!(
            f.alternativo,
            "Gráfico de barras \"Vendas\". 2025: Jan = 12; Fev = 0,3."
        );
    }

    #[test]
    fn numero_bem_pequeno_nao_vira_zero() {
        assert_eq!(numero("0.0000001"), "0,0000001");
        assert_eq!(numero("0.0"), "0");
        assert_eq!(numero("12.50"), "12,5");
    }

    #[test]
    fn diagrama_vira_as_caixas() {
        let d = xml(r#"<w:drawing><dgm:relIds r:dm="r1"/></w:drawing>"#);
        let c = xml(
            r#"<dgm:dataModel><dgm:ptLst><dgm:pt type="doc"/><dgm:pt><dgm:t><a:t>Pedido</a:t></dgm:t></dgm:pt><dgm:pt><dgm:t><a:t>Resposta</a:t></dgm:t></dgm:pt></dgm:ptLst></dgm:dataModel>"#,
        );
        let f = ler(&d, &rels("word/diagrams/data1.xml"), &|_| Some(c.clone())).unwrap();
        assert_eq!(f.alternativo, "Diagrama: Pedido; Resposta");
    }

    #[test]
    fn forma_sem_imagem_nao_e_figura() {
        let d = xml(r#"<w:drawing><wp:docPr name="Forma 1" descr="Seta"/></w:drawing>"#);
        assert!(ler(&d, &HashMap::new(), &|_| None).is_none());
    }

    #[test]
    fn relacoes_viram_caminhos_do_pacote() {
        let raiz = xml(
            r#"<Relationships><Relationship Id="r1" Target="media/a.png"/><Relationship Id="r2" Target="/word/media/b.png"/><Relationship Id="r3" Target="../media/c.png"/><Relationship Id="r4" Target="http://exemplo.com/d.png" TargetMode="External"/></Relationships>"#,
        );
        let m = relacoes(Some(&raiz), "word");
        assert_eq!(m["r1"], "word/media/a.png");
        assert_eq!(m["r2"], "word/media/b.png");
        assert_eq!(m["r3"], "media/c.png");
        assert!(!m.contains_key("r4"));
    }
}
