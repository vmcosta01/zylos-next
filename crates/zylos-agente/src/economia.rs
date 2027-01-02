//! Economia de tokens (F25.2): o que vai para o modelo a cada volta.
//!
//! Quatro medidas, todas sem perder o que o modelo precisa para acertar:
//!
//! 1. **Esquema compacto.** O registro continua validando com o esquema completo; para o
//!    modelo só vai o que muda a decisão dele (`type`, `properties`, `required`, `enum`,
//!    `items`, `description` curta). Palavras de validação (`minLength`, `maxLength`,
//!    `additionalProperties`, `pattern`, `$schema`, `title`...) ficam só do lado de cá.
//! 2. **Descrição curta.** Só a primeira frase da descrição vai no esquema. Quando o modelo
//!    erra os argumentos, o erro devolvido traz a descrição completa e o esquema inteiro
//!    ("exemplos só quando o modelo erra").
//! 3. **Carregamento preguiçoso.** Com mais de [`LIMITE_PREGUICOSO`] ferramentas, o modelo
//!    vê só as essenciais e a ferramenta [`ABRIR`], que lista as categorias e abre as que
//!    ele pedir. As categorias abertas ficam na execução (sobrevivem a retomadas). O índice
//!    é só por nome: `abrir` abre uma categoria, uma ferramenta por nome inteiro ou procura
//!    por palavra na descrição; o esquema só entra quando a ferramenta é aberta. Uma
//!    categoria com mais de [`LIMITE_CATEGORIA`] ferramentas não abre de uma vez: o modelo
//!    abre as que vai usar, uma a uma.
//! 4. **Resultados antigos menores.** Resultado de ferramenta grande que já ficou duas
//!    voltas para trás é encurtado para começo e fim (o modelo já usou o conteúdo).
//!
//! 5. **Nome curto.** No fio, `matematica.calcular` vira `calcular` quando nenhuma outra
//!    ferramenta da volta termina igual (`arquivos.ler` e `web.ler` continuam com a
//!    categoria). A descrição já diz do que se trata; o agente traduz de volta.
//!
//! A ordem das ferramentas é a do registro (alfabética), estável entre voltas, para o cache
//! de prefixo da OpenAI e da Anthropic acertar.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, Parte};

/// Ferramenta interna que abre categorias de ferramentas no modo preguiçoso.
pub const ABRIR: &str = "ferramentas.abrir";

/// Acima deste número de ferramentas, liga o carregamento preguiçoso.
pub const LIMITE_PREGUICOSO: usize = 16;

/// Categoria com mais ferramentas que isto não abre de uma vez: abre por nome.
pub const LIMITE_CATEGORIA: usize = 12;

/// Categorias sempre abertas (são o esqueleto do agente). `projeto` são as ferramentas que o
/// coordenador e as conversas de um projeto recebem por execução (F31): é o trabalho delas.
/// `programa` é o code mode (F30): o dono decidiu em 2026-12-09 que ele aparece desde a
/// primeira volta, porque ligar depois da primeira leitura grande perde a maior economia.
const SEMPRE: &[&str] = &[
    "plano",
    "agente",
    "humano",
    "matematica",
    "projeto",
    "programa",
];

/// Das categorias sempre abertas, as que quase nenhuma tarefa usa: ficam no índice, para a
/// primeira volta caber em 1.000 tokens (34.21).
const RARAS: &[&str] = &[
    "agente.a2a",
    "humano.passar_controle",
    "humano.pedir_login",
    "humano.pedir_segredo",
];

/// Tamanho máximo da descrição curta.
const MAX_DESCRICAO: usize = 160;

/// Resultado antigo maior que isto é encurtado.
pub const MAX_RESULTADO_ANTIGO: usize = 2_000;

/// Marca de resultado já encurtado.
const ENCURTADO: &str = "[… resultado antigo encurtado para economizar tokens …]";

/// Palavras do JSON Schema que só servem para validar.
const SO_VALIDACAO: &[&str] = &[
    "$schema",
    "$id",
    "title",
    "minLength",
    "maxLength",
    "pattern",
    "format",
    "additionalProperties",
    "minItems",
    "maxItems",
    "uniqueItems",
    "examples",
    "$comment",
];

/// Primeira frase, até `MAX_DESCRICAO` caracteres.
pub fn descricao_curta(d: &str) -> String {
    let d = d.trim();
    let mut fim = d.len();
    let bytes = d.as_bytes();
    for (i, ch) in d.char_indices() {
        if matches!(ch, '.' | '!' | '?' | '\n') {
            // Fim de frase: pontuação seguida de espaço ou do fim do texto.
            let prox = bytes.get(i + 1).copied();
            if ch == '\n' || prox.is_none() || prox == Some(b' ') || prox == Some(b'\n') {
                fim = if ch == '\n' { i } else { i + 1 };
                break;
            }
        }
    }
    let frase = d[..fim].trim();
    if frase.chars().count() <= MAX_DESCRICAO {
        return frase.to_string();
    }
    let mut s: String = frase.chars().take(MAX_DESCRICAO - 1).collect();
    s.push('…');
    s
}

/// Tira do esquema o que só serve para validar e encurta as descrições internas.
pub fn esquema_compacto(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut out = Map::new();
            for (k, val) in m {
                if SO_VALIDACAO.contains(&k.as_str()) {
                    continue;
                }
                let novo = match k.as_str() {
                    "description" => match val.as_str() {
                        Some(s) => Value::String(descricao_curta(s)),
                        None => val.clone(),
                    },
                    // Em `properties` as chaves são nomes de argumento, não palavras do esquema.
                    "properties" => match val {
                        Value::Object(props) => Value::Object(
                            props
                                .iter()
                                .map(|(n, p)| (n.clone(), esquema_compacto(p)))
                                .collect(),
                        ),
                        _ => val.clone(),
                    },
                    _ => esquema_compacto(val),
                };
                out.insert(k.clone(), novo);
            }
            Value::Object(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(esquema_compacto).collect()),
        _ => v.clone(),
    }
}

/// A definição como vai para o modelo.
pub fn compactar(d: &DefinicaoFerramenta) -> DefinicaoFerramenta {
    DefinicaoFerramenta {
        nome: d.nome.clone(),
        descricao: descricao_curta(&d.descricao),
        esquema: esquema_compacto(&d.esquema),
    }
}

/// Categoria de uma ferramenta: o que vem antes do primeiro ponto (`web.ler` → `web`).
/// Ferramentas de MCP (`mcp.<servidor>.<ferramenta>`) agrupam por servidor
/// (`mcp.github`), para abrir um servidor sem puxar os outros.
pub fn categoria(nome: &str) -> &str {
    let Some((primeira, resto)) = nome.split_once('.') else {
        return nome;
    };
    if primeira == "mcp" {
        if let Some((servidor, _)) = resto.split_once('.') {
            return &nome[..primeira.len() + 1 + servidor.len()];
        }
    }
    primeira
}

/// Ferramentas agrupadas por categoria, em ordem.
pub fn categorias<'a>(
    defs: impl IntoIterator<Item = &'a DefinicaoFerramenta>,
) -> BTreeMap<String, Vec<String>> {
    let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for d in defs {
        m.entry(categoria(&d.nome).to_string())
            .or_default()
            .push(d.nome.clone());
    }
    m
}

/// Definição da ferramenta [`ABRIR`], com a lista de categorias fechadas.
pub fn definicao_abrir(fechadas: &BTreeMap<String, Vec<String>>) -> DefinicaoFerramenta {
    let lista: Vec<String> = fechadas
        .iter()
        .map(|(c, ns)| match ns.as_slice() {
            // As raras não têm irmã à vista que as lembre: vão pelo nome.
            [n, ..] if RARAS.contains(&n.as_str()) => ns.join(", "),
            // O número avisa que a categoria não abre inteira.
            _ if ns.len() > LIMITE_CATEGORIA => format!("{c} ({})", ns.len()),
            _ => c.clone(),
        })
        .collect();
    DefinicaoFerramenta {
        nome: ABRIR.into(),
        descricao: format!(
            "Abre ferramentas fechadas, por categoria, por nome, ou procura por palavra na \
            descrição. Fechadas: {}.",
            lista.join(", ")
        ),
        esquema: json!({
            "type": "object",
            "properties": {
                "categorias": {"type": "array", "items": {"type": "string"}},
                "ferramentas": {"type": "array", "items": {"type": "string"}},
                "procurar": {"type": "string"},
            },
        }),
    }
}

/// A economia está ligada? `ZYLOS_ECONOMIA_TOKENS=0` desliga tudo (volta ao esquema e à
/// descrição completos, todas as ferramentas de uma vez), para comparar ou diagnosticar.
pub fn ligada() -> bool {
    static L: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *L.get_or_init(|| {
        !matches!(
            std::env::var("ZYLOS_ECONOMIA_TOKENS").as_deref(),
            Ok("0") | Ok("false") | Ok("nao") | Ok("não")
        )
    })
}

/// Definição de [`ABRIR`] quando só as podadas (F52.3) estão fechadas: diz o nome de cada uma,
/// senão o modelo não sabe que elas existem e responde como se tivesse feito (defeito 234).
fn definicao_abrir_podadas(podadas: &[&str]) -> DefinicaoFerramenta {
    DefinicaoFerramenta {
        descricao: format!(
            "Abre ferramentas que você tem, mas que estão fechadas por falta de uso: {}. Se a \
             tarefa precisa de uma delas, abra antes pelo nome, em `ferramentas`; sem abrir e \
             chamar, nada é feito.",
            podadas.join(", ")
        ),
        ..definicao_abrir(&BTreeMap::new())
    }
}

/// O que o modelo vê nesta volta: definições compactas, e no modo preguiçoso só as
/// categorias abertas mais [`ABRIR`]. As `podadas` (F52.3) ficam fechadas até o modelo abrir.
pub fn definicoes_da_volta(
    todas: &[DefinicaoFerramenta],
    abertas: &[String],
    podadas: &[String],
) -> Vec<DefinicaoFerramenta> {
    let podada = |nome: &String| podadas.contains(nome);
    // Conta sem as podadas, abertas ou não: abrir uma não pode ligar o modo preguiçoso no meio.
    let preguicoso =
        ligada() && todas.iter().filter(|d| !podada(&d.nome)).count() > LIMITE_PREGUICOSO;
    let (visiveis, fechadas): (Vec<_>, Vec<_>) = todas.iter().partition(|d| {
        if podada(&d.nome) {
            aberta_a_pedido(&d.nome, abertas)
        } else {
            !preguicoso || esta_aberta(&d.nome, abertas)
        }
    });
    let mut out: Vec<DefinicaoFerramenta> = if ligada() {
        visiveis.into_iter().map(compactar).collect()
    } else {
        visiveis.into_iter().cloned().collect()
    };
    if fechadas.is_empty() {
        return out;
    }
    out.push(if preguicoso || fechadas.len() > LIMITE_PREGUICOSO {
        definicao_abrir(&categorias(fechadas))
    } else {
        let nomes: Vec<&str> = fechadas.iter().map(|d| d.nome.as_str()).collect();
        definicao_abrir_podadas(&nomes)
    });
    out
}

/// Com texto arquivado pela compactação ou saída grande guardada (`<<ccr:...>>`), a categoria
/// `contexto` fica aberta: o marcador manda usá-la e, com a categoria fechada, o modelo
/// concluía que não havia como recuperar o texto (aceite com modelo real, F39.18) ou gastava
/// voltas inteiras só para abri-la (defeito 304).
pub fn abrir_contexto_se_arquivado(abertas: &mut Vec<String>, arquivado: bool) {
    let c = categoria(crate::arquivo_contexto::NOME_FERRAMENTA);
    if arquivado && !abertas.iter().any(|a| a == c) {
        abertas.push(c.to_string());
    }
}

/// A ferramenta está aberta?
fn esta_aberta(nome: &str, abertas: &[String]) -> bool {
    (SEMPRE.contains(&categoria(nome)) && !RARAS.contains(&nome)) || aberta_a_pedido(nome, abertas)
}

/// O modelo abriu a ferramenta? Vale a categoria (`web`, `mcp.github`), o nome inteiro ou
/// `mcp`, que abre todos os servidores (é como as execuções antigas guardavam).
pub fn aberta_a_pedido(nome: &str, abertas: &[String]) -> bool {
    let c = categoria(nome);
    abertas
        .iter()
        .any(|a| a == c || a == nome || (a == "mcp" && c.starts_with("mcp.")))
}

/// Executa [`ABRIR`]: soma as categorias pedidas às abertas e diz o que abriu.
pub fn abrir(
    todas: &[DefinicaoFerramenta],
    abertas: &mut Vec<String>,
    argumentos: &Value,
) -> Result<String, String> {
    let existentes = categorias(todas);
    let ler = |chave: &str| -> Vec<String> {
        argumentos[chave]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let pedidas = ler("categorias");
    let nomes = ler("ferramentas");
    let achadas = argumentos["procurar"]
        .as_str()
        .filter(|t| !t.trim().is_empty())
        .map(|t| procurar(todas, t));
    if pedidas.is_empty() && nomes.is_empty() {
        return achadas.ok_or("informe `categorias`, `ferramentas` ou `procurar`".into());
    }
    let mut abriu = Vec::new();
    let mut desconhecidas = Vec::new();
    for c in pedidas {
        match existentes.get(&c) {
            Some(ns) if ns.len() > LIMITE_CATEGORIA => {
                abriu.push(format!(
                    "{c} tem {} ferramentas e não abre inteira; abra por nome em `ferramentas` as que vai usar: {}",
                    ns.len(),
                    ns.join(", ")
                ));
            }
            Some(ns) => {
                if !abertas.contains(&c) {
                    abertas.push(c.clone());
                }
                abriu.push(format!("{c}: {}", ns.join(", ")));
            }
            None => desconhecidas.push(c),
        }
    }
    for nome in nomes {
        if todas.iter().any(|d| d.nome == nome) {
            if !abertas.contains(&nome) {
                abertas.push(nome.clone());
            }
            abriu.push(nome);
        } else {
            desconhecidas.push(nome);
        }
    }
    if abriu.is_empty() {
        return Err(format!(
            "não existem: {}. Categorias: {}",
            desconhecidas.join(", "),
            existentes.keys().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    let mut t = format!("Abertas. {}", abriu.join("; "));
    if !desconhecidas.is_empty() {
        t.push_str(&format!(" (desconhecidas: {})", desconhecidas.join(", ")));
    }
    if let Some(achadas) = achadas {
        t.push_str(&format!("\n{achadas}"));
    }
    Ok(t)
}

/// Procura por palavra: até 10 ferramentas, ordenadas por quantas palavras do texto
/// aparecem no nome ou na descrição (minúsculas, sem acento, 3+ letras).
fn procurar(todas: &[DefinicaoFerramenta], termo: &str) -> String {
    let palavras: Vec<String> = termo
        .split(|c: char| !c.is_alphanumeric())
        .map(|p| sem_acento(&p.to_lowercase()))
        .filter(|p| p.chars().count() >= 3)
        .collect();
    if palavras.is_empty() {
        return "nenhuma palavra de 3+ letras para procurar".into();
    }
    let mut achados: Vec<(usize, usize, &DefinicaoFerramenta)> = Vec::new();
    for (i, d) in todas.iter().enumerate() {
        let texto = sem_acento(&format!("{} {}", d.nome, d.descricao).to_lowercase());
        let pontos = palavras
            .iter()
            .filter(|p| {
                texto
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w.starts_with(p.as_str()))
            })
            .count();
        if pontos > 0 {
            achados.push((pontos, i, d));
        }
    }
    achados.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut linhas: Vec<String> = achados
        .into_iter()
        .take(10)
        .map(|(_, _, d)| format!("{}: {}", d.nome, descricao_curta(&d.descricao)))
        .collect();
    if linhas.is_empty() {
        linhas.push("nenhuma ferramenta encontrada".into());
    }
    linhas.join("\n")
}

/// Minúsculas sem acento, para comparar palavras.
fn sem_acento(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

/// Tradução entre o nome curto que o modelo vê e o nome interno.
#[derive(Debug, Default, Clone)]
pub struct NomesCurtos {
    curto_para_longo: std::collections::HashMap<String, String>,
    longo_para_curto: std::collections::HashMap<String, String>,
}

impl NomesCurtos {
    /// Encurta, no lugar, os nomes sem ambiguidade e guarda a tradução.
    pub fn aplicar(defs: &mut [DefinicaoFerramenta]) -> Self {
        let todas = defs.to_vec();
        Self::aplicar_entre(defs, &todas)
    }

    /// Como [`aplicar`](Self::aplicar), mas o nome curto precisa ser único entre `todas` (as
    /// ferramentas do bot, abertas ou não): assim "web.ler" escrito por inteiro nunca cai
    /// num "ler" que é outra ferramenta.
    pub fn aplicar_entre(defs: &mut [DefinicaoFerramenta], todas: &[DefinicaoFerramenta]) -> Self {
        let mut n = NomesCurtos::default();
        if !ligada() {
            return n;
        }
        let ultimo = |s: &str| s.rsplit_once('.').map_or(s, |(_, u)| u).to_string();
        // Todos os nomes conhecidos: os do bot e os desta volta (como `ferramentas.abrir`).
        let longos: std::collections::HashSet<String> = todas
            .iter()
            .chain(defs.iter())
            .map(|d| d.nome.clone())
            .collect();
        let mut contagem: std::collections::HashMap<String, usize> = Default::default();
        for nome in &longos {
            *contagem.entry(ultimo(nome)).or_default() += 1;
        }
        for d in defs.iter_mut() {
            let curto = ultimo(&d.nome);
            // Único entre os curtos e sem colidir com um nome inteiro de outra ferramenta.
            if curto != d.nome && contagem[&curto] == 1 && !longos.contains(&curto) {
                n.curto_para_longo.insert(curto.clone(), d.nome.clone());
                n.longo_para_curto.insert(d.nome.clone(), curto.clone());
                d.nome = curto;
            }
        }
        n
    }

    /// O nome inteiro de uma ferramenta pelo nome que o modelo vê nesta volta.
    pub fn longo<'a>(&'a self, nome: &'a str) -> &'a str {
        self.curto_para_longo.get(nome).map_or(nome, String::as_str)
    }

    /// O histórico com os nomes das chamadas no formato curto desta volta.
    pub fn no_historico<'a>(&self, m: &'a [Mensagem]) -> std::borrow::Cow<'a, [Mensagem]> {
        if self.longo_para_curto.is_empty() {
            return std::borrow::Cow::Borrowed(m);
        }
        let mut v = m.to_vec();
        for msg in &mut v {
            if let Mensagem::Assistente { chamadas, .. } = msg {
                for c in chamadas {
                    if let Some(curto) = self.longo_para_curto.get(&c.nome) {
                        c.nome = curto.clone();
                    }
                }
            }
        }
        std::borrow::Cow::Owned(v)
    }

    /// Devolve às chamadas do modelo o nome interno.
    pub fn devolver(&self, chamadas: &mut [zylos_pensar::conversa::ChamadaFerramenta]) {
        for c in chamadas {
            if let Some(longo) = self.curto_para_longo.get(&c.nome) {
                c.nome = longo.clone();
            }
        }
    }
}

/// Texto extra para um erro de argumentos: a descrição e o esquema completos.
pub fn ajuda_completa(d: &DefinicaoFerramenta) -> String {
    format!(
        "\nComo usar {}: {}\nEsquema: {}",
        d.nome, d.descricao, d.esquema
    )
}

/// Encurta resultados de ferramenta grandes que ficaram duas voltas do modelo para trás.
/// Devolve quantos encurtou.
pub fn encurtar_resultados_antigos(mensagens: &mut [Mensagem]) -> usize {
    encurtar_resultados_antigos_exceto(mensagens, &[], 0)
}

/// Como [`encurtar_resultados_antigos`], sem tocar nos resultados de `poupar` (ids de
/// chamada que o modelo pediu inteiros de volta, F56.4).
pub fn encurtar_resultados_antigos_exceto(
    mensagens: &mut [Mensagem],
    poupar: &[String],
    inteiros: usize,
) -> usize {
    if !ligada() {
        return 0;
    }
    let Some(limite) = limite_antigo(mensagens, inteiros) else {
        return 0;
    };
    let mut n = 0;
    for m in &mut mensagens[..limite] {
        if let Mensagem::ResultadoFerramenta {
            partes, id_chamada, ..
        } = m
        {
            if poupar.contains(id_chamada) {
                continue;
            }
            for p in partes.iter_mut() {
                if let Parte::Texto { texto } = p {
                    if let Some(curto) = encurtar_texto(texto) {
                        *texto = curto;
                        n += 1;
                    }
                }
            }
        }
    }
    n
}

/// O que vem antes deste índice é "antigo": a penúltima mensagem do assistente ou, com
/// `inteiros` (104.2, `[contexto] resultados_inteiros`), o enésimo resultado de trás para a
/// frente.
pub fn limite_antigo(mensagens: &[Mensagem], inteiros: usize) -> Option<usize> {
    if let Some(n) = inteiros.checked_sub(1) {
        let e_resultado = |m: &Mensagem| matches!(m, Mensagem::ResultadoFerramenta { .. });
        let resultados = mensagens.iter().enumerate().rev();
        return resultados
            .filter(|(_, m)| e_resultado(m))
            .map(|(i, _)| i)
            .nth(n);
    }
    let assistentes: Vec<usize> = mensagens
        .iter()
        .enumerate()
        .filter(|(_, m)| matches!(m, Mensagem::Assistente { .. }))
        .map(|(i, _)| i)
        .collect();
    assistentes
        .len()
        .checked_sub(2)
        .and_then(|i| assistentes.get(i))
        .copied()
}

/// Começo e fim de um resultado antigo grande, com o aviso no meio. `None` se ele já
/// é curto ou já foi encurtado.
pub fn encurtar_texto(texto: &str) -> Option<String> {
    let total = texto.chars().count();
    if total <= MAX_RESULTADO_ANTIGO || texto.contains(ENCURTADO) {
        return None;
    }
    let ini: String = texto.chars().take(MAX_RESULTADO_ANTIGO * 3 / 4).collect();
    let fim: String = texto
        .chars()
        .skip(total - MAX_RESULTADO_ANTIGO / 4)
        .collect();
    Some(format!("{ini}\n{ENCURTADO}\n{fim}"))
}

/// O texto tem a forma exata de um resultado encurtado por [`encurtar_texto`]?
pub fn foi_encurtado(texto: &str) -> bool {
    texto
        .split_once(&format!("\n{ENCURTADO}\n"))
        .is_some_and(|(ini, fim)| {
            ini.chars().count() == MAX_RESULTADO_ANTIGO * 3 / 4
                && fim.chars().count() == MAX_RESULTADO_ANTIGO / 4
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_arquivado_abre_a_categoria_de_recuperar() {
        let mut abertas = vec!["arquivos".to_string()];
        abrir_contexto_se_arquivado(&mut abertas, false);
        assert_eq!(abertas, ["arquivos"]);
        abrir_contexto_se_arquivado(&mut abertas, true);
        abrir_contexto_se_arquivado(&mut abertas, true);
        assert_eq!(abertas, ["arquivos", "contexto"]);
    }

    fn def(nome: &str) -> DefinicaoFerramenta {
        DefinicaoFerramenta {
            nome: nome.into(),
            descricao: "Faz algo. Detalhe longo que só serve quando erra.".into(),
            esquema: json!({"type": "object", "additionalProperties": false,
                "properties": {"x": {"type": "string", "minLength": 1, "maxLength": 9,
                    "description": "O x. Mais texto."}},
                "required": ["x"]}),
        }
    }

    #[test]
    fn descricao_curta_fica_na_primeira_frase() {
        assert_eq!(
            descricao_curta("Calcula exato. Aceita + - * /."),
            "Calcula exato."
        );
        assert_eq!(
            descricao_curta("Lê web.ler e pronto"),
            "Lê web.ler e pronto"
        );
        assert_eq!(descricao_curta("Linha um\nlinha dois"), "Linha um");
        let longa = "a".repeat(400);
        assert_eq!(descricao_curta(&longa).chars().count(), MAX_DESCRICAO);
    }

    #[test]
    fn esquema_compacto_tira_validacao_e_mantem_o_que_importa() {
        let c = compactar(&def("web.ler"));
        assert_eq!(c.descricao, "Faz algo.");
        assert_eq!(
            c.esquema,
            json!({"type": "object", "properties": {"x": {"type": "string", "description": "O x."}},
                "required": ["x"]})
        );
    }

    #[test]
    fn argumento_chamado_pattern_nao_some() {
        let e = json!({"type": "object", "properties": {"pattern": {"type": "string"}}});
        assert_eq!(esquema_compacto(&e), e);
    }

    #[test]
    fn poucas_ferramentas_vao_todas() {
        let defs: Vec<_> = (0..5).map(|i| def(&format!("c{i}.f"))).collect();
        let v = definicoes_da_volta(&defs, &[], &[]);
        assert_eq!(v.len(), 5);
        assert!(v.iter().all(|d| d.nome != ABRIR));
    }

    /// Defeito 234: a podada sai da lista, mas o modelo fica sabendo dela e a traz de volta.
    #[test]
    fn podada_e_anunciada_pelo_nome_e_abre() {
        let mut defs: Vec<_> = (0..16).map(|i| def(&format!("c{i:02}.f"))).collect();
        defs.push(def("git.ver"));
        let podadas = vec!["git.ver".to_string()];
        let v = definicoes_da_volta(&defs, &[], &podadas);
        assert_eq!(v.len(), 17); // 16 + abrir
        assert_eq!(v[16].nome, ABRIR);
        assert!(v[16].descricao.contains("git.ver"), "{}", v[16].descricao);
        let mut abertas = vec![];
        abrir(&defs, &mut abertas, &json!({"ferramentas": ["git.ver"]})).unwrap();
        // Continuam todas à vista: a 17ª, aberta a pedido, não liga o modo preguiçoso.
        let v = definicoes_da_volta(&defs, &abertas, &podadas);
        assert_eq!(v.len(), 17);
        assert!(v.iter().any(|d| d.nome == "git.ver"));
        assert!(v.iter().all(|d| d.nome != ABRIR));
    }

    #[test]
    fn podada_no_modo_preguicoso_fica_no_indice() {
        let mut defs: Vec<_> = (0..20).map(|i| def(&format!("web.f{i:02}"))).collect();
        defs.push(def("programa.rodar"));
        defs.push(def("git.ver"));
        let podadas = vec!["git.ver".to_string(), "programa.rodar".to_string()];
        let v = definicoes_da_volta(&defs, &[], &podadas);
        assert_eq!(v.len(), 1);
        assert!(
            v[0].descricao.contains("git, programa, web"),
            "{}",
            v[0].descricao
        );
        let v = definicoes_da_volta(&defs, &["git".to_string()], &podadas);
        assert_eq!(v[0].nome, "git.ver");
    }

    #[test]
    fn muitas_ferramentas_ficam_preguicosas_e_abrem_por_categoria() {
        let mut defs: Vec<_> = (0..20).map(|i| def(&format!("web.f{i:02}"))).collect();
        defs.push(def("plano.escrever"));
        defs.push(def("arquivos.ler"));
        let v = definicoes_da_volta(&defs, &[], &[]);
        let nomes: Vec<_> = v.iter().map(|d| d.nome.as_str()).collect();
        assert_eq!(nomes, vec!["plano.escrever", ABRIR]);
        assert!(v[1].descricao.contains("web (20)"));
        let mut abertas = vec![];
        let r = abrir(&defs, &mut abertas, &json!({"categorias": ["web", "nada"]})).unwrap();
        assert!(r.contains("web tem 20 ferramentas") && r.contains("desconhecidas: nada"));
        assert!(abertas.is_empty());
        let r = abrir(&defs, &mut abertas, &json!({"ferramentas": ["web.f00"]})).unwrap();
        assert!(r.contains("web.f00"));
        let v = definicoes_da_volta(&defs, &abertas, &[]);
        assert_eq!(v.len(), 3); // plano + web.f00 + abrir (web fechada, com 19 faltando)
        assert!(v[2].descricao.contains("web (19)"));
        assert!(abrir(&defs, &mut abertas, &json!({"categorias": ["nada"]})).is_err());
    }

    #[test]
    fn indice_mcp_por_servidor_e_primeira_volta_barata() {
        let mut defs: Vec<DefinicaoFerramenta> = Vec::new();
        for servidor in ["github", "slack", "jira", "figma", "notion"] {
            for i in 0..51 {
                defs.push(def(&format!("mcp.{servidor}.f{i:02}")));
            }
        }
        defs.push(def("plano.escrever"));
        let v = definicoes_da_volta(&defs, &[], &[]);
        let json = serde_json::to_string(&v).unwrap();
        assert!(zylos_tokens::estimar(&json) < 1_000);
        let mut abertas = vec![];
        let r = abrir(
            &defs,
            &mut abertas,
            &json!({"ferramentas": ["mcp.github.f07"]}),
        )
        .unwrap();
        assert!(r.contains("mcp.github.f07"));
        let v = definicoes_da_volta(&defs, &abertas, &[]);
        assert_eq!(v.len(), 3); // plano + a ferramenta + abrir
        assert_eq!(v[0].nome, "mcp.github.f07");
        let abertas = vec!["mcp".to_string()];
        let v = definicoes_da_volta(&defs, &abertas, &[]);
        assert_eq!(v.len(), 256); // plano + 255 mcp
    }

    /// O aceite do 34.21: as ferramentas de fábrica mais as de conectores, 255 ao todo.
    #[test]
    fn primeira_volta_com_255_ferramentas_cabe_em_mil_tokens() {
        let mut defs = zylos_ferramentas::Registro::padrao_do_ambiente(&|_| None).definicoes();
        for i in defs.len()..255 {
            let servidor = ["github", "slack", "jira", "figma", "notion"][i % 5];
            defs.push(def(&format!("mcp.{servidor}.f{i:03}")));
        }
        let v = definicoes_da_volta(&defs, &[], &[]);
        let tokens = zylos_tokens::estimar(&serde_json::to_string(&v).unwrap());
        assert!(tokens < 1_000, "{tokens} tokens");
        assert!(v.last().unwrap().descricao.contains("humano.pedir_login"));
    }

    #[test]
    fn procurar_acha_por_palavra_da_descricao_sem_acento() {
        let mut defs = vec![def("plano.escrever")];
        defs.push(DefinicaoFerramenta {
            nome: "web.ler".into(),
            descricao: "Lê uma página da web e devolve o texto.".into(),
            esquema: json!({"type": "object"}),
        });
        defs.push(DefinicaoFerramenta {
            nome: "web.buscar".into(),
            descricao: "Busca na web por um termo.".into(),
            esquema: json!({"type": "object"}),
        });
        let r = abrir(&defs, &mut vec![], &json!({"procurar": "pagina"})).unwrap();
        assert!(r.contains("web.ler"));
        assert!(!r.contains("web.buscar"));
    }

    #[test]
    fn nome_curto_so_sem_ambiguidade_e_volta_ao_interno() {
        let mut defs = vec![
            def("matematica.calcular"),
            def("arquivos.ler"),
            def("web.ler"),
        ];
        let n = NomesCurtos::aplicar(&mut defs);
        let nomes: Vec<_> = defs.iter().map(|d| d.nome.as_str()).collect();
        assert_eq!(nomes, vec!["calcular", "arquivos.ler", "web.ler"]);
        let hist = vec![Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![zylos_pensar::conversa::ChamadaFerramenta {
                id: "1".into(),
                nome: "matematica.calcular".into(),
                argumentos: json!({}),
            }],
        }];
        let h = n.no_historico(&hist);
        assert!(
            matches!(&h[0], Mensagem::Assistente { chamadas, .. } if chamadas[0].nome == "calcular")
        );
        let mut ch = vec![zylos_pensar::conversa::ChamadaFerramenta {
            id: "2".into(),
            nome: "calcular".into(),
            argumentos: json!({}),
        }];
        n.devolver(&mut ch);
        assert_eq!(ch[0].nome, "matematica.calcular");
    }

    #[test]
    fn nome_curto_conta_as_ferramentas_fechadas() {
        let todas = vec![
            def("arquivos.ler"),
            def("web.ler"),
            def("matematica.calcular"),
        ];
        let mut volta = vec![def("arquivos.ler"), def("matematica.calcular")];
        NomesCurtos::aplicar_entre(&mut volta, &todas);
        let nomes: Vec<_> = volta.iter().map(|d| d.nome.as_str()).collect();
        assert_eq!(nomes, vec!["arquivos.ler", "calcular"]);
    }

    #[test]
    fn encurta_so_resultados_antigos_e_grandes() {
        let grande = "x".repeat(10_000);
        let mut m = vec![
            Mensagem::usuario("oi"),
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "1".into(),
                partes: vec![Parte::texto(grande.clone())],
                erro: false,
            },
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "2".into(),
                partes: vec![Parte::texto(grande.clone())],
                erro: false,
            },
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "3".into(),
                partes: vec![Parte::texto(grande.clone())],
                erro: false,
            },
        ];
        assert_eq!(encurtar_resultados_antigos(&mut m), 1);
        let tam = |m: &Mensagem| match m {
            Mensagem::ResultadoFerramenta { partes, .. } => match &partes[0] {
                Parte::Texto { texto } => texto.chars().count(),
                _ => 0,
            },
            _ => 0,
        };
        assert!(tam(&m[2]) < 2_200);
        assert_eq!(tam(&m[4]), 10_000);
        assert_eq!(tam(&m[6]), 10_000);
        // Idempotente.
        assert_eq!(encurtar_resultados_antigos(&mut m), 0);
    }
}
