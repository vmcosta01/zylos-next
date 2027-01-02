//! F89.5: a resposta que diz de onde veio.
//!
//! Cada trecho que uma busca traz (`cerebro.buscar`, `documentos.buscar`, `memoria.buscar`) chega
//! ao modelo com uma marca curta (`[c-1a2b3c]`), e o modelo põe a marca no fim da frase que saiu
//! dele. Antes de entregar, aqui
//! se confere o que dá para conferir sem outro modelo: a marca é de um trecho que a busca trouxe
//! nesta execução, e todo número da frase está no trecho (ou na pergunta). Com problema, a
//! resposta volta ao modelo uma vez; se voltar igual, sai sem a marca inventada e com um aviso.
//! O que não é cópia do trecho ainda passa por um segundo modelo ([`conferir_sentido`], F89.13), e
//! é ele quem diz se outro registro dá outro valor para a mesma coisa ([`conferir_valores`]).
//! Frase que o trecho citado não diz sai do texto, e fato que os registros não trazem sai como
//! "não achei", com o que o modelo disse à parte, sem confirmação.
//! O texto entregue troca as marcas por `[1]`, `[2]` e termina com a lista das origens usadas.

use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::LazyLock;

use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, UsoConversa};
use zylos_verification::citacao::numeros;
use zylos_verification::confronto;
use zylos_verification::sentido::{self, Juizo, Par};
use zylos_verification::valor::{self, Caso, Registro};

use crate::{fato_sem_fonte, Cerebro};

/// Começo da nota que volta ao modelo.
pub const NOTA: &str = "[origem da resposta]";
/// O título da lista no fim da resposta; o cockpit reconhece a lista por ele.
pub const TITULO: &str = "De onde veio:";
/// Trechos guardados por execução: os mais antigos saem primeiro.
const MAX_TRECHOS: usize = 100;
/// Letras do trecho na lista entregue.
const MAX_LISTA: usize = 300;
/// Letras da pergunta que vão ao segundo modelo.
const MAX_PERGUNTA: usize = 400;
/// Letras da resposta que vão ao segundo modelo com cada valor suspeito.
const MAX_RESPOSTA: usize = 3000;
/// Letras dos trechos e da conversa que vão ao segundo modelo com uma resposta sem marca. Acima
/// disso ele leria só uma parte, e "não está" não valeria.
const MAX_FONTE: usize = 20_000;
/// Valores suspeitos perguntados por resposta.
const MAX_SUSPEITAS: usize = 8;

/// Um trecho que a resposta pode citar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trecho {
    pub marca: String,
    #[serde(default)]
    pub lugar: String,
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub trecho: String,
    /// Veio da internet ou de um documento lido direto, e não de uma busca nos registros.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub direto: bool,
}

/// O que a execução sabe das buscas que fez, guardado com ela.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origens {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trechos: Vec<Trecho>,
    /// Quantas buscas que pedem citação a execução fez, com ou sem resultado.
    #[serde(default)]
    pub buscas: u32,
    /// A resposta já voltou ao modelo por causa das origens.
    #[serde(default)]
    pub voltou: bool,
}

impl Origens {
    pub fn vazio(&self) -> bool {
        *self == Self::default()
    }

    /// Guarda os trechos dos `dados` de uma ferramenta que usa marcas (`"marcas": true`).
    /// Com `"marcas": "opcional"` (a memória), o trecho pode ser citado e a citação é conferida,
    /// mas a resposta não é obrigada a citar.
    pub fn guardar(&mut self, dados: &Value) {
        if dados["marcas"] == true {
            self.buscas += 1;
        } else if dados["marcas"] != "opcional" {
            return;
        }
        for f in dados["fontes"].as_array().into_iter().flatten() {
            let s = |k: &str| f[k].as_str().unwrap_or_default().to_string();
            let t = Trecho {
                marca: s("marca"),
                lugar: s("colecao"),
                titulo: f["onde"]
                    .as_str()
                    .map_or_else(|| s("documento"), String::from),
                data: s("data"),
                trecho: s("trecho"),
                direto: false,
            };
            if !t.marca.is_empty() {
                self.juntar(t);
            }
        }
        self.caber();
    }

    /// Guarda os trechos que o laço marcou numa página ou num documento lido. `obriga`: a
    /// resposta tem de citar.
    pub fn guardar_diretos(&mut self, trechos: Vec<Trecho>, obriga: bool) {
        self.buscas += u32::from(obriga);
        trechos.into_iter().for_each(|t| self.juntar(t));
        self.caber();
    }

    /// Achado de novo: vai para o fim, e sai por último.
    fn juntar(&mut self, t: Trecho) {
        self.trechos.retain(|x| x.marca != t.marca);
        self.trechos.push(t);
    }

    /// Uma página longa tem muitos trechos: eles saem antes dos registros da pessoa.
    fn caber(&mut self) {
        while self.trechos.len() > MAX_TRECHOS {
            let i = self.trechos.iter().position(|t| t.direto).unwrap_or(0);
            self.trechos.remove(i);
        }
    }

    /// Só o que veio dos registros. Página da internet traz muitos valores parecidos, e comparar
    /// um por um encheria a resposta de avisos.
    fn dos_registros(&self) -> Origens {
        let mut o = self.clone();
        o.trechos.retain(|t| !t.direto);
        o
    }

    /// Tira dos argumentos as marcas de página e de documento, que não podem ir parar num arquivo
    /// ou num recado.
    pub fn limpar_chamadas(&self, chamadas: &mut [ChamadaFerramenta]) {
        if self.trechos.iter().any(|t| t.direto) {
            chamadas
                .iter_mut()
                .for_each(|c| self.limpar(&mut c.argumentos));
        }
    }

    fn limpar(&self, v: &mut Value) {
        match v {
            Value::String(s) if GRUPO.is_match(s) => {
                *s = trocar(s, |g| {
                    let direta = |m: &&str| self.achar(m).is_some_and(|t| t.direto);
                    if marcas_de(g).iter().all(direta) {
                        String::new()
                    } else {
                        g.to_string()
                    }
                });
            }
            Value::Array(a) => a.iter_mut().for_each(|x| self.limpar(x)),
            Value::Object(m) => m.values_mut().for_each(|x| self.limpar(x)),
            _ => {}
        }
    }

    fn achar(&self, marca: &str) -> Option<&Trecho> {
        self.trechos.iter().find(|t| t.marca == marca)
    }
}

/// Uma ou mais marcas seguidas: `[c-1a2b3c]`, `[c-1a2b3c, c-4d5e6f]`, `[c-1a2b3c] e [c-4d5e6f]`.
static GRUPO: LazyLock<Regex> = LazyLock::new(|| {
    let uma = r"\[\s*c-[^\]\s,;]{1,24}(?:\s*[,;]\s*c-[^\]\s,;]{1,24})*\s*\]";
    Regex::new(&format!(r"{uma}(?:(?:\s*[,;]?\s*|\s+e\s+){uma})*")).expect("regex")
});
static MARCA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"c-[^\]\s,;]+").expect("regex"));
static MIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(\d+(?:,\d+)?)\s*(mil|milhão|milhões)\b").expect("regex"));
static NAO_ACHEI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\bn[ãa]o\s+(?:\w+\s+)?(?:ach(?:ei|amos)|encontr(?:ei|amos|ad[oa]s?)|localiz(?:ei|amos)|const(?:a|am|ava)|h[áa]|existe|aparece|tenho)\b|\bnada\s+(?:sobre|encontrado|consta)\b|\bnenhum(?:a)?\s+(?:registro|anota[çc][ãa]o|informa[çc][ãa]o|men[çc][ãa]o|documento|trecho|lembran[çc]a)\b|\bn[ãa]o\s+(?:veio|vem|est[áa])\s+(?:em\s+)?(?:\w+\s+)?(?:registro|anota[çc][ãa]o|anota[çc][õo]es|documento|trecho|lembran[çc]a)s?\b|\bconhecimento\s+geral\b",
    )
    .expect("regex")
});
/// Frase sem marca que diz ser conta, como a nota pede. "Total" e "média" não bastam: o
/// documento também os traz.
static CONTA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:(?:minha|pela|fiz\s+a|faz(?:endo)?\s+a)\s+conta|conta\s+minha|som(?:ando|ei|ados|adas)|calcul(?:ei|ando)|multipli(?:cando|quei)|dividi(?:ndo)?)\b",
    )
    .expect("regex")
});

/// Os números do texto, com `5 mil` valendo 5000.
fn valores(texto: &str) -> BTreeSet<String> {
    let t = MIL.replace_all(texto, |c: &Captures| {
        let vezes = if c[2].eq_ignore_ascii_case("mil") {
            1_000.0
        } else {
            1_000_000.0
        };
        match c[1].replace(',', ".").parse::<f64>() {
            Ok(n) => format!("{:.0}", n * vezes),
            Err(_) => c[0].to_string(),
        }
    });
    numeros(&t)
}

fn marcas_de(grupo: &str) -> Vec<&str> {
    MARCA.find_iter(grupo).map(|m| m.as_str()).collect()
}

/// Onde estão, em `antes`, o começo e o fim da última frase: a que a marca logo depois sustenta.
fn frase(antes: &str) -> (usize, usize) {
    let t = antes.trim_end_matches(|c: char| c.is_whitespace() || ".!?:;*_\"”".contains(c));
    let corte = ["\n", ". ", "! ", "? "]
        .iter()
        .filter_map(|s| t.rfind(s).map(|i| i + s.len()))
        .max()
        .unwrap_or(0);
    (corte, t.len())
}

/// O fim da frase em que a marca caiu no meio: `ficou em 5% [c-1a2b3c] até 2030.`
fn resto_da_frase<'a>(antes: &str, depois: &'a str) -> &'a str {
    if antes.trim_end().ends_with(['.', '!', '?']) {
        return "";
    }
    let fim = ["\n", ". ", "! ", "? "]
        .iter()
        .filter_map(|s| depois.find(s))
        .min()
        .unwrap_or(depois.len());
    &depois[..fim]
}

/// O que a conferência achou.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Problemas {
    /// Marcas que nenhuma busca desta execução trouxe.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inventadas: Vec<String>,
    /// Números da frase que não estão no trecho citado nem na pergunta.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub numeros: Vec<String>,
    /// Buscou, a resposta saiu só dessa busca, e não cita nada nem diz que não achou.
    pub sem_origem: bool,
    /// Frases que dizem mais que o trecho citado, ou outra coisa.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sentido: Vec<String>,
    /// Frases que o trecho citado não diz, ou diz ao contrário: saem do texto entregue.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fora: Vec<String>,
    /// Dados de frases sem marca que não estão em nenhum trecho nem no que a execução sabe.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sem_fonte: Vec<String>,
    /// A resposta traz o que os registros não trazem: sai como "não achei".
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nao_achou: bool,
    /// Outro registro dá outro valor para o que a resposta diz, e ela não o mostra.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outros: Vec<Outro>,
}

/// Uma frase de outro registro, com a marca do trecho.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outro {
    pub marca: String,
    pub frase: String,
}

/// O começo do aviso de que outro registro traz outro valor.
pub const AVISO_OUTRO: &str = "⚠️ Aviso: outro registro traz outro valor";

impl Problemas {
    pub fn nenhum(&self) -> bool {
        *self == Self::default()
    }
}

/// Um grupo de marcas e o que ele sustenta.
struct Citada<'a> {
    marcas: Vec<&'a str>,
    /// A frase antes da marca.
    frase: &'a str,
    /// O fim dela, quando a marca caiu no meio.
    resto: &'a str,
    /// Do começo da frase ao fim do resto, no texto.
    lugar: Range<usize>,
}

impl Citada<'_> {
    /// A frase inteira, sem a marca nem o que enfeita o começo.
    fn dito(&self) -> String {
        let resto = self
            .resto
            .trim_end_matches(|c: char| c == '.' || c.is_whitespace());
        let dito = format!("{}{resto}", self.frase.trim_end());
        dito.trim_start_matches(|c: char| !c.is_alphanumeric())
            .to_string()
    }
}

fn citadas(texto: &str) -> Vec<Citada<'_>> {
    let mut todas = Vec::new();
    let mut fim = 0;
    let mut grupos = GRUPO.find_iter(texto).peekable();
    while let Some(g) = grupos.next() {
        let antes = &texto[fim..g.start()];
        let proxima = grupos.peek().map_or(texto.len(), |p| p.start());
        let resto = resto_da_frase(antes, &texto[g.end()..proxima]);
        // Se outra marca vem logo depois, é ela que sustenta esse pedaço.
        let sobra = &texto[g.end() + resto.len()..proxima];
        let e_desta = grupos.peek().is_none() || sobra.contains(char::is_alphanumeric);
        let resto = if e_desta { resto } else { "" };
        let (comeca, acaba) = frase(antes);
        todas.push(Citada {
            marcas: marcas_de(g.as_str()),
            frase: &antes[comeca..acaba],
            resto,
            lugar: fim + comeca..g.end() + resto.len(),
        });
        fim = g.end();
    }
    todas
}

/// O texto sem as frases que citam um trecho conhecido nem as que dizem ser conta.
fn sem_citacao(o: &Origens, texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    let mut fim = 0;
    for c in citadas(texto) {
        if c.marcas.iter().any(|m| o.achar(m).is_some()) {
            s.push_str(&texto[fim..c.lugar.start]);
            fim = c.lugar.end;
        }
    }
    s.push_str(&texto[fim..]);
    let linhas = sem_marcas(&s);
    let frases = linhas.lines().flat_map(|l| l.split_inclusive(". "));
    frases
        .filter(|f| !CONTA.is_match(f))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Confere a resposta. `so_a_busca`: a execução não usou outra fonte de informação. `conhecido`:
/// o que ela sabe sem as buscas (instruções, conversa, resultado das ferramentas).
pub fn conferir(
    o: &Origens,
    texto: &str,
    pergunta: &str,
    so_a_busca: bool,
    conhecido: &str,
) -> Problemas {
    let mut p = Problemas::default();
    if o.buscas == 0 && o.trechos.is_empty() {
        return p;
    }
    let da_pergunta = valores(pergunta);
    let mut citou = false;
    for c in citadas(texto) {
        let mut aceitos = da_pergunta.clone();
        let mut conhecidas = 0;
        for m in c.marcas {
            match o.achar(m) {
                Some(t) => {
                    conhecidas += 1;
                    aceitos.extend(valores(&format!("{}\n{}\n{}", t.titulo, t.data, t.trecho)));
                }
                None if !p.inventadas.iter().any(|x| x == m) => p.inventadas.push(m.into()),
                None => {}
            }
        }
        if conhecidas > 0 {
            citou = true;
            let mut ditos = valores(c.frase);
            ditos.extend(valores(c.resto));
            for n in ditos {
                if !aceitos.contains(&n) && !p.numeros.contains(&n) {
                    p.numeros.push(n);
                }
            }
        }
    }
    if so_a_busca && o.buscas > 0 {
        // Dizer o endereço da página também é dizer de onde veio.
        let deu_endereco = o
            .trechos
            .iter()
            .any(|t| t.lugar.starts_with("http") && texto.contains(&t.lugar));
        p.sem_origem = !citou && !deu_endereco && !NAO_ACHEI.is_match(texto);
        let mut sabido = format!("{conhecido}\n{pergunta}");
        for t in &o.trechos {
            sabido.push_str(&format!("\n{}\n{}\n{}", t.titulo, t.data, t.trecho));
            sabido.push_str(&format!("\n{}", data_legivel(&t.data)));
        }
        p.sem_fonte = fato_sem_fonte::sem_origem(pergunta, &sem_citacao(o, texto), &sabido);
    }
    p.outros = outros(&o.dos_registros(), texto, pergunta);
    p
}

/// Cada frase que cita um trecho sem ser cópia dele, com os trechos que ela cita.
fn a_conferir(o: &Origens, texto: &str, pergunta: &str) -> Vec<Par> {
    let mut pares = Vec::new();
    for c in citadas(texto) {
        let trechos: Vec<&Trecho> = c.marcas.iter().filter_map(|m| o.achar(m)).collect();
        let dito = c.dito();
        let copia = trechos.iter().any(|t| sentido::e_copia(&dito, &t.trecho));
        if trechos.is_empty() || copia || !dito.contains(char::is_alphabetic) {
            continue;
        }
        let fontes: Vec<String> = trechos.iter().map(|t| como_fonte(t)).collect();
        pares.push(Par {
            pergunta: Some(linha(pergunta, MAX_PERGUNTA)),
            dito,
            fonte: fontes.join(" "),
        });
    }
    pares
}

/// `título, data`, sem o que o trecho não tem.
fn de_onde(t: &Trecho) -> String {
    [linha(&t.titulo, 120), data_legivel(&t.data)]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn como_fonte(t: &Trecho) -> String {
    format!("({}) {}", de_onde(t), t.trecho)
}

/// Uma frase que não diz o que o trecho diz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reprovada {
    pub frase: String,
    /// O trecho não diz nada disso; senão, a frase só exagera.
    pub fora: bool,
}

/// O que o segundo modelo disse do que lhe foi perguntado.
#[derive(Debug)]
pub struct Conferencia<T> {
    pub perguntados: usize,
    pub reprovados: Vec<T>,
    /// Sem resposta que preste, a resposta sai sem esta conferência.
    pub erro: Option<String>,
    pub uso: Option<UsoConversa>,
}

/// Faz o `pedido` sobre `perguntados` itens; `ler` tira da resposta os reprovados.
async fn perguntar<T>(
    cerebro: &dyn Cerebro,
    pedido: String,
    perguntados: usize,
    ler: impl FnOnce(&str) -> Result<Vec<T>, String>,
) -> Conferencia<T> {
    let mut c = Conferencia {
        perguntados,
        reprovados: Vec::new(),
        erro: None,
        uso: None,
    };
    match cerebro.pensar("", &[Mensagem::usuario(pedido)], &[]).await {
        Ok(r) => {
            match ler(&r.texto()) {
                Ok(reprovados) => c.reprovados = reprovados,
                Err(e) => c.erro = Some(e),
            }
            c.uso = r.uso;
        }
        Err(e) => c.erro = Some(zylos_pensar::erro_do_provedor(e).to_string()),
    }
    c
}

/// Pergunta ao `cerebro` se cada frase diz o que o trecho dela diz. `None`: nada a perguntar.
pub async fn conferir_sentido(
    cerebro: &dyn Cerebro,
    o: &Origens,
    texto: &str,
    pergunta: &str,
) -> Option<Conferencia<Reprovada>> {
    perguntar_sentido(cerebro, a_conferir(o, texto, pergunta)).await
}

/// Resposta que não cita nada: pergunta ao `cerebro` se ela está nos trechos ou no que a pessoa
/// disse (`conversa`). `None`: nada a perguntar, ou texto demais para valer a pergunta.
pub async fn conferir_sem_marca(
    cerebro: &dyn Cerebro,
    o: &Origens,
    texto: &str,
    pergunta: &str,
    conversa: &str,
) -> Option<Conferencia<Reprovada>> {
    if o.trechos.is_empty() {
        return None;
    }
    let mut fontes: Vec<String> = o.trechos.iter().map(como_fonte).collect();
    fontes.push(conversa.to_string());
    let fonte = fontes.join(" ");
    if fonte.chars().count() > MAX_FONTE {
        return None;
    }
    let par = Par {
        pergunta: Some(linha(pergunta, MAX_PERGUNTA)),
        dito: linha(&sem_marcas(texto), MAX_RESPOSTA),
        fonte,
    };
    perguntar_sentido(cerebro, vec![par]).await
}

async fn perguntar_sentido(
    cerebro: &dyn Cerebro,
    pares: Vec<Par>,
) -> Option<Conferencia<Reprovada>> {
    if pares.is_empty() {
        return None;
    }
    let ler = |r: &str| {
        let juizos = sentido::ler(r, pares.len())?;
        Ok(pares
            .iter()
            .zip(juizos)
            .filter(|(_, j)| *j != Juizo::Confirma)
            .map(|(p, j)| Reprovada {
                frase: linha(&p.dito, MAX_LISTA),
                fora: j == Juizo::NaoEsta,
            })
            .collect())
    };
    Some(perguntar(cerebro, sentido::pedido(&pares), pares.len(), ler).await)
}

/// Pergunta ao `cerebro` se os valores que os outros registros trazem são da mesma coisa que a
/// resposta disse. As palavras só levantam a suspeita. `None`: nada a perguntar.
pub async fn conferir_valores(
    cerebro: &dyn Cerebro,
    o: &Origens,
    texto: &str,
    pergunta: &str,
    ja_achados: &[Outro],
) -> Option<Conferencia<Outro>> {
    let o = &o.dos_registros();
    let resposta = sem_marcas(texto);
    let trechos: Vec<&str> = o.trechos.iter().map(|t| t.trecho.as_str()).collect();
    let citado = citados(o, texto);
    let mut suspeitas = confronto::suspeitas(pergunta, &resposta, &trechos, &citado, MAX_SUSPEITAS);
    suspeitas.retain(|s| {
        !ja_achados
            .iter()
            .any(|x| x.marca == o.trechos[s.outro].marca)
    });
    if suspeitas.is_empty() {
        return None;
    }
    let registro = |i: usize| {
        let t = &o.trechos[i];
        Registro {
            titulo: t.titulo.clone(),
            data: t.data.get(..10).unwrap_or(&t.data).to_string(),
            texto: t.trecho.clone(),
        }
    };
    let casos: Vec<Caso> = suspeitas
        .iter()
        .map(|s| Caso {
            pergunta: linha(pergunta, MAX_PERGUNTA),
            resposta: linha(&resposta, MAX_RESPOSTA),
            citado: registro(s.citado),
            outro: registro(s.outro),
            frase: s.frase.to_string(),
        })
        .collect();
    let ler = |r: &str| {
        let juizos = valor::ler(r, casos.len())?;
        Ok(suspeitas
            .iter()
            .zip(casos.iter().zip(juizos))
            .filter(|(_, (c, j))| c.avisar(*j))
            .map(|(s, _)| Outro {
                marca: o.trechos[s.outro].marca.clone(),
                frase: linha(s.frase, MAX_LISTA),
            })
            .collect())
    };
    Some(perguntar(cerebro, valor::pedido(&casos), casos.len(), ler).await)
}

/// Para cada trecho guardado, se a resposta o cita.
fn citados(o: &Origens, texto: &str) -> Vec<bool> {
    let marcas: BTreeSet<&str> = GRUPO
        .find_iter(texto)
        .flat_map(|g| marcas_de(g.as_str()))
        .collect();
    let trechos = o.trechos.iter();
    trechos.map(|t| marcas.contains(t.marca.as_str())).collect()
}

/// O que os registros não citados dizem de diferente sobre a mesma pergunta.
fn outros(o: &Origens, texto: &str, pergunta: &str) -> Vec<Outro> {
    let citado = citados(o, texto);
    let trechos: Vec<&str> = o.trechos.iter().map(|t| t.trecho.as_str()).collect();
    let datas: Vec<&str> = o.trechos.iter().map(|t| t.data.as_str()).collect();
    confronto::outros_valores(pergunta, &sem_marcas(texto), &trechos, &datas, &citado)
        .into_iter()
        .map(|f| Outro {
            marca: o.trechos[f.trecho].marca.clone(),
            frase: linha(f.texto, MAX_LISTA),
        })
        .collect()
}

/// O que volta ao modelo, uma vez por execução.
pub fn nota(p: &Problemas, o: &Origens) -> String {
    let mut n = vec![format!(
        "{NOTA} Antes de entregar, corrija de onde a resposta veio:"
    )];
    if !p.inventadas.is_empty() {
        n.push(format!(
            "- Estas marcas não vieram de nenhuma busca: {}. Use só as marcas que a busca devolveu.",
            p.inventadas.join(", ")
        ));
    }
    if !p.numeros.is_empty() {
        n.push(format!(
            "- Estes números não estão no trecho citado na mesma frase: {}. Corrija o número, cite o trecho certo ou, se é conta sua, diga isso numa frase separada, sem marca.",
            p.numeros.join("; ")
        ));
    }
    if p.sem_origem {
        n.push(if o.trechos.is_empty() {
            "- A busca não trouxe nada. Diga que não achou nos registros; se responder com conhecimento geral, avise que não veio deles.".into()
        } else {
            "- Ponha no fim de cada frase a marca do trecho de onde ela saiu, como veio na busca. Se os trechos não respondem à pergunta, diga que não achou.".into()
        });
    }
    if !p.sem_fonte.is_empty() {
        n.push(format!(
            "- Estes dados não estão em nenhum trecho que a busca trouxe nem na conversa: {}. Procure de novo ou tire-os; se é conta sua, diga \"pela minha conta\" na frase. Se sem eles a pergunta fica sem resposta, diga que não achou.",
            p.sem_fonte.join("; ")
        ));
    }
    for f in p.sentido.iter().chain(&p.fora) {
        n.push(format!(
            "- Esta frase não diz o mesmo que o trecho citado nela: “{f}”. Releia o trecho e veja quem faz o quê, o “não”, as condições e o que é só pedido ou proposta. Diga só o que ele diz."
        ));
    }
    for x in &p.outros {
        let data = o
            .achar(&x.marca)
            .map_or("", |t| t.data.get(..10).unwrap_or(&t.data));
        n.push(format!(
            "- Outro trecho traz outro valor para o que parece ser a mesma coisa: [{}] {data}: “{}”. Se um dos dois diz que o valor foi substituído, fique com o novo. Se nenhum diz, mostre os dois, cada um com a data e a marca, e avise que os registros não batem.",
            x.marca, x.frase
        ));
    }
    n.push("Escreva a resposta inteira de novo, sem comentar esta correção.".into());
    n.join("\n")
}

/// Texto de uma linha, com no máximo `max` letras.
pub(crate) fn linha(t: &str, max: usize) -> String {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    match t.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", t[..i].trim_end()),
        None => t,
    }
}

/// `2026-03-10T…` vira `10/03/2026`; o que não é data fica como veio.
pub(crate) fn data_legivel(d: &str) -> String {
    let dia = d.get(..10).unwrap_or(d);
    match dia.split('-').collect::<Vec<_>>()[..] {
        [a, m, d] => format!("{d}/{m}/{a}"),
        _ => dia.to_string(),
    }
}

/// Só tira as marcas (resposta em JSON, onde a lista não cabe).
pub fn sem_marcas(texto: &str) -> String {
    trocar(texto, |_| String::new())
}

/// Troca cada grupo de marcas; o que vira vazio leva junto o espaço de antes.
fn trocar(texto: &str, mut por: impl FnMut(&str) -> String) -> String {
    let mut s = String::with_capacity(texto.len());
    let mut fim = 0;
    for g in GRUPO.find_iter(texto) {
        s.push_str(&texto[fim..g.start()]);
        let novo = por(g.as_str());
        if novo.is_empty() {
            s.truncate(s.trim_end_matches(' ').len());
        }
        s.push_str(&novo);
        fim = g.end();
    }
    s.push_str(&texto[fim..]);
    s
}

/// Tira do texto as frases que o trecho citado não diz. Devolve se ainda sobra frase com origem.
fn tirar(o: &Origens, texto: &str, fora: &[String]) -> (String, bool) {
    let mut s = String::with_capacity(texto.len());
    let mut fim = 0;
    let mut sobra = false;
    for c in citadas(texto) {
        if !fora.contains(&linha(&c.dito(), MAX_LISTA)) {
            sobra |= c.marcas.iter().any(|m| o.achar(m).is_some());
            continue;
        }
        let trecho = &texto[c.lugar.clone()];
        let enfeite = trecho.len()
            - trecho
                .trim_start_matches(|c: char| !c.is_alphanumeric())
                .len();
        s.push_str(&texto[fim..c.lugar.start + enfeite]);
        s.push_str("(tirei daqui uma frase que a fonte não diz)");
        if trecho.ends_with('.') {
            s.push('.');
        }
        fim = c.lugar.end;
    }
    s.push_str(&texto[fim..]);
    (s, sobra)
}

/// Fato que os registros não trazem: a resposta é "não achei", e o que o modelo disse vai à parte.
fn nao_achei(texto: &str) -> String {
    let dito: Vec<String> = sem_marcas(texto)
        .trim()
        .lines()
        .map(|l| format!("> {l}").trim_end().to_string())
        .collect();
    format!(
        "Não achei a resposta onde procurei.\n\n⚠️ Aviso: o modelo respondeu isto \
         sem fonte, e não está confirmado:\n\n{}",
        dito.join("\n")
    )
}

/// O texto como a pessoa lê: `[1]` no lugar das marcas, sem as inventadas, com a lista das
/// origens usadas e, quando algo não fechou, um aviso.
pub fn entregar(o: &Origens, texto: &str, p: &Problemas) -> String {
    if p.nao_achou {
        return nao_achei(texto);
    }
    let (texto, sobra) = tirar(o, texto, &p.fora);
    let mut usadas: Vec<&Trecho> = Vec::new();
    let mut s = trocar(&texto, |g| {
        let mut nums = Vec::new();
        for t in marcas_de(g).into_iter().filter_map(|m| o.achar(m)) {
            let n = match usadas.iter().position(|u| u.marca == t.marca) {
                Some(i) => i + 1,
                None => {
                    usadas.push(t);
                    usadas.len()
                }
            };
            if !nums.contains(&n) {
                nums.push(n);
            }
        }
        nums.iter().map(|n| format!("[{n}]")).collect()
    });
    s.truncate(s.trim_end().len());
    if !p.fora.is_empty() && !sobra {
        s.insert_str(
            0,
            "Não achei a resposta nos trechos que a busca trouxe.\n\n",
        );
    }
    let mut avisos = Vec::new();
    if !p.inventadas.is_empty() {
        avisos.push("parte da resposta citava uma origem que não existe; tirei a citação".into());
    }
    if !p.numeros.is_empty() {
        avisos.push(format!(
            "confira {}: não aparece no trecho citado",
            p.numeros.join("; ")
        ));
    }
    for f in &p.sentido {
        avisos.push(format!(
            "confira no trecho citado, que pode não dizer isto: “{f}”"
        ));
    }
    for f in &p.fora {
        avisos.push(format!(
            "tirei da resposta o que o trecho citado não diz: “{f}”"
        ));
    }
    if !p.sem_fonte.is_empty() {
        avisos.push(format!(
            "não achei de onde saiu {}; confira antes de usar",
            p.sem_fonte.join("; ")
        ));
    }
    if p.sem_origem {
        avisos.push(if o.trechos.is_empty() {
            "a busca não trouxe nada; esta resposta não veio dos seus registros".into()
        } else {
            "a resposta não diz de qual registro saiu; confira antes de usar".into()
        });
    }
    for a in avisos {
        s.push_str(&format!("\n\n⚠️ Aviso: {a}."));
    }
    for x in &p.outros {
        let onde = o.achar(&x.marca).map(de_onde);
        s.push_str(&format!(
            "\n\n{AVISO_OUTRO}, confira qual vale: “{}” ({}).",
            x.frase,
            onde.unwrap_or_default()
        ));
    }
    if !usadas.is_empty() {
        s.push_str(&format!("\n\n{TITULO}\n"));
        for (i, t) in usadas.iter().enumerate() {
            let onde = [
                linha(&t.titulo, 120),
                if t.lugar == t.titulo {
                    String::new()
                } else if t.lugar.starts_with("http") {
                    // Endereço cortado não abre.
                    t.lugar.clone()
                } else {
                    linha(&t.lugar, 60)
                },
                data_legivel(&t.data),
            ]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
            s.push_str(&format!(
                "\n- [{}] {}: “{}”",
                i + 1,
                onde.replace('“', "\""),
                linha(&t.trecho, MAX_LISTA)
            ));
        }
    }
    s
}

/// O que fazer com a resposta final.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decisao {
    /// Entrega este texto; os problemas que sobraram vão para o registro da execução.
    Entregar(String, Problemas),
    Voltar(String, Problemas),
}

/// Com os problemas achados, decide. A resposta volta ao modelo no máximo uma vez por execução.
pub fn decidir(o: &mut Origens, texto: &str, p: Problemas) -> Decisao {
    if !p.nenhum() && !o.voltou {
        o.voltou = true;
        return Decisao::Voltar(nota(&p, o), p);
    }
    Decisao::Entregar(entregar(o, texto, &p), p)
}

/// A marca de um texto lido num lugar: a mesma se ele for lido de novo.
pub fn marca(lugar: &str, texto: &str) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(format!("{lugar}\n{texto}"));
    format!("c-{:02x}{:02x}{:02x}", h[0], h[1], h[2])
}

/// Ferramentas que não trazem informação de fora dos registros da pessoa.
pub fn so_memoria(nome: &str) -> bool {
    nome.starts_with("cerebro.")
        || nome.starts_with("memoria.")
        || matches!(nome, "documentos.buscar" | "documentos.importar")
        || nome == "relogio.agora"
        || nome == "matematica.calcular"
        || nome == zylos_ferramentas::programa::PROGRAMA
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn origens() -> Origens {
        let mut o = Origens::default();
        o.guardar(&json!({"marcas": true, "fontes": [
            {"marca": "c-aaaaaa", "colecao": "caderno", "documento": "Aluguel da Alfa",
             "data": "2026-03-10T12:00:00Z", "trecho": "O reajuste ficou em 5% a partir de abril,\ncom aluguel de R$ 5.000,00."},
            {"marca": "c-bbbbbb", "colecao": "documentos", "documento": "contrato.pdf",
             "data": "2025-01-02", "trecho": "O reajuste anual será de 7%."},
        ]}));
        o
    }

    fn conferir_e_decidir(o: &mut Origens, texto: &str, pergunta: &str) -> Decisao {
        let p = conferir(o, texto, pergunta, true, "");
        decidir(o, texto, p)
    }

    #[test]
    fn so_a_frase_que_nao_e_copia_vai_ao_segundo_modelo() {
        let o = origens();
        let t = "**O reajuste anual será de 7%.** [c-bbbbbb]\n- Ficou em 5% [c-aaaaaa] desde abril. Mais nada. [c-ffffff]\nCaiu de 7% para 5% [c-aaaaaa] [c-bbbbbb]";
        let pares = a_conferir(&o, t, "qual o reajuste?");
        let ditos: Vec<&str> = pares.iter().map(|p| p.dito.as_str()).collect();
        assert_eq!(ditos, ["Ficou em 5% desde abril", "Caiu de 7% para 5%"]);
        assert!(pares[0]
            .fonte
            .starts_with("(Aluguel da Alfa, 10/03/2026) O reajuste"));
        assert!(
            !pares[0].fonte.contains("contrato.pdf") && pares[1].fonte.contains("contrato.pdf")
        );
    }

    #[test]
    fn resposta_certa_sai_com_numeros_e_lista_das_origens_usadas() {
        let mut o = origens();
        let t = "O reajuste ficou em 5% [c-aaaaaa]. O contrato previa 7% [c-bbbbbb], e o aluguel é R$ 5 mil. [c-aaaaaa]";
        let Decisao::Entregar(s, p) = conferir_e_decidir(&mut o, t, "qual o reajuste?") else {
            panic!("devia entregar")
        };
        assert!(p.nenhum(), "{p:?}");
        assert!(s.starts_with("O reajuste ficou em 5% [1]. O contrato previa 7% [2], e o aluguel é R$ 5 mil. [1]\n\nDe onde veio:\n"), "{s}");
        assert!(s.contains("- [1] Aluguel da Alfa · caderno · 10/03/2026: “O reajuste ficou em 5% a partir de abril, com aluguel"), "{s}");
        assert!(
            s.contains("- [2] contrato.pdf · documentos · 02/01/2025: “"),
            "{s}"
        );
    }

    #[test]
    fn origem_inventada_volta_uma_vez_e_depois_sai_sem_ela() {
        let mut o = origens();
        let t = "A multa é de 2% [c-ffffff].";
        let Decisao::Voltar(n, _) = conferir_e_decidir(&mut o, t, "") else {
            panic!("devia voltar")
        };
        assert!(n.contains("c-ffffff"), "{n}");
        let Decisao::Entregar(s, p) = conferir_e_decidir(&mut o, t, "") else {
            panic!("só volta uma vez")
        };
        assert!(!s.contains("c-ffffff") && !s.contains(TITULO), "{s}");
        assert!(s.starts_with("A multa é de 2%."), "{s}");
        assert!(s.contains("origem que não existe"), "{s}");
        assert_eq!(p.inventadas, ["c-ffffff"]);
    }

    #[test]
    fn numero_fora_do_trecho_e_apontado_mas_o_da_pergunta_passa() {
        let o = origens();
        let p = conferir(
            &o,
            "O reajuste é de 9% [c-aaaaaa] em 2024 [c-bbbbbb].",
            "e em 2024?",
            true,
            "",
        );
        assert_eq!(p.numeros, ["9"]);
        // Número depois da marca, na mesma frase, também conta; na frase seguinte, não.
        let p = conferir(
            &o,
            "É de 5% [c-aaaaaa] até 2031. São 8 salas.",
            "",
            true,
            "",
        );
        assert_eq!(p.numeros, ["2031"]);
        let p = conferir(&o, "É de 5%. [c-aaaaaa] São 8 salas.", "", true, "");
        assert!(p.nenhum(), "{p:?}");
        // As duas origens juntas valem para a mesma frase.
        let p = conferir(
            &o,
            "Foi de 7% para 5% [c-aaaaaa] e [c-bbbbbb].",
            "",
            true,
            "",
        );
        assert!(p.nenhum(), "{p:?}");
        // A data do trecho também sustenta a frase.
        let p = conferir(&o, "Anotado em 10/03/2026 [c-aaaaaa].", "", true, "");
        assert!(p.nenhum(), "{p:?}");
    }

    #[test]
    fn sem_origem_so_incomoda_quando_a_busca_foi_a_unica_fonte() {
        let o = origens();
        assert!(conferir(&o, "O reajuste é de 5%.", "", true, "").sem_origem);
        assert!(!conferir(&o, "O reajuste é de 5%.", "", false, "").sem_origem);
        for t in [
            "Não achei isso nas suas anotações.",
            "Não há registro da multa.",
            "Nenhuma anotação fala disso.",
        ] {
            assert!(conferir(&o, t, "", true, "").nenhum(), "{t}");
        }
        // Quem não buscou não é conferido.
        assert!(conferir(&Origens::default(), "Olá [c-ffffff]", "", true, "").nenhum());
    }

    #[test]
    fn busca_vazia_pede_o_nao_achei() {
        let mut o = Origens::default();
        o.guardar(&json!({"marcas": true, "fontes": []}));
        let Decisao::Voltar(n, _) = conferir_e_decidir(&mut o, "A multa é de 10%.", "") else {
            panic!("devia voltar")
        };
        assert!(n.contains("não trouxe nada"), "{n}");
        let Decisao::Entregar(s, _) = conferir_e_decidir(&mut o, "A multa é de 10%.", "") else {
            panic!("só volta uma vez")
        };
        assert!(
            s.contains("esta resposta não veio dos seus registros"),
            "{s}"
        );
    }

    #[test]
    fn json_fica_sem_marcas_e_ferramenta_sem_marcas_nao_conta() {
        assert_eq!(
            sem_marcas(r#"{"prazo":"15 dias [c-aaaaaa]"}"#),
            r#"{"prazo":"15 dias"}"#
        );
        let mut o = Origens::default();
        o.guardar(&json!({"fontes": [{"documento": "a.pdf"}]}));
        assert!(o.vazio());
    }

    #[test]
    fn registro_que_diverge_volta_ao_modelo_e_depois_vira_aviso() {
        let pergunta = "de quanto é o reajuste do aluguel?";
        let t = "O reajuste é de 7% [c-bbbbbb].";
        let mut o = Origens::default();
        o.guardar(&json!({"marcas": true, "fontes": [
            {"marca": "c-aaaaaa", "colecao": "caderno", "documento": "Ligação", "data": "2026-03-10T12:00:00Z",
             "trecho": "Falei com o dono. O reajuste do aluguel ficou em 5% neste ano."},
            {"marca": "c-bbbbbb", "colecao": "documentos", "documento": "contrato.pdf", "data": "2025-01-02",
             "trecho": "O reajuste anual do aluguel será de 7%."},
        ]}));
        let Decisao::Voltar(n, _) = conferir_e_decidir(&mut o, t, pergunta) else {
            panic!("devia voltar")
        };
        assert!(
            n.contains("[c-aaaaaa] 2026-03-10") && n.contains("5% neste ano"),
            "{n}"
        );
        // Com os dois valores não há o que apontar.
        let dois = "Não batem: 7% no contrato [c-bbbbbb] e 5% na ligação [c-aaaaaa].";
        assert!(conferir(&o, dois, pergunta, true, "").nenhum());
        let Decisao::Entregar(s, p) = conferir_e_decidir(&mut o, t, pergunta) else {
            panic!("só volta uma vez")
        };
        assert_eq!(p.outros.len(), 1);
        let (aviso, lista) = s.split_once(TITULO).unwrap();
        assert!(
            aviso.contains(AVISO_OUTRO) && aviso.contains("(Ligação, 10/03/2026)"),
            "{s}"
        );
        assert!(!lista.contains("Ligação"), "{s}");
    }

    #[test]
    fn dado_sem_marca_precisa_estar_em_algum_lugar() {
        let o = origens();
        let t = |t: &str| conferir(&o, t, "qual o reajuste?", true, "aluguel de 2024").sem_fonte;
        // Está noutro trecho, na data dele, na conversa ou é conta.
        for certo in [
            "Foi de 7%. Ficou em 5% [c-aaaaaa], anotado em 10/03/2026.",
            "Ficou em 5% [c-aaaaaa]. O aluguel é de 2024.",
            "Ficou em 5% [c-aaaaaa]. Pela minha conta, dá 60.000 no ano.",
        ] {
            assert!(t(certo).is_empty(), "{certo}");
        }
        assert_eq!(
            t("Ficou em 5% [c-aaaaaa]. A multa é de 750 reais."),
            ["750"]
        );
        assert_eq!(
            t("Ficou em 5% [c-aaaaaa]. O total é de 980 reais."),
            ["980"]
        );
        let p = Problemas {
            sem_fonte: vec!["750".into()],
            ..Default::default()
        };
        let n = nota(&p, &o);
        // A nota não é fala da pessoa: o juiz do objetivo continua vendo o que veio antes.
        assert!(
            crate::objetivo::nota_do_laco(&n) && n.contains("750"),
            "{n}"
        );
        assert!(entregar(&o, "A multa é de 750.", &p).contains("não achei de onde saiu 750"));
    }

    #[test]
    fn lembranca_pode_ser_citada_sem_obrigar_a_citar() {
        let mut o = Origens::default();
        o.guardar(&json!({"marcas": "opcional", "fontes": [
            {"marca": "c-aaaaaa", "documento": "lembrança do bot", "trecho": "Prefere reunião às 15h."},
        ]}));
        assert_eq!((o.buscas, o.trechos.len()), (0, 1));
        assert!(conferir(&o, "Às 15h.", "", true, "").nenhum());
        assert_eq!(
            conferir(&o, "Às 16h [c-aaaaaa].", "", true, "").numeros,
            ["16"]
        );
    }
}
