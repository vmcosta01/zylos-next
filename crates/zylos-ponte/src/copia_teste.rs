//! Uma cópia do banco do programa com pessoas inventadas (F73.6), para testar sem dado real.

use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::types::Value as Sql;
use zylos_bancos_locais::{BancoLocal, ClasseErro, ErroBanco, Resultado, Tabela, Valor};
use zylos_egress::pessoal::Categoria;

use crate::anonimo::{categoria, Pseudonimos};

const PAGINA: usize = 500;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RelatorioCopia {
    /// Linhas copiadas de cada tabela.
    pub tabelas: BTreeMap<String, u64>,
    /// Tabela → coluna → categoria do que foi trocado.
    pub trocadas: BTreeMap<String, BTreeMap<String, Categoria>>,
    /// Pararam em `max_linhas`: há mais no original.
    pub cortadas: Vec<String>,
}

/// Grava em `destino`, que não pode existir, as tabelas pedidas com os dados pessoais trocados.
/// Lê tudo duas vezes: só depois de conhecer todas as pessoas dá para limpar os textos livres,
/// senão um nome citado antes do cadastro dele escaparia. Conteúdo binário não é copiado.
pub fn copia_de_teste(
    banco: &dyn BancoLocal,
    tabelas: &[String],
    destino: &Path,
    p: &mut Pseudonimos,
    max_linhas: usize,
) -> Resultado<RelatorioCopia> {
    let mut r = RelatorioCopia::default();
    let mut definicoes = Vec::new();
    for nome in tabelas {
        let t = banco.tabela(nome)?;
        if let Some(motivo) = t.ilegivel {
            return Err(ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("a tabela {nome} não pode ser lida: {motivo}"),
                "tire esta tabela da lista",
            ));
        }
        let mut pessoais: Option<BTreeMap<String, Categoria>> = None;
        let mut categorias = Vec::new();
        let cortada = percorrer(banco, nome, max_linhas, |linhas| {
            // A primeira página é a amostra.
            pessoais.get_or_insert_with(|| {
                categorias = classificar(&t, linhas);
                let nomes = t.colunas.iter().map(|c| c.nome.clone());
                nomes
                    .zip(&categorias)
                    .filter_map(|(n, c)| Some((n, (*c)?)))
                    .collect()
            });
            for linha in linhas {
                for (v, c) in linha.iter().zip(&categorias) {
                    if let (Some(c), false) = (c, matches!(v, Valor::Binario { .. })) {
                        p.trocar(*c, &v.texto());
                    }
                }
            }
            Ok(())
        })?;
        if cortada {
            r.cortadas.push(nome.clone());
        }
        if let Some(pessoais) = pessoais.filter(|p| !p.is_empty()) {
            r.trocadas.insert(nome.clone(), pessoais);
        }
        definicoes.push((t, categorias));
    }

    // Só ganha o nome definitivo quando está inteira.
    let pasta = destino.parent().unwrap_or(Path::new("."));
    let parcial = tempfile::NamedTempFile::new_in(pasta)?;
    let mut conexao = rusqlite::Connection::open(parcial.path()).map_err(erro_sql)?;
    let t = conexao.transaction().map_err(erro_sql)?;
    for (tabela, categorias) in &definicoes {
        let colunas: Vec<String> = tabela.colunas.iter().map(|c| citar(&c.nome)).collect();
        let nome = citar(&tabela.nome);
        // Sem tipo na coluna, o SQLite guarda cada valor como ele é.
        t.execute_batch(&format!("CREATE TABLE {nome} ({})", colunas.join(", ")))
            .map_err(erro_sql)?;
        let marcas = vec!["?"; colunas.len()].join(", ");
        let mut inserir = t
            .prepare(&format!("INSERT INTO {nome} VALUES ({marcas})"))
            .map_err(erro_sql)?;
        let copiadas = r.tabelas.entry(tabela.nome.clone()).or_default();
        percorrer(banco, &tabela.nome, max_linhas, |linhas| {
            for linha in linhas {
                let valores = linha.iter().zip(categorias).map(|(v, c)| trocar(v, *c, p));
                inserir
                    .execute(rusqlite::params_from_iter(valores))
                    .map_err(erro_sql)?;
                *copiadas += 1;
            }
            Ok(())
        })?;
    }
    t.commit().map_err(erro_sql)?;
    conexao.close().map_err(|(_, e)| erro_sql(e))?;
    parcial.persist_noclobber(destino).map_err(|e| {
        ErroBanco::novo(
            ClasseErro::Io,
            format!("a cópia de teste não pôde ser guardada: {}", e.error),
            "escolha um arquivo que ainda não existe",
        )
    })?;
    Ok(r)
}

/// Anda até `max` linhas. Diz se ficou alguma de fora.
fn percorrer(
    banco: &dyn BancoLocal,
    tabela: &str,
    max: usize,
    mut usar: impl FnMut(&[Vec<Valor>]) -> Resultado<()>,
) -> Resultado<bool> {
    let mut resta = max;
    let mut depois: Option<String> = None;
    while resta > 0 {
        let pagina = banco.ler(tabela, depois.as_deref(), PAGINA.min(resta))?;
        usar(&pagina.linhas)?;
        resta = resta.saturating_sub(pagina.linhas.len());
        depois = pagina.continuacao;
        if depois.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

fn classificar(t: &Tabela, amostra: &[Vec<Valor>]) -> Vec<Option<Categoria>> {
    let coluna = |(i, c): (usize, &zylos_bancos_locais::Coluna)| {
        let valores: Vec<Valor> = amostra.iter().filter_map(|l| l.get(i).cloned()).collect();
        categoria(&c.nome, &valores)
    };
    t.colunas.iter().enumerate().map(coluna).collect()
}

fn trocar(v: &Valor, c: Option<Categoria>, p: &mut Pseudonimos) -> Sql {
    match (v, c) {
        (Valor::Nulo | Valor::Binario { .. }, _) => Sql::Null,
        (v, Some(c)) => Sql::Text(p.trocar(c, &v.texto())),
        (Valor::Texto(t), None) => Sql::Text(p.sensiveis(t)),
        (Valor::Inteiro(n), None) => n
            .parse()
            .map_or_else(|_| Sql::Text(n.clone()), Sql::Integer),
        (Valor::Logico(b), None) => Sql::Integer(i64::from(*b)),
        (Valor::Decimal(t) | Valor::Data(t), None) => Sql::Text(t.clone()),
    }
}

fn citar(nome: &str) -> String {
    format!("\"{}\"", nome.replace('"', "\"\""))
}

fn erro_sql(e: rusqlite::Error) -> ErroBanco {
    ErroBanco::novo(
        ClasseErro::Io,
        format!("falha ao gravar a cópia de teste: {e}"),
        "confira o espaço em disco e tente de novo",
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Duration;
    use zylos_bancos_locais::sqlite::Sqlite;

    fn banco(dir: &Path) -> Sqlite {
        let p = dir.join("real.db");
        rusqlite::Connection::open(&p)
            .unwrap()
            .execute_batch(
                "CREATE TABLE notas(id INTEGER, texto, paciente, foto);
                 CREATE TABLE pessoas(id INTEGER PRIMARY KEY, nome, email, nascimento);
                 INSERT INTO notas VALUES (1, 'ligar para Ana Souza, 529.982.247-25', 'BRUNO LIMA', x'416E61');
                 INSERT INTO pessoas VALUES (7, 'Ana Souza', 'ana@loja.com.br', '1990-05-10'),
                                            (8, 'Bruno Lima', NULL, NULL);",
            )
            .unwrap();
        Sqlite::abrir(&p, 1 << 24, Duration::from_secs(5)).unwrap()
    }

    #[test]
    fn preserva_a_juncao_e_nao_deixa_nada_de_verdade() {
        let d = tempfile::tempdir().unwrap();
        let destino = d.path().join("teste.db");
        let mut p = Pseudonimos::novo();
        // A nota que cita a pessoa vem antes do cadastro dela.
        let nomes = ["notas".to_string(), "pessoas".to_string()];
        let r = copia_de_teste(&banco(d.path()), &nomes, &destino, &mut p, 1000).unwrap();
        assert_eq!(r.tabelas["pessoas"], 2);
        assert_eq!(r.trocadas["pessoas"].len(), 3);
        assert!(r.cortadas.is_empty());
        let c = rusqlite::Connection::open(&destino).unwrap();
        let (id, texto): (i64, String) = c
            .query_row(
                "SELECT p.id, n.texto FROM notas n JOIN pessoas p ON p.nome = n.paciente
                 WHERE n.foto IS NULL",
                [],
                |l| Ok((l.get(0)?, l.get(1)?)),
            )
            .unwrap();
        assert_eq!(id, 8);
        assert_eq!(p.desfazer(&texto), "ligar para Ana Souza, 529.982.247-25");
        let bytes = std::fs::read(&destino).unwrap();
        let bytes = String::from_utf8_lossy(&bytes).to_lowercase();
        for real in [
            "ana souza",
            "bruno lima",
            "529.982",
            "loja.com",
            "1990-05-10",
        ] {
            assert!(!bytes.contains(real), "{real} vazou");
        }
    }

    #[test]
    fn recusa_destino_que_existe_e_nao_deixa_resto_quando_falha() {
        let d = tempfile::tempdir().unwrap();
        let b = banco(d.path());
        let destino = d.path().join("teste.db");
        let mut p = Pseudonimos::novo();
        assert!(copia_de_teste(&b, &["nao_ha".into()], &destino, &mut p, 10).is_err());
        assert!(!destino.exists());
        std::fs::write(&destino, b"meu").unwrap();
        assert!(copia_de_teste(&b, &["notas".into()], &destino, &mut p, 10).is_err());
        assert_eq!(std::fs::read(&destino).unwrap(), b"meu");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 2);
    }

    #[test]
    fn diz_quais_tabelas_cortou() {
        let d = tempfile::tempdir().unwrap();
        let b = banco(d.path());
        let mut p = Pseudonimos::novo();
        let destino = d.path().join("t.db");
        let r = copia_de_teste(&b, &["pessoas".into()], &destino, &mut p, 1).unwrap();
        assert_eq!((r.tabelas["pessoas"], r.cortadas.len()), (1, 1));
    }
}
