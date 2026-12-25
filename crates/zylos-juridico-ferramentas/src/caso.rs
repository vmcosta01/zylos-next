//! `juridico.autos` e `juridico.caso` (F82.7): o PDF dos autos e o grafo do caso, dentro do espaço
//! de trabalho do bot. Com `processo`, os autos são os que o `juridico.pje` guardou (F85.2).

use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;
use zylos_ferramentas::arquivos::{raiz, resolver};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::autos::{pecas, remissoes, Confianca};
use zylos_juridico::caso::{Caso as Grafo, Lote};
use zylos_juridico::indice_autos::achar;
// campo obrigatório por ação; erro diz qual falta
fn texto<'a>(a: &'a Value, campo: &str) -> Result<&'a str, ErroFerramenta> {
    match a.get(campo) {
        Some(Value::String(s)) => Ok(s.as_str()),
        _ => Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "campo obrigatório ausente: {campo}"
        ))),
    }
}
fn erro(e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
}
/// `juridico.autos`.
pub struct Autos {
    casa: PathBuf,
}
impl Autos {
    /// `casa` é a pasta de dados do zylos, onde ficam os processos lidos do PJe.
    pub fn novo(casa: PathBuf) -> Self {
        Self { casa }
    }
}
#[async_trait]
impl Ferramenta for Autos {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
 Perfil::novo(
"juridico.autos",
 "Lê os autos: um PDF do espaço de trabalho (arquivo) ou um processo já lido do PJe (processo). Lista as peças, ou acha um trecho por texto e diz a página.",
 json!({
 "type": "object",
 "properties": {
 "arquivo": {"type": "string", "description": "caminho relativo do PDF no espaço de trabalho"},
 "processo": {"type": "string", "description": "número do CNJ de um processo já lido pelo juridico.pje; use no lugar de arquivo"},
  "achar": {"type": "string", "description": "trecho a procurar; omitido, lista as peças"}
 },
 "additionalProperties": false
}),
 Efeito::Leitura,
)
.com_tempo_limite(Duration::from_secs(300))
 })
    }
    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        if argumentos.get("processo").is_some_and(|p| !p.is_null()) {
            let numero = texto(&argumentos, "processo")?;
            if argumentos.get("arquivo").is_some() {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "informe só um: arquivo ou processo".into(),
                ));
            }
            let casa = self.casa.clone();
            let tenant = crate::pje::tenant(ctx);
            let numero = numero.to_string();
            let trecho = match argumentos.get("achar") {
                None | Some(Value::Null) => None,
                Some(_) => Some(texto(&argumentos, "achar")?.to_string()),
            };
            let saida = tokio::task::spawn_blocking(move || {
                crate::pje::autos(&casa, &tenant, &numero, trecho.as_deref())
            })
            .await
            .map_err(erro)?;
            return saida
                .map(Saida::texto)
                .map_err(|e| ErroFerramenta::falhou(format!("{e:#}")));
        }
        let arquivo = texto(&argumentos, "arquivo")?;
        let r = raiz(ctx)?;
        let caminho = resolver(&r, arquivo)?;
        let paginas = tokio::task::spawn_blocking(move || crate::pdf::paginas(&caminho))
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("falha ao ler o PDF: {e}")))?;
        let paginas = paginas.map_err(erro)?;
        let (sistema, pecas) = pecas(&paginas);
        let em_branco = paginas.iter().filter(|p| p.trim().is_empty()).count();
        let mut saida = String::new();
        if paginas.is_empty() || em_branco > 0 {
            saida.push_str(&format!(
                "ATENÇÃO: {em_branco} de {} página(s) sem texto (imagem ou digitalização); o que está nelas não foi lido.\n",
                paginas.len()
            ));
        }
        match argumentos.get("achar") {
            Some(Value::String(termo)) if !termo.trim().is_empty() => {
                let achados = achar(&pecas, &paginas, termo);
                if achados.is_empty() {
                    saida.push_str("trecho não encontrado nos autos");
                } else {
                    for l in &achados {
                        saida.push_str(&format!(
                            "página {}, linha {}, peça {}: {}\n",
                            l.pagina, l.linha, l.peca, l.texto
                        ));
                    }
                }
            }
            _ => {
                saida.push_str(&format!(
                    "Autos: {:?}, {} páginas, {} peças\n",
                    sistema,
                    paginas.len(),
                    pecas.len()
                ));
                for p in &pecas {
                    saida.push_str(&format!(
                        "{} páginas {}-{}: {} {}\n",
                        p.id,
                        p.pagina_inicio,
                        p.pagina_fim,
                        p.tipo,
                        p.titulo.as_deref().unwrap_or("")
                    ));
                }
                for r in remissoes(&pecas, &paginas) {
                    if r.confianca == Confianca::Quebrada {
                        saida.push_str(&format!(
                            "remissão quebrada: {} citada em {} (confianca quebrada)\n",
                            r.citado, r.origem
                        ));
                    }
                }
            }
        }
        Ok(Saida::texto(saida))
    }
}
/// `juridico.caso`.
pub struct Caso;
#[async_trait]
impl Ferramenta for Caso {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
Perfil::novo(
  "juridico.caso",
 "Caso como grafo num banco do espaço de trabalho. Fluxo: cadastrar as chaves (ação chave), ingerir cada documento com o trecho literal (ação ingerir), consultar as contradições (ação consultar; com a chave, mostra também quem disse o quê) e saber quem sabia (ação quem_sabia).",
json!({
 "type": "object",
"properties": {
  "banco": {"type": "string", "description": "nome do banco no espaço de trabalho (padrão: caso.db)"},
  "acao": {"type": "string", "enum": ["chave", "ingerir", "consultar", "quem_sabia"]},
  "chave": {"type": "string"},
 "descricao": {"type": "string"},
 "declaracao": {"type": "string"},
  "lote": {"type": "object"}
 },
 "required": ["acao"],
"additionalProperties": false
}),
 Efeito::EscritaLocal,
 )
})
    }
    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let acao = texto(&argumentos, "acao")?;
        let banco = match argumentos.get("banco") {
            Some(Value::String(s)) if !s.trim().is_empty() => s.as_str(),
            _ => "caso.db",
        };
        let r = raiz(ctx)?;
        let caminho = resolver(&r, banco)?;
        let mut grafo = Grafo::abrir(&caminho).map_err(erro)?;
        match acao {
            "chave" => {
                let chave = texto(&argumentos, "chave")?;
                let descricao = texto(&argumentos, "descricao")?;
                grafo.adicionar_chave(chave, descricao).map_err(erro)?;
                Ok(Saida::texto(format!("chave {chave} cadastrada")))
            }
            "ingerir" => {
                let lote = match argumentos.get("lote") {
                    Some(Value::Object(_)) => {
                        serde_json::from_value::<Lote>(argumentos["lote"].clone()).map_err(|e| {
                            ErroFerramenta::ArgumentosInvalidos(format!("lote inválido: {e}"))
                        })?
                    }
                    _ => {
                        return Err(ErroFerramenta::ArgumentosInvalidos(
                            "campo obrigatório ausente: lote".to_string(),
                        ))
                    }
                };
                let resultado = grafo.ingerir(&lote).map_err(erro)?;
                let mut texto = serde_json::to_string_pretty(&resultado).map_err(erro)?;
                if !resultado.recusadas.is_empty() {
                    texto = format!("ATENÇÃO: {} declaração(ões) recusada(s); corrija e mande de novo.\n{texto}", resultado.recusadas.len());
                }
                Ok(Saida::texto(texto))
            }
            "consultar" => {
                let chave = match argumentos.get("chave") {
                    Some(Value::String(s)) => Some(s.as_str()),
                    _ => None,
                };
                let mut saida = String::new();
                if let Some(c) = chave {
                    let vistas = grafo.declaracoes(c).map_err(erro)?;
                    saida.push_str(&serde_json::to_string_pretty(&vistas).map_err(erro)?);
                }
                let contras = grafo.contradicoes(chave).map_err(erro)?;
                if !saida.is_empty() {
                    saida.push('\n');
                }
                saida.push_str(&serde_json::to_string_pretty(&contras).map_err(erro)?);
                Ok(Saida::texto(saida))
            }
            "quem_sabia" => {
                let declaracao = texto(&argumentos, "declaracao")?;
                let quem = grafo.quem_sabia(declaracao).map_err(erro)?;
                Ok(Saida::texto(
                    serde_json::to_string_pretty(&quem).map_err(erro)?,
                ))
            }
            outro => Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "ação desconhecida: {outro}"
            ))),
        }
    }
}
