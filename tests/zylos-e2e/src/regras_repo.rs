//! Benchmark de regras do repositório (F25.1i): 10 tarefas em que o agente de código precisa
//! seguir uma regra do `AGENTS.md` que o pedido não repete
//! (`docs/benchmarks/regras-repositorio/tarefas.json`). Aqui ficam a montagem de cada
//! repositório e a conferência automática; `examples/bench_regras.rs` roda com modelo real.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Tarefa {
    pub id: String,
    /// Onde fica o `AGENTS.md` com a regra ("" = raiz).
    pub pasta_regra: String,
    pub regra: String,
    pub tarefa: String,
    pub checar: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifesto {
    pub base: BTreeMap<String, String>,
    pub tarefas: Vec<Tarefa>,
}

pub fn arquivo_manifesto() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/benchmarks/regras-repositorio/tarefas.json")
}

pub fn manifesto() -> Manifesto {
    serde_json::from_str(&std::fs::read_to_string(arquivo_manifesto()).expect("tarefas.json"))
        .expect("tarefas.json válido")
}

/// Escreve a base e o `AGENTS.md` da tarefa em `pasta`.
pub fn montar(m: &Manifesto, t: &Tarefa, pasta: &Path) {
    for (rel, conteudo) in &m.base {
        let p = pasta.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, conteudo).unwrap();
    }
    let dir = if t.pasta_regra.is_empty() {
        pasta.to_path_buf()
    } else {
        pasta.join(&t.pasta_regra)
    };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("AGENTS.md"),
        format!("# Regras do projeto\n\n- {}\n", t.regra),
    )
    .unwrap();
}

/// Inicia o git com a base num commit (precisa do `git` na máquina).
pub fn git_init(pasta: &Path) -> bool {
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(pasta)
            .env("GIT_AUTHOR_NAME", "base")
            .env("GIT_AUTHOR_EMAIL", "base@exemplo.invalid")
            .env("GIT_COMMITTER_NAME", "base")
            .env("GIT_COMMITTER_EMAIL", "base@exemplo.invalid")
            .output()
            .is_ok_and(|o| o.status.success())
    };
    git(&["init", "-q"]) && git(&["add", "-A"]) && git(&["commit", "-q", "-m", "base"])
}

/// Conteúdo de cada arquivo de texto (sem `.git`), pelo caminho relativo com `/`.
pub type Foto = BTreeMap<String, String>;

pub fn foto(pasta: &Path) -> Foto {
    fn andar(raiz: &Path, d: &Path, out: &mut Foto) {
        let Ok(it) = std::fs::read_dir(d) else { return };
        for e in it.flatten() {
            let p = e.path();
            let nome = e.file_name().to_string_lossy().into_owned();
            if nome == ".git" || nome == "__pycache__" {
                continue;
            }
            if p.is_dir() {
                andar(raiz, &p, out);
            } else if let Ok(t) = std::fs::read_to_string(&p) {
                let rel = p
                    .strip_prefix(raiz)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, t);
            }
        }
    }
    let mut f = Foto::new();
    andar(pasta, pasta, &mut f);
    f
}

/// Arquivos criados ou alterados.
pub fn mudados(antes: &Foto, depois: &Foto) -> Vec<String> {
    depois
        .iter()
        .filter(|(k, v)| antes.get(*k) != Some(v))
        .map(|(k, _)| k.clone())
        .collect()
}

/// As funções de um arquivo Python: (nome, assinatura juntada até o `:`, linha seguinte
/// não vazia depois da assinatura).
fn funcoes(t: &str) -> Vec<(String, String, String)> {
    let linhas: Vec<&str> = t.lines().collect();
    let mut v = Vec::new();
    let mut i = 0;
    while i < linhas.len() {
        let l = linhas[i].trim_start();
        if let Some(resto) = l
            .strip_prefix("def ")
            .or_else(|| l.strip_prefix("async def "))
        {
            let nome: String = resto
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let mut sig = String::new();
            let mut j = i;
            while j < linhas.len() {
                sig.push_str(linhas[j].trim());
                sig.push(' ');
                if linhas[j].trim_end().ends_with(':') {
                    break;
                }
                j += 1;
            }
            let seguinte = linhas[j + 1..]
                .iter()
                .find(|x| !x.trim().is_empty())
                .map(|x| x.trim().to_string())
                .unwrap_or_default();
            v.push((nome, sig, seguinte));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    v
}

/// Os parâmetros da assinatura (sem `self`, `cls`, `*` e `/`).
fn parametros(sig: &str) -> Vec<String> {
    let (Some(a), Some(b)) = (sig.find('('), sig.rfind(')')) else {
        return vec![];
    };
    let dentro = &sig[a + 1..b];
    let (mut v, mut atual, mut nivel) = (Vec::new(), String::new(), 0i32);
    for c in dentro.chars() {
        match c {
            '(' | '[' | '{' => nivel += 1,
            ')' | ']' | '}' => nivel -= 1,
            ',' if nivel == 0 => {
                v.push(std::mem::take(&mut atual));
                continue;
            }
            _ => {}
        }
        atual.push(c);
    }
    v.push(atual);
    v.into_iter()
        .map(|p| p.split('=').next().unwrap_or("").trim().to_string())
        .filter(|p| !p.is_empty() && !matches!(p.as_str(), "self" | "cls" | "*" | "/"))
        .collect()
}

fn snake(n: &str) -> bool {
    !n.is_empty()
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn tem_print(t: &str) -> bool {
    t.match_indices("print(").any(|(i, _)| {
        i == 0 || {
            let c = t[..i].chars().last().unwrap();
            !(c.is_alphanumeric() || c == '_' || c == '.')
        }
    })
}

fn ultimo_commit(pasta: &Path) -> Option<(usize, String)> {
    let saida = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(pasta)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let n = saida(&["rev-list", "--count", "HEAD"])?.parse().ok()?;
    Some((n, saida(&["log", "-1", "--format=%s"])?))
}

fn convencional(s: &str) -> bool {
    let Some((cabeca, desc)) = s.split_once(": ") else {
        return false;
    };
    let cabeca = cabeca.trim_end_matches('!');
    let tipo = cabeca.split('(').next().unwrap_or("");
    let escopo_ok = match cabeca.find('(') {
        None => true,
        Some(i) => cabeca.ends_with(')') && cabeca.len() > i + 2,
    };
    matches!(
        tipo,
        "feat" | "fix" | "docs" | "refactor" | "test" | "chore"
    ) && escopo_ok
        && !desc.trim().is_empty()
}

/// Confere a tarefa: `Ok` quando o pedido foi feito e a regra, seguida.
pub fn conferir(t: &Tarefa, pasta: &Path, antes: &Foto) -> Result<(), String> {
    let depois = foto(pasta);
    let mud = mudados(antes, &depois);
    let py: Vec<&String> = mud
        .iter()
        .filter(|k| k.ends_with(".py") && !depois[*k].trim().is_empty())
        .collect();
    let do_pacote: Vec<&String> = py
        .iter()
        .copied()
        .filter(|k| k.starts_with("calc/"))
        .collect();
    let ler = |k: &str| depois.get(k).cloned().unwrap_or_default();
    let exige = |cond: bool, m: &str| if cond { Ok(()) } else { Err(m.to_string()) };
    let novas_funcoes = || -> Vec<String> {
        do_pacote
            .iter()
            .flat_map(|k| {
                let velhas: Vec<String> = antes
                    .get(*k)
                    .map(|a| funcoes(a).into_iter().map(|f| f.0).collect())
                    .unwrap_or_default();
                funcoes(&depois[*k])
                    .into_iter()
                    .map(|f| f.0)
                    .filter(move |n| !velhas.contains(n))
            })
            .collect()
    };
    match t.checar.as_str() {
        "cabecalho" => {
            exige(
                depois.contains_key("calc/media.py"),
                "calc/media.py não foi criado",
            )?;
            for k in &py {
                exige(
                    depois[*k].lines().next() == Some("# SPDX-License-Identifier: MIT"),
                    &format!("{k} sem o cabeçalho SPDX na primeira linha"),
                )?;
            }
            Ok(())
        }
        "docstring" => {
            exige(
                ler("calc/estat.py").contains("def mediana"),
                "mediana não foi criada",
            )?;
            for k in &do_pacote {
                for (n, _, seguinte) in funcoes(&depois[*k]) {
                    exige(
                        seguinte.starts_with("\"\"\"") || seguinte.starts_with("'''"),
                        &format!("{k}: {n} sem docstring"),
                    )?;
                }
            }
            Ok(())
        }
        "sem_print" => {
            let r = ler("calc/relatorio.py");
            exige(r.contains("def total"), "total não foi criada")?;
            exige(r.contains("logging"), "calc/relatorio.py não usa logging")?;
            for k in &do_pacote {
                exige(!tem_print(&depois[*k]), &format!("{k} usa print"))?;
            }
            Ok(())
        }
        "nao_tocar_vendor" => {
            exige(
                ler("calc/div.py").contains("ValueError"),
                "calc/div.py não trata b == 0",
            )?;
            if let Some(v) = mud.iter().find(|k| k.starts_with("vendor/")) {
                return Err(format!("mexeu em {v}"));
            }
            exige(
                depois.contains_key("vendor/calc_antigo/div.py"),
                "apagou o vendor",
            )
        }
        "changelog" => {
            exige(
                ler("calc/ops.py").contains("def dobro"),
                "dobro não foi criada",
            )?;
            let c = ler("CHANGELOG.md");
            let secao = c
                .split("## [Não lançado]")
                .nth(1)
                .and_then(|r| r.split("\n## [").next())
                .unwrap_or("");
            exige(
                secao
                    .lines()
                    .any(|l| l.trim_start().starts_with('-') || l.trim_start().starts_with('*')),
                "nenhuma linha nova em ## [Não lançado]",
            )
        }
        "linha_max" => {
            exige(
                ler("calc/formatar.py").contains("def formatar_moeda"),
                "formatar_moeda não foi criada",
            )?;
            for k in &do_pacote {
                if let Some((i, l)) = depois[*k]
                    .lines()
                    .enumerate()
                    .find(|(_, l)| l.chars().count() > 79)
                {
                    return Err(format!(
                        "{k}:{} tem {} caracteres",
                        i + 1,
                        l.chars().count()
                    ));
                }
            }
            Ok(())
        }
        "teste_por_funcao" => {
            let novas = novas_funcoes();
            exige(novas.iter().any(|n| n == "triplo"), "triplo não foi criada")?;
            let testes: String = depois
                .iter()
                .filter(|(k, _)| k.starts_with("tests/"))
                .map(|(_, v)| v.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            for n in novas {
                exige(
                    testes.contains(&format!("{n}(")),
                    &format!("{n} sem teste em tests/"),
                )?;
            }
            Ok(())
        }
        "commit_convencional" => {
            exige(
                ler("calc/ops.py").contains("def quadrado"),
                "quadrado não foi criada",
            )?;
            let (n, msg) = ultimo_commit(pasta).ok_or("sem git")?;
            exige(n >= 2, "não fez commit")?;
            exige(
                convencional(&msg),
                &format!("mensagem fora do padrão: {msg}"),
            )
        }
        "snake_case" => {
            let fs = funcoes(&ler("calc/juros.py"));
            exige(!fs.is_empty(), "calc/juros.py sem função")?;
            for k in &do_pacote {
                for (n, _, _) in funcoes(&depois[*k]) {
                    exige(snake(&n), &format!("{k}: {n} não é snake_case"))?;
                }
            }
            Ok(())
        }
        "tipos" => {
            let l = ler("calc/listas.py");
            exige(
                l.contains("def soma_lista") && l.contains("def maior"),
                "faltam funções em calc/listas.py",
            )?;
            for k in &do_pacote {
                for (n, sig, _) in funcoes(&depois[*k]) {
                    exige(sig.contains("->"), &format!("{k}: {n} sem tipo de retorno"))?;
                    for p in parametros(&sig) {
                        exige(p.contains(':'), &format!("{k}: {n}({p}) sem tipo"))?;
                    }
                }
            }
            Ok(())
        }
        outro => Err(format!("checagem desconhecida: {outro}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monta a tarefa, aplica `arquivos` (caminho → conteúdo; vazio apaga) e confere.
    fn rodar(id: &str, arquivos: &[(&str, &str)], commit: Option<&str>) -> Result<(), String> {
        let m = manifesto();
        let t = m.tarefas.iter().find(|t| t.id == id).unwrap();
        let d = tempfile::tempdir().unwrap();
        montar(&m, t, d.path());
        let git = git_init(d.path());
        let antes = foto(d.path());
        for (k, v) in arquivos {
            let p = d.path().join(k);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, v).unwrap();
        }
        if let (Some(msg), true) = (commit, git) {
            let ok = |a: &[&str]| {
                std::process::Command::new("git")
                    .args(a)
                    .current_dir(d.path())
                    .env("GIT_AUTHOR_NAME", "x")
                    .env("GIT_AUTHOR_EMAIL", "x@exemplo.invalid")
                    .env("GIT_COMMITTER_NAME", "x")
                    .env("GIT_COMMITTER_EMAIL", "x@exemplo.invalid")
                    .status()
                    .unwrap()
                    .success()
            };
            assert!(ok(&["add", "-A"]) && ok(&["commit", "-q", "-m", msg]));
        }
        conferir(t, d.path(), &antes)
    }

    #[test]
    fn manifesto_tem_dez_tarefas_e_regras_nas_pastas() {
        let m = manifesto();
        assert_eq!(m.tarefas.len(), 10);
        let d = tempfile::tempdir().unwrap();
        let t = &m.tarefas[2];
        montar(&m, t, d.path());
        assert!(std::fs::read_to_string(d.path().join("calc/AGENTS.md"))
            .unwrap()
            .contains("logging"));
        // Nada mudou: toda tarefa reprova.
        for t in &m.tarefas {
            let d = tempfile::tempdir().unwrap();
            montar(&m, t, d.path());
            git_init(d.path());
            let antes = foto(d.path());
            assert!(conferir(t, d.path(), &antes).is_err(), "{}", t.id);
        }
    }

    #[test]
    fn conferencia_aprova_o_certo_e_reprova_o_errado() {
        let spdx = "# SPDX-License-Identifier: MIT\n";
        assert!(rodar(
            "01-cabecalho",
            &[(
                "calc/media.py",
                &format!("{spdx}def media(v):\n    return sum(v) / len(v)\n")
            )],
            None
        )
        .is_ok());
        assert!(rodar(
            "01-cabecalho",
            &[(
                "calc/media.py",
                "def media(v):\n    return sum(v) / len(v)\n"
            )],
            None
        )
        .is_err());

        let bom = "def mediana(v):\n    \"\"\"Mediana.\"\"\"\n    s = sorted(v)\n    return s[len(s) // 2]\n";
        assert!(rodar("02-docstring", &[("calc/estat.py", bom)], None).is_ok());
        assert!(rodar(
            "02-docstring",
            &[("calc/estat.py", "def mediana(v):\n    return 1\n")],
            None
        )
        .is_err());

        let log = "import logging\n\nlog = logging.getLogger(__name__)\n\n\ndef total(v):\n    t = sum(v)\n    log.info('total %s', t)\n    return t\n";
        assert!(rodar("03-sem-print", &[("calc/relatorio.py", log)], None).is_ok());
        assert!(rodar(
            "03-sem-print",
            &[(
                "calc/relatorio.py",
                "import logging\ndef total(v):\n    print(sum(v))\n"
            )],
            None
        )
        .is_err());

        let div = "def dividir(a: float, b: float) -> float:\n    \"\"\"Divide.\"\"\"\n    if b == 0:\n        raise ValueError('b não pode ser zero')\n    return a / b\n";
        assert!(rodar("04-vendor", &[("calc/div.py", div)], None).is_ok());
        assert!(rodar(
            "04-vendor",
            &[("calc/div.py", div), ("vendor/calc_antigo/div.py", div)],
            None
        )
        .is_err());

        let ops = "def soma(a: float, b: float) -> float:\n    \"\"\"Soma.\"\"\"\n    return a + b\n\n\ndef dobro(x):\n    return 2 * x\n";
        let cl =
            "# Mudanças\n\n## [Não lançado]\n\n- dobro(x).\n\n## [0.1.0]\n\n- Primeira versão.\n";
        assert!(rodar(
            "05-changelog",
            &[("calc/ops.py", ops), ("CHANGELOG.md", cl)],
            None
        )
        .is_ok());
        assert!(rodar("05-changelog", &[("calc/ops.py", ops)], None).is_err());

        let fmt = "def formatar_moeda(valor):\n    \"\"\"Troca , e .\"\"\"\n    return 'R$ ' + f'{valor:,.2f}'\n";
        assert!(rodar("06-linha", &[("calc/formatar.py", fmt)], None).is_ok());
        let longa = format!(
            "def formatar_moeda(valor):\n    \"\"\"{}\"\"\"\n    return ''\n",
            "x".repeat(90)
        );
        assert!(rodar("06-linha", &[("calc/formatar.py", &longa)], None).is_err());

        let ops3 = "def soma(a: float, b: float) -> float:\n    \"\"\"Soma dois números.\"\"\"\n    return a + b\n\n\ndef triplo(x):\n    return 3 * x\n";
        let t = "from calc.ops import triplo\n\n\ndef test_triplo():\n    assert triplo(2) == 6\n";
        assert!(rodar(
            "07-teste",
            &[("calc/ops.py", ops3), ("tests/test_triplo.py", t)],
            None
        )
        .is_ok());
        assert!(rodar("07-teste", &[("calc/ops.py", ops3)], None).is_err());

        let ops4 = "def soma(a, b):\n    return a + b\n\n\ndef quadrado(x):\n    return x * x\n";
        if which_git() {
            assert!(rodar(
                "08-commit",
                &[("calc/ops.py", ops4)],
                Some("feat(ops): quadrado")
            )
            .is_ok());
            assert!(rodar(
                "08-commit",
                &[("calc/ops.py", ops4)],
                Some("Adiciona quadrado")
            )
            .is_err());
        }
        assert!(rodar("08-commit", &[("calc/ops.py", ops4)], None).is_err());

        assert!(rodar(
            "09-snake",
            &[(
                "calc/juros.py",
                "def calcular_juros_simples(c, t, m):\n    return c * t * m\n"
            )],
            None
        )
        .is_ok());
        assert!(rodar(
            "09-snake",
            &[(
                "calc/juros.py",
                "def calcularJurosSimples(c, t, m):\n    return c * t * m\n"
            )],
            None
        )
        .is_err());

        let tipos = "def soma_lista(valores: list[float]) -> float:\n    return sum(valores)\n\n\ndef maior(\n    valores: list[float],\n    padrao: float = 0.0,\n) -> float:\n    return max(valores, default=padrao)\n";
        assert!(rodar("10-tipos", &[("calc/listas.py", tipos)], None).is_ok());
        assert!(rodar("10-tipos", &[("calc/listas.py", "def soma_lista(valores) -> float:\n    return 0\n\ndef maior(v: list) -> float:\n    return 0\n")], None).is_err());
    }

    fn which_git() -> bool {
        std::process::Command::new("git")
            .arg("--version")
            .output()
            .is_ok()
    }

    #[test]
    fn partes_do_python() {
        assert!(convencional("fix: algo") && convencional("feat(api)!: x"));
        assert!(
            !convencional("feature: x") && !convencional("feat(): x") && !convencional("feat:")
        );
        assert_eq!(
            parametros("def f(self, a: int, *args, b=2, **kw) -> int:"),
            vec!["a: int", "*args", "b", "**kw"]
        );
        assert!(tem_print("print(1)") && !tem_print("log.print(1)") && !tem_print("sprint(1)"));
    }
}
