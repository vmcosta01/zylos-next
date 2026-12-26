//! Descoberta de servidores LSP por extensão de arquivo e pool de clientes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use super::cliente::ClienteLsp;

/// Descrição de um servidor de linguagem disponível.
#[derive(Debug, Clone)]
pub struct Servidor {
    /// Nome da linguagem (ex.: "rust").
    pub linguagem: &'static str,
    /// Identificador de linguagem usado no LSP (`languageId`).
    pub id_linguagem: &'static str,
    /// Comando do executável do servidor.
    pub comando: String,
    /// Argumentos do servidor.
    pub args: Vec<String>,
    /// Arquivos que marcam a raiz do projeto.
    pub marcadores: &'static [&'static str],
}

/// Tabela de servidores por extensão (sem ponto, minúscula).
fn tabela(
    ext: &str,
) -> Option<(
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
)> {
    // (linguagem, id_linguagem, comando+args, marcadores)
    const TS_CMD: &str = "typescript-language-server --stdio";
    match ext {
        "rs" => Some(("rust", "rust", "rust-analyzer", &["Cargo.toml"][..])),
        "py" => Some((
            "python",
            "python",
            "pyright-langserver --stdio",
            &[
                "pyproject.toml",
                "setup.py",
                "setup.cfg",
                "requirements.txt",
            ][..],
        )),
        "ts" => Some((
            "typescript",
            "typescript",
            TS_CMD,
            &["package.json", "tsconfig.json"][..],
        )),
        "tsx" => Some((
            "typescript",
            "typescriptreact",
            TS_CMD,
            &["package.json", "tsconfig.json"][..],
        )),
        "js" | "mjs" | "cjs" => Some((
            "typescript",
            "javascript",
            TS_CMD,
            &["package.json", "tsconfig.json"][..],
        )),
        "jsx" => Some((
            "typescript",
            "javascriptreact",
            TS_CMD,
            &["package.json", "tsconfig.json"][..],
        )),
        "go" => Some(("go", "go", "gopls", &["go.mod"][..])),
        _ => None,
    }
}

/// Divide uma string de comando em comando + args, respeitando aspas duplas e simples.
/// Aspas não fechadas retornam None. Barra invertida é tratada como literal (Windows).
/// String vazia ou apenas espaços retorna None.
fn dividir_comando(s: &str) -> Option<(String, Vec<String>)> {
    let mut args: Vec<String> = Vec::new();
    let mut atual = String::new();
    let mut em_aspas: Option<char> = None;
    for c in s.chars() {
        match em_aspas {
            Some(fecha) if c == fecha => {
                // Fecha o bloco entre aspas; o conteúdo acumulado permanece no argumento atual
                em_aspas = None;
            }
            Some(_) => {
                // Dentro de aspas: tudo é literal, incluindo espaços e barras
                atual.push(c);
            }
            None if c == '"' || c == '\'' => {
                // Inicia bloco entre aspas
                em_aspas = Some(c);
            }
            None if c.is_whitespace() => {
                // Espaço fora de aspas finaliza o argumento atual (se não estiver vazio)
                if !atual.is_empty() {
                    args.push(std::mem::take(&mut atual));
                }
            }
            None => {
                // Caractere normal fora de aspas
                atual.push(c);
            }
        }
    }

    // Se ainda estamos dentro de aspas ao fim da string, a entrada é inválida
    if em_aspas.is_some() {
        return None;
    }

    // Adiciona o último argumento se houver conteúdo pendente
    if !atual.is_empty() {
        args.push(atual);
    }

    // O primeiro elemento é o comando; se não houver nenhum, retorna None
    let (cmd, resto) = args.split_first()?;
    Some((cmd.clone(), resto.to_vec()))
}

/// Valor de ambiente que desliga o LSP inteiro.
fn desligado(valor: &str) -> bool {
    matches!(
        valor.to_ascii_lowercase().as_str(),
        "desligado" | "0" | "nao" | "não" | "off"
    )
}

/// Escolhe o servidor para uma extensão, respeitando `ZYLOS_LSP` e `ZYLOS_LSP_<LINGUAGEM>`.
pub fn servidor_para_com(ext: &str, ambiente: &dyn Fn(&str) -> Option<String>) -> Option<Servidor> {
    if let Some(v) = ambiente("ZYLOS_LSP") {
        if desligado(&v) {
            return None;
        }
    }
    let (linguagem, id, cmd_padrao, marcadores) = tabela(&ext.to_ascii_lowercase())?;
    let comando_args = {
        let chave = format!("ZYLOS_LSP_{}", linguagem.to_ascii_uppercase());
        match ambiente(&chave) {
            Some(v) if !v.trim().is_empty() => v,
            _ => cmd_padrao.to_string(),
        }
    };
    let (comando, args) = dividir_comando(&comando_args)?;
    Some(Servidor {
        linguagem,
        id_linguagem: id,
        comando,
        args,
        marcadores,
    })
}

/// Igual a [`servidor_para_com`] usando variáveis de ambiente do processo.
pub fn servidor_para(ext: &str) -> Option<Servidor> {
    servidor_para_com(ext, &|chave| std::env::var(chave).ok())
}

/// Encontra a raiz do projeto: sobe da pasta do arquivo até `espaco` (inclusive)
/// e fica com a pasta mais próxima que contém algum marcador.
/// Para `Cargo.toml`, se uma pasta mais alta (dentro do espaço) tiver um
/// `Cargo.toml` com `[workspace]`, usa essa. Sem marcador: `espaco`.
pub fn raiz_projeto(espaco: &Path, arquivo: &Path, marcadores: &[&str]) -> PathBuf {
    let mut candidatos: Vec<PathBuf> = Vec::new();
    if let Some(pasta) = arquivo.parent() {
        let mut atual = Some(pasta);
        while let Some(p) = atual {
            if p.starts_with(espaco) {
                candidatos.push(p.to_path_buf());
            }
            if p == espaco {
                break;
            }
            atual = p.parent();
        }
    }
    // Do mais próximo para o mais distante.
    for pasta in &candidatos {
        for marcador in marcadores {
            if pasta.join(marcador).is_file() {
                // Workspace do Cargo: prefere um Cargo.toml mais acima com [workspace].
                if *marcador == "Cargo.toml" {
                    if let Some(mais_alta) = candidatos
                        .iter()
                        .skip_while(|p| *p != pasta)
                        .skip(1)
                        .find(|p| {
                            std::fs::read_to_string(p.join("Cargo.toml"))
                                .ok()
                                .map(|c| {
                                    c.lines().any(|l| l.trim_start().starts_with("[workspace"))
                                })
                                .unwrap_or(false)
                        })
                    {
                        return mais_alta.clone();
                    }
                }
                return pasta.clone();
            }
        }
    }
    espaco.to_path_buf()
}

/// Pool de clientes LSP por (raiz do projeto, linguagem): `.ts` e `.js` do mesmo projeto usam
/// o mesmo servidor.
type Pool = tokio::sync::Mutex<HashMap<(PathBuf, &'static str), Arc<ClienteLsp>>>;
static POOL: OnceLock<Pool> = OnceLock::new();

fn pool() -> &'static tokio::sync::Mutex<HashMap<(PathBuf, &'static str), Arc<ClienteLsp>>> {
    POOL.get_or_init(|| tokio::sync::Mutex::new(HashMap::new()))
}

/// Devolve (ou cria) um cliente LSP para o arquivo, reutilizando o pool.
pub async fn cliente_para(
    espaco: &Path,
    arquivo: &Path,
) -> Result<(Arc<ClienteLsp>, Servidor), String> {
    let ext = arquivo
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let servidor = servidor_para(&ext)
        .ok_or_else(|| format!("não há servidor de linguagem para arquivos .{ext}"))?;
    let raiz = raiz_projeto(espaco, arquivo, servidor.marcadores);

    let chave = (raiz.clone(), servidor.linguagem);
    // O lock fica preso durante o início: duas chamadas ao mesmo tempo não sobem dois
    // servidores (o segundo ficaria órfão).
    let mut mapa = pool().lock().await;
    if let Some(c) = mapa.get(&chave) {
        if c.vivo() {
            return Ok((c.clone(), servidor));
        }
        c.encerrar();
    }
    // O pyright e o typescript-language-server do npm são `.cmd` no Windows (defeito 122).
    let programa =
        crate::agentes_externos::programa_padrao(&servidor.comando, &|k| std::env::var(k).ok());
    let cliente = ClienteLsp::iniciar(&programa, &servidor.args, &raiz)
        .await
        .map_err(|e| {
            format!(
                "não deu para iniciar {}: {e}; instale o programa ou configure ZYLOS_LSP_{}",
                servidor.comando,
                servidor.linguagem.to_ascii_uppercase()
            )
        })?;
    mapa.insert(chave, cliente.clone());
    Ok((cliente, servidor))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn caminho_com_espaco_entre_aspas_duplas() {
        let entrada = "\"C:\\Program Files\\ra.exe\" --stdio";
        let (cmd, args) = dividir_comando(entrada).expect("deve analisar corretamente");
        assert_eq!(cmd, "C:\\Program Files\\ra.exe");
        assert_eq!(args, vec!["--stdio"]);
    }

    #[test]
    fn aspas_simples_preserva_espacos() {
        let entrada = "'meu servidor' arg1 arg2";
        let (cmd, args) = dividir_comando(entrada).expect("deve analisar corretamente");
        assert_eq!(cmd, "meu servidor");
        assert_eq!(args, vec!["arg1", "arg2"]);
    }

    #[test]
    fn sem_aspas_funciona_como_antigo() {
        let entrada = "rust-analyzer --stdio --verbose";
        let (cmd, args) = dividir_comando(entrada).expect("deve analisar corretamente");
        assert_eq!(cmd, "rust-analyzer");
        assert_eq!(args, vec!["--stdio", "--verbose"]);
    }

    #[test]
    fn aspas_sem_fechar_retorna_none() {
        let entrada = "\"caminho incompleto --arg";
        assert!(dividir_comando(entrada).is_none());
    }

    #[test]
    fn string_vazia_retorna_none() {
        assert!(dividir_comando("").is_none());
        assert!(dividir_comando("   ").is_none());
    }

    #[test]
    fn barra_invertida_eh_literal_fora_de_aspas() {
        let entrada = "C:\\Users\\dev\\lsp.exe --flag";
        let (cmd, args) = dividir_comando(entrada).expect("deve analisar corretamente");
        assert_eq!(cmd, "C:\\Users\\dev\\lsp.exe");
        assert_eq!(args, vec!["--flag"]);
    }

    fn ambiente(_chave: &str) -> Option<String> {
        None
    }

    #[test]
    fn tabela_e_caixa() {
        let s = servidor_para_com("RS", &ambiente).expect("deve achar rs");
        assert_eq!(s.linguagem, "rust");
        assert_eq!(s.comando, "rust-analyzer");
        assert_eq!(s.args, Vec::<String>::new());
        assert!(servidor_para_com("ZIP", &ambiente).is_none());
    }

    #[test]
    fn override_com_args() {
        let s = servidor_para_com("py", &|ch| {
            (ch == "ZYLOS_LSP_PYTHON").then(|| "meu-lsp --stdio -x".to_string())
        })
        .expect("deve achar py");
        assert_eq!(s.comando, "meu-lsp");
        assert_eq!(s.args, vec!["--stdio".to_string(), "-x".to_string()]);
        // Vazio é ignorado: volta ao padrão.
        let s2 = servidor_para_com("py", &|ch| {
            (ch == "ZYLOS_LSP_PYTHON").then(|| "  ".to_string())
        })
        .expect("deve achar py");
        assert_eq!(s2.comando, "pyright-langserver");
    }

    #[test]
    fn desligado() {
        assert!(servidor_para_com("rs", &|ch| (ch == "ZYLOS_LSP")
            .then(|| "desligado".to_string()))
        .is_none());
        assert!(
            servidor_para_com("rs", &|ch| (ch == "ZYLOS_LSP").then(|| "OFF".to_string())).is_none()
        );
        assert!(
            servidor_para_com("rs", &|ch| (ch == "ZYLOS_LSP").then(|| "não".to_string())).is_none()
        );
    }

    #[test]
    fn raiz_crate_dentro_de_workspace() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let ws = tmp.path().join("ws");
        let crate_ = ws.join("crate-a");
        let src = crate_.join("src");
        fs::create_dir_all(&src).expect("mkdir");
        fs::write(
            ws.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crate-a\"]\n",
        )
        .expect("write");
        fs::write(crate_.join("Cargo.toml"), "[package]\nname = \"a\"\n").expect("write");
        let arq = src.join("main.rs");
        let raiz = raiz_projeto(&ws, &arq, &["Cargo.toml"]);
        assert_eq!(raiz, ws, "deve subir até o workspace com [workspace]");
    }

    #[test]
    fn raiz_sem_marcador_e_arquivo_na_raiz() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let arq = tmp.path().join("main.rs");
        fs::write(&arq, "fn main() {}").expect("write");
        assert_eq!(raiz_projeto(tmp.path(), &arq, &["Cargo.toml"]), tmp.path());
        let arq2 = tmp.path().join("sub").join("x.rs");
        fs::create_dir_all(tmp.path().join("sub")).expect("mkdir");
        assert_eq!(raiz_projeto(tmp.path(), &arq2, &["Cargo.toml"]), tmp.path());
    }

    #[tokio::test]
    async fn extensao_desconhecida_da_erro() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let arq = tmp.path().join("dados.xyz");
        fs::write(&arq, "x").expect("write");
        let r = cliente_para(tmp.path(), &arq).await;
        assert!(r.is_err());
        assert!(r.err().expect("erro").contains(".xyz"));
    }
}
