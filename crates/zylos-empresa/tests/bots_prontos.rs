//! Portão de regressão dos bots prontos: cada bot do catálogo precisa carregar, usar só
//! ferramentas que existem, ter teto de gasto e de passos, pedir aprovação para o que sai
//! da máquina, ter alma completa, ficha com origem e licença, e casos de avaliação.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use zylos_empresa::bots_prontos::{self, BOTS};

/// Teto de gasto máximo aceito para um bot pronto, por execução.
const TETO_MAX_USD: f64 = 10.0;
const PASSOS_MAX: u64 = 200;
const ALMA_MIN: usize = 1500;
const ALMA_MAX: usize = 32 * 1024;
const AREAS: &[&str] = &[
    "engenharia",
    "testes",
    "seguranca",
    "dados",
    "design",
    "pesquisa",
    "escrita",
    "marketing",
    "vendas",
    "financas",
    "juridico",
    "atendimento",
    "produto",
    "operacoes",
    "empresa",
    "celular-computador",
    "nichos",
    "pessoal",
];
/// Seções que toda alma precisa ter (o bot sabe como trabalhar, o que não fazer, quando
/// parar e perguntar, e como entregar).
const SECOES_ALMA: &[&str] = &[
    "## Como trabalho",
    "## Regras",
    "## Quando paro e pergunto",
    "## Como entrego",
];

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Nome e efeito de cada ferramenta, lidos de `docs/ferramentas.md` (gerado do registro e
/// conferido pelo teste `referencia_ferramentas` do gateway).
fn ferramentas() -> BTreeMap<String, String> {
    let doc = std::fs::read_to_string(raiz().join("../../docs/ferramentas.md")).unwrap();
    let mut m = BTreeMap::new();
    for l in doc.lines() {
        let Some(resto) = l.strip_prefix("| `") else {
            continue;
        };
        let Some((nome, depois)) = resto.split_once("` | ") else {
            continue;
        };
        let efeito = depois.split(" | ").next().unwrap_or("").to_string();
        m.insert(nome.to_string(), efeito);
    }
    assert!(m.len() > 40, "docs/ferramentas.md sem a tabela esperada");
    m
}

fn casa(padrao: &str, nome: &str) -> bool {
    zylos_pensar::bots::casa_padrao(padrao, nome)
}

fn sai_da_maquina(efeito: &str) -> bool {
    efeito.contains("escrita externa") || efeito.contains("irrevers")
}

#[test]
fn lista_bate_com_as_pastas() {
    let mut pastas = BTreeSet::new();
    for e in std::fs::read_dir(raiz().join("bots-prontos")).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            pastas.insert(e.file_name().to_string_lossy().into_owned());
        }
    }
    let lista: BTreeSet<String> = BOTS.iter().map(|b| b.id.to_string()).collect();
    assert_eq!(lista.len(), BOTS.len(), "id repetido na lista");
    assert_eq!(pastas, lista, "bots-prontos/lista.rs e as pastas não batem");
}

#[test]
fn cada_bot_passa_no_portao() {
    let ferr = ferramentas();
    let mut erros = Vec::new();
    for b in BOTS {
        if let Err(e) = conferir(b, &ferr) {
            erros.push(format!("{}: {e}", b.id));
        }
    }
    assert!(erros.is_empty(), "bots reprovados:\n{}", erros.join("\n"));
}

fn conferir(b: &bots_prontos::BotPronto, ferr: &BTreeMap<String, String>) -> Result<(), String> {
    if !zylos_fluxos::id_valido(b.id) {
        return Err("id inválido".into());
    }
    // Ficha.
    let f = b.ficha()?;
    if f.id != b.id {
        return Err(format!("ficha.id = {}", f.id));
    }
    if !AREAS.contains(&f.area.as_str()) {
        return Err(format!("área desconhecida: {}", f.area));
    }
    if !["P0", "P1", "P2"].contains(&f.prioridade.as_str()) {
        return Err(format!("prioridade: {}", f.prioridade));
    }
    for (campo, v) in [
        ("titulo", &f.titulo),
        ("resumo", &f.resumo),
        ("licenca_origem", &f.licenca_origem),
        ("como_melhor", &f.como_melhor),
    ] {
        if v.trim().len() < 3 {
            return Err(format!("ficha.{campo} vazio"));
        }
    }
    if f.origem.is_empty()
        || !f
            .origem
            .iter()
            .all(|o| o.starts_with("https://github.com/") || o == "criação própria")
    {
        return Err("ficha.origem: URL do GitHub ou \"criação própria\"".into());
    }
    if f.avaliacao.len() < 3 || f.avaliacao.iter().any(|c| c.contem.is_empty()) {
        return Err("ficha.avaliacao: ao menos 3 casos, cada um com contem".into());
    }
    b.dataset()?;

    // bot.toml cru: tetos e aprovações.
    let t: toml::Value = toml::from_str(b.bot_toml).map_err(|e| format!("bot.toml: {e}"))?;
    if t.get("provedor").and_then(|v| v.as_str()) != Some("padrao") || t.get("modelo").is_some() {
        return Err("bot.toml: provedor = \"padrao\" e sem modelo".into());
    }
    let lim = t.get("limites").ok_or("bot.toml: falta [limites]")?;
    let custo = lim
        .get("max_custo_usd")
        .and_then(|v| v.as_float())
        .ok_or("falta limites.max_custo_usd (decimal)")?;
    if !(custo > 0.0 && custo <= TETO_MAX_USD) {
        return Err(format!("max_custo_usd fora de (0, {TETO_MAX_USD}]"));
    }
    let passos = lim
        .get("max_passos")
        .and_then(|v| v.as_integer())
        .ok_or("falta limites.max_passos")?;
    if !(1..=PASSOS_MAX as i64).contains(&passos) {
        return Err("max_passos fora do intervalo".into());
    }
    let lista = |sec: &str, campo: &str| -> Vec<String> {
        t.get(sec)
            .and_then(|s| s.get(campo))
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let permitidas = lista("ferramentas", "permitidas");
    if permitidas.is_empty() {
        return Err("sem ferramentas permitidas".into());
    }
    let mut usadas = BTreeSet::new();
    for p in &permitidas {
        let casadas: Vec<&String> = ferr.keys().filter(|n| casa(p, n)).collect();
        if casadas.is_empty() {
            return Err(format!("ferramenta que não existe: {p}"));
        }
        usadas.extend(casadas);
    }
    for p in lista("ferramentas", "negadas") {
        usadas.retain(|n| !casa(&p, n));
    }
    let nunca = lista("aprovacao", "nunca");
    for n in &usadas {
        if sai_da_maquina(&ferr[*n]) && nunca.iter().any(|p| casa(p, n)) {
            return Err(format!(
                "{n} sai da máquina e não pode estar em aprovacao.nunca"
            ));
        }
    }
    for p in lista("aprovacao", "sempre").iter().chain(nunca.iter()) {
        if !ferr.keys().any(|n| casa(p, n)) {
            return Err(format!("aprovação para ferramenta que não existe: {p}"));
        }
    }
    let manda_para_fora = usadas
        .iter()
        .any(|n| ferr[*n].contains("sai (egress)") || ferr[*n].starts_with("rede"));
    if manda_para_fora {
        let bloq = lista("egress", "bloquear");
        if !(bloq.iter().any(|x| x == "segredo") && bloq.iter().any(|x| x == "chave_api")) {
            return Err("usa rede: [egress] bloquear precisa ter segredo e chave_api".into());
        }
    }

    // Alma.
    let a = b.alma;
    if a.len() < ALMA_MIN || a.len() > ALMA_MAX {
        return Err(format!("ALMA.md com {} bytes", a.len()));
    }
    if !a.starts_with("# ") {
        return Err("ALMA.md começa com # Título".into());
    }
    for s in SECOES_ALMA {
        if !a.contains(s) {
            return Err(format!("ALMA.md sem a seção {s}"));
        }
    }
    for proibido in [
        "C:\\Users",
        "/home/",
        "@gmail",
        "programa.py",
        "TODO",
        "Lorem",
    ] {
        if a.contains(proibido) || b.bot_toml.contains(proibido) || b.ficha_toml.contains(proibido)
        {
            return Err(format!("texto proibido: {proibido}"));
        }
    }
    // Alma só cita ferramentas que o bot pode usar.
    for palavra in a.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_')) {
        let palavra = palavra.trim_end_matches('.');
        if ferr.contains_key(palavra) && !usadas.contains(&palavra.to_string()) {
            return Err(format!("ALMA.md cita {palavra}, que o bot não pode usar"));
        }
    }

    // Instala e carrega pelo zylos-pensar, como o gateway faz.
    let d = tempfile::tempdir().unwrap();
    bots_prontos::instalar(b, d.path(), b.id, "padrao", "")?;
    zylos_pensar::bots::carregar(d.path(), b.id).map_err(|e| format!("carregar: {e:?}"))?;
    Ok(())
}

#[test]
fn instalar_com_outro_provedor_e_sem_sobrescrever() {
    let Some(b) = BOTS.first() else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let p = bots_prontos::instalar(b, d.path(), "x", "openai", "m1").unwrap();
    let t: toml::Value =
        toml::from_str(&std::fs::read_to_string(p.join("bot.toml")).unwrap()).unwrap();
    assert_eq!(t["provedor"].as_str(), Some("openai"));
    assert_eq!(t["modelo"].as_str(), Some("m1"));
    assert!(bots_prontos::instalar(b, d.path(), "x", "padrao", "").is_err());
    assert!(bots_prontos::instalar(b, d.path(), "../y", "padrao", "").is_err());
    assert!(bots_prontos::instalar(b, d.path(), "y", "openai", "").is_err());
    assert!(bots_prontos::instalar(b, d.path(), "z", "a\"b", "m").is_err());
}
