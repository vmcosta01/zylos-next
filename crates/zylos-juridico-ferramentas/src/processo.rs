//! `zylos processo <número>`: acompanha um processo pelo DataJud (F66.3). A lógica está em
//! `zylos_juridico::datajud`; aqui ficam a consulta e o estado em disco (pasta `--estado`,
//! padrão `~/.zylos/processos`): `<número>.vistas.json` e o relatório acumulativo
//! `<número>.md`. A movimentação só vira vista depois que o relatório foi gravado.

use std::collections::HashSet;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use clap::Args;

use crate::Resultado;
use zylos_juridico::cnj;
use zylos_juridico::datajud::{self, Estado};

#[derive(Args)]
pub struct ArgsProcesso {
    /// O número do processo (com máscara ou só os 20 dígitos)
    pub numero: String,
    /// A chave pública do DataJud (a vigente fica na wiki do DataJud)
    #[arg(long, env = "ZYLOS_DATAJUD_CHAVE")]
    pub chave: Option<String>,
    /// Palavras de alerta, separadas por vírgula (padrão: penhora, bloqueio, liminar...)
    #[arg(long, value_delimiter = ',')]
    pub alertas: Vec<String>,
    /// Pasta do estado (movimentações vistas e relatórios)
    #[arg(long, env = "ZYLOS_PROCESSOS_ESTADO")]
    pub estado: Option<PathBuf>,
}

async fn consultar(indice: &str, chave: &str, numero_20: &str) -> Result<String> {
    let url = format!("{}/{indice}/_search", datajud::URL_BASE);
    let corpo_pedido = datajud::consulta(numero_20);
    // Leva o número do processo para fora: recibo antes de enviar. A pessoa pediu esta
    // consulta pelo próprio comando `zylos processo`.
    {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let dados = serde_json::to_vec(&corpo_pedido).unwrap_or_default();
        recibo::registrar(
            &Destino::de_url(TipoDestino::Conector, &url),
            &dados,
            Consentimento::Aprovacao {
                id: "zylos processo consulta".into(),
            },
        )
        .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
    }
    let r = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .user_agent("zylos-processo")
        .build()?
        .post(&url)
        .header("Authorization", format!("APIKey {chave}"))
        .json(&corpo_pedido)
        .send()
        .await
        .context("sem resposta do DataJud")?;
    let status = r.status();
    let corpo = r.text().await.context("lendo a resposta do DataJud")?;
    if !status.is_success() {
        bail!("o DataJud respondeu {status}");
    }
    Ok(corpo)
}

/// Consulta, grava o relatório e devolve o que mostrar.
pub async fn acompanhar(a: ArgsProcesso) -> Result<Resultado> {
    let pasta = match &a.estado {
        Some(p) => p.clone(),
        None => PathBuf::from(
            std::env::var_os("USERPROFILE")
                .or_else(|| std::env::var_os("HOME"))
                .context("não sei onde fica a pasta do usuário; use --estado")?,
        )
        .join(".zylos")
        .join("processos"),
    };
    std::fs::create_dir_all(&pasta).with_context(|| format!("criando {}", pasta.display()))?;
    let palavras: Vec<String> = if a.alertas.is_empty() {
        datajud::ALERTAS.iter().map(|s| s.to_string()).collect()
    } else {
        a.alertas.clone()
    };
    let num = cnj::ler(&a.numero).filter(cnj::Numero::valido);
    let base = num.as_ref().map(|n| n.formatado()).unwrap_or_else(|| {
        a.numero
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect()
    });
    let arq_vistas = pasta.join(format!("{base}.vistas.json"));
    let vistas: HashSet<String> = match std::fs::read_to_string(&arq_vistas) {
        Ok(t) => serde_json::from_str(&t).context("arquivo de movimentações vistas corrompido")?,
        Err(_) => HashSet::new(),
    };
    let mut ps = Vec::new();
    let estado = match (
        &num,
        a.chave.as_deref().map(str::trim).filter(|c| !c.is_empty()),
    ) {
        (None, _) => Estado::NumeroInvalido,
        (_, None) => Estado::ChaveAusente,
        (Some(n), Some(chave)) => match n.indice_datajud() {
            None => Estado::ErroConsulta("não sei o índice deste tribunal no DataJud".into()),
            Some(indice) => {
                let numero_20: String =
                    n.formatado().chars().filter(char::is_ascii_digit).collect();
                match consultar(&indice, chave, &numero_20).await.and_then(|c| {
                    datajud::ler_resposta(&c)
                        .context("a resposta do DataJud não veio no formato esperado")
                }) {
                    Ok(v) if v.is_empty() => Estado::NaoEncontrado,
                    Ok(v) => {
                        ps = v;
                        Estado::SemNovidades
                    }
                    Err(e) => Estado::ErroConsulta(format!("{e:#}")),
                }
            }
        },
    };
    let novas = datajud::novas(&ps, &vistas);
    let estado = match estado {
        Estado::SemNovidades if !novas.is_empty() => Estado::Novidades(novas.len()),
        e => e,
    };
    let texto = datajud::relatorio(&base, &estado, &ps, &novas, &palavras);
    let rel = pasta.join(format!("{base}.md"));
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&rel)
        .with_context(|| format!("abrindo {}", rel.display()))?;
    writeln!(f, "{texto}")?;
    f.sync_all()?;
    if matches!(estado, Estado::Novidades(_)) {
        let mut todas = vistas;
        todas.extend(novas.iter().map(|m| datajud::chave(m)));
        let tmp = arq_vistas.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(&todas)?)?;
        std::fs::rename(&tmp, &arq_vistas)?;
    }
    Ok(Resultado {
        texto,
        codigo: estado.codigo_saida(),
        sigiloso: ps.iter().any(|p| p.nivel_sigilo.unwrap_or(0) > 0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sem_chave_ou_numero_invalido_nao_consulta() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let a = |numero: &str| ArgsProcesso {
            numero: numero.into(),
            chave: None,
            alertas: vec![],
            estado: Some(dir.path().to_path_buf()),
        };
        assert_eq!(acompanhar(a("123")).await?.codigo, 1);
        // Número com dígito certo, sem chave: chave-ausente, sem tocar a rede.
        assert_eq!(acompanhar(a("0000832-35.2018.4.01.3202")).await?.codigo, 1);
        let rel = std::fs::read_to_string(dir.path().join("0000832-35.2018.4.01.3202.md"))?;
        assert!(rel.contains("chave-ausente") && rel.contains("datajud-wiki"));
        Ok(())
    }
}
