//! Telas declarativas dos mods: pedir descrições e despachar cliques de botão.

use serde::Serialize;

use super::Gerente;
use crate::tela::{ler_tela, Tela};

/// Uma tela de um mod, pronta para o cockpit desenhar.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TelaMod {
    pub mod_nome: String,
    pub lugar: String,
    pub tela: Tela,
}

/// Lugares de tela que o cockpit aceita para `telas`.
fn lugar_valido_para_telas(lugar: &str) -> bool {
    matches!(lugar, "painel" | "faixa" | "pensando")
}

/// Confere que `acao` é um id curto seguro: `[a-z0-9_-]`, de 1 a 40 caracteres.
fn acao_valida(acao: &str) -> bool {
    (1..=40).contains(&acao.chars().count())
        && acao
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

impl Gerente {
    /// Pede a cada mod com `lugar` em `permissoes.tela` a descrição da tela.
    /// Mods que respondem errado ou inválido ficam de fora com um aviso.
    pub fn telas(&self, lugar: &str, dados: &serde_json::Value) -> Vec<TelaMod> {
        if !lugar_valido_para_telas(lugar) {
            return Vec::new();
        }
        // Tira a lista de nomes com lock de leitura e solta antes de chamar
        // `evento`, que pega o lock de novo.
        let nomes: Vec<String> = {
            let mods = self.mods.read().expect("lock de leitura dos mods");
            mods.keys().cloned().collect()
        };
        let mut saida = Vec::new();
        let entrada = serde_json::json!({"lugar": lugar, "dados": dados});
        for nome in nomes {
            // Confere a permissão de tela do mod sem segurar o lock durante `evento`.
            let tem_lugar = {
                let mods = self.mods.read().expect("lock de leitura dos mods");
                match mods.get(&nome) {
                    Some(c) => c.caixa.pacote().permissoes.tela.iter().any(|l| l == lugar),
                    None => false,
                }
            };
            if !tem_lugar {
                continue;
            }
            match self.evento(&nome, "tela", &entrada.to_string()) {
                Ok(resposta) => match ler_tela(&resposta) {
                    Ok(tela) => {
                        saida.push(TelaMod {
                            mod_nome: nome,
                            lugar: lugar.to_string(),
                            tela,
                        });
                    }
                    Err(erro) => {
                        tracing::warn!(mod = %nome, lugar = %lugar, %erro, "tela inválida do mod");
                    }
                },
                Err(erro) => {
                    tracing::warn!(mod = %nome, lugar = %lugar, %erro, "mod não respondeu a tela");
                }
            }
        }
        saida
    }

    /// Clique num botão: confere que o mod mostra algo em `lugar` e que
    /// `acao` é válida, chama o evento "acao" e devolve a tela nova.
    pub fn acao_tela(&self, mod_nome: &str, lugar: &str, acao: &str) -> Result<TelaMod, String> {
        if !lugar_valido_para_telas(lugar) {
            return Err(format!("lugar de tela desconhecido: {lugar}"));
        }
        if !acao_valida(acao) {
            return Err(
                "ação inválida: só pode ter a-z, 0-9, _ ou -, de 1 a 40 caracteres".to_string(),
            );
        }
        let tem_lugar = {
            let mods = self.mods.read().expect("lock de leitura dos mods");
            match mods.get(mod_nome) {
                Some(c) => c.caixa.pacote().permissoes.tela.iter().any(|l| l == lugar),
                None => return Err(format!("mod {} não existe", mod_nome)),
            }
        };
        if !tem_lugar {
            return Err(format!("o mod {} não mostra nada em {}", mod_nome, lugar));
        }
        let entrada = serde_json::json!({"lugar": lugar, "acao": acao});
        let resposta = self.evento(mod_nome, "acao", &entrada.to_string())?;
        let tela = ler_tela(&resposta)?;
        Ok(TelaMod {
            mod_nome: mod_nome.to_string(),
            lugar: lugar.to_string(),
            tela,
        })
    }
}
