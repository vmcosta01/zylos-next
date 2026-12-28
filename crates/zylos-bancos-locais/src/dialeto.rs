//! O que muda de um servidor para outro (F73.9): só SQL e texto, nada de conexão.
//!
//! Toda consulta devolve texto ou nulo, para um decimal ou uma data não perder
//! dígito no caminho entre o driver e o [`Valor`].

use crate::{ClasseErro, Coluna, ErroBanco, Resultado, Tabela, Valor};

/// Servidor que a ponte sabe ler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Servidor {
    Postgres,
    Mysql,
    SqlServer,
    Firebird,
}

/// O que o driver devolve: cada célula é texto ou nulo.
pub type Linhas = Vec<Vec<Option<String>>>;

/// De onde a página começa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inicio {
    Comeco,
    /// Logo depois da linha com esta chave, na ordem da chave.
    DepoisDaChave(Vec<String>),
    /// Tabela sem chave que sirva: pula tantas linhas.
    Salto(u64),
}

/// Linha que toda consulta de permissão devolve: sem ela a conferência não aconteceu.
const CONFERIDO: &str = "conferido";
const MAX_TABELAS: usize = 5_000;
/// Bytes de um campo binário que vão para o [`Valor`].
const AMOSTRA: usize = 32;

/// Comandos do começo da sessão: só leitura e texto num formato só.
pub fn sqls_inicio(s: Servidor, prazo_ms: u128) -> Vec<String> {
    match s {
        Servidor::Postgres => vec![
            "SET SESSION CHARACTERISTICS AS TRANSACTION READ ONLY".into(),
            format!("SET statement_timeout = {prazo_ms}"),
            "SET standard_conforming_strings = on".into(),
            "SET datestyle = ISO".into(),
        ],
        Servidor::Mysql => vec![
            "SET SESSION TRANSACTION READ ONLY".into(),
            // O escape de texto daqui dobra a barra: ela tem de valer como escape.
            "SET SESSION sql_mode = REPLACE(@@sql_mode, 'NO_BACKSLASH_ESCAPES', '')".into(),
        ],
        Servidor::SqlServer => vec![
            format!("SET LOCK_TIMEOUT {prazo_ms}"),
            "SET QUOTED_IDENTIFIER ON".into(),
        ],
        // A transação de cada consulta já nasce só de leitura.
        Servidor::Firebird => Vec::new(),
    }
}

pub fn sql_versao(s: Servidor) -> &'static str {
    match s {
        Servidor::Postgres => "SHOW server_version",
        Servidor::Mysql => "SELECT VERSION()",
        Servidor::SqlServer => {
            "SELECT CAST(SERVERPROPERTY('ProductVersion') AS nvarchar(40)) AS versao"
        }
        Servidor::Firebird => {
            "SELECT RDB$GET_CONTEXT('SYSTEM', 'ENGINE_VERSION') FROM RDB$DATABASE"
        }
    }
}

/// A versão curta, se for uma com que a ponte foi feita para falar.
pub fn versao_conhecida(s: Servidor, texto: &str) -> Result<String, String> {
    let numero = texto.trim().split([' ', '-']).next().unwrap_or_default();
    let maior: u32 = numero
        .split('.')
        .next()
        .and_then(|n| n.parse().ok())
        .ok_or("o servidor não disse a versão")?;
    let conhecida = match s {
        Servidor::Postgres => (10..=18).contains(&maior),
        Servidor::Mysql if texto.contains("MariaDB") => (10..=12).contains(&maior),
        Servidor::Mysql => matches!(maior, 5 | 8 | 9),
        // 11 = SQL Server 2012, a primeira com OFFSET/FETCH.
        Servidor::SqlServer => (11..=17).contains(&maior),
        Servidor::Firebird => (2..=5).contains(&maior),
    };
    if conhecida {
        Ok(numero.to_string())
    } else {
        Err(format!("versão {numero} nunca testada com a ponte"))
    }
}

/// Uma linha `conferido` e uma linha por motivo de o usuário poder gravar.
/// No MySQL são as concessões cruas (`SHOW GRANTS`), lidas por [`pode_gravar`].
pub fn sql_permissao(s: Servidor) -> &'static str {
    match s {
        Servidor::Postgres => {
            "SELECT 'conferido' \
             UNION ALL SELECT 'papel com poder de administrar' FROM pg_roles WHERE rolname = current_user \
               AND (rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication) \
             UNION ALL SELECT 'membro de ' || rolname FROM pg_roles WHERE rolname <> current_user \
               AND pg_has_role(current_user, oid, 'MEMBER') AND (rolsuper OR rolcreatedb OR rolcreaterole \
               OR rolname IN ('pg_write_all_data', 'pg_write_server_files', 'pg_execute_server_program')) \
             UNION ALL SELECT 'pode criar no banco' WHERE has_database_privilege(current_database(), 'CREATE') \
             UNION ALL SELECT 'pode criar no esquema ' || nspname FROM pg_namespace \
               WHERE nspname !~ '^pg_' AND nspname <> 'information_schema' AND has_schema_privilege(oid, 'CREATE') \
             UNION ALL (SELECT 'pode gravar em ' || c.relname FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
               WHERE n.nspname !~ '^pg_' AND n.nspname <> 'information_schema' \
               AND CASE WHEN c.relkind IN ('r', 'p', 'v', 'm', 'f') \
                 THEN has_table_privilege(c.oid, 'INSERT, UPDATE, DELETE, TRUNCATE') OR has_any_column_privilege(c.oid, 'INSERT, UPDATE') \
                 WHEN c.relkind = 'S' THEN has_sequence_privilege(c.oid, 'USAGE, UPDATE') ELSE false END LIMIT 3) \
             UNION ALL (SELECT 'pode rodar como dono a função ' || p.proname FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace \
               WHERE p.prosecdef AND n.nspname !~ '^pg_' AND n.nspname <> 'information_schema' \
               AND has_function_privilege(p.oid, 'EXECUTE') LIMIT 3)"
        }
        Servidor::Mysql => "SHOW GRANTS FOR CURRENT_USER",
        // Os nomes do catálogo têm agrupamento próprio, que o UNION não mistura com o do banco.
        Servidor::SqlServer => {
            "SELECT CAST('conferido' AS nvarchar(300)) AS motivo \
             UNION ALL SELECT N'papel do servidor ' + r FROM (VALUES (N'sysadmin'), (N'serveradmin'), (N'dbcreator'), \
               (N'securityadmin'), (N'bulkadmin'), (N'setupadmin')) p(r) WHERE IS_SRVROLEMEMBER(r) = 1 \
             UNION ALL SELECT N'papel do banco ' + r FROM (VALUES (N'db_owner'), (N'db_datawriter'), (N'db_ddladmin'), \
               (N'db_securityadmin'), (N'db_accessadmin'), (N'db_backupoperator')) p(r) WHERE IS_ROLEMEMBER(r) = 1 \
             UNION ALL SELECT N'permissão ' + permission_name COLLATE DATABASE_DEFAULT FROM fn_my_permissions(NULL, 'DATABASE') \
               WHERE permission_name NOT LIKE 'VIEW %' AND permission_name NOT IN ('CONNECT', 'SELECT', 'SHOWPLAN', 'REFERENCES', 'UNMASK') \
             UNION ALL SELECT * FROM (SELECT TOP 3 N'pode gravar em ' + o.name COLLATE DATABASE_DEFAULT AS motivo FROM sys.objects o \
               CROSS APPLY (SELECT QUOTENAME(SCHEMA_NAME(o.schema_id)) + N'.' + QUOTENAME(o.name) AS n) q \
               WHERE o.is_ms_shipped = 0 AND ((o.type IN ('U', 'V') AND (HAS_PERMS_BY_NAME(q.n, 'OBJECT', 'INSERT') = 1 \
               OR HAS_PERMS_BY_NAME(q.n, 'OBJECT', 'UPDATE') = 1 OR HAS_PERMS_BY_NAME(q.n, 'OBJECT', 'DELETE') = 1 \
               OR HAS_PERMS_BY_NAME(q.n, 'OBJECT', 'ALTER') = 1)) \
               OR (o.type IN ('P', 'PC') AND HAS_PERMS_BY_NAME(q.n, 'OBJECT', 'EXECUTE') = 1))) x"
        }
        // `G` numa sequência (tipo 14) a faz andar mesmo em transação só de leitura.
        Servidor::Firebird => {
            "SELECT CAST('conferido' AS VARCHAR(200)) FROM RDB$DATABASE \
             UNION ALL SELECT CAST('administrador do banco' AS VARCHAR(200)) FROM RDB$DATABASE \
               WHERE CURRENT_USER = 'SYSDBA' OR CURRENT_ROLE = 'RDB$ADMIN' \
             UNION ALL SELECT CAST('dono de ' || TRIM(r.RDB$RELATION_NAME) AS VARCHAR(200)) FROM RDB$RELATIONS r \
               WHERE COALESCE(r.RDB$SYSTEM_FLAG, 0) = 0 AND r.RDB$OWNER_NAME = CURRENT_USER \
             UNION ALL SELECT CAST('privilégio ' || TRIM(p.RDB$PRIVILEGE) || ' em ' || TRIM(p.RDB$RELATION_NAME) AS VARCHAR(200)) \
               FROM RDB$USER_PRIVILEGES p WHERE (p.RDB$USER = CURRENT_USER OR p.RDB$USER = CURRENT_ROLE OR p.RDB$USER = 'PUBLIC') \
               AND p.RDB$RELATION_NAME NOT LIKE 'RDB$%' AND p.RDB$RELATION_NAME NOT LIKE 'MON$%' \
               AND p.RDB$RELATION_NAME NOT LIKE 'SEC$%' AND p.RDB$RELATION_NAME NOT LIKE 'SQL$%' \
               AND TRIM(p.RDB$PRIVILEGE) NOT IN ('S', 'R') \
               AND NOT (TRIM(p.RDB$PRIVILEGE) = 'G' AND p.RDB$OBJECT_TYPE <> 14)"
        }
    }
}

/// `Some(motivo)` = pode gravar; `None` = provado que não. Resposta que não prova
/// nem uma coisa nem outra é erro: na dúvida a ponte não sobe.
pub fn pode_gravar(s: Servidor, linhas: &Linhas) -> Resultado<Option<String>> {
    let mut textos = linhas
        .iter()
        .filter_map(|l| l.first()?.as_deref().map(str::trim));
    if s == Servidor::Mysql {
        if linhas.is_empty() || textos.clone().count() != linhas.len() {
            return Err(sem_prova());
        }
        return Ok(textos.find_map(concessao_que_grava));
    }
    if !textos.clone().any(|t| t == CONFERIDO) {
        return Err(sem_prova());
    }
    Ok(textos.find(|t| *t != CONFERIDO).map(String::from))
}

fn sem_prova() -> ErroBanco {
    ErroBanco::novo(
        ClasseErro::Integridade,
        "o servidor não respondeu o que o usuário pode fazer",
        "dê ao usuário o direito de ler as próprias permissões ou use outro usuário só de leitura",
    )
}

/// Lê uma linha do `SHOW GRANTS`. O motivo nunca repete a linha: a do MariaDB
/// traz o resumo da senha.
fn concessao_que_grava(linha: &str) -> Option<String> {
    let Some(resto) = linha.strip_prefix("GRANT ") else {
        return Some("concessão que a ponte não sabe ler".into());
    };
    if linha.contains("GRANT OPTION") {
        return Some("pode repassar permissões".into());
    }
    let mut dentro = 0_u32;
    let mut privilegios = vec![String::new()];
    let mut fim = false;
    for (i, c) in resto.char_indices() {
        match c {
            '(' => dentro += 1,
            ')' => dentro = dentro.saturating_sub(1),
            ',' if dentro == 0 => privilegios.push(String::new()),
            ' ' if dentro == 0 && resto[i..].starts_with(" ON ") => {
                fim = true;
                break;
            }
            _ if dentro == 0 => {
                if let Some(p) = privilegios.last_mut() {
                    p.push(c);
                }
            }
            _ => {}
        }
    }
    if !fim {
        return Some("recebe um papel, que pode gravar".into());
    }
    const SO_LEITURA: [&str; 6] = [
        "USAGE",
        "SELECT",
        "SHOW VIEW",
        "SHOW DATABASES",
        "PROCESS",
        "REPLICATION CLIENT",
    ];
    privilegios
        .iter()
        .map(|p| p.trim())
        .find(|p| !SO_LEITURA.contains(p))
        .map(|p| format!("privilégio {p}"))
}

/// Uma linha por coluna: esquema (nulo = o padrão), tabela, espécie (`tabela`,
/// `visao`, `sem_leitura`), coluna, tipo, anulável (`0`/`1`) e posição na chave.
pub fn sql_colunas(s: Servidor) -> &'static str {
    match s {
        Servidor::Postgres => {
            "SELECT NULLIF(n.nspname, 'public')::text, c.relname::text, \
             CASE WHEN c.relkind NOT IN ('r', 'p') THEN 'visao' \
               WHEN has_table_privilege(c.oid, 'SELECT') THEN 'tabela' ELSE 'sem_leitura' END, \
             a.attname::text, format_type(a.atttypid, a.atttypmod), \
             CASE WHEN a.attnotnull THEN '0' ELSE '1' END, \
             (SELECT array_position(k.conkey, a.attnum)::text FROM pg_constraint k WHERE k.conrelid = c.oid AND k.contype = 'p') \
             FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
             JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped \
             WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f') AND n.nspname !~ '^pg_' AND n.nspname <> 'information_schema' \
             ORDER BY n.nspname, c.relname, a.attnum"
        }
        Servidor::Mysql => {
            "SELECT NULL, c.TABLE_NAME, CASE WHEN t.TABLE_TYPE = 'BASE TABLE' THEN 'tabela' ELSE 'visao' END, \
             c.COLUMN_NAME, CAST(c.COLUMN_TYPE AS CHAR), CASE WHEN c.IS_NULLABLE = 'YES' THEN '1' ELSE '0' END, \
             (SELECT CAST(MAX(s.SEQ_IN_INDEX) AS CHAR) FROM information_schema.STATISTICS s WHERE s.TABLE_SCHEMA = c.TABLE_SCHEMA \
               AND s.TABLE_NAME = c.TABLE_NAME AND s.INDEX_NAME = 'PRIMARY' AND s.COLUMN_NAME = c.COLUMN_NAME) \
             FROM information_schema.COLUMNS c JOIN information_schema.TABLES t \
               ON t.TABLE_SCHEMA = c.TABLE_SCHEMA AND t.TABLE_NAME = c.TABLE_NAME \
             WHERE c.TABLE_SCHEMA = DATABASE() ORDER BY c.TABLE_NAME, c.ORDINAL_POSITION"
        }
        // Tudo em nvarchar: o cliente não lê varchar de agrupamento antigo, como o da página 850.
        Servidor::SqlServer => {
            "SELECT NULLIF(SCHEMA_NAME(o.schema_id), 'dbo') AS esquema, o.name AS tabela, \
             CASE WHEN o.type <> 'U' THEN N'visao' WHEN HAS_PERMS_BY_NAME(QUOTENAME(SCHEMA_NAME(o.schema_id)) + '.' + QUOTENAME(o.name), \
               'OBJECT', 'SELECT') = 1 THEN N'tabela' ELSE N'sem_leitura' END AS especie, \
             c.name AS coluna, TYPE_NAME(c.system_type_id) AS tipo, CASE WHEN c.is_nullable = 1 THEN N'1' ELSE N'0' END AS anulavel, \
             CAST((SELECT ic.key_ordinal FROM sys.indexes i JOIN sys.index_columns ic ON ic.object_id = i.object_id AND ic.index_id = i.index_id \
               WHERE i.object_id = o.object_id AND i.is_primary_key = 1 AND ic.column_id = c.column_id) AS nvarchar(10)) AS chave \
             FROM sys.objects o JOIN sys.columns c ON c.object_id = o.object_id \
             WHERE o.type IN ('U', 'V') AND o.is_ms_shipped = 0 ORDER BY SCHEMA_NAME(o.schema_id), o.name, c.column_id"
        }
        Servidor::Firebird => {
            "SELECT CAST(NULL AS VARCHAR(1)), TRIM(r.RDB$RELATION_NAME), \
             CASE WHEN r.RDB$VIEW_BLR IS NULL THEN 'tabela' ELSE 'visao' END, TRIM(rf.RDB$FIELD_NAME), \
             CASE WHEN f.RDB$FIELD_TYPE IN (7, 8, 16, 26) AND f.RDB$FIELD_SCALE < 0 THEN 'numeric' \
               WHEN f.RDB$FIELD_TYPE = 7 THEN 'smallint' WHEN f.RDB$FIELD_TYPE = 8 THEN 'integer' \
               WHEN f.RDB$FIELD_TYPE = 16 THEN 'bigint' WHEN f.RDB$FIELD_TYPE = 26 THEN 'int128' \
               WHEN f.RDB$FIELD_TYPE IN (24, 25) THEN 'decfloat' WHEN f.RDB$FIELD_TYPE = 10 THEN 'float' \
               WHEN f.RDB$FIELD_TYPE = 27 AND f.RDB$FIELD_SCALE < 0 THEN 'numeric' WHEN f.RDB$FIELD_TYPE = 27 THEN 'double precision' \
               WHEN f.RDB$FIELD_TYPE = 12 THEN 'date' WHEN f.RDB$FIELD_TYPE IN (13, 28) THEN 'time' \
               WHEN f.RDB$FIELD_TYPE IN (35, 29) THEN 'timestamp' WHEN f.RDB$FIELD_TYPE = 23 THEN 'boolean' \
               WHEN f.RDB$FIELD_TYPE = 14 THEN 'char' WHEN f.RDB$FIELD_TYPE = 37 THEN 'varchar' \
               WHEN f.RDB$FIELD_TYPE = 261 AND f.RDB$FIELD_SUB_TYPE = 1 THEN 'blob text' WHEN f.RDB$FIELD_TYPE = 261 THEN 'blob' \
               ELSE 'desconhecido' END, \
             CASE WHEN rf.RDB$NULL_FLAG = 1 OR f.RDB$NULL_FLAG = 1 THEN '0' ELSE '1' END, \
             (SELECT CAST(MAX(s.RDB$FIELD_POSITION) + 1 AS VARCHAR(10)) FROM RDB$RELATION_CONSTRAINTS k \
               JOIN RDB$INDEX_SEGMENTS s ON s.RDB$INDEX_NAME = k.RDB$INDEX_NAME WHERE k.RDB$CONSTRAINT_TYPE = 'PRIMARY KEY' \
               AND k.RDB$RELATION_NAME = r.RDB$RELATION_NAME AND s.RDB$FIELD_NAME = rf.RDB$FIELD_NAME) \
             FROM RDB$RELATIONS r JOIN RDB$RELATION_FIELDS rf ON rf.RDB$RELATION_NAME = r.RDB$RELATION_NAME \
             JOIN RDB$FIELDS f ON f.RDB$FIELD_NAME = rf.RDB$FIELD_SOURCE \
             WHERE COALESCE(r.RDB$SYSTEM_FLAG, 0) = 0 ORDER BY r.RDB$RELATION_NAME, rf.RDB$FIELD_POSITION"
        }
    }
}

/// Junta as linhas de [`sql_colunas`]. O nome sai `esquema.tabela`; no esquema
/// padrão, só `tabela`.
pub fn tabelas(s: Servidor, linhas: &Linhas) -> Resultado<Vec<Tabela>> {
    let estranha = || {
        ErroBanco::novo(
            ClasseErro::Integridade,
            "o servidor descreveu as tabelas de um jeito inesperado",
            "confira se a versão do servidor é uma das conhecidas",
        )
    };
    let mut achadas: Vec<Tabela> = Vec::new();
    for linha in linhas {
        let [esquema, tabela, especie, coluna, tipo, anulavel, chave] = linha.as_slice() else {
            return Err(estranha());
        };
        let (Some(tabela), Some(especie), Some(coluna), Some(tipo)) =
            (tabela, especie, coluna, tipo)
        else {
            return Err(estranha());
        };
        let nome = match (esquema, padrao(s)) {
            (Some(e), _) => format!("{e}.{tabela}"),
            // Com ponto no nome, o esquema tem de ir junto para não confundir.
            (None, Some(p)) if tabela.contains('.') => format!("{p}.{tabela}"),
            (None, _) => tabela.clone(),
        };
        if achadas.last().is_none_or(|t| t.nome != nome) {
            if achadas.len() == MAX_TABELAS {
                return Err(ErroBanco::novo(
                    ClasseErro::NaoSuportado,
                    format!("o banco tem mais de {MAX_TABELAS} tabelas"),
                    "use um usuário que enxergue só as tabelas do programa",
                ));
            }
            achadas.push(Tabela {
                nome,
                colunas: Vec::new(),
                linhas: None,
                ilegivel: match especie.trim() {
                    "tabela" if esquema.as_ref().is_some_and(|e| e.contains('.')) => {
                        Some("o nome do esquema tem ponto".into())
                    }
                    "tabela" => None,
                    "visao" => Some("visão: não é executada".into()),
                    _ => Some("o usuário não pode ler esta tabela".into()),
                },
            });
        }
        if let Some(t) = achadas.last_mut().filter(|t| t.ilegivel.is_none()) {
            t.colunas.push(Coluna {
                nome: coluna.clone(),
                tipo: tipo.clone(),
                anulavel: anulavel.as_deref().map(str::trim) != Some("0"),
                chave: chave.as_deref().and_then(|c| c.trim().parse().ok()),
            });
        }
    }
    Ok(achadas)
}

/// Esquema que não aparece no nome da tabela.
fn padrao(s: Servidor) -> Option<&'static str> {
    match s {
        Servidor::Postgres => Some("public"),
        Servidor::SqlServer => Some("dbo"),
        Servidor::Mysql | Servidor::Firebird => None,
    }
}

/// Nome entre as aspas do servidor. Vem sempre da lista de tabelas, mas o dono
/// do banco pode ter posto qualquer coisa nele.
fn citar(s: Servidor, nome: &str) -> String {
    match s {
        Servidor::Postgres | Servidor::Firebird => format!("\"{}\"", nome.replace('"', "\"\"")),
        Servidor::Mysql => format!("`{}`", nome.replace('`', "``")),
        Servidor::SqlServer => format!("[{}]", nome.replace(']', "]]")),
    }
}

fn citar_tabela(s: Servidor, nome: &str) -> String {
    match (padrao(s), nome.split_once('.')) {
        (Some(_), Some((esquema, tabela))) => {
            format!("{}.{}", citar(s, esquema), citar(s, tabela))
        }
        (Some(p), None) => format!("{}.{}", citar(s, p), citar(s, nome)),
        (None, _) => citar(s, nome),
    }
}

fn texto_sql(s: Servidor, valor: &str) -> String {
    let dobrado = valor.replace('\'', "''");
    match s {
        Servidor::Mysql => format!("'{}'", dobrado.replace('\\', "\\\\")),
        Servidor::SqlServer => format!("N'{dobrado}'"),
        Servidor::Postgres | Servidor::Firebird => format!("'{dobrado}'"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Classe {
    Inteiro,
    Decimal,
    Flutuante,
    Data,
    Hora,
    Logico,
    Binario,
    Texto,
}

fn classe(tipo: &str) -> Classe {
    let t = tipo.trim().to_ascii_lowercase();
    let base = t.split(['(', ' ']).next().unwrap_or_default();
    match base {
        _ if t.ends_with("[]") => Classe::Texto,
        "int" | "integer" | "smallint" | "bigint" | "tinyint" | "mediumint" | "int128" | "year"
        | "oid" => Classe::Inteiro,
        "numeric" | "decimal" | "smallmoney" | "decfloat" => Classe::Decimal,
        "float" | "real" | "double" => Classe::Flutuante,
        "date" | "datetime" | "datetime2" | "smalldatetime" | "datetimeoffset" => Classe::Data,
        // No SQL Server `timestamp` é um contador binário; o tipo novo se chama `rowversion`.
        "timestamp" | "timestamptz" => Classe::Data,
        "time" => Classe::Hora,
        "boolean" | "bool" => Classe::Logico,
        "bit" if t == "bit" => Classe::Logico,
        "bytea" | "blob" if t == "blob text" => Classe::Texto,
        "bytea" | "blob" | "tinyblob" | "mediumblob" | "longblob" | "binary" | "varbinary"
        | "image" | "rowversion" | "bit" | "geometry" | "geography" | "hierarchyid" => {
            Classe::Binario
        }
        _ => Classe::Texto,
    }
}

/// A coluna em texto. Binário vira `hex:<tamanho>:<começo>`.
fn em_texto(s: Servidor, c: &Coluna) -> String {
    let x = citar(s, &c.nome);
    let classe = classe(&c.tipo);
    match s {
        Servidor::Postgres if c.tipo == "bytea" => format!(
            "'hex:' || length({x}) || ':' || encode(substring({x} from 1 for {AMOSTRA}), 'hex')"
        ),
        Servidor::Postgres => format!("{x}::text"),
        Servidor::Mysql if classe == Classe::Binario => {
            format!("CONCAT('hex:', LENGTH({x}), ':', LOWER(HEX(SUBSTRING({x}, 1, {AMOSTRA}))))")
        }
        Servidor::Mysql => format!("CAST({x} AS CHAR)"),
        Servidor::SqlServer if classe == Classe::Binario || c.tipo == "timestamp" => format!(
            "N'hex:' + CAST(DATALENGTH({x}) AS nvarchar(20)) + N':' + \
             LOWER(CONVERT(nvarchar(70), CONVERT(varbinary({AMOSTRA}), CONVERT(varbinary(max), {x})), 2))"
        ),
        Servidor::SqlServer if matches!(classe, Classe::Data | Classe::Hora) => {
            format!("CONVERT(nvarchar(40), {x}, 126)")
        }
        // Estilo 2: float com 16 algarismos e dinheiro com as 4 casas.
        Servidor::SqlServer if classe == Classe::Flutuante || c.tipo.ends_with("money") => {
            format!("CONVERT(nvarchar(40), {x}, 2)")
        }
        Servidor::SqlServer => format!("CONVERT(nvarchar(max), {x})"),
        // Texto e blob vão crus: o driver converte e um CAST cortaria os grandes.
        Servidor::Firebird if matches!(classe, Classe::Texto | Classe::Binario) => x,
        Servidor::Firebird => format!("CAST({x} AS VARCHAR(64))"),
    }
}

/// Dá para andar pela chave primária? Binário e flutuante não voltam iguais do
/// texto, e `enum`/`set` do MySQL não ordenam como o texto deles.
pub fn anda_pela_chave(t: &Tabela) -> bool {
    let mut chave = t.colunas.iter().filter(|c| c.chave.is_some()).peekable();
    chave.peek().is_some()
        && chave.all(|c| {
            !matches!(classe(&c.tipo), Classe::Binario | Classe::Flutuante)
                && !c.tipo.starts_with("enum")
                && !c.tipo.starts_with("set")
        })
}

/// SELECT de uma página de até `max` linhas, sempre em ordem repetível.
pub fn sql_ler(s: Servidor, t: &Tabela, inicio: &Inicio, max: usize) -> Resultado<String> {
    let chave: Vec<&Coluna> = t
        .chave()
        .iter()
        .filter_map(|n| t.colunas.iter().find(|c| c.nome == *n))
        .collect();
    let mut salto = 0;
    let filtro = match inicio {
        Inicio::Comeco => String::new(),
        Inicio::Salto(n) => {
            salto = *n;
            String::new()
        }
        Inicio::DepoisDaChave(v) if v.len() == chave.len() && !v.is_empty() => {
            format!(" WHERE {}", depois_de(s, &chave, v)?)
        }
        Inicio::DepoisDaChave(_) => return Err(continuacao_ruim()),
    };
    let ordem = if anda_pela_chave(t) {
        chave
            .iter()
            .map(|c| citar(s, &c.nome))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        match s {
            Servidor::Postgres => "tableoid, ctid".into(),
            Servidor::Firebird => "RDB$DB_KEY".into(),
            // Sem endereço físico oficial: ordena por todas as colunas.
            Servidor::Mysql | Servidor::SqlServer => (1..=t.colunas.len())
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(", "),
        }
    };
    let campos = t
        .colunas
        .iter()
        .enumerate()
        .map(|(i, c)| match s {
            // O SQL Server exige nome em toda coluna calculada de um resultado.
            Servidor::SqlServer => format!("{} AS c{i}", em_texto(s, c)),
            _ => em_texto(s, c),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let pagina = match s {
        Servidor::Postgres | Servidor::Mysql => format!("LIMIT {max} OFFSET {salto}"),
        Servidor::SqlServer => format!("OFFSET {salto} ROWS FETCH NEXT {max} ROWS ONLY"),
        Servidor::Firebird => format!("ROWS {} TO {}", salto + 1, salto + max as u64),
    };
    Ok(format!(
        "SELECT {campos} FROM {}{filtro} ORDER BY {ordem} {pagina}",
        citar_tabela(s, &t.nome)
    ))
}

pub(crate) fn continuacao_ruim() -> ErroBanco {
    ErroBanco::novo(
        ClasseErro::Selecao,
        "a continuação não é desta tabela",
        "use a continuação que veio na página anterior, sem mudar nada",
    )
}

/// `(a > x) OR (a = x AND b > y)`: nem todo servidor compara tuplas.
fn depois_de(s: Servidor, chave: &[&Coluna], valores: &[String]) -> Resultado<String> {
    let mut iguais = String::new();
    let mut partes = Vec::new();
    for (c, v) in chave.iter().zip(valores) {
        let nome = citar(s, &c.nome);
        let v = match classe(&c.tipo) {
            // Número entre aspas o MySQL compararia como ponto flutuante.
            Classe::Inteiro | Classe::Decimal => {
                let limpo = v.strip_prefix('-').unwrap_or(v);
                if limpo.is_empty() || !limpo.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    return Err(continuacao_ruim());
                }
                v.clone()
            }
            _ => texto_sql(s, v),
        };
        partes.push(format!("({iguais}{nome} > {v})"));
        iguais.push_str(&format!("{nome} = {v} AND "));
    }
    Ok(format!("({})", partes.join(" OR ")))
}

/// O texto do servidor para [`Valor`], pelo tipo declarado da coluna.
pub fn valor(tipo: &str, texto: Option<String>) -> Valor {
    let Some(texto) = texto else {
        return Valor::Nulo;
    };
    if let Some((bytes, hex)) = texto
        .strip_prefix("hex:")
        .and_then(|r| r.split_once(':'))
        .filter(|_| matches!(classe(tipo), Classe::Binario | Classe::Data))
    {
        if let Ok(bytes) = bytes.parse() {
            return Valor::Binario {
                hex: hex.to_string(),
                bytes,
            };
        }
    }
    match classe(tipo) {
        Classe::Inteiro => Valor::Inteiro(texto),
        Classe::Decimal | Classe::Flutuante => Valor::Decimal(texto),
        Classe::Data => {
            let junto = texto.replacen(' ', "T", 1);
            // Só corta a fração zerada: com fuso ou fração de verdade, fica como veio.
            Valor::Data(match junto.split_once('.') {
                Some((ate_segundo, f)) if f.chars().all(|c| c == '0') => ate_segundo.to_string(),
                _ => junto,
            })
        }
        Classe::Logico => match texto.trim().to_ascii_lowercase().as_str() {
            "1" | "t" | "true" => Valor::Logico(true),
            "0" | "f" | "false" => Valor::Logico(false),
            _ => Valor::Texto(texto),
        },
        Classe::Hora | Classe::Texto | Classe::Binario => Valor::Texto(texto),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linhas(textos: &[&str]) -> Linhas {
        textos.iter().map(|t| vec![Some(t.to_string())]).collect()
    }

    #[test]
    fn mysql_so_leitura_passa_e_o_resto_nao() {
        let pode = |t: &[&str]| pode_gravar(Servidor::Mysql, &linhas(t)).unwrap();
        assert_eq!(
            pode(&[
                "GRANT USAGE ON *.* TO `l`@`%` IDENTIFIED BY PASSWORD '*ABC'",
                "GRANT SELECT (`id`, `nome`), SHOW VIEW ON `b`.`t` TO `l`@`%`",
            ]),
            None
        );
        for ruim in [
            "GRANT ALL PRIVILEGES ON `b`.* TO `l`@`%`",
            "GRANT SELECT, INSERT (`nome`) ON `b`.`t` TO `l`@`%`",
            "GRANT SELECT ON `b`.* TO `l`@`%` WITH GRANT OPTION",
            "GRANT `papel`@`%` TO `l`@`%`",
            "GRANT EXECUTE ON `b`.* TO `l`@`%`",
            "coisa nova",
        ] {
            assert!(pode(&[ruim]).is_some(), "{ruim}");
        }
        let motivo = pode(&["GRANT FILE ON *.* TO `l`@`%` IDENTIFIED BY PASSWORD '*ABC'"]);
        assert!(!motivo.unwrap().contains("ABC"));
        assert!(pode_gravar(Servidor::Mysql, &vec![]).is_err());
    }

    #[test]
    fn sem_a_linha_de_conferido_nao_ha_prova() {
        for s in [Servidor::Postgres, Servidor::SqlServer, Servidor::Firebird] {
            assert!(pode_gravar(s, &vec![]).is_err());
            assert_eq!(pode_gravar(s, &linhas(&["conferido "])).unwrap(), None);
            let m = pode_gravar(s, &linhas(&["conferido", "dono de X"])).unwrap();
            assert_eq!(m.as_deref(), Some("dono de X"));
        }
    }

    fn tabela(nome: &str, colunas: &[(&str, &str, Option<u32>)]) -> Tabela {
        Tabela {
            nome: nome.into(),
            colunas: colunas
                .iter()
                .map(|(n, t, chave)| Coluna {
                    nome: n.to_string(),
                    tipo: t.to_string(),
                    anulavel: false,
                    chave: *chave,
                })
                .collect(),
            linhas: None,
            ilegivel: None,
        }
    }

    #[test]
    fn nome_e_valor_hostis_ficam_entre_aspas() {
        let t = tabela("x\"; DROP TABLE y; --", &[("a]b", "varchar", Some(1))]);
        let depois = Inicio::DepoisDaChave(vec!["a'\\' OR 1=1 -- ".into()]);
        let pg = sql_ler(Servidor::Postgres, &t, &depois, 2).unwrap();
        assert!(
            pg.contains("\"public\".\"x\"\"; DROP TABLE y; --\""),
            "{pg}"
        );
        assert!(pg.contains("> 'a''\\'' OR 1=1 -- ')"), "{pg}");
        let my = sql_ler(Servidor::Mysql, &t, &depois, 2).unwrap();
        assert!(my.contains("> 'a''\\\\'' OR 1=1 -- ')"), "{my}");
        let ms = sql_ler(Servidor::SqlServer, &t, &depois, 2).unwrap();
        assert!(ms.contains("[a]]b] > N'a''"), "{ms}");
    }

    #[test]
    fn chave_composta_e_numero_que_nao_e_numero() {
        let t = tabela("t", &[("b", "date", Some(2)), ("a", "int", Some(1))]);
        let d = Inicio::DepoisDaChave(vec!["7".into(), "2026-01-02".into()]);
        let sql = sql_ler(Servidor::Mysql, &t, &d, 3).unwrap();
        assert!(sql.contains("((`a` > 7) OR (`a` = 7 AND `b` > '2026-01-02'))"));
        assert!(sql.ends_with("ORDER BY `a`, `b` LIMIT 3 OFFSET 0"), "{sql}");
        let ruim = Inicio::DepoisDaChave(vec!["7 OR 1=1".into(), "x".into()]);
        assert!(sql_ler(Servidor::Mysql, &t, &ruim, 3).is_err());
        let curta = Inicio::DepoisDaChave(vec!["7".into()]);
        assert!(sql_ler(Servidor::Mysql, &t, &curta, 3).is_err());
    }

    #[test]
    fn valores_pelo_tipo() {
        let v = |tipo: &str, t: &str| valor(tipo, Some(t.into()));
        assert_eq!(valor("int", None), Valor::Nulo);
        assert_eq!(v("numeric(10,2)", "1.50"), Valor::Decimal("1.50".into()));
        assert_eq!(
            v("timestamp without time zone", "2026-12-24 10:00:00.0000"),
            Valor::Data("2026-12-24T10:00:00".into())
        );
        assert_eq!(v("bit", "1"), Valor::Logico(true));
        assert_eq!(v("integer[]", "{1,2}"), Valor::Texto("{1,2}".into()));
        assert_eq!(v("blob text", "hex:1:00"), Valor::Texto("hex:1:00".into()));
        assert_eq!(
            v("longblob", "hex:3:0a0b0c"),
            Valor::Binario {
                hex: "0a0b0c".into(),
                bytes: 3
            }
        );
    }

    #[test]
    fn versoes() {
        let v = versao_conhecida;
        assert_eq!(v(Servidor::Postgres, "16.4 (Ubuntu)").unwrap(), "16.4");
        assert_eq!(v(Servidor::Mysql, "10.11.6-MariaDB-1").unwrap(), "10.11.6");
        assert!(v(Servidor::Mysql, "10.11.6").is_err());
        assert!(v(Servidor::SqlServer, "10.50.1600.1").is_err());
        assert!(v(Servidor::Firebird, "").is_err());
    }
}
