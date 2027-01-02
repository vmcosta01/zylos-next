//! O TRACKRECORD que se confere sozinho: `cargo xtask trackrecord [--gerar] [--base]` (F59, 59.1).
//!
//! Por que existe: o resumo do topo de `docs/TRACKRECORD.md` era somado à mão e a correção de
//! 10/12 achou linhas faltando e status errados. Esta checagem lê as tabelas de tarefas e
//! reprova: linha quebrada (um `|` sem escape), status fora da lista, 🟡 sem local do código ou
//! sem "aceite:" (o teste real que o fecha), ✅ sem teste ou evidência, ⬜ mexido sem dizer o
//! que bloqueia, ➖/⏸️ sem motivo, resumo diferente da soma das linhas e fase fechada sem
//! auditoria ou sem resumo de entrega (79.4). `--gerar` regrava o resumo a partir das linhas.
//! Ideia do `port/tools/ledger-check.ts` e `readme-coverage.ts` do rokartur/rscode (Apache-2.0).
//!
//! Linhas antigas que ainda não seguem as regras de conteúdo (🟡, ✅, ⬜) ficam em
//! `docs/deriva/trackrecord-base.txt` (`id regra`). A lista é uma catraca: só encolhe; achado
//! novo ou exceção vencida falha. `--base` regrava a lista. Também roda como teste
//! (`cargo test -p xtask`), que é o que a põe no CI.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::documentos_por_item::Item;
use anyhow::{bail, Context, Result};

/// Regra que uma linha (ou o resumo) quebrou.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Regra {
    Malformada,
    StatusDesconhecido,
    AmareloSemLocalOuAceite,
    VerdeSemEvidencia,
    BrancoParadoSemBloqueio,
    SemMotivo,
    ResumoDiferente,
    FaseFechadaSemProva,
}

impl Regra {
    pub(crate) fn nome(self) -> &'static str {
        match self {
            Regra::Malformada => "malformada",
            Regra::StatusDesconhecido => "status-desconhecido",
            Regra::AmareloSemLocalOuAceite => "amarelo-sem-local-ou-aceite",
            Regra::VerdeSemEvidencia => "verde-sem-evidencia",
            Regra::BrancoParadoSemBloqueio => "branco-parado-sem-bloqueio",
            Regra::SemMotivo => "sem-motivo",
            Regra::ResumoDiferente => "resumo-diferente",
            Regra::FaseFechadaSemProva => "fase-fechada-sem-prova",
        }
    }

    /// Regras sobre o conteúdo de uma linha ou fase antiga, que a catraca pode tolerar. As outras
    /// (linha quebrada, status inventado, resumo) sempre falham.
    pub(crate) fn tolerada_na_base(self) -> bool {
        matches!(
            self,
            Regra::AmareloSemLocalOuAceite
                | Regra::VerdeSemEvidencia
                | Regra::BrancoParadoSemBloqueio
                | Regra::SemMotivo
                | Regra::FaseFechadaSemProva
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Achado {
    /// Linha do arquivo, contando de 1.
    pub linha: usize,
    /// Número da tarefa (ou chave da fase, no resumo).
    pub id: String,
    pub regra: Regra,
    pub texto: String,
}

/// Tarefas de uma fase, por status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Contagem {
    pub total: usize,
    pub verde: usize,
    pub amarelo: usize,
    pub branco: usize,
}

const STATUS: [&str; 8] = ["✅", "🟡", "⬜", "❌", "🔵", "⏸️", "⏸", "➖"];
/// Começos de palavra que mostram coisa rodada (`teste`, `rodou`, `auditada`...); `CI` só inteira.
const PALAVRAS_DE_EVIDENCIA: [&str; 6] = ["test", "e2e", "run", "rod", "auditad", "medid"];
const PALAVRAS_DE_BLOQUEIO: [&str; 8] = [
    "bloque", "espera", "aguarda", "depende", "falta", "motivo", "pausad", "adiad",
];

/// Separa uma linha de tabela em células. `\|` é um pipe escapado e não separa.
pub(crate) fn celulas(linha: &str) -> Vec<String> {
    let linha = linha.trim();
    let linha = linha.strip_prefix('|').unwrap_or(linha);
    let linha = linha.strip_suffix('|').unwrap_or(linha);
    linha
        .replace("\\|", "\u{0}")
        .split('|')
        .map(|c| c.trim().replace('\u{0}', "|"))
        .collect()
}

fn separadora(celulas: &[String]) -> bool {
    celulas
        .iter()
        .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
}

/// Texto da célula sem os marcadores de vazio (`—`, `-`).
fn sem_vazio(texto: &str) -> &str {
    let t = texto.trim();
    if t == "—" || t == "-" {
        ""
    } else {
        t
    }
}

/// Colunas de texto livre: Evidência e Auditoria; sem elas, tudo depois de Status.
fn colunas_de_texto(cabecalho: &[String], status: usize) -> Vec<usize> {
    let nomeadas: Vec<usize> = cabecalho
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c.as_str(), "Evidência" | "Auditoria"))
        .map(|(i, _)| i)
        .collect();
    if nomeadas.is_empty() {
        (status + 1..cabecalho.len()).collect()
    } else {
        nomeadas
    }
}

fn juntar(celulas: &[String], colunas: &[usize]) -> String {
    colunas
        .iter()
        .filter_map(|&i| celulas.get(i))
        .map(|c| sem_vazio(c.as_str()))
        .filter(|c| !c.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Um trecho entre crases que aponta para código (caminho, módulo, crate, arquivo `.rs`,
/// `.toml` ou `.yml`), ou `crates/`/`apps/` no texto.
fn tem_local_do_codigo(texto: &str) -> bool {
    texto.split('`').skip(1).step_by(2).any(|t| {
        t.contains('/')
            || t.contains("::")
            || [".rs", ".toml", ".yml"].iter().any(|ext| t.ends_with(ext))
            || t.starts_with("zylos")
    }) || texto.contains("crates/")
        || texto.contains("apps/")
}

/// As palavras do texto, em minúsculas (sem pontuação), para casar pelo começo da palavra:
/// `contains` acharia "ci" em "decisão" e "rod" em "produção".
fn palavras(texto: &str) -> Vec<String> {
    texto
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

fn alguma_comeca_com(texto: &str, comecos: &[&str]) -> bool {
    palavras(texto)
        .iter()
        .any(|p| comecos.iter().any(|c| p.starts_with(c)))
}

fn tem_evidencia(texto: &str) -> bool {
    alguma_comeca_com(texto, &PALAVRAS_DE_EVIDENCIA)
        || palavras(texto).iter().any(|p| p == "ci")
        || texto.contains('`')
        || texto
            .split('#')
            .skip(1)
            .any(|resto| resto.starts_with(|c: char| c.is_ascii_digit()))
}

fn diz_o_bloqueio(texto: &str) -> bool {
    alguma_comeca_com(texto, &PALAVRAS_DE_BLOQUEIO)
}

/// Status de uma célula: o texto até o primeiro espaço.
fn simbolo(celula: &str) -> &str {
    celula.split_whitespace().next().unwrap_or("")
}

/// Aplica as regras de conteúdo a uma linha de tarefa já separada em células.
fn conferir_tarefa(numero: usize, cabecalho: &[String], cel: &[String]) -> Option<Achado> {
    let id = cel.first().cloned().unwrap_or_default();
    let achado = |regra: Regra, texto: String| {
        Some(Achado {
            linha: numero,
            id: id.clone(),
            regra,
            texto,
        })
    };
    if cel.len() != cabecalho.len() {
        let texto = format!(
            "{} células, o cabeçalho tem {} (escape o `|` como `\\|`)",
            cel.len(),
            cabecalho.len()
        );
        return achado(Regra::Malformada, texto);
    }
    let status = cabecalho.iter().position(|c| c == "Status")?;
    let celula_status = &cel[status];
    let simbolo = simbolo(celula_status);
    if !STATUS.contains(&simbolo) {
        return achado(
            Regra::StatusDesconhecido,
            format!("status `{celula_status}` fora de ✅ 🟡 ⬜ ❌ 🔵 ⏸️ ➖"),
        );
    }
    let texto = juntar(cel, &colunas_de_texto(cabecalho, status));
    match simbolo {
        "🟡" if !tem_local_do_codigo(&texto) || !texto.to_lowercase().contains("aceite:") => {
            achado(
                Regra::AmareloSemLocalOuAceite,
                "🟡 precisa dizer onde está o código e o \"aceite:\" (teste real que o fecha)"
                    .into(),
            )
        }
        "✅" if !tem_evidencia(&texto) => achado(
            Regra::VerdeSemEvidencia,
            "✅ precisa citar o teste ou a evidência da auditoria".into(),
        ),
        "⬜" => {
            let mexido = juntar(cel, &(status + 1..cel.len()).collect::<Vec<_>>());
            if mexido.is_empty() || diz_o_bloqueio(&mexido) {
                None
            } else {
                achado(
                    Regra::BrancoParadoSemBloqueio,
                    "⬜ com PR ou evidência precisa dizer o que o bloqueia".into(),
                )
            }
        }
        "➖" | "⏸️" | "⏸" => {
            let motivo_no_status = celula_status.trim() != simbolo;
            if motivo_no_status || !texto.is_empty() {
                None
            } else {
                achado(Regra::SemMotivo, format!("{simbolo} precisa do motivo"))
            }
        }
        _ => None,
    }
}

/// Chave da fase num título `### F13 — ...` (a primeira palavra; `Itens` para o CÓRTEX).
fn chave_da_fase(titulo: &str) -> String {
    titulo.split_whitespace().next().unwrap_or("").to_string()
}

/// Achados por linha, contagem por fase e fases fechadas (chave e linha do título `### `).
type Tarefas = (
    Vec<Achado>,
    BTreeMap<String, Contagem>,
    Vec<(String, usize)>,
);

/// Os itens das tabelas de tarefas, para `documentos_por_item`: `com_codigo` é ✅, 🟡, 🔵 ou ❌.
pub(crate) fn itens(texto: &str) -> Vec<Item> {
    let linhas: Vec<&str> = texto.lines().collect();
    let (_, _, fechadas) = ler_tarefas(&linhas);
    let mut itens = Vec::new();
    let (mut dentro, mut fechada) = (false, false);
    let mut cabecalho: Option<Vec<String>> = None;
    for (i, linha) in linhas.iter().enumerate() {
        if linha.starts_with("## ") {
            dentro = linha.starts_with("## Tarefas por fase");
        } else if linha.starts_with("### ") {
            fechada = fechadas.iter().any(|(_, l)| *l == i + 1);
        }
        if !dentro || !linha.starts_with('|') {
            cabecalho = None;
            continue;
        }
        let cel = celulas(linha);
        if separadora(&cel) {
            continue;
        }
        let Some(cab) = &cabecalho else {
            cabecalho = Some(cel);
            continue;
        };
        let Some(status) = cab.iter().position(|c| c == "Status") else {
            continue;
        };
        if let (Some(id), Some(st)) = (cel.first(), cel.get(status)) {
            // Uma linha pode trazer mais de um item (`F39.45 + F39.46`, `C4, C5`) ou só uma
            // parte dele (`37.3 (tela)`).
            for id in id.split(['+', ',']) {
                itens.push(Item {
                    id: id.split('(').next().unwrap_or(id).trim().to_string(),
                    com_codigo: matches!(simbolo(st), "✅" | "🟡" | "🔵" | "❌"),
                    fase_fechada: fechada,
                });
            }
        }
    }
    itens
}

/// Lê as tabelas de tarefas (entre `## Tarefas por fase` e `## Log`).
fn ler_tarefas(linhas: &[&str]) -> Tarefas {
    let mut achados = Vec::new();
    let mut contagens: BTreeMap<String, Contagem> = BTreeMap::new();
    let mut fechadas: Vec<(String, usize)> = Vec::new();
    let mut dentro = false;
    let mut fase = String::new();
    let mut linha_do_titulo = 0usize;
    let mut cabecalho: Option<Vec<String>> = None;
    let mut tem_verde = false;
    let mut aberta = false;
    for (i, linha) in linhas.iter().enumerate() {
        if linha.starts_with("## ") {
            dentro = linha.starts_with("## Tarefas por fase");
            continue;
        }
        if !dentro {
            continue;
        }
        if let Some(titulo) = linha.strip_prefix("### ") {
            if tem_verde && !aberta {
                fechadas.push((fase.clone(), linha_do_titulo));
            }
            fase = chave_da_fase(titulo);
            linha_do_titulo = i + 1;
            tem_verde = false;
            aberta = false;
            cabecalho = None;
            continue;
        }
        if !linha.starts_with('|') {
            cabecalho = None;
            continue;
        }
        let cel = celulas(linha);
        if separadora(&cel) {
            continue;
        }
        let Some(cab) = &cabecalho else {
            cabecalho = Some(cel);
            continue;
        };
        let Some(status) = cab.iter().position(|c| c == "Status") else {
            continue;
        };
        let conta = contagens.entry(fase.clone()).or_default();
        conta.total += 1;
        match cel.get(status).map(|c| simbolo(c)) {
            Some("✅") => {
                conta.verde += 1;
                tem_verde = true;
            }
            Some("🟡") => {
                conta.amarelo += 1;
                aberta = true;
            }
            Some("⬜") => {
                conta.branco += 1;
                aberta = true;
            }
            Some("➖") => {}
            _ => aberta = true,
        }
        achados.extend(conferir_tarefa(i + 1, cab, &cel));
    }
    if tem_verde && !aberta {
        fechadas.push((fase, linha_do_titulo));
    }
    (achados, contagens, fechadas)
}

/// Linha de dado da tabela `## Resumo por fase`.
struct LinhaDoResumo {
    /// Índice da linha no arquivo (de 0).
    indice: usize,
    /// Chave da fase (`F13`, `Itens`) ou `Total`.
    chave: String,
    /// `None` quando um dos quatro números não se lê.
    contagem: Option<Contagem>,
    celulas: Vec<String>,
}

fn numero(celula: &str) -> Option<usize> {
    celula.trim().trim_matches('*').trim().parse().ok()
}

fn ler_resumo(linhas: &[&str]) -> Vec<LinhaDoResumo> {
    let Some(inicio) = linhas
        .iter()
        .position(|l| l.starts_with("## Resumo por fase"))
    else {
        return Vec::new();
    };
    let mut resumo = Vec::new();
    for (indice, linha) in linhas.iter().enumerate().skip(inicio + 1) {
        if linha.starts_with("## ") {
            break;
        }
        if !linha.starts_with('|') {
            continue;
        }
        let celulas = celulas(linha);
        if separadora(&celulas) || celulas[0] == "Fase" {
            continue;
        }
        let chave = if celulas[0].starts_with("**Total**") {
            "Total".to_string()
        } else {
            chave_da_fase(&celulas[0])
        };
        let contagem = (|| {
            Some(Contagem {
                total: numero(celulas.get(1)?)?,
                verde: numero(celulas.get(2)?)?,
                amarelo: numero(celulas.get(3)?)?,
                branco: numero(celulas.get(4)?)?,
            })
        })();
        resumo.push(LinhaDoResumo {
            indice,
            chave,
            contagem,
            celulas,
        });
    }
    resumo
}

fn somar(contagens: impl Iterator<Item = Contagem>) -> Contagem {
    contagens.fold(Contagem::default(), |s, c| Contagem {
        total: s.total + c.total,
        verde: s.verde + c.verde,
        amarelo: s.amarelo + c.amarelo,
        branco: s.branco + c.branco,
    })
}

fn barras(c: Contagem) -> String {
    format!("{}/{}/{}/{}", c.total, c.verde, c.amarelo, c.branco)
}

/// O resumo tem de bater com a contagem das tarefas, fase a fase, e o Total com a soma.
fn conferir_resumo(linhas: &[&str], contagens: &BTreeMap<String, Contagem>) -> Vec<Achado> {
    let resumo = ler_resumo(linhas);
    let achado = |indice: usize, id: &str, texto: String| Achado {
        linha: indice + 1,
        id: id.to_string(),
        regra: Regra::ResumoDiferente,
        texto,
    };
    let mut achados = Vec::new();
    let fases: Vec<&LinhaDoResumo> = resumo.iter().filter(|r| r.chave != "Total").collect();
    for r in &fases {
        let Some(escrita) = r.contagem else {
            achados.push(achado(
                r.indice,
                &r.chave,
                "número ilegível no resumo".into(),
            ));
            continue;
        };
        let contada = contagens.get(&r.chave).copied().unwrap_or_default();
        if escrita != contada {
            let texto = format!("resumo {}, linhas {}", barras(escrita), barras(contada));
            achados.push(achado(r.indice, &r.chave, texto));
        }
    }
    let titulo = linhas
        .iter()
        .position(|l| l.starts_with("## Resumo por fase"))
        .unwrap_or(0);
    for chave in contagens.keys() {
        if !fases.iter().any(|r| &r.chave == chave) {
            achados.push(achado(
                titulo,
                chave,
                "fase com tarefas e sem linha no resumo".into(),
            ));
        }
    }
    match resumo.iter().find(|r| r.chave == "Total") {
        None => achados.push(achado(
            titulo,
            "Total",
            "resumo sem a linha **Total**".into(),
        )),
        Some(total) => {
            let soma = somar(fases.iter().filter_map(|r| r.contagem));
            if total.contagem != Some(soma) {
                let escrita = total
                    .contagem
                    .map(barras)
                    .unwrap_or_else(|| "ilegível".into());
                let texto = format!("total {escrita}, soma do resumo {}", barras(soma));
                achados.push(achado(total.indice, "Total", texto));
            }
        }
    }
    achados
}

/// Confere o texto inteiro do TRACKRECORD; achados em ordem de linha.
pub(crate) fn conferir(texto: &str, arquivos: &BTreeSet<String>) -> Vec<Achado> {
    let linhas: Vec<&str> = texto.lines().collect();
    let (mut achados, contagens, fechadas) = ler_tarefas(&linhas);
    achados.extend(conferir_resumo(&linhas, &contagens));
    achados.extend(conferir_provas(&fechadas, arquivos));
    achados.sort_by_key(|a| a.linha);
    achados
}

/// Fase fechada precisa dos dois documentos: auditoria em `evals/audits/` e resumo de
/// entrega em `docs/handoffs/`. `arquivos` são os nomes dos arquivos das duas pastas.
fn conferir_provas(fechadas: &[(String, usize)], arquivos: &BTreeSet<String>) -> Vec<Achado> {
    let mut achados = Vec::new();
    for (chave, linha) in fechadas {
        let Some(numero) = chave.strip_prefix('F') else {
            continue;
        };
        if numero.is_empty() || !numero.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let minuscula = chave.to_lowercase();
        let tem_auditoria = arquivos
            .iter()
            .any(|a| a.ends_with(".md") && a.starts_with(&format!("{minuscula}-audit")));
        let handoff = format!("HANDOFF_{chave}.md");
        let mut faltam: Vec<String> = Vec::new();
        if !tem_auditoria {
            faltam.push(format!("evals/audits/{minuscula}-audit*.md"));
        }
        if !arquivos.contains(&handoff) {
            faltam.push(format!("docs/handoffs/{handoff}"));
        }
        if !faltam.is_empty() {
            achados.push(Achado {
                linha: *linha,
                id: chave.clone(),
                regra: Regra::FaseFechadaSemProva,
                texto: format!("fase fechada sem {}", faltam.join(" e ")),
            });
        }
    }
    achados
}

/// Nomes dos arquivos de `evals/audits/` e `docs/handoffs/`; pasta ausente vale vazio.
fn nomes_das_pastas(raiz: &Path) -> Result<BTreeSet<String>> {
    let mut nomes = BTreeSet::new();
    for pasta in ["evals/audits", "docs/handoffs"] {
        let caminho = raiz.join(pasta);
        if !caminho.exists() {
            continue;
        }
        for entrada in fs::read_dir(&caminho).with_context(|| format!("lendo {pasta}"))? {
            let entrada = entrada.with_context(|| format!("lendo {pasta}"))?;
            if let Some(nome) = entrada.file_name().to_str() {
                nomes.insert(nome.to_string());
            }
        }
    }
    Ok(nomes)
}

fn linha_de_tabela(celulas: &[String]) -> String {
    let mut linha = String::from("|");
    for c in celulas {
        if c.is_empty() {
            linha.push_str(" |");
        } else {
            linha.push_str(&format!(" {} |", c.replace('|', "\\|")));
        }
    }
    linha
}

/// O texto com os números do resumo e do Total tirados das linhas de tarefas. Só as linhas
/// do resumo que mudam são reescritas; o resto fica byte a byte.
pub(crate) fn gerar_resumo(texto: &str) -> String {
    let linhas: Vec<&str> = texto.lines().collect();
    let (_, contagens, _) = ler_tarefas(&linhas);
    let resumo = ler_resumo(&linhas);
    let fases = resumo.iter().filter(|r| r.chave != "Total");
    let soma = somar(fases.map(|r| contagens.get(&r.chave).copied().unwrap_or_default()));
    let mut novas: BTreeMap<usize, String> = BTreeMap::new();
    for r in &resumo {
        let (certa, negrito) = if r.chave == "Total" {
            (soma, true)
        } else {
            (contagens.get(&r.chave).copied().unwrap_or_default(), false)
        };
        if r.contagem == Some(certa) || r.celulas.len() < 5 {
            continue;
        }
        let mut celulas = r.celulas.clone();
        let numeros = [certa.total, certa.verde, certa.amarelo, certa.branco];
        for (i, n) in numeros.iter().enumerate() {
            celulas[i + 1] = if negrito {
                format!("**{n}**")
            } else {
                n.to_string()
            };
        }
        novas.insert(r.indice, linha_de_tabela(&celulas));
    }
    let mut saida = String::with_capacity(texto.len());
    for (i, linha) in texto.split_inclusive('\n').enumerate() {
        match novas.get(&i) {
            Some(nova) => {
                saida.push_str(nova);
                if linha.ends_with('\n') {
                    saida.push('\n');
                }
            }
            None => saida.push_str(linha),
        }
    }
    saida
}

/// Chaves da catraca: `<id> <regra>` dos achados que a base pode tolerar.
fn chaves(achados: &[Achado]) -> BTreeSet<String> {
    achados
        .iter()
        .filter(|a| a.regra.tolerada_na_base())
        .map(|a| format!("{} {}", a.id, a.regra.nome()))
        .collect()
}

fn ler_base(texto: &str) -> BTreeSet<String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// O que reprova: achado fora da catraca e exceção da base que já não acontece.
fn falhas(achados: &[Achado], base: &BTreeSet<String>) -> Vec<String> {
    let mut falhas: Vec<String> = achados
        .iter()
        .filter(|a| {
            let chave = format!("{} {}", a.id, a.regra.nome());
            !a.regra.tolerada_na_base() || !base.contains(&chave)
        })
        .map(|a| {
            format!(
                "linha {} ({}): {}: {}",
                a.linha,
                a.id,
                a.regra.nome(),
                a.texto
            )
        })
        .collect();
    let atuais = chaves(achados);
    for vencida in base.difference(&atuais) {
        falhas.push(format!(
            "{BASE}: `{vencida}` não acontece mais; tire da lista"
        ));
    }
    falhas
}

const ARQUIVO: &str = "docs/TRACKRECORD.md";
const BASE: &str = "docs/deriva/trackrecord-base.txt";
const CABECALHO: &str = "# Linhas antigas do TRACKRECORD fora das regras de conteúdo (cargo xtask trackrecord).\n\
# Formato: <id> <regra>. A lista é uma catraca: só encolhe; --base regrava.\n\
# Para tirar uma linha, complete a linha do TRACKRECORD (local do código, aceite:, evidência ou bloqueio).\n";

fn conferir_repositorio(raiz: &Path) -> Result<(usize, Vec<String>)> {
    let texto =
        fs::read_to_string(raiz.join(ARQUIVO)).with_context(|| format!("lendo {ARQUIVO}"))?;
    let base = fs::read_to_string(raiz.join(BASE)).unwrap_or_default();
    let linhas: Vec<&str> = texto.lines().collect();
    let tarefas = ler_tarefas(&linhas).1.values().map(|c| c.total).sum();
    let arquivos = nomes_das_pastas(raiz)?;
    Ok((
        tarefas,
        falhas(&conferir(&texto, &arquivos), &ler_base(&base)),
    ))
}

pub(crate) fn rodar(mut args: Vec<String>) -> Result<()> {
    let raiz = crate::raiz();
    if crate::chave(&mut args, "--gerar") {
        let caminho = raiz.join(ARQUIVO);
        let texto = fs::read_to_string(&caminho).with_context(|| format!("lendo {ARQUIVO}"))?;
        let linhas: Vec<&str> = texto.lines().collect();
        if ler_tarefas(&linhas).1.is_empty() {
            bail!("nenhuma tabela de tarefas lida em {ARQUIVO} (falta `## Tarefas por fase`?); resumo não regravado");
        }
        let novo = gerar_resumo(&texto);
        let mudaram = novo
            .lines()
            .zip(texto.lines())
            .filter(|(a, b)| a != b)
            .count();
        fs::write(&caminho, novo).with_context(|| format!("gravando {ARQUIVO}"))?;
        println!("Resumo do TRACKRECORD regerado: {mudaram} linha(s) mudaram.");
        return Ok(());
    }
    if crate::chave(&mut args, "--base") {
        let texto =
            fs::read_to_string(raiz.join(ARQUIVO)).with_context(|| format!("lendo {ARQUIVO}"))?;
        let arquivos = nomes_das_pastas(&raiz)?;
        let chaves = chaves(&conferir(&texto, &arquivos));
        let mut saida = CABECALHO.to_string();
        for c in &chaves {
            saida.push_str(c);
            saida.push('\n');
        }
        fs::write(raiz.join(BASE), saida).with_context(|| format!("gravando {BASE}"))?;
        println!("{BASE}: {} exceção(ões).", chaves.len());
        return Ok(());
    }
    let (tarefas, falhas) = conferir_repositorio(&raiz)?;
    if !falhas.is_empty() {
        bail!(
            "{}\nConserte a linha no {ARQUIVO}; para o resumo: `cargo xtask trackrecord --gerar`.",
            falhas.join("\n")
        );
    }
    println!("TRACKRECORD conferido: {tarefas} tarefas.");
    for aviso in crate::notas_pr::avisos(&raiz)? {
        println!("::warning::{aviso}");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    const BOM: &str = "\
## Resumo por fase

| Fase | Tarefas | ✅ | 🟡 | ⬜ | Status | PRs |
|---|---|---|---|---|---|---|
| F1 Teste | 3 | 1 | 1 | 1 | 🔵 | #1 |
| **Total** | **3** | **1** | **1** | **1** | | |

## Tarefas por fase

### F1 — Teste

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 1.1 | Um | ✅ | #1 | `crates/a/src/b.rs` | teste x verde |
| 1.2 | Dois | 🟡 | #1 | `crates/a/src/c.rs` | aceite: rodar no PC |
| 1.3 | Três | ⬜ | — | — | — |

## Log
";

    #[test]
    fn linha_com_varios_itens_vira_um_item_por_id() {
        let texto = BOM
            .replace("| 1.1 | Um", "| F1.1 + F1.4 | Um")
            .replace("| 1.2 | Dois", "| C4, C5 | Dois")
            .replace("| 1.3 | Três", "| 1.3 (tela) | Três");
        let ids: Vec<_> = itens(&texto)
            .into_iter()
            .map(|i| (i.id, i.com_codigo))
            .collect();
        let esperado = [
            ("F1.1", true),
            ("F1.4", true),
            ("C4", true),
            ("C5", true),
            ("1.3", false),
        ];
        assert_eq!(ids, esperado.map(|(id, c)| (id.to_string(), c)));
    }

    fn regras(texto: &str) -> Vec<Regra> {
        conferir(texto, &BTreeSet::new())
            .into_iter()
            .map(|a| a.regra)
            .collect()
    }

    fn trocado(de: &str, para: &str) -> String {
        assert!(BOM.contains(de), "trecho {de:?} não está no texto de teste");
        BOM.replace(de, para)
    }

    #[test]
    fn texto_certo_nao_tem_achado() {
        assert_eq!(regras(BOM), vec![]);
    }

    #[test]
    fn status_fora_da_lista() {
        // A linha com status inventado também deixa de contar como ✅ no resumo.
        let t = trocado("| Um | ✅ |", "| Um | 🟢 |");
        assert_eq!(
            regras(&t),
            vec![Regra::ResumoDiferente, Regra::StatusDesconhecido]
        );
    }

    #[test]
    fn amarelo_sem_aceite() {
        let t = trocado("aceite: rodar no PC", "depois: rodar no PC");
        assert_eq!(regras(&t), vec![Regra::AmareloSemLocalOuAceite]);
    }

    #[test]
    fn verde_sem_evidencia() {
        let t = trocado(
            "| #1 | `crates/a/src/b.rs` | teste x verde |",
            "| #1 | — | — |",
        );
        assert_eq!(regras(&t), vec![Regra::VerdeSemEvidencia]);
    }

    #[test]
    fn branco_mexido_precisa_dizer_o_bloqueio() {
        let t = trocado("| ⬜ | — | — | — |", "| ⬜ | #9 | — | — |");
        assert_eq!(regras(&t), vec![Regra::BrancoParadoSemBloqueio]);
        let t = trocado("| ⬜ | — | — | — |", "| ⬜ | #9 | — | espera o #8 |");
        assert_eq!(regras(&t), vec![]);
    }

    #[test]
    fn resumo_diferente_da_soma() {
        let t = trocado("| **Total** | **3** |", "| **Total** | **4** |");
        assert_eq!(regras(&t), vec![Regra::ResumoDiferente]);
        let t = trocado(
            "| F1 Teste | 3 | 1 | 1 | 1 |",
            "| F1 Teste | 3 | 2 | 0 | 1 |",
        );
        assert_eq!(
            regras(&t),
            vec![Regra::ResumoDiferente, Regra::ResumoDiferente]
        );
    }

    #[test]
    fn pipe_sem_escape_quebra_a_linha() {
        let t = trocado("`crates/a/src/c.rs`", "`crates/a | b`");
        assert_eq!(regras(&t), vec![Regra::Malformada]);
        let t = trocado("`crates/a/src/c.rs`", "`crates/a \\| b`");
        assert_eq!(regras(&t), vec![]);
    }

    #[test]
    fn gerar_volta_o_resumo_para_a_soma_das_linhas() {
        let t = trocado(
            "| F1 Teste | 3 | 1 | 1 | 1 |",
            "| F1 Teste | 3 | 2 | 0 | 1 |",
        );
        let t = t.replace("| **Total** | **3** |", "| **Total** | **9** |");
        assert_eq!(gerar_resumo(&t), BOM);
    }

    #[test]
    fn catraca_so_encolhe() {
        let achados = conferir(&trocado("aceite:", "depois:"), &BTreeSet::new());
        let base: BTreeSet<String> = ["1.2 amarelo-sem-local-ou-aceite".to_string()].into();
        assert_eq!(falhas(&achados, &base), Vec::<String>::new());
        assert_eq!(falhas(&achados, &BTreeSet::new()).len(), 1);
        assert_eq!(falhas(&[], &base).len(), 1, "exceção vencida também falha");
        let quebrada = conferir(&trocado("| Um | ✅ |", "| Um | 🟢 |"), &BTreeSet::new());
        let base: BTreeSet<String> = ["1.1 status-desconhecido".to_string()].into();
        let falhas = falhas(&quebrada, &base);
        assert!(
            falhas.iter().any(|f| f.contains("status-desconhecido")),
            "status inventado não entra na base: {falhas:?}"
        );
    }

    const F90: &str = "\
## Resumo por fase

| Fase | Tarefas | ✅ | 🟡 | ⬜ | Status | PRs |
|---|---|---|---|---|---|---|
| F90 Teste | 2 | 1 | 0 | 0 | 🔵 | #1 |
| **Total** | **2** | **1** | **0** | **0** | | |

## Tarefas por fase

### F90 — Teste

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 90.1 | Um | ✅ | #1 | `crates/a/src/b.rs` | teste x verde |
| 90.2 | Dois | ➖ | — | — | sem motivo |

## Log
";

    #[test]
    fn fase_fechada_sem_documentos_acusa() {
        let achados = conferir(F90, &BTreeSet::new());
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].regra, Regra::FaseFechadaSemProva);
        assert_eq!(achados[0].id, "F90");
        assert!(achados[0].texto.contains("evals/audits/f90-audit*.md"));
        assert!(achados[0].texto.contains("docs/handoffs/HANDOFF_F90.md"));
    }

    #[test]
    fn fase_fechada_com_um_documento_acusa_o_que_falta() {
        let arquivos: BTreeSet<String> = ["f90-audit-v2.md".to_string()].into();
        let achados = conferir(F90, &arquivos);
        assert_eq!(achados.len(), 1);
        assert!(achados[0].texto.contains("HANDOFF_F90.md"));
        assert!(!achados[0].texto.contains("f90-audit"));
    }

    #[test]
    fn fase_fechada_com_os_dois_documentos_passa() {
        let arquivos: BTreeSet<String> =
            ["f90-audit.md".to_string(), "HANDOFF_F90.md".to_string()].into();
        assert_eq!(conferir(F90, &arquivos), Vec::<Achado>::new());
    }

    #[test]
    fn fase_com_amarelo_nao_e_fechada() {
        let t = F90.replace(
            "| 90.2 | Dois | ➖ | — | — | sem motivo |",
            "| 90.2 | Dois | 🟡 | #1 | `crates/a/src/c.rs` | aceite: rodar no PC |",
        );
        let t = gerar_resumo(&t);
        assert_eq!(conferir(&t, &BTreeSet::new()), Vec::<Achado>::new());
    }

    #[test]
    fn trackrecord_do_repositorio_passa() {
        let (tarefas, falhas) = conferir_repositorio(&crate::raiz()).unwrap();
        assert!(tarefas > 0);
        assert!(falhas.is_empty(), "{}", falhas.join("\n"));
    }
}
