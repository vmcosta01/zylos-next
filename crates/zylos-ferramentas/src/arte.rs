//! `arte.criar` (F93.16): post, story, banner, cartão, folheto e cartaz no tamanho exato, com a
//! marca da pessoa. O pedido não leva cor nem letra: vêm da marca, e por isso trocar a marca
//! muda a próxima arte.

use std::path::Path;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use regex::{Captures, Regex};
use serde_json::{json, Value};
use zylos_pensar::conversa::Parte;

use crate::arquivos::{gravar, raiz, resolver};
use crate::guardados::dono_do_contexto;
use crate::marca::{imagem_embutida, Marca, Marcas};
use crate::navegador::{Papel, Sessoes};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_IMAGEM: u64 = 5 * 1024 * 1024;
/// A letra encolhe até aqui antes de a ferramenta desistir do texto.
const LETRAS: [f64; 4] = [1.0, 0.88, 0.76, 0.66];
const CSP: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:";

enum Medida {
    Pontos(u32, u32),
    Milimetros(f64, f64),
}

const FORMATOS: [(&str, Medida); 8] = [
    ("post", Medida::Pontos(1080, 1080)),
    ("retrato", Medida::Pontos(1080, 1350)),
    ("story", Medida::Pontos(1080, 1920)),
    ("banner", Medida::Pontos(1200, 628)),
    ("capa", Medida::Pontos(1640, 624)),
    ("cartao", Medida::Milimetros(85.0, 55.0)),
    ("folheto", Medida::Milimetros(148.0, 210.0)),
    ("cartaz", Medida::Milimetros(210.0, 297.0)),
];

fn papel(formato: &str, pdf: bool) -> Option<Papel> {
    let (_, medida) = FORMATOS.iter().find(|(n, _)| *n == formato)?;
    let (largura, altura, escala) = match *medida {
        Medida::Pontos(l, a) => (l, a, 1.0),
        // Impresso sai a 300 pontos por polegada; o CSS conta 96.
        Medida::Milimetros(l, a) => {
            let px = |mm: f64| (mm * 96.0 / 25.4).round() as u32;
            (px(l), px(a), 300.0 / 96.0)
        }
    };
    Some(Papel {
        largura,
        altura,
        escala,
        pdf,
    })
}

struct Textos<'a> {
    titulo: &'a str,
    texto: &'a str,
    chamada: &'a str,
    contato: &'a str,
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const ESTILO: &str = r"
* { box-sizing: border-box; margin: 0; }
body { width: 100vw; height: 100vh; overflow: hidden; display: flex; flex-direction: column;
  background: var(--marca-fundo); color: var(--marca-texto);
  font: calc(var(--letra) * 5vmin)/1.35 var(--marca-letra-texto), sans-serif; }
h1 { font: 700 calc(var(--letra) * 9vmin)/1.1 var(--marca-letra-titulo), serif; text-wrap: balance; }
p { white-space: pre-line; }
.parte { display: flex; flex-direction: column; align-items: flex-start; justify-content: center; gap: 3.5vmin; padding: 7vmin; }
.cor { background: var(--marca-primaria); color: var(--marca-sobre-primaria); }
.resto { flex: 1; }
.chamada { font-weight: 700; padding: 1.8vmin 4vmin; border-radius: 1.5vmin; background: var(--marca-primaria); color: var(--marca-sobre-primaria); }
.cor .chamada { background: var(--marca-sobre-primaria); color: var(--marca-primaria); }
.contato { font-size: .8em; }
.logo { max-width: 40vmin; max-height: 14vmin; padding: 1.5vmin; background: var(--marca-fundo); border-radius: 1vmin; }
.centro { align-items: center; text-align: center; }
.foto { flex: 1; min-height: 25vh; width: 100%; object-fit: cover; }";

fn montar(m: &Marca, t: &Textos, modelo: &str, foto: Option<&str>, letra: f64) -> String {
    let bloco = |tag: &str, classe: &str, s: &str| {
        if s.is_empty() {
            return String::new();
        }
        format!("<{tag} class=\"{classe}\">{}</{tag}>", escapar(s))
    };
    let titulo = bloco("h1", "titulo", t.titulo);
    let resto = [
        bloco("p", "texto", t.texto),
        bloco("p", "chamada", t.chamada),
        bloco("p", "contato", t.contato),
        m.logotipo.as_ref().map_or(String::new(), |l| {
            format!("<img class=\"logo\" src=\"{l}\" alt=\"logotipo\">")
        }),
    ]
    .concat();
    let corpo = match (foto, modelo) {
        (Some(f), _) => format!(
            "<img class=\"foto\" src=\"{f}\" alt=\"foto\"><div class=\"parte cor\">{titulo}{resto}</div>"
        ),
        (None, "centro") => {
            format!("<div class=\"parte cor resto centro\">{titulo}{resto}</div>")
        }
        (None, _) if titulo.is_empty() || resto.is_empty() => {
            format!("<div class=\"parte cor resto\">{titulo}{resto}</div>")
        }
        (None, _) => format!(
            "<div class=\"parte cor resto\">{titulo}</div><div class=\"parte resto\">{resto}</div>"
        ),
    };
    format!(
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\">{}</head><body>{corpo}</body></html>",
        cabeca(m, &format!(":root {{ --letra: {letra}; }}{ESTILO}"))
    )
}

fn cabeca(m: &Marca, estilo: &str) -> String {
    format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{CSP}\"><style>{}{estilo}</style>",
        m.css()
    )
}

/// A página da pessoa com a marca, o logotipo e as imagens do espaço de trabalho embutidos.
fn preparar(html: &str, m: &Marca, raiz: &Path) -> Result<String, ErroFerramenta> {
    static CABECA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)<head(\s[^>]*)?>").expect("padrão fixo"));
    static IMAGEM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)(<img\s[^>]*?\bsrc\s*=\s*)["']([^"']+)["']"#).expect("padrão fixo")
    });
    let html = html.replace("{{logotipo}}", m.logotipo.as_deref().unwrap_or_default());
    let mut erro = None;
    let html = IMAGEM.replace_all(&html, |c: &Captures| {
        if c[2].starts_with("data:") {
            return c[0].to_string();
        }
        match resolver(raiz, &c[2]).and_then(|p| imagem_embutida(&p, MAX_IMAGEM)) {
            Ok(uri) => format!("{}\"{uri}\"", &c[1]),
            Err(e) => {
                erro.get_or_insert(e);
                String::new()
            }
        }
    });
    if let Some(e) = erro {
        return Err(e);
    }
    let nossa = cabeca(m, "");
    Ok(match CABECA.find(&html) {
        Some(h) => format!("{}{nossa}{}", &html[..h.end()], &html[h.end()..]),
        None => format!("<!doctype html><head>{nossa}</head>{html}"),
    })
}

pub fn ferramenta(sessoes: Arc<Sessoes>, marcas: Marcas) -> Arc<dyn Ferramenta> {
    let formatos: Vec<&str> = FORMATOS.iter().map(|(n, _)| *n).collect();
    let texto = |max: u32| json!({"type": "string", "maxLength": max});
    let mut perfil = Perfil::novo(
        "arte.criar",
        "Cria uma arte pronta (post, story, banner, cartão, folheto, cartaz) no tamanho exato, com as cores, letras e logotipo da marca guardada. Confere texto cortado e contraste antes de gravar. Para um desenho próprio, passe html, com as variáveis var(--marca-...) e {{logotipo}}.",
        json!({
            "type": "object",
            "properties": {
                "formato": {"enum": formatos, "description": "post 1080x1080, retrato 1080x1350, story 1080x1920, banner 1200x628, capa 1640x624, cartao 85x55 mm, folheto A5, cartaz A4"},
                "caminho": {"type": "string", "pattern": r"\.(png|pdf)$", "description": "arquivo a criar; pdf para imprimir"},
                "titulo": texto(200),
                "texto": texto(2000),
                "chamada": texto(100),
                "contato": texto(300),
                "imagem": {"type": "string", "minLength": 1, "description": "foto do espaço de trabalho (png, jpeg ou svg, até 5 MB)"},
                "modelo": {"enum": ["faixa", "centro"], "description": "sem foto: título numa faixa de cor (padrão) ou tudo no centro"},
                "html": {"type": "string", "minLength": 1, "description": "página do espaço de trabalho, no lugar dos textos"},
                "marca": {"type": "string", "description": "só quando há mais de uma marca"}
            },
            "required": ["formato", "caminho"],
            "additionalProperties": false
        }),
        Efeito::EscritaLocal,
    );
    perfil.tempo_limite = Duration::from_secs(120);
    Arc::new(Arte {
        perfil,
        sessoes,
        marcas,
    })
}

struct Arte {
    perfil: Perfil,
    sessoes: Arc<Sessoes>,
    marcas: Marcas,
}

#[async_trait]
impl Ferramenta for Arte {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let caminho = a["caminho"].as_str().unwrap_or_default();
        let destino = resolver(&raiz, caminho)?;
        let pdf = caminho.ends_with(".pdf");
        let papel = papel(a["formato"].as_str().unwrap_or_default(), pdf)
            .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("formato desconhecido".into()))?;
        let (nome, marca) = self
            .marcas
            .escolher(&dono_do_contexto(ctx), a["marca"].as_str())?;

        let campo = |c: &str| a[c].as_str().unwrap_or_default().trim();
        let textos = Textos {
            titulo: campo("titulo"),
            texto: campo("texto"),
            chamada: campo("chamada"),
            contato: campo("contato"),
        };
        let vazia = [textos.titulo, textos.texto, textos.chamada, textos.contato]
            .iter()
            .all(|t| t.is_empty());
        let paginas: Vec<String> = match a["html"].as_str() {
            Some(_) if !vazia || a["imagem"].is_string() => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "use html ou os textos e a imagem, não os dois".into(),
                ))
            }
            Some(h) => {
                let texto = std::fs::read_to_string(resolver(&raiz, h)?)
                    .map_err(|e| ErroFerramenta::falhou(format!("{h}: {e}")))?;
                vec![preparar(&texto, &marca, &raiz)?]
            }
            None if vazia => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "diga ao menos o titulo ou o texto da arte".into(),
                ))
            }
            None => {
                let foto = match a["imagem"].as_str() {
                    Some(i) => Some(imagem_embutida(&resolver(&raiz, i)?, MAX_IMAGEM)?),
                    None => None,
                };
                let modelo = a["modelo"].as_str().unwrap_or("faixa");
                LETRAS
                    .iter()
                    .map(|l| montar(&marca, &textos, modelo, foto.as_deref(), *l))
                    .collect()
            }
        };

        let mut cortes = Vec::new();
        for pagina in &paginas {
            let d = self.sessoes.desenhar(pagina, &papel).await?;
            if !d.falhas.is_empty() {
                return Err(ErroFerramenta::falhou(format!(
                    "a arte não foi gravada: {}",
                    d.falhas.join("; ")
                )));
            }
            if !d.cortes.is_empty() {
                cortes = d.cortes;
                continue;
            }
            crate::pontos::guardar_antes(&ctx.id_execucao, &raiz, &destino);
            std::fs::create_dir_all(destino.parent().unwrap_or(&raiz))
                .and_then(|()| gravar(&destino, &d.bytes))
                .map_err(|e| ErroFerramenta::falhou(format!("{caminho}: {e}")))?;
            let px = |v: u32| (f64::from(v) * papel.escala).round() as u32;
            let (l, h) = (px(papel.largura), px(papel.altura));
            let mut s = format!("arte gravada em {caminho}, com a marca {nome}");
            for aviso in &d.avisos {
                s.push_str(&format!("\nATENÇÃO: {aviso}"));
            }
            let mut saida = Saida::texto(s).com_dados(json!({
                "caminho": caminho, "largura": l, "altura": h, "marca": nome, "avisos": d.avisos,
            }));
            if !pdf {
                saida.partes.push(Parte::Imagem {
                    mime: "image/png".into(),
                    base64: base64::engine::general_purpose::STANDARD.encode(&d.bytes),
                });
            }
            return Ok(saida);
        }
        Err(ErroFerramenta::falhou(format!(
            "o texto não cabe neste formato: {}. Encurte ou escolha um formato maior",
            cortes.join("; ")
        )))
    }
}
