//! # Assinatura Local para Aprovações de Alta Consequência
//!
//! Este módulo implementa assinatura criptográfica local usando Ed25519 para
//! garantir que aprovações sensíveis (pagamentos, exclusões, envios externos)
//! sejam feitas na própria máquina do usuário, não apenas através de sessão web.

use chrono::{DateTime, Utc};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Onde fica a chave de aprovação deste computador: `ZYLOS_APROVACAO_CHAVE_ARQUIVO`, senão
/// `~/.zylos/aprovacao.chave` (USERPROFILE no Windows, HOME no resto). O CLI e o desktop
/// usam a mesma, então a chave cadastrada no gateway vale nos dois.
pub fn caminho_chave_padrao(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(p) = env("ZYLOS_APROVACAO_CHAVE_ARQUIVO").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    let casa = env("USERPROFILE")
        .filter(|p| !p.is_empty())
        .or_else(|| env("HOME").filter(|p| !p.is_empty()))?;
    Some(PathBuf::from(casa).join(".zylos").join("aprovacao.chave"))
}

#[cfg(test)]
mod tests_caminho {
    use super::*;

    fn de(pares: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| {
            pares
                .iter()
                .find(|(c, _)| *c == k)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn variavel_vence_e_vazia_e_ignorada() {
        assert_eq!(
            caminho_chave_padrao(de(&[("ZYLOS_APROVACAO_CHAVE_ARQUIVO", "/tmp/a.chave")])),
            Some(PathBuf::from("/tmp/a.chave"))
        );
        assert_eq!(
            caminho_chave_padrao(de(&[
                ("ZYLOS_APROVACAO_CHAVE_ARQUIVO", ""),
                ("HOME", "/home/u")
            ])),
            Some(PathBuf::from("/home/u/.zylos/aprovacao.chave"))
        );
    }

    #[test]
    fn userprofile_antes_de_home_e_none_sem_casa() {
        assert_eq!(
            caminho_chave_padrao(de(&[("USERPROFILE", r"C:\Users\t"), ("HOME", "/h")])),
            Some(
                PathBuf::from(r"C:\Users\t")
                    .join(".zylos")
                    .join("aprovacao.chave")
            )
        );
        assert_eq!(caminho_chave_padrao(de(&[])), None);
    }
}

/// Mensagem assinada no formato: "zylos-aprovacao-v1\n{aprovacao_id}\n{decisao}\n{hash_argumentos}\n{emitida_em RFC3339 segundos}\n{nonce}"
pub fn mensagem(
    aprovacao_id: &str,
    decisao: &str,
    hash_argumentos: &str,
    emitida_em: &DateTime<Utc>,
    nonce: &str,
) -> Vec<u8> {
    format!(
        "zylos-aprovacao-v1\n{}\n{}\n{}\n{}\n{}",
        aprovacao_id,
        decisao,
        hash_argumentos,
        emitida_em.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        nonce
    )
    .into_bytes()
}

/// Decisão assinada que será enviada ao servidor para validação
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisaoAssinada {
    pub aprovacao_id: String,
    pub decisao: String,
    pub hash_argumentos: String,
    pub emitida_em: DateTime<Utc>,
    pub nonce: String,
    pub chave_publica: String,
    pub assinatura: String,
}

/// Chave criptográfica local da máquina do usuário
pub struct ChaveLocal {
    signing_key: SigningKey,
}

impl ChaveLocal {
    /// Abre uma chave existente ou cria uma nova no caminho especificado.
    /// A chave é armazenada em formato hexadecimal (32 bytes = 64 caracteres hex).
    /// No Unix, o arquivo recebe permissão 0600 (somente leitura/escrita para o dono).
    pub fn abrir_ou_criar(caminho: &Path) -> Result<Self, String> {
        if caminho.exists() {
            // Chave que outros usuários da máquina leem não prova nada (revisão Opus).
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let modo = std::fs::metadata(caminho)
                    .map_err(|e| format!("Falha ao ler metadados: {}", e))?
                    .permissions()
                    .mode()
                    & 0o777;
                if modo & 0o077 != 0 {
                    return Err(format!(
                        "Permissão insegura no arquivo de chave ({modo:o}); use chmod 600"
                    ));
                }
            }
            let hex_content = std::fs::read_to_string(caminho)
                .map_err(|e| format!("Falha ao ler arquivo de chave: {}", e))?;

            let bytes = hex::decode(hex_content.trim())
                .map_err(|e| format!("Chave inválida no arquivo: {}", e))?;

            if bytes.len() != 32 {
                return Err(format!(
                    "Tamanho de chave inválido: esperado 32 bytes, encontrado {}",
                    bytes.len()
                ));
            }

            let mut key_bytes = [0u8; 32];
            key_bytes.copy_from_slice(&bytes);

            let signing_key = SigningKey::from_bytes(&key_bytes);
            Ok(Self { signing_key })
        } else {
            let mut csprng = OsRng;
            let signing_key = SigningKey::generate(&mut csprng);
            let hex_key = hex::encode(signing_key.to_bytes());

            // Criada já 0600 (revisão Opus): gravar e depois trocar a permissão deixava
            // uma janela em que outro usuário da máquina lia a chave.
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                let mut f = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(caminho)
                    .map_err(|e| format!("Falha ao criar arquivo de chave: {}", e))?;
                std::io::Write::write_all(&mut f, hex_key.as_bytes())
                    .map_err(|e| format!("Falha ao gravar arquivo de chave: {}", e))?;
            }
            #[cfg(not(unix))]
            std::fs::write(caminho, &hex_key)
                .map_err(|e| format!("Falha ao gravar arquivo de chave: {}", e))?;

            Ok(Self { signing_key })
        }
    }

    /// Retorna a chave pública em formato hexadecimal
    pub fn publica_hex(&self) -> String {
        hex::encode(self.signing_key.verifying_key().to_bytes())
    }

    /// Assina uma decisão de aprovação com nonce aleatório de 16 bytes (32 caracteres hex)
    pub fn assinar(
        &self,
        aprovacao_id: &str,
        decisao: &str,
        hash_argumentos: &str,
        agora: DateTime<Utc>,
    ) -> DecisaoAssinada {
        let mut nonce_bytes = [0u8; 16];
        rand::RngCore::fill_bytes(&mut OsRng, &mut nonce_bytes);
        let nonce = hex::encode(nonce_bytes);

        let msg = mensagem(aprovacao_id, decisao, hash_argumentos, &agora, &nonce);
        let signature = self.signing_key.sign(&msg);

        DecisaoAssinada {
            aprovacao_id: aprovacao_id.to_string(),
            decisao: decisao.to_string(),
            hash_argumentos: hash_argumentos.to_string(),
            emitida_em: agora,
            nonce,
            chave_publica: self.publica_hex(),
            assinatura: hex::encode(signature.to_bytes()),
        }
    }
}

/// Razões para recusa de uma decisão assinada
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recusa {
    ChaveNaoCadastrada,
    AssinaturaInvalida,
    OutraAprovacao,
    ArgumentosMudaram,
    Velha { segundos: i64 },
    NonceRepetido,
}

/// Decisões que podem ser assinadas (as de `ApprovalDecision::as_str`).
pub const DECISOES: &[&str] = &["allow_once", "allow_session", "allow_always", "refuse"];

/// Valida uma decisão assinada no servidor. O chamador grava o nonce em `vistos` na mesma
/// transação em que aplica a decisão, para duas chegadas simultâneas não passarem.
///
/// # Parâmetros
/// - `d`: Decisão assinada a ser validada
/// - `aprovacao_id`: ID da aprovação original
/// - `hash_argumentos`: Hash dos argumentos da aprovação original
/// - `cadastradas`: Lista de chaves públicas cadastradas (em hex)
/// - `agora`: Timestamp atual para validação de tempo
/// - `validade_s`: Validade máxima da assinatura em segundos
/// - `vistos`: Conjunto de nonces já vistos (para prevenir replay)
///
/// # Retorno
/// - `Ok(())` se a assinatura for válida
/// - `Err(Recusa)` com o motivo da recusa
pub fn conferir(
    d: &DecisaoAssinada,
    aprovacao_id: &str,
    hash_argumentos: &str,
    cadastradas: &[String],
    agora: DateTime<Utc>,
    validade_s: i64,
    vistos: &HashSet<String>,
) -> Result<(), Recusa> {
    // Campos com quebra de linha deixariam a mensagem ambígua; decisão só as conhecidas.
    let campos = [&d.aprovacao_id, &d.decisao, &d.hash_argumentos, &d.nonce];
    if campos.iter().any(|c| c.contains('\n') || c.contains('\r'))
        || !DECISOES.contains(&d.decisao.as_str())
    {
        return Err(Recusa::AssinaturaInvalida);
    }
    // Verifica se a chave está cadastrada (hex sem diferenciar maiúsculas)
    if !cadastradas
        .iter()
        .any(|c| c.eq_ignore_ascii_case(&d.chave_publica))
    {
        return Err(Recusa::ChaveNaoCadastrada);
    }

    // Verifica se o ID da aprovação corresponde
    if d.aprovacao_id != aprovacao_id {
        return Err(Recusa::OutraAprovacao);
    }

    // Verifica se o hash dos argumentos corresponde
    if d.hash_argumentos != hash_argumentos {
        return Err(Recusa::ArgumentosMudaram);
    }

    // Verifica se o nonce já foi usado
    if vistos.contains(&d.nonce) {
        return Err(Recusa::NonceRepetido);
    }

    // Verifica a validade temporal
    let diff = agora.signed_duration_since(d.emitida_em);
    let diff_seconds = diff.num_seconds();

    // Não pode ser mais velha que validade_s segundos
    if diff_seconds > validade_s {
        return Err(Recusa::Velha {
            segundos: diff_seconds,
        });
    }

    // Não pode estar mais de 60 segundos no futuro
    if diff_seconds < -60 {
        return Err(Recusa::Velha {
            segundos: diff_seconds,
        });
    }

    // Verifica a assinatura
    let public_key_bytes = hex::decode(&d.chave_publica).map_err(|_| Recusa::AssinaturaInvalida)?;

    if public_key_bytes.len() != 32 {
        return Err(Recusa::AssinaturaInvalida);
    }

    let mut pk_bytes = [0u8; 32];
    pk_bytes.copy_from_slice(&public_key_bytes);

    let verifying_key =
        VerifyingKey::from_bytes(&pk_bytes).map_err(|_| Recusa::AssinaturaInvalida)?;

    let signature_bytes = hex::decode(&d.assinatura).map_err(|_| Recusa::AssinaturaInvalida)?;

    if signature_bytes.len() != 64 {
        return Err(Recusa::AssinaturaInvalida);
    }

    let mut sig_bytes = [0u8; 64];
    sig_bytes.copy_from_slice(&signature_bytes);

    let signature = Signature::from_bytes(&sig_bytes);

    let msg = mensagem(
        &d.aprovacao_id,
        &d.decisao,
        &d.hash_argumentos,
        &d.emitida_em,
        &d.nonce,
    );

    verifying_key
        .verify(&msg, &signature)
        .map_err(|_| Recusa::AssinaturaInvalida)?;

    Ok(())
}

/// SHA-256 em hexadecimal do JSON de argumentos de um pedido: o que a decisão assinada
/// prende (o gateway e o `zylos-cli aprovacoes assinar` calculam igual).
pub fn hash_argumentos(arguments_json: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(arguments_json.as_bytes()))
}

#[cfg(test)]
mod tests_hash {
    #[test]
    fn hash_argumentos_e_sha256_hex() {
        assert_eq!(
            super::hash_argumentos("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

/// Verifica se uma categoria de ação exige assinatura local quando ZYLOS_APROVACAO_ASSINADA=1
///
/// Categorias que exigem assinatura:
/// - payment (pagamentos/transferências)
/// - delete_resource (exclusão de recursos)
/// - send_message (envio para externos)
/// - sign_document (assinatura de documentos legais)
/// - deploy (mudança de infraestrutura)
pub fn exige_assinatura(categoria: &str) -> bool {
    matches!(
        categoria,
        "payment" | "delete_resource" | "send_message" | "sign_document" | "deploy"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teste_ida_e_volta_assinar_conferir() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let agora = Utc::now();

        let decisao = chave.assinar("aprov-123", "allow_once", "hash-abc123", agora);

        let cadastradas = vec![chave.publica_hex()];
        let vistos = HashSet::new();

        let resultado = conferir(
            &decisao,
            "aprov-123",
            "hash-abc123",
            &cadastradas,
            agora,
            300,
            &vistos,
        );

        assert!(resultado.is_ok());
    }

    #[test]
    fn teste_recusa_chave_nao_cadastrada() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let agora = Utc::now();

        let decisao = chave.assinar("aprov-123", "allow_once", "hash-abc123", agora);

        let cadastradas = vec!["outra-chave".to_string()];
        let vistos = HashSet::new();

        let resultado = conferir(
            &decisao,
            "aprov-123",
            "hash-abc123",
            &cadastradas,
            agora,
            300,
            &vistos,
        );

        assert_eq!(resultado, Err(Recusa::ChaveNaoCadastrada));
    }

    #[test]
    fn teste_recusa_assinatura_invalida() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let agora = Utc::now();

        let mut decisao = chave.assinar("aprov-123", "allow_once", "hash-abc123", agora);

        // Corrompe a assinatura
        decisao.assinatura = "a".repeat(128);

        let cadastradas = vec![chave.publica_hex()];
        let vistos = HashSet::new();

        let resultado = conferir(
            &decisao,
            "aprov-123",
            "hash-abc123",
            &cadastradas,
            agora,
            300,
            &vistos,
        );

        assert_eq!(resultado, Err(Recusa::AssinaturaInvalida));
    }

    #[test]
    fn teste_recusa_outra_aprovacao() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let agora = Utc::now();

        let decisao = chave.assinar("aprov-123", "allow_once", "hash-abc123", agora);

        let cadastradas = vec![chave.publica_hex()];
        let vistos = HashSet::new();

        let resultado = conferir(
            &decisao,
            "aprov-999",
            "hash-abc123",
            &cadastradas,
            agora,
            300,
            &vistos,
        );

        assert_eq!(resultado, Err(Recusa::OutraAprovacao));
    }

    #[test]
    fn teste_recusa_argumentos_mudaram() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let agora = Utc::now();

        let decisao = chave.assinar("aprov-123", "allow_once", "hash-abc123", agora);

        let cadastradas = vec![chave.publica_hex()];
        let vistos = HashSet::new();

        let resultado = conferir(
            &decisao,
            "aprov-123",
            "hash-diferente",
            &cadastradas,
            agora,
            300,
            &vistos,
        );

        assert_eq!(resultado, Err(Recusa::ArgumentosMudaram));
    }

    #[test]
    fn teste_recusa_velha() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let antiga = Utc::now() - chrono::Duration::seconds(600);

        let decisao = chave.assinar("aprov-123", "allow_once", "hash-abc123", antiga);

        let cadastradas = vec![chave.publica_hex()];
        let vistos = HashSet::new();
        let agora = Utc::now();

        let resultado = conferir(
            &decisao,
            "aprov-123",
            "hash-abc123",
            &cadastradas,
            agora,
            300,
            &vistos,
        );

        assert!(matches!(resultado, Err(Recusa::Velha { .. })));
    }

    #[test]
    fn teste_recusa_nonce_repetido() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let agora = Utc::now();

        let decisao = chave.assinar("aprov-123", "allow_once", "hash-abc123", agora);

        let cadastradas = vec![chave.publica_hex()];
        let mut vistos = HashSet::new();
        vistos.insert(decisao.nonce.clone());

        let resultado = conferir(
            &decisao,
            "aprov-123",
            "hash-abc123",
            &cadastradas,
            agora,
            300,
            &vistos,
        );

        assert_eq!(resultado, Err(Recusa::NonceRepetido));
    }

    #[test]
    fn teste_chave_gravada_e_relida() {
        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let chave1 = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let publica1 = chave1.publica_hex();

        // Fecha e reabre
        drop(chave1);

        let chave2 = ChaveLocal::abrir_ou_criar(caminho).unwrap();
        let publica2 = chave2.publica_hex();

        assert_eq!(publica1, publica2);
    }

    #[cfg(unix)]
    #[test]
    fn teste_permissao_0600_no_unix() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().unwrap();
        let caminho_buf = temp.path().join("chave_local");
        let caminho = caminho_buf.as_path();

        let _chave = ChaveLocal::abrir_ou_criar(caminho).unwrap();

        let metadata = std::fs::metadata(caminho).unwrap();
        let mode = metadata.permissions().mode() & 0o777;

        assert_eq!(mode, 0o600);
    }

    #[test]
    fn teste_exige_assinatura() {
        assert!(exige_assinatura("payment"));
        assert!(exige_assinatura("delete_resource"));
        assert!(exige_assinatura("send_message"));
        assert!(exige_assinatura("sign_document"));

        assert!(exige_assinatura("deploy"));
        assert!(!exige_assinatura("read_sensitive"));
        assert!(!exige_assinatura("low_risk"));
    }

    #[test]
    fn decisao_desconhecida_ou_com_quebra_de_linha_e_recusada() {
        let temp = tempfile::tempdir().unwrap();
        let chave = ChaveLocal::abrir_ou_criar(&temp.path().join("k")).unwrap();
        let agora = Utc::now();
        let cad = vec![chave.publica_hex().to_ascii_uppercase()];
        let vistos = HashSet::new();
        let ok = chave.assinar("a1", "allow_once", "h", agora);
        // Chave cadastrada em maiúsculas também vale.
        assert_eq!(conferir(&ok, "a1", "h", &cad, agora, 60, &vistos), Ok(()));
        for decisao in ["aprovar", "allow_once\nrefuse"] {
            let d = chave.assinar("a1", decisao, "h", agora);
            assert_eq!(
                conferir(&d, "a1", "h", &cad, agora, 60, &vistos),
                Err(Recusa::AssinaturaInvalida),
                "{decisao:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn chave_com_permissao_aberta_e_recusada() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let caminho = temp.path().join("k");
        ChaveLocal::abrir_ou_criar(&caminho).unwrap();
        std::fs::set_permissions(&caminho, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(ChaveLocal::abrir_ou_criar(&caminho).is_err());
    }
}
