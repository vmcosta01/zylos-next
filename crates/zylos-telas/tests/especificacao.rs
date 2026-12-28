//! Os exemplos oficiais do openui 1.0 (`tests/especificacao/`, MIT), nos dois níveis: a tela que
//! sai do texto e o que acontece quando a pessoa clica e escreve.

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use zylos_telas::biblioteca::Biblioteca;
use zylos_telas::sessao::{Efeito, Sessao};
use zylos_telas::tipos::{Acao, Componente, Expr, Valor};
use zylos_telas::{edicao, regras};

fn pasta() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/especificacao")
}

fn ler_json(p: &Path) -> Option<Value> {
    let t = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&t).unwrap_or_else(|e| panic!("{}: {e}", p.display())))
}

fn maiusculas(args: &[Valor]) -> Valor {
    match args {
        [Valor::Texto(t)] => Valor::Texto(t.to_uppercase()),
        _ => Valor::Nulo,
    }
}

fn sessao() -> Sessao {
    let spec = ler_json(&pasta().join("library.json")).unwrap();
    Sessao::nova(Biblioteca::de_json(&spec, &[("Upper", maiusculas)]).unwrap())
}

fn casos() -> Vec<PathBuf> {
    let filhas = |p: &Path| {
        let mut v: Vec<PathBuf> = std::fs::read_dir(p)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        v.sort();
        v
    };
    filhas(&pasta()).iter().flat_map(|a| filhas(a)).collect()
}

/// O resumo da tela que o README dos exemplos pede.
fn resumo(s: &Sessao, v: &Valor) -> Value {
    match v {
        Valor::Componente(c) => json!({ "type": c.tipo, "props": c.props.iter()
            .map(|(n, v)| (n.clone(), resumo(s, v))).collect::<Map<_, _>>() }),
        Valor::Lista(l) => l.iter().map(|v| resumo(s, v)).collect(),
        Valor::Acoes(a) => json!({ "actions": a.iter().map(|a| acao(s, a)).collect::<Value>() }),
        v => v.para_json(),
    }
}

fn acao(s: &Sessao, a: &Acao) -> Value {
    let alvo = |e: &Expr| match e {
        Expr::Estado(n) | Expr::Ref(n) => json!(n),
        e => panic!("alvo de ação inesperado: {e:?}"),
    };
    let args: Vec<Value> = match a.nome.as_str() {
        "Set" => vec![alvo(&a.args[0]), resumo(s, &s.calcular(&a.args[1]))],
        "Reset" | "Run" => a.args.iter().map(alvo).collect(),
        _ => a.args.iter().map(|e| resumo(s, &s.calcular(e))).collect(),
    };
    json!({ "action": a.nome, "args": args })
}

fn ordenado(v: &Value) -> Vec<String> {
    let mut v: Vec<String> = v.as_array().unwrap().iter().map(Value::to_string).collect();
    v.sort();
    v
}

/// Compara a tela com o esperado; `Err` diz o que saiu diferente.
fn conferir(s: &Sessao, texto: &str, esperado: &Value) -> Result<(), String> {
    let tela = s.tela();
    let raiz = tela
        .raiz
        .clone()
        .map_or(Value::Null, |c| resumo(s, &Valor::Componente(c)));
    let igual = |o_que: &str, saiu: Value, certo: &Value| {
        if saiu == *certo {
            Ok(())
        } else {
            Err(format!("{o_que}\n  saiu:  {saiu}\n  certo: {certo}"))
        }
    };
    igual("root", raiz, &esperado["root"])?;
    let mut faltam: Vec<&Value> = esperado["errors"].as_array().unwrap().iter().collect();
    for e in &tela.erros {
        let achou = faltam.iter().position(|f| {
            f["code"] == e.codigo
                && (f["statementId"].is_null() || f["statementId"] == json!(e.linha))
        });
        faltam.remove(achou.ok_or(format!("erro a mais: {e:?}"))?);
    }
    if !faltam.is_empty() {
        return Err(format!("erros que faltaram: {faltam:?}"));
    }
    for (o, e) in esperado["errorObjects"]
        .as_array()
        .into_iter()
        .flatten()
        .zip(&tela.erros)
    {
        let saiu = json!({ "source": e.origem, "code": e.codigo, "statementId": e.linha,
            "component": e.componente, "path": e.caminho });
        for (k, v) in o.as_object().unwrap() {
            igual(k, saiu[k].clone(), v)?;
        }
    }
    let nomes = |n: &std::collections::BTreeSet<String>| ordenado(&json!(n));
    if nomes(&tela.por_resolver) != ordenado(&esperado["unresolved"]) {
        return Err(format!("unresolved: {:?}", tela.por_resolver));
    }
    if nomes(&tela.orfas) != ordenado(&esperado["orphans"]) {
        return Err(format!("orphans: {:?}", tela.orfas));
    }
    let programa = zylos_telas::sintaxe::ler(texto, true);
    igual(
        "incomplete",
        json!(programa.incompleto),
        &esperado["incomplete"],
    )?;
    if let Some(certo) = esperado.get("state") {
        igual("state", estado(s), certo)?;
    }
    if let Some(certo) = esperado.get("statements") {
        let nomes: Vec<&str> = programa.linhas.iter().map(|l| l.nome.as_str()).collect();
        igual("statements", json!(nomes), certo)?;
    }
    Ok(())
}

fn estado(s: &Sessao) -> Value {
    let estado = s.estado().iter().map(|(n, v)| (n.clone(), v.para_json()));
    estado.collect::<Map<_, _>>().into()
}

/// A peça escrita na linha `id`, com o formulário em volta dela.
fn achar(c: &Componente, id: &str, form: Option<String>) -> Option<(Componente, Option<String>)> {
    if c.linha == id && matches!(c.tipo.as_str(), "Button" | "Input") {
        return Some((c.clone(), form));
    }
    let dentro = match c.prop("name") {
        Some(Valor::Texto(n)) if c.tipo == "Form" => Some(n.clone()),
        _ => form,
    };
    c.props.iter().find_map(|(_, v)| {
        let itens = match v {
            Valor::Lista(l) => l.as_slice(),
            v => std::slice::from_ref(v),
        };
        itens.iter().find_map(|v| match v {
            Valor::Componente(c) => achar(c, id, dentro.clone()),
            _ => None,
        })
    })
}

#[derive(Default)]
struct Dono {
    ferramentas: BTreeMap<String, Value>,
    eventos: Vec<Value>,
    chamadas: Vec<Value>,
}

impl Dono {
    fn atender(&mut self, s: &mut Sessao, efeitos: Vec<Efeito>) {
        for e in efeitos {
            match e {
                Efeito::Evento(v) => self.eventos.push(v),
                Efeito::Chamar {
                    pedido,
                    ferramenta,
                    args,
                    ..
                } => {
                    let resposta = self.ferramentas.get(&ferramenta).cloned();
                    if resposta.is_some() {
                        let nova = json!({ "tool": ferramenta, "args": args });
                        if self.chamadas.last() != Some(&nova) {
                            self.chamadas.push(nova);
                        }
                    }
                    let depois = s.chegou(pedido, resposta.ok_or("tool-not-found".into()));
                    self.atender(s, depois);
                }
            }
        }
    }
}

fn interagir(texto: &str, roteiro: &Value) -> Result<(), String> {
    let mut s = sessao();
    let mut dono = Dono::default();
    let passos = roteiro["interactions"].as_array().unwrap();
    let antes = passos
        .iter()
        .take_while(|p| p.get("tool").is_some())
        .count();
    let ferramenta = |p: &Value| (p["tool"].as_str().unwrap().to_string(), p["result"].clone());
    dono.ferramentas
        .extend(passos[..antes].iter().map(ferramenta));
    let efeitos = s.texto(texto, true);
    dono.atender(&mut s, efeitos);
    for p in &passos[antes..] {
        if p.get("tool").is_some() {
            dono.ferramentas.extend([ferramenta(p)]);
            continue;
        }
        let id = p["click"].as_str().or(p["type"][0].as_str()).unwrap();
        let raiz = s.tela().raiz.ok_or("sem tela")?;
        let (c, form) = achar(&raiz, id, None).ok_or(format!("{id} não está na tela"))?;
        let efeitos = if p.get("click").is_some() {
            let Some(Valor::Acoes(a)) = c.prop("action") else {
                return Err(format!("{id} sem ação"));
            };
            s.acionar(form.as_deref(), a)
        } else {
            let Some(Valor::Texto(nome)) = c.prop("name") else {
                return Err(format!("{id} sem nome"));
            };
            let ligacao = match c.prop("value") {
                Some(Valor::Ligacao(n)) => Some(n.as_str()),
                _ => None,
            };
            let valor = Valor::texto(p["type"][1].as_str().unwrap());
            s.escrever(form.as_deref(), nome, ligacao, valor, "input");
            s.consultar()
        };
        dono.atender(&mut s, efeitos);
    }
    let certo = &roteiro["expected"];
    let eventos = certo["events"].as_array().unwrap();
    if eventos.len() != dono.eventos.len() {
        return Err(format!("eventos: {:?}", dono.eventos));
    }
    for (certo, saiu) in eventos.iter().zip(&dono.eventos) {
        for (k, v) in certo.as_object().unwrap() {
            if saiu[k] != *v {
                return Err(format!("evento, {k}: saiu {}, certo {v}", saiu[k]));
            }
        }
    }
    for (k, v) in certo["state"].as_object().into_iter().flatten() {
        if estado(&s)[k] != *v {
            return Err(format!("{k}: saiu {}, certo {v}", estado(&s)[k]));
        }
    }
    match certo.get("toolCalls") {
        Some(c) if *c != json!(dono.chamadas) => Err(format!("chamadas: {:?}", dono.chamadas)),
        _ => Ok(()),
    }
}

fn caso(p: &Path) -> Result<(), String> {
    if let Some(v) = ler_json(&p.join("validation.json")) {
        for c in v["cases"].as_array().unwrap() {
            let falha_em = Valor::de_json(&c["rules"]);
            let falhou = regras::primeira_falha(&falha_em, &Valor::de_json(&c["value"]));
            if falhou.is_none() != (c["valid"] == true) {
                return Err(format!("{c}: {falhou:?}"));
            }
        }
        return Ok(());
    }
    let ler = |n: &str| std::fs::read_to_string(p.join(n)).ok();
    let esperado = ler_json(&p.join("expected.json")).unwrap();
    let mut s = sessao();
    let texto = match (ler("input.oui"), ler_json(&p.join("chunks.json"))) {
        (Some(t), _) => match ler("patch.oui") {
            Some(r) => edicao::juntar(&t, &r),
            None => t,
        },
        (None, Some(c)) => {
            // A tela tem de sair a cada pedaço, e a última tem de ser a do texto lido de uma vez.
            let mut t = String::new();
            for pedaco in c.as_array().unwrap() {
                t += pedaco.as_str().unwrap();
                assert!(s.texto(&t, false).is_empty());
                assert!(s.tela().erros.is_empty());
            }
            t
        }
        _ => return Err("sem texto".into()),
    };
    s.texto(&texto, true);
    conferir(&s, &texto, &esperado)?;
    match ler_json(&p.join("interactions.json")) {
        Some(r) => interagir(&texto, &r),
        None => Ok(()),
    }
}

#[test]
fn os_exemplos_oficiais_passam() {
    let casos = casos();
    let falhas: Vec<String> = casos
        .iter()
        .filter_map(|p| {
            let nome = p.strip_prefix(pasta()).unwrap().display().to_string();
            Some(format!("{nome}: {}", caso(p).err()?))
        })
        .collect();
    assert!(
        falhas.is_empty(),
        "{} de {}:\n{}",
        falhas.len(),
        casos.len(),
        falhas.join("\n")
    );
    assert_eq!(casos.len(), 59);
}
