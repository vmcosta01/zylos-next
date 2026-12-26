//! `zylos ponte` (F73): as operações `ponte.*` do gateway pela linha de comando. A lista e os
//! argumentos vêm do catálogo do gateway, então uma operação nova aparece sozinha.

use std::time::Duration;

use anyhow::{bail, Context, Result};
use clap::Args;
use serde_json::{json, Map, Value};

/// Gravar espera a pessoa aprovar: mais que o prazo padrão da caixa (10 min).
const PRAZO: Duration = Duration::from_secs(900);

#[derive(Args)]
pub struct ArgsPonte {
    /// O passo: autorizar, procurar, fonte, estrutura, consultar… Sem nada, lista todos
    passo: Option<String>,
    /// Nome da ponte (em `continuar`, deixe de fora)
    ponte: Option<String>,
    /// Argumentos `nome=valor`; listas e objetos em JSON: `filtros={"codigo":"3"}`
    argumentos: Vec<String>,
}

pub async fn rodar(a: ArgsPonte, gateway: &str) -> Result<()> {
    let base = format!("{}/api/v1/operacoes", gateway.trim_end_matches('/'));
    let http = crate::http::cliente(PRAZO)?;
    let catalogo = resposta(http.get(&base)).await?;
    let Some(passo) = a.passo else {
        print!("{}", lista(&catalogo));
        return Ok(());
    };
    let nome = format!("ponte.{passo}");
    let Some(operacao) = operacoes(&catalogo).find(|o| o["nome"] == *nome) else {
        bail!("não existe o passo {passo}; veja a lista com `zylos ponte`");
    };
    let args = argumentos(&operacao["esquema"], a.ponte, &a.argumentos)?;
    if operacao["pede_aprovacao_por_padrao"] == true {
        eprintln!("Esperando a aprovação na tela do zylos ou em `zylos aprovacoes`…");
    }
    let pedido = json!({ "argumentos": args });
    let r = resposta(http.post(format!("{base}/{nome}")).json(&pedido)).await?;
    let texto: Vec<&str> = r["conteudo"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p["texto"].as_str())
        .collect();
    if r["erro"] == true {
        bail!("{}", texto.join("\n"));
    }
    println!("{}", texto.join("\n"));
    Ok(())
}

async fn resposta(pedido: reqwest::RequestBuilder) -> Result<Value> {
    let r = pedido
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    let estado = r.status();
    let t = r.text().await.context("resposta do gateway ilegível")?;
    let v: serde_json::Result<Value> = serde_json::from_str(&t);
    if !estado.is_success() {
        let v = v.unwrap_or_default();
        bail!("{estado}: {}", v["detail"].as_str().unwrap_or(&t));
    }
    v.context("a resposta não veio do gateway do zylos; confira o endereço")
}

fn operacoes(catalogo: &Value) -> impl Iterator<Item = &Value> {
    catalogo["operacoes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["nome"].as_str().is_some_and(|n| n.starts_with("ponte.")))
}

/// Cada passo com os argumentos; os obrigatórios levam `*`.
fn lista(catalogo: &Value) -> String {
    let mut s = String::from("zylos ponte <passo> <ponte> [nome=valor …]\n");
    for o in operacoes(catalogo) {
        let nome = o["nome"].as_str().unwrap_or_default();
        let exigidos = o["esquema"]["required"].as_array();
        let args: Vec<String> = o["esquema"]["properties"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(n, _)| *n != "ponte")
            .map(|(n, _)| {
                let exige = exigidos.is_some_and(|l| l.iter().any(|x| x == n));
                format!("{n}{}", if exige { "*" } else { "" })
            })
            .collect();
        s += &format!(
            "\n{}  {}\n  {}\n",
            nome.trim_start_matches("ponte."),
            args.join(" "),
            o["descricao"].as_str().unwrap_or_default()
        );
    }
    s
}

/// Texto fica texto (`codigo=3` não vira número); o resto é JSON.
fn argumentos(esquema: &Value, ponte: Option<String>, pares: &[String]) -> Result<Value> {
    let tipos = &esquema["properties"];
    let mut args = Map::new();
    // Quem não usa ponte (`continuar`) pode receber o primeiro par no lugar dela.
    let mut pares: Vec<&str> = pares.iter().map(String::as_str).collect();
    if let Some(p) = &ponte {
        if tipos["ponte"].is_null() {
            pares.insert(0, p);
        } else {
            args.insert("ponte".into(), json!(p));
        }
    }
    for par in pares {
        let (nome, valor) = par
            .split_once('=')
            .with_context(|| format!("esperava nome=valor, veio {par}"))?;
        let tipo = &tipos[nome];
        if tipo.is_null() {
            bail!("este passo não tem o argumento {nome}");
        }
        let texto = tipo["type"] == "string" || tipo["enum"].is_array();
        let valor = if texto {
            json!(valor)
        } else {
            serde_json::from_str(valor).with_context(|| format!("{nome} não é um JSON válido"))?
        };
        args.insert(nome.into(), valor);
    }
    Ok(Value::Object(args))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn esquema() -> Value {
        json!({
            "properties": {
                "ponte": {"type": "string"}, "recurso": {"type": "string"},
                "uso": {"enum": ["ler", "gravar"]}, "max": {"type": "integer"},
                "filtros": {"type": "object"}
            },
            "required": ["ponte", "recurso"]
        })
    }

    fn pares(p: &[&str]) -> Vec<String> {
        p.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn texto_fica_texto_e_o_resto_e_json() {
        let p = pares(&["recurso=3", "uso=ler", "max=5", r#"filtros={"a":"b=c"}"#]);
        let a = argumentos(&esquema(), Some("loja".into()), &p).unwrap();
        let esperado = json!({
            "ponte": "loja", "recurso": "3", "uso": "ler", "max": 5, "filtros": {"a": "b=c"}
        });
        assert_eq!(a, esperado);
        for ruim in ["max=cinco", "outro=1", "solto"] {
            assert!(
                argumentos(&esquema(), None, &pares(&[ruim])).is_err(),
                "{ruim}"
            );
        }
    }

    #[test]
    fn continuar_nao_tem_ponte() {
        let e = json!({"properties": {"id": {"type": "string"}, "de": {"type": "integer"}}});
        let a = argumentos(&e, Some("id=x".into()), &pares(&["de=8"])).unwrap();
        assert_eq!(a, json!({"id": "x", "de": 8}));
    }

    #[test]
    fn lista_so_as_pontes() {
        let c = json!({"operacoes": [
            {"nome": "web.buscar", "esquema": {}, "descricao": "não"},
            {"nome": "ponte.consultar", "esquema": esquema(), "descricao": "Lê."},
        ]});
        let l = lista(&c);
        assert!(l.contains("consultar  ") && l.contains("recurso*") && !l.contains("web"));
    }
}
