//! F65.8: o que sai para fora (comentário de PR, Telegram, tela compartilhada) é refeito a
//! partir da versão mascarada, e o identificador é calculado **depois** de mascarar.
//!
//! [`preparar`] troca chaves de API, senhas anunciadas, segredos conhecidos e o SHA-256 de
//! segredos conhecidos (publicar o hash de uma chave curta deixa adivinhá-la) por
//! `[segredo removido]` e só então calcula o `id` (os 12 primeiros dígitos do SHA-256 do
//! texto publicado). Um id calculado antes de mascarar seria função do
//! segredo; este não é.
//!
//! Os segredos do gateway entram uma vez por [`instalar`]; quem publica não precisa carregá-los.

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock, RwLock};

use regex::Regex;
use sha2::{Digest, Sha256};

use crate::varredura::{self, Segredos, Tipo};

const MARCA: &str = "[segredo removido]";

static INSTALADOS: LazyLock<RwLock<Arc<Segredos>>> =
    LazyLock::new(|| RwLock::new(Arc::new(Segredos::novo())));

static HEX64: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[0-9a-fA-F]{64}\b").expect("regex fixa"));

/// Os segredos que toda publicação deste processo esconde (o gateway chama ao subir e quando
/// o cofre muda).
pub fn instalar(segredos: Arc<Segredos>) {
    if let Ok(mut g) = INSTALADOS.write() {
        *g = segredos;
    }
}

/// Os segredos [`instalar`]ados neste processo.
pub fn instalados() -> Arc<Segredos> {
    INSTALADOS
        .read()
        .map(|g| g.clone())
        .unwrap_or_else(|_| Arc::new(Segredos::novo()))
}

/// Texto pronto para sair, e o id calculado dele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publicado {
    pub texto: String,
    /// 12 dígitos hexadecimais do SHA-256 do texto já mascarado.
    pub id: String,
    /// O que foi escondido (para o log; nunca os valores).
    pub removidos: BTreeSet<Tipo>,
}

/// Id de um texto já mascarado.
pub fn id_de(texto: &str) -> String {
    Sha256::digest(texto.as_bytes())[..6]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Mascara com `segredos` (além das chaves de formato conhecido) e calcula o id depois.
pub fn preparar_com(texto: &str, segredos: &Segredos) -> Publicado {
    let (mut t, mut removidos) = varredura::mascarar(texto, segredos);
    if !segredos.is_empty() && HEX64.is_match(&t) {
        let trocado = HEX64.replace_all(&t, |c: &regex::Captures| {
            if segredos.e_hash_de_segredo(&c[0]) {
                MARCA.to_string()
            } else {
                c[0].to_string()
            }
        });
        if trocado != t {
            removidos.insert(Tipo::Segredo);
            t = trocado.into_owned();
        }
    }
    Publicado {
        id: id_de(&t),
        texto: t,
        removidos,
    }
}

/// [`preparar_com`] com os segredos [`instalar`]ados.
pub fn preparar(texto: &str) -> Publicado {
    preparar_com(texto, &instalados())
}

/// Só o texto de [`preparar`].
pub fn limpo(texto: &str) -> String {
    preparar(texto).texto
}

#[cfg(test)]
mod testes {
    use super::*;

    fn segredos() -> Segredos {
        let mut s = Segredos::novo();
        s.acrescentar("senha-curta-123");
        s
    }

    fn sha_hex(t: &str) -> String {
        Sha256::digest(t.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    #[test]
    fn relatorio_sai_sem_segredo_nem_hash_dele() {
        let s = segredos();
        let hash = sha_hex("senha-curta-123");
        let texto = format!(
            "Falhou com a senha-curta-123.\nToken: ghp_{}\nAWS AKIAIOSFODNN7EXAMPLE\n\
             Impressão do segredo: {hash}\nCommit 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "A".repeat(36)
        );
        let p = preparar_com(&texto, &s);
        assert!(!p.texto.contains("senha-curta-123"), "{}", p.texto);
        assert!(!p.texto.contains(&hash), "o hash do segredo some");
        assert!(!p.texto.contains("ghp_AAAA"), "{}", p.texto);
        assert!(!p.texto.contains("AKIAIOSFODNN7EXAMPLE"), "{}", p.texto);
        // Hash que não é de segredo (um commit) fica.
        assert!(p.texto.contains("0123456789abcdef0123456789abcdef"));
        // Nada que o varredor ache sobra ("Token: [segredo removido]" ainda parece senha
        // anunciada, mas o valor já é a marca).
        let sobra = varredura::tipos_no_texto(&p.texto, &s);
        assert!(
            !sobra.contains(&Tipo::ChaveApi) && !sobra.contains(&Tipo::Segredo),
            "{sobra:?} em {}",
            p.texto
        );
        assert_eq!(
            p.texto.matches("[segredo removido]").count(),
            4,
            "{}",
            p.texto
        );
        assert!(p.removidos.contains(&Tipo::Segredo));
    }

    #[test]
    fn id_e_calculado_depois_de_mascarar() {
        let s = segredos();
        let a = preparar_com("erro: senha-curta-123 recusada", &s);
        let b = preparar_com("erro: outra-senha-xyz recusada", &{
            let mut o = Segredos::novo();
            o.acrescentar("outra-senha-xyz");
            o
        });
        // Segredos diferentes, mesmo texto publicado: mesmo id (o id não depende do segredo).
        assert_eq!(a.texto, b.texto);
        assert_eq!(a.id, b.id);
        // E o id muda em relação ao do texto cru.
        assert_ne!(a.id, id_de("erro: senha-curta-123 recusada"));
        assert_eq!(a.id, id_de(&a.texto));
        assert_eq!(a.id.len(), 12);
    }

    #[test]
    fn instalados_valem_para_quem_so_chama_limpo() {
        let mut s = Segredos::novo();
        s.acrescentar("instalado-zz-998877");
        instalar(Arc::new(s));
        assert!(!limpo("ver instalado-zz-998877 aqui").contains("instalado-zz-998877"));
        assert_eq!(limpo("texto comum"), "texto comum");
    }
}
