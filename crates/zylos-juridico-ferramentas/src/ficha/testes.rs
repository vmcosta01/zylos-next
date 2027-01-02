use super::*;

fn movimento(data: &str, descricao: &str) -> Movimento {
    Movimento {
        data: data.into(),
        codigo: None,
        descricao: descricao.into(),
    }
}

fn peca(id: &str, data: &str, descricao: &str, situacao: Situacao) -> Peca {
    Peca {
        id: id.into(),
        descricao: Some(descricao.into()),
        data: Some(data.into()),
        situacao,
    }
}

fn nome(movimentos: &[(&str, &str)]) -> Option<NomeDaFase> {
    let movimentos: Vec<_> = movimentos.iter().map(|(d, t)| movimento(d, t)).collect();
    fase(&movimentos, &[]).map(|f| f.nome)
}

#[test]
fn a_fase_sai_do_movimento_mais_novo_que_a_prova() {
    use NomeDaFase::*;
    type Movimentos = &'static [(&'static str, &'static str)];
    let casos: &[(Movimentos, Option<NomeDaFase>)] = &[
        (&[], None),
        (
            &[("2026-01-10", "Distribuído por sorteio")],
            Some(EmAndamento),
        ),
        (
            &[
                ("2026-01-10", "Distribuído por sorteio"),
                ("2026-05-04", "Julgado procedente o pedido"),
                ("2026-05-20", "Juntada de petição de apelação"),
            ],
            Some(Sentenciado),
        ),
        (
            &[
                ("2026-05-04", "Julgado procedente o pedido"),
                ("2026-09-01", "Transitado em julgado"),
                ("2026-09-20", "Iniciado o cumprimento de sentença"),
            ],
            Some(Cumprimento),
        ),
        (
            &[
                ("2026-05-04", "Julgado procedente o pedido"),
                ("2026-09-01", "Anulada a sentença"),
            ],
            Some(EmAndamento),
        ),
        (
            &[
                ("2026-09-01", "Arquivado definitivamente"),
                ("2026-10-01", "Processo desarquivado"),
            ],
            Some(EmAndamento),
        ),
        (
            &[("2026-05-04", "Conclusos para sentença")],
            Some(EmAndamento),
        ),
    ];
    for (movimentos, esperado) in casos {
        assert_eq!(nome(movimentos), *esperado, "{movimentos:?}");
    }
}

#[test]
fn a_fase_abre_a_sentenca_guardada_e_nao_outra_peca() {
    let movimentos = [movimento("2026-05-04T10:00:00", "Julgado procedente")];
    let pecas = [
        peca("4", "2026-08-01", "Cópia de sentença", Situacao::Guardada),
        peca("3", "2026-05-05", "Petição", Situacao::Guardada),
        peca("2", "2026-05-04T09:00:00", "Sentença", Situacao::Guardada),
        peca("1", "2026-01-10", "Petição inicial", Situacao::Guardada),
    ];
    let achada = |pecas: &[Peca]| fase(&movimentos, pecas).unwrap().peca;
    assert_eq!(achada(&pecas).as_deref(), Some("2"));
    assert_eq!(
        achada(&[peca("2", "2026-05-04", "Sentença", Situacao::FaltaBaixar)]),
        None
    );
}

#[test]
fn acha_os_numeros_do_texto_sem_repetir() {
    let numero = |sequencial: &str| {
        let dv = cnj::digito(sequencial, "2026", 8, "08", "0001").unwrap();
        format!("{sequencial}-{dv}.2026.8.08.0001")
    };
    let (um, outro) = (numero("0000001"), numero("0000002"));
    let digitos: String = um.chars().filter(char::is_ascii_digit).collect();
    let texto = format!("Autos {um}. Ver ({outro}), o mesmo {digitos} e 0000001-00.2026.8.08.0001");
    let achados: Vec<String> = numeros_em(&texto).iter().map(Numero::formatado).collect();
    assert_eq!(achados, [um, outro]);
}

#[test]
fn pasta_fixa_dentro_dos_espacos_nao_repete_o_caso() {
    let d = tempfile::tempdir().unwrap();
    let fixa = d.path().join("espacos/bot");
    std::fs::create_dir_all(&fixa).unwrap();
    std::fs::write(fixa.join("caso.db"), "").unwrap();
    let espacos = d.path().join("espacos");
    assert_eq!(
        super::bancos_de_caso(&espacos, std::slice::from_ref(&fixa)).len(),
        1
    );
    assert_eq!(
        super::bancos_de_caso(&d.path().join("outra"), &[fixa]).len(),
        1
    );
}
