//! `zylos djen`: consulta o Diário de Justiça Eletrônico pela OAB e avisa as comunicações novas
//! (F64.2). A lógica (dedup, janela, resumo, relatório) está em `zylos_juridico::djen`; aqui
//! ficam a consulta à API pública e o estado em disco.
//!
//! Estado (pasta `--estado`, padrão `~/.zylos/djen`): `lidas.json` (chaves já avisadas),
//! `ultima-ok.json` (data da última consulta que deu certo) e `relatorio-djen-AAAA-MM-DD.md`
//! (acumulativo: cada consulta acrescenta, nada é sobrescrito). O calendário do TJES fica na
//! mesma pasta ([`crate::calendario_tjes`]). A comunicação só vira lida
//! depois que o relatório foi gravado: se algo cair no meio, ela reaparece na próxima vez.

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use chrono::{Local, NaiveDate};
use clap::Args;

use crate::{calendario_tjes, Resultado};
use zylos_juridico::calendario::Calendario;
use zylos_juridico::djen::{self, Comunicacao, Estado, Resposta};

/// Teto de páginas por variante de OAB (100 itens cada): corta laço infinito se a API mentir
/// no `count`.
const MAX_PAGINAS: u32 = 50;
/// Um lock mais velho que isto é de uma consulta que morreu.
const LOCK_VELHO: Duration = Duration::from_secs(15 * 60);

#[derive(Args)]
pub struct ArgsDjen {
    /// Número da OAB (só dígitos)
    #[arg(long, env = "ZYLOS_DJEN_OAB")]
    pub oab: Option<String>,
    /// UF da OAB (ex.: SP)
    #[arg(long, env = "ZYLOS_DJEN_UF")]
    pub uf: Option<String>,
    /// Sufixos da inscrição a consultar além do número puro, separados por vírgula (alguns
    /// tribunais gravam "123456-A"; a busca da API é por texto exato)
    #[arg(long, env = "ZYLOS_DJEN_SUFIXOS", value_delimiter = ',')]
    pub sufixos: Vec<String>,
    /// Menor janela de busca, em dias (ela cresce sozinha depois de dias sem consulta)
    #[arg(long, default_value_t = 2)]
    pub janela_minima: u32,
    /// Pasta do estado (lidas, última consulta, relatórios)
    #[arg(long, env = "ZYLOS_DJEN_ESTADO")]
    pub estado: Option<PathBuf>,
    /// Feriados locais e suspensões do tribunal (uma data AAAA-MM-DD por linha), para o
    /// prazo estimado
    #[arg(long, env = "ZYLOS_DJEN_FERIADOS")]
    pub feriados: Option<PathBuf>,
}

pub(crate) fn pasta_padrao() -> Result<PathBuf> {
    let casa = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .context("não sei onde fica a pasta do usuário; use --estado")?;
    Ok(PathBuf::from(casa).join(".zylos").join("djen"))
}

/// Grava inteiro ou não grava: escreve ao lado e troca.
pub(crate) fn gravar_atomico(caminho: &Path, conteudo: &[u8]) -> Result<()> {
    let tmp = caminho.with_extension("tmp");
    let mut f = fs::File::create(&tmp).with_context(|| format!("gravando {}", tmp.display()))?;
    f.write_all(conteudo)?;
    f.sync_all()?;
    drop(f);
    fs::rename(&tmp, caminho).with_context(|| format!("trocando {}", caminho.display()))
}

fn ler_lidas(pasta: &Path) -> Result<HashSet<String>> {
    match fs::read_to_string(pasta.join("lidas.json")) {
        Ok(t) => serde_json::from_str(&t).context("lidas.json está corrompido"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(HashSet::new()),
        Err(e) => Err(e).context("lendo lidas.json"),
    }
}

/// Data da última consulta OK. Arquivo corrompido = como se nunca tivesse consultado (a janela
/// vai ao máximo: melhor ler de novo do que perder).
fn ler_ultima_ok(pasta: &Path) -> Option<NaiveDate> {
    let t = fs::read_to_string(pasta.join("ultima-ok.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&t).ok()?;
    NaiveDate::parse_from_str(v.get("data")?.as_str()?, "%Y-%m-%d").ok()
}

/// Uma consulta por vez: o lock é um arquivo criado com exclusividade.
struct Lock(PathBuf);

impl Lock {
    // ATALHO: dois processos que acham o mesmo lock velho ao mesmo tempo podem os dois vencer;
    // teto: o agendador roda uma consulta por vez; gatilho: rodar o djen em mais de um lugar.
    fn pegar(pasta: &Path) -> Result<Option<Self>> {
        let caminho = pasta.join("djen.lock");
        let velho = fs::metadata(&caminho)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|idade| idade > LOCK_VELHO);
        if velho {
            let _ = fs::remove_file(&caminho);
        }
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&caminho)
        {
            Ok(mut f) => {
                let _ = writeln!(f, "{}", std::process::id());
                Ok(Some(Self(caminho)))
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(None),
            Err(e) => Err(e).context("criando o lock"),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

async fn pagina(
    cliente: &reqwest::Client,
    oab: &str,
    uf: &str,
    inicio: NaiveDate,
    fim: NaiveDate,
    n: u32,
) -> Result<Resposta> {
    let consulta = [
        ("numeroOab", oab.to_string()),
        ("ufOab", uf.to_string()),
        (
            "dataDisponibilizacaoInicio",
            inicio.format("%Y-%m-%d").to_string(),
        ),
        (
            "dataDisponibilizacaoFim",
            fim.format("%Y-%m-%d").to_string(),
        ),
        ("pagina", n.to_string()),
        ("itensPorPagina", djen::ITENS_POR_PAGINA.to_string()),
    ];
    // Leva o número da OAB para fora: recibo antes de enviar. A pessoa pediu esta
    // consulta pelo próprio comando `zylos djen`.
    {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let dados = serde_json::to_vec(&consulta).unwrap_or_default();
        recibo::registrar(
            &Destino::de_url(TipoDestino::Conector, djen::URL_API),
            &dados,
            Consentimento::Aprovacao {
                id: "zylos djen consulta".into(),
            },
        )
        .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
    }
    for tentativa in 0..2 {
        let r = cliente
            .get(djen::URL_API)
            .query(&consulta)
            .header("Accept", "application/json")
            .send()
            .await
            .context("sem resposta da API do DJEN")?;
        // Limite de consultas por IP: a API pede um minuto de espera.
        if r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS && tentativa == 0 {
            tokio::time::sleep(Duration::from_secs(60)).await;
            continue;
        }
        if !r.status().is_success() {
            bail!("a API do DJEN respondeu {}", r.status());
        }
        return r
            .json()
            .await
            .context("a resposta do DJEN não veio no formato esperado");
    }
    bail!("a API do DJEN recusou por excesso de consultas duas vezes")
}

/// Todas as comunicações do período, de todas as variantes da OAB.
async fn consultar(
    a: &ArgsDjen,
    oab: &str,
    uf: &str,
    inicio: NaiveDate,
    fim: NaiveDate,
) -> Result<Vec<Comunicacao>> {
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .user_agent("zylos-djen")
        .build()?;
    let mut variantes = vec![oab.to_string()];
    variantes.extend(
        a.sufixos
            .iter()
            .map(|s| s.trim().trim_start_matches('-'))
            .filter(|s| !s.is_empty())
            .map(|s| format!("{oab}-{}", s.to_uppercase())),
    );
    let mut todas = Vec::new();
    for v in &variantes {
        let mut lidos = 0u64;
        for n in 1..=MAX_PAGINAS {
            let r = pagina(&cliente, v, uf, inicio, fim, n).await?;
            let veio = r.items.len();
            lidos += veio as u64;
            todas.extend(r.items);
            // Só para na página incompleta: o `count` da API não decide sozinho (se vier a menor,
            // pararia antes do fim e o resto nunca seria avisado).
            if veio < djen::ITENS_POR_PAGINA as usize {
                if lidos < r.count {
                    bail!(
                        "a API disse {} comunicações para {v} e entregou {lidos}",
                        r.count
                    );
                }
                break;
            }
            if n == MAX_PAGINAS {
                bail!("mais de {MAX_PAGINAS} páginas para {v}: parei para não ler pela metade");
            }
        }
    }
    Ok(todas)
}

/// Os atos do TJES que a conta não considerou, para quem lê conferir.
fn atos_do_tjes(pasta: &Path) -> String {
    let atos = calendario_tjes::atos_a_conferir(pasta);
    if atos.is_empty() {
        return String::new();
    }
    format!(
        "\n**Atos do TJES que mexem em prazo e NÃO entraram nas contas** (em geral valem só para \
         uma comarca ou um tipo de processo; veja se algum é o seu caso):\n\n- {}\n",
        atos.join("\n- ")
    )
}

/// Consulta, grava o relatório e devolve o que mostrar (código 0 ok, 1 sem OAB ou consulta que
/// falhou).
pub async fn varrer(a: ArgsDjen) -> Result<Resultado> {
    let pasta = match &a.estado {
        Some(p) => p.clone(),
        None => pasta_padrao()?,
    };
    fs::create_dir_all(&pasta).with_context(|| format!("criando {}", pasta.display()))?;
    let Some(_lock) = Lock::pegar(&pasta)? else {
        return Ok(Resultado::novo(
            "Outra consulta do DJEN está rodando; nada feito.\n".into(),
            0,
        ));
    };
    let hoje = Local::now().date_naive();
    // `lidas.json` corrompido: não consulta (marcaria tudo de novo por cima) e o relatório diz.
    let (lidas, erro_lidas) = match ler_lidas(&pasta) {
        Ok(l) => (l, None),
        Err(e) => (
            HashSet::new(),
            Some(format!("{e:#}; conserte ou apague o arquivo")),
        ),
    };
    let oab: String = a
        .oab
        .as_deref()
        .unwrap_or_default()
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    let uf = a.uf.as_deref().unwrap_or_default().trim().to_uppercase();
    let mut todas = Vec::new();
    let estado = if let Some(e) = erro_lidas {
        Estado::ErroVarredura(e)
    } else if oab.is_empty() || uf.chars().count() != 2 {
        Estado::OabAusente
    } else {
        let janela = djen::janela_efetiva(a.janela_minima, hoje, ler_ultima_ok(&pasta));
        let inicio = hoje - chrono::Duration::days(i64::from(janela));
        match consultar(&a, &oab, &uf, inicio, hoje).await {
            Ok(v) => {
                todas = v;
                Estado::SemNovas
            }
            Err(e) => Estado::ErroVarredura(format!("{e:#}")),
        }
    };
    let novas = djen::novas(&todas, &lidas);
    let estado = match estado {
        Estado::SemNovas if !novas.is_empty() => Estado::Novas(novas.len()),
        e => e,
    };
    let mut informados = Vec::new();
    if let Some(p) = &a.feriados {
        let t = fs::read_to_string(p).with_context(|| format!("lendo {}", p.display()))?;
        informados = Calendario::ler_datas(&t).map_err(anyhow::Error::msg)?;
    }
    // O calendário do TJES só importa quando há intimação dele para contar.
    let do_tjes = novas
        .iter()
        .filter_map(|c| c.sigla_tribunal.as_deref())
        .any(|s| s.trim().eq_ignore_ascii_case("TJES"));
    let aviso = if do_tjes {
        calendario_tjes::renovar(&pasta, hoje).await
    } else {
        None
    };
    let cal = Calendario::default()
        .com_datas(informados)
        .com_tjes(calendario_tjes::salvo(&pasta));
    let mut texto = djen::relatorio(&estado, hoje, &novas, &cal);
    if let Some(a) = aviso {
        texto.push_str(&format!("\n**Atenção:** {a}.\n"));
    }
    if do_tjes {
        texto.push_str(&atos_do_tjes(&pasta));
    }
    let arquivo = pasta.join(format!("relatorio-djen-{}.md", hoje.format("%Y-%m-%d")));
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&arquivo)
        .with_context(|| format!("abrindo {}", arquivo.display()))?;
    writeln!(f, "{texto}").with_context(|| format!("gravando {}", arquivo.display()))?;
    f.sync_all()?;
    // Só agora, com o relatório no disco, as novas viram lidas.
    if matches!(estado, Estado::SemNovas | Estado::Novas(_)) {
        let mut todas_lidas = lidas;
        todas_lidas.extend(novas.iter().map(|c| djen::chave(c)));
        let mut ordenadas: Vec<&String> = todas_lidas.iter().collect();
        ordenadas.sort();
        gravar_atomico(
            &pasta.join("lidas.json"),
            &serde_json::to_vec_pretty(&ordenadas)?,
        )?;
        let ok = serde_json::json!({ "data": hoje.format("%Y-%m-%d").to_string() });
        gravar_atomico(&pasta.join("ultima-ok.json"), &serde_json::to_vec(&ok)?)?;
    }
    Ok(Resultado::novo(
        format!("{texto}(relatório em {})\n", arquivo.display()),
        estado.codigo_saida(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_e_exclusivo_e_solta_ao_sair() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let a = Lock::pegar(dir.path())?;
        assert!(a.is_some());
        assert!(Lock::pegar(dir.path())?.is_none());
        drop(a);
        assert!(Lock::pegar(dir.path())?.is_some());
        Ok(())
    }

    #[test]
    fn estado_em_disco() -> Result<()> {
        let dir = tempfile::tempdir()?;
        assert!(ler_lidas(dir.path())?.is_empty());
        assert_eq!(ler_ultima_ok(dir.path()), None);
        gravar_atomico(&dir.path().join("lidas.json"), br#"["id:1"]"#)?;
        gravar_atomico(
            &dir.path().join("ultima-ok.json"),
            br#"{"data":"2026-03-10"}"#,
        )?;
        assert!(ler_lidas(dir.path())?.contains("id:1"));
        assert_eq!(
            ler_ultima_ok(dir.path()),
            NaiveDate::from_ymd_opt(2026, 3, 10)
        );
        fs::write(dir.path().join("ultima-ok.json"), "lixo")?;
        assert_eq!(ler_ultima_ok(dir.path()), None);
        fs::write(dir.path().join("lidas.json"), "lixo")?;
        assert!(ler_lidas(dir.path()).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn sem_oab_nao_consulta_e_sai_com_1() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let a = ArgsDjen {
            oab: None,
            uf: Some("XX".into()),
            sufixos: Vec::new(),
            janela_minima: 2,
            estado: Some(dir.path().to_path_buf()),
            feriados: None,
        };
        assert_eq!(varrer(a).await?.codigo, 1);
        let rel = fs::read_dir(dir.path())?.flatten().find(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("relatorio-djen-")
        });
        let texto = fs::read_to_string(rel.context("sem relatório")?.path())?;
        assert!(texto.contains("oab-ausente"));
        // Sem consulta, nada vira lido e a última OK não muda.
        assert!(!dir.path().join("ultima-ok.json").exists());
        Ok(())
    }
}
