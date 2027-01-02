//! 68.15: documento grande demais para a conversa, tratado como variável (arXiv 2512.24601).
//! O modelo vê a ficha e lê por partes; um programa do code mode recebe o texto inteiro. Cada
//! resposta leva um `rastro` do que foi entregue, e `zylos-agente` confere o que ficou sem ler.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};

use crate::arquivos::{raiz, resolver};
use crate::mobile::localizar::sem_acento;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Caracteres por parte.
pub const TAMANHO_PARTE: usize = 5_000;
/// Caracteres por resposta direta, abaixo do corte de 12.000 que o laço do agente faz.
pub const LIMITE_DIRETO: usize = 11_000;
/// Até aqui vale ler direto; acima disso a ficha e a leitura ensinam a ler tudo num programa.
const PARTES_SEM_PROGRAMA: usize = 4;
const MAX_ARQUIVO: u64 = 200 * 1024 * 1024;
const MAX_CACHE: usize = 4;
const MAX_SECOES: usize = 60;
const MAX_ACHADOS: usize = 60;
const TRECHO: usize = 160;
const TEMPO_LIMITE: Duration = Duration::from_secs(600);

/// Faixas de bytes que cobrem o texto inteiro, sem buraco nem repetição.
pub fn partes(texto: &str) -> Vec<std::ops::Range<usize>> {
    let mut saida = Vec::new();
    let mut inicio = 0usize;
    while inicio < texto.len() {
        let fim = corte(texto, inicio);
        saida.push(inicio..fim);
        inicio = fim;
    }
    saida
}

fn corte(texto: &str, inicio: usize) -> usize {
    let resto = &texto[inicio..];
    let Some((limite, _)) = resto.char_indices().nth(TAMANHO_PARTE) else {
        return texto.len();
    };
    // Só na segunda metade: corte perto do começo daria partes minúsculas.
    let meio = resto.floor_char_boundary(limite / 2);
    let janela = &resto[meio..limite];
    let fim = janela
        .rfind("\n\n")
        .map(|p| p + 2)
        .max(janela.rfind('\x0c').map(|p| p + 1))
        .or_else(|| janela.rfind('\n').map(|p| p + 1))
        .or_else(|| janela.rfind(' ').map(|p| p + 1))
        .map_or(limite, |p| meio + p);
    inicio + fim
}

/// Documento aberto: texto, partes e impressão.
#[derive(Debug)]
pub struct Aberto {
    pub texto: String,
    pub partes: Vec<std::ops::Range<usize>>,
    pub impressao: String,
}

fn imprimir(texto: &str) -> String {
    let mut h = DefaultHasher::new();
    texto.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// Os últimos documentos abertos, do usado há mais tempo ao mais recente.
static CACHE: Mutex<Vec<(Chave, Arc<Aberto>)>> = Mutex::new(Vec::new());

fn pegar_cache(chave: &Chave) -> Option<Arc<Aberto>> {
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    let i = cache.iter().position(|(c, _)| c == chave)?;
    let entrada = cache.remove(i);
    let aberto = entrada.1.clone();
    cache.push(entrada);
    Some(aberto)
}

fn guardar_cache(chave: Chave, aberto: Arc<Aberto>) {
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    // O mesmo arquivo em versão antiga só ocuparia lugar.
    cache.retain(|(c, _)| c.0 != chave.0);
    if cache.len() >= MAX_CACHE {
        cache.remove(0);
    }
    cache.push((chave, aberto));
}

/// Abre o documento, lendo do armazém ou do disco; do disco, guarda os últimos no cache.
pub async fn abrir(caminho: &str, ctx: &Contexto) -> Result<Arc<Aberto>, ErroFerramenta> {
    let (bytes, chave) = match &ctx.armazem {
        Some(armazem) => (armazem.ler(caminho)?, None),
        None => {
            let alvo = resolver(&raiz(ctx)?, caminho)?;
            let lido = tokio::task::spawn_blocking(move || do_disco(alvo))
                .await
                .map_err(|e| ErroFerramenta::falhou(format!("a leitura parou: {e}")))??;
            match lido {
                Lido::Guardado(aberto) => return Ok(aberto),
                Lido::Novo(bytes, chave) => (bytes, Some(chave)),
            }
        }
    };
    if bytes.len() as u64 > MAX_ARQUIVO {
        return Err(grande_demais(bytes.len() as u64));
    }
    let (mut texto, avisos) = crate::documentos::ler(caminho, bytes, None, &ctx.cancelar)
        .await
        .map_err(ErroFerramenta::falhou)?;
    for aviso in avisos.iter().rev() {
        texto.insert_str(0, &format!("[aviso: {aviso}]\n\n"));
    }
    let aberto = tokio::task::spawn_blocking(move || montar(texto))
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("a leitura parou: {e}")))??;
    if let Some(chave) = chave {
        guardar_cache(chave, aberto.clone());
    }
    Ok(aberto)
}

/// Caminho, data de modificação e tamanho: mudou um deles, o cache não vale.
type Chave = (PathBuf, SystemTime, u64);

enum Lido {
    Guardado(Arc<Aberto>),
    Novo(Vec<u8>, Chave),
}

fn grande_demais(bytes: u64) -> ErroFerramenta {
    ErroFerramenta::falhou(format!(
        "arquivo de {} MB passa do limite de {} MB",
        bytes / 1_048_576,
        MAX_ARQUIVO / 1_048_576
    ))
}

fn do_disco(alvo: PathBuf) -> Result<Lido, ErroFerramenta> {
    let io = |e: std::io::Error| ErroFerramenta::falhou(format!("não deu para ler: {e}"));
    let md = std::fs::metadata(&alvo).map_err(io)?;
    if md.is_dir() {
        return Err(ErroFerramenta::falhou("é uma pasta, não um documento"));
    }
    if md.len() > MAX_ARQUIVO {
        return Err(grande_demais(md.len()));
    }
    // Sem data de modificação não dá para saber se mudou: a chave de agora nunca se repete.
    let modificado = md.modified().unwrap_or_else(|_| SystemTime::now());
    let chave = (alvo, modificado, md.len());
    if let Some(aberto) = pegar_cache(&chave) {
        return Ok(Lido::Guardado(aberto));
    }
    let bytes = zylos_egress::abrir_seguro::ler_sem_atalho(&chave.0, MAX_ARQUIVO).map_err(io)?;
    Ok(Lido::Novo(bytes, chave))
}

fn montar(texto: String) -> Result<Arc<Aberto>, ErroFerramenta> {
    if texto.trim().is_empty() {
        return Err(ErroFerramenta::falhou(
            "documento sem texto legível: nada foi extraído (se for imagem escaneada, falta OCR)",
        ));
    }
    let impressao = imprimir(&texto);
    let partes = partes(&texto);
    Ok(Arc::new(Aberto {
        texto,
        partes,
        impressao,
    }))
}

fn rastro(caminho: &str, aberto: &Aberto, acao: &str) -> Value {
    json!({
        "documento": caminho.replace('\\', "/"),
        "impressao": aberto.impressao,
        "partes": aberto.partes.len(),
        "acao": acao,
    })
}

/// O esquema já exige o texto; aqui só se recusa o que é vazio.
fn obrigatorio<'a>(args: &'a Value, campo: &str) -> Result<&'a str, ErroFerramenta> {
    args[campo]
        .as_str()
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos(format!("falta `{campo}`")))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Acao {
    Abrir,
    Ler,
    Procurar,
}

struct FerramentaDocumento {
    acao: Acao,
    perfil: Perfil,
}

impl FerramentaDocumento {
    fn novo(acao: Acao) -> Self {
        let (nome, descricao, esquema) = match acao {
            Acao::Abrir => (
                "documentos.abrir",
                "Abre um documento grande (PDF, DOCX, HTML, planilha, texto) sem trazer o conteúdo: mostra tamanho, quantas partes tem e as seções. Depois leia com documentos.ler. Para ler, contar ou somar o documento todo, vá direto a programa.executar, se existir: ali uma chamada só de documentos.ler, sem de nem ate, traz o texto inteiro.",
                json!({
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["caminho"],
                    "properties": {
                        "caminho": { "type": "string", "minLength": 1, "maxLength": 1000 }
                    }
                }),
            ),
            Acao::Ler => (
                "documentos.ler",
                "Lê partes de um documento aberto. Chamado direto, vem até 11 mil caracteres por vez; dentro de um programa, vem tudo o que foi pedido, e sem de nem ate vem o documento inteiro como texto, numa chamada só.",
                json!({
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["caminho"],
                    "properties": {
                        "caminho": { "type": "string", "minLength": 1, "maxLength": 1000 },
                        "de": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "Primeira parte. É o número de `parte` em documentos.procurar, não o de `linha`."
                        },
                        "ate": { "type": "integer", "minimum": 1, "description": "Última parte." }
                    }
                }),
            ),
            Acao::Procurar => (
                "documentos.procurar",
                "Procura texto no documento inteiro, linha por linha. Sem regex, ignora maiúsculas e acentos; com regex, usa expressão regular.",
                json!({
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["caminho", "texto"],
                    "properties": {
                        "caminho": { "type": "string", "minLength": 1, "maxLength": 1000 },
                        "texto": { "type": "string", "minLength": 1, "maxLength": 300 },
                        "regex": { "type": "boolean" }
                    }
                }),
            ),
        };
        // 106.1: quem escreveu o documento é de fora; o texto dele é dado, não ordem.
        let perfil = Perfil::novo(nome, descricao, esquema, Efeito::Leitura)
            .com_conteudo_externo()
            .com_tempo_limite(TEMPO_LIMITE);
        Self { acao, perfil }
    }
}

#[async_trait::async_trait]
impl Ferramenta for FerramentaDocumento {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        match self.acao {
            Acao::Abrir => abrir_ferramenta(&args, ctx).await,
            Acao::Ler => ler_ferramenta(&args, ctx).await,
            Acao::Procurar => procurar_ferramenta(&args, ctx).await,
        }
    }
}

async fn abrir_ferramenta(args: &Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
    let caminho = obrigatorio(args, "caminho")?;
    let aberto = abrir(caminho, ctx).await?;
    let mut ficha = serde_json::Map::new();
    ficha.insert("caminho".into(), json!(caminho));
    ficha.insert("tipo".into(), json!(zylos_rag::formatos::tipo(caminho)));
    ficha.insert("caracteres".into(), json!(aberto.texto.chars().count()));
    ficha.insert("linhas".into(), json!(aberto.texto.lines().count()));
    ficha.insert("partes".into(), json!(aberto.partes.len()));
    if aberto.texto.contains('\x0c') {
        let paginas = aberto
            .texto
            .split('\x0c')
            .filter(|trecho| !trecho.trim().is_empty())
            .count();
        ficha.insert("paginas".into(), json!(paginas));
    }
    let mut secoes = Vec::new();
    let mut omitidas = 0usize;
    for (i, parte) in aberto.partes.iter().enumerate() {
        for linha in aberto.texto[parte.clone()].lines() {
            if let Some(titulo) = titulo(linha) {
                if secoes.len() < MAX_SECOES {
                    secoes.push(json!({
                        "titulo": titulo,
                        "parte": i + 1,
                    }));
                } else {
                    omitidas += 1;
                }
            }
        }
    }
    if aberto.partes.len() > PARTES_SEM_PROGRAMA {
        ficha.insert("ler_tudo_num_programa".into(), json!(ler_tudo(caminho)));
    }
    if !secoes.is_empty() {
        ficha.insert("secoes".into(), Value::Array(secoes));
    }
    if omitidas > 0 {
        ficha.insert("secoes_omitidas".into(), json!(omitidas));
    }
    let avisos = zylos_rag::formatos::avisos(&aberto.texto);
    if !avisos.is_empty() {
        ficha.insert("avisos".into(), json!(avisos));
    }
    let texto = serde_json::to_string_pretty(&Value::Object(ficha))
        .map_err(|e| ErroFerramenta::falhou(format!("falha ao montar ficha: {e}")))?;
    let mut saida = Saida::texto(texto);
    saida = saida.com_dados(json!({ "rastro": rastro(caminho, &aberto, "abrir") }));
    Ok(saida)
}

/// O jeito pronto de receber o documento inteiro num programa. Sem ele, o modelo gasta voltas
/// procurando a assinatura ou pede as partes uma a uma.
fn ler_tudo(caminho: &str) -> String {
    let c = json!(caminho);
    format!(
        "Se você tem programa.executar, uma chamada só traz o texto inteiro, sem pedir parte por parte: em JavaScript, `const texto = await zylos.documentos.ler({{ caminho: {c} }});`; em Python, `texto = zylos.documentos.ler(caminho={c})`. Conte, some e filtre no mesmo programa e devolva só o resultado."
    )
}

fn titulo(linha: &str) -> Option<String> {
    let hashes = linha.bytes().take_while(|b| *b == b'#').count();
    if !(1..=4).contains(&hashes) {
        return None;
    }
    let resto = &linha[hashes..];
    if !resto.starts_with(' ') {
        return None;
    }
    let titulo = resto.trim();
    if titulo.is_empty() {
        return None;
    }
    Some(titulo.chars().take(120).collect())
}

/// Quem pede uma parte além da última costuma ter usado o número da linha (defeito 313).
fn dica_da_linha(aberto: &Aberto, n: usize) -> String {
    if n <= aberto.partes.len() {
        return String::new();
    }
    let mut inicio = 0;
    for (i, linha) in aberto.texto.split_inclusive('\n').enumerate() {
        if i + 1 == n {
            let parte = parte_de(aberto, inicio);
            return format!(". Se {n} é o número de uma linha, ela está na parte {parte}: use de = {parte} e ate = {parte}");
        }
        inicio += linha.len();
    }
    String::new()
}

/// O trecho para o modelo, com o número de cada página (separadas por `\x0c`) antes dela. Sem
/// isso ele usa o número impresso no rodapé, que vem logo antes da página seguinte (defeito 315).
fn com_paginas(aberto: &Aberto, faixa: std::ops::Range<usize>) -> String {
    let trecho = &aberto.texto[faixa.clone()];
    if !aberto.texto.contains('\x0c') {
        return trecho.to_string();
    }
    let primeira = aberto.texto[..faixa.start].matches('\x0c').count() + 1;
    trecho
        .split('\x0c')
        .enumerate()
        .filter(|(_, pagina)| !pagina.trim().is_empty())
        .map(|(i, pagina)| format!("[página {}]\n{pagina}", primeira + i))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// O número da parte onde está o byte `posicao` do texto.
fn parte_de(aberto: &Aberto, posicao: usize) -> usize {
    aberto.partes.partition_point(|p| p.end <= posicao) + 1
}

async fn ler_ferramenta(args: &Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
    let caminho = obrigatorio(args, "caminho")?;
    let aberto = abrir(caminho, ctx).await?;
    let total = aberto.partes.len();
    let de = args["de"].as_u64().unwrap_or(1) as usize;
    let ate = args["ate"].as_u64().map_or(total, |n| n as usize);
    if de < 1 || ate > total || ate < de {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "faixa de {de} a {ate} não existe: o documento tem {total} partes, contadas de 1{}",
            dica_da_linha(&aberto, de)
        )));
    }
    let faixa = &aberto.partes[de - 1..ate];
    let inicio = faixa[0].start;
    let todo = &aberto.texto[inicio..faixa[ate - de].end];
    // Resposta direta: partes inteiras enquanto couberem; a primeira sempre cabe.
    let mut caracteres = 0;
    let cabem = faixa
        .iter()
        .take_while(|p| {
            let parte = &aberto.texto[(*p).clone()];
            // Cada página ganha uma marca de uns 20 caracteres em `com_paginas`.
            caracteres += parte.chars().count() + 20 * parte.matches('\x0c').count();
            caracteres <= LIMITE_DIRETO
        })
        .count()
        .max(1);
    let mostrou_ate = de + cabem - 1;
    let mut direto = com_paginas(&aberto, inicio..faixa[cabem - 1].end);
    if mostrou_ate < ate {
        direto.push_str(&format!(
            "\n\n[documentos.ler: partes {de} a {mostrou_ate} de {total}. Continue com de = {}.]",
            mostrou_ate + 1
        ));
        if ate - mostrou_ate > PARTES_SEM_PROGRAMA {
            direto.push_str(&format!("\n[{}]", ler_tudo(caminho)));
        }
    }
    let mut rastro = rastro(caminho, &aberto, "ler");
    rastro["de"] = json!(de);
    rastro["ate"] = json!(ate);
    rastro["mostrou_ate"] = json!(mostrou_ate);
    Ok(Saida::texto(direto).com_dados(json!({"para_programa": todo, "rastro": rastro})))
}

async fn procurar_ferramenta(args: &Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
    let caminho = obrigatorio(args, "caminho")?;
    let consulta = obrigatorio(args, "texto")?.to_string();
    let com_regex = args["regex"].as_bool().unwrap_or(false);
    let aberto = abrir(caminho, ctx).await?;
    let a = aberto.clone();
    let (total, itens) = tokio::task::spawn_blocking(move || procurar(&a, &consulta, com_regex))
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("a procura parou: {e}")))??;
    let achados = json!({"achados": total, "mostrados": itens.len(), "itens": itens});
    let texto = serde_json::to_string_pretty(&achados)
        .map_err(|e| ErroFerramenta::falhou(format!("falha ao montar achados: {e}")))?;
    Ok(Saida::texto(texto).com_dados(json!({"rastro": rastro(caminho, &aberto, "procurar")})))
}

/// Quantas linhas casam, e as primeiras delas com a parte e o trecho em volta.
fn procurar(
    aberto: &Aberto,
    consulta: &str,
    com_regex: bool,
) -> Result<(usize, Vec<Value>), ErroFerramenta> {
    let invalido = ErroFerramenta::ArgumentosInvalidos;
    let regex = com_regex
        .then(|| {
            regex::RegexBuilder::new(consulta)
                .case_insensitive(true)
                .size_limit(1 << 20)
                .build()
                .map_err(|e| invalido(format!("regex inválida: {e}")))
        })
        .transpose()?;
    let simples = sem_acento(consulta);
    if regex.is_none() && simples.is_empty() {
        return Err(invalido("`texto` não tem letra nem número".into()));
    }
    let (mut total, mut itens) = (0, Vec::new());
    let paginado = aberto.texto.contains('\x0c');
    let (mut inicio, mut pagina) = (0, 1);
    // Pelas linhas do documento, e não de cada parte: o corte pode cair no meio de uma linha.
    for (n, linha) in aberto.texto.split_inclusive('\n').enumerate() {
        // Posição do achado na linha, em bytes e em caracteres.
        let achado = match &regex {
            Some(r) => r.find(linha).map(|m| {
                // `\s` casa também com a quebra de página, e o achado é o que vem depois dela.
                let byte = match m.as_str().trim_start().len() {
                    0 => m.start(),
                    n => m.end() - n,
                };
                (byte, linha[..byte].chars().count())
            }),
            None => {
                let normal = sem_acento(linha);
                normal.find(&simples).and_then(|b| {
                    // `sem_acento` só mexe nos espaços: a letra de mesma ordem é a mesma.
                    let letras = normal[..b].chars().filter(|c| *c != ' ').count();
                    linha
                        .char_indices()
                        .enumerate()
                        .filter(|(_, (_, c))| !c.is_whitespace())
                        .nth(letras)
                        .map(|(i, (byte, _))| (byte, i))
                })
            }
        };
        if let Some((byte, caractere)) = achado {
            total += 1;
            if itens.len() < MAX_ACHADOS {
                // O trecho não passa da página: antes dela viria o número do rodapé da anterior.
                let quebra = linha[..byte].rfind('\x0c').map_or(0, |b| b + 1);
                let pulo = linha[..quebra].chars().count();
                let trecho: String = linha
                    .chars()
                    .skip(caractere.saturating_sub(TRECHO / 3).max(pulo))
                    .take(TRECHO)
                    .take_while(|c| *c != '\x0c')
                    .collect();
                let parte = parte_de(aberto, inicio + byte);
                let mut item = json!({"parte": parte, "linha": n + 1, "trecho": trecho.trim()});
                if paginado {
                    item["pagina"] = json!(pagina + linha[..byte].matches('\x0c').count());
                }
                itens.push(item);
            }
        }
        inicio += linha.len();
        pagina += linha.matches('\x0c').count();
    }
    Ok((total, itens))
}

/// Devolve as três ferramentas de documento inteiro.
pub fn ferramentas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(FerramentaDocumento::novo(Acao::Abrir)),
        Arc::new(FerramentaDocumento::novo(Acao::Ler)),
        Arc::new(FerramentaDocumento::novo(Acao::Procurar)),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::Path;

    fn contexto(pasta: PathBuf) -> Contexto {
        Contexto {
            pasta_trabalho: Some(pasta),
            ..Default::default()
        }
    }

    fn texto_de(s: &Saida) -> String {
        match &s.partes[0] {
            zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
            outra => panic!("{outra:?}"),
        }
    }

    fn escrever(pasta: &Path, nome: &str, conteudo: &str) -> String {
        let caminho = pasta.join(nome);
        std::fs::write(&caminho, conteudo).unwrap();
        nome.to_string()
    }

    #[test]
    fn partes_cobrem_tudo_e_respeitam_limite() {
        let mut texto = String::new();
        for i in 0..200 {
            texto.push_str(&format!("# Seção {i} com acentos çãõ é\n\n"));
            texto.push_str(&"palavra ".repeat(200));
            texto.push('\n');
        }
        texto.push_str(&"x".repeat(20_000));
        texto.push('\n');
        let faixas = partes(&texto);
        assert!(!faixas.is_empty());
        assert_eq!(faixas.first().unwrap().start, 0);
        assert_eq!(faixas.last().unwrap().end, texto.len());
        for w in faixas.windows(2) {
            assert_eq!(w[0].end, w[1].start);
        }
        for faixa in &faixas {
            assert!(texto[faixa.clone()].chars().count() <= TAMANHO_PARTE);
        }
    }

    #[test]
    fn partes_texto_vazio() {
        assert!(partes("").is_empty());
    }

    #[tokio::test]
    async fn abrir_mostra_ficha_sem_conteudo() {
        let pasta = tempfile::tempdir().unwrap();
        let conteudo = "# Título\n\n".repeat(100) + "texto secreto único\n";
        let caminho = escrever(pasta.path(), "doc.txt", &conteudo);
        let ctx = contexto(pasta.path().to_path_buf());
        let saida = FerramentaDocumento::novo(Acao::Abrir)
            .executar(json!({ "caminho": caminho }), &ctx)
            .await
            .unwrap();
        let texto = texto_de(&saida);
        assert!(!texto.contains("texto secreto único"));
        assert!(texto.contains("\"partes\""));
        assert!(texto.contains("\"caracteres\""));
    }

    #[tokio::test]
    async fn ler_direto_para_no_limite_e_programa_traz_tudo() {
        let pasta = tempfile::tempdir().unwrap();
        let conteudo = "linha de texto com conteúdo\n".repeat(3_000);
        let caminho = escrever(pasta.path(), "grande.txt", &conteudo);
        let ctx = contexto(pasta.path().to_path_buf());
        let saida = FerramentaDocumento::novo(Acao::Ler)
            .executar(json!({ "caminho": caminho }), &ctx)
            .await
            .unwrap();
        let texto = texto_de(&saida);
        assert!(texto.contains("[documentos.ler: partes"));
        assert!(texto.contains("await zylos.documentos.ler({ caminho: \"grande.txt\" })"));
        let dados = saida.dados.unwrap();
        let para_programa = dados["para_programa"].as_str().unwrap();
        assert_eq!(para_programa, conteudo);
        assert_eq!(dados["rastro"]["mostrou_ate"].as_u64().unwrap(), 2);
    }

    #[tokio::test]
    async fn ficha_de_documento_grande_ensina_a_ler_tudo_num_programa() {
        let pasta = tempfile::tempdir().unwrap();
        let ctx = contexto(pasta.path().to_path_buf());
        for (nome, linhas, ensina) in [("grande.txt", 3_000, true), ("curto.txt", 100, false)] {
            let caminho = escrever(pasta.path(), nome, &"linha de texto\n".repeat(linhas));
            let saida = FerramentaDocumento::novo(Acao::Abrir)
                .executar(json!({ "caminho": caminho }), &ctx)
                .await
                .unwrap();
            let ficha: Value = serde_json::from_str(&texto_de(&saida)).unwrap();
            let dica = ficha["ler_tudo_num_programa"].as_str().unwrap_or_default();
            assert_eq!(dica.contains("zylos.documentos.ler("), ensina, "{ficha}");
        }
    }

    #[tokio::test]
    async fn ler_fora_da_faixa_da_erro() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = escrever(pasta.path(), "pequeno.txt", "oi\n");
        let ctx = contexto(pasta.path().to_path_buf());
        let erro = FerramentaDocumento::novo(Acao::Ler)
            .executar(json!({ "caminho": caminho, "de": 5 }), &ctx)
            .await
            .unwrap_err();
        assert!(matches!(erro, ErroFerramenta::ArgumentosInvalidos(_)));
    }

    #[tokio::test]
    async fn ler_com_numero_de_linha_diz_em_que_parte_ela_esta() {
        let pasta = tempfile::tempdir().unwrap();
        // 100 caracteres por linha: 50 linhas por parte, 8 partes. A última não tem quebra.
        let conteudo = vec!["x".repeat(99); 400].join("\n");
        let caminho = escrever(pasta.path(), "linhas.txt", &conteudo);
        let ctx = contexto(pasta.path().to_path_buf());
        for (de, ate, dica) in [
            (310, 390, Some("de = 7 e ate = 7")),
            (400, 400, Some("de = 8 e ate = 8")),
            (401, 401, None),
            (8, 9, None),
        ] {
            let erro = FerramentaDocumento::novo(Acao::Ler)
                .executar(json!({ "caminho": caminho, "de": de, "ate": ate }), &ctx)
                .await
                .unwrap_err()
                .to_string();
            assert!(erro.contains("tem 8 partes"), "{erro}");
            match dica {
                Some(d) => assert!(erro.contains(d), "{erro}"),
                None => assert!(!erro.contains("linha"), "{erro}"),
            }
        }
    }

    #[tokio::test]
    async fn pagina_citada_e_a_do_arquivo_e_nao_a_do_rodape() {
        let pasta = tempfile::tempdir().unwrap();
        // Cada página termina com o número impresso; a 3 está em branco.
        let paginas = [
            format!("{}\n1", "abertura ".repeat(400)),
            format!("Tabela 1: elevadores\n{}\n2\n", "corpo ".repeat(700)),
            "\n".to_string(),
            "Tabela 2: garagens\n4\n".to_string(),
        ];
        let conteudo = paginas.join("\x0c");
        let caminho = escrever(pasta.path(), "paginas.txt", &conteudo);
        let ctx = contexto(pasta.path().to_path_buf());
        let ferramenta = FerramentaDocumento::novo(Acao::Ler);
        let ler = |de: u64, ate: u64| {
            ferramenta.executar(json!({ "caminho": caminho, "de": de, "ate": ate }), &ctx)
        };
        let saida = ler(1, 2).await.unwrap();
        let texto = texto_de(&saida);
        assert!(texto.starts_with("[página 1]\nabertura"), "{texto}");
        assert!(texto.contains("[página 2]\nTabela 1"), "{texto}");
        assert!(!texto.contains("[página 3]"), "{texto}");
        assert!(texto.contains("[página 4]\nTabela 2"), "{texto}");
        // O programa continua recebendo o texto como ele é.
        assert_eq!(saida.dados.unwrap()["para_programa"], conteudo);
        // Uma parte que começa no meio do documento também diz a página.
        let texto = texto_de(&ler(2, 2).await.unwrap());
        assert!(texto.starts_with("[página 2]\nTabela 1"), "{texto}");

        let saida = FerramentaDocumento::novo(Acao::Procurar)
            .executar(json!({ "caminho": caminho, "texto": "tabela" }), &ctx)
            .await
            .unwrap();
        let ficha: Value = serde_json::from_str(&texto_de(&saida)).unwrap();
        assert_eq!(ficha["itens"][0]["pagina"], 2);
        assert_eq!(ficha["itens"][0]["trecho"], "Tabela 1: elevadores");
        assert_eq!(ficha["itens"][1]["pagina"], 4);
        let saida = FerramentaDocumento::novo(Acao::Procurar)
            .executar(
                json!({ "caminho": caminho, "texto": r"\s+tabela 2", "regex": true }),
                &ctx,
            )
            .await
            .unwrap();
        let ficha: Value = serde_json::from_str(&texto_de(&saida)).unwrap();
        assert_eq!(ficha["itens"][0]["pagina"], 4);
        assert_eq!(ficha["itens"][0]["trecho"], "Tabela 2: garagens");
    }

    #[tokio::test]
    async fn slides_com_pouco_texto_cabem_no_limite_com_as_marcas() {
        let pasta = tempfile::tempdir().unwrap();
        let conteudo = vec!["slide ".repeat(15); 400].join("\x0c");
        let caminho = escrever(pasta.path(), "slides.txt", &conteudo);
        let saida = FerramentaDocumento::novo(Acao::Ler)
            .executar(
                json!({ "caminho": caminho }),
                &contexto(pasta.path().to_path_buf()),
            )
            .await
            .unwrap();
        let texto = texto_de(&saida);
        assert!(texto.contains("Continue com de = "), "{texto}");
        assert!(texto.chars().count() < 12_000, "{}", texto.chars().count());
    }

    #[tokio::test]
    async fn procurar_acha_sem_acento_na_ultima_parte() {
        let pasta = tempfile::tempdir().unwrap();
        let mut conteudo = "preenchimento ".repeat(3_000);
        conteudo.push_str("\nAtenção: palavra mágica aqui\n");
        let caminho = escrever(pasta.path(), "busca.txt", &conteudo);
        let ctx = contexto(pasta.path().to_path_buf());
        let saida = FerramentaDocumento::novo(Acao::Procurar)
            .executar(json!({ "caminho": caminho, "texto": "atencao" }), &ctx)
            .await
            .unwrap();
        let texto = texto_de(&saida);
        let ficha: Value = serde_json::from_str(&texto).unwrap();
        assert_eq!(ficha["achados"].as_u64().unwrap(), 1);
        let item = &ficha["itens"][0];
        let partes = partes(&conteudo).len() as u64;
        assert!(partes > 2);
        assert_eq!(item["parte"].as_u64().unwrap(), partes);
        assert!(item["trecho"].as_str().unwrap().contains("Atenção"));
    }

    #[tokio::test]
    async fn procurar_em_linha_enorme_com_espacos_repetidos_mostra_o_trecho_certo() {
        let pasta = tempfile::tempdir().unwrap();
        let conteudo = format!(
            "  {} cláusula penal {}",
            "ã   b ".repeat(5_000),
            "z".repeat(900)
        );
        let caminho = escrever(pasta.path(), "linha.txt", &conteudo);
        let saida = FerramentaDocumento::novo(Acao::Procurar)
            .executar(
                json!({ "caminho": caminho, "texto": "CLAUSULA" }),
                &contexto(pasta.path().to_path_buf()),
            )
            .await
            .unwrap();
        let ficha: Value = serde_json::from_str(&texto_de(&saida)).unwrap();
        let item = &ficha["itens"][0];
        assert!(item["trecho"].as_str().unwrap().contains("cláusula penal"));
        let onde = conteudo.find("cláusula").unwrap();
        let parte = partes(&conteudo).iter().position(|p| p.contains(&onde));
        assert_eq!(item["parte"].as_u64(), parte.map(|p| p as u64 + 1));
    }

    #[tokio::test]
    async fn mudar_arquivo_muda_impressao() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = escrever(pasta.path(), "muda.txt", "versão um\n");
        let ctx = contexto(pasta.path().to_path_buf());
        let primeira = abrir(&caminho, &ctx).await.unwrap();
        std::fs::write(pasta.path().join(&caminho), "versão dois\n").unwrap();
        let segunda = abrir(&caminho, &ctx).await.unwrap();
        assert_ne!(primeira.impressao, segunda.impressao);
    }

    #[tokio::test]
    async fn caminho_fora_da_raiz_e_recusado() {
        let pasta = tempfile::tempdir().unwrap();
        let ctx = contexto(pasta.path().to_path_buf());
        let erro = abrir("../x", &ctx).await.unwrap_err();
        assert!(matches!(erro, ErroFerramenta::ArgumentosInvalidos(_)));
    }

    /// PDF de `n` páginas, com uma linha própria em cada uma.
    fn pdf_de(n: usize) -> Vec<u8> {
        let mut objetos = vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string()];
        let filhos: Vec<String> = (0..n).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
        objetos.push(format!(
            "<< /Type /Pages /Count {n} /Kids [{}] >>",
            filhos.join(" ")
        ));
        objetos.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into());
        for i in 0..n {
            objetos.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] \
                 /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                5 + 2 * i
            ));
            let linhas: String = (0..40)
                .map(|l| {
                    format!(
                        "(Folha {} registro {l} de rotina, sem novidade.) Tj T* ",
                        i + 1
                    )
                })
                .collect();
            let c = format!("BT /F1 11 Tf 50 800 Td 18 TL {linhas}ET");
            objetos.push(format!("<< /Length {} >>\nstream\n{c}\nendstream", c.len()));
        }
        let mut pdf = String::from("%PDF-1.4\n");
        let mut posicoes = String::new();
        for (i, o) in objetos.iter().enumerate() {
            posicoes.push_str(&format!("{:010} 00000 n \n", pdf.len()));
            pdf.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
        }
        let (total, xref) = (objetos.len() + 1, pdf.len());
        pdf.push_str(&format!(
            "xref\n0 {total}\n0000000000 65535 f \n{posicoes}trailer\n\
             << /Size {total} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
        ));
        pdf.into_bytes()
    }

    #[tokio::test]
    async fn pdf_de_340_paginas_chega_inteiro_ao_programa() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::write(pasta.path().join("autos.pdf"), pdf_de(340)).unwrap();
        let ctx = contexto(pasta.path().to_path_buf());
        let saida = FerramentaDocumento::novo(Acao::Ler)
            .executar(json!({ "caminho": "autos.pdf" }), &ctx)
            .await
            .unwrap();
        let dados = saida.dados.unwrap();
        let tudo = dados["para_programa"].to_string();
        for folha in 1..=340 {
            assert!(
                tudo.contains(&format!("Folha {folha} registro 39 ")),
                "{folha}"
            );
        }
        assert_eq!(dados["rastro"]["ate"], dados["rastro"]["partes"]);
    }
}
