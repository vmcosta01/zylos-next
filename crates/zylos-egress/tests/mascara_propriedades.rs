//! F26.3: para qualquer texto, a máscara nunca deixa um segredo conhecido sair, e texto sem
//! segredo sai igual.

use proptest::prelude::*;
use zylos_egress::mascara::Mascara;
use zylos_egress::varredura::{self, Segredos};

// O texto em volta só tem minúsculas e espaço; o segredo começa com maiúscula e dígito. Assim o
// texto nunca repete o segredo por acaso.
const VOLTA: &str = "[a-z ]{0,40}";
const SEGREDO: &str = "[A-Z][0-9][a-zA-Z0-9]{6,38}";

fn segredos(valores: &[&str]) -> Segredos {
    let mut s = Segredos::novo();
    for v in valores {
        assert!(s.acrescentar(v));
    }
    s
}

proptest! {
    // Sem arquivo de regressões: a falha já imprime o menor caso.
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn segredo_nunca_sai_e_a_volta_e_igual(antes in VOLTA, seg in SEGREDO, depois in VOLTA) {
        let texto = format!("{antes}{seg}{depois}");
        let mut m = Mascara::nova(segredos(&[&seg]));
        let saida = m.mascarar(&texto);
        prop_assert!(!saida.contains(&seg), "{saida}");
        prop_assert_eq!(m.desmascarar(&saida), texto.clone());

        let (saida, _) = varredura::mascarar(&texto, &segredos(&[&seg]));
        prop_assert!(!saida.contains(&seg), "{saida}");
    }

    #[test]
    fn texto_sem_segredo_sai_igual(texto in VOLTA) {
        prop_assert_eq!(Mascara::nova(Segredos::novo()).mascarar(&texto), texto.clone());
        prop_assert_eq!(varredura::mascarar(&texto, &Segredos::novo()).0, texto);
    }

    /// `inicio + meio` e `meio + fim` são dois segredos que dividem o `meio`.
    #[test]
    fn segredos_sobrepostos_nao_deixam_cauda(
        antes in VOLTA,
        inicio in "[A-Z0-9]{8,12}",
        meio in "[A-Z0-9]{1,7}",
        fim in "[A-Z0-9]{8,12}",
        depois in VOLTA,
    ) {
        let (a, b) = (format!("{inicio}{meio}"), format!("{meio}{fim}"));
        let texto = format!("{antes}{inicio}{meio}{fim}{depois}");
        let mut m = Mascara::nova(segredos(&[&a, &b]));
        let saida = m.mascarar(&texto);
        prop_assert!(!saida.contains(&inicio) && !saida.contains(&fim), "{saida}");
        prop_assert_eq!(m.desmascarar(&saida), texto.clone());

        let (saida, _) = varredura::mascarar(&texto, &segredos(&[&a, &b]));
        prop_assert!(!saida.contains(&inicio) && !saida.contains(&fim), "{saida}");
    }
}
