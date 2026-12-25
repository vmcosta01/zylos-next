use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::mapa::Mapa;
use sha2::{Digest, Sha256};
use zylos_bancos_locais::erro::{ClasseErro, ErroBanco};
use zylos_egress::pessoal::Categoria;

/// Tipo público de um campo.O nome da coluna e o tipo do banco não vazam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoCampo {
    Texto,
    Inteiro,
    Decimal,
    Data,
    Logico,
    Binario,
}

/// Um campo público: tipo e, se houver, categoria pessoal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Campo {
    pub tipo: TipoCampo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pessoal: Option<Categoria>,
}

/// Um recurso público: só nomes públicos, nunca tabela nem coluna.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recurso {
    pub area: String,
    pub campos: BTreeMap<String, Campo>,
    /// Nomes públicos da chave primária; vazio se alguma coluna da chave não foi publicada.
    pub chave: Vec<String>,
    pub caminho: String,
    pub grava: bool,
}

/// O contrato da ponte: o que agente, API, MCP e terminal enxergam.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contrato {
    /// 12 hex do SHA-256 do conteúdo sem este campo.
    pub versao: String,
    pub ponte: String,
    pub programa: String,
    pub versoes_programa: BTreeSet<String>,
    pub recursos: BTreeMap<String, Recurso>,
}

/// Uma consulta pública, antes de conferir contra o contrato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consulta {
    pub recurso: String,
    #[serde(default)]
    pub campos: Vec<String>,
    #[serde(default)]
    pub filtros: BTreeMap<String, String>,
    #[serde(default)]
    pub depois: Option<String>,
    #[serde(default)]
    pub max: Option<usize>,
}

/// Uma consulta já conferida: campos resolvidos e `max` com padrão aplicado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsultaConferida {
    pub recurso: String,
    pub campos: Vec<String>,
    pub filtros: BTreeMap<String, String>,
    pub depois: Option<String>,
    pub max: usize,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErroContrato {
    #[error("nenhuma tabela provada; faltam perguntas: {faltam:?}")]
    SemProvadas { faltam: Vec<(String, String)> },
    #[error("recurso inválido {recurso:?}: {motivo}")]
    RecursoInvalido { recurso: String, motivo: String },
    #[error("recurso duplicado: {recurso}")]
    RecursoDuplicado { recurso: String },
    #[error("recurso {recurso} sem campos publicados")]
    SemCampos { recurso: String },
    #[error("campo {campo} do recurso {recurso} não existe na estrutura")]
    CampoDesconhecido { recurso: String, campo: String },
    #[error("campo {campo} do recurso {recurso} fora do padrão de nome público")]
    CampoInvalido { recurso: String, campo: String },
    #[error("recurso desconhecido: {recurso} (existem: {existem:?})")]
    RecursoDesconhecido {
        recurso: String,
        existem: Vec<String>,
    },
    #[error("campo desconhecido {campo} no recurso {recurso} (existem: {existem:?})")]
    CampoDesconhecidoConsulta {
        recurso: String,
        campo: String,
        existem: Vec<String>,
    },
    #[error("filtro em campo binário {campo} do recurso {recurso}")]
    FiltroBinario { recurso: String, campo: String },
    #[error("max {max} fora de 1..=500")]
    MaxFora { max: usize },
}

impl ErroContrato {
    /// Converte para o erro do banco, com remédio.
    pub fn como_erro(&self) -> ErroBanco {
        let (classe, remedio) = match self {
            ErroContrato::SemProvadas { .. } => (
                ClasseErro::Selecao,
                "responda às perguntas do mapa antes de gerar o contrato",
            ),
            ErroContrato::RecursoInvalido { .. }
            | ErroContrato::RecursoDuplicado { .. }
            | ErroContrato::SemCampos { .. }
            | ErroContrato::CampoDesconhecido { .. }
            | ErroContrato::CampoInvalido { .. } => (
                ClasseErro::NaoSuportado,
                "corrija o nome público no mapa (recurso e campos)",
            ),
            ErroContrato::RecursoDesconhecido { .. }
            | ErroContrato::CampoDesconhecidoConsulta { .. }
            | ErroContrato::FiltroBinario { .. }
            | ErroContrato::MaxFora { .. } => (
                ClasseErro::Selecao,
                "use só nomes públicos do contrato e max entre 1 e 500",
            ),
        };
        ErroBanco::novo(classe, self.to_string(), remedio)
    }
}

/// Nome público válido: `^[a-z][a-z0-9_]{0,39}$`.
fn nome_publico_valido(n: &str) -> bool {
    let mut c = n.chars();
    match c.next() {
        Some(p) if p.is_ascii_lowercase() => {}
        _ => return false,
    }
    c.all(|p| p.is_ascii_lowercase() || p.is_ascii_digit() || p == '_') && n.len() <= 40
}

/// Tipo público pela declaração da coluna. Tipos de uma letra comparam exato;
/// os demais, sem caixa.
fn tipo_do(tipo: &str) -> TipoCampo {
    if tipo.len() == 1 {
        return match tipo {
            "I" => TipoCampo::Inteiro,
            "N" | "F" | "Y" | "B" => TipoCampo::Decimal,
            "D" | "T" => TipoCampo::Data,
            "L" => TipoCampo::Logico,
            "G" | "P" => TipoCampo::Binario,
            _ => TipoCampo::Texto,
        };
    }
    // Só o nome do tipo: `enum('interno','externo')` não é número.
    let t = tipo.to_ascii_lowercase();
    let t = t.split('(').next().unwrap_or_default();
    if ["interval", "point", "enum"].iter().any(|n| t.contains(n)) {
        TipoCampo::Texto
    } else if t.contains("int") || t.contains("serial") || t.contains("autoinc") {
        TipoCampo::Inteiro
    } else if t.contains("num")
        || t.contains("dec")
        || t.contains("money")
        || t.contains("real")
        || t.contains("float")
        || t.contains("double")
    {
        TipoCampo::Decimal
    } else if t.contains("date") || t.contains("time") {
        TipoCampo::Data
    } else if t.contains("bool") || t.contains("bit") || t.contains("logical") {
        TipoCampo::Logico
    } else if t.contains("blob")
        || t.contains("binary")
        || t.contains("image")
        || t.contains("bytea")
    {
        TipoCampo::Binario
    } else {
        TipoCampo::Texto
    }
}

/// Gera o contrato a partir do mapa provado. Só tabelas `provada()` entram;
/// o nome do recurso é `TabelaMapa.recurso`.
pub fn gerar(
    ponte: &str,
    mapa: &Mapa,
    pessoais: &BTreeMap<String, BTreeMap<String, Categoria>>,
    gravaveis: &BTreeSet<String>,
) -> Result<Contrato, ErroContrato> {
    let mut recursos: BTreeMap<String, Recurso> = BTreeMap::new();
    for (nome_tabela, tabela) in &mapa.tabelas {
        if !tabela.provada() {
            continue;
        }
        let recurso = tabela.recurso.clone();
        if !nome_publico_valido(&recurso) {
            return Err(ErroContrato::RecursoInvalido {
                recurso,
                motivo: "vazio ou fora de ^[a-z][a-z0-9_]{0,39}$".to_string(),
            });
        }
        if recursos.contains_key(&recurso) {
            return Err(ErroContrato::RecursoDuplicado { recurso });
        }
        let estrutura = match &tabela.estrutura {
            Some((t, _)) => t,
            None => continue,
        };
        let mut campos: BTreeMap<String, Campo> = BTreeMap::new();
        for (publico, coluna) in &tabela.campos {
            if !nome_publico_valido(publico) {
                return Err(ErroContrato::CampoInvalido {
                    recurso: recurso.clone(),
                    campo: publico.clone(),
                });
            }
            let Some(col) = estrutura.colunas.iter().find(|c| c.nome == *coluna) else {
                return Err(ErroContrato::CampoDesconhecido {
                    recurso: recurso.clone(),
                    campo: publico.clone(),
                });
            };
            let pessoal = pessoais
                .get(nome_tabela)
                .and_then(|c| c.get(coluna))
                .copied();
            campos.insert(
                publico.clone(),
                Campo {
                    tipo: tipo_do(&col.tipo),
                    pessoal,
                },
            );
        }
        if campos.is_empty() {
            return Err(ErroContrato::SemCampos { recurso });
        }
        // Chave pública: só se TODA coluna da chave foi publicada.
        let mut chave: Vec<String> = Vec::new();
        let mut chave_ok = true;
        for coluna in estrutura.chave() {
            match tabela.campos.iter().find(|(_, c)| c.as_str() == coluna) {
                Some((publico, _)) => chave.push(publico.clone()),
                None => {
                    chave_ok = false;
                    break;
                }
            }
        }
        if !chave_ok {
            chave.clear();
        }
        recursos.insert(
            recurso.clone(),
            Recurso {
                area: tabela.area.clone(),
                campos,
                chave,
                caminho: mapa.caminhos.get(&tabela.area).cloned().unwrap_or_default(),
                grava: gravaveis.contains(&recurso),
            },
        );
    }
    if recursos.is_empty() {
        return Err(ErroContrato::SemProvadas {
            faltam: mapa.perguntas().into_iter().take(5).collect(),
        });
    }
    let mut contrato = Contrato {
        versao: String::new(),
        ponte: ponte.to_string(),
        programa: mapa.programa.clone(),
        versoes_programa: mapa.versoes_programa.clone(),
        recursos,
    };
    contrato.versao = versao_de(&contrato);
    Ok(contrato)
}

/// SHA-256 (12 hex) do conteúdo sem `versao`: serialização canônica do resto.
fn versao_de(c: &Contrato) -> String {
    let mut v = serde_json::to_value(c).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.remove("versao");
    }
    hex::encode(&Sha256::digest(v.to_string())[..6])
}

impl Contrato {
    /// Busca um recurso pelo nome público; o erro lista os que existem.
    pub fn recurso(&self, n: &str) -> Result<&Recurso, ErroContrato> {
        self.recursos
            .get(n)
            .ok_or_else(|| ErroContrato::RecursoDesconhecido {
                recurso: n.to_string(),
                existem: self.recursos.keys().cloned().collect(),
            })
    }

    /// OpenAPI 3.1 mínimo: um POST por contrato, `oneOf` por recurso.
    pub fn openapi(&self) -> serde_json::Value {
        let mut one_of = Vec::new();
        for (nome, r) in &self.recursos {
            let mut props = serde_json::Map::new();
            props.insert(
                "ponte".into(),
                serde_json::json!({"type": "string", "const": self.ponte}),
            );
            props.insert(
                "recurso".into(),
                serde_json::json!({"type": "string", "const": nome}),
            );
            let mut campos_props = serde_json::Map::new();
            for (campo, def) in &r.campos {
                let mut p = serde_json::json!({"type": tipo_json(def.tipo)});
                if let Some(cat) = def.pessoal {
                    p["x-pessoal"] = serde_json::json!(format!("{cat:?}"));
                }
                campos_props.insert(campo.clone(), p);
            }
            props.insert(
                "campos".into(),
                serde_json::json!({
                "type": "array",
                 "items": {"type": "string", "enum": r.campos.keys().collect::<Vec<_>>()},
                }),
            );
            props.insert(
                "filtros".into(),
                serde_json::json!({"type": "object", "additionalProperties": {"type": "string"}}),
            );
            props.insert("depois".into(), serde_json::json!({"type": "string"}));
            props.insert(
                "max".into(),
                serde_json::json!({"type": "integer", "minimum": 1, "maximum": 500}),
            );
            let mut esquema = serde_json::Map::new();
            esquema.insert("type".into(), serde_json::json!("object"));
            esquema.insert("properties".into(), serde_json::Value::Object(campos_props));
            esquema.insert(
                "required".into(),
                serde_json::json!(r.campos.keys().collect::<Vec<_>>()),
            );
            one_of.push(serde_json::json!({
            "type": "object",
             "properties": props,
              "required": ["ponte", "recurso"],
             "x-esquema-linhas": esquema,
            }));
        }
        serde_json::json!({
         "openapi": "3.1.0",
         "info": {"title": self.ponte, "version": self.versao},
        "paths": {
         "/api/v1/operacoes/ponte.consultar": {
        "post": {
          "operationId": "ponte.consultar",
         "requestBody": {
          "content": {
         "application/json": {
           "schema": {"oneOf": one_of}
        }
          }
        },
         "responses": {
         "200": {
          "description": "linhas do recurso",
         "content": {
        "application/json": {
          "schema": {"type": "object"}
         }
        }
        }
         }
         }
        }
          }
        })
    }

    /// Texto para o agente: uma linha por recurso, com campos e tipos.
    pub fn texto(&self) -> String {
        let mut s = String::new();
        for (nome, r) in &self.recursos {
            s.push_str(&format!("{}: ", nome));
            let lista: Vec<String> = r
                .campos
                .iter()
                .map(|(c, d)| format!("{c} ({})", nome_tipo(d.tipo)))
                .collect();
            s.push_str(&lista.join(", "));
            s.push('\n');
        }
        s
    }
}

fn tipo_json(t: TipoCampo) -> &'static str {
    match t {
        TipoCampo::Texto => "string",
        TipoCampo::Inteiro => "integer",
        TipoCampo::Decimal => "number",
        TipoCampo::Data => "string",
        TipoCampo::Logico => "boolean",
        TipoCampo::Binario => "string",
    }
}

fn nome_tipo(t: TipoCampo) -> &'static str {
    match t {
        TipoCampo::Texto => "texto",
        TipoCampo::Inteiro => "inteiro",
        TipoCampo::Decimal => "decimal",
        TipoCampo::Data => "data",
        TipoCampo::Logico => "logico",
        TipoCampo::Binario => "binario",
    }
}

impl Consulta {
    /// Confere contra o contrato: campos vazios = todos; `max` padrão 50.
    pub fn conferir(&self, c: &Contrato) -> Result<ConsultaConferida, ErroContrato> {
        let r = c.recurso(&self.recurso)?;
        let existem: Vec<String> = r.campos.keys().cloned().collect();
        let campos = if self.campos.is_empty() {
            existem.clone()
        } else {
            for campo in &self.campos {
                if !r.campos.contains_key(campo) {
                    return Err(ErroContrato::CampoDesconhecidoConsulta {
                        recurso: self.recurso.clone(),
                        campo: campo.clone(),
                        existem: existem.clone(),
                    });
                }
            }
            self.campos.clone()
        };
        for filtro in self.filtros.keys() {
            if !r.campos.contains_key(filtro) {
                return Err(ErroContrato::CampoDesconhecidoConsulta {
                    recurso: self.recurso.clone(),
                    campo: filtro.clone(),
                    existem: existem.clone(),
                });
            }
            if r.campos[filtro].tipo == TipoCampo::Binario {
                return Err(ErroContrato::FiltroBinario {
                    recurso: self.recurso.clone(),
                    campo: filtro.clone(),
                });
            }
        }
        let max = self.max.unwrap_or(50);
        if !(1..=500).contains(&max) {
            return Err(ErroContrato::MaxFora { max });
        }
        Ok(ConsultaConferida {
            recurso: self.recurso.clone(),
            campos,
            filtros: self.filtros.clone(),
            depois: self.depois.clone(),
            max,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::mapa::{ConferenciaTela, Detalhes, Mapa, Prova, TabelaMapa};
    use chrono::{TimeZone, Utc};
    use zylos_bancos_locais::{Coluna, Tabela};
    use zylos_evidence_ledger::certeza::{Autoridade, Cobertura, Confianca};

    fn prova() -> Prova {
        Prova {
            fato: "estrutura lida".into(),
            resumo: "ok".into(),
            certeza: zylos_evidence_ledger::certeza::Certeza {
                confianca: Confianca::Observado,
                autoridade: Autoridade::Artefato,
                limitacoes: vec![],
                cobertura: Cobertura::Completa,
            },
        }
    }

    fn tabela(colunas: Vec<Coluna>) -> Tabela {
        Tabela {
            nome: "CLIENTES".into(),
            colunas,
            linhas: None,
            ilegivel: None,
        }
    }

    fn col(nome: &str, tipo: &str, chave: Option<u32>) -> Coluna {
        Coluna {
            nome: nome.into(),
            tipo: tipo.into(),
            anulavel: true,
            chave,
        }
    }

    fn provada(campos: BTreeMap<String, String>, estrutura: Tabela) -> TabelaMapa {
        let mut t = TabelaMapa {
            area: "vendas".into(),
            recurso: "clientes".into(),
            estrutura: Some((estrutura, prova())),
            codigo: vec![prova()],
            diffs: vec![prova()],
            tela: vec![],
            detalhes: Detalhes::default(),
            campos: campos.clone(),
        };
        // 3 conferências de tela, chaves diferentes, tudo true.
        for i in 0..3 {
            t.tela.push(ConferenciaTela {
                chave: format!("k{i}"),
                campos: campos.keys().map(|k| (k.clone(), true)).collect(),
                em: Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
            });
        }
        t
    }

    fn mapa(tabelas: BTreeMap<String, TabelaMapa>) -> Mapa {
        Mapa {
            versao: 1,
            programa: "prog".into(),
            versoes_programa: BTreeSet::new(),
            fonte: None,
            tabelas,
            caminhos: BTreeMap::new(),
        }
    }

    fn campos_padrao() -> BTreeMap<String, String> {
        let mut m = BTreeMap::new();
        m.insert("nome".into(), "NOME".into());
        m.insert("codigo".into(), "CODIGO".into());
        m.insert("valor".into(), "VALOR".into());
        m
    }

    fn estrutura_padrao() -> Tabela {
        tabela(vec![
            col("CODIGO", "INTEGER", Some(1)),
            col("NOME", "VARCHAR(100)", None),
            col("VALOR", "DECIMAL(10,2)", None),
        ])
    }

    #[test]
    fn tabela_nao_provada_fica_fora() {
        let mut t = provada(campos_padrao(), estrutura_padrao());
        t.tela.clear();
        let mut m = BTreeMap::new();
        m.insert("CLIENTES".into(), t);
        let err = gerar("ponte", &mapa(m), &BTreeMap::new(), &BTreeSet::new()).unwrap_err();
        assert!(matches!(err, ErroContrato::SemProvadas { .. }));
    }

    #[test]
    fn json_sem_nome_de_tabela_nem_coluna() {
        let mut m = BTreeMap::new();
        m.insert(
            "CLIENTES".into(),
            provada(campos_padrao(), estrutura_padrao()),
        );
        let c = gerar("ponte", &mapa(m), &BTreeMap::new(), &BTreeSet::new()).unwrap();
        let j = serde_json::to_string(&c).unwrap();
        assert!(!j.contains("CLIENTES"));
        assert!(!j.contains("NOME"));
        assert!(!j.contains("CODIGO"));
        assert!(!j.contains("VALOR"));
        assert!(j.contains("clientes"));
        assert!(j.contains("nome"));
    }

    #[test]
    fn versao_estavel_e_muda_com_campo() {
        let mut m = BTreeMap::new();
        m.insert(
            "CLIENTES".into(),
            provada(campos_padrao(), estrutura_padrao()),
        );
        let c1 = gerar(
            "ponte",
            &mapa(m.clone()),
            &BTreeMap::new(),
            &BTreeSet::new(),
        )
        .unwrap();
        let c2 = gerar(
            "ponte",
            &mapa(m.clone()),
            &BTreeMap::new(),
            &BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(c1.versao, c2.versao);
        assert_eq!(c1.versao.len(), 12);
        let mut campos = campos_padrao();
        campos.insert("extra".into(), "VALOR".into());
        let mut m2 = BTreeMap::new();
        m2.insert("CLIENTES".into(), provada(campos, estrutura_padrao()));
        let c3 = gerar("ponte", &mapa(m2), &BTreeMap::new(), &BTreeSet::new()).unwrap();
        assert_ne!(c1.versao, c3.versao);
    }

    #[test]
    fn recursos_repetidos_dao_erro() {
        let mut m = BTreeMap::new();
        m.insert(
            "CLIENTES".into(),
            provada(campos_padrao(), estrutura_padrao()),
        );
        m.insert("OUTRA".into(), provada(campos_padrao(), estrutura_padrao()));
        let err = gerar("ponte", &mapa(m), &BTreeMap::new(), &BTreeSet::new()).unwrap_err();
        assert!(matches!(err, ErroContrato::RecursoDuplicado { .. }));
    }

    #[test]
    fn tipos_pela_declaracao() {
        assert_eq!(tipo_do("int"), TipoCampo::Inteiro);
        assert_eq!(tipo_do("SERIAL"), TipoCampo::Inteiro);
        assert_eq!(tipo_do("int(10) unsigned"), TipoCampo::Inteiro);
        assert_eq!(tipo_do("enum('interno','data')"), TipoCampo::Texto);
        assert_eq!(tipo_do("interval"), TipoCampo::Texto);
        assert_eq!(tipo_do("decimal(10,2)"), TipoCampo::Decimal);
        assert_eq!(tipo_do("money"), TipoCampo::Decimal);
        assert_eq!(tipo_do("real"), TipoCampo::Decimal);
        assert_eq!(tipo_do("float"), TipoCampo::Decimal);
        assert_eq!(tipo_do("double"), TipoCampo::Decimal);
        assert_eq!(tipo_do("date"), TipoCampo::Data);
        assert_eq!(tipo_do("datetime"), TipoCampo::Data);
        assert_eq!(tipo_do("bool"), TipoCampo::Logico);
        assert_eq!(tipo_do("bit"), TipoCampo::Logico);
        assert_eq!(tipo_do("logical"), TipoCampo::Logico);
        assert_eq!(tipo_do("blob"), TipoCampo::Binario);
        assert_eq!(tipo_do("bytea"), TipoCampo::Binario);
        assert_eq!(tipo_do("varchar"), TipoCampo::Texto);
        // Uma letra: exato.
        assert_eq!(tipo_do("I"), TipoCampo::Inteiro);
        assert_eq!(tipo_do("N"), TipoCampo::Decimal);
        assert_eq!(tipo_do("F"), TipoCampo::Decimal);
        assert_eq!(tipo_do("Y"), TipoCampo::Decimal);
        assert_eq!(tipo_do("B"), TipoCampo::Decimal);
        assert_eq!(tipo_do("D"), TipoCampo::Data);
        assert_eq!(tipo_do("T"), TipoCampo::Data);
        assert_eq!(tipo_do("L"), TipoCampo::Logico);
        assert_eq!(tipo_do("G"), TipoCampo::Binario);
        assert_eq!(tipo_do("P"), TipoCampo::Binario);
        assert_eq!(tipo_do("i"), TipoCampo::Texto);
        assert_eq!(tipo_do("n"), TipoCampo::Texto);
    }

    #[test]
    fn consulta_campo_errado() {
        let mut m = BTreeMap::new();
        m.insert(
            "CLIENTES".into(),
            provada(campos_padrao(), estrutura_padrao()),
        );
        let c = gerar("ponte", &mapa(m), &BTreeMap::new(), &BTreeSet::new()).unwrap();
        let q = Consulta {
            recurso: "clientes".into(),
            campos: vec!["inexistente".into()],
            filtros: BTreeMap::new(),
            depois: None,
            max: None,
        };
        let err = q.conferir(&c).unwrap_err();
        assert!(matches!(
            err,
            ErroContrato::CampoDesconhecidoConsulta { .. }
        ));
        let q2 = Consulta {
            recurso: "clientes".into(),
            campos: vec![],
            filtros: BTreeMap::new(),
            depois: None,
            max: None,
        };
        let ok = q2.conferir(&c).unwrap();
        assert_eq!(ok.max, 50);
        assert_eq!(ok.campos.len(), 3);
    }
}
