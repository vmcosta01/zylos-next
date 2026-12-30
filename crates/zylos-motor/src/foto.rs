//! Foto do estado da conversa do motor: serialização binária com SHA-256 por bloco e
//! gravação atômica de arquivos. Quem guarda as conversas no SSD é `conversas`.

use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::atencao::CacheKvMotor;
use crate::fusao_ple::EstadoPleMotor;
use crate::gdn::EstadoGdnMotor;
use crate::indexador::CacheIndexadorMotor;
use crate::tronco::EstadoMotor;

/// Versão do formato. Na 2, os valores do estado passaram a 16 bits.
const VERSAO: u32 = 2;

/// Identidade de uma foto: dono, conversa, modelo, contexto, formato e modelo de conversa.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChaveFoto {
    /// De quem é o texto (perfil, cliente). Nada passa de um dono para outro, nem um
    /// começo igual.
    pub dono: String,
    /// Identificador da conversa.
    pub conversa: String,
    /// SHA-256 em hex do arquivo do modelo.
    pub modelo: String,
    /// Tamanho do contexto.
    pub contexto: u32,
    /// Formato da foto.
    pub formato: String,
    /// Modelo de conversa.
    pub modelo_conversa: String,
}

/// Erros de foto do estado da conversa.
#[derive(Debug)]
pub enum ErroFoto {
    /// Cabeçalho, versão ou tamanhos incompatíveis com o molde.
    Formato(String),
    /// Um bloco não bateu com o SHA-256 guardado.
    Estragada,
    /// A chave gravada na foto difere da pedida.
    ChaveDiferente,
    /// Pouco espaço livre no disco.
    PoucoEspaco {
        /// Bytes livres medidos.
        livre: u64,
        /// Mínimo exigido.
        minimo: u64,
    },
    /// A foto sozinha passa do teto de bytes da pasta.
    MaiorQueTeto {
        /// Tamanho da foto.
        bytes: u64,
        /// Teto da pasta.
        teto: u64,
    },
    /// A gravação passaria do limite de bytes por dia.
    LimiteDoDia {
        /// Bytes já gravados hoje.
        gravados: u64,
        /// Bytes desta gravação.
        bytes: u64,
        /// Limite do dia.
        limite: u64,
    },
    /// Erro de entrada e saída.
    Io(io::Error),
}

impl fmt::Display for ErroFoto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroFoto::Formato(m) => write!(f, "formato inválido: {m}"),
            ErroFoto::Estragada => write!(f, "foto estragada: soma SHA-256 não bateu"),
            ErroFoto::ChaveDiferente => write!(f, "chave da foto diferente da pedida"),
            ErroFoto::PoucoEspaco { livre, minimo } => {
                write!(
                    f,
                    "pouco espaço livre: {livre} bytes livres, mínimo de {minimo}"
                )
            }
            ErroFoto::MaiorQueTeto { bytes, teto } => {
                write!(f, "foto de {bytes} bytes passa do teto de {teto}")
            }
            ErroFoto::LimiteDoDia {
                gravados,
                bytes,
                limite,
            } => write!(
                f,
                "limite de gravação do dia: já foram {gravados} bytes, mais {bytes} passam de {limite}"
            ),
            ErroFoto::Io(e) => write!(f, "erro de entrada e saída: {e}"),
        }
    }
}

impl std::error::Error for ErroFoto {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroFoto::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ErroFoto {
    fn from(e: io::Error) -> Self {
        ErroFoto::Io(e)
    }
}

/// Leitura com conferência de limite: nunca entra em pânico com bytes cortados ou lixo.
pub(crate) struct Leitor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Leitor<'a> {
    pub(crate) fn novo(bytes: &'a [u8]) -> Self {
        Leitor { bytes, pos: 0 }
    }

    pub(crate) fn resto(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    pub(crate) fn tomar(&mut self, n: usize) -> Result<&'a [u8], ErroFoto> {
        if self.resto() < n {
            return Err(ErroFoto::Formato("bytes cortados".to_string()));
        }
        let fatia = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(fatia)
    }

    fn u8(&mut self) -> Result<u8, ErroFoto> {
        Ok(self.tomar(1)?[0])
    }

    pub(crate) fn u32(&mut self) -> Result<u32, ErroFoto> {
        let b = self.tomar(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub(crate) fn u64(&mut self) -> Result<u64, ErroFoto> {
        let b = self.tomar(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    pub(crate) fn f32s(&mut self, n: usize) -> Result<Vec<f32>, ErroFoto> {
        let b = self.tomar(
            n.checked_mul(4)
                .ok_or_else(|| ErroFoto::Formato("quantidade de f32 estourada".to_string()))?,
        )?;
        let mut v = Vec::with_capacity(n);
        for fatia in b.as_chunks::<4>().0 {
            v.push(f32::from_le_bytes([fatia[0], fatia[1], fatia[2], fatia[3]]));
        }
        Ok(v)
    }

    /// Lê `n` valores gravados por `por_em_16`.
    pub(crate) fn em_16(&mut self, n: usize) -> Result<Vec<f32>, ErroFoto> {
        let mut v = Vec::with_capacity(n.min(self.resto() / 2));
        while v.len() < n {
            let quantos = (n - v.len()).min(POR_ESCALA);
            let escala = self.f32s(1)?[0];
            let inteiros = self.tomar(quantos * 2)?.as_chunks::<2>().0;
            v.extend(
                inteiros
                    .iter()
                    .map(|&b| f32::from(i16::from_le_bytes(b)) * escala),
            );
        }
        Ok(v)
    }
}

/// Quantos valores dividem a mesma escala em `por_em_16`.
const POR_ESCALA: usize = 64;

/// Escreve os valores em inteiros de 16 bits, com uma escala a cada 64: metade do espaço.
///
/// O estado volta quase igual, não bit a bit. Com o Q4_K_M real a diferença ficou no nível
/// do ruído de qualquer mudança de arredondamento.
pub(crate) fn por_em_16(saida: &mut Vec<u8>, valores: &[f32]) -> Result<(), ErroFoto> {
    let teto = f32::from(i16::MAX);
    for grupo in valores.chunks(POR_ESCALA) {
        if grupo.iter().any(|v| !v.is_finite()) {
            return Err(ErroFoto::Formato("valor não finito no estado".to_string()));
        }
        let maior = grupo.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let escala = maior / teto;
        saida.extend_from_slice(&escala.to_le_bytes());
        for v in grupo {
            // Com tudo perto de zero a escala some, e 0/0 vira 0 na conversão.
            let inteiro = (v / escala).round().clamp(-teto, teto) as i16;
            saida.extend_from_slice(&inteiro.to_le_bytes());
        }
    }
    Ok(())
}

fn hex_de(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub(crate) fn sha256_hex(dados: &[u8]) -> String {
    hex_de(&Sha256::digest(dados))
}

pub(crate) fn gravar_atomico(caminho: &Path, dados: &[u8]) -> Result<(), ErroFoto> {
    let mut tmp = caminho.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    {
        let mut arq = File::create(&tmp)?;
        arq.write_all(dados)?;
        arq.sync_all()?;
    }
    fs::rename(&tmp, caminho)?;
    Ok(())
}

/// Serializa o estado e os tokens em bytes de foto, little-endian.
///
/// Recusa estado incoerente (listas de camadas de tamanhos diferentes, ou GDN e KV na
/// mesma camada) e conversa com mais de `u32::MAX` tokens.
pub fn fotografar(chave: &ChaveFoto, tokens: &[u32], e: &EstadoMotor) -> Result<Vec<u8>, ErroFoto> {
    if e.kv.len() != e.gdn.len() || e.ple.len() != e.gdn.len() {
        return Err(ErroFoto::Formato(
            "listas de camadas com tamanhos diferentes".to_string(),
        ));
    }
    if e.gdn
        .iter()
        .zip(&e.kv)
        .any(|(g, k)| g.is_some() && k.is_some())
    {
        return Err(ErroFoto::Formato(
            "camada com GDN e KV ao mesmo tempo".to_string(),
        ));
    }
    let qtd_tokens = u32::try_from(tokens.len())
        .map_err(|_| ErroFoto::Formato("tokens demais para a foto".to_string()))?;
    let mut saida: Vec<u8> = Vec::new();
    saida.extend_from_slice(b"ZFOT");
    saida.extend_from_slice(&VERSAO.to_le_bytes());
    let chave_json =
        serde_json::to_vec(chave).map_err(|e| ErroFoto::Formato(format!("chave inválida: {e}")))?;
    saida.extend_from_slice(&(chave_json.len() as u32).to_le_bytes());
    saida.extend_from_slice(&chave_json);
    saida.extend_from_slice(&qtd_tokens.to_le_bytes());
    for t in tokens {
        saida.extend_from_slice(&t.to_le_bytes());
    }
    saida.extend_from_slice(&(e.gdn.len() as u32).to_le_bytes());
    for i in 0..e.gdn.len() {
        let gdn = e.gdn.get(i).and_then(|o| o.as_ref());
        let kv = e.kv.get(i).and_then(|o| o.as_ref());
        let ple = e.ple.get(i).and_then(|o| o.as_ref());
        if let Some(g) = gdn {
            let mut conteudo: Vec<u8> = Vec::new();
            conteudo.extend_from_slice(&(g.conv().len() as u32).to_le_bytes());
            for v in g.conv() {
                conteudo.extend_from_slice(&v.to_le_bytes());
            }
            conteudo.extend_from_slice(&(g.s().len() as u32).to_le_bytes());
            por_em_16(&mut conteudo, g.s())?;
            let soma = Sha256::digest(&conteudo);
            saida.push(1);
            saida.extend_from_slice(&(conteudo.len() as u64).to_le_bytes());
            saida.extend_from_slice(&conteudo);
            saida.extend_from_slice(&soma);
        } else if let Some(k) = kv {
            let mut conteudo: Vec<u8> = Vec::new();
            conteudo.extend_from_slice(&(k.posicoes() as u32).to_le_bytes());
            conteudo.extend_from_slice(&(k.chaves().len() as u32).to_le_bytes());
            por_em_16(&mut conteudo, &k.chaves())?;
            conteudo.extend_from_slice(&(k.valores().len() as u32).to_le_bytes());
            por_em_16(&mut conteudo, &k.valores())?;
            // Cache do indexador QSA (vazio na atenção cheia).
            let (idx, kpool) = k.indexador();
            conteudo.extend_from_slice(&(kpool as u32).to_le_bytes());
            conteudo.extend_from_slice(&(idx.chaves().len() as u32).to_le_bytes());
            por_em_16(&mut conteudo, &idx.chaves())?;
            conteudo.extend_from_slice(&(idx.posicoes().len() as u32).to_le_bytes());
            for &v in idx.posicoes() {
                conteudo.extend_from_slice(&(v as u64).to_le_bytes());
            }
            conteudo.extend_from_slice(&(idx.blocos().len() as u32).to_le_bytes());
            por_em_16(&mut conteudo, idx.blocos())?;
            let soma = Sha256::digest(&conteudo);
            saida.push(2);
            saida.extend_from_slice(&(conteudo.len() as u64).to_le_bytes());
            saida.extend_from_slice(&conteudo);
            saida.extend_from_slice(&soma);
        } else {
            saida.push(0);
        }
        if let Some(p) = ple {
            let mut conteudo: Vec<u8> = Vec::new();
            conteudo.extend_from_slice(&(p.historico.len() as u32).to_le_bytes());
            for v in &p.historico {
                conteudo.extend_from_slice(&v.to_le_bytes());
            }
            conteudo.extend_from_slice(&(p.kern as u32).to_le_bytes());
            conteudo.extend_from_slice(&(p.dil as u32).to_le_bytes());
            let soma = Sha256::digest(&conteudo);
            saida.push(3);
            saida.extend_from_slice(&(conteudo.len() as u64).to_le_bytes());
            saida.extend_from_slice(&conteudo);
            saida.extend_from_slice(&soma);
        }
    }
    Ok(saida)
}

/// Lê o começo da foto: cabeçalho, chave e tokens. O leitor fica no estado.
fn ler_comeco(r: &mut Leitor<'_>) -> Result<(ChaveFoto, Vec<u32>), ErroFoto> {
    if r.tomar(4)? != b"ZFOT" {
        return Err(ErroFoto::Formato("cabeçalho inválido".to_string()));
    }
    if r.u32()? != VERSAO {
        return Err(ErroFoto::Formato("versão não suportada".to_string()));
    }
    let tam_chave = r.u32()? as usize;
    let chave_bytes = r.tomar(tam_chave)?;
    let chave: ChaveFoto = serde_json::from_slice(chave_bytes)
        .map_err(|e| ErroFoto::Formato(format!("chave inválida: {e}")))?;
    let qtd_tokens = r.u32()? as usize;
    let mut tokens = Vec::with_capacity(qtd_tokens.min(r.resto() / 4));
    for _ in 0..qtd_tokens {
        tokens.push(r.u32()?);
    }
    Ok((chave, tokens))
}

/// Chave e tokens de uma foto, sem ler o estado.
pub(crate) fn chave_e_tokens(bytes: &[u8]) -> Result<(ChaveFoto, Vec<u32>), ErroFoto> {
    ler_comeco(&mut Leitor::novo(bytes))
}

/// Restaura estado e tokens de uma foto, conferindo cabeçalho, chave, somas e molde.
pub fn restaurar(
    chave: &ChaveFoto,
    bytes: &[u8],
    molde: &EstadoMotor,
) -> Result<(EstadoMotor, Vec<u32>), ErroFoto> {
    let mut r = Leitor::novo(bytes);
    let (chave_lida, tokens) = ler_comeco(&mut r)?;
    if chave_lida != *chave {
        return Err(ErroFoto::ChaveDiferente);
    }
    let n_camadas = r.u32()? as usize;
    if n_camadas != molde.gdn.len() || n_camadas != molde.kv.len() || n_camadas != molde.ple.len() {
        return Err(ErroFoto::Formato(
            "número de camadas diferente do molde".to_string(),
        ));
    }
    let mut novo = EstadoMotor {
        gdn: Vec::with_capacity(n_camadas),
        kv: Vec::with_capacity(n_camadas),
        ple: Vec::with_capacity(n_camadas),
    };
    for i in 0..n_camadas {
        let tipo = r.u8()?;
        match tipo {
            0 => {
                if molde.gdn.get(i).and_then(|o| o.as_ref()).is_some()
                    || molde.kv.get(i).and_then(|o| o.as_ref()).is_some()
                {
                    return Err(ErroFoto::Formato(
                        "camada sem mistura, mas o molde tem".to_string(),
                    ));
                }
                novo.gdn.push(None);
                novo.kv.push(None);
            }
            1 => {
                let molde_gdn = molde.gdn.get(i).and_then(|o| o.as_ref());
                let molde_kv = molde.kv.get(i).and_then(|o| o.as_ref());
                if molde_gdn.is_none() || molde_kv.is_some() {
                    return Err(ErroFoto::Formato(
                        "tipo de camada diferente do molde".to_string(),
                    ));
                }
                let tam = usize::try_from(r.u64()?)
                    .map_err(|_| ErroFoto::Formato("bloco grande demais".to_string()))?;
                let conteudo = r.tomar(tam)?;
                let soma = r.tomar(32)?;
                if Sha256::digest(conteudo).as_slice() != soma {
                    return Err(ErroFoto::Estragada);
                }
                let mut cr = Leitor::novo(conteudo);
                let n_conv = cr.u32()? as usize;
                let conv = cr.f32s(n_conv)?;
                let n_s = cr.u32()? as usize;
                let s = cr.em_16(n_s)?;
                if cr.resto() != 0 {
                    return Err(ErroFoto::Formato("sobras no bloco GDN".to_string()));
                }
                let g = molde_gdn.ok_or_else(|| ErroFoto::Formato("molde sem GDN".to_string()))?;
                if conv.len() != g.conv().len() || s.len() != g.s().len() {
                    return Err(ErroFoto::Formato(
                        "tamanhos do GDN diferentes do molde".to_string(),
                    ));
                }
                // Os tamanhos já batem com o molde; de_partes só confere os comprimentos
                // (conv = 3 × canais, S = hv × dk × dv).
                let (canais, n_s) = (conv.len() / 3, s.len());
                let estado = EstadoGdnMotor::de_partes(conv, s, canais, 1, 1, n_s)
                    .map_err(|e| ErroFoto::Formato(format!("GDN inválido: {e}")))?;
                novo.gdn.push(Some(estado));
                novo.kv.push(None);
            }
            2 => {
                let molde_gdn = molde.gdn.get(i).and_then(|o| o.as_ref());
                let molde_kv = molde.kv.get(i).and_then(|o| o.as_ref());
                if molde_kv.is_none() || molde_gdn.is_some() {
                    return Err(ErroFoto::Formato(
                        "tipo de camada diferente do molde".to_string(),
                    ));
                }
                let tam = usize::try_from(r.u64()?)
                    .map_err(|_| ErroFoto::Formato("bloco grande demais".to_string()))?;
                let conteudo = r.tomar(tam)?;
                let soma = r.tomar(32)?;
                if Sha256::digest(conteudo).as_slice() != soma {
                    return Err(ErroFoto::Estragada);
                }
                let mut cr = Leitor::novo(conteudo);
                let posicoes = cr.u32()?;
                let n_k = cr.u32()? as usize;
                let k = cr.em_16(n_k)?;
                let n_v = cr.u32()? as usize;
                let v = cr.em_16(n_v)?;
                let kpool = cr.u32()? as usize;
                let n_ic = cr.u32()? as usize;
                let idx_chaves = cr.em_16(n_ic)?;
                let n_ip = cr.u32()? as usize;
                let mut idx_posicoes = Vec::with_capacity(n_ip.min(cr.resto() / 8));
                for _ in 0..n_ip {
                    idx_posicoes.push(
                        usize::try_from(cr.u64()?)
                            .map_err(|_| ErroFoto::Formato("posição grande demais".to_string()))?,
                    );
                }
                let n_ib = cr.u32()? as usize;
                let idx_blocos = cr.em_16(n_ib)?;
                if cr.resto() != 0 {
                    return Err(ErroFoto::Formato("sobras no bloco KV".to_string()));
                }
                // O molde é o estado novo (cache vazio): o tamanho do cache vem da foto;
                // de_partes confere que k e v têm o mesmo tamanho por posição.
                let dim_idx = if idx_posicoes.is_empty() {
                    0
                } else {
                    idx_chaves.len() / idx_posicoes.len()
                };
                let indexador = if kpool == 0 {
                    CacheIndexadorMotor::novo()
                } else {
                    CacheIndexadorMotor::de_partes(
                        idx_chaves,
                        idx_posicoes,
                        idx_blocos,
                        dim_idx,
                        kpool,
                    )
                    .map_err(|e| ErroFoto::Formato(format!("indexador inválido: {e}")))?
                };
                let cache = CacheKvMotor::de_partes(k, v, posicoes as usize)
                    .and_then(|c| c.com_indexador(indexador, kpool))
                    .map_err(|e| ErroFoto::Formato(format!("KV inválido: {e}")))?;
                novo.gdn.push(None);
                novo.kv.push(Some(cache));
            }
            3 => {
                return Err(ErroFoto::Formato("bloco PLE sem mistura antes".to_string()));
            }
            _ => return Err(ErroFoto::Formato("tipo de bloco desconhecido".to_string())),
        }
        let tem_ple = molde.ple.get(i).and_then(|o| o.as_ref()).is_some();
        if tem_ple {
            if r.u8()? != 3 {
                return Err(ErroFoto::Formato(
                    "PLE esperado, outro tipo veio".to_string(),
                ));
            }
            let tam = usize::try_from(r.u64()?)
                .map_err(|_| ErroFoto::Formato("bloco grande demais".to_string()))?;
            let conteudo = r.tomar(tam)?;
            let soma = r.tomar(32)?;
            if Sha256::digest(conteudo).as_slice() != soma {
                return Err(ErroFoto::Estragada);
            }
            let mut cr = Leitor::novo(conteudo);
            let n = cr.u32()? as usize;
            let historico = cr.f32s(n)?;
            let kern = cr.u32()?;
            let dil = cr.u32()?;
            if cr.resto() != 0 {
                return Err(ErroFoto::Formato("sobras no bloco PLE".to_string()));
            }
            let molde_ple = molde
                .ple
                .get(i)
                .and_then(|o| o.as_ref())
                .ok_or_else(|| ErroFoto::Formato("molde sem PLE".to_string()))?;
            if historico.len() != molde_ple.historico.len()
                || kern != molde_ple.kern as u32
                || dil != molde_ple.dil as u32
            {
                return Err(ErroFoto::Formato("PLE diferente do molde".to_string()));
            }
            novo.ple.push(Some(EstadoPleMotor {
                historico,
                kern: kern as usize,
                dil: dil as usize,
            }));
        } else {
            novo.ple.push(None);
        }
    }
    if r.resto() != 0 {
        return Err(ErroFoto::Formato("bytes extras no fim da foto".to_string()));
    }
    Ok((novo, tokens))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn chave() -> ChaveFoto {
        ChaveFoto {
            dono: "dono".to_string(),
            conversa: "conversa-1".to_string(),
            modelo: "a".repeat(64),
            contexto: 128,
            formato: "binario-v1".to_string(),
            modelo_conversa: "modelo-conversa-1".to_string(),
        }
    }

    fn estado_teste() -> EstadoMotor {
        let gdn0 = EstadoGdnMotor::de_partes(
            (0..24).map(|i| i as f32 * 0.5 - 3.0).collect(),
            (0..8).map(|i| i as f32 * -0.25 + 1.0).collect(),
            8,
            2,
            2,
            2,
        )
        .unwrap();
        let kv1 = CacheKvMotor::de_partes(
            vec![
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
            ],
            vec![
                -1.0, -2.0, -3.0, -4.0, -5.0, -6.0, -7.0, -8.0, -9.0, -10.0, -11.0, -12.0,
            ],
            3,
        )
        .unwrap();
        let gdn2 = EstadoGdnMotor::de_partes(
            (0..24).map(|i| i as f32 * 0.5 - 3.0).collect(),
            (0..8).map(|i| i as f32 * -0.25 + 1.0).collect(),
            8,
            2,
            2,
            2,
        )
        .unwrap();
        EstadoMotor {
            gdn: vec![Some(gdn0), None, Some(gdn2)],
            kv: vec![None, Some(kv1), None],
            ple: vec![
                None,
                None,
                Some(EstadoPleMotor {
                    historico: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                    kern: 4,
                    dil: 3,
                }),
            ],
        }
    }

    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    /// Confere valores que passaram por 16 bits: erro de até meio passo da escala.
    fn quase_iguais(voltou: &[f32], original: &[f32]) {
        assert_eq!(voltou.len(), original.len());
        for (v, o) in voltou.chunks(POR_ESCALA).zip(original.chunks(POR_ESCALA)) {
            let maior = o.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            for (a, b) in v.iter().zip(o) {
                assert!((a - b).abs() <= maior * 1.6e-5, "{a} e {b}");
            }
        }
    }

    #[test]
    fn dezesseis_bits_guardam_cada_grupo_na_sua_escala() {
        // Um grupo grande, um minúsculo, um de zeros e um incompleto.
        let mut valores: Vec<f32> = (0..64).map(|i| (i as f32 - 30.0) * 1000.0).collect();
        valores.extend((0..64).map(|i| (i as f32 - 30.0) * 1e-6));
        valores.extend([0.0; 64]);
        valores.extend([0.5, -2.0, 1.0]);
        let mut bytes = Vec::new();
        por_em_16(&mut bytes, &valores).unwrap();
        assert_eq!(bytes.len(), 4 * 4 + valores.len() * 2);
        let voltou = Leitor::novo(&bytes).em_16(valores.len()).unwrap();
        quase_iguais(&voltou, &valores);
        assert!(por_em_16(&mut bytes, &[1.0, f32::NAN]).is_err());
        assert!(por_em_16(&mut bytes, &[f32::INFINITY]).is_err());
    }

    #[test]
    fn ida_e_volta() {
        let chave = chave();
        let estado = estado_teste();
        let tokens = vec![10u32, 20, 30, 40];
        let foto = fotografar(&chave, &tokens, &estado).unwrap();
        let (restaurado, tokens_r) = restaurar(&chave, &foto, &estado).unwrap();
        assert_eq!(tokens_r, tokens);
        let g0 = restaurado.gdn[0].as_ref().unwrap();
        let g0o = estado.gdn[0].as_ref().unwrap();
        assert_eq!(bits(g0.conv()), bits(g0o.conv()));
        quase_iguais(g0.s(), g0o.s());
        let k1 = restaurado.kv[1].as_ref().unwrap();
        let k1o = estado.kv[1].as_ref().unwrap();
        quase_iguais(&k1.chaves(), &k1o.chaves());
        quase_iguais(&k1.valores(), &k1o.valores());
        assert_eq!(k1.posicoes(), k1o.posicoes());
        let p2 = restaurado.ple[2].as_ref().unwrap();
        let p2o = estado.ple[2].as_ref().unwrap();
        assert_eq!(bits(&p2.historico), bits(&p2o.historico));
        assert_eq!(p2.kern, p2o.kern);
        assert_eq!(p2.dil, p2o.dil);
    }

    #[test]
    fn chave_diferente_em_cada_campo() {
        let chave = chave();
        let estado = estado_teste();
        let foto = fotografar(&chave, &[1, 2], &estado).unwrap();
        let mut outra = chave.clone();
        outra.conversa = "outra".to_string();
        assert!(matches!(
            restaurar(&outra, &foto, &estado),
            Err(ErroFoto::ChaveDiferente)
        ));
        let mut outra = chave.clone();
        outra.modelo = "b".repeat(64);
        assert!(matches!(
            restaurar(&outra, &foto, &estado),
            Err(ErroFoto::ChaveDiferente)
        ));
        let mut outra = chave.clone();
        outra.contexto = 256;
        assert!(matches!(
            restaurar(&outra, &foto, &estado),
            Err(ErroFoto::ChaveDiferente)
        ));
        let mut outra = chave.clone();
        outra.formato = "outro".to_string();
        assert!(matches!(
            restaurar(&outra, &foto, &estado),
            Err(ErroFoto::ChaveDiferente)
        ));
        let mut outra = chave.clone();
        outra.modelo_conversa = "outro".to_string();
        assert!(matches!(
            restaurar(&outra, &foto, &estado),
            Err(ErroFoto::ChaveDiferente)
        ));
    }

    #[test]
    fn byte_trocado_no_meio_de_um_bloco_da_estragada() {
        let chave = chave();
        let estado = estado_teste();
        let mut foto = fotografar(&chave, &[1, 2, 3], &estado).unwrap();
        // Dentro do conteúdo do último bloco (o PLE), antes dos 32 bytes da soma.
        let dentro = foto.len() - 40;
        foto[dentro] ^= 0xFF;
        assert!(matches!(
            restaurar(&chave, &foto, &estado),
            Err(ErroFoto::Estragada)
        ));
    }

    #[test]
    fn bytes_cortados_e_lixo_nunca_panicam() {
        let chave = chave();
        let estado = estado_teste();
        let foto = fotografar(&chave, &[1, 2, 3], &estado).unwrap();
        for corte in [
            0usize, 1, 2, 3, 4, 5, 8, 12, 20, 30, 40, 50, 60, 80, 100, 150, 200, 300, 400, 500,
        ] {
            let _ = restaurar(&chave, &foto[..corte.min(foto.len())], &estado);
        }
        for lixo in [
            &[][..],
            &[0u8; 1],
            &[255u8; 16],
            b"ZFOT",
            b"ZFOT\x01\x00\x00\x00",
        ] {
            let _ = restaurar(&chave, lixo, &estado);
        }
    }

    #[test]
    fn molde_com_forma_diferente_da_formato() {
        let chave = chave();
        let estado = estado_teste();
        let foto = fotografar(&chave, &[1], &estado).unwrap();
        let mut molde = estado_teste();
        molde.gdn[0] = None;
        assert!(matches!(
            restaurar(&chave, &foto, &molde),
            Err(ErroFoto::Formato(_))
        ));
        let mut molde = estado_teste();
        molde.kv[1] = None;
        assert!(matches!(
            restaurar(&chave, &foto, &molde),
            Err(ErroFoto::Formato(_))
        ));
        let mut molde = estado_teste();
        molde.ple[2] = None;
        assert!(matches!(
            restaurar(&chave, &foto, &molde),
            Err(ErroFoto::Formato(_))
        ));
    }

    #[test]
    fn estado_incoerente_nao_e_fotografado() {
        let mut e = estado_teste();
        e.kv.pop();
        assert!(matches!(
            fotografar(&chave(), &[1], &e),
            Err(ErroFoto::Formato(_))
        ));
    }
}
