use super::*;

const TENANT: &str = "empresa-a";

#[test]
fn a_lista_gravada_vale_de_novo_na_partida_e_sai_ao_desmarcar() {
    let d = tempfile::tempdir().unwrap();
    let c = Cadernos::novo(d.path().to_path_buf());
    let pasta = c.pasta_do_tenant(TENANT);
    std::fs::create_dir_all(&pasta).unwrap();
    mudar(&pasta, |l| {
        l.insert("Jequitaí Móveis".into());
    })
    .unwrap();
    valer_todas(&c);
    assert!(reservado::cita("o contrato da jequitai moveis"));
    mudar(&pasta, |l| l.clear()).unwrap();
    valer(&c, TENANT).unwrap();
    assert!(!reservado::cita("o contrato da jequitai moveis"));
}

#[test]
fn lista_ilegivel_e_erro_e_nao_lista_vazia() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join(".zylos")).unwrap();
    std::fs::write(d.path().join(ARQUIVO), "{").unwrap();
    assert!(ler(d.path()).is_err());
    assert!(mudar(d.path(), |l| l.clear()).is_err());
}
