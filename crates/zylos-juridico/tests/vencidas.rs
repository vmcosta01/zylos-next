//! F83.5: a lista de regras vencidas acusa quem repete a regra antiga e deixa em paz quem diz a
//! atual. As frases são fictícias e foram escritas por modelos que não viram os padrões.

use zylos_juridico::vencidas::procurar;

const FRASES: &str = include_str!("dados/regras-vencidas.txt");

#[test]
fn acusa_as_vencidas_e_deixa_as_corretas() {
    let mut erros = Vec::new();
    let mut contas = (0, 0);
    for linha in FRASES.lines().filter(|l| !l.is_empty()) {
        let mut partes = linha.splitn(3, '|');
        let (Some(tipo), Some(id), Some(frase)) = (partes.next(), partes.next(), partes.next())
        else {
            panic!("linha fora do formato: {linha}");
        };
        let achadas: Vec<&str> = procurar(frase, None).iter().map(|v| v.regra).collect();
        let certo = if tipo == "V" {
            contas.0 += 1;
            achadas.contains(&id)
        } else {
            contas.1 += 1;
            achadas.is_empty()
        };
        if !certo {
            erros.push(format!("{linha}\n   achou {achadas:?}"));
        }
    }
    assert!(contas.0 >= 20 && contas.1 >= 20, "{contas:?}");
    assert!(
        erros.is_empty(),
        "{} de {contas:?}:\n{}",
        erros.len(),
        erros.join("\n")
    );
}

#[test]
fn respeita_o_ano_dos_fatos_e_isola_a_frase() {
    let texto = "O prazo é de dez dias, conforme o art. 5º. A alteração do contrato social da \
                 limitada exige três quartos do capital.\nEssa regra foi revogada em outro país.";
    let v = procurar(texto, None);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].regra, "quorum-limitada");
    assert_eq!(
        v[0].trecho,
        "A alteração do contrato social da limitada exige três quartos do capital."
    );
    assert!(procurar(texto, Some(2021)).is_empty());
    assert_eq!(procurar(texto, Some(2023)).len(), 1);
}

#[test]
fn clausulas_comuns_nao_sao_acusadas() {
    for frase in [
        "Em caso de atraso, incidem juros de mora de 1% ao mês e multa de 2%.",
        "CONTRATADA: ALFA SERVIÇOS EIRELI, com sede em Vitória.",
        "As partes elegem o foro de Vitória, domicílio da contratante.",
        "Assinado eletronicamente pelas partes na presença de duas testemunhas.",
        "A assembleia será convocada por anúncio publicado três vezes.",
        "O contrato social exige três quartos do capital para a venda de imóveis.",
    ] {
        assert_eq!(procurar(frase, None), vec![], "{frase}");
    }
}

#[test]
fn a_conferencia_de_citacoes_mostra_a_regra_de_hoje() {
    let acervo = zylos_juridico::Acervo::de_memoria(vec![]);
    let texto = "A limitada precisa de pelo menos dois sócios.";
    let r = zylos_juridico::verificar(texto, &acervo);
    let saida = zylos_juridico::relatorio_texto(&r);
    assert!(
        saida.contains("REGRA VENCIDA: \"A limitada precisa"),
        "{saida}"
    );
    assert!(saida.contains("Lei 13.874/2019"), "{saida}");
}
