//! 43.2: quem pode pedir trabalho ao zylos, por lugar (repositório do GitHub, chat do
//! Telegram, mensagem direta), em 3 níveis: explícito (só quando chama o zylos), inferido
//! (o zylos pode deduzir trabalho) e ignorar. Robôs e CI nunca autorizam. Cada decisão
//! carrega o motivo, para ficar registrada.
//!
//! Arquivo (o gateway lê `<dados>/quem-pode.toml`):
//! ```toml
//! [[regra]]
//! lugar = "github:dono/repo"   # ou "telegram:<id do chat>" ou "direta"
//! pessoa = "login"             # ou "*" para qualquer pessoa
//! nivel = "explicito"          # "explicito" | "inferido" | "ignorar"
//! ```

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    Explicito,
    Inferido,
    Ignorar,
}

impl Nivel {
    /// Quanto o nível permite (para escolher a regra mais restritiva).
    fn permissao(self) -> u8 {
        match self {
            Nivel::Ignorar => 0,
            Nivel::Inferido => 1,
            Nivel::Explicito => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regra {
    pub lugar: String,
    pub pessoa: String,
    pub nivel: Nivel,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuemPode {
    #[serde(default, rename = "regra")]
    pub regras: Vec<Regra>,
}

/// Quem escreveu o pedido.
pub struct Pedinte<'a> {
    pub login: &'a str,
    /// A forja diz que é robô (tipo "Bot" no GitHub).
    pub robo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Decisao {
    pub gera_tarefa: bool,
    pub nivel: Nivel,
    pub motivo: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ErroQuemPode {
    #[error("quem-pode.toml ilegível: {0}")]
    Toml(String),
    #[error("quem-pode.toml inválido: {0}")]
    Invalido(String),
}

/// Robô ou CI: nunca autoriza, mesmo listado.
pub fn eh_robo(login: &str, robo: bool) -> bool {
    let l = login.to_lowercase();
    robo || l.ends_with("[bot]")
        || matches!(
            l.as_str(),
            "github-actions" | "dependabot" | "renovate" | "copilot"
        )
}

fn lugar_valido(lugar: &str) -> bool {
    if lugar.eq_ignore_ascii_case("direta") {
        return true;
    }
    ["github:", "telegram:"].iter().any(|p| {
        lugar
            .strip_prefix(p)
            .is_some_and(|resto| !resto.trim().is_empty())
    })
}

impl QuemPode {
    pub fn do_toml(texto: &str) -> Result<Self, ErroQuemPode> {
        let config: QuemPode =
            toml::from_str(texto).map_err(|e| ErroQuemPode::Toml(e.to_string()))?;
        for regra in &config.regras {
            if !lugar_valido(&regra.lugar) {
                return Err(ErroQuemPode::Invalido(format!(
                    "lugar {:?} (use github:dono/repo, telegram:<chat> ou direta)",
                    regra.lugar
                )));
            }
            if regra.pessoa.trim().is_empty() {
                return Err(ErroQuemPode::Invalido(format!(
                    "regra de {:?} sem pessoa",
                    regra.lugar
                )));
            }
        }
        Ok(config)
    }

    /// O nível da pessoa no lugar: a regra com o login exato vence a `*`; entre regras do
    /// mesmo tipo vale a mais restritiva.
    pub fn nivel(&self, lugar: &str, login: &str) -> Option<Nivel> {
        let do_lugar = || {
            self.regras
                .iter()
                .filter(|r| r.lugar.eq_ignore_ascii_case(lugar))
        };
        let mais_restrita = |pessoa: &dyn Fn(&str) -> bool| {
            do_lugar()
                .filter(|r| pessoa(&r.pessoa))
                .map(|r| r.nivel)
                .min_by_key(|n| n.permissao())
        };
        mais_restrita(&|p| p.eq_ignore_ascii_case(login)).or_else(|| mais_restrita(&|p| p == "*"))
    }

    /// Gera tarefa? `chamou` = a pessoa chamou o zylos (`@zylos ...`) no texto próprio dela.
    pub fn decidir(&self, lugar: &str, quem: &Pedinte, chamou: bool) -> Decisao {
        let login = quem.login;
        let decisao = |gera_tarefa, nivel, motivo: &str| Decisao {
            gera_tarefa,
            nivel,
            motivo: format!("{motivo} ({login} em {lugar})"),
        };
        if eh_robo(login, quem.robo) {
            return decisao(false, Nivel::Ignorar, "robô ou CI nunca autoriza");
        }
        let Some(nivel) = self.nivel(lugar, login) else {
            return decisao(false, Nivel::Ignorar, "fora da lista");
        };
        match (nivel, chamou) {
            (Nivel::Ignorar, _) => decisao(false, nivel, "na lista para ignorar"),
            (_, true) => decisao(true, nivel, "chamou o zylos"),
            (Nivel::Explicito, false) => decisao(false, nivel, "não chamou o zylos"),
            (Nivel::Inferido, false) => decisao(
                false,
                nivel,
                "inferido: aceitaria, mas o trabalho proativo começa em observar (43.5)",
            ),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const LISTA: &str = r#"
        [[regra]]
        lugar = "github:dono/repo"
        pessoa = "*"
        nivel = "inferido"

        [[regra]]
        lugar = "github:dono/repo"
        pessoa = "Victor"
        nivel = "explicito"

        [[regra]]
        lugar = "github:dono/repo"
        pessoa = "chato"
        nivel = "ignorar"

        [[regra]]
        lugar = "telegram:42"
        pessoa = "ana"
        nivel = "explicito"
    "#;

    fn decidir(lugar: &str, login: &str, robo: bool, chamou: bool) -> Decisao {
        QuemPode::do_toml(LISTA)
            .unwrap()
            .decidir(lugar, &Pedinte { login, robo }, chamou)
    }

    #[test]
    fn campo_desconhecido_recusa_o_arquivo_inteiro() {
        // F60.13: um nome de campo errado não pode valer pela metade.
        let t =
            "[[regra]]\nlugar = \"direta\"\npessoa = \"ana\"\nnivel = \"explicito\"\nnivell = 1\n";
        assert!(QuemPode::do_toml(t).is_err());
        assert!(QuemPode::do_toml("regras = []\n").is_err());
    }

    #[test]
    fn pessoa_listada_que_chama_gera_tarefa() {
        let d = decidir("github:dono/repo", "victor", false, true);
        assert!(d.gera_tarefa);
        assert_eq!(d.nivel, Nivel::Explicito);
        assert_eq!(d.motivo, "chamou o zylos (victor em github:dono/repo)");
    }

    #[test]
    fn fora_da_lista_e_robo_nao_geram() {
        let d = decidir("telegram:42", "bruno", false, true);
        assert_eq!((d.gera_tarefa, d.nivel), (false, Nivel::Ignorar));
        assert_eq!(d.motivo, "fora da lista (bruno em telegram:42)");
        // `*` cobre qualquer pessoa, nunca um robô.
        for (login, robo) in [("renovate[bot]", false), ("alguem", true)] {
            let d = decidir("github:dono/repo", login, robo, true);
            assert!(!d.gera_tarefa, "{login}");
            assert!(d.motivo.starts_with("robô ou CI"));
        }
    }

    #[test]
    fn sem_chamar_nao_gera_tarefa() {
        assert!(!decidir("telegram:42", "ana", false, false).gera_tarefa);
        let d = decidir("github:dono/repo", "maria", false, false);
        assert_eq!((d.gera_tarefa, d.nivel), (false, Nivel::Inferido));
        assert!(d.motivo.starts_with("inferido: aceitaria"));
    }

    #[test]
    fn regra_exata_vence_a_de_todos() {
        let d = decidir("github:dono/repo", "chato", false, true);
        assert_eq!((d.gera_tarefa, d.nivel), (false, Nivel::Ignorar));
    }

    #[test]
    fn lugar_invalido_e_recusado() {
        let erro = QuemPode::do_toml(
            "[[regra]]\nlugar = \"gitlab:x/y\"\npessoa = \"a\"\nnivel = \"explicito\"\n",
        );
        assert!(matches!(erro, Err(ErroQuemPode::Invalido(_))));
    }
}
