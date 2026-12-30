//! Placa NVIDIA pelo CUDA (tarefa 9), com a biblioteca `cudarc`.
//!
//! O driver é carregado na hora (`nvcuda.dll` no Windows, `libcuda.so` no
//! Linux): não precisa do kit CUDA instalado. Os kernels vêm prontos em PTX
//! (`cuda/matvec.ptx`, gerado de `cuda/matvec.cu` pelo programa
//! `zylos-motor-ptx`), e o driver os traduz para a placa ao abrir.
//!
//! Lançamento (igual ao topo de `matvec.cu`): blocos de 32 × 4 linhas de
//! execução, uma warp por linha da matriz.

use std::sync::Arc;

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
        }))
    }
}

struct MatrizCuda {
    pesos: CudaSlice<u8>,
    linhas: usize,
    colunas: usize,
    kernel: CudaFunction,
    stream: Arc<CudaStream>,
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
        if x.len() != self.colunas {
            return Err(ErroPlaca::Entrada {
                esperado: self.colunas,
                recebido: x.len(),
            });
        }
        let linhas = i32::try_from(self.linhas).map_err(driver)?;
        let colunas = i32::try_from(self.colunas).map_err(driver)?;
        let blocos =
            u32::try_from(self.linhas.div_ceil(LINHAS_POR_BLOCO as usize)).map_err(driver)?;
        let x_dev = self.stream.clone_htod(x).map_err(driver)?;
        let mut y_dev = self
            .stream
            .alloc_zeros::<f32>(self.linhas)
            .map_err(driver)?;
        let cfg = LaunchConfig {
            grid_dim: (blocos, 1, 1),
            block_dim: (32, LINHAS_POR_BLOCO, 1),
            shared_mem_bytes: 0,
        };
        let mut args = self.stream.launch_builder(&self.kernel);
        args.arg(&self.pesos);
        args.arg(&x_dev);
        args.arg(&mut y_dev);
        args.arg(&linhas);
        args.arg(&colunas);
        #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
        // SAFETY: os argumentos batem com a assinatura de matvec_<tipo> em
        // cuda/matvec.cu (u8*, float*, float*, int, int); `pesos` tem
        // linhas × bytes_da_linha bytes (MatrizBlocos confere em `nova`),
        // x tem `colunas` floats e y tem `linhas`; o kernel só toca linhas < `linhas`.
        unsafe { args.launch(cfg) }.map_err(driver)?;
        self.stream.clone_dtoh(&y_dev).map_err(driver)
    }
}
