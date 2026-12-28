//! Leitor de Java, C#, Kotlin e PHP (F85.10): as quatro têm classes com métodos, e só mudam os
//! nomes dos nós na árvore. A ideia de cobrir estas linguagens veio do spannercg (MIT).

use std::collections::HashSet;

use tree_sitter::Node;

use crate::ling_outras::{fim_de, linha_de, parsear, texto_no};
use crate::{ErroGrafo, Linguagem, SimboloCru, TipoAresta, TipoSimbolo, UsoCru};

type Lido = (Vec<SimboloCru>, Vec<UsoCru>);

/// Extrai símbolos e usos. Só recebe as quatro linguagens deste módulo.
pub(crate) fn extrair(l: Linguagem, texto: &str) -> Result<Lido, ErroGrafo> {
    let gramatica = match l {
        Linguagem::Java => tree_sitter_java::LANGUAGE.into(),
        Linguagem::CSharp => tree_sitter_c_sharp::LANGUAGE.into(),
        Linguagem::Kotlin => tree_sitter_kotlin_ng::LANGUAGE.into(),
        Linguagem::Php => tree_sitter_php::LANGUAGE_PHP.into(),
        outra => return Err(ErroGrafo::Linguagem(format!("{outra:?} não é daqui"))),
    };
    let arvore = parsear(gramatica, texto)?;
    let mut leitor = Leitor {
        l,
        texto,
        locais: HashSet::new(),
        propriedades: HashSet::new(),
        lido: Lido::default(),
    };
    if l == Linguagem::CSharp {
        leitor.nomes_do_csharp(arvore.root_node());
    }
    leitor.andar(arvore.root_node(), None);
    Ok(leitor.lido)
}

struct Leitor<'a> {
    l: Linguagem,
    texto: &'a str,
    /// Funções locais do arquivo (C#): `Local()` não é método do objeto.
    locais: HashSet<String>,
    /// Propriedades do arquivo (C#), que também começam por maiúscula: `Saldo.F()`.
    propriedades: HashSet<String>,
    lido: Lido,
}

/// O que está antes do ponto numa chamada.
enum Objeto {
    /// `this`, `self`, ou chamada solta dentro da classe.
    Proprio,
    Classe(String),
    /// Variável, resultado de outra chamada, `super`.
    Outro,
}

fn filhos(n: Node<'_>) -> Vec<Node<'_>> {
    n.named_children(&mut n.walk()).collect()
}

fn maiuscula(nome: &str) -> bool {
    nome.chars().next().is_some_and(char::is_uppercase)
}

impl Leitor<'_> {
    fn nomes_do_csharp(&mut self, n: Node) {
        if let Some(nome) = self.nome_de(n) {
            match n.kind() {
                "local_function_statement" => self.locais.insert(nome),
                "property_declaration" => self.propriedades.insert(nome),
                _ => false,
            };
        }
        for f in filhos(n) {
            self.nomes_do_csharp(f);
        }
    }

    fn nome_de(&self, n: Node) -> Option<String> {
        n.child_by_field_name("name")
            .map(|x| texto_no(x, self.texto))
    }

    /// Último nome, sem genéricos nem pacote: `a.b.Lista<X>` vira `Lista`.
    fn ultimo_nome(&self, n: Node) -> Option<String> {
        match n.kind() {
            "identifier" | "type_identifier" | "name" => Some(texto_no(n, self.texto)),
            "generic_type"
            | "scoped_type_identifier"
            | "generic_name"
            | "qualified_name"
            | "alias_qualified_name"
            | "user_type"
            | "field_access"
            | "member_access_expression"
            | "navigation_expression" => {
                let ultimo = filhos(n)
                    .into_iter()
                    .rfind(|f| !matches!(f.kind(), "type_arguments" | "type_argument_list"))?;
                self.ultimo_nome(ultimo)
            }
            _ => None,
        }
    }

    fn simbolo(&mut self, n: Node, nome: String, tipo: TipoSimbolo, dono: Option<&str>) {
        self.lido.0.push(SimboloCru {
            nome,
            tipo,
            linha: linha_de(n),
            linha_fim: fim_de(n),
            dono: dono.map(str::to_string),
        });
    }

    fn uso(&mut self, n: Node, nome_alvo: String, objeto: Option<Objeto>, tipo: TipoAresta) {
        let (qualificador, metodo) = match objeto {
            None => (None, false),
            Some(Objeto::Outro) => (None, true),
            Some(Objeto::Proprio) => (Some("this".to_string()), true),
            Some(Objeto::Classe(c)) => (Some(c), false),
        };
        self.lido.1.push(UsoCru {
            nome_alvo,
            qualificador,
            metodo,
            tipo,
            linha: linha_de(n),
        });
    }

    fn uso_de_tipo(&mut self, n: Node, tipo: TipoAresta) {
        if let Some(nome) = self.ultimo_nome(n) {
            self.uso(n, nome, None, tipo);
        }
    }

    /// Os tipos de `extends`, `implements`, `:` e do `use` dentro da classe (PHP).
    fn bases(&mut self, n: Node) {
        for f in filhos(n) {
            match f.kind() {
                "type_list" => self.bases(f),
                "delegation_specifier"
                | "constructor_invocation"
                | "explicit_delegation"
                | "primary_constructor_base_type" => {
                    // O tipo vem primeiro; o resto são argumentos.
                    let mut tipo = f;
                    while self.ultimo_nome(tipo).is_none() {
                        let Some(x) = tipo.named_child(0) else { break };
                        tipo = x;
                    }
                    self.uso_de_tipo(tipo, TipoAresta::Implementa);
                }
                _ => self.uso_de_tipo(f, TipoAresta::Implementa),
            }
        }
    }

    fn objeto(&self, n: Node) -> Objeto {
        match (n.kind(), texto_no(n, self.texto).as_str()) {
            ("this" | "this_expression", _)
            | ("variable_name", "$this")
            | ("relative_scope", "self" | "static") => return Objeto::Proprio,
            _ => {}
        }
        let Some(nome) = self.ultimo_nome(n) else {
            return Objeto::Outro;
        };
        // Tudo em maiúsculas é constante (`Moeda.REAL.sigla()`), não classe.
        if maiuscula(&nome)
            && (nome.chars().count() == 1 || nome.chars().any(char::is_lowercase))
            && !self.propriedades.contains(&nome)
        {
            Objeto::Classe(nome)
        } else {
            Objeto::Outro
        }
    }

    /// Chamada sem nada antes do nome.
    fn chamada_solta(&mut self, n: Node, classe: Option<&str>) {
        let Some(nome) = self.ultimo_nome(n) else {
            return;
        };
        if self.l == Linguagem::Kotlin && maiuscula(&nome) {
            self.uso(n, nome, None, TipoAresta::UsaTipo);
            return;
        }
        if nome == "nameof" && self.l == Linguagem::CSharp {
            return;
        }
        // No PHP o método pede `$this->`: sem ele, é função.
        let livre =
            classe.is_none() || self.l == Linguagem::Php || self.locais.contains(nome.as_str());
        let objeto = (!livre).then_some(Objeto::Proprio);
        self.uso(n, nome, objeto, TipoAresta::Chama);
    }

    fn chamada_em(&mut self, objeto: Option<Node>, nome: Option<Node>) {
        let Some(nome) = nome else { return };
        let Some(alvo) = self.ultimo_nome(nome) else {
            return;
        };
        let objeto = objeto.map_or(Objeto::Outro, |o| self.objeto(o));
        self.uso(nome, alvo, Some(objeto), TipoAresta::Chama);
    }

    /// `Juros::aplicar`, `this::anotar` e `Conta::new` (Java).
    fn referencia_a_metodo(&mut self, n: Node) {
        let Some(objeto) = n.named_child(0) else {
            return;
        };
        match n.child(n.child_count().saturating_sub(1)) {
            Some(u) if u.kind() == "new" => self.uso_de_tipo(objeto, TipoAresta::UsaTipo),
            ultimo => self.chamada_em(Some(objeto), ultimo),
        }
    }

    fn chamada(&mut self, n: Node, classe: Option<&str>) {
        match n.kind() {
            "method_invocation" => {
                let (objeto, nome) = (
                    n.child_by_field_name("object"),
                    n.child_by_field_name("name"),
                );
                match (objeto, nome) {
                    (None, Some(nome)) => self.chamada_solta(nome, classe),
                    _ => self.chamada_em(objeto, nome),
                }
            }
            "member_call_expression" | "nullsafe_member_call_expression" => self.chamada_em(
                n.child_by_field_name("object"),
                n.child_by_field_name("name"),
            ),
            "scoped_call_expression" => self.chamada_em(
                n.child_by_field_name("scope"),
                n.child_by_field_name("name"),
            ),
            // Kotlin não dá nome ao campo da função: é o primeiro filho.
            _ => {
                let Some(f) = n
                    .child_by_field_name("function")
                    .or_else(|| n.named_child(0))
                else {
                    return;
                };
                match f.kind() {
                    "member_access_expression" => self.chamada_em(
                        f.child_by_field_name("expression"),
                        f.child_by_field_name("name"),
                    ),
                    "member_binding_expression" => {
                        self.chamada_em(None, f.child_by_field_name("name"));
                    }
                    "navigation_expression" => {
                        let partes = filhos(f);
                        self.chamada_em(partes.first().copied(), partes.last().copied());
                    }
                    _ => self.chamada_solta(f, classe),
                }
            }
        }
    }

    /// `class`, `interface` e `enum class` são o mesmo nó no Kotlin.
    fn tipo_kotlin(&self, n: Node) -> TipoSimbolo {
        let mut c = n.walk();
        for f in n.children(&mut c) {
            match f.kind() {
                "interface" => return TipoSimbolo::Interface,
                "modifiers"
                    if texto_no(f, self.texto)
                        .split_whitespace()
                        .any(|m| m == "enum") =>
                {
                    return TipoSimbolo::Enum
                }
                _ => {}
            }
        }
        TipoSimbolo::Classe
    }

    /// Declaração que abre uma classe em volta do que vem dentro.
    fn tipo_de_classe(&self, n: Node) -> Option<TipoSimbolo> {
        Some(match n.kind() {
            "class_declaration" if self.l == Linguagem::Kotlin => self.tipo_kotlin(n),
            "class_declaration" | "record_declaration" | "object_declaration" => {
                TipoSimbolo::Classe
            }
            "struct_declaration" => TipoSimbolo::Struct,
            "interface_declaration" | "annotation_type_declaration" => TipoSimbolo::Interface,
            "trait_declaration" => TipoSimbolo::Trait,
            "enum_declaration" => TipoSimbolo::Enum,
            _ => return None,
        })
    }

    /// Dono de uma função do Kotlin: o tipo que ela estende (`fun Conta.dobrar()`) ou a classe.
    fn dono_kotlin(&self, n: Node, classe: Option<&str>) -> Option<String> {
        let nome = n.child_by_field_name("name")?;
        nome.prev_named_sibling()
            .filter(|r| r.kind() == "user_type")
            .and_then(|r| self.ultimo_nome(r))
            .or_else(|| classe.map(str::to_string))
    }

    fn andar(&mut self, n: Node, classe: Option<&str>) {
        let nome = self.nome_de(n);
        if let (Some(tipo), Some(nome)) = (self.tipo_de_classe(n), &nome) {
            self.simbolo(n, nome.clone(), tipo, None);
            for f in filhos(n) {
                self.andar(f, Some(nome));
            }
            return;
        }
        let mut dentro = classe.map(str::to_string);
        match (n.kind(), nome) {
            (
                "method_declaration"
                | "constructor_declaration"
                | "compact_constructor_declaration",
                Some(nome),
            ) => self.simbolo(n, nome, TipoSimbolo::Metodo, classe),
            // O corpo da propriedade do C# chama outras funções.
            ("property_declaration", Some(nome)) if self.l == Linguagem::CSharp => {
                self.simbolo(n, nome, TipoSimbolo::Metodo, classe);
            }
            ("secondary_constructor", _) => {
                self.simbolo(n, "constructor".into(), TipoSimbolo::Metodo, classe);
            }
            ("local_function_statement" | "function_definition", Some(nome)) => {
                self.simbolo(n, nome, TipoSimbolo::Funcao, None);
            }
            ("function_declaration", Some(nome)) => {
                dentro = self.dono_kotlin(n, classe);
                let tipo = match dentro {
                    Some(_) => TipoSimbolo::Metodo,
                    None => TipoSimbolo::Funcao,
                };
                self.simbolo(n, nome, tipo, dentro.as_deref());
            }
            ("delegate_declaration", Some(nome)) => {
                self.simbolo(n, nome, TipoSimbolo::Tipo, None);
            }
            ("type_alias", _) => {
                if let Some(t) = n.child_by_field_name("type") {
                    self.simbolo(n, texto_no(t, self.texto), TipoSimbolo::Tipo, None);
                }
            }
            (
                "superclass"
                | "super_interfaces"
                | "extends_interfaces"
                | "base_list"
                | "base_clause"
                | "class_interface_clause"
                | "delegation_specifiers"
                | "use_declaration",
                _,
            ) => self.bases(n),
            ("object_creation_expression", _) => {
                let tipo = n.child_by_field_name("type").or_else(|| n.named_child(0));
                if let Some(tipo) = tipo {
                    self.uso_de_tipo(tipo, TipoAresta::UsaTipo);
                }
            }
            (
                "method_invocation"
                | "invocation_expression"
                | "call_expression"
                | "function_call_expression"
                | "member_call_expression"
                | "nullsafe_member_call_expression"
                | "scoped_call_expression",
                _,
            ) => self.chamada(n, classe),
            ("method_reference", _) => self.referencia_a_metodo(n),
            _ => {}
        }
        for f in filhos(n) {
            self.andar(f, dentro.as_deref());
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// `qualificador.nome` de cada chamada; `?` é objeto qualquer, sem nada é função livre.
    fn chamadas(l: Linguagem, texto: &str) -> Vec<String> {
        let (_, usos) = extrair(l, texto).unwrap();
        usos.into_iter()
            .filter(|u| u.tipo == TipoAresta::Chama)
            .map(|u| match (u.qualificador, u.metodo) {
                (Some(q), _) => format!("{q}.{}", u.nome_alvo),
                (None, true) => format!("?.{}", u.nome_alvo),
                (None, false) => u.nome_alvo,
            })
            .collect()
    }

    #[test]
    fn referencia_a_metodo_do_java() {
        let t = "class A { void f() { usar(Juros::aplicar); usar(this::g); usar(x::h); \
                 usar(Conta::new); super.f(); Moeda.REAL.sigla(); } }";
        assert_eq!(
            chamadas(Linguagem::Java, t),
            [
                "this.usar",
                "Juros.aplicar",
                "this.usar",
                "this.g",
                "this.usar",
                "?.h",
                "this.usar",
                "?.f",
                "?.sigla"
            ]
        );
    }

    #[test]
    fn propriedade_e_base_do_csharp() {
        let t = "class A { public Caixa Caixa { get; } void F() { Caixa.Abrir(); base.F(); \
                 Exemplo.Banco.Juros.Aplicar(); var n = nameof(F); } }";
        assert_eq!(
            chamadas(Linguagem::CSharp, t),
            ["?.Abrir", "?.F", "Juros.Aplicar"]
        );
    }

    #[test]
    fn super_do_kotlin_e_parent_do_php() {
        assert_eq!(
            chamadas(Linguagem::Kotlin, "class A { fun f() { super.f(); g() } }"),
            ["?.f", "this.g"]
        );
        assert_eq!(
            chamadas(
                Linguagem::Php,
                "<?php class A { function f() { parent::f(); static::g(); h(); } }"
            ),
            ["?.f", "this.g", "h"]
        );
    }
}
