//! Confere cada citação contra o acervo de normas e dá o veredito.
//!
//! O acervo é uma pasta só de leitura: `jsonl/<categoria>/<norma>.jsonl` (ou o `.jsonl` solto em
//! `jsonl/`), uma linha por dispositivo com `{"artigo": "...", "texto": "..."}`. O id da norma é
//! o nome do arquivo. Opcional: `corpus-baseline.json` com `{"normas": {"<id>": <verbetes>}}`, a
//! contagem de quando a coleção estava completa.
//!
//! 🔴 afirma "a norma está aqui e o artigo não existe nela". Essa negativa só vale com a norma
//! completa, então perde o direito de acusar: acervo abaixo do piso, norma abaixo da linha de
//! base, edição datada (constituição estadual, lei orgânica), artigo na faixa da norma que esta
//! substituiu, e súmula (as compilações são parciais). Nesses casos o veredito é ⚠️.
//!
//! O parágrafo, o inciso e a alínea da citação também são conferidos: ✅ só sai quando a parte
//! citada foi achada no texto do artigo.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::{LazyLock, OnceLock};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::dispositivo::{
    ano_da_redacao, artigos_colados, maior_paragrafo, mesmo_texto, parte_citada, rotulo_do_artigo,
    texto_vigente, Parte,
};
use crate::extrair::{extrair_citacoes, mencoes_nao_classificadas, primeiros, Citacao, Tipo};
use crate::normas::{
    antecessora, eh_edicao_datada, mesmo_ano, nomes_por_extenso, normalizar_artigo,
    numero_da_norma, numero_do_artigo, resolver_alias, sem_a_cauda, separar_ano, variantes_milhar,
};
use crate::vigencia::{
    artigo_fora_da_vigencia, fora_da_vigencia, inicio_da_norma, norma_posterior, revogado_depois,
    segue_os_fatos,
};

/// Abaixo disto o acervo está ausente ou vazio: nada vira 🔴.
pub const PISO_ACERVO: usize = 100;

/// Erro ao ler o acervo.
#[derive(Debug, thiserror::Error)]
pub enum ErroAcervo {
    #[error("não consegui ler o acervo: {0}")]
    Io(#[from] std::io::Error),
    #[error("linha {linha} de {arquivo} inválida: {motivo}")]
    Linha {
        arquivo: String,
        linha: usize,
        motivo: String,
    },
}

/// O que a primeira linha da norma disse sobre ela mesma (revogação, versão do texto, fonte).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct MetaNorma {
    pub revogada: bool,
    pub versao_texto: Option<String>,
    pub fonte: Option<String>,
}

/// Onde o trecho está no acervo: caminho, linhas e hash do arquivo que o guarda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Referencia {
    pub caminho: String,
    pub linhas: (usize, usize),
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

/// As normas do acervo: id → (chave do artigo → texto).
#[derive(Debug, Default, Clone)]
pub struct Acervo {
    normas: HashMap<String, HashMap<String, String>>,
    linha_de_base: HashMap<String, usize>,
    linhas_invalidas: Vec<(String, usize)>,
    /// Metadados da norma: id → metadados.
    meta: HashMap<String, MetaNorma>,
    /// Referências de trecho: (id, chave) → referência.
    refs: HashMap<(String, String), Referencia>,
    /// (tipo, número) → (id, ano), do nome que o acervo dá à norma.
    numeros: HashMap<(&'static str, String), (String, Option<u32>)>,
    /// Nome por extenso → id, ou `None` quando duas normas têm o mesmo nome.
    nomes: HashMap<String, Option<String>>,
    /// id → artigos que aparecem colados em outro registro, com texto diferente do próprio ou sem
    /// registro próprio: não se sabe qual redação vale. Procurados na primeira citação da norma.
    colados: HashMap<String, OnceLock<HashSet<String>>>,
}

#[derive(Deserialize)]
struct LinhaJsonl {
    artigo: serde_json::Value,
    // Dispositivo sem texto (`null`) conta como ausente.
    texto: Option<String>,
    #[serde(default)]
    nome: Option<String>,
    #[serde(default)]
    revogada: bool,
    #[serde(default)]
    versao_texto: Option<String>,
    #[serde(default)]
    fonte: Option<String>,
    #[serde(default)]
    caminho: Option<String>,
    #[serde(default)]
    linhas: Option<(usize, usize)>,
    #[serde(default)]
    sha256: Option<String>,
}

#[derive(Deserialize)]
struct LinhaDeBase {
    #[serde(default)]
    normas: HashMap<String, usize>,
}

/// O número que o texto traz no rótulo, quando não é o da chave: "Art. 17-O." gravado como "17".
fn rotulo_trocado(chave: &str, texto: &str) -> Option<String> {
    let chave = normalizar_artigo(chave).replace('.', "");
    let (numero, letra) = chave.split_once('-').unwrap_or((&chave, ""));
    let de_artigo = !numero.is_empty()
        && numero.chars().all(|c| c.is_ascii_digit())
        && letra.chars().all(|c| c.is_ascii_uppercase());
    let rotulo = de_artigo.then(|| rotulo_do_artigo(texto)).flatten()?;
    (rotulo != chave).then_some(rotulo)
}

/// Os artigos colados em outro registro que deixam dúvida sobre a redação que vale. Não deixa o que
/// é igual ao do registro próprio, nem o que é mais antigo que ele.
fn colados_em_duvida(norma: &HashMap<String, String>) -> HashSet<String> {
    let em_duvida = |numero: &str, colado: &str| {
        let chaves = variantes_milhar(numero);
        let Some((chave, proprio)) = chaves.iter().find_map(|v| norma.get_key_value(v)) else {
            return true;
        };
        rotulo_trocado(chave, proprio).is_some()
            || !(mesmo_texto(proprio, colado) || ano_da_redacao(proprio) > ano_da_redacao(colado))
    };
    norma
        .values()
        .flat_map(|t| artigos_colados(t))
        .filter(|(numero, colado)| em_duvida(numero, colado))
        .map(|(numero, _)| numero)
        .collect()
}

fn chave_do_acervo(artigo: &serde_json::Value) -> String {
    match artigo {
        serde_json::Value::String(s) => s.to_uppercase(),
        outro => outro.to_string().to_uppercase(),
    }
}

impl Acervo {
    /// Lê o acervo da pasta (só leitura). Pastas que começam com "." são descarte e ficam de
    /// fora. Linha que não é JSON válido não derruba a leitura: fica de fora e é contada em
    /// [`Acervo::linhas_invalidas`], para o relatório dizer que o acervo tem defeito.
    pub fn carregar(pasta: &Path) -> Result<Self, ErroAcervo> {
        let mut acervo = Self::default();
        for entrada in fs::read_dir(pasta.join("jsonl"))? {
            let entrada = entrada?;
            let caminho = entrada.path();
            let nome = entrada.file_name().to_string_lossy().into_owned();
            if nome.starts_with('.') {
                continue;
            }
            if entrada.file_type()?.is_dir() {
                for sub in fs::read_dir(&caminho)? {
                    let sub = sub?;
                    let nome_sub = sub.file_name().to_string_lossy().into_owned();
                    if let Some(id) = nome_sub.strip_suffix(".jsonl") {
                        acervo.absorver(&sub.path(), id, &nome_sub)?;
                    }
                }
            } else if let Some(id) = nome.strip_suffix(".jsonl") {
                acervo.absorver(&caminho, id, &nome)?;
            }
        }
        match fs::read_to_string(pasta.join("corpus-baseline.json")) {
            Ok(t) => {
                let base: LinhaDeBase =
                    serde_json::from_str(&t).map_err(|e| ErroAcervo::Linha {
                        arquivo: "corpus-baseline.json".into(),
                        linha: e.line(),
                        motivo: e.to_string(),
                    })?;
                acervo.linha_de_base = base.normas;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        // O commit da coleta, quando a pasta traz, vai em todas as referências.
        if let Ok(c) = fs::read_to_string(pasta.join("ctresb-commit.txt")) {
            let c = c.trim().to_string();
            if !c.is_empty() {
                for r in acervo.refs.values_mut() {
                    r.commit = Some(c.clone());
                }
            }
        }
        Ok(acervo)
    }

    fn absorver(&mut self, arquivo: &Path, id: &str, nome: &str) -> Result<(), ErroAcervo> {
        let texto = fs::read_to_string(arquivo)?;
        let mut invalidas = Vec::new();
        let mut nome_da_norma = None;
        let mapa = self.normas.entry(id.to_string()).or_default();
        let id = id.to_string();
        for (i, ln) in texto.lines().enumerate() {
            if ln.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<LinhaJsonl>(ln) {
                Ok(linha) if !linha.texto.as_deref().unwrap_or_default().is_empty() => {
                    let LinhaJsonl {
                        artigo,
                        texto: t,
                        nome,
                        revogada,
                        versao_texto,
                        fonte,
                        caminho,
                        linhas,
                        sha256,
                    } = linha;
                    nome_da_norma = nome_da_norma.or(nome);
                    let mut chave = chave_do_acervo(&artigo);
                    let texto = t.unwrap_or_default();
                    match (rotulo_trocado(&chave, &texto), mapa.get(&chave)) {
                        // O 17-O gravado como "17" não toma o lugar do 17 de verdade.
                        (Some(rotulo), Some(_)) if mapa.contains_key(&rotulo) => continue,
                        (Some(rotulo), Some(_)) => chave = rotulo,
                        // Nem fica nele quando o 17 vem depois.
                        (None, Some(antes)) => {
                            let livre = rotulo_trocado(&chave, antes)
                                .filter(|rotulo| !mapa.contains_key(rotulo));
                            let referencia = self.refs.remove(&(id.clone(), chave.clone()));
                            if let (Some(rotulo), Some(antes)) = (livre, mapa.remove(&chave)) {
                                mapa.insert(rotulo.clone(), antes);
                                if let Some(r) = referencia {
                                    self.refs.insert((id.clone(), rotulo), r);
                                }
                            }
                        }
                        (_, None) => {}
                    }
                    mapa.insert(chave.clone(), texto);
                    // A primeira linha que traz os campos guarda a meta da norma.
                    if !self.meta.contains_key(&id)
                        && (revogada || versao_texto.is_some() || fonte.is_some())
                    {
                        self.meta.insert(
                            id.clone(),
                            MetaNorma {
                                revogada,
                                versao_texto,
                                fonte,
                            },
                        );
                    }
                    // Com caminho, linhas e sha256 dá para apontar o trecho exato na fonte.
                    if let (Some(caminho), Some((de, ate)), Some(sha256)) =
                        (caminho, linhas, sha256)
                    {
                        self.refs.insert(
                            (id.clone(), chave),
                            Referencia {
                                caminho,
                                linhas: (de, ate),
                                sha256,
                                commit: None,
                            },
                        );
                    }
                }
                Ok(_) => {}
                Err(_) => invalidas.push((nome.to_string(), i + 1)),
            }
        }
        self.colados.insert(id.clone(), OnceLock::new());
        self.linhas_invalidas.extend(invalidas);
        if let Some(nome) = nome_da_norma {
            self.registrar_nome(&id, &nome);
        }
        Ok(())
    }

    /// As linhas do acervo que não são JSON válido: (arquivo, número da linha).
    pub fn linhas_invalidas(&self) -> &[(String, usize)] {
        &self.linhas_invalidas
    }

    /// Os metadados que a primeira linha da norma trouxe (revogação, versão do texto, fonte).
    pub fn meta(&self, id: &str) -> Option<&MetaNorma> {
        self.meta.get(id)
    }

    /// A referência de trecho que a linha guardou: caminho, linhas e sha256.
    pub fn referencia(&self, id: &str, chave: &str) -> Option<&Referencia> {
        self.refs.get(&(id.to_string(), chave.to_string()))
    }

    /// O texto inteiro do artigo que a conferência confirmou.
    pub fn texto(&self, item: &Item) -> Option<&str> {
        let norma = self.normas.get(item.norma_id.as_deref()?)?;
        let chave = normalizar_artigo(item.citacao.artigo.as_deref()?);
        let texto = variantes_milhar(&chave).iter().find_map(|v| norma.get(v))?;
        Some(texto)
    }

    /// A norma citada, pelo apelido da tabela, pelo número ou pelo nome que o acervo dá a ela.
    fn id_da_norma(&self, citada: &str) -> Option<String> {
        let (nome, _) = separar_ano(citada);
        resolver_alias(nome)
            .or_else(|| self.id_pelo_numero(citada))
            .or_else(|| self.id_pelo_nome(nome))
    }

    /// "Lei 13.966/2019" é a norma `lei-13966`, ou a que tem "(13.966/2019)" no nome.
    fn id_pelo_numero(&self, citada: &str) -> Option<String> {
        let citada = numero_da_norma(citada)?;
        let com_nome = self.numeros.get(&(citada.tipo, citada.numero.clone()));
        if let Some((id, ano)) = com_nome {
            // O número de decreto se repete, e o estado também tem os seus: sem o ano, não serve.
            return match (citada.ano, ano) {
                (Some(citado), Some(ano)) => mesmo_ano(citado, *ano),
                _ => citada.tipo != "dec",
            }
            .then(|| id.clone());
        }
        let id = format!("{}-{}", citada.tipo, citada.numero);
        self.normas.contains_key(&id).then_some(id)
    }

    /// O ano da norma, do nome que o acervo dá a ela.
    fn ano_da_norma(&self, id: &str) -> Option<i32> {
        let do_nome = self.numeros.values().filter(|(dono, _)| dono == id);
        do_nome.filter_map(|(_, ano)| ano.map(ano_inteiro)).min()
    }

    fn id_pelo_nome(&self, nome: &str) -> Option<String> {
        let candidatos = sem_a_cauda(nome);
        candidatos.iter().find_map(|n| self.nomes.get(n)?.clone())
    }

    /// Guarda o número e o nome da norma: "Lei do Cheque (7.357/1985)".
    fn registrar_nome(&mut self, id: &str, nome: &str) {
        let numero = nome.split_once('(').and_then(|(_, n)| numero_da_norma(n));
        if let Some(n) = numero.filter(|n| n.ano.is_some()) {
            let chave = (n.tipo, n.numero);
            self.numeros.entry(chave).or_insert((id.to_string(), n.ano));
        }
        for nome in nomes_por_extenso(nome) {
            // Nome de duas normas não diz qual delas é.
            self.nomes
                .entry(nome)
                .and_modify(|dono| {
                    if dono.as_deref() != Some(id) {
                        *dono = None;
                    }
                })
                .or_insert(Some(id.to_string()));
        }
    }

    /// Acervo montado na memória (testes, ou um acervo vindo de outro lugar).
    pub fn de_memoria(normas: Vec<(&str, Vec<(&str, &str)>)>) -> Self {
        let normas = normas
            .into_iter()
            .map(|(id, arts)| {
                let mapa = arts
                    .into_iter()
                    .map(|(a, t)| (a.to_uppercase(), t.to_string()))
                    .collect();
                (id.to_string(), mapa)
            })
            .collect();
        Self {
            normas,
            ..Self::default()
        }
    }

    /// Troca a linha de base (norma → verbetes de quando estava completa).
    #[cfg(test)]
    pub fn com_linha_de_base(mut self, base: HashMap<String, usize>) -> Self {
        self.linha_de_base = base;
        self
    }

    /// Quantos dispositivos o acervo tem.
    pub fn total_verbetes(&self) -> usize {
        self.normas.values().map(HashMap::len).sum()
    }

    /// Quantas normas o acervo tem.
    pub fn total_normas(&self) -> usize {
        self.normas.len()
    }

    /// As normas abaixo da linha de base: (id, tem, esperado).
    pub fn abaixo_da_base(&self) -> Vec<(String, usize, usize)> {
        let mut v: Vec<_> = self
            .linha_de_base
            .iter()
            .filter_map(|(id, &esperado)| {
                let tem = self.normas.get(id).map_or(0, HashMap::len);
                (tem < esperado).then(|| (id.clone(), tem, esperado))
            })
            .collect();
        v.sort();
        v
    }

    /// Acervo abaixo do piso ou com alguma norma abaixo da linha de base.
    pub fn degradado(&self) -> bool {
        self.total_verbetes() < PISO_ACERVO || !self.abaixo_da_base().is_empty()
    }
}

/// O veredito de uma citação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Veredito {
    /// O dispositivo está no acervo, até a parte citada. Não atesta que a frase ao redor diz o que ele diz.
    Confirmada { trecho: String },
    /// A norma está completa no acervo e o artigo, ou a parte citada dele, não existe nela.
    Inexistente { motivo: String },
    /// Não dá para afirmar nem negar: conferir na fonte.
    ForaDoCorpus { motivo: String },
    /// A redação citada é posterior à data dos fatos: conferir a que valia na época.
    ForaDaVigencia { motivo: String },
}

/// Uma citação e o seu veredito.
#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub citacao: Citacao,
    /// O id da norma no acervo, quando o nome foi reconhecido.
    pub norma_id: Option<String>,
    /// A referência no acervo, quando o veredito é Confirmada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referencia: Option<Referencia>,
    #[serde(flatten)]
    pub veredito: Veredito,
}

/// O resultado da conferência de um texto.
#[derive(Debug, Clone, Serialize)]
pub struct Relatorio {
    pub itens: Vec<Item>,
    pub confirmadas: usize,
    pub inexistentes: usize,
    pub fora: usize,
    /// Citações com ⏳ (redação posterior aos fatos).
    pub fora_da_vigencia: usize,
    /// Menções com cara de citação que o extrator não leu: não foram conferidas.
    pub nao_classificadas: Vec<String>,
    /// Frases que afirmam uma regra de contratos, sociedades ou família que já não vale.
    pub vencidas: Vec<crate::vencidas::Vencida>,
    pub acervo_degradado: bool,
    pub verbetes: usize,
    pub normas: usize,
    /// Normas abaixo da linha de base: (id, tem, esperado).
    pub abaixo_da_base: Vec<(String, usize, usize)>,
    /// Linhas do acervo que não são JSON válido e ficaram de fora.
    pub linhas_invalidas: usize,
}

impl Relatorio {
    /// Alguma citação de artigo que não existe (o portão deve reprovar).
    pub fn tem_inexistente(&self) -> bool {
        self.inexistentes > 0
    }
}

fn fora(motivo: impl Into<String>) -> Veredito {
    Veredito::ForaDoCorpus {
        motivo: motivo.into(),
    }
}

fn veredito_da_sumula(c: &Citacao, acervo: &Acervo) -> (Option<(String, String)>, Veredito) {
    let num = c.artigo.as_deref().unwrap_or_default();
    let tribunal = c.norma.as_deref().unwrap_or_default();
    let (alvo, chave) = if c.vinculante {
        ("stf-sumulas-vinculantes-pdf", format!("SV-{num}"))
    } else if tribunal == "STJ" {
        ("stj-sumulas-anotadas", format!("SUM-{num}"))
    } else if tribunal == "TST" {
        ("tst-livro-completo", format!("SUM-{num}"))
    } else {
        return (
            None,
            fora("súmula sem tribunal identificável (ou do STF e não vinculante)"),
        );
    };
    let mapa = acervo.normas.get(alvo);
    if let Some(t) = mapa.and_then(|m| m.get(&chave)) {
        return (
            Some((alvo.to_string(), chave.clone())),
            Veredito::Confirmada {
                trecho: primeiros(t, 220),
            },
        );
    }
    // Compilação de súmulas é uma fotografia parcial: a ausência nunca acusa.
    let prefixo = chave.trim_end_matches(|c: char| c.is_ascii_digit());
    let teto = mapa
        .into_iter()
        .flat_map(HashMap::keys)
        .filter_map(|k| k.strip_prefix(prefixo)?.parse::<u64>().ok())
        .max();
    let teto = teto.map_or_else(|| "?".to_string(), |t| t.to_string());
    (
        None,
        fora(format!(
            "{chave} não consta na compilação coletada (teto {prefixo}{teto}; pode ser recente, \
 cancelada ou fora da cobertura); conferir na fonte"
        )),
    )
}

fn veredito_do_artigo(
    c: &Citacao,
    acervo: &Acervo,
    abaixo: &[(String, usize, usize)],
    ano_fatos: Option<i32>,
    com_partes: bool,
) -> (Option<String>, Veredito) {
    let bruto = c.norma.as_deref().unwrap_or_default();
    let Some(id) = acervo.id_da_norma(bruto) else {
        return (None, fora(format!("norma não reconhecida: \"{bruto}\"")));
    };
    // "Código Civil de 1916" e "CPC/73": o acervo só tem a norma que veio depois.
    let ano = separar_ano(bruto).1;
    if let Some(antiga) = antecessora(&id).filter(|a| {
        let da_antiga = a.trim_end_matches(')').rsplit('/').next();
        let da_antiga = da_antiga.and_then(|a| a.parse().ok());
        ano.zip(da_antiga).is_some_and(|(a, b)| mesmo_ano(a, b))
    }) {
        return (
            Some(id),
            fora(format!(
                "a citação é de {antiga}, que o acervo não guarda; conferir na fonte"
            )),
        );
    }
    let Some(mapa) = acervo.normas.get(&id) else {
        return (
            Some(id.clone()),
            fora(format!("norma reconhecida ({id}) mas fora do acervo")),
        );
    };
    let chave = normalizar_artigo(c.artigo.as_deref().unwrap_or_default());
    let colados = acervo.colados.get(&id);
    let colados = colados.map(|c| c.get_or_init(|| colados_em_duvida(mapa)));
    if colados.is_some_and(|c| c.contains(&chave.replace('.', ""))) {
        let motivo = format!(
            "o acervo traz o art. {chave} de {id} junto do texto de outro artigo, e não dá para \
             saber qual redação vale; conferir na fonte"
        );
        return (Some(id), fora(motivo));
    }
    if let Some(t) = variantes_milhar(&chave).iter().find_map(|v| mapa.get(v)) {
        if let Some(rotulo) = rotulo_trocado(&chave, t) {
            let motivo = format!(
                "o acervo guarda o texto do art. {rotulo} de {id} no lugar do art. {chave}; \
                 conferir na fonte"
            );
            return (Some(id), fora(motivo));
        }
        let citado = c.dispositivo.as_deref().filter(|_| com_partes);
        let parte = citado.map_or(Parte::Artigo, |citado| parte_citada(citado, "", t));
        let veredito = veredito_da_parte(c, &id, &parte, acervo);
        let veredito = veredito.unwrap_or_else(|| Veredito::Confirmada {
            trecho: primeiros(t, 220),
        });
        // A parte que não existe continua 🔴 em qualquer data.
        if !matches!(veredito, Veredito::Inexistente { .. }) {
            let inicio = inicio_da_norma(&id)
                .or_else(|| acervo.ano_da_norma(&id))
                .or(ano.map(ano_inteiro));
            let motivo = ano_fatos
                .filter(|_| segue_os_fatos(&id))
                .and_then(|fatos| motivo_da_vigencia(c, inicio, &parte, t, fatos));
            if let Some(motivo) = motivo {
                return (Some(id), Veredito::ForaDaVigencia { motivo });
            }
        }
        return (Some(id), veredito);
    }
    let sem_milhar = chave.replace('.', "");
    let sob_outro_numero = mapa
        .iter()
        .find(|(k, t)| rotulo_trocado(k, t).is_some_and(|r| r == sem_milhar));
    let motivo = if let Some((outra, _)) = sob_outro_numero {
        Some(format!(
            "o acervo guarda o texto do art. {chave} de {id} no lugar do art. {outra}; conferir \
             na fonte"
        ))
    } else if eh_edicao_datada(&id) {
        Some(format!(
            "art. {chave} não consta na edição coletada de {id} (edição datada: pode ser emenda \
             recente ou trecho fora do PDF); conferir na fonte"
        ))
    } else if let Some((_, tem, esperado)) = abaixo.iter().find(|(n, _, _)| *n == id) {
        Some(format!(
            "a coleção de {id} está incompleta ({tem} de {esperado} verbetes da linha de base): \
             não sei dizer se o art. {chave} existe; conferir na fonte"
        ))
    } else if acervo.total_verbetes() < PISO_ACERVO {
        Some(format!(
            "acervo abaixo do piso ({} de {PISO_ACERVO} verbetes): sem acervo não há como \
             negar o art. {chave}; conferir na fonte",
            acervo.total_verbetes()
        ))
    } else if let Some(ant) = antecessora(&id) {
        let teto = mapa
            .keys()
            .filter_map(|k| numero_do_artigo(k))
            .max()
            .unwrap_or(0);
        // Artigo com letra também tem de caber: "2.750-B" passa do fim dos dois códigos.
        let na_faixa = numero_do_artigo(&chave)
            .is_some_and(|n| n.saturating_mul(10) <= teto.saturating_mul(12));
        na_faixa.then(|| {
            format!(
                "art. {chave} não consta na redação vigente de {id}, mas esta norma substituiu \
                 {ant}, cuja redação o acervo não guarda; conferir na fonte"
            )
        })
    } else {
        None
    };
    let veredito = match motivo {
        Some(m) => fora(m),
        None => match acervo.meta(&id) {
            Some(m) if m.revogada => fora(format!(
                "a norma {id} está marcada como revogada no acervo; conferir na fonte"
            )),
            Some(m) if !texto_compilado(m) => {
                let v = m.versao_texto.as_deref().unwrap_or_default();
                fora(format!(
                    "o acervo guarda a redação \"{v}\" de {id}, não o texto compilado vigente; \
  conferir na fonte"
                ))
            }
            _ => Veredito::Inexistente {
                motivo: format!("art. {chave} não consta em {id} (redação vigente)"),
            },
        },
    };
    (Some(id), veredito)
}

/// Por que o texto citado podia não valer no ano dos fatos. Olha só a parte citada: o § 5º incluído
/// depois não põe em dúvida o § 1º.
fn motivo_da_vigencia(
    c: &Citacao,
    inicio: Option<i32>,
    parte: &Parte,
    artigo: &str,
    fatos: i32,
) -> Option<String> {
    let posterior = inicio.and_then(|ano| norma_posterior(ano, fatos));
    posterior.or_else(|| match parte {
        Parte::Artigo => artigo_fora_da_vigencia(&texto_vigente(artigo), artigo, fatos),
        Parte::Texto { citado, .. } if so_o_caput(c) => {
            artigo_fora_da_vigencia(citado, artigo, fatos)
        }
        Parte::Texto { citado, .. } => fora_da_vigencia(citado, artigo, fatos),
        Parte::SemVigor(_) => revogado_depois(artigo, fatos),
        Parte::NaoExiste(_) | Parte::EmOutroLugar { .. } | Parte::NaoLida => None,
    })
}

/// "art. 5º, caput": o texto dele traz também os incisos, que a citação não quis.
fn so_o_caput(c: &Citacao) -> bool {
    static CAPUT: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^\W*(?:art[a-z]*\.?\s*[\d.]+[^\s,]*\W*)?caput(?:\W*d[oe]\s+art\S*\s+\S+)?\W*$",
        )
        .ok()
    });
    let citado = c.dispositivo.as_deref().unwrap_or_default();
    CAPUT.as_ref().is_some_and(|r| r.is_match(citado))
}

/// "Lei 9.099/95" é de 1995 e "Lei 14.133/21", de 2021.
fn ano_inteiro(ano: u32) -> i32 {
    let ano = i32::try_from(ano).unwrap_or(i32::MAX);
    match ano {
        0..=39 => ano + 2000,
        40..=99 => ano + 1900,
        _ => ano,
    }
}

/// O veredito do parágrafo, do inciso e da alínea citados, quando o artigo existe.
fn veredito_da_parte(c: &Citacao, id: &str, parte: &Parte, acervo: &Acervo) -> Option<Veredito> {
    let citado = c.dispositivo.as_deref()?;
    let numero = c.artigo.as_deref().unwrap_or_default();
    let parte = match parte {
        Parte::Artigo => return None,
        Parte::Texto { citado, .. } => {
            return Some(Veredito::Confirmada {
                trecho: primeiros(citado, 220),
            });
        }
        Parte::NaoLida => {
            return Some(fora(format!(
                "o art. {numero} existe em {id}, mas não deu para ter certeza da parte citada \
                 (\"{citado}\"); conferir na fonte"
            )));
        }
        Parte::EmOutroLugar { citada, onde } => {
            return Some(fora(format!(
                "o art. {numero} de {id} não tem {citada} no caput, mas tem {onde}; conferir se é \
                 essa a parte citada"
            )));
        }
        Parte::SemVigor(parte) if parte == "texto" => {
            return Some(fora(format!(
                "o art. {numero} de {id} está revogado, vetado ou com a vigência encerrada; conferir na fonte"
            )));
        }
        Parte::SemVigor(parte) => {
            return Some(fora(format!(
                "no art. {numero} de {id}, {parte} está revogado, vetado ou com a vigência encerrada; conferir na fonte"
            )));
        }
        Parte::NaoExiste(parte) => parte,
    };
    let falta = format!("o art. {numero} existe em {id}, mas não tem {parte}");
    let mapa = acervo.normas.get(id)?;
    let meta = acervo.meta(id);
    let duvida = if ambigua(citado) {
        Some("a letra solta pode não ser uma alínea".to_string())
    } else if eh_edicao_datada(id) {
        Some("a edição coletada pode não ter emenda recente".to_string())
    } else if meta.is_some_and(|m| m.revogada || !texto_compilado(m)) {
        Some("o acervo não guarda o texto vigente desta norma".to_string())
    } else {
        // Citação antiga: o § 4º do art. 20 era do CPC de 1973. Um § 99 nenhum dos dois tem.
        antecessora(id)
            .filter(|_| {
                let maior = mapa.values().filter_map(|t| maior_paragrafo(t)).max();
                maior_paragrafo(citado).is_none_or(|p| Some(p) <= maior)
            })
            .map(|antiga| format!("pode ser de {antiga}, que esta norma substituiu"))
    };
    Some(match duvida {
        Some(motivo) => fora(format!("{falta}; {motivo}; conferir na fonte")),
        None => Veredito::Inexistente { motivo: falta },
    })
}

/// "art. 5º, e, ainda, da CF": a vogal solta entre vírgulas pode ser só uma palavra da frase, e o
/// "x" pode ser o inciso X.
fn ambigua(citado: &str) -> bool {
    citado
        .split(',')
        .any(|p| matches!(p.trim(), "a" | "e" | "o" | "i" | "v" | "x" | "l" | "c"))
}

fn texto_compilado(meta: &MetaNorma) -> bool {
    meta.versao_texto.as_deref().is_none_or(|v| {
        let v = v.to_lowercase();
        v.contains("vigente") || v.contains("compilad")
    })
}

/// Confere todas as citações do texto contra o acervo.
pub fn verificar(texto: &str, acervo: &Acervo) -> Relatorio {
    verificar_na_data(texto, acervo, None)
}

/// Como [`verificar`], mas para no artigo: para quem confere a parte citada por conta própria.
pub fn verificar_so_artigos(texto: &str, acervo: &Acervo) -> Relatorio {
    conferir(texto, acervo, None, false)
}

/// Como [`verificar`], e com o ano dos fatos marca ⏳ o que podia não valer nele: a redação ou a
/// norma posterior, e o texto que só foi revogado depois.
pub fn verificar_na_data(texto: &str, acervo: &Acervo, ano_fatos: Option<i32>) -> Relatorio {
    conferir(texto, acervo, ano_fatos, true)
}

fn conferir(texto: &str, acervo: &Acervo, ano_fatos: Option<i32>, com_partes: bool) -> Relatorio {
    let abaixo = acervo.abaixo_da_base();
    let citacoes = extrair_citacoes(texto);
    let nao_classificadas = mencoes_nao_classificadas(texto, &citacoes);
    let itens: Vec<Item> = citacoes
        .into_iter()
        .map(|c| {
            let (norma_id, referencia, veredito) = match c.tipo {
                Tipo::Generica => (
                    None,
                    None,
                    fora("menção genérica, sem artigo específico; conferir na fonte"),
                ),
                Tipo::Sumula => {
                    let (achada, veredito) = veredito_da_sumula(&c, acervo);
                    let referencia =
                        achada.and_then(|(id, chave)| acervo.referencia(&id, &chave).cloned());
                    (None, referencia, veredito)
                }
                Tipo::Artigo => {
                    let (norma_id, veredito) =
                        veredito_do_artigo(&c, acervo, &abaixo, ano_fatos, com_partes);
                    let chave = normalizar_artigo(c.artigo.as_deref().unwrap_or_default());
                    let referencia = norma_id.as_deref().and_then(|id| {
                        variantes_milhar(&chave)
                            .iter()
                            .find_map(|v| acervo.referencia(id, v).cloned())
                    });
                    (norma_id, referencia, veredito)
                }
            };
            Item {
                citacao: c,
                norma_id,
                referencia,
                veredito,
            }
        })
        .collect();
    let conta = |f: fn(&Veredito) -> bool| itens.iter().filter(|i| f(&i.veredito)).count();
    Relatorio {
        confirmadas: conta(|v| matches!(v, Veredito::Confirmada { .. })),
        inexistentes: conta(|v| matches!(v, Veredito::Inexistente { .. })),
        fora: conta(|v| matches!(v, Veredito::ForaDoCorpus { .. })),
        fora_da_vigencia: conta(|v| matches!(v, Veredito::ForaDaVigencia { .. })),
        itens,
        nao_classificadas,
        vencidas: crate::vencidas::procurar(texto, ano_fatos),
        acervo_degradado: acervo.degradado(),
        verbetes: acervo.total_verbetes(),
        normas: acervo.total_normas(),
        abaixo_da_base: abaixo,
        linhas_invalidas: acervo.linhas_invalidas().len(),
    }
}

/// O relatório para gente ler. A última linha é sempre `◻ fim-da-conferencia`: saída cortada
/// antes dela não foi conferida até o fim.
pub fn relatorio_texto(r: &Relatorio) -> String {
    let mut out = String::new();
    for i in &r.itens {
        let (marca, detalhe) = match &i.veredito {
            Veredito::Confirmada { trecho } => ("✅", trecho),
            Veredito::Inexistente { motivo } => ("🔴", motivo),
            Veredito::ForaDoCorpus { motivo } => ("⚠️", motivo),
            Veredito::ForaDaVigencia { motivo } => ("⏳", motivo),
        };
        out.push_str(&format!("{marca} {}\n   └─ {detalhe}\n", i.citacao.texto));
    }
    if r.acervo_degradado {
        out.push_str(&format!(
            "🔴 ACERVO DEGRADADO: {} verbete(s) em {} norma(s).\n",
            r.verbetes, r.normas
        ));
        for (id, tem, esperado) in r.abaixo_da_base.iter().take(5) {
            out.push_str(&format!("   · {id}: {tem} de {esperado} verbetes\n"));
        }
        if r.abaixo_da_base.is_empty() {
            out.push_str(&format!(
                "   Abaixo do piso ({PISO_ACERVO}): sem acervo não há conferência.\n"
            ));
        }
    } else {
        out.push_str(&format!(
            "acervo: {} verbetes em {} normas\n",
            r.verbetes, r.normas
        ));
    }
    if r.linhas_invalidas > 0 {
        out.push_str(&format!(
            "   ⚠️  {} linha(s) do acervo não são JSON válido e ficaram de fora.\n",
            r.linhas_invalidas
        ));
    }
    out.push_str(&format!(
        "\n{} citações: {} ✅ · {} 🔴 · {} ⚠️ · {} ⏳\n",
        r.itens.len(),
        r.confirmadas,
        r.inexistentes,
        r.fora,
        r.fora_da_vigencia
    ));
    if r.confirmadas + r.inexistentes + r.fora + r.fora_da_vigencia != r.itens.len() {
        out.push_str("   🔴 A SOMA NÃO FECHA: não confie neste resumo.\n");
    }
    if !r.nao_classificadas.is_empty() {
        out.push_str(&format!(
            "   🔴 {} menção(ões) com cara de citação que o verificador NÃO leu (não foram \
             conferidas):\n",
            r.nao_classificadas.len()
        ));
        for m in r.nao_classificadas.iter().take(8) {
            out.push_str(&format!("      · \"{m}\"\n"));
        }
    }
    for v in &r.vencidas {
        out.push_str(&format!(
            "🟠 REGRA VENCIDA: \"{}\"\n   └─ hoje: {} Fonte: {}, conferida em {}.\n",
            v.trecho, v.hoje, v.fonte, v.conferida_em
        ));
    }
    if r.confirmadas > 0 {
        out.push_str(
            "   ℹ️  ✅ = o dispositivo existe no acervo. NÃO quer dizer que a frase ao redor diz o \
             que ele diz: leia o trecho e compare.\n",
        );
    }
    out.push_str("◻ fim-da-conferencia\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn montar(cdc: &str) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("jsonl/codigos")).unwrap();
        std::fs::write(d.path().join("jsonl/codigos/cdc.jsonl"), cdc).unwrap();
        let cc: String = (1..=150)
            .map(|i| format!("{{\"artigo\":\"{i}\",\"texto\":\"t{i}\"}}\n"))
            .collect();
        std::fs::write(d.path().join("jsonl/codigos/cc.jsonl"), cc).unwrap();
        std::fs::write(d.path().join("ctresb-commit.txt"), "abc1234\n").unwrap();
        d
    }

    fn classe(it: &Item) -> &'static str {
        match &it.veredito {
            Veredito::Confirmada { .. } => "confirmada",
            Veredito::Inexistente { .. } => "inexistente",
            Veredito::ForaDoCorpus { .. } => "fora",
            Veredito::ForaDaVigencia { .. } => "vigencia",
        }
    }

    fn checar(texto: &str, d: &tempfile::TempDir) -> Item {
        let acervo = Acervo::carregar(d.path()).expect("acervo");
        let rel = verificar(texto, &acervo);
        rel.itens.into_iter().next().expect("1 item")
    }

    #[test]
    fn revogada_abaixo_do_piso_vira_fora_do_corpus() {
        let d = montar("{\"artigo\":\"1\",\"texto\":\"x\",\"revogada\":true}\n");
        let it = checar("art. 999 do CDC", &d);
        assert_eq!(classe(&it), "fora", "citacao {:?}", it.citacao);
    }

    #[test]
    fn versao_texto_original_rebaixa() {
        let d = montar("{\"artigo\":\"1\",\"texto\":\"x\",\"versao_texto\":\"original\"}\n");
        let it = checar("art. 999 do CDC", &d);
        assert_eq!(classe(&it), "fora", "citacao {:?}", it.citacao);
    }

    #[test]
    fn confirmada_traz_caminho_linhas_sha256_e_commit() {
        let arts: String = (1..=150)
            .map(|i| format!("{{\"artigo\":\"{i}\",\"texto\":\"t{i}\"}}\n"))
            .collect();
        let cdc = format!(
  "{arts}{{\"artigo\":\"999\",\"texto\":\"x\",\"caminho\":\"jsonl/codigos/cdc.jsonl\",\"linhas\":[999,1000],\"sha256\":\"ab12\"}}\n"
 );
        let d = montar(&cdc);
        let it = checar("art. 999 do CDC", &d);
        assert_eq!(classe(&it), "confirmada", "citacao {:?}", it.citacao);
        let r = format!("{:?}", it.referencia);
        assert!(
            r.contains("cdc.jsonl")
                && r.contains("999")
                && r.contains("ab12")
                && r.contains("abc1234"),
            "referencia: {r}"
        );
    }

    /// O Código Civil com os arts. 1 a 120: acima do piso.
    fn acervo() -> Acervo {
        let nums: Vec<String> = (1..=120).map(|i| i.to_string()).collect();
        let arts = nums
            .iter()
            .map(|n| (n.as_str(), "texto do artigo"))
            .collect();
        Acervo::de_memoria(vec![
            ("codigo-civil", arts),
            ("cdc", vec![("6", "São direitos básicos do consumidor...")]),
            (
                "stj-sumulas-anotadas",
                vec![("SUM-385", "Da anotação irregular...")],
            ),
        ])
    }

    fn veredito(texto: &str, a: &Acervo) -> Veredito {
        let r = verificar(texto, a);
        assert_eq!(r.itens.len(), 1, "{:?}", r.itens);
        r.itens[0].veredito.clone()
    }

    #[test]
    fn confirma_o_que_existe() {
        let v = veredito("art. 10 do Código Civil", &acervo());
        assert_eq!(
            v,
            Veredito::Confirmada {
                trecho: "texto do artigo".into()
            }
        );
        assert!(matches!(
            veredito("CDC, art. 6º", &acervo()),
            Veredito::Confirmada { .. }
        ));
        assert!(matches!(
            veredito("Súmula 385 do STJ", &acervo()),
            Veredito::Confirmada { .. }
        ));
    }

    #[test]
    fn acusa_artigo_inexistente_em_norma_completa() {
        let r = verificar("art. 999 do Código Civil", &acervo());
        assert!(r.tem_inexistente());
        // Ponto de milhar não engana a faixa: 1.999 está muito acima de 120 × 1,2.
        assert!(verificar("art. 1.999 do Código Civil", &acervo()).tem_inexistente());
        assert!(matches!(r.itens[0].veredito, Veredito::Inexistente { .. }));
    }

    #[test]
    fn a_parte_citada_precisa_existir_no_artigo() {
        let a = Acervo::de_memoria(vec![
            ("cdc", vec![
                ("6", "Art. 6º São direitos básicos: I - a vida; II - a educação; X - (Vetado);"),
                ("12", "Art. 12. O fabricante responde. § 1º O produto é defeituoso. § 2º (Revogado)."),
                ("49", "Art. 49. O consumidor pode desistir. Parágrafo único. Os valores serão devolvidos."),
            ]),
            ("codigo-processo-civil", vec![("20", "Art. 20. É admissível a ação declaratória."),
                ("85", "Art. 85. A sentença condenará. § 1º São devidos honorários. § 20. Aplica-se o disposto."),
            ]),
        ]);
        let classe_de = |t: &str| classe(&verificar(t, &a).itens[0]);
        for (texto, esperado) in [
            ("art. 49, parágrafo único, do CDC", "confirmada"),
            ("parágrafo único do art. 49 do CDC", "confirmada"),
            ("CDC, art. 6º, II", "confirmada"),
            ("art. 6º do CDC", "confirmada"),
            ("art. 12, § 9º, do CDC", "inexistente"),
            ("§ 9º do art. 12 do CDC", "inexistente"),
            ("CDC, art. 12, § 9º", "inexistente"),
            ("art. 6º, XC, do CDC", "inexistente"),
            ("art. 6º, X, do CDC", "fora"),
            ("art. 12, § 2º, do CDC", "fora"),
            ("art. 12, e, ainda, do CDC", "fora"),
            ("art. 6º, x, do CDC", "fora"),
            ("CDC, art. 6º, xi.", "fora"),
            ("art. 85, § 99, do CPC", "inexistente"),
            ("art. 20, § 4º, do CPC", "fora"),
        ] {
            assert_eq!(classe_de(texto), esperado, "{texto}");
        }
        let r = verificar("CDC, art. 49, parágrafo único", &a);
        let Veredito::Confirmada { trecho } = &r.itens[0].veredito else {
            panic!("{:?}", r.itens);
        };
        assert!(
            trecho.contains("devolvidos") && !trecho.contains("desistir"),
            "{trecho}"
        );
        assert_eq!(
            verificar_so_artigos("CDC, art. 12, § 9º", &a).confirmadas,
            1
        );
    }

    #[test]
    fn na_faixa_da_antecessora_nao_acusa() {
        // Teto do acervo de teste = 120; 130 está dentro de 120 × 1,2.
        assert!(matches!(
            veredito("art. 130 do Código Civil", &acervo()),
            Veredito::ForaDoCorpus { .. }
        ));
        assert!(matches!(
            veredito("art. 50-A do Código Civil", &acervo()),
            Veredito::ForaDoCorpus { .. }
        ));
    }

    #[test]
    fn artigo_com_letra_acima_da_faixa_e_acusado() {
        assert!(verificar("art. 2.750-B do Código Civil", &acervo()).tem_inexistente());
    }

    #[test]
    fn sem_acervo_suficiente_nao_acusa() {
        let pequeno = Acervo::de_memoria(vec![("cdc", vec![("1", "t"), ("2", "t")])]);
        let r = verificar("art. 999 do CDC", &pequeno);
        assert!(!r.tem_inexistente());
        assert!(r.acervo_degradado);
    }

    #[test]
    fn redacao_posterior_aos_fatos_vira_ampulheta() {
        let a = Acervo::de_memoria(vec![(
            "cdc",
            vec![(
                "6",
                "São direitos... (Redação dada pela Lei nº 14.181, de 2021)",
            )],
        )]);
        let r = verificar_na_data("art. 6º do CDC", &a, Some(2019));
        assert!(matches!(
            r.itens[0].veredito,
            Veredito::ForaDaVigencia { .. }
        ));
        assert_eq!(r.fora_da_vigencia, 1);
        assert!(relatorio_texto(&r).contains("⏳"));
        let r = verificar_na_data("art. 6º do CDC", &a, Some(2022));
        assert!(matches!(r.itens[0].veredito, Veredito::Confirmada { .. }));
        let r = verificar("art. 6º do CDC", &a);
        assert!(matches!(r.itens[0].veredito, Veredito::Confirmada { .. }));
    }

    #[test]
    fn a_vigencia_olha_so_a_parte_citada() {
        let artigo = "O contrato:\n\n**§ 1º** Vale.\n\n**§ 2º** (Revogado pela Lei nº 13.467, \
                      de 2017)\n\n**§ 3º** Cai. (Incluído pela Lei nº 14.181, de 2021)";
        let a = Acervo::de_memoria(vec![
            (
                "cdc",
                vec![
                    ("6", artigo),
                    (
                        "7",
                        "Vale.\n\n**§ 1º** Cai. (Redação dada pela Lei nº 14.181, de 2021)",
                    ),
                    (
                        "8",
                        "São:\n\nI - um;\n\nII - dois. (Incluído pela Lei nº 14.181, de 2021)",
                    ),
                ],
            ),
            ("codigo-processo-civil", vec![("6", artigo)]),
            ("lei-13966", vec![("1", "A franquia.")]),
        ])
        .com_linha_de_base(HashMap::new());
        let marca = |texto: &str, ano| {
            let r = verificar_na_data(texto, &a, Some(ano));
            classe(&r.itens[0])
        };
        assert_eq!(marca("art. 6º, § 1º, do CDC", 2015), "confirmada");
        // O parágrafo incluído depois não muda o artigo nem o caput; o reescrito, sim.
        assert_eq!(marca("art. 6º do CDC", 2015), "confirmada");
        assert_eq!(marca("art. 6º, caput, do CDC", 2015), "confirmada");
        assert_eq!(marca("art. 7º do CDC", 2015), "vigencia");
        assert_eq!(marca("art. 8º, caput, do CDC", 2015), "confirmada");
        assert_eq!(marca("art. 8º, caput e II, do CDC", 2015), "vigencia");
        assert_eq!(marca("art. 6º, § 3º, do CDC", 2015), "vigencia");
        assert_eq!(marca("art. 6º, § 3º, do CDC", 2022), "confirmada");
        // Revogado em 2017: em 2015 ainda valia, em 2018 já não.
        assert_eq!(marca("art. 6º, § 2º, do CDC", 2015), "vigencia");
        assert_eq!(marca("art. 6º, § 2º, do CDC", 2018), "fora");
        // A norma que ainda não existia.
        assert_eq!(marca("art. 6º, § 1º, do CDC", 1985), "vigencia");
        assert_eq!(marca("art. 1º da Lei 13.966/2019", 2015), "vigencia");
        assert_eq!(marca("art. 1º da Lei 13.966/2019", 2022), "confirmada");
        // A parte falsa não vira ⏳, e a lei de processo não segue a data dos fatos.
        assert_eq!(marca("art. 6º, § 9º, do CDC", 1985), "inexistente");
        assert_eq!(marca("art. 6º, § 3º, do CPC", 2015), "confirmada");
    }

    #[test]
    fn norma_abaixo_da_linha_de_base_nao_acusa() {
        let a = acervo().com_linha_de_base(HashMap::from([("codigo-civil".to_string(), 2000)]));
        let r = verificar("art. 999 do Código Civil", &a);
        assert!(!r.tem_inexistente());
        assert!(r.acervo_degradado);
    }

    #[test]
    fn sumula_ausente_e_norma_desconhecida_nunca_acusam() {
        assert!(matches!(
            veredito("Súmula 9999 do STJ", &acervo()),
            Veredito::ForaDoCorpus { .. }
        ));
        assert!(matches!(
            veredito("art. 3 da Lei 99.999/2099", &acervo()),
            Veredito::ForaDoCorpus { .. }
        ));
        assert!(matches!(
            veredito("art. 3 da Constituição do Estado da Bahia", &acervo()),
            Veredito::ForaDoCorpus { .. }
        ));
    }

    #[test]
    fn relatorio_fecha_a_soma_e_termina_no_marcador() {
        let r = verificar(
            "art. 10 do Código Civil, art. 999 do Código Civil e o artigo quinto da Carta.",
            &acervo(),
        );
        assert_eq!(r.confirmadas + r.inexistentes + r.fora, r.itens.len());
        assert_eq!(r.nao_classificadas.len(), 1);
        let t = relatorio_texto(&r);
        assert!(t.ends_with("◻ fim-da-conferencia\n"), "{t}");
        assert!(!t.contains("A SOMA NÃO FECHA"));
    }

    #[test]
    fn artigo_colado_em_outro_registro() -> Result<(), Box<dyn std::error::Error>> {
        // Lei 8.212/1991: o registro 21 guarda a redação antiga, e a vigente está no 20.
        let linhas = [
            ("20", "Art. 20. A contribuição do empregado é esta. § 1º Os valores serão reajustados. Art. 21. A alíquota do contribuinte individual é de vinte por cento. § 3º O segurado complementa. Art. 22. A empresa paga. Art. 23. A receita é a bruta."),
            ("21", "Art. 21. A alíquota dos segurados empresários é de vinte por cento."),
            ("22", "Art. 22.  A empresa paga."),
            ("23", "Art. 23. A receita é a líquida. (Redação dada pela Lei nº 1, de 2026)"),
        ];
        let linhas = linhas
            .into_iter()
            .map(|(a, t)| (a.to_string(), t))
            .chain((100..220).map(|n| (n.to_string(), "x")))
            .map(|(a, t)| format!("{{\"artigo\":\"{a}\",\"texto\":\"{t}\"}}\n"));
        let dir = tempfile::tempdir()?;
        fs::create_dir_all(dir.path().join("jsonl"))?;
        fs::write(
            dir.path().join("jsonl/lei-8212.jsonl"),
            linhas.collect::<String>(),
        )?;
        let acervo = Acervo::carregar(dir.path())?;
        let de = |citacao: &str| {
            let texto = format!("{citacao} da Lei 8.212/1991.");
            verificar(&texto, &acervo).itens.remove(0).veredito
        };
        assert!(matches!(de("art. 21"), Veredito::ForaDoCorpus { .. }));
        assert!(matches!(
            de("art. 21, § 3º,"),
            Veredito::ForaDoCorpus { .. }
        ));
        assert!(matches!(de("art. 20, § 1º,"), Veredito::Confirmada { .. }));
        // Colado com o mesmo texto do próprio registro: não há dúvida.
        assert!(matches!(de("art. 22"), Veredito::Confirmada { .. }));
        // O próprio registro tem a redação mais nova.
        assert!(matches!(de("art. 23"), Veredito::Confirmada { .. }));
        Ok(())
    }

    #[test]
    fn artigo_gravado_sob_outro_numero() -> Result<(), Box<dyn std::error::Error>> {
        let linha = |artigo: &str, texto: &str, n: usize| {
            format!(
                "{{\"artigo\":\"{artigo}\",\"texto\":\"{texto}\",\"caminho\":\"a.md\",\"linhas\":[{n},{n}],\"sha256\":\"ab\"}}\n"
            )
        };
        let com_letra = linha(
            "17",
            "Art. 17-O. Os proprietários pagarão a taxa. § 1º A taxa é anual.",
            2,
        );
        let sem_letra = linha("17", "Art. 17. Fica instituído o cadastro: I - técnico.", 1);
        let resto: String = (100..220).map(|n| linha(&n.to_string(), "x", n)).collect();
        let vereditos = |linhas: &str| -> Result<Vec<Item>, Box<dyn std::error::Error>> {
            let dir = tempfile::tempdir()?;
            fs::create_dir_all(dir.path().join("jsonl"))?;
            fs::write(
                dir.path().join("jsonl/lei-6938.jsonl"),
                format!("{linhas}{resto}"),
            )?;
            let acervo = Acervo::carregar(dir.path())?;
            let texto = "art. 17, I, da Lei 6.938/1981; art. 17-O, § 1º, da Lei 6.938/1981; art. 17, § 1º, da Lei 6.938/1981; art. 18 da Lei 6.938/1981.";
            Ok(verificar(texto, &acervo).itens)
        };
        // Só o 17-O, no lugar do 17: nem confirma nem nega nenhum dos dois.
        let itens = vereditos(&com_letra)?;
        assert_eq!(itens.len(), 4);
        for item in &itens[..3] {
            assert!(
                matches!(item.veredito, Veredito::ForaDoCorpus { .. }),
                "{item:?}"
            );
        }
        assert!(matches!(itens[3].veredito, Veredito::Inexistente { .. }));
        // Com os dois sob o mesmo número, em qualquer ordem, cada um fica no seu lugar.
        for linhas in [
            format!("{sem_letra}{com_letra}"),
            format!("{com_letra}{sem_letra}"),
        ] {
            let itens = vereditos(&linhas)?;
            for (item, linha) in itens.iter().zip([1, 2]) {
                assert!(
                    matches!(item.veredito, Veredito::Confirmada { .. }),
                    "{item:?}"
                );
                assert_eq!(item.referencia.as_ref().map(|r| r.linhas.0), Some(linha));
            }
            assert!(matches!(itens[2].veredito, Veredito::Inexistente { .. }));
        }
        Ok(())
    }

    #[test]
    fn carrega_da_pasta_e_conta_linha_invalida() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let civel = dir.path().join("jsonl").join("civel");
        fs::create_dir_all(&civel)?;
        fs::create_dir_all(dir.path().join("jsonl").join(".substituido-x"))?;
        fs::write(
            civel.join("cdc.jsonl"),
            "{\"artigo\":\"6\",\"texto\":\"a\"}\n\n{\"artigo\":\"7\",\"texto\":\"b\"}\n",
        )?;
        fs::write(
            dir.path().join("jsonl").join("lindb.jsonl"),
            "{\"artigo\":1,\"texto\":\"c\"}\n",
        )?;
        fs::write(
            dir.path().join("corpus-baseline.json"),
            "{\"normas\":{\"cdc\":2}}",
        )?;
        let a = Acervo::carregar(dir.path())?;
        assert_eq!(a.total_verbetes(), 3);
        assert_eq!(a.total_normas(), 2);
        assert!(a.abaixo_da_base().is_empty());
        // Linha que não é JSON fica de fora e é contada; texto nulo conta como ausente.
        fs::write(
            civel.join("cdc.jsonl"),
            "{\"artigo\":\"6\",\"texto\":\"a\"}\nlixo\n{\"artigo\":\"8\",\"texto\":null}\n",
        )?;
        let a = Acervo::carregar(dir.path())?;
        assert_eq!(a.total_verbetes(), 2);
        assert_eq!(a.linhas_invalidas(), [("cdc.jsonl".to_string(), 2)]);
        assert_eq!(verificar("", &a).linhas_invalidas, 1);
        Ok(())
    }

    #[test]
    fn norma_e_achada_pelo_numero_e_pelo_nome_que_o_acervo_guarda() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("jsonl")).unwrap();
        for (id, nome) in [
            ("cheque", "Lei do Cheque (7.357/1985)"),
            (
                "contravencoes",
                "Lei de Contravenções Penais (DL 3.688/1941)",
            ),
            (
                "dec-3048",
                "Regulamento da Previdência (Decreto 3.048/1999)",
            ),
            ("mp-2200", "ICP-Brasil (MP 2.200-2/2001)"),
            (
                "lc-64",
                "Inelegibilidades / Ficha Limpa (LC 64/1990, c/ LC 135)",
            ),
            ("ec-103", "Reforma da Previdência (EC 103/2019)"),
            (
                "codigo-comercial",
                "Código Comercial (Lei 556/1850, parte viva)",
            ),
            ("codigo-civil", "Código Civil (10.406/2002)"),
        ] {
            let linha = serde_json::json!({"norma": id, "nome": nome, "artigo": "1", "texto": "x"});
            fs::write(
                dir.path().join(format!("jsonl/{id}.jsonl")),
                linha.to_string(),
            )
            .unwrap();
        }
        let a = Acervo::carregar(dir.path()).unwrap();
        for (texto, id) in [
            ("art. 1º da Lei nº 7.357/1985", Some("cheque")),
            (
                "art. 1º da Lei 7.357, de 2 de setembro de 1985",
                Some("cheque"),
            ),
            (
                "art. 1º da Lei do Cheque e a jurisprudência",
                Some("cheque"),
            ),
            ("Lei 7.357/85, art. 1º", Some("cheque")),
            ("Decreto-Lei nº 3.688/1941, art. 1º", Some("contravencoes")),
            ("art. 1º do DL 3.688/41", Some("contravencoes")),
            (
                "art. 1º da Lei de Contravenções Penais",
                Some("contravencoes"),
            ),
            (
                "Decreto nº 3.048, de 6 de maio de 1999, art. 1º",
                Some("dec-3048"),
            ),
            (
                "art. 1º do Regulamento da Previdência Social",
                Some("dec-3048"),
            ),
            (
                "art. 1º da Medida Provisória nº 2.200-2/2001",
                Some("mp-2200"),
            ),
            ("art. 1º da LC 64/1990", Some("lc-64")),
            (
                "art. 1º da Emenda Constitucional nº 103/2019",
                Some("ec-103"),
            ),
            ("art. 1º do Código Comercial", Some("codigo-comercial")),
            ("art. 1º do Código Civil de 2002", Some("codigo-civil")),
            // Outra norma com o mesmo número.
            ("art. 1º do Decreto 3.048", None),
            ("art. 1º do Decreto 3.048/2010", None),
            ("art. 1º da Lei 3.688/1941", None),
            ("art. 1º da LC 135/2010", None),
        ] {
            let r = verificar(texto, &a);
            assert_eq!(r.itens[0].norma_id.as_deref(), id, "{texto}");
        }
        for texto in ["art. 1º do Código Civil de 1916", "CC/16, art. 1º"] {
            assert_eq!(classe(&verificar(texto, &a).itens[0]), "fora", "{texto}");
        }
    }

    #[test]
    fn lei_sem_apelido_e_achada_pelo_numero_e_da_o_texto() {
        let acervo = Acervo::de_memoria(vec![("lei-13966", vec![("2", "Circular em dez dias.")])]);
        let r = verificar("art. 2º da Lei nº 13.966/2019", &acervo);
        assert_eq!(r.itens[0].norma_id.as_deref(), Some("lei-13966"));
        assert_eq!(acervo.texto(&r.itens[0]), Some("Circular em dez dias."));
        for nome in ["Lei 13.966", "Lei Federal n. 13.966/2019", "lei no 13.966"] {
            assert!(acervo.id_pelo_numero(nome).is_some(), "{nome}");
        }
        for nome in [
            "Lei Complementar 13.966/2019",
            "Decreto-Lei 13.966",
            "Lei Estadual nº 13.966/2010",
        ] {
            assert_eq!(acervo.id_pelo_numero(nome), None, "{nome}");
        }
    }
}
