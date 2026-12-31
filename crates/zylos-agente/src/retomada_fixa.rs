//! Configuração fixada na primeira volta: depois de uma queda, nada de aprovação antiga
//! nem troca de modelo. A impressão de cada ferramenta é só do PODER dela (efeito,
//! envia_para_fora, campos de equivalência e sensíveis, aprovação, idempotência,
//! capacidades) — descrição, esquema e tempo mudam sem mudar o poder.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_ferramentas::Registro;

use crate::cerebro::Cerebro;

/// O que a execução tinha quando começou: provedor, modelo e o poder de cada ferramenta.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ConfigFixada {
    pub provedor: String,
    pub modelo: String,
    /// Nome da ferramenta -> impressão (sha256 hex) do PODER dela.
    pub ferramentas: BTreeMap<String, String>,
}

impl ConfigFixada {
    /// Grava a configuração atual: provedor e modelo do cérebro e o poder de cada
    /// ferramenta do registro.
    pub fn de(cerebro: &dyn Cerebro, registro: &Registro) -> Self {
        let mut ferramentas = BTreeMap::new();
        for nome in registro.nomes() {
            if let Some(p) = registro.perfil(nome) {
                ferramentas.insert(nome.to_string(), impressao_poder(p));
            }
        }
        ConfigFixada {
            provedor: cerebro.provedor().to_string(),
            modelo: cerebro.modelo().to_string(),
            ferramentas,
        }
    }

    /// Confere a configuração atual contra a fixada. Ferramenta que sumiu não recusa:
    /// só diminui o poder, e a chamada pendente dela já para para uma pessoa em `situacao`.
    pub fn conferir(&self, agora: &ConfigFixada) -> Result<(), String> {
        if self.provedor != agora.provedor {
            return Err(format!(
                "o provedor mudou de {} para {}",
                self.provedor, agora.provedor
            ));
        }
        if self.modelo != agora.modelo {
            return Err(format!(
                "o modelo mudou de {} para {}",
                self.modelo, agora.modelo
            ));
        }
        for (nome, impressao) in &self.ferramentas {
            if let Some(atual) = agora.ferramentas.get(nome) {
                if atual != impressao {
                    return Err(format!("a ferramenta {nome} mudou de poder"));
                }
            }
        }
        for nome in agora.ferramentas.keys() {
            if !self.ferramentas.contains_key(nome) {
                return Err(format!("a ferramenta {nome} é nova"));
            }
        }
        Ok(())
    }
}

/// Impressão do PODER de uma ferramenta: só os campos que mudam o que ela pode fazer.
fn impressao_poder(p: &zylos_ferramentas::Perfil) -> String {
    let mut h = Sha256::new();
    let texto = serde_json::json!({
        "efeito": p.efeito,
        "envia_para_fora": p.envia_para_fora,
        "campos_equivalencia": p.campos_equivalencia,
        "campos_sensiveis": p.campos_sensiveis,
        "aprovacao_por_padrao": p.aprovacao_por_padrao,
        "aprovacao_obrigatoria": p.aprovacao_obrigatoria,
        "idempotente": p.idempotente,
        "capacidades": p.capacidades,
    });
    h.update(texto.to_string().as_bytes());
    format!("{:x}", h.finalize())
}

/// Deixa `limites` no mais rígido dos dois (o do bot e o atual). Nunca afrouxa; o
/// `gasto` da execução não é tocado.
pub fn apertar(limites: &mut crate::Limites, do_bot: &crate::Limites) {
    limites.max_passos = limites.max_passos.min(do_bot.max_passos);
    limites.max_segundos = limites.max_segundos.min(do_bot.max_segundos);
    limites.max_tokens_contexto = limites.max_tokens_contexto.min(do_bot.max_tokens_contexto);
    limites.max_chamadas_paralelas = limites
        .max_chamadas_paralelas
        .min(do_bot.max_chamadas_paralelas);
    limites.max_caracteres_resultado = limites
        .max_caracteres_resultado
        .min(do_bot.max_caracteres_resultado);
    limites.max_subagentes = limites.max_subagentes.min(do_bot.max_subagentes);
    // None = sem teto: o teto do outro lado vence; dois tetos, o menor.
    limites.max_custo_usd = match (limites.max_custo_usd, do_bot.max_custo_usd) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    // Só fica true se os dois forem true.
    limites.sem_juiz_objetivo &= do_bot.sem_juiz_objetivo;
    // União sem repetir.
    for padrao in &do_bot.nao_carregar {
        if !limites.nao_carregar.contains(padrao) {
            limites.nao_carregar.push(padrao.clone());
        }
    }
}

/// Esvazia as aprovações da execução e devolve quantas caíram.
pub fn descartar_aprovacoes(e: &mut crate::Execucao) -> usize {
    let caidas = e.aprovadas.len() + e.liberadas_revisor.len();
    e.aprovadas.clear();
    e.liberadas_revisor.clear();
    caidas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cerebro::Cerebro;
    use async_trait::async_trait;
    use serde_json::json;
    use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
    use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, RespostaConversa};
    use zylos_pensar::linguas::ErroProvedor;

    struct Falso {
        provedor: &'static str,
        modelo: &'static str,
    }

    #[async_trait]
    impl Cerebro for Falso {
        fn provedor(&self) -> &str {
            self.provedor
        }
        fn modelo(&self) -> &str {
            self.modelo
        }
        async fn pensar(
            &self,
            _sistema: &str,
            _mensagens: &[Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            unreachable!()
        }
    }

    struct FerramentaFalsa(Perfil);

    #[async_trait]
    impl Ferramenta for FerramentaFalsa {
        fn perfil(&self) -> &Perfil {
            &self.0
        }
        async fn executar(
            &self,
            _argumentos: serde_json::Value,
            _contexto: &Contexto,
        ) -> Result<Saida, ErroFerramenta> {
            unreachable!()
        }
    }

    fn perfil(nome: &str) -> Perfil {
        Perfil::novo(
            nome,
            "descrição",
            json!({"type": "object"}),
            Efeito::EscritaExterna,
        )
    }

    fn registro_com(nome: &str) -> Registro {
        registro_de(perfil(nome))
    }

    fn registro_de(perfil: Perfil) -> Registro {
        let mut r = Registro::com_embutidas();
        r.registrar(FerramentaFalsa(perfil)).unwrap();
        r
    }

    fn fixada(provedor: &'static str, modelo: &'static str, reg: &Registro) -> ConfigFixada {
        ConfigFixada::de(&Falso { provedor, modelo }, reg)
    }

    #[test]
    fn descricao_e_tempo_nao_mudam_o_poder() {
        let reg = registro_com("email.enviar");
        let antes = fixada("p", "m", &reg);
        let mut perfil = perfil("email.enviar");
        perfil.descricao = "outra descrição".into();
        perfil.tempo_limite = std::time::Duration::from_secs(99);
        let depois = fixada("p", "m", &registro_de(perfil));
        assert_eq!(antes, depois);
    }

    #[test]
    fn efeito_mudado_recusa() {
        let reg = registro_com("email.enviar");
        let antes = fixada("p", "m", &reg);
        let mut perfil = perfil("email.enviar");
        perfil.efeito = Efeito::Irreversivel;
        let depois = fixada("p", "m", &registro_de(perfil));
        assert!(antes.conferir(&depois).is_err());
    }

    #[test]
    fn modelo_e_provedor_mudados_recusam() {
        let reg = registro_com("email.enviar");
        let antes = fixada("p", "m", &reg);
        assert!(antes.conferir(&fixada("p", "outro", &reg)).is_err());
        assert!(antes.conferir(&fixada("outro", "m", &reg)).is_err());
    }

    #[test]
    fn ferramenta_nova_recusa_e_que_sumiu_nao() {
        let reg = registro_com("email.enviar");
        let antes = fixada("p", "m", &reg);
        let mut reg2 = reg.clone();
        reg2.registrar(FerramentaFalsa(perfil("email.apagar")))
            .unwrap();
        assert!(antes.conferir(&fixada("p", "m", &reg2)).is_err());
        // Só a fixada tem a ferramenta: sumiu, não recusa.
        assert!(fixada("p", "m", &reg2)
            .conferir(&fixada("p", "m", &reg))
            .is_ok());
    }

    #[test]
    fn apertar_nunca_afrouxa() {
        let mut atual = crate::Limites {
            max_passos: 10,
            max_custo_usd: Some(5.0),
            sem_juiz_objetivo: true,
            nao_carregar: vec!["/segredo".into()],
            ..Default::default()
        };
        let do_bot = crate::Limites {
            max_passos: 3,
            max_custo_usd: Some(2.0),
            sem_juiz_objetivo: false,
            nao_carregar: vec!["/segredo".into(), "/outro".into()],
            ..Default::default()
        };
        apertar(&mut atual, &do_bot);
        assert_eq!(atual.max_passos, 3);
        assert_eq!(atual.max_custo_usd, Some(2.0));
        assert!(!atual.sem_juiz_objetivo);
        assert_eq!(atual.nao_carregar, vec!["/segredo", "/outro"]);
        // Sem teto de um lado, o teto do outro vence.
        let mut sem_teto = crate::Limites {
            ..Default::default()
        };
        apertar(&mut sem_teto, &do_bot);
        assert_eq!(sem_teto.max_custo_usd, Some(2.0));
    }

    #[test]
    fn descartar_aprovacoes_zera_e_conta() {
        let mut e = crate::Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.aprovadas.push("a".into());
        e.liberadas_revisor.insert("c1".into(), 1);
        assert_eq!(descartar_aprovacoes(&mut e), 2);
        assert!(e.aprovadas.is_empty());
        assert!(e.liberadas_revisor.is_empty());
    }
}
