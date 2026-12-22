//! `zylos nfse`: emite e cancela NFS-e nacional (F66.16). Nada sai sem o dono digitar a confirmação
//! no terminal, ligada ao SHA-256 do XML assinado. Chave e certificado A1 (PEM) ficam no cofre
//! (ZYLOS_COFRE_DB, ZYLOS_COFRE_SENHA).
use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand, ValueEnum};
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use zylos_juridico::nfse::{self, Ambiente, Assinador, Emitente, Pedido};

#[derive(Clone, Copy, ValueEnum)]
pub enum Amb {
    Restrita,
    Producao,
}
fn ambiente(a: Amb) -> Ambiente {
    match a {
        Amb::Restrita => Ambiente::ProducaoRestrita,
        Amb::Producao => Ambiente::Producao,
    }
}
#[derive(Args)]
pub struct ArgsNfse {
    /// JSON do emitente (CNPJ, município, regime)
    #[arg(long)]
    pub emitente: PathBuf,
    /// produção restrita (teste) ou produção (vale de verdade)
    #[arg(long, value_enum, default_value = "restrita")]
    pub ambiente: Amb,
    /// Arquivo onde cada envio fica registrado (uma linha JSON por envio)
    #[arg(long, default_value = "nfse-registro.jsonl")]
    pub registro: PathBuf,
    #[command(subcommand)]
    pub acao: AcaoNfse,
}
#[derive(Subcommand)]
pub enum AcaoNfse {
    /// Monta, assina e, com a sua confirmação, emite
    Emitir {
        /// JSON do pedido (série, número, competência, tomador, serviço, valor em centavos)
        pedido: PathBuf,
        /// Só monta e mostra o XML assinado; não envia
        #[arg(long)]
        simular: bool,
    },
    /// Cancela uma nota, com a sua confirmação
    Cancelar {
        /// Chave de acesso (50 dígitos)
        chave: String,
        /// 1 erro na emissão, 2 serviço não prestado, 9 outros
        #[arg(long)]
        codigo: String,
        #[arg(long)]
        motivo: String,
    },
}
/// Lê a chave (PEM PKCS#8) e o certificado (PEM) do cofre: chaves "nfse/chave_pem" e "nfse/cert_pem".
fn credenciais() -> Result<(String, String)> {
    let db = std::env::var("ZYLOS_COFRE_DB").context("ZYLOS_COFRE_DB não definido (cofre A1)")?;
    let senha = std::env::var("ZYLOS_COFRE_SENHA").context("ZYLOS_COFRE_SENHA não definida")?;
    let v = zylos_vault::Vault::open(Path::new(&db), &senha)
        .map_err(|e| anyhow::anyhow!("cofre indisponível: {e}"))?;
    let pega = |c: &str, aviso: &str| -> Result<String> {
        let b = v
            .retrieve_secret(c, "zylos nfse")
            .map_err(|e| anyhow::anyhow!("lendo {c} do cofre: {e}"))?
            .ok_or_else(|| anyhow::anyhow!("{aviso}"))?;
        String::from_utf8(b).map_err(|_| anyhow::anyhow!("{aviso}: {c} não está em UTF-8"))
    };
    let chave = pega(
        "nfse/chave_pem",
        "guarde a chave no cofre como nfse/chave_pem",
    )?;
    let cert = pega(
        "nfse/cert_pem",
        "guarde o certificado no cofre como nfse/cert_pem",
    )?;
    Ok((chave, cert))
}
// F66.16: aprovação do dono, envio mTLS e registro local
/// Pede a confirmação digitada. Sem terminal (pipe, robô, modelo), recusa: aprovação é do dono.
fn aprovar(resumo: &str, impressao: &str, palavra: &str) -> Result<bool> {
    // O dono tem de VER a impressão que vai digitar: entrada e saída no terminal.
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        bail!("a aprovação precisa de um terminal com o dono presente");
    }
    let curto: String = impressao.chars().take(8).collect();
    let esperado = format!("{palavra} {curto}");
    let mut saida = std::io::stdout();
    writeln!(saida, "{resumo}")?;
    writeln!(saida, "Impressão do XML assinado (SHA-256): {impressao}")?;
    writeln!(saida, "Para confirmar, digite exatamente: {esperado}")?;
    saida.flush()?;
    // Lê uma linha só; nada de retry nem de leitura parcial.
    let mut entrada = String::new();
    std::io::stdin().lock().read_line(&mut entrada)?;
    Ok(entrada.trim() == esperado)
}
/// Envia com o certificado do cliente (mTLS). Registra o recibo de saída antes.
async fn enviar(
    amb: Ambiente,
    caminho: &str,
    corpo: &serde_json::Value,
    chave_pem: &str,
    cert_pem: &str,
) -> Result<(u16, String)> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    let url = format!("https://{}{caminho}", amb.host());
    // Bloqueia a saída se não houver consentimento gravado.
    recibo::registrar(
        &Destino::de_url(TipoDestino::Conector, &url),
        corpo.to_string().as_bytes(),
        Consentimento::Aprovacao {
            id: "zylos nfse".into(),
        },
    )
    .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
    // Identidade do cliente: certificado + chave na mesma pilha PEM.
    let identidade = reqwest::Identity::from_pem(format!("{cert_pem}\n{chave_pem}").as_bytes())
        .context("falha ao montar a identidade mTLS do cliente")?;
    let cliente = reqwest::Client::builder()
        .use_rustls_tls()
        .identity(identidade)
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .context("falha ao montar o cliente HTTPS")?;
    let resposta = cliente
        .post(&url)
        .json(corpo)
        .send()
        .await
        .context("envio da NFS-e falhou")?;
    let status = resposta.status().as_u16();
    let texto = resposta
        .text()
        .await
        .context("leitura do corpo da resposta falhou")?;
    Ok((status, texto))
}
/// Acrescenta uma linha JSON ao registro (antes do envio e com a resposta).
fn registrar(caminho: &std::path::Path, linha: &serde_json::Value) -> Result<()> {
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)
        .with_context(|| format!("não foi possível abrir o registro {}", caminho.display()))?;
    writeln!(arquivo, "{}", linha)?;
    arquivo.flush()?;
    // O registro é a prova do envio: vai para o disco antes de seguir.
    arquivo.sync_all()?;
    Ok(())
}
/// Roda e devolve o código de saída.
pub async fn rodar(a: ArgsNfse) -> Result<i32> {
    // emitente, ambiente e credenciais
    let bruto = std::fs::read_to_string(&a.emitente)
        .map_err(|e| anyhow::anyhow!("emitente {}: {e}", a.emitente.display()))?;
    let e: Emitente =
        serde_json::from_str(&bruto).map_err(|e| anyhow::anyhow!("JSON do emitente: {e}"))?;
    let amb = ambiente(a.ambiente);
    let agora = chrono::Utc::now();
    let (chave_pem, cert_pem) = credenciais()?;
    let assinador = Assinador::de_pem(&chave_pem, &cert_pem).map_err(|e| anyhow::anyhow!("{e}"))?;
    let (id, alvo, corpo, reg) = match a.acao {
        // Emissão
        AcaoNfse::Emitir { pedido, simular } => {
            let pbr = std::fs::read_to_string(&pedido)
                .map_err(|e| anyhow::anyhow!("pedido {}: {e}", pedido.display()))?;
            let p: Pedido =
                serde_json::from_str(&pbr).map_err(|e| anyhow::anyhow!("JSON do pedido: {e}"))?;
            let hoje = agora.with_timezone(&chrono::Local).date_naive();
            nfse::validar(&e, &p, hoje).map_err(|e| anyhow::anyhow!("{e}"))?;
            let (id, dps) =
                nfse::montar_dps(amb, &e, &p, agora).map_err(|e| anyhow::anyhow!("{e}"))?;
            let assinado = assinador
                .assinar(&dps)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let imp = nfse::impressao(&assinado);
            if simular {
                println!("{}", nfse::resumo(amb, &e, &p));
                println!("impressão: {imp}");
                println!("XML assinado:\n{assinado}");
                return Ok(0);
            }
            if !aprovar(&nfse::resumo(amb, &e, &p), &imp, "EMITIR")? {
                println!("não confirmado: nada foi enviado");
                return Ok(1);
            }
            let reg = serde_json::json!({"quando": agora.to_rfc3339(), "acao": "emitir", "id": id, "impressao": imp, "ambiente": format!("{amb:?}")});
            let corpo = nfse::corpo_envio_dps(&assinado).map_err(|e| anyhow::anyhow!("{e}"))?;
            (id, "/SefinNacional/nfse".to_string(), corpo, reg)
        }
        // Cancelamento
        AcaoNfse::Cancelar {
            chave,
            codigo,
            motivo,
        } => {
            let evt = nfse::montar_cancelamento(amb, &e, &chave, &codigo, &motivo, agora)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let assinado = assinador
                .assinar(&evt)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let imp = nfse::impressao(&assinado);
            let resumo =
                format!("Cancelar a NFS-e {chave}\nMotivo ({codigo}): {motivo}\nAmbiente: {amb:?}");
            if !aprovar(&resumo, &imp, "CANCELAR")? {
                println!("não confirmado: nada foi enviado");
                return Ok(1);
            }
            let alvo = format!("/SefinNacional/nfse/{chave}/eventos");
            let corpo = nfse::corpo_envio_evento(&assinado).map_err(|e| anyhow::anyhow!("{e}"))?;
            let reg = serde_json::json!({"quando": agora.to_rfc3339(), "acao": "cancelar", "id": chave, "impressao": imp, "ambiente": format!("{amb:?}")});
            (chave, alvo, corpo, reg)
        }
    };
    // registro prévio e envio
    registrar(&a.registro, &reg)?;
    let (status, resposta) = match enviar(amb, &alvo, &corpo, &chave_pem, &cert_pem).await {
        Ok(r) => r,
        Err(erro) => {
            // O pedido pode ter chegado: fica registrado para não repetir às cegas.
            let falha = serde_json::json!({"quando": chrono::Utc::now().to_rfc3339(), "acao": "falha", "id": id, "erro": format!("{erro:#}")});
            if let Err(e) = registrar(&a.registro, &falha) {
                eprintln!("⚠️ não consegui registrar a falha: {e:#}");
            }
            return Err(erro.context("o envio falhou; confira no portal antes de tentar de novo"));
        }
    };
    println!("status: {status}");
    println!("{resposta}");
    let resp_reg = serde_json::json!({"quando": chrono::Utc::now().to_rfc3339(), "acao": "resposta", "id": id, "status": status, "resposta": resposta});
    if let Err(e) = registrar(&a.registro, &resp_reg) {
        eprintln!("⚠️ a resposta acima não foi registrada: {e:#}");
    }
    Ok(if (200..300).contains(&status) { 0 } else { 1 })
}
