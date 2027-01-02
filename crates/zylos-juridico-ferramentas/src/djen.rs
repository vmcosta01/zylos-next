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

use anyhow::{Context, Result};
use chrono::{Local, NaiveDate};
use clap::Args;

use crate::{calendario_tjes, certidao_djen, consulta_djen, Resultado};
use zylos_juridico::calendario::Calendario;
use zylos_juridico::djen::{self, Comunicacao, Estado};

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
    /// tribunais gravam "123456-A", "123456A" ou "123456/A"; a busca da API é por texto exato)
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
    /// Guardar também a certidão em PDF de cada comunicação nova
    #[arg(long)]
    pub certidoes: bool,
}

/// As letras que alguns tribunais gravam depois do número da OAB.
const LETRAS: [&str; 6] = ["A", "B", "E", "N", "O", "S"];
/// O que vem antes da letra, conforme o tribunal: "123456-A", "123456A" e "123456/A" (vistos no
/// DJEN em dezembro de 2026). A API não acha uma grafia pela outra.
const GRAFIAS: [&str; 3] = ["-", "", "/"];

/// Os finais procurados, em cada grafia: os de sempre e os que a pessoa configurou.
pub(crate) fn finais(sufixos: &[String]) -> Vec<String> {
    let mut letras: Vec<String> = LETRAS.map(String::from).to_vec();
    for s in sufixos {
        let s: String = s.chars().filter(|c| c.is_alphanumeric()).collect();
        let s = s.to_uppercase();
        if !s.is_empty() && !letras.contains(&s) {
            letras.push(s);
        }
    }
    let grafias = |l: &String| GRAFIAS.map(|g| format!("{g}{l}"));
    letras.iter().flat_map(grafias).collect()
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

/// Data e finais da última consulta OK. Arquivo corrompido = como se nunca tivesse consultado (a janela
/// vai ao máximo: melhor ler de novo do que perder).
fn ler_ultima_ok(pasta: &Path) -> Option<(NaiveDate, Vec<String>)> {
    let t = fs::read_to_string(pasta.join("ultima-ok.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&t).ok()?;
    let data = NaiveDate::parse_from_str(v.get("data")?.as_str()?, "%Y-%m-%d").ok()?;
    let finais = v
        .get("finais")
        .and_then(|f| serde_json::from_value(f.clone()).ok())
        .unwrap_or_default();
    Some((data, finais))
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

/// As comunicações do processo no período, pelo número sem pontuação.
pub(crate) async fn consultar_processo(
    api: &consulta_djen::Api,
    numero: &str,
    inicio: NaiveDate,
    fim: NaiveDate,
) -> Result<Vec<Comunicacao>> {
    let digitos: String = numero.chars().filter(|c| c.is_ascii_digit()).collect();
    let filtro = [("numeroProcesso", digitos)];
    api.periodo(&filtro, inicio, fim, "zylos djen processo", djen::chave)
        .await
}

/// As comunicações de uma OAB, sem repetição.
pub(crate) struct Consulta {
    pub itens: Vec<Comunicacao>,
    /// Quantas só apareceram com o final, e não com o número puro.
    pub so_com_final: Vec<(String, usize)>,
}

/// Todas as comunicações do período, com o número puro e com cada final: a API compara o número
/// como texto exato.
pub(crate) async fn consultar(
    api: &consulta_djen::Api,
    sufixos: &[String],
    oab: &str,
    uf: &str,
    inicio: NaiveDate,
    fim: NaiveDate,
) -> Result<Consulta> {
    let filtro = |numero: String| [("numeroOab", numero), ("ufOab", uf.to_string())];
    let recibo = "zylos djen consulta";
    let mut itens: Vec<Comunicacao> = api
        .periodo(&filtro(oab.to_string()), inicio, fim, recibo, djen::chave)
        .await?;
    let mut vistas: HashSet<String> = itens.iter().map(djen::chave).collect();
    let mut so_com_final = Vec::new();
    for f in finais(sufixos) {
        api.pausar().await;
        let achadas: Vec<Comunicacao> = api
            .periodo(
                &filtro(format!("{oab}{f}")),
                inicio,
                fim,
                recibo,
                djen::chave,
            )
            .await?;
        let antes = itens.len();
        itens.extend(
            achadas
                .into_iter()
                .filter(|c| vistas.insert(djen::chave(c))),
        );
        if itens.len() > antes {
            so_com_final.push((f, itens.len() - antes));
        }
    }
    Ok(Consulta {
        itens,
        so_com_final,
    })
}

/// Como a OAB foi procurada e o que só apareceu com final.
fn como_procurei(finais: &[String], so_com_final: &[(String, usize)]) -> String {
    let mut linha = format!(
        "\nProcurei a OAB só com o número e com os finais {}.",
        finais.join(", ")
    );
    if !so_com_final.is_empty() {
        let achados: Vec<String> = so_com_final
            .iter()
            .map(|(f, n)| format!("{f}: {n}"))
            .collect();
        linha.push_str(&format!(
            " Publicações do período que só apareceram com final: {}.",
            achados.join(", ")
        ));
    }
    linha.push('\n');
    linha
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
    let finais = finais(&a.sufixos);
    let (ultima_ok, finais_lidos) = ler_ultima_ok(&pasta).unzip();
    let finais_lidos = finais_lidos.unwrap_or_default();
    // Um final que ainda não era procurado pode esconder publicação antiga: lê tudo de novo.
    let mesma_busca = finais.iter().all(|f| finais_lidos.contains(f));
    let mut todas = Vec::new();
    let mut procura = String::new();
    let estado = if let Some(e) = erro_lidas {
        Estado::ErroVarredura(e)
    } else if oab.is_empty() || uf.chars().count() != 2 {
        Estado::OabAusente
    } else {
        let janela = djen::janela_efetiva(a.janela_minima, hoje, ultima_ok.filter(|_| mesma_busca));
        let inicio = hoje - chrono::Duration::days(i64::from(janela));
        let api = consulta_djen::Api::oficial()?;
        match consultar(&api, &a.sufixos, &oab, &uf, inicio, hoje).await {
            Ok(c) => {
                todas = c.itens;
                procura = como_procurei(&finais, &c.so_com_final);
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
    texto.push_str(&procura);
    let sem_leitura = djen::dias_sem_leitura(hoje, ultima_ok);
    for a in [sem_leitura, aviso].into_iter().flatten() {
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
    drop(f);
    let mut avisos = Vec::new();
    if a.certidoes && matches!(estado, Estado::SemNovas | Estado::Novas(_)) {
        let api = consulta_djen::Api::oficial()?;
        for c in &novas {
            if let Err(e) = certidao_djen::guardar(&api, &pasta.join("certidoes"), c).await {
                avisos.push(format!("certidão de {}: {e:#}", djen::chave(c)));
            }
        }
    }
    if !avisos.is_empty() {
        texto.push_str(&format!("\n**Avisos:**\n\n- {}\n", avisos.join("\n- ")));
    }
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
        let ok = serde_json::json!({
            "data": hoje.format("%Y-%m-%d").to_string(),
            "finais": finais,
        });
        gravar_atomico(&pasta.join("ultima-ok.json"), &serde_json::to_vec(&ok)?)?;
    }
    Ok(Resultado::novo(
        format!("{texto}\n(relatório em {})\n", arquivo.display()),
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
            NaiveDate::from_ymd_opt(2026, 3, 10).map(|d| (d, Vec::new()))
        );
        fs::write(dir.path().join("ultima-ok.json"), "lixo")?;
        assert_eq!(ler_ultima_ok(dir.path()), None);
        fs::write(dir.path().join("lidas.json"), "lixo")?;
        assert!(ler_lidas(dir.path()).is_err());
        Ok(())
    }

    #[test]
    fn finais_de_sempre_e_os_configurados() {
        let meus = ["-a", " x- ", "-", "X"].map(String::from);
        let f = finais(&meus);
        assert_eq!(f[..3], ["-A", "A", "/A"]);
        assert_eq!(f[18..], ["-X", "X", "/X"]);
    }

    #[test]
    fn relatorio_diz_o_que_so_apareceu_com_final() {
        let f = finais(&[]);
        assert!(como_procurei(&f, &[("-A".into(), 3)]).contains("com final: -A: 3."));
        assert!(!como_procurei(&f, &[]).contains("só apareceram"));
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
            certidoes: false,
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
