//! Percurso da página na ordem em que se lê, com pilha própria: página hostil pode ter
//! profundidade sem fim.

use std::mem::take;

use wasm_bindgen::JsCast;
use web_sys::{
    AssignedNodesOptions, Document, Element, HtmlInputElement, HtmlOptionElement,
    HtmlSelectElement, HtmlSlotElement, HtmlTextAreaElement, Node, NodeList, Range, Text, Window,
};
use zylos_extensao_nucleo::pagina::{Bruto, Campo, Papel, MAX_TEXTO};

use crate::visivel::{valor, Visao};

/// Nós visitados antes de parar.
pub(crate) const MAX_NOS: usize = 200_000;

pub(crate) const PULADOS: &[&str] = &[
    "script", "style", "noscript", "template", "iframe", "object", "embed", "head", "canvas",
    "audio", "video",
];

/// Blocos lidos, e se a página acabou antes do limite.
pub(crate) struct Lido {
    pub(crate) blocos: Vec<Bruto>,
    pub(crate) cortada: bool,
}

/// Um nó que falta ler, com o papel e a visão que herdou.
struct Falta {
    no: Node,
    papel: Papel,
    visao: Visao,
}

struct Percurso<'a> {
    janela: &'a Window,
    trecho: Option<&'a Range>,
    /// O que falta, do último para o primeiro; `None` é o fim de um elemento que quebra a linha.
    pilha: Vec<Option<Falta>>,
    blocos: Vec<Bruto>,
    /// Bloco de texto que ainda está crescendo.
    aberto: Option<Bruto>,
    bytes: usize,
}

/// Lê o documento, ou só o que está dentro de `trecho`.
pub(crate) fn ler(janela: &Window, documento: &Document, trecho: Option<&Range>) -> Lido {
    let mut p = Percurso {
        janela,
        trecho,
        pilha: Vec::new(),
        blocos: Vec::new(),
        aberto: None,
        bytes: 0,
    };
    if let Some(raiz) = documento.document_element() {
        p.pilha.push(Some(Falta {
            papel: Papel::Paragrafo,
            visao: Visao::da_pagina(janela, &raiz),
            no: raiz.into(),
        }));
    }
    let mut nos = 0;
    while let Some(falta) = p.pilha.pop() {
        nos += 1;
        if nos > MAX_NOS || p.bytes > MAX_TEXTO * 2 {
            p.fechar();
            return Lido {
                blocos: p.blocos,
                cortada: true,
            };
        }
        match falta {
            None => p.fechar(),
            Some(f) => p.entrar(&f.no, f.papel, f.visao),
        }
    }
    p.fechar();
    Lido {
        blocos: p.blocos,
        cortada: false,
    }
}

impl Percurso<'_> {
    fn entrar(&mut self, no: &Node, papel: Papel, visao: Visao) {
        if self
            .trecho
            .is_some_and(|t| !t.intersects_node(no).unwrap_or(false))
        {
            return;
        }
        if let Some(texto) = no.dyn_ref::<Text>() {
            let dados = self.dentro_do_trecho(texto);
            if dados.trim().is_empty() || visao.mostra_texto(self.janela, texto) {
                self.juntar(papel, &dados);
            } else {
                self.esconder(papel);
            }
        } else if let Some(elemento) = no.dyn_ref::<Element>() {
            self.entrar_no_elemento(elemento, papel, visao);
        }
    }

    fn entrar_no_elemento(&mut self, elemento: &Element, papel: Papel, visao: Visao) {
        let nome = elemento.local_name();
        if PULADOS.contains(&nome.as_str()) {
            return;
        }
        let Ok(Some(estilo)) = self.janela.get_computed_style(elemento) else {
            return;
        };
        let display = valor(&estilo, "display");
        if display == "none" {
            if elemento
                .text_content()
                .is_some_and(|t| !t.trim().is_empty())
            {
                self.esconder(papel);
            }
            return;
        }
        if nome == "br" {
            self.juntar(papel, "\n");
            return;
        }
        let visao = visao.dentro(elemento, &estilo);
        if let Some(bruto) = campo(self.janela, elemento, visao) {
            self.fechar();
            self.blocos.push(bruto);
            return;
        }
        if matches!(nome.as_str(), "input" | "textarea" | "select") {
            return;
        }
        // O que some não parte o parágrafo em volta.
        if quebra_linha(&display) && !visao.some() {
            self.fechar();
            self.pilha.push(None);
        }
        let papel = papel_de(&nome).unwrap_or(papel);
        for no in filhos(elemento).into_iter().rev() {
            self.pilha.push(Some(Falta {
                no,
                papel: papel.clone(),
                visao,
            }));
        }
    }

    /// O texto do nó, só com a parte que está na seleção.
    fn dentro_do_trecho(&self, texto: &Text) -> String {
        let Some(trecho) = self.trecho else {
            return texto.data();
        };
        let no: &Node = texto;
        // Se a ponta da seleção cai neste nó, a posição dela vale; senão o nó entra inteiro.
        let aqui = |ponta: Option<Node>| ponta.is_some_and(|p| p.is_same_node(Some(no)));
        let inicio = if aqui(trecho.start_container().ok()) {
            trecho.start_offset().unwrap_or(0)
        } else {
            0
        };
        let fim = if aqui(trecho.end_container().ok()) {
            trecho.end_offset().unwrap_or(0)
        } else {
            texto.length()
        };
        texto
            .substring_data(inicio, fim.saturating_sub(inicio))
            .unwrap_or_default()
    }

    /// Junta o texto ao bloco aberto; mudou o papel, começa outro.
    fn juntar(&mut self, papel: Papel, texto: &str) {
        self.bytes += texto.len();
        let em_branco = texto.trim().is_empty();
        match &mut self.aberto {
            // Espaço entre dois pedaços não troca de bloco.
            Some(bloco) if em_branco || bloco.papel == papel => bloco.texto.push_str(texto),
            None if em_branco => {}
            _ => {
                self.fechar();
                self.aberto = Some(Bruto {
                    papel,
                    texto: texto.to_string(),
                    visivel: true,
                });
            }
        }
    }

    /// Conta um pedaço escondido, sem levar o texto e sem partir o parágrafo em volta.
    fn esconder(&mut self, papel: Papel) {
        self.blocos.push(Bruto {
            papel,
            texto: String::new(),
            visivel: false,
        });
    }

    fn fechar(&mut self) {
        let Some(mut bloco) = self.aberto.take() else {
            return;
        };
        if bloco.papel != Papel::Codigo {
            bloco.texto = espacos_simples(&take(&mut bloco.texto));
        }
        self.blocos.push(bloco);
    }
}

/// Os filhos na ordem em que aparecem: sombra aberta no lugar dos filhos, e o conteúdo que foi
/// encaixado num `slot`.
pub(crate) fn filhos(elemento: &Element) -> Vec<Node> {
    if let Some(sombra) = elemento.shadow_root() {
        return lista(&sombra.child_nodes());
    }
    if let Some(slot) = elemento.dyn_ref::<HtmlSlotElement>() {
        let opcoes = AssignedNodesOptions::new();
        opcoes.set_flatten(true);
        let encaixados = slot.assigned_nodes_with_options(&opcoes);
        if encaixados.length() > 0 {
            return encaixados
                .iter()
                .filter_map(|n| n.dyn_into().ok())
                .collect();
        }
    }
    lista(&elemento.child_nodes())
}

pub(crate) fn lista(nos: &NodeList) -> Vec<Node> {
    (0..nos.length()).filter_map(|i| nos.item(i)).collect()
}

fn papel_de(nome: &str) -> Option<Papel> {
    Some(match nome {
        "h1" => Papel::Titulo(1),
        "h2" => Papel::Titulo(2),
        "h3" => Papel::Titulo(3),
        "h4" => Papel::Titulo(4),
        "h5" => Papel::Titulo(5),
        "h6" => Papel::Titulo(6),
        "li" => Papel::Item,
        "td" | "th" => Papel::Celula,
        "pre" => Papel::Codigo,
        "blockquote" => Papel::Citacao,
        "button" => Papel::Botao,
        _ => return None,
    })
}

fn quebra_linha(display: &str) -> bool {
    !(display.starts_with("inline") || matches!(display, "contents" | "ruby"))
}

/// O campo com o que está preenchido; `None` se não é campo ou não interessa.
///
/// Senha não chega nem a ser lida; o que mais for sensível o núcleo retira.
fn campo(janela: &Window, elemento: &Element, visao: Visao) -> Option<Bruto> {
    let (tipo, valor, rotulos) = if let Some(e) = elemento.dyn_ref::<HtmlInputElement>() {
        let tipo = e.type_();
        let valor = match tipo.as_str() {
            "hidden" | "file" | "image" => return None,
            "password" => String::new(),
            "checkbox" | "radio" if e.checked() => "marcado".to_string(),
            "checkbox" | "radio" => "não marcado".to_string(),
            _ => e.value(),
        };
        (tipo, valor, e.labels())
    } else if let Some(e) = elemento.dyn_ref::<HtmlTextAreaElement>() {
        ("textarea".to_string(), e.value(), Some(e.labels()))
    } else {
        let e = elemento.dyn_ref::<HtmlSelectElement>()?;
        ("select".to_string(), escolhidos(e), Some(e.labels()))
    };
    let visivel = visao.mostra(janela, elemento);
    if matches!(tipo.as_str(), "submit" | "button" | "reset") {
        return Some(Bruto {
            papel: Papel::Botao,
            texto: valor,
            visivel,
        });
    }
    let atributo = |nome: &str| elemento.get_attribute(nome).unwrap_or_default();
    let campo = Campo {
        rotulo: rotulo(elemento, rotulos),
        tipo,
        autocomplete: atributo("autocomplete"),
        nome: format!("{} {}", atributo("name"), atributo("id")),
        valor,
    };
    Some(Bruto {
        papel: Papel::Campo(campo),
        texto: String::new(),
        visivel,
    })
}

pub(crate) fn escolhidos(lista: &HtmlSelectElement) -> String {
    let opcoes = lista.selected_options();
    (0..opcoes.length())
        .filter_map(|i| opcoes.item(i)?.dyn_into::<HtmlOptionElement>().ok())
        .map(|o| o.text())
        .collect::<Vec<_>>()
        .join(", ")
}

/// O rótulo que a pessoa vê, senão o que o campo diz de si.
pub(crate) fn rotulo(elemento: &Element, rotulos: Option<NodeList>) -> String {
    let dos_rotulos = rotulos.as_ref().map(lista).unwrap_or_default();
    let texto = dos_rotulos
        .iter()
        .map(texto_do_rotulo)
        .collect::<Vec<_>>()
        .join(" ");
    let atributos = ["aria-label", "placeholder", "title", "name"];
    std::iter::once(texto)
        .chain(atributos.iter().filter_map(|a| elemento.get_attribute(a)))
        .map(|t| espacos_simples(&t))
        .find(|t| !t.is_empty())
        .unwrap_or_default()
}

/// O texto do rótulo, sem o que é dos controles dentro dele, como as opções de uma lista.
fn texto_do_rotulo(no: &Node) -> String {
    if no.node_type() == Node::TEXT_NODE {
        return no.text_content().unwrap_or_default();
    }
    let de_controle = ["select", "textarea", "button", "script", "style"];
    let elemento = no.dyn_ref::<Element>();
    if elemento.is_some_and(|e| de_controle.contains(&e.local_name().as_str())) {
        return String::new();
    }
    let filhos = lista(&no.child_nodes());
    filhos.iter().map(texto_do_rotulo).collect()
}

/// Espaços juntos viram um só; quebra de linha fica.
fn espacos_simples(texto: &str) -> String {
    let linhas = texto
        .split('\n')
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "));
    linhas
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}
