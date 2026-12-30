//! Pede à RAM os pesos que a conta rápida vai usar logo em seguida.
//!
//! O processador só adivinha a leitura seguinte por um trecho curto. Com os pesos fora do
//! cache, a conta do Q8_0 andava a 40% do que um núcleo lê da RAM; com o pedido adiantado
//! foi a 85%. Não muda nenhum resultado.

/// Distância do pedido, em bytes: umas 30 linhas de cache à frente da conta.
#[cfg(target_arch = "x86_64")]
const DISTANCIA: usize = 2048;

/// Pede os bytes que ficam `DISTANCIA` depois de `pesos`, no mesmo tanto.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
#[allow(
    unsafe_code,
    reason = "o pedido é só uma dica: endereço inválido não causa falha"
)]
pub(crate) fn pedir(pesos: &[u8]) {
    use std::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};
    for passo in (0..pesos.len()).step_by(64) {
        let p = pesos.as_ptr().wrapping_add(DISTANCIA + passo);
        // SAFETY: prefetch não lê nem escreve, e todo x86_64 tem SSE.
        unsafe { _mm_prefetch::<_MM_HINT_T0>(p.cast()) };
    }
}
