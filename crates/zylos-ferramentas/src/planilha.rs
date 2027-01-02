//! Ferramentas da planilha própria (F47.11): `planilha.criar`, `planilha.ler`,
//! `planilha.escrever`, `planilha.formatar`, `planilha.exportar`, `planilha.desfazer` e
//! `planilha.grafico`.
//!
//! As planilhas ficam em `planilhas/<nome>.xlsx` no espaço de trabalho (o Excel e o Google
//! Sheets abrem direto). Cada chamada que muda a planilha guarda antes a versão anterior, então
//! `planilha.desfazer` tira de uma vez tudo o que uma chamada fez. A leitura devolve só o
//! intervalo pedido, até 2000 células: a planilha inteira nunca vai para o contexto.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_planilha::{Formato, Loja, Planilha};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const PASTA: &str = "planilhas";
const MAX_LER: usize = 2000;
const MAX_ESCREVER: usize = 1000;
const MAX_ARQUIVO: u64 = 50 * 1024 * 1024;

#[derive(Clone, Copy)]
enum Tipo {
    Criar,
    Ler,
    Escrever,
    Formatar,
    Exportar,
    Desfazer,
    Grafico,
}

pub struct FerramentaPlanilha {
    perfil: Perfil,
    tipo: Tipo,
}

fn nome_prop() -> Value {
    json!({"type": "string", "description": "Nome da planilha (vira planilhas/<nome>.xlsx)"})
}

impl FerramentaPlanilha {
    fn nova(tipo: Tipo) -> Self {
        let (nome, desc, props, req, efeito): (&str, &str, Value, Vec<&str>, Efeito) = match tipo {
            Tipo::Criar => (
                "planilha.criar",
                "Cria uma planilha nova (vazia, com as abas pedidas, ou a partir de um .xlsx ou \
                 .csv do espaço de trabalho). Fórmulas usam os nomes em inglês do Excel (SUM, \
                 VLOOKUP, IF).",
                json!({
                    "nome": nome_prop(),
                    "abas": {"type": "array", "items": {"type": "string"}, "maxItems": 50},
                    "de_arquivo": {"type": "string", "description": "Caminho relativo de um .xlsx ou .csv para importar"}
                }),
                vec!["nome"],
                Efeito::EscritaLocal,
            ),
            Tipo::Ler => (
                "planilha.ler",
                "Lê só o intervalo pedido (ex.: Resumo!A1:D20), até 2000 células: valor mostrado \
                 e fórmula de cada célula, mais a lista de abas.",
                json!({"nome": nome_prop(), "intervalo": {"type": "string"}}),
                vec!["nome", "intervalo"],
                Efeito::Leitura,
            ),
            Tipo::Escrever => (
                "planilha.escrever",
                "Escreve valores e fórmulas em lote (até 1000 células por chamada) e recalcula. \
                 Entrada como no teclado: '=...' é fórmula. Uma chamada = uma mudança que \
                 planilha.desfazer tira de uma vez.",
                json!({
                    "nome": nome_prop(),
                    "celulas": {"type": "array", "maxItems": MAX_ESCREVER, "items": {
                        "type": "object",
                        "properties": {"celula": {"type": "string"}, "valor": {"type": "string"}},
                        "required": ["celula", "valor"], "additionalProperties": false
                    }},
                    "novas_abas": {"type": "array", "items": {"type": "string"}, "maxItems": 50}
                }),
                vec!["nome", "celulas"],
                Efeito::EscritaLocal,
            ),
            Tipo::Formatar => (
                "planilha.formatar",
                "Formata um intervalo: numero (moeda = R$, pct, data, numero, inteiro, texto ou \
                 código do Excel), negrito, italico, cor_texto/cor_fundo (#RRGGBB), alinhamento \
                 (left/center/right), quebrar_texto.",
                json!({
                    "nome": nome_prop(),
                    "intervalo": {"type": "string"},
                    "formato": {"type": "object", "properties": {
                        "numero": {"type": "string"}, "negrito": {"type": "boolean"},
                        "italico": {"type": "boolean"}, "cor_texto": {"type": "string"},
                        "cor_fundo": {"type": "string"},
                        "alinhamento": {"type": "string", "enum": ["left", "center", "right"]},
                        "quebrar_texto": {"type": "boolean"}
                    }, "additionalProperties": false}
                }),
                vec!["nome", "intervalo", "formato"],
                Efeito::EscritaLocal,
            ),
            Tipo::Exportar => (
                "planilha.exportar",
                "Exporta para um arquivo do espaço de trabalho: xlsx (a planilha inteira) ou csv \
                 (uma aba, valores mostrados).",
                json!({
                    "nome": nome_prop(),
                    "formato": {"type": "string", "enum": ["xlsx", "csv"]},
                    "aba": {"type": "string", "description": "Para csv; padrão a primeira aba"},
                    "destino": {"type": "string", "description": "Caminho relativo do arquivo"}
                }),
                vec!["nome", "formato", "destino"],
                Efeito::EscritaLocal,
            ),
            Tipo::Grafico => (
                "planilha.grafico",
                "Desenha um gráfico (barras, linhas, pizza ou dispersao) de um intervalo e grava \
                 como SVG no espaço de trabalho. Primeira coluna = rótulos (ou X na dispersão), \
                 demais = séries; primeira linha sem números = nomes das séries.",
                json!({
                    "nome": nome_prop(),
                    "intervalo": {"type": "string"},
                    "tipo": {"type": "string", "enum": ["barras", "linhas", "pizza", "dispersao"]},
                    "titulo": {"type": "string"},
                    "destino": {"type": "string", "description": "Caminho relativo do .svg; padrão planilhas/<nome>-grafico.svg"}
                }),
                vec!["nome", "intervalo", "tipo"],
                Efeito::EscritaLocal,
            ),
            Tipo::Desfazer => (
                "planilha.desfazer",
                "Desfaz a última mudança inteira (uma chamada de escrever/formatar/criar) ou, com \
                 `versao`, volta a uma versão guardada. Sem `versao` e sem `confirmar`, só lista \
                 as versões.",
                json!({
                    "nome": nome_prop(),
                    "versao": {"type": "integer", "minimum": 1},
                    "confirmar": {"type": "boolean"}
                }),
                vec!["nome"],
                Efeito::EscritaLocal,
            ),
        };
        let schema = json!({
            "type": "object", "properties": props, "required": req, "additionalProperties": false
        });
        let mut perfil = Perfil::novo(nome, desc, schema, efeito);
        if matches!(tipo, Tipo::Ler) {
            // 106.1: a planilha pode ter vindo de um arquivo que outra pessoa mandou.
            perfil = perfil.com_conteudo_externo();
        }
        FerramentaPlanilha { perfil, tipo }
    }
}

pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    [
        Tipo::Criar,
        Tipo::Ler,
        Tipo::Escrever,
        Tipo::Formatar,
        Tipo::Exportar,
        Tipo::Desfazer,
        Tipo::Grafico,
    ]
    .into_iter()
    .map(|t| Arc::new(FerramentaPlanilha::nova(t)) as Arc<dyn Ferramenta>)
    .collect()
}

fn invalido(e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(e.to_string())
}

fn falhou(e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
}

fn ler_arquivo(raiz: &std::path::Path, rel: &str) -> Result<Vec<u8>, ErroFerramenta> {
    use std::io::Read;
    let c = crate::arquivos::resolver(raiz, rel)?;
    let mut bytes = Vec::new();
    std::fs::File::open(&c)
        .map_err(invalido)?
        .take(MAX_ARQUIVO + 1)
        .read_to_end(&mut bytes)
        .map_err(invalido)?;
    if bytes.len() as u64 > MAX_ARQUIVO {
        return Err(invalido(format!("{rel} passa de 50 MB")));
    }
    Ok(bytes)
}

/// Uma chamada de planilha por vez no processo: abrir → mudar → guardar não pode se cruzar
/// com outra (a cadeia de versões se perderia).
static TRAVA: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn executar(tipo: Tipo, a: &Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
    let raiz = crate::arquivos::raiz(ctx)?;
    let loja = Loja::nova(raiz.join(PASTA));
    let texto = |k: &str| a[k].as_str().unwrap_or_default().trim().to_string();
    let nome = texto("nome");
    let lista = |k: &str| -> Vec<String> {
        a[k].as_array()
            .map(|v| {
                v.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let abrir = || {
        if !loja.existe(&nome) {
            return Err(invalido(format!(
                "planilha {nome} não existe (use planilha.criar)"
            )));
        }
        loja.abrir(&nome).map_err(falhou)
    };
    let guardar = |p: &Planilha| loja.guardar(&nome, p).map_err(falhou);
    let arquivo = || {
        loja.caminho(&nome).map(|c| {
            c.strip_prefix(&raiz)
                .map(|r| r.display().to_string())
                .unwrap_or_default()
        })
    };

    match tipo {
        Tipo::Criar => {
            if loja.existe(&nome) {
                return Err(invalido(format!("planilha {nome} já existe")));
            }
            let origem = texto("de_arquivo");
            let ext = origem.to_lowercase();
            if !origem.is_empty() && !ext.ends_with(".xlsx") && !ext.ends_with(".csv") {
                return Err(invalido("de_arquivo tem que ser .xlsx ou .csv"));
            }
            let mut p = if ext.ends_with(".xlsx") {
                Planilha::de_xlsx(&ler_arquivo(&raiz, &origem)?, &nome).map_err(invalido)?
            } else {
                Planilha::nova(&nome).map_err(invalido)?
            };
            if ext.ends_with(".csv") {
                let bytes = ler_arquivo(&raiz, &origem)?;
                let t = String::from_utf8(bytes).map_err(|_| invalido("CSV não está em UTF-8"))?;
                p.importar_csv("Dados", &t).map_err(invalido)?;
            }
            for aba in lista("abas") {
                p.nova_aba(&aba).map_err(invalido)?;
            }
            guardar(&p)?;
            let c = arquivo().map_err(invalido)?;
            Ok(Saida::texto(format!(
                "Planilha criada em {c}. Abas: {}.",
                p.abas().join(", ")
            ))
            .com_dados(json!({"arquivo": c, "abas": p.abas()})))
        }
        Tipo::Ler => {
            let p = abrir()?;
            let g = p.ler(&texto("intervalo"), MAX_LER).map_err(invalido)?;
            Ok(Saida::texto(
                serde_json::to_string(&json!({"abas": p.abas(), "grade": g})).unwrap_or_default(),
            ))
        }
        Tipo::Escrever => {
            let mut p = abrir()?;
            for aba in lista("novas_abas") {
                p.nova_aba(&aba).map_err(invalido)?;
            }
            let celulas = a["celulas"].as_array().cloned().unwrap_or_default();
            if celulas.len() > MAX_ESCREVER {
                return Err(invalido(format!(
                    "no máximo {MAX_ESCREVER} células por chamada"
                )));
            }
            let pares: Vec<(String, String)> = celulas
                .iter()
                .map(|c| {
                    let s = |k: &str| c[k].as_str().unwrap_or_default().to_string();
                    (s("celula"), s("valor"))
                })
                .collect();
            if pares.is_empty() {
                return Err(invalido("nenhuma célula para escrever"));
            }
            let n = p.escrever(&pares).map_err(invalido)?;
            let erros = p.erros().map_err(invalido)?;
            guardar(&p)?;
            Ok(Saida::texto(format!(
                "{n} célula(s) escritas em {nome}. planilha.desfazer tira esta mudança inteira.{}",
                aviso_de_erros(&erros)
            )))
        }
        Tipo::Formatar => {
            let mut p = abrir()?;
            let f: Formato = serde_json::from_value(a["formato"].clone()).map_err(invalido)?;
            p.formatar(&texto("intervalo"), &f).map_err(invalido)?;
            guardar(&p)?;
            Ok(Saida::texto(format!(
                "Formato aplicado em {}.",
                texto("intervalo")
            )))
        }
        Tipo::Exportar => {
            let p = abrir()?;
            let destino = crate::arquivos::resolver(&raiz, &texto("destino"))?;
            let bytes = match texto("formato").as_str() {
                "xlsx" => p.para_xlsx().map_err(falhou)?,
                "csv" => {
                    let aba = Some(texto("aba"))
                        .filter(|s| !s.is_empty())
                        .or_else(|| p.abas().into_iter().next())
                        .unwrap_or_default();
                    p.para_csv(&aba).map_err(invalido)?.into_bytes()
                }
                f => return Err(invalido(format!("formato {f} (use xlsx ou csv)"))),
            };
            if let Some(pai) = destino.parent() {
                std::fs::create_dir_all(pai).map_err(falhou)?;
            }
            std::fs::write(&destino, &bytes).map_err(falhou)?;
            Ok(Saida::texto(format!(
                "Exportado para {} ({} bytes).",
                texto("destino"),
                bytes.len()
            )))
        }
        Tipo::Grafico => {
            let p = abrir()?;
            let tipo: zylos_planilha::TipoGrafico = texto("tipo").parse().map_err(invalido)?;
            let titulo = Some(texto("titulo"))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| nome.clone());
            let svg = p
                .grafico_svg(&texto("intervalo"), tipo, &titulo)
                .map_err(invalido)?;
            let rel = Some(texto("destino"))
                .filter(|d| !d.is_empty())
                .unwrap_or_else(|| {
                    let base = zylos_planilha::loja::nome_seguro(&nome)
                        .unwrap_or_else(|_| "planilha".into());
                    format!("{PASTA}/{base}-grafico.svg")
                });
            if !rel.to_lowercase().ends_with(".svg") {
                return Err(invalido("destino tem que terminar em .svg"));
            }
            let destino = crate::arquivos::resolver(&raiz, &rel)?;
            if let Some(pai) = destino.parent() {
                std::fs::create_dir_all(pai).map_err(falhou)?;
            }
            std::fs::write(&destino, &svg).map_err(falhou)?;
            let maximo = zylos_planilha::grafico::MAX_TITULO;
            let corte = if titulo.chars().count() > maximo {
                format!(" O título passou de {maximo} letras e saiu cortado.")
            } else {
                String::new()
            };
            let saida = Saida::texto(format!(
                "Gráfico gravado em {rel} ({} bytes).{corte}",
                svg.len()
            ));
            Ok(crate::diagrama::anexar_nota(saida, &rel, &svg)
                .com_dados(json!({"arquivo": rel, "svg": svg})))
        }
        Tipo::Desfazer => {
            abrir()?;
            let versoes = loja.versoes(&nome).map_err(falhou)?;
            if let Some(v) = a["versao"].as_u64() {
                let v = u32::try_from(v).map_err(invalido)?;
                if !versoes.contains(&v) {
                    return Err(invalido(format!("versão {v} não existe; há {versoes:?}")));
                }
                loja.voltar(&nome, v).map_err(falhou)?;
                return Ok(Saida::texto(format!("{nome} voltou para a versão {v}.")));
            }
            if a["confirmar"].as_bool() != Some(true) {
                return Ok(Saida::texto(format!(
                    "Versões guardadas de {nome}: {versoes:?}. Chame com confirmar=true para \
                     desfazer a última mudança, ou com versao=N."
                ))
                .com_dados(json!({"versoes": versoes})));
            }
            let feito = loja.desfazer(&nome).map_err(falhou)?;
            Ok(Saida::texto(if feito {
                format!("Última mudança de {nome} desfeita.")
            } else {
                format!("{nome} não tem mudança para desfazer.")
            }))
        }
    }
}

#[async_trait]
impl Ferramenta for FerramentaPlanilha {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (tipo, ctx) = (self.tipo, ctx.clone());
        tokio::task::spawn_blocking(move || {
            let _g = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
            executar(tipo, &a, &ctx)
        })
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
    }
}

/// Quantas células com erro a resposta mostra.
const MAX_ERROS: usize = 15;

fn aviso_de_erros(erros: &[zylos_planilha::CelulaComErro]) -> String {
    if erros.is_empty() {
        return String::new();
    }
    let mut aviso = "\nHá célula com erro na planilha. Corrija:".to_string();
    for e in erros.iter().take(MAX_ERROS) {
        aviso.push_str(&format!("\n- {}: {}", e.endereco, e.celula.valor));
        if let Some(formula) = &e.celula.formula {
            aviso.push_str(&format!(", da fórmula {formula}"));
        }
    }
    if erros.len() > MAX_ERROS {
        aviso.push_str(&format!("\ne mais {}", erros.len() - MAX_ERROS));
    }
    aviso
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(dir: &tempfile::TempDir) -> Contexto {
        Contexto {
            pasta_trabalho: Some(dir.path().to_path_buf()),
            ..Default::default()
        }
    }

    async fn chamar(t: Tipo, d: &tempfile::TempDir, a: Value) -> Result<Saida, ErroFerramenta> {
        FerramentaPlanilha::nova(t).executar(a, &ctx(d)).await
    }

    fn texto(s: &Saida) -> String {
        format!("{:?}", s.partes)
    }

    #[tokio::test]
    async fn orcamento_so_com_as_ferramentas_e_um_desfazer_apaga_a_escrita() {
        let d = tempfile::tempdir().unwrap();
        chamar(Tipo::Criar, &d, json!({"nome": "orc", "abas": ["Resumo"]}))
            .await
            .unwrap();
        let celulas: Vec<Value> = [
            ("A1", "Item"),
            ("B1", "Valor"),
            ("A2", "Aluguel"),
            ("B2", "2000"),
            ("A3", "Luz"),
            ("B3", "180.5"),
            ("Resumo!A1", "Total"),
            ("Resumo!B1", "=SUM(Sheet1!B2:B3)"),
        ]
        .iter()
        .map(|(c, v)| json!({"celula": c, "valor": v}))
        .collect();
        chamar(
            Tipo::Escrever,
            &d,
            json!({"nome": "orc", "celulas": celulas}),
        )
        .await
        .unwrap();
        chamar(Tipo::Formatar, &d, json!({"nome": "orc", "intervalo": "Resumo!B1", "formato": {"numero": "moeda", "negrito": true}}))
            .await
            .unwrap();
        let s = chamar(
            Tipo::Ler,
            &d,
            json!({"nome": "orc", "intervalo": "Resumo!B1"}),
        )
        .await
        .unwrap();
        assert!(
            texto(&s).contains("2,180.50") && texto(&s).contains("R$"),
            "{}",
            texto(&s)
        );

        // Desfaz o formato; depois desfaz a escrita inteira de uma vez.
        let ok = json!({"nome": "orc", "confirmar": true});
        chamar(Tipo::Desfazer, &d, ok.clone()).await.unwrap();
        chamar(Tipo::Desfazer, &d, ok.clone()).await.unwrap();
        let s = chamar(Tipo::Ler, &d, json!({"nome": "orc", "intervalo": "A1:B3"}))
            .await
            .unwrap();
        assert!(!texto(&s).contains("Aluguel"), "{}", texto(&s));
        let s = chamar(Tipo::Desfazer, &d, json!({"nome": "orc"}))
            .await
            .unwrap();
        assert!(texto(&s).contains("Versões"));
        let s = chamar(
            Tipo::Grafico,
            &d,
            json!({"nome": "orc", "intervalo": "A1:B3", "tipo": "barras"}),
        )
        .await;
        assert!(s.is_err(), "a escrita foi desfeita, então não há números");

        assert!(d.path().join("planilhas/orc.xlsx").is_file());
        assert!(chamar(Tipo::Criar, &d, json!({"nome": "orc"}))
            .await
            .is_err());
        assert!(
            chamar(Tipo::Ler, &d, json!({"nome": "nada", "intervalo": "A1"}))
                .await
                .is_err()
        );
        assert!(chamar(
            Tipo::Ler,
            &d,
            json!({"nome": "orc", "intervalo": "A1:Z200"})
        )
        .await
        .is_err());
    }

    #[tokio::test]
    async fn escrever_avisa_das_formulas_com_erro() {
        let d = tempfile::tempdir().unwrap();
        chamar(Tipo::Criar, &d, json!({"nome": "v"})).await.unwrap();
        let certo = json!({"nome": "v", "celulas": [{"celula": "A1", "valor": "10"}]});
        let s = chamar(Tipo::Escrever, &d, certo).await.unwrap();
        assert!(!texto(&s).contains("erro"), "{}", texto(&s));

        let celulas: Vec<Value> = (1..=17)
            .map(|i| json!({"celula": format!("B{i}"), "valor": "=A1/0"}))
            .collect();
        let s = chamar(Tipo::Escrever, &d, json!({"nome": "v", "celulas": celulas}))
            .await
            .unwrap();
        let t = texto(&s);
        assert!(t.contains("'Sheet1'!B1: #DIV/0!, da fórmula =A1/0"), "{t}");
        assert!(t.contains("e mais 2") && !t.contains("!B16:"), "{t}");
    }

    #[tokio::test]
    async fn grafico_passa_pela_conferencia_do_desenho() {
        let d = tempfile::tempdir().unwrap();
        chamar(Tipo::Criar, &d, json!({"nome": "v"})).await.unwrap();
        let celulas: Vec<Value> = (1..=23)
            .flat_map(|i| {
                [
                    json!({"celula": format!("A{i}"), "valor": format!("Categoria {i} de despesas")}),
                    json!({"celula": format!("B{i}"), "valor": format!("{}", i * 10)}),
                ]
            })
            .collect();
        chamar(Tipo::Escrever, &d, json!({"nome": "v", "celulas": celulas}))
            .await
            .unwrap();
        let grafico = |tipo: &str, ate: usize, titulo: &str| json!({"nome": "v", "intervalo": format!("A1:B{ate}"), "tipo": tipo, "titulo": titulo});
        for tipo in ["barras", "linhas", "pizza"] {
            for ate in [1, 4, 8, 12, 23] {
                let s = chamar(Tipo::Grafico, &d, grafico(tipo, ate, "Despesas"))
                    .await
                    .unwrap();
                assert_eq!(s.partes.len(), 1, "{tipo} {ate}: {}", texto(&s));
                assert!(!texto(&s).contains("cortado"), "{}", texto(&s));
            }
        }
        let comprido = "DESPESAS".repeat(9);
        let s = chamar(Tipo::Grafico, &d, grafico("barras", 4, &comprido))
            .await
            .unwrap();
        assert_eq!(s.partes.len(), 1, "{}", texto(&s));
        assert!(texto(&s).contains("saiu cortado"), "{}", texto(&s));
        assert!(s.dados.unwrap()["svg"].as_str().unwrap().contains('…'));

        // Só letras largas, mais que a média com que o gráfico conta.
        let largas: Vec<Value> = (1..=23)
            .map(|i| json!({"celula": format!("A{i}"), "valor": "WWWWWWWWWWWW"}))
            .collect();
        chamar(Tipo::Escrever, &d, json!({"nome": "v", "celulas": largas}))
            .await
            .unwrap();
        let s = chamar(Tipo::Grafico, &d, grafico("barras", 23, "Despesas"))
            .await
            .unwrap();
        assert!(texto(&s).contains("Conferi o desenho"), "{}", texto(&s));
        assert!(s.dados.is_some());
    }

    #[tokio::test]
    async fn csv_entra_e_sai_e_caminho_fora_e_recusado() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("v.csv"), "a,b\n1,=A2*3\n").unwrap();
        chamar(Tipo::Criar, &d, json!({"nome": "v", "de_arquivo": "v.csv"}))
            .await
            .unwrap();
        chamar(
            Tipo::Exportar,
            &d,
            json!({"nome": "v", "formato": "csv", "aba": "Dados", "destino": "saida/v.csv"}),
        )
        .await
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(d.path().join("saida/v.csv")).unwrap(),
            "a,b\n1,3\n"
        );
        chamar(
            Tipo::Exportar,
            &d,
            json!({"nome": "v", "formato": "xlsx", "destino": "v2.xlsx"}),
        )
        .await
        .unwrap();
        let p = Planilha::de_xlsx(&std::fs::read(d.path().join("v2.xlsx")).unwrap(), "v2").unwrap();
        assert_eq!(
            p.ler("Dados!B2", 1).unwrap().celulas[0][0]
                .formula
                .as_deref(),
            Some("=A2*3")
        );
        assert!(chamar(
            Tipo::Exportar,
            &d,
            json!({"nome": "v", "formato": "xlsx", "destino": "../fora.xlsx"})
        )
        .await
        .is_err());
        assert!(chamar(
            Tipo::Criar,
            &d,
            json!({"nome": "w", "de_arquivo": "v.json"})
        )
        .await
        .is_err());
        assert!(
            chamar(Tipo::Escrever, &d, json!({"nome": "v", "celulas": []}))
                .await
                .is_err()
        );
        chamar(
            Tipo::Grafico,
            &d,
            json!({"nome": "v", "intervalo": "Dados!A1:B2", "tipo": "pizza", "titulo": "V"}),
        )
        .await
        .unwrap();
        assert!(
            std::fs::read_to_string(d.path().join("planilhas/v-grafico.svg"))
                .unwrap()
                .starts_with("<svg")
        );
        assert!(chamar(
            Tipo::Grafico,
            &d,
            json!({"nome": "v", "intervalo": "Dados!A1:B2", "tipo": "pizza", "destino": "x.html"})
        )
        .await
        .is_err());
        assert_eq!(todas().len(), 7);
    }
}
