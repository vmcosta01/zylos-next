//! O índice de verdade: a documentação do repositório e um serviço de embeddings falso.

use std::sync::Arc;

use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use zylos_rag::{acerto_em_k, Embeddings, Hash, Indice, Remoto};

fn docs() -> Vec<(String, String)> {
    let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let mut v: Vec<(String, String)> = std::fs::read_dir(pasta)
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        .map(|e| {
            (
                e.file_name().into_string().unwrap(),
                std::fs::read_to_string(e.path()).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

#[tokio::test]
async fn acha_o_documento_certo_na_documentacao_do_repositorio() {
    let ind = Indice::em_memoria(Arc::new(Hash::default())).unwrap();
    for (nome, texto) in docs() {
        ind.adicionar("docs", &nome, "repositorio", &texto)
            .await
            .unwrap();
    }
    let perguntas = [
        ("como importar um fluxo exportado do langflow", "fluxos.md"),
        ("webhook com segredo para disparar um fluxo", "fluxos.md"),
        ("bloco laço que repete para cada item da lista", "fluxos.md"),
        (
            "o que acontece quando o orçamento do cargo acaba",
            "empresa.md",
        ),
        ("instalar uma persona do catálogo como bot", "empresa.md"),
        ("votação entre vários bots com um juiz", "empresa.md"),
        ("o chefe quebra a meta em tarefas", "empresa.md"),
        (
            "rastrear um site respeitando robots.txt e sitemap",
            "rastreador.md",
        ),
        (
            "extrair dados de páginas com seletores CSS",
            "rastreador.md",
        ),
        ("retomar um rastreamento interrompido", "rastreador.md"),
        ("bot programador com git commit e testes", "agente.md"),
    ];
    let mut resultados = Vec::new();
    for (q, esperado) in perguntas {
        let achados = ind.buscar("docs", q, 20).await.unwrap();
        let mut docs: Vec<String> = Vec::new();
        for a in achados {
            if !docs.contains(&a.documento) {
                docs.push(a.documento);
            }
        }
        resultados.push((esperado.to_string(), docs));
    }
    let taxa = acerto_em_k(&resultados, 5);
    assert!(taxa >= 0.8, "acerto em 5: {taxa}; {resultados:#?}");

    // Texto igual não reindexa; texto novo troca os pedaços.
    let (nome, texto) = docs().into_iter().find(|d| d.0 == "fluxos.md").unwrap();
    let r = ind
        .adicionar("docs", &nome, "repositorio", &texto)
        .await
        .unwrap();
    assert!(!r.novo);
    let r = ind
        .adicionar(
            "docs",
            &nome,
            "repositorio",
            "# Fluxos\n\nTexto novo sobre o girassol amarelo.",
        )
        .await
        .unwrap();
    assert!(r.novo);
    assert_eq!(r.pedacos, 1);
    let a = ind.buscar("docs", "girassol", 3).await.unwrap();
    assert_eq!(a[0].documento, "fluxos.md");
    assert!(ind.remover("docs", "fluxos.md").unwrap());
    assert!(ind
        .buscar("docs", "girassol", 3)
        .await
        .unwrap()
        .iter()
        .all(|a| a.documento != "fluxos.md"));
    let c = ind.colecoes().unwrap();
    assert_eq!(c[0].nome, "docs");
    assert!(c[0].documentos > 10);
}

/// Embeddings falsos: um vetor por "tema" para provar que a busca usa o vetor do serviço.
async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/embeddings",
        post(|Json(c): Json<Value>| async move {
            let dados: Vec<Value> = c["input"]
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let t = t.as_str().unwrap().to_lowercase();
                    // "carro" e "automóvel" são o mesmo tema (sinônimos que BM25 não pega).
                    let v = if t.contains("carro") || t.contains("automóvel") {
                        vec![1.0, 0.0, 0.0]
                    } else if t.contains("bolo") {
                        vec![0.0, 1.0, 0.0]
                    } else {
                        vec![0.0, 0.0, 1.0]
                    };
                    json!({"index": i, "embedding": v})
                })
                .collect();
            Json(json!({"data": dados, "model": c["model"]}))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

#[tokio::test]
async fn embeddings_remotos_acham_sinonimos_e_o_modelo_fica_na_colecao() {
    let end = subir_falso().await;
    let remoto: Arc<dyn Embeddings> = Arc::new(Remoto {
        cliente: reqwest::Client::new(),
        base: format!("{end}/v1"),
        modelo: "falso-3d".into(),
        chave: Some("k".into()),
        lote: 2,
    });
    let ind = Indice::em_memoria(remoto.clone()).unwrap();
    ind.adicionar("c", "veiculos.md", "x", "O carro novo tem quatro portas.")
        .await
        .unwrap();
    ind.adicionar("c", "receitas.md", "x", "Bolo de fubá com café.")
        .await
        .unwrap();
    let a = ind.buscar("c", "automóvel", 5).await.unwrap();
    assert_eq!(a[0].documento, "veiculos.md", "{a:#?}");
    assert_eq!(a[0].por_significado, Some(1));
    assert_eq!(a[0].por_palavras, None, "a palavra não aparece no texto");

    // Outro modelo não mistura vetores na mesma coleção: a coleção é refeita com o
    // modelo novo no primeiro uso (F22) e passa a ser dele.
    let d = tempfile::tempdir().unwrap();
    let caminho = d.path().join("i.db");
    {
        let i = Indice::abrir(&caminho, remoto).unwrap();
        i.adicionar("c", "a.md", "x", "carro").await.unwrap();
        assert_eq!(i.colecoes().unwrap()[0].modelo, "falso-3d");
    }
    let i = Indice::abrir(&caminho, Arc::new(Hash::default())).unwrap();
    let info = i.adicionar("c", "b.md", "x", "bolo").await.unwrap();
    assert_eq!(info.calculados, 1);
    assert_eq!(i.colecoes().unwrap()[0].modelo, "hash-512");
    let r = i.buscar("c", "carro", 5).await.unwrap();
    assert_eq!(r[0].documento, "a.md");
    assert_eq!(r[0].por_significado, Some(1), "{r:#?}");
    assert_eq!(i.reindexar("c").await.unwrap(), 2);
}

/// Hash que conta quantos textos passaram por ele.
struct Contador(std::sync::atomic::AtomicUsize, Hash);

#[async_trait::async_trait]
impl Embeddings for Contador {
    fn nome(&self) -> String {
        self.1.nome()
    }
    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        self.0
            .fetch_add(textos.len(), std::sync::atomic::Ordering::SeqCst);
        self.1.vetores(textos).await
    }
}

#[tokio::test]
async fn documento_alterado_so_recalcula_as_fatias_que_mudaram() {
    let c = Arc::new(Contador(Default::default(), Hash::default()));
    let i = Indice::em_memoria(c.clone()).unwrap();
    let secoes: Vec<String> = (0..6)
        .map(|n| {
            format!(
                "# Seção {n}\n\n{}",
                format!("Conteúdo da seção {n}. ").repeat(30)
            )
        })
        .collect();
    let v1 = secoes.join("\n\n");
    let a = i.adicionar("c", "doc.md", "x", &v1).await.unwrap();
    assert_eq!(a.calculados, a.pedacos);
    assert!(a.pedacos >= 6);
    let antes = c.0.load(std::sync::atomic::Ordering::SeqCst);
    // Muda só a seção 3.
    let mut s2 = secoes.clone();
    s2[3] = "# Seção 3\n\nTexto completamente novo sobre jabuticabas.".into();
    let b = i
        .adicionar("c", "doc.md", "x", &s2.join("\n\n"))
        .await
        .unwrap();
    assert!(b.novo);
    assert_eq!(b.calculados, 1, "{b:?}");
    assert_eq!(
        c.0.load(std::sync::atomic::Ordering::SeqCst) - antes,
        1,
        "só a fatia alterada passa pelo modelo"
    );
    let r = i.buscar("c", "jabuticabas", 3).await.unwrap();
    assert_eq!(r[0].secao, "Seção 3");
    assert_eq!(r[0].por_palavras, Some(1));
    // Texto igual: nada é recalculado.
    let d = i
        .adicionar("c", "doc.md", "x", &s2.join("\n\n"))
        .await
        .unwrap();
    assert!(!d.novo);
    assert_eq!(d.calculados, 0);
    // Remover tira das buscas por palavra e por vetor.
    assert!(i.remover("c", "doc.md").unwrap());
    assert!(i.buscar("c", "jabuticabas", 3).await.unwrap().is_empty());
}

#[tokio::test]
async fn pdf_guarda_a_pagina_para_a_citacao() {
    let i = Indice::em_memoria(Arc::new(Hash::default())).unwrap();
    let texto = "Capa do manual.\x0cIntrodução geral.\x0cA garantia cobre defeitos de fabricação por doze meses.";
    i.adicionar("c", "manual.pdf", "upload", texto)
        .await
        .unwrap();
    let r = i.buscar("c", "garantia de fabricação", 1).await.unwrap();
    assert_eq!(r[0].pagina, Some(3), "{r:#?}");
    let j = serde_json::to_value(&r[0]).unwrap();
    assert_eq!(j["pagina"], 3);
}

#[tokio::test]
async fn indice_da_versao_anterior_e_migrado() {
    let d = tempfile::tempdir().unwrap();
    let caminho = d.path().join("velho.db");
    {
        // O esquema do F10 (sem FTS5, sem sqlite-vec, sem página).
        let db = rusqlite::Connection::open(&caminho).unwrap();
        db.execute_batch(
            "CREATE TABLE colecoes (nome TEXT PRIMARY KEY, modelo TEXT NOT NULL, criada_em TEXT NOT NULL);
             CREATE TABLE documentos (id INTEGER PRIMARY KEY, colecao TEXT NOT NULL, nome TEXT NOT NULL, origem TEXT NOT NULL,
                sha TEXT NOT NULL, criado_em TEXT NOT NULL, UNIQUE(colecao, nome));
             CREATE TABLE pedacos (id INTEGER PRIMARY KEY, documento INTEGER NOT NULL, colecao TEXT NOT NULL,
                posicao INTEGER NOT NULL, secao TEXT NOT NULL, texto TEXT NOT NULL, vetor BLOB NOT NULL);",
        )
        .unwrap();
        let h = Hash::default();
        let v: Vec<u8> = h
            .vetor("velho.md\nO cachorro late no quintal.")
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect();
        db.execute("INSERT INTO colecoes VALUES ('c', 'hash-512', 'x')", [])
            .unwrap();
        db.execute(
            "INSERT INTO documentos VALUES (1, 'c', 'velho.md', 'x', 'abc', 'x')",
            [],
        )
        .unwrap();
        db.execute(
            "INSERT INTO pedacos VALUES (1, 1, 'c', 0, '', 'O cachorro late no quintal.', ?1)",
            [v],
        )
        .unwrap();
    }
    let i = Indice::abrir(&caminho, Arc::new(Hash::default())).unwrap();
    let r = i.buscar("c", "cachorro", 3).await.unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].por_palavras, Some(1));
    assert_eq!(r[0].por_significado, Some(1));
    // Abrir de novo não duplica nada.
    drop(i);
    let i = Indice::abrir(&caminho, Arc::new(Hash::default())).unwrap();
    assert_eq!(i.buscar("c", "cachorro", 3).await.unwrap().len(), 1);
}
