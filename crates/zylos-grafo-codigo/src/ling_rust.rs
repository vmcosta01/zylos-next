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
        locais: Vec::new(),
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
    /// Nomes ligados localmente na função atual (parâmetros, `let`, parâmetros de closure):
    /// argumento com um desses nomes é variável, não função passada como valor.
    locais: Vec<HashSet<String>>,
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

    /// Nomes ligados dentro de `n`: padrões de parâmetro, `let`, closure, `for`, `match`, `if let`.
    fn ligacoes_em(&self, n: Node, saida: &mut HashSet<String>) {
        if let Some(padrao) = n.child_by_field_name("pattern") {
            self.identificadores(padrao, saida);
        }
        if n.kind() == "closure_parameters" {
            self.identificadores(n, saida);
        }
        let mut c = n.walk();
        for f in n.named_children(&mut c) {
            // Função aninhada tem as próprias ligações.
            if f.kind() != "function_item" {
                self.ligacoes_em(f, saida);
            }
        }
    }

    fn identificadores(&self, n: Node, saida: &mut HashSet<String>) {
        if n.kind() == "identifier" {
            saida.insert(self.txt(n));
            return;
        }
        let mut c = n.walk();
        for f in n.named_children(&mut c) {
            self.identificadores(f, saida);
        }
    }

    /// `use a::b::{C, d as e}`: cada nome importado vira uso, com o caminho como qualificador.
    fn usos_do_use(&mut self, n: Node, prefixo: Option<String>) {
        let junta = |p: &Option<String>, s: String| match p {
            Some(p) if !p.is_empty() => format!("{p}::{s}"),
            _ => s,
        };
        match n.kind() {
            "use_declaration" => {
                if let Some(arg) = n.child_by_field_name("argument") {
                    self.usos_do_use(arg, prefixo);
                }
            }
            "identifier" | "type_identifier" => {
                let nome = self.txt(n);
                self.uso(
                    nome,
                    prefixo.filter(|p| !p.is_empty()),
                    false,
                    TipoAresta::Chama,
                    n,
                );
            }
            "scoped_identifier" => {
                if let Some(nome) = n.child_by_field_name("name") {
                    let caminho = n.child_by_field_name("path").map(|p| self.txt(p));
                    let q = caminho.map(|c| junta(&prefixo, c)).or(prefixo);
                    let nome_txt = self.txt(nome);
                    if nome_txt != "self" {
                        self.uso(nome_txt, q, false, TipoAresta::Chama, nome);
                    }
                }
            }
            "use_as_clause" => {
                if let Some(p) = n.child_by_field_name("path") {
                    self.usos_do_use(p, prefixo);
                }
            }
            "scoped_use_list" => {
                let caminho = n.child_by_field_name("path").map(|p| self.txt(p));
                let novo = caminho.map(|c| junta(&prefixo, c)).or(prefixo);
                if let Some(lista) = n.child_by_field_name("list") {
                    self.usos_do_use(lista, novo);
                }
            }
            "use_list" => {
                let mut c = n.walk();
                for f in n.named_children(&mut c) {
                    self.usos_do_use(f, prefixo.clone());
                }
            }
            _ => {}
        }
    }

    /// Chamadas numa sequência de fichas de macro: `nome (`, `a::b::nome (` e `x.nome (`.
    /// Ficha `token_tree` aninhada é lida de novo (macro dentro de macro, parênteses).
    fn chamadas_em_fichas(&mut self, arvore: Node) {
        let mut c = arvore.walk();
        let fichas: Vec<Node> = arvore.children(&mut c).collect();
        for (i, f) in fichas.iter().enumerate() {
            if f.kind() == "token_tree" {
                self.chamadas_em_fichas(*f);
                continue;
            }
            if f.kind() != "identifier" {
                continue;
            }
            // Componente no `view!` do Leptos: `<Painel ... />` ou `<a::b::Painel ... />`.
            if self.txt(*f).starts_with(|c: char| c.is_ascii_uppercase()) {
                let mut partes = Vec::new();
                let mut j = i;
                while j >= 2
                    && self.txt(fichas[j - 1]) == "::"
                    && self
                        .txt(fichas[j - 2])
                        .chars()
                        .all(|ch| ch.is_alphanumeric() || ch == '_')
                {
                    partes.push(self.txt(fichas[j - 2]));
                    j -= 2;
                }
                if j > 0 && self.txt(fichas[j - 1]) == "<" {
                    partes.reverse();
                    let qualificador = (!partes.is_empty()).then(|| partes.join("::"));
                    self.uso(self.txt(*f), qualificador, false, TipoAresta::Chama, *f);
                    continue;
                }
            }
            let abre = fichas
                .get(i + 1)
                .is_some_and(|p| p.kind() == "token_tree" && self.txt(*p).starts_with('('));
            if !abre {
                continue;
            }
            let nome = self.txt(*f);
            let anterior = |k: usize| {
                i.checked_sub(k)
                    .and_then(|j| fichas.get(j))
                    .map(|x| self.txt(*x))
            };
            match anterior(1).as_deref() {
                Some(".") => {
                    let qualificador =
                        (anterior(2).as_deref() == Some("self")).then(|| "self".to_string());
                    self.uso(nome, qualificador, true, TipoAresta::Chama, *f);
                }
                Some("::") => {
                    // Junta `a::b::` para trás.
                    let mut partes = Vec::new();
                    let mut k = 2;
                    while let Some(p) = anterior(k) {
                        if p == "::" {
                            k += 1;
                            continue;
                        }
                        if p.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
                            && anterior(k - 1).as_deref() == Some("::")
                        {
                            partes.push(p);
                            k += 1;
                        } else {
                            break;
                        }
                    }
                    partes.reverse();
                    let qualificador = (!partes.is_empty()).then(|| partes.join("::"));
                    self.uso(nome, qualificador, false, TipoAresta::Chama, *f);
                }
                Some("fn") | Some("!") => {}
                _ => self.uso(nome, None, false, TipoAresta::Chama, *f),
            }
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
                let mut locais = HashSet::new();
                if let Some(p) = n.child_by_field_name("parameters") {
                    self.ligacoes_em(p, &mut locais);
                }
                if let Some(corpo) = n.child_by_field_name("body") {
                    self.ligacoes_em(corpo, &mut locais);
                    self.locais.push(locais);
                    self.andar(corpo, None);
                    self.locais.pop();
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
                // Função passada como valor (`get(listar)`, `map(tratar)`): também é uso dela.
                if let Some(args) = n.child_by_field_name("arguments") {
                    let mut c = args.walk();
                    for a in args.named_children(&mut c) {
                        match a.kind() {
                            "identifier" => {
                                let nome = self.txt(a);
                                if !self.locais.iter().any(|l| l.contains(&nome)) {
                                    self.uso(nome, None, false, TipoAresta::Chama, a);
                                }
                            }
                            "scoped_identifier" => self.chamada(a),
                            _ => {}
                        }
                    }
                }
            }
            "use_declaration" => {
                self.usos_do_use(n, None);
                return;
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
                // O que está dentro do macro (`vec![a(1)]`, `assert_eq!(x.f(), 2)`) não vira
                // árvore de expressão: as chamadas saem da sequência de fichas.
                let mut c = n.walk();
                for f in n.named_children(&mut c) {
                    if f.kind() == "token_tree" {
                        self.chamadas_em_fichas(f);
                    }
                }
                return;
            }
            "struct_expression" => {
                if let Some(t) = n.child_by_field_name("name") {
                    let nome = self.nome_tipo(t);
                    if let Some(nome) = nome.clone().filter(|x| x != "Self") {
                        self.uso(nome, None, false, TipoAresta::UsaTipo, t);
                    }
                    // `Tipo { .., ..Default::default() }` chama o `default` de `Tipo`.
                    let tipo = match nome.as_deref() {
                        Some("Self") => dono.map(str::to_string),
                        outro => outro.map(str::to_string),
                    };
                    if let (Some(tipo), Some(corpo)) = (tipo, n.child_by_field_name("body")) {
                        let mut c = corpo.walk();
                        for campo in corpo.named_children(&mut c) {
                            if campo.kind() != "base_field_initializer" {
                                continue;
                            }
                            let Some(ch) = campo.named_child(0) else {
                                continue;
                            };
                            let Some(func) = ch.child_by_field_name("function") else {
                                continue;
                            };
                            if ch.kind() == "call_expression"
                                && self.txt(func).split_whitespace().collect::<String>()
                                    == "Default::default"
                            {
                                let alvo = func.child_by_field_name("name").unwrap_or(func);
                                self.uso(
                                    "default".to_string(),
                                    Some(tipo.clone()),
                                    false,
                                    TipoAresta::Chama,
                                    alvo,
                                );
                            }
                        }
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
        println!(\"{}\", formata(Conta::novo()));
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
            "U formata None m=false Chama 8",
            "U novo Some(\"Conta\") m=false Chama 8",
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
