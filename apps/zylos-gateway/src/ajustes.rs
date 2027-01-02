//! Ajustes da instalação guardados pela tela: cópia de segurança automática e resumo da manhã.
//!
//! Sem arquivo, valem os padrões. A variável do sistema, quando existe e não está vazia,
//! manda por cima do ajuste (ver `backup::agenda` e `resumo_manha::hora_configurada`).

use serde::{Deserialize, Serialize};

/// Cópia de segurança automática.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Copia {
    #[serde(default = "Copia::padrao_ligada")]
    pub ligada: bool,
    #[serde(default = "Copia::padrao_horas")]
    pub horas: u64,
    #[serde(default = "Copia::padrao_manter")]
    pub manter: usize,
}

/// Resumo da manhã.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumoManha {
    #[serde(default)]
    pub ligado: bool,
    #[serde(default = "ResumoManha::padrao_hora")]
    pub hora: String,
}

/// Quando o bot pergunta e mostra um plano antes de começar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResumoAntes {
    /// Em trabalho complexo, qualquer bot (F103). Os nomes antigos vêm de arquivo já gravado:
    /// `quem_programa` era o padrão de fábrica, não uma escolha da pessoa.
    #[default]
    #[serde(alias = "quem_programa", alias = "todos")]
    TrabalhoComplexo,
    SoPrograma,
    Nunca,
}

/// Valor de `ZYLOS_RESUMO_ANTES` que deixa a regra só para bot que programa.
pub const SO_PROGRAMA: &str = "programa";

impl ResumoAntes {
    /// O valor que a variável do sistema recebe: `None` deixa o padrão.
    pub fn valor(self) -> Option<&'static str> {
        match self {
            ResumoAntes::TrabalhoComplexo => None,
            ResumoAntes::SoPrograma => Some(SO_PROGRAMA),
            ResumoAntes::Nunca => Some("0"),
        }
    }
}

/// O valor efetivo de `ZYLOS_RESUMO_ANTES`: variável não vazia manda; senão, o ajuste.
pub fn resumo_antes_efetivo(variavel: Option<String>, ajuste: ResumoAntes) -> Option<String> {
    match variavel {
        Some(v) if !v.trim().is_empty() => Some(v),
        _ => ajuste.valor().map(str::to_string),
    }
}

/// Ajustes da instalação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ajustes {
    #[serde(default = "Copia::padrao")]
    pub copia: Copia,
    #[serde(default = "ResumoManha::padrao")]
    pub resumo_manha: ResumoManha,
    #[serde(default)]
    pub resumo_antes: ResumoAntes,
    #[serde(default)]
    pub resposta_direta: bool,
}

impl Copia {
    fn padrao_ligada() -> bool {
        true
    }

    fn padrao_horas() -> u64 {
        24
    }

    fn padrao_manter() -> usize {
        7
    }

    fn padrao() -> Self {
        Copia {
            ligada: Self::padrao_ligada(),
            horas: Self::padrao_horas(),
            manter: Self::padrao_manter(),
        }
    }
}

impl ResumoManha {
    fn padrao_hora() -> String {
        "08:00".to_string()
    }

    fn padrao() -> Self {
        ResumoManha {
            ligado: false,
            hora: Self::padrao_hora(),
        }
    }
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            copia: Copia::padrao(),
            resumo_manha: ResumoManha::padrao(),
            resumo_antes: ResumoAntes::default(),
            resposta_direta: false,
        }
    }
}

impl Ajustes {
    /// Os ajustes guardados; arquivo ausente é o padrão.
    pub fn ler() -> Result<Ajustes, String> {
        let arquivo = crate::dados::caminho("ajustes.json");
        let texto = match std::fs::read_to_string(&arquivo) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Ajustes::default()),
            Err(e) => return Err(format!("não li ajustes.json: {e}")),
        };
        serde_json::from_str(&texto).map_err(|e| format!("ajustes.json mal feito: {e}"))
    }

    /// Grava os ajustes, de uma vez só.
    pub fn gravar(&self) -> Result<(), String> {
        let arquivo = crate::dados::caminho("ajustes.json");
        if let Some(pasta) = arquivo.parent() {
            std::fs::create_dir_all(pasta).map_err(|e| format!("não criei a pasta: {e}"))?;
        }
        let texto = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        zylos_pensar::escrita_segura::gravar_atomico(&arquivo, &texto, 3)
            .map_err(|e| format!("não gravei ajustes.json: {e}"))?;
        Ok(())
    }

    /// Confere os valores antes de guardar.
    pub fn conferir(&self) -> Result<(), String> {
        if !(1..=720).contains(&self.copia.horas) {
            return Err("horas da cópia precisa ser de 1 a 720".into());
        }
        if !(1..=100).contains(&self.copia.manter) {
            return Err("manter da cópia precisa ser de 1 a 100".into());
        }
        if chrono::NaiveTime::parse_from_str(&self.resumo_manha.hora, "%H:%M").is_err() {
            return Err(format!(
                "hora do resumo da manhã inválida: {} (use HH:MM)",
                self.resumo_manha.hora
            ));
        }
        Ok(())
    }
}

/// Os ajustes guardados, ou o padrão quando o arquivo não lê: quem lê a cópia usa o
/// padrão ligado e avisa no log.
pub fn ler_ou_padrao() -> Ajustes {
    match Ajustes::ler() {
        Ok(a) => a,
        Err(e) => {
            tracing::warn!(erro = %e, "ajustes.json não lido; usando o padrão");
            Ajustes::default()
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn padrao_e_deserializacao_parcial() {
        assert_eq!(Ajustes::default().copia.horas, 24);
        assert_eq!(Ajustes::default().copia.manter, 7);
        assert!(Ajustes::default().copia.ligada);
        assert!(!Ajustes::default().resumo_manha.ligado);
        assert_eq!(Ajustes::default().resumo_manha.hora, "08:00");
        let a: Ajustes = serde_json::from_str("{}").unwrap();
        assert_eq!(a, Ajustes::default());
        let a: Ajustes = serde_json::from_str(r#"{"copia":{"ligada":false}}"#).unwrap();
        assert!(!a.copia.ligada);
        assert_eq!(a.copia.horas, 24);
        assert!(!a.resposta_direta);
        assert_eq!(a.resumo_antes, ResumoAntes::TrabalhoComplexo);
        assert!(serde_json::from_str::<Ajustes>(r#"{"desconhecido":1}"#).is_err());
        for antigo in ["todos", "quem_programa", "trabalho_complexo"] {
            let a: Ajustes =
                serde_json::from_value(serde_json::json!({"resumo_antes": antigo})).unwrap();
            assert_eq!(a.resumo_antes, ResumoAntes::TrabalhoComplexo, "{antigo}");
        }
        assert_eq!(ResumoAntes::SoPrograma.valor(), Some(SO_PROGRAMA));
        assert_eq!(ResumoAntes::Nunca.valor(), Some("0"));
        assert_eq!(ResumoAntes::TrabalhoComplexo.valor(), None);
        assert!(serde_json::from_str::<Ajustes>(r#"{"resumo_antes":"as_vezes"}"#).is_err());
    }

    #[test]
    fn variavel_manda_sobre_o_ajuste() {
        assert_eq!(
            resumo_antes_efetivo(Some("1".into()), ResumoAntes::Nunca),
            Some("1".into())
        );
        assert_eq!(
            resumo_antes_efetivo(Some("0".into()), ResumoAntes::SoPrograma),
            Some("0".into())
        );
        assert_eq!(
            resumo_antes_efetivo(Some("  ".into()), ResumoAntes::SoPrograma),
            Some(SO_PROGRAMA.into())
        );
        assert_eq!(
            resumo_antes_efetivo(Some("".into()), ResumoAntes::Nunca),
            Some("0".into())
        );
        assert_eq!(
            resumo_antes_efetivo(None, ResumoAntes::TrabalhoComplexo),
            None
        );
        assert_eq!(
            resumo_antes_efetivo(None, ResumoAntes::SoPrograma),
            Some(SO_PROGRAMA.into())
        );
    }

    #[test]
    fn conferir_recusa_valores_fora_do_intervalo() {
        assert!(Ajustes::default().conferir().is_ok());
        let mut a = Ajustes::default();
        a.copia.horas = 0;
        assert!(a.conferir().is_err());
        a.copia.horas = 721;
        assert!(a.conferir().is_err());
        a.copia.horas = 24;
        a.copia.manter = 0;
        assert!(a.conferir().is_err());
        a.copia.manter = 101;
        assert!(a.conferir().is_err());
        a.copia.manter = 7;
        a.resumo_manha.hora = "25:00".into();
        assert!(a.conferir().is_err());
    }
}
