//! Code mode (F30): `programa.executar`. O modelo manda um programa em JavaScript ou Python
//! que chama as ferramentas como funções (`await zylos.web.buscar({...})`); o laço do agente
//! roda o programa num sandbox sem rede e cada chamada de dentro passa pela mesma governança
//! das chamadas diretas. Só o resultado do programa volta para o modelo.
//!
//! Aqui ficam o nome, o esquema e os contratos ([`Programas`], [`Atendente`]). Quem executa
//! é o laço do agente (`zylos-agente`); a implementação com o WASM está em
//! [`crate::codigo::ProgramasWasm`] (feature `codigo`).

use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

pub const PROGRAMA: &str = "programa.executar";

/// Atende as chamadas de ferramenta feitas de dentro do programa.
#[async_trait]
pub trait Atendente: Send + Sync {
    async fn chamar(&self, nome: &str, argumentos: Value) -> Result<Value, String>;
}

/// Uma chamada feita pelo programa, como o sandbox a viu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChamadaVista {
    pub nome: String,
    pub ok: bool,
    pub ms: u64,
}

/// O que o programa produziu.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RelatorioPrograma {
    /// O `return` (JS) ou `resultado` (Python).
    pub valor: Option<Value>,
    pub saida: String,
    pub saida_cortada: bool,
    /// Erro que o programa não tratou: `Nome: mensagem` e a pilha.
    pub erro: Option<String>,
    /// Saída de erro do runtime (sintaxe, avisos).
    pub erros: String,
    /// Por que o programa foi morto (tempo, memória).
    pub morto: Option<String>,
    pub chamadas: Vec<ChamadaVista>,
    pub duracao_ms: u64,
    pub ferramentas_ms: u64,
}

impl RelatorioPrograma {
    pub fn ok(&self) -> bool {
        self.erro.is_none() && self.morto.is_none() && self.valor.is_some()
    }

    /// O texto que volta para o modelo.
    pub fn para_modelo(&self, max_valor: usize) -> String {
        let mut t = String::new();
        if let Some(m) = &self.morto {
            t.push_str(&format!("O programa foi interrompido: {m}.\n"));
        }
        if let Some(e) = &self.erro {
            t.push_str(&format!(
                "Erro não tratado no programa:\n{}\n",
                e.trim_end()
            ));
        }
        if let Some(v) = &self.valor {
            let s = serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string());
            t.push_str("Resultado:\n");
            t.push_str(&cortar(&s, max_valor));
            t.push('\n');
        } else if self.erro.is_none() && self.morto.is_none() {
            t.push_str("O programa terminou sem resultado (use `return` no JavaScript ou `resultado = ...` no Python).\n");
        }
        if !self.saida.trim().is_empty() {
            t.push_str("Saída impressa:\n");
            t.push_str(self.saida.trim_end());
            if self.saida_cortada {
                t.push_str("\n[saída cortada]");
            }
            t.push('\n');
        }
        if !self.erros.trim().is_empty() {
            t.push_str("Saída de erro:\n");
            t.push_str(&cortar(self.erros.trim_end(), 4000));
            t.push('\n');
        }
        let falhas = self.chamadas.iter().filter(|c| !c.ok).count();
        t.push_str(&format!(
            "({} chamada(s) de ferramenta{}, {} ms)",
            self.chamadas.len(),
            if falhas > 0 {
                format!(", {falhas} com erro")
            } else {
                String::new()
            },
            self.duracao_ms
        ));
        t
    }
}

fn cortar(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut c: String = s.chars().take(max).collect();
    c.push_str(&format!("\n[cortado: {} caracteres]", s.chars().count()));
    c
}

/// Roda programas com uma ponte para as ferramentas.
#[async_trait]
pub trait Programas: Send + Sync {
    /// Linguagens aceitas (`javascript`, `python`).
    fn linguagens(&self) -> Vec<&'static str>;

    async fn executar(
        &self,
        linguagem: &str,
        codigo: &str,
        pasta_trabalho: PathBuf,
        atendente: std::sync::Arc<dyn Atendente>,
    ) -> Result<RelatorioPrograma, String>;
}

const DESCRICAO: &str = "Roda um programa curto que chama as suas ferramentas como funções e devolve só o resultado. \
Use quando a tarefa pede várias chamadas, laços, filtros ou dados grandes: os resultados intermediários ficam no programa e não voltam para você. \
Para uma chamada só, chame a ferramenta direto. \
JavaScript: `const r = await zylos.web.buscar({consulta: \"...\"}); return r.itens.length;` (chamadas no mesmo `Promise.all` rodam em paralelo). \
Python: `r = zylos.web.buscar(consulta=\"...\")`, paralelo com `zylos.paralelo([zylos.web.ler.pedido(url=u) for u in urls])`, e o resultado em `resultado = ...`. \
O nome da função é o nome da ferramenta (`mcp.github.create_issue` vira `zylos.mcp.github.create_issue`) e os argumentos são os mesmos. \
Erro de ferramenta vira exceção `ErroFerramenta`. Ferramentas que pedem aprovação humana não funcionam dentro do programa: chame-as direto. \
Sem rede e sem pacotes de fora; a pasta de trabalho é /work. `console.log`/`print` também voltam, cortados.";

/// O perfil de `programa.executar`, para registrar ao ligar o code mode.
pub fn perfil(linguagens: &[&str]) -> Perfil {
    Perfil::novo(
        PROGRAMA,
        DESCRICAO,
        json!({
            "type": "object",
            "properties": {
                "linguagem": {"enum": linguagens},
                "codigo": {"type": "string", "minLength": 1, "maxLength": 40000}
            },
            "required": ["linguagem", "codigo"],
            "additionalProperties": false
        }),
        // O programa só escreve em /work; o que ele chamar passa pelas regras de cada ferramenta.
        Efeito::EscritaLocal,
    )
    .com_tempo_limite(Duration::from_secs(330))
}

/// A ferramenta registrável; quem executa é o laço do agente.
pub struct ProgramaExecutar {
    perfil: Perfil,
}

impl ProgramaExecutar {
    pub fn novo(linguagens: &[&str]) -> Self {
        ProgramaExecutar {
            perfil: perfil(linguagens),
        }
    }
}

#[async_trait]
impl Ferramenta for ProgramaExecutar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Err(ErroFerramenta::falhou(
            "programa.executar só funciona dentro de uma execução do agente com o code mode ligado",
        ))
    }
}

/// O valor que o programa recebe de uma ferramenta: o texto da resposta, como JSON quando
/// o texto é JSON.
pub fn valor_para_programa(s: &Saida) -> Value {
    let texto: Vec<&str> = s
        .partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect();
    let t = texto.join("\n");
    match serde_json::from_str::<Value>(t.trim()) {
        Ok(v) if v.is_object() || v.is_array() => v,
        _ => Value::String(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_json_vira_objeto() {
        assert_eq!(
            valor_para_programa(&Saida::texto("{\"a\": 1}")),
            json!({"a": 1})
        );
        assert_eq!(valor_para_programa(&Saida::texto("42")), json!("42"));
        assert_eq!(valor_para_programa(&Saida::texto("oi")), json!("oi"));
    }

    #[test]
    fn relatorio_para_o_modelo() {
        let r = RelatorioPrograma {
            valor: Some(json!({"n": 3})),
            saida: "parcial\n".into(),
            chamadas: vec![
                ChamadaVista {
                    nome: "web.ler".into(),
                    ok: true,
                    ms: 3,
                },
                ChamadaVista {
                    nome: "web.ler".into(),
                    ok: false,
                    ms: 3,
                },
            ],
            duracao_ms: 12,
            ..Default::default()
        };
        let t = r.para_modelo(1000);
        assert!(t.contains("\"n\": 3"));
        assert!(t.contains("parcial"));
        assert!(t.contains("2 chamada(s) de ferramenta, 1 com erro"));
        assert!(r.ok());
    }
}
