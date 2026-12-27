//! `zylos-cli desinstalar` (F57.4 e F39.55) e a varredura de restos do `doutor`.
//!
//! Desligar: cria o marcador `parar-daemon` na pasta de dados; o daemon termina a resposta em
//! curso e sai. Configs de outros programas: tira só as entradas `zylos`/`zylos-*` (o resto
//! do arquivo do usuário fica como estava). Pasta de dados: só é apagada com `--apagar-dados`
//! e se provadamente é do zylos (`pasta_e_do_zylos`); pasta apontada por `ZYLOS_DADOS` nunca.
//! A varredura de restos só lê e mostra arquivo e motivo; o que não atrapalha é aviso.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::ValueEnum;
use serde::Serialize;
use serde_json::Value;
use zylos_contrato::instalacao::{MARCADOR_PARAR, SENTINELA_PASTA};

use crate::mcp_inscrever::{arquivo, Cliente};

/// Tira comentários `//` e `/* */` fora de strings e a vírgula antes de `}` ou `]`, para ler
/// com `serde_json` as configs com comentários (VS Code, Zed).
pub fn tirar_comentarios(texto: &str) -> String {
    let mut sem = String::with_capacity(texto.len());
    let mut cs = texto.chars().peekable();
    let mut em_string = false;
    while let Some(c) = cs.next() {
        if em_string {
            sem.push(c);
            match c {
                '\\' => sem.extend(cs.next()),
                '"' => em_string = false,
                _ => {}
            }
            continue;
        }
        match (c, cs.peek()) {
            ('"', _) => {
                em_string = true;
                sem.push(c);
            }
            ('/', Some('/')) => while cs.next_if(|&c| c != '\n').is_some() {},
            ('/', Some('*')) => {
                cs.next();
                let mut antes = ' ';
                for c in cs.by_ref() {
                    if antes == '*' && c == '/' {
                        break;
                    }
                    antes = c;
                }
            }
            ('}' | ']', _) => {
                // Vírgula final: os comentários entre ela e o fecho já saíram de `sem`.
                let fim = sem.trim_end().len();
                if sem[..fim].ends_with(',') {
                    sem.remove(fim - 1);
                }
                sem.push(c);
            }
            _ => sem.push(c),
        }
    }
    sem
}

/// Algo do zylos que ficou na máquina.
#[derive(Debug, Clone, Serialize)]
pub struct Resto {
    pub onde: String,
    pub motivo: String,
    /// Falso = só aviso.
    pub atrapalha: bool,
}

fn raiz(cliente: Cliente) -> &'static str {
    match cliente {
        Cliente::Vscode => "servers",
        Cliente::Zed => "context_servers",
        _ => "mcpServers",
    }
}

fn e_do_zylos(nome: &str) -> bool {
    nome == "zylos" || nome.starts_with("zylos-")
}

/// Entradas `zylos`/`zylos-*` de uma config, com o comando de cada uma (`command`, ou
/// `command.path` no Zed). `Err` = arquivo que não se lê como JSON.
fn entradas_zylos(cliente: Cliente, texto: &str) -> Result<Vec<(String, Option<String>)>, String> {
    let v: Value = serde_json::from_str(&tirar_comentarios(texto))
        .map_err(|e| format!("não deu para ler como JSON: {e}"))?;
    let Some(mapa) = v.get(raiz(cliente)).and_then(Value::as_object) else {
        return Ok(Vec::new());
    };
    Ok(mapa
        .iter()
        .filter(|(n, _)| e_do_zylos(n))
        .map(|(n, e)| {
            let cmd = e["command"]
                .as_str()
                .or_else(|| e["command"]["path"].as_str())
                .map(str::to_string);
            (n.clone(), cmd)
        })
        .collect())
}

/// Configs dos clientes MCP que existem nesta máquina, com o texto ou por que não abriu.
fn configs(
    ambiente: &dyn Fn(&str) -> Option<String>,
    pasta_atual: &Path,
) -> Vec<(Cliente, PathBuf, Result<String, String>)> {
    Cliente::value_variants()
        .iter()
        .filter_map(|&c| {
            let p = arquivo(c, ambiente, pasta_atual).ok()?;
            let texto = match std::fs::read_to_string(&p) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
                r => r.map_err(|e| format!("não deu para abrir: {e}")),
            };
            Some((c, p, texto))
        })
        .collect()
}

/// O pid ainda roda? No Linux olha `/proc`; nos outros sistemas não dá para saber sem código
/// inseguro, então diz que sim (o anúncio velho não vira aviso por engano).
pub fn pid_vivo(pid: u32) -> bool {
    if cfg!(target_os = "linux") {
        Path::new(&format!("/proc/{pid}")).exists()
    } else {
        true
    }
}

/// Varredura só de leitura dos restos do zylos.
pub fn restos(
    ambiente: &dyn Fn(&str) -> Option<String>,
    pasta_atual: &Path,
    dados: &Path,
    existe_binario: &dyn Fn(&Path) -> bool,
    pid_vivo: &dyn Fn(u32) -> bool,
) -> Vec<Resto> {
    let mut achados = Vec::new();
    let mut achar = |onde: &Path, motivo: String, atrapalha: bool| {
        achados.push(Resto {
            onde: onde.display().to_string(),
            motivo,
            atrapalha,
        })
    };
    for (cliente, caminho, texto) in configs(ambiente, pasta_atual) {
        match texto.and_then(|t| entradas_zylos(cliente, &t)) {
            Err(motivo) => achar(&caminho, motivo, false),
            Ok(entradas) => {
                for (nome, cmd) in entradas {
                    // Comando sem caminho (achado no PATH) não dá para conferir aqui.
                    let sumiu =
                        |c: &String| Path::new(c).is_absolute() && !existe_binario(Path::new(c));
                    if let Some(cmd) = cmd.filter(sumiu) {
                        achar(
                            &caminho,
                            format!(
                                "entrada MCP {nome} aponta para um programa que não existe mais: {cmd}"
                            ),
                            true,
                        );
                    }
                }
            }
        }
        let (Some(pasta), Some(nome)) = (caminho.parent(), caminho.file_name()) else {
            continue;
        };
        let prefixo = format!("{}.bak", nome.to_string_lossy());
        for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy().starts_with(&prefixo) {
                achar(
                    &e.path(),
                    "cópia de segurança deixada pelo zylos".into(),
                    false,
                );
            }
        }
    }
    let atualizacao = dados.join("atualizacao");
    for e in std::fs::read_dir(&atualizacao)
        .into_iter()
        .flatten()
        .flatten()
    {
        let nome = e.file_name().to_string_lossy().into_owned();
        if nome.ends_with(".recusado") {
            achar(&e.path(), "binário de atualização recusado".into(), false);
        } else if nome == "troca.json" {
            achar(
                &e.path(),
                "troca de versão pela metade (o daemon arruma ao subir)".into(),
                false,
            );
        }
    }
    let anuncio = dados.join("gateway.json");
    let pid = std::fs::read_to_string(&anuncio)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["pid"].as_u64())
        .and_then(|p| u32::try_from(p).ok());
    if pid.is_some_and(|p| !pid_vivo(p)) {
        achar(&anuncio, "anúncio de gateway antigo".into(), false);
    }
    achados
}

pub fn formatar_restos(restos: &[Resto]) -> String {
    let mut s = String::from("\nRestos de instalações\n");
    if restos.is_empty() {
        s.push_str("  nenhum resto encontrado\n");
        return s;
    }
    for r in restos {
        let marca = if r.atrapalha { "!!" } else { "aviso" };
        s.push_str(&format!("  [{marca}] {}: {}\n", r.onde, r.motivo));
    }
    if restos.iter().any(|r| r.atrapalha) {
        s.push_str("       rode: zylos-cli desinstalar (mostra o plano; --sim aplica)\n");
    }
    s
}

/// A pasta pode ser apagada? Só se não veio de `ZYLOS_DADOS`, chama `.zylos`, tem o arquivo
/// sentinela que o daemon grava, não é link simbólico e não é a casa do usuário nem acima
/// dela.
pub fn pasta_e_do_zylos(
    pasta: &Path,
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Result<(), String> {
    if ambiente("ZYLOS_DADOS").is_some_and(|v| !v.trim().is_empty()) {
        return Err("pasta apontada pela variável ZYLOS_DADOS: nunca é apagada".into());
    }
    if pasta.file_name().is_none_or(|n| n != ".zylos") {
        return Err("o nome da pasta não é .zylos".into());
    }
    if let Some(casa) = ambiente("USERPROFILE").or_else(|| ambiente("HOME")) {
        if Path::new(&casa).starts_with(pasta) {
            return Err("é a pasta do usuário ou fica acima dela".into());
        }
    }
    match std::fs::symlink_metadata(pasta) {
        Ok(m) if m.file_type().is_symlink() => return Err("é um link simbólico".into()),
        Ok(m) if !m.is_dir() => return Err("não é uma pasta".into()),
        Ok(_) => {}
        Err(e) => return Err(format!("não deu para olhar a pasta: {e}")),
    }
    if !pasta.join(SENTINELA_PASTA).is_file() {
        return Err(format!(
            "falta o arquivo {SENTINELA_PASTA} que prova que a pasta é do zylos"
        ));
    }
    Ok(())
}

/// O que `desinstalar` vai fazer.
#[derive(Debug, Serialize)]
pub struct Plano {
    pub parar_daemon: bool,
    /// (cliente, arquivo de config, entradas do zylos)
    pub entradas_mcp: Vec<(String, PathBuf, Vec<String>)>,
    /// (cliente, arquivo, motivo) das configs que podem ter o zylos e não deu para ler.
    pub nao_lidas: Vec<(String, PathBuf, String)>,
    pub apagar_pasta: Option<PathBuf>,
    /// Por que a pasta de dados fica.
    pub pasta_mantida: Option<String>,
    /// Com `--sem-copia`, a pasta é apagada de verdade; sem ele, é renomeada para
    /// `<pasta>.apagada-<AAAAMMDD-HHMMSS>`.
    pub sem_copia: bool,
}

fn comando_do_zylos(cmd: &str) -> bool {
    Path::new(cmd)
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with("zylos"))
}

fn nome_cliente(c: Cliente) -> String {
    c.to_possible_value()
        .map(|v| v.get_name().to_string())
        .unwrap_or_default()
}

pub fn planejar(
    ambiente: &dyn Fn(&str) -> Option<String>,
    pasta_atual: &Path,
    dados: &Path,
    apagar_dados: bool,
    sem_copia: bool,
) -> Plano {
    let mut entradas_mcp = Vec::new();
    let mut nao_lidas = Vec::new();
    for (c, p, texto) in configs(ambiente, pasta_atual) {
        // Arquivo quebrado que nem cita o zylos não tem entrada para tirar.
        let cita = texto.as_ref().map_or(true, |t| t.contains("zylos"));
        match texto.and_then(|t| entradas_zylos(c, &t)) {
            Ok(entradas) => {
                // Só as que o `mcp inscrever` gravaria: comando é um programa do zylos.
                let nomes: Vec<String> = entradas
                    .into_iter()
                    .filter(|(_, cmd)| cmd.as_deref().is_some_and(comando_do_zylos))
                    .map(|(n, _)| n)
                    .collect();
                if !nomes.is_empty() {
                    entradas_mcp.push((nome_cliente(c), p, nomes));
                }
            }
            Err(motivo) if cita => nao_lidas.push((nome_cliente(c), p, motivo)),
            Err(_) => {}
        }
    }
    let (apagar_pasta, pasta_mantida) = match (apagar_dados, dados.exists()) {
        (_, false) => (None, None),
        (false, true) => (None, Some("use --apagar-dados para apagar".into())),
        (true, true) => match pasta_e_do_zylos(dados, ambiente) {
            Ok(()) => (Some(dados.to_path_buf()), None),
            Err(motivo) => (None, Some(motivo)),
        },
    };
    Plano {
        parar_daemon: dados.exists(),
        entradas_mcp,
        nao_lidas,
        apagar_pasta,
        pasta_mantida,
        sem_copia,
    }
}

fn formatar_plano(p: &Plano) -> String {
    let mut s = String::from("Plano da desinstalação\n");
    if p.parar_daemon {
        s.push_str("  desligar o daemon (termina a resposta em curso)\n");
    }
    for (cliente, arquivo, nomes) in &p.entradas_mcp {
        s.push_str(&format!(
            "  tirar {} de {cliente} ({}); o resto do arquivo fica\n",
            nomes.join(", "),
            arquivo.display()
        ));
    }
    for (cliente, arquivo, motivo) in &p.nao_lidas {
        s.push_str(&format!(
            "  [atenção] {cliente} ({}): {motivo}; se o zylos estiver lá, tire à mão\n",
            arquivo.display()
        ));
    }
    match (&p.apagar_pasta, &p.pasta_mantida) {
        (Some(pasta), _) if p.sem_copia => {
            s.push_str(&format!("  apagar {} de vez, sem cópia\n", pasta.display()));
        }
        (Some(pasta), _) => s.push_str(&format!(
            "  guardar {} em {}.apagada-<AAAAMMDD-HHMMSS> (pode apagar à mão depois)\n",
            pasta.display(),
            pasta.display()
        )),
        (None, Some(motivo)) => s.push_str(&format!("  a pasta de dados fica: {motivo}\n")),
        (None, None) => {}
    }
    s
}

/// Tira a pasta de dados: renomeia para o irmão `<pasta>.apagada-<AAAAMMDD-HHMMSS>` e
/// devolve o novo caminho, ou apaga de verdade se `sem_copia`.
fn tirar_pasta(pasta: &Path, sem_copia: bool) -> std::io::Result<Option<PathBuf>> {
    if sem_copia {
        std::fs::remove_dir_all(pasta)?;
        return Ok(None);
    }
    let guardada = PathBuf::from(format!(
        "{}.apagada-{}",
        pasta.display(),
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    ));
    std::fs::rename(pasta, &guardada)?;
    Ok(Some(guardada))
}

/// Espera até `prazo` o anúncio do gateway sumir (o daemon apaga ao sair).
fn esperar_sumir(anuncio: &Path, prazo: Duration) -> bool {
    let fim = Instant::now() + prazo;
    while anuncio.exists() {
        if Instant::now() >= fim {
            return false;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    true
}

pub async fn desinstalar(sim: bool, apagar_dados: bool, sem_copia: bool, json: bool) -> Result<()> {
    let ambiente = |k: &str| std::env::var(k).ok();
    let pasta_atual = std::env::current_dir()?;
    let dados = zylos_pensar::casa_zylos(&ambiente);
    let plano = planejar(&ambiente, &pasta_atual, &dados, apagar_dados, sem_copia);
    if json {
        println!("{}", serde_json::to_string_pretty(&plano)?);
    } else {
        print!("{}", formatar_plano(&plano));
    }
    if !sim {
        println!("nada foi mudado; rode de novo com --sim");
        return Ok(());
    }

    // O daemon anuncia na mesma pasta de dados.
    let anuncio = dados.join("gateway.json");
    if plano.parar_daemon && anuncio.exists() {
        std::fs::write(dados.join(MARCADOR_PARAR), "")?;
        if !esperar_sumir(&anuncio, Duration::from_secs(30)) {
            let _ = std::fs::remove_file(dados.join(MARCADOR_PARAR));
            anyhow::bail!(
                "o zylos ainda está rodando depois de 30 s; nada foi tirado. Feche o zylos \
                 (ou `zylos-daemon parar`) e rode de novo"
            );
        }
        println!("daemon desligado");
    }
    let mut ficaram: Vec<String> = plano
        .nao_lidas
        .iter()
        .map(|(_, arq, _)| arq.display().to_string())
        .collect();
    for (nome_c, arq, nomes) in &plano.entradas_mcp {
        let Some(&cliente) = Cliente::value_variants()
            .iter()
            .find(|&&c| nome_cliente(c) == *nome_c)
        else {
            continue;
        };
        for nome in nomes {
            let bot = nome.strip_prefix("zylos-");
            if let Err(e) = crate::mcp_inscrever::inscrever(cliente, bot, true, Some(arq.clone())) {
                println!(
                    "[aviso] não deu para tirar {nome} de {}: {e}",
                    arq.display()
                );
                ficaram.push(arq.display().to_string());
            }
        }
    }
    let daemon = std::env::current_exe()?.with_file_name(if cfg!(windows) {
        "zylos-daemon.exe"
    } else {
        "zylos-daemon"
    });
    if daemon.is_file() {
        match std::process::Command::new(&daemon).arg("remover").output() {
            Ok(s) if s.status.success() => print!("{}", String::from_utf8_lossy(&s.stdout)),
            Ok(s) => println!(
                "[aviso] zylos-daemon remover falhou: {}",
                String::from_utf8_lossy(&s.stderr).trim()
            ),
            Err(e) => println!("[aviso] não deu para rodar zylos-daemon remover: {e}"),
        }
    }
    if let Some(pasta) = &plano.apagar_pasta {
        // Confere de novo: entre o plano e agora a pasta pode ter mudado.
        pasta_e_do_zylos(pasta, &ambiente).map_err(anyhow::Error::msg)?;
        match tirar_pasta(pasta, plano.sem_copia)? {
            Some(guardada) => println!(
                "pasta guardada em {} (pode apagar à mão)",
                guardada.display()
            ),
            None => println!("apagada {}", pasta.display()),
        }
    }
    print!(
        "{}",
        formatar_restos(&restos(
            &ambiente,
            &pasta_atual,
            &dados,
            &|p| p.exists(),
            &pid_vivo
        ))
    );
    ficaram.dedup();
    anyhow::ensure!(
        ficaram.is_empty(),
        "a desinstalação não terminou: o zylos pode continuar em {}. Tire a entrada à mão",
        ficaram.join(", ")
    );
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn casa(tmp: &TempDir) -> impl Fn(&str) -> Option<String> + '_ {
        move |k| (k == "HOME").then(|| tmp.path().display().to_string())
    }

    #[test]
    fn tira_comentarios_e_virgula_final() {
        let t = "{\n // nota\n \"a\": \"http://x//y\", /* b */\n \"c\": [1, 2,],\n}";
        let v: Value = serde_json::from_str(&tirar_comentarios(t)).unwrap();
        assert_eq!(v["a"], "http://x//y");
        assert_eq!(v["c"], serde_json::json!([1, 2]));
        assert_eq!(
            tirar_comentarios(r#"{"a":"x\"//,}"}"#),
            r#"{"a":"x\"//,}"}"#
        );
        // Defeito 214: comentário entre a vírgula final e o fecho.
        for t in [
            "{\"a\": [1, /* x */ ], /* y */\n}",
            "{\"a\": [1, // x\n], // y\n /* z */ }",
        ] {
            let v: Value = serde_json::from_str(&tirar_comentarios(t)).unwrap();
            assert_eq!(v, serde_json::json!({"a": [1]}), "{t}");
        }
    }

    #[test]
    fn tira_o_zylos_com_virgula_final_e_comentario() {
        // Defeito 214: o arquivo era dado como ilegível e o zylos ficava lá.
        let tmp = TempDir::new().unwrap();
        let cfg = tmp.path().join(".cursor/mcp.json");
        fs::create_dir_all(cfg.parent().unwrap()).unwrap();
        fs::write(
            &cfg,
            "{\n  \"mcpServers\": {\n    \"meu\": {\"command\": \"y\"},\n    \"zylos\": {\"command\": \"/bin/zylos-cli\"}, /* fim */\n  }, /* outro */\n}\n",
        )
        .unwrap();
        let p = planejar(
            &casa(&tmp),
            tmp.path(),
            &tmp.path().join("nada"),
            false,
            false,
        );
        assert!(p.nao_lidas.is_empty(), "{p:?}");
        assert_eq!(p.entradas_mcp[0].2, ["zylos"]);
        crate::mcp_inscrever::inscrever(Cliente::Cursor, None, true, Some(cfg.clone())).unwrap();
        let depois = fs::read_to_string(&cfg).unwrap();
        assert!(entradas_zylos(Cliente::Cursor, &depois).unwrap().is_empty());
        assert!(
            !depois.contains("zylos-cli") && depois.contains("\"meu\""),
            "{depois}"
        );
    }

    #[test]
    fn config_quebrada_que_cita_o_zylos_entra_no_plano() {
        let tmp = TempDir::new().unwrap();
        let cfg = tmp.path().join(".cursor/mcp.json");
        fs::create_dir_all(cfg.parent().unwrap()).unwrap();
        let plano = |texto: &[u8]| {
            fs::write(&cfg, texto).unwrap();
            planejar(
                &casa(&tmp),
                tmp.path(),
                &tmp.path().join("nada"),
                false,
                false,
            )
        };
        let p = plano(b"{\"mcpServers\": {\"zylos\": ");
        assert_eq!(p.nao_lidas.len(), 1, "{p:?}");
        assert!(formatar_plano(&p).contains("[atenção] cursor"));
        // Nem é texto: não dá para saber, então avisa.
        assert_eq!(plano(b"\xff\xfe").nao_lidas.len(), 1);
        assert!(plano(b"{\"mcpServers\": ").nao_lidas.is_empty());
    }

    #[test]
    fn acha_entrada_do_zylos_sem_programa_e_ignora_outras() {
        let tmp = TempDir::new().unwrap();
        // Caminho absoluto nos dois sistemas (no Windows "/x" não é absoluto).
        let sumiu = tmp.path().join("sumiu").display().to_string();
        let cfg = serde_json::json!({"mcpServers": {
            "zylos": {"command": sumiu},
            "zylos-b": {"command": "zylos-cli"},
            "outro": {"command": tmp.path().join("tambem").display().to_string()},
        }});
        fs::write(tmp.path().join(".claude.json"), cfg.to_string()).unwrap();
        fs::write(tmp.path().join(".claude.json.bak-1"), "{}").unwrap();
        let r = restos(
            &casa(&tmp),
            tmp.path(),
            tmp.path(),
            &|p| p.exists(),
            &|_| true,
        );
        assert_eq!(r.len(), 2, "{r:?}");
        assert!(r[0].atrapalha && r[0].motivo.contains("entrada MCP zylos"));
        assert!(!r[1].atrapalha && r[1].motivo.contains("cópia de segurança"));
        let texto = formatar_restos(&r);
        assert!(texto.contains("[!!]") && texto.contains("desinstalar"));
    }

    #[test]
    fn avisa_recusado_troca_e_anuncio_velho() {
        let tmp = TempDir::new().unwrap();
        let at = tmp.path().join("atualizacao");
        fs::create_dir_all(&at).unwrap();
        fs::write(at.join("zylos-gateway.recusado"), "").unwrap();
        fs::write(at.join("troca.json"), "{}").unwrap();
        fs::write(tmp.path().join("gateway.json"), r#"{"pid": 4242}"#).unwrap();
        let r = restos(&casa(&tmp), tmp.path(), tmp.path(), &|_| true, &|_| false);
        assert_eq!(r.len(), 3, "{r:?}");
        assert!(r.iter().all(|x| !x.atrapalha));
    }

    #[test]
    fn so_apaga_pasta_provadamente_do_zylos() {
        let tmp = TempDir::new().unwrap();
        let amb = casa(&tmp);
        let dados = tmp.path().join(".zylos");
        fs::create_dir_all(&dados).unwrap();
        assert!(pasta_e_do_zylos(&dados, &amb)
            .unwrap_err()
            .contains("falta"));
        fs::write(dados.join(SENTINELA_PASTA), "").unwrap();
        assert!(pasta_e_do_zylos(&dados, &amb).is_ok());
        let outra = tmp.path().join("dados");
        fs::create_dir_all(&outra).unwrap();
        fs::write(outra.join(SENTINELA_PASTA), "").unwrap();
        assert!(pasta_e_do_zylos(&outra, &amb).is_err());
        let var = |k: &str| (k == "ZYLOS_DADOS").then(|| dados.display().to_string());
        assert!(pasta_e_do_zylos(&dados, &var)
            .unwrap_err()
            .contains("ZYLOS_DADOS"));
        // A casa do usuário chamada .zylos, com sentinela, também não.
        let casa_zylos = |k: &str| (k == "HOME").then(|| dados.display().to_string());
        assert!(pasta_e_do_zylos(&dados, &casa_zylos).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_nao_e_apagado() {
        let tmp = TempDir::new().unwrap();
        let real = tmp.path().join("real");
        fs::create_dir_all(&real).unwrap();
        fs::write(real.join(SENTINELA_PASTA), "").unwrap();
        let link = tmp.path().join(".zylos");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert!(pasta_e_do_zylos(&link, &casa(&tmp))
            .unwrap_err()
            .contains("link"));
    }

    #[test]
    fn plano_tira_so_o_zylos_e_mantem_pasta_da_variavel() {
        let tmp = TempDir::new().unwrap();
        let cursor = tmp.path().join(".cursor/mcp.json");
        fs::create_dir_all(cursor.parent().unwrap()).unwrap();
        fs::write(
            &cursor,
            r#"{"mcpServers":{"zylos":{"command":"/bin/zylos-cli"},"zylos-b1":{"command":"zylos-cli.exe"},"zylos-meu":{"command":"node"},"outro":{}}}"#,
        )
        .unwrap();
        let dados = tmp.path().join(".zylos");
        fs::create_dir_all(&dados).unwrap();
        fs::write(dados.join(SENTINELA_PASTA), "").unwrap();
        let p = planejar(&casa(&tmp), tmp.path(), &dados, true, false);
        assert_eq!(p.entradas_mcp.len(), 1);
        assert_eq!(p.entradas_mcp[0].0, "cursor");
        assert_eq!(p.entradas_mcp[0].2, ["zylos", "zylos-b1"]);
        assert_eq!(p.apagar_pasta.as_deref(), Some(dados.as_path()));

        let var = |k: &str| match k {
            "HOME" => Some(tmp.path().display().to_string()),
            "ZYLOS_DADOS" => Some(dados.display().to_string()),
            _ => None,
        };
        let p = planejar(&var, tmp.path(), &dados, true, false);
        assert!(p.apagar_pasta.is_none());
        assert!(p.pasta_mantida.unwrap().contains("ZYLOS_DADOS"));
        let p = planejar(&casa(&tmp), tmp.path(), &dados, false, false);
        assert!(p.pasta_mantida.unwrap().contains("--apagar-dados"));
    }

    #[test]
    fn a_pasta_de_dados_e_guardada_ao_lado_salvo_com_sem_copia() {
        let tmp = TempDir::new().unwrap();
        let dados = tmp.path().join(".zylos");
        fs::create_dir_all(&dados).unwrap();
        fs::write(dados.join("a.db"), "dados").unwrap();
        let guardada = tirar_pasta(&dados, false).unwrap().unwrap();
        assert!(!dados.exists());
        assert_eq!(fs::read_to_string(guardada.join("a.db")).unwrap(), "dados");
        assert_eq!(tirar_pasta(&guardada, true).unwrap(), None);
        assert!(!guardada.exists());
    }

    #[test]
    fn tirar_a_entrada_mantem_o_resto_do_arquivo() {
        // F39.55: desinstalar não apaga a config do usuário.
        let tmp = TempDir::new().unwrap();
        let cfg = tmp.path().join("mcp.json");
        fs::write(
            &cfg,
            "{\n  // meu comentário\n  \"mcpServers\": {\n    \"zylos\": {\"command\": \"x\"},\n    \"meu\": {\"command\": \"y\"}\n  }\n}\n",
        )
        .unwrap();
        crate::mcp_inscrever::inscrever(Cliente::Cursor, None, true, Some(cfg.clone())).unwrap();
        let depois = fs::read_to_string(&cfg).unwrap();
        assert!(depois.contains("// meu comentário") && depois.contains("\"meu\""));
        assert!(entradas_zylos(Cliente::Cursor, &depois).unwrap().is_empty());
    }

    // F39.55: a desinstalação tira só a entrada do zylos, em todo cliente.
    // Cada caso: arquivo com comentário (onde o formato aceita), outro servidor
    // MCP e uma preferência da pessoa; inscreve o zylos, desinstala e confere
    // que só a entrada do zylos sumiu.
    #[test]
    fn desinstalar_tira_so_o_zylos_em_todos_os_clientes() {
        // (cliente, chave onde ficam os servidores)
        let casos = [
            (Cliente::ClaudeCode, "mcpServers"),
            (Cliente::ClaudeDesktop, "mcpServers"),
            (Cliente::Cursor, "mcpServers"),
            (Cliente::Vscode, "servers"),
            (Cliente::Zed, "context_servers"),
        ];
        for (cliente, raiz) in casos {
            let tmp = TempDir::new().unwrap();
            let cfg = tmp.path().join("config.json");
            let original = format!(
                "{{\n  // minha preferência\n  \"tema\": \"meu-valor\",\n  \"{raiz}\": {{\n    \"meu-servidor\": {{\"command\": \"meu-bin\"}}\n  }}\n}}\n"
            );
            fs::write(&cfg, &original).unwrap();

            crate::mcp_inscrever::inscrever(cliente, None, false, Some(cfg.clone())).unwrap();
            let inscrito = fs::read_to_string(&cfg).unwrap();
            assert!(inscrito.contains("\"zylos\""), "{cliente:?}: {inscrito}");

            crate::mcp_inscrever::inscrever(cliente, None, true, Some(cfg.clone())).unwrap();
            let depois = fs::read_to_string(&cfg).unwrap();
            assert!(!depois.contains("\"zylos\""), "{cliente:?}: {depois}");
            assert!(depois.contains("\"meu-servidor\""), "{cliente:?}: {depois}");
            assert!(depois.contains("\"meu-valor\""), "{cliente:?}: {depois}");
            assert!(
                depois.contains("// minha preferência"),
                "{cliente:?}: {depois}"
            );
            assert!(
                entradas_zylos(cliente, &depois).unwrap().is_empty(),
                "{cliente:?}"
            );
        }
    }

    #[test]
    fn desinstalar_sem_zylos_deixa_o_arquivo_byte_a_byte() {
        // F39.55: arquivo que nunca teve o zylos não muda nem um byte.
        let tmp = TempDir::new().unwrap();
        let cfg = tmp.path().join("mcp.json");
        let original = "{\n // meu comentário\n \"mcpServers\": {\n \"meu\": {\"command\": \"y\"}\n },\n \"tema\": \"meu-valor\"\n}\n";
        fs::write(&cfg, original).unwrap();
        crate::mcp_inscrever::inscrever(Cliente::Cursor, None, true, Some(cfg.clone())).unwrap();
        assert_eq!(fs::read(&cfg).unwrap(), original.as_bytes());
    }
}
