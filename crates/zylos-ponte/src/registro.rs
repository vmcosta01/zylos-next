//! Rastros de banco no registro do Windows. Só leitura.

use crate::conexoes::no_texto;
use crate::varredor::{Forca, Motor, Rastro};

/// Programa de 32 bits num Windows de 64 grava no segundo ramo.
const RAMOS: [&str; 2] = [r"SOFTWARE", r"SOFTWARE\WOW6432Node"];
const INSTANCIAS_SQL: &str = r"Microsoft\Microsoft SQL Server\Instance Names\SQL";
const CHAVES: &[(&str, Motor)] = &[
    (
        r"Firebird Project\Firebird Server\Instances",
        Motor::Firebird,
    ),
    (r"Sybase\SQL Anywhere", Motor::SqlAnywhere),
    (r"SAP\SQL Anywhere", Motor::SqlAnywhere),
    (r"Pervasive Software", Motor::Btrieve),
    (r"PostgreSQL\Installations", Motor::Postgres),
    (r"MySQL AB", Motor::Mysql),
    (r"InterSystems\Cache", Motor::Cache),
    (r"ORACLE", Motor::Oracle),
];

/// O que o registro mostra, em caminhos relativos a HKLM. Chave que não existe é vazia.
trait Registro {
    fn subchaves(&self, caminho: &str) -> Vec<String>;
    fn valores_texto(&self, caminho: &str) -> Vec<(String, String)>;
}

/// Servidores de banco instalados e conexões guardadas pelo programa. Fora do Windows, vazio.
pub fn do_registro(programa: &str) -> Vec<Rastro> {
    #[cfg(windows)]
    return rastros(&Hklm, programa);
    #[cfg(not(windows))]
    {
        let _ = programa;
        Vec::new()
    }
}

#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "fora do Windows só os testes usam")
)]
fn rastros(r: &dyn Registro, programa: &str) -> Vec<Rastro> {
    let mut achados = Vec::new();
    let mut pista = |motor, caminho: &str, motivo: String| {
        achados.push(Rastro {
            motor,
            forca: Forca::Pista,
            onde: format!(r"registro: HKLM\{caminho}"),
            motivo,
        });
    };
    let programa = programa.trim().to_lowercase();
    for ramo in RAMOS {
        let sql = format!(r"{ramo}\{INSTANCIAS_SQL}");
        for (instancia, _) in r.valores_texto(&sql) {
            pista(Motor::SqlServer, &sql, format!("instância {instancia}"));
        }
        for (chave, motor) in CHAVES {
            let caminho = format!(r"{ramo}\{chave}");
            if !r.subchaves(&caminho).is_empty() || !r.valores_texto(&caminho).is_empty() {
                pista(*motor, &caminho, "servidor ou cliente instalado".into());
            }
        }
        if programa.chars().count() < 4 {
            continue;
        }
        // O fabricante e o programa ficam nos dois primeiros níveis.
        for fabricante in r.subchaves(ramo) {
            let pai = format!(r"{ramo}\{fabricante}");
            let do_programa = |nome: &str| nome.to_lowercase().contains(&programa);
            let mut caminhos: Vec<String> = r
                .subchaves(&pai)
                .into_iter()
                .filter(|n| do_programa(n) || do_programa(&fabricante))
                .map(|n| format!(r"{pai}\{n}"))
                .collect();
            if do_programa(&fabricante) {
                caminhos.push(pai);
            }
            for caminho in caminhos {
                for (nome, valor) in r.valores_texto(&caminho) {
                    for motor in no_texto("", &valor).into_iter().filter_map(|c| c.motor) {
                        pista(motor, &caminho, format!("conexão guardada em {nome}"));
                    }
                }
            }
        }
    }
    achados
}

#[cfg(windows)]
struct Hklm;

#[cfg(windows)]
impl Hklm {
    fn abrir(caminho: &str) -> Option<winreg::RegKey> {
        winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(caminho, winreg::enums::KEY_READ)
            .ok()
    }
}

#[cfg(windows)]
impl Registro for Hklm {
    fn subchaves(&self, caminho: &str) -> Vec<String> {
        Self::abrir(caminho)
            .map(|c| c.enum_keys().filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    fn valores_texto(&self, caminho: &str) -> Vec<(String, String)> {
        use winreg::types::FromRegValue;
        Self::abrir(caminho)
            .map(|c| {
                c.enum_values()
                    .filter_map(Result::ok)
                    .filter_map(|(nome, v)| Some((nome, String::from_reg_value(&v).ok()?)))
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;

    /// caminho → valores
    struct Falso(BTreeMap<&'static str, Vec<(&'static str, &'static str)>>);

    impl Registro for Falso {
        fn subchaves(&self, caminho: &str) -> Vec<String> {
            let mut nomes: Vec<String> = self
                .0
                .keys()
                .filter_map(|k| k.strip_prefix(caminho)?.strip_prefix('\\'))
                .filter_map(|r| r.split('\\').next().map(String::from))
                .collect();
            nomes.dedup();
            nomes
        }

        fn valores_texto(&self, caminho: &str) -> Vec<(String, String)> {
            let v = self.0.get(caminho).into_iter().flatten();
            v.map(|(a, b)| (a.to_string(), b.to_string())).collect()
        }
    }

    #[test]
    fn acha_instancias_nos_dois_ramos_e_nunca_a_senha() {
        let r = Falso(BTreeMap::from([
            (
                r"SOFTWARE\Microsoft\Microsoft SQL Server\Instance Names\SQL",
                vec![("SQLEXPRESS", "MSSQL15.SQLEXPRESS")],
            ),
            (
                r"SOFTWARE\WOW6432Node\Microsoft\Microsoft SQL Server\Instance Names\SQL",
                vec![("ANTIGO", "MSSQL10.ANTIGO")],
            ),
            (
                r"SOFTWARE\WOW6432Node\Fabrica Ltda\Loja Facil",
                vec![("Conexao", "Driver=Firebird;Server=s;Database=d;Pwd=segredo")],
            ),
            (r"SOFTWARE\MySQL AB\MySQL Server 8", vec![]),
        ]));
        let achados = rastros(&r, "loja facil");
        let motivos: Vec<_> = achados
            .iter()
            .map(|a| (a.motor, a.motivo.as_str()))
            .collect();
        assert_eq!(
            motivos,
            [
                (Motor::SqlServer, "instância SQLEXPRESS"),
                (Motor::Mysql, "servidor ou cliente instalado"),
                (Motor::SqlServer, "instância ANTIGO"),
                (Motor::Firebird, "conexão guardada em Conexao"),
            ]
        );
        assert!(!format!("{achados:?}").contains("segredo"));
        // Nome curto demais casaria com qualquer fabricante.
        assert_eq!(rastros(&r, "loj").len(), 3);
    }
}
