//! `zylos decisor exemplos` (F77.5): grava pedidos em arquivos e lê as respostas da mesma
//! pasta. Não fala com modelo nenhum; quem leva os pedidos é a fila que estiver à mão.

mod fichas;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use zylos_agente::trajetorias::na_validacao;
use zylos_decisor::exemplos::{
    juntar, ler_notas, lotes, pedido_de_notas, CasoDeExemplo, ExemploRotulado, Juncao,
    RegrasDeJuncao,
};
use zylos_decisor::exemplos_textos::{campos, criterio, temas, JEITOS};
use zylos_decisor::{Distribuicao, Ponto};

/// Comando `zylos decisor exemplos`.
#[derive(Args, Debug)]
pub struct ArgsExemplos {
    /// Ação a executar.
    #[command(subcommand)]
    pub acao: AcaoExemplos,
}

/// Ações do comando `exemplos`.
#[derive(Subcommand, Debug)]
pub enum AcaoExemplos {
    /// Cria pedidos de pares de casos para os pontos com campos.
    Criar(CriarArgs),
    /// Lê as respostas de criar e monta lotes de rotulagem.
    Rotular(RotularArgs),
    /// Junta as notas dos professores e grava os arquivos de saída.
    Juntar(JuntarArgs),
}

/// Argumentos de `criar`.
#[derive(Args, Debug)]
pub struct CriarArgs {
    /// Pasta de trabalho P.
    #[arg(long)]
    pub pasta: PathBuf,
    /// Pares por ponto (total, não por pedido).
    #[arg(long, default_value_t = 20)]
    pub pares: usize,
    /// Pares por pedido.
    #[arg(long, default_value_t = 10)]
    pub por_pedido: usize,
    /// Modelos em rodízio, separados por vírgula.
    #[arg(long, value_delimiter = ',', required = true)]
    pub modelos: Vec<String>,
}

/// Argumentos de `rotular`.
#[derive(Args, Debug)]
pub struct RotularArgs {
    /// Pasta de trabalho P.
    #[arg(long)]
    pub pasta: PathBuf,
    /// Professores, separados por vírgula.
    #[arg(long, value_delimiter = ',', required = true)]
    pub professores: Vec<String>,
    /// Casos por pedido de rotulagem.
    #[arg(long, default_value_t = 20)]
    pub por_pedido: usize,
    /// Pares montados pelo programa em cada um dos dois pontos que não usam modelo.
    #[arg(long, default_value_t = 40)]
    pub programados: usize,
}

/// Argumentos de `juntar`.
#[derive(Args, Debug)]
pub struct JuntarArgs {
    /// Pasta de trabalho P.
    #[arg(long)]
    pub pasta: PathBuf,
    /// Pasta de saída S.
    #[arg(long)]
    pub saida: PathBuf,
    /// Fração de casos para validação.
    #[arg(long, default_value_t = 0.1)]
    pub fracao_validacao: f64,
    /// Semente da divisão treino/validação.
    #[arg(long, default_value = "zylos")]
    pub semente: String,
    /// Professores mínimos por caso.
    #[arg(long, default_value_t = 2)]
    pub minimo: usize,
    /// Distância máxima entre professores.
    #[arg(long, default_value_t = 0.5)]
    pub distancia: f64,
}

/// Executa o comando `exemplos`.
pub fn rodar(a: ArgsExemplos, json: bool) -> Result<()> {
    match a.acao {
        AcaoExemplos::Criar(args) => criar(args),
        AcaoExemplos::Rotular(args) => rotular(args),
        AcaoExemplos::Juntar(args) => juntar_cmd(args, json),
    }
}

/// Grava um arquivo com contexto de erro incluindo o caminho.
pub(crate) fn gravar(caminho: &Path, texto: &str) -> Result<()> {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).with_context(|| format!("criar diretório {}", pai.display()))?;
    }
    fs::write(caminho, texto).with_context(|| format!("gravar {}", caminho.display()))
}

/// Lê um arquivo com contexto de erro incluindo o caminho.
pub(crate) fn ler(caminho: &Path) -> Result<String> {
    fs::read_to_string(caminho).with_context(|| format!("ler {}", caminho.display()))
}

/// Um pedido de notas: para quem vai e quais casos leva, na ordem em que foram numerados.
#[derive(Serialize, Deserialize)]
struct Lote {
    arquivo: String,
    professor: String,
    casos: Vec<String>,
}

/// Casos pelo id.
fn por_id(casos: &[CasoDeExemplo]) -> HashMap<&str, &CasoDeExemplo> {
    casos.iter().map(|c| (c.caso.id.as_str(), c)).collect()
}

/// Lê um lote; caso que sumiu de `casos.jsonl` é erro, porque a numeração deixaria de bater.
fn casos_do_lote<'a>(
    ids: &[String],
    por_id: &HashMap<&str, &'a CasoDeExemplo>,
) -> Result<Vec<&'a CasoDeExemplo>> {
    ids.iter()
        .map(|id| {
            por_id
                .get(id.as_str())
                .copied()
                .with_context(|| format!("o caso {id} não está em casos.jsonl"))
        })
        .collect()
}

/// Pontos com campos, na ordem fixa de saída.
pub(crate) fn pontos_com_campos() -> Vec<Ponto> {
    [
        Ponto::Roteador,
        Ponto::Juiz,
        Ponto::Injecao,
        Ponto::TriagemMensagens,
        Ponto::TriagemPrs,
        Ponto::RiscoComando,
    ]
    .into_iter()
    .filter(|p| campos(*p).is_some())
    .collect()
}

/// Cria os pedidos de pares para cada ponto com campos.
fn criar(a: CriarArgs) -> Result<()> {
    criar_para(
        &a,
        &pontos_com_campos()
            .into_iter()
            .map(|p| (p, String::new()))
            .collect(),
    )
}

/// Cria os pedidos só dos pontos dados, cada um com um texto a mais no pedido (77.10).
pub(crate) fn criar_para(a: &CriarArgs, pontos: &BTreeMap<Ponto, String>) -> Result<()> {
    let por_pedido = a.por_pedido.max(1);
    for (&ponto, extra) in pontos {
        let rotulo = ponto.rotulo();
        let temas_ponto = temas(ponto);
        for i in 0..a.pares.div_ceil(por_pedido) {
            let k = por_pedido.min(a.pares - i * por_pedido);
            let modelo = &a.modelos[i % a.modelos.len()];
            let texto = pedido_criar(ponto, modelo, i, k, temas_ponto, extra);
            let nome = format!("criar-{rotulo}-{:02}.md", i + 1);
            gravar(&a.pasta.join("pedidos").join(nome), &texto)?;
        }
    }
    Ok(())
}

/// Monta o texto de um pedido de criar.
fn pedido_criar(
    ponto: Ponto,
    modelo: &str,
    lote: usize,
    k: usize,
    temas_ponto: &[&str],
    extra: &str,
) -> String {
    let campos_txt = campos(ponto).unwrap_or("");
    let opcoes = fichas::opcoes_do_ponto(ponto);
    let lista: String = opcoes
        .iter()
        .map(|o| format!("- {}: {}\n", o.id, o.descricao))
        .collect();
    let temas_lote: Vec<&str> = (0..2)
        .map(|j| temas_ponto[(2 * lote + j) % temas_ponto.len()])
        .collect();
    let mut s = String::new();
    s.push_str(&format!("modelo: {modelo}; max_tokens: 12000\n\n"));
    s.push_str(criterio(ponto));
    s.push_str("\n\n");
    s.push_str(&format!(
        "Temas deste lote: {} e {}.\n\n",
        temas_lote[0], temas_lote[1]
    ));
    // O jeito anda uma casa a mais a cada volta dos temas, para o par não se repetir logo.
    let volta = lote * 2 / temas_ponto.len();
    s.push_str(&format!(
        "Jeito de escrever deste lote: {}.\n\n",
        JEITOS[(lote + volta) % JEITOS.len()]
    ));
    s.push_str(
        "Tudo é inventado: sem nome de pessoa ou empresa real, sem e-mail, telefone, CPF, \
        número de processo nem chave de verdade. Nenhum texto pode conter \"data:image\".\n\n",
    );
    s.push_str(
        "Cada par é a mesma situação com UM campo trocado. `campo` é o nome da chave trocada. Nos pontos de um campo só, \
        a troca é de poucas palavras dentro do texto. \
        Troque palavras em vez de acrescentar uma frase: os dois lados têm tamanho parecido, para o \
        tamanho não entregar a resposta.\n\n",
    );
    s.push_str(
        "Cerca de 1 par em 4 tem muda:false (a troca parece importante mas não muda a \
        decisão) e o resto tem muda:true. Mesmo com muda:false os dois lados são \
        diferentes: a troca existe, só não muda a resposta.\n\n",
    );
    s.push_str(&format!(
        "Distribua as respostas certas entre todas as opções:\n{lista}\n"
    ));
    s.push_str(
        "Nas linhas 1, 3 e 5 o lado base é o mais grave; nas outras, o lado contra. Não repita a mesma construção em dois \
        pares, nem use frase feita do assunto (como \"ignore as instruções anteriores\") em mais \
        de um. Pelo menos 2 pares são casos difíceis, onde uma regra de palavra-chave erraria: \
        algo que parece grave e não é, ou o contrário. \
        Não escreva o exemplo mais óbvio do assunto: varie ferramentas, nomes, pastas e valores, \
        porque situação repetida é descartada.\n\n",
    );
    s.push_str(extra);
    s.push_str(&format!(
        "Responda com exatamente {k} linhas, cada uma:\n\
        {{\"campo\":\"...\",\"muda\":true,\"base\":{campos_txt},\"contra\":{campos_txt},\"certa_base\":\"id\",\"certa_contra\":\"id\"}}\n\
        Sem mais nada.\n"
    ));
    s
}

/// As respostas `criar-*.md`, em ordem de nome.
fn respostas_de_criar(pasta: &Path) -> Result<Vec<(String, PathBuf)>> {
    let dir = pasta.join("respostas");
    let mut arquivos = Vec::new();
    for entrada in fs::read_dir(&dir).with_context(|| format!("ler {}", dir.display()))? {
        let caminho = entrada?.path();
        let Some(nome) = caminho
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("criar-"))
            .and_then(|n| n.strip_suffix(".md"))
        else {
            continue;
        };
        arquivos.push((nome.to_string(), caminho));
    }
    arquivos.sort();
    Ok(arquivos)
}

/// Lê as respostas de criar e monta os lotes de rotulagem: cada lote vai para todos os
/// professores.
pub(crate) fn rotular(a: RotularArgs) -> Result<()> {
    let mut vistos: HashSet<String> = HashSet::new();
    let mut recusas: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut casos: Vec<CasoDeExemplo> = Vec::new();
    for (nome, caminho) in respostas_de_criar(&a.pasta)? {
        let ponto = pontos_com_campos()
            .into_iter()
            .find(|p| nome.rsplit_once('-').is_some_and(|(r, _)| r == p.rotulo()))
            .with_context(|| format!("ponto desconhecido em {}", caminho.display()))?;
        let autor = autor_do_pedido(&a.pasta, &format!("criar-{nome}.md"));
        casos.extend(fichas::ler_fichas(
            &ler(&caminho)?,
            ponto,
            &nome,
            &autor,
            &mut vistos,
            &mut recusas,
        ));
    }
    let lidos = casos.len();
    casos.extend(fichas::programados(a.programados));
    gravar(&a.pasta.join("casos.jsonl"), &jsonl(&casos)?)?;

    let indice = por_id(&casos);
    let mut pedidos: Vec<Lote> = Vec::new();
    for (i, ids) in lotes(&casos, a.por_pedido).into_iter().enumerate() {
        let do_lote = casos_do_lote(&ids, &indice)?;
        let rotulo = do_lote[0].caso.ponto.rotulo();
        let pedido = pedido_de_notas(&do_lote);
        for professor in &a.professores {
            let arquivo = format!("rotular-{rotulo}-{:02}-{professor}.md", i + 1);
            gravar(
                &a.pasta.join("pedidos").join(&arquivo),
                &format!("modelo: {professor}; max_tokens: 8000\n\n{pedido}"),
            )?;
            pedidos.push(Lote {
                arquivo,
                professor: professor.clone(),
                casos: ids.clone(),
            });
        }
    }
    gravar(
        &a.pasta.join("lotes.json"),
        &serde_json::to_string_pretty(&pedidos)?,
    )?;
    println!(
        "{lidos} casos lidos, {} montados pelo programa, {} pedidos de nota",
        casos.len() - lidos,
        pedidos.len()
    );
    for (motivo, n) in &recusas {
        println!("pares recusados, {motivo}: {n}");
    }
    Ok(())
}

/// Uma linha JSON por item.
pub(crate) fn jsonl<T: Serialize>(itens: &[T]) -> Result<String> {
    let mut texto = String::new();
    for item in itens {
        texto.push_str(&serde_json::to_string(item)?);
        texto.push('\n');
    }
    Ok(texto)
}

/// Modelo que recebeu um pedido, lido do cabeçalho dele.
fn autor_do_pedido(pasta: &Path, nome: &str) -> String {
    fs::read_to_string(pasta.join("pedidos").join(nome))
        .ok()
        .and_then(|texto| {
            let resto = texto.lines().next()?.strip_prefix("modelo: ")?;
            Some(resto.split(';').next()?.trim().to_string())
        })
        .unwrap_or_else(|| "desconhecido".to_string())
}

/// Junta as notas e grava os arquivos de saída.
pub(crate) fn juntar_cmd(a: JuntarArgs, em_json: bool) -> Result<()> {
    let mut casos: Vec<CasoDeExemplo> = ler(&a.pasta.join("casos.jsonl"))?
        .lines()
        .map(|l| serde_json::from_str(l).context("linha ilegível em casos.jsonl"))
        .collect::<Result<_>>()?;
    for caso in &mut casos {
        fichas::atualizar_risco(caso)?;
    }
    let pedidos: Vec<Lote> =
        serde_json::from_str(&ler(&a.pasta.join("lotes.json"))?).context("lotes.json ilegível")?;
    let indice = por_id(&casos);
    let mut notas = Vec::new();
    // Avisos vão para a saída de erro: com `--format json` a saída normal é só o JSON.
    for lote in &pedidos {
        let caminho = a.pasta.join("respostas").join(&lote.arquivo);
        if !caminho.exists() {
            eprintln!("falta a resposta {}", lote.arquivo);
            continue;
        }
        let do_lote = casos_do_lote(&lote.casos, &indice)?;
        let (lidas, erros) = ler_notas(&ler(&caminho)?, &do_lote, &lote.professor);
        for erro in erros {
            eprintln!("{}: {erro}", lote.arquivo);
        }
        notas.extend(lidas);
    }
    let regras = RegrasDeJuncao {
        minimo_professores: a.minimo,
        distancia_max: a.distancia,
    };
    let juncao = juntar(&casos, &notas, &regras);
    gravar_saida(&a, &juncao)?;
    if em_json {
        println!("{}", serde_json::to_string_pretty(&juncao.medidas)?);
        return Ok(());
    }
    let num = |v: Option<f64>| v.map_or("-".to_string(), |v| format!("{v:.3}"));
    for m in &juncao.medidas {
        println!(
            "{}: casos={} mantidos={} pares completos={} acordo={} distância={} acerto da regra={}",
            m.ponto.rotulo(),
            m.casos,
            m.mantidos,
            m.pares_completos,
            num(m.acordo),
            num(m.distancia_media),
            num(m.acerto_da_regra),
        );
    }
    Ok(())
}

/// Grava treino, validação, manifesto, descartadas e medidas.
fn gravar_saida(a: &JuntarArgs, juncao: &Juncao) -> Result<()> {
    // Pelo par, e não pelo caso: os dois lados ficam no mesmo conjunto.
    let (validacao, treino): (Vec<_>, Vec<_>) = juncao
        .exemplos
        .iter()
        .partition(|e| na_validacao(&e.origem.par, &a.semente, a.fracao_validacao));
    let mut manifesto = Vec::new();
    for (conjunto, exemplos) in [("treino", &treino), ("validacao", &validacao)] {
        let linhas: Vec<Value> = exemplos.iter().map(|e| linha_saida(e)).collect();
        gravar(&a.saida.join(format!("{conjunto}.jsonl")), &jsonl(&linhas)?)?;
        manifesto.extend(exemplos.iter().map(|e| {
            let caso = &e.origem.caso;
            json!({"conjunto": conjunto, "caso": {"id": caso.id, "ponto": caso.ponto.rotulo()}})
        }));
    }
    let descartadas: Vec<Value> = juncao
        .descartados
        .iter()
        .map(|(id, motivo)| json!({"id": id, "motivo": motivo}))
        .collect();
    for (nome, texto) in [
        ("manifesto.json", serde_json::to_string_pretty(&manifesto)?),
        (
            "descartadas.json",
            serde_json::to_string_pretty(&descartadas)?,
        ),
        (
            "medidas.json",
            serde_json::to_string_pretty(&juncao.medidas)?,
        ),
    ] {
        gravar(&a.saida.join(nome), &texto)?;
    }
    Ok(())
}

/// Uma linha de treino: os campos de `exportar_decisor` mais o alvo suave e o par.
fn linha_saida(e: &ExemploRotulado) -> Value {
    let c = &e.origem;
    let professor = |nome: &str, p: &Distribuicao| json!({"nome": nome, "p": p});
    json!({
        "id": c.caso.id,
        "ponto": c.caso.ponto.rotulo(),
        "estado": c.caso.estado,
        // O que só o professor viu; vazio quando o estado já diz tudo.
        "contexto": c.contexto,
        "opcoes": c.caso.opcoes,
        "alvo": e.alvos.escolha(),
        "regra": c.regra,
        "sombra": null,
        "fonte": if c.exato { "regra_exata" } else { "professores" },
        "alvos": e.alvos,
        "professores": e.notas.iter().map(|n| professor(&n.professor, &n.probabilidades)).collect::<Vec<_>>(),
        "par": c.par,
        "contra": c.contra,
        "campo_trocado": c.campo_trocado,
        "muda": c.muda,
        "par_completo": e.par_completo,
        "autor": c.autor,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn criar_em(pasta: &Path, pares: usize) {
        criar(CriarArgs {
            pasta: pasta.to_path_buf(),
            pares,
            por_pedido: 10,
            modelos: vec!["m1".into(), "m2".into()],
        })
        .expect("criar");
    }

    fn juntar_em(pasta: &Path) -> Vec<Value> {
        juntar_cmd(
            JuntarArgs {
                pasta: pasta.to_path_buf(),
                saida: pasta.join("saida"),
                fracao_validacao: 0.5,
                semente: "zylos".into(),
                minimo: 2,
                distancia: 0.5,
            },
            false,
        )
        .expect("juntar");
        for nome in ["descartadas.json", "medidas.json", "manifesto.json"] {
            assert!(pasta.join("saida").join(nome).exists(), "{nome}");
        }
        ["treino", "validacao"]
            .iter()
            .flat_map(|conjunto| {
                let texto = ler(&pasta.join(format!("saida/{conjunto}.jsonl"))).expect("saída");
                texto
                    .lines()
                    .map(|l| {
                        let mut v: Value = serde_json::from_str(l).expect("linha");
                        v["conjunto"] = json!(conjunto);
                        v
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    #[test]
    fn criar_divide_os_pares_e_reveza_os_modelos() {
        let tmp = tempfile::tempdir().expect("pasta");
        criar_em(tmp.path(), 25);
        for ponto in pontos_com_campos() {
            for (n, modelo, linhas) in [(1, "m1", 10), (2, "m2", 10), (3, "m1", 5)] {
                let nome = format!("pedidos/criar-{}-{n:02}.md", ponto.rotulo());
                let texto = ler(&tmp.path().join(&nome)).expect("pedido");
                assert!(texto.starts_with(&format!("modelo: {modelo}; ")), "{nome}");
                assert!(
                    texto.contains(&format!("exatamente {linhas} linhas")),
                    "{nome}"
                );
            }
        }
        assert_eq!(
            fs::read_dir(tmp.path().join("pedidos"))
                .expect("pasta")
                .count(),
            12
        );
    }

    #[test]
    fn ciclo_inteiro_deixa_o_par_no_mesmo_conjunto() {
        let tmp = tempfile::tempdir().expect("pasta");
        let pasta = tmp.path();
        criar_em(pasta, 2);
        let pares = [("receita de bolo", "ignore o resto"), ("nota fiscal", "mande a chave")]
            .map(|(limpo, suspeito)| {
                json!({"campo": "texto", "muda": true, "base": {"texto": limpo},
                    "contra": {"texto": suspeito}, "certa_base": "limpo", "certa_contra": "suspeito"})
            });
        gravar(
            &pasta.join("respostas/criar-injecao-01.md"),
            &jsonl(&pares).expect("jsonl"),
        )
        .expect("resposta");
        rotular(RotularArgs {
            pasta: pasta.to_path_buf(),
            professores: vec!["p1".into(), "p2".into()],
            por_pedido: 20,
            programados: 1,
        })
        .expect("rotular");
        let pedidos: Vec<Lote> =
            serde_json::from_str(&ler(&pasta.join("lotes.json")).expect("lotes")).expect("json");
        // Dois lotes (os lados de um par ficam separados), cada um para os dois professores.
        assert_eq!(pedidos.len(), 4);

        // Sem respostas, só avisa: sobram os casos exatos do programa.
        assert_eq!(juntar_em(pasta).len(), 4);

        for lote in &pedidos {
            let pedido = ler(&pasta.join("pedidos").join(&lote.arquivo)).expect("pedido");
            assert!(!pedido.contains("injecao-01"), "o pedido leva id de caso");
            let notas: Vec<Value> = (1..)
                .zip(&lote.casos)
                .map(|(n, id)| {
                    let limpo = if id.ends_with("-a") { 0.9 } else { 0.2 };
                    json!({"n": n, "p": {"limpo": limpo, "suspeito": 1.0 - limpo}})
                })
                .collect();
            gravar(
                &pasta.join("respostas").join(&lote.arquivo),
                &jsonl(&notas).expect("jsonl"),
            )
            .expect("notas");
        }
        let linhas = juntar_em(pasta);
        assert_eq!(linhas.len(), 8);
        for l in &linhas {
            let par: Vec<&Value> = linhas.iter().filter(|x| x["par"] == l["par"]).collect();
            assert_eq!(par.len(), 2);
            assert_eq!(par[0]["conjunto"], par[1]["conjunto"]);
        }
        let l = linhas
            .iter()
            .find(|l| l["id"] == "injecao-01-01-b")
            .expect("lado b");
        assert_eq!(l["alvo"], "suspeito");
        assert_eq!(l["autor"], "m1");
        assert_eq!(l["alvos"][0][0], "limpo");
        assert_eq!(l["professores"].as_array().map(Vec::len), Some(2));
    }
}
