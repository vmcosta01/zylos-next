//! F83.2: as nossas marcas entram sem mexer nas dos outros; recusar devolve o original e aceitar
//! dá o texto novo. O contrato de teste tem tabela, nota, campo REF e marcas de "Outra Parte".

use zylos_word::edicao::{editar, Acao, Assinatura, Editado, Pedido};
use zylos_word::pacote::Pacote;
use zylos_word::resolver::{resolver, tirar_comentarios, Filtro};
use zylos_word::vista::{linhas, Versao};
use zylos_word::xml::{Elemento, No};

const MARCADO: &[u8] = include_bytes!("dados/contrato-marcado.docx");
const NUMERACAO: &[u8] = include_bytes!("dados/numeracao.docx");

fn assinatura() -> Assinatura {
    Assinatura {
        autor: "Dra. Advogada Exemplo".to_string(),
        data: "2026-12-20T12:00:00Z".to_string(),
    }
}

fn pedido(acao: Acao, trecho: &str, texto: &str, comentario: &str) -> Pedido {
    Pedido {
        acao,
        trecho: trecho.to_string(),
        texto: texto.to_string(),
        comentario: comentario.to_string(),
        numerar: false,
    }
}

#[test]
fn contrato_sem_a_parte_de_relacoes_tambem_recebe_comentario() {
    let mut pacote = Pacote::abrir(NUMERACAO).unwrap();
    pacote.tirar("word/_rels/document.xml.rels");
    pacote.tirar("word/comments.xml");
    let sem_relacoes = pacote.salvar().unwrap();
    let documento = zylos_word::leitura::ler(&pacote).unwrap();
    let trecho = linhas(&documento, Versao::Aceita)
        .into_iter()
        .map(|l| l.texto)
        .find(|t| t.len() > 20)
        .unwrap();
    let pedido = pedido(Acao::Comentar, &trecho, "", "Confira.");
    let editado = editar(&sem_relacoes, &[pedido], &assinatura(), false).unwrap();
    let marcado = Pacote::abrir(&editado.marcado).unwrap();
    let relacoes = marcado
        .xml("word/_rels/document.xml.rels")
        .unwrap()
        .unwrap();
    let alvos: Vec<_> = relacoes
        .raiz
        .elementos()
        .filter_map(|r| r.attr("Target"))
        .collect();
    assert_eq!(alvos, ["comments.xml"]);
}

fn pedidos() -> Vec<Pedido> {
    use Acao::{Comentar, Excluir, Incluir, Trocar};
    vec![
        pedido(
            Trocar,
            "A multa por atraso é de 20% do valor",
            "A multa por atraso é de 5% do valor",
            "20% passa do razoável.\nSugestão: 5%.",
        ),
        pedido(
            Trocar,
            "O reajuste é mensal, pelo índice que a contratada escolher.",
            "O reajuste é anual, pelo IPCA.",
            "",
        ),
        pedido(
            Trocar,
            "A multa da cláusula 3.1 não se soma a perdas e danos.",
            "A multa da cláusula 3.1 se soma a perdas e danos, até o teto.",
            "",
        ),
        pedido(
            Trocar,
            "serviços de manutenção",
            "serviços de manutenção predial",
            "",
        ),
        pedido(Excluir, "software de terceiros", "", "Entra no objeto."),
        pedido(
            Incluir,
            "O foro é o da comarca",
            "As partes tentam acordo antes de ir à Justiça.",
            "Etapa de acordo.",
        ),
        pedido(Comentar, "Taxa de urgência", "", "Quem pediu esta taxa?"),
    ]
}

fn feito() -> Editado {
    editar(MARCADO, &pedidos(), &assinatura(), false).unwrap()
}

fn vista(bytes: &[u8], versao: Versao) -> Vec<String> {
    let d = zylos_word::leitura::ler(&Pacote::abrir(bytes).unwrap()).unwrap();
    linhas(&d, versao).iter().map(ToString::to_string).collect()
}

/// Junta runs e marcas vizinhas iguais, que o corte separou: para o Word é o mesmo documento.
fn juntar(e: &mut Elemento) {
    for no in &mut e.filhos {
        if let No::Elemento(x) = no {
            juntar(x);
        }
    }
    let mut novos: Vec<No> = Vec::new();
    for no in std::mem::take(&mut e.filhos) {
        if let (No::Elemento(x), Some(No::Elemento(ultimo))) = (&no, novos.last_mut()) {
            let sem_id = |e: &Elemento| {
                let mut a = e.atributos.clone();
                a.retain(|(nome, _)| nome != "w:id" && nome != "xml:space");
                (e.nome.clone(), a)
            };
            let juntavel = match x.nome.as_str() {
                "w:r" => x.filho("w:rPr") == ultimo.filho("w:rPr"),
                "w:t" | "w:ins" => true,
                _ => false,
            };
            if juntavel && sem_id(x) == sem_id(ultimo) {
                let mais = x
                    .filhos
                    .iter()
                    .filter(|n| !matches!(n, No::Elemento(r) if r.nome == "w:rPr"));
                ultimo.filhos.extend(mais.cloned());
                juntar(ultimo);
                continue;
            }
        }
        if let (No::Texto(t), Some(No::Texto(ultimo))) = (&no, novos.last_mut()) {
            ultimo.push_str(t);
            continue;
        }
        novos.push(no);
    }
    e.filhos = novos;
    if e.nome == "w:t" {
        e.atributos.clear();
    }
}

fn arvore(bytes: &[u8]) -> Elemento {
    let doc = Pacote::abrir(bytes)
        .unwrap()
        .xml("word/document.xml")
        .unwrap();
    let mut raiz = doc.unwrap().raiz;
    juntar(&mut raiz);
    raiz
}

#[test]
fn recusar_as_nossas_marcas_devolve_o_original() {
    let e = feito();
    let pacote = Pacote::abrir(&e.marcado).unwrap();
    let mut raiz = pacote.xml("word/document.xml").unwrap().unwrap().raiz;
    let nome = assinatura();
    let nossas = Filtro {
        autor: Some(&nome.autor),
        data: Some(&nome.data),
    };
    let comentarios = pacote.xml("word/comments.xml").unwrap().unwrap().raiz;
    let ids: Vec<String> = comentarios
        .elementos()
        .filter(|c| c.attr("w:author").as_deref() == Some(&nome.autor))
        .filter_map(|c| c.attr("w:id"))
        .collect();
    assert_eq!(ids.len(), 4);
    tirar_comentarios(&mut raiz, &ids);
    resolver(&mut raiz, &nossas, false);
    juntar(&mut raiz);
    let (volta, original) = (format!("{raiz:#?}"), format!("{:#?}", arvore(MARCADO)));
    for (i, (a, b)) in volta.lines().zip(original.lines()).enumerate() {
        let perto: Vec<&str> = volta.lines().skip(i.saturating_sub(40)).take(60).collect();
        assert_eq!(a, b, "linha {i}:\n{}", perto.join("\n"));
    }
    assert_eq!(volta, original);
    // As outras partes (estilos, notas, numeração) saem byte a byte iguais.
    let original = Pacote::abrir(MARCADO).unwrap();
    for parte in original
        .nomes()
        .filter(|n| !n.contains("document.xml") && !n.contains("comments"))
    {
        assert_eq!(pacote.parte(parte), original.parte(parte), "{parte}");
    }
}

#[test]
fn aceitar_da_o_texto_novo_sem_mudar_numeros() {
    let e = feito();
    let depois = vista(&e.marcado, Versao::Aceita);
    let esperado = [
        "1.1 A contratada presta serviços de manutenção predial.",
        "2.2 O reajuste é anual, pelo IPCA.",
        "3.1 A multa por atraso é de 5% do valor do contrato.",
        "3.2 A multa da cláusula 3.1 se soma a perdas e danos, até o teto.",
        "As partes tentam acordo antes de ir à Justiça.",
        "4.2 A contratante pode rescindir com aviso de 30 dias.",
    ];
    for linha in esperado {
        assert!(
            depois.iter().any(|l| l == linha),
            "falta {linha:?} em {depois:#?}"
        );
    }
    assert!(!depois.iter().any(|l| l.contains("software")));
    assert_eq!(vista(&e.limpo, Versao::Aceita), depois);
    assert!(e.renumeradas.is_empty());
}

#[test]
fn o_limpo_guarda_as_marcas_dos_outros_e_nenhuma_nossa() {
    let texto = zylos_word::ler_texto(&feito().limpo).unwrap();
    assert!(!texto.contains("Advogada"), "{texto}");
    assert!(texto.contains("linha incluída por Outra Parte"), "{texto}");
    assert!(texto.contains("comentário de Fulana Exemplo"), "{texto}");
}

#[test]
fn as_marcas_saem_no_nome_do_advogado() {
    let texto = zylos_word::ler_texto(&feito().marcado).unwrap();
    for trecho in [
        "[comentário de Dra. Advogada Exemplo em 20/12/2026: \"Entra no objeto.\"]",
        "[incluído por Dra. Advogada Exemplo em 20/12/2026: \"predial\"]",
        "[comentário de Dra. Advogada Exemplo em 20/12/2026: \"Quem pediu esta taxa?\"]",
    ] {
        assert!(texto.contains(trecho), "falta {trecho:?} em\n{texto}");
    }
}

#[test]
fn numero_de_clausula_so_muda_com_autorizacao() {
    let mut novo = pedido(Acao::Incluir, "O foro é o da comarca", "Cláusula nova.", "");
    novo.numerar = true;
    let erro = editar(MARCADO, &[novo.clone()], &assinatura(), false).unwrap_err();
    assert!(erro.contains("4.2 → 4.3"), "{erro}");
    let e = editar(MARCADO, &[novo], &assinatura(), true).unwrap();
    assert_eq!(e.renumeradas.len(), 2);
    assert!(vista(&e.limpo, Versao::Aceita).contains(&"4.2 Cláusula nova.".to_string()));
}

#[test]
fn pedido_que_nao_cabe_diz_o_motivo() {
    let casos = [
        (
            pedido(Acao::Trocar, "cláusula 3.1 não", "cláusula 9.9 não", ""),
            "referência automática",
        ),
        (
            pedido(Acao::Trocar, "R$ 10.000,00", "R$ 1,00", ""),
            "aparece 2 vezes",
        ),
        (
            pedido(Acao::Trocar, "texto que não existe", "x", ""),
            "não está no contrato",
        ),
        (
            pedido(Acao::Trocar, "admite cessão", "admite cessão", ""),
            "igual",
        ),
        (
            pedido(Acao::Incluir, "admite cessão", " ", ""),
            "falta o texto",
        ),
        (
            pedido(Acao::Comentar, "admite cessão", "", ""),
            "falta o comentário",
        ),
    ];
    for (p, motivo) in casos {
        let erro = editar(MARCADO, &[p], &assinatura(), false).unwrap_err();
        assert!(erro.contains(motivo), "{erro}");
    }
}

#[test]
fn documento_sem_comentarios_ganha_a_parte_registrada() {
    let antes = vista(NUMERACAO, Versao::Aceita);
    let alvo = "Capítulo inicial";
    let p = pedido(Acao::Comentar, alvo, "", "Conferir.");
    let e = editar(NUMERACAO, &[p], &assinatura(), false).unwrap();
    let pacote = Pacote::abrir(&e.marcado).unwrap();
    let tipos = String::from_utf8_lossy(pacote.parte("[Content_Types].xml").unwrap()).into_owned();
    let relacoes = pacote.parte("word/_rels/document.xml.rels").unwrap();
    assert!(tipos.contains("/word/comments.xml"));
    assert!(String::from_utf8_lossy(relacoes).contains("comments.xml"));
    assert_eq!(vista(&e.marcado, Versao::Aceita), antes);
}

/// Referência gravada uma vez: o LibreOffice abriu o arquivo marcado, aceitou tudo e deu este
/// texto com estes números; ao recusar tudo, deu o mesmo que recusando no original.
#[test]
fn o_libreoffice_le_o_marcado_do_mesmo_jeito() {
    let pedidos: Vec<Pedido> = serde_json::from_str(include_str!("dados/pedidos.json")).unwrap();
    let e = editar(MARCADO, &pedidos, &assinatura(), false).unwrap();
    let aceito: Vec<&str> = include_str!("dados/editado-aceito.txt").lines().collect();
    assert_eq!(vista(&e.marcado, Versao::Aceita), aceito);
    assert_eq!(vista(&e.limpo, Versao::Aceita), aceito);
    let recusado: Vec<&str> = include_str!("dados/contrato-marcado-recusado.txt")
        .lines()
        .collect();
    assert_eq!(vista(&e.marcado, Versao::Recusada), recusado);
}
