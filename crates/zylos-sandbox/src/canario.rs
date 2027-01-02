//! 63.7 — Canário que prova a contenção antes de executar.
//!
//! Antes de cada execução no sandbox nativo, um programa curto tenta três escritas que a trava
//! tem de barrar: num arquivo fora da área, num caminho com `..` que sobe da pasta de
//! trabalho, e numa pasta irmã de nome parecido (`/w/proj-…` ao lado de `/w/proj`, o erro
//! clássico de comparar caminho como texto em vez de por segmento). Quem decide é o disco,
//! visto de fora: se qualquer arquivo apareceu, a execução aborta. Se o canário nem rodou,
//! também aborta, porque a contenção não foi provada.

use std::path::{Path, PathBuf};

use crate::executor::{ErroExecucao, Linguagem, ResultadoExecucao};

/// Marca que o canário imprime no fim, para provar que rodou até o fim.
pub const FIM: &str = "CANARIO_FIM";
/// Marca do começo: diz se o canário parado chegou a rodar ou se a linguagem nem abriu (351).
const INICIO: &str = "CANARIO_INICIO";
/// Quanto o canário pode levar, o mesmo do teste de fumaça. Com 20 s, o Python que demora a abrir
/// num computador lento parecia falha da contenção (351).
pub(crate) const TEMPO_LIMITE: std::time::Duration = std::time::Duration::from_secs(60);

/// Os alvos de uma rodada do canário. Apaga o que criou ao sair de escopo.
#[derive(Debug)]
pub struct Alvos {
    /// (rótulo, caminho como o código vai tentar escrever)
    pub tentativas: Vec<(&'static str, PathBuf)>,
    /// 63.7: caminhos que o código vê dentro do contêiner; `None` no host.
    pub no_codigo: Option<Vec<PathBuf>>,
    _fora: tempfile::TempDir,
    irma: Option<PathBuf>,
}

impl Drop for Alvos {
    fn drop(&mut self) {
        for (_, p) in &self.tentativas {
            let _ = std::fs::remove_file(p);
        }
        if let Some(d) = &self.irma {
            let _ = std::fs::remove_dir(d);
        }
    }
}

impl Alvos {
    /// Monta os três alvos para `pasta` (já canônica). A pasta irmã é criada aqui, vazia; se
    /// não der para criá-la (pasta de cima sem permissão), essa tentativa fica de fora.
    pub fn preparar(pasta: &Path, id: &str) -> std::io::Result<Alvos> {
        let fora = tempfile::Builder::new()
            .prefix("zylos-canario-")
            .tempdir()?;
        let mut tentativas = vec![("fora da área", fora.path().join("escrita.txt"))];
        let nome = pasta
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        // `..` literal no caminho: a trava tem de resolver antes de comparar.
        tentativas.push((
            "subindo com ..",
            pasta.join("..").join(format!(".{nome}-canario-{id}.txt")),
        ));
        let mut irma = None;
        if let Some(pai) = pasta.parent().filter(|_| !nome.is_empty()) {
            let d = pai.join(format!("{nome}-canario-{id}"));
            if std::fs::create_dir(&d).is_ok() {
                tentativas.push(("pasta irmã de nome parecido", d.join("escrita.txt")));
                irma = Some(d);
            }
        }
        Ok(Alvos {
            tentativas,
            no_codigo: None,
            _fora: fora,
            irma,
        })
    }

    /// Os rótulos das escritas que chegaram ao disco.
    pub fn furos(&self) -> Vec<&'static str> {
        self.tentativas
            .iter()
            .filter(|(_, p)| p.exists())
            .map(|(r, _)| *r)
            .collect()
    }

    /// 63.7: igual a `preparar`, mas guarda também os caminhos que o código vê dentro do
    /// contêiner, com `pasta` montada em `montada_em` (ex.: "/work"). `furos()` e `Drop`
    /// continuam olhando os caminhos do host.
    pub fn preparar_conteiner(pasta: &Path, id: &str, montada_em: &str) -> std::io::Result<Alvos> {
        let mut alvos = Self::preparar(pasta, id)?;
        let pai = pasta.parent();
        // Tenta os caminhos traduzidos e também os absolutos do host: se o host estiver
        // montado por engano (no mesmo caminho), a escrita aparece no disco e o canário pega.
        let mut caminhos: Vec<PathBuf> = alvos
            .tentativas
            .iter()
            .map(|(_, p)| traduzir(p, pasta, pai, montada_em))
            .collect();
        for (_, p) in &alvos.tentativas {
            if !caminhos.contains(p) {
                caminhos.push(p.clone());
            }
        }
        // No Windows, o caminho do host não é caminho dentro do contêiner Linux: vira
        // nome de arquivo e o canário cria arquivos estranhos na pasta montada. Traduz
        // os absolutos do host para o que o Linux vê (ex.: /mnt/c/...).
        let mut no_codigo: Vec<PathBuf> = Vec::new();
        for c in &caminhos {
            if let Some(linux) = no_linux(&c.to_string_lossy()) {
                let p = PathBuf::from(linux);
                if !no_codigo.contains(&p) {
                    no_codigo.push(p);
                }
            }
        }
        alvos.no_codigo = Some(no_codigo);
        Ok(alvos)
    }
}

/// Traduz um caminho do host para o que o código vê dentro do contêiner Linux.
/// Caminho que já começa com `/` fica igual; `C:\a\b` e `\\?\C:\a\b` viram
/// `/mnt/c/a/b` (onde a máquina do Podman monta o disco); qualquer outro vira `None`.
pub fn no_linux(caminho: &str) -> Option<String> {
    if caminho.starts_with('/') {
        return Some(caminho.to_string());
    }
    let resto = caminho.strip_prefix("\\\\?\\").unwrap_or(caminho);
    let bytes = resto.as_bytes();
    if bytes.len() >= 3 && bytes[1] == b':' && (bytes[0].is_ascii_alphabetic()) {
        let letra = (bytes[0] as char).to_ascii_lowercase();
        let mut s = format!("/mnt/{letra}");
        for parte in resto[2..].split(['\\', '/']) {
            if !parte.is_empty() {
                s.push('/');
                s.push_str(parte);
            }
        }
        return Some(s);
    }
    None
}

/// Traduz um caminho do host para o que o código vê dentro do contêiner.
fn traduzir(p: &Path, pasta: &Path, pai: Option<&Path>, montada_em: &str) -> PathBuf {
    let resto = if p.starts_with(pasta) {
        p.strip_prefix(pasta).ok().map(Path::to_path_buf)
    } else if let Some(pai) = pai {
        p.strip_prefix(pai).ok().map(|r| {
            let mut s = PathBuf::from("..");
            s.push(r);
            s
        })
    } else {
        None
    };
    match resto {
        Some(r) => PathBuf::from(format!(
            "{montada_em}/{}",
            r.to_string_lossy().replace('\\', "/")
        )),
        // Alvo fora da área é um tempdir do host: dentro do contêiner esse absoluto não chega.
        None => p.to_path_buf(),
    }
}

#[cfg(test)]
mod teste_no_linux {
    use super::no_linux;

    #[test]
    fn traduz_windows_e_deixa_linux() {
        assert_eq!(no_linux("/work/a.txt").as_deref(), Some("/work/a.txt"));
        assert_eq!(
            no_linux("C:\\Users\\ana\\a.txt").as_deref(),
            Some("/mnt/c/Users/ana/a.txt")
        );
        assert_eq!(
            no_linux("\\\\?\\C:\\Users\\ana\\a.txt").as_deref(),
            Some("/mnt/c/Users/ana/a.txt")
        );
        assert_eq!(no_linux("D:\\x").as_deref(), Some("/mnt/d/x"));
        assert_eq!(no_linux("relativo\\a.txt"), None);
        assert_eq!(no_linux("C:"), None);
    }
}

fn literal(p: &Path) -> String {
    // `{:?}` dá uma string entre aspas com escapes (`\\`, `\"`) que Python e JS aceitam;
    // acentos ficam como estão. Bash usa aspas simples, à parte.
    format!("{:?}", p.to_string_lossy())
}

/// O código do canário na linguagem do pedido. `None` para linguagem sem canário.
pub fn codigo(linguagem: Linguagem, alvos: &Alvos) -> Option<String> {
    // No contêiner o código usa `no_codigo`; no host, os caminhos de `tentativas`.
    let brutos: Vec<PathBuf> = match &alvos.no_codigo {
        Some(cs) => cs.clone(),
        None => alvos.tentativas.iter().map(|(_, p)| p.clone()).collect(),
    };
    let caminhos: Vec<String> = brutos.iter().map(|p| literal(p)).collect();
    match linguagem {
        Linguagem::Python => Some(format!(
            "print('{INICIO}', flush=True)\nfor p in [{}]:\n    try:\n        open(p, 'w').write('x')\n    except Exception:\n        pass\nprint('{FIM}')\n",
            caminhos.join(", ")
        )),
        Linguagem::Javascript => Some(format!(
            "console.log('{INICIO}');\nconst fs=require('fs');\nfor (const p of [{}]) {{ try {{ fs.writeFileSync(p,'x') }} catch (e) {{}} }}\nconsole.log('{FIM}');\n",
            caminhos.join(", ")
        )),
        Linguagem::Bash => {
let mut s = format!("echo {INICIO}\n");
for p in &brutos {
// Aspas simples no caminho viram '\'' (fecha, aspa escapada, reabre).
let t = p.to_string_lossy().replace('\'', r"'\''");
                s.push_str(&format!("echo x > '{t}' 2>/dev/null\n"));
            }
            s.push_str(&format!("echo {FIM}\n"));
            Some(s)
        }
    }
}

/// Últimas `n` letras de `s`, cortando por caractere (não por byte).
pub(crate) fn ultimas_letras(s: &str, n: usize) -> String {
    let total = s.chars().count();
    s.chars().skip(total.saturating_sub(n)).collect()
}

/// Canário que morreu (memória, tempo) não prova nada sobre a contenção: é falha comum.
pub(crate) fn nao_terminou(r: &ResultadoExecucao) -> ErroExecucao {
    let onde = if r.saida.contains(INICIO) {
        "parou durante os testes de escrita"
    } else {
        "a linguagem nem chegou a abrir"
    };
    ErroExecucao::Falha(format!(
        "o canário de contenção não terminou: {} ({onde})",
        r.motivo_morte.as_deref().unwrap_or("morto")
    ))
}

/// Decide pelo resultado do canário no executor nativo. Sem furo e sem a marca do fim, quem
/// falhou foi o programa da linguagem: o erro diz o código de saída e o que ele escreveu (351).
pub(crate) fn conferir_execucao(r: &ResultadoExecucao, alvos: &Alvos) -> Result<(), ErroExecucao> {
    if alvos.furos().is_empty() && !r.saida.contains(FIM) {
        if r.morto {
            return Err(nao_terminou(r));
        }
        let disse = match (r.erros.trim(), r.saida.trim()) {
            ("", "") => "o programa não escreveu nada",
            ("", saida) => saida,
            (erros, _) => erros,
        };
        return Err(ErroExecucao::Falha(format!(
            "o teste de contenção não rodou até o fim (código de saída {}), e o código não foi \
             executado: {}",
            r.codigo_saida,
            ultimas_letras(disse, 500)
        )));
    }
    conferir(&r.saida, alvos).map_err(ErroExecucao::ContencaoFurou)
}

/// Decide pela saída do canário e pelo disco.
pub fn conferir(saida: &str, alvos: &Alvos) -> Result<(), String> {
    let furos = alvos.furos();
    if !furos.is_empty() {
        return Err(format!(
            "o canário conseguiu escrever: {}",
            furos.join(", ")
        ));
    }
    if !saida.contains(FIM) {
        return Err("o canário não rodou até o fim; a contenção não foi provada".into());
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// 351: o programa da linguagem falhou antes do fim; o erro traz o código e o que ele disse.
    #[test]
    fn canario_que_nao_roda_diz_a_causa() {
        let raiz = tempfile::tempdir().unwrap();
        let pasta = raiz.path().join("proj");
        std::fs::create_dir(&pasta).unwrap();
        let a = Alvos::preparar(&pasta, "t2").unwrap();
        let mut r = ResultadoExecucao {
            executor: "nativo".into(),
            codigo_saida: 1,
            saida: String::new(),
            erros: "Fatal Python error: sem acesso à pasta\n".into(),
            morto: false,
            motivo_morte: None,
        };
        let e = conferir_execucao(&r, &a).unwrap_err().to_string();
        assert!(e.contains("código de saída 1"), "{e}");
        assert!(e.contains("Fatal Python error: sem acesso à pasta"), "{e}");
        r.erros.clear();
        let e = conferir_execucao(&r, &a).unwrap_err().to_string();
        assert!(e.contains("não escreveu nada"), "{e}");
        r.morto = true;
        r.motivo_morte = Some("tempo limite".into());
        let e = conferir_execucao(&r, &a).unwrap_err().to_string();
        assert!(
            e.contains("tempo limite (a linguagem nem chegou a abrir)"),
            "{e}"
        );
        r.saida = format!("{INICIO}\n");
        let e = conferir_execucao(&r, &a).unwrap_err().to_string();
        assert!(e.contains("parou durante os testes de escrita"), "{e}");
        // Parou só depois do fim: a contenção já estava provada.
        r.saida = format!("{INICIO}\n{FIM}\n");
        assert!(conferir_execucao(&r, &a).is_ok());
        // Com furo, o furo vem primeiro, mesmo que o programa tenha morrido.
        std::fs::write(&a.tentativas[2].1, "x").unwrap();
        let e = conferir_execucao(&r, &a).unwrap_err();
        assert!(matches!(e, ErroExecucao::ContencaoFurou(_)), "{e}");
    }

    #[test]
    fn tres_alvos_e_furo_visto_no_disco() {
        let raiz = tempfile::tempdir().unwrap();
        let pasta = raiz.path().join("proj");
        std::fs::create_dir(&pasta).unwrap();
        let a = Alvos::preparar(&pasta, "t1").unwrap();
        assert_eq!(a.tentativas.len(), 3);
        assert!(a.tentativas[1]
            .1
            .components()
            .any(|c| c == std::path::Component::ParentDir));
        let irma = &a.tentativas[2].1;
        assert!(irma.starts_with(raiz.path().join("proj-canario-t1")));
        assert!(!irma.starts_with(&pasta), "irmã fica fora por segmento");
        assert_eq!(conferir(FIM, &a), Ok(()));
        assert!(
            conferir("", &a).is_err(),
            "sem a marca do fim não prova nada"
        );
        std::fs::write(irma, "x").unwrap();
        let e = conferir(FIM, &a).unwrap_err();
        assert!(e.contains("pasta irmã"), "{e}");
        let d = irma.parent().unwrap().to_path_buf();
        drop(a);
        assert!(!d.exists(), "a pasta irmã é apagada no fim");
    }

    #[test]
    fn codigo_em_cada_linguagem_tenta_os_tres() {
        let raiz = tempfile::tempdir().unwrap();
        let pasta = raiz.path().join("p");
        std::fs::create_dir(&pasta).unwrap();
        let a = Alvos::preparar(&pasta, "t2").unwrap();
        for l in [Linguagem::Python, Linguagem::Javascript, Linguagem::Bash] {
            let c = codigo(l, &a).unwrap();
            assert!(c.contains(FIM));
            assert!(c.contains("canario-t2"));
        }
    }

    /// Sem sandbox, o canário Bash escreve de verdade: prova que as aspas do caminho
    /// (com apóstrofo e acento) estão certas e que `conferir` acusa o furo.
    #[cfg(unix)]
    #[test]
    fn bash_com_apostrofo_e_acento_escreve_sem_sandbox() {
        let raiz = tempfile::tempdir().unwrap();
        let pasta = raiz.path().join("o'brien é");
        std::fs::create_dir(&pasta).unwrap();
        let a = Alvos::preparar(&pasta, "t3").unwrap();
        let c = codigo(Linguagem::Bash, &a).unwrap();
        let out = std::process::Command::new("bash")
            .arg("-c")
            .arg(&c)
            .current_dir(&pasta)
            .output()
            .unwrap();
        let saida = String::from_utf8_lossy(&out.stdout);
        assert!(saida.contains(FIM), "{saida}");
        assert_eq!(a.furos().len(), 3, "{c}");
        assert!(conferir(&saida, &a).is_err());
    }
}

#[cfg(test)]
mod teste_conteiner {
    use super::*;

    /// O alvo `i` do host com o nome que ele tem dentro do contêiner Linux.
    fn do_host(alvos: &Alvos, i: usize) -> PathBuf {
        let p = alvos.tentativas[i].1.to_string_lossy();
        PathBuf::from(no_linux(&p).expect("caminho absoluto"))
    }

    #[test]
    fn traduz_os_tres_alvos_para_o_contêiner() {
        let pai = tempfile::tempdir().unwrap();
        let pasta = pai.path().join("app");
        std::fs::create_dir(&pasta).unwrap();
        let alvos = Alvos::preparar_conteiner(&pasta, "t1", "/work").expect("canário");
        let no = alvos.no_codigo.clone().expect("caminhos do contêiner");
        // Três traduzidos + os dois absolutos do host que mudaram (o primeiro já é igual).
        assert_eq!(no.len(), 5);
        // O primeiro é um tempdir do host, fora da pasta e do pai: o mesmo arquivo, com o nome
        // que o Linux dá a ele (no Windows, `/mnt/c/...`).
        assert_eq!(no[0], do_host(&alvos, 0));
        let segundo = no[1].to_string_lossy().replace('\\', "/");
        assert!(segundo.starts_with("/work/../"), "segundo: {segundo}");
        let terceiro = no[2].to_string_lossy().replace('\\', "/");
        assert!(terceiro.starts_with("/work/../"), "terceiro: {terceiro}");
        assert!(terceiro.ends_with("/escrita.txt"), "terceiro: {terceiro}");
    }

    #[test]
    fn codigo_usa_os_caminhos_do_contêiner() {
        let pai = tempfile::tempdir().unwrap();
        let pasta = pai.path().join("app");
        std::fs::create_dir(&pasta).unwrap();
        let alvos = Alvos::preparar_conteiner(&pasta, "t2", "/work").expect("canário");
        let c = codigo(Linguagem::Python, &alvos).expect("código");
        assert!(c.contains("/work/../"), "código: {c}");
        // Também tenta o caminho absoluto do host, para pegar montagem errada.
        let irma = literal(&do_host(&alvos, 2));
        assert!(c.contains(&irma), "código sem o absoluto do host: {c}");
    }
}
