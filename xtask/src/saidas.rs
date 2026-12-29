//! `saidas`: função de produção que usa a rede sem recibo reprova (54.3), salvo a exceção com
//! motivo em [`LISTA`]. A exceção vale para uma função, e não para o arquivo inteiro (90.2).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{bail, Context, Result};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{Attribute, Block, ExprMethodCall, Ident, ItemUse, Macro, Signature, Type, UseTree};

use crate::soltas::fontes_de_producao;
use crate::soltas::leitura::so_de_teste;

const LISTA: &str = "crates/zylos-egress/saidas-sem-recibo.txt";
const SEM_MOTIVO: &str = "CLASSIFICAR";

/// Caminhos que usam a rede, procurados em qualquer ponto de `a::b::c`.
const REDE: &[&[&str]] = &[
    &["reqwest", "Client"],
    &["reqwest", "ClientBuilder"],
    &["reqwest", "get"],
    &["reqwest", "blocking"],
    &["hyper", "Client"],
    &["UdpSocket", "bind"],
    &["iroh", "Endpoint"],
];
const RECIBO: &[&[&str]] = &[&["recibo", "registrar"], &["recibo", "antes_de_enviar"]];

/// (arquivo, função).
type Chave = (String, String);

/// Cada função de rede sem recibo e a linha dela.
type Saidas = BTreeMap<Chave, usize>;

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let gravar = crate::chave(&mut args, "--gravar");
    if !args.is_empty() {
        bail!("uso: cargo xtask saidas [--gravar]");
    }
    let raiz = crate::raiz();
    let saidas = varrer(&raiz)?;
    let caminho = raiz.join(LISTA);
    let mut lista = std::fs::read_to_string(&caminho).with_context(|| format!("ler {LISTA}"))?;
    if gravar {
        lista = regravar(&lista, &saidas);
        std::fs::write(&caminho, &lista).with_context(|| format!("gravar {LISTA}"))?;
    }
    let problemas = conferir(&saidas, &lista);
    if !problemas.is_empty() {
        bail!("{}", problemas.join("\n"));
    }
    println!("saidas: ok ({} exceção(ões) com motivo)", saidas.len());
    Ok(())
}

fn varrer(raiz: &Path) -> Result<Saidas> {
    let mut saidas = Saidas::new();
    for fonte in fontes_de_producao(raiz)? {
        let arquivo = fonte.to_string_lossy().replace('\\', "/");
        let partes: Vec<&str> = arquivo.split('/').collect();
        if !matches!(partes[..], ["apps" | "crates", _, "src", ..]) {
            continue;
        }
        let texto =
            std::fs::read_to_string(raiz.join(&fonte)).with_context(|| format!("ler {arquivo}"))?;
        let achadas = saidas_do_texto(&texto).with_context(|| format!("ler {arquivo}"))?;
        saidas.extend(
            achadas
                .into_iter()
                .map(|(funcao, linha)| ((arquivo.clone(), funcao), linha)),
        );
    }
    Ok(saidas)
}

fn conferir(saidas: &Saidas, lista: &str) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut liberadas = BTreeSet::new();
    for (n, linha) in (1..).zip(lista.lines()) {
        if e_comentario(linha) {
            continue;
        }
        let Some((chave, motivo)) = ler_linha(linha) else {
            problemas.push(format!(
                "{LISTA}:{n}: escreva `arquivo :: função  # motivo`: {linha}"
            ));
            continue;
        };
        let (arquivo, funcao) = &chave;
        if motivo.is_empty() || motivo == SEM_MOTIVO {
            problemas.push(format!(
                "{LISTA}:{n}: {arquivo} :: {funcao} está sem motivo"
            ));
        }
        if !saidas.contains_key(&chave) {
            problemas.push(format!(
                "{LISTA}:{n}: {arquivo} :: {funcao} não existe ou não usa mais a rede sem recibo: tire a linha"
            ));
        }
        if !liberadas.insert(chave.clone()) {
            problemas.push(format!(
                "{LISTA}:{n}: linha repetida: {arquivo} :: {funcao}"
            ));
        }
    }
    for (chave, linha) in saidas {
        if !liberadas.contains(chave) {
            let (arquivo, funcao) = chave;
            problemas.push(format!(
                "{arquivo}:{linha}: {funcao} usa a rede sem recibo: passe o envio por \
                 `zylos_egress::recibo::registrar` ou, se ele não leva dado da pessoa, acrescente \
                 `{arquivo} :: {funcao}  # motivo` em {LISTA}"
            ));
        }
    }
    problemas
}

fn e_comentario(linha: &str) -> bool {
    let linha = linha.trim();
    linha.is_empty() || linha.starts_with('#')
}

fn ler_linha(linha: &str) -> Option<(Chave, &str)> {
    let (lugar, motivo) = linha.split_once('#').unwrap_or((linha, ""));
    let (arquivo, funcao) = lugar.split_once(" :: ")?;
    let (arquivo, funcao) = (arquivo.trim(), funcao.trim());
    if arquivo.is_empty() || funcao.is_empty() {
        return None;
    }
    Some(((arquivo.into(), funcao.into()), motivo.trim()))
}

/// Tira as linhas que sobraram e põe no fim as que faltam; o resto fica como está, até a linha que
/// não dá para ler, que a conferência acusa.
fn regravar(lista: &str, saidas: &Saidas) -> String {
    let mut faltam: BTreeSet<&Chave> = saidas.keys().collect();
    let mut nova = String::new();
    for linha in lista.lines() {
        let fica =
            e_comentario(linha) || ler_linha(linha).is_none_or(|(chave, _)| faltam.remove(&chave));
        if fica {
            nova.push_str(linha);
            nova.push('\n');
        }
    }
    for (arquivo, funcao) in faltam {
        nova.push_str(&format!("{arquivo} :: {funcao}  # {SEM_MOTIVO}\n"));
    }
    nova
}

/// As funções do texto que usam a rede, com a linha. Vazio quando o arquivo grava recibo.
fn saidas_do_texto(texto: &str) -> Result<BTreeMap<String, usize>> {
    let arquivo = syn::parse_file(texto)?;
    let mut apelidos = Apelidos::default();
    apelidos.visit_file(&arquivo);
    let mut leitor = Leitor {
        apelidos: apelidos.0,
        ..Leitor::default()
    };
    leitor.visit_file(&arquivo);
    if leitor.tem_recibo {
        return Ok(BTreeMap::new());
    }
    Ok(leitor.saidas)
}

/// Nome curto → caminho completo de cada `use`.
#[derive(Default)]
struct Apelidos(BTreeMap<String, Vec<String>>);

impl Apelidos {
    fn guardar(&mut self, arvore: &UseTree, antes: &[String]) {
        let com = |nome: &Ident| [antes, &[nome.unraw().to_string()]].concat();
        match arvore {
            UseTree::Path(p) => self.guardar(&p.tree, &com(&p.ident)),
            UseTree::Name(n) if n.ident == "self" => {
                if let Some(ultimo) = antes.last() {
                    self.0.insert(ultimo.clone(), antes.to_vec());
                }
            }
            UseTree::Name(n) => {
                self.0.insert(n.ident.unraw().to_string(), com(&n.ident));
            }
            UseTree::Rename(r) => {
                let completo = if r.ident == "self" {
                    antes.to_vec()
                } else {
                    com(&r.ident)
                };
                self.0.insert(r.rename.unraw().to_string(), completo);
            }
            UseTree::Group(g) => g.items.iter().for_each(|item| self.guardar(item, antes)),
            UseTree::Glob(_) => {}
        }
    }
}

impl<'ast> Visit<'ast> for Apelidos {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        if !so_de_teste(&item.attrs) {
            self.guardar(&item.tree, &[]);
        }
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !so_de_teste(&item.attrs) {
            visit::visit_item_mod(self, item);
        }
    }
}

#[derive(Default)]
struct Leitor {
    apelidos: BTreeMap<String, Vec<String>>,
    /// Tipo do `impl` ou nome do `trait` em volta.
    dono: Option<String>,
    /// A função de fora em que o leitor está, com a linha.
    dentro_de: Option<(String, usize)>,
    saidas: BTreeMap<String, usize>,
    tem_recibo: bool,
}

impl Leitor {
    /// Visita uma função, constante ou macro. Função dentro de função conta na de fora.
    fn na_peca(&mut self, atributos: &[Attribute], nome: &Ident, visitar: impl FnOnce(&mut Self)) {
        if so_de_teste(atributos) {
            return;
        }
        if self.dentro_de.is_some() {
            return visitar(self);
        }
        let nome_curto = nome.unraw();
        let completo = match &self.dono {
            Some(dono) => format!("{dono}::{nome_curto}"),
            None => nome_curto.to_string(),
        };
        self.dentro_de = Some((completo, nome.span().start().line));
        visitar(self);
        self.dentro_de = None;
    }

    fn na_funcao(
        &mut self,
        atributos: &[Attribute],
        assinatura: &Signature,
        corpo: Option<&Block>,
    ) {
        self.na_peca(atributos, &assinatura.ident, |leitor| {
            leitor.visit_signature(assinatura);
            if let Some(corpo) = corpo {
                leitor.visit_block(corpo);
            }
        });
    }

    fn com_dono(&mut self, dono: Option<String>, visitar: impl FnOnce(&mut Self)) {
        let anterior = std::mem::replace(&mut self.dono, dono);
        visitar(self);
        self.dono = anterior;
    }

    fn usa_rede(&mut self) {
        if let Some((nome, linha)) = &self.dentro_de {
            self.saidas.entry(nome.clone()).or_insert(*linha);
        }
    }

    fn caminho(&mut self, partes: Vec<String>) {
        let inteiro = match partes.first().and_then(|p| self.apelidos.get(p)) {
            Some(completo) => [completo, &partes[1..]].concat(),
            None => partes,
        };
        let cita = |alvos: &[&[&str]]| {
            alvos
                .iter()
                .any(|alvo| inteiro.windows(alvo.len()).any(|trecho| trecho == *alvo))
        };
        self.tem_recibo |= cita(RECIBO);
        let conecta = |trecho: &[String]| {
            matches!(trecho[0].as_str(), "TcpStream" | "tokio_tungstenite")
                && trecho[1].starts_with("connect")
        };
        let usa_ureq = inteiro.len() > 1 && inteiro[0] == "ureq";
        if usa_ureq || cita(REDE) || inteiro.windows(2).any(conecta) {
            self.usa_rede();
        }
    }

    /// Dentro de macro só há símbolos soltos: junta `a::b::c` e procura `.send()`.
    fn simbolos(&mut self, simbolos: TokenStream) {
        let simbolos: Vec<TokenTree> = simbolos.into_iter().collect();
        let e_ponto = |i: usize, c: char| matches!(simbolos.get(i), Some(TokenTree::Punct(p)) if p.as_char() == c);
        let mut i = 0;
        while i < simbolos.len() {
            match &simbolos[i] {
                TokenTree::Group(g) => self.simbolos(g.stream()),
                TokenTree::Ident(nome) => {
                    let depois_de_ponto = i > 0 && e_ponto(i - 1, '.');
                    if depois_de_ponto && nome == "send" && sem_argumento(simbolos.get(i + 1)) {
                        self.usa_rede();
                    }
                    let mut partes = vec![nome.unraw().to_string()];
                    while e_ponto(i + 1, ':') && e_ponto(i + 2, ':') {
                        let Some(TokenTree::Ident(parte)) = simbolos.get(i + 3) else {
                            break;
                        };
                        partes.push(parte.unraw().to_string());
                        i += 3;
                    }
                    if !depois_de_ponto {
                        self.caminho(partes);
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}

fn sem_argumento(simbolo: Option<&TokenTree>) -> bool {
    matches!(simbolo, Some(TokenTree::Group(g))
        if g.delimiter() == Delimiter::Parenthesis && g.stream().is_empty())
}

fn nome_do_tipo(tipo: &Type) -> Option<String> {
    let Type::Path(caminho) = tipo else {
        return None;
    };
    let ultimo = caminho.path.segments.last()?;
    Some(ultimo.ident.unraw().to_string())
}

impl<'ast> Visit<'ast> for Leitor {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !so_de_teste(&item.attrs) {
            visit::visit_item_mod(self, item);
        }
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if !so_de_teste(&item.attrs) {
            self.com_dono(nome_do_tipo(&item.self_ty), |l| {
                visit::visit_item_impl(l, item)
            });
        }
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        if !so_de_teste(&item.attrs) {
            let nome = item.ident.unraw().to_string();
            self.com_dono(Some(nome), |l| visit::visit_item_trait(l, item));
        }
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.na_funcao(&item.attrs, &item.sig, Some(&item.block));
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.na_funcao(&item.attrs, &item.sig, Some(&item.block));
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        self.na_funcao(&item.attrs, &item.sig, item.default.as_ref());
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.na_peca(&item.attrs, &item.ident, |l| l.visit_expr(&item.expr));
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.na_peca(&item.attrs, &item.ident, |l| l.visit_expr(&item.expr));
    }

    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        self.na_peca(&item.attrs, &item.ident, |l| l.visit_expr(&item.expr));
    }

    /// Macro solta no arquivo leva o nome de `macro_rules! nome` ou o da macro chamada.
    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        let chamada = item.mac.path.segments.last().map(|s| &s.ident);
        if let Some(nome) = item.ident.as_ref().or(chamada) {
            self.na_peca(&item.attrs, nome, |l| l.visit_macro(&item.mac));
        }
    }

    /// O nome importado só conta onde é usado.
    fn visit_item_use(&mut self, _: &'ast ItemUse) {}

    fn visit_path(&mut self, caminho: &'ast syn::Path) {
        let partes = caminho.segments.iter();
        self.caminho(partes.map(|s| s.ident.unraw().to_string()).collect());
        visit::visit_path(self, caminho);
    }

    /// `.send()` sem argumento é o envio do reqwest; o de um canal leva o valor.
    fn visit_expr_method_call(&mut self, chamada: &'ast ExprMethodCall) {
        if chamada.method == "send" && chamada.args.is_empty() {
            self.usa_rede();
        }
        visit::visit_expr_method_call(self, chamada);
    }

    fn visit_macro(&mut self, chamada: &'ast Macro) {
        self.simbolos(chamada.tokens.clone());
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const ENVIA: &str = "async fn envia() { reqwest::get(\"https://a\").await; }\n";

    fn funcoes(texto: &str) -> Vec<String> {
        saidas_do_texto(texto).expect("ler").into_keys().collect()
    }

    fn problemas(texto: &str, lista: &str) -> Vec<String> {
        let achadas = saidas_do_texto(texto).expect("ler");
        let saidas = achadas
            .into_iter()
            .map(|(funcao, linha)| (("a.rs".to_string(), funcao), linha))
            .collect();
        conferir(&saidas, lista)
    }

    #[test]
    fn segunda_funcao_num_arquivo_ja_liberado_reprova() {
        let lista = "a.rs :: envia  # busca pública\n";
        assert!(problemas(ENVIA, lista).is_empty());
        let duas = format!("{ENVIA}fn plantada(c: Cliente) {{ c.post(\"b\").send(); }}\n");
        let achados = problemas(&duas, lista);
        assert_eq!(achados.len(), 1);
        assert!(
            achados[0].starts_with("a.rs:2: plantada usa a rede"),
            "{achados:?}"
        );
    }

    #[test]
    fn linha_errada_da_lista_reprova() {
        for (linha, motivo) in [
            ("a.rs  # libera o arquivo inteiro", "escreva `arquivo ::"),
            ("a.rs :: envia", "está sem motivo"),
            ("a.rs :: envia  # CLASSIFICAR", "está sem motivo"),
            ("a.rs :: envia  # ok\na.rs :: envia  # ok", "linha repetida"),
            ("a.rs :: envia  # ok\na.rs :: sumiu  # ok", "não existe"),
            ("a.rs :: envia  # ok\nb.rs :: envia  # ok", "não existe"),
        ] {
            let achados = problemas(ENVIA, linha);
            assert!(achados[0].contains(motivo), "{linha}: {achados:?}");
        }
    }

    #[test]
    fn acha_a_rede_por_qualquer_caminho() {
        for corpo in [
            "use reqwest::Client as Http; fn f() { Http::new(); }",
            "use reqwest::{self as r, Url}; fn f() { r::Client::new(); }",
            "fn f(c: &zylos_pensar::reqwest::Client) {}",
            "fn f() { use tokio::net::TcpStream; TcpStream::connect(\"a\"); }",
            "fn f() { std::net::TcpStream::connect_timeout(a, b); }",
            "fn f() { tokio_tungstenite::connect_async(\"a\"); }",
            "fn f() { tokio::select! { r = pedido.send() => {} } }",
            "fn f() { vec![reqwest::Client::new()]; }",
            "fn f() { fn dentro() { ureq::get(\"a\"); } }",
        ] {
            assert_eq!(funcoes(corpo), ["f"], "{corpo}");
        }
    }

    #[test]
    fn metodo_leva_o_nome_do_tipo_e_constante_o_dela() {
        let texto = "impl Envio for a::Canal<u8> { fn manda(&self) { self.0.send(); } }
            trait Porta { fn abre() { ureq::get(\"a\"); } }
            static CLIENTE: L = L::new(|| reqwest::Client::new());";
        assert_eq!(funcoes(texto), ["CLIENTE", "Canal::manda", "Porta::abre"]);
    }

    #[test]
    fn canal_teste_e_importacao_sozinha_nao_contam() {
        for texto in [
            "use reqwest::Client; struct A { c: Client }",
            "fn f(tx: Sender<u8>) { tx.send(1); select! { _ = tx.send(1) => {} } }",
            "#[cfg(test)] mod t { fn f() { reqwest::get(\"a\"); } }",
            "#[tokio::test] async fn f() { reqwest::get(\"a\"); }",
            "impl A { #[cfg(test)] fn f() { reqwest::get(\"a\"); } }",
        ] {
            assert!(funcoes(texto).is_empty(), "{texto}");
        }
    }

    #[test]
    fn recibo_so_vale_em_producao() {
        let com = |recibo: &str| funcoes(&format!("{ENVIA}{recibo}"));
        assert!(com("fn r() { zylos_egress::recibo::registrar(a, b, c); }").is_empty());
        assert!(com("use zylos_egress::recibo::registrar; fn r() { registrar(a); }").is_empty());
        assert_eq!(
            com("#[cfg(test)] mod t { fn r() { recibo::registrar(a); } }"),
            ["envia"]
        );
        assert_eq!(com("// recibo::registrar\n"), ["envia"]);
    }

    #[test]
    fn gravar_so_tira_a_que_sobrou_e_poe_a_que_falta() {
        let saidas = ["fica", "nova"].map(|f| (("a.rs".to_string(), f.to_string()), 1));
        assert_eq!(
            regravar(
                "# topo\n\na.rs  # sem função\na.rs :: fica  # motivo\na.rs :: sobrou  # motivo\n",
                &saidas.into()
            ),
            "# topo\n\na.rs  # sem função\na.rs :: fica  # motivo\na.rs :: nova  # CLASSIFICAR\n"
        );
    }

    #[test]
    fn o_repositorio_passa() {
        let raiz = crate::raiz();
        let lista = std::fs::read_to_string(raiz.join(LISTA)).expect("lista");
        let achados = conferir(&varrer(&raiz).expect("varrer"), &lista);
        assert!(achados.is_empty(), "{}", achados.join("\n"));
    }
}
