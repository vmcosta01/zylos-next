//! As peças que o zylos sabe desenhar, e o guia que o agente lê antes de escrever uma tela.
//!
//! A mesma lista serve aos dois: o que o guia promete é o que o leitor confere.

use crate::biblioteca::{Biblioteca, Param, Tipo};
use crate::tipos::Valor;

/// Nome, campos (`*` = obrigatório, `$` = aceita ligação com variável) e para que serve.
const PECAS: [(&str, &str, &str); 14] = [
    ("Tela", "itens*: peca[], titulo: texto", "a raiz da tela"),
    ("Linha", "itens*: peca[]", "peças lado a lado"),
    ("Cartao", "titulo*: texto, itens*: peca[]", "grupo com título"),
    ("Texto", "texto*: qualquer, estilo: normal|suave|alerta", "parágrafo"),
    ("Numero", "rotulo*: texto, valor*: qualquer, detalhe: texto", "um número em destaque"),
    ("Etiqueta", "texto*: texto, tom: neutro|bom|atencao|ruim", "marca curta"),
    ("Tabela", "colunas*: peca[]", "só aceita Coluna"),
    ("Coluna", "titulo*: texto, dados: qualquer[]", "os valores, de cima para baixo"),
    (
        "Grafico",
        "tipo*: barra|linha|area|pizza, rotulos*: qualquer[], series*: peca[], titulo: texto",
        "só aceita Serie",
    ),
    ("Serie", "nome*: texto, valores*: qualquer[]", "um valor por rótulo"),
    ("Botao", "rotulo*: texto, acao: acao, estilo: normal|principal", "roda a ação no clique"),
    (
        "Formulario",
        "nome*: texto, campos*: peca[], botoes: peca[]",
        "os botões só rodam com os campos certos",
    ),
    (
        "Campo",
        "nome*: texto, rotulo*: texto, tipo: texto|longo|numero|data, valor: $texto, regras: objeto",
        "regras: required, email, url, numeric, minLength, maxLength, min, max, pattern",
    ),
    (
        "Escolha",
        "nome*: texto, rotulo*: texto, opcoes*: texto[], valor: $texto, regras: objeto",
        "uma opção da lista",
    ),
];

/// A raiz usada quando o agente esquece a linha `root`.
const RAIZ: &str = "Tela";

/// O catálogo pronto para o leitor.
pub fn biblioteca() -> Biblioteca {
    let peca = |(nome, campos, _): &(&str, &str, &str)| {
        (nome.to_string(), campos.split(", ").map(param).collect())
    };
    Biblioteca {
        raiz: Some(RAIZ.into()),
        componentes: PECAS.iter().map(peca).collect(),
        ..Biblioteca::default()
    }
}

fn param(campo: &str) -> Param {
    let (nome, tipo) = campo.split_once(": ").unwrap_or((campo, "qualquer"));
    Param {
        nome: nome.trim_end_matches('*').to_string(),
        tipo: tipo_de(tipo.trim_start_matches('$')),
        obrigatorio: nome.ends_with('*'),
        aceita_nulo: false,
        padrao: None,
        liga: tipo.starts_with('$'),
    }
}

fn tipo_de(t: &str) -> Tipo {
    if let Some(item) = t.strip_suffix("[]") {
        return Tipo::Lista(Box::new(tipo_de(item)));
    }
    if t.contains('|') {
        return Tipo::Opcoes(t.split('|').map(Valor::texto).collect());
    }
    match t {
        "texto" => Tipo::Texto,
        "peca" => Tipo::Componente,
        "acao" => Tipo::Acao,
        "objeto" => Tipo::Objeto,
        _ => Tipo::Qualquer,
    }
}

const REGRAS: &str = r#"TELA VIVA NO CHAT: escreva a tela na sua resposta, numa cerca ```openui. Ela aparece enquanto você escreve.

Uma linha por peça: `nome = Peça(argumentos)`. Argumentos só por posição, na ordem abaixo. A linha `root` é a tela; escreva-a primeiro e as peças depois. Os textos vão entre aspas duplas.

$filtro = "todos"            variável: muda na tela e atualiza tudo que a usa
q = Query("ferramenta", {campo: $filtro}, {dados: {itens: []}}, 60)
                             chama uma ferramenta sua que só lê; depois vêm o valor de espera e, se quiser, os segundos entre atualizações
m = Mutation("ferramenta", {campo: $valor})
                             ferramenta que altera algo: só roda com @Run(m) num botão, e pede aprovação como sempre
q.dados.itens.nome           a lista com o campo `nome` de cada item
                             os nomes mudam de ferramenta para ferramenta: chame cada uma, uma vez, antes de pôr na tela. O resultado termina com "Numa Query chega assim:" e os campos certos. Não invente campo.
a ? b : c, + - * / %, == != > <, && || !
@Count @Sum @Avg @Min @Max @First @Last(lista), @Round(n, casas), @Filter(lista, "campo", "==", valor), @Sort(lista, "campo", "desc"), @Each(lista, "x", Peça(x.campo))
Ações de botão: Action([@Set($v, valor), @Reset($v), @Run(q ou m), @ToAssistant("mensagem para você"), @OpenUrl("https://...")])
Para mudar uma tela, escreva-a de novo inteira.

PEÇAS (* = obrigatório; $ = aceita variável, e o que a pessoa digitar vai para ela):
"#;

const EXEMPLO: &str = r#"
EXEMPLO:
root = Tela([filtro, tabela, atualizar], "Prazos")
filtro = Escolha("tipo", "Tipo", ["todos", "fatal"], $tipo)
$tipo = "todos"
prazos = Query("agenda.listar", {tipo: $tipo}, {itens: []})
tabela = Tabela([Coluna("Ato", prazos.itens.ato), Coluna("Vence", prazos.itens.vence)])
atualizar = Botao("Atualizar", @Run(prazos))
"#;

/// O guia da linguagem e das peças. Só entra na conversa quando o agente vai montar uma tela.
pub fn guia() -> String {
    let pecas = PECAS.map(|(nome, campos, uso)| format!("{nome}({campos}): {uso}"));
    format!("{REGRAS}{}\n{EXEMPLO}", pecas.join("\n"))
}
