//! F99.5 e F99.6 como um bot chama. Nomes, números e contratos inventados.

use std::path::Path;

use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Registro};
use zylos_juridico::cnj;
use zylos_pensar::conversa::Parte;

const CPF: &str = "529.982.247-25";

fn montar() -> (tempfile::TempDir, Registro, Contexto) {
    let d = tempfile::tempdir().unwrap();
    let casa = d.path().join("casa").to_string_lossy().into_owned();
    let mut r = Registro::default();
    for f in zylos_juridico_ferramentas::do_ambiente(&move |v| match v {
        "ZYLOS_DADOS" => Some(casa.clone()),
        "ZYLOS_DJEN_OAB" => Some("12345".into()),
        "ZYLOS_DJEN_UF" => Some("ES".into()),
        _ => None,
    }) {
        r.registrar_arc(f).unwrap();
    }
    std::fs::create_dir_all(d.path().join("bot")).unwrap();
    let ctx = Contexto {
        id_execucao: "e".into(),
        pasta_trabalho: Some(d.path().join("bot")),
        ..Default::default()
    };
    (d, r, ctx)
}

async fn chamar(r: &Registro, ctx: &Contexto, nome: &str, a: Value) -> Result<String, String> {
    let s = r.chamar(nome, a, ctx).await.map_err(|e| e.to_string())?;
    let textos = s.partes.iter().filter_map(|p| match p {
        Parte::Texto { texto } => Some(texto.as_str()),
        _ => None,
    });
    Ok(textos.collect())
}

fn numero(sequencial: u32) -> String {
    let s = format!("{sequencial:07}");
    let dv = cnj::digito(&s, "2026", 8, "08", "0001").unwrap();
    format!("{s}-{dv}.2026.8.08.0001")
}

fn gravar(caminho: &Path, v: &Value) {
    std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
    std::fs::write(caminho, v.to_string()).unwrap();
}

/// Um processo lido no PJe: o escritório (OAB ES 12345) defende o polo ativo.
fn no_pje(d: &Path, numero: &str, sigilo: u8, pagina: &str) {
    let digitos: String = numero.chars().filter(char::is_ascii_digit).collect();
    let pasta = d.join("casa/pje/local/processos").join(&digitos).join("1g");
    gravar(
        &pasta.join("processo.json"),
        &json!({
            "numero": digitos, "classe": 7, "orgao": null, "ajuizamento": null,
            "nivel_sigilo": sigilo, "movimentos": [], "documentos": [],
            "partes": [
                {"polo": "AT", "nome": "OFICINA FICTÍCIA LTDA",
                 "advogados": [{"nome": "ADVOGADO EXEMPLO", "oab": "ES12345"}]},
                {"polo": "PA", "nome": "JOÃO PEDRO DA SILVA EXEMPLO", "advogados": []},
            ],
        }),
    );
    gravar(
        &pasta.join("indice.json"),
        &json!({"entradas": [{"id": "10", "descricao": "Contestação", "data": null,
            "arquivo": "10.pdf", "sha256": "x", "paginas": 2, "sem_texto": 0, "paginado": true}]}),
    );
    gravar(&pasta.join("10.paginas.json"), &json!(["capa", pagina]));
}

#[tokio::test]
async fn parte_contraria_que_quer_contratar_e_apontada() {
    let (d, r, ctx) = montar();
    let n = numero(1);
    no_pje(d.path(), &n, 0, &format!("João, CPF {CPF}, contesta."));
    let ver = |a: Value| chamar(&r, &ctx, "juridico.conflito", a);

    let s = ver(json!({"nome": "João Pedro da Silva Exemplo", "documento": CPF, "contrarios": []}))
        .await
        .unwrap();
    assert!(s.starts_with("POSSÍVEL CONFLITO"), "{s}");
    assert!(
        s.contains("parte contrária a um cliente") && s.contains(&n),
        "{s}"
    );
    assert!(s.contains("Contestação, página 2"), "{s}");

    // O outro sentido: o novo cliente vai contra quem já é cliente.
    let s = ver(json!({"nome": "Fulana Nova", "documento": null, "contrarios": [{"nome": "Oficina Fictícia", "documento": null}]}))
        .await
        .unwrap();
    assert!(s.starts_with("POSSÍVEL CONFLITO"), "{s}");

    // Só o documento bate: o lado fica para a pessoa conferir.
    let s = ver(json!({"nome": "Outro Nome", "documento": "52998224725", "contrarios": []}))
        .await
        .unwrap();
    assert!(s.starts_with("HÁ O QUE CONFERIR"), "{s}");

    let s = ver(json!({"nome": "João Silva", "contrarios": []}))
        .await
        .unwrap();
    assert!(s.contains("Nome parecido"), "{s}");

    let s = ver(json!({"nome": "Ninguém Conhecido", "contrarios": []}))
        .await
        .unwrap();
    assert!(
        s.starts_with("NADA ENCONTRADO") && s.contains("1 processos"),
        "{s}"
    );

    let vazio = ver(json!({"nome": "", "contrarios": []})).await;
    assert!(vazio.unwrap_err().contains("diga o nome"));
    let so_numero = json!({"nome": "", "documento": "123", "contrarios": []});
    assert!(ver(so_numero).await.unwrap_err().contains("inválido"));

    // Número errado junto do nome não impede a procura, mas é dito.
    let s =
        ver(json!({"nome": "João Pedro da Silva Exemplo", "documento": "000", "contrarios": []}))
            .await
            .unwrap();
    assert!(
        s.starts_with("POSSÍVEL CONFLITO") && s.contains("não foi usado"),
        "{s}"
    );
}

/// O PJe trouxe as partes, mas quem importa só aparece no texto da publicação.
#[tokio::test]
async fn nome_que_so_esta_na_publicacao_de_processo_lido_e_achado_uma_vez() {
    let (d, r, ctx) = montar();
    let n = numero(3);
    no_pje(d.path(), &n, 0, "nada");
    let publicacao = |id: &str| {
        json!({"id": id, "origem": "djen", "processo": n, "tribunal": "TJES", "orgao": "",
            "classe": "", "titulo": "", "nome": "", "texto": "Habilite-se CARLA FICTÍCIA LIMA.",
            "link": null, "data": "2026-11-03", "hash": null, "id_djen": null, "cancelada": false,
            "chegou_em": "2026-11-03T12:00:00Z", "visto": true, "conferido": null,
            "concluido_em": null})
    };
    gravar(
        &d.path().join("casa/painel-dia/local/registros.json"),
        &json!([publicacao("a"), publicacao("b")]),
    );
    let a = json!({"nome": "Carla Fictícia Lima", "contrarios": []});
    let s = chamar(&r, &ctx, "juridico.conflito", a).await.unwrap();
    assert!(s.starts_with("HÁ O QUE CONFERIR"), "{s}");
    assert_eq!(s.matches(&n).count(), 1, "{s}");
    assert!(s.contains("2 publicações"), "{s}");
}

#[tokio::test]
async fn processo_em_segredo_fica_de_fora_e_isso_e_dito() {
    let (d, r, ctx) = montar();
    no_pje(d.path(), &numero(2), 1, "nada");
    let a = json!({"nome": "João Pedro da Silva Exemplo", "contrarios": []});
    let s = chamar(&r, &ctx, "juridico.conflito", a).await.unwrap();
    assert!(s.starts_with("NADA ENCONTRADO"), "{s}");
    assert!(s.contains("FICARAM DE FORA 1 processos em segredo"), "{s}");
    assert!(!s.contains(&numero(2)), "{s}");
}

#[tokio::test]
async fn contrato_guardado_so_com_o_que_esta_no_arquivo() {
    let (d, r, ctx) = montar();
    let hoje = chrono::Local::now().date_naive();
    let fim = hoje + chrono::Days::new(70);
    std::fs::write(
        d.path().join("bot/contrato.txt"),
        "A vigência termina na data do anexo.\nRenova-se por doze meses,\nsalvo aviso com \
         60 (sessenta) dias de antecedência.",
    )
    .unwrap();
    let pedido = |trecho: &str| {
        json!({"acao": "guardar", "arquivo": "contrato.txt", "contrato": null, "dados": {
            "titulo": "Aluguel da sala", "outra_parte": "Imobiliária Fictícia",
            "fim": fim, "fim_trecho": "A vigência termina na data do anexo",
            "renova_meses": 12, "renova_trecho": "renova-se por doze meses",
            "aviso_dias": 60, "aviso_trecho": trecho, "obrigacoes": []}})
    };
    let por = |a: Value| chamar(&r, &ctx, "juridico.acompanhar_contrato", a);
    let e = por(pedido("aviso com 30 dias de antecedência")).await;
    assert!(e.unwrap_err().contains("aviso_dias não está no contrato"));
    // O trecho atravessa a quebra de linha do arquivo.
    let s = por(pedido("doze meses, salvo aviso com 60 (sessenta) dias"))
        .await
        .unwrap();
    assert!(
        s.contains("contrato 1") && s.contains("AVISO: para não renovar"),
        "{s}"
    );

    let casa = d.path().join("casa");
    let dia = zylos_juridico_ferramentas::dia::Dia::novo(&casa, "local");
    let painel = || {
        dia.painel(chrono::Local::now().fixed_offset(), None)
            .unwrap()
            .contratos
    };
    let avisos = painel();
    assert_eq!(avisos.len(), 1);
    assert_eq!(avisos[0].data, hoje + chrono::Days::new(10));
    let feito = zylos_juridico_ferramentas::contratos::resolver_aviso;
    assert!(feito(&casa, "local", 1, &avisos[0].chave).unwrap());
    assert!(!feito(&casa, "local", 9, "x").unwrap());
    assert!(painel().is_empty());

    por(json!({"acao": "encerrar", "contrato": 1, "arquivo": null, "dados": null}))
        .await
        .unwrap();
    let s = chamar(&r, &ctx, "juridico.contratos", json!({}))
        .await
        .unwrap();
    assert!(s.contains("encerrado em"), "{s}");

    // Arquivo estragado vira erro de fonte, sem esconder os prazos.
    std::fs::write(casa.join("contratos/local/assinados.json"), "{").unwrap();
    let p = dia
        .painel(chrono::Local::now().fixed_offset(), None)
        .unwrap();
    assert!(p
        .fontes
        .iter()
        .any(|f| f.nome == "Contratos" && !f.respondeu));
}
