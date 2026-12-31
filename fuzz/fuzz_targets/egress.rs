#![no_main]

use libfuzzer_sys::fuzz_target;
use zylos_egress::mascara::Mascara;
use zylos_egress::varredura::{mascarar, Segredos};

const SEGREDO: &str = "zylos-segredo-fixo-123";

// O segredo inserido no meio nunca sai em claro; sem `[[`, a ida e volta é exata.
fuzz_target!(|texto: &str| {
    let mut segredos = Segredos::novo();
    segredos.acrescentar(SEGREDO);
    let com_segredo = format!("{texto} {SEGREDO} {texto}");
    assert!(!mascarar(&com_segredo, &segredos).0.contains(SEGREDO));

    let mut mascara = Mascara::nova(segredos);
    let mascarado = mascara.mascarar(&com_segredo);
    assert!(!mascarado.contains(SEGREDO));
    if !texto.contains("[[") {
        assert_eq!(mascara.desmascarar(&mascarado), com_segredo);
    }
});
