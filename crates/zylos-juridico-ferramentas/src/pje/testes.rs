//! O caminho inteiro da ferramenta contra um tribunal simulado, com dados inventados.

use super::cliente::simulado::Simulado;
use super::*;
use zylos_egress::anonimizar::Anonimizador;
use zylos_ferramentas::http::Segredos;

const NUMERO: &str = "0000001-75.2026.8.08.0001";

/// Um PDF de verdade, com uma linha de texto por página.
fn pdf(paginas: &[&str]) -> Vec<u8> {
    let filhos: String = (0..paginas.len())
        .map(|i| format!("{} 0 R ", 4 + 2 * i))
        .collect();
    let mut objetos = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!(
            "<< /Type /Pages /Kids [{filhos}] /Count {} >>",
            paginas.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    for (i, texto) in paginas.iter().enumerate() {
        objetos.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            5 + 2 * i
        ));
        let corpo = format!("BT /F1 12 Tf 72 720 Td ({texto}) Tj ET");
        objetos.push(format!(
            "<< /Length {} >>\nstream\n{corpo}\nendstream",
            corpo.len()
        ));
    }
    let mut saida = String::from("%PDF-1.4\n");
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", objetos.len() + 1);
    for (i, o) in objetos.iter().enumerate() {
        xref.push_str(&format!("{:010} 00000 n \n", saida.len()));
        saida.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
    }
    let inicio = saida.len();
    saida.push_str(&format!(
        "{xref}trailer << /Size {} /Root 1 0 R >>\nstartxref\n{inicio}\n%%EOF\n",
        objetos.len() + 1
    ));
    saida.into_bytes()
}

fn doc(id: &str, descricao: &str, conteudo: Option<&[u8]>) -> String {
    use base64::Engine;
    let dentro = conteudo.map_or(String::new(), |c| {
        let b64 = base64::engine::general_purpose::STANDARD.encode(c);
        format!("<conteudo>{b64}</conteudo>")
    });
    format!(
        r#"<documento idDocumento="{id}" descricao="{descricao}" dataHora="20260305103000" mimetype="application/pdf">{dentro}</documento>"#
    )
}

fn resposta(sigilo: &str, documentos: &str) -> (u16, &'static str, Vec<u8>) {
    let xml = format!(
        r#"<e:Envelope xmlns:e="x"><e:Body><consultarProcessoResposta><sucesso>true</sucesso><processo><dadosBasicos numero="00000017520268080001" {sigilo}><polo polo="AT"><parte><pessoa nome="FULANA DE EXEMPLO"/><advogado nome="Beltrana Exemplo" inscricao="ES99999"/></parte></polo><polo polo="PA"><parte><pessoa nome="Cicrano Exemplo"/></parte></polo><orgaoJulgador nomeOrgao="1ª Vara de Exemplo"/></dadosBasicos><movimento dataHora="20260306090000"><movimentoNacional codigoNacional="51"/><complemento>Conclusos</complemento></movimento>{documentos}</processo></consultarProcessoResposta></e:Body></e:Envelope>"#
    );
    (200, "text/xml", xml.into_bytes())
}

const PUBLICO: &str = r#"nivelSigilo="0""#;
const SIGILOSO: &str = r#"nivelSigilo="1""#;

struct Bancada {
    casa: tempfile::TempDir,
    tribunal: Simulado,
    ferramenta: Pje,
    ctx: Contexto,
}

async fn bancada(respostas: Vec<(u16, &'static str, Vec<u8>)>) -> Bancada {
    let casa = tempfile::tempdir().unwrap();
    let tribunal = Simulado::novo(respostas).await;
    Bancada {
        ferramenta: Pje {
            casa: casa.path().into(),
            simulado: Some(tribunal.url()),
        },
        ctx: Contexto {
            segredos: Segredos::de_pares(&[
                ("PJE_CPF", "123.456.789-01"),
                ("PJE_SENHA", "segredo-123"),
            ]),
            ..Default::default()
        },
        casa,
        tribunal,
    }
}

impl Bancada {
    async fn ler(&self) -> Result<String, String> {
        self.ferramenta
            .executar(json!({ "numero": NUMERO }), &self.ctx)
            .await
            .map(|s| match s.partes.as_slice() {
                [zylos_pensar::conversa::Parte::Texto { texto, .. }] => texto.clone(),
                outra => panic!("{outra:?}"),
            })
            .map_err(|e| e.to_string())
    }

    fn autos(&self, achar: Option<&str>) -> Result<String> {
        autos(self.casa.path(), "local", NUMERO, achar)
    }

    fn estado(&self) -> Estado {
        Estado::novo(self.casa.path(), "local")
    }
}

#[tokio::test]
async fn consultar_de_novo_so_traz_o_documento_novo_com_a_pagina_certa() {
    let inicial = pdf(&["primeira folha", "segunda folha", "a multa contratual"]);
    let nova = pdf(&["contestacao da multa"]);
    let lista1 = doc("1001", "Petição inicial", None);
    let lista2 = format!("{lista1}{}", doc("1002", "Contestação", None));
    // O 1003 é o mesmo arquivo do 1001 com outro id.
    let lista3 = format!("{lista2}{}", doc("1003", "Cópia", None));
    let b = bancada(vec![
        resposta(PUBLICO, &lista1),
        resposta(PUBLICO, &doc("1001", "Petição inicial", Some(&inicial))),
        resposta(PUBLICO, &lista2),
        resposta(PUBLICO, &doc("1002", "Contestação", Some(&nova))),
        resposta(PUBLICO, &lista3),
        resposta(PUBLICO, &doc("1003", "Cópia", Some(&inicial))),
        resposta(PUBLICO, &lista3),
    ])
    .await;
    let t = b.ler().await.unwrap();
    assert!(t.contains("1 novo(s), 0 que já"), "{t}");
    assert!(t.contains("Autor: FULANA DE EXEMPLO"), "{t}");
    assert!(t.contains("2026-03-06 51: Conclusos"), "{t}");
    let t = b.ler().await.unwrap();
    assert!(t.contains("1 novo(s), 1 que já"), "{t}");
    assert!(t.contains("novo 1002: Contestação"), "{t}");
    let t = b.ler().await.unwrap();
    assert!(t.contains("0 novo(s), 3 que já"), "{t}");
    let t = b.ler().await.unwrap();
    assert!(t.contains("0 novo(s), 3 que já"), "{t}");
    assert_eq!(b.tribunal.pedidos().len(), 7);

    let t = b.autos(Some("MULTA")).unwrap();
    assert!(
        t.contains("documento 1g-1001 (Petição inicial), página 3, linha"),
        "{t}"
    );
    assert!(
        t.contains("documento 1g-1002 (Contestação), página 1, linha"),
        "{t}"
    );
    assert_eq!(t.matches("documento 1g-").count(), 2, "{t}");
    let t = b.autos(None).unwrap();
    assert!(
        t.contains("1g-1001 | Petição inicial | 2026-03-05 | 3 página(s) | 0 sem texto"),
        "{t}"
    );
    assert!(t.contains("mesmo conteúdo: 1003"), "{t}");
}

/// O pdftotext podia não estar instalado na primeira leitura.
#[tokio::test]
async fn pdf_que_ficou_sem_paginas_e_relido_do_disco() {
    let lista = doc("1001", "Petição", None);
    let b = bancada(vec![
        resposta(PUBLICO, &lista),
        resposta(
            PUBLICO,
            &doc("1001", "Petição", Some(&pdf(&["a multa contratual"]))),
        ),
        resposta(PUBLICO, &lista),
    ])
    .await;
    b.ler().await.unwrap();
    let numero = numero20(&conferir_numero(NUMERO).unwrap());
    let pasta = b.estado().pasta_do_processo(&numero).join("1g");
    let indice = pasta.join("indice.json");
    let mut v: Value = serde_json::from_slice(&std::fs::read(&indice).unwrap()).unwrap();
    v["entradas"][0]["paginas"] = json!(0);
    std::fs::write(&indice, v.to_string()).unwrap();
    std::fs::write(pasta.join("1001.paginas.json"), "[]").unwrap();
    assert!(b.autos(Some("multa")).unwrap().contains("ATENÇÃO: 1"));

    b.ler().await.unwrap();
    let t = b.autos(Some("multa")).unwrap();
    assert!(t.contains("documento 1g-1001 (Petição), página 1"), "{t}");
    assert!(!t.contains("ATENÇÃO"), "{t}");
    assert_eq!(b.tribunal.pedidos().len(), 3);
}

#[test]
fn sem_o_pdftotext_o_aviso_diz_o_que_instalar() {
    assert!(aviso_do_leitor(false).contains("pdftotext (poppler)"));
    assert_eq!(aviso_do_leitor(true), "");
}

#[tokio::test]
async fn intimacao_e_documento_sigiloso_nao_sao_pedidos() {
    let sigiloso = r#"<documento idDocumento="3" descricao="Laudo" nivelSigilo="2"/>"#;
    let lista = format!(
        "{}{sigiloso}{}",
        doc("2", "Intimação eletrônica", None),
        doc("../x", "Ata", None)
    );
    let b = bancada(vec![resposta(PUBLICO, &lista)]).await;
    let t = b.ler().await.unwrap();
    assert!(t.contains("não baixado 2: pode ser intimação"), "{t}");
    assert!(t.contains("não baixado 3: sigiloso"), "{t}");
    assert!(t.contains("não baixado ../x: identificador"), "{t}");
    assert_eq!(b.tribunal.pedidos().len(), 1);
}

#[tokio::test]
async fn documento_vazio_nao_prende_a_fila() {
    let lista: String = (1..=21).map(|i| doc(&i.to_string(), "Ata", None)).collect();
    let mut respostas = vec![resposta(PUBLICO, &lista)];
    respostas.extend((1..=20).map(|i| resposta(PUBLICO, &doc(&i.to_string(), "Ata", None))));
    respostas.push(resposta(PUBLICO, &lista));
    respostas.push(resposta(PUBLICO, &doc("21", "Ata", Some(b"%PDF-ruim"))));
    let b = bancada(respostas).await;
    let t = b.ler().await.unwrap();
    assert!(t.contains("Faltam 1 documento(s)"), "{t}");
    // Na segunda, o 21 vai primeiro; o tribunal simulado acaba no pedido seguinte.
    let erro = b.ler().await.unwrap_err();
    assert!(erro.contains("1 já entraram"), "{erro}");
    let t = b.autos(None).unwrap();
    assert!(t.contains("1g-21 | Ata"), "{t}");
    assert!(t.contains("ATENÇÃO: 1 página"), "{t}");
}

#[tokio::test]
async fn sigiloso_so_com_liberacao_e_revogar_fecha_de_novo() {
    for nivel in [SIGILOSO, ""] {
        let b = bancada(vec![resposta(nivel, ""), resposta(nivel, "")]).await;
        let erro = b.ler().await.unwrap_err();
        assert!(erro.contains("Tokens e cofre"), "{erro}");
        assert!(!erro.contains("FULANA"), "{erro}");
        assert!(b.autos(None).is_err());
        let numero = numero20(&conferir_numero(NUMERO).unwrap());
        assert!(!b.estado().pasta_do_processo(&numero).exists());

        b.estado()
            .liberar(NUMERO, "ana", "causa do cliente")
            .unwrap();
        let t = b.ler().await.unwrap();
        assert!(t.starts_with("Processo em segredo de justiça."), "{t}");
        assert!(b.autos(None).is_ok());
        b.estado().revogar(NUMERO, "ana").unwrap();
        assert!(b.autos(None).is_err());
    }
}

#[tokio::test]
async fn processo_que_virou_sigiloso_fecha_o_que_ja_estava_guardado() {
    let b = bancada(vec![resposta(PUBLICO, ""), resposta(SIGILOSO, "")]).await;
    b.ler().await.unwrap();
    assert!(b.autos(None).is_ok());
    assert!(b.ler().await.is_err());
    assert!(b.autos(None).is_err());
}

#[tokio::test]
async fn o_modelo_recebe_o_sigiloso_sem_os_nomes() {
    let peca = pdf(&["a autora Fulana de Exemplo pede"]);
    let b = bancada(vec![
        resposta(SIGILOSO, &doc("1", "Inicial", None)),
        resposta(SIGILOSO, &doc("1", "Inicial", Some(&peca))),
    ])
    .await;
    b.estado().liberar(NUMERO, "ana", "causa").unwrap();
    for t in [
        b.ler().await.unwrap(),
        b.autos(None).unwrap(),
        b.autos(Some("autora")).unwrap(),
    ] {
        let mut a = Anonimizador::novo();
        assert!(a.observar(&t));
        let m = a.mascarar(&t);
        for nome in ["FULANA", "Fulana", "Beltrana", "Cicrano", "0000001-75"] {
            assert!(!m.contains(nome), "{nome}: {m}");
        }
    }
}

#[tokio::test]
async fn sem_senha_no_cofre_nada_sai() {
    let mut b = bancada(vec![]).await;
    b.ctx.segredos = Segredos::de_pares(&[("PJE_CPF", "12345678901")]);
    let erro = b.ler().await.unwrap_err();
    assert!(erro.contains("PJE_SENHA"), "{erro}");
    assert!(b.tribunal.pedidos().is_empty());
}

#[tokio::test]
async fn numero_e_grau_errados_sao_recusados() {
    let b = bancada(vec![]).await;
    for args in [
        json!({}),
        json!({"numero": "0000001-76.2026.8.08.0001"}),
        json!({"numero": NUMERO, "grau": 3}),
    ] {
        let r = b.ferramenta.executar(args, &b.ctx).await;
        assert!(matches!(r, Err(ErroFerramenta::ArgumentosInvalidos(_))));
    }
}

/// F92.2 e F92.3: o que o tribunal lista e o bot não leu aparece no fim da resposta, venha o
/// motivo de onde vier; o que foi entregue sai do rastro, não do que o modelo diz.
#[tokio::test]
async fn pecas_nao_lidas_e_roteiro_acompanham_a_resposta() {
    let inicial = pdf(&["o autor pede a rescisao do contrato"]);
    let defesa = pdf(&["a re nega o atraso na entrega"]);
    let imagem = pdf(&[""]);
    let lista: String = [
        ("1002", "Contestação"),
        ("1001", "Petição inicial"),
        ("1003", "Laudo"),
        ("1004", "Intimação eletrônica"),
        ("1005", "Cópia da inicial"),
    ]
    .map(|(id, nome)| doc(id, nome, None))
    .concat();
    let b = bancada(vec![
        resposta(PUBLICO, &lista),
        resposta(PUBLICO, &doc("1002", "Contestação", Some(&defesa))),
        resposta(PUBLICO, &doc("1001", "Petição inicial", Some(&inicial))),
        resposta(PUBLICO, &doc("1003", "Laudo", Some(&imagem))),
        resposta(PUBLICO, &doc("1005", "Cópia da inicial", Some(&inicial))),
    ])
    .await;
    b.ler().await.unwrap();
    let autos = crate::caso::Autos::novo(b.casa.path().into());
    let chamar = |a: Value| {
        let mut a = a;
        a["processo"] = json!(NUMERO);
        autos.executar(a, &b.ctx)
    };
    let rastro = |s: &Saida| s.dados.as_ref().unwrap()["rastro"].clone();
    let texto = |s: &Saida| match s.partes.as_slice() {
        [zylos_pensar::conversa::Parte::Texto { texto, .. }] => texto.clone(),
        outra => panic!("{outra:?}"),
    };

    let lida = chamar(json!({"peca": "1g-1002"})).await.unwrap();
    assert!(
        texto(&lida).contains("a re nega o atraso"),
        "{}",
        texto(&lida)
    );
    let erro = chamar(json!({"peca": "1g-1003"})).await.unwrap_err();
    assert!(erro.to_string().contains("sem texto legível"), "{erro}");
    for parte in [json!(0), json!(-1), json!("dois")] {
        let erro = chamar(json!({"peca": "1g-1002", "parte": parte})).await;
        assert!(matches!(erro, Err(ErroFerramenta::ArgumentosInvalidos(_))));
    }
    let erro = chamar(json!({"peca": "1g-1002", "parte": 2})).await;
    assert!(erro.unwrap_err().to_string().contains("tem 1 parte"));
    let erro = chamar(json!({"peca": "9"})).await.unwrap_err();
    assert!(erro.to_string().contains("1g-1001"), "{erro}");
    assert!(chamar(json!({"peca": "1g-1002", "achar": "x"}))
        .await
        .is_err());

    let resposta = "Li tudo. \"o autor pede a rescisao\" (1g-1001).";
    let fim = autos
        .ao_concluir(resposta, &[rastro(&lida)], &b.ctx)
        .await
        .unwrap();
    assert!(
        fim.contains(
            "4 ao todo, 1 citada(s) na resposta, 1 lida(s) sem nada a aproveitar, 2 não lida(s)"
        ),
        "{fim}"
    );
    assert!(
        fim.contains("1g-1003 (Laudo)") && fim.contains("sem texto legível"),
        "{fim}"
    );
    assert!(
        fim.contains("1g-1004 (Intimação eletrônica): não baixada: pode ser intimação"),
        "{fim}"
    );

    // A saída que o laço encurtou não vale como leitura.
    let mut cortada = rastro(&lida);
    cortada["cortada"] = json!(true);
    let fim = autos.ao_concluir("", &[cortada], &b.ctx).await.unwrap();
    assert!(
        fim.contains("1g-1002 (Contestação), pág. 1: não foi aberta"),
        "{fim}"
    );

    // Listar não é analisar; procurar rende só uma linha.
    let lista = chamar(json!({})).await.unwrap();
    assert_eq!(autos.ao_concluir("", &[rastro(&lista)], &b.ctx).await, None);
    let achou = chamar(json!({"achar": "atraso"})).await.unwrap();
    let fim = autos
        .ao_concluir("", &[rastro(&achou)], &b.ctx)
        .await
        .unwrap();
    assert!(
        fim.contains("Só procurei trechos") && fim.contains("4 de 4"),
        "{fim}"
    );

    let r = chamar(json!({"roteiro": [{"peca": "1g-1002", "motivo": "a versão da ré", "pagina": 1}, {"peca": "inventada"}]}))
        .await
        .unwrap();
    assert!(
        texto(&r).contains("RECUSADO: não há peça inventada"),
        "{}",
        texto(&r)
    );
    let fim = autos
        .ao_concluir("", &[rastro(&lida), rastro(&r)], &b.ctx)
        .await
        .unwrap();
    let onde = |t: &str| fim.find(t).unwrap_or_else(|| panic!("{t}: {fim}"));
    assert!(onde("(1g-1001") < onde("(1g-1002"), "{fim}");
    assert!(fim.contains("a versão da ré\n"), "{fim}");
    assert!(fim.contains("(1g-1004, 05/03/2026)"), "{fim}");
}

/// A capa vai junto do texto da peça sigilosa, para a máscara aprender os nomes.
#[tokio::test]
async fn peca_de_processo_sigiloso_leva_a_capa_e_respeita_a_revogacao() {
    let b = bancada(vec![
        resposta(SIGILOSO, &doc("1001", "Petição inicial", None)),
        resposta(
            SIGILOSO,
            &doc(
                "1001",
                "Petição inicial",
                Some(&pdf(&["fulana pede alimentos"])),
            ),
        ),
    ])
    .await;
    b.estado()
        .liberar(NUMERO, "ana", "causa do cliente")
        .unwrap();
    b.ler().await.unwrap();
    let autos = crate::caso::Autos::novo(b.casa.path().into());
    let a = json!({"processo": NUMERO, "peca": "1g-1001"});
    let s = autos.executar(a.clone(), &b.ctx).await.unwrap();
    let t = format!("{:?}", s.partes);
    assert!(
        t.contains("Processo em segredo de justiça.") && t.contains("Autor: FULANA DE EXEMPLO"),
        "{t}"
    );
    b.estado().revogar(NUMERO, "ana").unwrap();
    assert!(autos.executar(a, &b.ctx).await.is_err());
    let rastro = s.dados.unwrap()["rastro"].clone();
    let fim = autos.ao_concluir("", &[rastro], &b.ctx).await.unwrap();
    assert!(
        fim.contains("Não consegui conferir") && !fim.contains("1g-1001"),
        "{fim}"
    );
}
