//! Tabela de n-gramas do Qwen4 (`per_layer_token_embd.weight`, ~11,5 GB no 2º
//! arquivo do Q4_K_M) lida do disco linha a linha: para cada palavra, o hash dos
//! 2-gramas e 3-gramas escolhe 16 linhas de 128 pesos, e só essas 16 são lidas.
//!
//! O hash segue o código de referência do loopy (resto sem sinal em u64).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

use crate::blocos::{desquantizar_bloco, TipoBloco};
use crate::carregador::ErroCarregar;
use crate::gguf::{Gguf, Valor};

/// Parâmetros do hash, tirados dos metadados `qwen4exp.ple.*`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashPle {
    /// Tamanho máximo do n-grama (3 no Qwen4).
    pub ngram: usize,
    /// Cabeças por ordem de n-grama (8 no Qwen4).
    pub por_ngram: usize,
    /// Token que corta o contexto.
    pub eos: u32,
    /// Multiplicadores, um por posição do contexto (`ngram` itens).
    pub multiplicadores: Vec<u64>,
    /// Início de cada cabeça na tabela.
    pub offsets: Vec<u64>,
    /// Linhas de cada cabeça.
    pub tamanhos: Vec<u64>,
}

impl HashPle {
    /// Lê os parâmetros do cabeçalho (o 1º arquivo, que guarda os metadados).
    pub fn do_gguf(g: &Gguf) -> Result<Self, ErroCarregar> {
        let p = "qwen4exp.ple";
        let ngram = inteiro(g, &format!("{p}.ngram_size"))? as usize;
        let por_ngram = inteiro(g, &format!("{p}.heads_per_ngram"))? as usize;
        let eos = u32::try_from(inteiro(g, &format!("{p}.eos_token_id"))?)
            .map_err(|_| ErroCarregar::Metadado(format!("{p}.eos_token_id fora de u32")))?;
        let multiplicadores = lista(g, &format!("{p}.layer_multipliers"))?;
        let offsets = lista(g, &format!("{p}.head_offsets"))?;
        let tamanhos = lista(g, &format!("{p}.head_vocab_sizes"))?;
        let h = Self {
            ngram,
            por_ngram,
            eos,
            multiplicadores,
            offsets,
            tamanhos,
        };
        if h.ngram < 2 || h.por_ngram == 0 {
            return Err(ErroCarregar::Metadado(format!(
                "{p}: ngram_size {} ou heads_per_ngram {} inválido",
                h.ngram, h.por_ngram
            )));
        }
        let cabecas = h.cabecas();
        if h.multiplicadores.len() < h.ngram
            || h.offsets.len() != cabecas
            || h.tamanhos.len() != cabecas
            || h.tamanhos.contains(&0)
        {
            return Err(ErroCarregar::Metadado(format!(
                "{p}: listas com tamanho errado para {cabecas} cabeças"
            )));
        }
        Ok(h)
    }

    /// Quantas linhas por palavra: `(ngram - 1) * por_ngram`.
    pub fn cabecas(&self) -> usize {
        (self.ngram - 1) * self.por_ngram
    }

    /// As linhas da tabela para `tokens[pos]`. O EOS na própria posição não corta.
    pub fn linhas(
        &self,
        tokens: &[u32],
        pos: usize,
        saida: &mut [u64],
    ) -> Result<(), ErroCarregar> {
        if pos >= tokens.len() || saida.len() != self.cabecas() {
            return Err(ErroCarregar::Metadado(format!(
                "hash PLE: posição {pos} de {} ou {} linhas ≠ {}",
                tokens.len(),
                saida.len(),
                self.cabecas()
            )));
        }
        let mut misturado = u64::from(tokens[pos]).wrapping_mul(self.multiplicadores[0]);
        let mut cortou = false;
        for s in 1..self.ngram {
            let ctx = if cortou || pos < s {
                cortou = true;
                self.eos
            } else {
                let anterior = tokens[pos - s];
                if anterior == self.eos {
                    cortou = true;
                }
                if cortou {
                    self.eos
                } else {
                    anterior
                }
            };
            misturado ^= u64::from(ctx).wrapping_mul(self.multiplicadores[s]);
            for g in 0..self.por_ngram {
                let h = (s - 1) * self.por_ngram + g;
                saida[h] = misturado % self.tamanhos[h] + self.offsets[h];
            }
        }
        Ok(())
    }
}

/// A tabela aberta no arquivo: só o cabeçalho fica na memória.
#[derive(Debug)]
pub struct TabelaPle {
    hash: HashPle,
    arquivo: Mutex<File>,
    tipo: TipoBloco,
    posicao: u64,
    linhas: u64,
    colunas: usize,
    bytes_da_linha: usize,
    escala: Option<f32>,
}

impl TabelaPle {
    /// Abre a tabela em `caminho` (o arquivo que tem `per_layer_token_embd.weight`),
    /// com o hash tirado de `metadados` (o 1º arquivo; pode ser o mesmo).
    pub fn abrir(metadados: &Gguf, caminho: &Path) -> Result<Self, ErroCarregar> {
        let hash = HashPle::do_gguf(metadados)?;
        let mut arquivo = File::open(caminho)
            .map_err(|e| ErroCarregar::Metadado(format!("abrir a tabela: {e}")))?;
        let g = Gguf::ler(&mut arquivo)?;
        let nome = "per_layer_token_embd.weight";
        let info = g
            .tensor(nome)
            .ok_or_else(|| ErroCarregar::Falta(nome.to_string()))?;
        let tipo = TipoBloco::de_ggml(info.tipo).ok_or(ErroCarregar::Tipo {
            nome: nome.to_string(),
            codigo: info.tipo,
        })?;
        if info.dims.len() != 2 || info.dims[1] == 0 {
            return Err(ErroCarregar::Metadado(format!(
                "{nome}: dims {:?}",
                info.dims
            )));
        }
        let colunas = usize::try_from(info.dims[0])
            .map_err(|_| ErroCarregar::Metadado(format!("{nome}: ne0 fora de usize")))?;
        let linhas = info.dims[1];
        let bytes_da_linha = tipo
            .bytes_da_linha(colunas)
            .filter(|_| colunas > 0)
            .ok_or_else(|| ErroCarregar::Metadado(format!("{nome}: {colunas} colunas")))?;
        let tamanho = arquivo
            .seek(SeekFrom::End(0))
            .map_err(|e| ErroCarregar::Metadado(format!("tamanho da tabela: {e}")))?;
        let fim = linhas
            .checked_mul(bytes_da_linha as u64)
            .and_then(|b| b.checked_add(info.posicao));
        if fim.is_none_or(|f| f > tamanho) {
            return Err(ErroCarregar::Metadado(format!(
                "{nome} passa do fim do arquivo"
            )));
        }
        // Escala opcional (um número), como no loopy.
        let escala = match g.tensor("per_layer_token_embd.scale") {
            Some(_) => {
                let bytes = g.ler_tensor(&mut arquivo, "per_layer_token_embd.scale")?;
                let t = g
                    .tensor("per_layer_token_embd.scale")
                    .map(|i| i.tipo)
                    .unwrap_or(0);
                let tipo = TipoBloco::de_ggml(t).ok_or(ErroCarregar::Tipo {
                    nome: "per_layer_token_embd.scale".to_string(),
                    codigo: t,
                })?;
                let mut s = [0.0f32; 1];
                desquantizar_bloco(
                    tipo,
                    &bytes[..tipo.bytes_por_bloco().min(bytes.len())],
                    &mut s,
                )
                .map_err(|e| ErroCarregar::Metadado(format!("escala da tabela: {e:?}")))?;
                Some(s[0])
            }
            None => None,
        };
        Ok(Self {
            hash,
            arquivo: Mutex::new(arquivo),
            tipo,
            posicao: info.posicao,
            linhas,
            colunas,
            bytes_da_linha,
            escala,
        })
    }

    /// Tamanho da saída por palavra (`cabeças × colunas`, 2.048 no Qwen4).
    pub fn dim(&self) -> usize {
        self.hash.cabecas() * self.colunas
    }

    /// Preenche `saida` (`dim()` valores) com as linhas de `tokens[pos]`.
    pub fn juntar(
        &self,
        tokens: &[u32],
        pos: usize,
        saida: &mut [f32],
    ) -> Result<(), ErroCarregar> {
        if pos >= tokens.len() || saida.len() != self.dim() {
            return Err(ErroCarregar::Metadado(format!(
                "tabela PLE: posição {pos} de {} ou saída {} ≠ {}",
                tokens.len(),
                saida.len(),
                self.dim()
            )));
        }
        let mut linhas = vec![0u64; self.hash.cabecas()];
        self.hash.linhas(tokens, pos, &mut linhas)?;
        let mut bruto = vec![0u8; self.bytes_da_linha];
        let mut arquivo = match self.arquivo.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        for (h, &linha) in linhas.iter().enumerate() {
            if linha >= self.linhas {
                return Err(ErroCarregar::Metadado(format!(
                    "tabela PLE: linha {linha} fora de {}",
                    self.linhas
                )));
            }
            let pos_bytes = self.posicao + linha * self.bytes_da_linha as u64;
            arquivo
                .seek(SeekFrom::Start(pos_bytes))
                .and_then(|_| arquivo.read_exact(&mut bruto))
                .map_err(|e| ErroCarregar::Metadado(format!("ler a tabela PLE: {e}")))?;
            let destino = &mut saida[h * self.colunas..(h + 1) * self.colunas];
            desquantizar_bloco(self.tipo, &bruto, destino)
                .map_err(|e| ErroCarregar::Metadado(format!("tabela PLE: {e:?}")))?;
        }
        if let Some(s) = self.escala {
            saida.iter_mut().for_each(|v| *v *= s);
        }
        Ok(())
    }
}

fn inteiro(g: &Gguf, chave: &str) -> Result<u64, ErroCarregar> {
    g.metadado(chave)
        .ok_or_else(|| ErroCarregar::Falta(chave.to_string()))?
        .como_u64()
        .ok_or_else(|| ErroCarregar::Metadado(format!("{chave} deve ser inteiro")))
}

fn lista(g: &Gguf, chave: &str) -> Result<Vec<u64>, ErroCarregar> {
    let Some(Valor::Lista(itens)) = g.metadado(chave) else {
        return Err(ErroCarregar::Falta(chave.to_string()));
    };
    itens
        .iter()
        .map(|v| {
            v.como_u64().ok_or_else(|| {
                ErroCarregar::Metadado(format!("{chave} deve ser lista de inteiros"))
            })
        })
        .collect()
}
