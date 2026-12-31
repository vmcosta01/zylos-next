//! Carregador do GGUF real do Qwen4-35B-A3B: configuração lida dos metadados
//! `qwen4exp.*` e leitura de tensores como matrizes de blocos ou vetores.
//!
//! O módulo não conhece o formato binário do GGUF: delega a leitura do cabeçalho
//! e dos bytes de cada tensor a [`crate::gguf::Gguf`], e a desquantização a
//! [`crate::blocos::MatrizBlocos`].

use crate::blocos::{ErroBlocos, MatrizBlocos, TipoBloco};
use crate::gguf::{ErroGguf, Gguf, Valor};
use crate::linear::Linear;
use crate::passada::ErroPassada;
use std::fmt;

/// Erros que podem aparecer ao ler a configuração ou os tensores do GGUF.
#[derive(Debug)]
pub enum ErroCarregar {
    /// Erro ao ler o cabeçalho ou os bytes de um tensor.
    Gguf(ErroGguf),
    /// Erro ao montar ou desquantizar uma matriz de blocos.
    Blocos(ErroBlocos),
    /// Erro de passagem (reservado para a montagem, que reutiliza este enum).
    Passada(ErroPassada),
    /// Tensor ou metadado obrigatório ausente; o texto traz o nome.
    Falta(String),
    /// O tensor tem linhas ou colunas diferentes das esperadas.
    Forma {
        /// Nome do tensor.
        nome: String,
        /// Forma esperada, como `"linhas × colunas"`.
        esperado: String,
        /// Forma recebida, como `"linhas × colunas"`.
        recebido: String,
    },
    /// Tipo ggml que o motor não sabe ler.
    Tipo {
        /// Nome do tensor.
        nome: String,
        /// Código ggml do tipo.
        codigo: u32,
    },
    /// Metadado com valor inválido; o texto explica o motivo.
    Metadado(String),
}

impl fmt::Display for ErroCarregar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroCarregar::Gguf(e) => write!(f, "erro no GGUF: {e}"),
            ErroCarregar::Blocos(e) => write!(f, "erro de blocos: {e}"),
            ErroCarregar::Passada(e) => write!(f, "erro de passada: {e}"),
            ErroCarregar::Falta(nome) => write!(f, "ausente: {nome}"),
            ErroCarregar::Forma {
                nome,
                esperado,
                recebido,
            } => write!(f, "tensor {nome} com forma {recebido}, esperada {esperado}"),
            ErroCarregar::Tipo { nome, codigo } => {
                write!(f, "tensor {nome} com tipo ggml {codigo} não suportado")
            }
            ErroCarregar::Metadado(texto) => write!(f, "metadado inválido: {texto}"),
        }
    }
}

impl std::error::Error for ErroCarregar {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroCarregar::Gguf(e) => Some(e),
            ErroCarregar::Blocos(e) => Some(e),
            ErroCarregar::Passada(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ErroGguf> for ErroCarregar {
    fn from(e: ErroGguf) -> Self {
        ErroCarregar::Gguf(e)
    }
}

impl From<ErroBlocos> for ErroCarregar {
    fn from(e: ErroBlocos) -> Self {
        ErroCarregar::Blocos(e)
    }
}

impl From<ErroPassada> for ErroCarregar {
    fn from(e: ErroPassada) -> Self {
        ErroCarregar::Passada(e)
    }
}

/// Configuração do Qwen4 lida dos metadados `qwen4exp.*` do GGUF.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigQwen4 {
    /// Dimensão do modelo (`embedding_length`).
    pub dim: usize,
    /// Número de conexões hiper (`hyper_connection.count`).
    pub hc: usize,
    /// Posto das conexões hiper de posto baixo (`hyper_connection.low_rank`).
    pub posto_hc: usize,
    /// Vocabulário: `ne1` de `token_embd.weight`.
    pub vocab: usize,
    /// Camadas do tronco: `block_count - nextn_predict_layers`.
    pub camadas: usize,
    /// Camadas de predição MTP (`nextn_predict_layers`).
    pub camadas_mtp: usize,
    /// Por camada (tamanho `block_count`): `true` = GDN, `false` = atenção.
    pub recorrente: Vec<bool>,
    /// Cabeças de consulta (`attention.head_count`).
    pub cabecas_q: usize,
    /// Cabeças de chave/valor (`attention.head_count_kv`).
    pub cabecas_kv: usize,
    /// Dimensão por cabeça (`attention.key_length`).
    pub dim_cabeca: usize,
    /// Dimensão de RoPE (`rope.dimension_count`).
    pub rope_dim: usize,
    /// Base de frequência do RoPE (`rope.freq_base`).
    pub theta: f32,
    /// Épsilon da normalização RMS (`attention.layer_norm_rms_epsilon`).
    pub eps: f32,
    /// Cabeças de chave do SSM (`ssm.group_count`).
    pub hk: usize,
    /// Cabeças de valor do SSM (`ssm.time_step_rank`).
    pub hv: usize,
    /// Tamanho de estado do SSM (`ssm.state_size`).
    pub dk: usize,
    /// Tamanho de estado do SSM (`ssm.state_size`).
    pub dv: usize,
    /// Kernel da convolução do SSM (`ssm.conv_kernel`).
    pub conv_kernel: usize,
    /// Número de especialistas (`expert_count`).
    pub especialistas: usize,
    /// Especialistas usados por token (`expert_used_count`).
    pub top_k: usize,
    /// Dimensão interna dos especialistas (`expert_feed_forward_length`).
    pub ff: usize,
    /// Dimensão interna dos especialistas compartilhados
    /// (`expert_shared_feed_forward_length`).
    pub ff_comp: usize,
    /// Cabeças do indexador (`attention.indexer.head_count`).
    pub idx_cabecas: usize,
    /// Dimensão por cabeça do indexador (`attention.indexer.key_length`).
    pub idx_dim: usize,
    /// Quantos tokens o indexador escolhe (`attention.indexer.top_k`).
    pub idx_top_k: usize,
    /// Razão de compressão por camada (tamanho `block_count`).
    pub compress: Vec<usize>,
    /// Camadas com entrada por camada (PLE), lidas de `ple.layers`.
    pub ple_camadas: Vec<usize>,
    /// Dimensão da entrada por camada:
    /// `(ngram_size - 1) * heads_per_ngram * embedding_length_per_layer_input`.
    pub ple_dim: usize,
}

impl ConfigQwen4 {
    /// Lê a configuração de um GGUF já aberto, seguindo as regras do
    /// prefixo `qwen4exp.*` e os padrões dos metadados opcionais.
    pub fn do_gguf(g: &Gguf) -> Result<Self, ErroCarregar> {
        let prefixo = match g.metadado("general.architecture") {
            Some(Valor::Texto(s)) => s.clone(),
            _ => {
                return Err(ErroCarregar::Metadado(
                    "general.architecture ausente ou não é texto".to_string(),
                ));
            }
        };
        if prefixo != "qwen4exp" {
            return Err(ErroCarregar::Metadado(format!(
                "arquitetura {prefixo} não é qwen4exp"
            )));
        }
        let p = prefixo.as_str();

        // Obrigatórios.
        let block_count = inteiro_obrigatorio(g, &format!("{p}.block_count"))?;
        let dim = inteiro_obrigatorio(g, &format!("{p}.embedding_length"))?;
        let cabecas_q = inteiro_obrigatorio(g, &format!("{p}.attention.head_count"))?;
        let ff = inteiro_obrigatorio(g, &format!("{p}.expert_feed_forward_length"))?;
        let especialistas = inteiro_obrigatorio(g, &format!("{p}.expert_count"))?;
        let top_k = inteiro_obrigatorio(g, &format!("{p}.expert_used_count"))?;

        // Vocabulário: ne1 de token_embd.weight.
        let vocab = match g.tensor("token_embd.weight") {
            Some(info) => match info.dims.get(1) {
                Some(&d) => usize::try_from(d).map_err(|_| {
                    ErroCarregar::Metadado(format!("token_embd.weight com ne1 {d} fora de usize"))
                })?,
                None => {
                    return Err(ErroCarregar::Metadado(
                        "token_embd.weight sem ne1".to_string(),
                    ));
                }
            },
            None => return Err(ErroCarregar::Falta("token_embd.weight".to_string())),
        };

        // Opcionais com padrão.
        let camadas_mtp = inteiro_opcional(g, &format!("{p}.nextn_predict_layers"), 0)?;
        let hc = inteiro_opcional(g, &format!("{p}.hyper_connection.count"), 4)?;
        let posto_hc = inteiro_opcional(g, &format!("{p}.hyper_connection.low_rank"), 256)?;

        let cabecas_kv = match g.metadado(&format!("{p}.attention.head_count_kv")) {
            Some(v) => match inteiro_de_valor(v) {
                Some(n) => n,
                None => match lista_de_inteiros(v) {
                    Some(lista) => lista.into_iter().find(|&x| x > 0).ok_or_else(|| {
                        ErroCarregar::Metadado(format!(
                            "{p}.attention.head_count_kv sem entrada positiva"
                        ))
                    })?,
                    None => {
                        return Err(ErroCarregar::Metadado(format!(
                            "{p}.attention.head_count_kv deve ser inteiro ou lista de inteiros"
                        )));
                    }
                },
            },
            None => cabecas_q,
        };

        let dim_cabeca = inteiro_opcional(
            g,
            &format!("{p}.attention.key_length"),
            dim.checked_div(cabecas_q).unwrap_or(0),
        )?;
        let valor_length = inteiro_opcional(g, &format!("{p}.attention.value_length"), dim_cabeca)?;
        if valor_length != dim_cabeca {
            return Err(ErroCarregar::Metadado(format!(
                "{p}.attention.value_length {valor_length} difere de key_length {dim_cabeca}"
            )));
        }

        let eps = float_opcional(g, &format!("{p}.attention.layer_norm_rms_epsilon"), 1e-6)?;
        let intervalo = inteiro_opcional(g, &format!("{p}.full_attention_interval"), 4)?;

        let rope_dim = inteiro_opcional(g, &format!("{p}.rope.dimension_count"), dim_cabeca)?;
        if rope_dim % 2 != 0 || rope_dim > dim_cabeca {
            return Err(ErroCarregar::Metadado(format!(
                "{p}.rope.dimension_count {rope_dim} deve ser par e ≤ key_length {dim_cabeca}"
            )));
        }
        let theta = float_opcional(g, &format!("{p}.rope.freq_base"), 1e7)?;

        let ff_comp = inteiro_opcional(g, &format!("{p}.expert_shared_feed_forward_length"), ff)?;

        let conv_kernel = inteiro_opcional(g, &format!("{p}.ssm.conv_kernel"), 4)?;
        let estado = inteiro_opcional(g, &format!("{p}.ssm.state_size"), 128)?;
        let hk = inteiro_opcional(g, &format!("{p}.ssm.group_count"), 16)?;
        let hv = inteiro_opcional(g, &format!("{p}.ssm.time_step_rank"), 32)?;
        if let Some(v) = g.metadado(&format!("{p}.ssm.inner_size")) {
            let inner = inteiro_de_valor(v).ok_or_else(|| {
                ErroCarregar::Metadado(format!("{p}.ssm.inner_size deve ser inteiro"))
            })?;
            if inner != estado.saturating_mul(hv) {
                return Err(ErroCarregar::Metadado(format!(
                    "{p}.ssm.inner_size {inner} difere de state_size*time_step_rank {}",
                    estado.saturating_mul(hv)
                )));
            }
        }

        let idx_cabecas = inteiro_opcional(g, &format!("{p}.attention.indexer.head_count"), 4)?;
        let idx_dim = inteiro_opcional(g, &format!("{p}.attention.indexer.key_length"), 128)?;
        let idx_top_k = inteiro_opcional(g, &format!("{p}.attention.indexer.top_k"), 2048)?;

        let ngram = inteiro_opcional(g, &format!("{p}.ple.ngram_size"), 3)?;
        let por_ngram = inteiro_opcional(g, &format!("{p}.ple.heads_per_ngram"), 8)?;
        let por_camada =
            inteiro_opcional(g, &format!("{p}.embedding_length_per_layer_input"), 128)?;
        let ple_dim = ngram
            .saturating_sub(1)
            .saturating_mul(por_ngram)
            .saturating_mul(por_camada);

        // Validações de sanidade.
        if dim == 0 {
            return Err(ErroCarregar::Metadado(format!(
                "{p}.embedding_length é zero"
            )));
        }
        if cabecas_q == 0 {
            return Err(ErroCarregar::Metadado(format!(
                "{p}.attention.head_count é zero"
            )));
        }
        if cabecas_kv == 0 {
            return Err(ErroCarregar::Metadado(format!(
                "{p}.attention.head_count_kv é zero"
            )));
        }
        if especialistas == 0 {
            return Err(ErroCarregar::Metadado(format!("{p}.expert_count é zero")));
        }
        if top_k == 0 {
            return Err(ErroCarregar::Metadado(format!(
                "{p}.expert_used_count é zero"
            )));
        }
        if top_k > especialistas {
            return Err(ErroCarregar::Metadado(format!(
                "{p}.expert_used_count {top_k} maior que expert_count {especialistas}"
            )));
        }
        if !cabecas_q.is_multiple_of(cabecas_kv) {
            return Err(ErroCarregar::Metadado(format!(
                "head_count {cabecas_q} não é múltiplo de head_count_kv {cabecas_kv}"
            )));
        }
        for (nome, v) in [
            ("embedding_length", dim),
            ("vocab", vocab),
            ("head_count", cabecas_q),
            ("key_length", dim_cabeca),
            ("rope dim", rope_dim),
            ("ssm.group_count", hk),
            ("ssm.time_step_rank", hv),
            ("ssm.state_size", estado),
            ("expert_feed_forward_length", ff),
            ("ple dim", ple_dim),
        ] {
            if v == 0 {
                return Err(ErroCarregar::Metadado(format!(
                    "{p}: {nome} não pode ser zero"
                )));
            }
        }
        if camadas_mtp >= block_count {
            return Err(ErroCarregar::Metadado(format!(
                "nextn_predict_layers {camadas_mtp} não deixa camada no tronco (block_count {block_count})"
            )));
        }
        let camadas = block_count - camadas_mtp;

        // Camadas recorrentes (GDN).
        let recorrente = match g.metadado(&format!("{p}.attention.recurrent_layers")) {
            Some(v) => {
                let mut pat = bools_de_valor(v).ok_or_else(|| {
                    ErroCarregar::Metadado(format!(
                        "{p}.attention.recurrent_layers deve ser lista de Bool ou de 0/1"
                    ))
                })?;
                if pat.len() == camadas && camadas_mtp > 0 {
                    pat.resize(block_count, false);
                } else if pat.len() != block_count {
                    return Err(ErroCarregar::Metadado(format!(
                        "{p}.attention.recurrent_layers tem tamanho {} ≠ block_count {block_count}",
                        pat.len()
                    )));
                }
                pat
            }
            None => (0..block_count)
                .map(|i| i < camadas && !i.saturating_add(1).is_multiple_of(intervalo))
                .collect(),
        };

        // Razões de compressão.
        let compress = match g.metadado(&format!("{p}.attention.compress_ratios")) {
            Some(v) => {
                let mut ratios = lista_de_inteiros(v).ok_or_else(|| {
                    ErroCarregar::Metadado(format!(
                        "{p}.attention.compress_ratios deve ser lista de inteiros"
                    ))
                })?;
                if ratios.len() == camadas && camadas_mtp > 0 {
                    let padrao = ratios.iter().copied().find(|&r| r > 0).unwrap_or(4);
                    ratios.resize(block_count, padrao);
                } else if ratios.len() != block_count {
                    return Err(ErroCarregar::Metadado(format!(
                        "{p}.attention.compress_ratios tem tamanho {} ≠ block_count {block_count}",
                        ratios.len()
                    )));
                }
                ratios
            }
            None => (0..block_count)
                .map(|i| if recorrente[i] { 0 } else { 4 })
                .collect(),
        };

        // Camadas PLE.
        let ple_camadas = match g.metadado(&format!("{p}.ple.layers")) {
            Some(v) => {
                let lista = lista_de_inteiros(v).ok_or_else(|| {
                    ErroCarregar::Metadado(format!("{p}.ple.layers deve ser lista de inteiros"))
                })?;
                for &c in &lista {
                    if c >= camadas {
                        return Err(ErroCarregar::Metadado(format!(
                            "{p}.ple.layers contém {c} fora do tronco de {camadas} camadas"
                        )));
                    }
                }
                lista
            }
            None => Vec::new(),
        };

        Ok(ConfigQwen4 {
            dim,
            hc,
            posto_hc,
            vocab,
            camadas,
            camadas_mtp,
            recorrente,
            cabecas_q,
            cabecas_kv,
            dim_cabeca,
            rope_dim,
            theta,
            eps,
            hk,
            hv,
            dk: estado,
            dv: estado,
            conv_kernel,
            especialistas,
            top_k,
            ff,
            ff_comp,
            idx_cabecas,
            idx_dim,
            idx_top_k,
            compress,
            ple_camadas,
            ple_dim,
        })
    }
}

/// Lê um metadado inteiro obrigatório; `Falta` se ausente, `Metadado` se não for inteiro.
fn inteiro_obrigatorio(g: &Gguf, nome: &str) -> Result<usize, ErroCarregar> {
    match g.metadado(nome) {
        Some(v) => inteiro_de_valor(v)
            .ok_or_else(|| ErroCarregar::Metadado(format!("{nome} deve ser inteiro"))),
        None => Err(ErroCarregar::Falta(nome.to_string())),
    }
}

/// Lê um metadado inteiro opcional com padrão; `Metadado` se presente e não inteiro.
fn inteiro_opcional(g: &Gguf, nome: &str, padrao: usize) -> Result<usize, ErroCarregar> {
    match g.metadado(nome) {
        Some(v) => inteiro_de_valor(v)
            .ok_or_else(|| ErroCarregar::Metadado(format!("{nome} deve ser inteiro"))),
        None => Ok(padrao),
    }
}

/// Lê um metadado float opcional com padrão; aceita F32 ou F64.
fn float_opcional(g: &Gguf, nome: &str, padrao: f32) -> Result<f32, ErroCarregar> {
    match g.metadado(nome) {
        Some(v) => match v.como_f64() {
            Some(x) => Ok(x as f32),
            None => Err(ErroCarregar::Metadado(format!("{nome} deve ser número"))),
        },
        None => Ok(padrao),
    }
}

/// Converte um valor inteiro de qualquer tipo inteiro em `usize`.
fn inteiro_de_valor(v: &Valor) -> Option<usize> {
    v.como_u64().and_then(|x| usize::try_from(x).ok())
}

/// Converte uma lista de inteiros (qualquer tipo inteiro por item).
fn lista_de_inteiros(v: &Valor) -> Option<Vec<usize>> {
    let Valor::Lista(itens) = v else {
        return None;
    };
    let mut saida = Vec::with_capacity(itens.len());
    for item in itens {
        saida.push(inteiro_de_valor(item)?);
    }
    Some(saida)
}

/// Converte uma lista de Bool ou de inteiros 0/1 em `Vec<bool>`.
fn bools_de_valor(v: &Valor) -> Option<Vec<bool>> {
    let Valor::Lista(itens) = v else {
        return None;
    };
    let mut saida = Vec::with_capacity(itens.len());
    for item in itens {
        match item {
            Valor::Bool(b) => saida.push(*b),
            _ => match inteiro_de_valor(item) {
                Some(0) => saida.push(false),
                Some(1) => saida.push(true),
                _ => return None,
            },
        }
    }
    Some(saida)
}

/// Arquivo GGUF aberto para leitura de tensores.
pub struct Leitor<R> {
    gguf: Gguf,
    r: R,
    mapa: Option<std::sync::Arc<crate::mapa::Mapa>>,
}

impl<R: std::io::Read + std::io::Seek> Leitor<R> {
    /// Abre o leitor lendo o cabeçalho com [`Gguf::ler`].
    pub fn novo(mut r: R) -> Result<Self, ErroCarregar> {
        let gguf = Gguf::ler(r.by_ref())?;
        Ok(Leitor {
            gguf,
            r,
            mapa: None,
        })
    }

    /// Passa a tirar as matrizes de `mapa` (o mesmo arquivo, mapeado) em vez
    /// de copiá-las para a RAM. Uma matriz que sobe para a placa deixa de
    /// ocupar RAM: o sistema pode soltar as páginas dela. Se uma faixa não
    /// puder ser trazida, a matriz é lida do jeito antigo.
    #[must_use]
    pub fn com_mapa(mut self, mapa: std::sync::Arc<crate::mapa::Mapa>) -> Self {
        self.mapa = Some(mapa);
        self
    }

    /// Referência ao cabeçalho lido.
    pub fn gguf(&self) -> &Gguf {
        &self.gguf
    }

    /// Diz se o tensor `nome` existe no arquivo.
    pub fn tem(&self, nome: &str) -> bool {
        self.gguf.tensor(nome).is_some()
    }

    /// Dimensões do tensor `nome` como `[ne0, ne1, ...]`; `Falta` se não existe.
    pub fn dims(&self, nome: &str) -> Result<Vec<usize>, ErroCarregar> {
        let info = self
            .gguf
            .tensor(nome)
            .ok_or_else(|| ErroCarregar::Falta(nome.to_string()))?;
        info.dims
            .iter()
            .map(|&d| {
                usize::try_from(d).map_err(|_| {
                    ErroCarregar::Metadado(format!("tensor {nome} com dimensão {d} fora de usize"))
                })
            })
            .collect()
    }

    /// Tensor inteiro como matriz de blocos: colunas = `ne0`, linhas = produto
    /// de `ne1..` (pilha 3D de especialistas vira `ne1*ne2` linhas).
    pub fn matriz(&mut self, nome: &str) -> Result<MatrizBlocos, ErroCarregar> {
        let info = self
            .gguf
            .tensor(nome)
            .ok_or_else(|| ErroCarregar::Falta(nome.to_string()))?;
        let tipo = TipoBloco::de_ggml(info.tipo).ok_or(ErroCarregar::Tipo {
            nome: nome.to_string(),
            codigo: info.tipo,
        })?;
        let colunas = info.dims.first().copied().unwrap_or(0);
        let colunas = usize::try_from(colunas).map_err(|_| {
            ErroCarregar::Metadado(format!("tensor {nome} com ne0 {colunas} fora de usize"))
        })?;
        let mut linhas: usize = 1;
        for &d in info.dims.iter().skip(1) {
            let d = usize::try_from(d).map_err(|_| {
                ErroCarregar::Metadado(format!("tensor {nome} com dimensão {d} fora de usize"))
            })?;
            linhas = linhas.checked_mul(d).ok_or_else(|| {
                ErroCarregar::Metadado(format!("tensor {nome} com dimensões que estouram usize"))
            })?;
        }
        if colunas == 0 || !colunas.is_multiple_of(tipo.pesos_por_bloco()) {
            return Err(ErroCarregar::Metadado(format!(
                "tensor {nome} com ne0 {colunas} não é múltiplo do bloco {} do tipo ggml {}",
                tipo.pesos_por_bloco(),
                info.tipo
            )));
        }
        let no_mapa = || {
            let inicio = usize::try_from(info.posicao).ok()?;
            let fim = inicio.checked_add(usize::try_from(info.bytes).ok()?)?;
            self.mapa.as_ref()?.trazer(inicio..fim)
        };
        let dados = match no_mapa() {
            Some(fatia) => crate::mapa::Dados::DoArquivo(fatia),
            None => self.gguf.ler_tensor(&mut self.r, nome)?.into(),
        };
        MatrizBlocos::nova(tipo, linhas, colunas, dados).map_err(ErroCarregar::Blocos)
    }

    /// Como [`Leitor::matriz`], conferindo linhas e colunas (forma se diferir),
    /// embrulhado em [`Linear::Blocos`].
    pub fn linear(
        &mut self,
        nome: &str,
        linhas: usize,
        colunas: usize,
    ) -> Result<Linear, ErroCarregar> {
        let m = self.matriz(nome)?;
        if m.linhas() != linhas || m.colunas() != colunas {
            return Err(ErroCarregar::Forma {
                nome: nome.to_string(),
                esperado: format!("{linhas} × {colunas}"),
                recebido: format!("{} × {}", m.linhas(), m.colunas()),
            });
        }
        // Com uma placa de vídeo instalada, as matrizes que todo token usa
        // sobem para ela; as dos especialistas ficam na RAM ou no disco.
        if !nome.contains("_exps") && crate::acelerador::oferecer(&m) {
            m.soltar_da_ram();
        }
        Ok(Linear::Blocos(m))
    }

    /// Tensor inteiro desquantizado em f32 na ordem do arquivo; confere o
    /// total de elementos igual a `n`.
    pub fn vetor(&mut self, nome: &str, n: usize) -> Result<Vec<f32>, ErroCarregar> {
        let valores = self.matriz(nome)?.desquantizada()?;
        if valores.len() != n {
            return Err(ErroCarregar::Forma {
                nome: nome.to_string(),
                esperado: format!("{n} elementos"),
                recebido: format!("{} elementos", valores.len()),
            });
        }
        Ok(valores)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Cursor;

    // Escritor mínimo de GGUF v3, só para os testes.
    struct Escritor {
        bytes: Vec<u8>,
    }

    impl Escritor {
        fn novo() -> Self {
            Escritor { bytes: Vec::new() }
        }

        fn u32(&mut self, v: u32) {
            self.bytes.extend_from_slice(&v.to_le_bytes());
        }

        fn u64(&mut self, v: u64) {
            self.bytes.extend_from_slice(&v.to_le_bytes());
        }

        fn f32(&mut self, v: f32) {
            self.bytes.extend_from_slice(&v.to_le_bytes());
        }

        fn texto(&mut self, s: &str) {
            self.u64(s.len() as u64);
            self.bytes.extend_from_slice(s.as_bytes());
        }

        fn metadado(&mut self, nome: &str, valor: &Valor) {
            self.texto(nome);
            match valor {
                Valor::U32(v) => {
                    self.u32(4);
                    self.u32(*v);
                }
                Valor::F32(v) => {
                    self.u32(6);
                    self.f32(*v);
                }
                Valor::Bool(v) => {
                    self.u32(7);
                    self.bytes.push(u8::from(*v));
                }
                Valor::Texto(s) => {
                    self.u32(8);
                    self.texto(s);
                }
                Valor::Lista(itens) => {
                    self.u32(9);
                    // Tipo dos itens: 4 (U32) ou 7 (Bool), conforme o primeiro.
                    let tipo_item = match itens.first() {
                        Some(Valor::Bool(_)) => 7,
                        _ => 4,
                    };
                    self.u32(tipo_item);
                    self.u64(itens.len() as u64);
                    for item in itens {
                        match item {
                            Valor::Bool(b) => self.bytes.push(u8::from(*b)),
                            Valor::U32(v) => self.u32(*v),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }

        fn info_tensor(&mut self, nome: &str, dims: &[u64], tipo: u32, posicao: u64) {
            self.texto(nome);
            self.u32(dims.len() as u32);
            for &d in dims {
                self.u64(d);
            }
            self.u32(tipo);
            self.u64(posicao);
        }

        fn alinhar_32(&mut self) {
            while !self.bytes.len().is_multiple_of(32) {
                self.bytes.push(0);
            }
        }

        fn montar(
            metadados: &[(String, Valor)],
            tensores: &[(&str, Vec<u64>, u32, Vec<u8>)],
        ) -> Vec<u8> {
            let mut w = Escritor::novo();
            w.u32(0x4655_4747); // "GGUF"
            w.u32(3);
            w.u64(tensores.len() as u64);
            w.u64(metadados.len() as u64);
            for (nome, valor) in metadados {
                w.metadado(nome, valor);
            }
            // Posições relativas ao início dos dados, com alinhamento de 32.
            let mut posicao: u64 = 0;
            let mut infos: Vec<(&str, Vec<u64>, u32, u64)> = Vec::new();
            for (nome, dims, tipo, _) in tensores {
                infos.push((*nome, dims.clone(), *tipo, posicao));
                posicao += tensores
                    .iter()
                    .find(|(n, _, _, _)| *n == *nome)
                    .map(|(_, _, _, dados)| dados.len() as u64)
                    .unwrap_or(0);
                if !posicao.is_multiple_of(32) {
                    posicao += 32 - (posicao % 32);
                }
            }
            for (nome, dims, tipo, pos) in &infos {
                w.info_tensor(nome, dims, *tipo, *pos);
            }
            w.alinhar_32();
            for (_, _, _, dados) in tensores {
                w.bytes.extend_from_slice(dados);
                w.alinhar_32();
            }
            w.bytes
        }
    }

    fn u32(v: u32) -> Valor {
        Valor::U32(v)
    }

    fn lista_u32(vs: &[u32]) -> Valor {
        Valor::Lista(vs.iter().map(|&v| Valor::U32(v)).collect())
    }

    fn lista_bool(vs: &[bool]) -> Valor {
        Valor::Lista(vs.iter().map(|&v| Valor::Bool(v)).collect())
    }

    fn obrigatorios() -> Vec<(String, Valor)> {
        vec![
            (
                "general.architecture".to_string(),
                Valor::Texto("qwen4exp".to_string()),
            ),
            ("qwen4exp.block_count".to_string(), u32(8)),
            ("qwen4exp.embedding_length".to_string(), u32(64)),
            ("qwen4exp.attention.head_count".to_string(), u32(4)),
            ("qwen4exp.expert_feed_forward_length".to_string(), u32(32)),
            ("qwen4exp.expert_count".to_string(), u32(8)),
            ("qwen4exp.expert_used_count".to_string(), u32(2)),
        ]
    }

    fn token_embd() -> Vec<u8> {
        // F32 [4, 3]: 12 floats, valores 0.0..12.0.
        (0..12)
            .map(|i| i as f32)
            .collect::<Vec<f32>>()
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect()
    }

    fn montar_minima() -> Vec<u8> {
        Escritor::montar(
            &obrigatorios(),
            &[("token_embd.weight", vec![4, 3], 0, token_embd())],
        )
    }

    #[test]
    fn config_minima_usa_padroes() {
        let bytes = montar_minima();
        let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        let cfg = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
        assert_eq!(cfg.dim, 64);
        assert_eq!(cfg.vocab, 3);
        assert_eq!(cfg.camadas, 8);
        assert_eq!(cfg.camadas_mtp, 0);
        assert_eq!(cfg.hc, 4);
        assert_eq!(cfg.posto_hc, 256);
        assert_eq!(cfg.cabecas_q, 4);
        assert_eq!(cfg.cabecas_kv, 4);
        assert_eq!(cfg.dim_cabeca, 16);
        assert_eq!(cfg.rope_dim, 16);
        assert_eq!(cfg.theta, 1e7);
        assert_eq!(cfg.eps, 1e-6);
        assert_eq!(cfg.hk, 16);
        assert_eq!(cfg.hv, 32);
        assert_eq!(cfg.dk, 128);
        assert_eq!(cfg.dv, 128);
        assert_eq!(cfg.conv_kernel, 4);
        assert_eq!(cfg.especialistas, 8);
        assert_eq!(cfg.top_k, 2);
        assert_eq!(cfg.ff, 32);
        assert_eq!(cfg.ff_comp, 32);
        assert_eq!(cfg.idx_cabecas, 4);
        assert_eq!(cfg.idx_dim, 128);
        assert_eq!(cfg.idx_top_k, 2048);
        assert_eq!(cfg.ple_dim, 2 * 8 * 128);
        assert!(cfg.ple_camadas.is_empty());
        assert_eq!(
            cfg.recorrente,
            vec![true, true, true, false, true, true, true, false]
        );
        assert_eq!(cfg.compress, vec![0, 0, 0, 4, 0, 0, 0, 4]);
    }

    #[test]
    fn recurrent_e_compress_com_mtp_completam() {
        let mut metas = obrigatorios();
        for (chave, valor) in metas.iter_mut() {
            if chave == "qwen4exp.block_count" {
                *valor = u32(9);
            }
        }
        metas.push(("qwen4exp.nextn_predict_layers".to_string(), u32(1)));
        metas.push((
            "qwen4exp.attention.recurrent_layers".to_string(),
            lista_bool(&[true, true, true, false, true, true, true, false]),
        ));
        metas.push((
            "qwen4exp.attention.compress_ratios".to_string(),
            lista_u32(&[0, 0, 0, 4, 0, 0, 0, 4]),
        ));
        let bytes = Escritor::montar(
            &metas,
            &[("token_embd.weight", vec![4, 3], 0, token_embd())],
        );
        let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        let cfg = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
        assert_eq!(cfg.camadas, 8);
        assert_eq!(cfg.camadas_mtp, 1);
        assert_eq!(cfg.recorrente.len(), 9);
        assert!(!cfg.recorrente[8]);
        assert_eq!(cfg.compress.len(), 9);
        assert_eq!(cfg.compress[8], 4);
    }

    #[test]
    fn arquitetura_errada_da_metadado() {
        let mut metas = obrigatorios();
        metas[0].1 = Valor::Texto("llama".to_string());
        let bytes = Escritor::montar(
            &metas,
            &[("token_embd.weight", vec![4, 3], 0, token_embd())],
        );
        let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        assert!(matches!(
            ConfigQwen4::do_gguf(leitor.gguf()),
            Err(ErroCarregar::Metadado(_))
        ));
    }

    #[test]
    fn falta_block_count_da_falta() {
        let mut metas = obrigatorios();
        metas.retain(|(n, _)| n != "qwen4exp.block_count");
        let bytes = Escritor::montar(
            &metas,
            &[("token_embd.weight", vec![4, 3], 0, token_embd())],
        );
        let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        assert!(matches!(
            ConfigQwen4::do_gguf(leitor.gguf()),
            Err(ErroCarregar::Falta(_))
        ));
    }

    #[test]
    fn value_length_diferente_de_key_length_da_metadado() {
        let mut metas = obrigatorios();
        metas.push(("qwen4exp.attention.key_length".to_string(), u32(16)));
        metas.push(("qwen4exp.attention.value_length".to_string(), u32(8)));
        let bytes = Escritor::montar(
            &metas,
            &[("token_embd.weight", vec![4, 3], 0, token_embd())],
        );
        let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        assert!(matches!(
            ConfigQwen4::do_gguf(leitor.gguf()),
            Err(ErroCarregar::Metadado(_))
        ));
    }

    #[test]
    fn ple_layers_fora_do_tronco_da_metadado() {
        let mut metas = obrigatorios();
        metas.push(("qwen4exp.ple.layers".to_string(), lista_u32(&[8])));
        let bytes = Escritor::montar(
            &metas,
            &[("token_embd.weight", vec![4, 3], 0, token_embd())],
        );
        let leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        assert!(matches!(
            ConfigQwen4::do_gguf(leitor.gguf()),
            Err(ErroCarregar::Metadado(_))
        ));
    }

    #[test]
    fn tensor_f32_vira_matriz_3_por_4() {
        let bytes = montar_minima();
        let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        let m = leitor.matriz("token_embd.weight").unwrap();
        assert_eq!(m.linhas(), 3);
        assert_eq!(m.colunas(), 4);
        let valores = m.desquantizada().unwrap();
        assert_eq!(valores.len(), 12);
        for (i, &v) in valores.iter().enumerate() {
            assert_eq!(v, i as f32);
        }
    }

    #[test]
    fn linear_q8_0_conferencia_de_forma() {
        // Q8_0 [32, 2]: 2 blocos de 32 elementos, cada bloco 34 bytes.
        let mut dados = Vec::new();
        for _ in 0..2 {
            dados.extend_from_slice(&0x3800u16.to_le_bytes());
            dados.extend_from_slice(&[1u8; 32]);
        }
        let bytes = Escritor::montar(&obrigatorios(), &[("w.q8", vec![32, 2], 8, dados)]);
        let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        let lin = leitor.linear("w.q8", 2, 32).unwrap();
        assert_eq!(lin.linhas(), 2);
        assert_eq!(lin.colunas(), 32);
        assert!(matches!(
            leitor.linear("w.q8", 3, 32),
            Err(ErroCarregar::Forma { .. })
        ));
    }

    #[test]
    fn pilha_3d_vira_ne1_por_ne2_linhas() {
        // F32 [32, 2, 3]: 6 linhas de 32 colunas.
        let dados: Vec<u8> = (0..192)
            .map(|i| i as f32)
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let bytes = Escritor::montar(&obrigatorios(), &[("w.pilha", vec![32, 2, 3], 0, dados)]);
        let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        let m = leitor.matriz("w.pilha").unwrap();
        assert_eq!(m.linhas(), 6);
        assert_eq!(m.colunas(), 32);
    }

    #[test]
    fn vetor_com_n_errado_da_forma() {
        let bytes = montar_minima();
        let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        assert_eq!(leitor.vetor("token_embd.weight", 12).unwrap().len(), 12);
        assert!(matches!(
            leitor.vetor("token_embd.weight", 11),
            Err(ErroCarregar::Forma { .. })
        ));
    }

    #[test]
    fn tipo_desconhecido_da_tipo() {
        let bytes = Escritor::montar(&obrigatorios(), &[("w.x", vec![256, 1], 11, vec![0; 110])]);
        let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        assert!(matches!(
            leitor.matriz("w.x"),
            Err(ErroCarregar::Tipo { codigo: 11, .. })
        ));
    }

    #[test]
    fn nome_inexistente_da_falta() {
        let bytes = montar_minima();
        let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
        assert!(!leitor.tem("nao.existe"));
        assert!(matches!(
            leitor.matriz("nao.existe"),
            Err(ErroCarregar::Falta(_))
        ));
        assert!(matches!(
            leitor.dims("nao.existe"),
            Err(ErroCarregar::Falta(_))
        ));
    }
}
