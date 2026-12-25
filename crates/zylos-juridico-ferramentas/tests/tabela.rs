//! A tabela dos autos (85.3) como um bot chama: criar, ler, preencher e ver, em 10 documentos.

use std::path::Path;

use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Registro};
use zylos_juridico_ferramentas::tabela::TabelaAutos;
use zylos_pensar::conversa::Parte;

const FERRAMENTA: &str = "juridico.tabela_autos";

/// Nos testes o "PDF" é um texto com as páginas separadas por form feed.
fn leitor(arquivo: &Path) -> anyhow::Result<Vec<String>> {
    let texto = std::fs::read_to_string(arquivo)?;
    Ok(texto.split('\u{c}').map(str::to_string).collect())
}

struct Bot {
    pasta: tempfile::TempDir,
    registro: Registro,
    ctx: Contexto,
}

impl Bot {
    /// Dez contratos de duas páginas: o valor na primeira; a multa só nos pares, na segunda. O
    /// décimo tem a segunda página sem texto.
    fn com_dez_contratos() -> Self {
        let pasta = tempfile::tempdir().unwrap();
        for n in 1..=10 {
            let multa = match n {
                10 => String::new(),
                _ if n % 2 == 0 => format!("A multa por atraso é\n   de {n}% ao mês."),
                _ => "Fica eleito o foro da capital.".to_string(),
            };
            let texto = format!("Contrato {n}\nO valor total é de R$ {n}.500.\u{c}{multa}");
            std::fs::write(pasta.path().join(format!("contrato-{n}.pdf")), texto).unwrap();
        }
        let mut registro = Registro::default();
        registro
            .registrar_arc(std::sync::Arc::new(TabelaAutos::com_leitor(leitor)))
            .unwrap();
        let ctx = Contexto {
            id_execucao: "e".into(),
            pasta_trabalho: Some(pasta.path().to_path_buf()),
            ..Default::default()
        };
        Bot {
            pasta,
            registro,
            ctx,
        }
    }

    async fn chamar(&self, mut argumentos: Value) -> Result<String, String> {
        argumentos["nome"] = json!("contratos");
        let saida = self
            .registro
            .chamar(FERRAMENTA, argumentos, &self.ctx)
            .await
            .map_err(|e| e.to_string())?;
        let textos = saida.partes.iter().filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        });
        Ok(textos.collect())
    }

    async fn criar(&self) {
        let arquivos: Vec<String> = (1..=10).map(|n| format!("contrato-{n}.pdf")).collect();
        let a = json!({"acao": "criar", "arquivos": arquivos, "perguntas": ["Valor", "Multa"]});
        let s = self.chamar(a).await.unwrap();
        assert!(s.contains("d10") && s.contains("sem texto"), "{s}");
    }

    fn arquivo(&self, nome: &str) -> std::path::PathBuf {
        self.pasta.path().join(nome)
    }
}

fn preencher(celulas: Value) -> Value {
    json!({"acao": "preencher", "celulas": celulas})
}

#[tokio::test]
async fn dez_documentos_com_pagina_trecho_e_nao_consta() {
    let bot = Bot::com_dez_contratos();
    bot.criar().await;
    let mut celulas = Vec::new();
    for n in 1..=10 {
        let doc = format!("d{n}");
        let s = bot.chamar(json!({"acao": "ler", "documento": doc})).await;
        assert!(s.unwrap().contains(&format!("R$ {n}.500")));
        let valor = format!("{n}.500");
        celulas.push(
            json!({"documento": doc, "pergunta": 1, "resposta": valor, "pagina": 1,
            "trecho": format!("valor total é de R$ {valor}")}),
        );
        celulas.push(if n % 2 == 0 && n != 10 {
            json!({"documento": doc, "pergunta": 2, "resposta": format!("{n}% ao mês"), "pagina": 2,
                "trecho": format!("a multa por atraso é de {n}% ao mês")})
        } else {
            json!({"documento": doc, "pergunta": 2, "nao_consta": true})
        });
    }
    let s = bot.chamar(preencher(json!(celulas))).await.unwrap();
    assert!(!s.contains("RECUSADA"), "{s}");

    let html = std::fs::read_to_string(bot.arquivo("tabelas/contratos.html")).unwrap();
    // 10 valores e 4 multas: cada link tem o seu alvo, com o trecho marcado.
    assert_eq!(html.matches("href=\"#r-d").count(), 14);
    assert_eq!(html.matches("id=\"r-d").count(), 14);
    assert!(
        html.contains("não consta (págs. 2 sem texto, não lidas)"),
        "{html}"
    );

    let planilha = zylos_planilha::Loja::nova(bot.arquivo("planilhas"))
        .abrir("contratos")
        .unwrap();
    let linha = |i: &str| -> Vec<String> {
        let g = planilha.ler(i, 20).unwrap();
        g.celulas[0].iter().map(|c| c.valor.clone()).collect()
    };
    // O valor fica como texto: "2.500" não pode virar 2,5.
    assert_eq!(linha("D3:G3"), ["2.500", "1", "2% ao mês", "2"]);
    assert_eq!(linha("D2:G2"), ["1.500", "1", "não consta", ""]);
    assert_eq!(linha("Provas!F3:F3"), ["valor total é de R$ 2.500"]);
}

#[tokio::test]
async fn resposta_sem_prova_nao_entra_e_as_boas_entram() {
    let bot = Bot::com_dez_contratos();
    bot.criar().await;
    let s = bot
        .chamar(preencher(json!([
            {"documento": "d1", "pergunta": 1, "resposta": "R$ 1.500", "pagina": 1, "trecho": "valor total é de R$ 1.500"},
            {"documento": "d2", "pergunta": 1, "resposta": "R$ 9.900,00", "pagina": 1, "trecho": "valor total é de R$ 9.900,00"},
            {"documento": "d3", "pergunta": 2, "nao_consta": true},
        ])))
        .await
        .unwrap();
    // O trecho inventado e o "não consta" de documento não lido voltam com o motivo.
    assert_eq!(s.matches("RECUSADA").count(), 2, "{s}");
    let s = bot.chamar(json!({"acao": "ver"})).await.unwrap();
    assert!(s.contains("R$ 1.500") && !s.contains("9.900"), "{s}");
    assert_eq!(s.matches("a conferir").count(), 19, "{s}");

    // Mexer direto no arquivo da tabela não põe na página uma resposta sem prova.
    let estado = bot.arquivo("tabelas/contratos.json");
    let texto = std::fs::read_to_string(&estado).unwrap();
    let falso = texto.replace("valor total é de R$ 1.500", "valor total é de R$ 9.900");
    assert_ne!(falso, texto);
    std::fs::write(&estado, falso).unwrap();
    let e = bot.chamar(json!({"acao": "ver"})).await.unwrap_err();
    assert!(e.contains("d1, pergunta 1"), "{e}");
}

#[tokio::test]
async fn arquivo_trocado_e_caminho_de_fora_sao_recusados() {
    let bot = Bot::com_dez_contratos();
    bot.criar().await;
    std::fs::write(bot.arquivo("contrato-1.pdf"), "outro texto").unwrap();
    let e = bot.chamar(json!({"acao": "ler", "documento": "d1"})).await;
    assert!(e.unwrap_err().contains("mudou"));
    std::fs::copy(bot.arquivo("contrato-2.pdf"), bot.arquivo("copia.pdf")).unwrap();
    let mut repetido = json!({"acao": "criar", "arquivos": ["contrato-2.pdf", "copia.pdf"],
        "perguntas": ["Valor"]});
    repetido["nome"] = json!("repetida");
    let e = bot.registro.chamar(FERRAMENTA, repetido, &bot.ctx).await;
    assert!(e.unwrap_err().to_string().contains("arquivo repetido"));
    let mut fora = json!({"acao": "criar", "arquivos": ["../fora.pdf"], "perguntas": ["Valor"]});
    fora["nome"] = json!("outra");
    assert!(bot
        .registro
        .chamar(FERRAMENTA, fora, &bot.ctx)
        .await
        .is_err());
}
