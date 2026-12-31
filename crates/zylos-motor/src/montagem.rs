//! Montagem do `ModeloMotor` (tronco, sem a camada MTP) a partir do GGUF real do Qwen4-35B-A3B.
//!
//! Lê os tensores do arquivo através do `crate::carregador::Leitor`, conferindo
//! formas e tipos, e devolve o modelo pronto para a passada. Pesos grandes ficam
//! no formato do arquivo (blocos quantizados); só vetores pequenos viram `f32`.

use crate::atencao::PesosAtencaoMotor;
use crate::blocos::{MatrizBlocos, TipoBloco};
use crate::carregador::{ConfigQwen4, ErroCarregar, Leitor};
use crate::especular::PesosMtpMotor;
use crate::fusao_ple::PesosPleMotor;
use crate::gdn::{LayoutGdn, PesosGdnMotor};
use crate::hiperconexoes::PesosHcMotor;
use crate::indexador::PesosIndexadorMotor;
use crate::linear::Linear;
use crate::moe::{CamadaMoeQ4k, EspecialistaQ4k};
use crate::sob_demanda::{ArquivoEspecialistas, FonteArquivo, LocalEspecialista, Trecho};
use crate::tronco::{CamadaMotor, EmbedNoArquivo, MisturaMotor, ModeloMotor};
use std::sync::Arc;

// peça solta: modelo inteiro na memória, para os testes contra o gabarito; o servidor usa `montar_no_disco`
/// Monta o `ModeloMotor` completo a partir do leitor e da configuração.
pub fn montar<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    c: &ConfigQwen4,
) -> Result<ModeloMotor, ErroCarregar> {
    montar_com(l, c, None)
}

/// Como [`montar`], mas os especialistas roteados não são lidos agora: cada
/// camada guarda só onde eles estão no arquivo e os lê de `arquivo` (com o
/// cache dele) quando o roteador os escolhe. O resto do modelo vai para a RAM.
pub fn montar_no_disco<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    c: &ConfigQwen4,
    arquivo: Arc<ArquivoEspecialistas>,
) -> Result<ModeloMotor, ErroCarregar> {
    montar_com(l, c, Some(&arquivo))
}

fn montar_com<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    c: &ConfigQwen4,
    disco: Option<&Arc<ArquivoEspecialistas>>,
) -> Result<ModeloMotor, ErroCarregar> {
    let mut camadas = Vec::with_capacity(c.camadas);
    for i in 0..c.camadas {
        camadas.push(montar_camada(l, c, i, disco)?);
    }
    let lm_head = if l.tem("output.weight") {
        l.linear("output.weight", c.vocab, c.dim)?
    } else {
        l.linear("token_embd.weight", c.vocab, c.dim)?
    };
    // Com o modelo no disco e uma cabeça própria, a tabela de embeddings fica
    // no arquivo: cada palavra lê só a sua linha.
    let (embed, embed_no_arquivo) = match disco {
        Some(arquivo) if l.tem("output.weight") => {
            let tabela = trecho(l, "token_embd.weight", 0, c.vocab)?;
            if tabela.colunas != c.dim {
                return Err(ErroCarregar::Metadado(format!(
                    "token_embd.weight com {} colunas, esperado {}",
                    tabela.colunas, c.dim
                )));
            }
            let vazia = Linear::f32(&[], 0, c.dim)
                .map_err(|e| ErroCarregar::Metadado(format!("embed vazio: {e:?}")))?;
            (
                vazia,
                Some(EmbedNoArquivo {
                    arquivo: Arc::clone(arquivo),
                    tabela,
                }),
            )
        }
        _ => (l.linear("token_embd.weight", c.vocab, c.dim)?, None),
    };
    let hc_saida = montar_hc(l, "output_hc", c)?;
    Ok(ModeloMotor {
        dim: c.dim,
        hc: c.hc,
        vocab: c.vocab,
        embed,
        embed_no_arquivo,
        camadas,
        hc_saida,
        lm_head,
    })
}

/// Monta a camada de rascunho (MTP, `blk.{camadas}`, a primeira depois do
/// tronco). `None` quando o arquivo não tem camada MTP. Com `disco`, os
/// especialistas dela também ficam no arquivo, como os do tronco.
pub fn montar_mtp<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    c: &ConfigQwen4,
    disco: Option<&Arc<ArquivoEspecialistas>>,
) -> Result<Option<PesosMtpMotor>, ErroCarregar> {
    if c.camadas_mtp == 0 {
        return Ok(None);
    }
    let i = c.camadas;
    let p = format!("blk.{i}.");
    let enorm = l.vetor(&format!("{p}nextn.enorm.weight"), c.dim)?;
    let hnorm = l.vetor(&format!("{p}nextn.hnorm.weight"), c.hc * c.dim)?;
    let eh_proj = l.linear(&format!("{p}nextn.eh_proj.weight"), c.dim, 2 * c.dim)?;
    let camada = montar_camada(l, c, i, disco)?;
    let hc_cabeca = montar_hc(l, &format!("{p}nextn.hc_head"), c)?;
    Ok(Some(PesosMtpMotor {
        enorm,
        hnorm,
        eh_proj,
        camada,
        hc_cabeca,
        eps: c.eps,
    }))
}

/// Monta uma camada do tronco: PLE (se aplicável), hiperconexões, mistura
/// (GDN ou atenção) e MoE.
fn montar_camada<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    c: &ConfigQwen4,
    i: usize,
    disco: Option<&Arc<ArquivoEspecialistas>>,
) -> Result<CamadaMotor, ErroCarregar> {
    let p = format!("blk.{i}.");
    let ple = if c.ple_camadas.contains(&i) {
        Some(montar_ple(l, &p, c)?)
    } else {
        None
    };
    let hc_atencao = montar_hc(l, &format!("{p}hc_attn"), c)?;
    let mistura = montar_mistura(l, &p, c, i)?;
    let hc_ffn = montar_hc(l, &format!("{p}hc_ffn"), c)?;
    let moe = montar_moe(l, &p, c, i, disco)?;
    Ok(CamadaMotor {
        ple,
        hc_atencao,
        mistura,
        hc_ffn,
        moe,
    })
}

/// Monta as hiperconexões de um prefixo (`attn_hc`, `ffn_hc` ou `output_hc`).
fn montar_hc<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    prefixo: &str,
    c: &ConfigQwen4,
) -> Result<PesosHcMotor, ErroCarregar> {
    let norm = l.vetor(&format!("{prefixo}_norm.weight"), c.hc * c.dim)?;
    let hc_dim = c.hc * c.dim;
    let down = if l.tem(&format!("{prefixo}_down_inject.weight")) {
        l.linear(
            &format!("{prefixo}_down_inject.weight"),
            c.posto_hc + c.hc,
            hc_dim,
        )?
    } else {
        let down = l.matriz(&format!("{prefixo}_down.weight"))?;
        let inject = if l.tem(&format!("{prefixo}_inject.weight")) {
            Some(l.matriz(&format!("{prefixo}_inject.weight"))?)
        } else {
            None
        };
        oferecer_a_placa(juntar_down(
            &down,
            inject.as_ref(),
            c.posto_hc,
            c.hc,
            hc_dim,
        )?)
    };
    let up = l.linear(&format!("{prefixo}_up.weight"), hc_dim, c.posto_hc)?;
    let pesos = PesosHcMotor {
        norm,
        down,
        up,
        hc: c.hc,
        dim: c.dim,
        posto: c.posto_hc,
        eps: c.eps,
    };
    // Com uma placa instalada, a mistura inteira roda lá (uma ida e volta).
    crate::acelerador::oferecer_hc(&pesos);
    Ok(pesos)
}

/// Junta `down` (posto linhas) e `inject` (hc linhas) numa única matriz de
/// `posto + hc` linhas. Sem `inject`, as últimas `hc` linhas são zeros.
/// Função pura, testável sem arquivo GGUF.
fn juntar_down(
    down: &MatrizBlocos,
    inject: Option<&MatrizBlocos>,
    posto: usize,
    hc: usize,
    hc_dim: usize,
) -> Result<Linear, ErroCarregar> {
    if down.linhas() != posto || down.colunas() != hc_dim {
        return Err(ErroCarregar::Forma {
            nome: "down".to_string(),
            esperado: format!("{posto} x {hc_dim}"),
            recebido: format!("{} x {}", down.linhas(), down.colunas()),
        });
    }
    let mut dados = down.desquantizada()?;
    match inject {
        Some(inject) => {
            if inject.linhas() != hc || inject.colunas() != hc_dim {
                return Err(ErroCarregar::Forma {
                    nome: "inject".to_string(),
                    esperado: format!("{hc} x {hc_dim}"),
                    recebido: format!("{} x {}", inject.linhas(), inject.colunas()),
                });
            }
            dados.extend_from_slice(&inject.desquantizada()?);
        }
        None => {
            dados.resize(posto * hc_dim + hc * hc_dim, 0.0);
        }
    }
    // Com placa, vira matriz de blocos F32: assim ela sobe e a mistura inteira
    // (a da saída também) roda lá. Sem placa, fica a projeção f32 de sempre.
    if crate::acelerador::ocupacao().is_some() {
        let bytes: Vec<u8> = dados.iter().flat_map(|v| v.to_le_bytes()).collect();
        if let Ok(m) = MatrizBlocos::nova(TipoBloco::F32, posto + hc, hc_dim, bytes) {
            return Ok(Linear::Blocos(m));
        }
    }
    Ok(Linear::f32(&dados, posto + hc, hc_dim)?)
}

/// Monta a mistura de uma camada: atenção se há `attn_q.weight`, senão GDN.
/// Discordância com `c.recorrente[i]` vira `Metadado`.
fn montar_mistura<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
    i: usize,
) -> Result<MisturaMotor, ErroCarregar> {
    let eh_atencao = l.tem(&format!("{p}attn_q.weight"));
    if eh_atencao == c.recorrente[i] {
        return Err(ErroCarregar::Metadado(format!(
            "camada {i}: presença de attn_q.weight ({eh_atencao}) discorda de recorrente ({})",
            c.recorrente[i]
        )));
    }
    if eh_atencao {
        Ok(MisturaMotor::Atencao(montar_atencao(l, p, c, i)?))
    } else {
        Ok(MisturaMotor::Gdn(montar_gdn(l, p, c)?))
    }
}

/// Monta os pesos de uma camada GDN.
fn montar_gdn<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
) -> Result<PesosGdnMotor, ErroCarregar> {
    let canais = 2 * c.hk * c.dk + c.hv * c.dv;
    let (w_qkv, w_z) = if l.tem(&format!("{p}attn_qkv_gate.weight")) {
        let matriz = l.matriz(&format!("{p}attn_qkv_gate.weight"))?;
        let w_qkv = matriz.linhas_de(0, canais)?;
        let w_z = matriz.linhas_de(canais, c.hv * c.dv)?;
        (
            oferecer_a_placa(Linear::Blocos(w_qkv)),
            oferecer_a_placa(Linear::Blocos(w_z)),
        )
    } else {
        (
            l.linear(&format!("{p}attn_qkv.weight"), canais, c.dim)?,
            l.linear(&format!("{p}attn_gate.weight"), c.hv * c.dv, c.dim)?,
        )
    };
    let (w_a, w_b) = if l.tem(&format!("{p}ssm_beta_alpha.weight")) {
        let matriz = l.matriz(&format!("{p}ssm_beta_alpha.weight"))?;
        let w_b = matriz.linhas_de(0, c.hv)?;
        let w_a = matriz.linhas_de(c.hv, c.hv)?;
        (
            oferecer_a_placa(Linear::Blocos(w_a)),
            oferecer_a_placa(Linear::Blocos(w_b)),
        )
    } else {
        (
            l.linear(&format!("{p}ssm_alpha.weight"), c.hv, c.dim)?,
            l.linear(&format!("{p}ssm_beta.weight"), c.hv, c.dim)?,
        )
    };
    let conv = l.vetor(&format!("{p}ssm_conv1d.weight"), c.conv_kernel * canais)?;
    let ssm_a = l.vetor(&format!("{p}ssm_a"), c.hv)?;
    let a_log = a_log_de(&ssm_a)?;
    let dt_bias = l.vetor(&format!("{p}ssm_dt.bias"), c.hv)?;
    let w_norm = l.vetor(&format!("{p}ssm_norm.weight"), c.dv)?;
    let w_out = l.linear(&format!("{p}ssm_out.weight"), c.dim, c.hv * c.dv)?;
    let pesos = PesosGdnMotor {
        dim: c.dim,
        hk: c.hk,
        hv: c.hv,
        dk: c.dk,
        dv: c.dv,
        layout: LayoutGdn::Gguf,
        w_qkv,
        w_z,
        w_a,
        w_b,
        conv,
        a_log,
        dt_bias,
        w_norm,
        w_out,
        eps: c.eps,
    };
    // Com uma placa instalada, a camada inteira (e o estado dela) mora lá.
    crate::acelerador::oferecer_gdn(&pesos);
    Ok(pesos)
}

/// Converte os valores `ssm_a` do arquivo (que guardam `-exp(A_log)`) em
/// `a_log[h] = ln(-ssm_a[h])`. Valor `>= 0` ou não finito vira `Metadado`.
fn a_log_de(ssm_a: &[f32]) -> Result<Vec<f32>, ErroCarregar> {
    let mut a_log = Vec::with_capacity(ssm_a.len());
    for (h, &v) in ssm_a.iter().enumerate() {
        if !v.is_finite() || v >= 0.0 {
            return Err(ErroCarregar::Metadado(format!(
                "ssm_a[{h}] = {v} deve ser negativo e finito"
            )));
        }
        a_log.push((-v).ln());
    }
    Ok(a_log)
}

/// Monta os pesos de uma camada de atenção (com indexador opcional).
fn montar_atencao<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
    i: usize,
) -> Result<PesosAtencaoMotor, ErroCarregar> {
    let w_q = l.linear(
        &format!("{p}attn_q.weight"),
        c.cabecas_q * 2 * c.dim_cabeca,
        c.dim,
    )?;
    let w_k = l.linear(
        &format!("{p}attn_k.weight"),
        c.cabecas_kv * c.dim_cabeca,
        c.dim,
    )?;
    let w_v = l.linear(
        &format!("{p}attn_v.weight"),
        c.cabecas_kv * c.dim_cabeca,
        c.dim,
    )?;
    let w_o = l.linear(
        &format!("{p}attn_output.weight"),
        c.dim,
        c.cabecas_q * c.dim_cabeca,
    )?;
    let w_q_norm = l.vetor(&format!("{p}attn_q_norm.weight"), c.dim_cabeca)?;
    let w_k_norm = l.vetor(&format!("{p}attn_k_norm.weight"), c.dim_cabeca)?;
    let indexador = if l.tem(&format!("{p}indexer.q_proj.weight")) {
        Some(montar_indexador(l, p, c, i)?)
    } else {
        None
    };
    Ok(PesosAtencaoMotor {
        dim: c.dim,
        cabecas_q: c.cabecas_q,
        cabecas_kv: c.cabecas_kv,
        dim_cabeca: c.dim_cabeca,
        dim_saida: c.dim_cabeca,
        fracao_rope: c.rope_dim as f32 / c.dim_cabeca as f32,
        theta: c.theta,
        eps: c.eps,
        w_q,
        w_k,
        w_v,
        w_o,
        w_q_norm,
        w_k_norm,
        indexador,
    })
}

/// Monta os pesos do indexador de uma camada de atenção.
fn montar_indexador<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
    i: usize,
) -> Result<PesosIndexadorMotor, ErroCarregar> {
    let q_proj = l.linear(
        &format!("{p}indexer.q_proj.weight"),
        c.idx_cabecas * c.idx_dim,
        c.dim,
    )?;
    let k_proj = l.linear(&format!("{p}indexer.k_proj.weight"), c.idx_dim, c.dim)?;
    let q_norm = l.vetor(&format!("{p}indexer.q_norm.weight"), c.idx_dim)?;
    let k_norm = l.vetor(&format!("{p}indexer.k_norm.weight"), c.idx_dim)?;
    Ok(PesosIndexadorMotor {
        dim: c.dim,
        cabecas: c.idx_cabecas,
        dim_cabeca: c.idx_dim,
        q_proj,
        k_proj,
        q_norm,
        k_norm,
        eps: c.eps,
        top_k: c.idx_top_k,
        kpool: c.compress[i],
        theta: c.theta,
        fracao_rope: c.rope_dim as f32 / c.idx_dim as f32,
    })
}

/// Monta os pesos PLE de uma camada.
fn montar_ple<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
) -> Result<PesosPleMotor, ErroCarregar> {
    let hc_dim = c.hc * c.dim;
    let ple_key = l.linear(&format!("{p}ple_key.weight"), hc_dim, c.ple_dim)?;
    let ple_value = l.linear(&format!("{p}ple_value.weight"), c.dim, c.ple_dim)?;
    let norm_key = l.vetor(&format!("{p}ple_norm_key.weight"), hc_dim)?;
    let norm_query = l.vetor(&format!("{p}ple_norm_query.weight"), hc_dim)?;
    let norm_conv = l.vetor(&format!("{p}ple_norm_conv.weight"), hc_dim)?;
    let conv1d = l.vetor(&format!("{p}ple_conv1d.weight"), 4 * hc_dim)?;
    Ok(PesosPleMotor {
        ple_key,
        ple_value,
        norm_key,
        norm_query,
        norm_conv,
        conv1d,
        dim: c.dim,
        hc: c.hc,
        dim_chave: c.ple_dim,
        eps: c.eps,
    })
}

/// Monta a MoE de uma camada: roteador, especialistas e compartilhado.
fn montar_moe<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
    camada: usize,
    disco: Option<&Arc<ArquivoEspecialistas>>,
) -> Result<CamadaMoeQ4k, ErroCarregar> {
    let roteador = l.vetor(&format!("{p}ffn_gate_inp.weight"), c.especialistas * c.dim)?;
    let fusos = l.tem(&format!("{p}ffn_gate_up_exps.weight"));
    if let Some(arquivo) = disco {
        let locais = locais_especialistas(l, p, c, fusos)?;
        let camada = u16::try_from(camada)
            .map_err(|_| ErroCarregar::Metadado(format!("camada {camada} fora de u16")))?;
        let fonte = FonteArquivo::nova(Arc::clone(arquivo), camada, c.dim, locais)?;
        let compartilhado = montar_compartilhado(l, p, c)?;
        let portao = l.vetor(&format!("{p}ffn_gate_inp_shexp.weight"), c.dim)?;
        return Ok(CamadaMoeQ4k::com_fonte(
            roteador,
            Arc::new(fonte),
            c.top_k,
            compartilhado,
            portao,
            c.dim,
        )?);
    }
    let especialistas = if fusos {
        montar_especialistas_fusos(l, p, c)?
    } else {
        montar_especialistas_separados(l, p, c)?
    };
    let compartilhado = montar_compartilhado(l, p, c)?;
    let portao = l.vetor(&format!("{p}ffn_gate_inp_shexp.weight"), c.dim)?;
    Ok(CamadaMoeQ4k::nova(
        roteador,
        especialistas,
        c.top_k,
        compartilhado,
        portao,
        c.dim,
    )?)
}

/// Onde estão, no arquivo, as três matrizes de cada especialista roteado da
/// camada `camada` (`blk.{camada}.`), sem ler os pesos. Serve para copiar os
/// especialistas do GGUF para outro arquivo (o armário, 68.4).
pub fn locais_dos_especialistas<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    c: &ConfigQwen4,
    camada: usize,
) -> Result<Vec<LocalEspecialista>, ErroCarregar> {
    let p = format!("blk.{camada}.");
    let fusos = l.tem(&format!("{p}ffn_gate_up_exps.weight"));
    locais_especialistas(l, &p, c, fusos)
}

/// Onde estão, no arquivo, as três matrizes de cada especialista roteado.
/// Mesmo recorte de linhas de [`montar_especialistas_fusos`] e
/// [`montar_especialistas_separados`], sem ler os pesos.
fn locais_especialistas<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
    fusos: bool,
) -> Result<Vec<LocalEspecialista>, ErroCarregar> {
    let nome_baixo = format!("{p}ffn_down_exps.weight");
    conferir_dims(l, &nome_baixo, &[c.ff, c.dim, c.especialistas])?;
    let mut locais = Vec::with_capacity(c.especialistas);
    if fusos {
        let nome = format!("{p}ffn_gate_up_exps.weight");
        conferir_dims(l, &nome, &[c.dim, 2 * c.ff, c.especialistas])?;
        for e in 0..c.especialistas {
            locais.push(LocalEspecialista {
                porta: trecho(l, &nome, e * 2 * c.ff, c.ff)?,
                cima: trecho(l, &nome, e * 2 * c.ff + c.ff, c.ff)?,
                baixo: trecho(l, &nome_baixo, e * c.dim, c.dim)?,
            });
        }
    } else {
        let nome_porta = format!("{p}ffn_gate_exps.weight");
        let nome_cima = format!("{p}ffn_up_exps.weight");
        conferir_dims(l, &nome_porta, &[c.dim, c.ff, c.especialistas])?;
        conferir_dims(l, &nome_cima, &[c.dim, c.ff, c.especialistas])?;
        for e in 0..c.especialistas {
            locais.push(LocalEspecialista {
                porta: trecho(l, &nome_porta, e * c.ff, c.ff)?,
                cima: trecho(l, &nome_cima, e * c.ff, c.ff)?,
                baixo: trecho(l, &nome_baixo, e * c.dim, c.dim)?,
            });
        }
    }
    Ok(locais)
}

/// Oferece à placa de vídeo (se houver uma instalada) uma matriz que não é
/// de especialista: as que todo token usa ficam lá, os especialistas não.
fn oferecer_a_placa(l: Linear) -> Linear {
    if let Linear::Blocos(m) = &l {
        crate::acelerador::oferecer(m);
    }
    l
}

/// `linhas` linhas do tensor `nome` a partir da linha `inicio`, como posição
/// absoluta no arquivo (início do tensor + `inicio` × bytes da linha).
fn trecho<R: std::io::Read + std::io::Seek>(
    l: &Leitor<R>,
    nome: &str,
    inicio: usize,
    linhas: usize,
) -> Result<Trecho, ErroCarregar> {
    let info = l
        .gguf()
        .tensor(nome)
        .ok_or_else(|| ErroCarregar::Falta(nome.to_string()))?;
    let tipo = TipoBloco::de_ggml(info.tipo).ok_or(ErroCarregar::Tipo {
        nome: nome.to_string(),
        codigo: info.tipo,
    })?;
    let colunas = info
        .dims
        .first()
        .and_then(|&d| usize::try_from(d).ok())
        .unwrap_or(0);
    let fora = || ErroCarregar::Metadado(format!("tensor {nome}: trecho na linha {inicio} fora"));
    let bytes_da_linha = tipo.bytes_da_linha(colunas).ok_or_else(fora)?;
    let fim = inicio
        .checked_add(linhas)
        .and_then(|f| f.checked_mul(bytes_da_linha))
        .and_then(|f| u64::try_from(f).ok())
        .ok_or_else(fora)?;
    if fim > info.bytes {
        return Err(fora());
    }
    let desloc = u64::try_from(inicio * bytes_da_linha).map_err(|_| fora())?;
    let posicao = info.posicao.checked_add(desloc).ok_or_else(fora)?;
    Ok(Trecho {
        tipo,
        posicao,
        linhas,
        colunas,
    })
}

/// Especialistas a partir de `ffn_gate_up_exps.weight` (dims `[dim, 2*ff, E]`):
/// cada especialista ocupa `2*ff` linhas, porta nas primeiras `ff` e cima nas
/// seguintes. `ffn_down_exps.weight` (dims `[ff, dim, E]`) dá o baixo.
fn montar_especialistas_fusos<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
) -> Result<Vec<EspecialistaQ4k>, ErroCarregar> {
    let nome = format!("{p}ffn_gate_up_exps.weight");
    conferir_dims(l, &nome, &[c.dim, 2 * c.ff, c.especialistas])?;
    let matriz = l.matriz(&nome)?;
    let nome_baixo = format!("{p}ffn_down_exps.weight");
    conferir_dims(l, &nome_baixo, &[c.ff, c.dim, c.especialistas])?;
    let baixo = l.matriz(&nome_baixo)?;
    let mut especialistas = Vec::with_capacity(c.especialistas);
    for e in 0..c.especialistas {
        let porta = Linear::Blocos(matriz.linhas_de(e * 2 * c.ff, c.ff)?);
        let cima = Linear::Blocos(matriz.linhas_de(e * 2 * c.ff + c.ff, c.ff)?);
        let baixo = Linear::Blocos(baixo.linhas_de(e * c.dim, c.dim)?);
        especialistas.push(EspecialistaQ4k::de_lineares(porta, cima, baixo)?);
    }
    Ok(especialistas)
}

/// Especialistas a partir de `ffn_gate_exps.weight` e `ffn_up_exps.weight`
/// (dims `[dim, ff, E]` cada) e `ffn_down_exps.weight` (dims `[ff, dim, E]`).
fn montar_especialistas_separados<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
) -> Result<Vec<EspecialistaQ4k>, ErroCarregar> {
    let nome_porta = format!("{p}ffn_gate_exps.weight");
    conferir_dims(l, &nome_porta, &[c.dim, c.ff, c.especialistas])?;
    let porta = l.matriz(&nome_porta)?;
    let nome_cima = format!("{p}ffn_up_exps.weight");
    conferir_dims(l, &nome_cima, &[c.dim, c.ff, c.especialistas])?;
    let cima = l.matriz(&nome_cima)?;
    let nome_baixo = format!("{p}ffn_down_exps.weight");
    conferir_dims(l, &nome_baixo, &[c.ff, c.dim, c.especialistas])?;
    let baixo = l.matriz(&nome_baixo)?;
    let mut especialistas = Vec::with_capacity(c.especialistas);
    for e in 0..c.especialistas {
        let porta = Linear::Blocos(porta.linhas_de(e * c.ff, c.ff)?);
        let cima = Linear::Blocos(cima.linhas_de(e * c.ff, c.ff)?);
        let baixo = Linear::Blocos(baixo.linhas_de(e * c.dim, c.dim)?);
        especialistas.push(EspecialistaQ4k::de_lineares(porta, cima, baixo)?);
    }
    Ok(especialistas)
}

/// Especialista compartilhado: `ffn_gate_shexp`/`ffn_up_shexp` (ff_comp × dim)
/// e `ffn_down_shexp` (dim × ff_comp).
fn montar_compartilhado<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    p: &str,
    c: &ConfigQwen4,
) -> Result<EspecialistaQ4k, ErroCarregar> {
    let porta = l.linear(&format!("{p}ffn_gate_shexp.weight"), c.ff_comp, c.dim)?;
    let cima = l.linear(&format!("{p}ffn_up_shexp.weight"), c.ff_comp, c.dim)?;
    let baixo = l.linear(&format!("{p}ffn_down_shexp.weight"), c.dim, c.ff_comp)?;
    Ok(EspecialistaQ4k::de_lineares(porta, cima, baixo)?)
}

/// Confere as dimensões de um tensor com `l.dims`; `Forma` se diferirem.
fn conferir_dims<R: std::io::Read + std::io::Seek>(
    l: &mut Leitor<R>,
    nome: &str,
    esperado: &[usize],
) -> Result<(), ErroCarregar> {
    let recebido = l.dims(nome)?;
    if recebido.as_slice() != esperado {
        return Err(ErroCarregar::Forma {
            nome: nome.to_string(),
            esperado: esperado
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" x "),
            recebido: recebido
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" x "),
        });
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::blocos::TipoBloco;

    /// Monta uma `MatrizBlocos` F32 a partir de valores `f32` em ordem de
    /// leitura (linha a linha), como o arquivo guarda.
    fn matriz_f32(linhas: usize, colunas: usize, valores: &[f32]) -> MatrizBlocos {
        let mut bytes = Vec::with_capacity(valores.len() * 4);
        for &v in valores {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        MatrizBlocos::nova(TipoBloco::F32, linhas, colunas, bytes).unwrap()
    }

    #[test]
    fn a_log_de_converte_valores_conhecidos() {
        let resultado = a_log_de(&[-1.0, -std::f32::consts::E, -0.5]).unwrap();
        assert_eq!(resultado.len(), 3);
        assert!((resultado[0] - 0.0).abs() < 1e-6);
        assert!((resultado[1] - 1.0).abs() < 1e-6);
        assert!((resultado[2] - 0.5f32.ln()).abs() < 1e-6);
    }

    #[test]
    fn a_log_de_rejeita_zero() {
        assert!(a_log_de(&[-1.0, 0.0]).is_err());
    }

    #[test]
    fn a_log_de_rejeita_positivo() {
        assert!(a_log_de(&[1.0]).is_err());
    }

    #[test]
    fn a_log_de_rejeita_nao_finito() {
        assert!(a_log_de(&[f32::NAN]).is_err());
        assert!(a_log_de(&[f32::INFINITY]).is_err());
    }

    #[test]
    fn juntar_down_com_inject() {
        let down = matriz_f32(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let inject = matriz_f32(1, 2, &[5.0, 6.0]);
        let linear = juntar_down(&down, Some(&inject), 2, 1, 2).unwrap();
        assert_eq!(linear.linhas(), 3);
        assert_eq!(linear.colunas(), 2);
        let dados: Vec<f32> = (0..3).flat_map(|i| linear.linha(i).unwrap()).collect();
        assert_eq!(dados, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    }

    #[test]
    fn juntar_down_sem_inject_usa_zeros() {
        let down = matriz_f32(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let linear = juntar_down(&down, None, 2, 1, 2).unwrap();
        assert_eq!(linear.linhas(), 3);
        assert_eq!(linear.colunas(), 2);
        let dados: Vec<f32> = (0..3).flat_map(|i| linear.linha(i).unwrap()).collect();
        assert_eq!(dados, vec![1.0, 2.0, 3.0, 4.0, 0.0, 0.0]);
    }

    #[test]
    fn juntar_down_inject_com_colunas_erradas_da_erro() {
        let down = matriz_f32(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let inject = matriz_f32(1, 3, &[5.0, 6.0, 7.0]);
        assert!(juntar_down(&down, Some(&inject), 2, 1, 2).is_err());
    }

    #[test]
    fn juntar_down_inject_com_linhas_erradas_da_erro() {
        let down = matriz_f32(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let inject = matriz_f32(2, 2, &[5.0, 6.0, 7.0, 8.0]);
        assert!(juntar_down(&down, Some(&inject), 2, 1, 2).is_err());
    }
}
