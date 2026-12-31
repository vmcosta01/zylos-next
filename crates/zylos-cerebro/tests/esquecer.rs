//! F89.11: depois de esquecer, nenhum arquivo da pasta tem o nome.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Cerebro, Nova, Pagina};
use zylos_cerebro::escritor::sentido::{Conferencia, Conferente};
use zylos_cerebro::escritor::{Escritor, Falha, Fonte, Proposta, Rascunho, Redator};
use zylos_cerebro::esquecer::{enxugar, Nomes};
use zylos_cerebro::paginas::Paginas;

struct Copia;

#[async_trait]
impl Redator for Copia {
    fn custo_maximo(&self, _: &Fonte) -> f64 {
        0.0
    }
    async fn propor(&self, f: &Fonte, _: &[String]) -> Result<Rascunho, Falha> {
        let propostas = f.texto.lines().map(|l| Proposta {
            pagina: "Combinados".into(),
            tipo: Tipo::Assunto,
            fato: l.into(),
            trecho: l.into(),
        });
        Ok(Rascunho {
            propostas: propostas.collect(),
            custo_usd: 0.0,
        })
    }
}

#[async_trait]
impl Conferente for Copia {
    fn custo_maximo(&self, _: &str) -> f64 {
        0.0
    }
    async fn conferir(&self, _: &str, _: usize) -> Result<Conferencia, Falha> {
        unreachable!("cópia da fonte não se confere")
    }
}

/// Os arquivos em que o nome aparece, no caminho ou nos bytes, sem olhar maiúscula.
fn onde_esta(raiz: &Path, nome: &str) -> Vec<String> {
    let mut achados = Vec::new();
    let mut pastas = vec![raiz.to_path_buf()];
    while let Some(p) = pastas.pop() {
        for item in std::fs::read_dir(p).unwrap() {
            let caminho = item.unwrap().path();
            let dito = caminho.to_string_lossy().to_lowercase();
            if dito[raiz.to_string_lossy().len()..].contains(nome) {
                achados.push(dito.clone());
            }
            if caminho.is_dir() {
                pastas.push(caminho);
                continue;
            }
            let bytes = std::fs::read(&caminho).unwrap();
            if String::from_utf8_lossy(&bytes)
                .to_lowercase()
                .contains(nome)
            {
                achados.push(dito);
            }
        }
    }
    achados
}

fn criar(c: &Cerebro, cliente: Option<&str>, titulo: &str, corpo: &str) -> Pagina {
    c.criar(&Nova {
        autor: Autor::Pessoa,
        tipo: Tipo::Nota,
        cliente,
        caderno: "",
        titulo,
        corpo,
    })
    .unwrap()
}

#[tokio::test]
async fn nenhum_arquivo_fica_com_o_nome() {
    let d = tempfile::tempdir().unwrap();
    let c = Arc::new(Cerebro::abrir(d.path()).unwrap());
    let escritor = Escritor::abrir(d.path(), c.clone()).unwrap();
    let indice = d.path().join(".zylos/busca.db");
    let busca = Paginas::abrir(c.clone(), &indice, Arc::new(zylos_rag::Hash::default())).unwrap();

    let dele = criar(
        &c,
        Some("Zebulon"),
        "Contrato",
        "Vence em maio. ![[foto.png]]",
    );
    let foto = c.anexar(Some("Zebulon"), "foto.png", b"123").unwrap();
    c.anexar(None, "recibo zebulon.pdf", b"123").unwrap();
    let titulo = criar(&c, None, "Reunião com o Zebulon", "Às 15h.");
    let citada = criar(
        &c,
        None,
        "Semana",
        "Pagar a luz. O Zebulon deve 300. Ligar cedo.",
    );
    let marcada = criar(&c, None, "Marcada", "Texto meu.");
    let etiquetas = ["zebulon".to_string(), "obra".to_string()];
    c.marcar(&marcada.id, &etiquetas, false, 1).unwrap();
    // Citou um dia, e já não cita.
    let antiga = criar(&c, None, "Antiga", "Falar com Zebulon.");
    c.gravar(&antiga.id, "Já falei.", 1, Autor::Pessoa).unwrap();
    let lixo = criar(&c, None, "Lixo", "zebulon");
    c.apagar(&lixo.id, 1).unwrap();
    let lixo2 = criar(&c, Some("Zebulon"), "Outra", "nada");
    c.apagar(&lixo2.id, 1).unwrap();
    let outro = criar(&c, Some("Beta"), "Do outro", "Combinado da Beta.");
    let fonte = Fonte {
        id: "conversa/1".into(),
        titulo: "Conversa".into(),
        data: "2026-05-01".into(),
        cliente: None,
        texto: "O Zebulon paga dia cinco.\nA luz vence dia dez.".into(),
        escrito_em: vec![],
    };
    escritor.enfileirar(&fonte).unwrap();
    assert_eq!(
        escritor
            .rodar(&Copia, &Copia, 1.0, "2026-05-01")
            .await
            .unwrap()
            .fatos,
        2
    );
    busca.atualizar_tudo().await.unwrap();
    assert!(onde_esta(d.path(), "zebulon").len() > 5);

    let nomes = Nomes::novo(&["zebulon".into()]).unwrap();
    let previa = c.previa_de_esquecer(&nomes).unwrap();
    let mut saem: Vec<(&str, usize)> = previa
        .paginas
        .iter()
        .map(|p| (p.titulo.as_str(), p.frases.len()))
        .collect();
    saem.sort_unstable();
    assert_eq!(
        saem,
        [
            ("Combinados", 1),
            ("Contrato", 0),
            ("Marcada", 1),
            ("Reunião com o Zebulon", 0),
            ("Semana", 1)
        ]
    );
    assert_eq!(
        previa.anexos,
        ["Zebulon/anexos/foto.png", "geral/anexos/recibo zebulon.pdf"]
    );
    assert_eq!(foto, previa.anexos[0]);
    assert!(previa.antigos >= 3, "{previa:?}");
    assert_eq!(c.ler(&citada.id).unwrap(), citada);

    escritor.esquecer(&nomes, &HashSet::new()).await.unwrap();
    busca.enxugar().await.unwrap();
    for banco in ["cerebro.db", "escritor.db"] {
        enxugar(&d.path().join(".zylos").join(banco)).unwrap();
    }
    assert_eq!(onde_esta(d.path(), "zebulon"), [""; 0]);

    // O resto continua inteiro.
    assert_eq!(c.ler(&outro.id).unwrap(), outro);
    assert_eq!(c.ler(&citada.id).unwrap().corpo, "Pagar a luz. Ligar cedo.");
    assert_eq!(c.ler(&antiga.id).unwrap().corpo, "Já falei.");
    assert_eq!(c.ler(&marcada.id).unwrap().etiquetas, ["obra"]);
    let fatos = c.resolver("Combinados", None).unwrap().remove(0);
    assert!(fatos.corpo.contains("A luz vence dia dez."));
    for id in [&dele.id, &titulo.id, &lixo.id] {
        assert!(c.ler(id).is_err() && c.restaurar(id).is_err());
    }
    // A importação dos Espaços não traz de volta, e a conversa já lida não é lida de novo.
    let nova = Nova {
        autor: Autor::Pessoa,
        tipo: Tipo::Nota,
        cliente: None,
        caderno: "",
        titulo: "x",
        corpo: "x",
    };
    assert!(!c.importar(&dele.id, &nova).unwrap());
    assert!(!escritor.enfileirar(&fonte).unwrap());
    assert_eq!(c.previa_de_esquecer(&nomes).unwrap(), Default::default());
}

#[test]
fn o_que_a_pessoa_mandou_manter_fica() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let a = criar(&c, Some("Zebulon"), "Contrato", "Vence em maio.");
    let b = criar(&c, Some("Zebulon"), "Outro", "Vence em maio.");
    let nomes = Nomes::novo(&["Zebulon".into()]).unwrap();
    c.esquecer(&nomes, &HashSet::from([a.id.clone()])).unwrap();
    assert_eq!(c.ler(&a.id).unwrap(), a);
    assert!(c.ler(&b.id).is_err());
}
