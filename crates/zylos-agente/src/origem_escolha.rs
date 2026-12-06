use serde::{Deserialize, Serialize};

/// Camadas em ordem de prioridade (a primeira com valor ganha).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Camada {
    Pedido,
    Conversa,
    Canal,
    Projeto,
    Bot,
    Padrao,
}

impl Camada {
    /// Retorna verdadeiro se a camada é coletiva (Canal, Projeto ou Padrao).
    pub fn coletiva(self) -> bool {
        matches!(self, Camada::Canal | Camada::Projeto | Camada::Padrao)
    }

    /// Rótulo legível em português para exibição ao usuário.
    pub fn rotulo(self) -> &'static str {
        match self {
            Camada::Pedido => "escolhido neste pedido",
            Camada::Conversa => "fixado nesta conversa",
            Camada::Canal => "padrão do canal",
            Camada::Projeto => "padrão do projeto",
            Camada::Bot => "do bot (bot.toml)",
            Camada::Padrao => "padrão do provedor",
        }
    }
}

/// Um valor candidato vindo de uma camada específica.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidato {
    pub camada: Camada,
    /// Quem definiu o valor (ex: "bot pesquisador", "canal telegram:123").
    pub fonte: String,
    pub valor: String,
}

/// Resultado da resolução de configuração, incluindo o que foi sobrescrito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Escolhido {
    pub valor: String,
    pub camada: Camada,
    pub fonte: String,
    /// Camadas de prioridade menor que também tinham valor e perderam, em ordem decrescente de prioridade.
    pub sobrepos: Vec<Candidato>,
}

/// Escolhe pela prioridade da camada (não pela ordem do vetor).
/// Valores vazios ou contendo apenas espaços são ignorados.
/// Duas entradas na mesma camada: vale a primeira encontrada no vetor.
pub fn resolver(candidatos: &[Candidato]) -> Option<Escolhido> {
    // Filtra valores vazios e mantém a ordem original para desempate dentro da mesma camada
    let validos: Vec<&Candidato> = candidatos
        .iter()
        .filter(|c| !c.valor.trim().is_empty())
        .collect();

    if validos.is_empty() {
        return None;
    }

    // Encontra o candidato vencedor baseado na prioridade da camada (menor valor enum = maior prioridade)
    // Em caso de empate na camada, o primeiro do vetor original vence (stable min_by_key)
    let vencedor_idx = validos
        .iter()
        .enumerate()
        .min_by_key(|(_, c)| c.camada)
        .map(|(idx, _)| idx)?;

    let vencedor = validos[vencedor_idx];

    // Coleta os perdedores: todos os válidos que não são o vencedor, ordenados por prioridade
    let mut sobrepos: Vec<Candidato> = validos
        .iter()
        .enumerate()
        .filter(|(idx, _)| *idx != vencedor_idx)
        .map(|(_, c)| (*c).clone())
        .collect();

    // Ordena sobreposições por prioridade da camada (mais prioritária primeiro entre as perdedoras)
    sobrepos.sort_by_key(|c| c.camada);

    Some(Escolhido {
        valor: vencedor.valor.clone(),
        camada: vencedor.camada,
        fonte: vencedor.fonte.clone(),
        sobrepos,
    })
}

/// Agregador das origens de escolha para modelo, raciocínio e modo rápido.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OrigemEscolha {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo: Option<Escolhido>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raciocinio: Option<Escolhido>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rapido: Option<Escolhido>,
}

impl OrigemEscolha {
    /// Constrói a origem resolvendo cada dimensão independentemente.
    pub fn de(modelo: &[Candidato], raciocinio: &[Candidato], rapido: &[Candidato]) -> Self {
        Self {
            modelo: resolver(modelo),
            raciocinio: resolver(raciocinio),
            rapido: resolver(rapido),
        }
    }

    /// Gera explicação legível em português sobre a origem de cada configuração.
    pub fn explicar(&self) -> String {
        let formato = |nome: &str, escolhido: &Option<Escolhido>| -> String {
            match escolhido {
                Some(e) => {
                    let mut linha = format!(
                        "{}: {} — {} (por {})",
                        nome,
                        e.valor,
                        e.camada.rotulo(),
                        e.fonte
                    );
                    if let Some(primeiro_perdedor) = e.sobrepos.first() {
                        linha.push_str(&format!(
                            "; trocou o {} \"{}\"",
                            primeiro_perdedor.camada.rotulo(),
                            primeiro_perdedor.valor
                        ));
                    }
                    linha
                }
                None => format!("{}: (nenhum definido)", nome),
            }
        };

        let partes = [
            formato("modelo", &self.modelo),
            formato("raciocínio", &self.raciocinio),
            formato("rápido", &self.rapido),
        ];

        partes.join("\n")
    }
}

/// Papéis possíveis de uma pessoa no sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PapelPessoa {
    Dono,
    Admin,
    Operador,
    Aprovador,
    Leitor,
}

/// Verifica se uma pessoa com determinado papel pode alterar valores numa camada.
/// Pedido/Conversa: Dono, Admin, Operador podem mudar.
/// Camadas coletivas (Canal, Projeto, Padrao) e Bot: só Dono ou Admin.
/// Leitor e Aprovador nunca podem mudar nada.
pub fn pode_mudar(camada: Camada, papel: PapelPessoa) -> Result<(), String> {
    match papel {
        PapelPessoa::Leitor => Err(format!(
            "leitores não podem alterar configurações; você pode solicitar a um admin que ajuste o {}",
            camada.rotulo()
        )),
        PapelPessoa::Aprovador => Err(format!(
            "aprovadores não podem alterar configurações; você pode solicitar a um admin que ajuste o {}",
            camada.rotulo()
        )),
        PapelPessoa::Operador => {
            if camada.coletiva() || camada == Camada::Bot {
                let alternativa = match camada {
                    Camada::Canal => "você pode escolher o modelo só para este pedido",
                    Camada::Projeto => "você pode fixar o modelo nesta conversa",
                    Camada::Bot => "você pode escolher o modelo só para este pedido",
                    Camada::Padrao => "você pode escolher o modelo só para este pedido",
                    _ => "você pode escolher o modelo só para este pedido",
                };
                Err(format!(
                    "só um admin muda o {}; {}",
                    camada.rotulo(),
                    alternativa
                ))
            } else {
                Ok(())
            }
        }
        PapelPessoa::Admin | PapelPessoa::Dono => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidato(camada: Camada, fonte: &str, valor: &str) -> Candidato {
        Candidato {
            camada,
            fonte: fonte.to_string(),
            valor: valor.to_string(),
        }
    }

    #[test]
    fn tres_camadas_embaralhadas_ganha_pedido() {
        let candidatos = vec![
            candidato(Camada::Bot, "bot.toml", "openai/gpt-4"),
            candidato(Camada::Canal, "telegram:123", "anthropic/claude-3"),
            candidato(Camada::Pedido, "usuario", "google/gemini-pro"),
        ];

        let resultado = resolver(&candidatos).expect("deve resolver");
        assert_eq!(resultado.valor, "google/gemini-pro");
        assert_eq!(resultado.camada, Camada::Pedido);
        assert_eq!(resultado.sobrepos.len(), 2);
        // Sobreposições devem estar ordenadas por prioridade: Canal antes de Bot
        assert_eq!(resultado.sobrepos[0].camada, Camada::Canal);
        assert_eq!(resultado.sobrepos[1].camada, Camada::Bot);
    }

    #[test]
    fn valor_vazio_no_pedido_eh_ignorado() {
        let candidatos = vec![
            candidato(Camada::Pedido, "usuario", "   "),
            candidato(Camada::Canal, "slack:abc", "meta/llama-3"),
        ];

        let resultado = resolver(&candidatos).expect("deve resolver");
        assert_eq!(resultado.valor, "meta/llama-3");
        assert_eq!(resultado.camada, Camada::Canal);
        assert!(resultado.sobrepos.is_empty());
    }

    #[test]
    fn nenhum_candidato_retorna_none() {
        let resultado = resolver(&[]);
        assert!(resultado.is_none());

        let origem = OrigemEscolha::default();
        let explicacao = origem.explicar();
        assert!(explicacao.contains("(nenhum definido)"));
    }

    #[test]
    fn explicar_menciona_rotulo_e_valor_perdido() {
        let candidatos = vec![
            candidato(Camada::Bot, "bot.toml", "openai/y"),
            candidato(Camada::Pedido, "você", "anthropic/claude-x"),
        ];

        let origem = OrigemEscolha::de(&candidatos, &[], &[]);
        let explicacao = origem.explicar();
        assert!(explicacao.contains("escolhido neste pedido"));
        assert!(explicacao.contains("anthropic/claude-x"));
        assert!(explicacao.contains("do bot (bot.toml)"));
        assert!(explicacao.contains("openai/y"));
    }

    #[test]
    fn pode_mudar_operador_canal_err_com_admin() {
        let resultado = pode_mudar(Camada::Canal, PapelPessoa::Operador);
        assert!(resultado.is_err());
        assert!(resultado.unwrap_err().contains("admin"));
    }

    #[test]
    fn pode_mudar_admin_projeto_ok() {
        let resultado = pode_mudar(Camada::Projeto, PapelPessoa::Admin);
        assert!(resultado.is_ok());
    }

    #[test]
    fn pode_mudar_leitor_pedido_err() {
        let resultado = pode_mudar(Camada::Pedido, PapelPessoa::Leitor);
        assert!(resultado.is_err());
    }

    #[test]
    fn pode_mudar_operador_pedido_ok() {
        let resultado = pode_mudar(Camada::Pedido, PapelPessoa::Operador);
        assert!(resultado.is_ok());
    }

    #[test]
    fn origem_escolha_serde_round_trip() {
        let candidatos_modelo = vec![
            candidato(Camada::Projeto, "projeto site", "anthropic/claude-3-opus"),
            candidato(Camada::Padrao, "provedor", "openai/gpt-4o"),
        ];
        let candidatos_raciocinio = vec![candidato(Camada::Conversa, "conversa #42", "alto")];

        let original = OrigemEscolha::de(&candidatos_modelo, &candidatos_raciocinio, &[]);
        let json = serde_json::to_string(&original).expect("serializa");
        let restaurado: OrigemEscolha = serde_json::from_str(&json).expect("desserializa");
        assert_eq!(original, restaurado);
    }
}
