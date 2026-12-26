use super::*;
use crate::pasta_protocolo::{Dados, Parte, Situacao};

const CERTO: &str = "1234567-48.2024.8.08.0024";
const OUTRO: &str = "7654321-03.2024.8.08.0024";

const HOJE: NaiveDate = NaiveDate::from_ymd_opt(2026, 1, 10).unwrap();

fn parte(bytes: u64) -> Parte {
    Parte {
        nome: "parte 1".to_string(),
        sha256: "abc".to_string(),
        bytes,
        paginas: Some((1, 1)),
    }
}

fn arquivo_peticao(texto: &str, bytes: u64) -> Arquivo {
    Arquivo {
        id: 1,
        papel: Papel::Peticao,
        especie: Especie::Pdf,
        tipo_documento: "Petição".to_string(),
        descricao: "Petição".to_string(),
        nome_original: "peticao.pdf".to_string(),
        sha256: "abc".to_string(),
        bytes,
        extensao: "pdf".to_string(),
        texto: vec![texto.to_string()],
        partes: vec![parte(bytes)],
        avisos: Vec::new(),
    }
}

fn arquivo_anexo(id: u32, descricao: &str, texto: &str, bytes: u64) -> Arquivo {
    Arquivo {
        id,
        papel: Papel::Anexo,
        especie: Especie::Pdf,
        tipo_documento: "Anexo".to_string(),
        descricao: descricao.to_string(),
        nome_original: format!("anexo{id}.pdf"),
        sha256: "abc".to_string(),
        bytes,
        extensao: "pdf".to_string(),
        texto: vec![texto.to_string()],
        partes: vec![parte(bytes)],
        avisos: Vec::new(),
    }
}

fn certo() -> Protocolo {
    let texto = format!(
        "EXCELENTÍSSIMO SENHOR JUIZ DE DIREITO DA 1ª VARA CÍVEL DE VITÓRIA\n\
        Processo: {CERTO}\n\
        MARIA EXEMPLO DA SILVA contra EMPRESA FICTÍCIA LTDA\n\
        MANIFESTAÇÃO\n\
        A petição cita o doc. 1.\n"
    );
    Protocolo {
        versao: 1,
        id: "protocolo-1".to_string(),
        dados: Dados {
            numero: CERTO.to_string(),
            grau: 1,
            representado: "MARIA EXEMPLO DA SILVA".to_string(),
            partes: vec!["EMPRESA FICTÍCIA LTDA".to_string()],
            prazo: Some(HOJE + chrono::Duration::days(5)),
            sem_prazo: false,
            procuracao_nos_autos: false,
            gratuidade: false,
        },
        arquivos: vec![
            arquivo_peticao(&texto, 1_000_000),
            arquivo_anexo(
                2,
                "Doc. 1 - procuração",
                "Procuração de MARIA EXEMPLO DA SILVA.",
                1_000_000,
            ),
        ],
        conferido: None,
        situacao: Situacao::Preparando,
        recibo: None,
        historico: Vec::new(),
    }
}

fn texto_peticao(p: &Protocolo) -> String {
    p.peticao().map(|a| a.texto.join("\n")).unwrap_or_default()
}

fn trocar_texto(p: &mut Protocolo, novo: &str) {
    if let Some(a) = p.arquivos.iter_mut().find(|a| a.papel == Papel::Peticao) {
        a.texto = vec![novo.to_string()];
    }
}

fn trocar_texto_anexo(p: &mut Protocolo, id: u32, novo: &str) {
    if let Some(a) = p.arquivos.iter_mut().find(|a| a.id == id) {
        a.texto = vec![novo.to_string()];
    }
}

fn sem_impede(p: &Protocolo) -> bool {
    conferir(p, &Limites::tjes(), HOJE)
        .iter()
        .all(|a| a.gravidade != Gravidade::Impede)
}

fn sem_defeito(p: &Protocolo, defeito: Defeito) -> bool {
    conferir(p, &Limites::tjes(), HOJE)
        .iter()
        .all(|a| a.defeito != defeito)
}

#[test]
fn tabela_de_defeitos() {
    type Caso = (&'static str, fn(&mut Protocolo), Defeito, Gravidade);
    let casos: Vec<Caso> = vec![
        (
            "sem petição",
            |p| {
                p.arquivos.retain(|a| a.papel != Papel::Peticao);
            },
            Defeito::SemPeticao,
            Gravidade::Impede,
        ),
        (
            "duas petições",
            |p| {
                let peticao = p.arquivos[0].clone();
                p.arquivos.push(peticao);
            },
            Defeito::SemPeticao,
            Gravidade::Impede,
        ),
        (
            "número divergente no cabeçalho",
            |p| {
                let t = texto_peticao(p).replace(CERTO, OUTRO);
                trocar_texto(p, &t);
            },
            Defeito::NumeroDivergente,
            Gravidade::Impede,
        ),
        (
            "outro número antes do certo",
            |p| {
                let t = format!("Processo: {OUTRO}\n{}", texto_peticao(p));
                trocar_texto(p, &t);
            },
            Defeito::NumeroDivergente,
            Gravidade::Atencao,
        ),
        (
            "número ausente",
            |p| {
                let t = texto_peticao(p).replace(&format!("Processo: {CERTO}\n"), "");
                trocar_texto(p, &t);
            },
            Defeito::NumeroAusente,
            Gravidade::Atencao,
        ),
        (
            "representado ausente",
            |p| {
                let t = texto_peticao(p).replace("MARIA EXEMPLO DA SILVA", "OUTRA PESSOA");
                trocar_texto(p, &t);
            },
            Defeito::ParteAusente,
            Gravidade::Impede,
        ),
        (
            "outra parte ausente",
            |p| {
                let t = texto_peticao(p).replace("EMPRESA FICTÍCIA LTDA", "OUTRA EMPRESA");
                trocar_texto(p, &t);
            },
            Defeito::ParteAusente,
            Gravidade::Atencao,
        ),
        (
            "grau divergente",
            |p| {
                let t = texto_peticao(p).replace(
                    "EXCELENTÍSSIMO SENHOR JUIZ DE DIREITO DA 1ª VARA CÍVEL DE VITÓRIA",
                    "EXCELENTÍSSIMO SENHOR DESEMBARGADOR",
                );
                trocar_texto(p, &t);
            },
            Defeito::GrauDivergente,
            Gravidade::Atencao,
        ),
        (
            "prazo vencido",
            |p| {
                p.dados.prazo = Some(HOJE - chrono::Duration::days(1));
            },
            Defeito::PrazoVencido,
            Gravidade::Impede,
        ),
        (
            "prazo hoje",
            |p| {
                p.dados.prazo = Some(HOJE);
            },
            Defeito::PrazoHoje,
            Gravidade::Atencao,
        ),
        (
            "prazo não informado",
            |p| {
                p.dados.prazo = None;
                p.dados.sem_prazo = false;
            },
            Defeito::PrazoNaoInformado,
            Gravidade::Atencao,
        ),
        (
            "sem procuração",
            |p| {
                p.arquivos.retain(|a| a.id != 2);
            },
            Defeito::SemProcuracao,
            Gravidade::Impede,
        ),
        (
            "inicial sem guia",
            |p| {
                let t = texto_peticao(p).replace("MANIFESTAÇÃO", "PETIÇÃO INICIAL");
                trocar_texto(p, &t);
            },
            Defeito::SemGuia,
            Gravidade::Impede,
        ),
        (
            "inicial com gratuidade sem guia",
            |p| {
                let t = texto_peticao(p)
                    .replace("MANIFESTAÇÃO", "PETIÇÃO INICIAL")
                    .replace(
                        "A petição cita o doc. 1.",
                        "A petição pede gratuidade da justiça e cita o doc. 1.",
                    );
                trocar_texto(p, &t);
            },
            Defeito::SemGuia,
            Gravidade::Atencao,
        ),
        (
            "anexo citado falta",
            |p| {
                let t = texto_peticao(p).replace("doc. 1", "doc. 2");
                trocar_texto(p, &t);
            },
            Defeito::AnexoCitadoFalta,
            Gravidade::Impede,
        ),
        (
            "outro cliente sem nome",
            |p| {
                trocar_texto_anexo(p, 2, &format!("Processo: {OUTRO}\nDocumento genérico."));
            },
            Defeito::OutroCliente,
            Gravidade::Impede,
        ),
        (
            "outro cliente com nome e texto longo",
            |p| {
                let texto = format!(
                    "Processo: {OUTRO}\nMARIA EXEMPLO DA SILVA\n{}",
                    "Texto longo de outro processo. ".repeat(10)
                );
                trocar_texto_anexo(p, 2, &texto);
            },
            Defeito::OutroCliente,
            Gravidade::Atencao,
        ),
        (
            "petição acima do limite",
            |p| {
                if let Some(a) = p.arquivos.iter_mut().find(|a| a.papel == Papel::Peticao) {
                    a.partes[0].bytes = 1_500_001;
                }
            },
            Defeito::AcimaDoLimite,
            Gravidade::Impede,
        ),
        (
            "anexo acima do limite",
            |p| {
                if let Some(a) = p.arquivos.iter_mut().find(|a| a.id == 2) {
                    a.partes[0].bytes = 3_000_001;
                }
            },
            Defeito::AcimaDoLimite,
            Gravidade::Impede,
        ),
        (
            "página sem texto",
            |p| {
                if let Some(a) = p.arquivos.iter_mut().find(|a| a.papel == Papel::Peticao) {
                    a.texto.push(String::new());
                }
            },
            Defeito::SemTexto,
            Gravidade::Atencao,
        ),
        (
            "campo por preencher",
            |p| {
                let t = texto_peticao(p).replace("MARIA EXEMPLO DA SILVA", "[NOME DO CLIENTE]");
                trocar_texto(p, &t);
            },
            Defeito::Peca,
            Gravidade::Atencao,
        ),
    ];
    assert!(casos.len() >= 20, "a tabela deve ter pelo menos 20 casos");
    for (nome, mudar, defeito, gravidade) in casos {
        let mut p = certo();
        mudar(&mut p);
        let achados = conferir(&p, &Limites::tjes(), HOJE);
        assert!(
            achados
                .iter()
                .any(|a| a.defeito == defeito && a.gravidade == gravidade),
            "caso {nome}: esperado {defeito:?} com {gravidade:?}, achados: {achados:?}"
        );
    }
}

#[test]
fn casos_certos_sem_impede() {
    let p = certo();
    assert!(
        sem_impede(&p),
        "certo(): {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::SemPeticao));

    let mut p = certo();
    p.dados.gratuidade = true;
    let t = texto_peticao(&p).replace("MANIFESTAÇÃO", "APELAÇÃO");
    trocar_texto(&mut p, &t);
    assert!(
        sem_impede(&p),
        "apelação no 1º grau: {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::GrauDivergente));

    let mut p = certo();
    let t = texto_peticao(&p).replace(
        "A petição cita o doc. 1.",
        &format!("A petição cita o doc. 1 e, como jurisprudência, o processo {OUTRO}."),
    );
    trocar_texto(&mut p, &t);
    assert!(
        sem_impede(&p),
        "outro número depois do cabeçalho: {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::NumeroDivergente));

    let mut p = certo();
    let t = texto_peticao(&p).replace("doc. 1", "documento 12345678");
    trocar_texto(&mut p, &t);
    assert!(
        sem_impede(&p),
        "documento 12345678: {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::AnexoCitadoFalta));

    let mut p = certo();
    let t = texto_peticao(&p).replace("doc. 1", "anexo 3 da Lei 1.234");
    trocar_texto(&mut p, &t);
    assert!(
        sem_impede(&p),
        "anexo 3 da Lei: {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::AnexoCitadoFalta));

    let mut p = certo();
    let t = texto_peticao(&p).replace("doc. 1", "docs. 1 a 3");
    trocar_texto(&mut p, &t);
    p.arquivos
        .push(arquivo_anexo(3, "Doc. 2 - x", "Anexo 2.", 1_000_000));
    p.arquivos
        .push(arquivo_anexo(4, "Doc. 3 - x", "Anexo 3.", 1_000_000));
    assert!(
        sem_impede(&p),
        "docs. 1 a 3: {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::AnexoCitadoFalta));

    let mut p = certo();
    trocar_texto_anexo(
        &mut p,
        2,
        &format!("Processo: {OUTRO}\nMARIA EXEMPLO DA SILVA"),
    );
    assert!(
        sem_impede(&p),
        "anexo da mesma cliente: {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::OutroCliente));

    let mut p = certo();
    let t = texto_peticao(&p).replace("MANIFESTAÇÃO", "PETIÇÃO INICIAL");
    trocar_texto(&mut p, &t);
    trocar_texto_anexo(
        &mut p,
        2,
        &format!(
            "Guia de custas. Processo: {OUTRO}\nMARIA EXEMPLO DA SILVA\n{}",
            "Texto longo. ".repeat(20)
        ),
    );
    assert!(
        sem_impede(&p),
        "guia de custas longa: {:?}",
        conferir(&p, &Limites::tjes(), HOJE)
    );
    assert!(sem_defeito(&p, Defeito::OutroCliente));
}

#[test]
fn docs_2_e_4_aponta_so_o_4() {
    let mut p = certo();
    let t = texto_peticao(&p).replace("doc. 1", "docs. 2 e 4");
    trocar_texto(&mut p, &t);
    p.arquivos
        .push(arquivo_anexo(3, "Doc. 2 - x", "Anexo 2.", 1_000_000));
    p.arquivos
        .push(arquivo_anexo(4, "Doc. 3 - x", "Anexo 3.", 1_000_000));
    let achados = conferir(&p, &Limites::tjes(), HOJE);
    let faltas: Vec<&Achado> = achados
        .iter()
        .filter(|a| a.defeito == Defeito::AnexoCitadoFalta)
        .collect();
    assert_eq!(faltas.len(), 1, "docs. 2 e 4: achados {achados:?}");
    assert!(
        faltas[0].texto.contains('4'),
        "docs. 2 e 4: texto deve falar em 4: {:?}",
        faltas[0].texto
    );
    assert!(
        !faltas[0].texto.contains('3'),
        "docs. 2 e 4: texto não deve falar em 3: {:?}",
        faltas[0].texto
    );
}

#[test]
fn impedem_vem_primeiro() {
    let mut p = certo();
    p.dados.prazo = Some(HOJE - chrono::Duration::days(1));
    let t = texto_peticao(&p).replace("MANIFESTAÇÃO", "PETIÇÃO INICIAL");
    trocar_texto(&mut p, &t);
    let achados = conferir(&p, &Limites::tjes(), HOJE);
    let primeiro_atencao = achados
        .iter()
        .position(|a| a.gravidade == Gravidade::Atencao);
    let ultimo_impede = achados
        .iter()
        .rposition(|a| a.gravidade == Gravidade::Impede);
    match (primeiro_atencao, ultimo_impede) {
        (Some(a), Some(i)) => assert!(i < a, "impede depois de atenção: {achados:?}"),
        _ => assert!(
            achados.iter().any(|a| a.gravidade == Gravidade::Impede),
            "sem impede: {achados:?}"
        ),
    }
}

#[test]
fn aviso_de_tamanho_mostra_o_limite_como_o_tribunal_escreve() {
    let mut p = certo();
    p.arquivos[0].partes[0].bytes = 1_620_000;
    let achados = conferir(&p, &Limites::tjes(), HOJE);
    let texto = achados
        .iter()
        .find(|a| a.defeito == Defeito::AcimaDoLimite)
        .map(|a| a.texto.clone())
        .unwrap_or_default();
    assert!(texto.contains("tem 1,62 MB"), "{texto}");
}

#[test]
fn campo_por_preencher_nao_confunde_citacao() {
    let achados = campos_por_preencher("[NOME DO CLIENTE], {{valor}}, CPF XXXX");
    assert_eq!(achados.len(), 3, "{achados:?}");
    let citacao = "\"o réu [...] pagou [sic]\" (Capítulo XXX, art. 5º [grifei])";
    assert!(campos_por_preencher(citacao).is_empty());
}

#[test]
fn nome_curto_dentro_de_outra_palavra_nao_vale() {
    let mut p = certo();
    p.dados.representado = "Ana".to_string();
    p.dados.partes = vec!["Comércio S.A.".to_string()];
    trocar_texto(
        &mut p,
        &format!("Processo: {CERTO}\nBanana contra COMÉRCIO S.A., réu."),
    );
    let faltas: Vec<Achado> = conferir(&p, &Limites::tjes(), HOJE)
        .into_iter()
        .filter(|a| a.defeito == Defeito::ParteAusente)
        .collect();
    assert_eq!(faltas.len(), 1, "{faltas:?}");
    assert!(faltas[0].texto.contains("Ana"));
}

#[test]
fn numero_quebrado_ou_colado_no_anexo_e_visto() {
    let quebrado = OUTRO.replace(".8.", ".\n8.");
    let so_digitos: String = OUTRO.chars().filter(char::is_ascii_digit).collect();
    for numero in [quebrado, format!("nº:{OUTRO}"), so_digitos] {
        let mut p = certo();
        trocar_texto_anexo(&mut p, 2, &format!("Processo:{numero}\nContrato."));
        assert!(!sem_defeito(&p, Defeito::OutroCliente), "{numero}");
    }
}
