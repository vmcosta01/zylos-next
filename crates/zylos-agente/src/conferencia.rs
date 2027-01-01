//! 68.15: as três conferências de conteúdo antes de entregar a resposta, todas feitas por
//! código, sem outro modelo:
//!
//! - **leitura**: documento grande aberto e não lido até o fim ([`crate::documentos_lidos`]);
//! - **partes**: pedido com várias partes e alguma sem resposta ([`crate::itens_pedido`]);
//! - **fatos**: dado específico respondido de memória, sem buscar ([`crate::fato_sem_fonte`]).
//!
//! Cada uma devolve a resposta ao modelo no máximo uma vez por execução. O que continuar sem
//! fonte ou sem leitura sai com um aviso à pessoa; nenhuma delas faz a execução falhar.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_ferramentas::programa::PROGRAMA;
use zylos_ferramentas::{Efeito, Registro};

use crate::{
    documentos_lidos, fato_sem_fonte, itens_pedido, objetivo, texto_de, DetalheFerramenta,
    Execucao, Mensagem, Parte,
};

/// Quais conferências rodam. Desligadas por padrão; o gateway liga pelo `[encerrar]` do bot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Config {
    pub leitura: bool,
    pub partes: bool,
    pub fatos: bool,
}

/// O que já voltou ao modelo nesta execução (sobrevive à retomada).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Estado {
    pub leitura: bool,
    pub partes: bool,
    pub fatos: bool,
}

impl Estado {
    pub fn vazio(&self) -> bool {
        *self == Self::default()
    }
}

/// O resultado de uma conferência que achou algo.
pub struct Achado {
    /// Nome curto para o rastro (`leitura`, `partes`, `fatos`).
    pub qual: &'static str,
    pub detalhe: Value,
    pub acao: Acao,
}

pub enum Acao {
    /// Volta ao modelo com esta nota.
    Voltar(String),
    /// Entra no fim da resposta entregue.
    Avisar(String),
}

/// Buscas que servem para responder uma pergunta de fato, na ordem em que vale tentar.
const BUSCAS: [&str; 4] = [
    "cerebro.buscar",
    "memoria.buscar",
    "documentos.buscar",
    "web.buscar",
];

/// Roda as conferências ligadas. Para na primeira que devolve a resposta ao modelo.
pub fn conferir(
    cfg: &Config,
    e: &mut Execucao,
    texto: &str,
    ferramentas: &Registro,
) -> Vec<Achado> {
    let mut achados = Vec::new();
    if cfg.leitura {
        achados.extend(leitura(e));
    }
    // A filha responde a quem delegou, que confere o conjunto.
    if e.pai_id.is_some() || voltou(&achados) {
        return achados;
    }
    if cfg.partes && !e.conferencia.partes {
        achados.extend(partes(e, texto, ferramentas));
    }
    if cfg.fatos && !voltou(&achados) {
        achados.extend(fatos(e, texto, ferramentas));
    }
    achados
}

fn voltou(achados: &[Achado]) -> bool {
    achados.iter().any(|a| matches!(a.acao, Acao::Voltar(_)))
}

/// O que a execução leu de cada documento, pelos rastros dos passos.
pub(crate) fn documentos(e: &Execucao) -> Vec<documentos_lidos::Documento> {
    let leituras: Vec<_> = e
        .passos
        .iter()
        .filter_map(|p| {
            let f = p.ferramenta()?;
            let rastro = p.detalhe.get("rastro")?;
            (!f.erro && f.nome.starts_with("documentos.")).then(|| documentos_lidos::Leitura {
                rastro,
                no_programa: !f.pai.is_null(),
            })
        })
        .collect();
    let mut docs = documentos_lidos::juntar(&leituras);
    let ferramentas: Vec<_> = e.passos.iter().filter_map(|p| p.ferramenta()).collect();
    let linhas: Vec<_> = e
        .passos
        .iter()
        .filter(|p| {
            p.ferramenta()
                .is_some_and(|f| !f.erro && f.nome == "arquivos.ler" && !f.pai.is_null())
        })
        .filter_map(|p| p.detalhe.get("rastro"))
        .collect();
    documentos_lidos::juntar_linhas(&mut docs, &linhas);
    for d in &mut docs {
        d.por_fora = lido_por_fora(&ferramentas, d.arquivo());
    }
    docs
}

fn leitura(e: &mut Execucao) -> Option<Achado> {
    let docs = documentos(e);
    let acao = match documentos_lidos::decidir(&docs, &e.tarefa, &mut e.conferencia.leitura) {
        documentos_lidos::Decisao::Entregar(None) => return None,
        documentos_lidos::Decisao::Entregar(Some(a)) => Acao::Avisar(a),
        documentos_lidos::Decisao::Voltar(n) => Acao::Voltar(n),
    };
    let detalhe: Vec<Value> = docs
        .iter()
        .map(|d| {
            json!({
                "documento": d.nome,
                "partes": d.partes,
                "pelo_modelo": d.pelo_modelo.len(),
                "pelo_programa": d.pelo_programa.len(),
                "linhas": d.linhas,
                "faltam": d.resumo_do_que_falta(),
            })
        })
        .collect();
    Some(Achado {
        qual: "leitura",
        detalhe: json!(detalhe),
        acao,
    })
}

/// Código que abre o arquivo sem passar por ferramenta pode ter lido tudo, e não há como contar.
fn lido_por_fora(ferramentas: &[DetalheFerramenta], arquivo: &str) -> bool {
    ferramentas.iter().any(|f| {
        let codigo = f.argumentos["codigo"].as_str().unwrap_or_default();
        !f.erro
            && ((f.nome == PROGRAMA && documentos_lidos::abre_direto(codigo, arquivo))
                || (f.nome.starts_with("codigo.executar") && codigo.contains(arquivo)))
    })
}

/// O pedido a conferir. Na volta do coordenador a tarefa traz o fim do chat, e as perguntas que ele
/// mesmo tinha feito viravam partes do pedido: era obrigado a repeti-las (325).
fn pedido(e: &Execucao) -> &str {
    e.escolha.so_o_pedido.as_deref().unwrap_or(&e.tarefa)
}

fn partes(e: &mut Execucao, texto: &str, ferramentas: &Registro) -> Option<Achado> {
    // Quem escreveu arquivo ou mandou mensagem pode ter posto as partes lá, e não na resposta.
    let agiu = e.passos.iter().filter_map(|p| p.ferramenta()).any(|f| {
        !f.erro
            && f.nome != PROGRAMA
            && ferramentas
                .perfil(&f.nome)
                .is_none_or(|p| !matches!(p.efeito, Efeito::Leitura | Efeito::Rede))
    });
    if agiu {
        return None;
    }
    let falta = itens_pedido::conferir(pedido(e), texto)?;
    e.conferencia.partes = true;
    Some(Achado {
        qual: "partes",
        detalhe: json!({
            "itens": falta.itens.iter().map(|i| &i.texto).collect::<Vec<_>>(),
            "quantidade": falta.quantidade,
        }),
        acao: Acao::Voltar(itens_pedido::nota(&falta)),
    })
}

fn fatos(e: &mut Execucao, texto: &str, ferramentas: &Registro) -> Option<Achado> {
    // Usou qualquer ferramenta: o dado pode ter vindo dela.
    let consultou = e
        .passos
        .iter()
        .filter_map(|p| p.ferramenta())
        .any(|f| !f.erro);
    // Imagem mandada pela pessoa também é fonte, e o código não lê o que está nela.
    let tem_imagem = e.mensagens.iter().any(|m| {
        matches!(m, Mensagem::Usuario { partes }
            if partes.iter().any(|p| !matches!(p, Parte::Texto { .. })))
    });
    if consultou || tem_imagem || !fato_sem_fonte::pergunta_de_fato(pedido(e)) {
        return None;
    }
    // Fala da pessoa; a nota da própria conferência repete o dado e não é fonte.
    let da_pessoa = |m: &Mensagem| matches!(m, Mensagem::Usuario { partes } if !objetivo::nota_do_laco(&texto_de(partes)));
    // As respostas depois da última fala da pessoa não valem como fonte delas mesmas.
    let ultima_fala = e.mensagens.iter().rposition(da_pessoa).unwrap_or(0);
    let mut conhecido = format!("{}\n{}", e.sistema, e.tarefa);
    for (i, m) in e.mensagens.iter().enumerate() {
        let partes = match m {
            Mensagem::Usuario { partes } if da_pessoa(m) => partes,
            Mensagem::Assistente { partes, .. } if i < ultima_fala => partes,
            _ => continue,
        };
        conhecido.push_str(&texto_de(partes));
        conhecido.push('\n');
    }
    let buscas: Vec<&str> = BUSCAS
        .into_iter()
        .filter(|b| ferramentas.perfil(b).is_some())
        .collect();
    let acao = match fato_sem_fonte::decidir(
        &e.tarefa,
        texto,
        &conhecido,
        &buscas,
        &mut e.conferencia.fatos,
    ) {
        fato_sem_fonte::Decisao::Entregar(None) => return None,
        fato_sem_fonte::Decisao::Entregar(Some(a)) => Acao::Avisar(a),
        fato_sem_fonte::Decisao::Voltar(n) => Acao::Voltar(n),
    };
    Some(Achado {
        qual: "fatos",
        detalhe: json!(fato_sem_fonte::sem_origem(&e.tarefa, texto, &conhecido)),
        acao,
    })
}
