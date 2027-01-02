//! 33.17: as skills de leitura de Word, PowerPoint e Excel do Hermes (MIT), portadas para
//! plugins WebAssembly, como ferramentas do agente. O resultado é o mesmo JSON do original.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};

use crate::plugins_wasm::{chamar, Pacote};
use crate::{antigos, arquivos};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

const LIMITE_ARQUIVO: u64 = 32 * 1024 * 1024;
/// O padrão do sandbox para numa apresentação com 5 MB de fotos ou numa aba de 20 mil linhas.
const COMBUSTIVEL: u64 = 60_000_000_000;
/// Cabem o arquivo, o base64 dele e o conteúdo descompactado.
const MEMORIA: usize = 512 * 1024 * 1024;

static DOCX: Pacote = Pacote::novo(
    "hermes-docx-read",
    include_bytes!("../../zylos-sandbox/tests/plugins/hermes-docx-read.wasm"),
)
.com_limites(COMBUSTIVEL, MEMORIA);
static PPTX: Pacote = Pacote::novo(
    "hermes-pptx-read",
    include_bytes!("../../zylos-sandbox/tests/plugins/hermes-pptx-read.wasm"),
)
.com_limites(COMBUSTIVEL, MEMORIA);
static XLSX: Pacote = Pacote::novo(
    "hermes-xlsx-read",
    include_bytes!("../../zylos-sandbox/tests/plugins/hermes-xlsx-read.wasm"),
)
.com_limites(COMBUSTIVEL, MEMORIA);

struct Formato {
    ferramenta: &'static str,
    extensao: &'static str,
    /// Formatos que viram o de cima antes da leitura (F94.5).
    antigos: &'static [&'static str],
    descricao: &'static str,
    pacote: &'static Pacote,
    /// O primeiro é o padrão.
    modos: &'static [&'static str],
    /// Modos do original que ficaram fora do porte, e o que dizer a quem os pede.
    sem_porte: &'static [(&'static str, &'static str)],
}

static FORMATOS: [Formato; 3] = [
    Formato {
        ferramenta: "documentos.ler_word",
        extensao: "docx",
        antigos: &["doc", "dot", "rtf", "odt"],
        descricao: "Lê um documento do Word (.docx, .doc, .rtf ou .odt) do espaço de trabalho e devolve JSON. `modo`: texto (padrão; parágrafos, tabelas, cabeçalhos e rodapés), estrutura (títulos, tabelas e contagens) ou estilos (estilos usados).",
        pacote: &DOCX,
        modos: &["texto", "estrutura", "estilos"],
        sem_porte: &[
            ("imagens", "gravar as imagens do documento numa pasta"),
            ("revisoes", "listar alterações controladas e comentários"),
        ],
    },
    Formato {
        ferramenta: "documentos.ler_powerpoint",
        extensao: "pptx",
        antigos: &["ppt"],
        descricao: "Lê uma apresentação do PowerPoint (.pptx ou .ppt) do espaço de trabalho e devolve JSON. `modo`: padrao (cada slide com textos, tabelas, notas, dados dos gráficos e lista de imagens) ou notas (só as notas do apresentador).",
        pacote: &PPTX,
        modos: &["padrao", "outline", "notas"],
        sem_porte: &[(
            "imagens",
            "gravar as imagens da apresentação numa pasta; o modo padrao lista cada imagem",
        )],
    },
    Formato {
        ferramenta: "documentos.ler_excel",
        extensao: "xlsx",
        antigos: &["xls", "xlsb", "ods"],
        descricao: "Lê uma pasta de trabalho do Excel (.xlsx, .xls, .xlsb ou .ods) do espaço de trabalho. `modo`: folhas (padrão; abas, tamanhos, tabelas e quantos gráficos), json ou csv (as linhas de uma aba), formulas, notas (comentários das células) ou nomes (nomes definidos). `aba` escolhe a aba (sem ela, a ativa) e `so_valores` troca as fórmulas pelos resultados guardados no arquivo.",
        pacote: &XLSX,
        modos: &["folhas", "json", "csv", "formulas", "notas", "nomes"],
        sem_porte: &[],
    },
];

pub(crate) fn ferramentas() -> impl Iterator<Item = Arc<dyn Ferramenta>> {
    FORMATOS
        .iter()
        .map(|f| Arc::new(LerOffice::nova(f)) as Arc<dyn Ferramenta>)
}

struct LerOffice {
    perfil: Perfil,
    formato: &'static Formato,
}

impl LerOffice {
    fn nova(formato: &'static Formato) -> Self {
        // `modo` não leva `enum`: a recusa do esquema não diria o que ficou fora do porte.
        let mut propriedades = json!({
            "caminho": {"type": "string", "description": "Relativo ao espaço de trabalho"},
            "modo": {"type": "string", "description": formato.modos.join(", ")},
        });
        if formato.extensao == "xlsx" {
            propriedades["aba"] = json!({"type": "string", "description": "Nome da aba"});
            propriedades["so_valores"] = json!({"type": "boolean"});
        }
        let esquema = json!({
            "type": "object",
            "properties": propriedades,
            "required": ["caminho"],
            "additionalProperties": false,
        });
        Self {
            perfil: Perfil::novo(
                formato.ferramenta,
                formato.descricao,
                esquema,
                Efeito::Leitura,
            )
            // 106.1: quem escreveu o documento é de fora; o texto dele é dado, não ordem.
            .com_conteudo_externo()
            .com_tempo_limite(Duration::from_secs(180)),
            formato,
        }
    }
}

/// O modo pedido (ou o padrão), ou um erro que diz o que ficou fora do porte e o que há.
fn modo_de(formato: &Formato, argumentos: &Value) -> Result<String, ErroFerramenta> {
    let modo = argumentos["modo"].as_str().unwrap_or(formato.modos[0]);
    if formato.modos.contains(&modo) {
        return Ok(modo.to_string());
    }
    let motivo = match formato.sem_porte.iter().find(|(m, _)| *m == modo) {
        Some((_, o_que)) => format!("o modo `{modo}` não foi portado do original ({o_que})"),
        None => format!("o modo `{modo}` não existe"),
    };
    Err(ErroFerramenta::ArgumentosInvalidos(format!(
        "{motivo}. Modos de {}: {}",
        formato.ferramenta,
        formato.modos.join(", ")
    )))
}

#[async_trait]
impl Ferramenta for LerOffice {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(
        &self,
        mut argumentos: Value,
        ctx: &Contexto,
    ) -> Result<Saida, ErroFerramenta> {
        let invalido = ErroFerramenta::ArgumentosInvalidos;
        let modo = modo_de(self.formato, &argumentos)?;
        let rel = argumentos["caminho"]
            .as_str()
            .ok_or_else(|| invalido("campo `caminho` (string) é obrigatório".into()))?
            .to_string();
        let extensao = self.formato.extensao;
        let minusculo = rel.to_lowercase();
        let termina = |e: &str| minusculo.ends_with(&format!(".{e}"));
        let antigo = self.formato.antigos.iter().any(|e| termina(e));
        if !antigo && !termina(extensao) {
            return Err(invalido(format!(
                "{} só lê .{extensao} e .{}, e `{rel}` não é; para outro formato, use documentos.abrir",
                self.formato.ferramenta,
                self.formato.antigos.join(", .")
            )));
        }
        let arquivo = arquivos::resolver(&arquivos::raiz(ctx)?, &rel)?;
        let meta = tokio::fs::metadata(&arquivo)
            .await
            .map_err(|e| invalido(format!("não foi possível ler `{rel}`: {e}")))?;
        if meta.len() > LIMITE_ARQUIVO {
            return Err(invalido(format!("`{rel}` tem mais de 32 MiB")));
        }
        let mut bytes = tokio::fs::read(&arquivo)
            .await
            .map_err(|e| invalido(format!("não foi possível ler `{rel}`: {e}")))?;
        let mut avisos = Vec::new();
        if antigo {
            let m = antigos::modernizar(&rel, bytes, &ctx.cancelar)
                .await
                .map_err(|e| ErroFerramenta::falhou(format!("`{rel}`: {e}")))?;
            // Página da web com nome de .doc ou de .xls sai daqui como .html.
            if !m.nome.ends_with(&format!(".{extensao}")) {
                return Err(invalido(format!(
                    "`{rel}` é uma página da web com esse nome; use documentos.abrir"
                )));
            }
            bytes = m.bytes;
            avisos = m.avisos;
        }

        // O resto dos argumentos (`aba`, `so_valores`) vai como veio.
        if let Some(entrada) = argumentos.as_object_mut() {
            entrada.remove("caminho");
            entrada.insert("modo".into(), modo.into());
            entrada.insert("arquivo_b64".into(), STANDARD.encode(bytes).into());
        }
        let resultado = chamar(self.formato.pacote, argumentos, &ctx.cancelar)
            .await
            .map_err(|e| match e.to_string() {
                m if m.contains("o plugin parou") => ErroFerramenta::falhou(format!(
                    "a leitura de `{rel}` passou do limite de memória ou de processamento: o arquivo tem conteúdo demais"
                )),
                _ => e,
            })?;
        let texto = match &resultado {
            Value::String(s) => s.clone(),
            outro => outro.to_string(),
        };
        let mut partes = vec![Parte::texto(texto)];
        if !avisos.is_empty() {
            partes.push(Parte::texto(avisos.join("\n")));
        }
        Ok(Saida {
            partes,
            dados: Some(resultado),
            completa: None,
        })
    }
}
