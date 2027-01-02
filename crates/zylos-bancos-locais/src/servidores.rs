//! Postgres, MySQL/MariaDB, SQL Server e Firebird, só para ler (F73.9).
//!
//! A ponte recusa um usuário que possa gravar: a trava está no servidor, não na
//! nossa boa vontade. A conexão vive numa thread só dela, então quem chama pode
//! estar dentro ou fora de um runtime assíncrono, e uma consulta que passa do
//! prazo é largada sem travar ninguém.

use std::fmt;
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{Connection as _, Executor as _, Row as _};
use tokio_util::compat::TokioAsyncWriteCompatExt as _;

use crate::dialeto::{self, Inicio, Linhas, Servidor};
use crate::{BancoLocal, ClasseErro, ErroBanco, Pagina, Resultado, Tabela};

const TETO_PAGINA: usize = 1000;

/// Onde está o banco e com que usuário entrar.
#[derive(Clone, PartialEq, Eq)]
pub struct Endereco {
    pub servidor: Servidor,
    pub host: String,
    pub porta: u16,
    pub banco: String,
    pub usuario: String,
    pub senha: String,
    /// Só do Firebird: como ler o texto de um banco sem codificação declarada.
    pub codificacao: Option<String>,
}

impl fmt::Debug for Endereco {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Endereco")
            .field("servidor", &self.servidor)
            .field("host", &self.host)
            .field("porta", &self.porta)
            .field("banco", &self.banco)
            .finish_non_exhaustive()
    }
}

impl Endereco {
    /// `postgres://usuario:senha@host:porta/banco`; também `mysql`, `mariadb`,
    /// `sqlserver` e `firebird` (este aceita `?codificacao=win1252`).
    pub fn ler(url: &str) -> Resultado<Self> {
        let ruim = |motivo: &str| {
            ErroBanco::novo(
                ClasseErro::Selecao,
                motivo,
                "guarde no cofre um endereço como postgres://usuario:senha@host/banco",
            )
        };
        let u =
            url::Url::parse(url.trim()).map_err(|_| ruim("o endereço do banco não é válido"))?;
        let (servidor, porta) = match u.scheme() {
            "postgres" | "postgresql" => (Servidor::Postgres, 5432),
            "mysql" | "mariadb" => (Servidor::Mysql, 3306),
            "sqlserver" | "mssql" => (Servidor::SqlServer, 1433),
            "firebird" => (Servidor::Firebird, 3050),
            _ => return Err(ruim("a ponte não conhece esse tipo de servidor")),
        };
        let cru = |s: &str| {
            percent_encoding::percent_decode_str(s)
                .decode_utf8()
                .map(|t| t.into_owned())
                .map_err(|_| ruim("o endereço do banco tem letras que não são UTF-8"))
        };
        let e = Self {
            servidor,
            host: u
                .host_str()
                .unwrap_or_default()
                .trim_matches(['[', ']'])
                .to_string(),
            porta: u.port().unwrap_or(porta),
            banco: cru(u.path().strip_prefix('/').unwrap_or_default())?,
            usuario: cru(u.username())?,
            senha: cru(u.password().unwrap_or_default())?,
            codificacao: u
                .query_pairs()
                .find(|(k, _)| k == "codificacao")
                .map(|(_, v)| v.into_owned()),
        };
        if e.host.is_empty() || e.banco.is_empty() || e.usuario.is_empty() {
            return Err(ruim("o endereço do banco não diz host, banco ou usuário"));
        }
        Ok(e)
    }

    /// Host desta máquina: aí o certificado pode ser o de fábrica do servidor.
    fn local(&self) -> bool {
        matches!(self.host.as_str(), "localhost" | "127.0.0.1" | "::1")
    }

    /// Tira a senha e o usuário de uma mensagem do driver.
    fn limpar(&self, mensagem: &str) -> String {
        let mut limpa = mensagem.to_string();
        for segredo in [&self.senha, &self.usuario] {
            if !segredo.is_empty() {
                let codificado = percent_encoding::utf8_percent_encode(
                    segredo,
                    percent_encoding::NON_ALPHANUMERIC,
                )
                .to_string();
                limpa = limpa
                    .replace(segredo.as_str(), "***")
                    .replace(&codificado, "***");
            }
        }
        limpa
    }
}

enum Driver {
    Pg(sqlx::PgConnection),
    My(sqlx::MySqlConnection),
    Ms(Box<tiberius::Client<tokio_util::compat::Compat<tokio::net::TcpStream>>>),
    Fb(Box<rsfbclient::Connection<rsfbclient::RustFbClient>>),
}

type Falha = Box<dyn std::error::Error + Send + Sync>;

impl Driver {
    async fn conectar(e: &Endereco, prazo: Duration) -> Result<Self, Falha> {
        Ok(match e.servidor {
            Servidor::Postgres => Self::Pg(
                sqlx::PgConnection::connect_with(
                    &sqlx::postgres::PgConnectOptions::new_without_pgpass()
                        .host(&e.host)
                        .port(e.porta)
                        .database(&e.banco)
                        .username(&e.usuario)
                        .password(&e.senha),
                )
                .await?,
            ),
            Servidor::Mysql => Self::My(
                sqlx::MySqlConnection::connect_with(
                    &sqlx::mysql::MySqlConnectOptions::new()
                        .host(&e.host)
                        .port(e.porta)
                        .database(&e.banco)
                        .username(&e.usuario)
                        .password(&e.senha),
                )
                .await?,
            ),
            Servidor::SqlServer => {
                let mut c = tiberius::Config::new();
                c.host(&e.host);
                c.port(e.porta);
                c.database(&e.banco);
                c.authentication(tiberius::AuthMethod::sql_server(&e.usuario, &e.senha));
                c.readonly(true);
                c.encryption(tiberius::EncryptionLevel::Required);
                if e.local() {
                    c.trust_cert();
                }
                let tcp = tokio::net::TcpStream::connect(c.get_addr()).await?;
                tcp.set_nodelay(true)?;
                Self::Ms(Box::new(
                    tiberius::Client::connect(c, tcp.compat_write()).await?,
                ))
            }
            Servidor::Firebird => {
                let mut b = rsfbclient::builder_pure_rust();
                b.host(&e.host)
                    .port(e.porta)
                    .db_name(&e.banco)
                    .user(&e.usuario)
                    // Só o dono do banco pode desligar gatilho de conexão, e o dono não
                    // serve aqui: o gatilho roda como em qualquer programa que conecta.
                    .pass(&e.senha);
                if let Some(c) = &e.codificacao {
                    b.charset(c.parse()?);
                }
                let mut c = b.connect()?;
                c.set_io_timeout(Some(prazo))?;
                Self::Fb(Box::new(c))
            }
        })
    }

    async fn linhas(&mut self, sql: &str) -> Result<Linhas, Falha> {
        match self {
            Self::Pg(c) => c
                .fetch_all(sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_string())))
                .await?
                .iter()
                .map(|l| {
                    (0..l.len())
                        .map(|i| Ok(l.try_get_unchecked::<Option<String>, _>(i)?))
                        .collect()
                })
                .collect(),
            Self::My(c) => c
                .fetch_all(sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_string())))
                .await?
                .iter()
                .map(|l| {
                    (0..l.len())
                        .map(|i| {
                            let v = l.try_get_unchecked::<Option<Vec<u8>>, _>(i)?;
                            Ok(v.map(|b| String::from_utf8_lossy(&b).into_owned()))
                        })
                        .collect()
                })
                .collect(),
            Self::Ms(c) => {
                let linhas = c.simple_query(sql).await?.into_first_result().await?;
                linhas
                    .iter()
                    .map(|l| {
                        l.cells()
                            .map(|(_, v)| match v {
                                tiberius::ColumnData::String(t) => {
                                    Ok(t.as_ref().map(|t| t.to_string()))
                                }
                                // Todo SELECT daqui converte para texto no servidor.
                                _ => Err("o servidor devolveu um tipo que não é texto".into()),
                            })
                            .collect()
                    })
                    .collect()
            }
            Self::Fb(c) => {
                use rsfbclient::{Queryable as _, SqlType};
                let so_leitura = rsfbclient::prelude::transaction_builder()
                    .read_only()
                    .build();
                let linhas: Vec<rsfbclient::Row> =
                    c.with_transaction_config(so_leitura, |t| t.query(sql, ()))?;
                linhas
                    .into_iter()
                    .map(|l| {
                        l.cols
                            .into_iter()
                            .map(|c| match c.value {
                                SqlType::Null => Ok(None),
                                SqlType::Text(t) => Ok(Some(t)),
                                SqlType::Integer(n) => Ok(Some(n.to_string())),
                                SqlType::Binary(b) | SqlType::Octets(b) => Ok(Some(format!(
                                    "hex:{}:{}",
                                    b.len(),
                                    hex::encode(&b[..b.len().min(32)])
                                ))),
                                _ => Err("o servidor devolveu um tipo que não é texto".into()),
                            })
                            .collect()
                    })
                    .collect()
            }
        }
    }
}

type Pedido = (String, mpsc::SyncSender<Result<Linhas, String>>);

/// A thread da conexão: conecta no primeiro pedido e atende um por vez até quem
/// pede ir embora.
fn atender(e: Endereco, prazo: Duration, pedidos: mpsc::Receiver<Pedido>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let mut driver = None;
    for (sql, resposta) in pedidos {
        let r = match &runtime {
            Err(f) => Err(f.to_string()),
            Ok(rt) => rt.block_on(async {
                let falhou = |f: Falha| e.limpar(&f.to_string());
                if driver.is_none() {
                    driver = Some(Driver::conectar(&e, prazo).await.map_err(falhou)?);
                }
                match driver.as_mut() {
                    Some(d) => d.linhas(&sql).await.map_err(falhou),
                    None => Err("sem conexão".to_string()),
                }
            }),
        };
        // Quem pediu pode ter desistido por prazo: aí não há a quem responder.
        let _ = resposta.send(r);
    }
}

/// Um servidor conferido: o usuário dele comprovadamente não grava.
pub struct Remoto {
    servidor: Servidor,
    pedidos: Mutex<Option<mpsc::Sender<Pedido>>>,
    prazo: Duration,
    versao: Result<String, String>,
    estrutura: Vec<Tabela>,
    impressao: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Continuacao {
    /// Impressão da estrutura quando a página anterior foi lida.
    i: String,
    /// Tabela e posição: a chave da última linha, ou quantas já foram.
    t: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    d: Option<Vec<String>>,
    #[serde(default)]
    n: u64,
}

impl Remoto {
    pub fn abrir(e: &Endereco, prazo: Duration) -> Resultado<Self> {
        let (envia, recebe) = mpsc::channel();
        let endereco = e.clone();
        std::thread::Builder::new()
            .name("ponte-servidor".into())
            .spawn(move || atender(endereco, prazo, recebe))?;
        let mut r = Self {
            servidor: e.servidor,
            pedidos: Mutex::new(Some(envia)),
            prazo,
            versao: Err("ainda não lida".into()),
            estrutura: Vec::new(),
            impressao: String::new(),
        };
        for sql in dialeto::sqls_inicio(e.servidor, prazo.as_millis()) {
            r.consultar(sql)?;
        }
        let permissao = r.consultar(dialeto::sql_permissao(e.servidor).into())?;
        if let Some(motivo) = dialeto::pode_gravar(e.servidor, &permissao)? {
            return Err(ErroBanco::novo(
                ClasseErro::Acesso,
                format!("o usuário do banco pode gravar ({motivo})"),
                "crie no servidor um usuário que só tenha SELECT; com este a ponte não sobe",
            ));
        }
        // Versão nova não impede a leitura, mas quem usa precisa saber.
        r.versao = r
            .consultar(dialeto::sql_versao(e.servidor).into())
            .map_err(|f| f.mensagem)
            .and_then(|l| {
                let texto = l.into_iter().flatten().flatten().next().unwrap_or_default();
                dialeto::versao_conhecida(e.servidor, &texto)
            });
        let colunas = r.consultar(dialeto::sql_colunas(e.servidor).into())?;
        r.estrutura = dialeto::tabelas(e.servidor, &colunas)?;
        let mut h = Sha256::new();
        h.update(format!(
            "{:?}\n{}\n{}\n{}\n",
            e.servidor, e.host, e.porta, e.banco
        ));
        h.update(serde_json::to_vec(&r.estrutura).unwrap_or_default());
        r.impressao = hex::encode(h.finalize());
        Ok(r)
    }

    /// A versão do servidor, ou por que ela não é uma das conhecidas.
    pub fn versao(&self) -> &Result<String, String> {
        &self.versao
    }

    fn consultar(&self, sql: String) -> Resultado<Linhas> {
        let fechada = || {
            ErroBanco::novo(
                ClasseErro::Io,
                "a conexão com o servidor foi fechada",
                "abra a ponte de novo",
            )
        };
        let mut pedidos = self.pedidos.lock().unwrap_or_else(|p| p.into_inner());
        let (responde, resposta) = mpsc::sync_channel(1);
        pedidos
            .as_ref()
            .ok_or_else(fechada)?
            .send((sql, responde))
            .map_err(|_| fechada())?;
        match resposta.recv_timeout(self.prazo) {
            Ok(Ok(linhas)) => Ok(linhas),
            Ok(Err(mensagem)) => Err(ErroBanco::novo(
                ClasseErro::Io,
                format!("o servidor recusou: {mensagem}"),
                "confira o endereço guardado no cofre e se o servidor está ligado",
            )),
            Err(_) => {
                // A thread ainda pode estar presa no servidor: larga ela e a conexão.
                *pedidos = None;
                Err(ErroBanco::novo(
                    ClasseErro::NaoSuportado,
                    "o servidor passou do prazo",
                    "peça menos linhas e abra a ponte de novo",
                ))
            }
        }
    }
}

impl BancoLocal for Remoto {
    fn tabelas(&self) -> Resultado<Vec<Tabela>> {
        Ok(self.estrutura.clone())
    }

    fn ler(&self, tabela: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
        let t = self
            .estrutura
            .iter()
            .find(|t| t.nome == tabela)
            .ok_or_else(|| {
                ErroBanco::novo(
                    ClasseErro::Selecao,
                    format!("a tabela {tabela} não existe"),
                    "use um nome da lista de tabelas",
                )
            })?;
        if let Some(motivo) = &t.ilegivel {
            return Err(ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("a tabela {tabela} não pode ser lida ({motivo})"),
                "use uma tabela comum",
            ));
        }
        let max = max.clamp(1, TETO_PAGINA);
        let mut ja_lidas = 0;
        let inicio = match depois {
            None => Inicio::Comeco,
            Some(c) => {
                let c: Continuacao = hex::decode(c)
                    .ok()
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .ok_or_else(dialeto::continuacao_ruim)?;
                if c.i != self.impressao {
                    return Err(ErroBanco::novo(
                        ClasseErro::Mudou,
                        "a estrutura do banco mudou desde a página anterior",
                        "recomece a leitura do início",
                    ));
                }
                if c.t != tabela {
                    return Err(dialeto::continuacao_ruim());
                }
                ja_lidas = c.n;
                match c.d {
                    Some(chave) => Inicio::DepoisDaChave(chave),
                    None => Inicio::Salto(c.n),
                }
            }
        };
        let mut linhas = self.consultar(dialeto::sql_ler(self.servidor, t, &inicio, max + 1)?)?;
        let tem_mais = linhas.len() > max;
        linhas.truncate(max);
        let continuacao = linhas.last().filter(|_| tem_mais).map(|ultima| {
            let chave = dialeto::anda_pela_chave(t).then(|| {
                t.chave()
                    .iter()
                    .filter_map(|n| t.colunas.iter().position(|c| c.nome == *n))
                    .filter_map(|i| ultima.get(i)?.clone())
                    .collect()
            });
            let c = Continuacao {
                i: self.impressao.clone(),
                t: tabela.into(),
                d: chave,
                n: ja_lidas + linhas.len() as u64,
            };
            hex::encode(serde_json::to_vec(&c).unwrap_or_default())
        });
        Ok(Pagina {
            colunas: t.colunas.iter().map(|c| c.nome.clone()).collect(),
            linhas: linhas
                .into_iter()
                .map(|l| {
                    l.into_iter()
                        .zip(&t.colunas)
                        .map(|(v, c)| dialeto::valor(&c.tipo, v))
                        .collect()
                })
                .collect(),
            continuacao,
        })
    }

    /// Um servidor ligado não tem impressão do conteúdo: esta é a da estrutura.
    fn impressao(&self) -> &str {
        &self.impressao
    }

    /// Só o endereço e a estrutura entram na impressão.
    fn impressao_cobre_o_conteudo(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Valor;

    #[test]
    fn endereco_com_senha_codificada_e_debug_sem_segredo() {
        let e = Endereco::ler("firebird://leitor:s%40nha%2F1@127.0.0.1//dados/base.fdb").unwrap();
        assert_eq!((e.porta, e.banco.as_str()), (3050, "/dados/base.fdb"));
        assert_eq!(e.senha, "s@nha/1");
        assert!(!format!("{e:?}").contains("s@nha"));
        let m = e.limpar("falha de leitor com s@nha/1 em firebird://leitor:s%40nha%2F1@x");
        assert!(!m.contains("nha") && !m.contains("leitor"), "{m}");
    }

    #[test]
    fn endereco_ruim_nao_repete_a_url() {
        for url in [
            "segredo",
            "ftp://u:segredo@h/b",
            "mysql://h/segredo",
            "postgres://u:segredo@h",
        ] {
            let f = Endereco::ler(url).unwrap_err();
            assert!(!f.to_string().contains("segredo"), "{f}");
        }
    }

    #[test]
    fn servidor_desligado_da_erro_com_remedio() {
        let porta = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        for esquema in ["postgres", "mysql", "sqlserver", "firebird"] {
            let e = Endereco::ler(&format!("{esquema}://u:s@127.0.0.1:{porta}/b")).unwrap();
            let f = Remoto::abrir(&e, Duration::from_secs(5)).err().unwrap();
            assert_eq!(f.classe, ClasseErro::Io, "{esquema}: {f}");
        }
    }

    /// Lê `clientes` (5 linhas, com chave) e `avulsa` (3, sem chave) de 2 em 2.
    fn conferir(variavel: &str) {
        let abrir = |v: &str| {
            let url = std::env::var(v).unwrap_or_else(|_| panic!("falta {v}"));
            Remoto::abrir(&Endereco::ler(&url).unwrap(), Duration::from_secs(10))
        };
        let grava = abrir(&format!("{variavel}_ESCRITA")).err().unwrap();
        assert_eq!(grava.classe, ClasseErro::Acesso, "{grava}");
        assert!(grava.mensagem.contains("pode gravar"), "{grava}");

        let r = abrir(variavel).unwrap();
        assert!(r.versao().is_ok(), "{:?}", r.versao());
        let achar = |nome: &str| {
            let t = r.tabelas().unwrap();
            t.into_iter()
                .find(|t| t.nome.eq_ignore_ascii_case(nome))
                .unwrap()
        };
        let clientes = achar("clientes");
        assert_eq!(clientes.chave().len(), 1);
        assert!(achar("visao_clientes").ilegivel.is_some());
        for (tabela, total) in [(&clientes, 5), (&achar("avulsa"), 3)] {
            let (mut depois, mut linhas) = (None, Vec::new());
            loop {
                let p = r.ler(&tabela.nome, depois.as_deref(), 2).unwrap();
                assert!(p.linhas.len() <= 2);
                linhas.extend(p.linhas);
                depois = p.continuacao;
                if depois.is_none() {
                    break;
                }
            }
            assert_eq!(linhas.len(), total, "{}", tabela.nome);
            let unicas: std::collections::BTreeSet<_> = linhas.iter().collect();
            assert_eq!(unicas.len(), total, "repetiu linha em {}", tabela.nome);
            if total == 5 {
                // id, nome, valor, nascimento, ativo, foto, obs
                let l = &linhas[0];
                assert_eq!(l[0], Valor::Inteiro("9007199254740993".into()), "{l:?}");
                assert_eq!(l[1], Valor::Texto("João d'Água \\ 1".into()));
                assert_eq!(l[2], Valor::Decimal("1234567890.12".into()));
                assert_eq!(l[3], Valor::Data("1980-02-29T10:20:30".into()));
                assert!(
                    matches!(&l[5], Valor::Binario { hex, bytes: 40 } if hex.len() == 64),
                    "{l:?}"
                );
                assert!(matches!(&l[6], Valor::Texto(t) if t.chars().count() == 20_000));
                assert_eq!(linhas[1][5], Valor::Nulo);
            }
        }
        let p = r.ler(&clientes.nome, None, 2).unwrap().continuacao.unwrap();
        let f = r.ler(&achar("avulsa").nome, Some(&p), 2).unwrap_err();
        assert_eq!(f.classe, ClasseErro::Selecao);
    }

    #[test]
    #[ignore = "precisa de um servidor de teste"]
    fn postgres_de_verdade() {
        conferir("ZYLOS_TESTE_PONTE_PG");
    }

    #[test]
    #[ignore = "precisa de um servidor de teste"]
    fn mysql_de_verdade() {
        conferir("ZYLOS_TESTE_PONTE_MYSQL");
    }

    #[test]
    #[ignore = "precisa de um servidor de teste"]
    fn sqlserver_de_verdade() {
        conferir("ZYLOS_TESTE_PONTE_MSSQL");
    }

    #[test]
    #[ignore = "precisa de um servidor de teste"]
    fn firebird_de_verdade() {
        conferir("ZYLOS_TESTE_PONTE_FB");
    }
}
