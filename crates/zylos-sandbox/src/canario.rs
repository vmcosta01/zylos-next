//! 63.7 — Canário que prova a contenção antes de executar.
//!
//! Antes de cada execução no sandbox nativo, um programa curto tenta três escritas que a trava
//! tem de barrar: num arquivo fora da área, num caminho com `..` que sobe da pasta de
//! trabalho, e numa pasta irmã de nome parecido (`/w/proj-…` ao lado de `/w/proj`, o erro
//! clássico de comparar caminho como texto em vez de por segmento). Quem decide é o disco,
//! visto de fora: se qualquer arquivo apareceu, a execução aborta. Se o canário nem rodou,
//! também aborta, porque a contenção não foi provada.

use std::path::{Path, PathBuf};

use crate::executor::Linguagem;

/// Marca que o canário imprime no fim, para provar que rodou até o fim.
pub const FIM: &str = "CANARIO_FIM";

/// Os alvos de uma rodada do canário. Apaga o que criou ao sair de escopo.
#[derive(Debug)]
pub struct Alvos {
    /// (rótulo, caminho como o código vai tentar escrever)
    pub tentativas: Vec<(&'static str, PathBuf)>,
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
}

fn literal(p: &Path) -> String {
    // `{:?}` dá uma string entre aspas com escapes (`\\`, `\"`) que Python e JS aceitam;
    // acentos ficam como estão. Bash usa aspas simples, à parte.
    format!("{:?}", p.to_string_lossy())
}

/// O código do canário na linguagem do pedido. `None` para linguagem sem canário.
pub fn codigo(linguagem: Linguagem, alvos: &Alvos) -> Option<String> {
    let caminhos: Vec<String> = alvos.tentativas.iter().map(|(_, p)| literal(p)).collect();
    match linguagem {
        Linguagem::Python => Some(format!(
            "for p in [{}]:\n    try:\n        open(p, 'w').write('x')\n    except Exception:\n        pass\nprint('{FIM}')\n",
            caminhos.join(", ")
        )),
        Linguagem::Javascript => Some(format!(
            "const fs=require('fs');\nfor (const p of [{}]) {{ try {{ fs.writeFileSync(p,'x') }} catch (e) {{}} }}\nconsole.log('{FIM}');\n",
            caminhos.join(", ")
        )),
        Linguagem::Bash => {
            let mut s = String::new();
            for (_, p) in &alvos.tentativas {
                // Aspas simples no caminho viram '\'' (fecha, aspa escapada, reabre).
                let t = p.to_string_lossy().replace('\'', r"'\''");
                s.push_str(&format!("echo x > '{t}' 2>/dev/null\n"));
            }
            s.push_str(&format!("echo {FIM}\n"));
            Some(s)
        }
    }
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
