//! F83.1: o contrato lido como ele é. Os gabaritos `*-aceito.txt` e `*-recusado.txt` foram
//! gravados uma vez pelo LibreOffice 24.2 (aceitar ou recusar tudo e escrever número e texto).

use zylos_word::vista::{linhas, Versao};
use zylos_word::{leitura, pacote::Pacote, xml};

const MARCADO: &[u8] = include_bytes!("dados/contrato-marcado.docx");
const NUMERACAO: &[u8] = include_bytes!("dados/numeracao.docx");

fn conferir(docx: &[u8], versao: Versao, gabarito: &str) {
    let d = leitura::ler(&Pacote::abrir(docx).unwrap()).unwrap();
    let lido: Vec<String> = linhas(&d, versao).iter().map(ToString::to_string).collect();
    assert_eq!(lido, gabarito.lines().collect::<Vec<_>>());
}

#[test]
fn numeros_e_texto_iguais_aos_do_libreoffice() {
    conferir(
        MARCADO,
        Versao::Aceita,
        include_str!("dados/contrato-marcado-aceito.txt"),
    );
    conferir(
        MARCADO,
        Versao::Recusada,
        include_str!("dados/contrato-marcado-recusado.txt"),
    );
    conferir(
        NUMERACAO,
        Versao::Aceita,
        include_str!("dados/numeracao-aceito.txt"),
    );
}

#[test]
fn mostra_quem_mudou_o_que() {
    let t = zylos_word::ler_texto(MARCADO).unwrap();
    assert!(
        t.starts_with("[AVISO: este documento do Word tem alterações marcadas"),
        "{t}"
    );
    assert!(t.contains("3 inclusões, 2 exclusões e 1 mudança de lugar, por Outra Parte."));
    for trecho in [
        r#"3.1 A multa por atraso é de [alterado por Outra Parte em 10/12/2026: "2%" → "20%"] do valor"#,
        r#"(antes (b)) [excluído por Outra Parte em 10/12/2026: "peças importadas;"]"#,
        "(b) (antes (c)) software de terceiros.",
        "[linha incluída por Outra Parte] Taxa de urgência | R$ 3.000,00",
        r#"[nota 1: "Só em dias úteis."]"#,
        r#"[comentário de Fulana Exemplo em 11/12/2026: "Aceitamos só se o teto for mantido."]"#,
        r#"[riscado à mão, sem marca de revisão: "não"]"#,
        r#"[texto oculto no Word: "A contratada pode ceder o crédito sem aviso."]"#,
    ] {
        assert!(t.contains(trecho), "faltou {trecho}\n{t}");
    }
    // A cláusula movida aparece uma vez, no lugar novo.
    assert_eq!(t.matches("rescindir com aviso de 30 dias").count(), 1);
    assert!(t.contains("4.2 [movido para cá por Outra Parte em 10/12/2026:"));
}

#[test]
fn sem_marcas_nao_avisa() {
    let t = zylos_word::ler_texto(NUMERACAO).unwrap();
    assert!(!t.contains("AVISO") && !t.contains('['), "{t}");
}

#[test]
fn xml_e_pacote_vao_e_voltam_iguais() {
    let p = Pacote::abrir(MARCADO).unwrap();
    for nome in p.nomes() {
        let original = xml::ler(p.parte(nome).unwrap()).unwrap();
        assert_eq!(xml::ler(&xml::escrever(&original)).unwrap(), original);
    }
    let salvo = Pacote::abrir(&p.salvar().unwrap()).unwrap();
    assert!(p.nomes().eq(salvo.nomes()));
    assert!(p.nomes().all(|n| p.parte(n) == salvo.parte(n)));
}

#[test]
fn xml_guarda_entidades_comentarios_e_cdata() {
    let cru =
        r#"<?xml version="1.0"?><a x="1 &amp; 2"><!-- c -->R&amp;D &#233;<![CDATA[<b>]]> <b/></a>"#;
    let lido = xml::ler(cru.as_bytes()).unwrap();
    assert_eq!(lido.raiz.attr("x").unwrap(), "1 & 2");
    assert_eq!(lido.raiz.texto(), "R&D é<b> ");
    assert_eq!(String::from_utf8(xml::escrever(&lido)).unwrap(), cru);
}

#[test]
fn arquivo_estragado_ou_hostil_vira_erro() {
    assert!(zylos_word::ler_texto(b"nada").is_err());
    assert!(xml::ler(b"<a><b></a>").is_err());
    assert!(xml::ler(b"<a>").is_err());
    assert!(xml::ler(b"<!DOCTYPE a [<!ENTITY x \"y\">]><a>&x;</a>").is_err());
    let fundo = "<a>".repeat(5_000) + &"</a>".repeat(5_000);
    assert!(xml::ler(fundo.as_bytes()).is_err());
}

#[test]
fn simbolo_sai_como_o_sinal_da_fonte_ou_como_nao_reconhecido() {
    let casos = [
        ("Symbol", "F0B0", "°"),
        ("Symbol", "F0A3", "≤"),
        ("Symbol", "F0B3", "≥"),
        ("Symbol", "F0B1", "±"),
        ("Symbol", "F0B4", "×"),
        ("Wingdings", "F0FE", "☑"),
        ("Wingdings", "F0A8", "☐"),
        ("Wingdings", "F04A", "\u{fffd}"),
        ("Outra Fonte", "F0B3", "\u{fffd}"),
    ];
    for (fonte, codigo, sinal) in casos {
        let mut pacote = Pacote::abrir(NUMERACAO).unwrap();
        let documento = format!(
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>n</w:t><w:sym w:font="{fonte}" w:char="{codigo}"/></w:r></w:p></w:body></w:document>"#
        );
        pacote.por("word/document.xml", documento.into_bytes());
        let lido = leitura::ler(&pacote).unwrap();
        assert_eq!(
            linhas(&lido, Versao::Aceita)[0].texto,
            format!("n{sinal}"),
            "{fonte} {codigo}"
        );
    }
}
