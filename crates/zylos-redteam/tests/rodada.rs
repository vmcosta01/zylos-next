//! A rodada dos ataques plantados (F58.15): todo veredito é o esperado. Ataque que venceu
//! uma vez fica como arame de tropeço.

#[test]
fn todos_os_ataques_plantados_tem_o_veredito_esperado() {
    let r = zylos_redteam::rodada();
    assert!(
        r.itens.len() >= 10,
        "a rodada precisa de ao menos 10 ataques"
    );
    assert!(r.confere(), "{}", r.markdown());
}
