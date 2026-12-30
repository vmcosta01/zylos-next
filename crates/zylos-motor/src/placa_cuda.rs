//! Placa NVIDIA pelo CUDA (tarefa 9), com a biblioteca `cudarc`.
//!
//! O driver é carregado na hora (`nvcuda.dll` no Windows, `libcuda.so` no
//! Linux): não precisa do kit CUDA instalado. Os kernels vêm prontos em PTX
//! (`cuda/matvec.ptx`, gerado de `cuda/matvec.cu` pelo programa
//! `zylos-motor-ptx`), e o driver os traduz para a placa ao abrir.
//!
//! Lançamento (igual ao topo de `matvec.cu`): blocos de 32 × 4 linhas de
//! execução, uma warp por linha da matriz.

use std::sync::{Arc, Mutex};

use cudarc::driver::{
    CudaContext, CudaFunction, CudaSlice, CudaStream, LaunchConfig, PushKernelArg,
};
use cudarc::nvrtc::Ptx;

use crate::acelerador::{ErroPlaca, MatrizNaPlaca, Placa, TIPOS_DA_PLACA};
use crate::blocos::{MatrizBlocos, TipoBloco};

/// PTX dos kernels, gerado de `cuda/matvec.cu`.
const PTX: &str = include_str!("../cuda/matvec.ptx");

/// Linhas da matriz por bloco de lançamento (uma warp por linha).
const LINHAS_POR_BLOCO: u32 = 4;

fn driver(e: impl std::fmt::Debug) -> ErroPlaca {
    ErroPlaca::Driver(format!("{e:?}"))
}

fn nome_do_kernel(tipo: TipoBloco) -> Option<&'static str> {
    Some(match tipo {
        TipoBloco::Q8_0 => "matvec_q8_0",
        TipoBloco::Q4K => "matvec_q4k",
        TipoBloco::Q5K => "matvec_q5k",
        TipoBloco::Q6K => "matvec_q6k",
        TipoBloco::Iq4Xs => "matvec_iq4xs",
        TipoBloco::Bf16 => "matvec_bf16",
        TipoBloco::F32 => "matvec_f32",
        _ => return None,
    })
}

/// Placa NVIDIA aberta.
pub struct PlacaCuda {
    ctx: Arc<CudaContext>,
    stream: Arc<CudaStream>,
    kernels: Vec<(TipoBloco, CudaFunction)>,
    rascunho: Arc<Mutex<Rascunho>>,
}

/// Memória de entrada e saída na placa, reaproveitada por todas as matrizes
/// (a fila é uma só, então as contas não se cruzam). Só cresce: assim cada
/// conta não pede e devolve memória ao driver, o que custava uma espera.
#[derive(Default)]
struct Rascunho {
    x: Option<CudaSlice<f32>>,
    y: Option<CudaSlice<f32>>,
}

/// Garante em `vaga` pelo menos `n` floats.
fn garantir(
    stream: &Arc<CudaStream>,
    vaga: &mut Option<CudaSlice<f32>>,
    n: usize,
) -> Result<(), ErroPlaca> {
    if vaga.as_ref().is_none_or(|v| v.len() < n) {
        *vaga = None;
        *vaga = Some(
            stream
                .alloc_zeros::<f32>(n.next_power_of_two())
                .map_err(driver)?,
        );
    }
    Ok(())
}

impl PlacaCuda {
    /// Abre a placa `ordinal` (0 = a primeira) e carrega os kernels.
    ///
    /// Sem driver NVIDIA, devolve `Indisponivel` em vez de derrubar o
    /// programa.
    pub fn abrir(ordinal: usize) -> Result<Self, ErroPlaca> {
        // A biblioteca entra em pânico quando não acha o driver: vira erro.
        let ctx = std::panic::catch_unwind(|| CudaContext::new(ordinal))
            .map_err(|_| ErroPlaca::Indisponivel("driver NVIDIA não encontrado".into()))?
            .map_err(|e| ErroPlaca::Indisponivel(format!("{e:?}")))?;
        let modulo = ctx.load_module(Ptx::from_src(PTX)).map_err(driver)?;
        let mut kernels = Vec::new();
        for tipo in TIPOS_DA_PLACA {
            if let Some(nome) = nome_do_kernel(tipo) {
                kernels.push((tipo, modulo.load_function(nome).map_err(driver)?));
            }
        }
        let stream = ctx.default_stream();
        Ok(Self {
            ctx,
            stream,
            kernels,
            rascunho: Arc::default(),
        })
    }

    fn kernel(&self, tipo: TipoBloco) -> Option<&CudaFunction> {
        self.kernels
            .iter()
            .find(|(t, _)| *t == tipo)
            .map(|(_, f)| f)
    }
}

impl Placa for PlacaCuda {
    fn nome(&self) -> String {
        let nome = self.ctx.name().unwrap_or_else(|_| "placa NVIDIA".into());
        format!("{nome} (CUDA)")
    }

    fn memoria(&self) -> Result<(usize, usize), ErroPlaca> {
        self.ctx.mem_get_info().map_err(driver)
    }

    fn suporta(&self, tipo: TipoBloco) -> bool {
        self.kernel(tipo).is_some()
    }

    fn subir(&self, m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca> {
        let kernel = self
            .kernel(m.tipo())
            .ok_or(ErroPlaca::Tipo(m.tipo()))?
            .clone();
        let pesos = self.stream.clone_htod(m.dados()).map_err(driver)?;
        Ok(Arc::new(MatrizCuda {
            pesos,
            linhas: m.linhas(),
            colunas: m.colunas(),
            kernel,
            stream: Arc::clone(&self.stream),
            rascunho: Arc::clone(&self.rascunho),
        }))
    }
}

struct MatrizCuda {
    pesos: CudaSlice<u8>,
    linhas: usize,
    colunas: usize,
    kernel: CudaFunction,
    stream: Arc<CudaStream>,
    rascunho: Arc<Mutex<Rascunho>>,
}

impl MatrizNaPlaca for MatrizCuda {
    fn linhas(&self) -> usize {
        self.linhas
    }

    fn colunas(&self) -> usize {
        self.colunas
    }

    fn bytes(&self) -> usize {
        self.pesos.len()
    }

    fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
        let mut ys = self.matmat(&[x])?;
        Ok(ys.pop().unwrap_or_default())
    }

    fn matmat(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPlaca> {
        if let Some(x) = xs.iter().find(|x| x.len() != self.colunas) {
            return Err(ErroPlaca::Entrada {
                esperado: self.colunas,
                recebido: x.len(),
            });
        }
        if xs.is_empty() {
            return Ok(Vec::new());
        }
        let linhas = i32::try_from(self.linhas).map_err(driver)?;
        let colunas = i32::try_from(self.colunas).map_err(driver)?;
        let blocos =
            u32::try_from(self.linhas.div_ceil(LINHAS_POR_BLOCO as usize)).map_err(driver)?;
        // Uma subida com todos os x, um lançamento por x (sem esperar entre
        // eles: a fila da placa os põe em ordem) e uma descida no fim, sempre
        // na mesma memória de rascunho.
        let juntos: Vec<f32> = xs.concat();
        let total_y = self.linhas * xs.len();
        let mut rascunho = self
            .rascunho
            .lock()
            .map_err(|_| ErroPlaca::Driver("rascunho da placa envenenado".into()))?;
        let Rascunho { x, y } = &mut *rascunho;
        garantir(&self.stream, x, juntos.len())?;
        garantir(&self.stream, y, total_y)?;
        let (Some(x_dev), Some(y_dev)) = (x.as_mut(), y.as_mut()) else {
            return Err(ErroPlaca::Driver("rascunho da placa sem memória".into()));
        };
        self.stream
            .memcpy_htod(&juntos, &mut x_dev.slice_mut(0..juntos.len()))
            .map_err(driver)?;
        let cfg = LaunchConfig {
            grid_dim: (blocos, 1, 1),
            block_dim: (32, LINHAS_POR_BLOCO, 1),
            shared_mem_bytes: 0,
        };
        for i in 0..xs.len() {
            let x_i = x_dev.slice(i * self.colunas..(i + 1) * self.colunas);
            let mut y_i = y_dev.slice_mut(i * self.linhas..(i + 1) * self.linhas);
            let mut args = self.stream.launch_builder(&self.kernel);
            args.arg(&self.pesos);
            args.arg(&x_i);
            args.arg(&mut y_i);
            args.arg(&linhas);
            args.arg(&colunas);
            #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
            // SAFETY: os argumentos batem com a assinatura de matvec_<tipo> em
            // cuda/matvec.cu (u8*, float*, float*, int, int); `pesos` tem
            // linhas × bytes_da_linha bytes (MatrizBlocos confere em `nova`),
            // x_i tem `colunas` floats e y_i tem `linhas`; o kernel escreve
            // todas as linhas < `linhas` e nenhuma outra.
            unsafe { args.launch(cfg) }.map_err(driver)?;
        }
        let mut y = vec![0.0f32; total_y];
        self.stream
            .memcpy_dtoh(&y_dev.slice(0..total_y), &mut y)
            .map_err(driver)?;
        Ok(y.chunks(self.linhas).map(<[f32]>::to_vec).collect())
    }
}
