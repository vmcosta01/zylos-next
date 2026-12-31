use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verbo {
    Select,
    Insert,
    Update,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comando {
    pub arquivo: String,
    pub posicao: u64,
    pub verbo: Verbo,
    pub tabelas: Vec<String>,
    pub trecho: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limites {
    pub arquivos: usize,
    pub bytes_por_arquivo: u64,
    pub bytes_total: u64,
    pub prazo: Duration,
    pub por_tabela: usize,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            arquivos: 2000,
            bytes_por_arquivo: 128 * 1024 * 1024,
            bytes_total: 1024 * 1024 * 1024,
            prazo: Duration::from_secs(60),
            por_tabela: 20,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Busca {
    pub comandos: Vec<Comando>,
    pub nao_lidos: Vec<String>,
    pub completo: bool,
}

impl Busca {
    pub fn da_tabela(&self, t: &str) -> Vec<&Comando> {
        self.comandos
            .iter()
            .filter(|c| c.tabelas.iter().any(|x| x.eq_ignore_ascii_case(t)))
            .collect()
    }
}

const EXTENSOES: &[&str] = &[
    "exe", "dll", "ocx", "bpl", "jar", "sql", "ini", "xml", "config", "py", "pl", "vbs", "js",
    "php", "prg", "fxp", "app", "frx", "dfm", "qrp", "rpt",
];

const MAX_CADEIA: usize = 64 * 1024;
const MIN_CADEIA: usize = 8;
const MAX_TRECHO: usize = 300;
const MAX_NAO_LIDOS: usize = 50;

pub fn procurar(raiz: &Path, tabelas: &[String], l: &Limites) -> io::Result<Busca> {
    let inicio = Instant::now();
    let mut arquivos: Vec<PathBuf> = Vec::new();
    // Ordem estável: percorre a árvore e ordena por caminho relativo.
    let mut pastas_fechadas = 0usize;
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(dir) = pilha.pop() {
        let mut entradas: Vec<_> = match std::fs::read_dir(&dir) {
            Ok(it) => it.filter_map(Result::ok).collect(),
            Err(e) if dir == raiz => return Err(e),
            Err(_) => {
                pastas_fechadas += 1;
                continue;
            }
        };
        entradas.sort_by_key(|e| e.path());
        for entrada in entradas {
            let Ok(ft) = entrada.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue; // sem seguir link
            }
            let caminho = entrada.path();
            if ft.is_dir() {
                pilha.push(caminho);
            } else if ft.is_file()
                && aceita(&caminho, entrada.metadata().map_or(u64::MAX, |m| m.len()))
            {
                arquivos.push(caminho);
            }
        }
    }
    arquivos.sort();

    let mut busca = Busca {
        comandos: Vec::new(),
        nao_lidos: Vec::new(),
        completo: true,
    };
    let mut vistos: HashSet<(String, Verbo, String)> = HashSet::new();
    let mut por_tabela: HashMap<String, Vec<Verbo>> = HashMap::new();
    let mut bytes_total: u64 = 0;
    let mut lidos: usize = 0;

    if pastas_fechadas > 0 {
        busca.completo = false;
        nao_lido(
            &mut busca,
            ".",
            &format!("{pastas_fechadas} pasta(s) sem permissão"),
        );
    }
    for caminho in arquivos {
        let rel = caminho
            .strip_prefix(raiz)
            .unwrap_or(&caminho)
            .to_string_lossy()
            .replace('\\', "/");
        if lidos >= l.arquivos {
            busca.completo = false;
            break;
        }
        if inicio.elapsed() >= l.prazo {
            busca.completo = false;
            break;
        }
        let Ok(meta) = std::fs::metadata(&caminho) else {
            busca.completo = false;
            nao_lido(&mut busca, &rel, "sem metadados");
            continue;
        };
        let tamanho = meta.len();
        if caminho
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("jar"))
        {
            busca.completo = false;
            nao_lido(&mut busca, &rel, "comprimido");
            continue;
        }
        if tamanho > l.bytes_por_arquivo {
            busca.completo = false;
            nao_lido(&mut busca, &rel, "grande demais");
            continue;
        }
        if bytes_total.saturating_add(tamanho) > l.bytes_total {
            busca.completo = false;
            nao_lido(&mut busca, &rel, "total estourado");
            continue;
        }
        let Ok(mut arq) = File::open(&caminho) else {
            busca.completo = false;
            nao_lido(&mut busca, &rel, "sem abrir");
            continue;
        };
        let mut buffer = Vec::with_capacity(tamanho as usize);
        // O arquivo pode ter crescido desde o `metadata`: o teto vale na leitura.
        if arq
            .by_ref()
            .take(l.bytes_por_arquivo)
            .read_to_end(&mut buffer)
            .is_err()
        {
            busca.completo = false;
            nao_lido(&mut busca, &rel, "falha na leitura");
            continue;
        }
        lidos += 1;
        bytes_total = bytes_total.saturating_add(buffer.len() as u64);
        for (posicao, verbo, tabelas, trecho) in extrair(&buffer, tabelas) {
            if !vistos.insert((rel.clone(), verbo, trecho.clone())) {
                continue;
            }
            // Guarda até `por_tabela`, mas sempre o primeiro de cada verbo.
            let vaga = tabelas.iter().any(|t| {
                por_tabela
                    .get(t)
                    .is_none_or(|v| v.len() < l.por_tabela || !v.contains(&verbo))
            });
            if !vaga {
                busca.completo = false;
                continue;
            }
            for t in &tabelas {
                por_tabela.entry(t.clone()).or_default().push(verbo);
            }
            busca.comandos.push(Comando {
                arquivo: rel.clone(),
                posicao,
                verbo,
                tabelas,
                trecho,
            });
        }
    }
    Ok(busca)
}

fn nao_lido(busca: &mut Busca, rel: &str, motivo: &str) {
    if busca.nao_lidos.len() < MAX_NAO_LIDOS {
        busca.nao_lidos.push(format!("{}: {}", rel, motivo));
    }
}

fn aceita(caminho: &Path, tamanho: u64) -> bool {
    match caminho.extension().and_then(|e| e.to_str()) {
        Some(ext) => EXTENSOES.iter().any(|e| e.eq_ignore_ascii_case(ext)),
        None => tamanho <= 1024 * 1024,
    }
}

/// (posição em bytes, verbo, tabelas, trecho)
type Achado = (u64, Verbo, Vec<String>, String);

/// Junta as cadeias imprimíveis em Latin-1 (que cobre ASCII) e em UTF-16 LE, nos dois
/// alinhamentos, e analisa cada uma.
fn extrair(dados: &[u8], tabelas: &[String]) -> Vec<Achado> {
    let mut achados = Vec::new();
    // (primeiro byte, bytes por caractere)
    for (desloc, passo) in [(0usize, 1usize), (0, 2), (1, 2)] {
        let mut cadeia = String::new();
        let mut inicio = desloc;
        let mut i = desloc;
        loop {
            let c = match dados.get(i..i + passo) {
                Some([b]) => imprimivel(u32::from(*b)),
                Some([a, b]) => imprimivel(u32::from(u16::from_le_bytes([*a, *b]))),
                _ => None,
            };
            let acabou = i + passo > dados.len();
            if let Some(c) = c {
                if cadeia.is_empty() {
                    inicio = i;
                }
                cadeia.push(c);
            }
            if c.is_none() || cadeia.len() >= MAX_CADEIA {
                if cadeia.len() >= MIN_CADEIA {
                    analisar(&cadeia, inicio, passo, tabelas, &mut achados);
                }
                cadeia.clear();
            }
            if acabou {
                break;
            }
            i += passo;
        }
    }
    achados.sort_by_key(|a| a.0);
    achados
}

fn imprimivel(c: u32) -> Option<char> {
    matches!(c, 0x09 | 0x0a | 0x0d | 0x20..=0x7e | 0xa0..=0xff)
        .then(|| char::from_u32(c))
        .flatten()
}

fn verbo_de(p: &str) -> Option<Verbo> {
    [
        ("SELECT", Verbo::Select),
        ("INSERT", Verbo::Insert),
        ("UPDATE", Verbo::Update),
        ("DELETE", Verbo::Delete),
    ]
    .into_iter()
    .find(|(n, _)| n.eq_ignore_ascii_case(p))
    .map(|(_, v)| v)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Peca {
    /// Palavra solta ou nome citado, com o começo em caracteres.
    Nome {
        texto: String,
        citado: bool,
    },
    Sinal(char),
}

/// Peças com a posição do primeiro caractere. Texto entre aspas simples é valor: some.
fn pecas(t: &[char]) -> Vec<(usize, Peca)> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let (inicio, c) = (i, t[i]);
        i += 1;
        let fecha = match c {
            '[' => ']',
            '"' | '`' | '\'' => c,
            _ if c.is_alphanumeric() || matches!(c, '_' | '$' | '#') => {
                while i < t.len() && (t[i].is_alphanumeric() || matches!(t[i], '_' | '$' | '#')) {
                    i += 1;
                }
                let texto = t[inicio..i].iter().collect();
                v.push((
                    inicio,
                    Peca::Nome {
                        texto,
                        citado: false,
                    },
                ));
                continue;
            }
            _ if c.is_whitespace() => continue,
            _ => {
                v.push((inicio, Peca::Sinal(c)));
                continue;
            }
        };
        let fim = t[i..].iter().position(|x| *x == fecha).map(|p| i + p);
        let ate = fim.unwrap_or(t.len());
        if c == '\'' {
            v.push((inicio, Peca::Sinal('?')));
        } else {
            let texto = t[i..ate].iter().collect();
            v.push((
                inicio,
                Peca::Nome {
                    texto,
                    citado: true,
                },
            ));
        }
        i = ate + 1;
    }
    v
}

/// Lê `x`, `dono.x` ou `banco..x` a partir de `i`; devolve a tabela e onde o nome acaba.
fn tabela_em(p: &[(usize, Peca)], mut i: usize, tabelas: &[String]) -> (Option<String>, usize) {
    let mut nome = None;
    while let Some((_, Peca::Nome { texto, .. })) = p.get(i) {
        nome = Some(texto.as_str());
        i += 1;
        if !matches!(p.get(i), Some((_, Peca::Sinal('.')))) {
            break;
        }
        while matches!(p.get(i), Some((_, Peca::Sinal('.')))) {
            i += 1;
        }
    }
    let achada = nome.and_then(|n| {
        tabelas
            .iter()
            .find(|t| t.rsplit('.').next().unwrap_or(t).eq_ignore_ascii_case(n))
            .cloned()
    });
    (achada, i)
}

/// Acha os comandos de uma cadeia. Só conta tabela depois de FROM, JOIN, INTO, UPDATE ou de
/// vírgula na lista do FROM: um rótulo "Clientes" não prova nada.
fn analisar(
    texto: &str,
    inicio: usize,
    passo: usize,
    tabelas: &[String],
    achados: &mut Vec<Achado>,
) {
    let letras: Vec<char> = texto.chars().collect();
    let p = pecas(&letras);
    let palavra = |i: usize| match p.get(i) {
        Some((
            _,
            Peca::Nome {
                texto,
                citado: false,
            },
        )) => texto.as_str(),
        _ => "",
    };
    let e = |i: usize, w: &str| palavra(i).eq_ignore_ascii_case(w);
    let mut i = 0;
    while i < p.len() {
        // O comando começa num verbo com a forma certa.
        let verbo = verbo_de(palavra(i)).filter(|v| match v {
            Verbo::Insert => e(i + 1, "INTO"),
            Verbo::Delete => e(i + 1, "FROM"),
            Verbo::Update => {
                let (_, fim) = tabela_em(&p, i + 1, tabelas);
                // `UPDATE x SET` e `UPDATE x apelido SET`
                e(fim, "SET") || e(fim + 1, "SET")
            }
            Verbo::Select => true,
        });
        let Some(verbo) = verbo else {
            i += 1;
            continue;
        };
        let comeco = i;
        let mut achadas: Vec<String> = Vec::new();
        let mut na_lista = false;
        // Dentro de parênteses um SELECT é subconsulta e conta no comando de fora.
        let mut fundo = 0i32;
        let mut j = i;
        while j < p.len() {
            if j > comeco && fundo <= 0 {
                let outro = verbo_de(palavra(j));
                let continua = verbo == Verbo::Insert && outro == Some(Verbo::Select);
                let uniao = e(j.wrapping_sub(1), "UNION") || e(j.wrapping_sub(1), "ALL");
                if (outro.is_some() && !continua && !uniao) || matches!(p[j].1, Peca::Sinal(';')) {
                    break;
                }
            }
            let mut alvo = None;
            match &p[j].1 {
                Peca::Sinal('(') => fundo += 1,
                Peca::Sinal(')') => fundo -= 1,
                Peca::Sinal(',') if na_lista => alvo = Some(j + 1),
                Peca::Nome {
                    texto,
                    citado: false,
                } => {
                    let w = texto.to_ascii_uppercase();
                    match w.as_str() {
                        "FROM" | "JOIN" => {
                            na_lista = true;
                            alvo = Some(j + 1);
                        }
                        "INTO" => alvo = Some(j + 1),
                        "UPDATE" if j == comeco => alvo = Some(j + 1),
                        "WHERE" | "SET" | "VALUES" | "ON" | "GROUP" | "ORDER" | "HAVING"
                        | "UNION" | "SELECT" => na_lista = false,
                        _ => {}
                    }
                }
                _ => {}
            }
            if let Some(a) = alvo {
                if let (Some(t), _) = tabela_em(&p, a, tabelas) {
                    if !achadas.contains(&t) {
                        achadas.push(t);
                    }
                }
            }
            j += 1;
        }
        if !achadas.is_empty() {
            let (de, ate) = (p[comeco].0, p.get(j).map_or(letras.len(), |x| x.0));
            // Latin-1 e UTF-16: cada caractere tem sempre `passo` bytes.
            let posicao = (inicio + de * passo) as u64;
            achados.push((posicao, verbo, achadas, trecho(&letras[de..ate])));
        }
        i = j.max(comeco + 1);
    }
}

/// Até 300 caracteres, espaços juntos, textos entre aspas simples trocados por '?'.
fn trecho(letras: &[char]) -> String {
    let mut s = String::new();
    let mut em_aspas = false;
    for c in letras {
        match c {
            '\'' => {
                em_aspas = !em_aspas;
                if em_aspas {
                    s.push_str("'?'");
                }
            }
            _ if em_aspas => {}
            c if c.is_whitespace() => {
                if !s.ends_with(' ') {
                    s.push(' ');
                }
            }
            c => s.push(*c),
        }
    }
    s.trim().chars().take(MAX_TRECHO).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn limites() -> Limites {
        Limites::default()
    }

    fn tabelas() -> Vec<String> {
        vec!["Clientes".to_string(), "Pedidos".to_string()]
    }

    fn temp_dir(nome: &str) -> PathBuf {
        let prefixo = format!("zylos-ponte-{nome}-");
        tempfile::Builder::new()
            .prefix(&prefixo)
            .tempdir()
            .unwrap()
            .keep()
    }

    #[test]
    fn ascii_dentro_de_binario() {
        let dir = temp_dir("ascii");
        fs::write(
            dir.join("app.exe"),
            b"lixo\x00SELECT * FROM Clientes WHERE id = 1\x00mais",
        )
        .unwrap();
        let busca = procurar(&dir, &tabelas(), &limites()).unwrap();
        assert_eq!(busca.comandos.len(), 1);
        assert_eq!(busca.comandos[0].verbo, Verbo::Select);
        assert_eq!(busca.comandos[0].tabelas, vec!["Clientes".to_string()]);
        assert!(busca.completo);
    }

    #[test]
    fn utf16_dentro_de_binario() {
        let dir = temp_dir("utf16");
        let sql = "SELECT * FROM Clientes WHERE id = 1";
        let mut bytes = vec![0u8; 4];
        for c in sql.chars() {
            bytes.extend_from_slice(&(c as u16).to_le_bytes());
        }
        bytes.extend_from_slice(b"\x00\x00");
        fs::write(dir.join("app.exe"), bytes).unwrap();
        let busca = procurar(&dir, &tabelas(), &limites()).unwrap();
        assert_eq!(busca.comandos.len(), 1);
        assert_eq!(busca.comandos[0].verbo, Verbo::Select);
    }

    #[test]
    fn rotulo_solto_nao_conta() {
        let dir = temp_dir("rotulo");
        fs::write(
            dir.join("app.exe"),
            b"Clientes\x00SELECT * FROM Pedidos\x00",
        )
        .unwrap();
        let busca = procurar(&dir, &tabelas(), &limites()).unwrap();
        assert_eq!(busca.comandos.len(), 1);
        assert_eq!(busca.comandos[0].tabelas, vec!["Pedidos".to_string()]);
    }

    #[test]
    fn join_com_colchetes_e_dono() {
        let dir = temp_dir("join");
        fs::write(
            dir.join("app.exe"),
            b"SELECT * FROM [dbo].[Clientes] c JOIN Pedidos p ON p.id = c.id\x00",
        )
        .unwrap();
        let busca = procurar(&dir, &tabelas(), &limites()).unwrap();
        assert_eq!(busca.comandos.len(), 1);
        assert_eq!(
            busca.comandos[0].tabelas,
            vec!["Clientes".to_string(), "Pedidos".to_string()]
        );
    }

    #[test]
    fn valor_pessoal_sai_do_trecho() {
        let dir = temp_dir("pessoal");
        fs::write(
            dir.join("app.exe"),
            b"INSERT INTO Clientes (nome) VALUES ('Maria Silva')\x00",
        )
        .unwrap();
        let busca = procurar(&dir, &tabelas(), &limites()).unwrap();
        assert_eq!(busca.comandos.len(), 1);
        assert!(!busca.comandos[0].trecho.contains("Maria"));
        assert!(busca.comandos[0].trecho.contains('?'));
    }

    #[test]
    fn limite_por_tabela_da_incompleto() {
        let dir = temp_dir("limite");
        let mut dados = Vec::new();
        for coluna in ["id", "nome", "cidade"] {
            dados.extend_from_slice(format!("SELECT {coluna} FROM Clientes\0").as_bytes());
        }
        fs::write(dir.join("app.exe"), dados).unwrap();
        let mut l = limites();
        l.por_tabela = 1;
        let busca = procurar(&dir, &tabelas(), &l).unwrap();
        assert!(!busca.completo);
        assert_eq!(busca.comandos.len(), 1);
    }

    #[test]
    fn jar_e_comprimido() {
        let dir = temp_dir("jar");
        fs::write(dir.join("app.jar"), b"PK\x03\x04lixo").unwrap();
        let busca = procurar(&dir, &tabelas(), &limites()).unwrap();
        assert!(busca.nao_lidos.iter().any(|n| n.contains("comprimido")));
    }

    #[test]
    fn da_tabela() {
        let dir = temp_dir("databela");
        fs::write(
            dir.join("app.exe"),
            b"SELECT * FROM Clientes\x00SELECT * FROM Pedidos\x00",
        )
        .unwrap();
        let busca = procurar(&dir, &tabelas(), &limites()).unwrap();
        assert_eq!(busca.da_tabela("clientes").len(), 1);
        assert_eq!(busca.da_tabela("Pedidos").len(), 1);
    }

    #[test]
    fn subconsulta_uniao_e_comandos_seguidos() {
        let t = tabelas();
        let a = extrair(
            b"SELECT * FROM Clientes WHERE id IN (SELECT cli FROM Pedidos) UNION SELECT 1 FROM Pedidos; DELETE FROM Pedidos WHERE id=1",
            &t,
        );
        assert_eq!(a.len(), 2, "{a:?}");
        assert_eq!(a[0].2, ["Clientes", "Pedidos"]);
        assert_eq!((a[1].1, a[1].0), (Verbo::Delete, 90));
        // Sem a forma do comando, a palavra não prova nada.
        assert!(extrair(b"Update Clientes agora! Delete the Clientes list", &t).is_empty());
    }
}
