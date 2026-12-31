//! Testes de integração baseados em "telas gravadas" (golden files) para a CLI do zylos.
//! Compara a saída normalizada do binário contra SVGs e textos de referência.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use regex::Regex;
use sha2::{Digest, Sha256};

// ============================================================================
// Configuração e Estruturas
// ============================================================================

const TIMEOUT_SECS: u64 = 30;
const GOLDENS_DIR: &str = "tests/telas/goldens";
const LOCK_FILE: &str = "tests/telas/goldens.lock";

struct Cenario {
    nome: &'static str,
    args: &'static [&'static str],
    preparar: fn(&Path),
    codigo: i32,
}

// ============================================================================
// Funções de Preparação de Cenários
// ============================================================================

fn noop(_: &Path) {}

fn preparar_ganchos_pendente(base: &Path) {
    let proj = base.join("proj");
    fs::create_dir_all(proj.join(".zylos")).expect("falha ao criar dir do projeto");
    let toml = r#"[[gancho]]
nome = "fmt"
evento = "depois_ferramenta"
tipo = "comando"
comando = "cargo fmt"
"#;
    fs::write(proj.join(".zylos/ganchos.toml"), toml).expect("falha ao escrever ganchos.toml");
}

fn preparar_config_valida(base: &Path) {
    let conteudo = r#"{"chave": "valor", "num": 42}"#;
    fs::write(base.join("config.json"), conteudo).expect("falha ao escrever config valida");
}

fn preparar_config_invalida(base: &Path) {
    fs::write(base.join("config.json"), "isso nao eh json valido {{{")
        .expect("falha ao escrever config invalida");
}

// ============================================================================
// Definição dos Cenários
// ============================================================================

const CENARIOS: &[Cenario] = &[
    Cenario {
        nome: "ajuda",
        args: &["--help"],
        preparar: noop,
        codigo: 0,
    },
    Cenario {
        nome: "ganchos-ajuda",
        args: &["ganchos", "--help"],
        preparar: noop,
        codigo: 0,
    },
    Cenario {
        nome: "servico-ajuda",
        args: &["servico", "--help"],
        preparar: noop,
        codigo: 0,
    },
    Cenario {
        nome: "crawl-ajuda",
        args: &["crawl", "--help"],
        preparar: noop,
        codigo: 0,
    },
    Cenario {
        nome: "custo-ajuda",
        args: &["custo", "--help"],
        preparar: noop,
        codigo: 0,
    },
    Cenario {
        nome: "ganchos-vazio",
        args: &["ganchos"],
        preparar: noop,
        codigo: 0,
    },
    Cenario {
        nome: "ganchos-pendente",
        args: &["ganchos", "--projeto"], // o caminho será injetado dinamicamente no teste
        preparar: preparar_ganchos_pendente,
        codigo: 0,
    },
    Cenario {
        nome: "config-valida",
        args: &["config", "validate"], // caminho injetado
        preparar: preparar_config_valida,
        codigo: 0,
    },
    Cenario {
        nome: "config-invalida",
        args: &["config", "validate"], // caminho injetado
        preparar: preparar_config_invalida,
        codigo: 1,
    },
    Cenario {
        nome: "comando-inexistente",
        args: &["xyz-nao-existe"],
        preparar: noop,
        codigo: 2,
    },
    Cenario {
        nome: "status-sem-gateway",
        args: &["status", "--gateway-url", "http://127.0.0.1:9"],
        preparar: noop,
        codigo: 1,
    },
];

// ============================================================================
// Normalização
// ============================================================================

fn normalizar(texto: &str, tmp: &Path) -> String {
    let mut s = texto.to_string();

    // 1. Normaliza quebras de linha
    s = s.replace("\r\n", "\n");

    // 2. Caminho do tempdir (Windows \\?\ e barras invertidas, Unix normal)
    let tmp_str = tmp.to_string_lossy().to_string();
    if !tmp_str.is_empty() {
        // Tenta substituir a forma canônica e variações comuns
        let mut variantes = vec![
            tmp_str.clone(),
            tmp_str.replace("\\\\?\\", ""),
            tmp_str.replace('\\', "/"),
            tmp_str.replace('/', "\\"),
        ];
        // No Windows o TEMP do runner vem no nome curto (RUNNER~1) e o programa mostra o nome
        // longo: compara também com o caminho canônico.
        if let Ok(c) = std::fs::canonicalize(tmp) {
            let c = c.to_string_lossy().to_string();
            let sem_prefixo = c.replace("\\\\?\\", "");
            variantes.push(sem_prefixo.replace('\\', "/"));
            variantes.push(sem_prefixo);
            variantes.push(c);
        }
        // Os mais longos primeiro, para um prefixo não cortar outro.
        variantes.sort_by_key(|v| std::cmp::Reverse(v.len()));
        for v in variantes.iter() {
            if !v.is_empty() {
                s = s.replace(v.as_str(), "<TMP>");
            }
        }
        // Caminhos dentro do tempdir com barra invertida (Windows) viram barra normal.
        let re_tmp = Regex::new(r#"<TMP>[^\s`'"]*"#).unwrap();
        s = re_tmp
            .replace_all(&s, |c: &regex::Captures| c[0].replace('\\', "/"))
            .to_string();
    }

    // 3. Portas localhost (antes das versões, senão "127.0.0" vira versão)
    let re_port = Regex::new(r"127\.0\.0\.1:\d+").unwrap();
    s = re_port.replace_all(&s, "<LOCALHOST>").to_string();

    // 3b. Versões semânticas: #.#.#
    let re_ver = Regex::new(r"\d+\.\d+\.\d+(-[\w.]+)?").unwrap();
    s = re_ver.replace_all(&s, "#.#.#").to_string();

    // 4. Durações: #s
    let re_dur1 = Regex::new(r"\d+(\.\d+)?\s?(ms|s)\b").unwrap();
    s = re_dur1.replace_all(&s, "#s").to_string();
    let re_dur2 = Regex::new(r"\d+m\d+s").unwrap();
    s = re_dur2.replace_all(&s, "#s").to_string();

    // 5. Devolve o localhost com a porta mascarada
    s = s.replace("<LOCALHOST>", "127.0.0.1:#");

    // 6. UUIDs e hex longos
    let re_id = Regex::new(r"[0-9a-fA-F]{12,}").unwrap();
    s = re_id.replace_all(&s, "<ID>").to_string();

    // 7. Datas ISO
    let re_data =
        Regex::new(r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}([.\d]+)?(Z|[+-]\d{2}:?\d{2})?")
            .unwrap();
    s = re_data.replace_all(&s, "<DATA>").to_string();

    // 8. Conexão recusada: vale o código do sistema, porque o texto muda com o idioma (173)
    let re_conn = Regex::new(r"(?m)(: |^)[^\n:]+ \(os error (?:111|61|10061)\)").unwrap();
    s = re_conn
        .replace_all(&s, "${1}<CONEXÃO RECUSADA> (<CONEXÃO RECUSADA>)")
        .to_string();
    let re_conn = Regex::new(r"(?i)(Connection refused|No connection could be made because the target machine actively refused it\.?|os error \d+)").unwrap();
    s = re_conn.replace_all(&s, "<CONEXÃO RECUSADA>").to_string();

    // 9. Remove .exe do nome do binário
    s = s.replace("zylos-cli.exe", "zylos-cli");

    // 10. Espaços no fim da linha
    let linhas: Vec<&str> = s.lines().map(|l| l.trim_end()).collect();
    s = linhas.join("\n");

    // Garante newline final se houver conteúdo
    if !s.is_empty() && !s.ends_with('\n') {
        s.push('\n');
    }

    s
}

// ============================================================================
// Renderização SVG
// ============================================================================

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Converte texto com códigos ANSI SGR básicos em SVG monoespaçado.
fn svg(texto: &str) -> String {
    const CHAR_W: f64 = 8.4;
    const LINE_H: f64 = 18.0;
    const BG: &str = "#1e1e1e";
    const FG_DEFAULT: &str = "#d4d4d4";

    // Paleta ANSI básica (30-37 normais, 90-97 brilhantes)
    let cores_normais = [
        "#000000", "#cd3131", "#0dbc79", "#e5e510", "#2472c8", "#bc3fbc", "#11a8cd", "#e5e5e5",
    ];
    let cores_brilhantes = [
        "#666666", "#f14c4c", "#23d18b", "#f5f541", "#3b8eea", "#d670d6", "#29b8db", "#ffffff",
    ];

    let linhas_raw: Vec<&str> = texto.lines().collect();
    let max_cols = linhas_raw.iter().map(|l| l.len()).max().unwrap_or(0);
    let width = ((max_cols as f64) * CHAR_W + 20.0).ceil();
    let height = ((linhas_raw.len() as f64) * LINE_H + 20.0).ceil();

    let mut out = String::new();
    out.push_str(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
<rect width="100%" height="100%" fill="{bg}"/>
<text font-family="monospace" font-size="14" xml:space="preserve">
"#,
        w = width,
        h = height,
        bg = BG
    ));

    for (li, linha) in linhas_raw.iter().enumerate() {
        let y = (li as f64 + 1.0) * LINE_H;
        let mut x = 10.0;
        let mut cor_atual = FG_DEFAULT.to_string();
        let mut negrito = false;
        let mut chars = linha.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '\x1b' {
                if chars.peek() == Some(&'[') {
                    chars.next(); // consome '['
                    let mut param = String::new();
                    while let Some(&d) = chars.peek() {
                        if d.is_ascii_digit() || d == ';' {
                            param.push(d);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    if chars.peek() == Some(&'m') {
                        chars.next(); // consome 'm'
                                      // Processa parâmetros SGR
                        for p in param.split(';') {
                            match p.parse::<u32>() {
                                Ok(0) => {
                                    cor_atual = FG_DEFAULT.to_string();
                                    negrito = false;
                                }
                                Ok(1) => negrito = true,
                                Ok(n @ 30..=37) => {
                                    cor_atual = cores_normais[(n - 30) as usize].to_string();
                                }
                                Ok(n @ 90..=97) => {
                                    cor_atual = cores_brilhantes[(n - 90) as usize].to_string();
                                }
                                _ => {} // ignora outros códigos
                            }
                        }
                    }
                }
                continue;
            }

            let cor = if negrito && cor_atual == FG_DEFAULT {
                "#ffffff".to_string()
            } else {
                cor_atual.clone()
            };

            let escapado = escapar_xml(&c.to_string());
            out.push_str(&format!(
                r#"<tspan x="{x:.1}" y="{y:.1}" fill="{cor}">{ch}</tspan>"#,
                x = x,
                y = y,
                cor = cor,
                ch = escapado
            ));
            x += CHAR_W;
        }
    }

    out.push_str("</text>\n</svg>\n");
    out
}

// ============================================================================
// Diff Simples
// ============================================================================

fn diff_linhas(esperado: &str, obtido: &str) -> String {
    let esp: Vec<&str> = esperado.lines().collect();
    let obt: Vec<&str> = obtido.lines().collect();
    let max = esp.len().max(obt.len());
    let mut saida = String::new();
    let mut count = 0;

    for i in 0..max {
        if count >= 40 {
            saida.push_str(&format!("... ({} linhas omitidas)\n", max - i));
            break;
        }
        let e = esp.get(i).copied().unwrap_or("<EOF>");
        let o = obt.get(i).copied().unwrap_or("<EOF>");
        if e != o {
            saida.push_str(&format!("- {}\n+ {}\n", e, o));
            count += 1;
        }
    }
    saida
}

// ============================================================================
// Execução do Binário
// ============================================================================

/// Roda o zylos-cli isolado no tempdir, lendo stdout/stderr em paralelo, com prazo.
fn executar_com_timeout(args: &[&str], tmp: &Path) -> (String, i32) {
    let bin = env!("CARGO_BIN_EXE_zylos-cli");

    let mut cmd = Command::new(bin);
    cmd.args(args);
    cmd.env_clear();

    if let Ok(path) = env::var("PATH") {
        cmd.env("PATH", path);
    }
    #[cfg(windows)]
    if let Ok(sr) = env::var("SYSTEMROOT") {
        cmd.env("SYSTEMROOT", sr);
    }

    cmd.env("HOME", tmp);
    #[cfg(windows)]
    {
        cmd.env("USERPROFILE", tmp);
        cmd.env("TEMP", tmp);
        cmd.env("TMP", tmp);
    }
    cmd.env("ZYLOS_DADOS", tmp.join("dados"));
    cmd.env("ZYLOS_BOTS_DIR", tmp.join("bots"));
    cmd.env("ZYLOS_SEM_AUTOINICIO", "1");
    cmd.env_remove("RUST_LOG");

    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let mut child = cmd.spawn().expect("falha ao iniciar zylos-cli");
    let pid = child.id();

    let stdout_pipe = child.stdout.take().expect("sem stdout");
    let stderr_pipe = child.stderr.take().expect("sem stderr");

    // Threads leitoras para evitar deadlock de pipe cheio
    let (tx_out, rx_out) = mpsc::channel();
    let (tx_err, rx_err) = mpsc::channel();

    thread::spawn(move || {
        let mut buf = String::new();
        BufReader::new(stdout_pipe).read_to_string(&mut buf).ok();
        let _ = tx_out.send(buf);
    });

    thread::spawn(move || {
        let mut buf = String::new();
        BufReader::new(stderr_pipe).read_to_string(&mut buf).ok();
        let _ = tx_err.send(buf);
    });

    // Thread de espera pelo processo
    let (tx_status, rx_status) = mpsc::channel();
    thread::spawn(move || {
        let status = child.wait();
        let _ = tx_status.send(status);
    });

    let codigo = match rx_status.recv_timeout(Duration::from_secs(TIMEOUT_SECS)) {
        Ok(Ok(status)) => status.code().unwrap_or(-1),
        Ok(Err(e)) => panic!("erro ao esperar processo: {}", e),
        Err(_) => {
            // Prazo estourado: mata o processo antes de reprovar, para não deixar órfão.
            #[cfg(unix)]
            let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
            #[cfg(windows)]
            let _ = Command::new("taskkill")
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .status();
            panic!("TIMEOUT: zylos-cli demorou mais de {}s", TIMEOUT_SECS);
        }
    };

    let stdout = rx_out
        .recv_timeout(Duration::from_secs(5))
        .unwrap_or_default();
    let stderr = rx_err
        .recv_timeout(Duration::from_secs(5))
        .unwrap_or_default();

    let mut combinado = stdout;
    if !stderr.is_empty() {
        combinado.push_str("\n── stderr ──\n");
        combinado.push_str(&stderr);
    }

    (combinado, codigo)
}

// ============================================================================
// Gerenciamento de Goldens e Lock
// ============================================================================

fn carregar_lock() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let lock_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(LOCK_FILE);
    if let Ok(conteudo) = fs::read_to_string(&lock_path) {
        for linha in conteudo.lines() {
            let linha = linha.trim();
            if linha.is_empty() || linha.starts_with('#') {
                continue;
            }
            let partes: Vec<&str> = linha.splitn(2, ' ').collect();
            if partes.len() == 2 {
                map.insert(partes[0].to_string(), partes[1].to_string());
            }
        }
    }
    map
}

fn salvar_lock(lock: &HashMap<String, String>) {
    let lock_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(LOCK_FILE);
    let mut entradas: Vec<_> = lock.iter().collect();
    entradas.sort_by_key(|(k, _)| (*k).clone());
    let conteudo: Vec<String> = entradas
        .iter()
        .map(|(k, v)| format!("{} {}", k, v))
        .collect();
    fs::write(&lock_path, conteudo.join("\n") + "\n").expect("falha ao escrever goldens.lock");
}

fn sha256_str(s: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(s.as_bytes());
    format!("{:x}", hasher.finalize())
}

// ============================================================================
// Teste Principal
// ============================================================================

#[test]
fn telas_golden() {
    let gravar = env::var("ZYLOS_GRAVAR_TELAS")
        .map(|v| v == "1")
        .unwrap_or(false);
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let goldens_dir = manifest_dir.join(GOLDENS_DIR);
    fs::create_dir_all(&goldens_dir).expect("falha ao criar dir de goldens");

    let lock_atual = carregar_lock();
    let mut lock_novo: HashMap<String, String> = HashMap::new();

    let mut falhas: Vec<String> = Vec::new();

    for cenario in CENARIOS {
        let tmp = tempfile::tempdir().expect("falha ao criar tempdir");
        let tmp_path = tmp.path();

        // Prepara o cenário
        (cenario.preparar)(tmp_path);

        // Monta args: alguns cenários precisam injetar caminhos
        let args: Vec<&str> = cenario.args.to_vec();
        let mut _path_holder: Option<PathBuf> = None;
        let mut _string_holder: Option<String> = None;

        match cenario.nome {
            "ganchos-pendente" => {
                // args é ["ganchos", "--projeto"], precisamos adicionar o caminho
                _path_holder = Some(tmp_path.join("proj"));
            }
            "config-valida" | "config-invalida" => {
                _path_holder = Some(tmp_path.join("config.json"));
            }
            _ => {}
        }

        // Se precisamos injetar um caminho extra
        let args_final: Vec<String> = if let Some(p) = _path_holder.as_ref() {
            _string_holder = Some(p.to_string_lossy().to_string());
            let mut a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            a.push(_string_holder.as_ref().unwrap().clone());
            a
        } else {
            args.iter().map(|s| s.to_string()).collect()
        };

        let refs_str: Vec<&str> = args_final.iter().map(|s| s.as_str()).collect();

        // Executa
        let (saida_bruta, codigo) = executar_com_timeout(&refs_str, tmp_path);

        // Verifica código de saída
        if codigo != cenario.codigo {
            falhas.push(format!(
                "[{}] código esperado {}, obtido {}",
                cenario.nome, cenario.codigo, codigo
            ));
            continue;
        }

        // Normaliza
        let normalizado = normalizar(&saida_bruta, tmp_path);
        let svg_content = svg(&normalizado);
        let hash = sha256_str(&svg_content);

        let txt_path = goldens_dir.join(format!("{}.txt", cenario.nome));
        let svg_path = goldens_dir.join(format!("{}.svg", cenario.nome));

        lock_novo.insert(cenario.nome.to_string(), hash.clone());

        if gravar {
            fs::write(&txt_path, &normalizado).expect("falha ao gravar .txt");
            fs::write(&svg_path, &svg_content).expect("falha ao gravar .svg");
            eprintln!("✅ Gravado: {}", cenario.nome);
        } else {
            // Verifica golden existente
            let golden_txt_ok = fs::read_to_string(&txt_path).ok();
            let golden_svg_ok = fs::read_to_string(&svg_path).ok();

            match (golden_txt_ok, golden_svg_ok) {
                (Some(gt), Some(_gs)) => {
                    if gt != normalizado {
                        let d = diff_linhas(&gt, &normalizado);
                        falhas.push(format!(
                            "[{}] tela diferente do golden:\n{}\nrode com ZYLOS_GRAVAR_TELAS=1 para regravar se a mudança for intencional",
                            cenario.nome, d
                        ));
                    } else {
                        // Verifica hash no lock
                        if let Some(h) = lock_atual.get(cenario.nome) {
                            if h != &hash {
                                falhas.push(format!(
                                    "[{}] hash do SVG diverge do goldens.lock (esperado {}, obtido {}). rode com ZYLOS_GRAVAR_TELAS=1 para regravar se a mudança for intencional",
                                    cenario.nome, h, hash
                                ));
                            }
                        } else {
                            falhas.push(format!(
                                "[{}] ausente no goldens.lock. rode com ZYLOS_GRAVAR_TELAS=1 para regravar se a mudança for intencional",
                                cenario.nome
                            ));
                        }
                    }
                }
                _ => {
                    falhas.push(format!(
                        "[{}] golden ausente. rode com ZYLOS_GRAVAR_TELAS=1 para regravar se a mudança for intencional",
                        cenario.nome
                    ));
                }
            }
        }
    }

    // Atualiza lock se estiver gravando
    if gravar {
        salvar_lock(&lock_novo);
        eprintln!(" goldens.lock atualizado");
    }

    if !falhas.is_empty() {
        panic!("Falhas nos testes de tela:\n{}", falhas.join("\n\n"));
    }
}

// ============================================================================
// Testes Auxiliares
// ============================================================================

#[test]
fn normalizacao_estavel() {
    let tmp = PathBuf::from("/tmp/teste-zylos-abc123");

    // Versões
    assert!(normalizar("versão 1.2.3-beta.1 lançada", &tmp).contains("#.#.#"));
    assert!(normalizar("v0.0.1", &tmp).contains("#.#.#"));

    // Durações
    assert!(normalizar("demorou 12s", &tmp).contains("#s"));
    assert!(normalizar("tempo: 1.5ms", &tmp).contains("#s"));
    assert!(normalizar("total 2m30s", &tmp).contains("#s"));

    // Portas
    assert!(normalizar("conectando em 127.0.0.1:8080", &tmp).contains("127.0.0.1:#"));

    // UUID / hex longo
    assert!(normalizar("id: a1b2c3d4e5f6a1b2c3d4e5f6", &tmp).contains("<ID>"));

    // Data ISO
    assert!(normalizar("criado em 2024-03-15T10:30:00Z", &tmp).contains("<DATA>"));

    // Conexão recusada
    assert!(normalizar("erro: Connection refused", &tmp).contains("<CONEXÃO RECUSADA>"));
    assert!(normalizar("os error 10061", &tmp).contains("<CONEXÃO RECUSADA>"));

    // .exe removido
    assert!(normalizar("zylos-cli.exe --help", &tmp).contains("zylos-cli"));
    assert!(!normalizar("zylos-cli.exe --help", &tmp).contains(".exe"));

    // Tempdir substituído
    let tmp_win = PathBuf::from(r"C:\Users\teste\AppData\Local\Temp\zylos-xyz");
    let resultado = normalizar(&format!("salvo em {}", tmp_win.display()), &tmp_win);
    assert!(resultado.contains("<TMP>"));

    // CRLF → LF
    assert_eq!(normalizar("linha1\r\nlinha2\r\n", &tmp), "linha1\nlinha2\n");

    // Trim trailing spaces
    assert_eq!(normalizar("texto   \noutro  \n", &tmp), "texto\noutro\n");
}

#[test]
fn sem_espera_fixa() {
    let fonte = include_str!("telas.rs");
    let agulha = concat!("::sle", "ep(");
    assert!(
        !fonte.contains(agulha),
        "O arquivo tests/telas.rs NÃO deve conter '{}' — use timeout com recv_timeout ou wait em thread com canal.",
        agulha
    );
}

/// 173: a mesma tela em qualquer sistema e idioma; outro erro não some atrás da máscara.
#[test]
fn conexao_recusada_e_mascarada_pelo_codigo() {
    let n = |s: &str| normalizar(&format!("    3: {s}\n"), Path::new(""));
    let certa = "    3: <CONEXÃO RECUSADA> (<CONEXÃO RECUSADA>)\n";
    for s in [
        "Connection refused (os error 111)",
        "No connection could be made because the target machine actively refused it. (os error 10061)",
        "Nenhuma conexão pôde ser feita porque a máquina de destino as recusou ativamente. (os error 10061)",
    ] {
        assert_eq!(n(s), certa);
    }
    assert!(n("Permission denied (os error 13)").contains("Permission denied"));
}
