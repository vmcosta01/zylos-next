//! Gravar no programa só pelo caminho que ele mesmo usa e que foi observado: simulação antes,
//! a mesma chave nunca grava duas vezes e versão desconhecida do programa é recusada.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{NaiveDate, NaiveDateTime, Utc};
use rusqlite::types::Value as ValorSql;
use rusqlite::{Connection, ErrorCode, OpenFlags};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use zylos_bancos_locais::copia::copiar;
use zylos_bancos_locais::erro::{ClasseErro, ErroBanco};
use zylos_bancos_locais::sqlite::acompanhantes;

use crate::contrato::TipoCampo;
use crate::foto::{Diff, MudancaArquivo, MudancaLinha};

/// Um caminho de escrita observado no programa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tipo")]
pub enum Caminho {
    /// O programa importa arquivos desta pasta.
    ArquivoDeTroca {
        /// Relativa à pasta do programa.
        pasta: String,
        /// Modelo do nome, ex.: `PED_{id}.TXT`.
        nome: String,
        /// Modelo do conteúdo, com `{campo}`.
        conteudo: String,
        /// `utf-8` ou `windows-1252`.
        codificacao: String,
    },
    /// As mesmas instruções, na mesma ordem e na mesma transação, que o programa roda.
    SqlIgual { instrucoes: Vec<Instrucao> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instrucao {
    /// SQL com valores só por parâmetro `:campo`.
    pub sql: String,
    /// Quantas linhas ela mudou na observação.
    pub linhas: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Escrita {
    pub recurso: String,
    /// Campos obrigatórios e seus tipos.
    pub campos: BTreeMap<String, TipoCampo>,
    pub caminho: Caminho,
    /// Digest do diff que mostrou o programa fazendo isto.
    pub fato: String,
    pub versoes_programa: BTreeSet<String>,
    pub salvaguarda: Salvaguarda,
    /// O que a observação mostrou.
    pub efeito: Vec<Efeito>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Salvaguarda {
    /// Copia o banco antes.
    CopiaAntes,
    /// O programa confere o arquivo ao importar.
    PastaDeImportacao,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Efeito {
    pub tabela: String,
    pub criadas: u64,
    pub alteradas: u64,
    pub apagadas: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pedido {
    pub recurso: String,
    pub valores: BTreeMap<String, String>,
    /// Escolhida por quem chama: a mesma chave = o mesmo pedido.
    pub chave: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recibo {
    pub chave: String,
    pub recurso: String,
    pub em: String,
    pub impressao: String,
    pub passos: Vec<String>,
    pub repetida: bool,
    pub copia: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plano {
    pub recurso: String,
    pub passos: Vec<String>,
    /// sha256 hex do pedido + escrita + versão do programa.
    pub impressao: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alvo {
    /// Canônica, do programa.
    pub pasta: PathBuf,
    pub banco: Option<PathBuf>,
    pub teto: u64,
    /// Pasta privada da ponte.
    pub copias: PathBuf,
}

#[derive(Debug, Error)]
pub enum ErroGravacao {
    #[error("o programa está numa versão em que esta escrita não foi observada ({0}); observe a ação de novo nesta versão")]
    VersaoDesconhecida(String),
    #[error("a escrita precisa dizer em que versão do programa foi observada")]
    SemVersao,
    #[error("o fato {0} não é uma comparação guardada; fotografe a ação antes de registrar")]
    FatoDesconhecido(String),
    #[error("o efeito registrado não bate com o que a comparação {0} mostrou; confira as contagens por tabela")]
    EfeitoDivergente(String),
    #[error("a comparação {0} tem tabelas indecisas; fotografe a ação de novo")]
    Indecisa(String),
    #[error("salvaguarda errada: SQL pede copia_antes e arquivo pede pasta_de_importacao")]
    Salvaguarda,
    #[error("a comparação não mostrou tabela mudada; não há o que repetir")]
    SemEfeito,
    #[error("a comparação não mostrou o programa criando um arquivo em {0}")]
    ArquivoNaoObservado(String),
    #[error("instrução recusada: {0}")]
    SqlInvalido(String),
    #[error("campos errados no pedido: {0}")]
    Campos(String),
    #[error("valor de {0} inválido: {1}")]
    ValorInvalido(String, String),
    #[error("modelo inválido: {0}")]
    Modelo(String),
    #[error("nome de arquivo inválido: {0}")]
    NomeInvalido(String),
    #[error("já existe um arquivo {0}; nada foi sobrescrito")]
    JaExiste(String),
    #[error("a pasta {0} não existe dentro da pasta autorizada do programa")]
    PastaFora(String),
    #[error("codificação {0} não suportada; use utf-8 ou windows-1252")]
    CodificacaoDesconhecida(String),
    #[error("há letra que não cabe em {0}; troque o valor")]
    CaractereFora(String),
    #[error("isto não é o que foi aprovado; simule de novo e aprove o plano novo")]
    Mudou,
    #[error("a chave {0} já foi usada em outro pedido; use uma chave nova")]
    ChaveReusada(String),
    #[error("não dá para saber se o pedido {0} chegou a gravar; confira no programa antes de qualquer outra coisa")]
    ResultadoDesconhecido(String),
    #[error("a estrutura do banco mudou desde a simulação; simule de novo")]
    EsquemaMudou,
    #[error("a instrução {instrucao} mudou {mudou} linha(s) e na observação mudou {esperado}; nada foi gravado")]
    LinhasDivergentes {
        instrucao: usize,
        mudou: u64,
        esperado: u64,
    },
    #[error("esta ponte não tem um arquivo SQLite para gravar")]
    SemBanco,
    #[error("outra gravação desta ponte está em andamento; espere e tente de novo")]
    Ocupado,
    #[error("falha ao gravar: {0}")]
    Io(#[from] std::io::Error),
    #[error("o banco recusou: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("{0}")]
    Copia(#[from] ErroBanco),
}

impl ErroGravacao {
    /// O mesmo erro na forma que a ferramenta entrega, com o que dá para fazer.
    pub fn como_erro(self) -> ErroBanco {
        let (classe, remedio) = match &self {
            Self::Copia(e) => return e.clone(),
            Self::Mudou | Self::EsquemaMudou => {
                (ClasseErro::Mudou, "chame ponte.simular_gravacao de novo")
            }
            Self::ResultadoDesconhecido(_) => (
                ClasseErro::Integridade,
                "peça à pessoa para conferir no programa; não repita o pedido",
            ),
            Self::Ocupado | Self::Io(_) | Self::Banco(_) => (
                ClasseErro::Io,
                "confira se o programa e o disco estão livres e tente de novo",
            ),
            Self::PastaFora(_) => (
                ClasseErro::Acesso,
                "use uma pasta dentro da que foi autorizada",
            ),
            _ => (ClasseErro::Selecao, "corrija o pedido e simule de novo"),
        };
        ErroBanco::novo(classe, self.to_string(), remedio)
    }
}

/// O que já foi pedido, uma linha JSON por passo. A trava é do sistema operacional: uma queda
/// a solta sozinha.
pub struct Diario {
    caminho: PathBuf,
    _trava: File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Estado {
    Tentando,
    Feita,
    Falhou,
}

/// Sem os passos: eles têm os valores.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Linha {
    chave: String,
    recurso: String,
    impressao: String,
    estado: Estado,
    em: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    copia: Option<String>,
}

impl Diario {
    pub fn abrir(caminho: impl AsRef<Path>) -> Result<Self, ErroGravacao> {
        let caminho = caminho.as_ref().to_path_buf();
        let trava = File::create(caminho.with_extension("trava"))?;
        match trava.try_lock() {
            Ok(()) => Ok(Self {
                caminho,
                _trava: trava,
            }),
            Err(fs::TryLockError::WouldBlock) => Err(ErroGravacao::Ocupado),
            Err(fs::TryLockError::Error(e)) => Err(e.into()),
        }
    }

    fn registrar(&self, linha: &Linha) -> Result<(), ErroGravacao> {
        let texto = serde_json::to_string(linha).map_err(std::io::Error::from)?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.caminho)?;
        // A quebra vem antes: uma linha cortada por uma queda não estraga a próxima.
        f.write_all(format!("\n{texto}").as_bytes())?;
        f.sync_all()?;
        Ok(())
    }

    /// O último passo da chave. Linha cortada por uma queda é pulada, e é seguro: sem o
    /// `feita`, sobra o `tentando`, que nunca é repetido sozinho.
    fn ultimo(&self, chave: &str) -> Result<Option<Linha>, ErroGravacao> {
        let texto = match fs::read(&self.caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        Ok(texto
            .split(|b| *b == b'\n')
            .filter_map(|l| serde_json::from_slice::<Linha>(l).ok())
            .rfind(|l| l.chave == chave))
    }
}

/// Uma escrita só é aceita se uma comparação guardada mostrou o programa fazendo aquilo.
pub fn conferir(e: &Escrita, diffs: &BTreeMap<String, Diff>) -> Result<(), ErroGravacao> {
    let diff = diffs
        .get(&e.fato)
        .ok_or_else(|| ErroGravacao::FatoDesconhecido(e.fato.clone()))?;
    if !diff.indecisas.is_empty() {
        return Err(ErroGravacao::Indecisa(e.fato.clone()));
    }
    if e.versoes_programa.is_empty() {
        return Err(ErroGravacao::SemVersao);
    }
    let mut visto: BTreeMap<&str, (u64, u64, u64)> = BTreeMap::new();
    for (tabela, d) in &diff.tabelas {
        for m in &d.mudancas {
            let c = visto.entry(tabela).or_default();
            match m {
                MudancaLinha::Criada { .. } => c.0 += 1,
                MudancaLinha::Alterada { .. } => c.1 += 1,
                MudancaLinha::Apagada { .. } => c.2 += 1,
            }
        }
    }
    let dito: BTreeMap<&str, _> = e
        .efeito
        .iter()
        .map(|f| (f.tabela.as_str(), (f.criadas, f.alteradas, f.apagadas)))
        .collect();
    if visto != dito || dito.len() != e.efeito.len() {
        return Err(ErroGravacao::EfeitoDivergente(e.fato.clone()));
    }
    // Campo pedido e nunca gravado daria um recibo de algo que não aconteceu.
    let sem_uso = |usado: &dyn Fn(&String) -> bool| match e.campos.keys().find(|c| !usado(c)) {
        Some(c) => Err(ErroGravacao::Campos(format!(
            "a escrita não usa o campo {c}"
        ))),
        None => Ok(()),
    };
    match (&e.caminho, e.salvaguarda) {
        (Caminho::SqlIgual { instrucoes }, Salvaguarda::CopiaAntes) => {
            if e.efeito.is_empty() || instrucoes.is_empty() {
                return Err(ErroGravacao::SemEfeito);
            }
            let mut usados = BTreeSet::new();
            for i in instrucoes {
                usados.extend(conferir_sql(&i.sql, &e.campos)?);
            }
            sem_uso(&|c| usados.contains(c))
        }
        (
            Caminho::ArquivoDeTroca {
                pasta,
                nome,
                conteudo,
                ..
            },
            Salvaguarda::PastaDeImportacao,
        ) => {
            sem_uso(&|c| {
                let marca = format!("{{{c}}}");
                // `{{` é a chave escrita no arquivo, não o começo de um campo.
                let usa = |modelo: &str| modelo.replace("{{", "").contains(&marca);
                usa(nome) || usa(conteudo)
            })?;
            let pasta = pasta.replace('\\', "/");
            let pasta = pasta.trim_matches('/');
            let criou = diff.arquivos.iter().any(|a| {
                matches!(a, MudancaArquivo::Criado { caminho }
                    if caminho.rsplit_once('/').map_or("", |(p, _)| p) == pasta)
            });
            if criou {
                Ok(())
            } else {
                Err(ErroGravacao::ArquivoNaoObservado(pasta.to_string()))
            }
        }
        _ => Err(ErroGravacao::Salvaguarda),
    }
}

/// Um INSERT, UPDATE ou DELETE só, com WHERE quando muda ou apaga e valores por `:campo`.
/// É a primeira barreira; a simulação ainda exige o mesmo número de linhas da observação.
/// Os campos que a instrução usa, se ela for uma que a ponte aceita repetir.
fn conferir_sql(
    sql: &str,
    campos: &BTreeMap<String, TipoCampo>,
) -> Result<BTreeSet<String>, ErroGravacao> {
    let recusar = |m: &str| Err(ErroGravacao::SqlInvalido(m.to_string()));
    // O que está entre aspas é texto ou nome: não conta como palavra do comando.
    let mut fora = String::new();
    let mut aspas = None;
    for c in sql.chars() {
        match aspas {
            Some(a) if c == a => aspas = None,
            Some(_) => {}
            None if matches!(c, '\'' | '"' | '`') => {
                aspas = Some(c);
                fora.push(' ');
            }
            None if c == '[' => {
                aspas = Some(']');
                fora.push(' ');
            }
            None => fora.push(c),
        }
    }
    if aspas.is_some() {
        return recusar("aspas sem fechar");
    }
    if fora.contains(';') || fora.contains("--") || fora.contains("/*") {
        return recusar("uma instrução só, sem ponto e vírgula nem comentário");
    }
    if fora.contains(['?', '@', '$']) {
        return recusar("os valores entram só por :campo");
    }
    let palavras: Vec<String> = fora
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
        .filter(|p| !p.is_empty())
        .map(str::to_uppercase)
        .collect();
    match palavras.first().map(String::as_str) {
        Some("INSERT") => {}
        Some("UPDATE" | "DELETE") if palavras.iter().any(|p| p == "WHERE") => {}
        Some("UPDATE" | "DELETE") => return recusar("falta o WHERE"),
        _ => return recusar("só INSERT, UPDATE ou DELETE"),
    }
    let mut usados = BTreeSet::new();
    for parte in fora.split(':').skip(1) {
        let nome: String = parte
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !campos.contains_key(&nome) {
            return recusar(&format!(":{nome} não está nos campos da escrita"));
        }
        usados.insert(nome);
    }
    Ok(usados)
}

/// Troca `{campo}`; `{{`/`}}` escapam. Em `para_nome`, o valor só pode ter
/// letras, números, `_`, `-`, e o nome final não tem barra, `..` nem reservado do Windows.
pub fn renderizar(
    modelo: &str,
    valores: &BTreeMap<String, String>,
    para_nome: bool,
) -> Result<String, ErroGravacao> {
    let mut saida = String::with_capacity(modelo.len());
    let mut chars = modelo.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                saida.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                saida.push('}');
            }
            '{' => {
                let mut nome = String::new();
                let mut fechou = false;
                for c2 in chars.by_ref() {
                    if c2 == '}' {
                        fechou = true;
                        break;
                    }
                    nome.push(c2);
                }
                if !fechou || nome.is_empty() {
                    return Err(ErroGravacao::Modelo("{ sem } ou vazio".into()));
                }
                let valor = valores.get(&nome).ok_or_else(|| {
                    ErroGravacao::Modelo(format!("{{{nome}}} não é um campo da escrita"))
                })?;
                if para_nome {
                    if !valor
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                    {
                        return Err(ErroGravacao::NomeInvalido(format!(
                            "valor de {nome} tem caractere fora de letras, números, _ ou -"
                        )));
                    }
                } else if valor.chars().any(|c| c.is_control()) {
                    return Err(ErroGravacao::ValorInvalido(
                        nome,
                        "valor com quebra de linha ou controle mudaria a estrutura do arquivo"
                            .into(),
                    ));
                }
                saida.push_str(valor);
            }
            '}' => {
                return Err(ErroGravacao::Modelo("} solto".into()));
            }
            _ => saida.push(c),
        }
    }
    if para_nome {
        validar_nome_final(&saida)?;
    }
    Ok(saida)
}

fn validar_nome_final(nome: &str) -> Result<(), ErroGravacao> {
    if nome.is_empty()
        || nome.contains("..")
        || nome.ends_with(['.', ' '])
        || nome.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || nome.chars().any(char::is_control)
    {
        return Err(ErroGravacao::NomeInvalido(nome.to_string()));
    }
    let base = nome.split('.').next().unwrap_or(nome);
    const RESERVADOS: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if RESERVADOS.contains(&base.to_ascii_uppercase().as_str()) {
        return Err(ErroGravacao::NomeInvalido(format!(
            "{nome} é nome reservado do Windows"
        )));
    }
    Ok(())
}

fn conferir_valor(campo: &str, tipo: TipoCampo, valor: &str) -> Result<(), ErroGravacao> {
    let digitos = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let sem_sinal = valor.strip_prefix('-').unwrap_or(valor);
    let (certo, esperado) = match tipo {
        TipoCampo::Texto => (true, ""),
        TipoCampo::Inteiro => (
            valor.parse::<i64>().is_ok() && digitos(sem_sinal),
            "um número inteiro",
        ),
        TipoCampo::Decimal => (
            match sem_sinal.split_once('.') {
                Some((i, f)) => digitos(i) && digitos(f),
                None => digitos(sem_sinal),
            },
            "um número com ponto decimal, como 1234.56",
        ),
        TipoCampo::Data => (
            valor.len() >= 10
                && (NaiveDate::parse_from_str(valor, "%Y-%m-%d").is_ok()
                    || NaiveDateTime::parse_from_str(valor, "%Y-%m-%dT%H:%M:%S").is_ok()),
            "AAAA-MM-DD ou AAAA-MM-DDTHH:MM:SS",
        ),
        TipoCampo::Logico => (matches!(valor, "sim" | "não" | "nao"), "sim ou não"),
        TipoCampo::Binario => (false, "campo binário não é gravado pela ponte"),
    };
    if certo {
        Ok(())
    } else {
        Err(ErroGravacao::ValorInvalido(
            campo.to_string(),
            esperado.to_string(),
        ))
    }
}

/// Confere o pedido e devolve a impressão: pedido, escrita e versão do programa.
fn conferir_pedido(e: &Escrita, p: &Pedido, versao: &str) -> Result<String, ErroGravacao> {
    if !e.versoes_programa.contains(versao) {
        return Err(ErroGravacao::VersaoDesconhecida(versao.to_string()));
    }
    if p.chave.trim().is_empty() {
        return Err(ErroGravacao::Campos("falta a chave do pedido".into()));
    }
    let pedidos: BTreeSet<&String> = p.valores.keys().collect();
    let certos: BTreeSet<&String> = e.campos.keys().collect();
    if p.recurso != e.recurso || pedidos != certos {
        return Err(ErroGravacao::Campos(format!(
            "{} pede exatamente {certos:?}",
            e.recurso
        )));
    }
    for (campo, tipo) in &e.campos {
        conferir_valor(campo, *tipo, &p.valores[campo])?;
    }
    let tudo = serde_json::to_vec(&(p, e, versao)).map_err(std::io::Error::from)?;
    Ok(hex::encode(Sha256::digest(tudo)))
}

/// O arquivo pronto para gravar.
struct Arquivo {
    destino: PathBuf,
    bytes: Vec<u8>,
}

fn arquivo(
    alvo: &Alvo,
    p: &Pedido,
    (pasta, nome, conteudo, codificacao): (&str, &str, &str, &str),
) -> Result<(Arquivo, Vec<String>), ErroGravacao> {
    let nome = renderizar(nome, &p.valores, true)?;
    let texto = renderizar(conteudo, &p.valores, false)?;
    let raiz = alvo.pasta.canonicalize()?;
    let dentro = raiz
        .join(pasta.replace('\\', "/").trim_matches('/'))
        .canonicalize()
        .ok()
        .filter(|d| d.is_dir() && d.starts_with(&raiz))
        .ok_or_else(|| ErroGravacao::PastaFora(pasta.to_string()))?;
    let destino = dentro.join(&nome);
    if destino.symlink_metadata().is_ok() {
        return Err(ErroGravacao::JaExiste(nome));
    }
    let bytes = match codificacao.to_ascii_lowercase().as_str() {
        "utf-8" => texto.clone().into_bytes(),
        "windows-1252" => {
            let (bytes, _, faltou) = encoding_rs::WINDOWS_1252.encode(&texto);
            if faltou {
                return Err(ErroGravacao::CaractereFora(codificacao.to_string()));
            }
            bytes.into_owned()
        }
        _ => {
            return Err(ErroGravacao::CodificacaoDesconhecida(
                codificacao.to_string(),
            ))
        }
    };
    let passos = vec![
        format!("criar o arquivo {nome} em {pasta} ({codificacao})"),
        format!("com este conteúdo:\n{texto}"),
    ];
    Ok((Arquivo { destino, bytes }, passos))
}

impl Arquivo {
    /// O programa só enxerga o arquivo quando ele já está inteiro, e nada é sobrescrito.
    fn criar(&self) -> Result<(), ErroGravacao> {
        let pasta = self.destino.parent().unwrap_or(Path::new("."));
        let mut tmp = tempfile::Builder::new()
            .prefix(".zylos-")
            .suffix(".tmp")
            .tempfile_in(pasta)?;
        tmp.write_all(&self.bytes)?;
        tmp.as_file().sync_all()?;
        match tmp.persist_noclobber(&self.destino) {
            Ok(_) => Ok(()),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(ErroGravacao::JaExiste(self.destino.display().to_string()))
            }
            Err(e) => Err(e.error.into()),
        }
    }
}

fn abrir_banco(caminho: &Path) -> Result<Connection, ErroGravacao> {
    let c = Connection::open_with_flags(
        caminho,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    c.busy_timeout(Duration::from_secs(5))?;
    Ok(c)
}

fn esquema(c: &Connection) -> Result<i64, ErroGravacao> {
    Ok(c.query_row("PRAGMA schema_version", [], |l| l.get(0))?)
}

/// Roda as instruções numa transação já aberta, exigindo as linhas da observação.
fn rodar(
    c: &Connection,
    instrucoes: &[Instrucao],
    e: &Escrita,
    p: &Pedido,
) -> Result<(), ErroGravacao> {
    for (i, instrucao) in instrucoes.iter().enumerate() {
        let mut s = c.prepare(&instrucao.sql)?;
        for n in 1..=s.parameter_count() {
            let campo = s
                .parameter_name(n)
                .and_then(|n| n.strip_prefix(':'))
                .unwrap_or_default()
                .to_string();
            let (Some(tipo), Some(valor)) = (e.campos.get(&campo), p.valores.get(&campo)) else {
                return Err(ErroGravacao::SqlInvalido(format!(":{campo} sem valor")));
            };
            s.raw_bind_parameter(n, valor_sql(*tipo, valor))?;
        }
        let mudou = s.raw_execute()? as u64;
        if mudou != instrucao.linhas {
            return Err(ErroGravacao::LinhasDivergentes {
                instrucao: i + 1,
                mudou,
                esperado: instrucao.linhas,
            });
        }
    }
    Ok(())
}

/// Decimal e data vão como texto: a coluna converte do mesmo jeito que faz com o programa,
/// sem perder centavo.
fn valor_sql(tipo: TipoCampo, valor: &str) -> ValorSql {
    match tipo {
        TipoCampo::Inteiro => valor
            .parse()
            .map_or_else(|_| ValorSql::Text(valor.to_string()), ValorSql::Integer),
        TipoCampo::Logico => ValorSql::Integer(i64::from(valor == "sim")),
        _ => ValorSql::Text(valor.to_string()),
    }
}

/// O que ficou pronto depois de simular.
enum Pronta<'a> {
    Arquivo(Arquivo),
    Sql {
        banco: &'a Path,
        instrucoes: &'a [Instrucao],
        esquema: i64,
    },
}

fn preparar<'a>(
    e: &'a Escrita,
    p: &Pedido,
    alvo: &'a Alvo,
) -> Result<(Pronta<'a>, Vec<String>), ErroGravacao> {
    match &e.caminho {
        Caminho::ArquivoDeTroca {
            pasta,
            nome,
            conteudo,
            codificacao,
        } => {
            let (a, passos) = arquivo(alvo, p, (pasta, nome, conteudo, codificacao))?;
            Ok((Pronta::Arquivo(a), passos))
        }
        Caminho::SqlIgual { instrucoes } => {
            let banco = alvo.banco.as_deref().ok_or(ErroGravacao::SemBanco)?;
            let copia = copiar(banco, &acompanhantes(banco), alvo.teto)?;
            let mut c = abrir_banco(copia.principal())?;
            let esquema = esquema(&c)?;
            let t = c.transaction()?;
            rodar(&t, instrucoes, e, p)?;
            // Chave estrangeira adiada só reclama aqui.
            t.commit()?;
            let mut passos = vec!["guardar uma cópia do banco antes de mexer".to_string()];
            for f in &e.efeito {
                passos.push(format!(
                    "em {}: {} linha(s) nova(s), {} alterada(s), {} apagada(s)",
                    f.tabela, f.criadas, f.alteradas, f.apagadas
                ));
            }
            for (campo, valor) in &p.valores {
                passos.push(format!("{campo} = {valor}"));
            }
            passos.push("deu certo numa cópia; o banco de verdade ainda não mudou".to_string());
            Ok((
                Pronta::Sql {
                    banco,
                    instrucoes,
                    esquema,
                },
                passos,
            ))
        }
    }
}

/// Mostra o que vai acontecer sem tocar no programa.
pub fn simular(e: &Escrita, p: &Pedido, alvo: &Alvo, versao: &str) -> Result<Plano, ErroGravacao> {
    let impressao = conferir_pedido(e, p, versao)?;
    let (_, passos) = preparar(e, p, alvo)?;
    Ok(Plano {
        recurso: e.recurso.clone(),
        passos,
        impressao,
    })
}

/// Grava o que foi aprovado (`aprovada` é a impressão do [`Plano`]).
pub fn gravar(
    e: &Escrita,
    p: &Pedido,
    alvo: &Alvo,
    versao: &str,
    diario: &Diario,
    aprovada: &str,
) -> Result<Recibo, ErroGravacao> {
    let impressao = conferir_pedido(e, p, versao)?;
    if impressao != aprovada {
        return Err(ErroGravacao::Mudou);
    }
    // Antes de simular: repetir um INSERT já feito falharia na simulação.
    match diario.ultimo(&p.chave)? {
        Some(l) if l.impressao != impressao => {
            return Err(ErroGravacao::ChaveReusada(p.chave.clone()))
        }
        Some(l) if l.estado == Estado::Tentando => {
            return Err(ErroGravacao::ResultadoDesconhecido(p.chave.clone()))
        }
        Some(l) if l.estado == Estado::Feita => {
            return Ok(Recibo {
                chave: l.chave,
                recurso: l.recurso,
                em: l.em,
                impressao,
                passos: vec!["este pedido já tinha sido gravado; nada foi repetido".into()],
                repetida: true,
                copia: l.copia,
            })
        }
        _ => {}
    }
    let (pronta, passos) = preparar(e, p, alvo)?;
    let mut linha = Linha {
        chave: p.chave.clone(),
        recurso: e.recurso.clone(),
        impressao: impressao.clone(),
        estado: Estado::Tentando,
        em: Utc::now().to_rfc3339(),
        copia: None,
    };
    diario.registrar(&linha)?;
    let feito = match pronta {
        Pronta::Arquivo(a) => a.criar().map(|()| None),
        Pronta::Sql {
            banco,
            instrucoes,
            esquema,
        } => gravar_sql(banco, instrucoes, esquema, e, p, alvo).map(Some),
    };
    linha.em = Utc::now().to_rfc3339();
    match feito {
        Ok(copia) => linha.copia = copia,
        // Fica `tentando` no diário: ninguém repete sozinho.
        Err(e @ ErroGravacao::ResultadoDesconhecido(_)) => return Err(e),
        Err(e) => {
            linha.estado = Estado::Falhou;
            diario.registrar(&linha)?;
            return Err(e);
        }
    }
    linha.estado = Estado::Feita;
    // Gravou no programa mas não no diário: repetir seria pior que perguntar.
    diario
        .registrar(&linha)
        .map_err(|_| ErroGravacao::ResultadoDesconhecido(p.chave.clone()))?;
    Ok(Recibo {
        chave: linha.chave,
        recurso: linha.recurso,
        em: linha.em,
        impressao,
        passos,
        repetida: false,
        copia: linha.copia,
    })
}

/// Devolve onde ficou a cópia de antes. Qualquer erro antes do COMMIT desfaz tudo.
fn gravar_sql(
    banco: &Path,
    instrucoes: &[Instrucao],
    simulado: i64,
    e: &Escrita,
    p: &Pedido,
    alvo: &Alvo,
) -> Result<String, ErroGravacao> {
    let mut c = abrir_banco(banco)?;
    // Com a transação aberta ninguém mais grava: a cópia é do estado que vai mudar.
    let t = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if esquema(&t)? != simulado {
        return Err(ErroGravacao::EsquemaMudou);
    }
    let pasta = alvo.copias.join(format!(
        "{}-{}",
        Utc::now().format("%Y%m%d-%H%M%S"),
        &hex::encode(Sha256::digest(&p.chave))[..8]
    ));
    fs::create_dir_all(&pasta)?;
    let destino = pasta.join(banco.file_name().unwrap_or_default());
    // Pelo próprio SQLite: no Linux, abrir e fechar o arquivo por fora soltaria a trava acima.
    let leitura = Connection::open_with_flags(banco, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    leitura.backup("main", &destino, None::<fn(rusqlite::backup::Progress)>)?;
    // Com escrita: o Windows recusa descarregar no disco um arquivo aberto só para leitura.
    OpenOptions::new().write(true).open(&destino)?.sync_all()?;
    rodar(&t, instrucoes, e, p)?;
    t.commit().map_err(|e| match e.sqlite_error_code() {
        // Estes o SQLite recusa antes de escrever.
        Some(ErrorCode::DatabaseBusy | ErrorCode::ConstraintViolation) => e.into(),
        _ => ErroGravacao::ResultadoDesconhecido(p.chave.clone()),
    })?;
    Ok(pasta.display().to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::foto::DiffTabela;

    fn campos() -> BTreeMap<String, TipoCampo> {
        let mut m = BTreeMap::new();
        m.insert("id".to_string(), TipoCampo::Inteiro);
        m.insert("nome".to_string(), TipoCampo::Texto);
        m
    }

    fn escrita_sql() -> Escrita {
        Escrita {
            recurso: "pedido".into(),
            campos: campos(),
            caminho: Caminho::SqlIgual {
                instrucoes: vec![Instrucao {
                    sql: "INSERT INTO pedidos (id, nome) VALUES (:id, :nome)".into(),
                    linhas: 1,
                }],
            },
            fato: "fato-1".into(),
            versoes_programa: BTreeSet::from(["1.0".into()]),
            salvaguarda: Salvaguarda::CopiaAntes,
            efeito: vec![Efeito {
                tabela: "pedidos".into(),
                criadas: 1,
                alteradas: 0,
                apagadas: 0,
            }],
        }
    }

    fn diff_sql() -> Diff {
        let mut tabelas = BTreeMap::new();
        tabelas.insert(
            "pedidos".into(),
            DiffTabela {
                mudancas: vec![MudancaLinha::Criada {
                    chave: "1".into(),
                    valores: BTreeMap::new(),
                }],
                sem_chave: false,
            },
        );
        Diff {
            tabelas,
            indecisas: BTreeMap::new(),
            arquivos: vec![],
            sem_mudanca: 0,
        }
    }

    fn pedido() -> Pedido {
        let mut valores = BTreeMap::new();
        valores.insert("id".into(), "1".into());
        valores.insert("nome".into(), "Ana".into());
        Pedido {
            recurso: "pedido".into(),
            valores,
            chave: "chave-1".into(),
        }
    }

    fn alvo_com_banco(dir: &tempfile::TempDir) -> (Alvo, PathBuf) {
        let banco = dir.path().join("app.db");
        let conn = Connection::open(&banco).unwrap();
        conn.execute_batch("CREATE TABLE pedidos (id INTEGER PRIMARY KEY, nome TEXT)")
            .unwrap();
        drop(conn);
        let alvo = Alvo {
            pasta: dir.path().to_path_buf(),
            banco: Some(banco.clone()),
            teto: 1 << 20,
            copias: dir.path().join("copias"),
        };
        (alvo, banco)
    }

    #[test]
    fn campo_que_a_escrita_nao_usa_e_recusado() {
        let mut e = escrita_sql();
        e.caminho = Caminho::SqlIgual {
            instrucoes: vec![Instrucao {
                sql: "INSERT INTO pedidos (id, nome) VALUES (:id, 'fixo :nome')".into(),
                linhas: 1,
            }],
        };
        let diffs = BTreeMap::from([("fato-1".to_string(), diff_sql())]);
        assert!(matches!(conferir(&e, &diffs), Err(ErroGravacao::Campos(_))));
        assert!(conferir(&escrita_sql(), &diffs).is_ok());

        e.salvaguarda = Salvaguarda::PastaDeImportacao;
        for (conteudo, falta) in [("{{id}};{nome}", true), ("{{{id}}};{nome}", false)] {
            e.caminho = Caminho::ArquivoDeTroca {
                pasta: "entrada".into(),
                nome: "PED.TXT".into(),
                conteudo: conteudo.into(),
                codificacao: Default::default(),
            };
            let achado = conferir(&e, &diffs);
            assert_eq!(matches!(achado, Err(ErroGravacao::Campos(_))), falta);
        }
    }

    #[test]
    fn sql_permitido_e_proibido() {
        let c = campos();
        assert!(conferir_sql("INSERT INTO t (id) VALUES (:id)", &c).is_ok());
        assert!(conferir_sql("UPDATE t SET nome = :nome WHERE id = :id", &c).is_ok());
        assert!(conferir_sql("DELETE FROM t WHERE id = :id", &c).is_ok());
        assert!(conferir_sql("SELECT * FROM t", &c).is_err());
        assert!(conferir_sql(
            "INSERT INTO t VALUES (:id); DELETE FROM t WHERE id = :id",
            &c
        )
        .is_err());
        assert!(conferir_sql("UPDATE t SET nome = :nome", &c).is_err());
        assert!(conferir_sql("DELETE FROM t", &c).is_err());
        assert!(conferir_sql("INSERT INTO t VALUES (:inexistente)", &c).is_err());
        assert!(conferir_sql("PRAGMA journal_mode = WAL", &c).is_err());
        assert!(conferir_sql("INSERT INTO t VALUES (:id) -- comentário", &c).is_err());
        assert!(conferir_sql("CREATE TABLE t (id INTEGER)", &c).is_err());
    }

    #[test]
    fn conferir_exige_fato_e_efeito() {
        let mut diffs = BTreeMap::new();
        diffs.insert("fato-1".into(), diff_sql());
        let e = escrita_sql();
        assert!(conferir(&e, &diffs).is_ok());
        let mut e2 = escrita_sql();
        e2.fato = "fato-inexistente".into();
        assert!(matches!(
            conferir(&e2, &diffs),
            Err(ErroGravacao::FatoDesconhecido(_))
        ));
        let mut e3 = escrita_sql();
        e3.efeito[0].criadas = 2;
        assert!(matches!(
            conferir(&e3, &diffs),
            Err(ErroGravacao::EfeitoDivergente(_))
        ));
    }

    #[test]
    fn renderizar_nome_e_conteudo() {
        let mut v = BTreeMap::new();
        v.insert("id".into(), "42".into());
        assert_eq!(renderizar("PED_{id}.TXT", &v, true).unwrap(), "PED_42.TXT");
        assert!(renderizar("PED_{id}.TXT", &BTreeMap::new(), true).is_err());
        let mut v2 = BTreeMap::new();
        v2.insert("id".into(), "../42".into());
        assert!(renderizar("PED_{id}.TXT", &v2, true).is_err());
        let mut v3 = BTreeMap::new();
        v3.insert("id".into(), "CON".into());
        assert!(renderizar("{id}.TXT", &v3, true).is_err());
        let mut v4 = BTreeMap::new();
        v4.insert("nome".into(), "Ana\nMaria".into());
        assert!(renderizar("Ola {nome}", &v4, false).is_err());
        assert_eq!(renderizar("{{id}} {id}", &v, false).unwrap(), "{id} 42");
    }

    #[test]
    fn simulacao_nao_toca_original() {
        let dir = tempfile::tempdir().unwrap();
        let (alvo, banco) = alvo_com_banco(&dir);
        let antes = fs::read(&banco).unwrap();
        let plano = simular(&escrita_sql(), &pedido(), &alvo, "1.0").unwrap();
        assert!(!plano.passos.is_empty());
        assert_eq!(fs::read(&banco).unwrap(), antes);
    }

    #[test]
    fn versao_desconhecida() {
        let dir = tempfile::tempdir().unwrap();
        let (alvo, _) = alvo_com_banco(&dir);
        assert!(matches!(
            simular(&escrita_sql(), &pedido(), &alvo, "9.9"),
            Err(ErroGravacao::VersaoDesconhecida(_))
        ));
    }

    #[test]
    fn numero_de_linhas_diferente_desfaz() {
        let dir = tempfile::tempdir().unwrap();
        let (alvo, banco) = alvo_com_banco(&dir);
        let mut e = escrita_sql();
        if let Caminho::SqlIgual { instrucoes } = &mut e.caminho {
            instrucoes[0].linhas = 2;
        }
        let diario = Diario::abrir(dir.path().join("diario.jsonl")).unwrap();
        let r = simular(&e, &pedido(), &alvo, "1.0");
        assert!(matches!(r, Err(ErroGravacao::LinhasDivergentes { .. })));
        assert!(gravar(&e, &pedido(), &alvo, "1.0", &diario, "x").is_err());
        let conn = Connection::open(&banco).unwrap();
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM pedidos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn repeticao_da_chave_nao_grava_de_novo() {
        let dir = tempfile::tempdir().unwrap();
        let (alvo, banco) = alvo_com_banco(&dir);
        let diario = Diario::abrir(dir.path().join("diario.jsonl")).unwrap();
        let plano = simular(&escrita_sql(), &pedido(), &alvo, "1.0").unwrap();
        let r1 = gravar(
            &escrita_sql(),
            &pedido(),
            &alvo,
            "1.0",
            &diario,
            &plano.impressao,
        )
        .unwrap();
        assert!(!r1.repetida);
        let r2 = gravar(
            &escrita_sql(),
            &pedido(),
            &alvo,
            "1.0",
            &diario,
            &plano.impressao,
        )
        .unwrap();
        assert!(r2.repetida);
        let conn = Connection::open(&banco).unwrap();
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM pedidos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn tentando_orfao_da_resultado_desconhecido() {
        let dir = tempfile::tempdir().unwrap();
        let (alvo, _) = alvo_com_banco(&dir);
        let plano = simular(&escrita_sql(), &pedido(), &alvo, "1.0").unwrap();
        let diario = Diario::abrir(dir.path().join("diario.jsonl")).unwrap();
        diario
            .registrar(&Linha {
                chave: "chave-1".into(),
                recurso: "pedido".into(),
                impressao: plano.impressao.clone(),
                estado: Estado::Tentando,
                em: String::new(),
                copia: None,
            })
            .unwrap();
        let r = gravar(
            &escrita_sql(),
            &pedido(),
            &alvo,
            "1.0",
            &diario,
            &plano.impressao,
        );
        assert!(matches!(r, Err(ErroGravacao::ResultadoDesconhecido(_))));
    }

    #[test]
    fn impressao_diferente_da_mudou() {
        let dir = tempfile::tempdir().unwrap();
        let (alvo, _) = alvo_com_banco(&dir);
        let diario = Diario::abrir(dir.path().join("diario.jsonl")).unwrap();
        let r = gravar(
            &escrita_sql(),
            &pedido(),
            &alvo,
            "1.0",
            &diario,
            "impressao-errada",
        );
        assert!(matches!(r, Err(ErroGravacao::Mudou)));
    }

    #[test]
    fn arquivo_existente_nao_e_sobrescrito() {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path().join("import");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join("PED_1.TXT"), "antigo").unwrap();
        let mut campos = BTreeMap::new();
        campos.insert("id".into(), TipoCampo::Inteiro);
        let e = Escrita {
            recurso: "pedido".into(),
            campos,
            caminho: Caminho::ArquivoDeTroca {
                pasta: "import".into(),
                nome: "PED_{id}.TXT".into(),
                conteudo: "id={id}".into(),
                codificacao: "utf-8".into(),
            },
            fato: "fato-arq".into(),
            versoes_programa: BTreeSet::from(["1.0".into()]),
            salvaguarda: Salvaguarda::PastaDeImportacao,
            efeito: vec![],
        };
        let mut valores = BTreeMap::new();
        valores.insert("id".into(), "1".into());
        let p = Pedido {
            recurso: "pedido".into(),
            valores,
            chave: "arq-1".into(),
        };
        let alvo = Alvo {
            pasta: dir.path().to_path_buf(),
            banco: None,
            teto: 1 << 20,
            copias: dir.path().join("copias"),
        };
        let r = simular(&e, &p, &alvo, "1.0");
        assert!(matches!(r, Err(ErroGravacao::JaExiste(_))));
        assert_eq!(
            fs::read_to_string(pasta.join("PED_1.TXT")).unwrap(),
            "antigo"
        );
    }

    #[test]
    fn valor_com_quebra_de_linha_recusado() {
        let mut v = BTreeMap::new();
        v.insert("nome".into(), "Ana\nMaria".into());
        assert!(renderizar("Ola {nome}", &v, false).is_err());
    }
}
