//! Placa NVIDIA pelo CUDA (tarefa 9), com a biblioteca `cudarc`.
//!
//! O driver é carregado na hora (`nvcuda.dll` no Windows, `libcuda.so` no
//! Linux): não precisa do kit CUDA instalado. Os kernels vêm prontos em PTX
//! (`cuda/matvec.ptx`, gerado de `cuda/matvec.cu` pelo programa
//! `zylos-motor-ptx`), e o driver os traduz para a placa ao abrir.
//!
//! Lançamento (igual ao topo de `matvec.cu`): blocos de 32 × 4 linhas de
//! execução, uma warp por linha da matriz.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use cudarc::driver::{
    CudaContext, CudaFunction, CudaSlice, CudaStream, CudaView, CudaViewMut, LaunchConfig,
    PushKernelArg,
};
use cudarc::nvrtc::Ptx;

use crate::acelerador::{
    ContaDoBloco, ContaNaPlaca, EntradaMisturada, ErroPlaca, EspecialistasNaPlaca, GdnNaPlaca,
    HcNaPlaca, MatrizNaPlaca, Meio, PartesGdn, PartesHc, Placa, TIPOS_DA_PLACA,
};
use crate::blocos::{MatrizBlocos, TipoBloco};

/// PTX dos kernels, gerado de `cuda/matvec.cu`.
const PTX: &str = include_str!("../cuda/matvec.ptx");
const PTX_GDN: &str = include_str!("../cuda/gdn.ptx");
const PTX_HC: &str = include_str!("../cuda/hc.ptx");
const PTX_MOE: &str = include_str!("../cuda/moe.ptx");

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
    /// gdn_conv, gdn_normas, gdn_delta e gdn_porta (cuda/gdn.cu).
    kernels_gdn: Option<[CudaFunction; 4]>,
    /// hc_escala, hc_normar, hc_baixo e hc_media (cuda/hc.cu).
    kernels_hc: Option<[CudaFunction; 5]>,
    /// moe_ativar e moe_somar (cuda/moe.cu).
    kernels_moe: Option<[CudaFunction; 2]>,
    /// matvec_lote_<tipo> (cuda/matvec.cu): várias entradas seguidas.
    kernels_lote: Vec<(TipoBloco, CudaFunction)>,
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
        // Sem o módulo do GDN, as matrizes continuam valendo na placa.
        let kernels_gdn = ctx.load_module(Ptx::from_src(PTX_GDN)).ok().and_then(|m| {
            let f = |nome: &str| m.load_function(nome).ok();
            Some([
                f("gdn_conv")?,
                f("gdn_normas")?,
                f("gdn_delta")?,
                f("gdn_porta")?,
            ])
        });
        let kernels_hc = ctx.load_module(Ptx::from_src(PTX_HC)).ok().and_then(|m| {
            let f = |nome: &str| m.load_function(nome).ok();
            Some([
                f("hc_escala")?,
                f("hc_normar")?,
                f("hc_baixo")?,
                f("hc_media")?,
                f("hc_somar")?,
            ])
        });
        let kernels_moe = ctx.load_module(Ptx::from_src(PTX_MOE)).ok().and_then(|m| {
            let f = |nome: &str| m.load_function(nome).ok();
            Some([f("moe_ativar")?, f("moe_somar")?])
        });
        let mut kernels_lote = Vec::new();
        for tipo in TIPOS_DA_PLACA {
            if let Some(nome) = nome_do_kernel(tipo) {
                let nome_lote = nome.replacen("matvec_", "matvec_lote_", 1);
                if let Ok(f) = modulo.load_function(&nome_lote) {
                    kernels_lote.push((tipo, f));
                }
            }
        }
        let stream = ctx.default_stream();
        Ok(Self {
            ctx,
            stream,
            kernels,
            kernels_lote,
            kernels_moe,
            kernels_gdn,
            kernels_hc,
            rascunho: Arc::default(),
        })
    }

    /// Mede a ida e volta à placa, em ms por vez (média de `repeticoes`):
    /// sobe `floats` valores, lança um kernel vazio e desce `floats` valores,
    /// esperando o fim. Devolve (memória comum, memória fixada). É o custo que
    /// cada conta na placa paga além da própria conta.
    pub fn medir_ida_e_volta(
        &self,
        floats: usize,
        repeticoes: usize,
    ) -> Result<(f64, f64), ErroPlaca> {
        let kernels = self.kernels_hc.as_ref().ok_or_else(|| {
            ErroPlaca::Indisponivel("módulo das conexões hiper não carregou".into())
        })?;
        let st = &self.stream;
        let mut dev = st.alloc_zeros::<f32>(floats.max(1)).map_err(driver)?;
        let mut lo = st.alloc_zeros::<f32>(1).map_err(driver)?;
        let mut inject = st.alloc_zeros::<f32>(1).map_err(driver)?;
        let zero = 0i32;
        let cfg = LaunchConfig {
            grid_dim: (1, 1, 1),
            block_dim: (1, 1, 1),
            shared_mem_bytes: 0,
        };
        let mut lancar = |dev: &CudaSlice<f32>| -> Result<(), ErroPlaca> {
            let mut l = st.launch_builder(&kernels[2]);
            l.arg(dev)
                .arg(&mut lo)
                .arg(&mut inject)
                .arg(&zero)
                .arg(&zero);
            #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
            // SAFETY: hc_baixo com posto 0 e hc 0 não lê nem escreve nada.
            unsafe { l.launch(cfg) }.map_err(driver)?;
            Ok(())
        };
        let n = repeticoes.max(1);
        let mut comum = vec![0.5f32; floats.max(1)];
        let inicio = std::time::Instant::now();
        for _ in 0..n {
            st.memcpy_htod(&comum, &mut dev).map_err(driver)?;
            lancar(&dev)?;
            st.memcpy_dtoh(&dev, &mut comum).map_err(driver)?;
            st.synchronize().map_err(driver)?;
        }
        let ms_comum = inicio.elapsed().as_secs_f64() * 1e3 / n as f64;
        #[allow(unsafe_code, reason = "memória fixada do driver")]
        // SAFETY: a memória fixada é preenchida antes de qualquer leitura.
        let mut fixada = unsafe { self.ctx.alloc_pinned::<f32>(floats.max(1)) }.map_err(driver)?;
        fixada.as_mut_slice().map_err(driver)?.fill(0.5);
        let inicio = std::time::Instant::now();
        for _ in 0..n {
            st.memcpy_htod(&fixada, &mut dev).map_err(driver)?;
            lancar(&dev)?;
            st.memcpy_dtoh(&dev, &mut fixada).map_err(driver)?;
            st.synchronize().map_err(driver)?;
        }
        let ms_fixada = inicio.elapsed().as_secs_f64() * 1e3 / n as f64;
        Ok((ms_comum, ms_fixada))
    }

    /// Sobe `m` e devolve a matriz concreta (os especialistas guardam o tipo).
    fn subir_cuda(&self, m: &MatrizBlocos) -> Result<Arc<MatrizCuda>, ErroPlaca> {
        let kernel = self
            .kernel(m.tipo())
            .ok_or(ErroPlaca::Tipo(m.tipo()))?
            .clone();
        let pesos = self.stream.clone_htod(m.dados()).map_err(driver)?;
        Ok(Arc::new(MatrizCuda {
            tipo: m.tipo(),
            pesos,
            linhas: m.linhas(),
            colunas: m.colunas(),
            kernel,
            stream: Arc::clone(&self.stream),
            rascunho: Arc::clone(&self.rascunho),
        }))
    }

    fn kernel(&self, tipo: TipoBloco) -> Option<&CudaFunction> {
        self.kernels
            .iter()
            .find(|(t, _)| *t == tipo)
            .map(|(_, f)| f)
    }

    fn kernel_lote(&self, tipo: TipoBloco) -> Option<&CudaFunction> {
        self.kernels_lote
            .iter()
            .find(|(t, _)| *t == tipo)
            .map(|(_, f)| f)
    }
}

/// Contas de um grupo de especialistas do bloco que cabem juntas na placa.
struct GrupoDoBloco<'a, 'b> {
    contas: &'a [ContaDoBloco<'b>],
    /// Kernels de lote de porta, cima e baixo, por conta.
    kernels: &'a [[&'a CudaFunction; 3]],
    ativar: &'a CudaFunction,
    dim: usize,
    interno: usize,
}

impl PlacaCuda {
    /// Sobe os pesos e as entradas de um grupo, faz porta e cima de cada conta, a ativação
    /// do grupo inteiro e baixo de cada conta; desce as saídas e as põe em `saidas`, uma
    /// lista por conta. Os buffers do grupo são soltos no fim.
    fn grupo_do_bloco(
        &self,
        g: &GrupoDoBloco<'_, '_>,
        xs: &[&[f32]],
        saidas: &mut Vec<Vec<Vec<f32>>>,
    ) -> Result<(), ErroPlaca> {
        let (st, dim, interno) = (&self.stream, g.dim, g.interno);
        let linhas: usize = g.contas.iter().map(|c| c.palavras.len()).sum();
        if linhas == 0 {
            saidas.extend(g.contas.iter().map(|_| Vec::new()));
            return Ok(());
        }
        let usadas = || g.contas.iter().filter(|c| !c.palavras.is_empty());
        let bytes: usize = usadas()
            .flat_map(|c| c.pesos.iter().map(|m| m.bytes()))
            .sum();
        let mut pesos = st.alloc_zeros::<u8>(bytes).map_err(driver)?;
        let mut xcat = Vec::with_capacity(linhas * dim);
        // Onde cada matriz de cada conta ficou em `pesos`.
        let mut lugares: Vec<Option<[(usize, usize); 3]>> = Vec::with_capacity(g.contas.len());
        let mut fim = 0usize;
        for c in g.contas {
            if c.palavras.is_empty() {
                lugares.push(None);
                continue;
            }
            let mut lugar = [(0, 0); 3];
            for (l, m) in lugar.iter_mut().zip(c.pesos) {
                let n = m.bytes();
                st.memcpy_htod(m.dados(), &mut pesos.slice_mut(fim..fim + n))
                    .map_err(driver)?;
                *l = (fim, fim + n);
                fim += n;
            }
            lugares.push(Some(lugar));
            for &t in c.palavras {
                xcat.extend_from_slice(xs[t]);
            }
        }
        let x = st.clone_htod(&xcat).map_err(driver)?;
        let mut portas = st.alloc_zeros::<f32>(linhas * interno).map_err(driver)?;
        let mut cimas = st.alloc_zeros::<f32>(linhas * interno).map_err(driver)?;
        let mut ativos = st.alloc_zeros::<f32>(linhas * interno).map_err(driver)?;
        let mut y = st.alloc_zeros::<f32>(linhas * dim).map_err(driver)?;
        let mut r0 = 0usize;
        for ((c, k), lugar) in g.contas.iter().zip(g.kernels).zip(&lugares) {
            let Some(l) = lugar else { continue };
            let n = c.palavras.len();
            let xv = x.slice(r0 * dim..(r0 + n) * dim);
            let (a, b) = (r0 * interno, (r0 + n) * interno);
            let forma = (interno, dim, n);
            self.lancar_lote(
                k[0],
                &pesos.slice(l[0].0..l[0].1),
                &xv,
                &mut portas.slice_mut(a..b),
                forma,
            )?;
            self.lancar_lote(
                k[1],
                &pesos.slice(l[1].0..l[1].1),
                &xv,
                &mut cimas.slice_mut(a..b),
                forma,
            )?;
            r0 += n;
        }
        let total = linhas * interno;
        let n32 = i32::try_from(total).map_err(driver)?;
        let cfg = LaunchConfig {
            grid_dim: (u32::try_from(total.div_ceil(128)).map_err(driver)?, 1, 1),
            block_dim: (128, 1, 1),
            shared_mem_bytes: 0,
        };
        let mut args = st.launch_builder(g.ativar);
        args.arg(&portas);
        args.arg(&cimas);
        args.arg(&mut ativos);
        args.arg(&n32);
        #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
        // SAFETY: moe_ativar(g, u, a, n) em cuda/moe.cu; os três buffers têm `total` floats.
        unsafe { args.launch(cfg) }.map_err(driver)?;
        let mut r0 = 0usize;
        for ((c, k), lugar) in g.contas.iter().zip(g.kernels).zip(&lugares) {
            let Some(l) = lugar else { continue };
            let n = c.palavras.len();
            let av = ativos.slice(r0 * interno..(r0 + n) * interno);
            let mut yv = y.slice_mut(r0 * dim..(r0 + n) * dim);
            self.lancar_lote(
                k[2],
                &pesos.slice(l[2].0..l[2].1),
                &av,
                &mut yv,
                (dim, interno, n),
            )?;
            r0 += n;
        }
        let mut descida = vec![0.0f32; linhas * dim];
        st.memcpy_dtoh(&y, &mut descida).map_err(driver)?;
        // A descida para memória comum pode voltar antes de terminar; e os pesos da RAM
        // só podem ser soltos depois da subida: espera.
        st.synchronize().map_err(driver)?;
        let mut linhas_de = descida.chunks_exact(dim);
        for c in g.contas {
            saidas.push(
                linhas_de
                    .by_ref()
                    .take(c.palavras.len())
                    .map(<[f32]>::to_vec)
                    .collect(),
            );
        }
        Ok(())
    }

    /// `y[j] = W·x[j]` para `n` entradas seguidas (kernel matvec_lote_<tipo>), em
    /// lançamentos de até 65.535 entradas. `forma`: (linhas, colunas, n).
    fn lancar_lote(
        &self,
        kernel: &CudaFunction,
        w: &CudaView<'_, u8>,
        x: &CudaView<'_, f32>,
        y: &mut CudaViewMut<'_, f32>,
        (linhas, colunas, n): (usize, usize, usize),
    ) -> Result<(), ErroPlaca> {
        if x.len() != n * colunas || y.len() != n * linhas {
            return Err(ErroPlaca::Entrada {
                esperado: n * colunas,
                recebido: x.len(),
            });
        }
        let l32 = i32::try_from(linhas).map_err(driver)?;
        let c32 = i32::try_from(colunas).map_err(driver)?;
        let blocos = u32::try_from(linhas.div_ceil(LINHAS_POR_BLOCO as usize)).map_err(driver)?;
        let mut feitas = 0usize;
        while feitas < n {
            let m = (n - feitas).min(65_535);
            let xv = x.slice(feitas * colunas..(feitas + m) * colunas);
            let mut yv = y.slice_mut(feitas * linhas..(feitas + m) * linhas);
            let cfg = LaunchConfig {
                grid_dim: (blocos, u32::try_from(m).map_err(driver)?, 1),
                block_dim: (32, LINHAS_POR_BLOCO, 1),
                shared_mem_bytes: 0,
            };
            let mut args = self.stream.launch_builder(kernel);
            args.arg(w);
            args.arg(&xv);
            args.arg(&mut yv);
            args.arg(&l32);
            args.arg(&c32);
            #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
            // SAFETY: matvec_lote_<tipo>(w, x, y, linhas, colunas) em cuda/matvec.cu; `w` é
            // a matriz inteira do tipo do kernel, `x` tem m·colunas floats e `y` m·linhas
            // (conferido acima), e grid.y = m.
            unsafe { args.launch(cfg) }.map_err(driver)?;
            feitas += m;
        }
        Ok(())
    }
}

impl Placa for PlacaCuda {
    fn especialistas_do_bloco(
        &self,
        contas: &[ContaDoBloco<'_>],
        xs: &[&[f32]],
        teto_bytes: usize,
    ) -> Result<Vec<Vec<Vec<f32>>>, ErroPlaca> {
        let ativar = &self
            .kernels_moe
            .as_ref()
            .ok_or_else(|| ErroPlaca::Indisponivel("módulo do MoE não carregou".into()))?[0];
        let Some(primeira) = contas.first() else {
            return Ok(Vec::new());
        };
        let dim = primeira.pesos[0].colunas();
        let interno = primeira.pesos[0].linhas();
        let mut kernels = Vec::with_capacity(contas.len());
        for c in contas {
            let [porta, cima, baixo] = c.pesos;
            if porta.linhas() != interno
                || porta.colunas() != dim
                || cima.linhas() != interno
                || cima.colunas() != dim
                || baixo.linhas() != dim
                || baixo.colunas() != interno
            {
                return Err(ErroPlaca::Entrada {
                    esperado: dim,
                    recebido: porta.colunas(),
                });
            }
            let kernel =
                |m: &MatrizBlocos| self.kernel_lote(m.tipo()).ok_or(ErroPlaca::Tipo(m.tipo()));
            kernels.push([kernel(porta)?, kernel(cima)?, kernel(baixo)?]);
            for &t in c.palavras {
                let x = xs.get(t).ok_or_else(|| {
                    ErroPlaca::Indisponivel(format!("palavra {t} fora do bloco de {}", xs.len()))
                })?;
                if x.len() != dim {
                    return Err(ErroPlaca::Entrada {
                        esperado: dim,
                        recebido: x.len(),
                    });
                }
            }
        }
        // Pesos do especialista mais entrada, porta, cima, ativação e saída de cada palavra.
        let por_palavra = (2 * dim + 3 * interno) * std::mem::size_of::<f32>();
        let custo = |c: &ContaDoBloco<'_>| {
            c.pesos.iter().map(|m| m.bytes()).sum::<usize>() + c.palavras.len() * por_palavra
        };
        let mut saidas = Vec::with_capacity(contas.len());
        let mut inicio = 0;
        while inicio < contas.len() {
            let (mut fim, mut total) = (inicio, 0usize);
            while fim < contas.len() && total + custo(&contas[fim]) <= teto_bytes {
                total += custo(&contas[fim]);
                fim += 1;
            }
            if fim == inicio {
                return Err(ErroPlaca::Indisponivel(
                    "especialista maior que o teto do bloco".into(),
                ));
            }
            let grupo = GrupoDoBloco {
                contas: &contas[inicio..fim],
                kernels: &kernels[inicio..fim],
                ativar,
                dim,
                interno,
            };
            self.grupo_do_bloco(&grupo, xs, &mut saidas)?;
            inicio = fim;
        }
        Ok(saidas)
    }

    fn subir_especialistas(
        &self,
        quantos: usize,
        partes: &[(usize, [&MatrizBlocos; 3])],
    ) -> Result<Arc<dyn EspecialistasNaPlaca>, ErroPlaca> {
        let kernels = self
            .kernels_moe
            .clone()
            .ok_or_else(|| ErroPlaca::Indisponivel("módulo do MoE não carregou".into()))?;
        let (_, primeiro) = partes
            .first()
            .ok_or_else(|| ErroPlaca::Indisponivel("nenhum especialista".into()))?;
        let dim = primeiro[0].colunas();
        let interno = primeiro[0].linhas();
        if primeiro[1].linhas() != interno
            || primeiro[1].colunas() != dim
            || primeiro[2].linhas() != dim
            || primeiro[2].colunas() != interno
        {
            return Err(ErroPlaca::Entrada {
                esperado: dim,
                recebido: primeiro[1].colunas(),
            });
        }
        let mut mats: Vec<Option<[Arc<MatrizCuda>; 3]>> = vec![None; quantos];
        let mut bytes = 0usize;
        for (i, trio) in partes {
            if *i >= quantos {
                return Err(ErroPlaca::Indisponivel(format!(
                    "índice {i} fora de {quantos}"
                )));
            }
            if trio[0].linhas() != interno
                || trio[0].colunas() != dim
                || trio[1].linhas() != interno
                || trio[1].colunas() != dim
                || trio[2].linhas() != dim
                || trio[2].colunas() != interno
            {
                return Err(ErroPlaca::Entrada {
                    esperado: dim,
                    recebido: trio[0].colunas(),
                });
            }
            let porta = self.subir_cuda(trio[0])?;
            let cima = self.subir_cuda(trio[1])?;
            let baixo = self.subir_cuda(trio[2])?;
            bytes += porta.pesos.len() + cima.pesos.len() + baixo.pesos.len();
            mats[*i] = Some([porta, cima, baixo]);
        }
        let stream = Arc::clone(&self.stream);
        let vivos = Mutex::new(VivosMoe {
            x: stream.alloc_zeros::<f32>(dim).map_err(driver)?,
            g: stream.alloc_zeros::<f32>(interno).map_err(driver)?,
            u: stream.alloc_zeros::<f32>(interno).map_err(driver)?,
            a: stream.alloc_zeros::<f32>(interno).map_err(driver)?,
            y: stream.alloc_zeros::<f32>(dim).map_err(driver)?,
            acc: stream.alloc_zeros::<f32>(dim).map_err(driver)?,
        });
        Ok(Arc::new(EspecialistasCuda {
            mats: RwLock::new(mats),
            bytes,
            dim,
            interno,
            kernels,
            stream,
            vivos,
        }))
    }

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
        Ok(self.subir_cuda(m)?)
    }

    fn subir_gdn(&self, p: &PartesGdn<'_>) -> Result<Arc<dyn GdnNaPlaca>, ErroPlaca> {
        let kernels = self
            .kernels_gdn
            .clone()
            .ok_or_else(|| ErroPlaca::Indisponivel("módulo do GDN não carregou".into()))?;
        // As projeções têm de ser matrizes desta placa.
        for m in &p.projecoes {
            if m.como_any()
                .and_then(|a| a.downcast_ref::<MatrizCuda>())
                .is_none()
            {
                return Err(ErroPlaca::Indisponivel(
                    "projeção fora da placa CUDA".into(),
                ));
            }
        }
        let canais = 2 * p.hk * p.dk + p.hv * p.dv;
        let formas = [canais, p.hv * p.dv, p.hv, p.hv, p.dim];
        for (m, linhas) in p.projecoes.iter().zip(formas) {
            if m.linhas() != linhas {
                return Err(ErroPlaca::Entrada {
                    esperado: linhas,
                    recebido: m.linhas(),
                });
            }
        }
        if p.conv.len() != canais * 4 || p.w_norm.len() != p.dv || p.a_log.len() != p.hv {
            return Err(ErroPlaca::Entrada {
                esperado: canais * 4,
                recebido: p.conv.len(),
            });
        }
        let st = &self.stream;
        let subir = |v: &[f32]| st.clone_htod(v).map_err(driver);
        let zeros = |n: usize| st.alloc_zeros::<f32>(n).map_err(driver);
        let fixos = FixosGdn {
            conv_w: subir(p.conv)?,
            a_log: subir(p.a_log)?,
            dt_bias: subir(p.dt_bias)?,
            w_norm: subir(p.w_norm)?,
        };
        let vivos = VivosGdn {
            historico: zeros(3 * canais)?,
            s: zeros(p.hv * p.dk * p.dv)?,
            x: zeros(p.dim)?,
            qkv: zeros(canais)?,
            z: zeros(p.hv * p.dv)?,
            a: zeros(p.hv)?,
            b: zeros(p.hv)?,
            conv_out: zeros(canais)?,
            qn: zeros(p.hk * p.dk)?,
            kn: zeros(p.hk * p.dk)?,
            saida: zeros(p.hv * p.dv)?,
            norma: zeros(p.hv * p.dv)?,
            y: zeros(p.dim)?,
            marca: None,
        };
        let floats = 4 * canais
            + 2 * p.hv
            + p.dv
            + 3 * canais
            + p.hv * p.dk * p.dv
            + 2 * p.dim
            + canais
            + 3 * p.hv * p.dv
            + 2 * p.hv
            + canais
            + 2 * p.hk * p.dk;
        Ok(Arc::new(GdnCuda {
            projecoes: p.projecoes.clone(),
            kernels,
            stream: Arc::clone(&self.stream),
            fixos,
            vivos: Mutex::new(vivos),
            dono: AtomicU64::new(0),
            dims: [p.dim, p.hk, p.hv, p.dk, p.dv, canais],
            layout_gguf: p.layout_gguf,
            eps: p.eps,
            bytes: floats * 4,
        }))
    }

    fn matmat_juntas(&self, contas: &[ContaNaPlaca<'_>]) -> Result<Vec<Vec<Vec<f32>>>, ErroPlaca> {
        let mut matrizes = Vec::with_capacity(contas.len());
        let (mut total_x, mut total_y) = (0usize, 0usize);
        for (m, xs) in contas {
            let mc = m
                .como_any()
                .and_then(|a| a.downcast_ref::<MatrizCuda>())
                .ok_or_else(|| ErroPlaca::Indisponivel("matriz fora da placa CUDA".into()))?;
            if let Some(x) = xs.iter().find(|x| x.len() != mc.colunas) {
                return Err(ErroPlaca::Entrada {
                    esperado: mc.colunas,
                    recebido: x.len(),
                });
            }
            total_x += mc.colunas * xs.len();
            total_y += mc.linhas * xs.len();
            matrizes.push(mc);
        }
        if total_y == 0 {
            return Ok(contas
                .iter()
                .map(|(_, xs)| vec![Vec::new(); xs.len()])
                .collect());
        }
        let juntos: Vec<f32> = contas.iter().flat_map(|(_, xs)| xs.concat()).collect();
        let mut rascunho = self
            .rascunho
            .lock()
            .map_err(|_| ErroPlaca::Driver("rascunho da placa envenenado".into()))?;
        let Rascunho { x, y } = &mut *rascunho;
        garantir(&self.stream, x, total_x)?;
        garantir(&self.stream, y, total_y)?;
        let (Some(x_dev), Some(y_dev)) = (x.as_mut(), y.as_mut()) else {
            return Err(ErroPlaca::Driver("rascunho da placa sem memória".into()));
        };
        self.stream
            .memcpy_htod(&juntos, &mut x_dev.slice_mut(0..total_x))
            .map_err(driver)?;
        // Um lançamento por (matriz, vetor), sem esperar entre eles.
        let (mut ix, mut iy) = (0usize, 0usize);
        for (mc, (_, xs)) in matrizes.iter().zip(contas) {
            for _ in 0..xs.len() {
                let x_i = x_dev.slice(ix..ix + mc.colunas);
                let mut y_i = y_dev.slice_mut(iy..iy + mc.linhas);
                mc.lancar(&x_i, &mut y_i)?;
                ix += mc.colunas;
                iy += mc.linhas;
            }
        }
        let mut y = vec![0.0f32; total_y];
        self.stream
            .memcpy_dtoh(&y_dev.slice(0..total_y), &mut y)
            .map_err(driver)?;
        self.stream.synchronize().map_err(driver)?;
        let mut resto = y.as_slice();
        let mut saidas = Vec::with_capacity(contas.len());
        for (mc, (_, xs)) in matrizes.iter().zip(contas) {
            let mut da_matriz = Vec::with_capacity(xs.len());
            for _ in 0..xs.len() {
                let (um, depois) = resto.split_at(mc.linhas);
                da_matriz.push(um.to_vec());
                resto = depois;
            }
            saidas.push(da_matriz);
        }
        Ok(saidas)
    }

    fn subir_hc(&self, p: &PartesHc<'_>) -> Result<Arc<dyn HcNaPlaca>, ErroPlaca> {
        let kernels = self.kernels_hc.clone().ok_or_else(|| {
            ErroPlaca::Indisponivel("módulo das conexões hiper não carregou".into())
        })?;
        let hc_dim = p.hc * p.dim;
        let formas = [(p.posto + p.hc, hc_dim), (hc_dim, p.posto)];
        for (m, (linhas, colunas)) in p.projecoes.iter().zip(formas) {
            if m.como_any()
                .and_then(|a| a.downcast_ref::<MatrizCuda>())
                .is_none()
            {
                return Err(ErroPlaca::Indisponivel(
                    "projeção fora da placa CUDA".into(),
                ));
            }
            if m.linhas() != linhas || m.colunas() != colunas {
                return Err(ErroPlaca::Entrada {
                    esperado: linhas,
                    recebido: m.linhas(),
                });
            }
        }
        if p.norm.len() != hc_dim || p.hc == 0 {
            return Err(ErroPlaca::Entrada {
                esperado: hc_dim,
                recebido: p.norm.len(),
            });
        }
        let st = &self.stream;
        let zeros = |n: usize| st.alloc_zeros::<f32>(n).map_err(driver);
        let vivos = VivosHc {
            fluxos: zeros(hc_dim)?,
            escala: zeros(p.hc)?,
            xn: zeros(hc_dim)?,
            lo_inj: zeros(p.posto + p.hc)?,
            lo: zeros(p.posto)?,
            inject: zeros(p.hc)?,
            gate: zeros(hc_dim)?,
            cur: zeros(p.dim)?,
        };
        let floats = 5 * hc_dim + 3 * p.hc + 2 * p.posto + p.dim;
        Ok(Arc::new(HcCuda {
            projecoes: p.projecoes.clone(),
            kernels,
            stream: Arc::clone(&self.stream),
            norm: st.clone_htod(p.norm).map_err(driver)?,
            vivos: Mutex::new(vivos),
            extras: Mutex::new(ExtrasHc {
                proj: Vec::new(),
                meio: None,
                saida: None,
            }),
            dims: [p.hc, p.dim, p.posto],
            eps: p.eps,
            bytes: floats * 4,
        }))
    }
}

/// Pesos pequenos do GDN, fixos na placa.
struct FixosGdn {
    conv_w: CudaSlice<f32>,
    a_log: CudaSlice<f32>,
    dt_bias: CudaSlice<f32>,
    w_norm: CudaSlice<f32>,
}

/// Estado e memória de trabalho do GDN na placa.
struct VivosGdn {
    historico: CudaSlice<f32>,
    s: CudaSlice<f32>,
    x: CudaSlice<f32>,
    qkv: CudaSlice<f32>,
    z: CudaSlice<f32>,
    a: CudaSlice<f32>,
    b: CudaSlice<f32>,
    conv_out: CudaSlice<f32>,
    qn: CudaSlice<f32>,
    kn: CudaSlice<f32>,
    saida: CudaSlice<f32>,
    norma: CudaSlice<f32>,
    y: CudaSlice<f32>,
    /// De quem é a cópia, o histórico e S (veja [`GdnNaPlaca::marcar`]). Só ocupa memória
    /// quando há rascunho.
    marca: Option<(u64, CudaSlice<f32>, CudaSlice<f32>)>,
}

/// Camada GDN na placa CUDA (cuda/gdn.cu), com o estado de um dono.
struct GdnCuda {
    projecoes: [Arc<dyn MatrizNaPlaca>; 5],
    kernels: [CudaFunction; 4],
    stream: Arc<CudaStream>,
    fixos: FixosGdn,
    vivos: Mutex<VivosGdn>,
    dono: AtomicU64,
    /// dim, hk, hv, dk, dv, canais.
    dims: [usize; 6],
    layout_gguf: bool,
    eps: f32,
    bytes: usize,
}

fn envenenado<T>(_: T) -> ErroPlaca {
    ErroPlaca::Driver("estado do GDN na placa envenenado".into())
}

fn i32_de(n: usize) -> Result<i32, ErroPlaca> {
    i32::try_from(n).map_err(driver)
}

impl GdnCuda {
    fn conferir_dono(&self, dono: u64) -> Result<(), ErroPlaca> {
        if self.dono.load(Ordering::SeqCst) == dono {
            Ok(())
        } else {
            Err(ErroPlaca::Driver(
                "camada GDN da placa com outro dono".into(),
            ))
        }
    }

    fn matriz(&self, i: usize) -> Result<&MatrizCuda, ErroPlaca> {
        self.projecoes[i]
            .como_any()
            .and_then(|a| a.downcast_ref::<MatrizCuda>())
            .ok_or_else(|| ErroPlaca::Indisponivel("projeção fora da placa CUDA".into()))
    }
}

impl GdnNaPlaca for GdnCuda {
    fn bytes(&self) -> usize {
        self.bytes
    }

    fn carregar(&self, dono: u64, historico: &[f32], s: &[f32]) -> Result<bool, ErroPlaca> {
        if self
            .dono
            .compare_exchange(0, dono, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Ok(false);
        }
        let mut v = self.vivos.lock().map_err(envenenado)?;
        let subiu = (|| {
            if historico.len() != v.historico.len() || s.len() != v.s.len() {
                return Err(ErroPlaca::Entrada {
                    esperado: v.s.len(),
                    recebido: s.len(),
                });
            }
            self.stream
                .memcpy_htod(historico, &mut v.historico)
                .map_err(driver)?;
            self.stream.memcpy_htod(s, &mut v.s).map_err(driver)
        })();
        if let Err(e) = subiu {
            self.dono.store(0, Ordering::SeqCst);
            return Err(e);
        }
        Ok(true)
    }

    fn copiar(&self, dono: u64, historico: &mut [f32], s: &mut [f32]) -> Result<(), ErroPlaca> {
        self.conferir_dono(dono)?;
        let v = self.vivos.lock().map_err(envenenado)?;
        self.stream
            .memcpy_dtoh(&v.historico, historico)
            .map_err(driver)?;
        self.stream.memcpy_dtoh(&v.s, s).map_err(driver)?;
        // A descida para memória comum pode voltar antes de terminar: espera.
        self.stream.synchronize().map_err(driver)
    }

    fn descarregar(
        &self,
        dono: u64,
        historico: &mut [f32],
        s: &mut [f32],
    ) -> Result<(), ErroPlaca> {
        let copia = self.copiar(dono, historico, s);
        self.soltar(dono);
        copia
    }

    fn soltar(&self, dono: u64) {
        let _ = self
            .dono
            .compare_exchange(dono, 0, Ordering::SeqCst, Ordering::SeqCst);
    }

    fn passo(&self, dono: u64, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
        self.conferir_dono(dono)?;
        let dim = self.dims[0];
        if x.len() != dim {
            return Err(ErroPlaca::Entrada {
                esperado: dim,
                recebido: x.len(),
            });
        }
        let mut guarda = self.vivos.lock().map_err(envenenado)?;
        let v = &mut *guarda;
        self.stream.memcpy_htod(x, &mut v.x).map_err(driver)?;
        self.lancar(v)?;
        let mut y = vec![0.0f32; dim];
        self.stream.memcpy_dtoh(&v.y, &mut y).map_err(driver)?;
        self.stream.synchronize().map_err(driver)?;
        Ok(y)
    }

    fn meia_camada(
        &self,
        dono: u64,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        fluxos: &mut [f32],
    ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
        let uma = self.meias(dono, hc_a, hc_f, &mut [fluxos])?;
        Ok(uma.and_then(|mut v| v.pop()))
    }

    fn meia_camada_varias(
        &self,
        dono: u64,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        fluxos: &mut [Vec<f32>],
    ) -> Result<Option<Vec<EntradaMisturada>>, ErroPlaca> {
        let mut fluxos: Vec<&mut [f32]> = fluxos.iter_mut().map(Vec::as_mut_slice).collect();
        self.meias(dono, hc_a, hc_f, &mut fluxos)
    }

    fn marcar(&self, dono: u64) -> Result<bool, ErroPlaca> {
        self.conferir_dono(dono)?;
        let mut guarda = self.vivos.lock().map_err(envenenado)?;
        let v = &mut *guarda;
        let st = &self.stream;
        let (mut historico, mut s) = match v.marca.take() {
            Some((_, historico, s)) => (historico, s),
            None => {
                let nova = |n: usize| st.alloc_zeros::<f32>(n);
                // Sem memória para a cópia, o rascunho é conferido na CPU.
                let (Ok(historico), Ok(s)) = (nova(v.historico.len()), nova(v.s.len())) else {
                    return Ok(false);
                };
                (historico, s)
            }
        };
        st.memcpy_dtod(&v.historico, &mut historico)
            .map_err(driver)?;
        st.memcpy_dtod(&v.s, &mut s).map_err(driver)?;
        v.marca = Some((dono, historico, s));
        Ok(true)
    }

    fn voltar(&self, dono: u64) -> Result<(), ErroPlaca> {
        self.conferir_dono(dono)?;
        let mut guarda = self.vivos.lock().map_err(envenenado)?;
        let v = &mut *guarda;
        let Some((_, historico, s)) = v.marca.as_ref().filter(|(de, ..)| *de == dono) else {
            return Err(ErroPlaca::Driver(format!("sem cópia do estado de {dono}")));
        };
        self.stream
            .memcpy_dtod(historico, &mut v.historico)
            .map_err(driver)?;
        self.stream.memcpy_dtod(s, &mut v.s).map_err(driver)
    }
}

impl GdnCuda {
    /// Meias camadas de palavras seguidas, com uma espera só no fim. Os lançamentos andam
    /// em ordem na fila da placa, então cada palavra usa os mesmos espaços da anterior.
    fn meias(
        &self,
        dono: u64,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        todos: &mut [&mut [f32]],
    ) -> Result<Option<Vec<EntradaMisturada>>, ErroPlaca> {
        fn de_cuda<'a>(h: &'a dyn HcNaPlaca, st: &Arc<CudaStream>) -> Option<&'a HcCuda> {
            h.como_any()
                .and_then(|a| a.downcast_ref::<HcCuda>())
                .filter(|c| Arc::ptr_eq(&c.stream, st))
        }
        let (Some(a), Some(f)) = (de_cuda(hc_a, &self.stream), de_cuda(hc_f, &self.stream)) else {
            return Ok(None);
        };
        self.conferir_dono(dono)?;
        let dim = self.dims[0];
        let [hc, dim_a, _] = a.dims;
        if dim_a != dim || f.dims[..2] != a.dims[..2] || std::ptr::eq(a, f) {
            return Ok(None);
        }
        if let Some(errado) = todos.iter().find(|f| f.len() != hc * dim) {
            return Err(ErroPlaca::Entrada {
                esperado: hc * dim,
                recebido: errado.len(),
            });
        }
        // Sempre nesta ordem (mistura da atenção, GDN, mistura dos
        // especialistas); os outros caminhos pegam uma trava só.
        let mut ga = a.vivos.lock().map_err(envenenado)?;
        let mut gg = self.vivos.lock().map_err(envenenado)?;
        let mut gf = f.vivos.lock().map_err(envenenado)?;
        let (va, vg, vf) = (&mut *ga, &mut *gg, &mut *gf);
        let st = &self.stream;
        let mut saidas = vec![(vec![0.0f32; dim], vec![0.0f32; hc]); todos.len()];
        for (fluxos, (cur, inject)) in todos.iter_mut().zip(&mut saidas) {
            st.memcpy_htod(&**fluxos, &mut va.fluxos).map_err(driver)?;
            a.lancar(va)?;
            st.memcpy_dtod(&va.cur, &mut vg.x).map_err(driver)?;
            self.lancar(vg)?;
            a.somar(va, &vg.y)?;
            st.memcpy_dtod(&va.fluxos, &mut vf.fluxos).map_err(driver)?;
            f.lancar(vf)?;
            st.memcpy_dtoh(&vf.fluxos, &mut **fluxos).map_err(driver)?;
            st.memcpy_dtoh(&vf.cur, cur).map_err(driver)?;
            st.memcpy_dtoh(&vf.inject, inject).map_err(driver)?;
        }
        st.synchronize().map_err(driver)?;
        Ok(Some(saidas))
    }

    /// O passo com `v.x` já na placa; a saída fica em `v.y`.
    fn lancar(&self, v: &mut VivosGdn) -> Result<(), ErroPlaca> {
        let [_, hk, hv, dk, dv, canais] = self.dims;
        let st = &self.stream;
        // Projeções, sem descer à RAM.
        self.matriz(0)?
            .lancar(&v.x.as_view(), &mut v.qkv.as_view_mut())?;
        self.matriz(1)?
            .lancar(&v.x.as_view(), &mut v.z.as_view_mut())?;
        self.matriz(2)?
            .lancar(&v.x.as_view(), &mut v.a.as_view_mut())?;
        self.matriz(3)?
            .lancar(&v.x.as_view(), &mut v.b.as_view_mut())?;
        let (canais_i, hk_i, hv_i, dk_i, dv_i) = (
            i32_de(canais)?,
            i32_de(hk)?,
            i32_de(hv)?,
            i32_de(dk)?,
            i32_de(dv)?,
        );
        let cfg = |grid: usize, bloco: usize| -> Result<LaunchConfig, ErroPlaca> {
            Ok(LaunchConfig {
                grid_dim: (u32::try_from(grid).map_err(driver)?, 1, 1),
                block_dim: (u32::try_from(bloco).map_err(driver)?, 1, 1),
                shared_mem_bytes: 0,
            })
        };
        let layout = i32::from(self.layout_gguf);
        let [k_conv, k_normas, k_delta, k_porta] = &self.kernels;
        #[allow(unsafe_code, reason = "lançamentos de kernel CUDA")]
        // SAFETY: argumentos na ordem e nos tipos das assinaturas de cuda/gdn.cu;
        // todos os buffers foram criados em `subir_gdn` com os tamanhos que os
        // kernels usam (canais, hk·dk, hv·dv, hv·dk·dv, dim), e cada kernel
        // confere os índices contra as dimensões que recebe.
        unsafe {
            let mut l = st.launch_builder(k_conv);
            l.arg(&v.qkv)
                .arg(&mut v.historico)
                .arg(&self.fixos.conv_w)
                .arg(&mut v.conv_out);
            l.arg(&canais_i);
            l.launch(cfg(canais.div_ceil(128), 128)?).map_err(driver)?;

            let mut l = st.launch_builder(k_normas);
            l.arg(&v.conv_out)
                .arg(&mut v.qn)
                .arg(&mut v.kn)
                .arg(&hk_i)
                .arg(&dk_i)
                .arg(&self.eps);
            l.launch(cfg(1, hk)?).map_err(driver)?;

            let v_ini = 2 * hk * dk;
            let vv = v.conv_out.slice(v_ini..v_ini + hv * dv);
            let mut l = st.launch_builder(k_delta);
            l.arg(&mut v.s)
                .arg(&v.qn)
                .arg(&v.kn)
                .arg(&vv)
                .arg(&v.a)
                .arg(&v.b);
            l.arg(&self.fixos.a_log)
                .arg(&self.fixos.dt_bias)
                .arg(&mut v.saida);
            l.arg(&hk_i).arg(&hv_i).arg(&dk_i).arg(&dv_i).arg(&layout);
            l.launch(cfg(hv, dv)?).map_err(driver)?;

            let mut l = st.launch_builder(k_porta);
            l.arg(&v.saida)
                .arg(&v.z)
                .arg(&self.fixos.w_norm)
                .arg(&mut v.norma);
            l.arg(&hv_i).arg(&dv_i).arg(&self.eps);
            l.launch(cfg(1, hv)?).map_err(driver)?;
        }
        self.matriz(4)?
            .lancar(&v.norma.as_view(), &mut v.y.as_view_mut())
    }
}

/// Memória de trabalho da mistura das conexões hiper na placa.
struct VivosHc {
    fluxos: CudaSlice<f32>,
    escala: CudaSlice<f32>,
    xn: CudaSlice<f32>,
    lo_inj: CudaSlice<f32>,
    lo: CudaSlice<f32>,
    inject: CudaSlice<f32>,
    gate: CudaSlice<f32>,
    cur: CudaSlice<f32>,
}

/// Memória de [`HcNaPlaca::meia_camada_com`]: as projeções da entrada, o
/// resultado da CPU e a saída. Cresce sob demanda.
struct ExtrasHc {
    proj: Vec<CudaSlice<f32>>,
    meio: Option<CudaSlice<f32>>,
    saida: Option<CudaSlice<f32>>,
}

/// Mistura de entrada das conexões hiper na placa CUDA (cuda/hc.cu).
struct HcCuda {
    /// down e up.
    projecoes: [Arc<dyn MatrizNaPlaca>; 2],
    /// hc_escala, hc_normar, hc_baixo, hc_media, hc_somar.
    kernels: [CudaFunction; 5],
    stream: Arc<CudaStream>,
    norm: CudaSlice<f32>,
    vivos: Mutex<VivosHc>,
    extras: Mutex<ExtrasHc>,
    /// hc, dim, posto.
    dims: [usize; 3],
    eps: f32,
    bytes: usize,
}

impl HcCuda {
    fn matriz(&self, i: usize) -> Result<&MatrizCuda, ErroPlaca> {
        self.projecoes[i]
            .como_any()
            .and_then(|a| a.downcast_ref::<MatrizCuda>())
            .ok_or_else(|| ErroPlaca::Indisponivel("projeção fora da placa CUDA".into()))
    }
}

impl HcNaPlaca for HcCuda {
    fn bytes(&self) -> usize {
        self.bytes
    }

    fn misturar(&self, fluxos: &[f32]) -> Result<(Vec<f32>, Vec<f32>), ErroPlaca> {
        let [hc, dim, _] = self.dims;
        if fluxos.len() != hc * dim {
            return Err(ErroPlaca::Entrada {
                esperado: hc * dim,
                recebido: fluxos.len(),
            });
        }
        let mut guarda = self.vivos.lock().map_err(envenenado)?;
        let v = &mut *guarda;
        let st = &self.stream;
        st.memcpy_htod(fluxos, &mut v.fluxos).map_err(driver)?;
        self.lancar(v)?;
        let mut cur = vec![0.0f32; dim];
        let mut inject = vec![0.0f32; hc];
        st.memcpy_dtoh(&v.cur, &mut cur).map_err(driver)?;
        st.memcpy_dtoh(&v.inject, &mut inject).map_err(driver)?;
        st.synchronize().map_err(driver)?;
        Ok((cur, inject))
    }

    fn como_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn misturar_varios(&self, fluxos: &[&[f32]]) -> Result<Vec<EntradaMisturada>, ErroPlaca> {
        let [hc, dim, _] = self.dims;
        let n = fluxos.len();
        if let Some(f) = fluxos.iter().find(|f| f.len() != hc * dim) {
            return Err(ErroPlaca::Entrada {
                esperado: hc * dim,
                recebido: f.len(),
            });
        }
        if n == 0 {
            return Ok(Vec::new());
        }
        let mut guarda = self.vivos.lock().map_err(envenenado)?;
        let mut ge = self.extras.lock().map_err(envenenado)?;
        let (v, ex) = (&mut *guarda, &mut *ge);
        let st = &self.stream;
        // Uma subida com todos os fluxos, as misturas uma atrás da outra na
        // placa (cada uma guarda cur e inject no seu lugar) e uma descida.
        let tudo: Vec<f32> = fluxos.iter().flat_map(|f| f.iter().copied()).collect();
        let por = dim + hc;
        garantir(st, &mut ex.meio, n * hc * dim)?;
        garantir(st, &mut ex.saida, n * por)?;
        let (Some(entrada), Some(saidas)) = (ex.meio.as_mut(), ex.saida.as_mut()) else {
            return Err(ErroPlaca::Driver("memória das misturas não veio".into()));
        };
        st.memcpy_htod(&tudo, &mut entrada.slice_mut(0..n * hc * dim))
            .map_err(driver)?;
        for i in 0..n {
            st.memcpy_dtod(
                &entrada.slice(i * hc * dim..(i + 1) * hc * dim),
                &mut v.fluxos,
            )
            .map_err(driver)?;
            self.lancar(v)?;
            st.memcpy_dtod(&v.cur, &mut saidas.slice_mut(i * por..i * por + dim))
                .map_err(driver)?;
            st.memcpy_dtod(
                &v.inject,
                &mut saidas.slice_mut(i * por + dim..(i + 1) * por),
            )
            .map_err(driver)?;
        }
        let mut desceu = vec![0.0f32; n * por];
        st.memcpy_dtoh(&saidas.slice(0..n * por), &mut desceu)
            .map_err(driver)?;
        st.synchronize().map_err(driver)?;
        Ok(desceu
            .chunks_exact(por)
            .map(|c| (c[..dim].to_vec(), c[dim..].to_vec()))
            .collect())
    }

    fn meia_camada_com(
        &self,
        hc_f: &dyn HcNaPlaca,
        entrada: &[Arc<dyn MatrizNaPlaca>],
        saida: &dyn MatrizNaPlaca,
        fluxos: &mut [f32],
        meio: &mut Meio<'_>,
    ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
        let Some(f) = hc_f
            .como_any()
            .and_then(|a| a.downcast_ref::<HcCuda>())
            .filter(|c| Arc::ptr_eq(&c.stream, &self.stream) && !std::ptr::eq(*c, self))
        else {
            return Ok(None);
        };
        let st = &self.stream;
        fn cuda<'a>(m: &'a dyn MatrizNaPlaca, st: &Arc<CudaStream>) -> Option<&'a MatrizCuda> {
            m.como_any()
                .and_then(|a| a.downcast_ref::<MatrizCuda>())
                .filter(|c| Arc::ptr_eq(&c.stream, st))
        }
        let Some(projecoes) = entrada
            .iter()
            .map(|m| cuda(&**m, st))
            .collect::<Option<Vec<_>>>()
        else {
            return Ok(None);
        };
        let Some(sai) = cuda(saida, st) else {
            return Ok(None);
        };
        let [hc, dim, _] = self.dims;
        if f.dims[..2] != self.dims[..2]
            || sai.linhas != dim
            || projecoes.iter().any(|m| m.colunas != dim)
        {
            return Ok(None);
        }
        if fluxos.len() != hc * dim {
            return Err(ErroPlaca::Entrada {
                esperado: hc * dim,
                recebido: fluxos.len(),
            });
        }
        // Sempre nesta ordem: a mistura daqui, as sobras dela, a de `hc_f`.
        let mut ga = self.vivos.lock().map_err(envenenado)?;
        let mut ge = self.extras.lock().map_err(envenenado)?;
        let mut gf = f.vivos.lock().map_err(envenenado)?;
        let (va, ex, vf) = (&mut *ga, &mut *ge, &mut *gf);
        st.memcpy_htod(&*fluxos, &mut va.fluxos).map_err(driver)?;
        self.lancar(va)?;
        ex.proj.truncate(projecoes.len());
        for (i, m) in projecoes.iter().enumerate() {
            if ex.proj.get(i).is_none_or(|b| b.len() != m.linhas) {
                let novo = st.alloc_zeros::<f32>(m.linhas).map_err(driver)?;
                if i < ex.proj.len() {
                    ex.proj[i] = novo;
                } else {
                    ex.proj.push(novo);
                }
            }
            m.lancar(&va.cur.as_view(), &mut ex.proj[i].as_view_mut())?;
        }
        let mut cur = vec![0.0f32; dim];
        st.memcpy_dtoh(&va.cur, &mut cur).map_err(driver)?;
        let mut feitas = Vec::with_capacity(projecoes.len());
        for b in &ex.proj {
            let mut y = vec![0.0f32; b.len()];
            st.memcpy_dtoh(b, &mut y).map_err(driver)?;
            feitas.push(y);
        }
        st.synchronize().map_err(driver)?;
        let Some(meio_feito) = meio(&cur, &feitas) else {
            return Err(ErroPlaca::Indisponivel("a conta do meio falhou".into()));
        };
        if meio_feito.len() != sai.colunas {
            return Err(ErroPlaca::Entrada {
                esperado: sai.colunas,
                recebido: meio_feito.len(),
            });
        }
        garantir(st, &mut ex.meio, sai.colunas)?;
        garantir(st, &mut ex.saida, dim)?;
        let (Some(b_meio), Some(b_saida)) = (ex.meio.as_mut(), ex.saida.as_mut()) else {
            return Err(ErroPlaca::Driver("memória do meio não veio".into()));
        };
        let mut m_view = b_meio.slice_mut(0..sai.colunas);
        st.memcpy_htod(&meio_feito, &mut m_view).map_err(driver)?;
        sai.lancar(
            &b_meio.slice(0..sai.colunas),
            &mut b_saida.slice_mut(0..dim),
        )?;
        self.somar(va, b_saida)?;
        st.memcpy_dtod(&va.fluxos, &mut vf.fluxos).map_err(driver)?;
        f.lancar(vf)?;
        let mut inject = vec![0.0f32; hc];
        st.memcpy_dtoh(&vf.fluxos, fluxos).map_err(driver)?;
        st.memcpy_dtoh(&vf.cur, &mut cur).map_err(driver)?;
        st.memcpy_dtoh(&vf.inject, &mut inject).map_err(driver)?;
        st.synchronize().map_err(driver)?;
        Ok(Some((cur, inject)))
    }
}

impl HcCuda {
    /// A mistura com `v.fluxos` já na placa; deixa `v.cur` e `v.inject`.
    fn lancar(&self, v: &mut VivosHc) -> Result<(), ErroPlaca> {
        let [hc, dim, posto] = self.dims;
        let st = &self.stream;
        let (hc_i, dim_i, posto_i) = (i32_de(hc)?, i32_de(dim)?, i32_de(posto)?);
        let cfg = |grid: usize, bloco: usize| -> Result<LaunchConfig, ErroPlaca> {
            Ok(LaunchConfig {
                grid_dim: (u32::try_from(grid).map_err(driver)?, 1, 1),
                block_dim: (u32::try_from(bloco).map_err(driver)?, 1, 1),
                shared_mem_bytes: 0,
            })
        };
        let [k_escala, k_normar, k_baixo, k_media, _] = &self.kernels;
        #[allow(unsafe_code, reason = "lançamentos de kernel CUDA")]
        // SAFETY: argumentos na ordem e nos tipos das assinaturas de cuda/hc.cu;
        // os buffers foram criados em `subir_hc` com hc·dim, hc, posto + hc e
        // dim floats, e cada kernel confere os índices contra hc, dim e posto.
        unsafe {
            let mut l = st.launch_builder(k_escala);
            l.arg(&v.fluxos)
                .arg(&mut v.escala)
                .arg(&hc_i)
                .arg(&dim_i)
                .arg(&self.eps);
            l.launch(cfg(1, hc)?).map_err(driver)?;

            let mut l = st.launch_builder(k_normar);
            l.arg(&v.fluxos)
                .arg(&v.escala)
                .arg(&self.norm)
                .arg(&mut v.xn)
                .arg(&hc_i)
                .arg(&dim_i);
            l.launch(cfg((hc * dim).div_ceil(128), 128)?)
                .map_err(driver)?;
        }
        self.matriz(0)?
            .lancar(&v.xn.as_view(), &mut v.lo_inj.as_view_mut())?;
        #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
        // SAFETY: mesma assinatura de hc_baixo; lo_inj tem posto + hc floats,
        // lo tem posto e inject tem hc.
        unsafe {
            let mut l = st.launch_builder(k_baixo);
            l.arg(&v.lo_inj)
                .arg(&mut v.lo)
                .arg(&mut v.inject)
                .arg(&posto_i)
                .arg(&hc_i);
            l.launch(cfg((posto + hc).div_ceil(128), 128)?)
                .map_err(driver)?;
        }
        self.matriz(1)?
            .lancar(&v.lo.as_view(), &mut v.gate.as_view_mut())?;
        #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
        // SAFETY: mesma assinatura de hc_media; xn e gate têm hc·dim floats e
        // cur tem dim.
        unsafe {
            let mut l = st.launch_builder(k_media);
            l.arg(&v.xn)
                .arg(&v.gate)
                .arg(&mut v.cur)
                .arg(&hc_i)
                .arg(&dim_i);
            l.launch(cfg(dim.div_ceil(128), 128)?).map_err(driver)?;
        }
        Ok(())
    }

    /// `v.fluxos += 2·sigmoid(v.inject[s])·saida`, como `combinar_saida`.
    fn somar(&self, v: &mut VivosHc, saida: &CudaSlice<f32>) -> Result<(), ErroPlaca> {
        let [hc, dim, _] = self.dims;
        let (hc_i, dim_i) = (i32_de(hc)?, i32_de(dim)?);
        let cfg = LaunchConfig {
            grid_dim: (
                u32::try_from((hc * dim).div_ceil(128)).map_err(driver)?,
                1,
                1,
            ),
            block_dim: (128, 1, 1),
            shared_mem_bytes: 0,
        };
        if saida.len() < dim {
            return Err(ErroPlaca::Entrada {
                esperado: dim,
                recebido: saida.len(),
            });
        }
        #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
        // SAFETY: assinatura de hc_somar; fluxos tem hc·dim floats, saida
        // pelo menos dim (conferido acima) e inject hc.
        unsafe {
            let mut l = self.stream.launch_builder(&self.kernels[4]);
            l.arg(&mut v.fluxos)
                .arg(saida)
                .arg(&v.inject)
                .arg(&hc_i)
                .arg(&dim_i);
            l.launch(cfg).map_err(driver)?;
        }
        Ok(())
    }
}

struct MatrizCuda {
    tipo: TipoBloco,
    pesos: CudaSlice<u8>,
    linhas: usize,
    colunas: usize,
    kernel: CudaFunction,
    stream: Arc<CudaStream>,
    rascunho: Arc<Mutex<Rascunho>>,
}

struct VivosMoe {
    x: CudaSlice<f32>,
    g: CudaSlice<f32>,
    u: CudaSlice<f32>,
    a: CudaSlice<f32>,
    y: CudaSlice<f32>,
    acc: CudaSlice<f32>,
}

struct EspecialistasCuda {
    mats: RwLock<Vec<Option<[Arc<MatrizCuda>; 3]>>>,
    bytes: usize,
    dim: usize,
    interno: usize,
    kernels: [CudaFunction; 2],
    stream: Arc<CudaStream>,
    vivos: Mutex<VivosMoe>,
}

impl EspecialistasCuda {
    /// `moe_ativar` (a = silu(g)·u) ou `moe_somar` (acc += peso·y), grid
    /// ceil(n/128), block 128.
    fn lancar_pequeno(&self, ativar: bool, v: &mut VivosMoe, peso: f32) -> Result<(), ErroPlaca> {
        let n = if ativar { self.interno } else { self.dim };
        let n32 = i32::try_from(n).map_err(driver)?;
        let blocos = u32::try_from(n.div_ceil(128)).map_err(driver)?;
        let cfg = LaunchConfig {
            grid_dim: (blocos, 1, 1),
            block_dim: (128, 1, 1),
            shared_mem_bytes: 0,
        };
        // kernels = [moe_ativar, moe_somar], na ordem carregada em `abrir`.
        let k = &self.kernels[usize::from(!ativar)];
        let mut args = self.stream.launch_builder(k);
        if ativar {
            args.arg(&v.g);
            args.arg(&v.u);
            args.arg(&mut v.a);
        } else {
            args.arg(&mut v.acc);
            args.arg(&v.y);
            args.arg(&peso);
        }
        args.arg(&n32);
        #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
        // SAFETY: assinaturas de moe_ativar(g, u, a, n) e moe_somar(acc, y,
        // peso, n) em cuda/moe.cu; os buffers têm `n` floats (alocados em
        // subir_especialistas com interno e dim).
        unsafe { args.launch(cfg) }.map_err(driver)?;
        Ok(())
    }
}

impl EspecialistasNaPlaca for EspecialistasCuda {
    fn bytes(&self) -> usize {
        self.bytes
    }

    fn tem(&self, i: usize) -> bool {
        let mats = self.mats.read().unwrap_or_else(PoisonError::into_inner);
        mats.get(i).is_some_and(Option::is_some)
    }

    fn trocar(&self, sai: usize, entra: usize, pesos: [&MatrizBlocos; 3]) -> Result<(), ErroPlaca> {
        let fora = |i: usize| ErroPlaca::Indisponivel(format!("troca do especialista {i}"));
        let mut mats = self.mats.write().unwrap_or_else(PoisonError::into_inner);
        if !mats.get(entra).is_some_and(Option::is_none) {
            return Err(fora(entra));
        }
        let trio = mats.get(sai).and_then(Option::as_ref);
        let trio = trio.ok_or_else(|| fora(sai))?;
        for (velha, nova) in trio.iter().zip(pesos) {
            if velha.tipo != nova.tipo()
                || velha.linhas != nova.linhas()
                || velha.colunas != nova.colunas()
                || velha.pesos.len() != nova.bytes()
            {
                return Err(fora(entra));
            }
        }
        // Fora da lista durante a cópia: se ela falhar, a CPU faz os dois.
        let mut trio = mats[sai].take().ok_or_else(|| fora(sai))?;
        for (velha, nova) in trio.iter_mut().zip(pesos) {
            let velha = Arc::get_mut(velha).ok_or_else(|| fora(sai))?;
            self.stream
                .memcpy_htod(nova.dados(), &mut velha.pesos)
                .map_err(driver)?;
        }
        // Os pesos moram na RAM do cache, que pode soltá-los logo depois.
        self.stream.synchronize().map_err(driver)?;
        mats[entra] = Some(trio);
        Ok(())
    }

    fn aplicar(&self, x: &[f32], escolhidos: &[(usize, f32)]) -> Result<Vec<f32>, ErroPlaca> {
        if x.len() != self.dim {
            return Err(ErroPlaca::Entrada {
                esperado: self.dim,
                recebido: x.len(),
            });
        }
        let mats = self.mats.read().unwrap_or_else(PoisonError::into_inner);
        let mut trios = Vec::with_capacity(escolhidos.len());
        for &(i, peso) in escolhidos {
            let trio = mats.get(i).and_then(Option::as_ref).ok_or_else(|| {
                ErroPlaca::Indisponivel(format!("especialista {i} fora da placa"))
            })?;
            trios.push((trio, peso));
        }
        let mut guarda = self
            .vivos
            .lock()
            .map_err(|_| ErroPlaca::Indisponivel("memória do MoE travada".into()))?;
        let v = &mut *guarda;
        let st = &self.stream;
        st.memset_zeros(&mut v.acc).map_err(driver)?;
        st.memcpy_htod(x, &mut v.x).map_err(driver)?;
        for (trio, peso) in trios {
            trio[0].lancar(&v.x.as_view(), &mut v.g.as_view_mut())?;
            trio[1].lancar(&v.x.as_view(), &mut v.u.as_view_mut())?;
            self.lancar_pequeno(true, v, 0.0)?;
            trio[2].lancar(&v.a.as_view(), &mut v.y.as_view_mut())?;
            self.lancar_pequeno(false, v, peso)?;
        }
        let mut saida = vec![0.0f32; self.dim];
        st.memcpy_dtoh(&v.acc, &mut saida).map_err(driver)?;
        // A descida para memória comum pode voltar antes de terminar: espera.
        st.synchronize().map_err(driver)?;
        Ok(saida)
    }
}

impl MatrizCuda {
    /// `y = W·x` com `x` e `y` já na placa (sem esperar nem descer).
    fn lancar(&self, x: &CudaView<'_, f32>, y: &mut CudaViewMut<'_, f32>) -> Result<(), ErroPlaca> {
        if x.len() != self.colunas || y.len() != self.linhas {
            return Err(ErroPlaca::Entrada {
                esperado: self.colunas,
                recebido: x.len(),
            });
        }
        let linhas = i32::try_from(self.linhas).map_err(driver)?;
        let colunas = i32::try_from(self.colunas).map_err(driver)?;
        let blocos =
            u32::try_from(self.linhas.div_ceil(LINHAS_POR_BLOCO as usize)).map_err(driver)?;
        let cfg = LaunchConfig {
            grid_dim: (blocos, 1, 1),
            block_dim: (32, LINHAS_POR_BLOCO, 1),
            shared_mem_bytes: 0,
        };
        let mut args = self.stream.launch_builder(&self.kernel);
        args.arg(&self.pesos);
        args.arg(x);
        args.arg(y);
        args.arg(&linhas);
        args.arg(&colunas);
        #[allow(unsafe_code, reason = "lançamento de kernel CUDA")]
        // SAFETY: mesma assinatura de matvec_<tipo>; x tem `colunas` floats e
        // y tem `linhas` (conferido acima).
        unsafe { args.launch(cfg) }.map_err(driver)?;
        Ok(())
    }
}

impl MatrizNaPlaca for MatrizCuda {
    fn como_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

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
        self.stream.synchronize().map_err(driver)?;
        Ok(y.chunks(self.linhas).map(<[f32]>::to_vec).collect())
    }
}
