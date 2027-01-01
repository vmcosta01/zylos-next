//! Especialistas do MoE lidos do arquivo GGUF só quando o roteador os escolhe.
//!
//! O Qwen4 real tem ~19 GB de especialistas e o PC tem 24 GB de RAM, então
//! os especialistas não podem ficar todos na memória: cada um é lido do
//! arquivo na primeira vez que é escolhido e guardado, já montado, num cache em
//! RAM de orçamento fixo, com despejo LRU quando o orçamento estoura. Os pesos não são
//! copiados: ficam no arquivo mapeado (`mapa.rs`).
//!
//! Várias leituras correm ao mesmo tempo, sem segurar o cache: quem precisa de
//! um especialista que já está sendo lido espera essa leitura, em vez de repeti-la.

use crate::blocos::{MatrizBlocos, TipoBloco};
use crate::cache::{CacheEspecialistas, Chave, Estatisticas};
use crate::linear::Linear;
use crate::mapa::{Dados, Mapa};
use crate::moe::{EspecialistaQ4k, FonteEspecialistas};
use crate::passada::ErroPassada;
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, TryLockError, Weak};

/// Quantos pedidos de adiantamento podem esperar na fila; além disso, os
/// novos são descartados (a leitura de verdade acontece no pedido normal).
const FILA_ADIANTAR: usize = 64;

/// Quantas tarefas leem especialistas adiantados ao mesmo tempo.
const LEITORES: usize = 4;

/// Quantas vezes o arquivo é aberto. O Windows atende uma leitura por vez em cada
/// arquivo aberto, então leituras ao mesmo tempo pedem aberturas separadas.
const ABERTURAS: usize = 8;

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

/// O que as tarefas dividem: o cache e o que está a caminho dele.
struct Estante {
    cache: CacheEspecialistas<Arc<EspecialistaQ4k>>,
    /// Especialistas que alguém está lendo agora.
    lendo: HashSet<Chave>,
    /// Pedidos de adiantamento na fila ou em leitura.
    pendentes: usize,
}

/// Arquivo de especialistas com cache em RAM de orçamento fixo.
pub struct ArquivoEspecialistas {
    aberturas: Vec<Mutex<File>>,
    /// `None` se o sistema não pôde mapear o arquivo: aí cada especialista é copiado.
    mapa: Option<Arc<Mapa>>,
    estante: Mutex<Estante>,
    /// Avisa que uma leitura ou um adiantamento terminou.
    terminou: Condvar,
    tamanho: u64,
    /// Fila das tarefas de adiantamento, criada no primeiro pedido.
    fila: Mutex<Option<SyncSender<(Chave, LocalEspecialista)>>>,
    /// O próprio arquivo, sem segurá-lo vivo: as tarefas terminam quando ele
    /// é solto e a fila fecha.
    eu: Weak<ArquivoEspecialistas>,
}

/// Tranca, e segue também se outra linha entrou em pânico com a tranca.
fn trancar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner())
}

/// Marca que um especialista está sendo lido; ao sair, por qualquer caminho,
/// tira a marca e acorda quem o espera.
struct Lendo<'a> {
    arquivo: &'a ArquivoEspecialistas,
    chave: Chave,
}

impl Drop for Lendo<'_> {
    fn drop(&mut self) {
        trancar(&self.arquivo.estante).lendo.remove(&self.chave);
        self.arquivo.terminou.notify_all();
    }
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
        let aberturas = (0..ABERTURAS)
            .map(|_| File::open(caminho))
            .collect::<Result<Vec<_>, _>>()
            .map_err(ErroDisco::Io)?;
        let tamanho = aberturas[0].metadata().map_err(ErroDisco::Io)?.len();
        let mapa = Mapa::abrir(&aberturas[0]).ok();
        Ok(Arc::new_cyclic(|eu| Self {
            mapa,
            aberturas: aberturas.into_iter().map(Mutex::new).collect(),
            estante: Mutex::new(Estante {
                cache: CacheEspecialistas::novo(orcamento_bytes),
                lendo: HashSet::new(),
                pendentes: 0,
            }),
            terminou: Condvar::new(),
            tamanho,
            fila: Mutex::new(None),
            eu: eu.clone(),
        }))
    }

    /// Lê e monta um especialista. Devolve também quantos bytes ele ocupa.
    fn ler_especialista(
        &self,
        local: &LocalEspecialista,
    ) -> Result<(Arc<EspecialistaQ4k>, usize), ErroPassada> {
        let mut total = 0usize;
        let mut matriz = |t: &Trecho| -> Result<Linear, ErroPassada> {
            let n = t.bytes().ok_or(ErroPassada::Tamanho {
                esperado: 0,
                recebido: 0,
            })?;
            total = total.saturating_add(n);
            let dados = self.dados(t.posicao, n)?;
            Ok(Linear::Blocos(MatrizBlocos::nova(
                t.tipo, t.linhas, t.colunas, dados,
            )?))
        };
        let (porta, cima, baixo) = (
            matriz(&local.porta)?,
            matriz(&local.cima)?,
            matriz(&local.baixo)?,
        );
        Ok((
            Arc::new(EspecialistaQ4k::de_lineares(porta, cima, baixo)?),
            total,
        ))
    }

    /// O especialista pedido pela passada: do cache, da leitura que já está em
    /// curso ou, em último caso, lido aqui mesmo.
    fn pedir(
        &self,
        chave: Chave,
        local: &LocalEspecialista,
    ) -> Result<Arc<EspecialistaQ4k>, ErroPassada> {
        let mut estante = trancar(&self.estante);
        estante.cache.contar_uso(chave);
        loop {
            if let Some(pronto) = estante.cache.pegar(chave) {
                return Ok(pronto);
            }
            if estante.lendo.insert(chave) {
                break;
            }
            // Outra tarefa o está lendo. Se ela falhar, ou se ele sair do cache
            // antes desta acordar, a volta seguinte lê.
            estante = self
                .terminou
                .wait(estante)
                .unwrap_or_else(|envenenado| envenenado.into_inner());
        }
        estante.cache.contar_falta();
        drop(estante);
        let _lendo = Lendo {
            arquivo: self,
            chave,
        };
        let (especialista, bytes) = self.ler_especialista(local)?;
        trancar(&self.estante)
            .cache
            .guardar(chave, Arc::clone(&especialista), bytes);
        Ok(especialista)
    }

    /// Cria as tarefas de adiantamento, que terminam quando a fila fecha.
    /// `None` se nenhuma pôde ser criada.
    fn criar_leitores(&self) -> Option<SyncSender<(Chave, LocalEspecialista)>> {
        let (envia, recebe) = mpsc::sync_channel(FILA_ADIANTAR);
        let recebe = Arc::new(Mutex::new(recebe));
        let criadas = (0..LEITORES)
            .filter(|_| {
                let recebe = Arc::clone(&recebe);
                let eu = self.eu.clone();
                std::thread::Builder::new()
                    .name("zylos-adiantar".into())
                    .spawn(move || loop {
                        // A tranca só dura até chegar um pedido.
                        let pedido = trancar(&recebe).recv();
                        let (Ok((chave, local)), Some(arquivo)) = (pedido, eu.upgrade()) else {
                            break;
                        };
                        arquivo.adiantar_um(chave, &local);
                        arquivo.tirar_pendente();
                    })
                    .is_ok()
            })
            .count();
        (criadas > 0).then_some(envia)
    }

    /// Põe um pedido na fila de adiantamento, criando as tarefas se preciso.
    /// Fila cheia ou sem tarefas: o pedido é descartado.
    fn enfileirar(&self, chave: Chave, local: LocalEspecialista) {
        let mut fila = trancar(&self.fila);
        if fila.is_none() {
            *fila = self.criar_leitores();
        }
        let Some(envia) = fila.as_ref() else {
            return;
        };
        trancar(&self.estante).pendentes += 1;
        if let Err(erro) = envia.try_send((chave, local)) {
            if matches!(erro, TrySendError::Disconnected(_)) {
                *fila = None;
            }
            drop(fila);
            self.tirar_pendente();
        }
    }

    fn tirar_pendente(&self) {
        let mut estante = trancar(&self.estante);
        estante.pendentes = estante.pendentes.saturating_sub(1);
        drop(estante);
        self.terminou.notify_all();
    }

    /// Lê e guarda um especialista, se ainda não estiver no cache nem a caminho.
    /// Erro de leitura não é avisado aqui: aparece no pedido de verdade.
    fn adiantar_um(&self, chave: Chave, local: &LocalEspecialista) {
        {
            let mut estante = trancar(&self.estante);
            if estante.cache.contem(chave) || !estante.lendo.insert(chave) {
                return;
            }
        }
        let _lendo = Lendo {
            arquivo: self,
            chave,
        };
        if let Ok((especialista, bytes)) = self.ler_especialista(local) {
            trancar(&self.estante)
                .cache
                .guardar_adiantado(chave, especialista, bytes);
        }
    }

    // peça solta: os testes esperam a leitura adiantada terminar
    /// Espera terminarem todos os adiantamentos já pedidos. É para testes e
    /// medições, não para a passada.
    pub fn aguardar_adiantamentos(&self) {
        let mut estante = trancar(&self.estante);
        while estante.pendentes > 0 {
            estante = self
                .terminou
                .wait(estante)
                .unwrap_or_else(|envenenado| envenenado.into_inner());
        }
    }

    /// Uma abertura do arquivo que ninguém esteja usando; se todas estão em
    /// uso, espera a primeira.
    fn abertura(&self) -> MutexGuard<'_, File> {
        for abertura in &self.aberturas {
            match abertura.try_lock() {
                Ok(livre) => return livre,
                Err(TryLockError::Poisoned(envenenado)) => return envenenado.into_inner(),
                Err(TryLockError::WouldBlock) => {}
            }
        }
        trancar(&self.aberturas[0])
    }

    /// Troca o orçamento do cache; se diminuir, solta já os menos recentes.
    pub fn ajustar_orcamento(&self, orcamento_bytes: usize) {
        trancar(&self.estante)
            .cache
            .ajustar_orcamento(orcamento_bytes);
    }

    /// Quantas vezes cada especialista foi pedido, para salvar o perfil.
    pub fn usos(&self) -> Vec<(Chave, u64)> {
        trancar(&self.estante).cache.usos()
    }

    /// Estatísticas do cache.
    pub fn estatisticas(&self) -> Estatisticas {
        trancar(&self.estante).cache.estatisticas()
    }

    /// Se os pesos vêm do arquivo mapeado, sem cópia.
    pub(crate) fn mapeado(&self) -> bool {
        self.mapa.is_some()
    }

    /// Os `n` bytes a partir da posição absoluta, no arquivo mapeado. Se isso falhar, lê
    /// uma cópia, que diz o erro.
    fn dados(&self, posicao: u64, n: usize) -> Result<Dados, ErroPassada> {
        let no_mapa = || {
            let inicio = usize::try_from(posicao).ok()?;
            self.mapa.as_ref()?.trazer(inicio..inicio.checked_add(n)?)
        };
        match no_mapa() {
            Some(fatia) => Ok(Dados::DoArquivo(fatia)),
            None => Ok(self.ler(posicao, n)?.into()),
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
        let mut guarda = self.abertura();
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
        self.arquivo.pedir(chave, local)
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
        trancar(&self.arquivo.estante).cache.contem(chave)
    }

    fn contar_usos(&self, indices: &[usize]) {
        let mut estante = trancar(&self.arquivo.estante);
        for &i in indices {
            let Ok(especialista) = u16::try_from(i) else {
                continue;
            };
            estante.cache.contar_uso(Chave {
                camada: self.camada,
                especialista,
            });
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
            self.arquivo.enfileirar(chave, local.clone());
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
    fn usos_da_placa_contam_no_perfil_sem_ler_o_disco() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
        let fonte = FonteArquivo::nova(arquivo.clone(), 0, DIM, locais).unwrap();
        fonte.contar_usos(&[2, 0, 2]);
        let mut usos = arquivo.usos();
        usos.sort_by_key(|(c, _)| c.especialista);
        let contas: Vec<(u16, u64)> = usos.iter().map(|(c, n)| (c.especialista, *n)).collect();
        assert_eq!(contas, vec![(0, 1), (2, 2)]);
        let stats = arquivo.estatisticas();
        assert_eq!((stats.acertos, stats.faltas, stats.bytes_em_uso), (0, 0, 0));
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
    fn varios_nucleos_ao_mesmo_tempo_leem_cada_especialista_uma_vez_so() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        for _ in 0..30 {
            let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
            let fonte = FonteArquivo::nova(arquivo.clone(), 0, DIM, locais.clone()).unwrap();
            fonte.adiantar(&[0, 1]);
            let largada = std::sync::Barrier::new(8);
            std::thread::scope(|s| {
                for t in 0..8 {
                    let (fonte, largada) = (&fonte, &largada);
                    s.spawn(move || {
                        largada.wait();
                        for i in 0..3 {
                            fonte.especialista((t + i) % 3).unwrap();
                        }
                    });
                }
            });
            arquivo.aguardar_adiantamentos();
            let stats = arquivo.estatisticas();
            assert_eq!(stats.faltas + stats.adiantados, 3, "{stats:?}");
            assert_eq!(stats.acertos + stats.faltas, 24, "{stats:?}");
            assert_eq!(arquivo.usos().iter().map(|&(_, n)| n).sum::<u64>(), 24);
        }
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn leitura_que_falha_da_erro_a_todos_e_nao_prende_ninguem() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 1 << 20).unwrap();
        let fonte = FonteArquivo::nova(arquivo.clone(), 0, DIM, locais).unwrap();
        // O arquivo encolhe depois de aberto: toda leitura passa a falhar.
        std::fs::OpenOptions::new()
            .write(true)
            .open(&caminho)
            .unwrap()
            .set_len(10)
            .unwrap();
        fonte.adiantar(&[0, 1, 2]);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| assert!(fonte.especialista(0).is_err()));
            }
        });
        arquivo.aguardar_adiantamentos();
        assert_eq!(arquivo.estatisticas().bytes_em_uso, 0);
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn orcamento_que_nao_cabe_um_ainda_entrega_a_todos() {
        let caminho = caminho_temporario();
        let locais = escrever_tres(&caminho);
        let arquivo = ArquivoEspecialistas::abrir(&caminho, 100).unwrap();
        let fonte = FonteArquivo::nova(arquivo.clone(), 0, DIM, locais).unwrap();
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| fonte.especialista(1).unwrap());
            }
        });
        assert_eq!(arquivo.estatisticas().faltas, 4);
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
