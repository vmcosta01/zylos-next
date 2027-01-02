//! `documentos.importar` e `documentos.buscar`: o agente indexa arquivos do espaço de
//! trabalho (texto, PDF, Office novo e antigo, Photoshop, InDesign) e busca neles por palavras e significado.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_rag::contexto::{self, FRACAO_PADRAO};
use zylos_rag::Indice;

use crate::fora_do_laco::{conferir, fora_do_laco};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Coleção quando o agente não diz qual.
pub const COLECAO_PADRAO: &str = "documentos";
const MAX_ARQUIVO: u64 = 30 * 1024 * 1024;

fn colecao_de(a: &Value) -> String {
    a.get("colecao")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(COLECAO_PADRAO)
        .to_string()
}

/// O que a importação de um arquivo deixou.
struct Importacao {
    pedacos: usize,
    novo: bool,
    /// Alterações marcadas, comentários e texto oculto de um arquivo do Word (F83.1).
    avisos: Vec<String>,
}

type Importado = Arc<Result<Importacao, String>>;

struct Importar {
    perfil: Perfil,
    indice: Arc<Indice>,
    /// O mesmo arquivo pedido duas vezes ao mesmo tempo é lido e indexado uma vez (F62.7).
    /// A chave é o caminho inteiro: o mesmo nome em outra pasta de trabalho é outro arquivo.
    em_voo: crate::em_voo::EmVoo<(String, std::path::PathBuf), Importado>,
}

#[async_trait]
impl Ferramenta for Importar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        // Raiz canônica: no Windows a pasta temporária pode vir com nome curto (RUNNER~1).
        let raiz = crate::arquivos::raiz(ctx)?;
        let caminho = a["caminho"].as_str().unwrap_or_default();
        let alvo = crate::arquivos::resolver(&raiz, caminho)?;
        let meta = std::fs::metadata(&alvo)
            .map_err(|e| ErroFerramenta::falhou(format!("{caminho}: {e}")))?;
        let arquivos: Vec<std::path::PathBuf> = if meta.is_dir() {
            fora_do_laco(&ctx.cancelar, move |cancelar| {
                let v = walkdir::WalkDir::new(&alvo)
                    .max_depth(6)
                    .into_iter()
                    .take_while(|_| !cancelar.is_cancelled())
                    .flatten()
                    .filter(|e| e.file_type().is_file())
                    .map(|e| e.into_path())
                    .filter(|p| {
                        let n = p.to_string_lossy().to_ascii_lowercase();
                        [
                            ".md", ".txt", ".html", ".htm", ".docx", ".pdf", ".rst", ".csv",
                            ".tsv", ".xlsx", ".xlsm", ".pptx",
                        ]
                        .iter()
                        .any(|x| n.ends_with(x))
                            || antigo(&n)
                    })
                    .take(500)
                    .collect();
                conferir(cancelar)?;
                Ok(v)
            })
            .await?
        } else {
            vec![alvo]
        };
        let col = colecao_de(&a);
        let mut feitos = Vec::new();
        let mut erros = Vec::new();
        let mut avisos = Vec::new();
        for p in arquivos {
            if ctx.cancelar.is_cancelled() {
                break;
            }
            let rel = p
                .strip_prefix(&raiz)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            let tam = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            if tam > MAX_ARQUIVO {
                erros.push(format!("{rel}: grande demais"));
                continue;
            }
            let importado = self
                .em_voo
                .obter((col.clone(), p.clone()), || async {
                    let (nome, arquivo) = (rel.clone(), p.clone());
                    let olhos = self.indice.receita().olhos.as_deref();
                    let lido = match tokio::fs::read(&arquivo).await {
                        Ok(b) => ler(&nome, b, olhos, &ctx.cancelar).await,
                        Err(e) => Err(e.to_string()),
                    };
                    Arc::new(match lido {
                        Ok((t, mut avisos)) => self
                            .indice
                            .adicionar(&col, &rel, "arquivo", &t)
                            .await
                            .map(|d| Importacao {
                                pedacos: d.pedacos,
                                novo: d.novo,
                                avisos: {
                                    avisos.extend(zylos_rag::formatos::avisos(&t));
                                    avisos
                                },
                            })
                            .map_err(|e| e.to_string()),
                        Err(e) => Err(e),
                    })
                })
                .await;
            match importado.as_ref() {
                Ok(i) => {
                    feitos.push(json!({"nome": rel, "pedacos": i.pedacos, "novo": i.novo}));
                    avisos.extend(i.avisos.iter().map(|a| format!("{rel}: {a}")));
                }
                Err(e) => erros.push(format!("{rel}: {e}")),
            }
        }
        let mut t = format!(
            "{} documento(s) na coleção {col}: {}.",
            feitos.len(),
            feitos
                .iter()
                .map(|d| format!(
                    "{} ({} pedaços)",
                    d["nome"].as_str().unwrap_or(""),
                    d["pedacos"]
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if !erros.is_empty() {
            t.push_str(&format!("\nNão deu: {}", erros.join("; ")));
        }
        for aviso in &avisos {
            t.push('\n');
            t.push_str(aviso);
        }
        if feitos.is_empty() && !erros.is_empty() {
            return Err(ErroFerramenta::falhou(t));
        }
        Ok(
            Saida::texto(t)
                .com_dados(json!({"colecao": col, "documentos": feitos, "erros": erros})),
        )
    }
}

/// O texto do documento, também de formato antigo do Office, e o que a conversão deixou de fora.
#[cfg(feature = "codigo")]
pub async fn ler(
    nome: &str,
    bytes: Vec<u8>,
    olhos: Option<&dyn zylos_rag::descrever::Enxergar>,
    cancelar: &tokio_util::sync::CancellationToken,
) -> Result<(String, Vec<String>), String> {
    let m = crate::antigos::modernizar(nome, bytes, cancelar).await?;
    let texto = zylos_rag::formatos::ler_documento(&m.nome, m.bytes, olhos).await?;
    Ok((texto, m.avisos))
}

#[cfg(not(feature = "codigo"))]
pub async fn ler(
    nome: &str,
    bytes: Vec<u8>,
    olhos: Option<&dyn zylos_rag::descrever::Enxergar>,
    _: &tokio_util::sync::CancellationToken,
) -> Result<(String, Vec<String>), String> {
    let texto = zylos_rag::formatos::ler_documento(nome, bytes, olhos).await?;
    Ok((texto, Vec::new()))
}

/// Se o nome, em minúsculas, é de um formato que [`ler`] converte.
#[cfg(feature = "codigo")]
fn antigo(nome: &str) -> bool {
    nome.rsplit_once('.')
        .is_some_and(|(_, e)| crate::antigos::converte(e))
}

#[cfg(not(feature = "codigo"))]
fn antigo(_: &str) -> bool {
    false
}

struct Buscar {
    perfil: Perfil,
    indice: Arc<Indice>,
}

#[async_trait]
impl Ferramenta for Buscar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let consulta = a["consulta"].as_str().unwrap_or_default();
        let limite = a.get("limite").and_then(Value::as_u64).unwrap_or(5) as usize;
        let pedida = a
            .get("colecao")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        // Sem coleção, busca em todas as que têm documentos: o modelo não precisa
        // adivinhar o nome (antes caía na "documentos", vazia, e repetia a busca).
        let colecoes: Vec<String> = match pedida {
            Some(c) => vec![c.to_string()],
            None => self
                .indice
                .colecoes()
                .map_err(ErroFerramenta::falhou)?
                .into_iter()
                .filter(|c| c.pedacos > 0)
                .map(|c| c.nome)
                .collect(),
        };
        let mut com_colecao: Vec<(String, zylos_rag::Achado)> = Vec::new();
        for c in &colecoes {
            for x in self
                .indice
                .buscar(c, consulta, limite)
                .await
                .map_err(ErroFerramenta::falhou)?
            {
                com_colecao.push((c.clone(), x));
            }
        }
        com_colecao.sort_by(|a, b| b.1.nota.total_cmp(&a.1.nota));
        com_colecao.truncate(limite.max(1));
        let col = pedida.map_or_else(|| colecoes.join(", "), str::to_string);
        if com_colecao.is_empty() {
            let msg = match (pedida, colecoes.is_empty()) {
                (_, true) => "Nenhum documento indexado ainda.".to_string(),
                (Some(c), _) => format!("Nada encontrado na coleção {c}."),
                (None, _) => format!("Nada encontrado nas coleções {col}."),
            };
            return Ok(
                Saida::texto(msg).com_dados(json!({"itens": [], "fontes": [], "marcas": true}))
            );
        }
        let (cols_dos_achados, achados): (Vec<String>, Vec<zylos_rag::Achado>) =
            com_colecao.into_iter().unzip();
        let fracao = match a.get("enxugar").and_then(Value::as_bool) {
            Some(false) => None,
            Some(true) => Some(contexto::fracao_do_ambiente(&ambiente).unwrap_or(FRACAO_PADRAO)),
            None => contexto::fracao_do_ambiente(&ambiente),
        };
        let enviado = contexto::para_o_modelo(
            consulta,
            &achados,
            contexto::MAX_ENVIADO,
            fracao,
            self.indice.juiz(),
        )
        .await;
        // Só as fontes que entraram no texto; o trecho vai inteiro, para a conferência dos números.
        let fontes: Vec<Value> = enviado
            .entraram
            .iter()
            .map(|&i| {
                let x = &achados[i];
                let mut fonte = json!({
                    "colecao": cols_dos_achados[i],
                    "documento": x.documento,
                    "secao": x.secao,
                    "pagina": x.pagina,
                    "onde": contexto::onde(x),
                    "marca": contexto::marca_do_achado(x),
                    "trecho": x.texto,
                });
                if !x.modalidade.e_texto() {
                    fonte["modalidade"] = json!(x.modalidade);
                }
                fonte
            })
            .collect();
        let mut dados = json!({"colecao": col, "itens": achados, "fontes": fontes, "marcas": true});
        if let Some(f) = enviado.fator {
            dados["ficou"] = json!(f);
        }
        Ok(Saida::texto(enviado.texto).com_dados(dados))
    }
}

fn ambiente(nome: &str) -> Option<String> {
    std::env::var(nome).ok()
}

pub fn ferramentas(indice: Arc<Indice>) -> Vec<Arc<dyn Ferramenta>> {
    let mut v: Vec<Arc<dyn Ferramenta>> = vec![
        Arc::new(Importar {
            perfil: Perfil::novo(
                "documentos.importar",
                "Indexa um arquivo ou uma pasta do espaço de trabalho (Markdown, texto, HTML, PDF, Office novo e antigo, OpenDocument, Photoshop, InDesign) para buscar depois com documentos.buscar.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string", "description": "Arquivo ou pasta, relativo ao espaço de trabalho"},
                        "colecao": {"type": "string", "maxLength": 100}
                    },
                    "required": ["caminho"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_tempo_limite(std::time::Duration::from_secs(600)),
            indice: indice.clone(),
            em_voo: Default::default(),
        }),
        Arc::new(Buscar {
            perfil: Perfil::novo(
                "documentos.buscar",
                "Busca nos documentos indexados (por palavras e por significado) e devolve os trechos mais relevantes, com o documento e a seção de cada um. Sem `colecao`, busca em todas. Cada trecho vem com uma marca (`[c-1a2b3c]`): ponha a marca no fim de cada frase que saiu dele, nunca invente marca. Se nenhum trecho responde, diga que não achou.",
                json!({
                    "type": "object",
                    "properties": {
                        "consulta": {"type": "string", "minLength": 1, "maxLength": 1000},
                        "colecao": {"type": "string", "maxLength": 100},
                        "limite": {"type": "integer", "minimum": 1, "maximum": 20},
                        "enxugar": {"type": "boolean", "description": "Só as frases que respondem à consulta, em vez do trecho inteiro. Padrão: não."}
                    },
                    "required": ["consulta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            // 106.1: quem escreveu o documento é de fora; o texto dele é dado, não ordem.
            .com_conteudo_externo(),
            indice,
        }),
    ];
    // 68.15: o documento inteiro, em partes, sem passar pelo índice.
    v.extend(crate::documento_inteiro::ferramentas());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn importa_pasta_e_busca() {
        let d = tempfile::tempdir().unwrap();
        let w = d.path().join("w");
        std::fs::create_dir_all(w.join("manual")).unwrap();
        std::fs::write(
            w.join("manual/ferias.md"),
            "# Férias\n\nCada pessoa tem 30 dias de férias por ano.",
        )
        .unwrap();
        std::fs::write(
            w.join("manual/reembolso.html"),
            "<h1>Reembolso</h1><p>Despesas de viagem são reembolsadas em até 10 dias.</p>",
        )
        .unwrap();
        std::fs::write(w.join("manual/foto.png"), [0u8, 1, 2]).unwrap();
        let ind = Arc::new(Indice::em_memoria(Arc::new(zylos_rag::Hash::default())).unwrap());
        let fs = ferramentas(ind);
        let ctx = Contexto {
            pasta_trabalho: Some(w.clone()),
            ..Default::default()
        };
        let s = fs[0]
            .executar(json!({"caminho": "manual"}), &ctx)
            .await
            .unwrap();
        assert_eq!(
            s.dados.as_ref().unwrap()["documentos"]
                .as_array()
                .unwrap()
                .len(),
            2,
            "{s:?}"
        );
        let s = fs[1]
            .executar(
                json!({"consulta": "quantos dias de férias", "limite": 1}),
                &ctx,
            )
            .await
            .unwrap();
        let itens = s.dados.as_ref().unwrap()["itens"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(itens[0]["documento"], "manual/ferias.md");
        // A fonte para o chat citar: documento, seção e o trecho.
        let fonte = &s.dados.as_ref().unwrap()["fontes"][0];
        assert_eq!(fonte["documento"], "manual/ferias.md");
        assert_eq!(fonte["secao"], "Férias");
        assert!(fonte["trecho"].as_str().unwrap().contains("30 dias"));
        // A marca da fonte é a que o modelo leu, para a resposta citar.
        assert_eq!(s.dados.as_ref().unwrap()["marcas"], true);
        let marca = format!("[{}] manual/ferias.md", fonte["marca"].as_str().unwrap());
        assert!(format!("{:?}", s.partes).contains(&marca), "{s:?}");
        assert!(fs[0]
            .executar(json!({"caminho": "../fora"}), &ctx)
            .await
            .is_err());
    }

    /// 34.7: a fonte diz que a resposta está numa figura ou tabela, e onde. Dois arquivos com a
    /// mesma figura ficam cada um com a sua.
    #[tokio::test]
    async fn figura_e_tabela_sao_citadas_na_resposta() {
        let d = tempfile::tempdir().unwrap();
        let laudo = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../evals/rag-figuras/documentos/laudo-engenharia.docx"
        );
        for nome in ["laudo.docx", "copia.docx"] {
            std::fs::copy(laudo, d.path().join(nome)).unwrap();
        }
        let ind = Arc::new(Indice::em_memoria(Arc::new(zylos_rag::Hash::default())).unwrap());
        let fs = ferramentas(ind);
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().to_path_buf()),
            ..Default::default()
        };
        fs[0].executar(json!({"caminho": "."}), &ctx).await.unwrap();
        for (consulta, modalidade, secao, comeco) in [
            (
                "figura com a distribuição de manchas de umidade por pavimento",
                "figura",
                "6. Cobertura e impermeabilização",
                "[Figura] Figura 3: Distribuição de manchas",
            ),
            (
                "tabela com o estado dos circuitos elétricos das áreas comuns",
                "tabela",
                "4. Instalações elétricas",
                "[Tabela] Tabela 3: Estado dos circuitos",
            ),
        ] {
            let s = fs[1]
                .executar(json!({"consulta": consulta, "limite": 2}), &ctx)
                .await
                .unwrap();
            let fontes = s.dados.as_ref().unwrap()["fontes"].as_array().unwrap();
            let mut de: Vec<&str> = Vec::new();
            for f in fontes {
                assert_eq!(f["modalidade"], modalidade, "{f}");
                assert_eq!(f["secao"], secao);
                assert!(f["trecho"].as_str().unwrap().starts_with(comeco), "{f}");
                de.push(f["documento"].as_str().unwrap());
            }
            de.sort_unstable();
            assert_eq!(de, ["copia.docx", "laudo.docx"]);
        }
    }

    /// F39.27: a pedido, só a frase que responde vai ao modelo; a citação guarda o trecho todo.
    #[tokio::test]
    async fn enxugar_encolhe_o_texto_e_guarda_o_trecho_inteiro() {
        let ind = Arc::new(Indice::em_memoria(Arc::new(zylos_rag::Hash::default())).unwrap());
        let resposta = "Cada pessoa tem 30 dias de férias por ano.";
        let resto = "O refeitório abre cedo. A portaria fica no térreo. O estacionamento é pago. As salas têm projetor.";
        ind.adicionar("c", "manual.md", "", &format!("{resto} {resposta} {resto}"))
            .await
            .unwrap();
        let s = ferramentas(ind)[1]
            .executar(
                json!({"consulta": "quantos dias de férias por ano", "enxugar": true}),
                &Contexto::default(),
            )
            .await
            .unwrap();
        let dados = s.dados.as_ref().unwrap();
        assert!(format!("{:?}", s.partes).contains(resposta), "{s:?}");
        assert!(dados["ficou"].as_f64().unwrap() < 0.6, "{dados}");
        let inteiro = dados["itens"][0]["texto"].as_str().unwrap();
        assert!(inteiro.contains("projetor") && inteiro.contains("refeitório"));
    }

    /// Embeddings lentos que contam quantos trechos viraram vetor.
    struct Contados(std::sync::atomic::AtomicUsize);

    #[async_trait]
    impl zylos_rag::Embeddings for Contados {
        fn nome(&self) -> String {
            "contados".into()
        }
        async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
            tokio::time::sleep(std::time::Duration::from_millis(30)).await;
            self.0
                .fetch_add(textos.len(), std::sync::atomic::Ordering::SeqCst);
            Ok(textos
                .iter()
                .map(|t| zylos_rag::Hash::default().vetor(t))
                .collect())
        }
    }

    #[tokio::test]
    async fn o_mesmo_arquivo_ao_mesmo_tempo_entra_uma_vez() {
        let d = tempfile::tempdir().unwrap();
        let w = d.path().join("w");
        std::fs::create_dir_all(&w).unwrap();
        let texto: String = (0..20)
            .map(|i| format!("## Seção {i}\n\nParágrafo {i} do manual.\n\n"))
            .collect();
        std::fs::write(w.join("manual.md"), texto).unwrap();
        let emb = Arc::new(Contados(Default::default()));
        let ind = Arc::new(Indice::em_memoria(emb.clone()).unwrap());
        let fs = ferramentas(ind.clone());
        let ctx = Contexto {
            pasta_trabalho: Some(w.clone()),
            ..Default::default()
        };
        let a = json!({"caminho": "manual.md"});
        let (x, y) = tokio::join!(fs[0].executar(a.clone(), &ctx), fs[0].executar(a, &ctx));
        let doc = |s: &Saida| s.dados.as_ref().unwrap()["documentos"][0].clone();
        let (x, y) = (doc(&x.unwrap()), doc(&y.unwrap()));
        // Os dois pedidos recebem a mesma importação: o arquivo virou vetor uma vez só.
        assert_eq!(x, y);
        assert_eq!(x["novo"], true);
        let pedacos = x["pedacos"].as_u64().unwrap() as usize;
        assert_eq!(emb.0.load(std::sync::atomic::Ordering::SeqCst), pedacos);
        assert_eq!(ind.documentos(COLECAO_PADRAO).unwrap().len(), 1);
    }

    fn texto_de(s: &Saida) -> String {
        s.partes
            .iter()
            .filter_map(|p| match p {
                zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect()
    }

    #[tokio::test]
    async fn sem_colecao_busca_em_todas() {
        let ind = Arc::new(Indice::em_memoria(Arc::new(zylos_rag::Hash::default())).unwrap());
        let ctx = Contexto::default();
        let fs = ferramentas(ind.clone());
        let vazio = fs[1]
            .executar(json!({"consulta": "garantia"}), &ctx)
            .await
            .unwrap();
        assert_eq!(texto_de(&vazio), "Nenhum documento indexado ainda.");
        ind.adicionar(
            "manual",
            "garantia.md",
            "garantia.md",
            "# Garantia\n\nGarantia de 18 meses.",
        )
        .await
        .unwrap();
        ind.adicionar(
            "rh",
            "ferias.md",
            "ferias.md",
            "# Férias\n\n30 dias de férias por ano.",
        )
        .await
        .unwrap();
        let s = fs[1]
            .executar(
                json!({"consulta": "quanto tempo de garantia", "limite": 1}),
                &ctx,
            )
            .await
            .unwrap();
        let d = s.dados.as_ref().unwrap();
        assert_eq!(d["itens"][0]["documento"], "garantia.md", "{s:?}");
        assert_eq!(d["fontes"][0]["colecao"], "manual");
        // Com a coleção pedida, só ela.
        let s = fs[1]
            .executar(
                json!({"consulta": "garantia", "colecao": "documentos"}),
                &ctx,
            )
            .await
            .unwrap();
        assert_eq!(texto_de(&s), "Nada encontrado na coleção documentos.");
    }
}
