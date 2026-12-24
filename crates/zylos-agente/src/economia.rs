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
//!    ele pedir. As categorias abertas ficam na execução (sobrevivem a retomadas).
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
pub fn categoria(nome: &str) -> &str {
    nome.split_once('.').map_or(nome, |(c, _)| c)
}

/// Ferramentas agrupadas por categoria, em ordem.
pub fn categorias(defs: &[DefinicaoFerramenta]) -> BTreeMap<String, Vec<String>> {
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
        .map(|(c, ns)| format!("{c} ({})", ns.len()))
        .collect();
    let nomes: Vec<&String> = fechadas.keys().collect();
    DefinicaoFerramenta {
        nome: ABRIR.into(),
        descricao: format!(
            "Abre categorias de ferramentas para usar depois. Fechadas: {}",
            lista.join(", ")
        ),
        esquema: json!({
            "type": "object",
            "properties": {"categorias": {"type": "array", "items": {"type": "string", "enum": nomes}}},
            "required": ["categorias"],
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

/// O que o modelo vê nesta volta: definições compactas, e no modo preguiçoso só as
/// categorias abertas mais [`ABRIR`].
pub fn definicoes_da_volta(
    todas: &[DefinicaoFerramenta],
    abertas: &[String],
) -> Vec<DefinicaoFerramenta> {
    if !ligada() {
        return todas.to_vec();
    }
    if todas.len() <= LIMITE_PREGUICOSO {
        return todas.iter().map(compactar).collect();
    }
    let aberta = |c: &str| SEMPRE.contains(&c) || abertas.iter().any(|a| a == c);
    let mut fechadas = categorias(todas);
    fechadas.retain(|c, _| !aberta(c));
    let mut out: Vec<DefinicaoFerramenta> = todas
        .iter()
        .filter(|d| aberta(categoria(&d.nome)))
        .map(compactar)
        .collect();
    if !fechadas.is_empty() {
        out.push(definicao_abrir(&fechadas));
    }
    out
}

/// Com texto arquivado pela compactação, a categoria de `contexto.recuperar_faixa` fica
/// aberta: o marcador do resultado arquivado manda usá-la e, com a categoria fechada, o
/// modelo concluía que não havia como recuperar o texto (aceite com modelo real, F39.18).
pub fn abrir_contexto_se_arquivado(abertas: &mut Vec<String>, arquivado: bool) {
    let c = categoria(crate::arquivo_contexto::NOME_FERRAMENTA);
    if arquivado && !abertas.iter().any(|a| a == c) {
        abertas.push(c.to_string());
    }
}

/// Executa [`ABRIR`]: soma as categorias pedidas às abertas e diz o que abriu.
pub fn abrir(
    todas: &[DefinicaoFerramenta],
    abertas: &mut Vec<String>,
    argumentos: &Value,
) -> Result<String, String> {
    let existentes = categorias(todas);
    let pedidas: Vec<String> = argumentos["categorias"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if pedidas.is_empty() {
        return Err("informe `categorias` com pelo menos uma categoria".into());
    }
    let mut abriu = Vec::new();
    let mut desconhecidas = Vec::new();
    for c in pedidas {
        match existentes.get(&c) {
            Some(ns) => {
                if !abertas.contains(&c) {
                    abertas.push(c.clone());
                }
                abriu.push(format!("{c}: {}", ns.join(", ")));
            }
            None => desconhecidas.push(c),
        }
    }
    if abriu.is_empty() {
        return Err(format!(
            "categorias desconhecidas: {}. Existem: {}",
            desconhecidas.join(", "),
            existentes.keys().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    let mut t = format!("Abertas. {}", abriu.join("; "));
    if !desconhecidas.is_empty() {
        t.push_str(&format!(" (desconhecidas: {})", desconhecidas.join(", ")));
    }
    Ok(t)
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
    encurtar_resultados_antigos_exceto(mensagens, &[])
}

/// Como [`encurtar_resultados_antigos`], sem tocar nos resultados de `poupar` (ids de
/// chamada que o modelo pediu inteiros de volta, F56.4).
pub fn encurtar_resultados_antigos_exceto(mensagens: &mut [Mensagem], poupar: &[String]) -> usize {
    if !ligada() {
        return 0;
    }
    let Some(limite) = limite_antigo(mensagens) else {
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

/// Índice da penúltima mensagem do assistente: o que vem antes dela é "antigo".
pub fn limite_antigo(mensagens: &[Mensagem]) -> Option<usize> {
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
        let v = definicoes_da_volta(&defs, &[]);
        assert_eq!(v.len(), 5);
        assert!(v.iter().all(|d| d.nome != ABRIR));
    }

    #[test]
    fn muitas_ferramentas_ficam_preguicosas_e_abrem_por_categoria() {
        let mut defs: Vec<_> = (0..20).map(|i| def(&format!("web.f{i:02}"))).collect();
        defs.push(def("plano.escrever"));
        defs.push(def("arquivos.ler"));
        let v = definicoes_da_volta(&defs, &[]);
        let nomes: Vec<_> = v.iter().map(|d| d.nome.as_str()).collect();
        assert_eq!(nomes, vec!["plano.escrever", ABRIR]);
        assert!(v[1].descricao.contains("web (20)"));
        let mut abertas = vec![];
        let r = abrir(&defs, &mut abertas, &json!({"categorias": ["web", "nada"]})).unwrap();
        assert!(r.contains("web.f00") && r.contains("desconhecidas: nada"));
        let v = definicoes_da_volta(&defs, &abertas);
        assert_eq!(v.len(), 22); // plano + 20 web + abrir (arquivos fechada)
        assert!(abrir(&defs, &mut abertas, &json!({"categorias": ["nada"]})).is_err());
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
