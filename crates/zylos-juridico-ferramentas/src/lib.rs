//! As rotinas jurídicas que usam rede e disco (F64.2, F66.3, F78.1) e as ferramentas que os bots
//! chamam na conversa (F82.7). A lógica está em `zylos_juridico`; o `zylos` de linha de comando e
//! os bots usam as mesmas funções daqui.

pub mod calendario_tjes;
pub mod caso;
pub mod certidao_djen;
pub mod conflito;
pub mod consulta_djen;
pub mod contas;
pub mod contratos;
pub mod dia;
pub mod djen;
pub mod ficha;
pub mod honorarios;
pub mod jurisprudencia;
pub mod leis;
mod leitura;
pub mod pdf;
pub mod pje;
pub mod processo;
pub mod protocolo;
pub mod publicidade;
pub mod rede;
pub mod tabela;

use std::sync::Arc;

use zylos_ferramentas::Ferramenta;

/// O que uma consulta devolve: o texto para mostrar e o código de saída do comando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resultado {
    pub texto: String,
    pub codigo: i32,
    /// O tribunal marca o processo como sigiloso: o texto não vai para um modelo.
    pub sigiloso: bool,
}

impl Resultado {
    fn novo(texto: String, codigo: i32) -> Self {
        Self {
            texto,
            codigo,
            sigiloso: false,
        }
    }
}

/// Todas as ferramentas jurídicas, com a configuração do ambiente do gateway.
pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Vec<Arc<dyn Ferramenta>> {
    let leis = Arc::new(leis::Leis::novo(
        ambiente("ZYLOS_CORPUS_LEIS").map(Into::into),
    ));
    let casa = zylos_pensar::casa_zylos(ambiente);
    vec![
        Arc::new(contas::Citacoes::nova(leis.clone())),
        Arc::new(leis::Lei(leis.clone())),
        Arc::new(contas::Prazo),
        Arc::new(contas::Prescricao),
        Arc::new(contas::Ficha(leis)),
        Arc::new(contas::Estrategia),
        Arc::new(caso::Autos::novo(casa.clone())),
        Arc::new(caso::Caso),
        Arc::new(tabela::TabelaAutos::nova()),
        Arc::new(protocolo::ferramenta::Protocolar::nova(casa.clone())),
        Arc::new(rede::Processo::novo(ambiente("ZYLOS_DATAJUD_CHAVE"))),
        Arc::new(rede::Djen::novo(
            ambiente("ZYLOS_DJEN_OAB"),
            ambiente("ZYLOS_DJEN_UF"),
            ambiente("ZYLOS_DJEN_SUFIXOS"),
        )),
        Arc::new(rede::Jurisprudencia),
        Arc::new(publicidade::Publicidade::nova()),
        Arc::new(honorarios::Honorarios::novo(casa.clone())),
        Arc::new(honorarios::Horas::novo(casa.clone())),
        Arc::new(honorarios::FaturaDoBot::novo(casa.clone())),
        Arc::new(conflito::Conflito::novo(
            casa.clone(),
            ambiente("ZYLOS_DJEN_OAB"),
            ambiente("ZYLOS_DJEN_UF"),
        )),
        Arc::new(contratos::Contratos::novo(casa.clone())),
        Arc::new(contratos::AcompanharContrato::novo(casa.clone())),
        Arc::new(pje::Pje::novo(casa)),
    ]
}
