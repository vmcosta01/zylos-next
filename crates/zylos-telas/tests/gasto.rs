//! A porta de entrada da F85.8: a linguagem só fica se gastar menos que o JSON em 10 telas.
//!
//! O JSON de comparação é o mais curto que diz a mesma coisa: sem espaços, campo com o nome da
//! peça e sem `props`, conta escrita como texto (`"=a + b"`) e tabela em linhas, como a
//! `interface.tabela` recebe hoje.

use serde_json::{json, Map, Value};
use zylos_telas::catalogo;
use zylos_telas::sessao::Sessao;
use zylos_telas::sintaxe::ler;
use zylos_telas::tipos::{Expr, Operador, Programa};

fn telas() -> Vec<(String, String)> {
    let pasta = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/telas");
    let mut v: Vec<_> = std::fs::read_dir(pasta)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| {
            let nome = p.file_stem().unwrap().to_string_lossy().into_owned();
            (nome, std::fs::read_to_string(&p).unwrap())
        })
        .collect();
    v.sort();
    v
}

struct EmJson<'a>(&'a Programa);

impl EmJson<'_> {
    fn tela(&self) -> Value {
        let mut m = Map::new();
        for l in &self.0.linhas {
            let com_nome = match &l.expr {
                Expr::Componente(n, _) => n == "Query" || n == "Mutation",
                Expr::Funcao(..) => false,
                _ => true,
            };
            if com_nome || l.nome == "root" {
                m.insert(l.nome.clone(), self.valor(&l.expr));
            }
        }
        m.into()
    }

    fn valor(&self, e: &Expr) -> Value {
        match e {
            Expr::Valor(v) => v.para_json(),
            Expr::Lista(l) => l.iter().map(|e| self.valor(e)).collect(),
            Expr::Objeto(o) => o
                .iter()
                .map(|(n, e)| (n.clone(), self.valor(e)))
                .collect::<Map<_, _>>()
                .into(),
            Expr::Ref(n) => match self.0.linha(n) {
                Some(e @ (Expr::Componente(p, _) | Expr::Funcao(p, _)))
                    if p != "Query" && p != "Mutation" =>
                {
                    self.valor(e)
                }
                _ => json!(format!("={n}")),
            },
            Expr::Componente(n, a) if n == "Query" || n == "Mutation" => {
                let nomes = ["ferramenta", "args", "espera", "segundos"];
                nomes
                    .iter()
                    .zip(a)
                    .map(|(n, e)| (n.to_string(), self.valor(e)))
                    .collect::<Map<_, _>>()
                    .into()
            }
            Expr::Componente(n, a) if n == "Tabela" => self.tabela(&a[0]),
            Expr::Componente(n, a) => {
                let mut m = Map::from_iter([("tipo".to_string(), json!(n))]);
                let params = &catalogo::biblioteca().componentes[n];
                m.extend(
                    params
                        .iter()
                        .zip(a)
                        .map(|(p, e)| (p.nome.clone(), self.valor(e))),
                );
                m.into()
            }
            Expr::Funcao(n, a) if n == "Action" => self.valor(&a[0]),
            Expr::Funcao(n, a) if n == "Each" => {
                json!({ "cada": self.valor(&a[0]), "como": self.valor(&a[1]), "faz": self.valor(&a[2]) })
            }
            Expr::Funcao(n, a)
                if ["Set", "Reset", "Run", "ToAssistant", "OpenUrl"].contains(&n.as_str()) =>
            {
                let args: Vec<String> = a.iter().map(texto).collect();
                json!({ n.clone(): if args.len() == 1 { json!(args[0]) } else { json!(args) } })
            }
            e => json!(format!("={}", texto(e))),
        }
    }

    /// `{"tipo":"tabela","dados":[{"Ato":"Réplica"}]}`; com dado de ferramenta, um campo por coluna.
    fn tabela(&self, colunas: &Expr) -> Value {
        let Expr::Lista(colunas) = colunas else {
            panic!("tabela sem colunas")
        };
        let coluna = |e: &Expr| -> (String, Expr) {
            let e = match e {
                Expr::Ref(n) => self.0.linha(n).unwrap(),
                e => e,
            };
            let Expr::Componente(_, a) = e else {
                panic!("coluna: {e:?}")
            };
            let dados = match &a[1] {
                Expr::Ref(n) => self.0.linha(n).unwrap().clone(),
                e => e.clone(),
            };
            (self.valor(&a[0]).as_str().unwrap().to_string(), dados)
        };
        let colunas: Vec<_> = colunas.iter().map(coluna).collect();
        let Expr::Lista(primeira) = &colunas[0].1 else {
            let campos = colunas.iter().map(|(n, e)| (n.clone(), self.valor(e)));
            return json!({ "tipo": "tabela", "colunas": campos.collect::<Map<_, _>>() });
        };
        let linhas = (0..primeira.len()).map(|i| {
            let campos = colunas.iter().map(|(n, e)| match e {
                Expr::Lista(l) => (n.clone(), self.valor(&l[i])),
                e => panic!("coluna mista: {e:?}"),
            });
            Value::from(campos.collect::<Map<_, _>>())
        });
        json!({ "tipo": "tabela", "dados": linhas.collect::<Value>() })
    }
}

/// A conta como texto, sem parênteses a mais: o JSON não paga pelo que não precisa.
fn texto(e: &Expr) -> String {
    let lista = |l: &[Expr]| l.iter().map(texto).collect::<Vec<_>>().join(",");
    match e {
        Expr::Valor(v) => v.para_json().to_string().replace('"', "'"),
        Expr::Ref(n) | Expr::Estado(n) => n.clone(),
        Expr::Lista(l) => format!("[{}]", lista(l)),
        Expr::Componente(n, a) | Expr::Funcao(n, a) => format!("{n}({})", lista(a)),
        Expr::Nao(a) => format!("!{}", texto(a)),
        Expr::Menos(a) => format!("-{}", texto(a)),
        Expr::Campo(a, n) => format!("{}.{n}", texto(a)),
        Expr::Indice(a, i) => format!("{}[{}]", texto(a), texto(i)),
        Expr::Escolha(a, b, c) => format!("{}?{}:{}", texto(a), texto(b), texto(c)),
        Expr::Binario(op, a, b) => {
            let op = match op {
                Operador::Mais => "+",
                Operador::Vezes => "*",
                Operador::Dividir => "/",
                Operador::Igual => "==",
                op => panic!("operador sem uso nas telas: {op:?}"),
            };
            format!("{}{op}{}", texto(a), texto(b))
        }
        e => panic!("expressão sem uso nas telas: {e:?}"),
    }
}

#[test]
fn as_dez_telas_gastam_menos_que_o_json() {
    let telas = telas();
    assert_eq!(telas.len(), 10);
    let (mut soma_tela, mut soma_json) = (0, 0);
    for (nome, texto) in &telas {
        let json = EmJson(&ler(texto, true)).tela().to_string();
        // A cerca que a resposta leva também conta.
        let tela = zylos_tokens::estimar(&format!("```openui\n{texto}```"));
        let json = zylos_tokens::estimar(&json);
        println!("{nome}: {tela} contra {json}");
        assert!(tela < json, "{nome}: {tela} contra {json}");
        soma_tela += tela;
        soma_json += json;
    }
    println!(
        "total: {soma_tela} contra {soma_json}; guia: {}",
        zylos_tokens::estimar(&catalogo::guia())
    );
}

#[test]
fn as_dez_telas_e_o_exemplo_do_guia_saem_sem_erro() {
    let guia = catalogo::guia();
    let exemplo = guia.split_once("EXEMPLO:\n").unwrap().1.to_string();
    for (nome, texto) in telas().into_iter().chain([("guia".to_string(), exemplo)]) {
        let mut s = Sessao::nova(catalogo::biblioteca());
        s.texto(&texto, true);
        let t = s.tela();
        assert!(t.erros.is_empty(), "{nome}: {:?}", t.erros);
        assert!(
            t.por_resolver.is_empty() && t.orfas.is_empty(),
            "{nome}: {t:?}"
        );
    }
}
