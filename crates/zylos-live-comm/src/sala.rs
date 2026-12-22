//! F49.3: segurança da sala de reunião — convites fortes e DTLS-SRTP obrigatório.
//!
//! Lógica pura (sem I/O nem relógio próprio: `agora` vem de quem chama), para a
//! sinalização da sala (F49.4) usar. Convites têm 256 bits aleatórios, uso limitado,
//! validade e limite de tentativas erradas por origem; só o sha256 do token fica guardado.
//! Toda oferta/resposta SDP passa por [`exigir_dtls_srtp`](crate::sala::exigir_dtls_srtp): mídia sem criptografia,
//! fingerprint fraca ou chave SDES em texto são recusadas com erro claro.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};

// ------------------------------------------------------------------ convites

/// Tamanho do token de convite em bytes (256 bits, acima do mínimo de 128).
pub const BYTES_CONVITE: usize = 32;

/// Validade máxima de um convite.
pub const VALIDADE_MAXIMA_DIAS: i64 = 30;

/// Convite emitido para uma sala (guardado pelo hash do token).
#[derive(Debug, Clone)]
pub struct Convite {
    /// Sala a que o convite dá acesso.
    pub sala: String,
    /// Quantas entradas o convite permite.
    pub usos_max: u32,
    /// Quantas entradas já foram feitas.
    pub usos: u32,
    /// Instante a partir do qual o convite não vale mais.
    pub expira_em: DateTime<Utc>,
}

/// Limite de tentativas erradas por origem antes do bloqueio temporário.
#[derive(Debug, Clone)]
pub struct LimiteTentativas {
    /// Falhas toleradas dentro da janela.
    pub falhas_max: u32,
    /// Janela em que as falhas são contadas.
    pub janela: Duration,
}

impl Default for LimiteTentativas {
    fn default() -> Self {
        Self {
            falhas_max: 5,
            janela: Duration::minutes(10),
        }
    }
}

/// Por que um convite foi recusado.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroConvite {
    /// Token não existe (ou formato errado).
    #[error("convite desconhecido")]
    Desconhecido,
    /// Passou da validade.
    #[error("convite vencido")]
    Vencido,
    /// Já foi usado o máximo de vezes.
    #[error("convite já usado o máximo de vezes")]
    Esgotado,
    /// A origem errou demais e está bloqueada até `ate`.
    #[error("muitas tentativas erradas; tente de novo depois de {ate}")]
    Bloqueado {
        /// Fim do bloqueio.
        ate: DateTime<Utc>,
    },
    /// Pedido de emissão com parâmetros inválidos.
    #[error("convite inválido: {0}")]
    Invalido(String),
}

/// Convites em memória. Nunca guarda o token, só o sha256 (hex).
#[derive(Debug, Default)]
pub struct Convites {
    por_hash: HashMap<String, Convite>,
    falhas: HashMap<String, Vec<DateTime<Utc>>>,
    /// Limite de tentativas erradas por origem.
    pub limite: LimiteTentativas,
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

impl Convites {
    /// Emite um convite e devolve o token (64 caracteres hex), que só existe nesta resposta.
    pub fn emitir(
        &mut self,
        sala: &str,
        usos_max: u32,
        validade: Duration,
        agora: DateTime<Utc>,
    ) -> Result<String, ErroConvite> {
        let invalido = |m: &str| Err(ErroConvite::Invalido(m.to_string()));
        if sala.trim().is_empty() {
            return invalido("sala não pode ser vazia");
        }
        if usos_max == 0 {
            return invalido("usos_max deve ser maior que zero");
        }
        if validade <= Duration::zero() || validade > Duration::days(VALIDADE_MAXIMA_DIAS) {
            return invalido("validade deve ser positiva e de no máximo 30 dias");
        }
        let mut bytes = [0u8; BYTES_CONVITE];
        OsRng.fill_bytes(&mut bytes);
        let token = hex::encode(bytes);
        self.por_hash.insert(
            hash_token(&token),
            Convite {
                sala: sala.to_string(),
                usos_max,
                usos: 0,
                expira_em: agora + validade,
            },
        );
        Ok(token)
    }

    /// Resgata um convite: devolve a sala e consome um uso. Toda recusa (menos o
    /// bloqueio) conta como tentativa errada da `origem`; acerto não zera as falhas.
    pub fn resgatar(
        &mut self,
        token: &str,
        origem: &str,
        agora: DateTime<Utc>,
    ) -> Result<String, ErroConvite> {
        let janela = self.limite.janela;
        if let Some(lista) = self.falhas.get_mut(origem) {
            lista.retain(|f| *f > agora - janela);
            if lista.len() >= self.limite.falhas_max as usize {
                let mais_antiga = lista.iter().min().copied().unwrap_or(agora);
                return Err(ErroConvite::Bloqueado {
                    ate: mais_antiga + janela,
                });
            }
        }
        let resultado = self.consumir(token, agora);
        if resultado.is_err() {
            self.falhas
                .entry(origem.to_string())
                .or_default()
                .push(agora);
        }
        resultado
    }

    fn consumir(&mut self, token: &str, agora: DateTime<Utc>) -> Result<String, ErroConvite> {
        let formato_ok =
            token.len() == BYTES_CONVITE * 2 && token.bytes().all(|c| c.is_ascii_hexdigit());
        if !formato_ok {
            return Err(ErroConvite::Desconhecido);
        }
        let hash = hash_token(&token.to_ascii_lowercase());
        let convite = self
            .por_hash
            .get_mut(&hash)
            .ok_or(ErroConvite::Desconhecido)?;
        if agora >= convite.expira_em {
            return Err(ErroConvite::Vencido);
        }
        if convite.usos >= convite.usos_max {
            return Err(ErroConvite::Esgotado);
        }
        convite.usos += 1;
        Ok(convite.sala.clone())
    }

    /// F49.9: põe um convite já emitido antes (só o hash, de uma reunião marcada que é
    /// refeita depois de um reinício). Não troca um que já existe (os usos ficam).
    pub fn registrar_hash(
        &mut self,
        sala: &str,
        hash: &str,
        usos_max: u32,
        expira_em: DateTime<Utc>,
    ) {
        self.por_hash
            .entry(hash.to_ascii_lowercase())
            .or_insert_with(|| Convite {
                sala: sala.to_string(),
                usos_max,
                usos: 0,
                expira_em,
            });
    }

    /// Revoga um convite pelo token; `true` se existia.
    pub fn revogar(&mut self, token: &str) -> bool {
        self.por_hash
            .remove(&hash_token(&token.to_ascii_lowercase()))
            .is_some()
    }

    /// Remove convites vencidos ou esgotados (devolve quantos saíram) e esquece as
    /// falhas já fora da janela, para o mapa de origens não crescer sem limite.
    pub fn limpar_vencidos(&mut self, agora: DateTime<Utc>) -> usize {
        let janela = self.limite.janela;
        self.falhas.retain(|_, lista| {
            lista.retain(|f| *f > agora - janela);
            !lista.is_empty()
        });
        let antes = self.por_hash.len();
        self.por_hash
            .retain(|_, c| agora < c.expira_em && c.usos < c.usos_max);
        antes - self.por_hash.len()
    }
}

// ------------------------------------------------------------------ DTLS-SRTP

/// Por que um SDP foi recusado.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroSdp {
    /// Nenhuma linha `m=`.
    #[error("SDP sem nenhuma linha de mídia (m=)")]
    SemMidia,
    /// Perfil de transporte sem DTLS (ex.: `RTP/AVP`).
    #[error("mídia sem DTLS-SRTP: '{linha}' — só UDP/TLS/RTP/SAVPF é aceito")]
    PerfilSemCriptografia {
        /// A linha `m=` recusada.
        linha: String,
    },
    /// Alguma mídia ficou sem `a=fingerprint` (nem na sessão).
    #[error("SDP sem a=fingerprint: DTLS-SRTP é obrigatório")]
    SemFingerprint,
    /// Fingerprint com algoritmo fraco (ex.: sha-1).
    #[error("fingerprint {0} é fraca; use sha-256 ou melhor")]
    FingerprintFraca(String),
    /// Chave SDES em texto no SDP.
    #[error("SDP traz a=crypto (chave SDES em texto): recusado, só DTLS-SRTP")]
    ChaveNoSdp,
}

const PERFIS_ACEITOS: [&str; 4] = [
    "udp/tls/rtp/savpf",
    "udp/tls/rtp/savp",
    "udp/dtls/sctp",
    "dtls/sctp",
];

const FINGERPRINTS_ACEITAS: [&str; 3] = ["sha-256", "sha-384", "sha-512"];

/// Exige DTLS-SRTP em toda a mídia de uma oferta/resposta SDP.
pub fn exigir_dtls_srtp(sdp: &str) -> Result<(), ErroSdp> {
    // `None` = sessão; depois, uma entrada por `m=` com a fingerprint dela.
    let mut na_sessao: Option<String> = None;
    let mut por_midia: Vec<Option<String>> = Vec::new();
    for linha in sdp.lines().map(|l| l.trim_end_matches('\r')) {
        let minuscula = linha.to_ascii_lowercase();
        if minuscula.starts_with("a=crypto:") {
            return Err(ErroSdp::ChaveNoSdp);
        }
        if minuscula.starts_with("m=") {
            let perfil = minuscula.split_whitespace().nth(2).unwrap_or("");
            if !PERFIS_ACEITOS.contains(&perfil) {
                return Err(ErroSdp::PerfilSemCriptografia {
                    linha: linha.to_string(),
                });
            }
            por_midia.push(None);
        } else if let Some(resto) = minuscula.strip_prefix("a=fingerprint:") {
            let alg = resto.split_whitespace().next().unwrap_or("").to_string();
            match por_midia.last_mut() {
                Some(fp) => *fp = Some(alg),
                None => na_sessao = Some(alg),
            }
        }
    }
    if por_midia.is_empty() {
        return Err(ErroSdp::SemMidia);
    }
    for fp in &por_midia {
        let alg = fp
            .as_ref()
            .or(na_sessao.as_ref())
            .ok_or(ErroSdp::SemFingerprint)?;
        if !FINGERPRINTS_ACEITAS.contains(&alg.as_str()) {
            return Err(ErroSdp::FingerprintFraca(alg.clone()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn t0() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 15, 12, 0, 0).unwrap()
    }

    fn emitir(c: &mut Convites, usos: u32, minutos: i64) -> String {
        c.emitir("s1", usos, Duration::minutes(minutos), t0())
            .unwrap()
    }

    #[test]
    fn token_tem_256_bits_e_nao_se_repete() {
        let mut c = Convites::default();
        let (a, b) = (emitir(&mut c, 1, 5), emitir(&mut c, 1, 5));
        assert!(a.len() == 64 && a.bytes().all(|x| x.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn convite_reutilizado_ou_vencido_e_recusado() {
        let mut c = Convites::default();
        let tk = emitir(&mut c, 1, 10);
        assert_eq!(c.resgatar(&tk, "o", t0()).unwrap(), "s1");
        assert_eq!(c.resgatar(&tk, "o", t0()), Err(ErroConvite::Esgotado));
        let tk = emitir(&mut c, 1, 10);
        let fim = t0() + Duration::minutes(10);
        assert_eq!(c.resgatar(&tk, "o2", fim), Err(ErroConvite::Vencido));
        let inventado = "ab".repeat(32);
        assert_eq!(
            c.resgatar(&inventado, "o3", t0()),
            Err(ErroConvite::Desconhecido)
        );
        assert_eq!(
            c.resgatar("abc123", "o3", t0()),
            Err(ErroConvite::Desconhecido)
        );
    }

    #[test]
    fn origem_que_erra_demais_fica_bloqueada_pela_janela() {
        let mut c = Convites::default();
        let tk = emitir(&mut c, 2, 30);
        for _ in 0..5 {
            assert_eq!(
                c.resgatar("errado", "x", t0()),
                Err(ErroConvite::Desconhecido)
            );
        }
        let ate = t0() + Duration::minutes(10);
        assert_eq!(
            c.resgatar(&tk, "x", t0()),
            Err(ErroConvite::Bloqueado { ate })
        );
        assert_eq!(
            c.resgatar(&tk, "y", t0()).unwrap(),
            "s1",
            "outra origem passa"
        );
        assert_eq!(c.resgatar(&tk, "x", ate).unwrap(), "s1", "janela acabou");
        assert_eq!(c.falhas.len(), 1);
        c.limpar_vencidos(ate);
        assert!(c.falhas.is_empty(), "falhas fora da janela são esquecidas");
    }

    #[test]
    fn acerto_nao_zera_as_falhas() {
        let mut c = Convites::default();
        let tk = emitir(&mut c, 1, 30);
        for _ in 0..4 {
            c.resgatar("errado", "x", t0()).unwrap_err();
        }
        assert_eq!(c.resgatar(&tk, "x", t0()).unwrap(), "s1");
        c.resgatar("errado", "x", t0()).unwrap_err();
        assert!(matches!(
            c.resgatar(&tk, "x", t0()),
            Err(ErroConvite::Bloqueado { .. })
        ));
    }

    #[test]
    fn emitir_recusa_parametros_ruins() {
        let mut c = Convites::default();
        for (sala, usos, validade) in [
            ("", 1, Duration::minutes(5)),
            ("s", 0, Duration::minutes(5)),
            ("s", 1, Duration::zero()),
            ("s", 1, Duration::days(31)),
        ] {
            assert!(matches!(
                c.emitir(sala, usos, validade, t0()),
                Err(ErroConvite::Invalido(_))
            ));
        }
    }

    #[test]
    fn revogar_e_limpar_vencidos() {
        let mut c = Convites::default();
        let tk = emitir(&mut c, 1, 5);
        assert!(c.revogar(&tk));
        assert!(!c.revogar(&tk));
        let esgotado = emitir(&mut c, 1, 5);
        emitir(&mut c, 1, 5);
        emitir(&mut c, 1, 60);
        c.resgatar(&esgotado, "o", t0()).unwrap();
        assert_eq!(c.limpar_vencidos(t0()), 1);
        assert_eq!(c.limpar_vencidos(t0() + Duration::minutes(5)), 1);
        assert_eq!(c.limpar_vencidos(t0() + Duration::minutes(5)), 0);
    }

    const SDP_CHROME: &str = "v=0\r\no=- 123 2 IN IP4 127.0.0.1\r\ns=-\r\n\
        a=fingerprint:sha-256 AA:BB:CC\r\n\
        m=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=rtpmap:111 opus/48000/2\r\n\
        m=video 9 UDP/TLS/RTP/SAVPF 96\r\na=rtpmap:96 VP8/90000\r\n\
        m=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\n";

    #[test]
    fn sdp_com_dtls_srtp_passa() {
        assert_eq!(exigir_dtls_srtp(SDP_CHROME), Ok(()));
        let por_midia = "m=audio 9 UDP/TLS/RTP/SAVPF 111\na=fingerprint:SHA-384 AA\n";
        assert_eq!(exigir_dtls_srtp(por_midia), Ok(()));
    }

    #[test]
    fn sdp_sem_dtls_srtp_falha_com_erro_claro() {
        let fp = "a=fingerprint:sha-256 AA\r\n";
        let avp = format!("{fp}m=audio 9 RTP/AVP 0\r\n");
        assert_eq!(
            exigir_dtls_srtp(&avp),
            Err(ErroSdp::PerfilSemCriptografia {
                linha: "m=audio 9 RTP/AVP 0".into()
            })
        );
        let savpf = "m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n";
        assert_eq!(exigir_dtls_srtp(savpf), Err(ErroSdp::SemFingerprint));
        let sha1 = format!("a=fingerprint:sha-1 AA\r\n{savpf}");
        assert_eq!(
            exigir_dtls_srtp(&sha1),
            Err(ErroSdp::FingerprintFraca("sha-1".into()))
        );
        let sdes = format!("{fp}{savpf}a=crypto:1 AES_CM_128_HMAC_SHA1_80 inline:x\r\n");
        assert_eq!(exigir_dtls_srtp(&sdes), Err(ErroSdp::ChaveNoSdp));
        let so_na_1a = format!("{savpf}{fp}m=video 9 UDP/TLS/RTP/SAVPF 96\r\n");
        assert_eq!(exigir_dtls_srtp(&so_na_1a), Err(ErroSdp::SemFingerprint));
        assert_eq!(exigir_dtls_srtp(""), Err(ErroSdp::SemMidia));
        assert!(ErroSdp::SemFingerprint
            .to_string()
            .contains("DTLS-SRTP é obrigatório"));
    }
}
