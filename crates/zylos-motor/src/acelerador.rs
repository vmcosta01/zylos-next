//! Interface da placa de vídeo do motor (tarefa 9).
//!
//! O motor fala com a placa só por estes dois traços. A primeira
//! implementação é a CUDA (`placa_cuda`, atrás do recurso `cuda`); o Vulkan
//! entra depois como outra implementação, sem mudar o resto do motor
//! (escolha do Victor em 29/12: "CUDA agora e Vulkan depois").
//!
//! A placa recebe a matriz como está no GGUF (os mesmos bytes quantizados) e
//! faz o produto matriz-vetor lá. O resultado não é bit a bit igual ao da CPU
//! (a ordem das somas muda), por isso o gabarito continua na CPU.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::blocos::{MatrizBlocos, TipoBloco};

/// Erro do caminho da placa. Qualquer erro faz o motor voltar para a CPU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroPlaca {
    /// Não há placa, driver ou biblioteca.
    Indisponivel(String),
    /// A placa não sabe multiplicar este tipo de bloco.
    Tipo(TipoBloco),
    /// Erro devolvido pelo driver.
    Driver(String),
    /// Vetor de entrada com tamanho errado.
    Entrada {
        /// Colunas da matriz.
        esperado: usize,
        /// Tamanho recebido.
        recebido: usize,
    },
}

impl fmt::Display for ErroPlaca {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Indisponivel(e) => write!(f, "placa indisponível: {e}"),
            Self::Tipo(t) => write!(f, "a placa não multiplica {t:?}"),
            Self::Driver(e) => write!(f, "driver da placa: {e}"),
            Self::Entrada { esperado, recebido } => {
                write!(
                    f,
                    "entrada com {recebido} valores; a matriz tem {esperado} colunas"
                )
            }
        }
    }
}

impl std::error::Error for ErroPlaca {}

/// Uma placa de vídeo aberta.
pub trait Placa: Send + Sync {
    /// Nome para o registro (modelo da placa e caminho usado).
    fn nome(&self) -> String;
    /// Memória da placa em bytes: (livre, total).
    fn memoria(&self) -> Result<(usize, usize), ErroPlaca>;
    /// `true` quando a placa multiplica matrizes deste tipo.
    fn suporta(&self, tipo: TipoBloco) -> bool;
    /// Copia a matriz para a placa.
    fn subir(&self, m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca>;
    /// Monta na placa uma camada GDN inteira (projeções já na placa, conv,
    /// recorrência e porta), com o estado morando nela. O padrão: não sabe.
    fn subir_gdn(&self, _partes: &PartesGdn<'_>) -> Result<Arc<dyn GdnNaPlaca>, ErroPlaca> {
        Err(ErroPlaca::Indisponivel("esta placa não roda o GDN".into()))
    }
    /// Várias matrizes, cada uma com os seus vetores, numa ida e volta só
    /// (uma subida, todos os lançamentos, uma descida). O padrão faz uma ida e
    /// volta por matriz.
    fn matmat_juntas(&self, contas: &[ContaNaPlaca<'_>]) -> Result<Vec<Vec<Vec<f32>>>, ErroPlaca> {
        contas.iter().map(|(m, xs)| m.matmat(xs)).collect()
    }
    /// Sobe `quantos` especialistas, descritos por `partes` (índice e as
    /// três matrizes: porta, cima e baixo). Devolve `Err` se a placa não
    /// tem conta para isso.
    fn subir_especialistas(
        &self,
        quantos: usize,
        partes: &[(usize, [&MatrizBlocos; 3])],
    ) -> Result<Arc<dyn EspecialistasNaPlaca>, ErroPlaca> {
        let _ = (quantos, partes);
        Err(ErroPlaca::Indisponivel("placa sem especialistas".into()))
    }
    /// Monta na placa uma mistura de entrada das conexões hiper (norma,
    /// projeções down e up já na placa, porta e média). O padrão: não sabe.
    fn subir_hc(&self, _partes: &PartesHc<'_>) -> Result<Arc<dyn HcNaPlaca>, ErroPlaca> {
        Err(ErroPlaca::Indisponivel(
            "esta placa não roda as conexões hiper".into(),
        ))
    }
    /// Contas de especialistas de um bloco de leitura. `saidas[c][j]` é
    /// baixo(silu(porta·x) ⊙ (cima·x)) para `x = xs[contas[c].palavras[j]]`. Sobe os pesos em
    /// grupos que cabem em `teto_bytes` (pesos mais as entradas e saídas do grupo), faz as
    /// contas e desce tudo; nada fica na placa depois. O padrão: não sabe.
    fn especialistas_do_bloco(
        &self,
        contas: &[ContaDoBloco<'_>],
        xs: &[&[f32]],
        teto_bytes: usize,
    ) -> Result<Vec<Vec<Vec<f32>>>, ErroPlaca> {
        let _ = (contas, xs, teto_bytes);
        Err(ErroPlaca::Indisponivel("placa sem contas de bloco".into()))
    }
}

/// Uma conta de especialista num bloco de leitura: as três matrizes (porta, cima, baixo) e
/// as palavras, índices em `xs`, que o escolheram, em ordem.
pub struct ContaDoBloco<'a> {
    pub pesos: [&'a MatrizBlocos; 3],
    pub palavras: &'a [usize],
}

/// Uma matriz da placa e os vetores que ela multiplica.
pub type ContaNaPlaca<'a> = (Arc<dyn MatrizNaPlaca>, &'a [&'a [f32]]);

/// O que a placa precisa para montar uma mistura das conexões hiper (veja
/// [`Placa::subir_hc`]).
pub struct PartesHc<'a> {
    /// Número de fluxos.
    pub hc: usize,
    /// Dimensão do modelo.
    pub dim: usize,
    /// Posto da projeção baixa.
    pub posto: usize,
    /// Épsilon da norma.
    pub eps: f32,
    /// Peso da norma, por elemento (`hc * dim`).
    pub norm: &'a [f32],
    /// Projeções na placa: down (`posto + hc` linhas) e up (`hc * dim`).
    pub projecoes: [Arc<dyn MatrizNaPlaca>; 2],
}

/// Especialistas de uma camada MoE fixos na placa.
pub trait EspecialistasNaPlaca: Send + Sync {
    /// Bytes de pesos na placa.
    fn bytes(&self) -> usize;
    /// Se o especialista `i` está na placa.
    fn tem(&self, i: usize) -> bool;
    /// Σ peso·especialista_i(x) dos escolhidos, numa ida e volta, na ordem dada.
    fn aplicar(&self, x: &[f32], escolhidos: &[(usize, f32)]) -> Result<Vec<f32>, ErroPlaca>;
    /// Põe o especialista `entra` no lugar do `sai`, na mesma memória (108.3). Se a cópia
    /// falhar no meio, nenhum dos dois fica na placa. Só entre duas passadas.
    fn trocar(
        &self,
        _sai: usize,
        _entra: usize,
        _pesos: [&MatrizBlocos; 3],
    ) -> Result<(), ErroPlaca> {
        Err(ErroPlaca::Indisponivel(
            "esta placa não troca especialistas".into(),
        ))
    }
}

/// Mistura de entrada das conexões hiper na placa. Não guarda estado entre
/// palavras: qualquer conversa usa, uma de cada vez.
pub trait HcNaPlaca: Send + Sync {
    /// Bytes ocupados na placa, além das projeções.
    fn bytes(&self) -> usize;
    /// `fluxos` (`hc * dim`) -> (entrada da camada, `dim`; inject, `hc`).
    fn misturar(&self, fluxos: &[f32]) -> Result<(Vec<f32>, Vec<f32>), ErroPlaca>;
    /// Várias misturas numa ida e volta só (várias palavras ou conversas).
    /// Mesmo resultado de [`Self::misturar`] em cada uma.
    fn misturar_varios(&self, fluxos: &[&[f32]]) -> Result<Vec<EntradaMisturada>, ErroPlaca> {
        fluxos.iter().map(|f| self.misturar(f)).collect()
    }
    /// Para a placa reconhecer as próprias peças (veja [`GdnNaPlaca::meia_camada`]).
    fn como_any(&self) -> Option<&dyn std::any::Any> {
        None
    }
    /// Meia camada em duas idas e voltas, com o meio na CPU: esta mistura,
    /// as projeções `entrada` sobre ela, e desce a entrada e as projeções;
    /// `meio(entrada, projeções)` faz a conta da CPU; sobe o resultado, passa
    /// por `saida`, soma de volta aos fluxos e faz a mistura `hc_f`. `fluxos`
    /// sai atualizado; devolve a entrada dos especialistas e o inject.
    /// `Ok(None)`: esta placa não junta as peças e nada foi feito. Se `meio`
    /// devolve `None`, a conta para com erro (quem chamou guardou o motivo).
    fn meia_camada_com(
        &self,
        hc_f: &dyn HcNaPlaca,
        entrada: &[Arc<dyn MatrizNaPlaca>],
        saida: &dyn MatrizNaPlaca,
        fluxos: &mut [f32],
        meio: &mut Meio<'_>,
    ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
        let _ = (hc_f, entrada, saida, fluxos, meio);
        Ok(None)
    }
}

/// A conta da CPU no meio de [`HcNaPlaca::meia_camada_com`].
pub type Meio<'a> = dyn FnMut(&[f32], &[Vec<f32>]) -> Option<Vec<f32>> + 'a;

/// O que a placa precisa para montar uma camada GDN (veja [`Placa::subir_gdn`]).
pub struct PartesGdn<'a> {
    /// Dimensão do modelo.
    pub dim: usize,
    /// Cabeças de chave/consulta.
    pub hk: usize,
    /// Cabeças de valor.
    pub hv: usize,
    /// Dimensão da chave.
    pub dk: usize,
    /// Dimensão do valor.
    pub dv: usize,
    /// Cabeça K = `h % hk` (GGUF) em vez de `h / (hv / hk)`.
    pub layout_gguf: bool,
    /// Épsilon das normas.
    pub eps: f32,
    /// Pesos da conv, 4 por canal.
    pub conv: &'a [f32],
    /// Log dos decaimentos, por cabeça v.
    pub a_log: &'a [f32],
    /// Viés do decaimento, por cabeça v.
    pub dt_bias: &'a [f32],
    /// Peso do RMSNorm da saída (`dv`).
    pub w_norm: &'a [f32],
    /// Projeções na placa: qkv, z, a, b e saída.
    pub projecoes: [Arc<dyn MatrizNaPlaca>; 5],
}

/// Entrada de uma camada (`dim`) e o inject (`hc`) para somá-la de volta.
pub type EntradaMisturada = (Vec<f32>, Vec<f32>);

/// Camada GDN morando na placa. O estado (histórico da conv e matrizes S) de
/// UMA conversa fica nela, marcado com o `dono` que o carregou; outra
/// conversa só a usa depois que o dono descarregar.
pub trait GdnNaPlaca: Send + Sync {
    /// Bytes ocupados na placa, além das projeções.
    fn bytes(&self) -> usize;
    /// Sobe o estado de `dono`. `Ok(false)`: a camada está com outro dono, e
    /// quem chamou segue na CPU.
    fn carregar(&self, dono: u64, historico: &[f32], s: &[f32]) -> Result<bool, ErroPlaca>;
    /// Desce o estado de `dono` e libera a camada.
    fn descarregar(&self, dono: u64, historico: &mut [f32], s: &mut [f32])
        -> Result<(), ErroPlaca>;
    /// Uma palavra: `x` (entrada da mistura, `dim`) -> saída de `w_out` (`dim`).
    fn passo(&self, dono: u64, x: &[f32]) -> Result<Vec<f32>, ErroPlaca>;
    /// Copia o estado de `dono` para a RAM sem liberar a camada.
    fn copiar(&self, dono: u64, historico: &mut [f32], s: &mut [f32]) -> Result<(), ErroPlaca>;
    /// Libera a camada sem descer o estado (o dono foi jogado fora).
    fn soltar(&self, dono: u64);
    /// Meia camada numa ida e volta só: a mistura de entrada `hc_a`, um
    /// [`Self::passo`], a soma de volta aos fluxos e a mistura `hc_f` da parte
    /// dos especialistas. `fluxos` sai atualizado; devolve a entrada dos
    /// especialistas e o inject deles. `Ok(None)`: esta placa não junta essas
    /// peças, e quem chamou faz uma de cada vez.
    fn meia_camada(
        &self,
        dono: u64,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        fluxos: &mut [f32],
    ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
        let _ = (dono, hc_a, hc_f, fluxos);
        Ok(None)
    }
    /// [`Self::meia_camada`] de várias palavras seguidas da mesma conversa, com o mesmo
    /// resultado, bit a bit, de uma chamada por palavra. A placa deve fazer todas numa ida
    /// e volta; o padrão faz uma por palavra. `Ok(None)`: nada foi feito.
    fn meia_camada_varias(
        &self,
        dono: u64,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        fluxos: &mut [Vec<f32>],
    ) -> Result<Option<Vec<EntradaMisturada>>, ErroPlaca> {
        // Só a primeira palavra pode dar `None`: as peças são as mesmas para todas.
        fluxos
            .iter_mut()
            .map(|f| self.meia_camada(dono, hc_a, hc_f, f))
            .collect()
    }
    /// Guarda na própria placa uma cópia do estado de `dono`, no lugar da anterior, para
    /// [`Self::voltar`]. `Ok(false)`: esta placa não guarda.
    fn marcar(&self, dono: u64) -> Result<bool, ErroPlaca> {
        let _ = dono;
        Ok(false)
    }
    /// Volta o estado de `dono` ao da última [`Self::marcar`]. Erro se não há cópia dele.
    fn voltar(&self, dono: u64) -> Result<(), ErroPlaca> {
        Err(ErroPlaca::Driver(format!("sem cópia do estado de {dono}")))
    }
}

/// Matriz guardada na placa.
pub trait MatrizNaPlaca: Send + Sync {
    /// Linhas (saídas).
    fn linhas(&self) -> usize;
    /// Colunas (entradas).
    fn colunas(&self) -> usize;
    /// Bytes ocupados na placa.
    fn bytes(&self) -> usize;
    /// `y = W·x`, calculado na placa.
    fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPlaca>;
    /// `W·x` para vários `x` de uma vez. A placa deve subir e descer tudo
    /// numa ida só (uma espera por lote, não uma por vetor); o padrão chama
    /// [`Self::matvec`] para cada um.
    fn matmat(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPlaca> {
        xs.iter().map(|x| self.matvec(x)).collect()
    }
    /// A matriz concreta, para a própria placa reconhecer as suas (o GDN na
    /// placa encadeia as projeções sem descer à RAM).
    fn como_any(&self) -> Option<&dyn std::any::Any> {
        None
    }
}

/// Tipos que a primeira versão da placa multiplica: os do QUASAR Q4_K_M.
pub const TIPOS_DA_PLACA: [TipoBloco; 7] = [
    TipoBloco::Q8_0,
    TipoBloco::Q4K,
    TipoBloco::Q5K,
    TipoBloco::Q6K,
    TipoBloco::Iq4Xs,
    TipoBloco::Bf16,
    TipoBloco::F32,
];

// ---------------------------------------------------------------------------
// Registro: quais matrizes do modelo estão na placa.
// ---------------------------------------------------------------------------

/// Regras para escolher o que sobe para a placa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plano {
    /// Memória da placa que nunca é usada (folga para o driver, o vídeo do
    /// Windows e outros programas). O conselho fixou 512 MB.
    pub folga_bytes: usize,
    /// Matrizes menores que isto ficam na CPU: o vaivém da entrada e da
    /// saída custa mais que a conta (medido no PC em 29/12: BF16 de 64
    /// linhas levou 0,04 ms na placa contra 0,01 ms na CPU).
    pub minimo_bytes: usize,
    /// Teto de pesos na placa, além da folga (o que for menor vale).
    /// `usize::MAX`: sem teto.
    pub maximo_bytes: usize,
}

impl Default for Plano {
    fn default() -> Self {
        Self {
            folga_bytes: 512 << 20,
            minimo_bytes: 2 << 20,
            maximo_bytes: usize::MAX,
        }
    }
}

/// Resumo do que está na placa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ocupacao {
    /// Matrizes na placa.
    pub matrizes: usize,
    /// Bytes de pesos na placa.
    pub bytes: usize,
    /// Matrizes oferecidas que ficaram na CPU (pequenas, tipo sem conta na
    /// placa ou sem memória).
    pub recusadas: usize,
}

struct Registro {
    placa: Arc<dyn Placa>,
    plano: Plano,
    /// Memória que ainda pode ser usada (já sem a folga).
    restante: usize,
    matrizes: std::collections::HashMap<u64, Arc<dyn MatrizNaPlaca>>,
    /// Camadas GDN na placa, pela identidade da projeção qkv.
    gdns: std::collections::HashMap<u64, Arc<dyn GdnNaPlaca>>,
    /// Misturas das conexões hiper na placa, pela identidade da projeção down.
    hcs: std::collections::HashMap<u64, Arc<dyn HcNaPlaca>>,
    /// Peças de especialistas fixas na placa, por camada.
    especialistas: Vec<Arc<dyn EspecialistasNaPlaca>>,
    ocupacao: Ocupacao,
}

impl Registro {
    /// Bytes que ainda podem subir. A memória livre de verdade também conta:
    /// o driver gasta mais do que os bytes somados em `restante`, e outro
    /// programa pode ter ocupado a placa depois da instalação.
    fn espaco_livre(&self) -> usize {
        let livre = self.placa.memoria().map_or(0, |(livre, _)| livre);
        self.restante
            .min(livre.saturating_sub(self.plano.folga_bytes))
    }
}

static REGISTRO: std::sync::RwLock<Option<Registro>> = std::sync::RwLock::new(None);

/// Placa pausada pelo vigia (quente demais, energia alta ou sem leitura):
/// as contas seguem na CPU, mas os pesos continuam lá para a volta.
static PAUSADA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Placa solta de vez (pedido de quem usa o PC ou falta de memória nela):
/// só volta reiniciando o motor.
static SOLTA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `true` enquanto o motor pode mandar contas para a placa.
pub fn placa_em_uso() -> bool {
    !PAUSADA.load(Ordering::Acquire) && !SOLTA.load(Ordering::Acquire)
}

/// `true` depois de [`soltar_placa`].
pub fn placa_solta() -> bool {
    SOLTA.load(Ordering::Acquire)
}

/// Teto de memória de uma chamada de [`especialistas_do_bloco`].
pub const TETO_DO_BLOCO: usize = 512 << 20;

/// Contas de especialistas de um bloco de leitura na placa, se ela estiver em uso: usa até
/// metade do espaço livre (já sem a folga), no máximo TETO_DO_BLOCO. `None` fica na CPU:
/// sem placa, pausada ou solta, sem espaço para o maior especialista, ou erro do driver.
pub fn especialistas_do_bloco(
    contas: &[ContaDoBloco<'_>],
    xs: &[&[f32]],
) -> Option<Vec<Vec<Vec<f32>>>> {
    if !placa_em_uso() || contas.is_empty() {
        return None;
    }
    let (placa, teto) = {
        let guarda = ler_registro();
        let r = guarda.as_ref()?;
        (
            Arc::clone(&r.placa),
            (r.espaco_livre() / 2).min(TETO_DO_BLOCO),
        )
    };
    placa.especialistas_do_bloco(contas, xs, teto).ok()
}

/// Para de mandar contas para a placa, sem soltar a memória dela. As contas
/// em andamento terminam; as próximas vão para a CPU, que traz de volta para
/// a RAM o estado das conversas que morava na placa antes de usá-lo.
pub fn pausar_placa() {
    PAUSADA.store(true, Ordering::Release);
}

/// Volta a usar a placa depois de [`pausar_placa`]. Não faz nada depois de
/// [`soltar_placa`].
pub fn retomar_placa() {
    PAUSADA.store(false, Ordering::Release);
}

/// Soltura pedida de fora da linha do motor (o vigia), que a linha do motor termina.
static SOLTURA_PENDENTE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Para de usar a placa já (pausada e solta, as contas seguintes vão para a CPU), sem
/// largar nada dela: largar memória de outra linha com uma conta em andamento quebra a
/// conta. A linha do motor larga de vez em [`tomar_soltura_pendente`].
pub fn pedir_soltura() {
    SOLTA.store(true, Ordering::Release);
    PAUSADA.store(true, Ordering::Release);
    SOLTURA_PENDENTE.store(true, Ordering::Release);
}

/// `true` uma vez depois de [`pedir_soltura`]: quem chama (a linha do motor, entre duas
/// passadas) deve soltar a placa de vez.
pub fn tomar_soltura_pendente() -> bool {
    SOLTURA_PENDENTE.swap(false, Ordering::AcqRel)
}

/// Solta a placa até reiniciar: pausa, esquece as matrizes do registro e, a
/// partir daí, cada peça que ainda estiver presa a uma camada ou conversa é
/// solta no próximo uso (a memória da placa volta quando a última sair).
pub fn soltar_placa() {
    SOLTA.store(true, Ordering::Release);
    PAUSADA.store(true, Ordering::Release);
    desinstalar();
}

fn ler_registro() -> std::sync::RwLockReadGuard<'static, Option<Registro>> {
    REGISTRO
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn escrever_registro() -> std::sync::RwLockWriteGuard<'static, Option<Registro>> {
    REGISTRO
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Passa a usar `placa` para as matrizes oferecidas depois. Troca a placa
/// anterior, se houver, e esquece as matrizes dela. Também desfaz
/// [`pausar_placa`] e [`soltar_placa`]: só a partida do motor e os testes
/// instalam.
pub fn instalar(placa: Arc<dyn Placa>, plano: Plano) -> Result<(), ErroPlaca> {
    let (livre, _) = placa.memoria()?;
    SOLTA.store(false, Ordering::Release);
    PAUSADA.store(false, Ordering::Release);
    *escrever_registro() = Some(Registro {
        placa,
        plano,
        restante: livre
            .saturating_sub(plano.folga_bytes)
            .min(plano.maximo_bytes),
        matrizes: std::collections::HashMap::new(),
        gdns: std::collections::HashMap::new(),
        hcs: std::collections::HashMap::new(),
        especialistas: Vec::new(),
        ocupacao: Ocupacao::default(),
    });
    Ok(())
}

/// Bytes de especialistas que ainda cabem na placa, já sem a folga e sem 2%
/// para o que o driver gasta além dos pesos. Zero sem placa.
pub fn espaco_para_especialistas() -> usize {
    let livre = ler_registro().as_ref().map_or(0, Registro::espaco_livre);
    livre - livre / 50
}

/// Oferece os especialistas de uma camada para a placa. Soma os bytes das
/// três matrizes de cada parte; se passar do restante, conta como
/// recusadas e devolve `None`. Erro do driver: `None`.
pub fn oferecer_especialistas(
    quantos: usize,
    partes: &[(usize, [&MatrizBlocos; 3])],
) -> Option<Arc<dyn EspecialistasNaPlaca>> {
    let mut guarda = escrever_registro();
    let r = guarda.as_mut()?;
    let mut total = 0usize;
    for (_, matrizes) in partes {
        for m in matrizes {
            total = total.saturating_add(m.bytes());
        }
    }
    if total > r.espaco_livre() {
        r.ocupacao.recusadas += partes.len();
        return None;
    }
    // Reserva antes de soltar o registro: outra subida não usa o mesmo espaço.
    r.restante -= total;
    let placa = Arc::clone(&r.placa);
    drop(guarda);
    let subido = placa.subir_especialistas(quantos, partes);
    let mut guarda = escrever_registro();
    let r = guarda.as_mut()?;
    match subido {
        Ok(subido) => {
            r.ocupacao.bytes = r.ocupacao.bytes.saturating_add(total);
            r.ocupacao.matrizes += partes.len() * 3;
            r.especialistas.push(Arc::clone(&subido));
            Some(subido)
        }
        Err(_) => {
            r.restante = r.restante.saturating_add(total);
            r.ocupacao.recusadas += partes.len();
            None
        }
    }
}

// peça solta: só os testes trocam a placa no mesmo processo
/// Deixa de usar a placa: as matrizes dela são soltas e tudo volta à CPU.
pub fn desinstalar() {
    *escrever_registro() = None;
}

/// O que está na placa agora (`None` sem placa).
pub fn ocupacao() -> Option<Ocupacao> {
    ler_registro().as_ref().map(|r| r.ocupacao)
}

/// Oferece uma matriz que vive enquanto o modelo viver. Sobe para a placa se
/// o tipo tem conta lá, se ela não é pequena e se cabe na memória restante.
/// Devolve `true` quando subiu. Erro do driver: a matriz fica na CPU.
pub fn oferecer(m: &MatrizBlocos) -> bool {
    let mut guarda = escrever_registro();
    let Some(r) = guarda.as_mut() else {
        return false;
    };
    if r.matrizes.contains_key(&m.id()) {
        return true;
    }
    let cabe = m.bytes() >= r.plano.minimo_bytes && m.bytes() <= r.restante;
    if !cabe || !r.placa.suporta(m.tipo()) {
        r.ocupacao.recusadas += 1;
        return false;
    }
    match r.placa.subir(m) {
        Ok(na_placa) => {
            r.restante -= m.bytes();
            r.ocupacao.matrizes += 1;
            r.ocupacao.bytes += m.bytes();
            r.matrizes.insert(m.id(), na_placa);
            true
        }
        Err(_) => {
            r.ocupacao.recusadas += 1;
            false
        }
    }
}

/// Oferece uma camada GDN inteira. Sobe as projeções que ainda não estão na
/// placa (mesmo as pequenas: aqui elas evitam idas e voltas) e monta a camada
/// com o estado nela. Devolve `true` quando subiu; senão tudo segue como antes.
pub fn oferecer_gdn(p: &crate::gdn::PesosGdnMotor) -> bool {
    let mut guarda = escrever_registro();
    let Some(r) = guarda.as_mut() else {
        return false;
    };
    let lineares = [&p.w_qkv, &p.w_z, &p.w_a, &p.w_b, &p.w_out];
    let mut matrizes = Vec::with_capacity(5);
    for l in lineares {
        match l {
            crate::linear::Linear::Blocos(m) => matrizes.push(m),
            _ => return false,
        }
    }
    let chave = matrizes[0].id();
    if r.gdns.contains_key(&chave) {
        return true;
    }
    let Some((projecoes, novas, gasto)) = subir_que_faltam(r, &matrizes) else {
        return false;
    };
    let Ok(projecoes) = <[Arc<dyn MatrizNaPlaca>; 5]>::try_from(projecoes) else {
        return false;
    };
    let partes = PartesGdn {
        dim: p.dim,
        hk: p.hk,
        hv: p.hv,
        dk: p.dk,
        dv: p.dv,
        layout_gguf: matches!(p.layout, crate::gdn::LayoutGdn::Gguf),
        eps: p.eps,
        conv: &p.conv,
        a_log: &p.a_log,
        dt_bias: &p.dt_bias,
        w_norm: &p.w_norm,
        projecoes,
    };
    match r.placa.subir_gdn(&partes) {
        Ok(gdn) if gasto + gdn.bytes() <= r.restante => {
            registrar_peca(r, novas, gasto, gdn.bytes());
            r.gdns.insert(chave, gdn);
            true
        }
        _ => {
            r.ocupacao.recusadas += 1;
            false
        }
    }
}

/// Matrizes novas subidas por [`subir_que_faltam`]: (id, na placa, bytes).
type Novas = Vec<(u64, Arc<dyn MatrizNaPlaca>, usize)>;

/// As matrizes de uma peça, já na placa, na ordem pedida.
type Projecoes = Vec<Arc<dyn MatrizNaPlaca>>;

/// As matrizes de uma peça na placa: usa as que já estão lá e sobe as que
/// faltam (mesmo as pequenas: dentro da peça elas evitam idas e voltas). Só
/// guarda as novas no registro quem montar a peça. `None`: alguma não coube
/// ou não sobe, e a peça fica na CPU.
fn subir_que_faltam(
    r: &mut Registro,
    matrizes: &[&MatrizBlocos],
) -> Option<(Projecoes, Novas, usize)> {
    let mut projecoes: Vec<Arc<dyn MatrizNaPlaca>> = Vec::with_capacity(matrizes.len());
    let mut novas: Novas = Vec::new();
    let mut gasto = 0usize;
    for m in matrizes {
        if let Some(na) = r.matrizes.get(&m.id()) {
            projecoes.push(Arc::clone(na));
            continue;
        }
        if !r.placa.suporta(m.tipo()) || gasto + m.bytes() > r.restante {
            r.ocupacao.recusadas += 1;
            return None;
        }
        match r.placa.subir(m) {
            Ok(na) => {
                gasto += m.bytes();
                novas.push((m.id(), Arc::clone(&na), m.bytes()));
                projecoes.push(na);
            }
            Err(_) => {
                r.ocupacao.recusadas += 1;
                return None;
            }
        }
    }
    Some((projecoes, novas, gasto))
}

/// Guarda no registro as matrizes novas e a memória de uma peça montada.
fn registrar_peca(r: &mut Registro, novas: Novas, gasto: usize, bytes_peca: usize) {
    r.restante -= gasto + bytes_peca;
    r.ocupacao.bytes += gasto + bytes_peca;
    r.ocupacao.matrizes += novas.len();
    for (id, na, _) in novas {
        r.matrizes.insert(id, na);
    }
}

/// Oferece uma mistura de entrada das conexões hiper. Sobe down e up (se
/// ainda não estão) e monta a mistura na placa. Devolve `true` quando subiu.
pub fn oferecer_hc(p: &crate::hiperconexoes::PesosHcMotor) -> bool {
    let mut guarda = escrever_registro();
    let Some(r) = guarda.as_mut() else {
        return false;
    };
    let (crate::linear::Linear::Blocos(down), crate::linear::Linear::Blocos(up)) = (&p.down, &p.up)
    else {
        return false;
    };
    if r.hcs.contains_key(&down.id()) {
        return true;
    }
    let Some((projecoes, novas, gasto)) = subir_que_faltam(r, &[down, up]) else {
        return false;
    };
    let Ok(projecoes) = <[Arc<dyn MatrizNaPlaca>; 2]>::try_from(projecoes) else {
        return false;
    };
    let partes = PartesHc {
        hc: p.hc,
        dim: p.dim,
        posto: p.posto,
        eps: p.eps,
        norm: &p.norm,
        projecoes,
    };
    match r.placa.subir_hc(&partes) {
        Ok(hc) if gasto + hc.bytes() <= r.restante => {
            registrar_peca(r, novas, gasto, hc.bytes());
            r.hcs.insert(down.id(), hc);
            true
        }
        _ => {
            r.ocupacao.recusadas += 1;
            false
        }
    }
}

/// A mistura das conexões hiper de `p` na placa, se subiu.
pub fn hc_na_placa(p: &crate::hiperconexoes::PesosHcMotor) -> Option<Arc<dyn HcNaPlaca>> {
    let crate::linear::Linear::Blocos(m) = &p.down else {
        return None;
    };
    if !placa_em_uso() {
        return None;
    }
    let guarda = ler_registro();
    guarda.as_ref()?.hcs.get(&m.id()).cloned()
}

/// A matriz `l` na placa, se subiu.
pub fn matriz_na_placa(l: &crate::linear::Linear) -> Option<Arc<dyn MatrizNaPlaca>> {
    let crate::linear::Linear::Blocos(m) = l else {
        return None;
    };
    if !placa_em_uso() {
        return None;
    }
    let guarda = ler_registro();
    guarda.as_ref()?.matrizes.get(&m.id()).cloned()
}

/// A camada GDN de `p` na placa, se subiu.
pub fn gdn_na_placa(p: &crate::gdn::PesosGdnMotor) -> Option<Arc<dyn GdnNaPlaca>> {
    let crate::linear::Linear::Blocos(m) = &p.w_qkv else {
        return None;
    };
    if !placa_em_uso() {
        return None;
    }
    let guarda = ler_registro();
    guarda.as_ref()?.gdns.get(&m.id()).cloned()
}

/// `true` quando `m` está na placa (o chamador não precisa dividir a conta
/// entre núcleos: a placa faz tudo de uma vez).
pub fn na_placa(m: &MatrizBlocos) -> bool {
    placa_em_uso()
        && ler_registro()
            .as_ref()
            .is_some_and(|r| r.matrizes.contains_key(&m.id()))
}

/// Produto de `m` por cada `x` na placa, quando `m` está lá. `None`: o
/// chamador segue na CPU. Um erro do driver também devolve `None` (a CPU
/// refaz a conta), para que uma falha da placa nunca derrube a resposta.
pub(crate) fn tentar(m: &MatrizBlocos, xs: &[&[f32]]) -> Option<Vec<Vec<f32>>> {
    if !placa_em_uso() {
        return None;
    }
    let na_placa = {
        let guarda = ler_registro();
        Arc::clone(guarda.as_ref()?.matrizes.get(&m.id())?)
    };
    contar(1, || na_placa.matmat(xs).ok())
}

/// Várias matrizes numa ida e volta só, quando todas estão na placa. `None`:
/// alguma está na CPU, ou o driver falhou (o chamador refaz na CPU).
pub(crate) fn tentar_juntas(contas: &[(&MatrizBlocos, &[&[f32]])]) -> Option<Vec<Vec<Vec<f32>>>> {
    if !placa_em_uso() {
        return None;
    }
    let (placa, na_placa) = {
        let guarda = ler_registro();
        let r = guarda.as_ref()?;
        let mut na = Vec::with_capacity(contas.len());
        for (m, xs) in contas {
            na.push((Arc::clone(r.matrizes.get(&m.id())?), *xs));
        }
        (Arc::clone(&r.placa), na)
    };
    contar(1, || placa.matmat_juntas(&na_placa).ok())
}

/// Trabalho para a linha fixa da placa.
type Trabalho = Box<dyn FnOnce() + Send>;

static LINHA_DA_PLACA: std::sync::Mutex<Option<std::sync::mpsc::Sender<Trabalho>>> =
    std::sync::Mutex::new(None);

/// Roda `f` na linha de execução fixa que conversa com a placa (criada no
/// primeiro uso), sem criar uma linha nova por camada. O resultado chega
/// pelo canal devolvido; se a linha não puder ser criada, `f` roda aqui
/// mesmo, antes de devolver. Se `f` entrar em pânico, o canal fecha sem
/// resposta, e a linha segue viva para os próximos.
pub(crate) fn na_linha_da_placa<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> std::sync::mpsc::Receiver<T> {
    let (resposta, recebe) = std::sync::mpsc::sync_channel(1);
    let trabalho: Trabalho = Box::new(move || {
        if let Ok(r) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            // Quem pediu pode ter desistido: a resposta se perde, sem problema.
            let _ = resposta.send(r);
        }
    });
    let mut linha = LINHA_DA_PLACA
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if linha.is_none() {
        let (envia, chega) = std::sync::mpsc::channel::<Trabalho>();
        let criada = std::thread::Builder::new()
            .name("zylos-placa".into())
            .spawn(move || {
                for trabalho in chega {
                    trabalho();
                }
            });
        if criada.is_ok() {
            *linha = Some(envia);
        }
    }
    let sobrou = match linha.as_ref() {
        Some(envia) => envia.send(trabalho).err().map(|e| e.0),
        None => Some(trabalho),
    };
    drop(linha);
    if let Some(trabalho) = sobrou {
        trabalho();
    }
    recebe
}

/// Roda `f`, que faz `idas` idas e voltas à placa, e soma isso e o tempo
/// dela em [`contagem`].
pub(crate) fn contar<T>(idas: u64, f: impl FnOnce() -> T) -> T {
    contar_se(|_| idas, f)
}

/// Como [`contar`], com as idas tiradas do resultado (zero quando a placa
/// não fez a conta, como num `Ok(None)`).
pub(crate) fn contar_se<T>(idas: impl FnOnce(&T) -> u64, f: impl FnOnce() -> T) -> T {
    let inicio = std::time::Instant::now();
    let saida = f();
    let n = idas(&saida);
    if n > 0 {
        let nanos = u64::try_from(inicio.elapsed().as_nanos()).unwrap_or(u64::MAX);
        CHAMADAS.fetch_add(n, Ordering::Relaxed);
        NANOS.fetch_add(nanos, Ordering::Relaxed);
    }
    saida
}

static CHAMADAS: AtomicU64 = AtomicU64::new(0);
static NANOS: AtomicU64 = AtomicU64::new(0);

/// Contas feitas na placa desde o início do processo: quantas idas e voltas
/// (cada uma termina numa espera pela placa) e o tempo total delas, em
/// nanossegundos, contando subida, conta e descida (e, na atenção, a conta
/// da CPU entre as duas idas).
pub fn contagem() -> (u64, u64) {
    (
        CHAMADAS.load(Ordering::Relaxed),
        NANOS.load(Ordering::Relaxed),
    )
}

// O teste do registro fica em tests/acelerador.rs, num binário à parte: o
// registro vale para o processo inteiro e mudaria os outros testes do crate.

#[cfg(test)]
mod testes {
    #[test]
    fn linha_da_placa_e_uma_so_e_devolve_cada_resultado() {
        let nomes: Vec<(usize, Option<String>)> = (0..4)
            .map(|i| {
                super::na_linha_da_placa(move || {
                    (i, std::thread::current().name().map(String::from))
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|r| r.recv().unwrap())
            .collect();
        for (i, (j, nome)) in nomes.iter().enumerate() {
            assert_eq!(i, *j);
            assert_eq!(nome.as_deref(), Some("zylos-placa"));
        }
    }

    #[test]
    fn panico_na_linha_da_placa_nao_derruba_os_proximos() {
        let quebrado = super::na_linha_da_placa(|| -> u8 { panic!("de propósito") });
        assert!(quebrado.recv().is_err());
        let nome = super::na_linha_da_placa(|| std::thread::current().name().map(String::from));
        assert_eq!(nome.recv().unwrap().as_deref(), Some("zylos-placa"));
    }
}
