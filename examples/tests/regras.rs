//! Regras do repositório que o CI confere (docs/TRACKRECORD.md, regras 5 e 7).
//!
//! - F13.5: nenhuma simulação escondida no código de produção (`apps/*/src`, `crates/*/src`)
//!   fora de `#[cfg(test)]`, além das listadas em `scripts/simulados_permitidos.txt`.
//! - F13.10: tudo em Rust; arquivos `.py`, `.ts`, `.tsx`, `.js` só nas exceções da regra 7.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap()
}

fn arquivos(dir: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(ls) = std::fs::read_dir(dir) else {
        return;
    };
    for e in ls.flatten() {
        let p = e.path();
        let nome = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if matches!(
                nome.as_str(),
                // `.tauri` e `gen` o Tauri gera na compilação; o git os ignora.
                "target" | ".git" | "node_modules" | "dist" | "arquivo" | ".tauri" | "gen"
            ) {
                continue;
            }
            arquivos(&p, saida);
        } else {
            saida.push(p);
        }
    }
}

fn relativo(p: &Path) -> String {
    p.strip_prefix(raiz())
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

const PADROES: &[(&str, &str)] = &[
    ("In production", "In production"),
    ("fn sample_", "fn sample_"),
    ("b\"placeholder\"", "b\"placeholder\""),
    ("placeholder implementation", "placeholder implementation"),
    ("unimplemented!", "unimplemented!"),
    ("todo!", "todo!("),
];

/// `TODO` como palavra e `simulat`/`Simulat` sem regex (o crate de exemplos não puxa regex).
fn achados(linha: &str) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = PADROES
        .iter()
        .filter(|(_, t)| linha.contains(t))
        .map(|(n, _)| *n)
        .collect();
    let bytes = linha.as_bytes();
    for (i, _) in linha.match_indices("TODO") {
        let antes = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        let depois = bytes.get(i + 4).is_none_or(|b| !b.is_ascii_alphanumeric());
        if antes && depois {
            v.push("TODO");
            break;
        }
    }
    if linha.contains("simulat") || linha.contains("Simulat") {
        v.push("simulat");
    }
    v
}

#[test]
fn sem_simulacao_escondida() {
    let r = raiz();
    let mut todos = Vec::new();
    for base in ["apps", "crates"] {
        arquivos(&r.join(base), &mut todos);
    }
    let mut achado: BTreeMap<(String, String), usize> = BTreeMap::new();
    for p in todos {
        let rel = relativo(&p);
        if !rel.ends_with(".rs") || !rel.contains("/src/") {
            continue;
        }
        let texto = std::fs::read_to_string(&p).unwrap_or_default();
        // Só o módulo de testes fecha o arquivo; `#[cfg(test)]` num item solto não.
        let codigo = texto.split("\n#[cfg(test)]\nmod ").next().unwrap_or("");
        for linha in codigo.lines() {
            if linha.contains("// SIMULADO:") || linha.contains("SIMULADO(teste):") {
                continue;
            }
            for n in achados(linha) {
                *achado.entry((rel.clone(), n.to_string())).or_default() += 1;
            }
        }
    }
    let lista = std::fs::read_to_string(r.join("scripts/simulados_permitidos.txt")).unwrap();
    let mut permitido: BTreeMap<(String, String), usize> = BTreeMap::new();
    for l in lista.lines().map(str::trim) {
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let c: Vec<&str> = l.split('|').map(str::trim).collect();
        assert_eq!(
            c.len(),
            5,
            "linha mal formada em simulados_permitidos.txt: {l}"
        );
        assert!(
            !c[3].is_empty() && !c[4].is_empty(),
            "linha sem motivo ou fase: {l}"
        );
        permitido.insert((c[0].into(), c[1].into()), c[2].parse().unwrap());
    }
    let mut erros = Vec::new();
    for (k, n) in &achado {
        match permitido.get(k) {
            None => erros.push(format!("novo: {} | {} | {n}", k.0, k.1)),
            Some(m) if n > m => {
                erros.push(format!("aumentou: {} | {} | {n} (permitido {m})", k.0, k.1))
            }
            _ => {}
        }
    }
    for (k, m) in &permitido {
        let n = achado.get(k).copied().unwrap_or(0);
        if n < *m {
            erros.push(format!(
                "sobrou na lista (agora {n}, lista {m}): {} | {} — atualize scripts/simulados_permitidos.txt",
                k.0, k.1
            ));
        }
    }
    assert!(
        erros.is_empty(),
        "simulação no código de produção:\n{}",
        erros.join("\n")
    );
}

/// Exceções da regra 7 (tudo em Rust), por prefixo de caminho.
const NAO_RUST_PERMITIDO: &[(&str, &str)] = &[
    ("skills/", "código que os bots executam (exceção a)"),
    (
        "crates/zylos-sandbox/src/programa/preludio.",
        "módulo `zylos` que roda dentro do sandbox WASM no code mode, F30 (exceção a)",
    ),
    (
        "crates/zylos-sandbox/src/ponte/ponte.js",
        "prelúdio que roda dentro do sandbox do Windows, ponte do proxy de saída F56.12 (exceção a)",
    ),
    (
        "crates/zylos-sandbox/src/ponte/sitecustomize.py",
        "prelúdio que roda dentro do sandbox do Windows, ponte do proxy de saída F56.12 (exceção a)",
    ),
    (
        "scripts/ghostcli-mcp/",
        "ajudante do Claude Code no PC do Victor, fora do sistema (#112)",
    ),
    (
        "apps/zylos-cockpit/sw.js",
        "service worker do cockpit (exceção b)",
    ),
    (
        "apps/zylos-cockpit/static/sw.js",
        "service worker do cockpit (exceção b)",
    ),
    (
        "apps/zylos-cockpit/extras-loader.js",
        "carga do módulo WASM extra (exceção b)",
    ),
    (
        "docs/benchmarks/scripts/agente_langgraph.py",
        "roda o concorrente (exceção c)",
    ),
    (
        "docs/benchmarks/scripts/crawl_crawl4ai.py",
        "roda o concorrente (exceção c)",
    ),
    (
        "docs/benchmarks/scripts/comparar.py",
        "compara as saídas dos concorrentes (exceção c)",
    ),
    (
        "docs/benchmarks/scripts/crawl_zylos.py",
        "lado zylos do benchmark de rastreio (exceção c)",
    ),
    (
        "docs/benchmarks/scripts/grafos_langgraph.py",
        "roda o concorrente (exceção c)",
    ),
    (
        "docs/benchmarks/scripts/real_crawl4ai.py",
        "roda o concorrente em páginas reais (exceção c)",
    ),
    (
        "docs/benchmarks/scripts/real_50.py",
        "benchmark das 50 páginas reais (exceção c)",
    ),
    (
        "docs/benchmarks/scripts/pesquisa_deepagents.py",
        "roda o concorrente na pesquisa profunda (exceção c)",
    ),
    (
        "docs/benchmarks/sequencias/",
        "projetos em Python que os bots constroem na prova em sequência (104.5)",
    ),
    (
        "docs/benchmarks/bugs-semeados/",
        "repositório de teste que o agente de código conserta (exceção a)",
    ),
    (
        "sdk/typescript/agui/",
        "cliente fino do AG-UI e o teste com o CopilotKit oficial (exceção a)",
    ),
    (
        "sdk/typescript/sandbox/",
        "cliente fino do SDK de sandboxes (exceção a)",
    ),
    (
        "docs/benchmarks/scripts/gerar_corpus.py",
        "corpus do benchmark (exceção c)",
    ),
    (
        "evals/mobile/artemis/",
        "comparação com o agente de celular de referência, que é em Python (exceção c, 29.D4)",
    ),
    (
        "apps/zylos-extensao/estatico/",
        "até 150 linhas de JavaScript à mão que só carregam o painel em Rust e repassam avisos do navegador, F87 (exceção aprovada junto com a fase, PLANO-100)",
    ),
    (
        "crates/zylos-assimilator/tests/fixtures/",
        "skills de origem que o assimilador converte para Rust nos testes, dados de entrada (F33 trilha B, #106)",
    ),
    (
        "crates/zylos-ferramentas/src/criacao/blender_epilogo.py",
        "roteiro que o Blender roda no fim da cena para exportar o modelo e fotografar; o Blender só aceita Python e o zylos só o entrega (F93, #655; exceção aprovada pelo Victor em 30/12)",
    ),
    (
        "crates/zylos-ferramentas/src/criacao/blender_ler.py",
        "abre arquivo 3D pronto dentro do Blender, para o prólogo e o epílogo (F93.33 e F93.35, #662; exceção aprovada pelo Victor em 01/01/2027)",
    ),
    (
        "crates/zylos-ferramentas/src/criacao/blender_prologo.py",
        "roda no Blender antes do roteiro do bot e abre o modelo de partida (F93.35, #662; exceção aprovada pelo Victor em 01/01/2027)",
    ),
];

#[test]
fn tudo_em_rust() {
    let r = raiz();
    let mut todos = Vec::new();
    arquivos(&r, &mut todos);
    let mut fora = Vec::new();
    let mut usados = std::collections::BTreeSet::new();
    for p in todos {
        let rel = relativo(&p);
        let ext = rel.rsplit('.').next().unwrap_or("");
        if !matches!(ext, "py" | "ts" | "tsx" | "js" | "mjs" | "cjs" | "jsx") {
            continue;
        }
        match NAO_RUST_PERMITIDO
            .iter()
            .find(|(pre, _)| rel.starts_with(pre))
        {
            Some((pre, _)) => {
                usados.insert(*pre);
            }
            None => fora.push(rel),
        }
    }
    assert!(
        fora.is_empty(),
        "regra 7 (tudo em Rust): arquivos fora das exceções:\n{}",
        fora.join("\n")
    );
    let sobrando: Vec<_> = NAO_RUST_PERMITIDO
        .iter()
        .filter(|(pre, _)| !usados.contains(pre))
        .map(|(pre, _)| *pre)
        .collect();
    assert!(
        sobrando.is_empty(),
        "exceções que não existem mais (apague de NAO_RUST_PERMITIDO): {sobrando:?}"
    );
}

/// ADR-F29-1 e ADR-F29-12: Kotlin só onde o Android não aceita outra coisa, arquivo por
/// arquivo. Decisão (travas, PIN, rede) nunca vai para lá.
const KOTLIN_PERMITIDO: &str =
    "apps/zylos-celular/plugin-acessibilidade/android/src/main/java/dev/zylos/celular/";
const KOTLIN_ARQUIVOS: [&str; 5] = [
    "Plugin.kt",
    "ServicoAcessibilidade.kt",
    "ServicoPrimeiroPlano.kt",
    "Teclado.kt",
    "Botao.kt",
];

#[test]
fn so_kotlin_permitido() {
    let mut todos = Vec::new();
    arquivos(&raiz(), &mut todos);
    let mut fora = Vec::new();
    let mut achados = std::collections::BTreeSet::new();
    for rel in todos.iter().map(|p| relativo(p)) {
        if !matches!(rel.rsplit('.').next(), Some("kt" | "java" | "swift")) {
            continue;
        }
        match rel
            .strip_prefix(KOTLIN_PERMITIDO)
            .filter(|n| KOTLIN_ARQUIVOS.contains(n))
        {
            Some(n) => {
                achados.insert(n.to_string());
            }
            None => fora.push(rel),
        }
    }
    assert!(fora.is_empty(), "código nativo fora da exceção: {fora:?}");
    assert_eq!(
        achados.len(),
        KOTLIN_ARQUIVOS.len(),
        "exceção que não existe mais (apague de KOTLIN_ARQUIVOS); achei {achados:?}"
    );
}
