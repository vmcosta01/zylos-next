//! F49.18: grupo de chaves da sala (MLS, RFC 9420). Cada pessoa tem o seu
//! `Membro`; o servidor só repassa pacotes de chaves, commits e welcomes, que
//! não consegue abrir. A chave de mídia de cada remetente sai do segredo da
//! época (`export_secret`) e muda quando alguém entra ou sai.
//!
//! Limites conhecidos (RFC 9605, seção 9): todos do grupo conhecem as chaves de
//! todos, então um membro poderia forjar quadros em nome de outro; e o servidor
//! poderia trocar o pacote de chaves de quem entra. Contra o segundo, todos
//! comparam o `codigo_de_seguranca` em voz alta.

use openmls::prelude::tls_codec::*;
use openmls::prelude::*;
use openmls_libcrux_crypto::Provider;
use openmls_traits::random::OpenMlsRand;
use openmls_traits::signatures::{Signer, SignerError};

use crate::sframe::ChaveBase;

pub const SUITE: Ciphersuite = Ciphersuite::MLS_128_DHKEMX25519_AES128GCM_SHA256_Ed25519;

#[derive(Debug, thiserror::Error)]
pub enum ErroGrupo {
    #[error("erro do MLS: {0}")]
    Mls(String),
    #[error("ainda não está num grupo")]
    SemGrupo,
    #[error("mensagem mal formada: {0}")]
    Codec(String),
}

fn mls(e: impl std::fmt::Debug) -> ErroGrupo {
    ErroGrupo::Mls(format!("{e:?}"))
}

fn codec(e: impl std::fmt::Debug) -> ErroGrupo {
    ErroGrupo::Codec(format!("{e:?}"))
}

/// Chave de assinatura Ed25519 do membro. Feita aqui, no lugar do `openmls_basic_credential`,
/// porque aquele traz P-256/P-384 (e o `crypto-bigint` 0.5, com falha conhecida) que a sala
/// não usa: a suíte é X25519/AES-128-GCM/Ed25519.
struct Assinatura(ed25519_dalek::SigningKey);

impl Signer for Assinatura {
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignerError> {
        use ed25519_dalek::Signer as _;
        Ok(self.0.sign(payload).to_bytes().to_vec())
    }

    fn signature_scheme(&self) -> SignatureScheme {
        SignatureScheme::ED25519
    }
}

pub struct Membro {
    provedor: Provider,
    assinatura: Assinatura,
    credencial: CredentialWithKey,
    grupo: Option<MlsGroup>,
}

impl Membro {
    pub fn novo(nome: &str) -> Result<Membro, ErroGrupo> {
        let provedor = Provider::new().map_err(mls)?;
        let semente: [u8; 32] = provedor.rand().random_array().map_err(mls)?;
        let assinatura = Assinatura(ed25519_dalek::SigningKey::from_bytes(&semente));
        let credencial = CredentialWithKey {
            credential: BasicCredential::new(nome.as_bytes().to_vec()).into(),
            signature_key: assinatura.0.verifying_key().to_bytes().to_vec().into(),
        };
        Ok(Membro {
            provedor,
            assinatura,
            credencial,
            grupo: None,
        })
    }

    /// Pacote de chaves para quem já está na sala nos adicionar.
    pub fn pacote_de_chaves(&self) -> Result<Vec<u8>, ErroGrupo> {
        let bundle = KeyPackage::builder()
            .build(
                SUITE,
                &self.provedor,
                &self.assinatura,
                self.credencial.clone(),
            )
            .map_err(mls)?;
        bundle.key_package().tls_serialize_detached().map_err(codec)
    }

    pub fn criar_grupo(&mut self, id: &[u8]) -> Result<(), ErroGrupo> {
        let config = MlsGroupCreateConfig::builder()
            .ciphersuite(SUITE)
            .use_ratchet_tree_extension(true)
            .build();
        let grupo = MlsGroup::new_with_group_id(
            &self.provedor,
            &self.assinatura,
            &config,
            GroupId::from_slice(id),
            self.credencial.clone(),
        )
        .map_err(mls)?;
        self.grupo = Some(grupo);
        Ok(())
    }

    /// Adiciona quem mandou o pacote de chaves: devolve (commit para quem já está,
    /// welcome para quem entra).
    pub fn adicionar(&mut self, pacote: &[u8]) -> Result<(Vec<u8>, Vec<u8>), ErroGrupo> {
        let grupo = self.grupo.as_mut().ok_or(ErroGrupo::SemGrupo)?;
        let pacote = KeyPackageIn::tls_deserialize_exact(pacote).map_err(codec)?;
        let pacote = pacote
            .validate(self.provedor.crypto(), ProtocolVersion::Mls10)
            .map_err(mls)?;
        let (commit, welcome, _info) = grupo
            .add_members(&self.provedor, &self.assinatura, &[pacote])
            .map_err(mls)?;
        grupo.merge_pending_commit(&self.provedor).map_err(mls)?;
        Ok((
            commit.tls_serialize_detached().map_err(codec)?,
            welcome.tls_serialize_detached().map_err(codec)?,
        ))
    }

    pub fn entrar(&mut self, welcome: &[u8]) -> Result<(), ErroGrupo> {
        let welcome = MlsMessageIn::tls_deserialize_exact(welcome).map_err(codec)?;
        let MlsMessageBodyIn::Welcome(welcome) = welcome.extract() else {
            return Err(ErroGrupo::Codec("não é um welcome".into()));
        };
        let config = MlsGroupJoinConfig::builder()
            .use_ratchet_tree_extension(true)
            .build();
        let preparado =
            StagedWelcome::new_from_welcome(&self.provedor, &config, welcome, None).map_err(mls)?;
        self.grupo = Some(preparado.into_group(&self.provedor).map_err(mls)?);
        Ok(())
    }

    /// Aplica um commit de outra pessoa. Se ele nos tirou do grupo, sai do grupo.
    pub fn processar(&mut self, commit: &[u8]) -> Result<(), ErroGrupo> {
        let grupo = self.grupo.as_mut().ok_or(ErroGrupo::SemGrupo)?;
        let mensagem = MlsMessageIn::tls_deserialize_exact(commit).map_err(codec)?;
        let mensagem = mensagem.try_into_protocol_message().map_err(mls)?;
        let processada = grupo
            .process_message(&self.provedor, mensagem)
            .map_err(mls)?;
        let ProcessedMessageContent::StagedCommitMessage(preparado) = processada.into_content()
        else {
            return Err(ErroGrupo::Codec("não é um commit".into()));
        };
        grupo
            .merge_staged_commit(&self.provedor, *preparado)
            .map_err(mls)?;
        if !grupo.is_active() {
            self.grupo = None;
        }
        Ok(())
    }

    pub fn remover(&mut self, indice: u32) -> Result<Vec<u8>, ErroGrupo> {
        if Some(indice) == self.meu_indice() {
            return Err(ErroGrupo::Mls("para sair da sala, feche a conexão".into()));
        }
        let grupo = self.grupo.as_mut().ok_or(ErroGrupo::SemGrupo)?;
        let (commit, _welcome, _info) = grupo
            .remove_members(
                &self.provedor,
                &self.assinatura,
                &[LeafNodeIndex::new(indice)],
            )
            .map_err(mls)?;
        grupo.merge_pending_commit(&self.provedor).map_err(mls)?;
        commit.tls_serialize_detached().map_err(codec)
    }
}

impl Membro {
    pub fn epoca(&self) -> Option<u64> {
        self.grupo.as_ref().map(|g| g.epoch().as_u64())
    }

    pub fn meu_indice(&self) -> Option<u32> {
        self.grupo.as_ref().map(|g| g.own_leaf_index().u32())
    }

    pub fn indices(&self) -> Vec<u32> {
        self.grupo
            .iter()
            .flat_map(|g| g.members().map(|m| m.index.u32()))
            .collect()
    }

    /// Chave base de mídia do remetente `indice` na época atual.
    pub fn chave_base(&self, indice: u32) -> Result<ChaveBase, ErroGrupo> {
        let grupo = self.grupo.as_ref().ok_or(ErroGrupo::SemGrupo)?;
        let segredo = grupo
            .export_secret(
                self.provedor.crypto(),
                "zylos sala sframe",
                &indice.to_be_bytes(),
                32,
            )
            .map_err(mls)?;
        let chave: [u8; 32] = segredo.try_into().map_err(mls)?;
        Ok(ChaveBase::nova(chave))
    }

    /// Código que todos veem igual quando ninguém (nem o servidor) se infiltrou no
    /// grupo: as pessoas comparam em voz alta. Muda a cada entrada ou saída.
    pub fn codigo_de_seguranca(&self) -> Option<String> {
        let bytes = self.grupo.as_ref()?.epoch_authenticator().as_slice();
        let valor = bytes
            .get(..5)?
            .iter()
            .fold(0u64, |v, b| (v << 8) | u64::from(*b));
        let n = valor % 1_000_000_000_000;
        Some(format!(
            "{:04} {:04} {:04}",
            n / 100_000_000,
            n / 10_000 % 10_000,
            n % 10_000
        ))
    }

    /// Identificador da chave de `indice` na época atual (época nos bits altos).
    pub fn kid(&self, indice: u32) -> Option<u64> {
        if indice >= 1 << 16 {
            return None;
        }
        self.epoca().map(|epoca| (epoca << 16) | u64::from(indice))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sframe::{Cifrador, Decifrador};

    #[test]
    fn suite_usa_a_mesma_assinatura_da_chave_propria() {
        assert_eq!(SUITE.signature_algorithm(), SignatureScheme::ED25519);
    }

    /// Ana cria a sala; Bia e Caio entram (Bia aplica o commit da entrada do Caio).
    fn tres() -> (Membro, Membro, Membro) {
        let mut ana = Membro::novo("Ana").unwrap();
        let mut bia = Membro::novo("Bia").unwrap();
        let mut caio = Membro::novo("Caio").unwrap();
        ana.criar_grupo(b"sala-teste").unwrap();
        let (_, welcome_bia) = ana.adicionar(&bia.pacote_de_chaves().unwrap()).unwrap();
        bia.entrar(&welcome_bia).unwrap();
        let (commit_caio, welcome_caio) = ana.adicionar(&caio.pacote_de_chaves().unwrap()).unwrap();
        bia.processar(&commit_caio).unwrap();
        caio.entrar(&welcome_caio).unwrap();
        (ana, bia, caio)
    }

    fn quadro_de(quem: &Membro, quadro: &[u8]) -> Vec<u8> {
        let eu = quem.meu_indice().unwrap();
        Cifrador::novo(&quem.chave_base(eu).unwrap(), quem.kid(eu).unwrap())
            .cifrar(b"meta", quadro)
            .unwrap()
    }

    fn leitor(quem: &Membro, remetente: u32) -> Decifrador {
        let mut d = Decifrador::default();
        d.incluir(
            &quem.chave_base(remetente).unwrap(),
            quem.kid(remetente).unwrap(),
        );
        d
    }

    #[test]
    fn tres_pessoas_mesma_chave() {
        let (ana, bia, caio) = tres();
        let epoca = ana.epoca().unwrap();
        assert_eq!(bia.epoca(), Some(epoca));
        assert_eq!(caio.epoca(), Some(epoca));
        assert_eq!(ana.indices().len(), 3);
        let codigo = ana.codigo_de_seguranca().unwrap();
        assert_eq!(codigo.len(), 14);
        assert_eq!(bia.codigo_de_seguranca().as_ref(), Some(&codigo));
        assert_eq!(caio.codigo_de_seguranca(), Some(codigo));
        let indice_ana = ana.meu_indice().unwrap();
        let sframe = quadro_de(&ana, b"ola, grupo!");
        for outro in [&bia, &caio] {
            let claro = leitor(outro, indice_ana)
                .decifrar(b"meta", &sframe)
                .unwrap();
            assert_eq!(claro, b"ola, grupo!");
        }
    }

    #[test]
    fn quem_sai_nao_le_mais() {
        let (mut ana, mut bia, mut caio) = tres();
        let indice_ana = ana.meu_indice().unwrap();
        let mut leitor_velho_da_bia = leitor(&bia, indice_ana);
        let kid_velho = ana.kid(indice_ana).unwrap();

        assert!(
            ana.remover(indice_ana).is_err(),
            "remover a si mesmo é recusado"
        );
        let codigo_antes = ana.codigo_de_seguranca();
        let commit = ana.remover(bia.meu_indice().unwrap()).unwrap();
        assert_ne!(ana.codigo_de_seguranca(), codigo_antes);
        caio.processar(&commit).unwrap();
        bia.processar(&commit).unwrap();
        assert_eq!(bia.epoca(), None, "Bia saiu do grupo");
        assert_ne!(
            ana.kid(indice_ana),
            Some(kid_velho),
            "época nova, chave nova"
        );

        let sframe = quadro_de(&ana, b"so para quem ficou");
        let claro = leitor(&caio, indice_ana)
            .decifrar(b"meta", &sframe)
            .unwrap();
        assert_eq!(claro, b"so para quem ficou");
        assert!(leitor_velho_da_bia.decifrar(b"meta", &sframe).is_err());
    }
}
