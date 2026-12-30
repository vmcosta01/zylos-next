//! Defeito 244: a consulta respondeu sem o campo que a tela lê, e a tabela saía vazia, calada.

use serde_json::{json, Value};
use zylos_telas::avaliar::CAMPO_FALTOU;
use zylos_telas::catalogo::biblioteca;
use zylos_telas::sessao::{Efeito, Sessao};

/// Os avisos de campo que faltou, depois que toda consulta respondeu `resposta`.
fn avisos(programa: &str, resposta: Value) -> Vec<String> {
    let mut s = Sessao::nova(biblioteca());
    let mut espera = s.texto(programa, true);
    let faltou = |s: &Sessao| -> Vec<String> {
        let erros = s.tela().erros;
        let erros = erros.iter().filter(|e| e.codigo == CAMPO_FALTOU);
        erros.map(|e| e.mensagem.clone()).collect()
    };
    // Antes da resposta vale o valor de espera, e nada falta ainda.
    assert_eq!(faltou(&s), Vec::<String>::new());
    let mut pedidos = 0;
    while let Some(e) = espera.pop() {
        if let Efeito::Chamar { pedido, .. } = e {
            pedidos += 1;
            espera.extend(s.chegou(pedido, Ok(resposta.clone())));
        }
    }
    assert!(pedidos > 0, "a tela não consultou nada");
    faltou(&s)
}

fn tela(peca: &str) -> String {
    format!("root = Tela([{peca}])\nq = Query(\"arquivos.listar\", {{}}, {{linhas: []}})")
}

fn arquivos() -> Value {
    json!({"texto": "a.pdf", "dados": {"itens": [
        {"caminho": "a.pdf", "tipo": "arquivo"},
        {"caminho": "b.pdf", "tipo": "arquivo", "bytes": 3},
    ]}})
}

#[test]
fn campo_que_a_resposta_nao_tem_vira_aviso() {
    let casos = [
        (
            r#"Tabela([Coluna("Nome", q.linhas.nome)])"#,
            "a consulta `q` não trouxe o campo `linhas`; trouxe dados.itens.bytes, dados.itens.caminho, dados.itens.tipo, texto",
        ),
        (
            r#"Tabela([Coluna("Nome", q.linhas.nome || [])])"#,
            "a consulta `q` não trouxe o campo `linhas`; trouxe dados.itens.bytes, dados.itens.caminho, dados.itens.tipo, texto",
        ),
        (
            r#"Tabela([Coluna("Nome", q.dados.itens.nome)])"#,
            "a consulta `q` não trouxe o campo `nome`; trouxe uma lista com bytes, caminho, tipo",
        ),
        (
            r#"Tabela([Coluna("N", @Filter(q.dados.itens, "situacao", "==", "ok").caminho)])"#,
            "a consulta `q` não trouxe o campo `situacao`; trouxe uma lista com bytes, caminho, tipo",
        ),
        (
            r#"Linha(@Each(q.dados.itens, "x", Texto(x.nome)))"#,
            "a consulta `q` não trouxe o campo `nome`; trouxe uma lista com bytes, caminho, tipo",
        ),
        (
            r#"Linha(@Each(q.dados.itens, "x", Texto(x.nome || "")))"#,
            "a consulta `q` não trouxe o campo `nome`; trouxe uma lista com bytes, caminho, tipo",
        ),
        (
            r#"Numero("Total", q.total || 0)"#,
            "a consulta `q` não trouxe o campo `total`; trouxe dados.itens.bytes, dados.itens.caminho, dados.itens.tipo, texto",
        ),
        (
            r#"Texto("Há " + q.texto.total)"#,
            "a consulta `q` não trouxe o campo `total`; trouxe um valor sem campos",
        ),
    ];
    for (peca, certo) in casos {
        assert_eq!(avisos(&tela(peca), arquivos()), [certo], "{peca}");
    }
}

#[test]
fn a_consulta_e_achada_por_tras_de_outra_linha() {
    let p = format!(
        "{}\nlista = q.linhas",
        tela(r#"Tabela([Coluna("Nome", lista.nome)])"#)
    );
    assert_eq!(avisos(&p, arquivos()).len(), 1);
}

#[test]
fn lista_vazia_campo_opcional_e_pergunta_nao_sao_falta() {
    let pecas = [
        r#"Tabela([Coluna("Nome", q.dados.itens.caminho)])"#,
        // Só um dos itens tem `bytes`.
        r#"Tabela([Coluna("Bytes", q.dados.itens.bytes)])"#,
        r#"Texto("Há " + q.dados.itens.length)"#,
        r#"Texto(q.erro ? "falhou" : "certo")"#,
        r#"Texto(!q.erro && "certo")"#,
        r#"Texto(q.titulo || "Arquivos")"#,
        r#"Linha(@Each(q.dados.itens, "x", Texto(x.nome || x.caminho)))"#,
    ];
    for peca in pecas {
        assert_eq!(
            avisos(&tela(peca), arquivos()),
            Vec::<String>::new(),
            "{peca}"
        );
    }
    let peca = r#"Tabela([Coluna("Nome", q.dados.itens.nome)])"#;
    let nada = json!({"texto": "", "dados": {"itens": []}});
    assert_eq!(avisos(&tela(peca), nada), Vec::<String>::new());
}
