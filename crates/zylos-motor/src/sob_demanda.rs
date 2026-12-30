//! Especialistas do MoE lidos do arquivo GGUF só quando o roteador os escolhe.
//!
//! O Qwen4 real tem ~19 GB de especialistas e o PC tem 24 GB de RAM, então
//! os especialistas não podem ficar todos na memória: cada um é lido do
//! arquivo na primeira vez que é escolhido e guardado num cache em RAM de
//! orçamento fixo, com despejo LRU quando o orçamento estoura.

use crate::blocos::{MatrizBlocos, TipoBloco};
use crate::cache::{CacheEspecialistas, Chave, Estatisticas};
use crate::linear::Linear;
use crate::moe::{EspecialistaQ4k, FonteEspecialistas};
use crate::passada::ErroPassada;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, Weak};

/// Quantos pedidos de adiantamento podem esperar na fila; além disso, os
/// novos são descartados (a leitura de verdade acontece no pedido normal).
const FILA_ADIANTAR: usize = 64;

/// Erro de abertura do arquivo de especialistas.
#[derive(Debug)]
pub enum ErroDisco {
    /// Falha de E/S ao abrir ou medir o arquivo.
    Io(std::io::Error),
    /// Falha de validação vinda da passada.
    Passada(ErroPassada),
}

/// Trecho de uma matriz de um especialista: posição absoluta no arquivo,
/// tipo de bloco e forma da matriz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trecho {
    /// Tipo de bloco do trecho.
    pub tipo: TipoBloco,
    /// Posição absoluta no arquivo.
    pub posicao: u64,
    /// Número de linhas da matriz.
    pub linhas: usize,
    /// Número de colunas da matriz.
    pub colunas: usize,
}

impl Trecho {
    /// Quantos bytes ocupa o trecho no arquivo, ou `None` se a forma não
    /// couber em blocos inteiros ou o total estourar o tamanho de `usize`.
    pub fn bytes(&self) -> Option<usize> {
        let bytes_da_linha = self.tipo.bytes_da_linha(self.colunas)?;
        self.linhas.checked_mul(bytes_da_linha)
    }
}

/// Localização dos três trechos de um especialista no arquivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalEspecialista {
    /// Trecho da matriz da porta.
    pub porta: Trecho,
    /// Trecho da matriz de cima.
    pub cima: Trecho,
    /// Trecho da matriz de baixo.
    pub baixo: Trecho,
}

/// Pedido à tarefa de adiantamento.
enum Pedido {
    /// Ler o especialista e guardá-lo no cache, se ainda não estiver lá.
    Ler(Chave, LocalEspecialista),
    /// Responder quando todos os pedidos anteriores tiverem terminado.
    Marco(mpsc::Sender<()>),
}

/// Arquivo de especialistas com cache em RAM de orçamento fixo.
pub struct ArquivoEspecialistas {
    arquivo: Mutex<File>,
    cache: Mutex<CacheEspecialistas>,
    tamanho: u64,
    /// Fila da tarefa de adiantamento, criada no primeiro pedido.
    fila: Mutex<Option<SyncSender<Pedido>>>,
    /// O próprio arquivo, sem segurá-lo vivo: a tarefa termina quando ele
    /// é solto e a fila fecha.
    eu: Weak<ArquivoEspecialistas>,
}

impl std::fmt::Debug for ArquivoEspecialistas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArquivoEspecialistas")
            .field("tamanho", &self.tamanho)
            .finish_non_exhaustive()
    }
}

impl ArquivoEspecialistas {
    /// Abre o arquivo e guarda seu tamanho, criando o cache com o orçamento
    /// dado. Nada de especialista é lido aqui.
    pub fn abrir(caminho: &Path, orcamento_bytes: usize) -> Result<Arc<Self>, ErroDisco> {
        let arquivo = File::open(caminho).map_err(ErroDisco::Io)?;
        let tamanho = arquivo.metadata().map_err(ErroDisco::Io)?.len();
        Ok(Arc::new_cyclic(|eu| Self {
            arquivo: Mutex::new(arquivo),
            cache: Mutex::new(CacheEspecialistas::novo(orcamento_bytes)),
            tamanho,
            fila: Mutex::new(None),
            eu: eu.clone(),
        }))
    }

    /// Lê os três trechos de um especialista, em sequência, num só vetor.
    fn ler_especialista(&self, local: &LocalEspecialista) -> Result<Vec<u8>, ErroPassada> {
        let mut todos = Vec::new();
        for trecho in [&local.porta, &local.cima, &local.baixo] {
            let n = trecho.bytes().ok_or(ErroPassada::Tamanho {
                esperado: 0,
                recebido: 0,
            })?;
            let parte = self.ler(trecho.posicao, n)?;
            todos.extend_from_slice(&parte);
        }
        Ok(todos)
    }

    /// Põe um pedido na fila da tarefa de adiantamento, criando-a se
    /// preciso. Fila cheia: o pedido é descartado. Devolve `false` se a
    /// tarefa não pôde ser criada ou já terminou.
    fn enfileirar(&self, pedido: Pedido) -> bool {
        let mut fila = match self.fila.lock() {
            Ok(guarda) => guarda,
            Err(envenenado) => envenenado.into_inner(),
        };
        if fila.is_none() {
            let (envia, recebe) = mpsc::sync_channel::<Pedido>(FILA_ADIANTAR);
            let eu = self.eu.clone();
            let criada = std::thread::Builder::new()
                .name("zylos-adiantar".into())
                .spawn(move || {
                    while let Ok(pedido) = recebe.recv() {
                        match pedido {
                            Pedido::Marco(responder) => {
                                let _ = responder.send(());
                            }
                            Pedido::Ler(chave, local) => {
                                let Some(arquivo) = eu.upgrade() else {
                                    break;
                                };
                                arquivo.adiantar_um(chave, &local);
                            }
                        }
                    }
                });
            if criada.is_err() {
                return false;
            }
            *fila = Some(envia);
        }
        let Some(envia) = fila.as_ref() else {
            return false;
        };
        match envia.try_send(pedido) {
            Ok(()) | Err(TrySendError::Full(_)) => true,
            Err(TrySendError::Disconnected(_)) => {
                *fila = None;
                false
            }
        }
    }

    /// Lê e guarda um especialista, se ainda não estiver no cache. A leitura
    /// é feita sem segurar o cache, para não atrasar quem está calculando.
    fn adiantar_um(&self, chave: Chave, local: &LocalEspecialista) {
        let ja_tem = match self.cache.lock() {
            Ok(guarda) => guarda.contem(chave),
            Err(envenenado) => envenenado.into_inner().contem(chave),
        };
        if ja_tem {
            return;
        }
        let Ok(dados) = self.ler_especialista(local) else {
            return;
        };
        let mut cache = match self.cache.lock() {
            Ok(guarda) => guarda,
            Err(envenenado) => envenenado.into_inner(),
        };
        cache.guardar(chave, dados);
    }

    /// Espera a tarefa de adiantamento terminar todos os pedidos já feitos.
    /// Sem tarefa (nenhum pedido ainda), volta na hora. Bloqueia enquanto a
    /// fila estiver cheia: é para testes e medições, não para a passada.
    pub fn aguardar_adiantamentos(&self) {
        let (responder, esperar) = mpsc::channel();
        // O marco não pode ser descartado: espera vaga na fila.
        let envia = match self.fila.lock() {
            Ok(guarda) => guarda.clone(),
            Err(envenenado) => envenenado.into_inner().clone(),
        };
        if let Some(envia) = envia {
            if envia.send(Pedido::Marco(responder)).is_ok() {
                let _ = esperar.recv();
            }
        }
    }

    /// Quantas vezes cada especialista foi pedido, para salvar o perfil.
    pub fn usos(&self) -> Vec<(Chave, u64)> {
        match self.cache.lock() {
            Ok(guarda) => guarda.usos(),
            Err(envenenado) => envenenado.into_inner().usos(),
        }
    }

    /// Estatísticas do cache. Mutex envenenado: usa `into_inner`, sem pânico.
    pub fn estatisticas(&self) -> Estatisticas {
        match self.cache.lock() {
            Ok(guarda) => guarda.estatisticas(),
            Err(envenenado) => envenenado.into_inner().estatisticas(),
        }
    }

    /// Lê `n` bytes a partir da posição absoluta, conferindo que o trecho
    /// cabe no arquivo. Falha de E/S vira `ErroPassada::Tamanho` com o
    /// número de bytes pedidos e os lidos.
    pub(crate) fn ler(&self, posicao: u64, n: usize) -> Result<Vec<u8>, ErroPassada> {
        let fim = posicao.checked_add(n as u64).ok_or(ErroPassada::Tamanho {
            esperado: n,
            recebido: 0,
        })?;
        if fim > self.tamanho {
            return Err(ErroPassada::Tamanho {
                esperado: n,
                recebido: 0,
            });
        }
        let mut guarda = match self.arquivo.lock() {
            Ok(guarda) => guarda,
            Err(envenenado) => envenenado.into_inner(),
        };
        guarda
            .seek(SeekFrom::Start(posicao))
            .map_err(|_| ErroPassada::Tamanho {
                esperado: n,
                recebido: 0,
            })?;
        let mut dados = vec![0u8; n];
        let mut lidos = 0usize;
        while lidos < n {
            match guarda.read(&mut dados[lidos..]) {
                Ok(0) => break,
                Ok(qtd) => lidos += qtd,
                Err(_) => break,
            }
        }
        if lidos != n {
            return Err(ErroPassada::Tamanho {
                esperado: n,
                recebido: lidos,
            });
        }
        Ok(dados)
    }
}

/// Fonte de especialistas que lê do arquivo sob demanda, via cache.
pub struct FonteArquivo {
    arquivo: Arc<ArquivoEspecialistas>,
    camada: u16,
    dim: usize,
    locais: Vec<LocalEspecialista>,
}

impl std::fmt::Debug for FonteArquivo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FonteArquivo")
            .field("camada", &self.camada)
            .field("dim", &self.dim)
            .field("locais", &self.locais.len())
            .finish_non_exhaustive()
    }
}

impl FonteArquivo {
    /// Cria a fonte conferindo as formas de todos os trechos e que cada um
    /// cabe no arquivo. Nada é lido aqui.
    pub fn nova(
        arquivo: Arc<ArquivoEspecialistas>,
        camada: u16,
        dim: usize,
        locais: Vec<LocalEspecialista>,
    ) -> Result<Self, ErroPassada> {
        if locais.len() > u16::MAX as usize + 1 {
            return Err(ErroPassada::Tamanho {
                esperado: u16::MAX as usize + 1,
                recebido: locais.len(),
            });
        }
        if dim == 0 {
            return Err(ErroPassada::Tamanho {
                esperado: 1,
                recebido: 0,
            });
        }
        for local in &locais {
            if local.porta.linhas == 0 {
                return Err(ErroPassada::Tamanho {
                    esperado: 1,
                    recebido: 0,
                });
            }
            // Porta e cima: ff × dim, com as mesmas linhas entre si.
            if local.porta.colunas != dim || local.cima.colunas != dim {
                return Err(ErroPassada::Tamanho {
                    esperado: dim,
                    recebido: local.porta.colunas,
                });
            }
            if local.porta.linhas != local.cima.linhas {
                return Err(ErroPassada::Tamanho {
                    esperado: local.porta.linhas,
                    recebido: local.cima.linhas,
                });
            }
            // Baixo: dim × ff.
            if local.baixo.linhas != dim || local.baixo.colunas != local.porta.linhas {
                return Err(ErroPassada::Tamanho {
                    esperado: dim,
                    recebido: local.baixo.linhas,
                });
            }
            for trecho in [&local.porta, &local.cima, &local.baixo] {
                let bytes = trecho.bytes().ok_or(ErroPassada::Tamanho {
                    esperado: 0,
                    recebido: 0,
                })?;
                let fim = trecho
                    .posicao
                    .checked_add(bytes as u64)
                    .ok_or(ErroPassada::Tamanho {
                        esperado: bytes,
                        recebido: 0,
                    })?;
                if fim > arquivo.tamanho {
                    return Err(ErroPassada::Tamanho {
                        esperado: bytes,
                        recebido: 0,
                    });
                }
            }
        }
        Ok(Self {
            arquivo,
            camada,
            dim,
            locais,
        })
    }
}

impl FonteEspecialistas for FonteArquivo {
    fn quantos(&self) -> usize {
        self.locais.len()
    }

    fn especialista(&self, i: usize) -> Result<Arc<EspecialistaQ4k>, ErroPassada> {
        let local = self.locais.get(i).ok_or(ErroPassada::Tamanho {
            esperado: self.locais.len(),
            recebido: i,
        })?;
        let chave = Chave {
            camada: self.camada,
            especialista: i as u16,
        };
        // Segura o mutex do cache só durante `obter`; a leitura do arquivo
        // acontece dentro do carregador, que segura o mutex do arquivo.
        let mut cache = match self.arquivo.cache.lock() {
            Ok(guarda) => guarda,
            Err(envenenado) => envenenado.into_inner(),
        };
        let bytes = cache.obter(chave, || self.arquivo.ler_especialista(local))?;
        drop(cache);
        // Corta o Arc<[u8]> nas três partes e monta as matrizes.
        let porta_bytes = local.porta.bytes().ok_or(ErroPassada::Tamanho {
            esperado: 0,
            recebido: 0,
        })?;
        let cima_bytes = local.cima.bytes().ok_or(ErroPassada::Tamanho {
            esperado: 0,
            recebido: 0,
        })?;
        let baixo_bytes = local.baixo.bytes().ok_or(ErroPassada::Tamanho {
            esperado: 0,
            recebido: 0,
        })?;
        let total = porta_bytes
            .checked_add(cima_bytes)
            .and_then(|s| s.checked_add(baixo_bytes));
        if total != Some(bytes.len()) {
            return Err(ErroPassada::Tamanho {
                esperado: total.unwrap_or(usize::MAX),
                recebido: bytes.len(),
            });
        }
        let porta = &bytes[..porta_bytes];
        let cima = &bytes[porta_bytes..porta_bytes + cima_bytes];
        let baixo = &bytes[porta_bytes + cima_bytes..];
        let porta = MatrizBlocos::nova(
            local.porta.tipo,
            local.porta.linhas,
            local.porta.colunas,
            porta.to_vec(),
        )?;
        let cima = MatrizBlocos::nova(
            local.cima.tipo,
            local.cima.linhas,
            local.cima.colunas,
            cima.to_vec(),
        )?;
        let baixo = MatrizBlocos::nova(
            local.baixo.tipo,
            local.baixo.linhas,
            local.baixo.colunas,
            baixo.to_vec(),
        )?;
        let especialista = EspecialistaQ4k::de_lineares(
            Linear::Blocos(porta),
            Linear::Blocos(cima),
            Linear::Blocos(baixo),
        )?;
        especialista.conferir_dim(self.dim)?;
        Ok(Arc::new(especialista))
    }

    fn aquecer(&self, indices: &[usize]) {
        for &i in indices {
            let Some(local) = self.locais.get(i) else {
                continue;
            };
            let Ok(especialista) = u16::try_from(i) else {
                continue;
            };
            let chave = Chave {
                camada: self.camada,
                especialista,
            };
            self.arquivo.adiantar_um(chave, local);
        }
    }

    fn pronto(&self, i: usize) -> bool {
        let chave = Chave {
            camada: self.camada,
            especialista: i as u16,
        };
        match self.arquivo.cache.lock() {
            Ok(guarda) => guarda.contem(chave),
            Err(envenenado) => envenenado.into_inner().contem(chave),
        }
    }

    fn adiantar(&self, indices: &[usize]) {
        for &i in indices {
            let Some(local) = self.locais.get(i) else {
                continue;
            };
            let Ok(especialista) = u16::try_from(i) else {
                continue;
            };
            let chave = Chave {
                camada: self.camada,
                especialista,
            };
            // Falha (tarefa não criada ou terminada) só perde este aviso; o
            // próximo tenta criar a tarefa de novo.
            let _ = self.arquivo.enfileirar(Pedido::Ler(chave, local.clone()));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const DIM: usize = 32;
    const FF: usize = 64;
    const CABECALHO: usize = 100;

    static CONTADOR: AtomicUsize = AtomicUsize::new(0);

    /// LCG determinístico próprio, sem `rand`.
    struct Lcg(u64);

    impl Lcg {
        fn proximo(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }

        fn byte(&mut self) -> u8 {
            (self.proximo() & 0xff) as u8
        }
    }

    /// Gera os bytes de uma matriz Q8_0: por bloco de 32 colunas, um f16
    /// (0x2400 = 1.0) seguido de 32 bytes i8 pseudo-aleatórios.
    fn bytes_q8_0(linhas: usize, colunas: usize, semente: u64) -> Vec<u8> {
        let mut lcg = Lcg(semente);
        let mut dados = Vec::with_capacity(linhas * (colunas / 32) * 34);
        for _ in 0..linhas {
            for _ in 0..colunas / 32 {
                dados.extend_from_slice(&0x2400u16.to_le_bytes());
                for _ in 0..32 {
                    dados.push(lcg.byte());
                }
            }
        }
        dados
    }

    /// Caminho temporário único por teste.
    fn caminho_temporario() -> std::path::PathBuf {
        let id = std::process::id();
        let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
        std::env::temp_dir().join(format!("zylos_sob_demanda_{id}_{n}.gguf"))
    }

    /// Escreve 3 especialistas Q8_0 (dim 32, ff 64) depois de um cabeçalho
    /// de 100 bytes de lixo e devolve os locais com posições absolutas.
    fn escrever_tres(caminho: &Path) -> Vec<LocalEspecialista> {
        let mut arquivo = std::fs::File::create(caminho).unwrap();
        arquivo.write_all(&[0xabu8; CABECALHO]).unwrap();
        let mut locais = Vec::new();
        for indice in 0..3usize {
            let mut local = LocalEspecialista {
                porta: Trecho {
                    tipo: TipoBloco::Q8_0,
                    posicao: 0,
                    linhas: FF,
                    colunas: DIM,
                },
                cima: Trecho {
                    tipo: TipoBloco::Q8_0,
                    posicao: 0,
                    linhas: FF,
                    colunas: DIM,
                },
                baixo: Trecho {
                    tipo: TipoBloco::Q8_0,
                    posicao: 0,
                    linhas: DIM,
                    colunas: FF,
                },
            };
            for (trecho, semente) in [
                (&mut local.porta, 1000 + indice as u64),
                (&mut local.cima, 2000 + indice as u64),
                (&mut local.baixo, 3000 + indice as u64),
            ] {
                let dados = bytes_q8_0(trecho.linhas, trecho.colunas, semente);
                trecho.posicao = arquivo.metadata().unwrap().len();
                arquivo.write_all(&dados).unwrap();
            }
            locais.push(local);
        }
        arquivo.flush().unwrap();
        locais
    }

    /// Especialista na memória montado dos mesmos bytes do arquivo.
    fn especialista_memoria(indice: usize) -> EspecialistaQ4k {
        let porta = MatrizBlocos::nova(
            TipoBloco::Q8_0,
            FF,
            DIM,
            bytes_q8_0(FF, DIM, 1000 + indice as u64),
        )
        .unwrap();
        let cima = MatrizBlocos::nova(
            TipoBloco::Q8_0,
            FF,
            DIM,
            bytes_q8_0(FF, DIM, 2000 + indice as u64),
        )
        .unwrap();
        let baixo = MatrizBlocos::nova(
            TipoBloco::Q8_0,
            DIM,
            FF,
            bytes_q8_0(DIM, FF, 3000 + indice as u64),
        )
        .unwrap();
        EspecialistaQ4k::de_lineares(
            Linear::Blocos(porta),
            Linear::Blocos(cima),
            Linear::Blocos(baixo),
        )
        .unwrap()
    }

    #[test]
    fn especialista_do_arquivo_e_bit_a_bit_igual_ao_da_memoria() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
        let fonte = FonteArquivo::nova(arquivo, 0, DIM, locais).unwrap();
        let mut x = Vec::with_capacity(DIM);
        let mut lcg = Lcg(42);
        for _ in 0..DIM {
            x.push(((lcg.proximo() % 2001) as f32 - 1000.0) / 1000.0);
        }
        for i in 0..3 {
            let do_arquivo = fonte.especialista(i).unwrap();
            let da_memoria = especialista_memoria(i);
            let resultado_arquivo = do_arquivo.aplicar(&x).unwrap();
            let resultado_memoria = da_memoria.aplicar(&x).unwrap();
            assert_eq!(resultado_arquivo.len(), resultado_memoria.len());
            for (a, b) in resultado_arquivo.iter().zip(resultado_memoria.iter()) {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        }
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn cache_despeja_em_lru_com_orcamento_para_dois() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        // Cada especialista ocupa 3 trechos de 64×32 Q8_0 = 64×34 = 2176
        // bytes cada, total 6528; orçamento para exatamente dois.
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 2 * 6528).unwrap();
        let fonte = FonteArquivo::nova(arquivo.clone(), 0, DIM, locais).unwrap();
        let x = vec![0.5f32; DIM];
        // 0: falta. 1: falta. 0: acerto. 2: falta e despeja 1. 1: falta e despeja 0.
        fonte.especialista(0).unwrap().aplicar(&x).unwrap();
        fonte.especialista(1).unwrap().aplicar(&x).unwrap();
        fonte.especialista(0).unwrap().aplicar(&x).unwrap();
        fonte.especialista(2).unwrap().aplicar(&x).unwrap();
        fonte.especialista(1).unwrap().aplicar(&x).unwrap();
        let stats = arquivo.estatisticas();
        assert_eq!(stats.acertos, 1);
        assert_eq!(stats.faltas, 4);
        assert_eq!(stats.despejos, 2);
        assert_eq!(stats.bytes_em_uso, 2 * 6528);
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn adiantar_le_antes_e_o_pedido_vira_acerto_com_o_mesmo_resultado() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
        let fonte = FonteArquivo::nova(arquivo.clone(), 0, DIM, locais).unwrap();
        // Sem nenhum pedido ainda, esperar volta na hora.
        arquivo.aguardar_adiantamentos();
        // Índice fora do intervalo é ignorado; 2 repetido só é lido uma vez.
        fonte.adiantar(&[2, 0, 9, 2]);
        arquivo.aguardar_adiantamentos();
        let stats = arquivo.estatisticas();
        assert_eq!((stats.acertos, stats.faltas, stats.adiantados), (0, 0, 2));
        let x = vec![0.5f32; DIM];
        for i in [0, 2] {
            let do_cache = fonte.especialista(i).unwrap().aplicar(&x).unwrap();
            let da_memoria = especialista_memoria(i).aplicar(&x).unwrap();
            assert_eq!(do_cache, da_memoria, "especialista {i}");
        }
        let stats = arquivo.estatisticas();
        assert_eq!((stats.acertos, stats.faltas), (2, 0));
        // O 1 não foi adiantado: falta normal.
        fonte.especialista(1).unwrap();
        assert_eq!(arquivo.estatisticas().faltas, 1);
        drop(fonte);
        drop(arquivo);
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn indice_fora_do_intervalo_e_erro() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
        let fonte = FonteArquivo::nova(arquivo, 0, DIM, locais).unwrap();
        assert!(matches!(
            fonte.especialista(3),
            Err(ErroPassada::Tamanho { .. })
        ));
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn nova_rejeita_porta_com_colunas_erradas() {
        let caminho = caminho_temporario();
        let mut locais = escrever_tres(&caminho);
        locais[0].porta.colunas = DIM + 1;
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
        assert!(matches!(
            FonteArquivo::nova(arquivo, 0, DIM, locais),
            Err(ErroPassada::Tamanho { .. })
        ));
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn nova_rejeita_trecho_que_passa_do_fim_do_arquivo() {
        let caminho = caminho_temporario();
        let mut locais = escrever_tres(&caminho);
        locais[0].porta.posicao = u64::MAX - 10;
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
        assert!(matches!(
            FonteArquivo::nova(arquivo, 0, DIM, locais),
            Err(ErroPassada::Tamanho { .. })
        ));
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn abrir_caminho_inexistente_e_erro() {
        let caminho = caminho_temporario();
        assert!(matches!(
            ArquivoEspecialistas::abrir(&caminho, 1024),
            Err(ErroDisco::Io(_))
        ));
    }
}
