use super::*;
use chrono::{Duration, NaiveDate};
use lopdf::{dictionary, Document, Object, Stream};
use std::fs;
use std::process::Command;
use zylos_juridico::limites_pje::Limites;
use zylos_juridico::recibo_pje::ErroRecibo;

const CERTO: &str = "1234567-48.2024.8.08.0024";

fn tem_pdftotext() -> bool {
    Command::new("pdftotext")
        .arg("-v")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn pdf(linhas: &[&str]) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let fonte = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let mut conteudo = String::from("BT /F1 12 Tf 14 TL 72 720 Td ");
    for linha in linhas {
        conteudo.push_str(&format!("({linha}) Tj T* "));
    }
    conteudo.push_str("ET");
    let conteudo = doc.add_object(Stream::new(dictionary! {}, conteudo.into_bytes()));
    let paginas = doc.new_object_id();
    let pagina = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => paginas,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => conteudo,
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } },
    });
    doc.set_object(
        paginas,
        dictionary! {
            "Type" => "Pages",
            "Kids" => vec![Object::from(pagina)],
            "Count" => 1,
        },
    );
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => paginas });
    doc.trailer.set("Root", catalogo);
    let mut bytes: Vec<u8> = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

fn dados() -> Dados {
    Dados {
        numero: CERTO.to_string(),
        grau: 1,
        representado: "MARIA EXEMPLO DA SILVA".to_string(),
        partes: vec!["EMPRESA FICTICIA LTDA".to_string()],
        prazo: None,
        sem_prazo: true,
        procuracao_nos_autos: true,
        gratuidade: false,
    }
}

fn erro<T>(r: Result<T>) -> Option<String> {
    r.err().map(|e| e.to_string())
}

fn guarda() -> (tempfile::TempDir, Guarda) {
    let dir = tempfile::tempdir().unwrap();
    let g = Guarda::novo(dir.path(), "advogado");
    (dir, g)
}

fn criar_ok(g: &Guarda) -> Protocolo {
    g.criar("advogado", dados()).unwrap()
}

fn confirmar(g: &Guarda) {
    g.confirmar_limites("advogado", Limites::tjes()).unwrap();
}

fn peticao() -> Vec<u8> {
    pdf(&[
        "PODER JUDICIARIO - 1a VARA CIVEL",
        &format!("Processo: {CERTO}"),
        "MARIA EXEMPLO DA SILVA",
        "EMPRESA FICTICIA LTDA",
        "MANIFESTACAO",
        "A parte vem respeitosamente apresentar manifestacao nos autos.",
        "Pede deferimento.",
    ])
}

fn juntar_pdf(
    g: &Guarda,
    id: &str,
    papel: Papel,
    tipo: &str,
    descricao: &str,
    nome: &str,
    bytes: Vec<u8>,
) -> Protocolo {
    g.juntar(
        id,
        "advogado",
        Novo {
            papel,
            tipo_documento: tipo.to_string(),
            descricao: descricao.to_string(),
            nome: nome.to_string(),
            bytes,
        },
    )
    .unwrap()
}

fn juntar_mp3(g: &Guarda, id: &str, descricao: &str) -> Protocolo {
    g.juntar(
        id,
        "advogado",
        Novo {
            papel: Papel::Anexo,
            tipo_documento: "audio".to_string(),
            descricao: descricao.to_string(),
            nome: "gravacao.mp3".to_string(),
            bytes: vec![1, 2, 3, 4],
        },
    )
    .unwrap()
}

fn hoje() -> NaiveDate {
    chrono::Local::now().date_naive()
}

#[test]
fn numero_invalido_e_recusado() {
    let (_dir, g) = guarda();
    let mut d = dados();
    d.numero = "123".to_string();
    assert!(erro(g.criar("advogado", d)).is_some());
}

#[test]
fn grau_3_e_recusado() {
    let (_dir, g) = guarda();
    let mut d = dados();
    d.grau = 3;
    assert!(erro(g.criar("advogado", d)).is_some());
}

#[test]
fn representado_vazio_e_recusado() {
    let (_dir, g) = guarda();
    let mut d = dados();
    d.representado = "   ".to_string();
    assert!(erro(g.criar("advogado", d)).is_some());
}

#[test]
fn dois_tenants_nao_se_veem() {
    let dir = tempfile::tempdir().unwrap();
    let a = Guarda::novo(dir.path(), "tenant_a");
    let b = Guarda::novo(dir.path(), "tenant_b");
    let p = a.criar("advogado", dados()).unwrap();
    assert_eq!(a.listar().unwrap().len(), 1);
    assert!(b.listar().unwrap().is_empty());
    assert!(erro(b.abrir(&p.id)).is_some());
}

#[test]
fn tenant_com_pontos_fica_dentro_da_casa() {
    let dir = tempfile::tempdir().unwrap();
    let g = Guarda::novo(dir.path(), "../x");
    let p = g.criar("advogado", dados()).unwrap();
    let pasta = dir.path().join("protocolos").join("x.2e2e2f78");
    assert!(pasta.join(&p.id).join("protocolo.json").exists());
    assert!(!dir.path().join("x").exists());
    assert!(!dir.path().join("protocolos").join("..").join("x").exists());
    assert_eq!(g.listar().unwrap().len(), 1);
}

#[test]
fn id_com_pontos_e_recusado() {
    let (_dir, g) = guarda();
    assert!(erro(g.abrir("../a")).is_some());
}

#[test]
fn id_inexistente_e_recusado() {
    let (_dir, g) = guarda();
    assert!(erro(g.abrir("0123456789ab")).is_some());
}

#[test]
fn extensao_exe_e_recusada_com_a_lista() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let e = erro(g.juntar(
        &p.id,
        "advogado",
        Novo {
            papel: Papel::Anexo,
            tipo_documento: "anexo".to_string(),
            descricao: "arquivo".to_string(),
            nome: "virus.exe".to_string(),
            bytes: vec![1],
        },
    ));
    let e = e.unwrap();
    assert!(e.contains("pdf"), "{e}");
    assert!(e.contains("mp3"), "{e}");
}

#[test]
fn audio_acima_do_limite_e_recusado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let limite = g.limites().unwrap().limites.audio.bytes;
    let bytes = vec![0u8; (limite + 1) as usize];
    let e = erro(g.juntar(
        &p.id,
        "advogado",
        Novo {
            papel: Papel::Anexo,
            tipo_documento: "audio".to_string(),
            descricao: "gravacao".to_string(),
            nome: "gravacao.mp3".to_string(),
            bytes,
        },
    ));
    assert!(e.is_some());
}

#[test]
fn nomes_das_partes_numerados_e_sem_acento() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_pdf(
        &g,
        &p.id,
        Papel::Peticao,
        "manifestacao",
        "manifestação",
        "manifestacao.pdf",
        peticao(),
    );
    let p = juntar_pdf(
        &g,
        &p.id,
        Papel::Anexo,
        "procuracao",
        "doc 1 procuracao",
        "procuracao.pdf",
        pdf(&["PROCURACAO", "MARIA EXEMPLO DA SILVA"]),
    );
    let nomes: Vec<&str> = p
        .arquivos
        .iter()
        .flat_map(|a| a.partes.iter().map(|parte| parte.nome.as_str()))
        .collect();
    assert!(nomes.contains(&"01_manifestacao.pdf"), "{nomes:?}");
    assert!(nomes.contains(&"02_doc_1_procuracao.pdf"), "{nomes:?}");
}

#[test]
fn reordenar_renomeia_os_arquivos_em_prontos() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_mp3(&g, &p.id, "primeiro");
    let p = juntar_mp3(&g, &p.id, "segundo");
    let ids: Vec<u32> = p.arquivos.iter().map(|a| a.id).collect();
    let p = g.reordenar(&p.id, "advogado", &[ids[1], ids[0]]).unwrap();
    let nomes: Vec<&str> = p
        .arquivos
        .iter()
        .flat_map(|a| a.partes.iter().map(|parte| parte.nome.as_str()))
        .collect();
    assert!(nomes.contains(&"01_segundo.mp3"), "{nomes:?}");
    assert!(nomes.contains(&"02_primeiro.mp3"), "{nomes:?}");
    let pasta = g.pasta_pronta(&p.id).unwrap();
    assert!(pasta.join("01_segundo.mp3").exists());
    assert!(pasta.join("02_primeiro.mp3").exists());
}

#[test]
fn segunda_peticao_e_recusada() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let _ = juntar_pdf(
        &g,
        &p.id,
        Papel::Peticao,
        "manifestacao",
        "manifestacao",
        "manifestacao.pdf",
        peticao(),
    );
    let e = erro(g.juntar(
        &p.id,
        "advogado",
        Novo {
            papel: Papel::Peticao,
            tipo_documento: "manifestacao".to_string(),
            descricao: "outra".to_string(),
            nome: "outra.pdf".to_string(),
            bytes: peticao(),
        },
    ));
    assert!(e.is_some());
}

#[test]
fn mudar_arquivo_de_prontos_por_fora_derruba_a_conferencia() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_pdf(
        &g,
        &p.id,
        Papel::Peticao,
        "manifestacao",
        "manifestacao",
        "manifestacao.pdf",
        peticao(),
    );
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    assert!(p.conferencia_vale());
    let pasta = g.pasta_pronta(&p.id).unwrap();
    let nome = p.arquivos[0].partes[0].nome.clone();
    fs::write(pasta.join(&nome), b"mudou por fora").unwrap();
    let aberta = g.abrir(&p.id).unwrap();
    assert!(!aberta.conferencia_vale());
}

#[test]
fn apagar_arquivo_de_prontos_por_fora_derruba_a_conferencia() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_pdf(
        &g,
        &p.id,
        Papel::Peticao,
        "manifestacao",
        "manifestacao",
        "manifestacao.pdf",
        peticao(),
    );
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    assert!(p.conferencia_vale());
    let pasta = g.pasta_pronta(&p.id).unwrap();
    let nome = p.arquivos[0].partes[0].nome.clone();
    fs::remove_file(pasta.join(&nome)).unwrap();
    let aberta = g.abrir(&p.id).unwrap();
    assert!(!aberta.conferencia_vale());
}

#[test]
fn mudar_dados_depois_de_conferido_volta_a_preparando() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    assert_eq!(p.situacao, Situacao::Conferido);
    let mut d = dados();
    d.representado = "JOAO EXEMPLO".to_string();
    let p = g.mudar_dados(&p.id, "advogado", d).unwrap();
    assert_eq!(p.situacao, Situacao::Preparando);
    assert!(p.conferido.is_none());
}

#[test]
fn marcar_conferido_sem_limites_confirmados_e_recusado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    assert!(erro(g.marcar_conferido(&p.id, "advogado", None, hoje())).is_some());
}

#[test]
fn achado_que_impede_sem_motivo_e_recusado_e_com_motivo_passa() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    assert!(erro(g.marcar_conferido(&p.id, "advogado", None, hoje())).is_some());
    let p = g
        .marcar_conferido(
            &p.id,
            "advogado",
            Some("sem peticao, mas conferido".to_string()),
            hoje(),
        )
        .unwrap();
    assert_eq!(p.situacao, Situacao::Conferido);
    assert_eq!(
        p.conferido.as_ref().and_then(|c| c.motivo.clone()),
        Some("sem peticao, mas conferido".to_string())
    );
}

#[test]
fn enviei_sem_conferencia_e_recusado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    assert!(erro(g.enviei(&p.id, "advogado")).is_some());
}

#[test]
fn depois_de_enviei_nada_pode_mudar() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    assert_eq!(p.situacao, Situacao::NaoConfirmado);
    assert!(erro(g.mudar_dados(&p.id, "advogado", dados())).is_some());
    assert!(erro(g.juntar(
        &p.id,
        "advogado",
        Novo {
            papel: Papel::Anexo,
            tipo_documento: "audio".to_string(),
            descricao: "gravacao".to_string(),
            nome: "gravacao.mp3".to_string(),
            bytes: vec![1],
        },
    ))
    .is_some());
    assert!(erro(g.retirar(&p.id, "advogado", 1)).is_some());
    assert!(erro(g.reordenar(&p.id, "advogado", &[])).is_some());
}

#[test]
fn recibo_ilegivel_guarda_o_arquivo_e_continua_nao_confirmado() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    let r = g
        .recibo(&p.id, "advogado", &pdf(&["texto qualquer"]))
        .unwrap();
    assert!(matches!(r, Err(ErroRecibo::NaoEProtocolo)), "{r:?}");
    let aberta = g.abrir(&p.id).unwrap();
    assert_eq!(aberta.situacao, Situacao::NaoConfirmado);
    assert!(aberta.recibo.is_some());
    let pasta = g.pasta_pronta(&p.id).unwrap();
    assert!(pasta.parent().unwrap().join("recibo.pdf").exists());
}

#[test]
fn recibo_certo_vira_protocolado() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    let quando = chrono::Local::now() + Duration::minutes(1);
    let bytes = pdf(&[
        "Comprovante de protocolo",
        &format!("Processo: {CERTO}"),
        &format!("Data do protocolo: {}", quando.format("%d/%m/%Y %H:%M")),
    ]);
    let r = g.recibo(&p.id, "advogado", &bytes).unwrap();
    let p = r.unwrap();
    assert_eq!(p.situacao, Situacao::Protocolado);
    assert!(p.recibo.as_ref().and_then(|r| r.lido.as_ref()).is_some());
}

#[test]
fn recibo_anterior_a_conferencia_e_recusado() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    let quando = chrono::Local::now() - Duration::days(365);
    let bytes = pdf(&[
        "Comprovante de protocolo",
        &format!("Processo: {CERTO}"),
        &format!("Data do protocolo: {}", quando.format("%d/%m/%Y %H:%M")),
    ]);
    let r = g.recibo(&p.id, "advogado", &bytes).unwrap();
    assert!(matches!(r, Err(ErroRecibo::Anterior { .. })));
    let aberta = g.abrir(&p.id).unwrap();
    assert_eq!(aberta.situacao, Situacao::NaoConfirmado);
}

#[test]
fn esta_la_e_protocolar_de_novo_so_de_nao_confirmado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    assert!(erro(g.esta_la(&p.id, "advogado", "vi no processo")).is_some());
    assert!(erro(g.protocolar_de_novo(&p.id, "advogado")).is_some());
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    let p = g.esta_la(&p.id, "advogado", "vi no processo").unwrap();
    assert_eq!(p.situacao, Situacao::Protocolado);
    assert!(p
        .historico
        .iter()
        .any(|e| e.o_que.contains("vi no processo")));
}

#[test]
fn esta_la_com_observacao_vazia_e_recusada() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    assert!(erro(g.esta_la(&p.id, "advogado", "   ")).is_some());
}

#[test]
fn protocolar_de_novo_apaga_o_recibo_guardado() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    let _ = g
        .recibo(&p.id, "advogado", &pdf(&["texto qualquer"]))
        .unwrap();
    let aberta = g.abrir(&p.id).unwrap();
    assert!(aberta.recibo.is_some());
    let p = g.protocolar_de_novo(&p.id, "advogado").unwrap();
    assert_eq!(p.situacao, Situacao::Preparando);
    assert!(p.recibo.is_none());
    assert!(p.conferido.is_none());
    assert!(p.historico.iter().any(|e| e.o_que == "protocolar de novo"));
}

#[test]
fn caminho_da_parte_recusa_nome_com_pontos() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    assert!(erro(g.caminho_da_parte(&p.id, "../protocolo.json")).is_some());
}

#[test]
fn marcar_conferido_recusa_quando_arquivo_mudou_por_fora() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_pdf(
        &g,
        &p.id,
        Papel::Peticao,
        "manifestacao",
        "manifestacao",
        "manifestacao.pdf",
        peticao(),
    );
    confirmar(&g);
    let pasta = g.pasta_pronta(&p.id).unwrap();
    let nome = p.arquivos[0].partes[0].nome.clone();
    fs::write(pasta.join(&nome), b"mudou por fora").unwrap();
    assert!(
        erro(g.marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje()))
            .is_some()
    );
}

#[test]
fn achados_devolve_result() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let achados = g.achados(&p, hoje()).unwrap();
    assert!(!achados.is_empty());
}

#[test]
fn limites_padrao_e_confirmacao() {
    let (_dir, g) = guarda();
    let uso = g.limites().unwrap();
    assert!(uso.conferido_por.is_none());
    let uso = g.confirmar_limites("advogado", Limites::tjes()).unwrap();
    assert_eq!(uso.conferido_por.as_deref(), Some("advogado"));
    assert!(g.limites().unwrap().conferido_por.is_some());
}

#[test]
fn pasta_pronta_devolve_a_pasta() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let pasta = g.pasta_pronta(&p.id).unwrap();
    assert!(pasta.ends_with("prontos"));
    assert!(pasta.exists());
}

#[test]
fn caminho_da_parte_aceita_nome_conhecido() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_mp3(&g, &p.id, "gravacao");
    let nome = p.arquivos[0].partes[0].nome.clone();
    let caminho = g.caminho_da_parte(&p.id, &nome).unwrap();
    assert!(caminho.ends_with(&nome));
    assert!(caminho.exists());
}

#[test]
fn retirar_remove_o_arquivo() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_mp3(&g, &p.id, "gravacao");
    let id_arquivo = p.arquivos[0].id;
    let p = g.retirar(&p.id, "advogado", id_arquivo).unwrap();
    assert!(p.arquivos.is_empty());
    assert_eq!(p.situacao, Situacao::Preparando);
}

#[test]
fn listar_ordena_do_mais_novo_para_o_mais_velho() {
    let (_dir, g) = guarda();
    let a = criar_ok(&g);
    let b = criar_ok(&g);
    let lista = g.listar().unwrap();
    assert_eq!(lista.len(), 2);
    assert_eq!(lista[0].id, b.id);
    assert_eq!(lista[1].id, a.id);
}

#[test]
fn pdf_gera_bytes_validos() {
    let bytes = pdf(&["linha de teste"]);
    assert!(!bytes.is_empty());
    assert!(bytes.starts_with(b"%PDF"));
}

#[test]
fn juntar_mp3_sem_pdftotext_funciona() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_mp3(&g, &p.id, "gravacao");
    assert_eq!(p.arquivos.len(), 1);
    assert_eq!(p.arquivos[0].partes.len(), 1);
    assert_eq!(p.arquivos[0].partes[0].paginas, None);
}

#[test]
fn abrir_inexistente_e_recusado() {
    let (_dir, g) = guarda();
    assert!(erro(g.abrir("ffffffffffff")).is_some());
}

#[test]
fn mudar_dados_invalido_e_recusado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let mut d = dados();
    d.grau = 9;
    assert!(erro(g.mudar_dados(&p.id, "advogado", d)).is_some());
}

#[test]
fn reordenar_com_ids_errados_e_recusado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_mp3(&g, &p.id, "gravacao");
    assert!(erro(g.reordenar(&p.id, "advogado", &[999])).is_some());
}

#[test]
fn reordenar_com_peticao_fora_da_primeira_e_recusado() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    let p = juntar_pdf(
        &g,
        &p.id,
        Papel::Peticao,
        "manifestacao",
        "manifestacao",
        "manifestacao.pdf",
        peticao(),
    );
    let p = juntar_mp3(&g, &p.id, "gravacao");
    let ids: Vec<u32> = p.arquivos.iter().map(|a| a.id).collect();
    assert!(erro(g.reordenar(&p.id, "advogado", &[ids[1], ids[0]])).is_some());
}

#[test]
fn confirmar_limites_fora_da_faixa_e_recusado() {
    let (_dir, g) = guarda();
    let mut limites = Limites::tjes();
    limites.audio.bytes = 10;
    assert!(erro(g.confirmar_limites("advogado", limites)).is_some());
}

#[test]
fn recibo_sem_envio_e_recusado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    assert!(erro(g.recibo(&p.id, "advogado", b"bytes")).is_some());
}

#[test]
fn esta_la_depois_de_recibo_certo_e_recusado() {
    if !tem_pdftotext() {
        eprintln!("sem pdftotext; teste pulado");
        return;
    }
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    let quando = chrono::Local::now() + Duration::minutes(1);
    let bytes = pdf(&[
        "Comprovante de protocolo",
        &format!("Processo: {CERTO}"),
        &format!("Data do protocolo: {}", quando.format("%d/%m/%Y %H:%M")),
    ]);
    let r = g.recibo(&p.id, "advogado", &bytes).unwrap().unwrap();
    assert_eq!(r.situacao, Situacao::Protocolado);
    assert!(erro(g.esta_la(&p.id, "advogado", "vi")).is_some());
}

#[test]
fn protocolar_de_novo_depois_de_protocolado_e_recusado() {
    let (_dir, g) = guarda();
    let p = criar_ok(&g);
    confirmar(&g);
    let p = g
        .marcar_conferido(&p.id, "advogado", Some("conferido".to_string()), hoje())
        .unwrap();
    let p = g.enviei(&p.id, "advogado").unwrap();
    let p = g.esta_la(&p.id, "advogado", "vi no processo").unwrap();
    assert_eq!(p.situacao, Situacao::Protocolado);
    assert!(erro(g.protocolar_de_novo(&p.id, "advogado")).is_some());
}

#[test]
fn troca_que_falha_no_meio_volta_atras() {
    let dir = tempfile::tempdir().unwrap();
    let c = |n: &str| dir.path().join(n);
    fs::write(c("a"), b"a").unwrap();
    let r = mover_todos(&[(c("a"), c("b")), (c("nao_existe"), c("d"))]);
    assert!(r.is_err());
    assert!(c("a").exists() && !c("b").exists());
}
