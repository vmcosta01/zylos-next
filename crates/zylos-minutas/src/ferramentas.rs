//! As ferramentas que os bots chamam na conversa: `contrato.ler`, `contrato.comparar`,
//! `contrato.marcar` e `contrato.montar`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use zylos_ferramentas::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::verificar::Acervo;

use crate::revisao::{lado_do_pedido, Revisao, ROTEIRO};
use crate::{montar, proposta, word};

const MAX_ARQUIVO: u64 = 30 * 1024 * 1024;

/// De onde vêm as leis e em nome de quem as marcas são feitas.
#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Pasta do acervo de normas; sem ela, as bases saem com aviso de que não foram conferidas.
    pub acervo: Option<PathBuf>,
    pub autor: String,
}

/// As ferramentas com as opções do ambiente (`ZYLOS_CORPUS_LEIS`, `ZYLOS_AUTOR_MARCAS`).
pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Vec<Arc<dyn Ferramenta>> {
    todas(Opcoes {
        acervo: ambiente("ZYLOS_CORPUS_LEIS").map(PathBuf::from),
        autor: ambiente("ZYLOS_AUTOR_MARCAS").unwrap_or_else(|| "zylos".into()),
    })
}

/// As quatro ferramentas.
pub fn todas(opcoes: Opcoes) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Ler(perfil_ler())),
        Arc::new(Comparar(perfil_comparar())),
        Arc::new(Marcar(perfil_marcar(), opcoes)),
        Arc::new(Montar(perfil_montar())),
    ]
}

struct Ler(Perfil);
struct Comparar(Perfil);
struct Marcar(Perfil, Opcoes);
struct Montar(Perfil);

fn perfil_ler() -> Perfil {
    Perfil::novo(
        "contrato.ler",
        "Lê um contrato em Word (.docx) do espaço de trabalho com tudo o que a tela do Word mostra: \
         o que foi incluído, excluído e movido, por quem e quando, comentários, notas e números das \
         cláusulas. Confere referências, valores por extenso e anexos, e diz como revisar. Use \
         sempre que a pessoa mandar um contrato em Word para ler, resumir ou revisar.",
        json!({
            "type": "object",
            "properties": {
                "arquivo": {"type": "string", "description": "Caminho do .docx no espaço de trabalho."},
                "lado": {"type": "string", "description": "Quem a pessoa defende, se ela disse."}
            },
            "required": ["arquivo"],
            "additionalProperties": false
        }),
        Efeito::Leitura,
    )
}

fn perfil_comparar() -> Perfil {
    Perfil::novo(
        "contrato.comparar",
        "Compara duas versões de um contrato em Word (.docx) e mostra o que mudou, também o que foi \
         mudado sem marca de revisão: valores, prazos, um \"não\" que sumiu, cláusulas movidas. Use \
         sempre que houver duas versões, antes de dizer que estão iguais.",
        json!({
            "type": "object",
            "properties": {
                "antes": {"type": "string", "description": "O .docx mais antigo."},
                "depois": {"type": "string", "description": "O .docx mais novo."}
            },
            "required": ["antes", "depois"],
            "additionalProperties": false
        }),
        Efeito::Leitura,
    )
}

fn perfil_marcar() -> Perfil {
    Perfil::novo(
        "contrato.marcar",
        "Devolve o contrato em Word com as mudanças da revisão marcadas (alterações controladas e \
         comentários), numa cópia marcada e numa limpa, com um relatório. Confere cada base legal e \
         cada trecho antes, e mostra o texto do artigo citado: se ele não trata do problema, a base está \
         errada. O original e as marcas dos outros não mudam. Use depois de \
         contrato.ler, com os pontos que você achou.",
        json!({
            "type": "object",
            "properties": {
                "arquivo": {"type": "string", "description": "O .docx original."},
                "autor": {"type": "string", "description": "Nome que aparece nas marcas (o advogado)."},
                "lado": {"type": "string", "description": "Quem a revisão defende. Se ninguém disse, escolha e explique em premissa."},
                "premissa": {"type": "string", "description": "Por que este lado, se ninguém disse."},
                "resumo": {"type": "string"},
                "clausulas": {
                    "type": "array",
                    "description": "O parecer de cada cláusula numerada do contrato. A que faltar volta como não lida.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "clausula": {"type": "string", "description": "O número."},
                            "efeito": {"type": "string", "enum": ["favorece", "contra", "neutra"]},
                            "nota": {"type": "string", "description": "Até doze palavras."}
                        },
                        "required": ["clausula", "efeito"],
                        "additionalProperties": false
                    }
                },
                "pontos": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": 40,
                    "items": {
                        "type": "object",
                        "properties": {
                            "clausula": {"type": "string"},
                            "trecho": {"type": "string", "description": "Cópia literal, de um parágrafo só, que aparece uma vez no contrato."},
                            "tipo": {"type": "string", "enum": ["ilegal", "abusiva", "contradicao", "falta", "negociar"], "description": "negociar: cláusula válida e comum; não é marcada no Word."},
                            "risco": {"type": "string", "enum": ["alto", "medio", "baixo"]},
                            "problema": {"type": "string"},
                            "base": {"type": "string", "description": "Artigo, súmula ou tema com o nome da lei; vazio sem certeza."},
                            "base_diz": {"type": "string", "description": "O que o artigo diz, com umas dez palavras da própria lei. Sem isso, ou se o artigo não disser isso, a base não entra no contrato."},
                            "acao": {"type": "string", "enum": ["trocar", "incluir", "excluir", "comentar"]},
                            "sugestao": {"type": "string"},
                            "alternativa": {"type": "string"}
                        },
                        "required": ["trecho", "risco", "problema", "acao"],
                        "additionalProperties": false
                    }
                }
            },
            "required": ["arquivo", "lado", "clausulas", "pontos"],
            "additionalProperties": false
        }),
        Efeito::EscritaLocal,
    )
}

fn perfil_montar() -> Perfil {
    let ids: Vec<&str> = proposta::CAMPOS.iter().map(|m| m.id).collect();
    let rotulos: Vec<String> = proposta::CAMPOS
        .iter()
        .map(|m| format!("{}: {}", m.id, m.rotulo))
        .collect();
    Perfil::novo(
        "contrato.montar",
        "Monta em Word a minuta do contrato de prestação de serviços a partir de uma proposta \
         comercial. Cada campo leva a cópia literal do pedaço da proposta que o prova; o que a \
         proposta não diz vira lacuna amarela. Não complete com o costume: se a proposta diz duas \
         coisas para o mesmo campo, mande as duas.",
        json!({
            "type": "object",
            "properties": {
                "proposta": {"type": "string", "description": "O texto inteiro da proposta, sem mudar nada."},
                "campos": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string", "enum": ids, "description": rotulos.join("; ")},
                            "valor": {"type": "string"},
                            "trecho": {"type": "string", "description": "Cópia literal da proposta."}
                        },
                        "required": ["id", "valor", "trecho"],
                        "additionalProperties": false
                    }
                },
                "saida": {"type": "string", "description": "Nome do .docx novo. Padrão: minuta.docx."}
            },
            "required": ["proposta", "campos"],
            "additionalProperties": false
        }),
        Efeito::EscritaLocal,
    )
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.0
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let lido = word::ler(&abrir(ctx, texto(&a, "arquivo"))?).map_err(ErroFerramenta::falhou)?;
        let mut saida = lido.texto;
        if !lido.achados.is_empty() {
            saida.push_str("\n\n## Conferência automática (confira e trate cada um)\n- ");
            saida.push_str(&lido.achados.join("\n- "));
        }
        let lado = lado_do_pedido(a["lado"].as_str());
        saida.push_str(&format!("\n\n## Se for revisar\n{ROTEIRO}{lado}\n"));
        saida.push_str("Mande os pontos para contrato.marcar.");
        Ok(Saida::texto(saida))
    }
}

#[async_trait]
impl Ferramenta for Comparar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let antes = abrir(ctx, texto(&a, "antes"))?;
        let depois = abrir(ctx, texto(&a, "depois"))?;
        word::comparar_versoes(&antes, &depois)
            .map(Saida::texto)
            .map_err(ErroFerramenta::falhou)
    }
}

#[async_trait]
impl Ferramenta for Marcar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let arquivo = texto(&a, "arquivo");
        let original = abrir(ctx, arquivo)?;
        let revisao: Revisao = de_json(json!({
            "lado": texto(&a, "lado"),
            "premissa": texto(&a, "premissa"),
            "resumo": texto(&a, "resumo"),
            "clausulas": a.get("clausulas").cloned().unwrap_or_else(|| json!([])),
            "pontos": a["pontos"].clone(),
        }))?;
        if revisao.lado.trim().is_empty() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "falta o lado: diga em `lado` quem a revisão defende; se ninguém disse, escolha e \
                 explique em `premissa`"
                    .into(),
            ));
        }
        let autor = Some(texto(&a, "autor"))
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(&self.1.autor);
        let acervo = self
            .1
            .acervo
            .as_deref()
            .and_then(|p| Acervo::carregar(p).ok());
        let feito = word::marcar(&original, revisao, acervo.as_ref(), autor)
            .map_err(ErroFerramenta::falhou)?;
        // `abrir` já conferiu a extensão.
        let base = &arquivo[..arquivo.len() - ".docx".len()];
        let mut saidas = vec![("-revisao.md", feito.relatorio.as_bytes())];
        if let Some((marcado, limpo)) = &feito.word {
            saidas.extend([
                ("-marcado.docx", marcado.as_slice()),
                ("-limpo.docx", limpo),
            ]);
        }
        let mut nomes = Vec::new();
        for (fim, bytes) in saidas {
            let nome = format!("{base}{fim}");
            gravar(ctx, &nome, bytes)?;
            nomes.push(nome);
        }
        let aviso = match feito.word {
            Some(_) => "",
            None => "Nenhuma mudança entrou no Word e nenhum .docx foi gravado. ",
        };
        let faltam = if feito.sem_parecer.is_empty() {
            String::new()
        } else {
            format!(
                "Faltou o parecer das cláusulas {}: leia cada uma e chame de novo com a revisão \
                 completa. ",
                feito.sem_parecer.join(", ")
            )
        };
        Ok(Saida::texto(format!(
            "{faltam}{aviso}Gravei {}.\n\n{}",
            nomes.join(", "),
            feito.relatorio
        )))
    }
}

#[async_trait]
impl Ferramenta for Montar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let campos: Vec<proposta::Campo> = de_json(a["campos"].clone())?;
        let conferidos = proposta::conferir(texto(&a, "proposta"), &campos);
        let saida = a["saida"].as_str().unwrap_or("minuta.docx");
        so_docx(saida)?;
        let bytes = zylos_word::novo::de_texto(&montar::minuta(&conferidos))
            .map_err(ErroFerramenta::falhou)?;
        gravar(ctx, saida, &bytes)?;
        Ok(Saida::texto(format!(
            "Gravei {saida}.\n\n{}",
            montar::relatorio(&conferidos)
        )))
    }
}

fn texto<'a>(a: &'a Value, campo: &str) -> &'a str {
    a[campo].as_str().unwrap_or_default()
}

fn de_json<T: DeserializeOwned>(valor: Value) -> Result<T, ErroFerramenta> {
    serde_json::from_value(valor).map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))
}

fn so_docx(nome: &str) -> Result<(), ErroFerramenta> {
    let extensao = Path::new(nome).extension().and_then(|e| e.to_str());
    if extensao.is_some_and(|e| e.eq_ignore_ascii_case("docx")) {
        return Ok(());
    }
    Err(ErroFerramenta::ArgumentosInvalidos(format!(
        "{nome:?} não é .docx. Salve o contrato como .docx (no Word: Salvar como) e tente de novo."
    )))
}

fn abrir(ctx: &Contexto, nome: &str) -> Result<Vec<u8>, ErroFerramenta> {
    so_docx(nome)?;
    let caminho = arquivos::resolver(&arquivos::raiz(ctx)?, nome)?;
    let falhou = |e: std::io::Error| ErroFerramenta::falhou(format!("{nome}: {e}"));
    if std::fs::metadata(&caminho).map_err(falhou)?.len() > MAX_ARQUIVO {
        return Err(ErroFerramenta::falhou(format!("{nome}: passa de 30 MB")));
    }
    std::fs::read(&caminho).map_err(falhou)
}

fn gravar(ctx: &Contexto, nome: &str, bytes: &[u8]) -> Result<(), ErroFerramenta> {
    let caminho = arquivos::resolver(&arquivos::raiz(ctx)?, nome)?;
    std::fs::write(caminho, bytes).map_err(|e| ErroFerramenta::falhou(format!("{nome}: {e}")))
}
