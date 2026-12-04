//! Extração de símbolos e usos de código Rust (tree-sitter-rust), andando na árvore uma vez.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::{ErroGrafo, SimboloCru, TipoAresta, TipoSimbolo, UsoCru};

/// Extrai definições e usos de um arquivo Rust.
pub(crate) fn extrair_rust(texto: &str) -> Result<(Vec<SimboloCru>, Vec<UsoCru>), ErroGrafo> {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| ErroGrafo::Linguagem(format!("rust: {e}")))?;
    let arvore = parser
        .parse(texto, None)
        .ok_or_else(|| ErroGrafo::Linguagem("rust: o analisador não devolveu árvore".into()))?;
    let mut cx = Contexto {
        texto,
        simbolos: Vec::new(),
        usos: Vec::new(),
        tipos_vistos: HashSet::new(),
    };
    cx.andar(arvore.root_node(), None);
    Ok((cx.simbolos, cx.usos))
}

struct Contexto<'a> {
    texto: &'a str,
    simbolos: Vec<SimboloCru>,
    usos: Vec<UsoCru>,
    /// (linha, nome) de tipos já registrados como uso, para não repetir.
    tipos_vistos: HashSet<(usize, String)>,
}

fn linha_de(n: Node) -> usize {
    n.start_position().row + 1
}

impl Contexto<'_> {
    fn txt(&self, n: Node) -> String {
        n.utf8_text(self.texto.as_bytes()).unwrap_or("").to_string()
    }

    fn nome(&self, n: Node) -> Option<String> {
        n.child_by_field_name("name").map(|x| self.txt(x))
    }

    fn simbolo(&mut self, n: Node, tipo: TipoSimbolo, dono: Option<&str>) {
        if let Some(nome) = self.nome(n) {
            self.simbolos.push(SimboloCru {
                nome,
                tipo,
                linha: linha_de(n),
                linha_fim: n.end_position().row + 1,
                dono: dono.map(str::to_string),
            });
        }
    }

    fn uso(
        &mut self,
        nome_alvo: String,
        qualificador: Option<String>,
        metodo: bool,
        tipo: TipoAresta,
        n: Node,
    ) {
        if nome_alvo.is_empty() {
            return;
        }
        self.usos.push(UsoCru {
            nome_alvo,
            qualificador,
            metodo,
            tipo,
            linha: linha_de(n),
        });
    }

    /// Nome do tipo sem caminho nem genéricos: `fmt::Display` dá `Display`, `Conta<T>` dá `Conta`.
    fn nome_tipo(&self, n: Node) -> Option<String> {
        match n.kind() {
            "type_identifier" | "identifier" => Some(self.txt(n)),
            "scoped_type_identifier" | "scoped_identifier" => {
                n.child_by_field_name("name").map(|x| self.txt(x))
            }
            "generic_type" | "generic_type_with_turbofish" => n
                .child_by_field_name("type")
                .and_then(|t| self.nome_tipo(t)),
            "reference_type" | "pointer_type" => n
                .child_by_field_name("type")
                .and_then(|t| self.nome_tipo(t)),
            _ => None,
        }
    }

    /// Todo `type_identifier` dentro de `n` (assinatura de função) vira uso de tipo.
    fn tipos_em(&mut self, n: Node) {
        if n.kind() == "type_identifier" {
            let nome = self.txt(n);
            if nome != "Self" && self.tipos_vistos.insert((linha_de(n), nome.clone())) {
                self.uso(nome, None, false, TipoAresta::UsaTipo, n);
            }
            return;
        }
        let mut c = n.walk();
        for f in n.named_children(&mut c) {
            self.tipos_em(f);
        }
    }

    fn chamada(&mut self, f: Node) {
        match f.kind() {
            "identifier" => self.uso(self.txt(f), None, false, TipoAresta::Chama, f),
            "field_expression" => {
                if let Some(campo) = f.child_by_field_name("field") {
                    let qualificador = f
                        .child_by_field_name("value")
                        .filter(|v| v.kind() == "self")
                        .map(|_| "self".to_string());
                    self.uso(
                        self.txt(campo),
                        qualificador,
                        true,
                        TipoAresta::Chama,
                        campo,
                    );
                }
            }
            "scoped_identifier" => {
                if let Some(nome) = f.child_by_field_name("name") {
                    let qualificador = f.child_by_field_name("path").map(|p| self.txt(p));
                    self.uso(self.txt(nome), qualificador, false, TipoAresta::Chama, nome);
                }
            }
            "generic_function" => {
                if let Some(inner) = f.child_by_field_name("function") {
                    self.chamada(inner);
                }
            }
            _ => {}
        }
    }

    fn andar(&mut self, n: Node, dono: Option<&str>) {
        match n.kind() {
            "impl_item" => {
                let tipo = n
                    .child_by_field_name("type")
                    .and_then(|t| self.nome_tipo(t));
                if let Some(tr) = n.child_by_field_name("trait") {
                    if let Some(nome) = self.nome_tipo(tr) {
                        self.uso(nome, None, false, TipoAresta::Implementa, tr);
                    }
                }
                if let Some(corpo) = n.child_by_field_name("body") {
                    self.andar(corpo, tipo.as_deref());
                }
                return;
            }
            "trait_item" => {
                self.simbolo(n, TipoSimbolo::Trait, None);
                let nome = self.nome(n);
                if let Some(corpo) = n.child_by_field_name("body") {
                    self.andar(corpo, nome.as_deref());
                }
                return;
            }
            "function_item" | "function_signature_item" => {
                let tipo = if dono.is_some() {
                    TipoSimbolo::Metodo
                } else {
                    TipoSimbolo::Funcao
                };
                self.simbolo(n, tipo, dono);
                for campo in ["parameters", "return_type"] {
                    if let Some(p) = n.child_by_field_name(campo) {
                        self.tipos_em(p);
                    }
                }
                // Dentro do corpo, função aninhada não herda o dono.
                if let Some(corpo) = n.child_by_field_name("body") {
                    self.andar(corpo, None);
                }
                return;
            }
            "struct_item" | "union_item" => self.simbolo(n, TipoSimbolo::Struct, None),
            "enum_item" => self.simbolo(n, TipoSimbolo::Enum, None),
            "type_item" => self.simbolo(n, TipoSimbolo::Tipo, dono),
            "const_item" | "static_item" => self.simbolo(n, TipoSimbolo::Constante, dono),
            "macro_definition" => self.simbolo(n, TipoSimbolo::Macro, None),
            "mod_item" => {
                if n.child_by_field_name("body").is_some() {
                    self.simbolo(n, TipoSimbolo::Modulo, None);
                }
            }
            "call_expression" => {
                if let Some(f) = n.child_by_field_name("function") {
                    self.chamada(f);
                }
            }
            "macro_invocation" => {
                if let Some(m) = n.child_by_field_name("macro") {
                    let nome = match m.kind() {
                        "scoped_identifier" => m.child_by_field_name("name").map(|x| self.txt(x)),
                        _ => Some(self.txt(m)),
                    };
                    if let Some(nome) = nome {
                        self.uso(nome, None, false, TipoAresta::Chama, m);
                    }
                }
            }
            "struct_expression" => {
                if let Some(t) = n.child_by_field_name("name") {
                    if let Some(nome) = self.nome_tipo(t).filter(|x| x != "Self") {
                        self.uso(nome, None, false, TipoAresta::UsaTipo, t);
                    }
                }
            }
            _ => {}
        }
        let mut c = n.walk();
        for f in n.named_children(&mut c) {
            self.andar(f, dono);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resumo(texto: &str) -> Vec<String> {
        let (s, u) = extrair_rust(texto).expect("extrai");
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
    fn conta_com_impl_trait_macro_e_chamadas() {
        let codigo = "\
pub struct Conta { saldo: i64 }

impl Conta {
    pub fn novo() -> Self { Conta { saldo: 0 } }
    fn depositar(&mut self, v: Valor) {
        self.validar();
        outra::ajuda();
        println!(\"x\");
    }
}

trait Exibir { fn exibir(&self); }

impl<T> fmt::Display for Caixa<T> {}

impl Exibir for Conta {
    fn exibir(&self) {}
}

fn main() {
    let c = Conta::novo();
    c.depositar(Valor(1));
    f::<u8>();
}

mod interno { const LIMITE: u32 = 3; }
";
        let r = resumo(codigo);
        let esperado = [
            "S Conta Struct 1-1 None",
            "S novo Metodo 4-4 Some(\"Conta\")",
            "S depositar Metodo 5-9 Some(\"Conta\")",
            "S Exibir Trait 12-12 None",
            "S exibir Metodo 12-12 Some(\"Exibir\")",
            "S exibir Metodo 17-17 Some(\"Conta\")",
            "S main Funcao 20-24 None",
            "S interno Modulo 26-26 None",
            "S LIMITE Constante 26-26 None",
            "U Conta None m=false UsaTipo 4",
            "U Valor None m=false UsaTipo 5",
            "U validar Some(\"self\") m=true Chama 6",
            "U ajuda Some(\"outra\") m=false Chama 7",
            "U println None m=false Chama 8",
            "U Display None m=false Implementa 14",
            "U Exibir None m=false Implementa 16",
            "U novo Some(\"Conta\") m=false Chama 21",
            "U depositar None m=true Chama 22",
            "U Valor None m=false Chama 22",
            "U f None m=false Chama 23",
        ];
        for e in esperado {
            assert!(r.contains(&e.to_string()), "faltou {e:?} em {r:#?}");
        }
        assert_eq!(r.len(), esperado.len(), "{r:#?}");
    }
}
