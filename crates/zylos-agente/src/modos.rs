//! O que cada modo de permissão (37.4) faz com uma chamada de ferramenta: rodar, perguntar
//! à pessoa ou negar sem perguntar. O modo em si ([`ModoPermissao`]) mora no `zylos-pensar`,
//! junto da seção `[aprovacao]` do `bot.toml`.

use zylos_ferramentas::Efeito;

pub use zylos_pensar::bots::ModoPermissao;

/// A decisão do modo para uma chamada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Escolha {
    Rodar,
    Perguntar,
    /// Não roda; o texto volta para o agente como erro da ferramenta.
    Negar(String),
}

pub const MSG_PLANO: &str = "Modo plano: nada é alterado até a pessoa aprovar o plano. Continue lendo e pesquisando, escreva os passos com plano.escrever e chame plano.apresentar com um resumo quando estiver pronto.";

pub const MSG_SEM_PERGUNTAR: &str = "Modo sem perguntar (testes automáticos): esta chamada precisaria de aprovação ou de uma resposta da pessoa e foi negada. Siga sem ela ou termine explicando o que faltou.";

const AVISO_PLANO: &str = "MODO PLANO: você está no modo plano. Pesquise e leia o quanto precisar, mas não altere nada: ferramentas que gravam, enviam, apagam ou rodam código serão negadas. Escreva os passos com plano.escrever e, quando o plano estiver pronto, chame plano.apresentar com um resumo curto, em português simples, do que vai mudar e por quê. Depois que a pessoa aprovar, você poderá executar.";

const AVISO_SEM_PERGUNTAR: &str = "MODO SEM PERGUNTAR: esta execução roda sem nenhuma pessoa acompanhando (teste automático). Nada pode esperar aprovação nem resposta: chamadas que pediriam aprovação e humano.perguntar voltam negadas. Prefira caminhos que não precisam disso e, se algo ficar faltando, termine dizendo o quê.";

/// O que fazer com uma chamada neste modo.
///
/// - `base_pede`: as regras de antes (`sempre`, `nunca`, efeito da ferramenta) pedem aprovação.
/// - `permitida_por_regra`: uma regra `nunca` cobre a chamada pelo nome e pelos argumentos.
/// - `negada_por_regra`: a regra `negar` que cobre a chamada, se houver.
/// - `exige_pessoa`: a governança (egress) exigiu aprovação ou a pessoa já negou algo
///   parecido nesta execução.
/// - `roda_codigo`: a chamada roda código (shell, script), que pode gravar qualquer coisa.
pub fn escolher(
    modo: ModoPermissao,
    efeito: Efeito,
    base_pede: bool,
    permitida_por_regra: bool,
    negada_por_regra: Option<&str>,
    exige_pessoa: bool,
    roda_codigo: bool,
) -> Escolha {
    if let Some(r) = negada_por_regra {
        return Escolha::Negar(format!("negada pela regra `negar` do bot: {r}"));
    }
    let so_le = matches!(efeito, Efeito::Leitura | Efeito::Rede) && !roda_codigo;
    let pergunta_ou_roda = |pede: bool| {
        if pede {
            Escolha::Perguntar
        } else {
            Escolha::Rodar
        }
    };
    match modo {
        ModoPermissao::Plano if so_le => pergunta_ou_roda(exige_pessoa || base_pede),
        ModoPermissao::Plano => Escolha::Negar(MSG_PLANO.into()),
        ModoPermissao::SemPerguntar if base_pede || exige_pessoa => {
            Escolha::Negar(MSG_SEM_PERGUNTAR.into())
        }
        ModoPermissao::SemPerguntar => Escolha::Rodar,
        ModoPermissao::Manual if exige_pessoa => Escolha::Perguntar,
        ModoPermissao::Manual if so_le => pergunta_ou_roda(base_pede),
        ModoPermissao::Manual => pergunta_ou_roda(base_pede || !permitida_por_regra),
        ModoPermissao::AceitarEdicoes
        | ModoPermissao::Automatico
        | ModoPermissao::SemSupervisao => pergunta_ou_roda(exige_pessoa || base_pede),
    }
}

/// Texto que vai no fim da mensagem de sistema do modelo neste modo, quando o modo muda o
/// que ele pode fazer.
pub fn aviso_sistema(modo: ModoPermissao) -> Option<&'static str> {
    match modo {
        ModoPermissao::Plano => Some(AVISO_PLANO),
        ModoPermissao::SemPerguntar => Some(AVISO_SEM_PERGUNTAR),
        ModoPermissao::SemSupervisao => Some(crate::supervisao::AVISO),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Efeito::*;
    use ModoPermissao::*;

    fn e(modo: ModoPermissao, efeito: Efeito, base_pede: bool) -> Escolha {
        escolher(modo, efeito, base_pede, false, None, false, false)
    }

    #[test]
    fn tabela_por_modo_e_efeito() {
        // (modo, efeito, base_pede, esperado: R = rodar, P = perguntar, N = negar)
        let casos = [
            (Manual, Leitura, false, 'R'),
            (Manual, EscritaLocal, false, 'P'),
            (Manual, EscritaExterna, true, 'P'),
            (Manual, Irreversivel, true, 'P'),
            (AceitarEdicoes, Leitura, false, 'R'),
            (AceitarEdicoes, EscritaLocal, false, 'R'),
            (AceitarEdicoes, EscritaExterna, true, 'P'),
            (AceitarEdicoes, Irreversivel, true, 'P'),
            (Automatico, EscritaLocal, false, 'R'),
            (Automatico, EscritaExterna, true, 'P'),
            (Plano, Leitura, false, 'R'),
            (Plano, Rede, false, 'R'),
            (Plano, EscritaLocal, false, 'N'),
            (Plano, EscritaExterna, true, 'N'),
            (Plano, Irreversivel, true, 'N'),
            (SemPerguntar, Leitura, false, 'R'),
            (SemPerguntar, EscritaLocal, false, 'R'),
            (SemPerguntar, EscritaExterna, true, 'N'),
            (SemPerguntar, Irreversivel, true, 'N'),
        ];
        for (modo, efeito, base, esperado) in casos {
            let r = match e(modo, efeito, base) {
                Escolha::Rodar => 'R',
                Escolha::Perguntar => 'P',
                Escolha::Negar(_) => 'N',
            };
            assert_eq!(r, esperado, "{modo} {efeito:?} base_pede={base}");
        }
    }

    #[test]
    fn negar_vence_tudo() {
        for m in ModoPermissao::TODOS {
            assert!(matches!(
                escolher(m, Leitura, false, true, Some("git.*"), false, false),
                Escolha::Negar(t) if t.contains("git.*")
            ));
        }
    }

    #[test]
    fn plano_nega_codigo_mesmo_marcado_como_leitura() {
        assert_eq!(
            escolher(Plano, Leitura, false, false, None, false, true),
            Escolha::Negar(MSG_PLANO.into())
        );
    }

    #[test]
    fn egress_pergunta_e_no_sem_perguntar_nega() {
        assert_eq!(
            escolher(AceitarEdicoes, Rede, false, false, None, true, false),
            Escolha::Perguntar
        );
        assert_eq!(
            escolher(Plano, Rede, false, false, None, true, false),
            Escolha::Perguntar
        );
        assert_eq!(
            escolher(Manual, EscritaLocal, false, true, None, true, false),
            Escolha::Perguntar
        );
        assert_eq!(
            escolher(SemPerguntar, Rede, false, false, None, true, false),
            Escolha::Negar(MSG_SEM_PERGUNTAR.into())
        );
    }

    #[test]
    fn manual_roda_escrita_coberta_por_regra_nunca() {
        assert_eq!(
            escolher(Manual, EscritaLocal, false, true, None, false, false),
            Escolha::Rodar
        );
        assert_eq!(
            escolher(Manual, EscritaLocal, false, true, None, false, true),
            Escolha::Rodar
        );
        // Uma regra `sempre` (base_pede) ainda vence o `nunca` no manual.
        assert_eq!(
            escolher(Manual, EscritaLocal, true, true, None, false, false),
            Escolha::Perguntar
        );
    }

    #[test]
    fn aviso_so_nos_modos_que_mudam_o_que_o_modelo_pode_fazer() {
        assert!(aviso_sistema(Plano).unwrap().contains("plano.apresentar"));
        assert!(aviso_sistema(SemPerguntar).unwrap().contains("negad"));
        assert!(aviso_sistema(Manual).is_none());
        assert!(aviso_sistema(AceitarEdicoes).is_none());
        assert!(aviso_sistema(Automatico).is_none());
    }
}
