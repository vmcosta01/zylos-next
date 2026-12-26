//! Cadeias de conexão nos arquivos de configuração: para onde o programa aponta. A senha nunca
//! é guardada, só o fato de haver uma.

use std::path::Path;

use crate::varredor::{da_extensao, Conexao, Motor};

/// UTF-16 com marca (o `.udl` é assim), UTF-8 ou Latin-1.
pub fn decodificar(dados: &[u8]) -> String {
    let utf16 = |b: &[u8], junta: fn([u8; 2]) -> u16| {
        let letras: Vec<u16> = b.as_chunks().0.iter().map(|p| junta(*p)).collect();
        String::from_utf16_lossy(&letras)
    };
    match dados {
        [0xFF, 0xFE, resto @ ..] => utf16(resto, u16::from_le_bytes),
        [0xFE, 0xFF, resto @ ..] => utf16(resto, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, resto @ ..] => String::from_utf8_lossy(resto).into_owned(),
        _ => String::from_utf8(dados.to_vec())
            .unwrap_or_else(|_| dados.iter().map(|b| char::from(*b)).collect()),
    }
}

/// As conexões do texto, sem repetir.
pub fn no_texto(onde: &str, texto: &str) -> Vec<Conexao> {
    let mut achadas: Vec<Conexao> = Vec::new();
    let mut guardar = |c: Option<Conexao>| {
        if let Some(mut c) = c {
            c.onde = onde.to_string();
            if !achadas.contains(&c) {
                achadas.push(c);
            }
        }
    };
    let mut secao: Vec<(String, String)> = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim();
        urls(linha).for_each(&mut guardar);
        let cadeias = cadeias(linha);
        if !cadeias.is_empty() {
            cadeias.iter().for_each(|p| guardar(montar(p)));
        } else if linha.starts_with('[') {
            // Outra seção do .ini: o que é de uma não completa a outra.
            guardar(montar(&std::mem::take(&mut secao)));
        } else if !linha.starts_with([';', '#']) {
            secao.extend(par(linha));
        }
    }
    guardar(montar(&secao));
    achadas
}

/// `chave = valor`, com a chave em minúsculas e sem espaços.
fn par(t: &str) -> Option<(String, String)> {
    let (k, v) = t.split_once('=')?;
    let chave = k.to_lowercase().replace([' ', '_', '-', '"', '\''], "");
    let v = v.trim();
    let v = ['"', '\'']
        .iter()
        .find_map(|a| v.strip_prefix(*a)?.strip_suffix(*a))
        .unwrap_or(v);
    (!chave.is_empty()).then(|| (chave, v.trim().to_string()))
}

/// Divide por `;` fora de aspas.
fn dividir(t: &str) -> Vec<&str> {
    let mut aspas = None;
    t.split(move |c| {
        match aspas {
            Some(a) if a == c => aspas = None,
            None if matches!(c, '"' | '\'') => aspas = Some(c),
            _ => {}
        }
        c == ';' && aspas.is_none()
    })
    .collect()
}

/// As cadeias `a=b;c=d` da linha: a linha inteira ou cada valor entre aspas (XML e JSON).
fn cadeias(linha: &str) -> Vec<Vec<(String, String)>> {
    let pares = |t: &str| -> Vec<(String, String)> {
        // Uma URL de banco já foi lida por `urls`; os `a=b` dela não são outra conexão.
        if urls(t).flatten().next().is_some() {
            return Vec::new();
        }
        dividir(t).into_iter().filter_map(par).collect()
    };
    let inteira = pares(linha);
    let e_marcacao = linha.starts_with(['<', '"', '{']);
    if !e_marcacao && inteira.len() >= 2 && montar(&inteira).is_some() {
        return vec![inteira];
    }
    // Em JSON a aspa de dentro vem como \", em XML como &quot;.
    let linha = linha.replace("\\\"", "&quot;").replace("\\\\", "\\");
    linha
        .split('"')
        .skip(1)
        .step_by(2)
        .map(|t| {
            pares(
                &t.replace("&quot;", "\"")
                    .replace("&apos;", "'")
                    .replace("&amp;", "&"),
            )
        })
        .filter(|p| p.len() >= 2 && montar(p).is_some())
        .collect()
}

fn montar(pares: &[(String, String)]) -> Option<Conexao> {
    let valor = |nomes: &[&str]| {
        pares
            .iter()
            .find(|(k, v)| nomes.contains(&k.as_str()) && !v.is_empty())
            // Uma URL aqui pode trazer a senha junto: quem a lê é `urls`.
            .filter(|(_, v)| !v.contains("://") && !v.contains('@'))
            .map(|(_, v)| v.clone())
    };
    let servidor = valor(&[
        "datasource",
        "server",
        "address",
        "addr",
        "host",
        "servidor",
        "hostname",
        "networkaddress",
    ]);
    let banco = valor(&[
        "initialcatalog",
        "database",
        "dbq",
        "databasename",
        "dbname",
        "banco",
        "base",
        "attachdbfilename",
        "caminhobanco",
    ]);
    if servidor.is_none() && banco.is_none() {
        return None;
    }
    let do_arquivo = |v: &Option<String>| {
        let v = v.as_deref()?.replace('\\', "/");
        da_extensao(&Path::new(&v).extension()?.to_str()?.to_ascii_lowercase())
    };
    let motor = valor(&["provider", "driver", "providername", "driverid"])
        .and_then(|p| do_provedor(&p))
        .or_else(|| do_arquivo(&banco))
        .or_else(|| do_arquivo(&servidor));
    Some(Conexao {
        onde: String::new(),
        motor,
        servidor,
        banco,
        usuario: valor(&["userid", "uid", "user", "username", "usuario"]),
        tem_senha: pares.iter().any(|(k, v)| {
            !v.is_empty() && ["password", "pwd", "senha"].iter().any(|s| k.contains(s))
        }),
    })
}

/// O motor pelo nome do driver ou do começo de uma URL.
fn do_provedor(p: &str) -> Option<Motor> {
    const NOMES: &[(&str, Motor)] = &[
        ("sqloledb", Motor::SqlServer),
        ("sqlncli", Motor::SqlServer),
        ("msoledbsql", Motor::SqlServer),
        ("sql server", Motor::SqlServer),
        ("sqlclient", Motor::SqlServer),
        ("sqlserver", Motor::SqlServer),
        ("firebird", Motor::Firebird),
        ("interbase", Motor::Firebird),
        ("ibprovider", Motor::Firebird),
        ("asaprov", Motor::SqlAnywhere),
        ("sql anywhere", Motor::SqlAnywhere),
        ("microsoft.jet", Motor::AccessAntigo),
        ("microsoft.ace", Motor::AccessNovo),
        ("microsoft access", Motor::AccessNovo),
        ("vfpoledb", Motor::Dbase),
        ("npgsql", Motor::Postgres),
        ("postgres", Motor::Postgres),
        ("mysql", Motor::Mysql),
        ("mariadb", Motor::Mysql),
        ("oraoledb", Motor::Oracle),
        ("oracle", Motor::Oracle),
        ("sqlite", Motor::Sqlite),
    ];
    let p = p.to_lowercase();
    NOMES.iter().find(|(n, _)| p.contains(n)).map(|(_, m)| *m)
}

/// `jdbc:...`, `postgres://...`, `mysql://...` e parecidas.
fn urls(linha: &str) -> impl Iterator<Item = Option<Conexao>> + '_ {
    linha.match_indices("//").map(move |(i, _)| {
        let esquema = linha[..i]
            .rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
            .next()?;
        let motor = do_provedor(esquema)?;
        let resto = linha[i + 2..]
            .split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>'))
            .next()?;
        // Depois de `?` e `;` vêm opções, que podem ter usuário e senha.
        let (resto, opcoes) = resto.split_at(resto.find(['?', ';']).unwrap_or(resto.len()));
        let opcoes: Vec<_> = opcoes.split(['?', ';', '&']).filter_map(par).collect();
        // A senha pode ter `/` e `@`: a credencial vai até o último `@`.
        let (credencial, lugar) = match resto.rsplit_once('@') {
            Some((c, l)) => (Some(c), l),
            None => (None, resto),
        };
        let (servidor, banco) = match lugar.split_once('/') {
            Some((s, b)) => (s, b),
            None => (lugar, ""),
        };
        let das_opcoes = |nomes: &[&str]| {
            opcoes
                .iter()
                .find(|(k, _)| nomes.contains(&k.as_str()))
                .map(|(_, v)| v.clone())
        };
        let cheio = |t: &str| (!t.is_empty()).then(|| t.to_string());
        let servidor = cheio(servidor.split(':').next().unwrap_or_default());
        let banco = cheio(banco).or_else(|| das_opcoes(&["databasename", "database"]));
        (servidor.is_some() || banco.is_some()).then(|| Conexao {
            onde: String::new(),
            motor: Some(motor),
            servidor,
            banco,
            usuario: credencial
                .and_then(|c| cheio(c.split(':').next().unwrap_or_default()))
                .or_else(|| das_opcoes(&["user", "username"])),
            tem_senha: credencial.is_some_and(|c| c.contains(':'))
                || das_opcoes(&["password"]).is_some(),
        })
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn sem_senha(c: &[Conexao], senha: &str) {
        for x in c {
            let j = json!(x).to_string();
            assert!(!j.contains(senha), "senha vazou: {j}");
        }
    }

    #[test]
    fn udl_utf16_le_com_bom_e_senha() {
        let texto = "Provider=SQLNCLI.1;Data Source=servidor1;Initial Catalog=banco1;User ID=admin;Password=segredo123";
        let mut bytes = vec![0xFF, 0xFE];
        for u in texto.encode_utf16() {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        let dec = decodificar(&bytes);
        assert!(dec.contains("segredo123"));
        let achadas = no_texto("app.udl", &dec);
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].motor, Some(Motor::SqlServer));
        assert_eq!(achadas[0].servidor.as_deref(), Some("servidor1"));
        assert_eq!(achadas[0].banco.as_deref(), Some("banco1"));
        assert_eq!(achadas[0].usuario.as_deref(), Some("admin"));
        assert!(achadas[0].tem_senha);
        sem_senha(&achadas, "segredo123");
    }

    #[test]
    fn secoes_ini_nao_se_misturam() {
        let texto = "[um]\nServer=serv1\nDatabase=db1\nUser=u1\nPassword=p1\n[dois]\nServer=serv2\nDatabase=db2\nUser=u2\nPassword=p2";
        let achadas = no_texto("app.ini", texto);
        assert_eq!(achadas.len(), 2);
        assert_eq!(achadas[0].servidor.as_deref(), Some("serv1"));
        assert_eq!(achadas[0].banco.as_deref(), Some("db1"));
        assert_eq!(achadas[1].servidor.as_deref(), Some("serv2"));
        assert_eq!(achadas[1].banco.as_deref(), Some("db2"));
        sem_senha(&achadas, "p1");
        sem_senha(&achadas, "p2");
    }

    #[test]
    fn jdbc_postgresql_tira_senha() {
        let achadas = no_texto(
            "app.cfg",
            "jdbc:postgresql://usuario:senhaX@db.exemplo.com:5432/meubanco",
        );
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].motor, Some(Motor::Postgres));
        assert_eq!(achadas[0].servidor.as_deref(), Some("db.exemplo.com"));
        assert_eq!(achadas[0].banco.as_deref(), Some("meubanco"));
        assert_eq!(achadas[0].usuario.as_deref(), Some("usuario"));
        assert!(achadas[0].tem_senha);
        sem_senha(&achadas, "senhaX");
    }

    #[test]
    fn postgres_url_tira_senha() {
        let achadas = no_texto("app.cfg", "postgres://ana:segredo@h1:5432/banco1");
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].motor, Some(Motor::Postgres));
        assert_eq!(achadas[0].servidor.as_deref(), Some("h1"));
        assert_eq!(achadas[0].banco.as_deref(), Some("banco1"));
        assert!(achadas[0].tem_senha);
        sem_senha(&achadas, "segredo");
    }

    #[test]
    fn connection_string_em_xml() {
        let texto = r#"<add name="Principal" connectionString="Data Source=serv.xml;Initial Catalog=dbxml;User ID=usr;Password=xmlpass;Provider=SQLOLEDB" />"#;
        let achadas = no_texto("app.config", texto);
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].motor, Some(Motor::SqlServer));
        assert_eq!(achadas[0].servidor.as_deref(), Some("serv.xml"));
        assert_eq!(achadas[0].banco.as_deref(), Some("dbxml"));
        assert!(achadas[0].tem_senha);
        sem_senha(&achadas, "xmlpass");
    }

    #[test]
    fn senha_com_barra_arroba_e_opcoes_nao_vaza() {
        for t in [
            "url=postgres://ana:a/b@c@h1:5432/banco1?sslmode=on",
            "jdbc:sqlserver://h1:1433;databaseName=banco1;user=ana;password=a/b@c",
            r#"{"db": "Server=h1;Database=banco1;Uid=ana;Pwd=\"a/b@c;x\""}"#,
            "Database=postgres://ana:a/b@c@h1/banco1",
        ] {
            let c = no_texto("x", t);
            sem_senha(&c, "a/b");
            sem_senha(&c, "b@c");
            assert_eq!(c.len(), 1, "{t}: {c:?}");
            assert_eq!(
                (c[0].servidor.as_deref(), c[0].banco.as_deref()),
                (Some("h1"), Some("banco1")),
                "{t}"
            );
            assert_eq!(c[0].usuario.as_deref(), Some("ana"));
            assert!(c[0].tem_senha);
        }
    }

    #[test]
    fn ini_com_caminho_do_banco_diz_o_motor() {
        let c = no_texto(
            "x.ini",
            "[Banco]\nServidor=srv\nBanco=C:\\Dados\\LOJA.FDB\nSenha=q1",
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].motor, Some(Motor::Firebird));
        assert!(c[0].tem_senha);
    }

    #[test]
    fn texto_sem_conexao_vazio() {
        assert!(no_texto("x.txt", "nada aqui\nfoo=bar").is_empty());
    }

    #[test]
    fn aspas_com_ponto_e_virgula_nao_quebra() {
        let texto = r#"Data Source="serv;idor";Initial Catalog=db;User ID=u;Password=p"#;
        let achadas = no_texto("x.cfg", texto);
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].servidor.as_deref(), Some("serv;idor"));
        assert!(achadas[0].tem_senha);
    }

    #[test]
    fn decodifica_utf8_e_latin1() {
        assert_eq!(decodificar("olá".as_bytes()), "olá");
        assert_eq!(decodificar(&[0x63, 0x61, 0x66, 0xE9]), "café");
    }
}
