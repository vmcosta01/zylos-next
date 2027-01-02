//! `documentos.criar_apresentacao` (F94.4): um .pptx a partir de uma lista de slides, sem o
//! PowerPoint, com a imagem de cada slide para quem pediu conferir.
//!
//! Quem monta e desenha é uma peça do DeckCraft (da storytold), dentro do sandbox. Ela mede cada
//! texto: o que não coube volta como aviso.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use crate::plugins_wasm::{chamar_grande, Pacote};
use crate::word_pdf::fontes_do_computador;
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

pub(crate) static PECA: Pacote = Pacote::grande(
    "slides",
    include_bytes!("../../zylos-sandbox/tests/plugins/craft-slides.wasm"),
);

const MAX_IMAGEM: u64 = 20 * 1024 * 1024;
const MAX_SLIDES: usize = 60;
/// Está em todo Windows e Mac; no Linux, a Liberation Sans tem as mesmas medidas.
const FONTE: &str = "Arial";
/// O nome que quem pede usa e o do tema na peça.
const TEMAS: [(&str, &str); 6] = [
    ("claro", "DeckCraft"),
    ("azul", "Harbor"),
    ("laranja", "Ember"),
    ("verde", "Meadow"),
    ("escuro", "Nocturne"),
    ("cinza", "Paper"),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pedido {
    arquivo: String,
    #[serde(default)]
    titulo: String,
    tema: Option<String>,
    /// Vão como vieram para a peça, que confere cada campo; só a imagem é lida aqui.
    slides: Vec<Value>,
}

#[derive(Deserialize)]
struct Resposta {
    slides: usize,
    avisos: Vec<Aviso>,
    imagens: Vec<String>,
    pptx_b64: String,
}

/// Um texto maior que o lugar dele.
#[derive(Deserialize)]
struct Aviso {
    slide: usize,
    vezes: f64,
    comeco: String,
}

/// F107.4: o que decidir antes de montar os slides. Adaptado de hugohe3/ppt-master (MIT).
const GUIA: &str = include_str!("apresentacao_guia.md");

/// O pedido fala de uma apresentação a fazer?
fn pede_slides(pedido: &str) -> bool {
    let pedido = pedido.to_lowercase();
    ["slide", "pptx", "powerpoint", "power point"]
        .iter()
        .any(|t| pedido.contains(t))
        || ["apresentação", "apresentacao"].iter().any(|t| {
            pedido.split(t).skip(1).any(|depois| {
                // "apresentação da defesa" e "apresentação de documentos" são atos, não slides.
                ![
                    "da defesa",
                    "de defesa",
                    "de document",
                    "dos document",
                    "da contesta",
                ]
                .iter()
                .any(|ato| depois.trim_start().starts_with(ato))
            })
        })
}

pub struct CriarApresentacao {
    perfil: Perfil,
}

impl CriarApresentacao {
    pub fn nova() -> Self {
        let texto = |d: &str| json!({"type": "string", "description": d});
        let temas: Vec<&str> = TEMAS.iter().map(|(nome, _)| *nome).collect();
        let esquema = json!({
            "type": "object",
            "properties": {
                "arquivo": texto("Caminho relativo do .pptx a gravar"),
                "titulo": texto("Título do arquivo, nas propriedades"),
                "tema": {"type": "string", "enum": temas, "description": "Cores; sem ele, claro"},
                "slides": {
                    "type": "array", "minItems": 1, "maxItems": MAX_SLIDES,
                    "items": {
                        "type": "object",
                        "properties": {
                            "tipo": {
                                "type": "string", "enum": ["capa", "secao", "conteudo"],
                                "description": "Sem ele, conteudo"
                            },
                            "titulo": texto("Título do slide"),
                            "texto": texto("Uma linha por tópico, até uns 6; tabulação no começo \
                                da linha faz subtópico. Na capa, o subtítulo"),
                            "texto2": texto("Segunda coluna de tópicos"),
                            "notas": texto("Anotações de quem apresenta; não aparecem no slide"),
                            "tabela": {
                                "type": "array",
                                "description": "Linhas de células; a primeira é o cabeçalho",
                                "items": {"type": "array", "items": {"type": "string"}}
                            },
                            "grafico": {
                                "type": "object",
                                "properties": {
                                    "tipo": {
                                        "type": "string",
                                        "enum": ["colunas", "barras", "linhas", "pizza"]
                                    },
                                    "titulo": texto("Título do gráfico"),
                                    "categorias": {"type": "array", "items": {"type": "string"}},
                                    "series": {
                                        "type": "array", "minItems": 1,
                                        "items": {
                                            "type": "object",
                                            "properties": {
                                                "nome": {"type": "string"},
                                                "valores": {
                                                    "type": "array", "items": {"type": "number"},
                                                    "description": "Um por categoria"
                                                }
                                            },
                                            "required": ["nome", "valores"],
                                            "additionalProperties": false
                                        }
                                    }
                                },
                                "required": ["tipo", "categorias", "series"],
                                "additionalProperties": false
                            },
                            "imagem": {
                                "type": "object",
                                "properties": {
                                    "arquivo": texto("Caminho relativo do PNG ou JPEG"),
                                    "descricao": texto("O que ela mostra, para quem não a vê")
                                },
                                "required": ["arquivo", "descricao"],
                                "additionalProperties": false
                            }
                        },
                        "additionalProperties": false
                    }
                }
            },
            "required": ["arquivo", "slides"],
            "additionalProperties": false
        });
        let mut perfil = Perfil::novo(
            "documentos.criar_apresentacao",
            "Cria uma apresentação .pptx (PowerPoint, LibreOffice, Google) e devolve a imagem de \
             cada slide para conferir. Cada slide leva título, tópicos e, se preciso, uma tabela, \
             um gráfico ou uma imagem; com tópicos, ela fica na metade da direita. Avisa quando \
             um texto não cabe: divida ou encurte, e chame de novo.",
            esquema,
            Efeito::EscritaLocal,
        );
        perfil.tempo_limite = Duration::from_secs(600);
        CriarApresentacao { perfil }
    }
}

impl Default for CriarApresentacao {
    fn default() -> Self {
        Self::nova()
    }
}

#[async_trait]
impl Ferramenta for CriarApresentacao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pedido: Pedido = serde_json::from_value(a).map_err(|e| invalido(e.to_string()))?;
        criar(pedido, &arquivos::raiz(ctx)?, &ctx.cancelar).await
    }

    async fn ao_iniciar(&self, pedido: &str, _ctx: &Contexto) -> Option<String> {
        pede_slides(pedido).then(|| GUIA.to_string())
    }
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

async fn criar(
    pedido: Pedido,
    raiz: &Path,
    cancelar: &CancellationToken,
) -> Result<Saida, ErroFerramenta> {
    let destino = arquivos::resolver(raiz, &pedido.arquivo)?;
    if destino.extension().and_then(|e| e.to_str()) != Some("pptx") {
        return Err(invalido("o arquivo precisa terminar em .pptx"));
    }
    if pedido.slides.len() > MAX_SLIDES {
        return Err(invalido(format!("são até {MAX_SLIDES} slides por arquivo")));
    }
    let tema = pedido.tema.as_deref().unwrap_or(TEMAS[0].0);
    let Some((_, tema)) = TEMAS.iter().find(|(nome, _)| *nome == tema) else {
        return Err(invalido(format!("não há o tema {tema:?}")));
    };
    let mut slides = pedido.slides;
    for (i, s) in slides.iter_mut().enumerate() {
        if let Some(imagem) = s.get_mut("imagem").filter(|v| !v.is_null()) {
            *imagem =
                ler_imagem(raiz, imagem).map_err(|e| invalido(format!("slide {}: {e}", i + 1)))?;
        }
    }
    let fontes = tokio::task::spawn_blocking(|| fontes_do_computador(&[FONTE]))
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
    let entrada = json!({
        "slides": slides, "titulo": pedido.titulo, "tema": tema, "fonte": FONTE,
        "fontes_b64": fontes, "escala": 1.0, "pptx": true,
    });
    let r: Resposta = serde_json::from_value(chamar_grande(&PECA, &entrada, cancelar).await?)
        .map_err(|e| ErroFerramenta::falhou(format!("a peça de slides: {e}")))?;
    let falhou = |e: std::io::Error| ErroFerramenta::falhou(format!("{}: {e}", pedido.arquivo));
    let pptx = STANDARD
        .decode(&r.pptx_b64)
        .map_err(|e| ErroFerramenta::falhou(format!("a peça de slides: {e}")))?;
    if let Some(pai) = destino.parent() {
        std::fs::create_dir_all(pai).map_err(falhou)?;
    }
    arquivos::gravar(&destino, &pptx).map_err(falhou)?;
    Ok(relato(r, &pedido.arquivo))
}

/// Troca o caminho da imagem pelo conteúdo dela.
fn ler_imagem(raiz: &Path, imagem: &Value) -> Result<Value, String> {
    let nome = imagem["arquivo"]
        .as_str()
        .ok_or("a imagem precisa de arquivo")?;
    let caminho = arquivos::resolver(raiz, nome).map_err(|e| e.to_string())?;
    let falhou = |e: std::io::Error| format!("{nome}: {e}");
    if std::fs::metadata(&caminho).map_err(falhou)?.len() > MAX_IMAGEM {
        return Err(format!("{nome} passa de 20 MB"));
    }
    let bytes = std::fs::read(&caminho).map_err(falhou)?;
    if !bytes.starts_with(b"\x89PNG") && !bytes.starts_with(b"\xFF\xD8") {
        return Err(format!("{nome} não é PNG nem JPEG"));
    }
    Ok(json!({"b64": STANDARD.encode(bytes), "descricao": imagem["descricao"]}))
}

fn relato(r: Resposta, arquivo: &str) -> Saida {
    let mut texto = format!("Gravei {arquivo}, com {} slide(s).", r.slides);
    if !r.avisos.is_empty() {
        texto.push_str(" Não coube no lugar, e o texto sai cortado ou por cima de outro:");
        for a in &r.avisos {
            texto.push_str(&format!(
                "\n- slide {}: {:?} precisa de {} vezes o espaço",
                a.slide, a.comeco, a.vezes
            ));
        }
    }
    let cortados: BTreeSet<usize> = r.avisos.iter().map(|a| a.slide).collect();
    let mut saida = Saida::texto(texto).com_dados(json!({
        "arquivo": arquivo, "slides": r.slides, "nao_couberam": cortados,
    }));
    saida
        .partes
        .extend(r.imagens.into_iter().map(|base64| Parte::Imagem {
            mime: "image/png".into(),
            base64,
        }));
    saida
}

#[cfg(all(test, feature = "memoria"))]
mod testes {
    use super::*;

    async fn pedir(d: &tempfile::TempDir, p: Value) -> Result<Saida, String> {
        let pedido = serde_json::from_value(p).unwrap();
        criar(
            pedido,
            &d.path().canonicalize().unwrap(),
            &CancellationToken::new(),
        )
        .await
        .map_err(|e| e.to_string())
    }

    fn texto(s: &Saida) -> String {
        match &s.partes[0] {
            Parte::Texto { texto } => texto.clone(),
            outra => panic!("{outra:?}"),
        }
    }

    #[tokio::test]
    async fn o_guia_chega_so_a_quem_pede_slides() {
        let f = CriarApresentacao::nova();
        let ctx = Contexto::default();
        for sim in [
            "Faça 5 slides sobre o piloto",
            "Monte uma apresentação para a diretoria",
        ] {
            assert!(f.ao_iniciar(sim, &ctx).await.is_some(), "{sim}");
        }
        for nao in ["Prazo para apresentação da defesa", "Resuma o contrato"] {
            assert!(f.ao_iniciar(nao, &ctx).await.is_none(), "{nao}");
        }
    }

    #[tokio::test]
    async fn slides_com_tabela_grafico_e_imagem() {
        let d = tempfile::tempdir().unwrap();
        let mut png = Vec::new();
        let mut e = png::Encoder::new(&mut png, 40, 20);
        e.set_color(png::ColorType::Grayscale);
        e.write_header()
            .unwrap()
            .write_image_data(&[90; 800])
            .unwrap();
        std::fs::write(d.path().join("foto.png"), png).unwrap();
        let s = pedir(
            &d,
            json!({
                "arquivo": "saida/a.pptx", "titulo": "Balanço", "tema": "azul",
                "slides": [
                    {"tipo": "capa", "titulo": "Ações de 2026", "texto": "Reunião de janeiro"},
                    {"titulo": "Tópicos", "texto": "Prazos\n\tcontestação\nCustas", "notas": "falar"},
                    {"titulo": "Quadro", "tabela": [["Vara", "Ações"], ["1ª", "12"]]},
                    {"titulo": "Por mês", "texto": "Subiu", "grafico": {
                        "tipo": "colunas", "categorias": ["jan", "fev"],
                        "series": [{"nome": "Ações", "valores": [3, 5]}]
                    }},
                    {"titulo": "Foto", "imagem": {"arquivo": "foto.png", "descricao": "Fachada"}}
                ]
            }),
        )
        .await
        .unwrap();
        assert_eq!(texto(&s), "Gravei saida/a.pptx, com 5 slide(s).");
        assert_eq!(s.partes.len(), 6);
        let bytes = std::fs::read(d.path().join("saida/a.pptx")).unwrap();
        let lido = zylos_rag::formatos::ler("a.pptx", &bytes).unwrap();
        for trecho in ["Ações de 2026", "contestação", "1ª", "Reunião"] {
            assert!(lido.contains(trecho), "{trecho}: {lido}");
        }
        assert!(!lido.contains("Click"), "{lido}");
    }

    #[tokio::test]
    async fn texto_que_nao_cabe_vira_aviso() {
        let d = tempfile::tempdir().unwrap();
        let longo =
            "Um tópico comprido demais para caber junto com os outros no slide\n".repeat(20);
        let linhas = vec![["Parcela", "Valor"]; 40];
        let s = pedir(
            &d,
            json!({"arquivo": "a.pptx", "slides": [
                {"titulo": "Curto", "texto": "cabe"},
                {"titulo": "Longo", "texto": longo},
                {"titulo": "Tabela", "tabela": linhas}
            ]}),
        )
        .await
        .unwrap();
        assert_eq!(s.dados.as_ref().unwrap()["nao_couberam"], json!([2, 3]));
        assert!(texto(&s).contains("slide 2: \"Um tópico"), "{}", texto(&s));
    }

    #[tokio::test]
    async fn pedido_errado_diz_o_slide_e_nao_grava() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("nota.txt"), "oi").unwrap();
        let grafico = json!({"tipo": "linhas", "categorias": ["a", "b"],
            "series": [{"nome": "x", "valores": [1]}]});
        for (slide, motivo) in [
            (
                json!({"titulo": "t", "grafico": grafico}),
                "um valor por categoria",
            ),
            (json!({"titulo": "t", "cor": "azul"}), "cor"),
            (
                json!({"imagem": {"arquivo": "nota.txt", "descricao": "n"}}),
                "não é PNG nem JPEG",
            ),
        ] {
            let p = json!({"arquivo": "a.pptx", "slides": [slide]});
            let e = pedir(&d, p).await.unwrap_err();
            assert!(e.contains(motivo), "{e}");
        }
        assert!(!d.path().join("a.pptx").exists());
    }
}
