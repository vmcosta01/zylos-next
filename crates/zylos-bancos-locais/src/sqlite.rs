//! SQLite (F73.7), sempre lido de uma cópia com o `-wal`. Visões e tabelas virtuais não são
//! executadas: elas rodam código que veio no arquivo.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use rusqlite::types::ValueRef;
use rusqlite::{params, Connection, ErrorCode, OpenFlags, OptionalExtension};

use crate::copia::{copiar, Copia};
use crate::erro::{ClasseErro, ErroBanco, Resultado};
use crate::paginas;
use crate::{BancoLocal, Coluna, Pagina, Tabela, Valor};

const CABECALHO: &[u8] = b"SQLite format 3\0";
const TETO_TEXTO: usize = 1024 * 1024;

pub struct Sqlite {
    conexao: Connection,
    prazo: Duration,
    /// Depois da conexão: no Windows a pasta só sai do disco com o arquivo fechado.
    copia: Copia,
}

/// O `-wal` e o `-journal` de um banco: sem eles falta o que ainda não foi para o arquivo.
pub fn acompanhantes(banco: &Path) -> Vec<PathBuf> {
    ["-wal", "-journal"]
        .iter()
        .map(|fim| {
            let mut nome = banco.as_os_str().to_owned();
            nome.push(fim);
            nome.into()
        })
        .collect()
}

impl Sqlite {
    pub fn abrir(caminho: &Path, teto: u64, prazo: Duration) -> Resultado<Self> {
        let copia = copiar(caminho, &acompanhantes(caminho), teto)?;
        let mut inicio = Vec::new();
        std::io::Read::read_to_end(
            &mut std::io::Read::take(std::fs::File::open(copia.principal())?, 16),
            &mut inicio,
        )?;
        if inicio != CABECALHO {
            return Err(nao_e_sqlite());
        }
        // Escrita é só na cópia: aplicar o `-wal` ou desfazer o `-journal` precisa dela.
        let conexao =
            Connection::open_with_flags(copia.principal(), OpenFlags::SQLITE_OPEN_READ_WRITE)
                .map_err(erro)?;
        conexao
            .execute_batch(
                "PRAGMA trusted_schema=OFF; PRAGMA cell_size_check=ON; PRAGMA mmap_size=0;
                 PRAGMA query_only=ON;",
            )
            .map_err(erro)?;
        Ok(Self {
            conexao,
            prazo,
            copia,
        })
    }

    /// Interrompe a consulta que passar do prazo.
    fn com_prazo<T>(&self, f: impl FnOnce() -> Resultado<T>) -> Resultado<T> {
        let (fim, espera) = mpsc::channel::<()>();
        let (alavanca, prazo) = (self.conexao.get_interrupt_handle(), self.prazo);
        let vigia = std::thread::spawn(move || {
            if espera.recv_timeout(prazo) == Err(mpsc::RecvTimeoutError::Timeout) {
                alavanca.interrupt();
            }
        });
        let resultado = f();
        drop(fim);
        // Espera o vigia: um `interrupt` atrasado pegaria a próxima consulta.
        let _ = vigia.join();
        resultado
    }

    fn definicao(&self, nome: &str) -> Resultado<Tabela> {
        let tipo: Option<String> = self
            .conexao
            .query_row(
                "SELECT type FROM pragma_table_list WHERE schema='main' AND name=?1",
                [nome],
                |l| l.get(0),
            )
            .optional()
            .map_err(erro)?;
        let mut tabela = Tabela {
            nome: nome.to_string(),
            colunas: Vec::new(),
            linhas: None,
            ilegivel: None,
        };
        match tipo.as_deref() {
            Some("table" | "shadow") => {}
            Some("view") => {
                tabela.ilegivel = Some("é uma visão, e visões não são executadas".into());
                return Ok(tabela);
            }
            Some(_) => {
                tabela.ilegivel = Some("é uma tabela virtual, que não é executada".into());
                return Ok(tabela);
            }
            None => {
                return Err(ErroBanco::novo(
                    ClasseErro::Selecao,
                    format!("a tabela {nome} não existe no banco"),
                    "veja a estrutura de novo",
                ))
            }
        }
        let mut q = self
            .conexao
            .prepare("SELECT name, type, \"notnull\", pk FROM pragma_table_xinfo(?1) ORDER BY cid")
            .map_err(erro)?;
        tabela.colunas = q
            .query_map([nome], |l| {
                let chave: u32 = l.get(3)?;
                Ok(Coluna {
                    nome: l.get(0)?,
                    tipo: l.get(1)?,
                    anulavel: !l.get::<_, bool>(2)?,
                    chave: (chave > 0).then_some(chave),
                })
            })
            .and_then(Iterator::collect)
            .map_err(erro)?;
        Ok(tabela)
    }

    fn com_total(&self, nome: &str) -> Resultado<Tabela> {
        let mut t = self.definicao(nome)?;
        if t.ilegivel.is_none() {
            let sql = format!("SELECT count(*) FROM {}", citar(nome));
            t.linhas = Some(
                self.conexao
                    .query_row(&sql, [], |l| l.get(0))
                    .map_err(erro)?,
            );
        }
        Ok(t)
    }

    /// O nome livre para o rowid; `None` numa tabela `WITHOUT ROWID`.
    fn rowid(&self, t: &Tabela) -> Resultado<Option<&'static str>> {
        let sem: bool = self
            .conexao
            .query_row(
                "SELECT wr FROM pragma_table_list WHERE schema='main' AND name=?1",
                [&t.nome],
                |l| l.get(0),
            )
            .map_err(erro)?;
        // Uma coluna comum pode se chamar `rowid` e esconder o de verdade.
        let livre = |n: &&str| !t.colunas.iter().any(|c| c.nome.eq_ignore_ascii_case(n));
        Ok(["rowid", "_rowid_", "oid"]
            .into_iter()
            .find(livre)
            .filter(|_| !sem))
    }

    fn pagina(&self, nome: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
        let t = self.definicao(nome)?;
        if let Some(motivo) = t.ilegivel {
            return Err(ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("{nome} {motivo}"),
                "leia as tabelas de onde ela tira os dados",
            ));
        }
        let max = max.clamp(1, 1000);
        // Com rowid a página começa depois dele; sem, depois de N linhas na ordem da chave.
        let rowid = self.rowid(&t)?;
        let marca = match depois {
            None => None,
            Some(d) => Some(self.marca(d)?),
        };
        let mut colunas: Vec<String> = t.colunas.iter().map(|c| citar(&c.nome)).collect();
        let resto = match rowid {
            Some(r) => {
                colunas.push(r.to_string());
                let onde = if marca.is_some() {
                    format!("WHERE {r} > ?2")
                } else {
                    "WHERE ?2 IS NULL".to_string()
                };
                format!("{onde} ORDER BY {r} LIMIT ?1")
            }
            None => {
                let chave: Vec<String> = t.chave().into_iter().map(citar).collect();
                let ordem = if chave.is_empty() {
                    // Só quando as três grafias do rowid são colunas comuns.
                    String::new()
                } else {
                    format!("ORDER BY {}", chave.join(", "))
                };
                format!("{ordem} LIMIT ?1 OFFSET coalesce(?2, 0)")
            }
        };
        let sql = format!("SELECT {} FROM {} {resto}", colunas.join(", "), citar(nome));
        let mut q = self.conexao.prepare(&sql).map_err(erro)?;
        let mut cursor = q.query(params![max as i64 + 1, marca]).map_err(erro)?;
        let mut linhas: Vec<Vec<Valor>> = Vec::new();
        let mut ultima = marca.unwrap_or(0);
        let mut continuacao = None;
        while let Some(l) = cursor.next().map_err(erro)? {
            if linhas.len() == max {
                continuacao = Some(format!("{}:{ultima}", self.impressao()));
                break;
            }
            let n = t.colunas.len();
            let linha = (0..n).map(|i| l.get_ref(i).map(valor));
            linhas.push(linha.collect::<Result<_, _>>().map_err(erro)?);
            ultima = match rowid {
                Some(_) => l.get(n).map_err(erro)?,
                None => ultima + 1,
            };
        }
        Ok(Pagina {
            colunas: t.colunas.into_iter().map(|c| c.nome).collect(),
            linhas,
            continuacao,
        })
    }

    fn marca(&self, depois: &str) -> Resultado<i64> {
        let partes = depois.split_once(':');
        let Some((impressao, Ok(marca))) = partes.map(|(i, n)| (i, n.parse())) else {
            return Err(ErroBanco::novo(
                ClasseErro::Selecao,
                "continuação malformada",
                "recomece sem `depois`",
            ));
        };
        if impressao != self.impressao() {
            return Err(ErroBanco::novo(
                ClasseErro::Mudou,
                "o banco mudou desde a página anterior",
                "recomece sem `depois`",
            ));
        }
        Ok(marca)
    }
}

impl BancoLocal for Sqlite {
    fn tabelas(&self) -> Resultado<Vec<Tabela>> {
        self.com_prazo(|| {
            let mut q = self
                .conexao
                .prepare(
                    "SELECT name FROM sqlite_schema WHERE type IN ('table','view')
                     AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' ORDER BY name",
                )
                .map_err(erro)?;
            let nomes: Vec<String> = q
                .query_map([], |l| l.get(0))
                .and_then(Iterator::collect)
                .map_err(erro)?;
            nomes.iter().map(|n| self.com_total(n)).collect()
        })
    }

    fn tabela(&self, nome: &str) -> Resultado<Tabela> {
        self.com_prazo(|| self.definicao(nome))
    }

    fn ler(&self, tabela: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
        self.com_prazo(|| self.pagina(tabela, depois, max))
    }

    fn impressao(&self) -> &str {
        self.copia.impressao()
    }
}

fn citar(nome: &str) -> String {
    format!("\"{}\"", nome.replace('"', "\"\""))
}

fn valor(v: ValueRef<'_>) -> Valor {
    match v {
        ValueRef::Null => Valor::Nulo,
        ValueRef::Integer(n) => Valor::Inteiro(n.to_string()),
        ValueRef::Real(r) => Valor::Decimal(r.to_string()),
        ValueRef::Text(b) if b.len() <= TETO_TEXTO => Valor::Texto(match std::str::from_utf8(b) {
            Ok(t) => t.to_string(),
            // O SQLite não confere: programa antigo grava ali o texto do Windows (ANSI).
            Err(_) => paginas::Pagina::por_nome("windows-1252").map_or_else(
                || String::from_utf8_lossy(b).into_owned(),
                |p| p.decodificar(b),
            ),
        }),
        ValueRef::Text(b) | ValueRef::Blob(b) => Valor::Binario {
            hex: hex::encode(&b[..b.len().min(32)]),
            bytes: b.len() as u64,
        },
    }
}

fn nao_e_sqlite() -> ErroBanco {
    ErroBanco::novo(
        ClasseErro::NaoReconhecido,
        "o arquivo não é um SQLite que dê para ler",
        "confira o arquivo; se ele estiver cifrado, use a exportação do próprio programa",
    )
}

fn erro(e: rusqlite::Error) -> ErroBanco {
    match e.sqlite_error_code() {
        Some(ErrorCode::DatabaseCorrupt) => ErroBanco::novo(
            ClasseErro::Integridade,
            "o banco está com páginas estragadas",
            "copie de novo com o programa fechado ou use um backup",
        ),
        Some(ErrorCode::NotADatabase) => nao_e_sqlite(),
        Some(ErrorCode::OperationInterrupted) => ErroBanco::novo(
            ClasseErro::NaoSuportado,
            "a leitura passou do prazo",
            "peça menos linhas por vez",
        ),
        _ => ErroBanco::novo(
            ClasseErro::Io,
            format!("falha ao ler o banco: {e}"),
            "tente de novo",
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const PRAZO: Duration = Duration::from_secs(5);

    fn banco(sql: &str) -> (tempfile::TempDir, PathBuf, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("b.db");
        let c = Connection::open(&p).unwrap();
        c.execute_batch(sql).unwrap();
        (d, p, c)
    }

    fn abrir(p: &Path) -> Sqlite {
        Sqlite::abrir(p, 10 << 20, PRAZO).unwrap()
    }

    #[test]
    fn ve_o_que_esta_no_wal_sem_tocar_no_original() {
        let (d, p, _aberta) = banco(
            "PRAGMA journal_mode=WAL; CREATE TABLE t(id INTEGER PRIMARY KEY, v TEXT);
             INSERT INTO t VALUES (1,'a');",
        );
        let foto = || {
            let mut f: Vec<_> = std::fs::read_dir(d.path())
                .unwrap()
                .map(|e| e.unwrap().path())
                .map(|p| (p.clone(), std::fs::read(p).unwrap()))
                .collect();
            f.sort();
            f
        };
        let antes = foto();
        assert_eq!(abrir(&p).ler("t", None, 10).unwrap().linhas.len(), 1);
        assert!(foto() == antes, "o original mudou");
    }

    #[test]
    fn visao_e_tabela_virtual_aparecem_mas_nao_rodam() {
        let (_d, p, _c) = banco(
            "CREATE TABLE t(x); CREATE VIEW v AS SELECT x FROM t; CREATE VIRTUAL TABLE f USING fts5(x);",
        );
        let b = abrir(&p);
        let ilegiveis: Vec<_> = b
            .tabelas()
            .unwrap()
            .into_iter()
            .filter(|t| t.ilegivel.is_some())
            .map(|t| t.nome)
            .collect();
        assert_eq!(ilegiveis, ["f", "v"]);
        let e = b.ler("v", None, 1).unwrap_err();
        assert_eq!(e.classe, ClasseErro::NaoSuportado);
    }

    #[test]
    fn valores_exatos_e_texto_ansi() {
        let (_d, p, _c) = banco(
            "CREATE TABLE \"a\"\"b\"(n, r, t, b, z);
             INSERT INTO \"a\"\"b\" VALUES (9007199254740993, 1.5, CAST(x'4A6FE36F' AS TEXT), x'00FF', NULL);",
        );
        let p = abrir(&p).ler("a\"b", None, 1).unwrap();
        assert_eq!(
            p.linhas[0],
            [
                Valor::Inteiro("9007199254740993".into()),
                Valor::Decimal("1.5".into()),
                Valor::Texto("João".into()),
                Valor::Binario {
                    hex: "00ff".into(),
                    bytes: 2
                },
                Valor::Nulo
            ]
        );
    }

    #[test]
    fn paginas_com_rowid_sem_rowid_e_com_coluna_chamada_rowid() {
        for tabela in [
            "t(k INTEGER PRIMARY KEY, v)",
            "t(k TEXT PRIMARY KEY, v) WITHOUT ROWID",
            "t(rowid TEXT, v)",
        ] {
            let (_d, p, c) = banco(&format!(
                "CREATE TABLE {tabela}; INSERT INTO t VALUES (-7,1),(1,2),(2,3),(3,4),(4,5);"
            ));
            let b = abrir(&p);
            let (mut vistos, mut depois) = (Vec::new(), None);
            loop {
                let p = b.ler("t", depois.as_deref(), 2).unwrap();
                vistos.extend(p.linhas.iter().map(|l| l[1].texto()));
                depois = p.continuacao;
                if depois.is_none() {
                    break;
                }
            }
            assert_eq!(vistos, ["1", "2", "3", "4", "5"], "{tabela}");
            let marca = b.ler("t", None, 2).unwrap().continuacao;
            c.execute("INSERT INTO t VALUES (9,9)", []).unwrap();
            let e = abrir(&p).ler("t", marca.as_deref(), 2).unwrap_err();
            assert_eq!(e.classe, ClasseErro::Mudou);
        }
    }

    #[test]
    fn prazo_interrompe_e_a_consulta_seguinte_funciona() {
        let (_d, p, _c) = banco(
            "CREATE TABLE t(x);
             WITH RECURSIVE s(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM s WHERE i<300000)
             INSERT INTO t SELECT i FROM s;",
        );
        let mut b = Sqlite::abrir(&p, 100 << 20, Duration::from_millis(50)).unwrap();
        let lento = b.com_prazo(|| {
            b.conexao
                .query_row("SELECT count(*) FROM t a, t b", [], |l| l.get::<_, i64>(0))
                .map_err(erro)
        });
        assert_eq!(lento.unwrap_err().mensagem, "a leitura passou do prazo");
        b.prazo = PRAZO;
        assert_eq!(b.tabelas().unwrap()[0].linhas, Some(300_000));
    }

    #[test]
    fn arquivo_que_nao_presta() {
        let (d, p, c) = banco("CREATE TABLE t(x); INSERT INTO t VALUES (zeroblob(20000));");
        drop(c);
        let inteiro = std::fs::read(&p).unwrap();
        let cortado = d.path().join("cortado.db");
        std::fs::write(&cortado, &inteiro[..5000]).unwrap();
        let e = Sqlite::abrir(&cortado, 1 << 20, PRAZO)
            .and_then(|b| b.tabelas())
            .unwrap_err();
        assert_eq!(e.classe, ClasseErro::Integridade);
        std::fs::write(&cortado, b"SQLite").unwrap();
        let e = Sqlite::abrir(&cortado, 1 << 20, PRAZO).err().unwrap();
        assert_eq!(e.classe, ClasseErro::NaoReconhecido);
    }
}
