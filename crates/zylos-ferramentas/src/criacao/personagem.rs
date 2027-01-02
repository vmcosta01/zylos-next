//! `personagem.criar` (F112): da ficha ao .glb com corpo, roupa, esqueleto e movimentos, conferido.

use std::path::Path;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_personagem::compara::{aproximar, comparar, Alvo, Nota};
use zylos_personagem::confere::{conferir, Laudo};
use zylos_personagem::{foto, glb, Especie, Ficha, Personagem};

use super::{arquivo_novo, falha_de_arquivo, invalido, mostrar, raiz};
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub struct Criar {
    perfil: Perfil,
}

impl Criar {
    pub fn nova() -> Self {
        let cor = json!({ "type": "array", "items": { "type": "number" }, "description": "Vermelho, verde e azul, de 0 a 1" });
        let mut perfil = Perfil::novo(
            "personagem.criar",
            "Cria uma pessoa ou um bicho de quatro patas em 3D para jogo, num .glb com esqueleto, \
             roupa e os movimentos parado, andar, correr e pular. Não precisa de programa \
             instalado. Confere buraco, roupa furada, pé no chão e tranco, e mostra uma foto. Com \
             `referencia`, mede a diferença para o desenho e acerta o que a ficha não disser. \
             Leia antes a skill `pecas-3d`.",
            json!({
                "type": "object",
                "properties": {
                    "modelo": { "type": "string", "description": "Arquivo .glb novo" },
                    "ficha": {
                        "type": "object",
                        "properties": {
                            "especie": { "enum": ["pessoa", "quadrupede"] },
                            "altura": { "type": "number", "description": "Metros, de 0.2 a 4" },
                            "cabecas": { "type": "number", "description": "Cabeças na altura, de 3 (desenho) a 8 (adulto realista)" },
                            "largura": { "type": "number", "description": "0 magro, 1 largo" },
                            "pele": cor,
                            "olhos": cor,
                            "cabelo": { "enum": ["careca", "curto", "medio", "longo"] },
                            "cor_cabelo": cor,
                            "cima": { "enum": ["nenhuma", "camiseta", "manga_longa"] },
                            "cor_cima": cor,
                            "listras_cima": cor,
                            "baixo": { "enum": ["nenhuma", "calca", "bermuda", "saia"] },
                            "cor_baixo": cor,
                            "listras_baixo": cor,
                            "cor_sapato": cor
                        },
                        "additionalProperties": false
                    },
                    "referencia": { "type": "string", "description": "Desenho .png ou .jpg de uma pessoa inteira, de frente, em pé e com fundo liso" },
                    "imagem": { "type": "string", "description": "Foto .png nova, se quiser guardar" }
                },
                "required": ["modelo"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        );
        perfil.tempo_limite = Duration::from_secs(5 * 60);
        Self { perfil }
    }
}

/// A ficha que valeu, com a diferença para o desenho antes e depois do ajuste.
struct Feito {
    ficha: Ficha,
    notas: Option<(Nota, Nota)>,
    laudo: Laudo,
    modelo: Vec<u8>,
    foto: Vec<u8>,
}

fn fazer(mut ficha: Ficha, pedidos: &[String], referencia: Option<&[u8]>) -> Result<Feito, String> {
    let mut notas = None;
    if let Some(bytes) = referencia {
        if ficha.especie != Especie::Pessoa {
            return Err(
                "`referencia` só serve para pessoa: no bicho, acerte a ficha pela foto".into(),
            );
        }
        let imagem =
            image::load_from_memory(bytes).map_err(|e| format!("não abri a `referencia`: {e}"))?;
        let alvo = Alvo::novo(&imagem.to_rgba8())?;
        let fixos: Vec<&str> = pedidos.iter().map(String::as_str).collect();
        let antes = comparar(&ficha, &alvo)?;
        ficha = aproximar(&ficha, &alvo, &fixos)?;
        notas = Some((antes, comparar(&ficha, &alvo)?));
    }
    let p = Personagem::criar(&ficha)?;
    let mut png = std::io::Cursor::new(Vec::new());
    foto::prancha(&p, 480)
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(Feito {
        notas,
        laudo: conferir(&p),
        modelo: glb::escrever(&p)?,
        foto: png.into_inner(),
        ficha,
    })
}

fn relato(f: &Feito, modelo: &str) -> String {
    let l = &f.laudo;
    let mut t = format!(
        "Pronto: {modelo}, com {} ossos, {} triângulos e os movimentos {}. Na foto: frente, lado, costas, andando, correndo e pulando.",
        l.ossos,
        l.triangulos,
        l.movimentos.join(", ")
    );
    if let Some((antes, depois)) = f.notas {
        let p = |x: f32| (x * 100.0).round();
        t += &format!(
            "\nParecido com o desenho: forma {}% (era {}%), cor {}% (era {}%). Ficha usada: {}",
            p(depois.forma),
            p(antes.forma),
            p(depois.cor),
            p(antes.cor),
            serde_json::to_string(&f.ficha).unwrap_or_default()
        );
    }
    if l.aprovado() {
        return t + "\nConferência: nenhum defeito.";
    }
    t += "\nConferência achou defeito. Mude a ficha e gere de novo com outro nome, ou conte à pessoa:";
    for d in &l.falhas {
        t += &format!("\n- {}: {} {}", d.onde, d.problema, d.como_resolver);
    }
    t
}

fn gravar(caminho: &Path, bytes: &[u8]) -> Result<(), ErroFerramenta> {
    std::fs::write(caminho, bytes).map_err(falha_de_arquivo)
}

#[async_trait]
impl Ferramenta for Criar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let nome = a["modelo"]
            .as_str()
            .ok_or_else(|| invalido("falta `modelo`"))?;
        let pedidos: Vec<String> = a["ficha"]
            .as_object()
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default();
        let ficha = match &a["ficha"] {
            Value::Null => Ficha::default(),
            f => serde_json::from_value(f.clone()).map_err(|e| invalido(format!("ficha: {e}")))?,
        };
        let referencia = a["referencia"]
            .as_str()
            .map(|r| {
                std::fs::read(arquivos::resolver(&raiz, r)?)
                    .map_err(|e| invalido(format!("não abri {r}: {e}")))
            })
            .transpose()?;
        let modelo = arquivo_novo(&raiz, nome, &["glb"])?;
        let imagem = a["imagem"]
            .as_str()
            .map(|i| arquivo_novo(&raiz, i, &["png"]))
            .transpose()?;
        let feito =
            tokio::task::spawn_blocking(move || fazer(ficha, &pedidos, referencia.as_deref()))
                .await
                .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
                .map_err(invalido)?;
        gravar(&modelo, &feito.modelo)?;
        if let Some(imagem) = imagem {
            gravar(&imagem, &feito.foto)?;
        }
        let dados = json!({ "modelo": a["modelo"], "imagem": a["imagem"], "ficha": feito.ficha, "conferencia": feito.laudo });
        let mut saida = Saida::texto(relato(&feito, nome)).com_dados(dados);
        mostrar(&mut saida, &feito.foto);
        Ok(saida)
    }
}
