//! Embeddings locais (F22.1): `multilingual-e5-small` em ONNX, rodando na CPU.
//!
//! - O motor é o [`tract`](https://github.com/sonos/tract), escrito em Rust: nada de DLL
//!   do ONNX Runtime para empacotar no Windows.
//! - O modelo é a versão quantizada (int8, ~118 MB) publicada pela Xenova a partir de
//!   `intfloat/multilingual-e5-small` (licença MIT), com 384 dimensões e até 512 tokens.
//!   Entende português, inglês e mais ~90 línguas.
//! - Os arquivos são baixados sob demanda para `~/.zylos/modelos/<id>/` (ou
//!   `ZYLOS_MODELOS_DIR`) e conferidos por SHA-256 fixo: arquivo diferente não carrega.
//! - O e5 pede prefixos: `query: ` na pergunta e `passage: ` no trecho indexado.
//! - Lotes de 32 textos; os lotes rodam em paralelo, um por núcleo.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use async_trait::async_trait;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tract_onnx::prelude::*;

use crate::{normalizar, Embeddings, SecaoTardia, VetoresTardios};

/// Um arquivo do modelo: onde fica no repositório de origem e o hash esperado.
#[derive(Debug, Clone, Copy)]
pub struct ArquivoModelo {
    /// Nome do arquivo na pasta local.
    pub nome: &'static str,
    /// Caminho relativo à URL base de onde se baixa.
    pub remoto: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}

impl ArquivoModelo {
    /// Um arquivo com o mesmo nome aqui e lá.
    #[cfg(feature = "vozes")]
    pub(crate) const fn igual(nome: &'static str, sha256: &'static str, bytes: u64) -> Self {
        ArquivoModelo {
            nome,
            remoto: nome,
            sha256,
            bytes,
        }
    }
}

/// Um modelo de embeddings local.
#[derive(Debug, Clone, Copy)]
pub struct Especificacao {
    /// Pasta dentro de `modelos/`.
    pub id: &'static str,
    /// O nome que o índice grava em cada coleção.
    pub nome: &'static str,
    pub url_base: &'static str,
    pub onnx: ArquivoModelo,
    pub tokenizador: ArquivoModelo,
    pub dimensao: usize,
    pub max_tokens: usize,
    pub prefixo_consulta: &'static str,
    pub prefixo_trecho: &'static str,
    /// Similaridade a partir da qual um trecho pode "falar da mesma coisa" que a consulta.
    /// O e5 dá de 0,77 a 0,84 a textos curtos sem relação e 0,83 a 0,89 aos parecidos, então
    /// o limiar sozinho não separa: a memória também corta relativo ao melhor achado.
    pub limiar: f32,
}

/// `intfloat/multilingual-e5-small`, quantizado (Xenova): o modelo leve
/// (`ZYLOS_MODELO_EMBEDDINGS=e5-small`, 118 MB). Na avaliação de 200 perguntas dá 72% no
/// top 5.
pub const E5_SMALL: Especificacao = Especificacao {
    id: "multilingual-e5-small",
    nome: "multilingual-e5-small-q8",
    url_base: "https://huggingface.co/Xenova/multilingual-e5-small/resolve/main",
    onnx: ArquivoModelo {
        nome: "model_quantized.onnx",
        remoto: "onnx/model_quantized.onnx",
        sha256: "f80102d3f2a1229f387d3c81909990d8945513e347b0eab049f7de3c6f98c193",
        bytes: 118_308_185,
    },
    tokenizador: ArquivoModelo {
        nome: "tokenizer.json",
        remoto: "tokenizer.json",
        sha256: "0b44a9d7b51c3c62626640cda0e2c2f70fdacdc25bbbd68038369d14ebdf4c39",
        bytes: 17_082_730,
    },
    dimensao: 384,
    max_tokens: 512,
    prefixo_consulta: "query: ",
    prefixo_trecho: "passage: ",
    limiar: 0.80,
};

/// `intfloat/multilingual-e5-large`, quantizado (Xenova): o padrão do zylos (562 MB). Na
/// avaliação dá 77% no top 5 sozinho e 88% com o reordenador [`JINA_V2`].
pub const E5_LARGE: Especificacao = Especificacao {
    id: "multilingual-e5-large",
    nome: "multilingual-e5-large-q8",
    url_base: "https://huggingface.co/Xenova/multilingual-e5-large/resolve/main",
    onnx: ArquivoModelo {
        nome: "model_quantized.onnx",
        remoto: "onnx/model_quantized.onnx",
        sha256: "0a8d65db9a36f810ba5da15249f13145fcdc7890e6656f1fd38cd8b7c4db1fca",
        bytes: 561_768_762,
    },
    tokenizador: ArquivoModelo {
        nome: "tokenizer.json",
        remoto: "tokenizer.json",
        sha256: "62c24cdc13d4c9952d63718d6c9fa4c287974249e16b7ade6d5a85e7bbb75626",
        bytes: 17_082_660,
    },
    dimensao: 1024,
    max_tokens: 512,
    prefixo_consulta: "query: ",
    prefixo_trecho: "passage: ",
    limiar: 0.80,
};

/// O modelo de `ZYLOS_MODELO_EMBEDDINGS` (`e5-small` ou `e5-large`, o padrão).
pub fn especificacao_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Especificacao {
    match ambiente("ZYLOS_MODELO_EMBEDDINGS")
        .map(|v| v.trim().to_lowercase())
        .as_deref()
    {
        Some("e5-small" | "small" | "leve" | "multilingual-e5-small") => E5_SMALL,
        _ => E5_LARGE,
    }
}

/// Textos por chamada ao modelo.
pub const LOTE: usize = 32;

/// A pasta dos modelos: `ZYLOS_MODELOS_DIR`, senão `~/.zylos/modelos` (fica fora de
/// `ZYLOS_DADOS` de propósito: o app e o serviço usam pastas de dados diferentes e dividem os
/// modelos já baixados). Quem chama com um ambiente sem a casa (só algumas variáveis) cai na
/// casa do processo: antes caía em `.zylos\modelos` relativo à pasta atual e procurava ou
/// baixava o modelo ali (aceite de 2026-12-08).
pub fn pasta_modelos(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let v = |k: &str| ambiente(k).filter(|s| !s.trim().is_empty());
    if let Some(p) = v("ZYLOS_MODELOS_DIR") {
        return PathBuf::from(p);
    }
    let processo = |k: &str| std::env::var(k).ok().filter(|s| !s.trim().is_empty());
    v("USERPROFILE")
        .or_else(|| v("HOME"))
        .or_else(|| processo("USERPROFILE"))
        .or_else(|| processo("HOME"))
        .map(|c| PathBuf::from(c).join(".zylos"))
        .unwrap_or_else(|| PathBuf::from(".zylos"))
        .join("modelos")
}

fn sha256_arquivo(caminho: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut f = std::fs::File::open(caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

/// Baixa `url` para `destino`, conferindo tamanho e SHA-256 antes de pôr no lugar.
pub async fn baixar_arquivo(
    cliente: &reqwest::Client,
    url: &str,
    destino: &Path,
    a: &ArquivoModelo,
) -> Result<(), String> {
    if let Some(d) = destino.parent() {
        tokio::fs::create_dir_all(d)
            .await
            .map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let parcial = destino.with_extension("parcial");
    let mut resp = cliente
        .get(url)
        .send()
        .await
        .map_err(|e| format!("baixar {url}: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("baixar {url}: HTTP {}", resp.status()));
    }
    let mut f = tokio::fs::File::create(&parcial)
        .await
        .map_err(|e| format!("{}: {e}", parcial.display()))?;
    let mut h = Sha256::new();
    let mut total: u64 = 0;
    while let Some(pedaco) = resp
        .chunk()
        .await
        .map_err(|e| format!("baixar {url}: {e}"))?
    {
        total += pedaco.len() as u64;
        if total > a.bytes {
            break;
        }
        h.update(&pedaco);
        f.write_all(&pedaco).await.map_err(|e| e.to_string())?;
    }
    f.flush().await.map_err(|e| e.to_string())?;
    drop(f);
    let sha = format!("{:x}", h.finalize());
    if total != a.bytes || sha != a.sha256 {
        let _ = tokio::fs::remove_file(&parcial).await;
        return Err(format!(
            "{}: o arquivo baixado não confere (esperava {} bytes e SHA-256 {}; veio {} bytes e {})",
            a.nome, a.bytes, a.sha256, total, sha
        ));
    }
    tokio::fs::rename(&parcial, destino)
        .await
        .map_err(|e| format!("{}: {e}", destino.display()))
}

/// Garante os arquivos de um modelo em `pasta`: baixa o que falta de `url_base` e confere
/// o SHA-256 de todos (arquivo diferente não carrega).
pub(crate) async fn garantir_arquivos(
    id: &str,
    pasta: &Path,
    url_base: &str,
    pode_baixar: bool,
    arquivos: &[ArquivoModelo],
) -> Result<(), String> {
    let cliente = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    if pode_baixar {
        // F39.65: arquivo vazio ou truncado (cache restaurado como esqueleto, download
        // interrompido) é apagado antes, para o download recomeçar limpo.
        let lista: Vec<(&str, u64)> = arquivos.iter().map(|a| (a.nome, a.bytes)).collect();
        match crate::cache_modelos::limpar_esqueleto(pasta, &lista) {
            Ok(apagados) if !apagados.is_empty() => {
                tracing::warn!(?apagados, pasta = %pasta.display(), "cache de modelos incompleto; baixando de novo");
            }
            Ok(_) => {}
            Err(e) => tracing::warn!(erro = %e, "não consegui limpar o cache de modelos"),
        }
    }
    for a in arquivos.iter().copied() {
        let destino = pasta.join(a.nome);
        if destino.exists() {
            let p = destino.clone();
            let sha = tokio::task::spawn_blocking(move || sha256_arquivo(&p))
                .await
                .map_err(|e| e.to_string())??;
            if sha == a.sha256 {
                continue;
            }
            if !pode_baixar {
                return Err(format!(
                        "{} não confere com o SHA-256 esperado ({}); apague o arquivo para baixar de novo",
                        destino.display(),
                        a.sha256
                    ));
            }
            let _ = tokio::fs::remove_file(&destino).await;
        } else if !pode_baixar {
            return Err(format!(
                    "o modelo {} não está em {}; rode `zylos modelos baixar` ou use ZYLOS_EMBEDDINGS=local para baixar no primeiro uso",
                    id,
                    pasta.display()
                ));
        }
        let url = format!("{}/{}", url_base.trim_end_matches('/'), a.remoto);
        tracing::info!(%url, destino = %destino.display(), "baixando o modelo de embeddings");
        baixar_arquivo(&cliente, &url, &destino, &a).await?;
    }
    Ok(())
}

type Plano = Arc<TypedSimplePlan>;

/// O que cada entrada do grafo ONNX recebe (pelo nome: modelos exportados de jeitos
/// diferentes pedem duas ou três entradas, em ordens diferentes).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Entrada {
    Ids,
    Mascara,
    Tipos,
}

/// Tokenizador com corte em `max_tokens` e sem enchimento (o enchimento é feito aqui).
pub(crate) fn carregar_tokenizador(
    caminho: &Path,
    max_tokens: usize,
) -> Result<tokenizers::Tokenizer, String> {
    let mut tok =
        tokenizers::Tokenizer::from_file(caminho).map_err(|x| format!("tokenizador: {x}"))?;
    tok.with_truncation(Some(tokenizers::TruncationParams {
        max_length: max_tokens,
        ..Default::default()
    }))
    .map_err(|x| format!("tokenizador: {x}"))?;
    tok.with_padding(None);
    Ok(tok)
}

/// Passa para i8 os pesos constantes em u8 dos `MatMulInteger` (o que a quantização dinâmica
/// do onnxruntime gera por padrão, `QUInt8`), junto com o ponto zero deles: `(w - 128) -
/// (zw - 128) = w - zw`, então o produto não muda nem num bit. Com u8 x u8 o tract converte os
/// pesos a cada pedido; com i8 eles vão empacotados uma vez só (tarefa 22.9: 1,3 a 1,8 vez mais
/// rápido numa camada no estilo BERT, sem AVX-512). Só mexe numa constante que não alimenta
/// mais nada, e num `MatMulInteger` só se peso e ponto zero mudam juntos. Devolve quantas
/// constantes mudaram.
fn pesos_u8_para_i8(modelo: &mut InferenceModel) -> TractResult<usize> {
    use std::collections::HashSet;
    use tract_onnx::tract_core::ops::konst::Const;
    let constante_u8 = |m: &InferenceModel, o: OutletId| {
        m.node(o.node)
            .op_as::<Const>()
            .is_some_and(|c| c.val().datum_type() == u8::datum_type())
    };
    let mmi: HashSet<usize> = modelo
        .nodes()
        .iter()
        .filter(|n| n.op.name() == "MatMulInteger" && n.inputs.len() == 4)
        .filter(|n| constante_u8(modelo, n.inputs[1]) && constante_u8(modelo, n.inputs[3]))
        .map(|n| n.id)
        .collect();
    let livres: HashSet<usize> = mmi
        .iter()
        .flat_map(|&i| [modelo.node(i).inputs[1].node, modelo.node(i).inputs[3].node])
        .filter(|&c| {
            modelo.node(c).outputs.iter().all(|o| {
                o.successors
                    .iter()
                    .all(|s| mmi.contains(&s.node) && (s.slot == 1 || s.slot == 3))
            })
        })
        .collect();
    let juntos = mmi.iter().all(|&i| {
        let n = modelo.node(i);
        livres.contains(&n.inputs[1].node) == livres.contains(&n.inputs[3].node)
    });
    if !juntos {
        return Ok(0);
    }
    for &id in &livres {
        let t = modelo
            .node(id)
            .op_as::<Const>()
            .map(|c| c.val().clone())
            .ok_or_else(|| TractError::msg("constante sumiu"))?;
        let v: Vec<i8> = t
            .to_plain_array_view::<u8>()?
            .iter()
            .map(|&x| (x as i16 - 128) as i8)
            .collect();
        let nova = tract_ndarray::ArrayD::from_shape_vec(t.shape(), v)?.into_tensor();
        modelo.set_outlet_fact(OutletId::new(id, 0), InferenceFact::from(nova.clone()))?;
        modelo.node_mut(id).op = Box::new(Const::new(Arc::new(nova))?);
    }
    Ok(livres.len())
}

/// Carrega e otimiza o grafo; devolve também o que vai em cada entrada.
fn carregar_plano(caminho: &Path) -> Result<(Plano, Vec<Entrada>), String> {
    let mut modelo = tract_onnx::onnx()
        .model_for_path(caminho)
        .map_err(|x| format!("modelo ONNX: {x}"))?;
    // `ZYLOS_RAG_PESOS_U8=1` mantém os pesos como vieram (para comparar, no exemplo
    // `perfil_modelo`).
    let convertidas = if std::env::var("ZYLOS_RAG_PESOS_U8").as_deref() == Ok("1") {
        0
    } else {
        pesos_u8_para_i8(&mut modelo).map_err(|x| format!("modelo ONNX: {x}"))?
    };
    if convertidas > 0 {
        tracing::info!(convertidas, "pesos u8 do MatMulInteger passados para i8");
    }
    let entradas = modelo
        .input_outlets()
        .map_err(|x| format!("modelo ONNX: {x}"))?
        .iter()
        .map(|o| {
            let n = modelo.node(o.node).name.to_lowercase();
            if n.contains("mask") {
                Entrada::Mascara
            } else if n.contains("type") {
                Entrada::Tipos
            } else {
                Entrada::Ids
            }
        })
        .collect();
    let plano = modelo
        .into_optimized()
        .and_then(|mut m| {
            crate::nucleos_tract::alinhar_softmax(&mut m)?;
            m.into_runnable()
        })
        .map_err(|x| format!("modelo ONNX: {x}"))?;
    Ok((plano, entradas))
}

/// Roda um lote já tokenizado: completa com zeros até o maior e devolve as saídas e a
/// máscara (b × n).
fn rodar(
    plano: &Plano,
    entradas: &[Entrada],
    cods: &[tokenizers::Encoding],
    max_tokens: usize,
) -> Result<(TVec<TValue>, Vec<i64>, usize, usize), String> {
    let n = cods
        .iter()
        .map(|c| c.get_ids().len())
        .max()
        .unwrap_or(1)
        .clamp(1, max_tokens);
    let b = cods.len();
    let mut ids = vec![0i64; b * n];
    let mut mascara = vec![0i64; b * n];
    let mut tipos = vec![0i64; b * n];
    for (i, c) in cods.iter().enumerate() {
        for (j, ((&id, &m), &t)) in c
            .get_ids()
            .iter()
            .zip(c.get_attention_mask())
            .zip(c.get_type_ids())
            .take(n)
            .enumerate()
        {
            ids[i * n + j] = id as i64;
            mascara[i * n + j] = m as i64;
            tipos[i * n + j] = t as i64;
        }
    }
    let t = |v: &Vec<i64>| -> Result<TValue, String> {
        Ok(tract_ndarray::Array2::from_shape_vec((b, n), v.clone())
            .map_err(|e| e.to_string())?
            .into_tensor()
            .into())
    };
    let mut vs = TVec::new();
    for e in entradas {
        vs.push(t(match e {
            Entrada::Ids => &ids,
            Entrada::Mascara => &mascara,
            Entrada::Tipos => &tipos,
        })?);
    }
    let saida = plano.run(vs).map_err(|x| format!("modelo ONNX: {x}"))?;
    Ok((saida, mascara, b, n))
}

/// O modelo carregado.
struct Motor {
    tok: tokenizers::Tokenizer,
    plano: Plano,
    entradas: Vec<Entrada>,
    max_tokens: usize,
}

impl Motor {
    fn carregar(pasta: &Path, e: &Especificacao) -> Result<Motor, String> {
        let tok = carregar_tokenizador(&pasta.join(e.tokenizador.nome), e.max_tokens)?;
        let (plano, entradas) = carregar_plano(&pasta.join(e.onnx.nome))?;
        Ok(Motor {
            tok,
            plano,
            entradas,
            max_tokens: e.max_tokens,
        })
    }

    /// Um lote: completa com zeros até o maior texto e tira a média dos tokens reais.
    fn lote(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        let cods = self
            .tok
            .encode_batch(textos.to_vec(), true)
            .map_err(|x| format!("tokenizador: {x}"))?;
        let (saida, mascara, b, n) = rodar(&self.plano, &self.entradas, &cods, self.max_tokens)?;
        let h = saida[0]
            .to_plain_array_view::<f32>()
            .map_err(|x| format!("modelo ONNX: {x}"))?;
        let d = h.shape()[2];
        let mut out = Vec::with_capacity(b);
        for i in 0..b {
            let mut v = vec![0f32; d];
            let mut cont = 0f32;
            for j in 0..n {
                if mascara[i * n + j] == 0 {
                    continue;
                }
                cont += 1.0;
                for (k, x) in v.iter_mut().enumerate() {
                    *x += h[[i, j, k]];
                }
            }
            if cont > 0.0 {
                v.iter_mut().for_each(|x| *x /= cont);
            }
            normalizar(&mut v);
            out.push(v);
        }
        Ok(out)
    }

    fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        let tamanhos: Vec<usize> = textos.iter().map(String::len).collect();
        em_lotes(&tamanhos, |l| {
            let ts: Vec<String> = l.iter().map(|&k| textos[k].clone()).collect();
            self.lote(&ts)
        })
    }

    /// Um vetor por parte, tirado da leitura da seção inteira (F74.8): a média só dos tokens da
    /// parte, que já viram os vizinhos. Seção maior que o modelo vira janelas que repetem a
    /// última parte da anterior.
    fn tardios(&self, prefixo: &str, secoes: &[SecaoTardia]) -> Result<Vec<Vec<Vec<f32>>>, String> {
        let contar = |ts: Vec<String>| -> Result<Vec<usize>, String> {
            let cods = self.tok.encode_batch(ts, false);
            let cods = cods.map_err(|x| format!("tokenizador: {x}"))?;
            Ok(cods.iter().map(|c| c.get_ids().len()).collect())
        };
        // (seção, partes na janela, primeira parte que ainda não tem vetor)
        let mut janelas: Vec<(usize, Range<usize>, usize)> = Vec::new();
        for (i, s) in secoes.iter().enumerate() {
            let topo = contar(vec![format!("{prefixo}{}\n", s.prefixo)])?;
            // Os 2 especiais e a emenda das partes.
            let max = self
                .max_tokens
                .saturating_sub(topo.iter().sum::<usize>() + 8);
            for (partes, nova) in dividir(&contar(s.partes.clone())?, max) {
                janelas.push((i, partes, nova));
            }
        }
        let tamanhos: Vec<usize> = janelas
            .iter()
            .map(|(i, r, _)| secoes[*i].partes[r.clone()].iter().map(String::len).sum())
            .collect();
        let prontas = em_lotes(&tamanhos, |l| {
            l.iter()
                .map(|&k| {
                    let (i, r, nova) = &janelas[k];
                    let s = &secoes[*i];
                    self.janela(
                        &format!("{prefixo}{}\n", s.prefixo),
                        &s.partes[r.clone()],
                        nova - r.start,
                    )
                })
                .collect()
        })?;
        let mut out: Vec<Vec<Vec<f32>>> = vec![vec![]; secoes.len()];
        for ((i, ..), vs) in janelas.iter().zip(prontas) {
            out[*i].extend(vs);
        }
        Ok(out)
    }

    /// Os vetores de `partes[nova..]`, lidas juntas.
    fn janela(&self, topo: &str, partes: &[String], nova: usize) -> Result<Vec<Vec<f32>>, String> {
        let mut texto = topo.to_string();
        let mut faixas = Vec::with_capacity(partes.len());
        for p in partes {
            let ini = texto.len();
            texto.push_str(p);
            faixas.push(ini..texto.len());
            texto.push_str("\n\n");
        }
        let cod = self
            .tok
            .encode(texto, true)
            .map_err(|x| format!("tokenizador: {x}"))?;
        let cods = [cod];
        let (saida, _, _, n) = rodar(&self.plano, &self.entradas, &cods, self.max_tokens)?;
        let h = saida[0]
            .to_plain_array_view::<f32>()
            .map_err(|x| format!("modelo ONNX: {x}"))?;
        let offsets = &cods[0].get_offsets()[..n];
        let media = |f: &Range<usize>| {
            let mut v = vec![0f32; h.shape()[2]];
            let dela = |(a, b): &(usize, usize)| a < b && *b > f.start && *a < f.end;
            // Parte que ficou fora do limite do modelo: vale o que ele leu.
            let nenhum = !offsets.iter().any(dela);
            for (j, o) in offsets.iter().enumerate() {
                if nenhum || dela(o) {
                    for (k, x) in v.iter_mut().enumerate() {
                        *x += h[[0, j, k]];
                    }
                }
            }
            normalizar(&mut v);
            v
        };
        Ok(faixas[nova..].iter().map(media).collect())
    }
}

/// Janelas de partes seguidas que somam até `max` tokens. Cada uma começa repetindo a última
/// parte da anterior, se couber; o segundo valor é a primeira parte nova.
fn dividir(tokens: &[usize], max: usize) -> Vec<(Range<usize>, usize)> {
    let mut out = Vec::new();
    let mut nova = 0;
    while nova < tokens.len() {
        // A parte que não cabe nem sozinha vai cortada, como no vetor comum.
        let volta = nova > 0 && tokens[nova - 1] + tokens[nova] <= max;
        let ini = nova - usize::from(volta);
        let mut fim = nova + 1;
        let mut soma: usize = tokens[ini..fim].iter().sum();
        while fim < tokens.len() && soma + tokens[fim] <= max {
            soma += tokens[fim];
            fim += 1;
        }
        out.push((ini..fim, nova));
        nova = fim;
    }
    out
}

/// Ordena por tamanho (menos enchimento), corta em lotes e roda os lotes em paralelo.
fn em_lotes<T: Send>(
    tamanhos: &[usize],
    rodar: impl Fn(&[usize]) -> Result<Vec<T>, String> + Sync,
) -> Result<Vec<T>, String> {
    let mut ordem: Vec<usize> = (0..tamanhos.len()).collect();
    ordem.sort_by_key(|&i| tamanhos[i]);
    let nucleos = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 8);
    // Poucos textos (um documento curto) ainda se dividem entre os núcleos.
    let lote = tamanhos.len().div_ceil(nucleos).clamp(1, LOTE);
    let lotes: Vec<&[usize]> = ordem.chunks(lote).collect();
    let fios = nucleos.min(lotes.len().max(1));
    let resultados: Mutex<Vec<Option<T>>> = Mutex::new(tamanhos.iter().map(|_| None).collect());
    let proximo = std::sync::atomic::AtomicUsize::new(0);
    let erro: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..fios {
            s.spawn(|| loop {
                let i = proximo.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some(l) = lotes.get(i) else { break };
                match rodar(l) {
                    Ok(vs) => {
                        let mut r = resultados.lock().unwrap_or_else(|e| e.into_inner());
                        for (&k, v) in l.iter().zip(vs) {
                            r[k] = Some(v);
                        }
                    }
                    Err(e) => {
                        *erro.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
                        break;
                    }
                }
            });
        }
    });
    if let Some(e) = erro.into_inner().unwrap_or_else(|e| e.into_inner()) {
        return Err(e);
    }
    resultados
        .into_inner()
        .unwrap_or_else(|e| e.into_inner())
        .into_iter()
        .map(|v| v.ok_or_else(|| "modelo ONNX: vetor faltando".to_string()))
        .collect()
}

/// Embeddings pelo modelo local. Carrega (e baixa, se permitido) no primeiro uso.
pub struct Local {
    espec: Especificacao,
    pasta: PathBuf,
    url_base: String,
    pode_baixar: bool,
    motor: tokio::sync::OnceCell<Arc<Motor>>,
}

impl Local {
    /// `pasta_modelos` é a pasta geral (o modelo fica em `<pasta>/<id>/`).
    pub fn novo(pasta_modelos: &Path, pode_baixar: bool, url_base: Option<String>) -> Local {
        Self::com(E5_LARGE, pasta_modelos, pode_baixar, url_base)
    }

    pub fn com(
        espec: Especificacao,
        pasta_modelos: &Path,
        pode_baixar: bool,
        url_base: Option<String>,
    ) -> Local {
        Local {
            espec,
            pasta: pasta_modelos.join(espec.id),
            url_base: url_base
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| espec.url_base.to_string()),
            pode_baixar,
            motor: tokio::sync::OnceCell::new(),
        }
    }

    /// Um por pasta no processo: o gateway e as ferramentas dos bots dividem o mesmo
    /// modelo na memória (~200 MB) em vez de carregar duas vezes.
    pub fn compartilhado(
        espec: Especificacao,
        pasta_modelos: &Path,
        pode_baixar: bool,
        url_base: Option<String>,
    ) -> Arc<Local> {
        type Todos = Mutex<Vec<(PathBuf, Arc<Local>)>>;
        static TODOS: OnceLock<Todos> = OnceLock::new();
        let mut v = TODOS
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let chave = pasta_modelos.join(espec.id);
        if let Some((_, l)) = v.iter().find(|(p, _)| *p == chave) {
            return l.clone();
        }
        let l = Arc::new(Local::com(espec, pasta_modelos, pode_baixar, url_base));
        v.push((chave, l.clone()));
        l
    }

    pub fn especificacao(&self) -> &Especificacao {
        &self.espec
    }

    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// Os dois arquivos estão na pasta com o tamanho certo (o hash é conferido ao carregar).
    pub fn presente(&self) -> bool {
        [self.espec.onnx, self.espec.tokenizador].iter().all(|a| {
            std::fs::metadata(self.pasta.join(a.nome))
                .map(|m| m.len() == a.bytes)
                .unwrap_or(false)
        })
    }

    /// Garante os arquivos na pasta: baixa o que falta e confere o hash de todos.
    pub async fn garantir(&self) -> Result<(), String> {
        garantir_arquivos(
            self.espec.id,
            &self.pasta,
            &self.url_base,
            self.pode_baixar,
            &[self.espec.tokenizador, self.espec.onnx],
        )
        .await
    }

    async fn motor(&self) -> Result<Arc<Motor>, String> {
        self.motor
            .get_or_try_init(|| async {
                self.garantir().await?;
                let pasta = self.pasta.clone();
                let espec = self.espec;
                let m = tokio::task::spawn_blocking(move || Motor::carregar(&pasta, &espec))
                    .await
                    .map_err(|e| e.to_string())??;
                Ok::<_, String>(Arc::new(m))
            })
            .await
            .cloned()
    }

    async fn com_prefixo(&self, prefixo: &str, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        if textos.is_empty() {
            return Ok(vec![]);
        }
        let motor = self.motor().await?;
        let ts: Vec<String> = textos.iter().map(|t| format!("{prefixo}{t}")).collect();
        tokio::task::spawn_blocking(move || motor.vetores(&ts))
            .await
            .map_err(|e| e.to_string())?
    }
}

#[async_trait]
impl Embeddings for Local {
    fn nome(&self) -> String {
        self.espec.nome.to_string()
    }

    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        self.com_prefixo(self.espec.prefixo_trecho, textos).await
    }

    async fn vetores_consulta(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        self.com_prefixo(self.espec.prefixo_consulta, textos).await
    }

    async fn vetores_tardios(&self, secoes: &[SecaoTardia]) -> VetoresTardios {
        let motor = self.motor().await?;
        let (prefixo, secoes) = (self.espec.prefixo_trecho, secoes.to_vec());
        tokio::task::spawn_blocking(move || motor.tardios(prefixo, &secoes))
            .await
            .map_err(|e| e.to_string())?
            .map(Some)
    }

    fn limiar(&self) -> f32 {
        self.espec.limiar
    }
}

/// Um reordenador local (cross-encoder): lê a pergunta e o trecho juntos e dá uma nota de
/// relevância. Mais lento que o vetor (um passo do modelo por par), por isso só reordena os
/// primeiros candidatos da busca híbrida (F22.3).
#[derive(Debug, Clone, Copy)]
pub struct EspecificacaoReordenador {
    pub id: &'static str,
    pub nome: &'static str,
    pub url_base: &'static str,
    pub onnx: ArquivoModelo,
    pub tokenizador: ArquivoModelo,
    pub max_tokens: usize,
}

/// `jinaai/jina-reranker-v2-base-multilingual`, quantizado (280 MB), o reordenador padrão.
/// Licença CC-BY-NC-4.0 (uso não comercial). Com o [`E5_LARGE`] leva a avaliação de 77% a
/// 88% no top 5; custa ~0,4 s por par num núcleo, por isso só os 20 primeiros passam por
/// ele, divididos entre os núcleos.
pub const JINA_V2: EspecificacaoReordenador = EspecificacaoReordenador {
    id: "jina-reranker-v2-base-multilingual",
    nome: "jina-reranker-v2-base-multilingual-q8",
    url_base: "https://huggingface.co/jinaai/jina-reranker-v2-base-multilingual/resolve/main",
    onnx: ArquivoModelo {
        nome: "model_quantized.onnx",
        remoto: "onnx/model_quantized.onnx",
        sha256: "c5220cf8fe023f8aa0ed2a3eb787d4451a7f17cf53f6b787e35718dd4b8815c3",
        bytes: 279_577_152,
    },
    tokenizador: ArquivoModelo {
        nome: "tokenizer.json",
        remoto: "tokenizer.json",
        sha256: "3a56def25aa40facc030ea8b0b87f3688e4b3c39eb8b45d5702b3a1300fe2a20",
        bytes: 17_082_734,
    },
    max_tokens: 256,
};

struct MotorPares {
    tok: tokenizers::Tokenizer,
    plano: Plano,
    entradas: Vec<Entrada>,
    max_tokens: usize,
}

impl MotorPares {
    /// Um lote de pares (consulta, trecho): uma nota por par.
    fn lote(&self, consulta: &str, textos: &[String]) -> Result<Vec<f32>, String> {
        // Um par por vez: `encode_batch` usa o rayon por dentro, e aqui já estamos
        // num dos fios que dividem os pares.
        let cods = textos
            .iter()
            .map(|t| {
                self.tok
                    .encode((consulta.to_string(), t.clone()), true)
                    .map_err(|x| format!("tokenizador: {x}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (saida, _, b, _) = rodar(&self.plano, &self.entradas, &cods, self.max_tokens)?;
        let l = saida[0]
            .to_plain_array_view::<f32>()
            .map_err(|x| format!("modelo ONNX: {x}"))?;
        let por = l.len() / b.max(1);
        let plano = l
            .as_slice()
            .map(<[f32]>::to_vec)
            .unwrap_or_else(|| l.iter().copied().collect());
        // Uma nota por par (ou duas classes: a última é "relevante").
        Ok((0..b).map(|i| plano[i * por + por - 1]).collect())
    }

    /// Os pares divididos entre os núcleos (o tract roda cada passo num fio só): com 4
    /// núcleos, 20 pares levam perto de um quarto do tempo.
    fn notas(&self, consulta: &str, textos: &[String]) -> Result<Vec<f32>, String> {
        let mut ordem: Vec<usize> = (0..textos.len()).collect();
        ordem.sort_by_key(|&i| textos[i].len());
        let nucleos = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .clamp(1, 8);
        let lote = textos.len().div_ceil(nucleos).clamp(1, 8);
        let lotes: Vec<&[usize]> = ordem.chunks(lote).collect();
        let resultados: Vec<Result<Vec<f32>, String>> = std::thread::scope(|s| {
            let fios: Vec<_> = lotes
                .iter()
                .map(|l| {
                    s.spawn(|| {
                        let ts: Vec<String> = l.iter().map(|&k| textos[k].clone()).collect();
                        self.lote(consulta, &ts)
                    })
                })
                .collect();
            fios.into_iter()
                .map(|f| {
                    f.join()
                        .unwrap_or_else(|_| Err("reordenador: fio caiu".into()))
                })
                .collect()
        });
        let mut out = vec![f32::MIN; textos.len()];
        for (l, r) in lotes.iter().zip(resultados) {
            for (&k, nota) in l.iter().zip(r?) {
                out[k] = nota;
            }
        }
        Ok(out)
    }
}

/// O reordenador local, carregado (e baixado, se permitido) no primeiro uso.
pub struct Reordenador {
    espec: EspecificacaoReordenador,
    pasta: PathBuf,
    url_base: String,
    pode_baixar: bool,
    motor: tokio::sync::OnceCell<Arc<MotorPares>>,
}

impl Reordenador {
    pub fn com(
        espec: EspecificacaoReordenador,
        pasta_modelos: &Path,
        pode_baixar: bool,
        url_base: Option<String>,
    ) -> Reordenador {
        Reordenador {
            espec,
            pasta: pasta_modelos.join(espec.id),
            url_base: url_base
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| espec.url_base.to_string()),
            pode_baixar,
            motor: tokio::sync::OnceCell::new(),
        }
    }

    /// Um por pasta, para o gateway e as ferramentas dividirem o modelo carregado.
    pub fn compartilhado(
        espec: EspecificacaoReordenador,
        pasta_modelos: &Path,
        pode_baixar: bool,
        url_base: Option<String>,
    ) -> Arc<Reordenador> {
        type Todos = Mutex<Vec<(PathBuf, Arc<Reordenador>)>>;
        static TODOS: OnceLock<Todos> = OnceLock::new();
        let mut v = TODOS
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let chave = pasta_modelos.join(espec.id);
        if let Some((_, r)) = v.iter().find(|(p, _)| *p == chave) {
            return r.clone();
        }
        let r = Arc::new(Reordenador::com(
            espec,
            pasta_modelos,
            pode_baixar,
            url_base,
        ));
        v.push((chave, r.clone()));
        r
    }

    pub fn especificacao(&self) -> &EspecificacaoReordenador {
        &self.espec
    }

    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    pub fn presente(&self) -> bool {
        [self.espec.onnx, self.espec.tokenizador].iter().all(|a| {
            std::fs::metadata(self.pasta.join(a.nome))
                .map(|m| m.len() == a.bytes)
                .unwrap_or(false)
        })
    }

    pub async fn garantir(&self) -> Result<(), String> {
        garantir_arquivos(
            self.espec.id,
            &self.pasta,
            &self.url_base,
            self.pode_baixar,
            &[self.espec.tokenizador, self.espec.onnx],
        )
        .await
    }

    async fn motor(&self) -> Result<Arc<MotorPares>, String> {
        self.motor
            .get_or_try_init(|| async {
                self.garantir().await?;
                let pasta = self.pasta.clone();
                let e = self.espec;
                let m = tokio::task::spawn_blocking(move || {
                    let tok = carregar_tokenizador(&pasta.join(e.tokenizador.nome), e.max_tokens)?;
                    let (plano, entradas) = carregar_plano(&pasta.join(e.onnx.nome))?;
                    Ok::<_, String>(MotorPares {
                        tok,
                        plano,
                        entradas,
                        max_tokens: e.max_tokens,
                    })
                })
                .await
                .map_err(|e| e.to_string())??;
                Ok::<_, String>(Arc::new(m))
            })
            .await
            .cloned()
    }
}

#[async_trait]
impl crate::Reordenar for Reordenador {
    fn nome(&self) -> String {
        self.espec.nome.to_string()
    }

    async fn notas(&self, consulta: &str, textos: &[String]) -> Result<Vec<f32>, String> {
        if textos.is_empty() {
            return Ok(vec![]);
        }
        let m = self.motor().await?;
        let c = consulta.to_string();
        let ts = textos.to_vec();
        tokio::task::spawn_blocking(move || m.notas(&c, &ts))
            .await
            .map_err(|e| e.to_string())?
    }
}

/// SHA-256 de um arquivo (para quem prepara um espelho do modelo).
pub fn sha256_de(caminho: &Path) -> Result<String, String> {
    sha256_arquivo(caminho)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::get;

    #[test]
    fn janelas_da_secao() {
        assert_eq!(dividir(&[10, 10, 10], 50), [(0..3, 0)]);
        assert_eq!(
            dividir(&[20, 20, 20, 20], 50),
            [(0..2, 0), (1..3, 2), (2..4, 3)]
        );
        // A parte gigante fica sozinha, e a seguinte não a repete.
        assert_eq!(
            dividir(&[10, 90, 10], 50),
            [(0..1, 0), (1..2, 1), (2..3, 2)]
        );
        assert_eq!(dividir(&[], 50), []);
    }

    /// Um `MatMulInteger` u8 x u8 com pontos zero (gerado com o pacote `onnx`): depois da
    /// troca para i8 o resultado é o mesmo, inteiro por inteiro.
    #[test]
    fn pesos_u8_viram_i8_sem_mudar_o_produto() {
        let bytes: &[u8] = include_bytes!("teste/mmi_u8.onnx");
        let rodar = |converter: bool| {
            let mut m = tract_onnx::onnx()
                .model_for_read(&mut std::io::Cursor::new(bytes))
                .unwrap();
            let n = if converter {
                pesos_u8_para_i8(&mut m).unwrap()
            } else {
                0
            };
            let a = tract_ndarray::Array2::<u8>::from_shape_fn((3, 8), |(i, j)| {
                (i * 97 + j * 31) as u8
            });
            let r = m
                .into_optimized()
                .unwrap()
                .into_runnable()
                .unwrap()
                .run(tvec!(a.into_tensor().into()))
                .unwrap();
            let v: Vec<i32> = r[0]
                .to_plain_array_view::<i32>()
                .unwrap()
                .iter()
                .copied()
                .collect();
            (n, v)
        };
        let (_, antes) = rodar(false);
        let (n, depois) = rodar(true);
        assert_eq!(n, 2, "o peso e o ponto zero dele");
        assert_eq!(antes, depois);
        assert!(antes.iter().any(|&x| x != 0));
    }

    fn falso(conteudo: &[u8]) -> ArquivoModelo {
        let sha = format!("{:x}", Sha256::digest(conteudo));
        ArquivoModelo {
            nome: "a.bin",
            remoto: "a.bin",
            sha256: Box::leak(sha.into_boxed_str()),
            bytes: conteudo.len() as u64,
        }
    }

    async fn servidor(corpo: &'static [u8]) -> String {
        let app = axum::Router::new().route("/a.bin", get(move || async move { corpo }));
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        format!("http://{end}")
    }

    #[tokio::test]
    async fn baixa_e_confere_o_hash() {
        let base = servidor(b"conteudo do modelo").await;
        let d = tempfile::tempdir().unwrap();
        let a = falso(b"conteudo do modelo");
        let destino = d.path().join("x/a.bin");
        baixar_arquivo(
            &reqwest::Client::new(),
            &format!("{base}/a.bin"),
            &destino,
            &a,
        )
        .await
        .unwrap();
        assert_eq!(std::fs::read(&destino).unwrap(), b"conteudo do modelo");
    }

    #[tokio::test]
    async fn arquivo_trocado_nao_entra() {
        let base = servidor(b"outro conteudo!!!!").await;
        let d = tempfile::tempdir().unwrap();
        let a = falso(b"conteudo do modelo");
        let destino = d.path().join("a.bin");
        let e = baixar_arquivo(
            &reqwest::Client::new(),
            &format!("{base}/a.bin"),
            &destino,
            &a,
        )
        .await
        .unwrap_err();
        assert!(e.contains("não confere"), "{e}");
        assert!(!destino.exists());
        assert!(!destino.with_extension("parcial").exists());
    }

    #[tokio::test]
    async fn sem_modelo_e_sem_download_explica() {
        let d = tempfile::tempdir().unwrap();
        let l = Local::novo(d.path(), false, None);
        assert!(!l.presente());
        let e = l.vetores(&["oi".into()]).await.unwrap_err();
        assert!(e.contains("zylos modelos baixar"), "{e}");
    }

    #[test]
    fn pasta_padrao() {
        let amb = |k: &str| (k == "HOME").then(|| "/casa".to_string());
        assert_eq!(pasta_modelos(&amb), PathBuf::from("/casa/.zylos/modelos"));
        let amb = |k: &str| (k == "ZYLOS_MODELOS_DIR").then(|| "/m".to_string());
        assert_eq!(pasta_modelos(&amb), PathBuf::from("/m"));
        // Ambiente sem casa nenhuma não vira caminho relativo à pasta atual.
        if std::env::var_os("USERPROFILE").is_some() || std::env::var_os("HOME").is_some() {
            assert!(pasta_modelos(&|_| None).is_absolute());
        }
    }
}
