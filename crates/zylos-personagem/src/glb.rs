//! Grava o personagem em glTF 2.0 binário, que Godot, Blender e navegador abrem direto.

use crate::conta::Vec3;
use crate::malha::{compactar, visiveis};
use crate::{Camada, Movimento, Personagem, Tinta};
use serde_json::{Value, json};

const F32: u32 = 5126;
const U32: u32 = 5125;
const U16: u32 = 5123;
const VERTICE: Option<u32> = Some(34962);
const INDICE: Option<u32> = Some(34963);

pub fn escrever(p: &Personagem) -> Result<Vec<u8>, String> {
    let mut b = Binario::default();
    let ossos = &p.corpo.ossos;
    if ossos.is_empty() || p.malhas.is_empty() {
        return Err("O personagem está sem ossos ou sem corpo, e não dá para gravar.".into());
    }

    let (mut primitivas, mut materiais, mut imagens) = (Vec::new(), Vec::new(), Vec::new());
    for malha in &p.malhas {
        let nome = nome(malha.camada);
        let n = malha.pontos.len();
        if [malha.normais.len(), malha.ossos.len(), malha.pesos.len()] != [n; 3]
            || malha.triangulos.iter().flatten().any(|&i| i as usize >= n)
            || malha
                .ossos
                .iter()
                .flatten()
                .any(|&o| usize::from(o) >= ossos.len())
        {
            return Err(format!(
                "A malha \"{nome}\" aponta para um ponto ou osso que não existe."
            ));
        }
        let (quais, triangulos) = compactar(
            &(0..n).collect::<Vec<_>>(),
            &visiveis(&p.corpo, malha),
            |i| *i,
        );
        if triangulos.is_empty() {
            continue;
        }
        let tres = |de: &[Vec3]| quais.iter().map(|&i| lista(de[i])).collect::<Vec<_>>();
        let mut primitiva = json!({
            "attributes": {
                "POSITION": b.reais(&tres(&malha.pontos), "VEC3", VERTICE, true)?,
                "NORMAL": b.reais(&tres(&malha.normais), "VEC3", VERTICE, false)?,
                "JOINTS_0": b.inteiros(quais.iter().flat_map(|&i| malha.ossos[i]).flat_map(u16::to_le_bytes), quais.len(), U16, "VEC4", VERTICE),
                "WEIGHTS_0": b.reais(&quais.iter().map(|&i| malha.pesos[i]).collect::<Vec<_>>(), "VEC4", VERTICE, false)?,
            },
            "indices": b.inteiros(triangulos.iter().flatten().flat_map(|i| i.to_le_bytes()), triangulos.len() * 3, U32, "SCALAR", INDICE),
            "material": materiais.len(),
        });
        let textura = match malha.cor.listras {
            Some(_) => {
                // Uma volta da figura por listra, contada na altura do corpo parado.
                let voltas = Tinta::LISTRAS / p.corpo.altura;
                let uv: Vec<[f32; 2]> = quais
                    .iter()
                    .map(|&i| [0.5, malha.pontos[i].y * voltas])
                    .collect();
                primitiva["attributes"]["TEXCOORD_0"] =
                    json!(b.reais(&uv, "VEC2", VERTICE, false)?);
                let vista = b.vista(listras(malha.cor)?.into_iter(), None);
                imagens.push(json!({ "name": nome, "mimeType": "image/png", "bufferView": vista }));
                Some(imagens.len() - 1)
            }
            None => None,
        };
        primitivas.push(primitiva);
        materiais.push(material(malha.camada, malha.cor, textura));
    }

    // Descanso sem giro: a matriz inversa de cada osso é só voltar o início dele para a origem.
    let inversas: Vec<[f32; 16]> = ossos
        .iter()
        .map(|o| {
            let [x, y, z] = lista(o.inicio);
            [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -x, -y, -z, 1.0,
            ]
        })
        .collect();
    let inversas = b.reais(&inversas, "MAT4", None, false)?;
    let mut nos: Vec<Value> = ossos
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let filhos: Vec<usize> = (0..ossos.len())
                .filter(|&f| ossos[f].pai == Some(i))
                .collect();
            let inicio = o.pai.map_or(o.inicio, |pai| o.inicio - ossos[pai].inicio);
            let mut no = json!({ "name": o.nome, "translation": lista(inicio) });
            if !filhos.is_empty() {
                no["children"] = json!(filhos);
            }
            no
        })
        .collect();
    nos.push(json!({ "name": "Personagem", "mesh": 0, "skin": 0 }));
    let animacoes = p
        .movimentos
        .iter()
        .map(|m| animacao(&mut b, p, m))
        .collect::<Result<Vec<_>, _>>()?;

    let mut cena = json!({
        "asset": { "version": "2.0", "generator": "zylos" },
        "scene": 0,
        "scenes": [{ "nodes": [0, ossos.len()] }],
        "nodes": nos,
        "meshes": [{ "name": "Personagem", "primitives": primitivas }],
        "materials": materiais,
        "skins": [{ "joints": (0..ossos.len()).collect::<Vec<_>>(), "skeleton": 0, "inverseBindMatrices": inversas }],
        "animations": animacoes,
        "accessors": b.acessores,
        "bufferViews": b.vistas,
        "buffers": [{ "byteLength": b.bytes.len() }],
    });
    if !imagens.is_empty() {
        cena["textures"] = (0..imagens.len()).map(|i| json!({ "source": i })).collect();
        cena["images"] = json!(imagens);
    }
    let mut texto = serde_json::to_vec(&cena).map_err(|e| e.to_string())?;
    texto.resize(texto.len().next_multiple_of(4), b' ');
    embrulhar(&texto, &b.bytes)
}

fn embrulhar(texto: &[u8], dados: &[u8]) -> Result<Vec<u8>, String> {
    let tamanho =
        |n: usize| u32::try_from(n).map_err(|_| "O personagem passou de 4 GB.".to_string());
    let mut saida = b"glTF".to_vec();
    saida.extend(2_u32.to_le_bytes());
    saida.extend(tamanho(28 + texto.len() + dados.len())?.to_le_bytes());
    for (tipo, parte) in [(b"JSON", texto), (b"BIN\0", dados)] {
        saida.extend(tamanho(parte.len())?.to_le_bytes());
        saida.extend(tipo);
        saida.extend(parte);
    }
    Ok(saida)
}

fn lista(p: Vec3) -> [f32; 3] {
    [p.x, p.y, p.z]
}

pub fn nome(camada: Camada) -> &'static str {
    match camada {
        Camada::Pele => "pele",
        Camada::Baixo => "baixo",
        Camada::Cima => "cima",
        Camada::Sapato => "sapato",
        Camada::Cabelo => "cabelo",
        Camada::Olho => "olho",
    }
}

/// A figura das listras: metade de cada cor, e o jogo repete.
fn listras(tinta: Tinta) -> Result<Vec<u8>, String> {
    let figura = image::RgbImage::from_fn(4, 64, |_, y| {
        image::Rgb(
            tinta
                .em((y as f32 + 0.5) / 64.0 / Tinta::LISTRAS)
                .map(|c| (c * 255.0).round() as u8),
        )
    });
    let mut png = std::io::Cursor::new(Vec::new());
    figura
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(png.into_inner())
}

fn material(camada: Camada, tinta: Tinta, textura: Option<usize>) -> Value {
    let aspero = match camada {
        Camada::Pele => 0.85,
        Camada::Baixo | Camada::Cima => 0.9,
        Camada::Cabelo | Camada::Sapato => 0.6,
        Camada::Olho => 0.25,
    };
    // O glTF quer cor linear; a ficha traz sRGB, que é o que a pessoa vê na tela.
    let [r, g, b] = tinta.cor.map(|c| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    let mut m = json!({
        "name": nome(camada),
        // A saia é aberta embaixo, e o avesso dela aparece.
        "doubleSided": camada == Camada::Baixo,
        "pbrMetallicRoughness": { "baseColorFactor": [r, g, b, 1.0], "metallicFactor": 0.0, "roughnessFactor": aspero },
    });
    if let Some(i) = textura {
        m["pbrMetallicRoughness"]["baseColorFactor"] = json!([1.0, 1.0, 1.0, 1.0]);
        m["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": i });
    }
    m
}

fn animacao(b: &mut Binario, p: &Personagem, m: &Movimento) -> Result<Value, String> {
    let ossos = &p.corpo.ossos;
    if m.quadros.is_empty() || m.quadros.iter().any(|q| q.giros.len() != ossos.len()) {
        return Err(format!(
            "O movimento \"{}\" não tem um giro para cada osso.",
            m.nome
        ));
    }
    let tempos: Vec<[f32; 1]> = m.quadros.iter().map(|q| [q.tempo]).collect();
    let tempos = b.reais(&tempos, "SCALAR", None, true)?;
    let (mut canais, mut trilhas) = (Vec::new(), Vec::new());
    let mut canal = |no: usize, caminho: &str, saida: usize| {
        canais.push(json!({ "sampler": trilhas.len(), "target": { "node": no, "path": caminho } }));
        trilhas.push(json!({ "input": tempos, "output": saida, "interpolation": "LINEAR" }));
    };
    for i in 0..ossos.len() {
        let mut anterior = m.quadros[0].giros[i];
        // Osso parado no descanso não precisa de trilha.
        if m.quadros
            .iter()
            .all(|q| q.giros[i] == crate::conta::Quat::PARADO)
        {
            continue;
        }
        let mut giros = Vec::with_capacity(m.quadros.len());
        for q in &m.quadros {
            let g = q.giros[i];
            let s = if g.dot(anterior) < 0.0 { -1.0 } else { 1.0 };
            anterior = crate::conta::Quat {
                x: g.x * s,
                y: g.y * s,
                z: g.z * s,
                w: g.w * s,
            };
            giros.push([anterior.x, anterior.y, anterior.z, anterior.w]);
        }
        canal(i, "rotation", b.reais(&giros, "VEC4", None, false)?);
    }
    let raiz: Vec<[f32; 3]> = m
        .quadros
        .iter()
        .map(|q| lista(ossos[0].inicio + q.raiz))
        .collect();
    canal(0, "translation", b.reais(&raiz, "VEC3", None, false)?);
    // O Godot liga a repetição pelo fim do nome.
    let nome = if m.laco {
        format!("{}-loop", m.nome)
    } else {
        m.nome.to_string()
    };
    Ok(json!({ "name": nome, "channels": canais, "samplers": trilhas }))
}

#[derive(Default)]
struct Binario {
    bytes: Vec<u8>,
    vistas: Vec<Value>,
    acessores: Vec<Value>,
}

impl Binario {
    fn vista(&mut self, dados: impl Iterator<Item = u8>, alvo: Option<u32>) -> usize {
        let inicio = self.bytes.len();
        self.bytes.extend(dados);
        let mut vista =
            json!({ "buffer": 0, "byteOffset": inicio, "byteLength": self.bytes.len() - inicio });
        if let Some(alvo) = alvo {
            vista["target"] = json!(alvo);
        }
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self.vistas.push(vista);
        self.vistas.len() - 1
    }

    fn inteiros(
        &mut self,
        dados: impl Iterator<Item = u8>,
        quantos: usize,
        tipo: u32,
        forma: &str,
        alvo: Option<u32>,
    ) -> usize {
        let vista = self.vista(dados, alvo);
        self.acessores.push(
            json!({ "bufferView": vista, "componentType": tipo, "count": quantos, "type": forma }),
        );
        self.acessores.len() - 1
    }

    fn reais<const N: usize>(
        &mut self,
        dados: &[[f32; N]],
        forma: &str,
        alvo: Option<u32>,
        limites: bool,
    ) -> Result<usize, String> {
        if dados.iter().flatten().any(|x| !x.is_finite()) {
            return Err(
                "O personagem tem um número que não é finito, e não dá para gravar.".into(),
            );
        }
        let i = self.inteiros(
            dados.iter().flatten().flat_map(|x| x.to_le_bytes()),
            dados.len(),
            F32,
            forma,
            alvo,
        );
        if limites {
            let limite = |f: fn(f32, f32) -> f32| {
                let pontas = dados
                    .iter()
                    .copied()
                    .reduce(|a, b| std::array::from_fn(|k| f(a[k], b[k])));
                json!(pontas.unwrap_or([0.0; N]).to_vec())
            };
            self.acessores[i]["min"] = limite(f32::min);
            self.acessores[i]["max"] = limite(f32::max);
        }
        Ok(i)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Ficha;

    fn partes(glb: &[u8]) -> (Value, &[u8]) {
        let n = |i: usize| u32::from_le_bytes(glb[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!((&glb[..4], n(4), n(8)), (&b"glTF"[..], 2, glb.len()));
        let fim = 20 + n(12);
        assert_eq!(
            (fim % 4, &glb[16..20], &glb[fim + 4..fim + 8]),
            (0, &b"JSON"[..], &b"BIN\0"[..])
        );
        assert_eq!(fim + 8 + n(fim), glb.len());
        (
            serde_json::from_slice(&glb[20..fim]).unwrap(),
            &glb[fim + 8..],
        )
    }

    #[test]
    fn arquivo_se_le_de_volta_com_tudo_no_lugar() {
        let p = Personagem::criar(&Ficha::default()).unwrap();
        let glb = escrever(&p).unwrap();
        assert_eq!(glb, escrever(&p).unwrap());
        let (j, bytes) = partes(&glb);
        assert_eq!(j["buffers"][0]["byteLength"], bytes.len());
        for a in j["accessors"].as_array().unwrap() {
            let lugares = [
                ("SCALAR", 1),
                ("VEC2", 2),
                ("VEC3", 3),
                ("VEC4", 4),
                ("MAT4", 16),
            ];
            let n = lugares.iter().find(|l| a["type"] == l.0).unwrap().1;
            let cada = if a["componentType"] == U16 { 2 } else { 4 };
            let vista = &j["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
            assert_eq!(
                vista["byteLength"].as_u64().unwrap(),
                a["count"].as_u64().unwrap() * n * cada
            );
            assert_eq!(vista["byteOffset"].as_u64().unwrap() % 4, 0);
            assert!(
                vista["byteOffset"].as_u64().unwrap() + vista["byteLength"].as_u64().unwrap()
                    <= bytes.len() as u64
            );
        }
        let nomes: Vec<_> = j["animations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        assert_eq!(nomes, ["parado-loop", "andar-loop", "correr-loop", "pular"]);
        let pele = &j["accessors"][j["meshes"][0]["primitives"][0]["attributes"]["POSITION"]
            .as_u64()
            .unwrap() as usize];
        assert!((pele["max"][1].as_f64().unwrap() - 1.7).abs() < 0.03);
        assert_eq!(
            j["skins"][0]["joints"].as_array().unwrap().len(),
            p.corpo.ossos.len()
        );
    }

    #[test]
    fn pintura_chega_igual_ao_arquivo() {
        let ficha = Ficha {
            altura: 1.0,
            listras_cima: Some([1.0, 0.2, 0.1]),
            ..Ficha::default()
        };
        let glb = escrever(&Personagem::criar(&ficha).unwrap()).unwrap();
        let (j, bytes) = partes(&glb);
        let sombra = |c: f64| {
            if c <= 0.003_130_8 {
                c * 12.92
            } else {
                1.055 * c.powf(1.0 / 2.4) - 0.055
            }
        };
        let achar = |nome: &str| {
            j["materials"]
                .as_array()
                .unwrap()
                .iter()
                .find(|m| m["name"] == nome)
                .unwrap()["pbrMetallicRoughness"]
                .clone()
        };
        for (nome, cor) in [
            ("pele", ficha.pele),
            ("baixo", ficha.cor_baixo),
            ("sapato", ficha.cor_sapato),
            ("cabelo", ficha.cor_cabelo),
            ("olho", ficha.olhos),
        ] {
            for (k, c) in cor.iter().enumerate() {
                let no_arquivo = sombra(achar(nome)["baseColorFactor"][k].as_f64().unwrap());
                assert!(
                    (no_arquivo - f64::from(*c)).abs() < 1e-4,
                    "{nome} {no_arquivo} {c}"
                );
            }
        }
        assert_eq!(achar("cima")["baseColorTexture"]["index"], 0);
        let vista = &j["bufferViews"][j["images"][0]["bufferView"].as_u64().unwrap() as usize];
        let n = |campo: &str| vista[campo].as_u64().unwrap() as usize;
        let figura =
            image::load_from_memory(&bytes[n("byteOffset")..n("byteOffset") + n("byteLength")])
                .unwrap()
                .to_rgb8();
        assert_eq!(
            (figura.get_pixel(0, 5).0, figura.get_pixel(0, 60).0),
            ([51, 128, 191], [255, 51, 26])
        );
    }

    #[test]
    fn recusa_numero_perdido_e_osso_que_nao_existe() {
        let bom = Personagem::criar(&Ficha {
            altura: 1.0,
            ..Ficha::default()
        })
        .unwrap();
        let mut p = bom.clone();
        p.movimentos[0].quadros[3].raiz.x = f32::NAN;
        assert!(escrever(&p).unwrap_err().contains("finito"));
        let mut p = bom;
        p.malhas[0].ossos[0][0] = 999;
        assert!(escrever(&p).unwrap_err().contains("osso"));
    }
}
