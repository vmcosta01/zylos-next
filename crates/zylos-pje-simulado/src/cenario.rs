//! Cenários do simulado: cada um muda uma coisa do comportamento do PJe.
//! Os nomes em `NOMES` são os que os testes pedem para abrir.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tela {
    #[default]
    Normal,
    RotuloTrocado,
    BotaoDesconhecido,
    AvisoPorCima,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Queda {
    AntesDeGravar,
    DepoisDeGravar,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TipoRecibo {
    #[default]
    Legivel,
    SoImagem,
    OutroProcesso,
    Nenhum,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cenario {
    pub sessao_cai_apos: Option<u32>,
    pub recusar_anexo: Option<u32>,
    pub tela: Tela,
    pub demora_ms: u64,
    pub falta_tipo: Option<String>,
    pub descricao_nao_grava: bool,
    pub limite_principal: Option<u64>,
    pub limite_anexo: Option<u64>,
    pub queda_no_envio: Option<Queda>,
    pub recibo: TipoRecibo,
    pub intimacao: bool,
    pub muda_depois_de_pronta_ms: Option<u64>,
    /// O botão que entra no lugar é igual ao antigo: só o resultado denuncia a troca.
    pub troca_igual: bool,
}

impl Cenario {
    pub const NOMES: &'static [&'static str] = &[
        "normal",
        "sessao-caida",
        "anexo-recusado",
        "rotulo-trocado",
        "botao-desconhecido",
        "aviso-por-cima",
        "lento",
        "falta-tipo",
        "descricao-nao-grava",
        "queda-antes",
        "queda-depois",
        "recibo-imagem",
        "recibo-de-outro",
        "sem-recibo",
        "intimacao",
        "muda-depois-de-pronta",
        "botao-igual-trocado",
    ];

    pub fn por_nome(nome: &str) -> Option<Cenario> {
        let mut c = Cenario::default();
        match nome {
            "normal" => {}
            "sessao-caida" => c.sessao_cai_apos = Some(3),
            "anexo-recusado" => c.recusar_anexo = Some(2),
            "rotulo-trocado" => c.tela = Tela::RotuloTrocado,
            "botao-desconhecido" => c.tela = Tela::BotaoDesconhecido,
            "aviso-por-cima" => c.tela = Tela::AvisoPorCima,
            "lento" => c.demora_ms = 1500,
            "falta-tipo" => c.falta_tipo = Some("Procuração".to_string()),
            "descricao-nao-grava" => c.descricao_nao_grava = true,
            "queda-antes" => c.queda_no_envio = Some(Queda::AntesDeGravar),
            "queda-depois" => c.queda_no_envio = Some(Queda::DepoisDeGravar),
            "recibo-imagem" => c.recibo = TipoRecibo::SoImagem,
            "recibo-de-outro" => c.recibo = TipoRecibo::OutroProcesso,
            "sem-recibo" => c.recibo = TipoRecibo::Nenhum,
            "intimacao" => c.intimacao = true,
            "muda-depois-de-pronta" => c.muda_depois_de_pronta_ms = Some(2000),
            "botao-igual-trocado" => {
                c.muda_depois_de_pronta_ms = Some(2000);
                c.troca_igual = true;
            }
            _ => return None,
        }
        Some(c)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_nome_abre_um_cenario() {
        for nome in Cenario::NOMES {
            assert!(Cenario::por_nome(nome).is_some(), "nome {nome} não abriu");
        }
    }

    #[test]
    fn nome_desconhecido_da_none() {
        assert_eq!(Cenario::por_nome("inexistente"), None);
        assert_eq!(Cenario::por_nome(""), None);
    }

    #[test]
    fn valores_dos_cenarios() {
        assert_eq!(
            Cenario::por_nome("sessao-caida").unwrap().sessao_cai_apos,
            Some(3)
        );
        assert_eq!(
            Cenario::por_nome("anexo-recusado").unwrap().recusar_anexo,
            Some(2)
        );
        assert_eq!(Cenario::por_nome("lento").unwrap().demora_ms, 1500);
        assert_eq!(
            Cenario::por_nome("falta-tipo")
                .unwrap()
                .falta_tipo
                .as_deref(),
            Some("Procuração")
        );
        assert_eq!(
            Cenario::por_nome("muda-depois-de-pronta")
                .unwrap()
                .muda_depois_de_pronta_ms,
            Some(2000)
        );
        assert!(
            Cenario::por_nome("descricao-nao-grava")
                .unwrap()
                .descricao_nao_grava
        );
        assert_eq!(
            Cenario::por_nome("queda-antes").unwrap().queda_no_envio,
            Some(Queda::AntesDeGravar)
        );
        assert_eq!(
            Cenario::por_nome("queda-depois").unwrap().queda_no_envio,
            Some(Queda::DepoisDeGravar)
        );
        assert_eq!(
            Cenario::por_nome("recibo-imagem").unwrap().recibo,
            TipoRecibo::SoImagem
        );
        assert_eq!(
            Cenario::por_nome("recibo-de-outro").unwrap().recibo,
            TipoRecibo::OutroProcesso
        );
        assert_eq!(
            Cenario::por_nome("sem-recibo").unwrap().recibo,
            TipoRecibo::Nenhum
        );
        assert!(Cenario::por_nome("intimacao").unwrap().intimacao);
        assert_eq!(
            Cenario::por_nome("rotulo-trocado").unwrap().tela,
            Tela::RotuloTrocado
        );
        assert_eq!(
            Cenario::por_nome("botao-desconhecido").unwrap().tela,
            Tela::BotaoDesconhecido
        );
        assert_eq!(
            Cenario::por_nome("aviso-por-cima").unwrap().tela,
            Tela::AvisoPorCima
        );
    }
}
