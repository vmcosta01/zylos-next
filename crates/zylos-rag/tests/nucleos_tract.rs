//! O `tract` tem de achar os nossos núcleos de conta (`nucleos_tract.rs`) num programa que só
//! usa o `zylos-rag`: se o ligador jogasse fora o registro, a busca voltaria, calada, a ser
//! lenta e a dar outra nota numa CPU como o EPYC 7763. Não precisa do modelo nem dessa CPU.
#![cfg(all(feature = "local", target_arch = "x86_64"))]

use tract_onnx::prelude::tract_linalg::isa::{Arch, Isa, IsaSet};
use tract_onnx::prelude::tract_linalg::mmm::Query;
use tract_onnx::prelude::tract_linalg::mmm_tiers;
use tract_onnx::prelude::tract_linalg::routines::{best_for, Func};
use tract_onnx::prelude::DatumType;
use zylos_rag::embeddings_onnx::pasta_modelos;

fn escolhidos(isa: IsaSet) -> [&'static str; 4] {
    let conta = |f| best_for(f, DatumType::F32, &isa).unwrap().name();
    let consulta = Query::plain(DatumType::I32, None, None, None);
    let produto = mmm_tiers::for_isa(&isa)
        .iter()
        .find_map(|t| (t.preferred)(&isa, DatumType::I32, &consulta, &[]))
        .unwrap();
    [
        conta(Func::RmsNorm),
        conta(Func::Softmax2),
        conta(Func::Erf),
        produto,
    ]
}

#[test]
fn a_cpu_sem_avx512_usa_os_nossos_nucleos() {
    // Usa o zylos-rag, como faz qualquer programa que o liga.
    assert!(!pasta_modelos(&|_| None).as_os_str().is_empty());
    let zen3 = [Isa::X86_64Avx, Isa::X86_64Avx2, Isa::X86_64Fma]
        .into_iter()
        .fold(IsaSet::of_arch(Arch::X86_64), IsaSet::with);
    assert_eq!(
        escolhidos(zen3),
        [
            "zylos_avx2_rms_norm_64",
            "zylos_avx2_softmax2_64",
            "zylos_avx2_erf",
            "zylos_avx2_mmm_i32_8x8"
        ]
    );
    let avx512 = zen3.with(Isa::X86_64Avx512f).with(Isa::X86_64Avx512Vnni);
    for nome in escolhidos(avx512) {
        assert!(!nome.starts_with("zylos"), "{nome}");
    }
}
