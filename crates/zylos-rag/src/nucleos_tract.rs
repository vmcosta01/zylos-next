//! Núcleos de conta do modelo local para CPU x86 com AVX2 e sem AVX-512 (o AMD EPYC 7763, por
//! exemplo), registrados no `tract` por fora, no mesmo inventário em que ele declara os dele.
//!
//! O tract escolhe o núcleo pela CPU. Com AVX-512 a soma do softmax e a da normalização
//! correm em 64 parcelas; com AVX2, em 32 ou em uma só. As duas contas estão certas, mas o
//! último bit muda, e o modelo comprimido em 8 bits aumenta essa sobra em cada camada: a
//! mesma avaliação dava MRR@10 0,689 num EPYC 7763 e 0,698 nas outras CPUs do GitHub.
//! Os núcleos daqui somam nas mesmas 64 parcelas e na mesma ordem dos de AVX-512, então o vetor
//! sai igual, bit a bit, nas duas. O do produto de matrizes é só velocidade.

#![allow(
    unsafe_code,
    reason = "núcleos de conta em AVX2: intrínsecos e a interface de núcleo do tract, que é por ponteiro"
)]

use tract_onnx::prelude::*;
use tract_onnx::tract_core::internal::*;
use tract_onnx::tract_core::ops::nn::Softmax;

/// O softmax do tract sobre um tensor que começa num endereço múltiplo de 64. A soma de cada
/// linha é dividida nos endereços múltiplos de 64, e sem AVX-512 o tract só alinha a 32: a
/// divisão, e com ela o último bit, mudaria com o endereço que o alocador desse.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct SoftmaxAlinhado(Softmax);

impl Op for SoftmaxAlinhado {
    fn name(&self) -> StaticName {
        "SoftmaxAlinhado".into()
    }
    op_as_typed_op!();
}

impl EvalOp for SoftmaxAlinhado {
    op_out_of_plan!();

    fn eval(&self, ctx: &EvalContext, inputs: TVec<TValue>) -> TractResult<TVec<TValue>> {
        let entrada = args_1!(inputs);
        let x = entrada.to_plain_array_view::<f32>()?;
        let valores = x.as_slice().context("softmax: entrada fora de ordem")?;
        if valores.as_ptr().align_offset(64) == 0 {
            return self.0.eval(ctx, tvec!(entrada));
        }
        let bytes: Vec<u8> = valores.iter().flat_map(|v| v.to_ne_bytes()).collect();
        // SAFETY: `bytes` traz exatamente os `f32` do tensor, na mesma forma.
        let t = unsafe { Tensor::from_raw_dt_align(f32::datum_type(), x.shape(), &bytes, 64)? };
        self.0.eval(ctx, tvec!(t.into_tvalue()))
    }
}

impl TypedOp for SoftmaxAlinhado {
    fn output_facts(&self, inputs: &[&TypedFact]) -> TractResult<TVec<TypedFact>> {
        self.0.output_facts(inputs)
    }
    as_op!();
}

/// Troca, no grafo pronto, o softmax pelo [`SoftmaxAlinhado`]. Devolve quantos trocou.
pub(crate) fn alinhar_softmax(modelo: &mut TypedModel) -> TractResult<usize> {
    let mut n = 0;
    for id in 0..modelo.nodes().len() {
        let f32 = modelo
            .node_input_facts(id)?
            .iter()
            .all(|f| f.datum_type == f32::datum_type());
        let Some(s) = modelo.node(id).op_as::<Softmax>().filter(|_| f32).cloned() else {
            continue;
        };
        modelo.node_mut(id).op = Box::new(SoftmaxAlinhado(s));
        n += 1;
    }
    Ok(n)
}

#[cfg(target_arch = "x86_64")]
mod x86 {
    use std::arch::x86_64::*;
    use tract_onnx::prelude::tract_linalg::element_wise::ElementWiseKer;
    use tract_onnx::prelude::tract_linalg::isa::{Arch, Isa, IsaReq};
    use tract_onnx::prelude::tract_linalg::mmm::{
        DynKernel, FusedKerSpec, MatMatMul, OutputStoreKer,
    };
    use tract_onnx::prelude::tract_linalg::mmm_routines::MmmRoutine;
    use tract_onnx::prelude::tract_linalg::mmm_tiers::MmmTier;
    use tract_onnx::prelude::tract_linalg::pack::{PackedFormat, PackedI8K4};
    use tract_onnx::prelude::tract_linalg::reduce::MapReduceKer;
    use tract_onnx::prelude::tract_linalg::routines::{Func, Routine, RoutineFactory};
    use tract_onnx::prelude::tract_linalg::{ScaleShiftAndRound, Scaler};
    use tract_onnx::prelude::DatumType;
    use tract_onnx::tract_core::internal::inventory;

    const AVX2: IsaReq = IsaReq::ANY.needing(&[Isa::X86_64Avx2, Isa::X86_64Fma]);

    /// Soma as 64 parcelas na ordem do AVX-512: de 64 para 16, e daí sempre a metade de cima
    /// com a de baixo.
    fn somar(a: [[f32; 16]; 4]) -> f32 {
        let mut v: [f32; 16] = std::array::from_fn(|i| (a[0][i] + a[1][i]) + (a[2][i] + a[3][i]));
        for metade in [8, 4, 2, 1] {
            for i in 0..metade {
                v[i] += v[i + metade];
            }
        }
        v[0]
    }

    #[target_feature(enable = "avx2,fma")]
    fn rms_norm_avx2(linha: &mut [f32], eps: f32) {
        let mut a = [[0f32; 16]; 4];
        let (blocos, resto) = linha.as_chunks::<64>();
        for b in blocos {
            for (a, b) in a.iter_mut().zip(b.as_chunks::<16>().0) {
                for (a, x) in a.iter_mut().zip(b) {
                    *a = x.mul_add(*x, *a);
                }
            }
        }
        let mut soma = somar(a);
        for x in resto {
            soma += x * x;
        }
        let inv = (soma / linha.len() as f32 + eps).sqrt().recip();
        linha.iter_mut().for_each(|x| *x *= inv);
    }

    fn rms_norm(linha: &mut [f32], eps: f32) {
        if !linha.is_empty() {
            // SAFETY: o tract só chama um núcleo cuja `isa` (AVX2 e FMA) a CPU tem.
            unsafe { rms_norm_avx2(linha, eps) }
        }
    }

    inventory::submit! {
        Routine {
            func: Func::RmsNorm,
            arch: Some(Arch::X86_64),
            isa: AVX2,
            boost: 1,
            round_trip: false,
            factory: RoutineFactory::RmsNormF32 { name: "zylos_avx2_rms_norm_64", run: rms_norm },
        }
    }

    /// `e^(x - max)` em cada posição, e a soma delas: a conta do `x86_64_avx512_softmax2_f32_64n`
    /// do tract.
    #[derive(Copy, Clone, Debug)]
    struct Softmax64;

    impl MapReduceKer<f32, f32> for Softmax64 {
        fn name() -> &'static str {
            "zylos_avx2_softmax2_64"
        }
        fn alignment_items() -> usize {
            16
        }
        fn nr() -> usize {
            64
        }
        fn map_neutral() -> f32 {
            f32::NEG_INFINITY
        }
        fn reduce_neutral() -> f32 {
            0.0
        }
        fn reduce_two(a: f32, b: f32) -> f32 {
            a + b
        }
        fn run(v: &mut [f32], max: f32) -> f32 {
            // SAFETY: o tract só chama um núcleo cuja `isa` (AVX2 e FMA) a CPU tem.
            unsafe { softmax_avx2(v, max) }
        }
    }

    /// A função erro (usada no GELU): a conta do `x86_64_avx512_erf_f32_64n` do tract. O dele
    /// para AVX2 junta o último produto com a soma de 1, e arredonda uma vez a menos.
    #[derive(Copy, Clone, Debug)]
    struct Erf;

    impl ElementWiseKer<f32> for Erf {
        fn name() -> &'static str {
            "zylos_avx2_erf"
        }
        fn alignment_items() -> usize {
            1
        }
        fn nr() -> usize {
            8
        }
        fn run(v: &mut [f32], _: ()) {
            // SAFETY: o tract só chama um núcleo cuja `isa` (AVX2 e FMA) a CPU tem.
            unsafe { erf_avx2(v) }
        }
    }

    #[target_feature(enable = "avx2,fma")]
    fn erf_avx2(v: &mut [f32]) {
        for x in v {
            let a = x.abs();
            let mut y = 0.000_043_063_8_f32;
            for c in [
                0.000_276_567_2,
                0.000_152_014_3,
                0.009_270_527,
                0.042_282_01,
                0.070_523_076,
            ] {
                y = y.mul_add(a, c);
            }
            y = y * a + 1.0;
            for _ in 0..4 {
                y *= y;
            }
            *x = (1.0 - 1.0 / y).copysign(*x);
        }
    }

    inventory::submit! {
        Routine {
            func: Func::Erf,
            arch: Some(Arch::X86_64),
            isa: AVX2,
            boost: 1,
            round_trip: false,
            factory: RoutineFactory::F32(|| Erf::ew()),
        }
    }

    #[target_feature(enable = "avx2,fma")]
    fn exp8(x: __m256) -> __m256 {
        let k = _mm256_cvtps_epi32(_mm256_mul_ps(x, _mm256_set1_ps(std::f32::consts::LOG2_E)));
        let kf = _mm256_cvtepi32_ps(k);
        let r = _mm256_fnmadd_ps(kf, _mm256_set1_ps(0.693_145_75), x);
        let r = _mm256_fnmadd_ps(kf, _mm256_set1_ps(1.428_606_8e-6), r);
        let mut q = _mm256_set1_ps(8.297_654e-3);
        for c in [
            4.191_538_3e-2,
            1.666_757_5e-1,
            4.999_889_4e-1,
            9.999_997e-1,
            1.000_000_1,
        ] {
            q = _mm256_fmadd_ps(q, r, _mm256_set1_ps(c));
        }
        let e = _mm256_add_epi32(k, _mm256_set1_epi32(127));
        let e = _mm256_max_epi32(
            _mm256_min_epi32(e, _mm256_set1_epi32(254)),
            _mm256_set1_epi32(1),
        );
        let escala = _mm256_castsi256_ps(_mm256_slli_epi32::<23>(e));
        let fora = _mm256_or_ps(
            _mm256_cmp_ps::<_CMP_LT_OQ>(x, _mm256_set1_ps(-103.0)),
            _mm256_cmp_ps::<_CMP_GT_OQ>(x, _mm256_set1_ps(0.0)),
        );
        _mm256_blendv_ps(_mm256_mul_ps(q, escala), _mm256_setzero_ps(), fora)
    }

    #[target_feature(enable = "avx2,fma")]
    fn softmax_avx2(v: &mut [f32], max: f32) -> f32 {
        assert!(v.len().is_multiple_of(64));
        let m = _mm256_set1_ps(max);
        let mut a = [_mm256_setzero_ps(); 8];
        for bloco in v.as_chunks_mut::<64>().0 {
            for (a, p) in a.iter_mut().zip(bloco.as_chunks_mut::<8>().0) {
                // SAFETY: `p` tem 8 `f32`; as versões `u` não pedem alinhamento.
                let y = exp8(_mm256_sub_ps(unsafe { _mm256_loadu_ps(p.as_ptr()) }, m));
                // SAFETY: idem.
                unsafe { _mm256_storeu_ps(p.as_mut_ptr(), y) };
                *a = _mm256_add_ps(*a, y);
            }
        }
        // SAFETY: 8 registros de 8 `f32` são 4 linhas de 16.
        somar(unsafe { std::mem::transmute::<[__m256; 8], [[f32; 16]; 4]>(a) })
    }

    inventory::submit! {
        Routine {
            func: Func::Softmax2,
            arch: Some(Arch::X86_64),
            isa: AVX2,
            boost: 1,
            round_trip: false,
            factory: RoutineFactory::F32MapReduce(|| Softmax64::red()),
        }
    }

    /// Os 8 por 8 resultados de um ladrilho, por coluna: `ab[coluna][linha]`.
    type Ladrilho = [[i32; 8]; 8];

    /// Soma em `ab` as colunas `C0..C0 + 4` do produto de dois painéis [`PackedI8K4`], onde cada
    /// linha (ou coluna) traz 4 posições de k seguidas. Os bytes viram `i16` antes do produto,
    /// então nada satura (o `vpmaddubsw`, mais curto, saturaria).
    ///
    /// # Safety
    /// `a` e `b` apontam para `blocos * 32` bytes legíveis.
    #[target_feature(enable = "avx2,fma")]
    unsafe fn quatro_colunas<const C0: usize>(
        blocos: usize,
        a: *const u8,
        b: *const u8,
        ab: &mut Ladrilho,
    ) {
        let mut s = [[_mm256_setzero_si256(); 2]; 4];
        for i in 0..blocos {
            // SAFETY: `i < blocos`, e cada bloco tem 32 bytes em `a` e em `b`.
            let (a, b) = unsafe { (a.add(i * 32), b.add(i * 32)) };
            // SAFETY: idem: 16 bytes de cada metade do bloco de `a`.
            let (cima, baixo) =
                unsafe { (_mm_loadu_si128(a.cast()), _mm_loadu_si128(a.add(16).cast())) };
            let (cima, baixo) = (_mm256_cvtepi8_epi16(cima), _mm256_cvtepi8_epi16(baixo));
            for (c, s) in s.iter_mut().enumerate() {
                // SAFETY: a coluna `C0 + c < 8` ocupa 4 dos 32 bytes do bloco de `b`.
                let k4 = unsafe { b.add(4 * (C0 + c)).cast::<i32>().read_unaligned() };
                let k4 = _mm256_broadcastq_epi64(_mm_cvtepi8_epi16(_mm_cvtsi32_si128(k4)));
                s[0] = _mm256_add_epi32(s[0], _mm256_madd_epi16(cima, k4));
                s[1] = _mm256_add_epi32(s[1], _mm256_madd_epi16(baixo, k4));
            }
        }
        for (s, ab) in s.iter().zip(&mut ab[C0..C0 + 4]) {
            let v = _mm256_permute4x64_epi64::<0b11_01_10_00>(_mm256_hadd_epi32(s[0], s[1]));
            // SAFETY: `ab` tem 8 `i32`; as versões `u` não pedem alinhamento.
            unsafe {
                let p = ab.as_mut_ptr().cast::<__m256i>();
                _mm256_storeu_si256(p, _mm256_add_epi32(_mm256_loadu_si256(p), v));
            }
        }
    }

    fn cada(ab: &mut Ladrilho, f: impl Fn(usize, usize, i32) -> i32) {
        for (c, coluna) in ab.iter_mut().enumerate() {
            for (l, x) in coluna.iter_mut().enumerate() {
                *x = f(l, c, *x);
            }
        }
    }

    /// O endereço da posição (linha, coluna) numa saída do tract.
    fn lugar(s: &OutputStoreKer, l: usize, c: usize) -> *mut u8 {
        s.ptr
            .wrapping_offset(s.row_byte_stride * l as isize + s.col_byte_stride * c as isize)
    }

    /// O produto de matrizes i8 em i32 para AVX2, no lugar do `avx2_mmm_i32_8x8` do tract, que
    /// multiplica um k por vez: num EPYC 7763 o modelo levava 7 vezes o tempo das outras CPUs.
    /// São contas inteiras, então o resultado é o mesmo.
    ///
    /// # Safety
    /// Os ponteiros de `ops` são válidos, como o tract garante.
    #[target_feature(enable = "avx2,fma")]
    unsafe fn produto_avx2(ops: &[FusedKerSpec<i32>]) -> isize {
        use FusedKerSpec::*;
        let mut ab: Ladrilho = [[0; 8]; 8];
        for op in ops {
            // SAFETY: os ponteiros de cada operação valem para as 8 linhas, as 8 colunas ou o
            // ladrilho inteiro.
            unsafe {
                match *op {
                    Done => break,
                    Clear => ab = [[0; 8]; 8],
                    LoadTile(por_coluna, _) => cada(&mut ab, |l, c, _| *por_coluna.add(c * 8 + l)),
                    ScalarMin(m) => cada(&mut ab, |_, _, x| x.min(m)),
                    ScalarMax(m) => cada(&mut ab, |_, _, x| x.max(m)),
                    ScalarAdd(m) => cada(&mut ab, |_, _, x| x.wrapping_add(m)),
                    ScalarMul(m) => cada(&mut ab, |_, _, x| x.wrapping_mul(m)),
                    ScalarSub(m) => cada(&mut ab, |_, _, x| m.wrapping_sub(x)),
                    ScalarSubF(m) => cada(&mut ab, |_, _, x| x.wrapping_sub(m)),
                    LeakyRelu(m) => {
                        cada(&mut ab, |_, _, x| if x > 0 { x } else { x.wrapping_mul(m) })
                    }
                    PerRowMin(m) => cada(&mut ab, |l, _, x| x.min(*m.add(l))),
                    PerRowMax(m) => cada(&mut ab, |l, _, x| x.max(*m.add(l))),
                    PerRowAdd(m) => cada(&mut ab, |l, _, x| x.wrapping_add(*m.add(l))),
                    PerRowMul(m) => cada(&mut ab, |l, _, x| x.wrapping_mul(*m.add(l))),
                    PerRowSub(m) => cada(&mut ab, |l, _, x| (*m.add(l)).wrapping_sub(x)),
                    PerRowSubF(m) => cada(&mut ab, |l, _, x| x.wrapping_sub(*m.add(l))),
                    PerColMin(m) => cada(&mut ab, |_, c, x| x.min(*m.add(c))),
                    PerColMax(m) => cada(&mut ab, |_, c, x| x.max(*m.add(c))),
                    PerColAdd(m) => cada(&mut ab, |_, c, x| x.wrapping_add(*m.add(c))),
                    PerColMul(m) => cada(&mut ab, |_, c, x| x.wrapping_mul(*m.add(c))),
                    PerColSub(m) => cada(&mut ab, |_, c, x| (*m.add(c)).wrapping_sub(x)),
                    PerColSubF(m) => cada(&mut ab, |_, c, x| x.wrapping_sub(*m.add(c))),
                    QScale(shift, arred, mult) => cada(&mut ab, |_, _, x| {
                        x.q_scale(Scaler::from_fuse_params(shift, arred, mult))
                    }),
                    RoundingShiftRight(n, arred) => cada(&mut ab, |_, _, x| x.q_shr(n, arred)),
                    ShiftLeft(n) => cada(&mut ab, |_, _, x| x.q_shl(n)),
                    AddRowColProducts(ls, cs) => cada(&mut ab, |l, c, x| {
                        x.wrapping_add((*ls.add(l)).wrapping_mul(*cs.add(c)))
                    }),
                    AddUnicast(o) if o.item_size == 1 => cada(&mut ab, |l, c, x| {
                        x.wrapping_add(i32::from(*lugar(&o, l, c).cast::<i8>()))
                    }),
                    AddUnicast(o) if o.item_size == 4 => cada(&mut ab, |l, c, x| {
                        x.wrapping_add(lugar(&o, l, c).cast::<i32>().read_unaligned())
                    }),
                    AddMatMul {
                        k,
                        pa,
                        pb,
                        packing: 0,
                    } => {
                        let (a, b) = (pa.cast::<i32>(), pb.cast::<i32>());
                        for i in 0..k {
                            cada(&mut ab, |l, c, x| {
                                let p = (*a.add(i * 8 + l)).wrapping_mul(*b.add(i * 8 + c));
                                x.wrapping_add(p)
                            });
                        }
                    }
                    AddMatMul {
                        k,
                        pa,
                        pb,
                        packing: 1,
                    } => {
                        quatro_colunas::<0>(k.div_ceil(4), pa, pb, &mut ab);
                        quatro_colunas::<4>(k.div_ceil(4), pa, pb, &mut ab);
                    }
                    Store(o) if o.item_size == 1 => {
                        for (c, coluna) in ab.iter().enumerate() {
                            for (l, x) in coluna.iter().enumerate() {
                                *lugar(&o, l, c) = *x as u8;
                            }
                        }
                    }
                    Store(o) if o.item_size == 4 => {
                        for (c, coluna) in ab.iter().enumerate() {
                            for (l, x) in coluna.iter().enumerate() {
                                lugar(&o, l, c).cast::<i32>().write_unaligned(*x);
                            }
                        }
                    }
                    // O tract trata um valor diferente de zero como erro.
                    AddMatMul { .. } | AddUnicast(_) | Store(_) => return 1,
                }
            }
        }
        0
    }

    const PRODUTO: &str = "zylos_avx2_mmm_i32_8x8";

    /// # Safety
    /// A de [`produto_avx2`].
    unsafe fn produto(ops: &[FusedKerSpec<i32>]) -> isize {
        // SAFETY: o tract só chama um núcleo cuja `isa` (AVX2 e FMA) a CPU tem.
        unsafe { produto_avx2(ops) }
    }

    fn nucleo_do_produto() -> Box<dyn MatMatMul> {
        let dt = DatumType::I32;
        let mut k = DynKernel::<8, 8, i32>::new(
            PRODUTO,
            produto,
            PackedFormat::new(dt, 8, 256),
            PackedFormat::new(dt, 8, 4),
        )
        .with_packing(PackedI8K4::new(8), PackedI8K4::new(8))
        .with_store::<i8>()
        .with_isa(AVX2)
        .with_boost(|| 1);
        k.arch = Some(Arch::X86_64);
        k.mmm()
    }

    inventory::submit! {
        MmmRoutine { make: nucleo_do_produto }
    }

    // Acima do degrau AVX2 do tract (2). Com VNNI, os núcleos dele são melhores.
    inventory::submit! {
        MmmTier {
            arch: Some(Arch::X86_64),
            precedence: 3,
            name: "zylos-avx2",
            applies: |isa| {
                AVX2.satisfied_by(*isa)
                    && !isa.has(Isa::X86_64AvxVnni)
                    && !isa.has(Isa::X86_64Avx512Vnni)
            },
            preferred: |_, dt, q, _| (dt == DatumType::I32 && q.n != Some(1)).then_some(PRODUTO),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use tract_onnx::prelude::tract_linalg::mmm::{MatMatMulKer, RoundingPolicy};
        use tract_onnx::prelude::tract_linalg::routines::declared;
        use tract_onnx::prelude::tract_linalg::x86_64::mmm::avx2_mmm_i32_8x8;

        fn sem_avx2() -> bool {
            !(is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"))
        }

        /// Valores de -8 a 8, sempre os mesmos.
        fn valores(n: usize) -> Vec<f32> {
            let mut x = 7u32;
            let mut proximo = || {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (x >> 8) as f32 / (1 << 20) as f32 - 8.0
            };
            (0..n).map(|_| proximo()).collect()
        }

        /// O resumo dos bits de tudo o que os três núcleos devolvem.
        fn resumo(
            rms: fn(&mut [f32], f32),
            softmax: &dyn Fn(&mut [f32], f32) -> f32,
            erf: &dyn Fn(&mut [f32]),
        ) -> u64 {
            let mut h = 0xcbf2_9ce4_8422_2325_u64;
            let mut juntar = |v: &[f32]| {
                for x in v {
                    h = (h ^ u64::from(x.to_bits())).wrapping_mul(0x100_0000_01b3);
                }
            };
            for n in [1, 63, 64, 65, 235, 384, 1024] {
                let mut v = valores(n);
                rms(&mut v, 1e-5);
                juntar(&v);
                let mut v = valores(n);
                erf(&mut v);
                juntar(&v);
                let mut v = valores(n);
                v[n / 2] = f32::NEG_INFINITY;
                let soma = softmax(&mut v, 8.0);
                juntar(&v);
                juntar(&[soma]);
            }
            h
        }

        /// Os valores foram tirados dos núcleos de AVX-512 do tract; onde a CPU tem AVX-512, o
        /// teste confere os dois lados. Sem isto a busca volta a mudar de CPU para CPU.
        #[test]
        fn os_nucleos_de_avx2_dao_os_bits_do_avx512() {
            if sem_avx2() {
                return;
            }
            let alinhado = |f: &dyn Fn(&mut [f32]) -> f32, v: &mut [f32]| {
                // O corte em 64 parcelas depende do endereço: começa sempre num múltiplo de 64.
                let mut t = vec![0f32; v.len() + 16];
                let i = t.as_ptr().align_offset(64);
                t[i..][..v.len()].copy_from_slice(v);
                let r = f(&mut t[i..][..v.len()]);
                v.copy_from_slice(&t[i..][..v.len()]);
                r
            };
            let nossos = resumo(
                rms_norm,
                &|v, m| alinhado(&|v| Softmax64::red().run_with_params(v, m).unwrap(), v),
                &|v| Erf::ew().run(v).unwrap(),
            );
            assert_eq!(nossos, ESPERADO);
            if !is_x86_feature_detected!("avx512f") {
                return;
            }
            let do_tract = |nome: &str| declared().find(|r| r.name() == nome).expect(nome);
            let RoutineFactory::RmsNormF32 { run: rms, .. } =
                do_tract("x86_64_avx512_rms_norm_f32").factory
            else {
                panic!("rms_norm mudou de forma")
            };
            let RoutineFactory::F32MapReduce(softmax) =
                do_tract("x86_64_avx512_softmax2_f32_64n").factory
            else {
                panic!("softmax mudou de forma")
            };
            let RoutineFactory::F32(erf) = do_tract("x86_64_avx512_erf_f32_64n").factory else {
                panic!("erf mudou de forma")
            };
            let deles = resumo(
                rms,
                &|v, m| alinhado(&|v| softmax().run_with_params(v, m).unwrap(), v),
                &|v| erf().run(v).unwrap(),
            );
            assert_eq!(deles, ESPERADO);
        }
        const ESPERADO: u64 = 15_292_787_587_880_115_416;

        /// Todas as operações, com os mesmos dados, no nosso núcleo e no do tract.
        #[test]
        fn o_produto_e_o_mesmo_do_tract() {
            if sem_avx2() {
                return;
            }
            let rodar = |nosso: bool,
                         k: usize,
                         op: &dyn Fn(OutputStoreKer) -> FusedKerSpec<i32>,
                         item: usize| {
                // Os extremos do i8 aparecem nos dois lados: é onde o atalho comum satura.
                let v = |i: usize| [-128i8, 127, -128, 5, -77, 0, 127, -1, 63][(i * i + i / 7) % 9];
                let (a, b) = (
                    |m: usize, k: usize| v(m * 31 + k),
                    |n: usize, k: usize| v(n + k * 5),
                );
                let mut pa = vec![0u8; k.div_ceil(4) * 32];
                let mut pb = pa.clone();
                for i in 0..k {
                    for r in 0..8 {
                        let lugar = if nosso {
                            i / 4 * 32 + r * 4 + i % 4
                        } else {
                            i * 8 + r
                        };
                        pa[lugar] = a(r, i) as u8;
                        pb[lugar] = b(r, i) as u8;
                    }
                }
                let entrada: Vec<u8> = (0..64 * item).map(|i| (i * 37 % 251) as u8).collect();
                let mut saida = vec![0u8; 64 * item];
                let em = |ptr: *mut u8, item: usize| OutputStoreKer {
                    ptr,
                    row_byte_stride: 8 * item as isize,
                    col_byte_stride: item as isize,
                    item_size: item,
                };
                let ops = [
                    FusedKerSpec::Clear,
                    FusedKerSpec::AddMatMul {
                        k,
                        pa: pa.as_ptr(),
                        pb: pb.as_ptr(),
                        packing: 1,
                    },
                    op(em(entrada.as_ptr().cast_mut(), item)),
                    FusedKerSpec::Store(em(saida.as_mut_ptr(), item)),
                    FusedKerSpec::Done,
                ];
                let erro = if nosso {
                    // SAFETY: a CPU tem AVX2 e FMA, e os painéis e as saídas têm o tamanho pedido.
                    unsafe { produto(&ops) }
                } else {
                    avx2_mmm_i32_8x8.kernel(&ops)
                };
                assert_eq!(erro, 0);
                saida
            };
            let m: Vec<i32> = (0..8).map(|i| (i * 7919 - 20_000) * (1 - i % 3)).collect();
            let q: Vec<i32> = (0..8).map(|i| 3 - i).collect();
            let (m, q) = (m.as_ptr(), q.as_ptr());
            let ladrilho: Vec<i32> = (0..64).map(|i| i * 1001 - 30_000).collect();
            use FusedKerSpec::*;
            let mut ops: Vec<FusedKerSpec<i32>> = vec![
                ScalarMin(900),
                ScalarMax(-900),
                ScalarAdd(77),
                ScalarMul(-3),
                ScalarSub(5),
                ScalarSubF(5),
                LeakyRelu(3),
                PerRowMin(m),
                PerRowMax(m),
                PerRowAdd(m),
                PerRowMul(m),
                PerRowSub(m),
                PerRowSubF(m),
                PerColMin(m),
                PerColMax(m),
                PerColAdd(m),
                PerColMul(m),
                PerColSub(m),
                PerColSubF(m),
                AddRowColProducts(m, q),
                ShiftLeft(3),
                LoadTile(ladrilho.as_ptr(), ladrilho.as_ptr()),
            ];
            for r in [
                RoundingPolicy::Zero,
                RoundingPolicy::Away,
                RoundingPolicy::MinusInf,
                RoundingPolicy::PlusInf,
                RoundingPolicy::Even,
                RoundingPolicy::Odd,
            ] {
                ops.push(RoundingShiftRight(4, r));
                ops.push(QScale(3, r, 1 << 30));
            }
            for k in [1, 2, 3, 4, 5, 8, 31, 384, 1024] {
                for item in [1, 4] {
                    for op in &ops {
                        assert_eq!(
                            rodar(true, k, &|_| *op, item),
                            rodar(false, k, &|_| *op, item),
                            "k={k} item={item} {op:?}"
                        );
                    }
                    assert_eq!(
                        rodar(true, k, &AddUnicast, item),
                        rodar(false, k, &AddUnicast, item),
                        "k={k} item={item} AddUnicast"
                    );
                }
            }
        }
    }
}
