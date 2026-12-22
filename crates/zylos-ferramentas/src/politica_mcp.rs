use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoliticaMcp {
    /// Ação para ferramenta que nenhuma regra cobre. Padrão: `Liberar` (o comportamento de hoje).
    #[serde(default)]
    pub padrao: Acao,
    #[serde(default, rename = "regra")]
    pub regras: Vec<Regra>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acao {
    #[default]
    Liberar,
    SoLeitura,
    Negar,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regra {
    /// Nome da ferramenta do zylos; aceita `*` no fim (`integracoes.*`) ou sozinho.
    pub ferramenta: String,
    #[serde(default)]
    pub acao: Option<Acao>,
    /// Reescrita: nome com que o cliente MCP vê a ferramenta.
    #[serde(default)]
    pub nome: Option<String>,
    /// Reescrita: descrição mostrada ao cliente.
    #[serde(default)]
    pub descricao: Option<String>,
    /// Reescrita: argumentos que o zylos sempre põe e o cliente não pode trocar.
    #[serde(default)]
    pub argumentos_fixos: serde_json::Map<String, serde_json::Value>,
}

/// Como uma ferramenta aparece para o cliente MCP.
#[derive(Debug, Clone, PartialEq)]
pub struct Exposta {
    pub nome_real: String,
    pub nome: String,
    pub descricao: String,
    pub somente_leitura: bool,
}

/// Motivo de recusa: o nome não existe para o cliente (ou é o real escondido por reescrita).
/// Quem expõe o MCP o devolve como erro de parâmetro, não como resultado.
pub const DESCONHECIDA: &str = "ferramenta desconhecida";
/// Motivo de recusa: os argumentos não são um objeto JSON.
pub const ARGS_NAO_OBJETO: &str = "argumentos precisam ser um objeto JSON";

impl PoliticaMcp {
    pub fn de_toml(texto: &str) -> Result<Self, String> {
        let p: Self = toml::from_str(texto).map_err(|e| format!("erro ao ler TOML: {}", e))?;
        p.validar()?;
        Ok(p)
    }

    /// Recusa políticas ambíguas (revisão Opus do F39.33): coringa fora do fim, reescrita de
    /// nome numa regra com coringa e dois nomes reescritos iguais (a lista mostraria uma
    /// ferramenta e a chamada rodaria outra).
    fn validar(&self) -> Result<(), String> {
        let mut nomes = HashSet::new();
        for r in &self.regras {
            let sem_fim = r.ferramenta.strip_suffix('*').unwrap_or(&r.ferramenta);
            if r.ferramenta.is_empty() || sem_fim.contains('*') {
                return Err(format!("regra '{}': '*' só no fim do nome", r.ferramenta));
            }
            if let Some(n) = &r.nome {
                if r.ferramenta.ends_with('*') {
                    return Err(format!(
                        "regra '{}': reescrita de nome só vale para uma ferramenta exata",
                        r.ferramenta
                    ));
                }
                if n.starts_with("bot.") {
                    return Err(format!(
                        "nome reescrito '{n}': o prefixo 'bot.' é dos bots expostos pelo MCP"
                    ));
                }
                if !nomes.insert(n.clone()) {
                    return Err(format!("nome reescrito '{n}' aparece em mais de uma regra"));
                }
            }
        }
        Ok(())
    }

    /// Lê `ZYLOS_MCP_POLITICA` (caminho de um arquivo TOML); sem a variável, política vazia (libera tudo).
    pub fn do_ambiente() -> Result<Self, String> {
        match std::env::var("ZYLOS_MCP_POLITICA") {
            Ok(caminho) => {
                let texto = std::fs::read_to_string(&caminho)
                    .map_err(|e| format!("erro ao ler {}: {}", caminho, e))?;
                Self::de_toml(&texto)
            }
            Err(std::env::VarError::NotPresent) => Ok(Self::default()),
            Err(e) => Err(format!("erro na variavel ZYLOS_MCP_POLITICA: {}", e)),
        }
    }

    /// A primeira regra que cobre o nome (regras com nome exato vencem regras com `*`, depois a ordem do arquivo).
    pub fn regra(&self, ferramenta: &str) -> Option<&Regra> {
        let mut melhor_exata: Option<&Regra> = None;
        let mut melhor_glob: Option<&Regra> = None;

        for r in &self.regras {
            if r.ferramenta == ferramenta {
                if melhor_exata.is_none() {
                    melhor_exata = Some(r);
                }
            } else if r.ferramenta == "*" {
                if melhor_glob.is_none() {
                    melhor_glob = Some(r);
                }
            } else if let Some(prefixo) = r.ferramenta.strip_suffix('*') {
                if ferramenta.starts_with(prefixo) && melhor_glob.is_none() {
                    melhor_glob = Some(r);
                }
            }
        }

        melhor_exata.or(melhor_glob)
    }

    fn acao_efetiva(&self, ferramenta: &str) -> Acao {
        self.regra(ferramenta)
            .and_then(|r| r.acao)
            .unwrap_or(self.padrao)
    }

    /// Lista: recebe (nome, descrição, só_lê) de cada ferramenta e devolve as que aparecem. `Negar` esconde; `SoLeitura` esconde quem não só lê; reescrita troca nome e descrição.
    pub fn expor(&self, ferramentas: &[(String, String, bool)]) -> Vec<Exposta> {
        let mut resultado = Vec::new();
        let mut nomes_usados = HashSet::new();

        for (nome_real, descricao, so_le) in ferramentas {
            let acao = self.acao_efetiva(nome_real);
            if acao == Acao::Negar {
                continue;
            }
            if acao == Acao::SoLeitura && !so_le {
                continue;
            }

            let regra = self.regra(nome_real);
            let nome_exposto = regra
                .and_then(|r| r.nome.clone())
                .unwrap_or_else(|| nome_real.clone());
            let desc_exposta = regra
                .and_then(|r| r.descricao.clone())
                .unwrap_or_else(|| descricao.clone());

            if !nomes_usados.insert(nome_exposto.clone()) {
                continue;
            }

            resultado.push(Exposta {
                nome_real: nome_real.clone(),
                nome: nome_exposto,
                descricao: desc_exposta,
                somente_leitura: *so_le,
            });
        }

        resultado
    }

    /// Chamada: recebe o nome que o cliente usou, os argumentos e uma função que diz se a ferramenta real só lê. Devolve o nome real e os argumentos com os fixos por cima, ou o motivo da recusa (em português, sem expor o nome real quando houver reescrita de nome).
    pub fn decidir_chamada(
        &self,
        nome_cliente: &str,
        argumentos: serde_json::Value,
        so_le: &dyn Fn(&str) -> Option<bool>,
    ) -> Result<(String, serde_json::Value), String> {
        let mut args = match argumentos {
            serde_json::Value::Object(map) => map,
            _ => return Err(ARGS_NAO_OBJETO.to_string()),
        };

        // Resolver nome cliente: nome reescrito primeiro; nome real só se a ferramenta não tem nome reescrito.
        let mut nome_real_encontrado: Option<String> = None;
        let mut regra_encontrada: Option<&Regra> = None;

        for r in &self.regras {
            if let Some(ref nome_reescrito) = r.nome {
                if nome_reescrito == nome_cliente {
                    nome_real_encontrado = Some(r.ferramenta.clone());
                    regra_encontrada = Some(r);
                    break;
                }
            }
        }

        if nome_real_encontrado.is_none() {
            for r in &self.regras {
                if r.nome.is_none() && r.ferramenta == nome_cliente {
                    nome_real_encontrado = Some(r.ferramenta.clone());
                    regra_encontrada = Some(r);
                    break;
                }
            }
        }

        let nome_real = match nome_real_encontrado {
            Some(n) => n,
            None => {
                if so_le(nome_cliente).is_some() {
                    let regra_padrao = self.regra(nome_cliente);
                    if regra_padrao.and_then(|r| r.nome.as_ref()).is_some() {
                        return Err(DESCONHECIDA.to_string());
                    }
                    nome_cliente.to_string()
                } else {
                    return Err(DESCONHECIDA.to_string());
                }
            }
        };

        let eh_so_le = match so_le(&nome_real) {
            Some(v) => v,
            None => return Err(DESCONHECIDA.to_string()),
        };

        let acao = if let Some(r) = regra_encontrada {
            r.acao.unwrap_or(self.padrao)
        } else {
            self.acao_efetiva(&nome_real)
        };

        if acao == Acao::Negar {
            return Err("ferramenta negada pela politica".to_string());
        }

        if acao == Acao::SoLeitura && !eh_so_le {
            return Err("ferramenta negada pela politica".to_string());
        }

        // Aplicar argumentos fixos e recusar tentativa de troca
        let regra_para_fixos = regra_encontrada.or_else(|| self.regra(&nome_real));
        if let Some(r) = regra_para_fixos {
            for (chave, valor_fixo) in &r.argumentos_fixos {
                if let Some(valor_cliente) = args.get(chave) {
                    if valor_cliente != valor_fixo {
                        return Err(format!("o argumento {} e fixo nesta ferramenta", chave));
                    }
                }
                args.insert(chave.clone(), valor_fixo.clone());
            }
        }

        Ok((nome_real, serde_json::Value::Object(args)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn politica_exemplo() -> PoliticaMcp {
        let toml_texto = r#"
padrao = "liberar"

[[regra]]
ferramenta = "integracoes.*"
acao = "negar"

[[regra]]
ferramenta = "integracoes.slack.ler"
acao = "so_leitura"

[[regra]]
ferramenta = "web.buscar"
nome = "buscar"
descricao = "Busca reescrita"
acao = "liberar"
argumentos_fixos = { formato = "json" }
"#;
        PoliticaMcp::de_toml(toml_texto).expect("TOML valido")
    }

    fn ferramentas_exemplo() -> Vec<(String, String, bool)> {
        vec![
            ("web.buscar".into(), "Busca na web".into(), true),
            ("web.salvar".into(), "Salva pagina".into(), false),
            (
                "integracoes.slack.enviar".into(),
                "Envia mensagem".into(),
                false,
            ),
            ("integracoes.slack.ler".into(), "Le mensagens".into(), true),
        ]
    }

    #[test]
    fn politica_vazia_expoe_tudo() {
        let pol = PoliticaMcp::default();
        let ferramentas = ferramentas_exemplo();
        let expostas = pol.expor(&ferramentas);
        assert_eq!(expostas.len(), 4);
        assert_eq!(expostas[0].nome, "web.buscar");
        assert_eq!(expostas[1].nome, "web.salvar");
    }

    #[test]
    fn glob_negar_esconde_e_recusa() {
        let pol = politica_exemplo();
        let ferramentas = ferramentas_exemplo();
        let expostas = pol.expor(&ferramentas);

        assert!(!expostas
            .iter()
            .any(|e| e.nome_real == "integracoes.slack.enviar"));

        let so_le = |nome: &str| -> Option<bool> {
            if nome == "integracoes.slack.enviar" {
                Some(false)
            } else {
                None
            }
        };
        let res = pol.decidir_chamada("integracoes.slack.enviar", json!({}), &so_le);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("negada"));
    }

    #[test]
    fn regra_exata_vence_glob() {
        let pol = politica_exemplo();
        let regra = pol.regra("integracoes.slack.ler").expect("tem regra");
        assert_eq!(regra.acao, Some(Acao::SoLeitura));
        assert_eq!(regra.ferramenta, "integracoes.slack.ler");
    }

    #[test]
    fn padrao_so_leitura_esconde_escrita_e_recusa() {
        let toml_texto = r#"
padrao = "so_leitura"
"#;
        let pol = PoliticaMcp::de_toml(toml_texto).unwrap();
        let ferramentas = ferramentas_exemplo();
        let expostas = pol.expor(&ferramentas);

        // Apenas as de leitura aparecem
        assert_eq!(expostas.len(), 2);
        assert!(expostas.iter().all(|e| e.somente_leitura));

        let so_le = |nome: &str| -> Option<bool> {
            match nome {
                "web.salvar" => Some(false),
                _ => None,
            }
        };
        let res = pol.decidir_chamada("web.salvar", json!({}), &so_le);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("negada"));
    }

    #[test]
    fn reescrita_nome_e_argumentos_fixos() {
        let pol = politica_exemplo();
        let so_le = |nome: &str| -> Option<bool> {
            if nome == "web.buscar" {
                Some(true)
            } else {
                None
            }
        };

        let res = pol.decidir_chamada("buscar", json!({ "q": "rust" }), &so_le);
        assert!(res.is_ok());
        let (nome_real, args) = res.unwrap();
        assert_eq!(nome_real, "web.buscar");
        assert_eq!(args["q"], "rust");
        assert_eq!(args["formato"], "json");
    }

    #[test]
    fn trocar_fixo_eh_recusado() {
        let pol = politica_exemplo();
        let so_le = |nome: &str| -> Option<bool> {
            if nome == "web.buscar" {
                Some(true)
            } else {
                None
            }
        };

        let res = pol.decidir_chamada("buscar", json!({ "formato": "xml" }), &so_le);
        assert!(res.is_err());
        assert_eq!(
            res.unwrap_err(),
            "o argumento formato e fixo nesta ferramenta"
        );
    }

    #[test]
    fn nome_real_de_ferramenta_reescrita_nao_aceito() {
        let pol = politica_exemplo();
        let so_le = |nome: &str| -> Option<bool> {
            if nome == "web.buscar" {
                Some(true)
            } else {
                None
            }
        };

        let res = pol.decidir_chamada("web.buscar", json!({}), &so_le);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err(), "ferramenta desconhecida");
    }

    #[test]
    fn colisao_de_nomes_e_recusada_no_carregamento() {
        let toml_texto = r#"
[[regra]]
ferramenta = "web.buscar"
nome = "busca_unica"

[[regra]]
ferramenta = "web.salvar"
nome = "busca_unica"
"#;
        // Antes a lista mostrava uma e a chamada podia rodar a outra; agora nem carrega.
        assert!(PoliticaMcp::de_toml(toml_texto).is_err());
    }

    #[test]
    fn toml_campo_desconhecido_da_erro() {
        let toml_texto = r#"
padrao = "liberar"
campo_inventado = true
"#;
        let res = PoliticaMcp::de_toml(toml_texto);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("erro ao ler TOML"));
    }

    #[test]
    fn argumentos_nao_objeto_da_erro() {
        let pol = politica_exemplo();
        let so_le = |_nome: &str| -> Option<bool> { Some(true) };

        let res = pol.decidir_chamada("buscar", json!([1, 2, 3]), &so_le);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err(), "argumentos precisam ser um objeto JSON");
    }

    #[test]
    fn politica_ambigua_e_recusada() {
        let repetido = "[[regra]]\nferramenta = \"a.x\"\nnome = \"x\"\n[[regra]]\nferramenta = \"b.y\"\nnome = \"x\"\n";
        assert!(PoliticaMcp::de_toml(repetido).is_err());
        let coringa_com_nome = "[[regra]]\nferramenta = \"integracoes.*\"\nnome = \"x\"\n";
        assert!(PoliticaMcp::de_toml(coringa_com_nome).is_err());
        let coringa_no_meio = "[[regra]]\nferramenta = \"a.*.b\"\nacao = \"negar\"\n";
        assert!(PoliticaMcp::de_toml(coringa_no_meio).is_err());
        let finge_bot = "[[regra]]\nferramenta = \"a.x\"\nnome = \"bot.y\"\n";
        assert!(PoliticaMcp::de_toml(finge_bot).is_err());
    }
}
