//! `marca.conferir_post` (93.22): a legenda e o roteiro conferidos antes de publicar, e os mesmos
//! avisos no pedido de aprovação. Só avisa: quem decide é a pessoa.

use std::sync::{Arc, LazyLock};

use async_trait::async_trait;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};

use crate::guardados::dono_do_contexto;
use crate::marca::Marcas;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// O que aparece da legenda antes do "mais".
const CORTE: usize = 125;
const MAX_LEGENDA: usize = 2200;
/// Limite do Instagram desde 18/12/2025.
const MAX_HASHTAGS: usize = 5;
const MAX_ALERTAS: usize = 8;
const MAX_ABERTURA: f64 = 3.0;
const MAX_TRECHO: f64 = 6.0;
const PALAVRAS_POR_MINUTO: u32 = 150;

const GENERICAS: &[&str] = &["#viral", "#fyp", "#explorar", "#foryou", "#reels"];
const PREAMBULOS: &[&str] = &[
    "fala galera",
    "fala, galera",
    "oi pessoal",
    "oi, pessoal",
    "no vídeo de hoje",
    "hoje eu vou falar",
];

fn regex(r: &str) -> Regex {
    Regex::new(r).expect("regex fixa")
}

static PALAVRA: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?:R\$ ?)?[\p{L}\p{N}]+(?:[-'’.,][\p{L}\p{N}]+)*"));
static HASHTAG: LazyLock<Regex> = LazyLock::new(|| regex(r"#[\p{L}\p{N}_]+"));
static ENDERECO: LazyLock<Regex> = LazyLock::new(|| regex(r"(?i)\b(?:https?://|www\.)\S+"));
static PEDIDOS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    [
        (
            "comentar",
            r"\b(?:comente|comenta|deixe? (?:um|seu) comentário)\b",
        ),
        (
            "salvar",
            r"\b(?:salve|salva) (?:es[st]e|es[st]a|o|a|para|pra)\b",
        ),
        ("compartilhar", r"\b(?:compartilhe|compartilha)\b"),
        (
            "seguir",
            r"\b(?:siga|me segue|segue (?:a gente|o perfil))\b",
        ),
        ("abrir o link da bio", r"\blink (?:na|da) bio\b"),
        (
            "chamar no direct",
            r"\b(?:chame|chama|mande|manda)\b.{0,30}\bdirect\b",
        ),
        (
            "marcar alguém",
            r"\bmar(?:que|ca) (?:um|uma|alguém|quem|aquel[ea]|seu|sua)\b",
        ),
    ]
    .map(|(nome, r)| (nome, regex(&format!("(?i){r}"))))
    .into()
});

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Trecho {
    pub inicio: f64,
    pub segundos: f64,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Roteiro {
    pub segundos: f64,
    pub trechos: Vec<Trecho>,
    pub avisos: Vec<String>,
}

/// Os avisos de uma legenda do Instagram. `corte` é o que aparece antes do "mais".
pub fn conferir_legenda(texto: &str, corte: usize) -> Vec<String> {
    let mut avisos = Vec::new();
    let primeira = texto.lines().next().unwrap_or_default().trim();
    if primeira.is_empty() {
        avisos.push("A primeira linha está vazia.".into());
    } else if primeira.starts_with(['#', '@']) {
        avisos.push("A primeira linha começa com # ou @, e é ela que prende a atenção.".into());
    }
    let letras = primeira.chars().count();
    if letras > corte {
        let visto: String = primeira.chars().take(corte).collect();
        avisos.push(format!(
            "A primeira linha tem {letras} caracteres; antes do \"mais\" só aparece: \"{visto}…\""
        ));
    }
    // O `#` de um endereço não é hashtag.
    let sem_endereco = ENDERECO.replace_all(texto, "");
    let hashtags: Vec<&str> = HASHTAG
        .find_iter(&sem_endereco)
        .map(|m| m.as_str())
        .collect();
    if hashtags.len() > MAX_HASHTAGS {
        avisos.push(format!(
            "São {} hashtags, e o Instagram aceita até {MAX_HASHTAGS}.",
            hashtags.len()
        ));
    }
    let genericas: Vec<&str> = hashtags
        .into_iter()
        .filter(|h| GENERICAS.contains(&h.to_lowercase().as_str()))
        .collect();
    if !genericas.is_empty() {
        avisos.push(format!(
            "Hashtag genérica não ajuda a achar o post: {}.",
            genericas.join(", ")
        ));
    }
    if ENDERECO.is_match(texto) {
        avisos.push("O endereço de internet no texto não vira link na legenda.".into());
    }
    let pedidos: Vec<&str> = PEDIDOS
        .iter()
        .filter(|(_, r)| r.is_match(texto))
        .map(|(nome, _)| *nome)
        .collect();
    if pedidos.len() > 1 {
        avisos.push(format!(
            "Há {} pedidos diferentes ({}); um só funciona melhor.",
            pedidos.len(),
            pedidos.join(", ")
        ));
    }
    let total = texto.chars().count();
    if total > MAX_LEGENDA {
        avisos.push(format!(
            "O texto tem {total} caracteres, e o Instagram aceita {MAX_LEGENDA}."
        ));
    }
    avisos
}

/// Número, valor ou nome próprio (maiúscula fora do começo de frase).
fn tem_algo_concreto(texto: &str) -> bool {
    let palavras: Vec<&str> = texto.split_whitespace().collect();
    texto.chars().any(char::is_numeric)
        || palavras
            .windows(2)
            .any(|p| !p[0].ends_with(['.', '!', '?', ':']) && p[1].starts_with(char::is_uppercase))
}

/// Cada linha não vazia é um trecho falado, com o tempo tirado do número de palavras.
pub fn conferir_roteiro(texto: &str, palavras_por_minuto: u32) -> Roteiro {
    let por_palavra = 60.0 / f64::from(palavras_por_minuto.max(1));
    let mut inicio = 0.0;
    let trechos: Vec<Trecho> = texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let segundos = PALAVRA.find_iter(l).count() as f64 * por_palavra;
            let t = Trecho {
                inicio,
                segundos,
                texto: l.into(),
            };
            inicio += segundos;
            t
        })
        .collect();
    let mut avisos = Vec::new();
    if let Some(abertura) = trechos.first() {
        if abertura.segundos > MAX_ABERTURA {
            avisos.push(format!(
                "A abertura leva {:.1} s; o ideal é até {MAX_ABERTURA:.0} s.",
                abertura.segundos
            ));
        }
        let minusculo = abertura.texto.to_lowercase();
        if let Some(p) = PREAMBULOS.iter().find(|p| minusculo.contains(**p)) {
            avisos.push(format!("A abertura gasta tempo com \"{p}\"."));
        }
        if !tem_algo_concreto(&abertura.texto) {
            avisos.push("A abertura não traz nada concreto: número, valor ou nome.".into());
        }
    }
    for (i, t) in trechos.iter().enumerate() {
        if t.segundos > MAX_TRECHO {
            avisos.push(format!(
                "O trecho {} leva {:.1} s sem mudar a cena; o ideal é até {MAX_TRECHO:.0} s.",
                i + 1,
                t.segundos
            ));
        }
    }
    Roteiro {
        segundos: inicio,
        trechos,
        avisos,
    }
}

/// O alerta da OAB, ou vazio.
pub fn avisos_da_oab(texto: &str) -> String {
    let achados = zylos_juridico::publicidade::conferir(texto);
    if achados.is_empty() {
        return String::new();
    }
    let mut s = String::from("Alerta da OAB (Provimento 205/2021; você decide):");
    for a in achados.iter().take(MAX_ALERTAS) {
        s.push_str(&format!(
            "\n- \"{}\": {} ({})",
            a.trecho, a.motivo, a.artigo
        ));
    }
    if achados.len() > MAX_ALERTAS {
        s.push_str(&format!("\n- e mais {}", achados.len() - MAX_ALERTAS));
    }
    s
}

fn com_titulo(titulo: &str, avisos: &[String]) -> String {
    if avisos.is_empty() {
        return String::new();
    }
    format!("{titulo}\n- {}", avisos.join("\n- "))
}

/// O texto que uma chamada de publicação vai pôr no ar, com os avisos dele. `advocacia` só é
/// consultada quando a chamada publica alguma coisa.
pub fn avisos_da_publicacao(
    nome: &str,
    a: &Value,
    advocacia: impl FnOnce() -> bool,
) -> Option<String> {
    let (texto, titulo) = match nome {
        "meta.publicar" if a["rede"] == "instagram" => (a["texto"].as_str(), "Avisos do texto:"),
        "meta.publicar" | "meta.responder" => (a["texto"].as_str(), ""),
        // O Buffer não diz em palavras para que rede é o canal.
        n if n.starts_with("mcp.buffer.") => (campo_text(a), "Se for para o Instagram:"),
        _ => return None,
    };
    let texto = texto.filter(|t| !t.trim().is_empty())?;
    let mut partes = Vec::new();
    if !titulo.is_empty() {
        partes.push(com_titulo(titulo, &conferir_legenda(texto, CORTE)));
    }
    if advocacia() {
        partes.push(avisos_da_oab(texto));
    }
    partes.retain(|p| !p.is_empty());
    (!partes.is_empty()).then(|| partes.join("\n"))
}

/// O primeiro campo `text`, em qualquer nível.
fn campo_text(v: &Value) -> Option<&str> {
    match v {
        Value::Object(o) => o
            .get("text")
            .and_then(Value::as_str)
            .or_else(|| o.values().find_map(campo_text)),
        Value::Array(l) => l.iter().find_map(campo_text),
        _ => None,
    }
}

struct Conferir {
    perfil: Perfil,
    marcas: Marcas,
}

pub fn ferramenta(marcas: &Marcas) -> Arc<dyn Ferramenta> {
    Arc::new(Conferir {
        perfil: Perfil::novo(
            "marca.conferir_post",
            "Confere a legenda ou o roteiro falado de um post do Instagram antes de mostrar à \
             pessoa: primeira linha, hashtags, pedidos, tamanho, tempo de fala e abertura. Só \
             avisa; não mede se o post vai dar certo.",
            json!({
                "type": "object",
                "properties": {
                    "tipo": {"type": "string", "enum": ["legenda", "roteiro"], "description": "no roteiro, cada linha é um trecho falado"},
                    "texto": {"type": "string", "minLength": 1, "maxLength": 20000},
                    "palavras_por_minuto": {"type": "integer", "minimum": 100, "maximum": 220, "default": PALAVRAS_POR_MINUTO},
                    "corte": {"type": "integer", "minimum": 20, "maximum": 300, "default": CORTE, "description": "letras da legenda que aparecem antes do \"mais\""},
                    "advocacia": {"type": "boolean", "description": "divulgação de advogado ou escritório; sem dizer, vale o que a marca guardada diz"}
                },
                "required": ["tipo", "texto"],
                "additionalProperties": false
            }),
            Efeito::Leitura,
        ),
        marcas: marcas.clone(),
    })
}

#[async_trait]
impl Ferramenta for Conferir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let texto = a["texto"].as_str().unwrap_or_default();
        let advocacia = a["advocacia"]
            .as_bool()
            .unwrap_or_else(|| self.marcas.advocacia(&dono_do_contexto(ctx)));
        let mut partes = Vec::new();
        let dados = if a["tipo"] == "roteiro" {
            let ritmo = a["palavras_por_minuto"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(PALAVRAS_POR_MINUTO);
            let r = conferir_roteiro(texto, ritmo);
            let mut tempos = format!("Fala de {:.0} s:", r.segundos);
            for t in &r.trechos {
                tempos.push_str(&format!(
                    "\n{:.1} s a {:.1} s: {}",
                    t.inicio,
                    t.inicio + t.segundos,
                    t.texto
                ));
            }
            partes.push(tempos);
            partes.push(com_titulo("Avisos:", &r.avisos));
            json!(r)
        } else {
            let corte = a["corte"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(CORTE);
            let avisos = conferir_legenda(texto, corte);
            partes.push(com_titulo("Avisos:", &avisos));
            json!({ "avisos": avisos })
        };
        if advocacia {
            partes.push(avisos_da_oab(texto));
        }
        partes.retain(|p| !p.is_empty());
        if partes.is_empty() {
            partes.push("Nenhum aviso.".into());
        }
        partes
            .push("São só avisos: a pessoa decide, e nada aqui prevê o resultado do post.".into());
        Ok(Saida::texto(partes.join("\n\n")).com_dados(dados))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const LIMPO: &str =
        "3 pães que somem da vitrine até as 9h\n\nQual é o seu?\n#padaria #paofresco";

    fn um(texto: &str, parte: &str) {
        let v = conferir_legenda(texto, CORTE);
        assert!(v.len() == 1 && v[0].contains(parte), "{texto}: {v:?}");
    }

    #[test]
    fn legenda() {
        assert!(conferir_legenda(LIMPO, CORTE).is_empty());
        um("\nOi", "vazia");
        um("#padaria é aqui", "começa com #");
        um(&"é".repeat(126), "126 caracteres");
        um("Pão\n#a #b #c #d #e #f", "6 hashtags");
        um("Pão\n#Viral #padaria", "#Viral.");
        um("Pão em https://exemplo.com", "não vira link");
        um("Pão. Comente e salve este post", "comentar, salvar");
        um(&format!("Pão\n{}", "a".repeat(2200)), "2204 caracteres");
        um(
            "Pão em https://exemplo.com/#a\n#b #c #d #e #f",
            "não vira link",
        );
        // Palavras comuns que não são pedido.
        assert!(conferir_legenda("A receita segue abaixo. Comente aqui", CORTE).is_empty());
    }

    #[test]
    fn roteiro() {
        assert_eq!(PALAVRA.find_iter("cláusula").count(), 1);
        assert_eq!(PALAVRA.find_iter("custa R$ 18.000 guarda-roupa").count(), 3);
        // 150 por minuto são 0,4 s por palavra.
        let r = conferir_roteiro("Perdi 200 pães\n\nFoi o forno", 150);
        assert!((r.segundos - 2.4).abs() < 1e-9 && (r.trechos[1].inicio - 1.2).abs() < 1e-9);
        assert!(r.avisos.is_empty(), "{:?}", r.avisos);
        assert!(tem_algo_concreto("Aprendi com Maria") && !tem_algo_concreto("Pare. Olhe isto"));
        let ruim = format!(
            "Oi pessoal, tudo bem com vocês hoje por aí\n{}",
            "pão ".repeat(16)
        );
        assert_eq!(conferir_roteiro(&ruim, 150).avisos.len(), 4);
    }

    #[test]
    fn aprovacao() {
        let instagram = |t: &str| json!({"rede": "instagram", "texto": t});
        let aviso = |n: &str, a: Value, adv: bool| avisos_da_publicacao(n, &a, || adv);
        let oab = "Garanta seus direitos com 1 consulta";
        assert_eq!(aviso("meta.publicar", instagram(LIMPO), true), None);
        assert_eq!(aviso("meta.publicar", instagram(oab), false), None);
        assert!(aviso("meta.publicar", instagram(oab), true)
            .unwrap()
            .contains("Alerta da OAB"));
        assert!(aviso("meta.publicar", instagram("#a"), false)
            .unwrap()
            .contains("começa com"));
        assert_eq!(
            aviso(
                "meta.publicar",
                json!({"rede": "facebook", "texto": "#a"}),
                false
            ),
            None
        );
        assert_eq!(aviso("meta.responder", instagram("#a"), true), None);
        assert!(aviso("meta.responder", instagram(oab), true).is_some());
        let buffer = json!({"posts": [{"content": {"text": "#a"}}]});
        assert!(aviso("mcp.buffer.create_post", buffer.clone(), false)
            .unwrap()
            .contains("Se for para o Instagram"));
        assert_eq!(aviso("mcp.outro.create_post", buffer, true), None);
        assert_eq!(aviso("mcp.buffer.list_channels", json!({}), true), None);
    }

    #[tokio::test]
    async fn sem_advocacia_nao_fala_da_oab() {
        let d = tempfile::tempdir().unwrap();
        let f = ferramenta(&Marcas::nova(d.path().into()));
        let a = json!({"tipo": "legenda", "texto": "Garanta seus direitos"});
        let t = |a: Value| async {
            format!(
                "{:?}",
                f.executar(a, &Contexto::default()).await.unwrap().partes
            )
        };
        assert!(!t(a.clone()).await.contains("OAB"));
        let mut adv = a;
        adv["advocacia"] = json!(true);
        assert!(t(adv).await.contains("Alerta da OAB"));
    }
}
