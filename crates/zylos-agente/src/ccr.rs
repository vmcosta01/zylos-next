//! CCR — "comprime no fio, recupera sem perda".
//!
//! Quando uma ferramenta devolve uma saída maior que o limite, o texto inteiro
//! vai para um depósito por hash (sha256 truncado) e o modelo recebe uma visão
//! compacta com um marcador `<<ccr:HASH>>`. O modelo pede trechos exatos com a
//! ferramenta `contexto.recuperar`, sem perder nenhuma informação.

use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use zylos_pensar::conversa::{Mensagem, Parte};

/// TTL padrão do depósito: janela OCIOSA de 30 minutos.
pub const TTL_PADRAO: Duration = Duration::from_secs(30 * 60);

/// Vida máxima absoluta: 8 × TTL desde a inserção, mesmo com leituras.
pub const MULTIPLICADOR_VIDA_MAX: u32 = 8;

/// 57.8: teto de bytes do depósito; acima dele sai o menos usado que nenhuma execução viva
/// segura.
pub const TETO_BYTES: usize = 500 * 1024 * 1024;

/// 57.8: o que uma execução viva segura não expira, mas um dono esquecido (execução que caiu
/// sem `soltar`) não segura para sempre.
pub const VIDA_SEGURADA: Duration = Duration::from_secs(24 * 60 * 60);

/// Quantas inserções entre varreduras de expiração.
const VARREDURA_A_CADA: u64 = 64;

/// Tamanho máximo das linhas na visão compacta.
const LARGURA_LINHA_VISAO: usize = 300;

/// Quantas linhas de erro/aviso aparecem na visão.
const MAX_LINHAS_ERRO_VISAO: usize = 60;

// ---------- chave e marcador ----------

/// Chave: sha256 do texto, primeiros 24 caracteres hex (96 bits).
pub fn chave(texto: &str) -> String {
    let dig = Sha256::digest(texto.as_bytes());
    let hex: String = dig.iter().map(|b| format!("{:02x}", b)).collect();
    hex[..24].to_string()
}

/// Marcador fixo no fio: `<<ccr:H>>`.
pub fn marcador(chave: &str) -> String {
    format!("<<ccr:{}>>", chave)
}

/// Acha marcadores num texto.
pub fn marcadores_em(texto: &str) -> Vec<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"<<ccr:([0-9a-f]{24})>>").expect("regex fixa"));
    re.captures_iter(texto).map(|c| c[1].to_string()).collect()
}

/// Algum resultado de ferramenta à vista do modelo tem marcador?
pub fn tem_marcador(mensagens: &[Mensagem]) -> bool {
    mensagens.iter().any(|m| match m {
        Mensagem::ResultadoFerramenta { partes, .. } => partes
            .iter()
            .any(|p| matches!(p, Parte::Texto { texto } if !marcadores_em(texto).is_empty())),
        _ => false,
    })
}

// ---------- depósito em memória ----------

#[derive(Clone)]
struct Entrada {
    texto: String,
    inserido: Instant,
    ultimo_uso: Instant,
    /// Execuções vivas que citam esta saída (57.8).
    donos: HashSet<String>,
}

impl Entrada {
    fn nova(texto: &str, agora: Instant) -> Self {
        Self {
            texto: texto.to_string(),
            inserido: agora,
            ultimo_uso: agora,
            donos: HashSet::new(),
        }
    }

    /// Segurada por execução viva: só a vida de [`VIDA_SEGURADA`]; solta: janela ociosa
    /// `ttl` e vida máxima 8 × `ttl`.
    fn viva(&self, agora: Instant, ttl: Duration) -> bool {
        let idade = agora.duration_since(self.inserido);
        if !self.donos.is_empty() {
            return idade <= VIDA_SEGURADA;
        }
        idade <= ttl * MULTIPLICADOR_VIDA_MAX && agora.duration_since(self.ultimo_uso) <= ttl
    }
}

/// Depósito em memória. Guardar é idempotente (mesma chave = mesmo texto).
pub struct DepositoMemoria {
    mapa: Mutex<HashMap<String, Entrada>>,
    ttl: Duration,
    insercoes: Mutex<u64>,
    teto_bytes: usize,
}

impl DepositoMemoria {
    pub fn novo() -> Self {
        Self::com_ttl(TTL_PADRAO)
    }

    pub fn com_ttl(ttl: Duration) -> Self {
        Self {
            mapa: Mutex::new(HashMap::new()),
            ttl,
            insercoes: Mutex::new(0),
            teto_bytes: TETO_BYTES,
        }
    }

    /// Outro teto de bytes (testes).
    pub fn com_teto(mut self, bytes: usize) -> Self {
        self.teto_bytes = bytes;
        self
    }

    fn travar(&self) -> std::sync::MutexGuard<'_, HashMap<String, Entrada>> {
        match self.mapa.lock() {
            Ok(m) => m,
            Err(e) => e.into_inner(),
        }
    }

    /// Remove entradas expiradas; a vida máxima absoluta é 8 × TTL desde a inserção.
    fn varrer(&self, agora: Instant) {
        let mut mapa = match self.mapa.lock() {
            Ok(m) => m,
            Err(e) => e.into_inner(),
        };
        let chaves_mortas: Vec<String> = mapa
            .iter()
            .filter(|(_, e)| !e.viva(agora, self.ttl))
            .map(|(k, _)| k.clone())
            .collect();
        for k in chaves_mortas {
            mapa.remove(&k);
        }
    }
}

impl Default for DepositoMemoria {
    fn default() -> Self {
        Self::novo()
    }
}

impl Deposito for DepositoMemoria {
    /// Guardar é idempotente: mesma chave reinicia a janela ociosa, mas mantém a hora
    /// da primeira inserção (a vida máxima de 8 × TTL não se estende regravando).
    fn guardar_em(&self, chave: &str, texto: &str, agora: Instant) {
        let mut mapa = match self.mapa.lock() {
            Ok(m) => m,
            Err(e) => e.into_inner(),
        };
        match mapa.get_mut(chave) {
            Some(e) if e.viva(agora, self.ttl) => {
                e.texto = texto.to_string();
                e.ultimo_uso = agora;
            }
            _ => {
                mapa.insert(chave.to_string(), Entrada::nova(texto, agora));
            }
        }
        // 57.8: acima do teto, sai o menos usado que ninguém segura (nunca o que acabou de
        // entrar nem o de uma execução viva).
        let mut total: usize = mapa.values().map(|e| e.texto.len()).sum();
        while total > self.teto_bytes {
            let Some(k) = mapa
                .iter()
                .filter(|(k, e)| k.as_str() != chave && e.donos.is_empty())
                .min_by_key(|(_, e)| e.ultimo_uso)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            if let Some(e) = mapa.remove(&k) {
                total -= e.texto.len();
            }
        }
        drop(mapa);
        let mut n = match self.insercoes.lock() {
            Ok(m) => m,
            Err(e) => e.into_inner(),
        };
        *n += 1;
        if *n % VARREDURA_A_CADA == 0 {
            self.varrer(agora);
        }
    }

    /// Expirados são removidos na leitura (preguiçoso). Cada leitura bem-sucedida
    /// reinicia a janela ociosa.
    fn ler_em(&self, chave: &str, agora: Instant) -> Option<String> {
        let mut mapa = match self.mapa.lock() {
            Ok(m) => m,
            Err(e) => e.into_inner(),
        };
        let morta = match mapa.get(chave) {
            None => true,
            Some(e) => !e.viva(agora, self.ttl),
        };
        if morta {
            mapa.remove(chave);
            return None;
        }
        let e = mapa.get_mut(chave).expect("chave existe, checado acima");
        e.ultimo_uso = agora;
        Some(e.texto.clone())
    }

    /// Quantas entradas vivas (não expiradas) há agora.
    fn tamanho(&self) -> usize {
        let mapa = match self.mapa.lock() {
            Ok(m) => m,
            Err(e) => e.into_inner(),
        };
        mapa.len()
    }

    fn ttl(&self) -> Duration {
        self.ttl
    }

    fn segurar(&self, dono: &str, chaves: &[String]) {
        let agora = Instant::now();
        let mut mapa = self.travar();
        for c in chaves {
            // Só segura o que ainda vale: uma saída já vencida não ganha vida nova.
            if let Some(e) = mapa.get_mut(c).filter(|e| e.viva(agora, self.ttl)) {
                e.donos.insert(dono.to_string());
            }
        }
    }

    fn soltar(&self, dono: &str) {
        let agora = Instant::now();
        let mut mapa = self.travar();
        for e in mapa.values_mut() {
            // Solta a partir de agora: a janela ociosa recomeça.
            if e.donos.remove(dono) && e.donos.is_empty() {
                e.ultimo_uso = agora;
            }
        }
    }
}

/// Depósito: guardar é idempotente; TTL é janela OCIOSA; vida máxima 8 × TTL.
pub trait Deposito: Send + Sync {
    fn guardar_em(&self, chave: &str, texto: &str, agora: Instant);
    fn ler_em(&self, chave: &str, agora: Instant) -> Option<String>;
    fn tamanho(&self) -> usize;
    /// Janela ociosa deste depósito (para as mensagens de expiração).
    fn ttl(&self) -> Duration {
        TTL_PADRAO
    }
    /// 57.8: a execução `dono` (viva) cita estas saídas: elas não expiram nem saem pelo teto
    /// até [`Deposito::soltar`].
    fn segurar(&self, _dono: &str, _chaves: &[String]) {}
    /// A execução `dono` acabou: o que ela segurava volta à regra comum.
    fn soltar(&self, _dono: &str) {}
}

// ---------- compactação ----------

/// Visão compacta para o modelo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compactado {
    pub texto: String,
    pub chave: String,
    pub original_chars: usize,
    pub linhas: usize,
}

/// Regex de sinal de erro/aviso, sem diferenciar maiúsculas.
fn regex_erro() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)error|erro|falh|fail|panic|exception|traceback|fatal|warn|aviso|denied|negad",
        )
        .expect("regex fixa")
    })
}

/// Corta uma linha longa a 300 caracteres, com reticências.
fn cortar_linha(linha: &str) -> String {
    if linha.chars().count() <= LARGURA_LINHA_VISAO {
        linha.to_string()
    } else {
        let corte: String = linha.chars().take(LARGURA_LINHA_VISAO).collect();
        format!("{}…", corte)
    }
}

/// Acima disto (bytes), pedir por linha não serve: um JSON inteiro numa linha só sempre volta
/// cortado no mesmo ponto. O caminho é `a_partir_de` (defeito 335).
const LINHA_ENORME: usize = 4_000;

/// O trecho repetido do comando de recuperação: `contexto.recuperar {"chave": ...} ou {...}`,
/// por linhas ou, quando `texto` tem linha enorme, por bytes.
pub(crate) fn comando_recuperar(chave: &str, texto: &str) -> String {
    let faixa = if texto.lines().any(|l| l.len() > LINHA_ENORME) {
        "\"a_partir_de\": 0"
    } else {
        "\"de\": 1, \"ate\": 200"
    };
    format!(
        "contexto.recuperar {{\"chave\": \"{chave}\", {faixa}}} ou {{\"chave\": \"{chave}\", \"busca\": \"texto\"}}"
    )
}

/// Se `texto` tem mais que `limite` caracteres: guarda o original e devolve a
/// visão compacta; senão None (o texto vai como está). Todo-erro não compacta.
pub fn compactar(
    texto: &str,
    limite: usize,
    deposito: &dyn Deposito,
    agora: Instant,
) -> Option<Compactado> {
    if texto.chars().count() <= limite {
        return None;
    }

    if let Some(amostra) = zylos_ferramentas::corte::busca(texto, limite) {
        let chave = chave(texto);
        deposito.guardar_em(&chave, texto, agora);
        let total = texto.lines().count();
        let visao = format!(
            "{amostra}\n[lista inteira guardada: {total} linhas. Marcador {}. Veja o resto com {}]",
            marcador(&chave),
            comando_recuperar(&chave, texto),
        );
        return Some(Compactado {
            texto: visao,
            chave,
            original_chars: texto.chars().count(),
            linhas: total,
        });
    }

    let linhas: Vec<&str> = separar_linhas(texto);
    let total = linhas.len();

    let com_erro: Vec<usize> = (0..total)
        .filter(|&i| regex_erro().is_match(linhas[i]))
        .collect();

    // Todo-erro = manter inteiro (o laço aplica o corte antigo). Perder erro real
    // é falha; manter demais é aceitável.
    if com_erro.len() * 2 > total {
        return None;
    }

    let chave = chave(texto);
    deposito.guardar_em(&chave, texto, agora);

    let cabecalho = format!(
        "[saída grande guardada sem perda: {} linhas, {} caracteres. Marcador {}. Peça trechos exatos com {}]",
        total,
        texto.chars().count(),
        marcador(&chave),
        comando_recuperar(&chave, texto),
    );

    let mut partes: Vec<String> = vec![cabecalho];

    // Primeiras 40 linhas, marcador de omissão, últimas 20 (se couber).
    const PRIMEIRAS: usize = 40;
    const ULTIMAS: usize = 20;
    if total > PRIMEIRAS + ULTIMAS {
        for (i, l) in linhas.iter().enumerate().take(PRIMEIRAS) {
            partes.push(format!("linha {}: {}", i + 1, cortar_linha(l)));
        }
        partes.push(format!(
            "… (linhas {}–{} omitidas) …",
            PRIMEIRAS + 1,
            total - ULTIMAS
        ));
        for (i, l) in linhas.iter().enumerate().skip(total - ULTIMAS) {
            partes.push(format!("linha {}: {}", i + 1, cortar_linha(l)));
        }
    } else {
        for (i, l) in linhas.iter().enumerate() {
            partes.push(format!("linha {}: {}", i + 1, cortar_linha(l)));
        }
    }

    // F44.4: contagens por molde, raras e extremos quando a saída tem forma repetitiva.
    if let Some(forma) = crate::forma::resumo(texto) {
        partes.push(String::new());
        partes.push(forma);
    }

    // Seção de erros/avisos.
    if !com_erro.is_empty() {
        partes.push(String::new());
        partes.push("Linhas com erro ou aviso (número: texto):".to_string());
        let de_fora = com_erro.len().saturating_sub(MAX_LINHAS_ERRO_VISAO);
        for &i in com_erro.iter().take(MAX_LINHAS_ERRO_VISAO) {
            partes.push(format!("linha {}: {}", i + 1, cortar_linha(linhas[i])));
        }
        if de_fora > 0 {
            partes.push(format!(
                "… mais {} linhas com erro ou aviso ficaram de fora; estão no depósito (peça com contexto.recuperar, chave {}).",
                de_fora, chave
            ));
        }
    }

    let texto_visao = partes.join("\n");
    Some(Compactado {
        texto: texto_visao,
        chave,
        original_chars: texto.chars().count(),
        linhas: total,
    })
}

/// Separa em linhas preservando o '\r' no fim de cada pedaço (CRLF intacto).
/// A última linha sem '\n' conta como linha.
fn separar_linhas(texto: &str) -> Vec<&str> {
    texto.split_inclusive('\n').collect()
}

/// Junta as linhas pedidas exatamente como estavam no original; com números, a
/// primeira recebe o número `de_linha + 1` (posição real no texto).
fn juntar_linhas(linhas: &[&str], de_linha: usize, com_numeros: bool) -> String {
    let mut saida = String::new();
    for (idx, l) in linhas.iter().enumerate() {
        if com_numeros {
            saida.push_str(&format!("linha {}: ", de_linha + idx + 1));
        }
        saida.push_str(l);
    }
    saida
}

// ---------- recuperação ----------

/// Folga para o cabeçalho ou a nota da página dentro de `max_chars`: resposta maior que ele
/// seria cortada de novo pelo laço, e a nota que diz como continuar é o que se perderia.
const CABECALHO_PAGINA: usize = 120;

/// 57.9: a página de `texto` que começa no byte `inicio`, com até `max_chars` (menos o
/// cabeçalho) bytes, cortada no último fim de linha da segunda metade da janela quando há
/// um (senão no último limite de caractere). O cabeçalho diz `bytes a-b de N`; os trechos
/// depois do cabeçalho, juntos em ordem, são o texto exato.
pub fn pagina_bytes(texto: &str, inicio: usize, max_chars: usize) -> Result<String, String> {
    let n = texto.len();
    if inicio > n || !texto.is_char_boundary(inicio) {
        return Err(format!(
            "a_partir_de={inicio} não é um começo de página válido (o texto tem {n} bytes; use o número que a página anterior deu)"
        ));
    }
    let janela = max_chars.saturating_sub(CABECALHO_PAGINA).max(64);
    let mut fim = (inicio + janela).min(n);
    while !texto.is_char_boundary(fim) {
        fim -= 1;
    }
    if fim < n {
        if let Some(q) = texto[inicio..fim].rfind('\n') {
            if q + 1 > janela / 2 {
                fim = inicio + q + 1;
            }
        }
    }
    if fim == inicio && fim < n {
        // Janela menor que um caractere: avança um caractere inteiro.
        fim += texto[inicio..].chars().next().map_or(1, char::len_utf8);
    }
    let cabecalho = if fim < n {
        format!("[bytes {inicio}-{fim} de {n}; continue com a_partir_de={fim}]")
    } else {
        format!("[bytes {inicio}-{fim} de {n}; fim]")
    };
    Ok(format!("{cabecalho}\n{}", &texto[inicio..fim]))
}

/// Quantos bytes de cada lado do que foi achado numa linha enorme.
const EM_VOLTA: usize = 200;

/// O que diz a quem pediu por linha uma saída que tem poucas linhas.
const DICA_BYTES: &str = "Para ler a saída inteira em ordem, peça só com a_partir_de=0";

/// A busca numa linha que não cabe na resposta: os trechos em volta de cada achado, até
/// `max_chars` (a nota final cabe na folga de quem chama), com o byte onde cada um começa (vale em `a_partir_de`).
fn trechos_da_linha(
    linha: &str,
    termo: &str,
    numero: usize,
    comeco: usize,
    max_chars: usize,
) -> String {
    let achados = regex::RegexBuilder::new(&regex::escape(termo))
        .case_insensitive(true)
        .build()
        .map(|re| re.find_iter(linha).map(|m| m.range()).collect::<Vec<_>>())
        .unwrap_or_default();
    // Trechos que se encostam viram um só.
    let mut faixas: Vec<std::ops::Range<usize>> = Vec::new();
    for m in &achados {
        let ini = linha.floor_char_boundary(m.start.saturating_sub(EM_VOLTA));
        let fim = linha.ceil_char_boundary((m.end + EM_VOLTA).min(linha.len()));
        match faixas.last_mut() {
            Some(f) if ini <= f.end => f.end = fim,
            _ => faixas.push(ini..fim),
        }
    }
    let mut saida = format!(
        "[a linha {numero} tem {} bytes e não cabe inteira: só os trechos em volta de cada um dos {} achados; para ler a partir de um deles, use a_partir_de com o byte dele]",
        linha.len(),
        achados.len()
    );
    let mut sobra = max_chars.saturating_sub(saida.chars().count()).max(64);
    for f in faixas {
        let prefixo = format!("\nbyte {}: ", comeco + f.start);
        sobra = sobra.saturating_sub(prefixo.len());
        if sobra == 0 {
            saida.push_str(&format!(
                "\n[há mais achados; continue com a_partir_de={}]",
                comeco + f.start
            ));
            break;
        }
        let trecho: String = linha[f.clone()].chars().take(sobra).collect();
        sobra -= trecho.chars().count();
        saida.push_str(&prefixo);
        saida.push_str(&trecho);
        if trecho.len() < f.len() {
            saida.push_str(&format!(
                "\n[cortado; continue com a_partir_de={}]",
                comeco + f.start + trecho.len()
            ));
            break;
        }
    }
    saida
}

/// Pedido da ferramenta `contexto.recuperar`.
pub fn recuperar(
    pedido: &serde_json::Value,
    deposito: &dyn Deposito,
    agora: Instant,
) -> Result<String, String> {
    recuperar_limitado(pedido, deposito, agora, usize::MAX)
}

/// O que dizer a quem procura no depósito um trecho que nunca esteve nele: o pacote de contexto
/// de código deixa o trecho no arquivo e um marcador com o caminho e as linhas.
pub const DICA_OMITIDO: &str =
    "Para um trecho marcado com \"[omitido: arquivo linhas a-b; ...]\", \
use arquivos.ler com o caminho e as linhas que o próprio marcador traz (ele não tem chave)";

/// Saída que ultrapassa `max_chars` volta cortada com a nota de continuação.
pub fn recuperar_limitado(
    pedido: &serde_json::Value,
    deposito: &dyn Deposito,
    agora: Instant,
    max_chars: usize,
) -> Result<String, String> {
    let chave_pedida = pedido
        .get("chave")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "pedido sem \"chave\"".to_string())?;

    let texto = deposito
        .ler_em(chave_pedida, agora)
        .ok_or_else(|| {
            format!(
                "a saída <<ccr:{}>> não está mais guardada (expirou depois de {} min sem uso) ou nunca esteve; rode a ferramenta de novo. {DICA_OMITIDO}",
                chave_pedida,
                deposito.ttl().as_secs().div_ceil(60)
            )
        })?;

    // 57.9: a saída inteira, em ordem, por bytes.
    if let Some(inicio) = pedido.get("a_partir_de").and_then(|v| v.as_u64()) {
        if ["busca", "de", "ate"]
            .iter()
            .any(|k| pedido.get(*k).is_some())
        {
            return Err("\"a_partir_de\" não combina com \"busca\", \"de\" ou \"ate\"".into());
        }
        return pagina_bytes(&texto, inicio as usize, max_chars);
    }

    let linhas = separar_linhas(&texto);
    let total = linhas.len();

    let max_linhas = pedido
        .get("max_linhas")
        .and_then(|v| v.as_u64())
        .unwrap_or(200)
        .clamp(1, 2000) as usize;

    let busca = pedido.get("busca").and_then(|v| v.as_str());
    let de = pedido.get("de").and_then(|v| v.as_u64());
    let ate = pedido.get("ate").and_then(|v| v.as_u64());

    let mut selecionadas: Vec<usize> = Vec::new();
    let com_numeros;

    if let Some(termo) = busca {
        com_numeros = true;
        if de.is_some() || ate.is_some() {
            return Err("\"busca\" não combina com \"de\"/\"ate\"".to_string());
        }
        let termo = termo.to_lowercase();
        for (i, l) in linhas.iter().enumerate() {
            if l.to_lowercase().contains(&termo) {
                selecionadas.push(i);
            }
        }
        if selecionadas.len() > max_linhas {
            selecionadas.truncate(max_linhas);
        }
    } else {
        com_numeros = false;
        let inicio = de.map(|d| (d as usize).saturating_sub(1)).unwrap_or(0);
        if inicio >= total {
            return Err(format!(
                "intervalo fora do texto: começa na linha {} mas o texto tem {} linhas ({} bytes). {DICA_BYTES}",
                inicio + 1,
                total,
                texto.len()
            ));
        }
        let fim = ate
            .map(|a| (a as usize).min(total))
            .unwrap_or(total.min(inicio + max_linhas));
        if fim <= inicio {
            return Err(format!(
                "intervalo fora do texto: \"ate\" ({}) não passa de \"de\" ({}) dentro de {} linhas",
                ate.unwrap_or(0),
                inicio + 1,
                total
            ));
        }
        selecionadas.extend(inicio..fim.min(inicio + max_linhas));
    }

    if selecionadas.is_empty() {
        return Err(format!("nenhuma linha achada em {total} linhas"));
    }

    let pedacos: Vec<&str> = selecionadas.iter().map(|&i| linhas[i]).collect();
    let saida = if com_numeros {
        // Na busca as linhas não são contíguas: numera cada uma pela posição real.
        pedacos
            .iter()
            .zip(&selecionadas)
            .map(|(l, &i)| juntar_linhas(&[l], i, true))
            .collect::<String>()
    } else {
        juntar_linhas(&pedacos, selecionadas[0], false)
    };

    if saida.chars().count() <= max_chars {
        return Ok(saida);
    }

    // Corta por linhas até caber em max_chars, com nota de continuação.
    let max_chars = max_chars.saturating_sub(CABECALHO_PAGINA).max(64);
    let mut parcial = String::new();
    let mut acumulado = 0usize;
    let mut ate_linha = 0usize;
    for (k, l) in pedacos.iter().enumerate() {
        let pedaco = juntar_linhas(&[l], selecionadas[k], com_numeros);
        let custo = pedaco.chars().count();
        if acumulado + custo > max_chars {
            if k == 0 {
                // Uma linha só já passa do limite.
                let i = selecionadas[0];
                let comeco: usize = linhas[..i].iter().map(|l| l.len()).sum();
                return Ok(match busca {
                    Some(termo) => trechos_da_linha(l, termo, i + 1, comeco, max_chars),
                    None => {
                        let parcial: String = l.chars().take(max_chars).collect();
                        format!(
                            "{parcial}\n[a linha {} foi cortada em {max_chars} caracteres; continue com a_partir_de={}]",
                            i + 1,
                            comeco + parcial.len()
                        )
                    }
                });
            }
            break;
        }
        parcial.push_str(&pedaco);
        acumulado += custo;
        ate_linha = k + 1;
    }
    let mostradas_de = selecionadas[0] + 1;
    let mostradas_ate = selecionadas[ate_linha - 1] + 1;
    match selecionadas.get(ate_linha) {
        Some(&prox) => Ok(format!(
            "{}\n[mostrando as linhas {}–{}; peça de={} para continuar]",
            parcial,
            mostradas_de,
            mostradas_ate,
            prox + 1
        )),
        None => Ok(parcial),
    }
}

// ---------- esquema da ferramenta ----------

/// Nome da ferramenta no registro.
pub const NOME_FERRAMENTA: &str = "contexto.recuperar";

/// Esquema JSON da ferramenta para o registro de ferramentas.
pub fn esquema() -> serde_json::Value {
    serde_json::json!({
        "nome": NOME_FERRAMENTA,
        "descricao": "Recupera trechos exatos de uma saída grande que foi guardada (marcador <<ccr:...>>). Use \"de\"/\"ate\" para linhas ou \"busca\" para procurar texto.",
        "parametros": {
            "type": "object",
            "properties": {
                "chave": {"type": "string", "description": "A chave <<ccr:H>> do marcador"},
                "de": {"type": "integer", "description": "Primeira linha (1 = primeira)"},
                "ate": {"type": "integer", "description": "Última linha (inclusive)"},
                "busca": {"type": "string", "description": "Substring a procurar (sem diferenciar maiúsculas)"},
                "max_linhas": {"type": "integer", "description": "Máximo de linhas (padrão 200, teto 2000)"}
            },
            "required": ["chave"]
        }
    })
}

// ---------- testes ----------

#[cfg(test)]
mod tests {
    use super::*;

    fn agora() -> Instant {
        Instant::now()
    }

    #[test]
    fn marcador_tem_formato_travado() {
        let c = chave("texto qualquer");
        assert_eq!(c.len(), 24);
        assert!(c.chars().all(|ch| ch.is_ascii_hexdigit()));
        assert_eq!(marcador(&c), format!("<<ccr:{}>>", c));
        assert_eq!(
            marcador("0123456789abcdef01234567"),
            "<<ccr:0123456789abcdef01234567>>"
        );
        assert_eq!(marcadores_em(&marcador(&c)), vec![c.clone()]);
        // mesma entrada = mesma chave
        assert_eq!(chave("x"), chave("x"));
        assert_ne!(chave("x"), chave("y"));
    }

    #[test]
    fn log_grande_compacta_e_recupera_intervalo() {
        let deposito = DepositoMemoria::novo();
        let mut log = String::new();
        for i in 1..=5000 {
            if i == 1500 || i == 2500 || i == 3500 {
                log.push_str(&format!("linha {}\n", i));
                log.push_str(&format!("ERROR algo falhou na linha {}\n", i + 1));
            } else {
                log.push_str(&format!("linha {} ok\n", i));
            }
        }
        let t = agora();
        let visao = compactar(&log, 20_000, &deposito, t).expect("deveria compactar");

        assert!(
            visao.texto.chars().count() * 4 < log.chars().count(),
            "visão deve ter < 25% dos caracteres"
        );
        assert!(visao.texto.contains(&marcador(&visao.chave)));
        assert!(visao.texto.contains("ERROR algo falhou na linha 1501"));
        assert!(visao.texto.contains("linha 1501:"));
        assert!(visao.texto.contains("ERROR algo falhou na linha 3501"));

        let pedido = serde_json::json!({"chave": visao.chave, "de": 2500, "ate": 2502});
        let trecho = recuperar(&pedido, &deposito, t).expect("recuperar");
        let esperado: String = log
            .lines()
            .skip(2499)
            .take(3)
            .map(|l| format!("{}\n", l))
            .collect();
        assert_eq!(trecho, esperado);
    }

    #[test]
    fn busca_acha_agulha_no_palheiro() {
        let deposito = DepositoMemoria::novo();
        let mut texto = String::new();
        for n in 0..1000 {
            texto.push_str(&format!("{{\"user_id\": {}, \"nome\": \"igual\"}}\n", n));
        }
        let t = agora();
        let visao = compactar(&texto, 20_000, &deposito, t).expect("deveria compactar");
        let pedido = serde_json::json!({"chave": visao.chave, "busca": "\"user_id\": 456,"});
        let saida = recuperar(&pedido, &deposito, t).expect("recuperar");
        assert!(
            saida.contains("linha 457: {\"user_id\": 456, \"nome\": \"igual\"}"),
            "saída: {}",
            saida
        );
    }

    #[test]
    fn todo_erro_nao_compacta() {
        let deposito = DepositoMemoria::novo();
        let texto: String = (0..1000).map(|_| "ERROR x\n".to_string()).collect();
        assert_eq!(compactar(&texto, 20_000, &deposito, agora()), None);
        assert_eq!(deposito.tamanho(), 0);
    }

    #[test]
    fn texto_pequeno_nao_compacta() {
        let deposito = DepositoMemoria::novo();
        assert_eq!(compactar("curto", 20_000, &deposito, agora()), None);
        assert_eq!(compactar("", 20_000, &deposito, agora()), None);
    }

    #[test]
    fn ttl_ocioso_e_vida_maxima() {
        let deposito = DepositoMemoria::com_ttl(Duration::from_secs(30 * 60));
        let t0 = agora();
        deposito.guardar_em("abc", "conteúdo", t0);

        let t20 = t0 + Duration::from_secs(20 * 60);
        assert!(deposito.ler_em("abc", t20).is_some());

        // a leitura em t20 reiniciou a janela: t0+45min ainda vale
        let t45 = t0 + Duration::from_secs(45 * 60);
        assert!(deposito.ler_em("abc", t45).is_some());

        // sem uso desde t45: em t0+80min expirou
        let t80 = t0 + Duration::from_secs(80 * 60);
        assert!(deposito.ler_em("abc", t80).is_none());

        // vida máxima absoluta: lendo a cada 20 min, some em t0+241min
        deposito.guardar_em("xyz", "outro", t0);
        for min in [20u64, 40, 60, 80, 100, 120, 140, 160, 180, 200, 220, 240].iter() {
            let t = t0 + Duration::from_secs(min * 60);
            assert!(
                deposito.ler_em("xyz", t).is_some(),
                "morreu cedo em {}min",
                min
            );
        }
        let t241 = t0 + Duration::from_secs(241 * 60);
        assert!(deposito.ler_em("xyz", t241).is_none());
    }

    #[test]
    fn visao_tem_a_ultima_linha() {
        let deposito = DepositoMemoria::novo();
        let mut texto = String::new();
        for i in 1..=3000 {
            texto.push_str(&format!("linha de enchimento {}\n", i));
        }
        texto.push_str("FIM DO ARQUIVO");
        let visao = compactar(&texto, 20_000, &deposito, agora()).expect("deveria compactar");
        assert!(
            visao.texto.contains("linha 3001: FIM DO ARQUIVO"),
            "visão: {}",
            visao.texto
        );
    }

    #[test]
    fn recuperar_limitado_corta_com_nota() {
        let deposito = DepositoMemoria::novo();
        let texto: String = (1..=500)
            .map(|i| format!("linha {} com conteúdo razoável\n", i))
            .collect();
        let visao = compactar(&texto, 1000, &deposito, agora()).expect("deveria compactar");
        let pedido = serde_json::json!({"chave": visao.chave});
        let saida =
            recuperar_limitado(&pedido, &deposito, agora(), 200).expect("recuperar_limitado");
        assert!(saida.contains("[mostrando as linhas 1–"));
        assert!(saida.contains("peça de="));
        // termina na nota, não no meio de uma linha sem aviso
        assert!(saida.ends_with("para continuar]"));
    }

    #[test]
    fn chave_expirada_da_erro_claro() {
        let deposito = DepositoMemoria::com_ttl(Duration::from_secs(30 * 60));
        let t0 = agora();
        deposito.guardar_em("k0", "x", t0);
        let pedido = serde_json::json!({"chave": "k0"});
        let t61 = t0 + Duration::from_secs(61 * 60);
        let err = recuperar(&pedido, &deposito, t61).unwrap_err();
        assert!(err.contains("não está mais guardada"));
    }

    #[test]
    fn guardar_e_idempotente() {
        let deposito = DepositoMemoria::novo();
        let t = agora();
        deposito.guardar_em("ch", "mesmo texto", t);
        deposito.guardar_em("ch", "mesmo texto", t);
        assert_eq!(deposito.tamanho(), 1);
        assert_eq!(deposito.ler_em("ch", t).as_deref(), Some("mesmo texto"));
    }

    #[test]
    fn regravar_nao_estende_a_vida_maxima() {
        let deposito = DepositoMemoria::com_ttl(Duration::from_secs(60));
        let t0 = agora();
        deposito.guardar_em("k", "mesmo", t0);
        for s in (50..=450).step_by(50) {
            deposito.guardar_em("k", "mesmo", t0 + Duration::from_secs(s));
        }
        // 8 × 60 s desde a primeira inserção: em 481 s já morreu, mesmo regravando.
        assert!(deposito
            .ler_em("k", t0 + Duration::from_secs(481))
            .is_none());
    }

    #[test]
    fn busca_nao_combina_com_intervalo() {
        let deposito = DepositoMemoria::novo();
        deposito.guardar_em("0123456789abcdef01234567", "a\nb\n", agora());
        let pedido =
            serde_json::json!({"chave": "0123456789abcdef01234567", "busca": "a", "de": 1});
        let erro = recuperar(&pedido, &deposito, agora()).unwrap_err();
        assert!(erro.contains("não combina"));
    }

    #[test]
    fn buscas_diferentes_acham_coisas_diferentes() {
        let deposito = DepositoMemoria::novo();
        let c = "0123456789abcdef01234567";
        deposito.guardar_em(c, "alfa\nbeta\ngama\n", agora());
        let a = recuperar(
            &serde_json::json!({"chave": c, "busca": "alfa"}),
            &deposito,
            agora(),
        )
        .unwrap();
        let g = recuperar(
            &serde_json::json!({"chave": c, "busca": "GAMA"}),
            &deposito,
            agora(),
        )
        .unwrap();
        assert_eq!(a, "linha 1: alfa\n");
        assert_eq!(g, "linha 3: gama\n");
    }

    #[test]
    fn linha_sozinha_maior_que_o_limite_e_cortada() {
        let deposito = DepositoMemoria::novo();
        let c = "0123456789abcdef01234567";
        let enorme = "é".repeat(5000);
        deposito.guardar_em(c, &enorme, agora());
        let saida =
            recuperar_limitado(&serde_json::json!({"chave": c}), &deposito, agora(), 220).unwrap();
        assert!(saida.chars().count() <= 220);
        let (corpo, nota) = saida.split_once("\n[").unwrap();
        assert_eq!(corpo.chars().count(), 100);
        assert!(nota.contains("cortada"));
        // 335: a nota diz por onde continuar, e o número vale.
        let byte: usize = nota
            .split_once("a_partir_de=")
            .and_then(|(_, n)| n.trim_end_matches(']').parse().ok())
            .expect("o byte de onde continuar");
        assert_eq!(corpo, &enorme[..byte]);
        let resto = recuperar_limitado(
            &serde_json::json!({"chave": c, "a_partir_de": byte}),
            &deposito,
            agora(),
            20_000,
        )
        .unwrap();
        assert!(resto.ends_with(&enorme[byte..]));
    }

    /// Defeito 335: numa página de JSON numa linha só, o marcador sugeria pedir por linhas, a
    /// linha 2 não existe e a busca devolvia sempre o começo da página.
    #[test]
    fn json_numa_linha_so_se_le_por_bytes_e_a_busca_mostra_o_achado() {
        let deposito = DepositoMemoria::novo();
        let itens: Vec<_> = (1..=400)
            .map(|i| serde_json::json!({"nome": format!("Peça {i}"), "nota": "é boa. ".repeat(10)}))
            .collect();
        let texto = format!("cabeçalho\n{}", serde_json::json!({ "itens": itens }));
        let visao = compactar(&texto, 12_000, &deposito, agora()).expect("compacta");
        assert!(
            visao.texto.contains("\"a_partir_de\": 0"),
            "{}",
            visao.texto
        );
        let pedir = |mut p: serde_json::Value, max: usize| {
            p["chave"] = serde_json::json!(visao.chave);
            recuperar_limitado(&p, &deposito, agora(), max)
        };
        let fora = pedir(serde_json::json!({"de": 201, "ate": 400}), 12_000).unwrap_err();
        assert!(fora.contains("a_partir_de=0"), "{fora}");

        let achou = pedir(serde_json::json!({"busca": "PEÇA 350"}), 12_000).unwrap();
        assert!(achou.contains("\"nome\":\"Peça 350\""), "{achou}");
        assert!(achou.chars().count() < 1_000, "{achou}");
        let (_, resto) = achou.split_once("\nbyte ").unwrap();
        let (byte, trecho) = resto.split_once(": ").unwrap();
        assert!(texto[byte.parse().unwrap()..].starts_with(trecho));

        // Achados demais: enche a resposta e diz de onde continuar.
        let muitos = pedir(serde_json::json!({"busca": "peça"}), 2_000).unwrap();
        assert!(muitos.contains("400 achados"), "{muitos}");
        assert!(muitos.contains("continue com a_partir_de="), "{muitos}");
        assert!(muitos.chars().count() <= 2_000);
    }

    #[test]
    fn sem_linha_seguinte_nao_pede_continuacao() {
        let deposito = DepositoMemoria::novo();
        let c = "0123456789abcdef01234567";
        deposito.guardar_em(c, "um\ndois\n", agora());
        let saida = recuperar_limitado(
            &serde_json::json!({"chave": c, "de": 2}),
            &deposito,
            agora(),
            1000,
        )
        .unwrap();
        assert_eq!(saida, "dois\n");
        assert!(!saida.contains("peça de="));
    }

    #[test]
    fn mensagem_de_expiracao_usa_o_ttl_do_deposito() {
        let deposito = DepositoMemoria::com_ttl(Duration::from_secs(5 * 60));
        let erro = recuperar(
            &serde_json::json!({"chave": "0123456789abcdef01234567"}),
            &deposito,
            agora(),
        )
        .unwrap_err();
        assert!(erro.contains("5 min"), "{erro}");
    }

    #[test]
    fn saida_de_execucao_viva_nao_expira_e_volta_a_regra_ao_soltar() {
        let d = DepositoMemoria::com_ttl(Duration::from_secs(60));
        let t0 = Instant::now();
        d.guardar_em("a", "texto a", t0);
        d.guardar_em("b", "texto b", t0);
        d.segurar("exec-1", &["a".to_string()]);
        // Bem depois da janela ociosa e da vida máxima (8 min): a segurada continua.
        let depois = t0 + Duration::from_secs(20 * 60);
        assert_eq!(d.ler_em("a", depois).as_deref(), Some("texto a"));
        assert_eq!(d.ler_em("b", depois), None);
        d.soltar("exec-1");
        // Solta, a janela ociosa recomeça agora: ainda está lá logo em seguida.
        assert!(d.ler_em("a", Instant::now()).is_some());
    }

    #[test]
    fn teto_de_bytes_tira_o_menos_usado_e_nunca_o_segurado() {
        let d = DepositoMemoria::novo().com_teto(30);
        let t0 = Instant::now();
        d.guardar_em("velho", &"v".repeat(10), t0);
        d.segurar("exec-viva", &["velho".to_string()]);
        d.guardar_em("meio", &"m".repeat(10), t0 + Duration::from_secs(1));
        d.guardar_em("usado", &"u".repeat(10), t0 + Duration::from_secs(2));
        // Uma leitura renova o último uso de "meio".
        assert!(d.ler_em("meio", t0 + Duration::from_secs(3)).is_some());
        d.guardar_em("novo", &"n".repeat(10), t0 + Duration::from_secs(4));
        let agora = t0 + Duration::from_secs(5);
        assert!(d.ler_em("velho", agora).is_some(), "o segurado não sai");
        assert!(d.ler_em("usado", agora).is_none(), "o menos usado sai");
        assert!(d.ler_em("meio", agora).is_some());
        assert!(d.ler_em("novo", agora).is_some());
    }

    #[test]
    fn chave_desconhecida_devolve_vazio() {
        let d = DepositoMemoria::novo();
        d.guardar_em("abc", "ultimo texto guardado", Instant::now());
        let r = recuperar(
            &serde_json::json!({"chave": "nao-existe"}),
            &d,
            Instant::now(),
        );
        let erro = r.expect_err("chave errada não devolve nada");
        assert!(!erro.contains("ultimo texto guardado"));
        // Aceite de 23/12: procurou no depósito o trecho que o pacote de código deixou no arquivo.
        assert!(
            erro.contains("[omitido:") && erro.contains("arquivos.ler"),
            "{erro}"
        );
    }

    fn juntar_paginas(texto: &str, max: usize) -> (String, usize) {
        let mut juntas = String::new();
        let mut a = 0;
        let mut chamadas = 0;
        loop {
            chamadas += 1;
            let p = pagina_bytes(texto, a, max).expect("página");
            let (cab, corpo) = p.split_once('\n').expect("cabeçalho");
            juntas.push_str(corpo);
            match cab.split("a_partir_de=").nth(1) {
                Some(r) => a = r.trim_end_matches(']').parse().expect("número"),
                None => return (juntas, chamadas),
            }
            assert!(chamadas < 10_000, "não termina");
        }
    }

    #[test]
    fn paginas_juntas_sao_o_texto_exato() {
        // Propriedade em vários textos e tamanhos de janela (inclui UTF-8 de vários bytes,
        // linhas longas e texto sem fim de linha).
        let mut semente: u64 = 57;
        let mut proximo = || {
            semente ^= semente << 13;
            semente ^= semente >> 7;
            semente ^= semente << 17;
            semente
        };
        let pedacos = [
            "linha",
            "\n",
            "ç",
            "ã",
            "🦀",
            "{\"a\": 1}",
            " ",
            "\r\n",
            "x".repeat(300).leak(),
        ];
        for _ in 0..200 {
            let mut t = String::new();
            for _ in 0..(proximo() % 400) {
                t.push_str(pedacos[(proximo() % pedacos.len() as u64) as usize]);
            }
            let max = 1 + (proximo() % 700) as usize;
            assert_eq!(juntar_paginas(&t, max).0, t, "max={max}");
        }
    }

    #[test]
    fn busca_por_erro_vira_amostra_e_o_fim_e_recuperavel() {
        let lista: String = (1..=100)
            .map(|i| format!("src/a.rs:{i}: error número {i}\n"))
            .collect();
        let d = DepositoMemoria::novo();
        let c = compactar(&lista, 500, &d, Instant::now()).unwrap();
        assert!(c.texto.starts_with("src/a.rs:1: error número 1\n"));
        assert!(c.texto.contains("de 100 resultados"), "{}", c.texto);
        assert_eq!(c.original_chars, lista.chars().count());
        let fim = recuperar(
            &serde_json::json!({"chave": c.chave, "de": 100, "ate": 100}),
            &d,
            Instant::now(),
        )
        .unwrap();
        assert!(fim.contains("error número 100"), "{fim}");
    }

    #[test]
    fn documento_de_24_5_kb_em_duas_chamadas() {
        let doc: String = (0..1200)
            .map(|i| format!("registro {i:04}: valor {}\n", i * 7))
            .collect::<String>();
        let doc = &doc[..24_500.min(doc.len())];
        assert!(doc.len() >= 24_000);
        let (juntas, chamadas) = juntar_paginas(doc, 20_000);
        assert_eq!(juntas, doc);
        assert!(chamadas <= 2, "{chamadas}");
        let d = DepositoMemoria::novo();
        let k = chave(doc);
        d.guardar_em(&k, doc, Instant::now());
        let r = recuperar_limitado(
            &serde_json::json!({"chave": k, "a_partir_de": 0}),
            &d,
            Instant::now(),
            20_000,
        )
        .unwrap();
        assert!(
            r.starts_with("[bytes 0-") && r.contains(&format!(" de {}", doc.len())),
            "{}",
            &r[..80]
        );
        assert!(recuperar(
            &serde_json::json!({"chave": k, "a_partir_de": 3, "de": 1}),
            &d,
            Instant::now()
        )
        .is_err());
    }
}
