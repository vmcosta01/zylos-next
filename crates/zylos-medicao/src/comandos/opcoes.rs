//! Lê `--chave valor`, as chaves sem valor e o que vem depois de `--`.

use std::collections::BTreeMap;
use std::str::FromStr;

const SEM_VALOR: [&str; 3] = ["--json", "--maior", "--sem-conferencia"];

/// As opções que ainda não foram usadas.
pub struct Opcoes {
    valores: BTreeMap<String, String>,
    /// O que veio depois de `--`.
    pub resto: Vec<String>,
}

impl Opcoes {
    pub fn ler(args: &[String]) -> Result<Opcoes, String> {
        let mut valores = BTreeMap::new();
        let mut i = args.iter();
        while let Some(a) = i.next() {
            if a == "--" {
                break;
            }
            if !a.starts_with("--") {
                return Err(format!("não entendi `{a}`: o que roda vem depois de --"));
            }
            let valor = if SEM_VALOR.contains(&a.as_str()) {
                String::new()
            } else {
                i.next().ok_or_else(|| format!("{a} sem valor"))?.clone()
            };
            if valores.insert(a.clone(), valor).is_some() {
                return Err(format!("{a} repetido"));
            }
        }
        Ok(Opcoes {
            valores,
            resto: i.cloned().collect(),
        })
    }

    pub fn texto(&mut self, chave: &str) -> Option<String> {
        self.valores.remove(chave)
    }

    pub fn exigir(&mut self, chave: &str) -> Result<String, String> {
        self.texto(chave).ok_or_else(|| format!("falta {chave}"))
    }

    pub fn chave(&mut self, chave: &str) -> bool {
        self.texto(chave).is_some()
    }

    pub fn numero<T: FromStr>(&mut self, chave: &str) -> Result<Option<T>, String> {
        self.texto(chave)
            .map(|v| {
                v.parse()
                    .map_err(|_| format!("{chave}: `{v}` não é um número que serve"))
            })
            .transpose()
    }

    /// Um comando escrito numa opção: palavras separadas por espaço ou uma lista JSON.
    pub fn comando(&mut self, chave: &str) -> Result<Option<Vec<String>>, String> {
        let Some(v) = self.texto(chave) else {
            return Ok(None);
        };
        let argv: Vec<String> = if v.trim_start().starts_with('[') {
            serde_json::from_str(&v).map_err(|e| format!("{chave}: {e}"))?
        } else {
            v.split_whitespace().map(str::to_string).collect()
        };
        if argv.is_empty() {
            return Err(format!("{chave} vazio"));
        }
        Ok(Some(argv))
    }

    /// Reclama do que sobrou, para um erro de digitação não passar calado.
    pub fn fim(&self) -> Result<(), String> {
        match self.valores.keys().next() {
            Some(k) => Err(format!("opção desconhecida: {k}")),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ler(args: &[&str]) -> Result<Opcoes, String> {
        Opcoes::ler(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn separa_opcoes_e_comando() {
        let mut o = ler(&["--a", "1", "--json", "--c", "x y", "--", "prog", "--a"]).unwrap();
        assert_eq!(o.numero("--a"), Ok(Some(1u32)));
        assert!(o.chave("--json"));
        assert!(o.fim().is_err());
        assert_eq!(
            o.comando("--c").unwrap().unwrap(),
            ["x".to_string(), "y".into()]
        );
        assert!(o.fim().is_ok());
        assert_eq!(o.resto, ["prog".to_string(), "--a".into()]);
    }

    #[test]
    fn lista_json_guarda_o_espaco() {
        let mut o = ler(&["--c", r#"["C:\\Meus Programas\\p.exe","a b"]"#]).unwrap();
        assert_eq!(
            o.comando("--c").unwrap().unwrap(),
            [r"C:\Meus Programas\p.exe".to_string(), "a b".into()]
        );
    }

    #[test]
    fn erros_de_digitacao_sao_recusados() {
        assert!(ler(&["solto"]).is_err());
        assert!(ler(&["--a"]).is_err());
        assert!(ler(&["--a", "1", "--a", "2"]).is_err());
    }
}
