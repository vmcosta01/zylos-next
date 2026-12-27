//! Extração de símbolos e usos de código Rust (tree-sitter-rust), andando na árvore uma vez.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use crate::tipos::{Tipagem, TipoEscrito};
use crate::{ErroGrafo, SimboloCru, TipoAresta, TipoSimbolo, UsoCru};

/// Símbolos, usos e o que o arquivo diz sobre tipos.
type Extraido = (Vec<SimboloCru>, Vec<UsoCru>, Tipagem);

/// Extrai definições e usos de um arquivo Rust.
pub(crate) fn extrair_rust(texto: &str) -> Result<Extraido, ErroGrafo> {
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
        escopos: vec![HashMap::new()],
        eu: None,
        genericos: Vec::new(),
        tipagem: Tipagem::default(),
    };
    cx.andar(arvore.root_node(), None);
    Ok((cx.simbolos, cx.usos, cx.tipagem))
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
    /// Variáveis à vista, do escopo de fora para o de dentro, com o tipo quando ele é claro.
    escopos: Vec<HashMap<String, Option<TipoEscrito>>>,
    /// O tipo de `self` no `impl` atual.
    eu: Option<String>,
    /// Parâmetros de tipo (`T`) à vista: não são nome de tipo nenhum.
    genericos: Vec<String>,
    tipagem: Tipagem,
}

/// Macros da biblioteca que avaliam os argumentos como expressões comuns.
const MACROS_COMUNS: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "dbg",
    "eprint",
    "eprintln",
    "format",
    "json",
    "panic",
    "print",
    "println",
    "vec",
    "write",
    "writeln",
];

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

    /// Anota o tipo de quem recebe a próxima chamada registrada.
    fn receptor(&mut self, tipo: Option<TipoEscrito>) {
        if let Some(tipo) = tipo {
            self.tipagem.receptores.insert(self.usos.len(), tipo);
        }
    }

    /// O tipo escrito, sem referência nem ponteiro dono (`&`, `Box`, `Arc`, `Rc`). `None` para
    /// genérico, `dyn Trait` e o que mais não disser qual é o tipo.
    fn tipo_escrito(&self, n: Node) -> Option<TipoEscrito> {
        let caminho = match n.kind() {
            "reference_type" => return self.tipo_escrito(n.child_by_field_name("type")?),
            "type_identifier" | "scoped_type_identifier" => self.txt(n),
            "generic_type" => {
                let base = self.txt(n.child_by_field_name("type")?);
                if matches!(ultimo(&base), "Box" | "Arc" | "Rc") {
                    let argumentos = n.child_by_field_name("type_arguments")?;
                    return self.tipo_escrito(argumentos.named_child(0)?);
                }
                base
            }
            _ => return None,
        };
        let primeiro = caminho.split("::").next()?;
        let caminho = match primeiro {
            "Self" if primeiro == caminho => self.eu.clone()?,
            "Self" => return None,
            _ if self.genericos.iter().any(|g| g == primeiro) || caminho.contains('<') => {
                return None
            }
            _ => caminho,
        };
        Some(TipoEscrito::Nome {
            caminho,
            com_argumentos: n.kind() == "generic_type",
        })
    }

    /// O tipo de uma expressão, quando ela mesma o deixa claro: variável de tipo conhecido, campo,
    /// `Tipo { .. }`, `Tipo::construtor()` e o que só embrulha uma dessas.
    fn tipo_do_valor(&self, n: Node) -> Option<TipoEscrito> {
        match n.kind() {
            "self" => self.nome_de_tipo(self.eu.clone()?),
            "identifier" => self.variavel(&self.txt(n)),
            "reference_expression" => self.tipo_do_valor(n.child_by_field_name("value")?),
            "parenthesized_expression" => self.tipo_do_valor(n.named_child(0)?),
            "field_expression" => {
                let de = self.tipo_do_valor(n.child_by_field_name("value")?)?;
                let campo = self.txt(n.child_by_field_name("field")?);
                Some(TipoEscrito::Campo(Box::new(de), campo))
            }
            "struct_expression" => {
                let nome = n.child_by_field_name("name")?;
                // `Enum::Variante { .. }` parece um tipo dentro de um módulo.
                let variante = nome
                    .child_by_field_name("path")
                    .is_some_and(|p| comeca_maiusculo(ultimo(&self.txt(p))));
                if variante {
                    return None;
                }
                self.tipo_escrito(nome)
            }
            "call_expression" => self.tipo_da_chamada(n),
            _ => None,
        }
    }

    fn tipo_da_chamada(&self, n: Node) -> Option<TipoEscrito> {
        let f = n.child_by_field_name("function")?;
        if f.kind() == "field_expression" {
            let clona = self.txt(f.child_by_field_name("field")?) == "clone";
            return clona.then(|| self.tipo_do_valor(f.child_by_field_name("value")?))?;
        }
        let nome = self.txt(f.child_by_field_name("name")?);
        let tipo = self.txt(f.child_by_field_name("path")?);
        if comeca_maiusculo(&nome) || !comeca_maiusculo(ultimo(&tipo)) || tipo.contains('<') {
            return None;
        }
        if matches!(ultimo(&tipo), "Box" | "Arc" | "Rc") {
            let dentro = n.child_by_field_name("arguments")?.named_child(0)?;
            let embrulha = matches!(nome.as_str(), "new" | "clone");
            return embrulha.then(|| self.tipo_do_valor(dentro))?;
        }
        let tipo = if tipo == "Self" {
            self.eu.clone()?
        } else {
            tipo
        };
        Some(TipoEscrito::Retorno(
            Box::new(self.nome_de_tipo(tipo)?),
            nome,
        ))
    }

    fn nome_de_tipo(&self, caminho: String) -> Option<TipoEscrito> {
        let primeiro = caminho.split("::").next()?;
        let generico = self.genericos.iter().any(|g| g == primeiro);
        (!generico).then_some(TipoEscrito::Nome {
            caminho,
            com_argumentos: false,
        })
    }

    fn variavel(&self, nome: &str) -> Option<TipoEscrito> {
        let escopos = self.escopos.iter().rev();
        escopos.filter_map(|e| e.get(nome)).next()?.clone()
    }

    /// Um nome novo cobre o de fora, com ou sem tipo claro.
    fn ligar(&mut self, padrao: Node, tipo: Option<TipoEscrito>) {
        let tipo = tipo.filter(|_| padrao.kind() == "identifier");
        let mut nomes = Vec::new();
        self.nomes_do_padrao(padrao, &mut nomes);
        if let Some(escopo) = self.escopos.last_mut() {
            escopo.extend(nomes.into_iter().map(|n| (n, tipo.clone())));
        }
    }

    fn nomes_do_padrao(&self, n: Node, saida: &mut Vec<String>) {
        if matches!(n.kind(), "identifier" | "shorthand_field_identifier") {
            saida.push(self.txt(n));
        }
        let mut c = n.walk();
        for f in n.named_children(&mut c) {
            self.nomes_do_padrao(f, saida);
        }
    }

    /// Parâmetros de função ou de closure: `x: Tipo` ou só `x`.
    fn ligar_parametros(&mut self, parametros: Node) {
        let mut c = parametros.walk();
        for p in parametros.named_children(&mut c) {
            let tipo = p
                .child_by_field_name("type")
                .and_then(|t| self.tipo_escrito(t));
            self.ligar(p.child_by_field_name("pattern").unwrap_or(p), tipo);
        }
    }

    /// Põe à vista os parâmetros de tipo de `n` e devolve quantos havia antes.
    fn abrir_genericos(&mut self, n: Node) -> usize {
        let antes = self.genericos.len();
        if let Some(lista) = n.child_by_field_name("type_parameters") {
            let mut c = lista.walk();
            for p in lista.named_children(&mut c) {
                // Em `T: Trait`, o nome vem primeiro.
                let nome = p
                    .child_by_field_name("name")
                    .or(p.named_child(0))
                    .unwrap_or(p);
                self.genericos.push(self.txt(nome));
            }
        }
        antes
    }

    fn campos_da_struct(&mut self, n: Node) {
        let (Some(dono), Some(corpo)) = (self.nome(n), n.child_by_field_name("body")) else {
            return;
        };
        let antes = self.abrir_genericos(n);
        let mut c = corpo.walk();
        // `struct Par(A, B)`: os campos são `0` e `1`.
        let tipos_sem_nome = corpo.children_by_field_name("type", &mut c);
        let mut campos: Vec<(String, Node)> = tipos_sem_nome
            .enumerate()
            .map(|(i, t)| (i.to_string(), t))
            .collect();
        for f in corpo.named_children(&mut c) {
            if let (Some(nome), Some(tipo)) = (self.nome(f), f.child_by_field_name("type")) {
                campos.push((nome, tipo));
            }
        }
        for (campo, tipo) in campos {
            if let Some(tipo) = self.tipo_escrito(tipo) {
                self.tipagem.campos.push((dono.clone(), campo, tipo));
            }
        }
        self.genericos.truncate(antes);
    }

    fn chamada(&mut self, f: Node) {
        match f.kind() {
            "identifier" => self.uso(self.txt(f), None, false, TipoAresta::Chama, f),
            "field_expression" => {
                if let Some(campo) = f.child_by_field_name("field") {
                    let objeto = f.child_by_field_name("value");
                    let qualificador = objeto
                        .filter(|v| v.kind() == "self")
                        .map(|_| "self".to_string());
                    if qualificador.is_none() {
                        let tipo = objeto.and_then(|v| self.tipo_do_valor(v));
                        self.receptor(tipo);
                    }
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

    fn importar(&mut self, apelido: String, prefixo: &Option<String>, nome: &str) {
        let caminho = match prefixo {
            Some(p) if !p.is_empty() => format!("{p}::{nome}"),
            _ => nome.to_string(),
        };
        self.tipagem.importados.insert(apelido, caminho);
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
                self.importar(nome.clone(), &prefixo, &nome);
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
                        self.importar(nome_txt.clone(), &q, &nome_txt);
                        self.uso(nome_txt, q, false, TipoAresta::Chama, nome);
                    }
                }
            }
            "use_as_clause" => {
                if let Some(p) = n.child_by_field_name("path") {
                    if let Some(apelido) = n.child_by_field_name("alias") {
                        let apelido = self.txt(apelido);
                        self.importar(apelido, &prefixo, &self.txt(p));
                    }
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
    /// Ficha `token_tree` aninhada é lida de novo (macro dentro de macro, parênteses). `comum`: os
    /// nomes ali dentro são as variáveis de fora, sem closure nem ligação nova no meio.
    fn chamadas_em_fichas(&mut self, arvore: Node, comum: bool) {
        let mut c = arvore.walk();
        let fichas: Vec<Node> = arvore.children(&mut c).collect();
        for (i, f) in fichas.iter().enumerate() {
            if f.kind() == "token_tree" {
                self.chamadas_em_fichas(*f, comum);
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
                    if comum && qualificador.is_none() {
                        let tipo = self.tipo_nas_fichas(&fichas[..i - 1]);
                        self.receptor(tipo);
                    }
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

    /// O tipo de `x` ou de `x.campo.campo`, a expressão que termina as fichas.
    fn tipo_nas_fichas(&self, fichas: &[Node]) -> Option<TipoEscrito> {
        let (ultima, antes) = fichas.split_last()?;
        if antes.last().is_some_and(|p| self.txt(*p) == ".") {
            let campo = matches!(ultima.kind(), "identifier" | "integer_literal");
            let de = self.tipo_nas_fichas(&antes[..antes.len() - 1])?;
            return campo.then(|| TipoEscrito::Campo(Box::new(de), self.txt(*ultima)));
        }
        let comeco = !antes.last().is_some_and(|p| self.txt(*p) == "::");
        if comeco && matches!(ultima.kind(), "identifier" | "self") {
            return self.tipo_do_valor(*ultima);
        }
        None
    }

    fn filhos(&mut self, n: Node, dono: Option<&str>) {
        let mut c = n.walk();
        for f in n.named_children(&mut c) {
            self.andar(f, dono);
        }
    }

    /// Os filhos de `n` num escopo só deles, em que os nomes de `padrao` já existem.
    fn num_escopo(&mut self, padrao: Option<Node>, partes: &[Option<Node>]) {
        self.escopos.push(HashMap::new());
        if let Some(p) = padrao {
            self.ligar(p, None);
        }
        for p in partes.iter().flatten() {
            self.andar(*p, None);
        }
        self.escopos.pop();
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
                    let antes = self.abrir_genericos(n);
                    let de_fora = std::mem::replace(&mut self.eu, tipo.clone());
                    self.andar(corpo, tipo.as_deref());
                    self.eu = de_fora;
                    self.genericos.truncate(antes);
                }
                return;
            }
            "trait_item" => {
                self.simbolo(n, TipoSimbolo::Trait, None);
                let nome = self.nome(n);
                if let Some(corpo) = n.child_by_field_name("body") {
                    let de_fora = self.eu.take();
                    self.andar(corpo, nome.as_deref());
                    self.eu = de_fora;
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
                let antes = self.abrir_genericos(n);
                let devolve = n.child_by_field_name("return_type");
                let devolve = devolve.and_then(|t| self.tipo_escrito(t));
                if let (Some(dono), Some(nome), Some(tipo)) = (dono, self.nome(n), devolve) {
                    self.tipagem.retornos.push((dono.to_string(), nome, tipo));
                }
                // Função aninhada não vê as variáveis da de fora.
                let de_fora = std::mem::replace(&mut self.escopos, vec![HashMap::new()]);
                if let Some(p) = n.child_by_field_name("parameters") {
                    self.ligar_parametros(p);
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
                self.escopos = de_fora;
                self.genericos.truncate(antes);
                return;
            }
            "block" => {
                self.escopos.push(HashMap::new());
                self.filhos(n, dono);
                self.escopos.pop();
                return;
            }
            "let_declaration" | "let_condition" => {
                // O valor ainda vê o nome antigo: `let x = x.trocar();`.
                self.filhos(n, dono);
                let valor = n.child_by_field_name("value");
                let tipo = match n.child_by_field_name("type") {
                    Some(t) => self.tipo_escrito(t),
                    None => valor.and_then(|v| self.tipo_do_valor(v)),
                };
                if let Some(padrao) = n.child_by_field_name("pattern") {
                    self.ligar(padrao, tipo);
                }
                return;
            }
            "closure_expression" => {
                self.escopos.push(HashMap::new());
                if let Some(p) = n.child_by_field_name("parameters") {
                    self.ligar_parametros(p);
                }
                self.filhos(n, dono);
                self.escopos.pop();
                return;
            }
            "for_expression" => {
                let campo = |c| n.child_by_field_name(c);
                self.num_escopo(None, &[campo("value")]);
                self.num_escopo(campo("pattern"), &[campo("body")]);
                return;
            }
            "if_expression" => {
                // O que o `if let` liga vale no bloco dele, e não no `else`.
                let campo = |c| n.child_by_field_name(c);
                self.num_escopo(None, &[campo("condition"), campo("consequence")]);
                self.num_escopo(None, &[campo("alternative")]);
                return;
            }
            "while_expression" => {
                let campo = |c| n.child_by_field_name(c);
                self.num_escopo(None, &[campo("condition"), campo("body")]);
                return;
            }
            "match_arm" => {
                let campo = |c| n.child_by_field_name(c);
                self.num_escopo(campo("pattern"), &[campo("pattern"), campo("value")]);
                return;
            }
            "struct_item" | "union_item" => {
                self.simbolo(n, TipoSimbolo::Struct, None);
                self.campos_da_struct(n);
            }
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
                let mut comum = false;
                if let Some(m) = n.child_by_field_name("macro") {
                    let nome = match m.kind() {
                        "scoped_identifier" => m.child_by_field_name("name").map(|x| self.txt(x)),
                        _ => Some(self.txt(m)),
                    };
                    if let Some(nome) = nome {
                        comum = MACROS_COMUNS.contains(&nome.as_str());
                        self.uso(nome, None, false, TipoAresta::Chama, m);
                    }
                }
                // O que está dentro do macro (`vec![a(1)]`, `assert_eq!(x.f(), 2)`) não vira
                // árvore de expressão: as chamadas saem da sequência de fichas.
                let mut c = n.walk();
                for f in n.named_children(&mut c) {
                    if f.kind() == "token_tree" {
                        // Closure ou `match` ali dentro pode cobrir uma variável de fora.
                        let liga = self.txt(f).contains(['|', '{']);
                        self.chamadas_em_fichas(f, comum && !liga);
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
        self.filhos(n, dono);
    }
}

/// Último segmento de um caminho: `sync::Arc` dá `Arc`.
fn ultimo(caminho: &str) -> &str {
    caminho.rsplit("::").next().unwrap_or(caminho)
}

fn comeca_maiusculo(nome: &str) -> bool {
    nome.starts_with(char::is_uppercase)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resumo(texto: &str) -> Vec<String> {
        let (s, u, _) = extrair_rust(texto).expect("extrai");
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
