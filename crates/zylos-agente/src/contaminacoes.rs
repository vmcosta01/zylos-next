//! Contaminações no recibo da execução (F58.2, ideia dos recibos do google/anneal).
//!
//! Todo afrouxamento de segurança que estava LIGADO aparece no recibo da execução, mesmo que
//! não tenha sido usado. A lista só cresce durante a execução, e o selo só fica verde quando
//! ela está vazia.

use serde::{Deserialize, Serialize};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::permissoes::ModoPermissao;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contaminacao {
    SemSandbox,
    AprovacaoPulada,
    RedeLiberada,
    RevisorMesmoModelo,
    ChaveForaDoCofre,
}

impl Contaminacao {
    pub const TODAS: [Contaminacao; 5] = [
        Contaminacao::SemSandbox,
        Contaminacao::AprovacaoPulada,
        Contaminacao::RedeLiberada,
        Contaminacao::RevisorMesmoModelo,
        Contaminacao::ChaveForaDoCofre,
    ];

    /// Frase curta para a pessoa.
    pub fn explicar(self) -> &'static str {
        match self {
            Contaminacao::SemSandbox => "código pode rodar fora de sandbox",
            Contaminacao::AprovacaoPulada => "aprovação de pessoa pode ser pulada",
            Contaminacao::RedeLiberada => "rede local e privada liberada",
            Contaminacao::RevisorMesmoModelo => "quem revisa é o mesmo modelo que fez",
            Contaminacao::ChaveForaDoCofre => "chave lida fora do cofre",
        }
    }
}

/// O que vale para o processo inteiro (o gateway monta uma vez).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ambiente {
    pub sem_sandbox: bool,
    pub rede_liberada: bool,
    pub chave_fora_do_cofre: bool,
}

impl Ambiente {
    /// Lê do ambiente do processo (`var` injetada para teste):
    /// - `ZYLOS_CODIGO_EXECUTORES` com `wsl`: o código roda na distro, que enxerga os discos;
    /// - `ZYLOS_WEB_PERMITIR_PRIVADOS=1`: web, http e a2a podem chamar a rede local.
    ///
    /// `chave_fora_do_cofre` não vem daqui: quem sabe é quem lê as chaves.
    pub fn do_processo(var: &dyn Fn(&str) -> Option<String>) -> Ambiente {
        let sem_sandbox = var("ZYLOS_CODIGO_EXECUTORES").is_some_and(|v| {
            v.split(',')
                .any(|item| item.trim().eq_ignore_ascii_case("wsl"))
        });
        let rede_liberada = var("ZYLOS_WEB_PERMITIR_PRIVADOS").as_deref() == Some("1");
        Ambiente {
            sem_sandbox,
            rede_liberada,
            chave_fora_do_cofre: false,
        }
    }
}

/// `revisor` vem como `provedor/modelo` ou só `modelo`.
fn mesmo_modelo(revisor: &str, modelo: &str) -> bool {
    let nome = revisor.split_once('/').map_or(revisor, |(_, m)| m);
    nome.eq_ignore_ascii_case(modelo)
}

/// As do ambiente mais as da seção de aprovação, ordenadas e sem repetição:
/// - aprovação pulada: modo `automatico` ou revisor automático (decide sem pessoa);
/// - revisor mesmo modelo: juiz de risco (usa o mesmo modelo) ou revisor igual ao agente.
pub fn da_execucao(
    aprovacao: &SecaoAprovacao,
    modelo: &str,
    ambiente: &Ambiente,
) -> Vec<Contaminacao> {
    let ligadas = [
        (ambiente.sem_sandbox, Contaminacao::SemSandbox),
        (ambiente.rede_liberada, Contaminacao::RedeLiberada),
        (ambiente.chave_fora_do_cofre, Contaminacao::ChaveForaDoCofre),
        (
            matches!(
                aprovacao.modo,
                ModoPermissao::Automatico | ModoPermissao::SemSupervisao
            ) || aprovacao.revisor.is_some(),
            Contaminacao::AprovacaoPulada,
        ),
        (
            aprovacao.juiz_risco
                || aprovacao
                    .revisor
                    .as_deref()
                    .is_some_and(|r| mesmo_modelo(r, modelo)),
            Contaminacao::RevisorMesmoModelo,
        ),
    ];
    let mut lista: Vec<_> = ligadas
        .into_iter()
        .filter_map(|(ligada, c)| ligada.then_some(c))
        .collect();
    lista.sort();
    lista
}

/// Junta `novas` em `lista` (ordenada, sem repetição). Nunca tira: o que esteve ligado fica.
pub fn juntar(lista: &mut Vec<Contaminacao>, novas: &[Contaminacao]) {
    lista.extend_from_slice(novas);
    lista.sort();
    lista.dedup();
}

/// Verde só com a lista vazia.
pub fn selo_verde(lista: &[Contaminacao]) -> bool {
    lista.is_empty()
}

/// "verde" ou "contaminado: ..." para a CLI e o cockpit.
pub fn selo(lista: &[Contaminacao]) -> String {
    if lista.is_empty() {
        return "verde".to_string();
    }
    let explicacoes: Vec<&str> = lista.iter().map(|c| c.explicar()).collect();
    format!("contaminado: {}", explicacoes.join("; "))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn so(aprovacao: &SecaoAprovacao, ambiente: Ambiente) -> Vec<Contaminacao> {
        da_execucao(aprovacao, "claude-x", &ambiente)
    }

    #[test]
    fn cada_opcao_ligada_aparece_sozinha_e_tira_o_verde() {
        let limpa = SecaoAprovacao::default();
        let casos: Vec<(SecaoAprovacao, Ambiente, Contaminacao)> = vec![
            (
                limpa.clone(),
                Ambiente {
                    sem_sandbox: true,
                    ..Default::default()
                },
                Contaminacao::SemSandbox,
            ),
            (
                SecaoAprovacao {
                    modo: ModoPermissao::Automatico,
                    ..Default::default()
                },
                Ambiente::default(),
                Contaminacao::AprovacaoPulada,
            ),
            (
                limpa.clone(),
                Ambiente {
                    rede_liberada: true,
                    ..Default::default()
                },
                Contaminacao::RedeLiberada,
            ),
            (
                SecaoAprovacao {
                    juiz_risco: true,
                    ..Default::default()
                },
                Ambiente::default(),
                Contaminacao::RevisorMesmoModelo,
            ),
            (
                limpa.clone(),
                Ambiente {
                    chave_fora_do_cofre: true,
                    ..Default::default()
                },
                Contaminacao::ChaveForaDoCofre,
            ),
        ];
        for (aprovacao, ambiente, esperada) in casos {
            let lista = so(&aprovacao, ambiente);
            assert_eq!(lista, vec![esperada]);
            assert!(!selo_verde(&lista));
            assert!(selo(&lista).contains(esperada.explicar()));
        }
    }

    #[test]
    fn tudo_desligado_e_verde() {
        let lista = so(&SecaoAprovacao::default(), Ambiente::default());
        assert!(lista.is_empty());
        assert!(selo_verde(&lista));
        assert_eq!(selo(&lista), "verde");
    }

    #[test]
    fn revisor_pula_aprovacao_e_so_conta_mesmo_modelo_quando_e() {
        let com = |r: &str| SecaoAprovacao {
            revisor: Some(r.into()),
            ..Default::default()
        };
        assert_eq!(
            so(&com("ghostcli/Claude-X"), Ambiente::default()),
            vec![
                Contaminacao::AprovacaoPulada,
                Contaminacao::RevisorMesmoModelo
            ]
        );
        assert_eq!(
            so(&com("ghostcli/outro"), Ambiente::default()),
            vec![Contaminacao::AprovacaoPulada]
        );
        assert_eq!(
            so(&com("claude-x"), Ambiente::default()),
            vec![
                Contaminacao::AprovacaoPulada,
                Contaminacao::RevisorMesmoModelo
            ]
        );
    }

    #[test]
    fn juntar_nao_repete_e_nao_tira() {
        let mut lista = vec![Contaminacao::RedeLiberada];
        juntar(
            &mut lista,
            &[Contaminacao::SemSandbox, Contaminacao::RedeLiberada],
        );
        assert_eq!(
            lista,
            vec![Contaminacao::SemSandbox, Contaminacao::RedeLiberada]
        );
        juntar(&mut lista, &[]);
        assert_eq!(lista.len(), 2);
    }

    #[test]
    fn ambiente_do_processo() {
        let com = |nome: &'static str, valor: &'static str| {
            move |n: &str| (n == nome).then(|| valor.to_string())
        };
        assert!(Ambiente::do_processo(&com("ZYLOS_CODIGO_EXECUTORES", "docker, WSL")).sem_sandbox);
        assert!(
            !Ambiente::do_processo(&com("ZYLOS_CODIGO_EXECUTORES", "docker,nativo")).sem_sandbox
        );
        assert!(Ambiente::do_processo(&com("ZYLOS_WEB_PERMITIR_PRIVADOS", "1")).rede_liberada);
        assert!(!Ambiente::do_processo(&com("ZYLOS_WEB_PERMITIR_PRIVADOS", "0")).rede_liberada);
        assert_eq!(Ambiente::do_processo(&|_| None), Ambiente::default());
    }
}
