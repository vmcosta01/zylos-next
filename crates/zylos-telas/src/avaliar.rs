//! Do programa à tela: referências, contas, conferência dos campos e erros (seções 2, 3 e 8).
//!
//! Um erro tira o menor pedaço possível, e o resto da tela continua.

use crate::biblioteca::{Biblioteca, Param, Tipo};
use crate::funcoes::nativa;
use crate::tipos::{Acao, Componente, Erro, Expr, Operador, Programa, Valor};
use crate::valor::{binario, campo_de, indice_de, para_numero, para_texto, verdade};
use std::collections::{BTreeMap, BTreeSet};

/// Contas aninhadas ao máximo; a mais dá nulo. O texto vem de um modelo e não estoura a pilha.
const FUNDO: usize = 200;

/// Contas ao todo numa tela: linhas que se repetem umas às outras dobram a cada nível.
const CONTAS: usize = 200_000;

/// Código do erro de um campo que a resposta da consulta não trouxe.
pub const CAMPO_FALTOU: &str = "missing-field";

/// O valor de cada `$nome`.
pub type Estado = BTreeMap<String, Valor>;

/// A tela pronta para desenhar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tela {
    pub raiz: Option<Componente>,
    pub erros: Vec<Erro>,
    /// Nomes usados que nenhuma linha define, ou que fecham um círculo.
    pub por_resolver: BTreeSet<String>,
    /// Linhas que a tela não usa.
    pub orfas: BTreeSet<String>,
}

/// O que é preciso para calcular uma expressão.
#[derive(Clone, Copy)]
pub struct Contexto<'a> {
    pub programa: &'a Programa,
    pub biblioteca: &'a Biblioteca,
    pub estado: &'a Estado,
    /// O que cada consulta ou mudança já devolveu.
    pub resultados: &'a BTreeMap<String, Valor>,
}

/// Os argumentos, se a linha inteira for `Query(...)` ou `Mutation(...)`.
pub(crate) fn chamada<'e>(e: &'e Expr, nome: &str) -> Option<&'e [Expr]> {
    match e {
        Expr::Componente(n, args) if n == nome => Some(args),
        _ => None,
    }
}

fn eh_chamada(e: &Expr) -> bool {
    matches!(e, Expr::Componente(n, _) if n == "Query" || n == "Mutation")
}

/// Nomes de linhas e `$variáveis` que as expressões usam, direto ou por outras linhas.
pub(crate) fn alcance<'e>(
    p: &'e Programa,
    de: impl IntoIterator<Item = &'e Expr>,
) -> BTreeSet<String> {
    let mut vistos = BTreeSet::new();
    let mut pilha: Vec<&Expr> = de.into_iter().collect();
    while let Some(e) = pilha.pop() {
        match e {
            Expr::Valor(_) => {}
            Expr::Ref(n) => {
                if vistos.insert(n.clone()) {
                    pilha.extend(p.linha(n));
                }
            }
            Expr::Estado(n) => {
                vistos.insert(n.clone());
            }
            Expr::Lista(l) | Expr::Componente(_, l) | Expr::Funcao(_, l) => pilha.extend(l),
            Expr::Objeto(o) => pilha.extend(o.iter().map(|(_, e)| e)),
            Expr::Nao(a) | Expr::Menos(a) | Expr::Campo(a, _) => pilha.push(a),
            Expr::Atribuir(n, a) => {
                vistos.insert(n.clone());
                pilha.push(a);
            }
            Expr::Binario(_, a, b) | Expr::Indice(a, b) => pilha.extend([&**a, &**b]),
            Expr::Escolha(a, b, c) => pilha.extend([&**a, &**b, &**c]),
        }
    }
    vistos
}

/// O que a ferramenta e os argumentos de uma consulta usam. O valor de espera não conta.
pub(crate) fn alcance_da_consulta(p: &Programa, args: &[Expr]) -> BTreeSet<String> {
    alcance(p, args.iter().take(2))
}

/// O valor inicial de cada variável. As que ninguém declarou começam nulas.
pub fn estado_inicial(p: &Programa) -> Estado {
    let (vazia, nada) = (Biblioteca::default(), BTreeMap::new());
    let mut estado = Estado::new();
    for l in p.linhas.iter().filter(|l| l.nome.starts_with('$')) {
        if eh_chamada(&l.expr) {
            continue;
        }
        let ctx = Contexto {
            programa: p,
            biblioteca: &vazia,
            estado: &estado,
            resultados: &nada,
        };
        let mut a = Avaliador::novo(ctx);
        a.so_padrao = true;
        let v = match a.valor(&l.expr) {
            Valor::Acoes(_) | Valor::Componente(_) => Valor::Nulo,
            v => v,
        };
        estado.insert(l.nome.clone(), v);
    }
    for n in alcance(p, p.linhas.iter().map(|l| &l.expr)) {
        if n.starts_with('$') && p.linha(&n).is_none() {
            estado.entry(n).or_insert(Valor::Nulo);
        }
    }
    estado
}

impl<'a> Contexto<'a> {
    /// Monta a tela. Erro só aparece quando o texto terminou: antes, ele pode ser só a metade.
    pub fn montar(self, terminou: bool) -> Tela {
        let p = self.programa;
        let mut tela = Tela::default();
        if p.linhas.is_empty() {
            if terminou && p.tem_texto {
                tela.erros
                    .push(erro("parse-failed", "nenhuma linha `nome = valor`"));
            }
            return tela;
        }
        let tem_root = p.linha("root").is_some();
        let raiz = self.biblioteca.raiz.as_deref();
        let entrada = p.linhas.iter().find(|l| match (tem_root, raiz) {
            (true, _) => l.nome == "root",
            (false, Some(r)) => !l.nome.starts_with('$') && chamada(&l.expr, r).is_some(),
            (false, None) => false,
        });
        let mut a = Avaliador::novo(self);
        if let Some(l) = entrada {
            if let Some(Valor::Componente(c)) = a.linha(&l.nome) {
                tela.raiz = Some(c);
            }
            let usadas = alcance(p, [&l.expr]);
            let orfas = p.linhas.iter().filter(|o| {
                o.nome != l.nome
                    && !o.nome.starts_with('$')
                    && !eh_chamada(&o.expr)
                    && !usadas.contains(&o.nome)
            });
            tela.orfas = orfas.map(|o| o.nome.clone()).collect();
        }
        if !tem_root || tela.raiz.is_none() {
            let mut e = erro(
                "no-root",
                "a tela precisa da linha `root` com um componente",
            );
            if tem_root && !matches!(entrada.map(|l| &l.expr), Some(Expr::Valor(_))) {
                e.origem = "runtime";
            }
            a.erros.push(e);
        }
        for l in &p.linhas {
            let args = chamada(&l.expr, "Query");
            if args.is_some_and(|args| alcance_da_consulta(p, args).contains(&l.nome)) {
                let mut e = erro("query-cycle", "consultas que dependem umas das outras");
                e.linha = Some(l.nome.clone());
                a.erros.push(e);
            }
        }
        tela.por_resolver = a.por_resolver;
        if terminou {
            tela.erros = a.erros;
        }
        tela
    }

    /// Calcula uma expressão solta, como o argumento de uma ação na hora do clique.
    pub fn calcular(self, e: &Expr) -> Valor {
        Avaliador::novo(self).valor(e)
    }

    /// Os argumentos de uma ação da casa, pelo nome do campo. `None` se algum não serve.
    pub(crate) fn campos_da_acao(self, acao: &Acao) -> Option<Vec<(String, Valor)>> {
        let params = self.biblioteca.acoes.get(&acao.nome)?;
        let mut a = Avaliador::novo(self);
        let valores = a.conferir(params, &acao.args, true)?;
        let nomes = params.iter().map(|p| p.nome.clone());
        Some(nomes.zip(valores).collect())
    }
}

fn erro(codigo: &'static str, mensagem: impl Into<String>) -> Erro {
    Erro {
        origem: "parser",
        codigo,
        linha: None,
        componente: None,
        caminho: None,
        mensagem: mensagem.into(),
    }
}

/// O valor já estava escrito no texto, sem depender de nada.
fn escrito(e: &Expr) -> bool {
    match e {
        Expr::Valor(_) => true,
        Expr::Lista(l) => l.iter().all(escrito),
        Expr::Objeto(o) => o.iter().all(|(_, e)| escrito(e)),
        _ => false,
    }
}

struct Avaliador<'a> {
    ctx: Contexto<'a>,
    erros: Vec<Erro>,
    por_resolver: BTreeSet<String>,
    /// As linhas em volta da conta atual: a última é onde o erro está.
    pilha: Vec<String>,
    fundo: usize,
    contas: usize,
    /// Valor inicial de variável: consulta e ação valem nulo.
    so_padrao: bool,
}

impl<'a> Avaliador<'a> {
    fn novo(ctx: Contexto<'a>) -> Self {
        Self {
            ctx,
            erros: Vec::new(),
            por_resolver: BTreeSet::new(),
            pilha: Vec::new(),
            fundo: 0,
            contas: 0,
            so_padrao: false,
        }
    }

    /// A mesma linha usada em dois lugares dá o mesmo erro duas vezes: fica um.
    fn erro(&mut self, mut e: Erro) {
        e.linha = self.pilha.last().cloned();
        if !self.erros.contains(&e) {
            self.erros.push(e);
        }
    }

    fn valor(&mut self, e: &Expr) -> Valor {
        self.calcular(e, false).unwrap_or(Valor::Nulo)
    }

    /// `None` = não há nada ali: nome sem linha, ou componente que caiu. `direto` = a expressão é
    /// o argumento inteiro de um componente ou o item inteiro de uma lista.
    fn calcular(&mut self, e: &Expr, direto: bool) -> Option<Valor> {
        if self.fundo >= FUNDO || self.contas >= CONTAS {
            return None;
        }
        self.fundo += 1;
        self.contas += 1;
        let v = self.passo(e, direto);
        self.fundo -= 1;
        v
    }

    fn passo(&mut self, e: &Expr, direto: bool) -> Option<Valor> {
        Some(match e {
            Expr::Valor(v) => v.clone(),
            Expr::Ref(n) => return self.linha(n),
            Expr::Estado(n) => self.ctx.estado.get(n).cloned().unwrap_or(Valor::Nulo),
            Expr::Lista(l) => {
                Valor::Lista(l.iter().filter_map(|e| self.calcular(e, true)).collect())
            }
            Expr::Objeto(o) => {
                Valor::Objeto(o.iter().map(|(n, e)| (n.clone(), self.valor(e))).collect())
            }
            Expr::Componente(n, _) if n == "Query" || n == "Mutation" => {
                if direto {
                    let m = format!("{n} só vale como a linha inteira");
                    self.erro(erro("inline-reserved", m));
                }
                return None;
            }
            Expr::Componente(n, args) => return self.componente(n, args),
            Expr::Funcao(n, args) => self.funcao(n, args),
            Expr::Nao(a) => Valor::Logico(!verdade(&self.sondar(a))),
            Expr::Menos(a) => Valor::Numero(-para_numero(&self.valor(a))),
            Expr::Binario(op, a, b) => {
                let antes = self.erros.len();
                let a = match op {
                    Operador::E => self.sondar(a),
                    _ => self.valor(a),
                };
                let decide = match op {
                    Operador::Ou => verdade(&a),
                    Operador::E => !verdade(&a),
                    _ => false,
                };
                if decide {
                    return Some(a);
                }
                let depois = self.erros.len();
                let b = self.valor(b);
                // `q.campo || outro` já prevê a falta, se o outro tem o que mostrar.
                if *op == Operador::Ou && !vazio(&b) {
                    self.perdoar(antes..depois);
                }
                binario(*op, &a, &b)
            }
            Expr::Escolha(c, sim, nao) => {
                let ramo = if verdade(&self.sondar(c)) { sim } else { nao };
                return self.calcular(ramo, false);
            }
            Expr::Campo(a, n) => {
                let base = self.valor(a);
                self.conferir_campo(a, &base, n);
                campo_de(&base, n)
            }
            Expr::Indice(a, i) => indice_de(&self.valor(a), &self.valor(i)),
            Expr::Atribuir(_, a) => self.valor(a),
        })
    }

    /// Uma pergunta sobre o valor (`q.erro ? a : b`): campo ausente é uma das respostas.
    fn sondar(&mut self, e: &Expr) -> Valor {
        let antes = self.erros.len();
        let v = self.valor(e);
        self.perdoar(antes..self.erros.len());
        v
    }

    /// Tira os avisos de campo que faltou entre os erros desse trecho.
    fn perdoar(&mut self, trecho: std::ops::Range<usize>) {
        let novos: Vec<Erro> = self.erros.drain(trecho.clone()).collect();
        let ficam = novos.into_iter().filter(|e| e.codigo != CAMPO_FALTOU);
        self.erros.splice(trecho.start..trecho.start, ficam);
    }

    /// Campo lido da resposta de uma consulta que não o trouxe. Sem o aviso, a tabela sairia
    /// vazia como se não houvesse nada a mostrar.
    fn conferir_campo(&mut self, de: &Expr, base: &Valor, campo: &str) {
        let Some(veio) = o_que_veio(base, campo) else {
            return;
        };
        let Some(consulta) = self.consulta_de(de, 0) else {
            return;
        };
        let m = format!("a consulta `{consulta}` não trouxe o campo `{campo}`; trouxe {veio}");
        let mut e = erro(CAMPO_FALTOU, m);
        e.origem = "query";
        e.componente = Some(consulta);
        e.caminho = Some(campo.to_string());
        self.erro(e);
    }

    /// A consulta já respondida de onde a expressão tira o valor, direto ou por outras linhas.
    fn consulta_de(&self, e: &Expr, fundo: usize) -> Option<String> {
        if fundo >= FUNDO {
            return None;
        }
        match e {
            Expr::Ref(n) => {
                let linha = self.ctx.programa.linha(n)?;
                if chamada(linha, "Query").is_some() {
                    return self.ctx.resultados.contains_key(n).then(|| n.clone());
                }
                self.consulta_de(linha, fundo + 1)
            }
            Expr::Campo(a, _) | Expr::Indice(a, _) => self.consulta_de(a, fundo + 1),
            Expr::Funcao(f, args) if ["Filter", "Sort", "First", "Last"].contains(&f.as_str()) => {
                self.consulta_de(args.first()?, fundo + 1)
            }
            _ => None,
        }
    }

    fn linha(&mut self, nome: &str) -> Option<Valor> {
        let expr = self.ctx.programa.linha(nome);
        let Some(expr) = expr.filter(|_| !self.pilha.iter().any(|n| n == nome)) else {
            self.por_resolver.insert(nome.to_string());
            return None;
        };
        if eh_chamada(expr) {
            if self.so_padrao {
                return Some(Valor::Nulo);
            }
            if let Some(v) = self.ctx.resultados.get(nome) {
                return Some(v.clone());
            }
        }
        if chamada(expr, "Mutation").is_some() {
            return Some(situacao("idle", Valor::Nulo, Valor::Nulo));
        }
        self.pilha.push(nome.to_string());
        let v = match chamada(expr, "Query") {
            Some(args) => Some(args.get(2).map_or(Valor::Nulo, |e| self.valor(e))),
            None => self.calcular(expr, true),
        };
        self.pilha.pop();
        v
    }

    fn componente(&mut self, nome: &str, args: &[Expr]) -> Option<Valor> {
        let Some(params) = self.ctx.biblioteca.componentes.get(nome) else {
            let nomes: Vec<&str> = self
                .ctx
                .biblioteca
                .componentes
                .keys()
                .map(String::as_str)
                .collect();
            let m = format!("não há o componente {nome}; há {}", nomes.join(", "));
            let mut e = erro("unknown-component", m);
            e.componente = Some(nome.to_string());
            self.erro(e);
            return None;
        };
        let assinatura = self.ctx.biblioteca.assinatura(nome).unwrap_or_default();
        let falha = |codigo, caminho: String| {
            let mut e = erro(
                codigo,
                format!("{} em {nome}. Assinatura: {assinatura}", motivo(codigo)),
            );
            e.componente = Some(nome.to_string());
            e.caminho = (!caminho.is_empty()).then_some(caminho);
            e
        };
        if args.len() > params.len() {
            self.erro(falha("excess-args", String::new()));
        }
        let mut props = Vec::new();
        let mut inteiro = true;
        for (i, p) in params.iter().enumerate() {
            let arg = args.get(i);
            if let (true, Some(Expr::Estado(n))) = (p.liga, arg) {
                props.push((p.nome.clone(), Valor::Ligacao(n.clone())));
                continue;
            }
            let calculado = arg.and_then(|e| self.calcular(e, true));
            let caminho = format!("/{}", p.nome);
            let codigo = match calculado {
                None | Some(Valor::Nulo) if p.aceita_nulo || !p.obrigatorio => {
                    props.extend(p.padrao.clone().map(|v| (p.nome.clone(), v)));
                    continue;
                }
                None if arg.is_none() => "missing-required",
                None | Some(Valor::Nulo) => "null-required",
                Some(v) if p.tipo.aceita(&v) => {
                    let mut maus = Vec::new();
                    let v = so_os_que_servem(&p.tipo, v, &caminho, &mut maus);
                    for c in maus {
                        self.erro(falha("type-mismatch", c));
                    }
                    props.push((p.nome.clone(), v));
                    continue;
                }
                Some(_) => "type-mismatch",
            };
            if let Some(v) = &p.padrao {
                props.push((p.nome.clone(), v.clone()));
                if codigo != "type-mismatch" {
                    continue;
                }
            }
            self.erro(falha(codigo, caminho));
            inteiro &= !p.obrigatorio || p.padrao.is_some();
        }
        inteiro.then(|| {
            Valor::Componente(Componente {
                tipo: nome.to_string(),
                linha: self.pilha.last().cloned().unwrap_or_default(),
                props,
            })
        })
    }

    fn funcao(&mut self, nome: &str, args: &[Expr]) -> Valor {
        match nome {
            "Each" => return self.cada(args),
            // Uma ação dentro da outra vira uma lista só; o que não é ação cai.
            "Action" => {
                let itens = match args.first().map(|e| self.valor(e)) {
                    Some(Valor::Lista(l)) => l,
                    Some(v) => vec![v],
                    None => vec![],
                };
                let acoes = itens.into_iter().filter_map(|v| match v {
                    Valor::Acoes(a) => Some(a),
                    _ => None,
                });
                return Valor::Acoes(acoes.flatten().collect());
            }
            "Set" | "Reset" | "Run" | "ToAssistant" | "OpenUrl" => {
                return Valor::Acoes(vec![Acao {
                    nome: nome.to_string(),
                    args: args.to_vec(),
                }]);
            }
            _ => {}
        }
        if let Some(params) = self.ctx.biblioteca.acoes.get(nome) {
            let serve = self.conferir(params, args, true).is_some();
            let acao = serve.then(|| Acao {
                nome: nome.to_string(),
                args: args.iter().take(params.len()).cloned().collect(),
            });
            return Valor::Acoes(acao.into_iter().collect());
        }
        if let Some((params, corpo)) = self.ctx.biblioteca.funcoes.get(nome) {
            let valores = self.conferir(params, args, false);
            return valores.map_or(Valor::Nulo, |v| corpo(&v));
        }
        let valores: Vec<Valor> = args.iter().map(|e| self.valor(e)).collect();
        if let ("Filter" | "Sort", [lista, Valor::Texto(campo), ..]) = (nome, &valores[..]) {
            let primeiro = campo.split('.').next().unwrap_or_default();
            self.conferir_campo(&args[0], lista, primeiro);
        }
        nativa(nome, &valores).unwrap_or_else(|| {
            self.erro(erro("unknown-function", format!("não há a função @{nome}")));
            Valor::Nulo
        })
    }

    /// Confere os argumentos de uma função ou ação da casa. `None` = a chamada não vale. Numa
    /// ação (`rigida`), até um opcional errado a desfaz.
    fn conferir(&mut self, params: &[Param], args: &[Expr], rigida: bool) -> Option<Vec<Valor>> {
        if args.len() > params.len() {
            self.erro(erro("excess-args", motivo("excess-args")));
        }
        let mut valores = Vec::new();
        let mut vale = true;
        for (i, p) in params.iter().enumerate() {
            let arg = args.get(i);
            let v = arg.map_or(Valor::Nulo, |e| self.valor(e));
            let literal = arg.is_none_or(escrito);
            let nulo = v == Valor::Nulo;
            if nulo && (p.aceita_nulo || !p.obrigatorio || p.padrao.is_some()) {
                valores.push(p.padrao.clone().unwrap_or(Valor::Nulo));
                continue;
            }
            if !nulo && p.tipo.aceita(&v) {
                valores.push(v);
                continue;
            }
            let codigo = match (nulo, arg) {
                (true, None) => "missing-required",
                (true, _) => "null-required",
                _ => "type-mismatch",
            };
            // Vazio que só se soube agora (variável sem valor) não é erro de quem escreveu.
            if literal {
                self.erro(erro(codigo, format!("{} em {}", motivo(codigo), p.nome)));
            } else if !nulo {
                let mut e = erro("runtime-error", format!("{} em {}", motivo(codigo), p.nome));
                e.origem = "runtime";
                self.erro(e);
            }
            vale &= !rigida && (!p.obrigatorio || p.padrao.is_some());
            valores.push(p.padrao.clone().unwrap_or(Valor::Nulo));
        }
        vale.then_some(valores)
    }

    /// `@Each(lista, "nome", modelo)`: o item entra no modelo antes de qualquer conta, e assim uma
    /// ação guarda o item dela.
    fn cada(&mut self, args: &[Expr]) -> Valor {
        let (Some(Valor::Lista(itens)), [_, nome, modelo, ..]) =
            (args.first().map(|e| self.valor(e)), args)
        else {
            return Valor::Lista(vec![]);
        };
        let nome = match nome {
            Expr::Ref(n) => n.clone(),
            e => para_texto(&self.valor(e)),
        };
        // Dentro do modelo o item já é um valor solto: a conferência é aqui, na lista inteira.
        let itens = Valor::Lista(itens);
        let mut campos = Vec::new();
        campos_do_item(modelo, &nome, &mut campos);
        for campo in campos {
            self.conferir_campo(&args[0], &itens, campo);
        }
        let Valor::Lista(itens) = itens else {
            return Valor::Lista(vec![]);
        };
        let prontos = itens
            .into_iter()
            .filter_map(|v| self.calcular(&trocar(modelo, &nome, &v), true));
        Valor::Lista(prontos.collect())
    }
}

/// Os campos do item que o modelo de um `@Each` mostra. Os que ele só testa ficam de fora.
fn campos_do_item<'e>(e: &'e Expr, nome: &str, campos: &mut Vec<&'e str>) {
    match e {
        Expr::Campo(a, campo) => match &**a {
            Expr::Ref(n) if n == nome => campos.push(campo),
            a => campos_do_item(a, nome, campos),
        },
        Expr::Funcao(_, l) | Expr::Lista(l) | Expr::Componente(_, l) => {
            for e in l {
                campos_do_item(e, nome, campos);
            }
        }
        Expr::Objeto(o) => {
            for (_, e) in o {
                campos_do_item(e, nome, campos);
            }
        }
        Expr::Escolha(_, a, b) | Expr::Indice(a, b) => {
            campos_do_item(a, nome, campos);
            campos_do_item(b, nome, campos);
        }
        Expr::Binario(op, a, b) => {
            let mostra = match op {
                Operador::E => false,
                Operador::Ou => matches!(&**b, Expr::Valor(v) if vazio(v)),
                _ => true,
            };
            if mostra {
                campos_do_item(a, nome, campos);
            }
            campos_do_item(b, nome, campos);
        }
        Expr::Menos(a) | Expr::Atribuir(_, a) => campos_do_item(a, nome, campos),
        Expr::Valor(_) | Expr::Ref(_) | Expr::Estado(_) | Expr::Nao(_) => {}
    }
}

/// O que a resposta tem no lugar do campo, ou `None` se o campo está lá. Lista vazia e valor nulo
/// não provam falta: pode ser só que não há nada.
fn o_que_veio(base: &Valor, campo: &str) -> Option<String> {
    let nomes = || {
        let mut nomes = Vec::new();
        caminhos(base, "", 0, &mut nomes);
        if nomes.is_empty() {
            return "um valor sem campos".to_string();
        }
        nomes.sort_unstable();
        nomes.join(", ")
    };
    match base {
        Valor::Objeto(o) if o.iter().any(|(n, _)| n == campo) => None,
        Valor::Objeto(_) => Some(nomes()),
        Valor::Lista(l) => {
            let tem = |v: &Valor| match v {
                Valor::Objeto(o) => o.iter().any(|(n, _)| n == campo),
                Valor::Lista(d) => campo.parse::<usize>().is_ok_and(|i| i < d.len()),
                Valor::Nulo => true,
                _ => false,
            };
            let falta = campo != "length" && !l.is_empty() && !l.iter().any(tem);
            falta.then(|| format!("uma lista com {}", nomes()))
        }
        Valor::Texto(_) | Valor::Numero(_) | Valor::Logico(_) => {
            Some("um valor sem campos".to_string())
        }
        _ => None,
    }
}

/// Os campos como a tela os escreve, até o valor: `dados.itens.nome`, e não só `dados`. A lista
/// não entra no caminho, porque o campo dela já vale para todos os itens.
fn caminhos(v: &Valor, antes: &str, fundo: usize, nomes: &mut Vec<String>) {
    const MAXIMO: usize = 12;
    const FUNDO: usize = 6;
    let quantos = nomes.len();
    match v {
        Valor::Objeto(o) if fundo < FUNDO => {
            for (n, v) in o {
                let ponto = if antes.is_empty() { "" } else { "." };
                caminhos(v, &format!("{antes}{ponto}{n}"), fundo + 1, nomes);
            }
        }
        Valor::Lista(l) if fundo < FUNDO => {
            for v in l.iter().take(200) {
                if matches!(v, Valor::Objeto(_)) {
                    caminhos(v, antes, fundo + 1, nomes);
                }
            }
        }
        _ => {}
    }
    let folha = nomes.len() == quantos && !antes.is_empty();
    if folha && quantos < MAXIMO && !nomes.iter().any(|n| n == antes) {
        nomes.push(antes.to_string());
    }
}

/// O que se lê na tela como "não há nada": zero também, porque `q.total || 0` diria que deu zero.
fn vazio(v: &Valor) -> bool {
    match v {
        Valor::Lista(l) => l.is_empty(),
        v => !verdade(v),
    }
}

/// O modelo com `nome` trocado pelo item. Um `@Each` de dentro com o mesmo nome fica como está.
fn trocar(e: &Expr, nome: &str, v: &Valor) -> Expr {
    let t = |e: &Expr| trocar(e, nome, v);
    let tb = |e: &Expr| Box::new(t(e));
    let todos = |l: &[Expr]| l.iter().map(t).collect::<Vec<_>>();
    match e {
        Expr::Ref(n) if n == nome => Expr::Valor(v.clone()),
        Expr::Valor(_) | Expr::Ref(_) | Expr::Estado(_) => e.clone(),
        Expr::Lista(l) => Expr::Lista(todos(l)),
        Expr::Objeto(o) => Expr::Objeto(o.iter().map(|(n, e)| (n.clone(), t(e))).collect()),
        Expr::Componente(n, l) => Expr::Componente(n.clone(), todos(l)),
        Expr::Funcao(f, l) => {
            let mesmo = match l.get(1) {
                Some(Expr::Valor(Valor::Texto(n)) | Expr::Ref(n)) => n == nome,
                _ => false,
            };
            if f == "Each" && mesmo {
                let mut l = l.clone();
                l[0] = t(&l[0]);
                return Expr::Funcao(f.clone(), l);
            }
            Expr::Funcao(f.clone(), todos(l))
        }
        Expr::Nao(a) => Expr::Nao(tb(a)),
        Expr::Menos(a) => Expr::Menos(tb(a)),
        Expr::Binario(op, a, b) => Expr::Binario(*op, tb(a), tb(b)),
        Expr::Escolha(a, b, c) => Expr::Escolha(tb(a), tb(b), tb(c)),
        Expr::Campo(a, n) => Expr::Campo(tb(a), n.clone()),
        Expr::Indice(a, b) => Expr::Indice(tb(a), tb(b)),
        Expr::Atribuir(n, a) => Expr::Atribuir(n.clone(), tb(a)),
    }
}

/// O que uma mudança (`Mutation`) mostra: `{ status, data, error }`.
pub(crate) fn situacao(status: &str, dados: Valor, erro: Valor) -> Valor {
    Valor::Objeto(vec![
        ("status".into(), Valor::texto(status)),
        ("data".into(), dados),
        ("error".into(), erro),
    ])
}

/// Tira da lista os itens de tipo errado, e diz onde estavam. `null` escrito fica.
fn so_os_que_servem(tipo: &Tipo, v: Valor, caminho: &str, maus: &mut Vec<String>) -> Valor {
    let (Tipo::Lista(dentro), Valor::Lista(itens)) = (tipo, v.clone()) else {
        return v;
    };
    let mut bons = Vec::new();
    for (i, item) in itens.into_iter().enumerate() {
        let aqui = format!("{caminho}/{i}");
        if item == Valor::Nulo || dentro.aceita(&item) {
            bons.push(so_os_que_servem(dentro, item, &aqui, maus));
        } else {
            maus.push(aqui);
        }
    }
    Valor::Lista(bons)
}

fn motivo(codigo: &str) -> &'static str {
    match codigo {
        "missing-required" => "falta um campo obrigatório",
        "null-required" => "campo obrigatório nulo",
        "excess-args" => "argumentos a mais",
        _ => "tipo ou opção errada",
    }
}
