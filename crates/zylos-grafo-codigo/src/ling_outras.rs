//! Extratores de Python, TypeScript/TSX, JavaScript e Go.

use streaming_iterator::StreamingIterator;
use tree_sitter::{Node, Parser, Query, Tree};

use crate::{ErroGrafo, SimboloCru, TipoAresta, TipoSimbolo, UsoCru};

/// Compila e roda o parser da linguagem dada.
pub(crate) fn parsear(lang: tree_sitter::Language, texto: &str) -> Result<Tree, ErroGrafo> {
    let mut parser = Parser::new();
    parser
        .set_language(&lang)
        .map_err(|e| ErroGrafo::Linguagem(format!("falha ao configurar parser: {e}")))?;
    parser
        .parse(texto, None)
        .ok_or_else(|| ErroGrafo::Linguagem("falha ao parsear arquivo".to_string()))
}

/// Texto do nó, aparado até 160 chars.
pub(crate) fn texto_no(node: Node, texto: &str) -> String {
    let mut s = node
        .utf8_text(texto.as_bytes())
        .unwrap_or("")
        .trim()
        .to_string();
    if s.chars().count() > 160 {
        s = s.chars().take(157).collect::<String>() + "...";
    }
    s
}

/// Nome do último segmento de um caminho qualificado.
fn ultimo_segmento(nome: &str) -> String {
    nome.rsplit("::")
        .next()
        .unwrap_or(nome)
        .rsplit('.')
        .next()
        .unwrap_or(nome)
        .to_string()
}

// ---------- Python ----------

/// Retorna o nome da classe se a definição (de que `node` é o nome) está no corpo de uma
/// classe. Uma função definida dentro de outra função não é método, mesmo dentro de classe.
fn dono_python(node: Node, texto: &str) -> Option<String> {
    // `node` é o nome; o pai é a própria `function_definition`: a busca começa acima dela.
    let mut atual = node.parent()?.parent()?;
    loop {
        match atual.kind() {
            "function_definition" => return None,
            "class_definition" => {
                return atual
                    .child_by_field_name("name")
                    .map(|n| texto_no(n, texto));
            }
            _ => {}
        }
        atual = atual.parent()?;
    }
}

pub(crate) fn extrair_python(texto: &str) -> Result<(Vec<SimboloCru>, Vec<UsoCru>), ErroGrafo> {
    let arvore = parsear(tree_sitter_python::LANGUAGE.into(), texto)?;
    let mut simbolos = Vec::new();
    let mut usos = Vec::new();

    // Chamadas: `call function: (identifier) @id` e `call function: (attribute) @attr`
    let q_chama = Query::new(
        &tree_sitter_python::LANGUAGE.into(),
        "(call function: (identifier) @id)\n(call function: (attribute) @attr)",
    )
    .map_err(|e| ErroGrafo::Linguagem(format!("query python invalida: {e}")))?;
    let q_def = Query::new(
        &tree_sitter_python::LANGUAGE.into(),
        "(function_definition name: (identifier) @fn)\n(class_definition name: (identifier) @cl)\n(class_definition superclasses: (argument_list (identifier) @base))",
    )
    .map_err(|e| ErroGrafo::Linguagem(format!("query python invalida: {e}")))?;

    let mut cursor = tree_sitter::QueryCursor::new();
    let mut it = cursor.matches(&q_def, arvore.root_node(), texto.as_bytes());
    while let Some(m) = it.next() {
        for cap in m.captures() {
            let nome = texto_no(cap.node, texto);
            let linha = cap.node.start_position().row + 1;
            match cap.node.parent().map(|p| p.kind()).unwrap_or("") {
                "function_definition" => {
                    let def = cap.node.parent().unwrap();
                    let dono = dono_python(cap.node, texto);
                    let tipo = if dono.is_some() {
                        TipoSimbolo::Metodo
                    } else {
                        TipoSimbolo::Funcao
                    };
                    simbolos.push(SimboloCru {
                        nome,
                        tipo,
                        linha,
                        linha_fim: def.end_position().row + 1,
                        dono,
                    });
                }
                "class_definition" => {
                    let def = cap.node.parent().unwrap();
                    simbolos.push(SimboloCru {
                        nome,
                        tipo: TipoSimbolo::Classe,
                        linha,
                        linha_fim: def.end_position().row + 1,
                        dono: None,
                    });
                }
                "argument_list" => {
                    usos.push(UsoCru {
                        nome_alvo: nome,
                        qualificador: None,
                        metodo: false,
                        tipo: TipoAresta::Implementa,
                        linha,
                    });
                }
                _ => {}
            }
        }
    }

    let mut it = cursor.matches(&q_chama, arvore.root_node(), texto.as_bytes());
    while let Some(m) = it.next() {
        for cap in m.captures() {
            let node = cap.node;
            let linha = node.start_position().row + 1;
            if node.kind() == "identifier" {
                usos.push(UsoCru {
                    nome_alvo: texto_no(node, texto),
                    qualificador: None,
                    metodo: false,
                    tipo: TipoAresta::Chama,
                    linha,
                });
            } else {
                // attribute: object.attribute
                let objeto = node.child_by_field_name("object");
                let atributo = node.child_by_field_name("attribute");
                let qualificador = objeto.map(|o| texto_no(o, texto)).filter(|t| t == "self");
                let nome = atributo
                    .map(|a| texto_no(a, texto))
                    .unwrap_or_else(|| texto_no(node, texto));
                usos.push(UsoCru {
                    nome_alvo: ultimo_segmento(&nome),
                    qualificador,
                    metodo: true,
                    tipo: TipoAresta::Chama,
                    linha,
                });
            }
        }
    }

    Ok((simbolos, usos))
}

// ---------- TypeScript / JavaScript ----------

/// Extrai símbolos e usos de TS (tsx habilita LANGUAGE_TSX).
pub(crate) fn extrair_typescript(
    texto: &str,
    tsx: bool,
) -> Result<(Vec<SimboloCru>, Vec<UsoCru>), ErroGrafo> {
    let lang: tree_sitter::Language = if tsx {
        tree_sitter_typescript::LANGUAGE_TSX.into()
    } else {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
    };
    extrair_ts_js(lang, texto)
}

pub(crate) fn extrair_javascript(texto: &str) -> Result<(Vec<SimboloCru>, Vec<UsoCru>), ErroGrafo> {
    extrair_ts_js(tree_sitter_javascript::LANGUAGE.into(), texto)
}

/// TS e JS têm a mesma forma de árvore para o que interessa aqui: anda nela uma vez.
fn extrair_ts_js(
    lang: tree_sitter::Language,
    texto: &str,
) -> Result<(Vec<SimboloCru>, Vec<UsoCru>), ErroGrafo> {
    let arvore = parsear(lang, texto)?;
    let mut simbolos = Vec::new();
    let mut usos = Vec::new();
    andar_ts_js(arvore.root_node(), texto, None, &mut simbolos, &mut usos);
    Ok((simbolos, usos))
}

pub(crate) fn linha_de(n: Node) -> usize {
    n.start_position().row + 1
}

pub(crate) fn fim_de(n: Node) -> usize {
    n.end_position().row + 1
}

fn andar_ts_js(
    n: Node,
    texto: &str,
    classe: Option<&str>,
    simbolos: &mut Vec<SimboloCru>,
    usos: &mut Vec<UsoCru>,
) {
    let nome_de = |n: Node| n.child_by_field_name("name").map(|x| texto_no(x, texto));
    let mut nova_classe: Option<String> = None;
    match n.kind() {
        "function_declaration" | "generator_function_declaration" => {
            if let Some(nome) = nome_de(n) {
                simbolos.push(SimboloCru {
                    nome,
                    tipo: TipoSimbolo::Funcao,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: None,
                });
            }
        }
        "class_declaration" | "abstract_class_declaration" | "class" => {
            if let Some(nome) = nome_de(n) {
                simbolos.push(SimboloCru {
                    nome: nome.clone(),
                    tipo: TipoSimbolo::Classe,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: None,
                });
                nova_classe = Some(nome);
            }
        }
        "extends_clause" | "implements_clause" | "class_heritage" => {
            // `class A extends B implements C`: B e C (JS põe a expressão direto em class_heritage).
            let mut c = n.walk();
            for f in n.named_children(&mut c) {
                if matches!(f.kind(), "identifier" | "type_identifier") {
                    usos.push(UsoCru {
                        nome_alvo: texto_no(f, texto),
                        qualificador: None,
                        metodo: false,
                        tipo: TipoAresta::Implementa,
                        linha: linha_de(f),
                    });
                } else if f.kind() == "generic_type" {
                    if let Some(b) = f.child_by_field_name("name") {
                        usos.push(UsoCru {
                            nome_alvo: texto_no(b, texto),
                            qualificador: None,
                            metodo: false,
                            tipo: TipoAresta::Implementa,
                            linha: linha_de(b),
                        });
                    }
                }
            }
        }
        "method_definition" | "abstract_method_signature" => {
            if let Some(nome) = nome_de(n) {
                simbolos.push(SimboloCru {
                    nome,
                    tipo: TipoSimbolo::Metodo,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: classe.map(str::to_string),
                });
            }
        }
        "interface_declaration" => {
            if let Some(nome) = nome_de(n) {
                simbolos.push(SimboloCru {
                    nome,
                    tipo: TipoSimbolo::Interface,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: None,
                });
            }
        }
        "type_alias_declaration" => {
            if let Some(nome) = nome_de(n) {
                simbolos.push(SimboloCru {
                    nome,
                    tipo: TipoSimbolo::Tipo,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: None,
                });
            }
        }
        "variable_declarator" => {
            let e_funcao = n.child_by_field_name("value").is_some_and(|v| {
                matches!(
                    v.kind(),
                    "arrow_function" | "function_expression" | "function"
                )
            });
            if let (true, Some(nome)) = (e_funcao, nome_de(n)) {
                simbolos.push(SimboloCru {
                    nome,
                    tipo: TipoSimbolo::Funcao,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: None,
                });
            }
        }
        "call_expression" | "new_expression" => {
            let campo = if n.kind() == "call_expression" {
                "function"
            } else {
                "constructor"
            };
            let tipo = if n.kind() == "call_expression" {
                TipoAresta::Chama
            } else {
                TipoAresta::UsaTipo
            };
            if let Some(f) = n.child_by_field_name(campo) {
                match f.kind() {
                    "identifier" => usos.push(UsoCru {
                        nome_alvo: texto_no(f, texto),
                        qualificador: None,
                        metodo: false,
                        tipo,
                        linha: linha_de(f),
                    }),
                    "member_expression" => {
                        if let Some(prop) = f.child_by_field_name("property") {
                            let obj = f.child_by_field_name("object");
                            let qualificador = obj
                                .filter(|o| o.kind() == "this")
                                .map(|_| "this".to_string());
                            usos.push(UsoCru {
                                nome_alvo: texto_no(prop, texto),
                                qualificador,
                                metodo: tipo == TipoAresta::Chama,
                                tipo,
                                linha: linha_de(prop),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    let dono = nova_classe.as_deref().or(classe);
    let mut c = n.walk();
    for f in n.named_children(&mut c) {
        andar_ts_js(f, texto, dono, simbolos, usos);
    }
}

// ---------- Go ----------

pub(crate) fn extrair_go(texto: &str) -> Result<(Vec<SimboloCru>, Vec<UsoCru>), ErroGrafo> {
    let arvore = parsear(tree_sitter_go::LANGUAGE.into(), texto)?;
    let mut simbolos = Vec::new();
    let mut usos = Vec::new();
    andar_go(arvore.root_node(), texto, &mut simbolos, &mut usos);
    Ok((simbolos, usos))
}

/// Tipo do receptor de `func (c *Conta) X()`: `Conta`, sem `*` nem genéricos.
fn receptor_go(metodo: Node, texto: &str) -> Option<String> {
    let lista = metodo.child_by_field_name("receiver")?;
    let mut c = lista.walk();
    let param = lista
        .named_children(&mut c)
        .find(|p| p.kind() == "parameter_declaration")?;
    let tipo = param.child_by_field_name("type")?;
    let t = texto_no(tipo, texto);
    let t = t.trim_start_matches('*');
    Some(t.split('[').next().unwrap_or(t).trim().to_string())
}

fn andar_go(n: Node, texto: &str, simbolos: &mut Vec<SimboloCru>, usos: &mut Vec<UsoCru>) {
    let nome_de = |n: Node| n.child_by_field_name("name").map(|x| texto_no(x, texto));
    match n.kind() {
        "function_declaration" => {
            if let Some(nome) = nome_de(n) {
                simbolos.push(SimboloCru {
                    nome,
                    tipo: TipoSimbolo::Funcao,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: None,
                });
            }
        }
        "method_declaration" => {
            if let Some(nome) = nome_de(n) {
                simbolos.push(SimboloCru {
                    nome,
                    tipo: TipoSimbolo::Metodo,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: receptor_go(n, texto),
                });
            }
        }
        "type_spec" | "type_alias" => {
            if let Some(nome) = nome_de(n) {
                let tipo = match n.child_by_field_name("type").map(|t| t.kind()) {
                    Some("struct_type") => TipoSimbolo::Struct,
                    Some("interface_type") => TipoSimbolo::Interface,
                    _ => TipoSimbolo::Tipo,
                };
                simbolos.push(SimboloCru {
                    nome,
                    tipo,
                    linha: linha_de(n),
                    linha_fim: fim_de(n),
                    dono: None,
                });
            }
        }
        "call_expression" => {
            if let Some(f) = n.child_by_field_name("function") {
                match f.kind() {
                    "identifier" => usos.push(UsoCru {
                        nome_alvo: texto_no(f, texto),
                        qualificador: None,
                        metodo: false,
                        tipo: TipoAresta::Chama,
                        linha: linha_de(f),
                    }),
                    "selector_expression" => {
                        if let Some(campo) = f.child_by_field_name("field") {
                            usos.push(UsoCru {
                                nome_alvo: texto_no(campo, texto),
                                qualificador: f
                                    .child_by_field_name("operand")
                                    .map(|o| texto_no(o, texto)),
                                metodo: true,
                                tipo: TipoAresta::Chama,
                                linha: linha_de(campo),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        "composite_literal" => {
            if let Some(t) = n
                .child_by_field_name("type")
                .filter(|t| t.kind() == "type_identifier")
            {
                usos.push(UsoCru {
                    nome_alvo: texto_no(t, texto),
                    qualificador: None,
                    metodo: false,
                    tipo: TipoAresta::UsaTipo,
                    linha: linha_de(t),
                });
            }
        }
        _ => {}
    }
    let mut c = n.walk();
    for f in n.named_children(&mut c) {
        andar_go(f, texto, simbolos, usos);
    }
}

// ---------- Testes ----------
#[cfg(test)]
mod testes {
    use super::*;

    /// Uma linha por símbolo (`S`) e por uso (`U`), para comparar de uma vez.
    fn resumo(r: Result<(Vec<SimboloCru>, Vec<UsoCru>), ErroGrafo>) -> Vec<String> {
        let (s, u) = r.expect("extrai");
        let mut v: Vec<String> = s
            .iter()
            .map(|x| {
                format!(
                    "S {} {:?} {}-{} {:?}",
                    x.nome, x.tipo, x.linha, x.linha_fim, x.dono
                )
            })
            .collect();
        v.extend(u.iter().map(|x| {
            format!(
                "U {} {:?} m={} {:?} {}",
                x.nome_alvo, x.qualificador, x.metodo, x.tipo, x.linha
            )
        }));
        v
    }

    #[test]
    fn python_classes_metodos_heranca_e_chamadas() {
        let codigo = "class Conta:\n    def depositar(self):\n        self.validar()\n        registrar()\n\ndef registrar():\n    pass\n\nclass Poupanca(Conta):\n    pass\n";
        assert_eq!(
            resumo(extrair_python(codigo)),
            [
                "S Conta Classe 1-4 None",
                "S depositar Metodo 2-4 Some(\"Conta\")",
                "S registrar Funcao 6-7 None",
                "S Poupanca Classe 9-10 None",
                "U Conta None m=false Implementa 9",
                "U validar Some(\"self\") m=true Chama 3",
                "U registrar None m=false Chama 4",
            ]
        );
    }

    #[test]
    fn python_funcao_aninhada_nao_e_metodo() {
        let codigo = "class C:\n    def m(self):\n        def interna():\n            pass\n";
        assert_eq!(
            resumo(extrair_python(codigo)),
            [
                "S C Classe 1-4 None",
                "S m Metodo 2-4 Some(\"C\")",
                "S interna Funcao 3-4 None",
            ]
        );
    }

    #[test]
    fn typescript_interface_tipo_classe_heranca_e_new() {
        let codigo = "interface Pagavel {\n  pagar(): void;\n}\n\ntype Valor = number;\n\nclass Conta extends Base implements Pagavel {\n  saldo: number = 0;\n\n  depositar(v: number): void {\n    this.registrar(v);\n    registrar();\n  }\n}\n\nfunction registrar(): void {}\n\nconst criar = () => 0;\n\nconst c = new Conta();\n";
        assert_eq!(
            resumo(extrair_typescript(codigo, false)),
            [
                "S Pagavel Interface 1-3 None",
                "S Valor Tipo 5-5 None",
                "S Conta Classe 7-14 None",
                "S depositar Metodo 10-13 Some(\"Conta\")",
                "S registrar Funcao 16-16 None",
                "S criar Funcao 18-18 None",
                "U Base None m=false Implementa 7",
                "U Pagavel None m=false Implementa 7",
                "U registrar Some(\"this\") m=true Chama 11",
                "U registrar None m=false Chama 12",
                "U Conta None m=false UsaTipo 20",
            ]
        );
    }

    #[test]
    fn javascript_funcao_classe_e_flecha() {
        let codigo = "function ola() {\n  mundo();\n}\n\nclass Animal extends Ser {\n  falar() {\n    this.mover();\n  }\n}\n\nconst mover = () => 0;\n";
        assert_eq!(
            resumo(extrair_javascript(codigo)),
            [
                "S ola Funcao 1-3 None",
                "S Animal Classe 5-9 None",
                "S falar Metodo 6-8 Some(\"Animal\")",
                "S mover Funcao 11-11 None",
                "U mundo None m=false Chama 2",
                "U Ser None m=false Implementa 5",
                "U mover Some(\"this\") m=true Chama 7",
            ]
        );
    }

    #[test]
    fn go_struct_interface_alias_receptor_e_seletor() {
        let codigo = "package banco\n\nimport \"fmt\"\n\ntype Conta struct {\n    saldo int\n}\n\ntype Pagador interface {\n    Pagar()\n}\n\ntype Alias int\n\nfunc (c *Conta) Depositar(v int) {\n    fmt.Println(v)\n    c.registrar()\n}\n\nfunc Abrir() {\n    Novo()\n}\n";
        assert_eq!(
            resumo(extrair_go(codigo)),
            [
                "S Conta Struct 5-7 None",
                "S Pagador Interface 9-11 None",
                "S Alias Tipo 13-13 None",
                "S Depositar Metodo 15-18 Some(\"Conta\")",
                "S Abrir Funcao 20-22 None",
                "U Println Some(\"fmt\") m=true Chama 16",
                "U registrar Some(\"c\") m=true Chama 17",
                "U Novo None m=false Chama 21",
            ]
        );
    }

    #[test]
    fn tsx_tambem_analisa() {
        let r = resumo(extrair_typescript(
            "function Botao() {\n  return <b onClick={() => ir()} />;\n}\n",
            true,
        ));
        assert!(r.contains(&"S Botao Funcao 1-3 None".to_string()), "{r:?}");
        assert!(
            r.contains(&"U ir None m=false Chama 2".to_string()),
            "{r:?}"
        );
    }
}
