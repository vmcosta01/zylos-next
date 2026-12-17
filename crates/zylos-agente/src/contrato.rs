//! Contrato de etapa (F45.1, base da F45.2 e F45.8).
//!
//! Cada pasta de etapa traz um `CONTEXT.md` curto dizendo entradas, o que
//! não carregar, o processo, as saídas e a checagem. O agente recebe só
//! isso montado num bloco de contexto. Ideia do método ICM
//! (RinDig/icm-architect, MIT — só a ideia, nenhum código copiado).

use serde::{Deserialize, Serialize};
use std::path::Path;

pub const NOME_ARQUIVO: &str = "CONTEXT.md";
pub const TETO_PADRAO: u32 = 8_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AoEstourar {
    #[default]
    Avisar,
    Bloquear,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contrato {
    pub titulo: String,
    pub entradas: Vec<String>,
    pub nao_carregar: Vec<String>,
    pub processo: String,
    pub saidas: Vec<String>,
    pub checagem: String,
    /// `TETO_PADRAO` se não vier no cabeçalho.
    pub teto_tokens: u32,
    pub ao_estourar: AoEstourar,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroContrato {
    #[error("o contrato não tem a seção {0}")]
    FaltaSecao(&'static str),
    #[error("caminho absoluto no contrato: {0}")]
    CaminhoAbsoluto(String),
    #[error("valor inválido no cabeçalho: {0}")]
    Cabecalho(String),
    #[error("a entrada {0} sai da pasta do projeto")]
    ForaDaRaiz(String),
    #[error("a entrada {0} está na lista do que não carregar")]
    EntradaExcluida(String),
    #[error("não consegui ler a entrada {0}: {1}")]
    Leitura(String, String),
    #[error("a etapa passa do teto: {usados} tokens de {teto}")]
    Teto { usados: u32, teto: u32 },
}

/// Uma entrada lida do disco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntradaLida {
    pub caminho: String,
    pub texto: String,
}

/// O que a etapa recebe: o contrato e só as entradas declaradas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContextoEtapa {
    /// Bloco pronto para a tarefa do agente.
    pub texto: String,
    pub entradas: Vec<EntradaLida>,
    /// `(texto.chars().count() + 3) / 4`.
    pub tokens_estimados: u32,
    /// `tokens_estimados > teto_tokens`.
    pub estourou: bool,
}

fn tirar_acentos(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

fn nome_secao(linha: &str) -> Option<String> {
    let resto = linha.strip_prefix("## ")?;
    Some(tirar_acentos(&resto.trim().to_lowercase()))
}

fn e_absoluto(caminho: &str) -> bool {
    if caminho.starts_with('/') || caminho.starts_with('\\') {
        return true;
    }
    let bytes = caminho.as_bytes();
    bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic()
}

/// O texto da seção sem as linhas vazias do começo e do fim.
fn texto_da_secao(linhas: &[&str]) -> String {
    let Some(primeiro) = linhas.iter().position(|l| !l.trim().is_empty()) else {
        return String::new();
    };
    let ultimo = linhas
        .iter()
        .rposition(|l| !l.trim().is_empty())
        .unwrap_or(primeiro);
    linhas[primeiro..=ultimo].join("\n")
}

/// Um item de lista (`- x` ou `* x`), sem crases em volta.
fn item_de_lista(linha: &str) -> Option<String> {
    let linha = linha.trim();
    let item = linha
        .strip_prefix("- ")
        .or_else(|| linha.strip_prefix("* "))?;
    Some(item.trim().trim_matches('`').trim().to_string())
}

#[derive(Default)]
struct Cabecalho {
    teto_tokens: Option<u32>,
    ao_estourar: Option<AoEstourar>,
}

/// Lê o cabeçalho entre `---` e devolve também quantas linhas ele ocupa.
fn ler_cabecalho(linhas: &[&str]) -> Result<(Cabecalho, usize), ErroContrato> {
    let mut cabecalho = Cabecalho::default();
    if linhas.first().map(|l| l.trim()) != Some("---") {
        return Ok((cabecalho, 0));
    }
    for (i, linha) in linhas.iter().enumerate().skip(1) {
        if linha.trim() == "---" {
            return Ok((cabecalho, i + 1));
        }
        let Some((chave, valor)) = linha.split_once(':') else {
            continue;
        };
        let valor = valor.trim();
        match chave.trim() {
            "teto_tokens" => {
                let teto = valor
                    .parse::<u32>()
                    .map_err(|_| ErroContrato::Cabecalho(format!("teto_tokens: {valor}")))?;
                cabecalho.teto_tokens = Some(teto);
            }
            "ao_estourar" => {
                let modo = match valor {
                    "bloquear" => AoEstourar::Bloquear,
                    "avisar" => AoEstourar::Avisar,
                    _ => return Err(ErroContrato::Cabecalho(format!("ao_estourar: {valor}"))),
                };
                cabecalho.ao_estourar = Some(modo);
            }
            _ => {}
        }
    }
    Err(ErroContrato::Cabecalho(
        "cabeçalho sem o `---` de fechamento".to_string(),
    ))
}

pub fn ler(texto: &str) -> Result<Contrato, ErroContrato> {
    let linhas: Vec<&str> = texto.lines().collect();
    let (cabecalho, inicio) = ler_cabecalho(&linhas)?;

    let mut titulo = String::new();
    let mut secao = String::new();
    let mut entradas = Vec::new();
    let mut nao_carregar = Vec::new();
    let mut saidas = Vec::new();
    let mut processo = Vec::new();
    let mut checagem = Vec::new();

    for linha in &linhas[inicio..] {
        if let Some(nome) = nome_secao(linha) {
            secao = nome;
            continue;
        }
        if titulo.is_empty() {
            if let Some(resto) = linha.strip_prefix("# ") {
                titulo = resto.trim().to_string();
                continue;
            }
        }
        match secao.as_str() {
            "entradas" => entradas.extend(item_de_lista(linha)),
            "nao carregue" => nao_carregar.extend(item_de_lista(linha)),
            "saidas" => saidas.extend(item_de_lista(linha)),
            "processo" => processo.push(*linha),
            "checagem" => checagem.push(*linha),
            _ => {}
        }
    }

    let processo = texto_da_secao(&processo);
    if processo.is_empty() {
        return Err(ErroContrato::FaltaSecao("processo"));
    }
    let checagem = texto_da_secao(&checagem);
    if checagem.is_empty() {
        return Err(ErroContrato::FaltaSecao("checagem"));
    }
    if let Some(absoluto) = entradas.iter().chain(&saidas).find(|c| e_absoluto(c)) {
        return Err(ErroContrato::CaminhoAbsoluto(absoluto.clone()));
    }

    Ok(Contrato {
        titulo,
        entradas,
        nao_carregar,
        processo,
        saidas,
        checagem,
        teto_tokens: cabecalho.teto_tokens.unwrap_or(TETO_PADRAO),
        ao_estourar: cabecalho.ao_estourar.unwrap_or_default(),
    })
}

/// Normaliza um caminho relativo: troca `\` por `/`, resolve `.` e `..` só no
/// texto (sem tocar o disco), tira `./` do começo. `..` além do começo fica
/// como `..` no começo. Caminho que começa com `/` continua começando com `/`.
pub fn normalizar(caminho: &str) -> String {
    // O Windows devolve caminho canônico com `\\?\` na frente; o modelo escreve sem ele.
    let caminho = caminho.strip_prefix(r"\\?\").unwrap_or(caminho);
    let caminho = caminho.replace('\\', "/");
    let mut partes: Vec<&str> = Vec::new();
    for parte in caminho.split('/') {
        match parte {
            "" | "." => {}
            ".." if partes.last().is_some_and(|ultima| *ultima != "..") => {
                partes.pop();
            }
            outra => partes.push(outra),
        }
    }
    let juntas = partes.join("/");
    // Caminho absoluto (F45.2) guarda a barra do começo.
    if caminho.starts_with('/') {
        format!("/{juntas}")
    } else {
        juntas
    }
}

/// O padrão (já normalizado) casa com o caminho (já normalizado): igual, pasta que o
/// contém ou glob.
pub fn casa(padrao: &str, caminho: &str) -> bool {
    // Windows e macOS não diferenciam maiúsculas no nome de arquivo (`C:` ou `c:`).
    let sem_caixa = cfg!(any(windows, target_os = "macos"));
    let (padrao, caminho) = if sem_caixa {
        (padrao.to_lowercase(), caminho.to_lowercase())
    } else {
        (padrao.to_string(), caminho.to_string())
    };
    let (padrao, caminho) = (padrao.as_str(), caminho.as_str());
    if padrao == caminho || caminho.starts_with(&format!("{padrao}/")) {
        return true;
    }
    let opcoes = glob::MatchOptions {
        case_sensitive: !cfg!(any(windows, target_os = "macos")),
        require_literal_separator: true,
        require_literal_leading_dot: false,
    };
    glob::Pattern::new(padrao).is_ok_and(|p| p.matches_with(caminho, opcoes))
}

/// Todo texto dentro dos argumentos (recursivo em objetos e listas).
fn textos_de<'a>(valor: &'a serde_json::Value, textos: &mut Vec<&'a str>) {
    match valor {
        serde_json::Value::String(t) => textos.push(t),
        serde_json::Value::Array(itens) => itens.iter().for_each(|v| textos_de(v, textos)),
        serde_json::Value::Object(campos) => campos.values().for_each(|v| textos_de(v, textos)),
        _ => {}
    }
}

/// O texto inteiro e cada pedaço dele que parece caminho (tem `/`, `\\` ou `.`).
fn candidatos(texto: &str) -> impl Iterator<Item = &str> {
    let separador =
        |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '=' | '<' | '>' | '|' | ';');
    std::iter::once(texto)
        .chain(texto.split(separador))
        .filter(|p| p.contains(['/', '\\', '.']))
}

/// F45.2: devolve o primeiro caminho citado nos argumentos (direto, ou dentro de um comando
/// de shell) que casa com um dos `padroes` (já absolutos e normalizados, com `/`). Caminho
/// relativo é tomado a partir de `pasta`; sem ela, é comparado como veio.
pub fn chamada_bloqueada(
    padroes: &[String],
    argumentos: &serde_json::Value,
    pasta: Option<&Path>,
) -> Option<String> {
    if padroes.is_empty() {
        return None;
    }
    let mut textos = Vec::new();
    textos_de(argumentos, &mut textos);
    let base = pasta.map(|p| normalizar(&p.to_string_lossy()));
    for candidato in textos.into_iter().flat_map(candidatos) {
        let caminho = match &base {
            Some(base) if !e_absoluto(candidato) => normalizar(&format!("{base}/{candidato}")),
            _ => normalizar(candidato),
        };
        if padroes.iter().any(|padrao| casa(padrao, &caminho)) {
            return Some(caminho);
        }
    }
    None
}

/// F45.2: tira do resultado de uma ferramenta as linhas que começam por um caminho de
/// "não carregue" (busca devolve `caminho:linha: texto`; listagem devolve só o caminho).
/// Cada prefixo do primeiro pedaço da linha que termina antes de um `:` é testado, para
/// aceitar `C:\pasta\a.md:3: texto` no Windows. Devolve quantas linhas saíram.
pub fn filtrar_linhas(padroes: &[String], texto: &mut String, pasta: Option<&Path>) -> usize {
    if padroes.is_empty() {
        return 0;
    }
    let base = pasta.map(|p| normalizar(&p.to_string_lossy()));
    let barrada = |linha: &str| {
        let Some(pedaco) = linha.split_whitespace().next() else {
            return false;
        };
        let cortes = pedaco
            .match_indices(':')
            .map(|(i, _)| &pedaco[..i])
            .chain(std::iter::once(pedaco));
        cortes.filter(|c| !c.is_empty()).any(|c| {
            let caminho = match &base {
                Some(base) if !e_absoluto(c) => normalizar(&format!("{base}/{c}")),
                _ => normalizar(c),
            };
            padroes.iter().any(|padrao| casa(padrao, &caminho))
        })
    };
    // Busca agrupada por arquivo (`rg --heading`): o caminho vem sozinho numa linha e as
    // linhas achadas vêm depois como `12:texto` ou `12-texto`; elas saem junto do caminho.
    let linha_do_grupo = |linha: &str| {
        let digitos = linha.chars().take_while(char::is_ascii_digit).count();
        digitos > 0 && matches!(linha[digitos..].chars().next(), Some(':' | '-'))
    };
    let antes = texto.lines().count();
    let mut no_grupo_barrado = false;
    let mut mantidas: Vec<&str> = Vec::new();
    for linha in texto.lines() {
        if no_grupo_barrado && linha_do_grupo(linha) {
            continue;
        }
        no_grupo_barrado = barrada(linha);
        if !no_grupo_barrado {
            mantidas.push(linha);
        }
    }
    let fora = antes - mantidas.len();
    if fora > 0 {
        *texto = mantidas.join("\n");
    }
    fora
}

impl Contrato {
    /// O padrão de "não carregue" casa com `caminho` (relativo à pasta da
    /// etapa, com `/`).
    pub fn excluido(&self, caminho: &str) -> bool {
        let caminho = normalizar(caminho);
        self.nao_carregar
            .iter()
            .any(|padrao| casa(&normalizar(padrao), &caminho))
    }

    /// Lê as entradas (relativas a `pasta_etapa`) e monta o bloco. `raiz` é a
    /// pasta do projeto: nenhuma entrada pode sair dela (link simbólico para
    /// fora conta como fora).
    pub fn montar(&self, raiz: &Path, pasta_etapa: &Path) -> Result<ContextoEtapa, ErroContrato> {
        let raiz = raiz
            .canonicalize()
            .map_err(|erro| ErroContrato::Leitura(raiz.display().to_string(), erro.to_string()))?;
        let lidas = self
            .entradas
            .iter()
            .map(|entrada| self.ler_entrada(&raiz, pasta_etapa, entrada))
            .collect::<Result<Vec<_>, _>>()?;

        let texto = self.bloco(&lidas);
        let tokens_estimados = (texto.chars().count() as u32).div_ceil(4);
        let estourou = tokens_estimados > self.teto_tokens;
        if estourou && self.ao_estourar == AoEstourar::Bloquear {
            return Err(ErroContrato::Teto {
                usados: tokens_estimados,
                teto: self.teto_tokens,
            });
        }
        Ok(ContextoEtapa {
            texto,
            entradas: lidas,
            tokens_estimados,
            estourou,
        })
    }

    fn ler_entrada(
        &self,
        raiz: &Path,
        pasta_etapa: &Path,
        entrada: &str,
    ) -> Result<EntradaLida, ErroContrato> {
        if self.excluido(entrada) {
            return Err(ErroContrato::EntradaExcluida(entrada.to_string()));
        }
        let leitura =
            |erro: std::io::Error| ErroContrato::Leitura(entrada.to_string(), erro.to_string());
        let caminho = pasta_etapa.join(entrada).canonicalize().map_err(leitura)?;
        if !caminho.starts_with(raiz) {
            return Err(ErroContrato::ForaDaRaiz(entrada.to_string()));
        }
        let texto = std::fs::read_to_string(&caminho).map_err(leitura)?;
        Ok(EntradaLida {
            caminho: entrada.to_string(),
            texto,
        })
    }

    fn bloco(&self, lidas: &[EntradaLida]) -> String {
        let mut texto = format!(
            "<contrato-da-etapa titulo=\"{}\">\n## Processo\n{}\n",
            self.titulo, self.processo
        );
        if !self.saidas.is_empty() {
            texto.push_str("\n## Saídas esperadas\n");
            for saida in &self.saidas {
                texto.push_str(&format!("- {saida}\n"));
            }
        }
        texto.push_str(&format!(
            "\n## Checagem\n{}\n</contrato-da-etapa>\n",
            self.checagem
        ));
        for lida in lidas {
            texto.push_str(&format!(
                "<entrada caminho=\"{}\">\n{}\n</entrada>\n",
                lida.caminho, lida.texto
            ));
        }
        texto
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    const EXEMPLO: &str = "---
teto_tokens: 8000
ao_estourar: bloquear
---
# Etapa 02 — rascunho

## Entradas
- ../01-pesquisa/output/notas.md
- referencias/estilo.md

## Não carregue
- ../01-pesquisa/rascunhos/**
- segredos.md

## Processo
Texto livre (várias linhas) dizendo o que fazer.

## Saídas
- output/rascunho.md

## Checagem
Texto livre: como a etapa é conferida. A etapa grava check.md com `pass` ou `fail: motivo` na primeira linha.
";

    #[test]
    fn filtra_linhas_de_busca_e_listagem_barradas() {
        let padroes = vec!["/raiz/segredos".to_string(), "/raiz/*.env".to_string()];
        let mut texto = "docs/a.md:3: ok\nsegredos/chave.txt:1: XYZ\n/raiz/segredos/b.md:2: W\n\
                         segredos/c.md\n.env:1: K=1\ndocs/b.md"
            .to_string();
        let fora = filtrar_linhas(&padroes, &mut texto, Some(Path::new("/raiz")));
        assert_eq!(fora, 4);
        assert_eq!(texto, "docs/a.md:3: ok\ndocs/b.md");
        let mut agrupado = "segredos/chave.txt\n1:XYZ\n2-ABC\ndocs/a.md\n3:ok".to_string();
        assert_eq!(
            filtrar_linhas(&padroes, &mut agrupado, Some(Path::new("/raiz"))),
            3
        );
        assert_eq!(agrupado, "docs/a.md\n3:ok");
        let mut intacto = "nada a ver".to_string();
        assert_eq!(filtrar_linhas(&[], &mut intacto, None), 0);
        assert_eq!(intacto, "nada a ver");
    }

    fn contrato(entradas: &[&str], nao_carregar: &[&str]) -> Contrato {
        Contrato {
            titulo: "t".to_string(),
            entradas: entradas.iter().map(|e| e.to_string()).collect(),
            nao_carregar: nao_carregar.iter().map(|e| e.to_string()).collect(),
            processo: "processe".to_string(),
            saidas: Vec::new(),
            checagem: "confira".to_string(),
            teto_tokens: TETO_PADRAO,
            ao_estourar: AoEstourar::Avisar,
        }
    }

    #[test]
    fn le_o_exemplo_completo() {
        let esperado = Contrato {
            titulo: "Etapa 02 — rascunho".to_string(),
            entradas: vec![
                "../01-pesquisa/output/notas.md".to_string(),
                "referencias/estilo.md".to_string(),
            ],
            nao_carregar: vec![
                "../01-pesquisa/rascunhos/**".to_string(),
                "segredos.md".to_string(),
            ],
            processo: "Texto livre (várias linhas) dizendo o que fazer.".to_string(),
            saidas: vec!["output/rascunho.md".to_string()],
            checagem: "Texto livre: como a etapa é conferida. A etapa grava check.md com `pass` ou `fail: motivo` na primeira linha.".to_string(),
            teto_tokens: 8000,
            ao_estourar: AoEstourar::Bloquear,
        };
        assert_eq!(ler(EXEMPLO), Ok(esperado));
    }

    #[test]
    fn sem_frontmatter_usa_padroes() {
        let lido = ler("## Processo\nfaça\n\n## Checagem\nconfira\n");
        let lido = lido.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(lido.teto_tokens, 8000);
        assert_eq!(lido.ao_estourar, AoEstourar::Avisar);
    }

    #[test]
    fn falta_checagem_da_erro() {
        assert_eq!(
            ler("## Processo\nfaça\n"),
            Err(ErroContrato::FaltaSecao("checagem"))
        );
    }

    #[test]
    fn entrada_absoluta_da_erro() {
        let texto = "## Entradas\n- /etc/passwd\n\n## Processo\nfaça\n\n## Checagem\nconfira\n";
        assert_eq!(
            ler(texto),
            Err(ErroContrato::CaminhoAbsoluto("/etc/passwd".to_string()))
        );
    }

    #[test]
    fn monta_so_as_entradas_declaradas() -> Result<(), Box<dyn std::error::Error>> {
        let tmp = tempfile::tempdir()?;
        let etapa = tmp.path().join("etapa");
        std::fs::create_dir_all(&etapa)?;
        std::fs::write(etapa.join("a.md"), "conteudo do a")?;
        std::fs::write(etapa.join("b.md"), "conteudo do b")?;

        let montado = contrato(&["a.md"], &[]).montar(tmp.path(), &etapa)?;
        assert!(montado.texto.contains("conteudo do a"));
        assert!(!montado.texto.contains("conteudo do b"));
        Ok(())
    }

    #[test]
    fn entrada_excluida_nunca_e_lida() -> Result<(), Box<dyn std::error::Error>> {
        let tmp = tempfile::tempdir()?;
        let etapa = tmp.path().join("02");
        std::fs::create_dir_all(tmp.path().join("01/rascunhos"))?;
        std::fs::create_dir_all(&etapa)?;
        std::fs::write(tmp.path().join("01/rascunhos/x.md"), "segredo")?;

        let resultado =
            contrato(&["../01/rascunhos/x.md"], &["../01/rascunhos/**"]).montar(tmp.path(), &etapa);
        assert_eq!(
            resultado,
            Err(ErroContrato::EntradaExcluida(
                "../01/rascunhos/x.md".to_string()
            ))
        );
        Ok(())
    }

    #[test]
    fn entrada_que_sai_da_raiz_da_erro() -> Result<(), Box<dyn std::error::Error>> {
        let tmp = tempfile::tempdir()?;
        let proj = tmp.path().join("proj");
        std::fs::create_dir_all(proj.join("etapa"))?;
        std::fs::write(tmp.path().join("fora.md"), "fora")?;

        let resultado = contrato(&["../../fora.md"], &[]).montar(&proj, &proj.join("etapa"));
        assert_eq!(
            resultado,
            Err(ErroContrato::ForaDaRaiz("../../fora.md".to_string()))
        );
        Ok(())
    }

    #[test]
    fn edicao_da_saida_anterior_chega_na_etapa_seguinte() -> Result<(), Box<dyn std::error::Error>>
    {
        let tmp = tempfile::tempdir()?;
        let saida = tmp.path().join("01/output/r.md");
        std::fs::create_dir_all(tmp.path().join("01/output"))?;
        std::fs::create_dir_all(tmp.path().join("02"))?;
        std::fs::write(&saida, "v1")?;
        std::fs::write(&saida, "v2 corrigida")?;

        let montado =
            contrato(&["../01/output/r.md"], &[]).montar(tmp.path(), &tmp.path().join("02"))?;
        assert!(montado.texto.contains("v2 corrigida"));
        assert!(!montado.texto.contains("v1"));
        Ok(())
    }

    #[test]
    fn teto_bloquear_e_avisar() -> Result<(), Box<dyn std::error::Error>> {
        let tmp = tempfile::tempdir()?;
        let mut base = contrato(&[], &[]);
        base.teto_tokens = 10;

        base.ao_estourar = AoEstourar::Bloquear;
        let bloqueado = base.montar(tmp.path(), tmp.path());
        assert!(matches!(
            bloqueado,
            Err(ErroContrato::Teto { teto: 10, .. })
        ));

        base.ao_estourar = AoEstourar::Avisar;
        assert!(base.montar(tmp.path(), tmp.path())?.estourou);
        Ok(())
    }

    #[test]
    fn chamada_bloqueada_acha_o_caminho_excluido() {
        let padroes = vec!["/proj/01/rascunhos/**".to_string()];
        let pasta = Some(Path::new("/proj/02"));
        let casos = [
            (
                json!({"caminho": "/proj/01/rascunhos/x.md"}),
                None,
                Some("/proj/01/rascunhos/x.md"),
            ),
            (
                json!({"comando": "cat ../01/rascunhos/x.md | wc"}),
                pasta,
                Some("/proj/01/rascunhos/x.md"),
            ),
            (
                json!({"lista": [{"c": "../02/../01/rascunhos/y.md"}]}),
                pasta,
                Some("/proj/01/rascunhos/y.md"),
            ),
            (json!({"caminho": "../01/output/r.md"}), pasta, None),
        ];
        for (argumentos, pasta, esperado) in casos {
            assert_eq!(
                chamada_bloqueada(&padroes, &argumentos, pasta).as_deref(),
                esperado,
                "{argumentos}"
            );
        }
    }

    /// O teste com modelo real achou: no Windows a pasta da execução vem canônica, com
    /// `\\?\` na frente, e o caminho relativo pedido pelo modelo escapava do padrão.
    #[test]
    fn pasta_canonica_do_windows_nao_deixa_escapar() {
        let padroes = vec!["C:/proj/etapas/02/isca.md".to_string()];
        let pasta = Path::new(r"\\?\C:\proj");
        let argumentos = json!({"caminho": "etapas/02/isca.md"});
        assert_eq!(
            chamada_bloqueada(&padroes, &argumentos, Some(pasta)).as_deref(),
            Some("C:/proj/etapas/02/isca.md")
        );
    }

    #[test]
    fn excluido_casa_pasta_glob_e_igual() {
        let casos = [
            ("segredos.md", "segredos.md", true),
            ("a/b", "a/b/c.md", true),
            ("a/*.md", "a/x.md", true),
            ("a/*.md", "a/b/x.md", false),
            ("./a/../s.md", "s.md", true),
        ];
        for (padrao, caminho, esperado) in casos {
            assert_eq!(
                contrato(&[], &[padrao]).excluido(caminho),
                esperado,
                "{padrao} x {caminho}"
            );
        }
    }
}
