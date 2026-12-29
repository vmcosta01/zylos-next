//! Exner (F64.6b): do grafo de argumentos à peça em .docx, com o certificado do que foi
//! provado. Nada entra na peça que não esteja no grafo, e o que não foi verificado sai marcado.
//!
//! O grafo: objetivo → argumento → afirmações (cada uma com evidência) e fontes. Os portões
//! mecânicos, todos fail-closed:
//! - **cola**: objetivo sem argumento, referência a id que não existe, afirmação sem evidência,
//!   argumento sem afirmação ou grafo vazio reprovam;
//! - **slots**: nenhum `{MAIÚSCULO}` de modelo pode sobrar em nenhum texto;
//! - **fontes**: fonte não verificada entra como `[VERIFICAR] ... [VERIFICAR]` e impede o selo;
//! - **citações** (com acervo): nenhuma inexistente nem fora do acervo no texto composto;
//! - **normas** (F82.6): toda norma levantada (em `normas`, nas fontes ou nas evidências) está
//!   na peça ou tem motivo para não se aplicar;
//! - **ida e volta**: o .docx gerado é lido de volta e cada objetivo, afirmação e fonte
//!   verificada tem de estar lá.
//!
//! Este módulo **nunca** declara a peça pronta sozinho: o espelho (o agente lê a peça gerada e
//! confirma que ela diz o grafo) e o contraditório (agentes independentes tentando derrubar os
//! argumentos), como no CÓRTEX, ficam como `[pendente]` no certificado até serem registrados.
//! O melhor estado que este módulo emite é `CONFERIDO`: tudo o que ele prova mecanicamente,
//! provado.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::prova::normaliza;
use crate::verificar::{verificar_na_data, Acervo, Veredito};

/// Marca do que não foi verificado.
pub const VERIFICAR: &str = "[VERIFICAR]";

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Grafo {
    #[serde(default)]
    pub titulo: Option<String>,
    #[serde(default)]
    pub objetivos: Vec<Objetivo>,
    #[serde(default)]
    pub argumentos: Vec<Argumento>,
    #[serde(default)]
    pub afirmacoes: Vec<Afirmacao>,
    #[serde(default)]
    pub fontes: Vec<Fonte>,
    /// As normas levantadas na análise, com o motivo das que não se aplicam (F82.6).
    #[serde(default)]
    pub normas: Vec<crate::normas_levantadas::Norma>,
    #[serde(default)]
    pub contraditorio: crate::contraditorio::Contraditorio,
    /// A peça vai ser protocolada (F66.10): liga o portão mecânico de protocolo.
    #[serde(default)]
    pub protocolar: bool,
    /// Páginas dos autos, para conferir as remissões a fls.
    #[serde(default)]
    pub paginas_dos_autos: Option<u32>,
    /// O ano em que os fatos aconteceram: a lei citada é conferida contra ele (F66.7).
    #[serde(default)]
    pub ano_fatos: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Objetivo {
    pub id: String,
    pub texto: String,
    /// O id do argumento que sustenta o objetivo.
    pub argumento: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Argumento {
    pub id: String,
    #[serde(default)]
    pub afirmacoes: Vec<String>,
    #[serde(default)]
    pub fontes: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Evidencia {
    pub tipo: String,
    pub detalhe: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Afirmacao {
    pub id: String,
    pub texto: String,
    #[serde(default)]
    pub evidencia: Option<Evidencia>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Fonte {
    pub id: String,
    pub citacao: String,
    #[serde(default)]
    pub verificada: bool,
}

/// Os problemas da cola do grafo (vazio = ok).
pub fn prova_da_cola(g: &Grafo) -> Vec<String> {
    let mut p = Vec::new();
    if g.objetivos.is_empty() {
        p.push("grafo sem objetivo".to_string());
    }
    let args: HashSet<&str> = g.argumentos.iter().map(|a| a.id.as_str()).collect();
    let afs: HashSet<&str> = g.afirmacoes.iter().map(|a| a.id.as_str()).collect();
    let fts: HashSet<&str> = g.fontes.iter().map(|f| f.id.as_str()).collect();
    for o in &g.objetivos {
        if !args.contains(o.argumento.as_str()) {
            p.push(format!("objetivo '{}' sem argumento existente", o.id));
        }
    }
    for a in &g.argumentos {
        if a.afirmacoes.is_empty() {
            p.push(format!("argumento '{}' sem afirmação", a.id));
        }
        for id in &a.afirmacoes {
            if !afs.contains(id.as_str()) {
                p.push(format!(
                    "argumento '{}' cita afirmação inexistente '{id}'",
                    a.id
                ));
            }
        }
        for id in &a.fontes {
            if !fts.contains(id.as_str()) {
                p.push(format!(
                    "argumento '{}' cita fonte inexistente '{id}'",
                    a.id
                ));
            }
        }
    }
    for a in &g.afirmacoes {
        let sem = a
            .evidencia
            .as_ref()
            .is_none_or(|e| e.detalhe.trim().is_empty());
        if sem {
            p.push(format!("afirmação '{}' sem evidência", a.id));
        }
    }
    p
}

fn re_slot() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\{[A-Za-z_][A-Za-z0-9_]*\}").ok())
        .as_ref()
}

/// Os `{SLOTS}` de modelo que sobraram em qualquer texto do grafo.
pub fn slots_abertos(g: &Grafo) -> Vec<String> {
    let Some(re) = re_slot() else {
        return vec!["(não consegui procurar slots)".into()];
    };
    let textos = g
        .titulo
        .iter()
        .chain(g.objetivos.iter().map(|o| &o.texto))
        .chain(g.afirmacoes.iter().map(|a| &a.texto))
        .chain(g.fontes.iter().map(|f| &f.citacao));
    let mut v: Vec<String> = textos
        .flat_map(|t| re.find_iter(t).map(|m| m.as_str().to_string()))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Um bloco da peça.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bloco {
    Titulo(String),
    Secao(String),
    Paragrafo(String),
}

fn fonte_txt(f: &Fonte) -> String {
    if f.verificada {
        f.citacao.clone()
    } else {
        format!("{VERIFICAR} {} {VERIFICAR}", f.citacao)
    }
}

/// A peça composta: título, uma seção por objetivo, um parágrafo por afirmação e as fontes do
/// argumento no fim da seção.
pub fn compor(g: &Grafo) -> Vec<Bloco> {
    let mut b = Vec::new();
    if let Some(t) = &g.titulo {
        b.push(Bloco::Titulo(t.clone()));
    }
    for o in &g.objetivos {
        b.push(Bloco::Secao(o.texto.clone()));
        let Some(arg) = g.argumentos.iter().find(|a| a.id == o.argumento) else {
            continue;
        };
        for id in &arg.afirmacoes {
            if let Some(a) = g.afirmacoes.iter().find(|a| &a.id == id) {
                b.push(Bloco::Paragrafo(a.texto.clone()));
            }
        }
        let fontes: Vec<String> = arg
            .fontes
            .iter()
            .filter_map(|id| g.fontes.iter().find(|f| &f.id == id))
            .map(fonte_txt)
            .collect();
        if !fontes.is_empty() {
            b.push(Bloco::Paragrafo(format!(
                "Fundamentos: {}.",
                fontes.join("; ")
            )));
        }
    }
    b
}

/// O texto corrido dos blocos (para conferir citações e voz).
pub fn texto(blocos: &[Bloco]) -> String {
    blocos
        .iter()
        .map(|b| match b {
            Bloco::Titulo(t) | Bloco::Secao(t) | Bloco::Paragrafo(t) => t.as_str(),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn xml(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn crc32(dados: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in dados {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Um ZIP sem compressão (o .docx aceita): cabeçalhos locais, diretório central e fim.
fn zip(arquivos: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut z = Vec::new();
    let mut central = Vec::new();
    for (nome, dados) in arquivos {
        let crc = crc32(dados);
        let tam = u32::try_from(dados.len()).unwrap_or(u32::MAX);
        let nome_b = nome.as_bytes();
        let tam_nome = u16::try_from(nome_b.len()).unwrap_or(u16::MAX);
        let offset = u32::try_from(z.len()).unwrap_or(u32::MAX);
        // Cabeçalho local: versão 2.0, sem flags, sem compressão, 00:00 de 01/01/1980 (a menor
        // data que o formato aceita).
        z.extend([0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0, 0, 0, 0, 0, 0x21, 0]);
        z.extend(crc.to_le_bytes());
        z.extend(tam.to_le_bytes());
        z.extend(tam.to_le_bytes());
        z.extend(tam_nome.to_le_bytes());
        z.extend(0u16.to_le_bytes());
        z.extend(nome_b);
        z.extend(dados);
        central.extend([
            0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0x21, 0,
        ]);
        central.extend(crc.to_le_bytes());
        central.extend(tam.to_le_bytes());
        central.extend(tam.to_le_bytes());
        central.extend(tam_nome.to_le_bytes());
        central.extend([0u8; 12]);
        central.extend(offset.to_le_bytes());
        central.extend(nome_b);
    }
    let inicio_central = u32::try_from(z.len()).unwrap_or(u32::MAX);
    let tam_central = u32::try_from(central.len()).unwrap_or(u32::MAX);
    let n = u16::try_from(arquivos.len()).unwrap_or(u16::MAX);
    z.extend(central);
    z.extend([0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0]);
    z.extend(n.to_le_bytes());
    z.extend(n.to_le_bytes());
    z.extend(tam_central.to_le_bytes());
    z.extend(inicio_central.to_le_bytes());
    z.extend([0, 0]);
    z
}

/// O .docx dos blocos (OOXML mínimo, sem dependência externa).
pub fn docx(blocos: &[Bloco]) -> Vec<u8> {
    let mut corpo = String::new();
    for b in blocos {
        let (estilo, t) = match b {
            Bloco::Titulo(t) => (Some("Title"), t),
            Bloco::Secao(t) => (Some("Heading1"), t),
            Bloco::Paragrafo(t) => (None, t),
        };
        corpo.push_str("<w:p>");
        if let Some(e) = estilo {
            corpo.push_str(&format!("<w:pPr><w:pStyle w:val=\"{e}\"/></w:pPr>"));
        }
        corpo.push_str(&format!(
            "<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            xml(t)
        ));
    }
    let documento = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
         <w:body>{corpo}</w:body></w:document>"
    );
    let tipos = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
        </Types>";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
        </Relationships>";
    zip(&[
        ("[Content_Types].xml", tipos.as_bytes().to_vec()),
        ("_rels/.rels", rels.as_bytes().to_vec()),
        ("word/document.xml", documento.into_bytes()),
    ])
}

fn desescapa(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

/// Lê de volta o texto de um .docx gerado por [`docx`] (ZIP sem compressão): um parágrafo por
/// linha. Outro .docx (comprimido) devolve `None`.
pub fn ler_docx(bytes: &[u8]) -> Option<String> {
    let mut i = 0;
    while i + 30 <= bytes.len() && bytes[i..i + 4] == [0x50, 0x4b, 0x03, 0x04] {
        let u16_em = |k: usize| u16::from_le_bytes([bytes[k], bytes[k + 1]]) as usize;
        let u32_em = |k: usize| {
            u32::from_le_bytes([bytes[k], bytes[k + 1], bytes[k + 2], bytes[k + 3]]) as usize
        };
        if u16_em(i + 8) != 0 {
            return None;
        }
        let tam = u32_em(i + 18);
        let (n, extra) = (u16_em(i + 26), u16_em(i + 28));
        let nome = bytes.get(i + 30..i + 30 + n)?;
        let ini = i + 30 + n + extra;
        let dados = bytes.get(ini..ini + tam)?;
        if nome == b"word/document.xml" {
            let x = std::str::from_utf8(dados).ok()?;
            let mut out = Vec::new();
            for p in x.split("<w:p>").skip(1) {
                let mut linha = String::new();
                for t in p.split("<w:t").skip(1) {
                    let depois = t.split_once('>')?.1;
                    linha.push_str(&desescapa(depois.split("</w:t>").next()?));
                }
                out.push(linha);
            }
            return Some(out.join("\n"));
        }
        i = ini + tam;
    }
    None
}

/// Uma linha do certificado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Prova {
    pub item: String,
    /// observado (a máquina conferiu e passou), falhou, verificar ou pendente (só uma pessoa).
    pub estado: &'static str,
    pub detalhe: String,
}

/// O resultado da produção.
#[derive(Debug, Clone, Serialize)]
pub struct Produto {
    #[serde(skip)]
    pub docx: Vec<u8>,
    pub provas: Vec<Prova>,
    /// CONFERIDO (tudo o que a máquina prova, provado) ou PARCIAL.
    pub estado: &'static str,
}

/// O que a ficha do tipo da peça pede e o texto não mostra. É aviso, não falha: a busca é por
/// termos, e a peça pode dizer a mesma coisa com outras palavras.
fn prova_da_ficha(peca: &str) -> Option<Prova> {
    let ficha = crate::fichas::da_peca(peca)?;
    let faltam = ficha.faltam(peca);
    Some(Prova {
        item: format!("ficha da peça ({})", ficha.titulo),
        estado: if faltam.is_empty() {
            "observado"
        } else {
            "pendente"
        },
        detalhe: faltam.join("; "),
    })
}

fn prova(item: &str, ok: bool, detalhe: String) -> Prova {
    Prova {
        item: item.into(),
        estado: if ok { "observado" } else { "falhou" },
        detalhe,
    }
}

/// Compõe, gera o .docx, lê de volta e confere. Com `acervo`, confere também as citações.
pub fn produzir(g: &Grafo, acervo: Option<&Acervo>) -> Produto {
    let mut provas = Vec::new();
    let cola = prova_da_cola(g);
    provas.push(prova("cola do grafo", cola.is_empty(), cola.join("; ")));
    let slots = slots_abertos(g);
    provas.push(prova(
        "slots preenchidos",
        slots.is_empty(),
        slots.join(", "),
    ));
    let blocos = compor(g);
    let bytes = docx(&blocos);
    let lido = ler_docx(&bytes).unwrap_or_default();
    let lido_n = normaliza(&lido);
    let criticos: Vec<&str> = g
        .objetivos
        .iter()
        .map(|o| o.texto.as_str())
        .chain(g.afirmacoes.iter().map(|a| a.texto.as_str()))
        .chain(
            g.fontes
                .iter()
                .filter(|f| f.verificada)
                .map(|f| f.citacao.as_str()),
        )
        .collect();
    let faltam: Vec<&str> = criticos
        .into_iter()
        .filter(|t| !lido_n.contains(&normaliza(t)))
        .collect();
    provas.push(prova(
        "ida e volta do .docx",
        !lido.is_empty() && faltam.is_empty(),
        faltam.join(" | "),
    ));
    let a_verificar: Vec<&str> = g
        .fontes
        .iter()
        .filter(|f| !f.verificada)
        .map(|f| f.citacao.as_str())
        .collect();
    provas.push(Prova {
        item: "fontes verificadas".into(),
        estado: if a_verificar.is_empty() {
            "observado"
        } else {
            "verificar"
        },
        detalhe: a_verificar.join(" | "),
    });
    if let Some(ac) = acervo {
        let r = verificar_na_data(&texto(&blocos), ac, g.ano_fatos);
        let mut ruins: Vec<String> = r
            .itens
            .iter()
            .filter(|i| !matches!(i.veredito, Veredito::Confirmada { .. }))
            .map(|i| match &i.veredito {
                Veredito::ForaDaVigencia { motivo } => format!("{}: {motivo}", i.citacao.texto),
                _ => i.citacao.texto.clone(),
            })
            .collect();
        let ok = ruins.is_empty() && r.nao_classificadas.is_empty() && !r.acervo_degradado;
        // Não derruba a peça, mas o certificado não pode calar o que não conferiu.
        if g.ano_fatos.is_none() && r.itens.iter().any(|i| i.citacao.artigo.is_some()) {
            ruins.push("vigência não conferida: falta `ano_fatos` no grafo".into());
        }
        provas.push(Prova {
            item: "citações conferidas no acervo".into(),
            estado: if ok { "observado" } else { "verificar" },
            detalhe: ruins.join(" | "),
        });
    }
    let analise: Vec<&str> = g
        .fontes
        .iter()
        .map(|f| f.citacao.as_str())
        .chain(
            g.afirmacoes
                .iter()
                .flat_map(|a| [Some(&a.texto), a.evidencia.as_ref().map(|e| &e.detalhe)])
                .flatten()
                .map(String::as_str),
        )
        .collect();
    let vazio = Acervo::de_memoria(Vec::new());
    let esquecidas = crate::normas_levantadas::esquecidas(
        &g.normas,
        &analise,
        &texto(&blocos),
        acervo.unwrap_or(&vazio),
    );
    provas.push(prova(
        "normas levantadas usadas ou afastadas com motivo",
        esquecidas.is_empty(),
        esquecidas.join(", "),
    ));
    let mut apoios: Vec<String> = Vec::new();
    for a in &g.afirmacoes {
        // A afirmação em si não apoia o próprio número: só a evidência dela.
        if let Some(e) = &a.evidencia {
            if !e.detalhe.is_empty() {
                apoios.push(e.detalhe.clone());
            }
        }
    }
    for f in &g.fontes {
        apoios.push(f.citacao.clone());
    }
    let sem = crate::prosa::sem_apoio(&texto(&blocos), &apoios);
    provas.push(prova(
        "datas e valores com apoio no grafo",
        sem.is_empty(),
        sem.iter()
            .map(|n| n.bruto.clone())
            .collect::<Vec<_>>()
            .join(", "),
    ));

    if g.protocolar {
        let p = crate::protocolo::portao(&texto(&blocos), g.paginas_dos_autos);
        provas.push(prova(
            "portão antes de protocolar",
            p.is_empty(),
            p.join("; "),
        ));
    }
    provas.extend(prova_da_ficha(&texto(&blocos)));
    let voz = crate::voz::avaliar(&texto(&blocos));
    provas.push(prova(
        "voz sem marca de máquina",
        voz.pontos == 0,
        voz.achados
            .iter()
            .map(|a| a.trecho.clone())
            .collect::<Vec<_>>()
            .join(", "),
    ));
    provas.push(Prova {
        item: "espelho: o agente leu a peça gerada e ela diz o grafo".into(),
        estado: "pendente",
        detalhe: "o agente faz e registra; ainda não registrado".into(),
    });
    let item_contraditorio =
        "contraditório: agentes independentes tentaram derrubar os argumentos".to_string();
    if g.contraditorio.rodadas.is_empty() {
        provas.push(Prova {
            item: item_contraditorio,
            estado: "pendente",
            detalhe: "o agente faz e registra; ainda não registrado".into(),
        });
    } else if g.contraditorio.fechado() {
        provas.push(Prova {
            item: item_contraditorio,
            estado: "observado",
            detalhe: format!(
                "juiz e adversário rodaram em modelos diferentes; {} divergência(s) respondida(s)",
                g.contraditorio.divergencias.len()
            ),
        });
    } else {
        provas.push(Prova {
            item: item_contraditorio,
            estado: "falhou",
            detalhe: g.contraditorio.falta().join("; "),
        });
    }
    let estado = if provas
        .iter()
        .all(|p| matches!(p.estado, "observado" | "pendente"))
    {
        "CONFERIDO"
    } else {
        "PARCIAL"
    };
    Produto {
        docx: bytes,
        provas,
        estado,
    }
}

/// O certificado em Markdown.
pub fn certificado(p: &Produto) -> String {
    let mut s = format!("# Certificado da peça: {}\n\n", p.estado);
    for x in &p.provas {
        let marca = match x.estado {
            "observado" => "[observado]",
            "falhou" => "[FALHOU]",
            "verificar" => VERIFICAR,
            _ => "[pendente]",
        };
        s.push_str(&format!("- {marca} {}", x.item));
        if !x.detalhe.is_empty() {
            s.push_str(&format!(": {}", x.detalhe));
        }
        s.push('\n');
    }
    s.push_str(
        "\nCONFERIDO quer dizer que tudo o que se prova mecanicamente foi provado. A peça só \
         fica pronta depois do espelho e do contraditório, feitos pelo agente.\n",
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grafo() -> Grafo {
        serde_json::from_str(
            r#"{
            "titulo": "Contestação",
            "objetivos": [{"id": "o1", "texto": "Improcedência do pedido de danos morais", "argumento": "a1"}],
            "argumentos": [{"id": "a1", "afirmacoes": ["f1"], "fontes": ["s1"]}],
            "afirmacoes": [{"id": "f1", "texto": "A inscrição decorreu de débito existente & vencido.",
                            "evidencia": {"tipo": "documento", "detalhe": "contrato, cláusula 3"}}],
            "fontes": [{"id": "s1", "citacao": "art. 188 do Código Civil", "verificada": true}]
        }"#,
        )
        .unwrap_or_default()
    }

    fn acervo() -> Acervo {
        let nums: Vec<String> = (1..=200).map(|i| i.to_string()).collect();
        let arts = nums.iter().map(|n| (n.as_str(), "texto")).collect();
        Acervo::de_memoria(vec![("codigo-civil", arts)])
    }

    #[test]
    fn grafo_limpo_sai_conferido_nunca_pronto() {
        let p = produzir(&grafo(), Some(&acervo()));
        assert_eq!(p.estado, "CONFERIDO", "{:?}", p.provas);
        let c = certificado(&p);
        assert!(c.contains("[pendente] espelho"));
        assert!(c.contains("[pendente] contraditório"));
        assert!(!c.contains("PRONTO"));
    }

    #[test]
    fn docx_volta_igual() {
        let blocos = compor(&grafo());
        let lido = ler_docx(&docx(&blocos)).unwrap_or_default();
        assert!(lido.contains("débito existente & vencido."), "{lido}");
        assert!(lido.starts_with("Contestação\n"));
        // O cabeçalho do ZIP é válido: começa com PK e termina no registro de fim.
        let d = docx(&blocos);
        assert_eq!(&d[..4], b"PK\x03\x04");
        assert_eq!(&d[d.len() - 22..d.len() - 18], b"PK\x05\x06");
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn afirmacao_que_nao_chega_a_peca_derruba_a_ida_e_volta() {
        let mut g = grafo();
        g.afirmacoes.push(Afirmacao {
            id: "f2".into(),
            texto: "Afirmação que nenhum argumento usa.".into(),
            evidencia: Some(Evidencia {
                tipo: "documento".into(),
                detalhe: "anexo".into(),
            }),
        });
        let p = produzir(&g, None);
        assert_eq!(p.estado, "PARCIAL");
        let ida = p.provas.iter().find(|x| x.item == "ida e volta do .docx");
        assert!(ida.is_some_and(|x| x.estado == "falhou" && x.detalhe.contains("nenhum argumento")));
    }

    #[test]
    fn cada_portao_derruba() {
        let mut g = grafo();
        g.argumentos[0].afirmacoes.push("fantasma".into());
        assert_eq!(produzir(&g, None).estado, "PARCIAL");
        let mut g = grafo();
        g.afirmacoes[0].evidencia = None;
        assert!(prova_da_cola(&g)
            .iter()
            .any(|p| p.contains("sem evidência")));
        let mut g = grafo();
        g.afirmacoes[0].texto = "O réu {NOME_DO_REU} pagou.".into();
        assert_eq!(slots_abertos(&g), ["{NOME_DO_REU}"]);
        g.afirmacoes[0].texto = "O réu {nome_do_reu} pagou.".into();
        assert_eq!(slots_abertos(&g), ["{nome_do_reu}"]);
        assert_eq!(produzir(&g, None).estado, "PARCIAL");
        let mut g = grafo();
        g.fontes[0].verificada = false;
        let p = produzir(&g, None);
        assert_eq!(p.estado, "PARCIAL");
        assert!(texto(&compor(&g)).contains("[VERIFICAR] art. 188 do Código Civil [VERIFICAR]"));
        let mut g = grafo();
        g.fontes[0].citacao = "art. 9999 do Código Civil".into();
        assert_eq!(produzir(&g, Some(&acervo())).estado, "PARCIAL");
        assert!(!prova_da_cola(&Grafo::default()).is_empty());
    }
}
