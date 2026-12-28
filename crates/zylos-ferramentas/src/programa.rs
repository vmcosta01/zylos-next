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
pub const PROGRAMA_API: &str = "programa.api";
pub const PROGRAMA_SALVAR: &str = "programa.salvar";
/// Arquivo do programa dentro da pasta da skill.
pub const ARQUIVO_JS: &str = "programa.js";
pub const ARQUIVO_PY: &str = "programa.py";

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
    crate::corte::inicio(s, max, |n| format!("\n[cortado: {n} caracteres]"))
}

/// Roda programas com uma ponte para as ferramentas.
#[async_trait]
pub trait Programas: Send + Sync {
    /// Linguagens aceitas (`javascript`, `python`).
    fn linguagens(&self) -> Vec<&'static str>;

    /// Pastas de skills: onde `programa.salvar` guarda e `{ skill }` procura. Vazio = sem
    /// programas salvos.
    fn skills(&self) -> Vec<PathBuf> {
        Vec::new()
    }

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
Se o namespace `agente` aparece, o programa divide um trabalho grande entre subagentes: `await Promise.all(partes.map(p => zylos.agente.delegar({tarefa: p})))` (até 4 ao mesmo tempo, 50 por programa; salve com programa.salvar para repetir). \
Erro de ferramenta vira exceção `ErroFerramenta`. Ferramentas que pedem aprovação humana não funcionam dentro do programa: chame-as direto. \
Sem rede e sem pacotes de fora; a pasta de trabalho é /work. `console.log`/`print` também voltam, cortados.";

/// O perfil de `programa.executar`, para registrar ao ligar o code mode.
pub fn perfil(linguagens: &[&str], namespaces: &[(String, usize)]) -> Perfil {
    let mut descricao = DESCRICAO.to_string();
    if !namespaces.is_empty() {
        let lista: Vec<String> = namespaces
            .iter()
            .map(|(n, q)| format!("{n} ({q})"))
            .collect();
        descricao.push_str(&format!(
            " Namespaces: {}. Para ver as assinaturas de um namespace, chame programa.api.",
            lista.join(", ")
        ));
    }
    Perfil::novo(
        PROGRAMA,
        &descricao,
        json!({
            "type": "object",
            "properties": {
                "linguagem": {"enum": linguagens},
                "codigo": {"type": "string", "minLength": 1, "maxLength": 40000},
                "skill": {"type": "string", "maxLength": 64,
                          "description": "roda o programa salvo nesta skill (programa.salvar) em vez de `codigo`"},
                "entrada": {"description": "valor que o programa recebe na variável `entrada`"}
            },
            "additionalProperties": false
        }),
        // O programa só escreve em /work; o que ele chamar passa pelas regras de cada ferramenta.
        Efeito::EscritaLocal,
    )
    .que_roda_codigo()
    .com_tempo_limite(Duration::from_secs(330))
}

/// A ferramenta registrável; quem executa é o laço do agente.
pub struct ProgramaExecutar {
    perfil: Perfil,
}

impl ProgramaExecutar {
    pub fn novo(linguagens: &[&str], namespaces: &[(String, usize)]) -> Self {
        ProgramaExecutar {
            perfil: perfil(linguagens, namespaces),
        }
    }

    /// `programa.api`: as assinaturas tipadas de um namespace (revelação progressiva).
    pub fn api() -> Self {
        ProgramaExecutar {
            perfil: Perfil::novo(
                PROGRAMA_API,
                "Mostra as funções do módulo `zylos` que um programa pode chamar, com os tipos dos argumentos: sem `namespace`, a lista de namespaces; com `namespace` (ex.: `web`, `mcp.github`), as declarações em TypeScript (javascript) ou Python.",
                json!({
                    "type": "object",
                    "properties": {
                        "namespace": {"type": "string", "maxLength": 200},
                        "linguagem": {"enum": ["javascript", "python"]}
                    },
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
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
/// o texto é JSON. O programa roda no sandbox e não gasta contexto: a saída encurtada para o
/// modelo chega inteira a ele, menos quando é o texto de um erro.
pub fn valor_para_programa(s: &Saida) -> Value {
    if let Some(t) = s.completa.as_ref().filter(|_| !s.comuns().deu_errado()) {
        return Value::String(t.clone());
    }
    // 68.15: a ferramenta que pagina para o modelo entrega ao programa o texto inteiro.
    if let Some(t) = s.dados.as_ref().and_then(|d| d["para_programa"].as_str()) {
        return Value::String(t.to_string());
    }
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

// ------------------------------------------------------------ programa vira skill (30.8)

/// `programa.salvar`: guarda um programa que funcionou como skill (`SKILL.md` + `programa.js`
/// ou `programa.py`), para rodar de novo com `programa.executar { skill, entrada }`. Escreve
/// fora do espaço de trabalho e muda o que os próximos bots veem: pede aprovação.
pub struct SalvarPrograma {
    perfil: Perfil,
    raizes: Vec<PathBuf>,
}

impl SalvarPrograma {
    pub fn novo(raizes: Vec<PathBuf>) -> Self {
        let mut perfil = Perfil::novo(
            PROGRAMA_SALVAR,
            "Salva um programa que funcionou como skill reutilizável. Depois, rode com programa.executar {skill, entrada}; o programa lê os parâmetros da variável `entrada`.",
            json!({
                "type": "object",
                "properties": {
                    "nome": {"type": "string", "pattern": "^[a-z0-9][a-z0-9_-]{0,63}$"},
                    "descricao": {"type": "string", "minLength": 1, "maxLength": 500},
                    "linguagem": {"enum": ["javascript", "python"]},
                    "codigo": {"type": "string", "minLength": 1, "maxLength": 40000},
                    "entrada": {"description": "exemplo do valor de `entrada`"}
                },
                "required": ["nome", "descricao", "linguagem", "codigo"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        );
        perfil.aprovacao_por_padrao = Some(true);
        perfil.aprovacao_obrigatoria = true;
        perfil.envia_para_fora = false;
        // O código salvo roda depois só pelo nome (`programa.executar {skill}`): para os
        // ganchos e o piso de caminhos ele conta como código que roda já ao ser salvo.
        let perfil = perfil.que_roda_codigo();
        SalvarPrograma { perfil, raizes }
    }
}

#[async_trait]
impl Ferramenta for SalvarPrograma {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = self
            .raizes
            .first()
            .ok_or_else(|| ErroFerramenta::falhou("nenhuma pasta de skills configurada"))?;
        let nome = a["nome"].as_str().unwrap_or_default();
        let linguagem = a["linguagem"].as_str().unwrap_or_default();
        // Isolamento por inquilino: igual a `executar_publicar` em skills.rs. O inquilino
        // "local" grava na raiz (legado); qualquer outro grava na subpasta do tenant para
        // que `descobrir` filtre corretamente e um inquilino não veja skills do outro.
        let inquilino = ctx.tenant.clone().unwrap_or_else(|| "local".to_string());
        let pasta = if inquilino == "local" {
            raiz.join(nome)
        } else {
            crate::skills::validar_inquilino(&inquilino)?;
            raiz.join(&inquilino).join(nome)
        };
        if pasta.exists() {
            return Err(ErroFerramenta::falhou(format!(
                "já existe uma skill {nome}; escolha outro nome"
            )));
        }
        let arquivo = if linguagem == "python" {
            ARQUIVO_PY
        } else {
            ARQUIVO_JS
        };
        let descricao = a["descricao"]
            .as_str()
            .unwrap_or_default()
            .replace('\n', " ");
        let exemplo = if a["entrada"].is_null() {
            String::new()
        } else {
            format!(
                "\nExemplo de entrada:\n\n```json\n{}\n```\n",
                serde_json::to_string_pretty(&a["entrada"]).unwrap_or_default()
            )
        };
        let md = format!(
            "---\nname: {nome}\ndescription: {descricao}\nlinguagem: {linguagem}\n---\n\n\
             Programa do code mode (`{arquivo}`). Rode com `programa.executar` e \
             `{{\"skill\": \"{nome}\", \"entrada\": ...}}`.\n{exemplo}"
        );
        std::fs::create_dir_all(&pasta).map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        std::fs::write(pasta.join("SKILL.md"), md)
            .and_then(|_| {
                std::fs::write(
                    pasta.join(arquivo),
                    a["codigo"].as_str().unwrap_or_default(),
                )
            })
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        Ok(Saida::texto(format!(
            "Skill {nome} salva. Rode com programa.executar {{\"skill\": \"{nome}\", \"entrada\": ...}}."
        )))
    }
}

/// O código de uma skill de programa: (linguagem, código). Procura em `raizes`, só entre
/// as skills que o `inquilino` enxerga (ver [`crate::skills::descobrir`]).
pub fn programa_da_skill(
    raizes: &[PathBuf],
    nome: &str,
    inquilino: Option<&str>,
) -> Result<(String, String), String> {
    let skill = crate::skills::achar(raizes, nome, inquilino)
        .ok_or_else(|| format!("skill {nome} não encontrada"))?;
    for (arq, l) in [(ARQUIVO_JS, "javascript"), (ARQUIVO_PY, "python")] {
        if let Ok(c) = std::fs::read_to_string(skill.pasta.join(arq)) {
            return Ok((l.to_string(), c));
        }
    }
    Err(format!(
        "a skill {nome} não tem {ARQUIVO_JS} nem {ARQUIVO_PY}"
    ))
}

/// Põe `entrada` no começo do programa (JSON é JavaScript válido; no Python vem de `json.loads`).
pub fn com_entrada(linguagem: &str, codigo: &str, entrada: &Value) -> String {
    let j = serde_json::to_string(entrada).unwrap_or_else(|_| "null".into());
    if linguagem == "python" {
        format!("import json as _j\nentrada = _j.loads({j:?})\n{codigo}")
    } else {
        format!("const entrada = {j};\n{codigo}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn salva_e_acha_o_programa() {
        let d = tempfile::tempdir().unwrap();
        let t = SalvarPrograma::novo(vec![d.path().to_path_buf()]);
        assert_eq!(t.perfil().aprovacao_por_padrao, Some(true));
        let a = json!({"nome": "soma-precos", "descricao": "Soma preços", "linguagem": "javascript",
                       "codigo": "return entrada.ids.length;", "entrada": {"ids": [1, 2]}});
        t.executar(a.clone(), &Contexto::default()).await.unwrap();
        assert!(t.executar(a, &Contexto::default()).await.is_err());
        let (l, c) = programa_da_skill(&[d.path().to_path_buf()], "soma-precos", None).unwrap();
        assert_eq!(
            (l.as_str(), c.as_str()),
            ("javascript", "return entrada.ids.length;")
        );
        assert!(programa_da_skill(&[d.path().to_path_buf()], "outra", None).is_err());
        assert_eq!(
            com_entrada("javascript", "x", &json!({"a": 1})),
            "const entrada = {\"a\":1};\nx"
        );
        assert!(com_entrada("python", "x", &json!([1]))
            .starts_with("import json as _j\nentrada = _j.loads(\"[1]\")"));
    }

    #[tokio::test]
    async fn salvar_tem_aprovacao_obrigatoria() {
        let d = tempfile::tempdir().unwrap();
        let t = SalvarPrograma::novo(vec![d.path().to_path_buf()]);
        assert!(t.perfil().aprovacao_obrigatoria);
        assert!(t.perfil().pede_aprovacao_por_padrao());
    }

    #[tokio::test]
    async fn salvar_isola_por_inquilino() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path().join("skills");
        std::fs::create_dir_all(&r).unwrap();
        let t = SalvarPrograma::novo(vec![r.clone()]);
        let ctx_a = Contexto {
            tenant: Some("tenant-a".to_string()),
            ..Default::default()
        };
        let a = json!({"nome": "privada", "descricao": "de A", "linguagem": "javascript",
                       "codigo": "return 1;"});
        t.executar(a, &ctx_a).await.unwrap();

        // A skill fica na área do inquilino A, não na raiz.
        assert!(r.join("tenant-a").join("privada").is_dir());
        assert!(!r.join("privada").exists());

        // B não vê a skill de A via descobrir (filtro por tenant).
        let skills_b = crate::skills::descobrir(std::slice::from_ref(&r), Some("tenant-b"));
        assert!(!skills_b.iter().any(|s| s.nome == "privada"));

        // A vê.
        let skills_a = crate::skills::descobrir(std::slice::from_ref(&r), Some("tenant-a"));
        assert!(skills_a.iter().any(|s| s.nome == "privada"));
    }

    #[test]
    fn texto_json_vira_objeto() {
        assert_eq!(
            valor_para_programa(&Saida::texto("{\"a\": 1}")),
            json!({"a": 1})
        );
        assert_eq!(valor_para_programa(&Saida::texto("42")), json!("42"));
        let encurtada = Saida::texto("a…c").com_completa("abc");
        assert_eq!(valor_para_programa(&encurtada), json!("abc"));
        let falhou = encurtada.com_dados(json!({"codigo_saida": 1}));
        assert_eq!(valor_para_programa(&falhou), json!("a…c"));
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
