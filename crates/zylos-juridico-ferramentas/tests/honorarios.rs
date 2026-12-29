//! Honorários pelo bot (F85.9): a prévia prende o que a pessoa aprova, tudo que mexe em fatura
//! pede aprovação, e o nome do cliente não vai para o modelo. Dados inventados.

use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Registro};
use zylos_pensar::conversa::Parte;

const CLIENTE: &str = "Padaria Fictícia";

fn montar() -> (tempfile::TempDir, Registro, Contexto) {
    let d = tempfile::tempdir().unwrap();
    let casa = d.path().to_string_lossy().into_owned();
    let mut registro = Registro::default();
    for f in zylos_juridico_ferramentas::do_ambiente(&move |v| {
        (v == "ZYLOS_DADOS").then(|| casa.clone())
    }) {
        registro.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "e".into(),
        bot: Some("secretaria".into()),
        ..Default::default()
    };
    (d, registro, ctx)
}

async fn chamar(r: &Registro, ctx: &Contexto, nome: &str, a: Value) -> Result<String, String> {
    let s = r.chamar(nome, a, ctx).await.map_err(|e| e.to_string())?;
    let textos = s.partes.iter().filter_map(|p| match p {
        Parte::Texto { texto } => Some(texto.as_str()),
        _ => None,
    });
    Ok(textos.collect())
}

#[tokio::test]
async fn da_hora_anotada_ao_pagamento() {
    let (_d, r, ctx) = montar();
    let fatura = |a: Value| chamar(&r, &ctx, "juridico.fatura", a);
    let ver = |a: Value| chamar(&r, &ctx, "juridico.honorarios", a);
    fatura(
        json!({"acao": "contrato", "titulo": "Cobrança", "cliente": CLIENTE,
        "hora": "R$ 300,00", "exito": "20%", "inicio": "2026-10-01"}),
    )
    .await
    .unwrap();
    let anotar = json!({"acao": "anotar", "contrato": 1, "dia": "2026-10-05",
        "duracao": "1h30", "descricao": "Audiência"});
    chamar(&r, &ctx, "juridico.horas", anotar).await.unwrap();

    let periodo = json!({"acao": "previa", "contrato": 1, "de": "2026-10-01", "ate": "2026-10-31"});
    let previa = ver(periodo.clone()).await.unwrap();
    assert!(previa.contains("R$ 450,00"), "{previa}");
    let impressao = previa
        .split(|c: char| !c.is_ascii_hexdigit())
        .find(|p| p.len() == 64)
        .expect("a prévia mostra a impressão")
        .to_string();

    let mut fechar = json!({"acao": "fechar", "contrato": 1, "de": "2026-10-01",
        "ate": "2026-10-31", "vencimento": "2026-11-10", "total": "R$ 1.450,00",
        "impressao": impressao});
    // O total é o que a pessoa lê no pedido de aprovação: tem de ser o da prévia.
    let e = fatura(fechar.clone()).await.unwrap_err();
    assert!(e.contains("R$ 450,00") && e.contains("R$ 1.450,00"), "{e}");
    fechar["total"] = json!("R$ 450,00");
    fatura(fechar.clone()).await.unwrap();
    assert!(fatura(fechar).await.is_err(), "a mesma hora outra vez");

    fatura(json!({"acao": "pagar", "numero": 1, "dia": "2026-11-08", "valor": "R$ 450,00"}))
        .await
        .unwrap();
    let vista = ver(json!({"acao": "fatura", "numero": 1})).await.unwrap();
    assert!(vista.to_lowercase().contains("paga"), "{vista}");

    for a in ["contratos", "faturas", "registro"] {
        let t = ver(json!({"acao": a})).await.unwrap();
        assert!(!t.contains(CLIENTE), "{a}: {t}");
    }
    let registro = ver(json!({"acao": "registro"})).await.unwrap();
    assert!(registro.contains("bot secretaria"), "{registro}");
    assert!(!vista.contains(CLIENTE) && !previa.contains(CLIENTE));
}

#[tokio::test]
async fn regras_e_cronometro() {
    let (_d, r, ctx) = montar();
    let fatura = |a: Value| chamar(&r, &ctx, "juridico.fatura", a);
    let ver = |a: Value| chamar(&r, &ctx, "juridico.honorarios", a);
    fatura(
        json!({"acao": "contrato", "titulo": "Cobrança", "cliente": CLIENTE,
        "fixo": "R$ 1.000,00", "periodicidade": "mensal", "hora": "R$ 300,00",
        "bloco": "30min", "franquia": "2h", "teto_valor": "R$ 800,00",
        "inicio": "2026-10-01"}),
    )
    .await
    .unwrap();
    for (dia, duracao) in [("2026-10-05", "4h"), ("2026-10-06", "2h50")] {
        chamar(
            &r,
            &ctx,
            "juridico.horas",
            json!({"acao": "anotar", "contrato": 1, "dia": dia, "duracao": duracao,
                "descricao": "trabalho"}),
        )
        .await
        .unwrap();
    }
    let previa = ver(json!({"acao": "previa", "contrato": 1, "de": "2026-10-01",
        "ate": "2026-10-31"}))
    .await
    .unwrap();
    assert!(previa.contains("total: R$ 1.800,00"), "{previa}");
    chamar(
        &r,
        &ctx,
        "juridico.horas",
        json!({"acao": "iniciar_cronometro", "contrato": 1, "descricao": "reunião"}),
    )
    .await
    .unwrap();
    chamar(
        &r,
        &ctx,
        "juridico.horas",
        json!({"acao": "parar_cronometro"}),
    )
    .await
    .unwrap();
    let previa = ver(json!({"acao": "previa", "contrato": 1, "de": "2026-10-01",
        "ate": "2026-10-31"}))
    .await
    .unwrap();
    assert!(previa.contains("total: R$ 1.800,00"), "{previa}");
    let custa = json!({"acao": "custa", "contrato": 1, "dia": "2026-10-07",
        "valor": "R$ 50,00", "descricao": "despesa"});
    chamar(&r, &ctx, "juridico.horas", custa.clone())
        .await
        .unwrap();
    let e = chamar(&r, &ctx, "juridico.horas", custa).await.unwrap_err();
    assert!(e.contains("repetida"), "{e}");
    let mut repetida = json!({"acao": "custa", "contrato": 1, "dia": "2026-10-07",
        "valor": "R$ 50,00", "descricao": "despesa"});
    repetida["repetida"] = json!(true);
    chamar(&r, &ctx, "juridico.horas", repetida).await.unwrap();
}

#[tokio::test]
async fn quem_mexe_em_fatura_pede_aprovacao_e_cada_tenant_ve_o_seu() {
    let (_d, r, ctx) = montar();
    let perfil = |n: &str| r.perfil(n).unwrap().clone();
    assert!(perfil("juridico.fatura").aprovacao_obrigatoria);
    assert!(perfil("juridico.honorarios").efeito.so_le());

    let contrato = json!({"acao": "contrato", "titulo": "Consultoria", "cliente": CLIENTE,
        "fixo": "R$ 100,00", "periodicidade": "mensal", "inicio": "2026-10-01"});
    chamar(&r, &ctx, "juridico.fatura", contrato).await.unwrap();
    let outro = Contexto {
        tenant: Some("outro".into()),
        ..ctx.clone()
    };
    let lista = json!({"acao": "contratos"});
    let meu = chamar(&r, &ctx, "juridico.honorarios", lista.clone()).await;
    assert!(meu.unwrap().contains("Consultoria"));
    let dele = chamar(&r, &outro, "juridico.honorarios", lista).await;
    assert!(!dele.unwrap().contains("Consultoria"));
}

#[tokio::test]
async fn campo_que_falta_tem_nome() {
    let (_d, r, ctx) = montar();
    let a = json!({"acao": "anotar", "contrato": 1, "duracao": "1h", "descricao": "x"});
    let e = chamar(&r, &ctx, "juridico.horas", a).await.unwrap_err();
    assert!(e.contains("dia"), "{e}");
}
