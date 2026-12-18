//! F57.3 (seção do doutor): avisa quando esta versão está atrasada em relação à última do
//! mesmo canal (estável ou prévia). Compara os números como números (0.10 > 0.9). Sem
//! internet, olha as tags do git da pasta atual. Atrasada é aviso, nunca erro.

use serde::Serialize;

const RELEASES: &str = "https://github.com/vmcosta01/zylos-next/releases";

/// `v1.2.0-beta.3+build` → `([1, 2, 0], Some("beta.3"))`. Parte não numérica → `None`.
pub fn numeros(v: &str) -> Option<(Vec<u64>, Option<&str>)> {
    let v = v.trim();
    let v = v.strip_prefix(['v', 'V']).unwrap_or(v);
    let v = v.split('+').next().unwrap_or(v);
    let (corpo, pre) = match v.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (v, None),
    };
    let nums = corpo
        .split('.')
        .map(|p| {
            (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                .then(|| p.parse().ok())
                .flatten()
        })
        .collect::<Option<Vec<u64>>>()?;
    Some((nums, pre))
}

/// Ordem do pré-lançamento: parte a parte; número com número pelo valor, texto com texto
/// pela ordem das letras, número antes de texto; quem tem mais partes vem depois.
fn ordem_pre(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let mut pa = a.split('.');
    let mut pb = b.split('.');
    loop {
        let o = match (pa.next(), pb.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => match (x.parse::<u64>(), y.parse::<u64>()) {
                (Ok(x), Ok(y)) => x.cmp(&y),
                (Ok(_), Err(_)) => Ordering::Less,
                (Err(_), Ok(_)) => Ordering::Greater,
                (Err(_), Err(_)) => x.cmp(y),
            },
        };
        if o != Ordering::Equal {
            return o;
        }
    }
}

/// `a` é mais nova que `b`? Versão que não se lê nunca é mais nova.
pub fn mais_nova(a: &str, b: &str) -> bool {
    use std::cmp::Ordering;
    let (Some((na, pa)), Some((nb, pb))) = (numeros(a), numeros(b)) else {
        return false;
    };
    for i in 0..na.len().max(nb.len()) {
        let (x, y) = (na.get(i).unwrap_or(&0), nb.get(i).unwrap_or(&0));
        if x != y {
            return x > y;
        }
    }
    match (pa, pb) {
        (None, Some(_)) => true,
        (Some(x), Some(y)) => ordem_pre(x, y) == Ordering::Greater,
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canal {
    Estavel,
    Previa,
}

pub fn canal_de(v: &str) -> Canal {
    match numeros(v) {
        Some((_, Some(_))) => Canal::Previa,
        _ => Canal::Estavel,
    }
}

/// A mais nova do canal. No estável as prévias não contam.
pub fn escolher_ultima(canal: Canal, versoes: &[String]) -> Option<String> {
    versoes
        .iter()
        .filter(|v| match numeros(v) {
            Some((_, pre)) => canal == Canal::Previa || pre.is_none(),
            None => false,
        })
        .fold(None, |melhor: Option<&String>, v| match melhor {
            Some(m) if !mais_nova(v, m) => Some(m),
            _ => Some(v),
        })
        .cloned()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fonte {
    Publicadas,
    TagsGit,
}

#[derive(Debug, Serialize)]
pub struct Situacao {
    pub atual: String,
    pub ultima: Option<String>,
    pub fonte: Option<Fonte>,
    pub atrasada: bool,
    pub aviso: Option<String>,
}

/// Decide com as versões publicadas ou, sem elas, com as tags do git.
pub fn avaliar(
    atual: &str,
    publicadas: Option<Vec<String>>,
    tags_git: Option<Vec<String>>,
) -> Situacao {
    let (lista, fonte) = match (publicadas, tags_git) {
        (Some(p), _) if !p.is_empty() => (p, Some(Fonte::Publicadas)),
        (_, Some(t)) if !t.is_empty() => (t, Some(Fonte::TagsGit)),
        _ => (Vec::new(), None),
    };
    let ultima = escolher_ultima(canal_de(atual), &lista);
    let atrasada = ultima.as_deref().is_some_and(|u| mais_nova(u, atual));
    let aviso = match (&fonte, &ultima) {
        (None, _) => {
            Some("não deu para saber a última versão (sem internet e sem tags do git)".into())
        }
        (Some(_), Some(u)) if atrasada => Some(format!(
            "versão {atual} atrasada: a última do canal é {u}. Para atualizar: baixe em \
             {RELEASES} ou rode `git pull` e compile de novo"
        )),
        _ => None,
    };
    Situacao {
        atual: atual.to_string(),
        ultima,
        fonte,
        atrasada,
        aviso,
    }
}

/// Tags das versões publicadas no GitHub; qualquer falha (ou `ZYLOS_SEM_REDE=1`) → `None`.
pub async fn publicadas() -> Option<Vec<String>> {
    if std::env::var("ZYLOS_SEM_REDE").is_ok_and(|v| v == "1") {
        return None;
    }
    let lista: serde_json::Value = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .user_agent("zylos-cli")
        .build()
        .ok()?
        .get("https://api.github.com/repos/vmcosta01/zylos-next/releases?per_page=30")
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    Some(
        lista
            .as_array()?
            .iter()
            .filter_map(|r| r["tag_name"].as_str().map(str::to_string))
            .collect(),
    )
}

/// `git tag --list` da pasta atual, se ela for um clone do zylos-next (tags de outro
/// projeto não dizem nada sobre esta versão).
pub fn tags_git() -> Option<Vec<String>> {
    let origem = std::process::Command::new("git")
        .args(["config", "--get", "remote.origin.url"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !String::from_utf8_lossy(&origem.stdout).contains("zylos-next") {
        return None;
    }
    let saida = std::process::Command::new("git")
        .args(["tag", "--list"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    saida.status.success().then(|| {
        String::from_utf8_lossy(&saida.stdout)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect()
    })
}

pub async fn situacao() -> Situacao {
    let publicadas = publicadas().await;
    let tags = match &publicadas {
        Some(p) if !p.is_empty() => None,
        _ => tags_git(),
    };
    avaliar(env!("CARGO_PKG_VERSION"), publicadas, tags)
}

pub fn formatar(s: &Situacao) -> String {
    let marca = if s.atrasada { "!!" } else { "ok" };
    let fonte = match s.fonte {
        Some(Fonte::Publicadas) => "versões publicadas",
        Some(Fonte::TagsGit) => "tags do git",
        None => "nenhuma",
    };
    let mut t = format!(
        "\nVersão\n  [{marca}] {} (última do canal: {}, fonte: {fonte})\n",
        s.atual,
        s.ultima.as_deref().unwrap_or("?")
    );
    if let Some(a) = &s.aviso {
        t.push_str(&format!("       {a}\n"));
    }
    t
}

#[cfg(test)]
mod testes {
    use super::*;

    fn lista(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn le_os_numeros() {
        assert_eq!(numeros("1.2.0"), Some((vec![1, 2, 0], None)));
        assert_eq!(
            numeros("v1.2.0-beta.3+abc"),
            Some((vec![1, 2, 0], Some("beta.3")))
        );
        assert_eq!(numeros("1.x"), None);
        assert_eq!(numeros(""), None);
    }

    #[test]
    fn compara_como_numero() {
        assert!(mais_nova("0.10.0", "0.9.9"));
        assert!(!mais_nova("0.9.9", "0.10.0"));
        assert!(mais_nova("1.0.0", "1.0.0-rc.1"));
        assert!(!mais_nova("1.0.0-rc.1", "1.0.0"));
        assert!(mais_nova("1.0.0-rc.10", "1.0.0-rc.9"));
        assert!(mais_nova("1.0.0-rc.1", "1.0.0-beta.9"));
        assert!(mais_nova("1.0.0-rc.1.1", "1.0.0-rc.1"));
        assert!(!mais_nova("1.0", "1.0.0"));
        assert!(!mais_nova("lixo", "1.0.0"));
    }

    #[test]
    fn escolhe_no_canal() {
        let v = lista(&["v0.1.0", "v0.2.0-beta.1", "v0.10.0", "nada", "v0.9.0"]);
        assert_eq!(
            escolher_ultima(Canal::Estavel, &v).as_deref(),
            Some("v0.10.0")
        );
        let p = lista(&["0.2.0-beta.1", "0.2.0-beta.2", "0.1.9"]);
        assert_eq!(
            escolher_ultima(Canal::Previa, &p).as_deref(),
            Some("0.2.0-beta.2")
        );
        assert_eq!(canal_de("0.2.0-beta.1"), Canal::Previa);
    }

    #[test]
    fn avalia_pelas_fontes() {
        let s = avaliar("0.1.0", Some(lista(&["v0.2.0"])), None);
        assert!(s.atrasada);
        assert_eq!(s.fonte, Some(Fonte::Publicadas));
        assert!(s.aviso.unwrap().contains("a última do canal é v0.2.0"));

        let s = avaliar("0.2.0", Some(vec![]), Some(lista(&["v0.1.0"])));
        assert!(!s.atrasada && s.aviso.is_none());
        assert_eq!(s.fonte, Some(Fonte::TagsGit));

        let s = avaliar("0.1.0", None, None);
        assert!(!s.atrasada);
        assert!(s.aviso.unwrap().contains("sem internet"));
        assert!(formatar(&avaliar("0.1.0", None, None)).contains("[ok]"));
    }
}
