//! Barreira de vazamento de memória entre projetos e canais (F35.6).
//!
//! A memória do bot é uma só, mas cada conversa de canal ou projeto (`conversa_id` da
//! execução, como `telegram:123`) é um **escopo**. Regras:
//!
//! - `memoria.lembrar` numa conversa com escopo grava também a etiqueta `escopo:<conversa>`.
//! - `memoria.buscar` numa conversa com escopo só mostra o que é desse escopo. O resto
//!   (outro projeto, outro canal, ou notas do dono feitas no cockpit) fica **retido**: sai do
//!   texto que vai ao modelo, que recebe só um aviso com os ids. Para usar, o modelo chama
//!   `memoria.liberar`, que sempre pede aprovação de uma pessoa.
//! - `cerebro.buscar` (F89.4) junta o caderno, os documentos e os projetos do dono: numa conversa
//!   com escopo ela não responde.
//! - Sem escopo (o dono no cockpit ou a conversa da tela), tudo passa: o dono tem
//!   acesso a todos os projetos.
//!
//! `ZYLOS_BARREIRA_MEMORIA=0` desliga.

use serde_json::{json, Value};
use zylos_ferramentas::{ErroFerramenta, Saida};

pub const LEMBRAR: &str = "memoria.lembrar";
pub const BUSCAR: &str = "memoria.buscar";
pub const CEREBRO: &str = "cerebro.buscar";

/// Prefixo da conversa da tela: a conversa da tela não é um escopo, é o dono.
pub const PREFIXO_TELA: &str = "tela:";

fn ligada() -> bool {
    !matches!(
        std::env::var("ZYLOS_BARREIRA_MEMORIA")
            .ok()
            .as_deref()
            .map(str::trim),
        Some("0") | Some("nao") | Some("não") | Some("false")
    )
}

/// Etiqueta do escopo, já no formato normalizado da memória (minúsculas, ASCII).
pub fn etiqueta(escopo: &str) -> String {
    let limpo: String = escopo
        .trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    // O esquema de `memoria.lembrar` limita etiquetas a 50 caracteres.
    format!("escopo:{}", limpo.chars().take(43).collect::<String>())
}

fn escopo_ativo(escopo: Option<&str>) -> Option<&str> {
    escopo.filter(|e| !e.trim().is_empty() && ligada() && !e.trim_start().starts_with(PREFIXO_TELA))
}

/// Antes de rodar: `memoria.lembrar` ganha a etiqueta do escopo.
pub fn antes(nome: &str, argumentos: &Value, escopo: Option<&str>) -> Value {
    let Some(esc) = escopo_ativo(escopo) else {
        return argumentos.clone();
    };
    if nome != LEMBRAR {
        return argumentos.clone();
    }
    let mut a = argumentos.clone();
    let et = etiqueta(esc);
    if let Some(o) = a.as_object_mut() {
        let lista = o.entry("etiquetas").or_insert_with(|| json!([]));
        if let Some(l) = lista.as_array_mut() {
            // Etiqueta de escopo vinda do modelo não vale: só a da conversa. Compara depois da
            // mesma normalização que a memória faz ao gravar: "Éscopo:" vira "escopo:" lá
            // (achado do red-team, F58.15).
            l.retain(|x| {
                !x.as_str().is_some_and(|s| {
                    zylos_ferramentas::normaliza::normalizar(s.trim()).starts_with("escopo:")
                })
            });
            l.truncate(9);
            l.push(Value::String(et));
        }
    }
    a
}

/// Depois de rodar: a busca perde o que é de outro escopo.
pub fn depois(
    nome: &str,
    resultado: Result<Saida, ErroFerramenta>,
    escopo: Option<&str>,
) -> Result<Saida, ErroFerramenta> {
    let Some(esc) = escopo_ativo(escopo) else {
        return resultado;
    };
    if nome == CEREBRO {
        return Err(ErroFerramenta::falhou(
            "o caderno, os documentos e os projetos do dono não são consultados numa conversa de \
             canal: quem está nela pode não ter acesso a eles",
        ));
    }
    if nome != BUSCAR {
        return resultado;
    }
    let Ok(saida) = resultado else {
        return resultado;
    };
    let Some(itens) = saida
        .dados
        .as_ref()
        .and_then(|d| d.get("itens"))
        .and_then(Value::as_array)
    else {
        return Ok(saida);
    };
    let minha = etiqueta(esc);
    let (liberados, retidos): (Vec<&Value>, Vec<&Value>) = itens.iter().partition(|i| {
        i["etiquetas"]
            .as_array()
            .is_some_and(|l| l.iter().any(|t| t.as_str() == Some(minha.as_str())))
    });
    if retidos.is_empty() {
        return Ok(saida);
    }
    let ids: Vec<&str> = retidos.iter().filter_map(|i| i["id"].as_str()).collect();
    let mut linhas: Vec<String> = liberados
        .iter()
        .map(|i| {
            let data = i["criada_em"].as_str().unwrap_or_default();
            let marca = i["marca"].as_str().unwrap_or_default();
            let prefixo = if marca.is_empty() {
                String::new()
            } else {
                format!("[{marca}] ")
            };
            format!(
                "- {prefixo}{} ({}, id {})",
                i["texto"].as_str().unwrap_or_default(),
                data.get(..10).unwrap_or(data),
                i["id"].as_str().unwrap_or_default()
            )
        })
        .collect();
    if linhas.is_empty() {
        linhas.push("Nada guardado sobre isso nesta conversa.".into());
    }
    linhas.push(format!(
        "{} lembrança(s) de outro projeto ou canal ficaram retidas (ids: {}). Quem está nesta conversa pode não ter acesso a elas. Se forem mesmo necessárias, chame memoria.liberar com esses ids: uma pessoa precisa aprovar.",
        ids.len(),
        ids.join(", ")
    ));
    let fontes: Vec<&Value> = saida
        .dados
        .as_ref()
        .and_then(|d| d.get("fontes"))
        .and_then(Value::as_array)
        .map(|f| {
            let marcas: Vec<&str> = liberados
                .iter()
                .filter_map(|i| i["marca"].as_str())
                .collect();
            f.iter()
                .filter(|fonte| fonte["marca"].as_str().is_some_and(|m| marcas.contains(&m)))
                .collect()
        })
        .unwrap_or_default();
    Ok(Saida::texto(linhas.join("\n")).com_dados(json!({
        "itens": liberados,
        "retidos": ids,
        "marcas": "opcional",
        "fontes": fontes,
    })))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn busca(itens: Value) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto("bruto").com_dados(json!({ "itens": itens })))
    }

    fn texto(s: &Saida) -> String {
        match &s.partes[0] {
            zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
            _ => String::new(),
        }
    }

    #[test]
    fn lembrar_ganha_o_escopo_e_o_modelo_nao_escolhe_outro() {
        let a = antes(
            LEMBRAR,
            &json!({"texto": "x", "etiquetas": ["cliente", "escopo:outro", "Éscopo:outro", " ESCÓPO:b"]}),
            Some("telegram:42"),
        );
        assert_eq!(a["etiquetas"], json!(["cliente", "escopo:telegram:42"]));
        // Sem escopo (cockpit): nada muda.
        let b = antes(LEMBRAR, &json!({"texto": "x"}), None);
        assert_eq!(b, json!({"texto": "x"})); // A conversa da tela também não é um escopo.
        let c = antes(
            LEMBRAR,
            &json!({"texto": "x", "etiquetas": ["cliente"]}),
            Some("tela:abc"),
        );
        assert_eq!(c, json!({"texto": "x", "etiquetas": ["cliente"]}));
    }

    #[test]
    fn fato_do_projeto_a_num_canal_do_projeto_b_fica_retido() {
        let itens = json!([
            {"id": "1", "texto": "o orçamento do projeto A é 50 mil", "criada_em": "2026-12-01T10:00:00Z", "etiquetas": ["escopo:projeto:a"]},
            {"id": "2", "texto": "a reunião do B é na sexta", "criada_em": "2026-12-01T11:00:00Z", "etiquetas": ["escopo:projeto:b"]},
            {"id": "3", "texto": "nota do dono no cockpit", "criada_em": "2026-12-01T12:00:00Z", "etiquetas": []}
        ]);
        // O retido também não sai pelas fontes, que a resposta mostra no fim.
        let mut marcados = itens.clone();
        for i in marcados.as_array_mut().unwrap() {
            i["marca"] = json!(format!("c-{}", i["id"].as_str().unwrap()));
        }
        let mut com_fontes = busca(marcados.clone()).unwrap();
        com_fontes.dados.as_mut().unwrap()["fontes"] = marcados;
        let s = depois(BUSCAR, Ok(com_fontes), Some("projeto:b")).unwrap();
        assert!(texto(&s).contains("[c-2] a reunião do B"));
        let d = s.dados.unwrap();
        assert_eq!(d["marcas"], "opcional");
        assert!(!d.to_string().contains("50 mil") && d["fontes"][0]["marca"] == "c-2");
        let s = depois(BUSCAR, busca(itens.clone()), Some("projeto:b")).unwrap();
        let t = texto(&s);
        assert!(t.contains("reunião do B"));
        assert!(!t.contains("50 mil"), "vazou o fato do projeto A");
        assert!(!t.contains("nota do dono"));
        assert!(t.contains("memoria.liberar"));
        assert_eq!(s.dados.unwrap()["retidos"], json!(["1", "3"]));
        // O dono no cockpit vê tudo.
        let s = depois(BUSCAR, busca(itens.clone()), None).unwrap();
        assert_eq!(texto(&s), "bruto");
        // A conversa da tela também vê tudo.
        let s = depois(BUSCAR, busca(itens), Some("tela:abc")).unwrap();
        assert_eq!(texto(&s), "bruto");
    }

    #[test]
    fn num_canal_o_cerebro_do_dono_nao_responde() {
        let r = || Ok(Saida::texto("a senha do portão é a de sempre"));
        assert!(depois(CEREBRO, r(), Some("telegram:42")).is_err());
        assert!(depois(CEREBRO, r(), None).is_ok());
    }

    #[test]
    fn etiqueta_respeita_o_limite_do_esquema() {
        let e = etiqueta(&"x".repeat(200));
        assert!(e.chars().count() <= 50);
        assert_eq!(
            etiqueta("Telegram:Grupo Ação"),
            "escopo:telegram:grupo_a__o"
        );
    }
}
