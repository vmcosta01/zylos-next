//! Ligações do código como fatos (F39.63): quem chama o quê, o que depende de quê e que teste
//! cobre o quê, cada uma com o commit em que valia. Uma leitura nova fecha as que sumiram; o
//! histórico fica 30 dias.

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::grafo::{fmt_data, ErroGrafo};

type Resultado<T> = std::result::Result<T, ErroGrafo>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoLigacao {
    Chama,
    DependeDe,
    TesteDe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ligacao {
    pub tipo: TipoLigacao,
    pub de: String,
    pub de_arquivo: String,
    pub linha: usize,
    pub para: String,
    pub para_arquivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArquivoLido {
    pub arquivo: String,
    pub impressao: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Mudou {
    pub novas: usize,
    pub expiradas: usize,
    pub iguais: usize,
}

/// FNV-1a 64 em hex: impressão barata do conteúdo, sem depender de arquivo externo.
pub fn impressao(conteudo: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in conteudo {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn tipo_para_str(t: TipoLigacao) -> &'static str {
    match t {
        TipoLigacao::Chama => "chama",
        TipoLigacao::DependeDe => "depende_de",
        TipoLigacao::TesteDe => "teste_de",
    }
}

fn tipo_de_str(s: &str) -> Resultado<TipoLigacao> {
    match s {
        "chama" => Ok(TipoLigacao::Chama),
        "depende_de" => Ok(TipoLigacao::DependeDe),
        "teste_de" => Ok(TipoLigacao::TesteDe),
        _ => Err(ErroGrafo::Data(format!(
            "tipo de ligação desconhecido: {s}"
        ))),
    }
}

/// Parte depois do último `::`; sem `::`, o nome inteiro.
fn curto(nome: &str) -> &str {
    match nome.rfind("::") {
        Some(i) => &nome[i + 2..],
        None => nome,
    }
}

/// Os dois primeiros segmentos do caminho, separados por `/`.
fn pasta_de(caminho: &str) -> String {
    let mut partes = caminho.split('/');
    match (partes.next(), partes.next()) {
        (Some(a), Some(b)) => format!("{a}/{b}"),
        (Some(a), None) => a.to_string(),
        (None, _) => String::new(),
    }
}

/// Identidade da ligação, sem a linha: é a chave que decide se ela já existia.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Chave {
    tipo: TipoLigacao,
    de: String,
    de_arquivo: String,
    para: String,
    para_arquivo: String,
}

impl From<&Ligacao> for Chave {
    fn from(l: &Ligacao) -> Self {
        Chave {
            tipo: l.tipo,
            de: l.de.clone(),
            de_arquivo: l.de_arquivo.clone(),
            para: l.para.clone(),
            para_arquivo: l.para_arquivo.clone(),
        }
    }
}

pub struct MapaCodigo {
    conn: Connection,
}

impl MapaCodigo {
    fn configurar(conn: Connection) -> Resultado<Self> {
        // A espera vem antes do WAL: trocar o modo do diario pede trava e, com varias
        // conexoes abrindo juntas, sem espera a troca falha na hora com "database is locked".
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS ligacao (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 tipo TEXT NOT NULL,
                 de TEXT NOT NULL,
                 de_arquivo TEXT NOT NULL,
                 de_curto TEXT NOT NULL,
                 para TEXT NOT NULL,
                 para_arquivo TEXT NOT NULL,
                 para_curto TEXT NOT NULL,
                 linha INTEGER NOT NULL,
                 valido_desde TEXT NOT NULL,
                 valido_ate TEXT,
                 commit_desde TEXT NOT NULL,
                 commit_ate TEXT
             );
             CREATE INDEX IF NOT EXISTS idx_ligacao_de ON ligacao(de);
             CREATE INDEX IF NOT EXISTS idx_ligacao_para ON ligacao(para);
             CREATE INDEX IF NOT EXISTS idx_ligacao_de_curto ON ligacao(de_curto);
             CREATE INDEX IF NOT EXISTS idx_ligacao_para_curto ON ligacao(para_curto);
             CREATE TABLE IF NOT EXISTS arquivo (
                 caminho TEXT PRIMARY KEY,
                 impressao TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS mapa_info (
                 chave TEXT PRIMARY KEY,
                 valor TEXT NOT NULL
             );",
        )?;
        Ok(Self { conn })
    }

    pub fn abrir(caminho: &Path) -> Resultado<Self> {
        let conn = Connection::open(caminho)?;
        Self::configurar(conn)
    }

    pub fn em_memoria() -> Resultado<Self> {
        // Cada conexao em memoria e um banco isolado (serve para testes de uma conexao so).
        let conn = Connection::open_in_memory()?;
        Self::configurar(conn)
    }

    pub fn atualizar(
        &mut self,
        commit: &str,
        leitor: &str,
        arquivos: &[ArquivoLido],
        ligacoes: &[Ligacao],
        quando: DateTime<Utc>,
    ) -> Resultado<Mudou> {
        // Lista vazia de arquivos: leitura falhou, não é projeto vazio.
        if arquivos.is_empty() {
            return Ok(Mudou::default());
        }
        let qtd = fmt_data(&quando);
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;

        // Ativas atuais, carregadas uma vez: a decisão de inserir, fechar ou só
        // atualizar a linha sai daqui, sem uma consulta por ligação.
        let mut stmt = tx.prepare(
            "SELECT id, tipo, de, de_arquivo, para, para_arquivo, linha FROM ligacao
             WHERE valido_ate IS NULL",
        )?;
        let mut ativas: HashMap<Chave, (i64, usize)> = HashMap::new();
        {
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, i64>(6)?,
                ))
            })?;
            for row in rows {
                let (id, tipo, de, de_arquivo, para, para_arquivo, linha) = row?;
                let chave = Chave {
                    tipo: tipo_de_str(&tipo)?,
                    de,
                    de_arquivo,
                    para,
                    para_arquivo,
                };
                ativas.insert(chave, (id, linha as usize));
            }
        }
        drop(stmt);

        let mut novas = 0usize;
        let mut iguais = 0usize;
        let mut vistas: HashSet<Chave> = HashSet::new();
        for l in ligacoes {
            let chave: Chave = l.into();
            if !vistas.insert(chave.clone()) {
                continue;
            }
            match ativas.get(&chave) {
                Some(&(id, linha_guardada)) => {
                    if linha_guardada != l.linha {
                        tx.execute(
                            "UPDATE ligacao SET linha=?1 WHERE id=?2",
                            params![l.linha as i64, id],
                        )?;
                    }
                    iguais += 1;
                }
                None => {
                    tx.execute(
                        "INSERT INTO ligacao (tipo, de, de_arquivo, de_curto, para, para_arquivo,
                         para_curto, linha, valido_desde, commit_desde)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                        params![
                            tipo_para_str(l.tipo),
                            l.de,
                            l.de_arquivo,
                            curto(&l.de),
                            l.para,
                            l.para_arquivo,
                            curto(&l.para),
                            l.linha as i64,
                            qtd,
                            commit,
                        ],
                    )?;
                    novas += 1;
                }
            }
        }

        // Ativas que não vieram nesta leitura expiram; a linha só muda de atributo.
        let mut expiradas = 0usize;
        for (chave, (id, _)) in &ativas {
            if !vistas.contains(chave) {
                tx.execute(
                    "UPDATE ligacao SET valido_ate=?1, commit_ate=?2 WHERE id=?3",
                    params![qtd, commit, id],
                )?;
                expiradas += 1;
            }
        }

        // Troca a tabela de arquivos: a impressão guardada é a de agora.
        tx.execute("DELETE FROM arquivo", [])?;
        for a in arquivos {
            tx.execute(
                "INSERT INTO arquivo (caminho, impressao) VALUES (?1, ?2)",
                params![a.arquivo, a.impressao],
            )?;
        }

        tx.execute(
            "INSERT INTO mapa_info (chave, valor) VALUES ('commit', ?1)
             ON CONFLICT(chave) DO UPDATE SET valor=excluded.valor",
            params![commit],
        )?;
        tx.execute(
            "INSERT INTO mapa_info (chave, valor) VALUES ('leitor', ?1)
             ON CONFLICT(chave) DO UPDATE SET valor=excluded.valor",
            params![leitor],
        )?;

        // Ligações fechadas há mais de 30 dias saem do banco.
        let limite = fmt_data(&(quando - chrono::Duration::days(30)));
        tx.execute(
            "DELETE FROM ligacao WHERE valido_ate IS NOT NULL AND valido_ate < ?1",
            params![limite],
        )?;

        tx.commit()?;
        Ok(Mudou {
            novas,
            expiradas,
            iguais,
        })
    }

    pub fn commit(&self) -> Resultado<Option<String>> {
        self.valor_da_chave("commit")
    }

    /// Leitor guardado na última atualização, se houver.
    pub fn leitor(&self) -> Resultado<Option<String>> {
        self.valor_da_chave("leitor")
    }

    /// Impressões guardadas na última leitura, por arquivo.
    pub fn impressoes(&self) -> Resultado<HashMap<String, String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT caminho, impressao FROM arquivo")?;
        let mut rows = stmt.query([])?;
        let mut mapa = HashMap::new();
        while let Some(r) = rows.next()? {
            mapa.insert(r.get::<_, String>(0)?, r.get::<_, String>(1)?);
        }
        Ok(mapa)
    }

    fn valor_da_chave(&self, chave: &str) -> Resultado<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT valor FROM mapa_info WHERE chave=?1")?;
        let mut rows = stmt.query([chave])?;
        match rows.next()? {
            Some(r) => Ok(Some(r.get::<_, String>(0)?)),
            None => Ok(None),
        }
    }

    pub fn vizinhanca(&self, nome: &str, limite: usize) -> Resultado<Vec<Ligacao>> {
        self.vizinhanca_em(Utc::now(), nome, limite)
    }

    pub fn vizinhanca_em(
        &self,
        as_of: DateTime<Utc>,
        nome: &str,
        limite: usize,
    ) -> Resultado<Vec<Ligacao>> {
        let qtd = fmt_data(&as_of);
        let mut stmt = self.conn.prepare_cached(
            "SELECT tipo, de, de_arquivo, linha, para, para_arquivo FROM ligacao
             WHERE valido_desde<=?1 AND (valido_ate IS NULL OR valido_ate>?1)
               AND (de=?2 OR para=?2 OR de_curto=?2 OR para_curto=?2)
             ORDER BY de, para LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![qtd, nome, limite as i64], |r| {
            let ligacao = Ligacao {
                tipo: TipoLigacao::Chama,
                de: r.get(1)?,
                de_arquivo: r.get(2)?,
                linha: r.get::<_, i64>(3)? as usize,
                para: r.get(4)?,
                para_arquivo: r.get(5)?,
            };
            Ok((r.get::<_, String>(0)?, ligacao))
        })?;
        rows.map(|r| {
            let (tipo, mut ligacao) = r?;
            ligacao.tipo = tipo_de_str(&tipo)?;
            Ok(ligacao)
        })
        .collect()
    }

    pub fn conhecidos(&self, nomes: &[String]) -> Resultado<Vec<String>> {
        let mut res = Vec::new();
        let mut stmt = self.conn.prepare_cached(
            "SELECT 1 FROM ligacao WHERE valido_ate IS NULL
               AND (de=?1 OR para=?1 OR de_curto=?1 OR para_curto=?1) LIMIT 1",
        )?;
        for nome in nomes {
            let mut rows = stmt.query(params![nome])?;
            if rows.next()?.is_some() {
                res.push(nome.clone());
            }
        }
        Ok(res)
    }

    pub fn mudados(
        &self,
        ler: &dyn Fn(&str) -> Option<Vec<u8>>,
        arquivos: &[String],
    ) -> Resultado<HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT impressao FROM arquivo WHERE caminho=?1")?;
        let mut res = HashSet::new();
        for caminho in arquivos {
            let guardada = {
                let mut rows = stmt.query(params![caminho])?;
                match rows.next()? {
                    Some(r) => Some(r.get::<_, String>(0)?),
                    None => None,
                }
            };
            match ler(caminho) {
                Some(conteudo) => {
                    if guardada.as_deref() != Some(impressao(&conteudo).as_str()) {
                        res.insert(caminho.clone());
                    }
                }
                None => {
                    // Sumiu do disco: conta como mudado.
                    res.insert(caminho.clone());
                }
            }
        }
        Ok(res)
    }

    /// Os tipos de que mais arquivos dependem: (nome, arquivo, quantos). Chamada não conta: um
    /// método de nome comum (`args`, `info`) junta as de outros que só têm o mesmo nome. A
    /// ligação de arquivo para arquivo tem o caminho no lugar do nome e também fica de fora.
    pub fn centrais(&self, limite: usize) -> Resultado<Vec<(String, String, usize)>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT para, para_arquivo, COUNT(DISTINCT de_arquivo) FROM ligacao
             WHERE valido_ate IS NULL AND tipo='depende_de' AND para<>para_arquivo
             GROUP BY para, para_arquivo
             ORDER BY COUNT(DISTINCT de_arquivo) DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limite as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)? as usize,
            ))
        })?;
        let mut res = Vec::new();
        for r in rows {
            res.push(r?);
        }
        Ok(res)
    }

    pub fn dependencias_entre_pastas(
        &self,
        limite: usize,
    ) -> Resultado<Vec<(String, String, usize)>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT de_arquivo, para_arquivo FROM ligacao
             WHERE valido_ate IS NULL AND tipo='depende_de'",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut contagem: HashMap<(String, String), usize> = HashMap::new();
        for row in rows {
            let (de, para) = row?;
            let (p1, p2) = (pasta_de(&de), pasta_de(&para));
            if p1 == p2 {
                continue;
            }
            *contagem.entry((p1, p2)).or_insert(0) += 1;
        }
        let mut res: Vec<(String, String, usize)> =
            contagem.into_iter().map(|((a, b), n)| (a, b, n)).collect();
        res.sort_by(|x, y| {
            y.2.cmp(&x.2)
                .then_with(|| x.0.cmp(&y.0))
                .then_with(|| x.1.cmp(&y.1))
        });
        res.truncate(limite);
        Ok(res)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::TimeZone;

    fn t(seg: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(seg, 0).unwrap()
    }

    fn lig(
        tipo: TipoLigacao,
        de: &str,
        de_arquivo: &str,
        linha: usize,
        para: &str,
        para_arquivo: &str,
    ) -> Ligacao {
        Ligacao {
            tipo,
            de: de.to_string(),
            de_arquivo: de_arquivo.to_string(),
            linha,
            para: para.to_string(),
            para_arquivo: para_arquivo.to_string(),
        }
    }

    fn arq(caminho: &str, conteudo: &[u8]) -> ArquivoLido {
        ArquivoLido {
            arquivo: caminho.to_string(),
            impressao: impressao(conteudo),
        }
    }

    #[test]
    fn vizinhanca_nos_dois_sentidos() {
        let mut m = MapaCodigo::em_memoria().unwrap();
        let ligacoes = vec![
            lig(
                TipoLigacao::Chama,
                "mod::foo",
                "src/a.rs",
                10,
                "mod::bar",
                "src/b.rs",
            ),
            lig(
                TipoLigacao::Chama,
                "mod::baz",
                "src/c.rs",
                5,
                "mod::foo",
                "src/a.rs",
            ),
            lig(
                TipoLigacao::DependeDe,
                "mod::outro",
                "src/d.rs",
                1,
                "mod::foo",
                "src/a.rs",
            ),
        ];
        let arquivos = vec![arq("src/a.rs", b"a"), arq("src/b.rs", b"b")];
        m.atualizar("c1", "l1", &arquivos, &ligacoes, t(1_000))
            .unwrap();

        let v = m.vizinhanca("mod::foo", 10).unwrap();
        assert_eq!(v.len(), 3);
        assert!(v.iter().any(|l| l.de == "mod::foo" && l.para == "mod::bar"));
        assert!(v.iter().any(|l| l.de == "mod::baz" && l.para == "mod::foo"));
        assert!(v
            .iter()
            .any(|l| l.de == "mod::outro" && l.para == "mod::foo"));

        // Busca pelo nome curto, sem o caminho completo.
        let curto = m.vizinhanca("foo", 10).unwrap();
        assert_eq!(curto.len(), 3);
    }

    #[test]
    fn commit_novo_sem_a_ligacao_expira_e_historico_mostra() {
        let mut m = MapaCodigo::em_memoria().unwrap();
        let l = lig(
            TipoLigacao::Chama,
            "mod::foo",
            "src/a.rs",
            10,
            "mod::bar",
            "src/b.rs",
        );
        let arquivos = vec![arq("src/a.rs", b"a")];
        let mud = m
            .atualizar("c1", "l1", &arquivos, std::slice::from_ref(&l), t(1_000))
            .unwrap();
        assert_eq!(mud.novas, 1);
        assert_eq!(m.commit().unwrap(), Some("c1".to_string()));

        let mud = m.atualizar("c2", "l1", &arquivos, &[], t(2_000)).unwrap();
        assert_eq!(mud.expiradas, 1);
        assert_eq!(m.commit().unwrap(), Some("c2".to_string()));
        assert!(m.vizinhanca("mod::foo", 10).unwrap().is_empty());

        // Antes do segundo commit, a ligação ainda estava ativa.
        let antes = m.vizinhanca_em(t(1_500), "mod::foo", 10).unwrap();
        assert_eq!(antes.len(), 1);
        assert_eq!(antes[0].para, "mod::bar");
    }

    #[test]
    fn so_a_linha_mudou_nao_expira() {
        let mut m = MapaCodigo::em_memoria().unwrap();
        let arquivos = vec![arq("src/a.rs", b"a")];
        let l1 = lig(
            TipoLigacao::Chama,
            "mod::foo",
            "src/a.rs",
            10,
            "mod::bar",
            "src/b.rs",
        );
        m.atualizar("c1", "l1", &arquivos, &[l1], t(1_000)).unwrap();

        let l2 = lig(
            TipoLigacao::Chama,
            "mod::foo",
            "src/a.rs",
            42,
            "mod::bar",
            "src/b.rs",
        );
        let mud = m.atualizar("c2", "l1", &arquivos, &[l2], t(2_000)).unwrap();
        assert_eq!(mud.novas, 0);
        assert_eq!(mud.expiradas, 0);
        assert_eq!(mud.iguais, 1);

        let v = m.vizinhanca("mod::foo", 10).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].linha, 42);
    }

    #[test]
    fn arquivo_alterado_aparece_em_mudados() {
        let mut m = MapaCodigo::em_memoria().unwrap();
        let arquivos = vec![arq("src/a.rs", b"conteudo antigo")];
        m.atualizar("c1", "l1", &arquivos, &[], t(1_000)).unwrap();

        let ler = |caminho: &str| -> Option<Vec<u8>> {
            match caminho {
                "src/a.rs" => Some(b"conteudo novo".to_vec()),
                _ => None,
            }
        };
        let mud = m.mudados(&ler, &["src/a.rs".to_string()]).unwrap();
        assert!(mud.contains("src/a.rs"));

        // Conteúdo igual ao guardado não é mudado.
        let ler_igual = |caminho: &str| -> Option<Vec<u8>> {
            match caminho {
                "src/a.rs" => Some(b"conteudo antigo".to_vec()),
                _ => None,
            }
        };
        let mud = m.mudados(&ler_igual, &["src/a.rs".to_string()]).unwrap();
        assert!(mud.is_empty());
    }
}
