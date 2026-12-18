//! Detecção de estado de agentes a partir de um manifesto de padrões.

use std::path::Path;

use regex::Regex;

/// Estado do terminal de um agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Trabalhando,
    EsperandoVoce,
    Ocioso,
    Terminou,
}

/// Um manifesto: como reconhecer um agente e quando ele espera a pessoa.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifesto {
    pub nome: String,
    /// Nomes de programa que casam, sem extensão e em minúsculas.
    pub programas: Vec<String>,
    /// Regex sobre a cauda da tela que indicam pergunta à pessoa.
    pub esperando: Vec<String>,
    /// Segundos sem saída nova para virar Ocioso.
    #[serde(default = "ocioso_padrao")]
    pub ocioso_s: u64,
}

/// Segundos sem saída para virar Ocioso (padrão 30).
fn ocioso_padrao() -> u64 {
    30
}

/// Arquivo sem pasta nem extensão, em minúsculas.
fn base_nome(programa: &str) -> String {
    let sem_pasta = programa
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(programa);
    match sem_pasta.rfind('.') {
        Some(i) if i > 0 => sem_pasta[..i].to_lowercase(),
        _ => sem_pasta.to_lowercase(),
    }
}

/// Detector: um manifesto com as regexes já compiladas.
#[derive(Debug)]
pub struct Detector {
    programas: Vec<String>,
    regexes: Vec<Regex>,
    ocioso_s: u64,
}

impl Detector {
    /// Compila o manifesto; regex inválida devolve Err com o padrão.
    pub fn novo(m: Manifesto) -> Result<Self, String> {
        let mut regexes = Vec::with_capacity(m.esperando.len());
        for padrao in &m.esperando {
            regexes.push(Regex::new(padrao).map_err(|e| format!("{padrao}: {e}"))?);
        }
        Ok(Self {
            programas: m.programas.iter().map(|p| p.to_lowercase()).collect(),
            regexes,
            ocioso_s: m.ocioso_s,
        })
    }

    /// Terminou vence; depois padrões na cauda limpa; depois tempo parado.
    pub fn estado(&self, cauda: &str, parado_s: u64, terminou: bool) -> Estado {
        if terminou {
            return Estado::Terminou;
        }
        let limpo = sem_ansi(cauda);
        if self.regexes.iter().any(|r| r.is_match(&limpo)) {
            return Estado::EsperandoVoce;
        }
        if parado_s >= self.ocioso_s {
            return Estado::Ocioso;
        }
        Estado::Trabalhando
    }

    /// true se o programa (arquivo, sem extensão) casa com o manifesto.
    pub fn casa_programa(&self, programa: &str) -> bool {
        let base = base_nome(programa);
        self.programas.iter().any(|p| p.to_lowercase() == base)
    }
}

/// Tira sequências ANSI/OSC e os '\r'.
pub fn sem_ansi(s: &str) -> String {
    let mut fora = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\r' => {}
            '\u{1b}' => match it.next() {
                Some('[') => {
                    for d in it.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&d) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    while let Some(d) = it.next() {
                        match d {
                            '\u{7}' => break,
                            '\u{1b}' => {
                                if it.peek() == Some(&'\\') {
                                    it.next();
                                }
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            },
            _ => fora.push(c),
        }
    }
    fora
}

/// Manifestos embutidos para agentes conhecidos.
pub fn embutidos() -> Vec<Manifesto> {
    vec![
        Manifesto {
            nome: "claude".to_string(),
            programas: vec!["claude".to_string()],
            esperando: vec![
                "Do you want to".to_string(),
                "\\(y/n\\)".to_string(),
                "❯ 1\\. Yes".to_string(),
                "Allow .*\\?".to_string(),
            ],
            ocioso_s: ocioso_padrao(),
        },
        Manifesto {
            nome: "codex".to_string(),
            programas: vec!["codex".to_string()],
            esperando: vec![
                "Allow command\\?".to_string(),
                "\\[y/N\\]".to_string(),
                "approve".to_string(),
            ],
            ocioso_s: ocioso_padrao(),
        },
        Manifesto {
            nome: "generico".to_string(),
            programas: Vec::new(),
            esperando: vec![
                "\\(y/n\\)\\s*$".to_string(),
                "\\[Y/n\\]\\s*$".to_string(),
                "Password:\\s*$".to_string(),
                "\\?\\s*$".to_string(),
            ],
            ocioso_s: ocioso_padrao(),
        },
    ]
}

/// Manifesto do programa: extras primeiro, depois embutidos, senão "generico".
pub fn escolher(programa: &str, extras: &[Manifesto]) -> Manifesto {
    let base = base_nome(programa);
    let lista = embutidos();
    let mut todos = extras.iter().chain(lista.iter());
    let escolhido = todos
        .find(|m| m.programas.iter().any(|p| p.to_lowercase() == base))
        .cloned()
        .or_else(|| embutidos().into_iter().find(|m| m.nome == "generico"));
    escolhido.expect("manifesto generico sempre embutido")
}

/// Lê `*.toml` da pasta; pasta ausente vazio, arquivo ruim devolve Err com o nome.
pub fn ler_pasta(pasta: &Path) -> Result<Vec<Manifesto>, String> {
    let entradas = match std::fs::read_dir(pasta) {
        Ok(e) => e,
        Err(_) => return Ok(Vec::new()),
    };
    let mut saida = Vec::new();
    for entrada in entradas {
        let caminho = entrada.map_err(|e| e.to_string())?.path();
        let nome = match caminho.file_name() {
            Some(n) => n.to_string_lossy().into_owned(),
            None => continue,
        };
        if !nome.ends_with(".toml") {
            continue;
        }
        let texto = std::fs::read_to_string(&caminho).map_err(|e| format!("{nome}: {e}"))?;
        let m: Manifesto = toml::from_str(&texto).map_err(|e| format!("{nome}: {e}"))?;
        saida.push(m);
    }
    Ok(saida)
}
#[cfg(test)]
mod testes {
    use super::*;

    /// Manifesto feito à mão, só para os testes.
    fn man(nome: &str, programas: &[&str], esperando: &[&str], ocioso_s: u64) -> Manifesto {
        Manifesto {
            nome: nome.to_string(),
            programas: programas.iter().map(|s| s.to_string()).collect(),
            esperando: esperando.iter().map(|s| s.to_string()).collect(),
            ocioso_s,
        }
    }

    /// Manifesto embutido pelo nome.
    fn por_nome(nome: &str) -> Manifesto {
        embutidos()
            .into_iter()
            .find(|m| m.nome == nome)
            .unwrap_or_else(|| panic!("manifesto embutido {}", nome))
    }

    #[test]
    fn sem_ansi_tira_cor_osc_e_cr() {
        assert_eq!(sem_ansi("\u{1b}[31mvermelho\u{1b}[0m"), "vermelho");
        assert_eq!(sem_ansi("\u{1b}[1;32mok\u{1b}[Km"), "okm");
        // OSC com BEL.
        assert_eq!(sem_ansi("\u{1b}]0;titulo do terminal\u{07}oi"), "oi");
        // OSC com ST (ESC \).
        assert_eq!(sem_ansi("\u{1b}]2;pasta\u{1b}\\fim"), "fim");
        // \r sai, \n fica.
        assert_eq!(sem_ansi("linha\r\noutra\r"), "linha\noutra");
    }

    #[test]
    fn claude_perguntando_vira_esperando_voce() {
        let d = Detector::novo(por_nome("claude")).expect("regex do claude");
        assert_eq!(
            d.estado("Do you want to proceed? (y/n) ", 0, false),
            Estado::EsperandoVoce
        );
        // Casa também com programas conhecidos.
        assert!(d.casa_programa("claude"));
        assert!(!d.casa_programa("codex"));
    }

    #[test]
    fn parado_40_s_vira_ocioso() {
        let d = Detector::novo(por_nome("claude")).expect("regex do claude");
        // Sem pergunta na cauda e 40 s sem saída (ocioso_s padrão 30).
        assert_eq!(d.estado("", 40, false), Estado::Ocioso);
        assert_eq!(d.estado("trabalhando...", 40, false), Estado::Ocioso);
        // Ainda dentro do prazo.
        assert_eq!(d.estado("trabalhando...", 29, false), Estado::Trabalhando);
    }

    #[test]
    fn terminou_vence_tudo() {
        let d = Detector::novo(por_nome("claude")).expect("regex do claude");
        assert_eq!(d.estado("", 40, true), Estado::Terminou);
        // Pergunta na cauda e 40 s parado não tiram o Terminou.
        assert_eq!(
            d.estado("Do you want to proceed? (y/n)", 40, true),
            Estado::Terminou
        );
    }

    #[test]
    fn regex_invalida_vira_erro_com_o_padrao() {
        let m = man("ruim", &["ruim"], &["(y/n"], 30);
        let e = Detector::novo(m).expect_err("parêntese solto deveria falhar");
        assert!(e.contains("(y/n"), "erro deve citar o padrão: {}", e);
        // A boa continua valendo.
        let b = man("boa", &["ruim"], &["(y/n)"], 30);
        assert!(Detector::novo(b).is_ok());
    }

    #[test]
    fn escolher_usa_o_nome_do_arquivo() {
        assert_eq!(escolher("C:\\bin\\Claude.exe", &[]).nome, "claude");
        assert_eq!(escolher("codex", &[]).nome, "codex");
        // Desconhecido cai no generico.
        assert_eq!(escolher("qualquer-coisa.exe", &[]).nome, "generico");
        // Extras têm prioridade sobre os embutidos.
        let extra = man("meu", &["claude"], &["pergunta:"], 5);
        assert_eq!(escolher("claude", &[extra]).nome, "meu");
    }

    #[test]
    fn ler_pasta_ausente_devolve_vazio() {
        let pasta = std::env::temp_dir().join("zylos_lote1_pasta_ausente_42");
        let lista = ler_pasta(&pasta).expect("pasta ausente não é erro");
        assert!(lista.is_empty());
    }
}
