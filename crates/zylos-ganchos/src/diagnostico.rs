//! Diagnóstico de ganchos: explica por que um gancho não disparou.
//!
//! Este módulo é SOMENTE LEITURA. Nenhuma função aqui altera estado,
//! aprova arquivos ou executa comandos.

use crate::aprovacoes::{EstadoFonte, Situacao};
use crate::config::{Evento, Gancho, Tipo};
use std::path::Path;

/// Motivo pelo qual um gancho não dispara (ou dispara com ressalvas).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "motivo", rename_all = "snake_case")]
pub enum Motivo {
    /// Vai disparar normalmente.
    Dispara,
    /// Vai disparar, mas com a versão aprovada antiga (o arquivo mudou ou sumiu).
    DisparaVersaoAprovada,
    /// O arquivo-fonte do gancho nunca foi aprovado.
    FonteNaoAprovada,
    /// Houve erro ao ler/analisar o arquivo-fonte.
    FonteComErro { erro: String },
    /// O evento atual não corresponde ao evento configurado no gancho.
    EventoDiferente { evento_do_gancho: Evento },
    /// O nome da ferramenta não casa com nenhum dos padrões do gancho.
    FerramentaNaoCasa { padroes: Vec<String> },
    /// O comando parece ter sido escrito para outro sistema operacional.
    ComandoDeOutroSistema { explicacao: String },
    /// O programa executável referenciado no comando não foi encontrado.
    ProgramaAusente { programa: String },
}

/// Uma linha de diagnóstico associando uma fonte/gancho a um motivo.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Linha {
    pub fonte: String,
    pub gancho: Option<String>,
    pub motivo: Motivo,
}

/// Ambiente injetável para testes e isolamento de plataforma.
pub struct Ambiente {
    pub windows: bool,
    pub path: String,
    pub pathext: String,
}

impl Ambiente {
    /// Cria um ambiente refletindo o sistema atual.
    pub fn atual() -> Self {
        #[cfg(windows)]
        let windows = true;
        #[cfg(not(windows))]
        let windows = false;

        let path = std::env::var("PATH").unwrap_or_default();
        let pathext = if windows {
            std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string())
        } else {
            String::new()
        };

        Self {
            windows,
            path,
            pathext,
        }
    }
}

/// Detecta sinais de que o comando foi escrito para outro sistema operacional.
///
/// `windows` indica se o sistema ATUAL é Windows. A função procura sinais do
/// sistema OPPOSTO.
pub fn de_outro_sistema(comando: &str, windows: bool) -> Option<String> {
    let cmd = comando.trim();
    if cmd.is_empty() {
        return None;
    }

    if windows {
        // Estamos no Windows → procurar sinais de Unix/Linux/macOS
        if cmd.starts_with("sh ") || cmd.starts_with("bash ") || cmd.starts_with("zsh ") {
            return Some(format!(
                "o comando começa com shell Unix (`{}`), mas o sistema atual é Windows",
                cmd.split_whitespace().next().unwrap_or("")
            ));
        }
        if cmd.starts_with("./") {
            return Some(
                "o comando usa caminho relativo Unix (`./`), que não funciona no Windows"
                    .to_string(),
            );
        }
        // Primeiro token termina em .sh
        if let Some(primeiro) = cmd.split_whitespace().next() {
            let token_limpo = primeiro.trim_matches(&['"', '\''][..]);
            if token_limpo.ends_with(".sh") {
                return Some(format!(
                    "o programa `{}` é um script shell Unix (.sh), incompatível com Windows",
                    token_limpo
                ));
            }
        }
        // Variáveis de estilo Unix $VAR ou ${VAR}
        if regex_var_unix(cmd) {
            return Some(
                "o comando usa variáveis de estilo Unix (`$VAR`/`${{VAR}}`), \
                 que não são expandidas no cmd.exe do Windows"
                    .to_string(),
            );
        }
        // Caminhos Unix típicos
        for prefixo in &["/usr/", "/bin/", "/etc/", "~/"] {
            if cmd.contains(prefixo) {
                return Some(format!(
                    "o comando contém o caminho Unix `{}`, que não existe no Windows",
                    prefixo
                ));
            }
        }
        None
    } else {
        // Estamos no Unix → procurar sinais de Windows
        if let Some(primeiro) = cmd.split_whitespace().next() {
            let token_limpo = primeiro.trim_matches(&['"', '\''][..]).to_lowercase();
            // .ps1 como primeiro token é sinal (mas powershell/pwsh como invocador NÃO é)
            if token_limpo.ends_with(".ps1") {
                return Some(format!(
                    "o programa `{}` é um script PowerShell (.ps1), nativo do Windows",
                    token_limpo
                ));
            }
            if token_limpo.ends_with(".bat") || token_limpo.ends_with(".cmd") {
                return Some(format!(
                    "o programa `{}` é um batch do Windows, incompatível com Unix",
                    token_limpo
                ));
            }
            if token_limpo.ends_with(".exe") {
                return Some(format!(
                    "o programa `{}` é um executável do Windows (.exe), incompatível com Unix",
                    token_limpo
                ));
            }
        }
        if cmd.starts_with("cmd ") || cmd.starts_with("cmd.exe") {
            return Some(
                "o comando invoca `cmd`/`cmd.exe`, que é exclusivo do Windows".to_string(),
            );
        }
        // Variáveis Windows %VAR%
        if regex_var_windows(cmd) {
            return Some(
                "o comando usa variáveis de estilo Windows (`%VAR%`), \
                 que não são expandidas em shells Unix"
                    .to_string(),
            );
        }
        // Letra de drive C:\ D:\ etc.
        if regex_drive_windows(cmd) {
            return Some(
                "o comando contém caminho com letra de drive (ex.: `C:\\`), exclusivo do Windows"
                    .to_string(),
            );
        }
        None
    }
}

/// Verifica presença de `$VAR` ou `${VAR}` no comando.
fn regex_var_unix(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            // Ignorar $$, $?, $# etc. – só interessa $LETRA ou ${
            if i + 1 < bytes.len() {
                let prox = bytes[i + 1];
                if prox == b'{' {
                    return true;
                }
                if prox.is_ascii_alphabetic() || prox == b'_' {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// Verifica presença de `%VAR%` no comando.
fn regex_var_windows(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            // Procurar fechamento %
            if let Some(fim) = bytes[i + 1..].iter().position(|&b| b == b'%') {
                if fim > 0 {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// Verifica letra de drive tipo `C:\` ou `D:/`.
fn regex_drive_windows(s: &str) -> bool {
    let bytes = s.as_bytes();
    for i in 0..bytes.len().saturating_sub(2) {
        if bytes[i].is_ascii_alphabetic()
            && bytes[i + 1] == b':'
            && (bytes[i + 2] == b'\\' || bytes[i + 2] == b'/')
        {
            return true;
        }
    }
    false
}

/// Extrai o primeiro token do comando, respeitando aspas simples e duplas.
fn primeiro_token(comando: &str) -> Option<String> {
    let s = comando.trim();
    if s.is_empty() {
        return None;
    }
    let mut chars = s.chars().peekable();
    let mut token = String::new();
    let mut em_aspas: Option<char> = None;

    while let Some(&c) = chars.peek() {
        match em_aspas {
            Some(aspas) => {
                if c == aspas {
                    em_aspas = None;
                    chars.next();
                } else {
                    token.push(c);
                    chars.next();
                }
            }
            None => {
                if c == '"' || c == '\'' {
                    em_aspas = Some(c);
                    chars.next();
                } else if c.is_whitespace() {
                    break;
                } else {
                    token.push(c);
                    chars.next();
                }
            }
        }
    }

    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

/// Embutidos do shell que não precisam estar no PATH.
const EMBUTIDOS_UNIX: &[&str] = &[
    "cd", "echo", "exit", "true", "false", "test", "[", "set", "export", "if", "for",
];

const EMBUTIDOS_WINDOWS: &[&str] = &[
    "echo", "dir", "type", "copy", "del", "set", "if", "exit", "call", "cd",
];

fn eh_embutido(programa: &str, windows: bool) -> bool {
    let nome = programa.to_lowercase();
    if EMBUTIDOS_UNIX.iter().any(|&e| e == nome) {
        return true;
    }
    if windows && EMBUTIDOS_WINDOWS.iter().any(|&e| e == nome) {
        return true;
    }
    false
}

/// Verifica se o programa referenciado no comando existe.
///
/// Retorna `Some(programa)` quando o programa NÃO foi encontrado.
/// Retorna `None` quando o programa existe ou é um embutido do shell.
pub fn programa_ausente(comando: &str, path: &str, pathext: &str, windows: bool) -> Option<String> {
    let prog = primeiro_token(comando)?;

    if eh_embutido(&prog, windows) {
        return None;
    }

    // Se é caminho absoluto ou relativo, verificar diretamente
    if prog.contains('/') || (windows && prog.contains('\\')) {
        if Path::new(&prog).is_file() {
            return None;
        }
        return Some(prog);
    }

    // Procurar no PATH
    let separador = if windows { ';' } else { ':' };
    let dirs: Vec<&str> = path.split(separador).filter(|d| !d.is_empty()).collect();

    for dir in &dirs {
        let candidato = Path::new(dir).join(&prog);
        if candidato.is_file() {
            return None;
        }
        // No Windows, tentar extensões do PATHEXT se o nome não tem extensão
        if windows && !prog.contains('.') {
            for ext in pathext.split(';').filter(|e| !e.is_empty()) {
                let com_ext = format!("{}{}", prog, ext);
                let candidato_ext = Path::new(dir).join(&com_ext);
                if candidato_ext.is_file() {
                    return None;
                }
            }
        }
    }

    Some(prog)
}

/// Problemas intrínsecos ao gancho, independentes do evento/ferramenta atuais.
pub fn problemas_do_gancho(g: &Gancho, amb: &Ambiente) -> Vec<Motivo> {
    let mut motivos = Vec::new();
    if g.tipo == Tipo::Comando {
        if let Some(ref cmd) = g.comando {
            if let Some(explicacao) = de_outro_sistema(cmd, amb.windows) {
                motivos.push(Motivo::ComandoDeOutroSistema { explicacao });
            }
            if let Some(programa) = programa_ausente(cmd, &amb.path, &amb.pathext, amb.windows) {
                motivos.push(Motivo::ProgramaAusente { programa });
            }
        }
    }
    motivos
}

/// Gera linhas de diagnóstico para todos os ganchos de todas as fontes,
/// dado um evento e (opcionalmente) uma ferramenta.
pub fn por_que(
    estados: &[EstadoFonte],
    evento: Evento,
    ferramenta: Option<&str>,
    amb: &Ambiente,
) -> Vec<Linha> {
    let mut linhas = Vec::new();

    for estado in estados {
        // Fontes ausentes não geram linha
        if estado.situacao == Situacao::Ausente {
            continue;
        }

        // Fonte com erro → uma linha sem gancho específico
        if let Some(ref erro) = estado.erro {
            linhas.push(Linha {
                fonte: estado.fonte.clone(),
                gancho: None,
                motivo: Motivo::FonteComErro {
                    erro: erro.clone(),
                },
            });
            continue;
        }

        // Fonte pendente sem ganchos lidos → linha genérica
        if estado.situacao == Situacao::Pendente && estado.ganchos.is_empty() {
            linhas.push(Linha {
                fonte: estado.fonte.clone(),
                gancho: None,
                motivo: Motivo::FonteNaoAprovada,
            });
            continue;
        }

        for gancho in &estado.ganchos {
            let motivo = diagnosticar_gancho(estado, gancho, evento, ferramenta, amb);
            linhas.push(Linha {
                fonte: estado.fonte.clone(),
                gancho: Some(gancho.nome.clone()),
                motivo,
            });
        }
    }

    linhas
}

fn diagnosticar_gancho(
    estado: &EstadoFonte,
    gancho: &Gancho,
    evento: Evento,
    ferramenta: Option<&str>,
    amb: &Ambiente,
) -> Motivo {
    // 1. Fonte não aprovada
    if estado.situacao == Situacao::Pendente {
        return Motivo::FonteNaoAprovada;
    }

    // 2. Evento diferente
    if gancho.evento != evento {
        return Motivo::EventoDiferente {
            evento_do_gancho: gancho.evento,
        };
    }

    // 3. Filtro de ferramenta (só vale se o evento tem ferramenta)
    if evento.tem_ferramenta() {
        if !gancho.casa(ferramenta) {
            return Motivo::FerramentaNaoCasa {
                padroes: gancho.ferramentas.clone(),
            };
        }
    }

    // 4. Problemas específicos de comando
    if gancho.tipo == Tipo::Comando {
        if let Some(ref cmd) = gancho.comando {
            if let Some(explicacao) = de_outro_sistema(cmd, amb.windows) {
                return Motivo::ComandoDeOutroSistema { explicacao };
            }
            if let Some(programa) = programa_ausente(cmd, &amb.path, &amb.pathext, amb.windows) {
                return Motivo::ProgramaAusente { programa };
            }
        }
    }

    // 5. Dispara (possivelmente com versão aprovada antiga)
    match estado.situacao {
        Situacao::Mudou | Situacao::Apagada => Motivo::DisparaVersaoAprovada,
        _ => Motivo::Dispara,
    }
}

/// Explica o motivo em português simples para o usuário final.
pub fn explicar_motivo(m: &Motivo) -> String {
    match m {
        Motivo::Dispara => "este gancho vai disparar normalmente".to_string(),
        Motivo::DisparaVersaoAprovada => {
            "este gancho vai disparar, mas usando a versão aprovada anterior do arquivo; \
             o arquivo foi modificado ou removido desde a última aprovação"
                .to_string()
        }
        Motivo::FonteNaoAprovada => {
            "não dispara: o arquivo de configuração deste gancho nunca foi aprovado; \
             use `zylos-cli ganchos aprovar <arquivo>` para aprovar"
                .to_string()
        }
        Motivo::FonteComErro { erro } => {
            format!(
                "não dispara: houve erro ao ler o arquivo de configuração: {}",
                erro
            )
        }
        Motivo::EventoDiferente { evento_do_gancho } => {
            format!(
                "não dispara: este gancho está configurado para {} mas o evento atual é diferente",
                evento_do_gancho.descricao()
            )
        }
        Motivo::FerramentaNaoCasa { padroes } => {
            if padroes.is_empty() {
                "não dispara: o gancho exige filtro de ferramenta mas nenhum padrão foi definido"
                    .to_string()
            } else {
                format!(
                    "não dispara: a ferramenta atual não casa com nenhum dos padrões configurados ({})",
                    padroes.join(", ")
                )
            }
        }
        Motivo::ComandoDeOutroSistema { explicacao } => {
            format!(
                "não dispara: {}; adapte o comando para o sistema atual",
                explicacao
            )
        }
        Motivo::ProgramaAusente { programa } => {
            format!(
                "não dispara: o programa `{}` não foi encontrado no PATH; \
                 instale-o ou corrija o caminho no comando",
                programa
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aprovacoes::{EstadoFonte, Situacao};
    use crate::config::{Evento, Gancho, Tipo};
    use std::fs;
    use tempfile::TempDir;

    /// Helper para criar Gancho completo (Gancho não implementa Default).
    fn gancho_teste(
        nome: &str,
        evento: Evento,
        ferramentas: Vec<String>,
        tipo: Tipo,
        comando: Option<&str>,
    ) -> Gancho {
        Gancho {
            nome: nome.to_string(),
            evento,
            ferramentas,
            tipo,
            comando: comando.map(|s| s.to_string()),
            url: None,
            instrucao: None,
            bot: None,
            tempo_limite_s: None,
            se_falhar: None,
            fonte: "teste.toml".to_string(),
        }
    }

    // ─── de_outro_sistema ──────────────────────────────────────────────

    #[test]
    fn de_outro_sistema_unix_no_windows() {
        assert!(de_outro_sistema("./checar.sh", true).is_some());
        assert!(de_outro_sistema("bash x.sh", true).is_some());
        assert!(de_outro_sistema("echo $HOME", true).is_some());
        assert!(de_outro_sistema("cargo fmt", true).is_none());
        assert!(de_outro_sistema("cargo fmt", false).is_none());
    }

    #[test]
    fn de_outro_sistema_powershell_script_no_unix() {
        // a.ps1 como primeiro token É sinal
        assert!(de_outro_sistema("a.ps1 -Arg x", false).is_some());
        // powershell como invocador NÃO é sinal por si só
        assert!(de_outro_sistema("powershell -File a.ps1", false).is_none());
    }

    #[test]
    fn de_outro_sistema_windows_no_unix() {
        assert!(de_outro_sistema("C:\\tools\\x.exe", false).is_some());
        assert!(de_outro_sistema("fmt.exe --check", false).is_some());
        assert!(de_outro_sistema("echo %USERPROFILE%", false).is_some());
        assert!(de_outro_sistema("cmd /C dir", false).is_some());
    }

    #[test]
    fn de_outro_sistema_neutro() {
        assert!(de_outro_sistema("cargo fmt", true).is_none());
        assert!(de_outro_sistema("cargo fmt", false).is_none());
        assert!(de_outro_sistema("", true).is_none());
        assert!(de_outro_sistema("", false).is_none());
    }

    // ─── programa_ausente ─────────────────────────────────────────────

    #[test]
    fn programa_ausente_encontra_no_path() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("fmt-zylos");
        fs::write(&bin, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let path = tmp.path().to_str().unwrap().to_string();
        assert!(programa_ausente("fmt-zylos --check", &path, "", false).is_none());
    }

    #[test]
    fn programa_ausente_encontra_com_extensao_no_windows_simulado() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("fmt-zylos.EXE");
        fs::write(&bin, "MZ").unwrap();

        let path = tmp.path().to_str().unwrap().to_string();
        let pathext = ".COM;.EXE;.BAT;.CMD".to_string();
        assert!(programa_ausente("fmt-zylos --check", &path, &pathext, true).is_none());
    }

    #[test]
    fn programa_ausente_nao_encontra() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().to_str().unwrap().to_string();
        let resultado = programa_ausente("nao-existe-xyz arg1", &path, "", false);
        assert_eq!(resultado, Some("nao-existe-xyz".to_string()));
    }

    #[test]
    fn programa_ausente_embutido_retorna_none() {
        assert!(programa_ausente("echo oi", "/usr/bin", "", false).is_none());
        assert!(programa_ausente("cd /tmp", "/usr/bin", "", false).is_none());
        assert!(programa_ausente("dir C:\\", "", "", true).is_none());
    }

    #[test]
    fn programa_ausente_aspas() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("meu prog");
        fs::write(&bin, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let path = tmp.path().to_str().unwrap().to_string();
        assert!(programa_ausente("\"meu prog\" arg", &path, "", false).is_none());
    }

    // ─── por_que ──────────────────────────────────────────────────────

    #[test]
    fn por_que_fonte_pendente() {
        let estado = EstadoFonte {
            fonte: "hooks.toml".to_string(),
            situacao: Situacao::Pendente,
            ganchos: vec![gancho_teste(
                "h1",
                Evento::FimTurno,
                vec![],
                Tipo::Comando,
                Some("echo ok"),
            )],
            erro: None,
        };
        let amb = Ambiente {
            windows: false,
            path: "/usr/bin".to_string(),
            pathext: String::new(),
        };
        let linhas = por_que(&[estado], Evento::FimTurno, None, &amb);
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[0].motivo, Motivo::FonteNaoAprovada);
    }

    #[test]
    fn por_que_evento_diferente() {
        let estado = EstadoFonte {
            fonte: "hooks.toml".to_string(),
            situacao: Situacao::Aprovada,
            ganchos: vec![gancho_teste(
                "h1",
                Evento::InicioSessao,
                vec![],
                Tipo::Comando,
                Some("echo ok"),
            )],
            erro: None,
        };
        let amb = Ambiente {
            windows: false,
            path: "/usr/bin".to_string(),
            pathext: String::new(),
        };
        let linhas = por_que(&[estado], Evento::FimTurno, None, &amb);
        assert_eq!(linhas.len(), 1);
        assert_eq!(
            linhas[0].motivo,
            Motivo::EventoDiferente {
                evento_do_gancho: Evento::InicioSessao
            }
        );
    }

    #[test]
    fn por_que_ferramenta_nao_casa() {
        let estado = EstadoFonte {
            fonte: "hooks.toml".to_string(),
            situacao: Situacao::Aprovada,
            ganchos: vec![gancho_teste(
                "h1",
                Evento::AntesFerramenta,
                vec!["git.*".to_string()],
                Tipo::Comando,
                Some("echo ok"),
            )],
            erro: None,
        };
        let amb = Ambiente {
            windows: false,
            path: "/usr/bin".to_string(),
            pathext: String::new(),
        };
        let linhas = por_que(
            &[estado],
            Evento::AntesFerramenta,
            Some("arquivos.escrever"),
            &amb,
        );
        assert_eq!(linhas.len(), 1);
        assert_eq!(
            linhas[0].motivo,
            Motivo::FerramentaNaoCasa {
                padroes: vec!["git.*".to_string()]
            }
        );
    }

    #[test]
    fn por_que_comando_de_outro_sistema() {
        let estado = EstadoFonte {
            fonte: "hooks.toml".to_string(),
            situacao: Situacao::Aprovada,
            ganchos: vec![gancho_teste(
                "h1",
                Evento::FimTurno,
                vec![],
                Tipo::Comando,
                Some("./x.sh"),
            )],
            erro: None,
        };
        let amb = Ambiente {
            windows: true,
            path: "C:\\Windows\\system32".to_string(),
            pathext: ".COM;.EXE;.BAT;.CMD".to_string(),
        };
        let linhas = por_que(&[estado], Evento::FimTurno, None, &amb);
        assert_eq!(linhas.len(), 1);
        match &linhas[0].motivo {
            Motivo::ComandoDeOutroSistema { explicacao } => {
                assert!(explicacao.contains("./"));
            }
            outro => panic!("esperado ComandoDeOutroSistema, got {:?}", outro),
        }
    }

    #[test]
    fn por_que_dispara_versao_aprovada_mudou() {
        let estado = EstadoFonte {
            fonte: "hooks.toml".to_string(),
            situacao: Situacao::Mudou,
            ganchos: vec![gancho_teste(
                "h1",
                Evento::FimTurno,
                vec![],
                Tipo::Comando,
                Some("echo ok"),
            )],
            erro: None,
        };
        let amb = Ambiente {
            windows: false,
            path: "/usr/bin".to_string(),
            pathext: String::new(),
        };
        let linhas = por_que(&[estado], Evento::FimTurno, None, &amb);
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[0].motivo, Motivo::DisparaVersaoAprovada);
    }

    #[test]
    fn por_que_dispara_normal() {
        let estado = EstadoFonte {
            fonte: "hooks.toml".to_string(),
            situacao: Situacao::Aprovada,
            ganchos: vec![gancho_teste(
                "h1",
                Evento::FimTurno,
                vec![],
                Tipo::Comando,
                Some("echo ok"),
            )],
            erro: None,
        };
        let amb = Ambiente {
            windows: false,
            path: "/usr/bin".to_string(),
            pathext: String::new(),
        };
        let linhas = por_que(&[estado], Evento::FimTurno, None, &amb);
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[0].motivo, Motivo::Dispara);
    }

    #[test]
    fn por_que_fonte_com_erro() {
        let estado = EstadoFonte {
            fonte: "broken.toml".to_string(),
            situacao: Situacao::Aprovada,
            ganchos: vec![],
            erro: Some("syntax error at line 5".to_string()),
        };
        let amb = Ambiente {
            windows: false,
            path: "/usr/bin".to_string(),
            pathext: String::new(),
        };
        let linhas = por_que(&[estado], Evento::FimTurno, None, &amb);
        assert_eq!(linhas.len(), 1);
        assert!(linhas[0].gancho.is_none());
        assert_eq!(
            linhas[0].motivo,
            Motivo::FonteComErro {
                erro: "syntax error at line 5".to_string()
            }
        );
    }

    #[test]
    fn por_que_fonte_ausente_ignora() {
        let estado = EstadoFonte {
            fonte: "gone.toml".to_string(),
            situacao: Situacao::Ausente,
            ganchos: vec![gancho_teste(
                "h1",
                Evento::FimTurno,
                vec![],
                Tipo::Comando,
                Some("echo ok"),
            )],
            erro: None,
        };
        let amb = Ambiente {
            windows: false,
            path: "/usr/bin".to_string(),
            pathext: String::new(),
        };
        let linhas = por_que(&[estado], Evento::FimTurno, None, &amb);
        assert!(linhas.is_empty());
    }

    #[test]
    fn explicar_motivo_cobre_todos_variantes() {
        // Garante que nenhuma variante panica e todas retornam texto não vazio
        let motivos = vec![
            Motivo::Dispara,
            Motivo::DisparaVersaoAprovada,
            Motivo::FonteNaoAprovada,
            Motivo::FonteComErro {
                erro: "erro".to_string(),
            },
            Motivo::EventoDiferente {
                evento_do_gancho: Evento::FimTurno,
            },
            Motivo::FerramentaNaoCasa {
                padroes: vec!["git.*".to_string()],
            },
            Motivo::ComandoDeOutroSistema {
                explicacao: "usa ./".to_string(),
            },
            Motivo::ProgramaAusente {
                programa: "xyz".to_string(),
            },
        ];
        for m in &motivos {
            let texto = explicar_motivo(m);
            assert!(!texto.is_empty(), "explicação vazia para {:?}", m);
        }
    }
}
