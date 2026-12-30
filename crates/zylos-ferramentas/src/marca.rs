//! A marca da pessoa (F93.15): cores, letras, logotipo e jeito de escrever num lugar só, que
//! arte, página e documento usam.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use async_trait::async_trait;
use base64::Engine;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::arquivos::{gravar, raiz, resolver};
use crate::design::{contraste_hex, css_de, linha_de};
use crate::guardados::{dono_do_contexto, Guardados};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const PADRAO: &str = "padrao";
const MAX_LOGOTIPO: u64 = 1024 * 1024;
const INICIO: &str = "/* marca:inicio */";
const FIM: &str = "/* marca:fim */";
const LETRA: &str = r"^[\p{L}\p{N} -]{1,60}$";
const COR: &str = "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marca {
    /// Papel (`primaria`, `texto`, `fundo` e, se houver, `secundaria` e `destaque`) e `#rrggbb`.
    pub cores: BTreeMap<String, String>,
    pub letra_titulo: String,
    pub letra_texto: String,
    /// Já como `data:`, para a marca não depender de um arquivo que pode sumir.
    pub logotipo: Option<String>,
    pub escrita: String,
    /// Textos da própria pessoa, para imitar o jeito dela.
    #[serde(default)]
    pub exemplos: Vec<String>,
    #[serde(default)]
    pub assuntos_proibidos: Vec<String>,
    /// Liga o alerta da OAB nos textos (93.22).
    #[serde(default)]
    pub advocacia: bool,
}

impl Marca {
    pub fn cor(&self, papel: &str) -> &str {
        self.cores.get(papel).map_or("#000000", String::as_str)
    }

    /// A cor de letra que se lê sobre a primária, de preferência uma da marca.
    pub fn sobre_primaria(&self) -> &str {
        let primaria = self.cor("primaria");
        [self.cor("fundo"), self.cor("texto"), "#ffffff"]
            .into_iter()
            .find(|c| contraste_hex(primaria, c).is_some_and(|r| r >= 4.5))
            .unwrap_or("#000000")
    }

    pub fn css(&self) -> String {
        let mut s = String::from(":root {\n");
        for (papel, cor) in &self.cores {
            s.push_str(&format!("  --marca-{papel}: {cor};\n"));
        }
        s.push_str(&format!(
            "  --marca-sobre-primaria: {};\n  --marca-letra-titulo: \"{}\";\n  --marca-letra-texto: \"{}\";\n}}",
            self.sobre_primaria(),
            self.letra_titulo,
            self.letra_texto
        ));
        s
    }
}

#[derive(Clone)]
pub struct Marcas(Arc<Guardados<Marca>>);

impl Marcas {
    pub fn nova(pasta: PathBuf) -> Self {
        Self(Arc::new(Guardados::nova(pasta)))
    }

    /// A marca pedida ou, sem nome, a única ou a `padrao`.
    pub fn escolher(
        &self,
        dono: &str,
        nome: Option<&str>,
    ) -> Result<(String, Marca), ErroFerramenta> {
        let mut todas = self.0.listar(dono);
        let nomes: Vec<String> = todas.iter().map(|(n, _)| n.clone()).collect();
        if nomes.is_empty() {
            return Err(ErroFerramenta::falhou(
                "nenhuma marca guardada; combine cores e letras com a pessoa e use marca.guardar",
            ));
        }
        let procurada = nome.unwrap_or(PADRAO);
        let i = match nomes.iter().position(|n| n == procurada) {
            Some(i) => i,
            None if nome.is_none() && nomes.len() == 1 => 0,
            None => {
                return Err(ErroFerramenta::falhou(format!(
                    "não há marca {procurada}; escolha uma: {}",
                    nomes.join(", ")
                )))
            }
        };
        Ok(todas.swap_remove(i))
    }

    /// Se alguma marca da pessoa é de advocacia.
    pub fn advocacia(&self, dono: &str) -> bool {
        self.0.listar(dono).iter().any(|(_, m)| m.advocacia)
    }
}

/// `#rrggbb` minúsculo, sem a transparência.
fn cor_normal(c: &str) -> String {
    let h = c.trim_start_matches('#').to_ascii_lowercase();
    let h = match h.len() {
        3 | 4 => h.chars().take(3).flat_map(|d| [d, d]).collect(),
        _ => h.chars().take(6).collect::<String>(),
    };
    format!("#{h}")
}

/// Uma imagem do espaço de trabalho como `data:`. O tipo vem do conteúdo.
pub(crate) fn imagem_embutida(p: &Path, teto: u64) -> Result<String, ErroFerramenta> {
    let nome = p.file_name().unwrap_or_default().to_string_lossy();
    let falhou = |m: String| ErroFerramenta::falhou(format!("{nome}: {m}"));
    let tamanho = std::fs::metadata(p)
        .map_err(|e| falhou(e.to_string()))?
        .len();
    if tamanho > teto {
        return Err(falhou(format!("a imagem passa de {} MB", teto >> 20)));
    }
    let b = std::fs::read(p).map_err(|e| falhou(e.to_string()))?;
    let mime = if b.starts_with(b"\x89PNG") {
        "image/png"
    } else if b.starts_with(b"\xff\xd8\xff") {
        "image/jpeg"
    } else if std::str::from_utf8(&b).is_ok_and(|t| {
        t.trim_start_matches('\u{feff}')
            .trim_start()
            .starts_with('<')
            && t.contains("<svg")
    }) {
        "image/svg+xml"
    } else {
        return Err(falhou("só aceito png, jpeg ou svg".into()));
    };
    let b64 = base64::engine::general_purpose::STANDARD.encode(b);
    Ok(format!("data:{mime};base64,{b64}"))
}

pub fn ferramentas(marcas: &Marcas) -> Vec<Arc<dyn Ferramenta>> {
    let nome = json!({"type": "string", "pattern": "^[a-z0-9_-]{1,60}$", "description": "só quando há mais de uma marca"});
    let cor = json!({"type": "string", "pattern": COR});
    let letra =
        json!({"type": "string", "pattern": LETRA, "description": "nome da família, como Lora"});
    let caminho = json!({"type": "string", "minLength": 1});
    let f = |nome, descricao, esquema, efeito, qual| -> Arc<dyn Ferramenta> {
        Arc::new(FerramentaMarca {
            perfil: Perfil::novo(nome, descricao, esquema, efeito),
            qual,
            marcas: marcas.clone(),
        })
    };
    let de_arquivo = json!({
        "type": "object",
        "properties": {"caminho": caminho, "nome": nome},
        "required": ["caminho"],
        "additionalProperties": false
    });
    vec![
        f(
            "marca.guardar",
            "Guarda a marca da pessoa (cores, letras, logotipo e jeito de escrever), usada depois em artes, páginas e documentos. O mesmo nome substitui; sem logotipo, exemplos, assuntos_proibidos ou advocacia, fica o que já havia.",
            json!({
                "type": "object",
                "properties": {
                    "nome": nome,
                    "cores": {
                        "type": "object",
                        "properties": {"primaria": cor, "texto": cor, "fundo": cor, "secundaria": cor, "destaque": cor},
                        "required": ["primaria", "texto", "fundo"],
                        "additionalProperties": false
                    },
                    "letra_titulo": letra,
                    "letra_texto": letra,
                    "logotipo": {"type": "string", "minLength": 1, "description": "png, jpeg ou svg do espaço de trabalho, até 1 MB"},
                    "escrita": {"type": "string", "maxLength": 2000, "description": "como a marca escreve: tom, tratamento, palavras a usar e a evitar"},
                    "exemplos": {"type": "array", "maxItems": 5, "items": {"type": "string", "minLength": 1, "maxLength": 3000}, "description": "textos que a própria pessoa escreveu, para imitar o jeito dela"},
                    "assuntos_proibidos": {"type": "array", "maxItems": 30, "items": {"type": "string", "minLength": 1, "maxLength": 100}, "description": "do que a pessoa não quer falar"},
                    "advocacia": {"type": "boolean", "description": "a marca é de advogado ou escritório de advocacia; liga o alerta da OAB nos textos"}
                },
                "required": ["cores", "letra_titulo", "letra_texto"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
            Qual::Guardar,
        ),
        f(
            "marca.ler",
            "Mostra a marca guardada: cores, letras, jeito de escrever e o CSS dela. Leia antes de escrever ou desenhar algo em nome da pessoa ou do escritório.",
            json!({"type": "object", "properties": {"nome": nome}, "additionalProperties": false}),
            Efeito::Leitura,
            Qual::Ler,
        ),
        f(
            "marca.aplicar",
            "Põe as cores e letras da marca, como variáveis CSS (--marca-primaria, --marca-letra-titulo...), num .html ou .css, ou troca as que já estão lá.",
            de_arquivo.clone(),
            Efeito::EscritaLocal,
            Qual::Aplicar,
        ),
        f(
            "marca.conferir",
            "Aponta cor e letra fora da marca num .html, .css, .svg ou .docx.",
            de_arquivo,
            Efeito::Leitura,
            Qual::Conferir,
        ),
    ]
}

#[derive(Clone, Copy)]
enum Qual {
    Guardar,
    Ler,
    Aplicar,
    Conferir,
}

struct FerramentaMarca {
    perfil: Perfil,
    qual: Qual,
    marcas: Marcas,
}

#[async_trait]
impl Ferramenta for FerramentaMarca {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let dono = dono_do_contexto(ctx);
        match self.qual {
            Qual::Guardar => self.guardar(&dono, &a, ctx),
            Qual::Ler => self.ler(&dono, a["nome"].as_str()),
            Qual::Aplicar | Qual::Conferir => {
                let (nome, marca) = self.marcas.escolher(&dono, a["nome"].as_str())?;
                let caminho = a["caminho"].as_str().unwrap_or_default();
                let raiz = raiz(ctx)?;
                let p = resolver(&raiz, caminho)?;
                let bytes = std::fs::read(&p)
                    .map_err(|e| ErroFerramenta::falhou(format!("{caminho}: {e}")))?;
                if matches!(self.qual, Qual::Conferir) {
                    return Ok(relatar(&nome, &achados(&marca, caminho, &bytes)?));
                }
                let novo = com_a_marca(&marca, caminho, &texto_de(caminho, &bytes)?)?;
                crate::pontos::guardar_antes(&ctx.id_execucao, &raiz, &p);
                gravar(&p, novo.as_bytes())
                    .map_err(|e| ErroFerramenta::falhou(format!("{caminho}: {e}")))?;
                Ok(Saida::texto(format!(
                    "marca {nome} aplicada em {caminho}; use as variáveis var(--marca-...) nas regras"
                )))
            }
        }
    }
}

impl FerramentaMarca {
    fn guardar(&self, dono: &str, a: &Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let nome = a["nome"].as_str().unwrap_or(PADRAO);
        let texto = |campo: &str| a[campo].as_str().unwrap_or_default().to_string();
        let (tinha_logotipo, tinha_exemplos, tinha_proibidos, era_advocacia) =
            match self.marcas.0.ler(dono, nome) {
                Some(m) => (m.logotipo, m.exemplos, m.assuntos_proibidos, m.advocacia),
                None => Default::default(),
            };
        let logotipo = match a["logotipo"].as_str() {
            Some(c) => Some(imagem_embutida(&resolver(&raiz(ctx)?, c)?, MAX_LOGOTIPO)?),
            None => tinha_logotipo,
        };
        let lista = |campo: &str, havia: Vec<String>| match a[campo].as_array() {
            Some(v) => v
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
            None => havia,
        };
        let marca = Marca {
            cores: a["cores"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| Some((k.clone(), cor_normal(v.as_str()?))))
                .collect(),
            letra_titulo: texto("letra_titulo"),
            letra_texto: texto("letra_texto"),
            logotipo,
            escrita: texto("escrita"),
            exemplos: lista("exemplos", tinha_exemplos),
            assuntos_proibidos: lista("assuntos_proibidos", tinha_proibidos),
            advocacia: a["advocacia"].as_bool().unwrap_or(era_advocacia),
        };
        self.marcas
            .0
            .gravar(dono, nome, &marca)
            .map_err(ErroFerramenta::falhou)?;
        let mut s = format!("marca {nome} guardada");
        if let Some(r) = contraste_hex(marca.cor("texto"), marca.cor("fundo")).filter(|r| *r < 4.5)
        {
            s.push_str(&format!(
                ". ATENÇÃO: o texto sobre o fundo tem contraste {r:.1}:1, difícil de ler (o mínimo é 4,5:1); sugira outra cor à pessoa"
            ));
        }
        Ok(Saida::texto(s))
    }

    fn ler(&self, dono: &str, nome: Option<&str>) -> Result<Saida, ErroFerramenta> {
        let (nome, m) = self.marcas.escolher(dono, nome)?;
        let outras: Vec<String> = self
            .marcas
            .0
            .listar(dono)
            .into_iter()
            .map(|(n, _)| n)
            .filter(|n| *n != nome)
            .collect();
        let logotipo = if m.logotipo.is_some() {
            "tem"
        } else {
            "não tem"
        };
        let mut s = format!("Marca {nome} ({logotipo} logotipo)\n{}", m.css());
        if !m.escrita.is_empty() {
            s.push_str(&format!("\nJeito de escrever: {}", m.escrita));
        }
        for (i, e) in m.exemplos.iter().enumerate() {
            s.push_str(&format!("\nExemplo {} da pessoa:\n{e}", i + 1));
        }
        if !m.assuntos_proibidos.is_empty() {
            let v = m.assuntos_proibidos.join(", ");
            s.push_str(&format!("\nNão falar de: {v}"));
        }
        if m.advocacia {
            s.push_str("\nMarca de advocacia: o alerta da OAB está ligado");
        }
        if !outras.is_empty() {
            s.push_str(&format!("\nOutras marcas: {}", outras.join(", ")));
        }
        Ok(Saida::texto(s).com_dados(json!({
            "nome": nome, "cores": m.cores, "letra_titulo": m.letra_titulo,
            "letra_texto": m.letra_texto, "tem_logotipo": m.logotipo.is_some(),
            "escrita": m.escrita, "exemplos": m.exemplos,
            "assuntos_proibidos": m.assuntos_proibidos, "advocacia": m.advocacia, "outras": outras,
        })))
    }
}

fn extensao(caminho: &str) -> String {
    let e = Path::new(caminho).extension().unwrap_or_default();
    e.to_string_lossy().to_ascii_lowercase()
}

fn texto_de(caminho: &str, bytes: &[u8]) -> Result<String, ErroFerramenta> {
    String::from_utf8(bytes.to_vec())
        .map_err(|_| ErroFerramenta::falhou(format!("{caminho} não é texto UTF-8")))
}

fn com_a_marca(m: &Marca, caminho: &str, texto: &str) -> Result<String, ErroFerramenta> {
    let bloco = format!("{INICIO}\n{}\n{FIM}", m.css());
    if let Some((antes, resto)) = texto.split_once(INICIO) {
        let (_, depois) = resto
            .split_once(FIM)
            .ok_or_else(|| ErroFerramenta::falhou(format!("{caminho} tem {INICIO} sem {FIM}")))?;
        return Ok(format!("{antes}{bloco}{depois}"));
    }
    match extensao(caminho).as_str() {
        "css" => Ok(format!("{bloco}\n{texto}")),
        "html" | "htm" => {
            // Só ASCII muda de caixa, então a posição vale no texto original.
            let i = texto.to_ascii_lowercase().find("</head>").ok_or_else(|| {
                ErroFerramenta::falhou(format!("{caminho} não tem </head> onde pôr a marca"))
            })?;
            let (antes, depois) = texto.split_at(i);
            Ok(format!("{antes}<style>\n{bloco}\n</style>\n{depois}"))
        }
        _ => Err(ErroFerramenta::falhou("a marca vai em .html ou .css")),
    }
}

#[derive(Debug, PartialEq, Serialize)]
struct Achado {
    linha: Option<usize>,
    tipo: &'static str,
    valor: String,
    vezes: usize,
}

fn anotar(v: &mut Vec<Achado>, linha: Option<usize>, tipo: &'static str, valor: &str) {
    match v.iter_mut().find(|a| a.tipo == tipo && a.valor == valor) {
        Some(a) => a.vezes += 1,
        None => v.push(Achado {
            linha,
            tipo,
            valor: valor.to_string(),
            vezes: 1,
        }),
    }
}

fn relatar(nome: &str, v: &[Achado]) -> Saida {
    let mut s = if v.is_empty() {
        format!("cores e letras dentro da marca {nome}")
    } else {
        format!("fora da marca {nome}:")
    };
    for a in v {
        let linha = a.linha.map_or(String::new(), |n| format!(", linha {n}"));
        s.push_str(&format!("\n- {} {}{linha} ({}x)", a.tipo, a.valor, a.vezes));
    }
    Saida::texto(s).com_dados(json!({"passou": v.is_empty(), "achados": v}))
}

fn achados(m: &Marca, caminho: &str, bytes: &[u8]) -> Result<Vec<Achado>, ErroFerramenta> {
    match extensao(caminho).as_str() {
        "docx" => no_docx(m, bytes),
        "html" | "htm" | "css" | "svg" => {
            Ok(no_texto(m, &extensao(caminho), &texto_de(caminho, bytes)?))
        }
        _ => Err(ErroFerramenta::falhou("confiro .html, .css, .svg ou .docx")),
    }
}

fn cor_da_marca(m: &Marca, cor: &str) -> bool {
    // Preto e branco puros são neutros: papel, sombra e tinta.
    ["#000000", "#ffffff"].contains(&cor) || m.cores.values().any(|c| c == cor)
}

fn letra_da_marca(m: &Marca, familia: &str) -> bool {
    const GERAIS: [&str; 9] = [
        "serif",
        "sans-serif",
        "monospace",
        "cursive",
        "system-ui",
        "inherit",
        "initial",
        "unset",
        "",
    ];
    let f = familia.to_lowercase();
    f.starts_with("var(")
        || GERAIS.contains(&f.as_str())
        || [&m.letra_titulo, &m.letra_texto]
            .iter()
            .any(|l| l.to_lowercase() == f)
}

fn no_texto(m: &Marca, extensao: &str, texto: &str) -> Vec<Achado> {
    static ESTILO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)\sstyle\s*=\s*(?:"([^"]*)"|'([^']*)')"#).expect("padrão fixo")
    });
    static ATRIBUTO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)\s(fill|stroke|bgcolor|color|stop-color|font-family|face)\s*=\s*(?:"([^"]*)"|'([^']*)')"#)
            .expect("padrão fixo")
    });
    // Quem fecha com `{` é seletor (`a:hover #abc {`), não valor.
    static DECLARACAO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([\w-]+)\s*:([^;{}]*)([;{}]|$)").expect("padrão fixo"));
    let mut v = Vec::new();
    let mut css = css_de(&format!("x.{extensao}"), texto);
    if extensao != "css" {
        for c in ESTILO.captures_iter(texto) {
            let g = c.get(1).or(c.get(2)).expect("uma das aspas");
            css.push((g.start(), g.as_str().to_string()));
        }
        for c in ATRIBUTO.captures_iter(texto) {
            let g = c.get(2).or(c.get(3)).expect("uma das aspas");
            valor(m, &mut v, linha_de(texto, g.start()), &c[1], g.as_str());
        }
    }
    for (inicio, bloco) in css {
        for c in DECLARACAO.captures_iter(&bloco).filter(|c| &c[3] != "{") {
            let g = c.get(2).expect("tem");
            valor(
                m,
                &mut v,
                linha_de(texto, inicio + g.start()),
                &c[1],
                g.as_str(),
            );
        }
    }
    v.sort_by_key(|a| a.linha);
    v
}

fn valor(m: &Marca, v: &mut Vec<Achado>, linha: usize, propriedade: &str, valor: &str) {
    static CORES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)#([0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3,4})\b|rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)[^)]*\)")
            .expect("padrão fixo")
    });
    // No atalho `font`, a família vem depois do tamanho.
    static ATALHO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)[\d.]+(px|r?em|pt|%|vw|vh)(\s*/\s*[\w.%]+)?\s+(.+)$").expect("padrão fixo")
    });
    let propriedade = propriedade.to_ascii_lowercase();
    let familias = match propriedade.as_str() {
        "font-family" | "face" => Some(valor),
        "font" => ATALHO
            .captures(valor.trim())
            .and_then(|c| c.get(3))
            .map(|g| g.as_str()),
        _ => None,
    };
    if let Some(f) = familias {
        let limpo = f
            .split(',')
            .next()
            .unwrap_or_default()
            .replace("!important", "");
        let limpo = limpo.trim().trim_matches(['"', '\'']);
        if !letra_da_marca(m, limpo) {
            anotar(v, Some(linha), "letra", limpo);
        }
        return;
    }
    for c in CORES.captures_iter(valor) {
        let cor = match (c.get(1), c.get(2), c.get(3), c.get(4)) {
            (Some(h), ..) => cor_normal(h.as_str()),
            (_, Some(r), Some(g), Some(b)) => {
                let n = |x: regex::Match| x.as_str().parse::<u8>().unwrap_or(u8::MAX);
                format!("#{:02x}{:02x}{:02x}", n(r), n(g), n(b))
            }
            _ => continue,
        };
        if !cor_da_marca(m, &cor) {
            anotar(v, Some(linha), "cor", &cor);
        }
    }
}

fn no_docx(m: &Marca, bytes: &[u8]) -> Result<Vec<Achado>, ErroFerramenta> {
    static COR_WORD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"<w:color\s[^>]*?w:val="([0-9A-Fa-f]{6})""#).expect("padrão fixo")
    });
    static LETRA_WORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"w:ascii="([^"]+)""#).expect("padrão fixo"));
    let pacote = zylos_word::pacote::Pacote::abrir(bytes).map_err(ErroFerramenta::falhou)?;
    let mut v = Vec::new();
    let conferidas = ["word/document", "word/styles", "word/header", "word/footer"];
    for parte in pacote
        .nomes()
        .filter(|n| conferidas.iter().any(|c| n.starts_with(c)))
    {
        let xml = String::from_utf8_lossy(pacote.parte(parte).unwrap_or_default());
        for c in COR_WORD.captures_iter(&xml) {
            let cor = cor_normal(&c[1]);
            if !cor_da_marca(m, &cor) {
                anotar(&mut v, None, "cor", &cor);
            }
        }
        for c in LETRA_WORD.captures_iter(&xml) {
            if !letra_da_marca(m, &c[1]) {
                anotar(&mut v, None, "letra", &c[1]);
            }
        }
    }
    Ok(v)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exemplo() -> Marca {
        Marca {
            cores: [
                ("primaria", "#0b3d2e"),
                ("texto", "#222222"),
                ("fundo", "#faf7f0"),
            ]
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .into(),
            letra_titulo: "Lora".into(),
            letra_texto: "Source Sans 3".into(),
            logotipo: None,
            escrita: String::new(),
            exemplos: vec![],
            assuntos_proibidos: vec![],
            advocacia: false,
        }
    }

    fn valores(v: &[Achado]) -> Vec<(&str, Option<usize>, usize)> {
        v.iter()
            .map(|a| (a.valor.as_str(), a.linha, a.vezes))
            .collect()
    }

    #[test]
    fn escolhe_a_unica_a_pedida_ou_a_padrao() {
        let d = tempfile::tempdir().unwrap();
        let m = Marcas::nova(d.path().into());
        let nome = |n: Option<&str>| m.escolher("eu", n).map(|x| x.0).map_err(|e| e.to_string());
        assert!(nome(None).unwrap_err().contains("marca.guardar"));
        m.0.gravar("eu", "escritorio", &exemplo()).unwrap();
        assert_eq!(nome(None).unwrap(), "escritorio");
        assert!(nome(Some("outra")).unwrap_err().contains("escritorio"));
        m.0.gravar("eu", "loja", &exemplo()).unwrap();
        assert!(nome(None).unwrap_err().contains("escritorio, loja"));
        m.0.gravar("eu", PADRAO, &exemplo()).unwrap();
        assert_eq!(nome(None).unwrap(), PADRAO);
        assert!(m.escolher("outra pessoa", None).is_err());
    }

    #[tokio::test]
    async fn guarda_o_jeito_da_pessoa_e_nao_o_perde() {
        let d = tempfile::tempdir().unwrap();
        let m = Marcas::nova(d.path().into());
        let f = ferramentas(&m);
        let ctx = Contexto::default();
        let dono = dono_do_contexto(&ctx);
        let base = json!({"cores": {"primaria": "#000", "texto": "#111", "fundo": "#fff"}, "letra_titulo": "Lora", "letra_texto": "Lora"});
        f[0].executar(base.clone(), &ctx).await.unwrap();
        assert!(!m.advocacia(&dono));
        let mut a = base.clone();
        a["exemplos"] = json!(["Bom dia, vizinhança!"]);
        a["assuntos_proibidos"] = json!(["política"]);
        a["advocacia"] = json!(true);
        f[0].executar(a, &ctx).await.unwrap();
        f[0].executar(base, &ctx).await.unwrap();
        assert!(m.advocacia(&dono) && !m.advocacia("outra pessoa"));
        let t = format!("{:?}", f[1].executar(json!({}), &ctx).await.unwrap().partes);
        assert!(t.contains("Bom dia, vizinhança!") && t.contains("política") && t.contains("OAB"));
    }

    #[test]
    fn marca_antiga_continua_abrindo() {
        let mut v = serde_json::to_value(exemplo()).unwrap();
        for c in ["exemplos", "assuntos_proibidos", "advocacia"] {
            v.as_object_mut().unwrap().remove(c);
        }
        assert_eq!(serde_json::from_value::<Marca>(v).unwrap(), exemplo());
    }

    #[test]
    fn aponta_cor_e_letra_fora() {
        let html = "<html><head><style>\n:root { --x: #0B3D2E }\n#abc { color: #f00; font: 700 16px/1.2 Arial, sans-serif }\na:hover #def { background: rgb(255, 0, 0) }\n</style></head>\n<a href=\"#abc\" style=\"color: #222; font-family: 'Lora', serif\">Ligue 27 #123456</a>\n<svg fill='#0b3d2eff' stroke=\"#00f\"></svg></html>";
        assert_eq!(
            valores(&no_texto(&exemplo(), "html", html)),
            [
                ("#ff0000", Some(3), 2),
                ("Arial", Some(3), 1),
                ("#0000ff", Some(7), 1)
            ]
        );
        assert_eq!(no_texto(&exemplo(), "css", &exemplo().css()), []);
    }

    #[test]
    fn aplicar_de_novo_troca_o_bloco() {
        let html = "<html><HEAD><title>É</title></HEAD><body></body></html>";
        let um = com_a_marca(&exemplo(), "a.html", html).unwrap();
        let mut outra = exemplo();
        outra.cores.insert("primaria".into(), "#112233".into());
        let dois = com_a_marca(&outra, "a.html", &um).unwrap();
        assert_eq!(dois.matches(INICIO).count(), 1);
        assert!(dois.contains("#112233") && !dois.contains("#0b3d2e"));
        assert_eq!(dois, com_a_marca(&outra, "a.html", html).unwrap());
        assert!(com_a_marca(&outra, "a.html", "<p>").is_err());
    }

    #[test]
    fn letra_sobre_a_primaria_se_le() {
        let mut m = exemplo();
        assert_eq!(m.sobre_primaria(), "#faf7f0");
        m.cores.insert("primaria".into(), "#ffd400".into());
        assert_eq!(m.sobre_primaria(), "#222222");
        m.cores.insert("texto".into(), "#8a7a20".into());
        assert_eq!(m.sobre_primaria(), "#000000");
    }

    #[test]
    fn docx_fora_da_marca() {
        let novo = zylos_word::novo::de_texto("oi").unwrap();
        let mut pacote = zylos_word::pacote::Pacote::abrir(&novo).unwrap();
        let xml = r#"<w:document><w:rFonts w:ascii="Calibri"/><w:color w:val="FF0000"/><w:color w:val="auto"/><w:color w:val="0B3D2E"/></w:document>"#;
        pacote.por("word/document.xml", xml.into());
        pacote.por("word/styles.xml", b"<w:styles/>".to_vec());
        let b = pacote.salvar().unwrap();
        let v = achados(&exemplo(), "Peça.DOCX", &b).unwrap();
        assert_eq!(valores(&v), [("#ff0000", None, 1), ("Calibri", None, 1)]);
    }
}
