//! As ferramentas jurídicas como um bot chama: pelo registro, com o esquema conferido.

use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Registro};
use zylos_pensar::conversa::Parte;

/// Um registro só com elas e um acervo com 400 artigos do CPC.
fn montar() -> (tempfile::TempDir, Registro, Contexto) {
    let d = tempfile::tempdir().unwrap();
    let jsonl = d.path().join("leis/jsonl");
    std::fs::create_dir_all(&jsonl).unwrap();
    let linhas: String = (1..=400)
        .map(|n| {
            format!(
                "{}\n",
                json!({"artigo": n, "texto": format!("Texto do art. {n}.")})
            )
        })
        .collect();
    std::fs::write(jsonl.join("codigo-processo-civil.jsonl"), linhas).unwrap();
    let leis = d.path().join("leis").to_string_lossy().into_owned();
    let casa = d.path().join("casa").to_string_lossy().into_owned();
    let ambiente = move |v: &str| match v {
        "ZYLOS_CORPUS_LEIS" => Some(leis.clone()),
        "ZYLOS_DADOS" => Some(casa.clone()),
        _ => None,
    };
    let mut registro = Registro::default();
    for f in zylos_juridico_ferramentas::do_ambiente(&ambiente) {
        registro.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "e".into(),
        pasta_trabalho: Some(d.path().join("bot")),
        ..Default::default()
    };
    std::fs::create_dir_all(d.path().join("bot")).unwrap();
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
async fn citacao_falsa_e_recusada_na_conversa() {
    let (_d, r, ctx) = montar();
    let conferir = |t: &str| json!({"texto": t});
    let falsa = conferir("Conforme o art. 9.999 do CPC, o prazo dobra.");
    let s = chamar(&r, &ctx, "juridico.citacoes", falsa).await.unwrap();
    assert!(s.starts_with("REPROVADO") && s.contains('🔴'), "{s}");
    let boa = conferir("Conforme o art. 335 do CPC, o prazo é de 15 dias.");
    let s = chamar(&r, &ctx, "juridico.citacoes", boa).await.unwrap();
    assert!(!s.contains("REPROVADO"), "{s}");
}

#[tokio::test]
async fn sem_acervo_nao_diz_que_conferiu() {
    let mut r = Registro::default();
    for f in zylos_juridico_ferramentas::do_ambiente(&|_| None) {
        r.registrar_arc(f).unwrap();
    }
    let a = json!({"texto": "art. 335 do CPC"});
    let e = chamar(&r, &Contexto::default(), "juridico.citacoes", a).await;
    assert!(e.unwrap_err().contains("NÃO foram conferidas"));
}

#[tokio::test]
async fn prazo_segue_o_teor_e_recusa_data_errada() {
    let (_d, r, ctx) = montar();
    let a = |dia: &str| json!({"texto": "Intime-se a parte para se manifestar no prazo de 15 dias.", "tribunal": "TJES", "disponibilizacao": dia});
    let s = chamar(&r, &ctx, "juridico.prazo", a("2026-03-02")).await;
    // Publicada em 03/03, começa em 04/03; o 15º dia útil é 24/03.
    assert!(s.unwrap().contains("24/03/2026"));
    let e = chamar(&r, &ctx, "juridico.prazo", a("02/03/2026")).await;
    assert!(e.unwrap_err().contains("AAAA-MM-DD"));
}

#[tokio::test]
async fn caso_acha_contradicao_e_nao_sai_do_espaco() {
    let (_d, r, ctx) = montar();
    let caso = "juridico.caso";
    let chave = json!({"acao": "chave", "chave": "valor_do_contrato", "descricao": "o valor"});
    chamar(&r, &ctx, caso, chave).await.unwrap();
    for (n, valor) in [("1", "R$ 1.000,00"), ("2", "R$ 2.000,00")] {
        let lote = json!({
            "fonte": {"id": format!("f{n}"), "data": "2026-01-10"},
            "pessoas": [{"id": format!("p{n}"), "nome": format!("Parte {n}")}],
            "declaracoes": [{"id": format!("d{n}"), "pessoa_id": format!("p{n}"), "chave": "valor_do_contrato",
                "valor": valor, "trecho": format!("o contrato era de {valor}")}],
        });
        let s = chamar(&r, &ctx, caso, json!({"acao": "ingerir", "lote": lote})).await;
        assert!(!s.unwrap().contains("ATENÇÃO"));
    }
    let s = chamar(
        &r,
        &ctx,
        caso,
        json!({"acao": "consultar", "chave": "valor_do_contrato"}),
    )
    .await
    .unwrap();
    assert!(s.contains("1.000,00") && s.contains("2.000,00"), "{s}");
    let fora = json!({"acao": "consultar", "banco": "../fora.db"});
    assert!(chamar(&r, &ctx, caso, fora).await.is_err());
}

/// Defeito 318: sem os campos no esquema, o bot errava o lote e não sabia o que faltava.
#[tokio::test]
async fn caso_diz_o_formato_do_lote() {
    let (_d, r, ctx) = montar();
    let caso = "juridico.caso";
    let chave = json!({"acao": "chave", "chave": "valor_do_contrato", "descricao": "o valor"});
    chamar(&r, &ctx, caso, chave).await.unwrap();
    let ingerir = |lote: Value| json!({"acao": "ingerir", "lote": lote});

    // Os dois erros vistos com modelo de verdade: a data fora da fonte e o lote sem ela.
    let solta = json!({"fonte": {"id": "1"}, "data": "2026-03-10"});
    let e = chamar(&r, &ctx, caso, ingerir(solta)).await.unwrap_err();
    assert!(e.contains("/lote: campo desconhecido: `data`"), "{e}");
    let e = chamar(&r, &ctx, caso, ingerir(json!({"declaracoes": []}))).await;
    let e = e.unwrap_err();
    assert!(e.contains("/lote: falta o campo `fonte`"), "{e}");

    // Documento sem data entra, e a resposta diz isso.
    let sem_data = json!({"fonte": {"id": "0"}});
    let s = chamar(&r, &ctx, caso, ingerir(sem_data)).await.unwrap();
    assert!(s.starts_with("O lote da fonte 0 veio sem data."), "{s}");

    // O exemplo que o modelo lê tem de gravar.
    let esquema = &r.perfil(caso).unwrap().esquema;
    let dica = esquema["properties"]["lote"]["description"]
        .as_str()
        .unwrap();
    let exemplo = serde_json::from_str(&dica[dica.find('{').unwrap()..]).unwrap();
    let s = chamar(&r, &ctx, caso, ingerir(exemplo)).await.unwrap();
    assert!(!s.contains("ATENÇÃO") && s.contains("12345-1"), "{s}");

    // Todos os campos que o caso guarda passam pelo esquema (299: faltava `conclusoes`).
    let campos = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    let mut guarda = campos(&serde_json::to_value(zylos_juridico::caso::Lote::default()).unwrap());
    let mut aceita = campos(&esquema["properties"]["lote"]["properties"]);
    guarda.sort();
    aceita.sort();
    assert_eq!(guarda, aceita);
    let cheio = json!({
        "fonte": {"id": "2", "descricao": null, "data": "2026-03-11"},
        "pessoas": [{"id": "ana", "nome": "Ana Exemplo", "papel": null}],
        "eventos": [{"id": "reuniao", "descricao": "Reunião", "data": "2026-01-05"}],
        "participacoes": [{"pessoa_id": "ana", "evento_id": "reuniao"}],
        "declaracoes": [{"id": "2-1", "pessoa_id": "ana", "chave": "valor_do_contrato", "valor": "R$ 2.000,00",
            "refere_se_a": "reuniao", "trecho": "disse que eram R$ 2.000,00", "pagina": null}],
        "sabia_de": [{"pessoa_id": "ana", "declaracao_id": "2-1", "desde": "2026-01-05",
            "trecho": "Ana Exemplo ouviu o valor na reunião"}],
        "conclusoes": [{"id": "c1", "texto": "O preço é discutido.", "apoios": ["2-1"]}],
    });
    let s = chamar(&r, &ctx, caso, ingerir(cheio)).await.unwrap();
    assert!(!s.contains("ATENÇÃO") && s.contains("sabia:ana:2-1"), "{s}");
    let tudo = json!({"acao": "consultar", "chave": "valor_do_contrato"});
    let s = chamar(&r, &ctx, caso, tudo).await.unwrap();
    assert!(s.contains(r#""refere_se_a": "reuniao""#), "{s}");
}

#[tokio::test]
async fn ficha_le_lista_e_confere_a_peca() {
    let (_d, r, ctx) = montar();
    let f = "juridico.ficha";
    let s = chamar(&r, &ctx, f, json!({})).await.unwrap();
    assert!(s.contains("Contestação"));
    let s = chamar(&r, &ctx, f, json!({"nome": "contestação"}))
        .await
        .unwrap();
    assert!(s.contains("art. 335 do CPC"));
    let peca = "CONTESTAÇÃO\n\nImpugna os fatos e requer a improcedência.";
    let s = chamar(&r, &ctx, f, json!({"peca": peca})).await.unwrap();
    assert!(s.contains("a peça diz por que está no prazo"), "{s}");
}

#[tokio::test]
async fn consulta_ao_diario_sem_oab_nao_sai_da_maquina() {
    let (_d, r, ctx) = montar();
    let e = chamar(&r, &ctx, "juridico.djen", json!({})).await;
    assert!(e.unwrap_err().contains("oab"));
}

#[tokio::test]
async fn estrategia_de_um_caminho_so_e_recusada() {
    let (_d, r, ctx) = montar();
    let f = "juridico.estrategia";
    let s = chamar(&r, &ctx, f, json!({"caso": "Representamos a ré."})).await;
    assert!(s.unwrap().contains("Representamos a ré."));
    let caminho = |id: &str, natureza: &str, descricao: &str| {
        json!({"id": id, "natureza": natureza, "descricao": descricao, "ganho": "g", "risco": "r",
            "urgencia": "u", "reversivel": true, "contra": "c"})
    };
    let mut e = json!({"objetivo": "reduzir a condenação", "suposicoes": ["o laudo está nos autos"],
        "caminhos": [caminho("a", "recorrer", "apelar")], "escolhido": "a", "motivo": "m",
        "melhor_objecao": "o laudo é claro", "o_que_reabre": ["acordo"]});
    let recusada = chamar(&r, &ctx, f, json!({"estrategia": e})).await;
    assert!(recusada.unwrap_err().contains("menos de 2 caminhos"));
    e["caminhos"] = json!([
        caminho("a", "recorrer", "apelar"),
        caminho("b", "negociar", "propor acordo")
    ]);
    let s = chamar(&r, &ctx, f, json!({"estrategia": e})).await.unwrap();
    assert!(
        s.contains("Caminho escolhido: apelar") && s.contains("o laudo é claro"),
        "{s}"
    );
}

/// F85: sem o acesso no cofre, o PJe não é consultado; e os autos por processo só leem o que já
/// foi guardado.
#[tokio::test]
async fn pje_sem_cofre_e_autos_sem_leitura_dizem_o_que_falta() {
    let (_d, r, mut ctx) = montar();
    let numero = "0000001-75.2026.8.08.0001";
    let e = chamar(&r, &ctx, "juridico.pje", json!({ "numero": numero }))
        .await
        .unwrap_err();
    assert!(e.contains("PJE_CPF") && e.contains("Tokens e cofre"), "{e}");
    // O endereço vem do cofre e é conferido antes de qualquer envio.
    ctx.segredos = zylos_ferramentas::http::Segredos::de_pares(&[
        ("PJE_CPF", "12345678901"),
        ("PJE_SENHA", "x"),
        ("PJE_URL_1G", "https://pje.exemplo.com/"),
    ]);
    let e = chamar(&r, &ctx, "juridico.pje", json!({ "numero": numero }))
        .await
        .unwrap_err();
    assert!(e.contains(".jus.br"), "{e}");
    let e = chamar(&r, &ctx, "juridico.autos", json!({ "processo": numero }))
        .await
        .unwrap_err();
    assert!(e.contains("juridico.pje"), "{e}");
    let e = chamar(
        &r,
        &ctx,
        "juridico.autos",
        json!({ "processo": numero, "arquivo": "a.pdf" }),
    )
    .await
    .unwrap_err();
    assert!(e.contains("só um"), "{e}");
    // Tipo errado é recusado, e não vira a lista de peças.
    for (campo, a) in [
        ("processo", json!({ "processo": 1 })),
        ("achar", json!({ "processo": numero, "achar": 1 })),
    ] {
        let e = chamar(&r, &ctx, "juridico.autos", a).await.unwrap_err();
        assert!(e.contains(campo), "{e}");
    }
}

/// Responde a cada frase o que o teste mandar e diz que é o modelo `nome`.
struct Conferente(&'static str, &'static str);

#[async_trait::async_trait]
impl zylos_ferramentas::busca_sentido::ModeloDeApoio for Conferente {
    fn modelo(&self) -> &str {
        self.0
    }
    async fn perguntar(
        &self,
        _: &str,
        pedidos: &[String],
        _: &zylos_ferramentas::Cancelamento,
    ) -> (Vec<Option<String>>, zylos_ferramentas::busca_sentido::Gasto) {
        let respostas = pedidos.iter().map(|_| Some(self.1.to_string()));
        (respostas.collect(), Default::default())
    }
}

async fn citacoes_com(conferente: Conferente) -> String {
    let (_d, r, mut ctx) = montar();
    ctx.modelo = Some("escritor".into());
    ctx.apoio = Some(std::sync::Arc::new(conferente));
    let a = json!({"texto": "O prazo é de 30 dias (art. 335 do CPC)."});
    chamar(&r, &ctx, "juridico.citacoes", a).await.unwrap()
}

#[tokio::test]
async fn frase_que_troca_o_artigo_e_acusada_por_outro_modelo() {
    let troca = r#"{"classe":"diferente","trecho":"Texto do art. 335.","motivo":"O artigo não fala em 30 dias."}"#;
    let s = citacoes_com(Conferente("outro", troca)).await;
    assert!(s.starts_with("ATENÇÃO") && s.contains('🟠'), "{s}");
    assert!(s.trim_end().ends_with("fim-da-conferencia"), "{s}");
    // Trecho que não está no artigo não vale como "fiel".
    let inventado =
        r#"{"classe":"fiel","trecho":"o prazo será de trinta dias","motivo":"Confere."}"#;
    let s = citacoes_com(Conferente("outro", inventado)).await;
    assert!(s.contains("não comparada") && s.contains("0 de 1"), "{s}");
}

#[tokio::test]
async fn quem_escreveu_nao_confere_a_propria_frase() {
    let fiel = r#"{"classe":"fiel","trecho":"Texto do art. 335.","motivo":"Confere."}"#;
    let s = citacoes_com(Conferente("escritor", fiel)).await;
    assert!(s.contains("NÃO foram comparadas"), "{s}");
}

#[tokio::test]
async fn o_texto_da_lei_vem_antes_de_escrever() {
    let (_d, r, ctx) = montar();
    let a = json!({"citacoes": "art. 341 do CPC"});
    let s = chamar(&r, &ctx, "juridico.lei", a).await.unwrap();
    assert!(s.contains("Texto do art. 341."), "{s}");
    let a = json!({"citacoes": "o artigo da contestação"});
    assert!(chamar(&r, &ctx, "juridico.lei", a).await.is_err());
    // Sem ninguém chamar: o pedido cita o artigo e o texto já vem.
    let v = r
        .ao_iniciar("Conteste com base no art. 341 do CPC.", &ctx)
        .await;
    assert!(
        v.len() == 1 && v[0].1.contains("Texto do art. 341."),
        "{v:?}"
    );
    assert!(r.ao_iniciar("Mande um recado.", &ctx).await.is_empty());
    // A ficha também traz o texto dos artigos dela.
    let a = json!({"nome": "contestação"});
    let s = chamar(&r, &ctx, "juridico.ficha", a).await.unwrap();
    assert!(s.contains("Texto do art. 336."), "{s}");
}

#[tokio::test]
async fn sem_acervo_o_bot_sabe_que_nao_tem_o_texto() {
    let mut r = Registro::default();
    for f in zylos_juridico_ferramentas::do_ambiente(&|_| None) {
        r.registrar_arc(f).unwrap();
    }
    let v = r
        .ao_iniciar("Use o art. 341 do CPC.", &Contexto::default())
        .await;
    assert!(v[0].1.contains("SEM O TEXTO"), "{v:?}");
}
