//! Acha os controles que a pessoa vê: campos, botões e links. O que está escondido não entra,
//! então o modelo não tem como preencher nem clicar nele.

use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, HtmlButtonElement, HtmlElement, HtmlFormElement, HtmlInputElement,
    HtmlOptionElement, HtmlSelectElement, HtmlTextAreaElement, Node, NodeList, Url, Window,
};
use zylos_extensao_nucleo::acao::ControleBruto;

use crate::percurso::{escolhidos, filhos, lista, rotulo, MAX_NOS, PULADOS};
use crate::visivel::{valor, Visao};

const MAX_CONTROLES: usize = 2_000;
/// Limite de caracteres do rótulo de botão e link.
const MAX_ROTULO: usize = 200;

pub(crate) struct Achado {
    pub(crate) elemento: Element,
    pub(crate) bruto: ControleBruto,
}

pub(crate) struct Achados {
    pub(crate) itens: Vec<Achado>,
    pub(crate) cortada: bool,
}

pub(crate) fn achar(janela: &Window, documento: &Document) -> Achados {
    let mut itens = Vec::new();
    let mut pilha: Vec<(Node, Visao)> = Vec::new();
    if let Some(raiz) = documento.document_element() {
        let visao = Visao::da_pagina(janela, &raiz);
        pilha.push((raiz.into(), visao));
    }
    let mut nos = 0;
    while let Some((no, visao)) = pilha.pop() {
        nos += 1;
        if nos > MAX_NOS || itens.len() >= MAX_CONTROLES {
            return Achados {
                itens,
                cortada: true,
            };
        }
        let Ok(elemento) = no.dyn_into::<Element>() else {
            continue;
        };
        if PULADOS.contains(&elemento.local_name().as_str()) {
            continue;
        }
        let Ok(Some(estilo)) = janela.get_computed_style(&elemento) else {
            continue;
        };
        let sumiu = valor(&estilo, "display") == "none";
        let visao = visao.dentro(&elemento, &estilo);
        if eh_controle(&elemento)
            && ((!sumiu && visao.mostra(janela, &elemento))
                || mostra_pelo_rotulo(janela, &elemento))
        {
            itens.push(Achado {
                bruto: descrever(&elemento),
                elemento: elemento.clone(),
            });
        }
        if !sumiu {
            pilha.extend(filhos(&elemento).into_iter().rev().map(|no| (no, visao)));
        }
    }
    Achados {
        itens,
        cortada: false,
    }
}

fn eh_controle(elemento: &Element) -> bool {
    match elemento.local_name().as_str() {
        "input" => tipo_de(elemento) != "hidden",
        "textarea" | "select" | "button" | "summary" => true,
        "a" => elemento.has_attribute("href"),
        _ => matches!(
            atributo(elemento, "role").as_str(),
            "button" | "link" | "tab" | "menuitem"
        ),
    }
}

/// Campo de arquivo, caixa e opção costumam ficar escondidos atrás de um rótulo desenhado.
fn mostra_pelo_rotulo(janela: &Window, elemento: &Element) -> bool {
    matches!(tipo_de(elemento).as_str(), "file" | "checkbox" | "radio")
        && rotulos_de(elemento).is_some_and(|rotulos| {
            lista(&rotulos)
                .into_iter()
                .filter_map(|no| no.dyn_into::<Element>().ok())
                .any(|rotulo| Visao::de(janela, &rotulo).is_some_and(|v| v.mostra(janela, &rotulo)))
        })
}

fn descrever(elemento: &Element) -> ControleBruto {
    let etiqueta = elemento.local_name();
    let tipo = tipo_de(elemento);
    let e_botao = matches!(etiqueta.as_str(), "button" | "a" | "summary")
        || matches!(tipo.as_str(), "submit" | "button" | "reset" | "image")
        || !matches!(etiqueta.as_str(), "input" | "textarea" | "select");
    let (visivel, outro) = if e_botao {
        nomes_do_botao(elemento, &tipo)
    } else {
        (rotulo(elemento, rotulos_de(elemento)), String::new())
    };
    let envia = matches!(etiqueta.as_str(), "input" | "button")
        && matches!(tipo.as_str(), "submit" | "image");
    let caixa = elemento.dyn_ref::<HtmlInputElement>();
    ControleBruto {
        // Link com ação própria faz o que a página quiser, e não só abrir o endereço.
        papel: if etiqueta == "a" && elemento.has_attribute("onclick") {
            "button".to_string()
        } else {
            atributo(elemento, "role")
        },
        rotulo: visivel,
        outro_rotulo: outro,
        nome: atributo(elemento, "name"),
        id: atributo(elemento, "id"),
        autocomplete: atributo(elemento, "autocomplete"),
        grupo: grupo_de(elemento),
        valor: if e_botao {
            String::new()
        } else {
            valor_de(elemento, &tipo)
        },
        opcoes: elemento
            .dyn_ref::<HtmlSelectElement>()
            .map(opcoes_de)
            .unwrap_or_default(),
        marcado: matches!(tipo.as_str(), "checkbox" | "radio")
            && caixa.is_some_and(HtmlInputElement::checked),
        destino: if envia {
            destino_do_envio(elemento)
        } else {
            absoluto(elemento, &atributo(elemento, "href"))
        },
        envia,
        baixa: elemento.has_attribute("download"),
        expande: elemento.has_attribute("aria-expanded"),
        maximo: atributo(elemento, "maxlength").parse().ok(),
        travado: elemento.matches(":disabled").unwrap_or(false)
            || elemento.has_attribute("readonly"),
        etiqueta,
        tipo,
    }
}

fn atributo(elemento: &Element, nome: &str) -> String {
    elemento.get_attribute(nome).unwrap_or_default()
}

/// O tipo que o navegador usa: `button` sem `type` é `submit`.
fn tipo_de(elemento: &Element) -> String {
    if let Some(e) = elemento.dyn_ref::<HtmlInputElement>() {
        e.type_()
    } else if let Some(e) = elemento.dyn_ref::<HtmlButtonElement>() {
        e.type_()
    } else {
        String::new()
    }
}

fn rotulos_de(elemento: &Element) -> Option<NodeList> {
    if let Some(e) = elemento.dyn_ref::<HtmlInputElement>() {
        e.labels()
    } else if let Some(e) = elemento.dyn_ref::<HtmlTextAreaElement>() {
        Some(e.labels())
    } else {
        elemento.dyn_ref::<HtmlSelectElement>().map(|e| e.labels())
    }
}

/// O texto que a pessoa vê no botão e o que mais ele diz de si.
fn nomes_do_botao(elemento: &Element, tipo: &str) -> (String, String) {
    let texto = match elemento.dyn_ref::<HtmlInputElement>() {
        Some(e) if tipo == "image" => atributo(e, "alt"),
        Some(e) => match (e.value(), tipo) {
            (valor, "submit") if valor.is_empty() => "Enviar".to_string(),
            (valor, _) => valor,
        },
        None => elemento
            .dyn_ref::<HtmlElement>()
            .map(HtmlElement::inner_text)
            .unwrap_or_default(),
    };
    let figura = elemento
        .query_selector("img[alt], svg[aria-label]")
        .ok()
        .flatten()
        .map(|f| format!("{} {}", atributo(&f, "alt"), atributo(&f, "aria-label")))
        .unwrap_or_default();
    let mut outros: Vec<String> = Vec::new();
    let texto = curto(&texto);
    for outro in [
        atributo(elemento, "aria-label"),
        atributo(elemento, "title"),
        figura,
    ] {
        let outro = curto(&outro);
        if !outro.is_empty() && outro != texto && !outros.contains(&outro) {
            outros.push(outro);
        }
    }
    (texto, outros.join(", "))
}

fn curto(texto: &str) -> String {
    let junto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    junto.chars().take(MAX_ROTULO).collect()
}

fn grupo_de(elemento: &Element) -> String {
    elemento
        .closest("fieldset")
        .ok()
        .flatten()
        .and_then(|f| f.query_selector(":scope > legend").ok().flatten())
        .and_then(|l| l.text_content())
        .map(|t| curto(&t))
        .unwrap_or_default()
}

/// O que está no campo. O valor de senha nunca é lido.
fn valor_de(elemento: &Element, tipo: &str) -> String {
    if let Some(e) = elemento.dyn_ref::<HtmlInputElement>() {
        match tipo {
            "password" | "checkbox" | "radio" => String::new(),
            "file" => e
                .files()
                .map(|f| {
                    (0..f.length())
                        .filter_map(|i| f.item(i))
                        .map(|a| a.name())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default(),
            _ => e.value(),
        }
    } else if let Some(e) = elemento.dyn_ref::<HtmlTextAreaElement>() {
        e.value()
    } else {
        elemento
            .dyn_ref::<HtmlSelectElement>()
            .map(escolhidos)
            .unwrap_or_default()
    }
}

fn opcoes_de(lista: &HtmlSelectElement) -> Vec<String> {
    let opcoes = lista.options();
    (0..opcoes.length())
        .filter_map(|i| opcoes.item(i)?.dyn_into::<HtmlOptionElement>().ok())
        // Opção apagada a pessoa também não consegue escolher.
        .filter(|o| !o.matches(":disabled").unwrap_or(true))
        .map(|o| o.text())
        .collect()
}

fn destino_do_envio(elemento: &Element) -> String {
    match (
        elemento.get_attribute("formaction"),
        formulario_de(elemento),
    ) {
        (Some(endereco), _) => endereco_ou_pagina(elemento, &endereco),
        (None, Some(formulario)) => destino_do_formulario(&formulario),
        (None, None) => endereco_ou_pagina(elemento, ""),
    }
}

/// Lido do atributo: `form.action` pode ser um campo com esse nome.
pub(crate) fn destino_do_formulario(formulario: &Element) -> String {
    let endereco = formulario.get_attribute("action").unwrap_or_default();
    endereco_ou_pagina(formulario, &endereco)
}

/// Endereço vazio é o da própria página.
fn endereco_ou_pagina(elemento: &Element, endereco: &str) -> String {
    if endereco.is_empty() {
        return elemento
            .owner_document()
            .and_then(|d| d.location()?.href().ok())
            .unwrap_or_default();
    }
    absoluto(elemento, endereco)
}

fn formulario_de(elemento: &Element) -> Option<HtmlFormElement> {
    if let Some(e) = elemento.dyn_ref::<HtmlInputElement>() {
        e.form()
    } else {
        elemento.dyn_ref::<HtmlButtonElement>()?.form()
    }
}

/// O endereço completo; se não dá para completar, como está escrito.
fn absoluto(elemento: &Element, endereco: &str) -> String {
    if endereco.is_empty() {
        return String::new();
    }
    elemento
        .base_uri()
        .ok()
        .flatten()
        .and_then(|base| Url::new_with_base(endereco, &base).ok())
        .map_or_else(|| endereco.to_string(), |u| u.href())
}
