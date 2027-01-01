//! `zylos-cli doutor` e `zylos-cli sandbox ...` (F17.8): diagnóstico dos executores de código
//! nesta máquina e preparo do que falta. Roda localmente, sem precisar do gateway.

use clap::Subcommand;
use serde_json::Value;
use zylos_ferramentas::agentes_externos;
use zylos_ferramentas::codigo::{self, OpcoesCodigo};
use zylos_sandbox::executor_wasm::ExecutorWasm;
use zylos_sandbox::executor_wsl::ExecutorWsl;

#[derive(Subcommand)]
pub enum SandboxAcao {
    /// Baixa os runtimes WebAssembly (Python e JavaScript) agora, conferindo o hash
    BaixarRuntimes,
    /// Windows: cria a distro WSL `zylos-sandbox` (Alpine, sem discos do Windows, sem interop)
    PrepararWsl {
        /// Usa este .tar.gz do Alpine minirootfs em vez de baixar (máquina sem internet)
        #[arg(long)]
        tar: Option<std::path::PathBuf>,
    },
}

fn opcoes() -> OpcoesCodigo {
    OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok())
}

/// Texto do diagnóstico (separado para teste).
pub fn formatar(v: &Value) -> String {
    let mut s = String::from("Execução de código\n");
    let escada: Vec<&str> = v["escada"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    s.push_str(&format!(
        "  ordem (ZYLOS_CODIGO_EXECUTORES): {}\n\n",
        escada.join(" → ")
    ));
    for i in v["executores"].as_array().into_iter().flatten() {
        let ok = i["disponivel"].as_bool().unwrap_or(false);
        let nome = i["nome"].as_str().unwrap_or("?");
        let fora = if i["ordem"].is_null() {
            " (fora da escada)"
        } else {
            ""
        };
        s.push_str(&format!(
            "  {} {nome}{fora}: {}\n",
            if ok { "[ok]" } else { "[--]" },
            i["detalhe"].as_str().unwrap_or("")
        ));
        if let Some(r) = i["como_resolver"].as_str() {
            s.push_str(&format!("       como ligar: {r}\n"));
        }
        let c = &i["capacidades"];
        s.push_str(&format!(
            "       roda: {}; isolamento {}; {}\n",
            c["linguagens"]
                .as_array()
                .map(|a| a
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", "))
                .unwrap_or_default(),
            c["isolamento"].as_str().unwrap_or("?"),
            c["observacao"].as_str().unwrap_or("")
        ));
    }
    s.push_str("\n  quem roda cada linguagem agora:\n");
    for l in ["python", "javascript", "bash"] {
        s.push_str(&format!(
            "    {l}: {}\n",
            v["escolhido_por_linguagem"][l].as_str().unwrap_or("nenhum")
        ));
    }
    s.push_str(&format!(
        "\n  {}\n",
        v["recomendacao"].as_str().unwrap_or("")
    ));
    if let Some(ags) = v["agentes_externos"].as_array() {
        s.push_str("\nAgentes de código (codigo.delegar_*)\n");
        for a in ags {
            let ok = a["instalado"].as_bool().unwrap_or(false);
            s.push_str(&format!(
                "  {} {}{}: {}\n",
                if ok { "[ok]" } else { "[--]" },
                a["nome"].as_str().unwrap_or("?"),
                a["versao"]
                    .as_str()
                    .map(|v| format!(" {v}"))
                    .unwrap_or_default(),
                a["detalhe"].as_str().unwrap_or("")
            ));
            if let Some(r) = a["como_resolver"].as_str() {
                s.push_str(&format!("       como ligar: {r}\n"));
            }
        }
    }
    s
}

/// F57.2: confere cada banco do zylos e, com `curar`, conserta. Devolve o JSON da seção.
fn bancos(curar: bool) -> Value {
    use zylos_migracoes::saude::{self, Cura, Estado};
    let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
    let carimbo = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let mut v = serde_json::Map::new();
    if curar {
        match saude::guardar_orfaos(&casa, &carimbo) {
            Ok(movidos) if !movidos.is_empty() => {
                v.insert("orfaos_guardados".into(), movidos.len().into());
            }
            Ok(_) => {}
            Err(e) => {
                v.insert("erro_orfaos".into(), e.to_string().into());
            }
        }
    }
    let mut lista = Vec::new();
    for banco in saude::bancos(&casa) {
        let estado = match saude::conferir(&banco) {
            Estado::Ok => "ok".to_string(),
            Estado::Corrompido(l) => format!("com defeito: {}", l.join("; ")),
            Estado::Ilegivel(e) => format!("ilegível: {e}"),
        };
        let mut item = serde_json::json!({"banco": banco.display().to_string(), "estado": estado});
        if curar && estado != "ok" {
            item["cura"] = match saude::curar(&banco, &carimbo) {
                Ok(Cura::Nada) => "nada a fazer".into(),
                Ok(Cura::Copiado { backup }) => {
                    format!("curado; original em {}", backup.display()).into()
                }
                Ok(Cura::Recriar { backup }) => format!(
                    "não deu para copiar; original em {} e o zylos recria vazio",
                    backup.display()
                )
                .into(),
                Ok(Cura::EmUso) => "em uso: feche o zylos e rode de novo".into(),
                Err(e) => format!("falhou: {e}").into(),
            };
        }
        lista.push(item);
    }
    v.insert("bancos".into(), lista.into());
    Value::Object(v)
}

/// F57.5: prova cada gancho aprovado (pedido de exemplo, pasta pessoal temporária) e mede o
/// custo. Devolve o JSON da seção.
async fn ganchos() -> Value {
    use zylos_ganchos::prova;
    let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
    let ap = match zylos_ganchos::Aprovacoes::abrir(&zylos_ganchos::arquivo_aprovacoes(&casa)) {
        Ok(a) => a,
        Err(e) => return serde_json::json!({"erro": e}),
    };
    let mut fontes = vec![zylos_ganchos::normalizar(&casa.join("ganchos.toml"))];
    for f in ap.fontes() {
        let p = std::path::PathBuf::from(f);
        if !fontes.contains(&p) {
            fontes.push(p);
        }
    }
    let (carregados, avisos) = zylos_ganchos::Ganchos::carregar(&fontes, &ap);
    let lista: Vec<_> = carregados
        .lista()
        .iter()
        .cloned()
        .map(|g| prova::para_prova(g, std::time::Duration::from_secs(30)))
        .collect();
    let provas = prova::provar_todos(&lista, &std::env::temp_dir()).await;
    serde_json::json!({"provas": provas, "avisos": avisos})
}

fn formatar_ganchos(v: &Value) -> String {
    let mut s = String::from("\nGanchos\n");
    if let Some(e) = v["erro"].as_str() {
        s.push_str(&format!("  [!!] não consegui ler as aprovações: {e}\n"));
        return s;
    }
    let provas = v["provas"].as_array().cloned().unwrap_or_default();
    if provas.is_empty() {
        s.push_str("  nenhum gancho aprovado (nada a provar)\n");
    }
    for p in &provas {
        let situacao = p["veredito"]["situacao"].as_str().unwrap_or("?");
        let marca = match situacao {
            "ok" => "ok",
            "lento" => "LENTO",
            "nao_provado" => "--",
            _ => "FAIL",
        };
        let custo = p["custo_ms"]
            .as_f64()
            .map(|c| format!(" (+{c:.0} ms)"))
            .unwrap_or_default();
        s.push_str(&format!(
            "  [{marca}] {} em {}{custo}\n",
            p["nome"].as_str().unwrap_or("?"),
            p["evento"].as_str().unwrap_or("?")
        ));
        if let Some(m) = p["veredito"]["motivo"].as_str() {
            s.push_str(&format!("       {m}\n"));
        }
    }
    for a in v["avisos"].as_array().into_iter().flatten() {
        s.push_str(&format!("  aviso: {}\n", a.as_str().unwrap_or("?")));
    }
    s
}

fn formatar_bancos(v: &Value) -> String {
    let mut s = String::from("\nBancos do zylos\n");
    for b in v["bancos"].as_array().into_iter().flatten() {
        let estado = b["estado"].as_str().unwrap_or("?");
        let marca = if estado == "ok" { "ok" } else { "!!" };
        s.push_str(&format!(
            "  [{marca}] {}: {estado}\n",
            b["banco"].as_str().unwrap_or("?")
        ));
        if let Some(c) = b["cura"].as_str() {
            s.push_str(&format!("       cura: {c}\n"));
        } else if estado != "ok" {
            s.push_str("       rode: zylos-cli doutor --curar (com o zylos fechado)\n");
        }
    }
    if let Some(n) = v["orfaos_guardados"].as_u64() {
        s.push_str(&format!(
            "  {n} arquivos -wal/-shm sem banco guardados em orfao-<data>\n"
        ));
    }
    s
}

/// F57.4: o que sobrou de instalações do zylos (só lê).
fn cerebro() -> Vec<zylos_agente::degradacao::Queda> {
    let ambiente = |n: &str| std::env::var(n).ok();
    let pasta = zylos_pensar::casa_zylos(&ambiente);
    zylos_agente::degradacao::gravadas(&pasta)
}

fn formatar_cerebro(quedas: &[zylos_agente::degradacao::Queda]) -> String {
    if quedas.is_empty() {
        return "cérebro: tudo no ar\n".to_string();
    }
    quedas
        .iter()
        .map(|q| {
            format!(
                "cérebro: {} caiu ({}) desde {} ({} vez(es))\n",
                q.modulo, q.motivo, q.desde, q.vezes
            )
        })
        .collect()
}

fn restos() -> Vec<crate::desinstalar::Resto> {
    let ambiente = |k: &str| std::env::var(k).ok();
    crate::desinstalar::restos(
        &ambiente,
        &std::env::current_dir().unwrap_or_default(),
        &zylos_pensar::casa_zylos(&ambiente),
        &|p| p.exists(),
        &crate::desinstalar::pid_vivo,
    )
}

/// 63.3: prova de vida de cada bot. A lista de modelos responde 200 até com chave revogada;
/// só o eco da palavra-senha prova que o modelo do bot responde de verdade.
pub async fn provar_bots(
    cfg: &zylos_pensar::Config,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Value {
    let mut lista = Vec::new();
    for bot in zylos_pensar::bots::listar(&cfg.pasta_bots) {
        let mut item = serde_json::json!({"bot": bot.nome});
        match zylos_pensar::preparar(cfg, ambiente, &bot.nome) {
            Err(e) => {
                item["viva"] = false.into();
                item["detalhe"] = format!("não preparei o bot: {e}").into();
            }
            Ok(p) => {
                item["provedor"] = p.provedor.nome.clone().into();
                item["modelo"] = p.modelo.clone().into();
                let prova = zylos_pensar::prova_vida::provar(
                    &p.provedor,
                    &p.modelo,
                    &p.chave,
                    p.tempo_limite.min(std::time::Duration::from_secs(60)),
                )
                .await;
                let (viva, detalhe) = match prova {
                    Ok(pv) => (pv.viva(), format!("{pv:?}")),
                    Err(e) => (false, format!("{e:?}")),
                };
                // Por garantia, a chave nunca sai no detalhe, venha o erro de onde vier.
                let chave = p.chave.expor();
                let detalhe = if chave.len() >= 4 {
                    detalhe.replace(chave, "***")
                } else {
                    detalhe
                };
                item["viva"] = viva.into();
                item["detalhe"] = detalhe.chars().take(300).collect::<String>().into();
            }
        }
        lista.push(item);
    }
    Value::Array(lista)
}

fn formatar_provas(v: &Value) -> String {
    let mut s = String::from("\nProva de vida dos bots\n");
    let provas = v.as_array().cloned().unwrap_or_default();
    if provas.is_empty() {
        s.push_str("  nenhum bot\n");
    }
    for p in &provas {
        let marca = if p["viva"].as_bool() == Some(true) {
            "ok"
        } else {
            "FAIL"
        };
        s.push_str(&format!(
            "  [{marca}] {} ({}/{})\n",
            p["bot"].as_str().unwrap_or("?"),
            p["provedor"].as_str().unwrap_or("-"),
            p["modelo"].as_str().unwrap_or("-"),
        ));
        if marca != "ok" {
            s.push_str(&format!(
                "       {}\n",
                p["detalhe"].as_str().unwrap_or("?")
            ));
        }
    }
    s
}

/// F39.30: em que pé está cada servidor de modelo desta máquina ou da rede (os provedores sem
/// chave). Só consulta, com prazo curto: não acorda nem interrompe quem está carregando.
async fn modelos_locais(
    cfg: &zylos_pensar::Config,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Value {
    use zylos_pensar::ciclo_local;
    let lista = match zylos_pensar::listar_provedores(cfg, ambiente) {
        Ok(l) => l,
        Err(e) => return serde_json::json!({"erro": e.to_string()}),
    };
    // Cliente próprio: o da CLI leva o token do gateway, que não é para estes servidores.
    let cliente = reqwest::Client::new();
    // Todos ao mesmo tempo: no Windows, uma porta fechada leva uns 2 s para responder.
    let consultas: Vec<_> = lista
        .into_iter()
        .filter(|p| p.nome_chave.is_none())
        .map(|p| {
            let cliente = cliente.clone();
            tokio::spawn(async move {
                let motor = ciclo_local::motor_do_provedor(&p.nome, &p.endereco);
                let estado = ciclo_local::estado(&cliente, &p.endereco, motor, None).await;
                let mut item = serde_json::to_value(estado).unwrap_or_default();
                item["provedor"] = p.nome.into();
                item["endereco"] = p.endereco.into();
                item
            })
        })
        .collect();
    let mut estados = Vec::new();
    for c in consultas {
        estados.extend(c.await);
    }
    Value::Array(estados)
}

fn formatar_modelos_locais(v: &Value) -> String {
    let mut s = String::from("\nModelos locais\n");
    if let Some(e) = v["erro"].as_str() {
        s.push_str(&format!("  [!!] não consegui ler os provedores: {e}\n"));
        return s;
    }
    let mut desligados = Vec::new();
    for p in v.as_array().into_iter().flatten() {
        let nome = p["provedor"].as_str().unwrap_or("?");
        let (marca, texto) = match p["estado"].as_str().unwrap_or("?") {
            "desligado" => {
                desligados.push(nome);
                continue;
            }
            "pronto" => ("ok", "pronto".to_string()),
            "carregando" => (
                "..",
                "carregando o modelo; espere, não precisa reiniciar".into(),
            ),
            "dormindo" => (
                "ok",
                "dormindo: carrega o modelo na primeira pergunta".into(),
            ),
            "erro" => (
                "!!",
                format!("erro: {}", p["detalhe"].as_str().unwrap_or("?")),
            ),
            outro => ("??", outro.to_string()),
        };
        s.push_str(&format!(
            "  [{marca}] {nome} ({}): {texto}\n",
            p["endereco"].as_str().unwrap_or("?")
        ));
    }
    if !desligados.is_empty() {
        s.push_str(&format!("  [--] desligados: {}\n", desligados.join(", ")));
    }
    s
}

/// F67.11: estado do controle do computador gravado pelo app desktop (`{"presente": false}`
/// sem arquivo).
fn controle_computador() -> Value {
    let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
    let lido = std::fs::read_to_string(casa.join("computador.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    match lido {
        Some(Value::Object(mut m)) => {
            m.insert("presente".into(), true.into());
            Value::Object(m)
        }
        _ => serde_json::json!({ "presente": false }),
    }
}

fn formatar_controle(v: &Value) -> String {
    let mut saida = String::from("Controle do computador\n");
    if v["presente"].as_bool() != Some(true) {
        saida.push_str(
            "  [--] o app desktop ainda não abriu nesta conta: abra o Zylos desktop uma vez\n\n",
        );
        return saida;
    }
    match v["captura"]["ok"].as_bool() {
        Some(true) => saida.push_str("  [ok] captura de tela\n"),
        Some(false) => {
            let erro = v["captura"]["erro"].as_str().unwrap_or("erro desconhecido");
            saida.push_str(&format!("  [--] captura de tela: {erro}\n"));
            saida.push_str(
                "       conserto: no macOS, Ajustes do Sistema > Privacidade e Segurança > Gravação de \
                 Tela, ligue o Zylos; no Windows e no Linux, confira se a sessão tem tela (não é \
                 acesso remoto sem monitor)\n",
            );
        }
        None => saida.push_str("  [??] captura de tela ainda não testada: abra o app desktop\n"),
    }
    match v["barra_fora_do_print"].as_bool() {
        Some(true) => saida.push_str("  [ok] barra do zylos fora do print\n"),
        Some(false) => {
            saida.push_str("  [--] a barra do zylos aparece no print neste sistema\n");
            saida.push_str(
                "       conserto: o Linux não deixa esconder janelas do print; a barra mostra só o \
                 aviso, sem dados\n",
            );
        }
        None => {}
    }
    let partes: Vec<String> = ["captura", "clique", "parada"]
        .into_iter()
        .filter_map(|tipo| {
            let m = &v["medidas"][tipo];
            Some(format!(
                "{tipo} p50 {} ms / p95 {} ms ({})",
                m["p50_ms"].as_u64()?,
                m["p95_ms"].as_u64()?,
                m["n"].as_u64()?
            ))
        })
        .collect();
    if !partes.is_empty() {
        saida.push_str(&format!("  medidas: {}\n", partes.join(", ")));
    }
    saida.push('\n');
    saida
}

pub async fn doutor(
    json: bool,
    curar: bool,
    economia: Option<&str>,
    banco: Option<&std::path::Path>,
    provar: bool,
) -> anyhow::Result<()> {
    if let Some(id) = economia {
        return mostrar_economia(id, banco, json);
    }
    let mut v = codigo::diagnostico(&opcoes()).await;
    let ambiente = |n: &str| std::env::var(n).ok();
    let agentes =
        agentes_externos::diagnostico(&agentes_externos::OpcoesAgentes::do_ambiente(&ambiente))
            .await;
    v["agentes_externos"] = serde_json::to_value(agentes)?;
    if json {
        let mut mapa = match v {
            Value::Object(m) => m,
            outra => serde_json::Map::from_iter([("diagnostico".into(), outra)]),
        };
        let ffmpeg = verificar_programa("ffmpeg");
        let ffprobe = verificar_programa("ffprobe");
        mapa.insert("video".into(), video_status_com(&ffmpeg, &ffprobe));
        let cfg = zylos_pensar::Config::do_ambiente();
        mapa.insert(
            "modelos_locais".into(),
            modelos_locais(&cfg, &ambiente).await,
        );
        mapa.insert("saude_bancos".into(), bancos(curar));
        mapa.insert("controle_computador".into(), controle_computador());
        mapa.insert("ganchos".into(), ganchos().await);
        mapa.insert("cerebro".into(), serde_json::to_value(cerebro())?);
        mapa.insert("restos".into(), serde_json::to_value(restos())?);
        mapa.insert(
            "versao".into(),
            serde_json::to_value(crate::versao::situacao().await)?,
        );
        if provar {
            mapa.insert("prova_de_vida".into(), provar_bots(&cfg, &ambiente).await);
        }
        println!("{}", serde_json::to_string_pretty(&Value::Object(mapa))?);
    } else {
        let ffmpeg = verificar_programa("ffmpeg");
        let ffprobe = verificar_programa("ffprobe");
        print!("{}", formatar(&v));
        print!("{}", formatar_video_com(&ffmpeg, &ffprobe));
        let cfg = zylos_pensar::Config::do_ambiente();
        print!(
            "{}",
            formatar_modelos_locais(&modelos_locais(&cfg, &ambiente).await)
        );
        print!("{}", formatar_bancos(&bancos(curar)));
        print!("{}", formatar_controle(&controle_computador()));
        print!("{}", formatar_ganchos(&ganchos().await));
        print!("{}", formatar_cerebro(&cerebro()));
        print!("{}", crate::desinstalar::formatar_restos(&restos()));
        print!(
            "{}",
            crate::versao::formatar(&crate::versao::situacao().await)
        );
        if provar {
            print!("{}", formatar_provas(&provar_bots(&cfg, &ambiente).await));
        }
    }
    Ok(())
}

/// 44.7: o que cada ferramenta da execução produziu e o que foi ao modelo.
fn mostrar_economia(id: &str, banco: Option<&std::path::Path>, json: bool) -> anyhow::Result<()> {
    use anyhow::Context;
    use zylos_agente::economia_ferramentas;
    let e = crate::execucao::abrir_leitor(banco)?
        .execucao(id)
        .map_err(|e| anyhow::anyhow!("{e}"))
        .with_context(|| format!("não consegui ler a execução {id}"))?;
    let r = economia_ferramentas::relatorio(&e);
    if json {
        println!("{}", serde_json::to_string_pretty(&r)?);
    } else {
        print!("{}", economia_ferramentas::texto(&r));
    }
    Ok(())
}

fn video_status_com(ffmpeg: &Verificacao, ffprobe: &Verificacao) -> Value {
    serde_json::json!({
        "ffmpeg": ffmpeg,
        "ffprobe": ffprobe,
        "ok": ffmpeg.presente && ffprobe.presente,
        "mensagem": mensagem_video(ffmpeg, ffprobe),
    })
}

fn formatar_video_com(ffmpeg: &Verificacao, ffprobe: &Verificacao) -> String {
    let mut s = String::from("\nVídeo\n");
    s.push_str(&format!(
        "  {} ffmpeg: {}\n",
        if ffmpeg.presente { "[ok]" } else { "[--]" },
        ffmpeg.detalhe
    ));
    s.push_str(&format!(
        "  {} ffprobe: {}\n",
        if ffprobe.presente { "[ok]" } else { "[--]" },
        ffprobe.detalhe
    ));
    let msg = mensagem_video(ffmpeg, ffprobe);
    if !msg.is_empty() {
        s.push_str(&format!("  → {msg}\n"));
    }
    s
}

#[derive(serde::Serialize)]
struct Verificacao {
    presente: bool,
    detalhe: String,
}

fn verificar_programa(nome: &str) -> Verificacao {
    let saida = std::process::Command::new(nome)
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match saida {
        Ok(status) if status.success() => Verificacao {
            presente: true,
            detalhe: format!("respondendo ({})", status),
        },
        Ok(status) => Verificacao {
            presente: false,
            detalhe: format!("executável existe mas falhou ({})", status),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Verificacao {
            presente: false,
            detalhe: "não encontrado no PATH".into(),
        },
        Err(e) => Verificacao {
            presente: false,
            detalhe: format!("erro ao executar: {e}"),
        },
    }
}

fn mensagem_video(ffmpeg: &Verificacao, ffprobe: &Verificacao) -> &'static str {
    if ffmpeg.presente && ffprobe.presente {
        ""
    } else {
        "instale o ffmpeg para usar video.info e video.quadros"
    }
}

pub async fn sandbox(acao: SandboxAcao) -> anyhow::Result<()> {
    let op = opcoes();
    match acao {
        SandboxAcao::BaixarRuntimes => {
            for p in ExecutorWasm::novo(op.wasm.clone()).preparar().await? {
                println!("pronto: {}", p.display());
            }
        }
        SandboxAcao::PrepararWsl { tar } => {
            let log = ExecutorWsl::novo(op.casa.clone())
                .preparar(tar.as_deref())
                .await?;
            print!("{log}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controle_completo_ok() {
        let v = serde_json::json!({
            "presente": true,
            "captura": {"ok": true, "erro": null},
            "barra_fora_do_print": true,
            "medidas": {
                "captura": {"n": 12, "p50_ms": 40, "p95_ms": 90},
                "clique": {"n": 5, "p50_ms": 3, "p95_ms": 8},
                "parada": {"n": 1, "p50_ms": 2, "p95_ms": 2}
            }
        });
        let t = formatar_controle(&v);
        assert!(t.contains("[ok] captura de tela"), "{t}");
        assert!(t.contains("[ok] barra"), "{t}");
        assert!(
            t.contains("captura p50 40 ms / p95 90 ms (12), clique p50 3 ms"),
            "{t}"
        );
    }

    #[test]
    fn controle_sem_o_app_desktop() {
        let t = formatar_controle(&serde_json::json!({"presente": false}));
        assert!(t.contains("[--] o app desktop ainda não abriu"), "{t}");
    }

    #[test]
    fn controle_sem_permissao_de_captura_diz_o_conserto() {
        let v = serde_json::json!({
            "presente": true,
            "captura": {"ok": false, "erro": "sem permissão"},
            "barra_fora_do_print": false
        });
        let t = formatar_controle(&v);
        assert!(t.contains("captura de tela: sem permissão"), "{t}");
        assert!(t.contains("Gravação de Tela"), "{t}");
        assert!(t.contains("a barra do zylos aparece no print"), "{t}");
        assert!(!t.contains("medidas"), "{t}");
    }

    /// F39.30: um servidor que ainda carrega aparece como carregando, não como desligado.
    #[tokio::test]
    async fn modelos_locais_com_o_estado_de_verdade() {
        use axum::{http::StatusCode, routing::get, Json, Router};
        let app = Router::new()
            .route(
                "/carrega/models",
                get(|| async { StatusCode::SERVICE_UNAVAILABLE }),
            )
            .route(
                "/pronto/models",
                get(|| async { Json(serde_json::json!({"data": []})) }),
            )
            .route(
                "/quebrado/models",
                get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let d = tempfile::tempdir().unwrap();
        let fichas: String = ["carrega", "pronto", "quebrado"]
            .iter()
            .map(|n| {
                format!("[[provedor]]\nnome = \"{n}\"\nlingua = \"openai_chat\"\nendereco = \"{end}/{n}\"\n")
            })
            .collect();
        std::fs::write(d.path().join("p.toml"), fichas).unwrap();
        let cfg = zylos_pensar::Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("p.toml")),
            tempo_limite: std::time::Duration::from_secs(5),
        };
        let s = formatar_modelos_locais(&modelos_locais(&cfg, &|_| None).await);
        assert!(
            s.contains("[..] carrega (") && s.contains("carregando"),
            "{s}"
        );
        assert!(s.contains("[ok] pronto ("), "{s}");
        assert!(
            s.contains("[!!] quebrado (") && s.contains("HTTP 500"),
            "{s}"
        );
        assert!(!s.contains("openai"), "provedor com chave não entra: {s}");
    }

    /// 63.3: só o bot cujo modelo repete a palavra-senha sai "ok"; recusa e eco ausente falham.
    #[tokio::test]
    async fn prova_de_vida_dos_bots() {
        use axum::{routing::post, Json, Router};
        let app = Router::new()
            .route(
                "/eco/chat/completions",
                post(|Json(c): Json<Value>| async move {
                    let t = c["messages"]
                        .as_array()
                        .and_then(|m| m.last())
                        .map(|m| m["content"].clone());
                    Json(serde_json::json!({"choices": [{"message": {"content": t}}]}))
                }),
            )
            .route(
                "/mudo/chat/completions",
                post(|| async {
                    Json(serde_json::json!({"choices": [{"message": {"content": "oi"}}]}))
                }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let d = tempfile::tempdir().unwrap();
        let ficha = |nome: &str| {
            format!("[[provedor]]\nnome = \"{nome}\"\nlingua = \"openai_chat\"\nendereco = \"{end}/{nome}\"\nnome_chave = \"K\"\n")
        };
        std::fs::write(
            d.path().join("p.toml"),
            format!("{}\n{}", ficha("eco"), ficha("mudo")),
        )
        .unwrap();
        std::fs::write(d.path().join(".env"), "K=sk-teste\n").unwrap();
        for (bot, prov) in [("a", "eco"), ("b", "mudo")] {
            let b = d.path().join("bots").join(bot);
            std::fs::create_dir_all(&b).unwrap();
            std::fs::write(
                b.join("bot.toml"),
                format!("provedor = \"{prov}\"\nmodelo = \"m\"\n"),
            )
            .unwrap();
            std::fs::write(b.join("ALMA.md"), "x").unwrap();
        }
        let cfg = zylos_pensar::Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("p.toml")),
            tempo_limite: std::time::Duration::from_secs(5),
        };
        let v = provar_bots(&cfg, &|_| None).await;
        assert_eq!(v[0]["bot"], "a");
        assert_eq!(v[0]["viva"], true, "{v}");
        assert_eq!(v[1]["viva"], false, "{v}");
        assert!(!v.to_string().contains("sk-teste"));
        let s = formatar_provas(&v);
        assert!(
            s.contains("[ok] a (eco/m)") && s.contains("[FAIL] b"),
            "{s}"
        );
    }
    use serde_json::json;

    #[test]
    fn formata_cada_executor_com_o_que_fazer() {
        let v = json!({
            "escada": ["docker", "wasm"],
            "executores": [
                {"nome": "docker", "ordem": 0, "disponivel": false, "detalhe": "o daemon não respondeu",
                 "como_resolver": "abra o Docker Desktop",
                 "capacidades": {"linguagens": ["python", "bash"], "isolamento": "forte", "observacao": "x"}},
                {"nome": "wsl", "ordem": null, "disponivel": false, "detalhe": "só no Windows",
                 "como_resolver": "use o WASM",
                 "capacidades": {"linguagens": ["python"], "isolamento": "fraco", "observacao": "y"}},
                {"nome": "wasm", "ordem": 1, "disponivel": true, "detalhe": "pronto",
                 "capacidades": {"linguagens": ["python", "javascript"], "isolamento": "forte", "observacao": "z"}}
            ],
            "escolhido_por_linguagem": {"python": "wasm", "javascript": "wasm", "bash": null},
            "recomendacao": "Só o modo leve",
            "agentes_externos": [
                {"nome": "claude", "instalado": true, "versao": "2.1.0", "detalhe": "pronto"},
                {"nome": "codex", "instalado": false, "detalhe": "não encontrado",
                 "como_resolver": "rode codex login"}
            ]
        });
        let t = formatar(&v);
        assert!(
            t.contains("ordem (ZYLOS_CODIGO_EXECUTORES): docker → wasm"),
            "{t}"
        );
        assert!(t.contains("[--] docker: o daemon não respondeu"), "{t}");
        assert!(t.contains("como ligar: abra o Docker Desktop"), "{t}");
        assert!(t.contains("[--] wsl (fora da escada)"), "{t}");
        assert!(t.contains("[ok] wasm: pronto"), "{t}");
        assert!(t.contains("[ok] claude 2.1.0: pronto"), "{t}");
        assert!(t.contains("[--] codex: não encontrado"), "{t}");
        assert!(t.contains("como ligar: rode codex login"), "{t}");
        assert!(t.contains("bash: nenhum"), "{t}");
    }
}
