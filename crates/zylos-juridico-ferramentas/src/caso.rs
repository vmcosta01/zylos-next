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
use zylos_juridico::cobertura::{lida_da_imagem, por_ler, sem_leitura};
use zylos_juridico::indice_autos::achar;
use zylos_juridico::tabela_autos::texto_da_pagina;

use crate::leitura::{self, Acao, Fonte};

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
 "Lê os autos: um PDF do espaço de trabalho (arquivo) ou um processo já lido do PJe (processo). Lista as peças, acha um trecho por texto e diz a página (achar), entrega o texto de uma peça (peca) ou monta a ordem de leitura (roteiro). Para analisar o processo, leia cada peça até a última parte e cite o que usar entre aspas, com o id da peça; o programa confere e mostra à pessoa as que ficaram sem leitura.",
 json!({
 "type": "object",
 "properties": {
 "arquivo": {"type": "string", "description": "caminho relativo do PDF no espaço de trabalho"},
 "processo": {"type": "string", "description": "número do CNJ de um processo já lido pelo juridico.pje; use no lugar de arquivo"},
  "achar": {"type": "string", "description": "trecho a procurar; sem achar, peca nem roteiro, lista as peças"},
  "peca": {"type": "string", "description": "id da peça a ler, como na lista"},
  "parte": {"type": "integer", "minimum": 1, "description": "com peca: a parte do texto (padrão: 1)"},
  "roteiro": {"type": "array", "description": "monta a ordem de leitura; vazio usa o tipo e a data das peças", "items": {
   "type": "object",
   "properties": {
    "peca": {"type": "string"},
    "motivo": {"type": "string", "description": "por que ler esta peça, numa frase"},
    "pagina": {"type": "integer", "description": "a página por onde começar"}
   },
   "required": ["peca"],
   "additionalProperties": false
  }}
 },
 "additionalProperties": false
}),
 Efeito::Leitura,
)
.com_tempo_limite(Duration::from_secs(300))
 })
    }
    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let tem = |campo: &str| argumentos.get(campo).is_some_and(|v| !v.is_null());
        if ["achar", "peca", "roteiro"]
            .into_iter()
            .filter(|c| tem(c))
            .count()
            > 1
        {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "informe só um: achar, peca ou roteiro".into(),
            ));
        }
        let fonte = if tem("processo") {
            let numero = texto(&argumentos, "processo")?;
            if argumentos.get("arquivo").is_some() {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "informe só um: arquivo ou processo".into(),
                ));
            }
            // Escrito igual, para o mesmo processo contar uma vez.
            let numero = crate::pje::estado::conferir_numero(numero)
                .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
            Fonte::Processo(numero.formatado())
        } else {
            Fonte::Arquivo(texto(&argumentos, "arquivo")?.to_string())
        };
        if tem("peca") {
            let parte = match &argumentos["parte"] {
                Value::Null => 1,
                n => n
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or_else(|| {
                        ErroFerramenta::ArgumentosInvalidos(
                            "parte é um número inteiro, a partir de 1".into(),
                        )
                    })?,
            };
            return leitura::ler(&self.casa, ctx, fonte, texto(&argumentos, "peca")?, parte).await;
        }
        if tem("roteiro") {
            let sugestoes = serde_json::from_value(argumentos["roteiro"].clone())
                .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("roteiro: {e}")))?;
            return leitura::roteiro(&self.casa, ctx, fonte, sugestoes).await;
        }
        let trecho = if tem("achar") {
            Some(texto(&argumentos, "achar")?.trim()).filter(|t| !t.is_empty())
        } else {
            None
        };
        let acao = trecho.map_or(Acao::Listar, |_| Acao::Achar);
        let saida = match &fonte {
            Fonte::Processo(numero) => {
                let (casa, tenant) = (self.casa.clone(), crate::pje::tenant(ctx));
                let (numero, trecho) = (numero.clone(), trecho.map(str::to_string));
                tokio::task::spawn_blocking(move || {
                    crate::pje::autos(&casa, &tenant, &numero, trecho.as_deref())
                })
                .await
                .map_err(erro)?
                .map_err(|e| ErroFerramenta::falhou(format!("{e:#}")))?
            }
            Fonte::Arquivo(arquivo) => do_pdf(ctx, arquivo, trecho).await?,
        };
        Ok(leitura::saida(&fonte, acao, saida))
    }

    async fn ao_concluir(
        &self,
        resposta: &str,
        rastros: &[Value],
        ctx: &Contexto,
    ) -> Option<String> {
        leitura::ao_concluir(&self.casa, ctx, resposta, rastros).await
    }
}

/// Quanto cada chamada lê das páginas em imagem; o resto fica para a próxima.
const LEITURA: Duration = Duration::from_secs(240);

/// A marca da página que veio do OCR, para ir junto da citação.
pub(crate) fn da_imagem(paginas: &[String], pagina: usize) -> &'static str {
    if lida_da_imagem(texto_da_pagina(paginas, pagina)) {
        " (lida da imagem)"
    } else {
        ""
    }
}

/// A lista de peças do PDF ou os lugares onde o trecho aparece.
async fn do_pdf(
    ctx: &Contexto,
    arquivo: &str,
    trecho: Option<&str>,
) -> Result<String, ErroFerramenta> {
    let r = raiz(ctx)?;
    let caminho = resolver(&r, arquivo)?;
    let paginas = tokio::task::spawn_blocking(move || crate::pdf::paginas_lidas(&caminho, LEITURA))
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("falha ao ler o PDF: {e}")))?;
    let paginas = paginas.map_err(erro)?;
    let (sistema, pecas) = pecas(&paginas);
    let em_branco = paginas.iter().filter(|p| sem_leitura(p)).count();
    let por_ler = paginas.iter().filter(|p| por_ler(p)).count();
    let mut saida = String::new();
    if paginas.is_empty() || em_branco > 0 {
        saida.push_str(&format!(
                "ATENÇÃO: {em_branco} de {} página(s) sem texto (imagem ou digitalização); o que está nelas não foi lido.\n",
                paginas.len()
            ));
    }
    if por_ler > 0 {
        saida.push_str(&format!(
            "{por_ler} dessas páginas são imagem e ainda estão por ler: chame de novo, com o mesmo arquivo, para continuar.\n"
        ));
    }
    match trecho {
        Some(termo) => {
            let achados = achar(&pecas, &paginas, termo);
            if achados.is_empty() {
                saida.push_str("trecho não encontrado nos autos");
            } else {
                for l in &achados {
                    saida.push_str(&format!(
                        "página {}{}, linha {}, peça {}: {}\n",
                        l.pagina,
                        da_imagem(&paginas, l.pagina),
                        l.linha,
                        l.peca,
                        l.texto
                    ));
                }
            }
        }
        None => {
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
    Ok(saida)
}
/// Os campos do [`Lote`]. Sem eles, o modelo adivinha o formato e não grava (defeito 318).
fn esquema_do_lote() -> Value {
    let texto = |d: &str| json!({"type": "string", "description": d});
    let talvez = |d: &str| json!({"type": ["string", "null"], "description": d});
    let lista = |d: &str, obrigatorios: &[&str], campos: Value| {
        json!({"type": "array", "description": d, "items": {
            "type": "object", "properties": campos, "required": obrigatorios, "additionalProperties": false
        }})
    };
    let mut esquema = json!({
        "type": "object",
        "description": "com a ação ingerir: o que saiu de um documento. Exemplo: {\"fonte\": {\"id\": \"12345\", \"descricao\": \"Contestação, processo <número>\", \"data\": \"2026-03-10\"}, \"pessoas\": [{\"id\": \"re\", \"nome\": \"Empresa Exemplo\", \"papel\": \"ré\"}], \"declaracoes\": [{\"id\": \"12345-1\", \"pessoa_id\": \"re\", \"chave\": \"valor_do_contrato\", \"valor\": \"R$ 1.000,00\", \"trecho\": \"o contrato era de R$ 1.000,00\", \"pagina\": 7}]}",
        "properties": {
            "fonte": {
                "type": "object",
                "description": "o documento de onde tudo neste lote saiu",
                "properties": {
                    "id": texto("o id da peça, como em juridico.autos"),
                    "descricao": talvez("o que é o documento, com o número do processo, que liga o caso à ficha e ao mapa dele"),
                    "data": talvez("a data escrita no documento, AAAA-MM-DD; se ele não traz, deixe de fora e nunca invente"),
                },
                "required": ["id"],
                "additionalProperties": false
            },
            "pessoas": lista("quem declara ou sabia; use o mesmo id em todo o caso", &["id", "nome"], json!({
                "id": texto("curto, à sua escolha"),
                "nome": texto("como está nos autos"),
                "papel": talvez("autor, ré, testemunha..."),
            })),
            "declaracoes": lista("os fatos: quem disse o quê", &["id", "pessoa_id", "chave", "valor", "trecho"], json!({
                "id": texto("único no caso inteiro"),
                "pessoa_id": texto("o id em pessoas"),
                "chave": texto("uma já cadastrada; a mesma que a outra parte usou para o mesmo ponto"),
                "valor": texto("o que foi dito, com palavras que estão no trecho"),
                "refere_se_a": talvez("o id do evento ou da coisa de que fala; só se contradizem declarações com o mesmo id aqui, ou todas sem ele"),
                "trecho": texto("cópia literal do documento"),
                "pagina": {"type": ["integer", "null"], "minimum": 0, "description": "a página dos autos"},
            })),
            "eventos": lista("reuniões, entregas, acidentes...", &["id", "descricao"], json!({
                "id": texto("único no caso inteiro"),
                "descricao": texto("o que aconteceu"),
                "data": talvez("AAAA-MM-DD, só se estiver nos autos"),
            })),
            "participacoes": lista("quem esteve em cada evento", &["pessoa_id", "evento_id"], json!({
                "pessoa_id": texto("o id em pessoas"),
                "evento_id": texto("o id em eventos"),
            })),
            "sabia_de": lista("quem sabia de uma declaração", &["pessoa_id", "declaracao_id", "desde", "trecho"], json!({
                "pessoa_id": texto("o id em pessoas"),
                "declaracao_id": texto("o id em declaracoes"),
                "desde": texto("AAAA-MM-DD, como está nos autos; sem essa data, não registre em sabia_de"),
                "trecho": texto("cópia literal que mostra isso e traz o nome da pessoa"),
            })),
            "conclusoes": lista("o que você conclui das declarações; se uma delas for corrigida depois, a conclusão é marcada para rever; lista vazia quando não há", &["id", "texto", "apoios"], json!({
                "id": texto("único no caso inteiro"),
                "texto": texto("a conclusão, numa frase"),
                "apoios": {"type": "array", "items": {"type": "string"}, "description": "os ids das declarações que a sustentam, deste lote ou já gravadas"},
            })),
        },
        "required": ["fonte", "pessoas", "declaracoes", "conclusoes"],
        "additionalProperties": false
    });
    // 300: no llama.cpp, campo opcional fora da ordem não pode mais ser escrito. Por isso são
    // pedidos ao modelo; com o padrão, o lote sem eles continua aceito.
    for campo in ["pessoas", "declaracoes", "conclusoes"] {
        esquema["properties"][campo]["default"] = json!([]);
    }
    esquema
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
 "Caso como grafo num banco do espaço de trabalho. Fluxo: cadastrar as chaves (ação chave; um ponto em disputa é uma chave só, usada para todas as partes), ingerir cada documento com o trecho literal (ação ingerir, um lote por documento), consultar as contradições (ação consultar; com a chave, mostra também quem disse o quê) e saber quem sabia (ação quem_sabia).",
json!({
 "type": "object",
"properties": {
  "banco": {"type": "string", "description": "nome do banco no espaço de trabalho (padrão: caso.db)"},
  "acao": {"type": "string", "enum": ["chave", "ingerir", "consultar", "quem_sabia"]},
  "chave": {"type": "string", "description": "o ponto de que as partes falam, sem tomar lado, em minúsculas, números e _. A contradição só aparece entre declarações da mesma chave: use valor_recebido para as duas partes, e não recebimento_integral para uma e recebimento_parcial para a outra"},
 "descricao": {"type": "string", "description": "com a ação chave: o que ela quer dizer"},
 "declaracao": {"type": "string", "description": "com a ação quem_sabia: o id da declaração"},
  "lote": esquema_do_lote()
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
                let todas = grafo.chaves().map_err(erro)?;
                let todas: Vec<String> = todas.iter().map(|(c, d)| format!("{c} ({d})")).collect();
                Ok(Saida::texto(format!(
                    "chave {chave} cadastrada. Chaves do caso: {}",
                    todas.join("; ")
                )))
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
                if lote.fonte.data().is_empty() {
                    texto = format!("O lote da fonte {} veio sem data.\n{texto}", lote.fonte.id);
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
