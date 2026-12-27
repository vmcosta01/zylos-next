//! Identidade fixa da extensão e do canal de mensagens nativas.

/// Identificador da extensão no Chrome e no Edge.
pub const ID_DA_EXTENSAO: &str = "jldbenfpjgooaogmpangpfipfaeakjfk";

/// Nome do canal de mensagens nativas usado pela ponte.
pub const NOME_DO_CANAL: &str = "com.zylos.ponte";

/// Diz se a origem é exatamente a extensão do zylos.
///
/// Aceita só `chrome-extension://<ID_DA_EXTENSAO>/`, com barra final.
/// Qualquer outro esquema, identificador ou sufixo é recusado.
pub fn origem_e_nossa(origem: &str) -> bool {
    let esperado = format!("chrome-extension://{ID_DA_EXTENSAO}/");
    origem == esperado
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn origem_exata_e_nossa() {
        assert!(origem_e_nossa(
            "chrome-extension://jldbenfpjgooaogmpangpfipfaeakjfk/"
        ));
    }

    #[test]
    fn origem_sem_barra_final_nao_e_nossa() {
        assert!(!origem_e_nossa(
            "chrome-extension://jldbenfpjgooaogmpangpfipfaeakjfk"
        ));
    }

    #[test]
    fn origem_com_sufixo_nao_e_nossa() {
        assert!(!origem_e_nossa(
            "chrome-extension://jldbenfpjgooaogmpangpfipfaeakjfk/painel.html"
        ));
    }

    #[test]
    fn origem_de_outra_extensao_nao_e_nossa() {
        assert!(!origem_e_nossa(
            "chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/"
        ));
    }

    #[test]
    fn origem_com_outro_esquema_nao_e_nossa() {
        assert!(!origem_e_nossa("https://jldbenfpjgooaogmpangpfipfaeakjfk/"));
    }

    #[test]
    fn origem_vazia_nao_e_nossa() {
        assert!(!origem_e_nossa(""));
    }
}
