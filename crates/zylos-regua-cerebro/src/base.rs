//! A base da prova: fatos, fontes e perguntas. Os valores ficam só em `fatos.json`; fontes,
//! trechos e respostas usam `{{fato}}`, então trocar um fato troca os três juntos.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Um fato da verdade: valor e vigência (ambos inventados).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fato {
    pub valor: String,
    pub desde: String,
    pub ate: String,
}

/// Uma fonte de `fontes/*.txt`: cabeçalho + corpo já com `{{fato}}` trocado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fonte {
    pub id: String,
    pub tipo: TipoFonte,
    pub cliente: String,
    pub data: String,
    pub corpo: String,
}

/// Tipo de uma fonte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoFonte {
    Nota,
    Documento,
    Conversa,
    Lembranca,
    Projeto,
    Caso,
}

/// Uma origem esperada de uma pergunta: fonte e trecho (já com `{{fato}}` trocado).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origem {
    pub fonte: String,
    pub trecho: String,
}

/// Uma pergunta de `perguntas.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pergunta {
    pub id: String,
    pub tipo: TipoPergunta,
    pub cliente: String,
    pub pergunta: String,
    pub resposta: Vec<String>,
    pub origens: Vec<Origem>,
    /// Valores que não podem aparecer como resposta (o antigo, numa pergunta do tipo `mudou`).
    #[serde(default)]
    pub proibido: Vec<String>,
}

/// Tipo de uma pergunta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoPergunta {
    UmAssunto,
    Varios,
    Mudou,
    Conflito,
    SemResposta,
}

impl TipoPergunta {
    /// Nome do tipo em português, como aparece no desenho.
    pub fn nome(self) -> &'static str {
        match self {
            Self::UmAssunto => "um_assunto",
            Self::Varios => "varios",
            Self::Mudou => "mudou",
            Self::Conflito => "conflito",
            Self::SemResposta => "sem_resposta",
        }
    }
}

/// Um problema encontrado por `validar()`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problema {
    pub codigo: String,
    pub detalhe: String,
}

impl Problema {
    fn novo(codigo: &str, detalhe: String) -> Self {
        Self {
            codigo: codigo.to_string(),
            detalhe,
        }
    }
}

/// A base do segundo cérebro: fatos, fontes e perguntas prontas para uso.
#[derive(Debug, Clone, Default)]
pub struct Base {
    pub fatos: BTreeMap<String, Fato>,
    pub fontes: Vec<Fonte>,
    pub perguntas: Vec<Pergunta>,
}

/// Quantas perguntas de cada tipo o conjunto completo tem.
// peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
pub const CONTAGEM: [(TipoPergunta, usize); 5] = [
    (TipoPergunta::UmAssunto, 35),
    (TipoPergunta::Varios, 35),
    (TipoPergunta::Mudou, 15),
    (TipoPergunta::Conflito, 15),
    (TipoPergunta::SemResposta, 20),
];

impl Base {
    /// Carrega `fatos.json`, `fontes/*.txt` e `perguntas.jsonl` de `dir`.
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub fn carregar(dir: impl AsRef<Path>) -> Result<Self, String> {
        let dir = dir.as_ref();
        let fatos = carregar_fatos(&dir.join("fatos.json"))?;
        let fontes = carregar_fontes(&dir.join("fontes"))?;
        let perguntas = carregar_perguntas(&dir.join("perguntas.jsonl"))?;
        Ok(Self {
            fatos,
            fontes,
            perguntas,
        })
    }

    /// Troca `{{fato}}` por `fatos[id].valor` em `texto`.
    /// Devolve `Err` se algum `{{fato}}` não existir em `fatos`.
    pub fn trocar(&self, texto: &str) -> Result<String, String> {
        let mut saida = String::with_capacity(texto.len());
        let mut resto = texto;
        while let Some(inicio) = resto.find("{{") {
            saida.push_str(&resto[..inicio]);
            let depois = &resto[inicio + 2..];
            let Some(fim) = depois.find("}}") else {
                return Err(format!("`{{{{` sem fechamento em: {texto:?}"));
            };
            let id = depois[..fim].trim();
            let Some(fato) = self.fatos.get(id) else {
                return Err(format!("fato desconhecido: {id}"));
            };
            saida.push_str(&fato.valor);
            resto = &depois[fim + 2..];
        }
        saida.push_str(resto);
        Ok(saida)
    }

    /// Devolve as fontes já com `{{fato}}` trocado, na ordem de entrada.
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub fn fontes_prontas(&self) -> Result<Vec<Fonte>, String> {
        let mut prontas = Vec::with_capacity(self.fontes.len());
        for fonte in &self.fontes {
            prontas.push(Fonte {
                corpo: self.trocar(&fonte.corpo)?,
                ..fonte.clone()
            });
        }
        Ok(prontas)
    }

    /// Devolve as perguntas já com `{{fato}}` trocado em `resposta` e `origens`.
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub fn perguntas_prontas(&self) -> Result<Vec<Pergunta>, String> {
        let mut prontas = Vec::with_capacity(self.perguntas.len());
        for pergunta in &self.perguntas {
            let mut pronta = pergunta.clone();
            for item in pronta.resposta.iter_mut().chain(&mut pronta.proibido) {
                *item = self.trocar(item)?;
            }
            for origem in &mut pronta.origens {
                origem.trecho = self.trocar(&origem.trecho)?;
            }
            prontas.push(pronta);
        }
        Ok(prontas)
    }

    /// Confere se há a quantidade combinada de perguntas de cada tipo.
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub fn validar_contagem(&self, esperado: &[(TipoPergunta, usize)]) -> Vec<Problema> {
        let mut problemas = Vec::new();
        for (tipo, esperado) in esperado {
            let achado = self.perguntas.iter().filter(|p| p.tipo == *tipo).count();
            if achado != *esperado {
                problemas.push(Problema::novo(
                    "contagem_por_tipo",
                    format!("tipo {}: esperado {esperado}, achado {achado}", tipo.nome()),
                ));
            }
        }
        problemas
    }

    /// Lista todos os problemas de uma vez.
    // peça solta: régua de medição, usada pelos testes e pelo exemplo segundo_cerebro
    pub fn validar(&self) -> Vec<Problema> {
        let mut problemas = Vec::new();
        let por_id: HashMap<&str, &Fonte> =
            self.fontes.iter().map(|f| (f.id.as_str(), f)).collect();

        problemas.extend(self.validar_fatos_usados());
        problemas.extend(self.validar_trechos(&por_id));
        problemas.extend(self.validar_ids_e_perguntas(&por_id));
        problemas.extend(self.validar_repetidas_e_respostas());
        problemas.extend(self.validar_tipos_especiais());
        problemas.extend(self.validar_resposta_na_pergunta());

        problemas
    }

    fn validar_fatos_usados(&self) -> Vec<Problema> {
        let mut problemas = Vec::new();
        let mut usados: HashSet<&str> = HashSet::new();
        for fonte in &self.fontes {
            for id in ids_fato(&fonte.corpo) {
                if self.fatos.contains_key(id) {
                    usados.insert(id);
                } else {
                    problemas.push(Problema::novo(
                        "fato_desconhecido",
                        format!("fonte {} usa fato desconhecido: {id}", fonte.id),
                    ));
                }
            }
        }
        for pergunta in &self.perguntas {
            for item in pergunta
                .resposta
                .iter()
                .chain(&pergunta.proibido)
                .chain(pergunta.origens.iter().map(|o| &o.trecho))
            {
                for id in ids_fato(item) {
                    if self.fatos.contains_key(id) {
                        usados.insert(id);
                    } else {
                        problemas.push(Problema::novo(
                            "fato_desconhecido",
                            format!("pergunta {} usa fato desconhecido: {id}", pergunta.id),
                        ));
                    }
                }
            }
        }
        for id in self.fatos.keys() {
            if !usados.contains(id.as_str()) {
                problemas.push(Problema::novo(
                    "fato_sem_uso",
                    format!("fato sem uso: {id}"),
                ));
            }
        }
        problemas
    }

    fn validar_trechos(&self, por_id: &HashMap<&str, &Fonte>) -> Vec<Problema> {
        let mut problemas = Vec::new();
        for pergunta in &self.perguntas {
            for origem in &pergunta.origens {
                let Some(fonte) = por_id.get(origem.fonte.as_str()) else {
                    problemas.push(Problema::novo(
                        "fonte_desconhecida",
                        format!(
                            "pergunta {} cita fonte desconhecida: {}",
                            pergunta.id, origem.fonte
                        ),
                    ));
                    continue;
                };
                let Ok(corpo) = self.trocar(&fonte.corpo) else {
                    continue;
                };
                let Ok(trecho) = self.trocar(&origem.trecho) else {
                    continue;
                };
                if !corpo.contains(&trecho) {
                    problemas.push(Problema::novo(
                        "trecho_nao_existe",
                        format!(
                            "pergunta {}: trecho de {} não existe na fonte {}",
                            pergunta.id, origem.fonte, origem.fonte
                        ),
                    ));
                }
            }
        }
        problemas
    }

    fn validar_ids_e_perguntas(&self, por_id: &HashMap<&str, &Fonte>) -> Vec<Problema> {
        let mut problemas = Vec::new();
        let mut vistos = HashSet::new();
        for id in self
            .fontes
            .iter()
            .map(|f| &f.id)
            .chain(self.perguntas.iter().map(|p| &p.id))
        {
            if !vistos.insert(id) {
                problemas.push(Problema::novo("id_repetido", id.clone()));
            }
        }
        for pergunta in &self.perguntas {
            for origem in &pergunta.origens {
                if por_id
                    .get(origem.fonte.as_str())
                    .is_some_and(|f| f.cliente != pergunta.cliente)
                {
                    problemas.push(Problema::novo(
                        "origem_de_outro_cliente",
                        format!("pergunta {} cita {}", pergunta.id, origem.fonte),
                    ));
                }
            }
            if pergunta.tipo == TipoPergunta::Mudou
                && (pergunta.proibido.is_empty()
                    || pergunta
                        .proibido
                        .iter()
                        .any(|p| self.aparece_na_resposta(p, pergunta)))
            {
                problemas.push(Problema::novo(
                    "mudou_sem_valor_antigo",
                    format!("pergunta {}", pergunta.id),
                ));
            }
            if pergunta.tipo != TipoPergunta::SemResposta
                && (pergunta.origens.is_empty() || pergunta.resposta.is_empty())
            {
                problemas.push(Problema::novo(
                    "sem_origem_ou_resposta",
                    format!("pergunta {}", pergunta.id),
                ));
            }
        }
        problemas
    }

    /// Com os valores já trocados: dois fatos podem ter o mesmo valor, ou um conter o outro.
    fn aparece_na_resposta(&self, proibido: &str, pergunta: &Pergunta) -> bool {
        let Ok(proibido) = self.trocar(proibido) else {
            return false;
        };
        pergunta
            .resposta
            .iter()
            .any(|r| self.trocar(r).is_ok_and(|r| r.contains(&proibido)))
    }

    fn validar_repetidas_e_respostas(&self) -> Vec<Problema> {
        let mut problemas = Vec::new();
        let mut feitas = HashSet::new();
        for pergunta in &self.perguntas {
            if !feitas.insert((&pergunta.cliente, pergunta.pergunta.trim().to_lowercase())) {
                problemas.push(Problema::novo(
                    "pergunta_repetida",
                    format!("pergunta {}", pergunta.id),
                ));
            }
            // Texto vazio está contido em qualquer outro: contaria acerto sempre.
            if pergunta
                .resposta
                .iter()
                .chain(&pergunta.proibido)
                .chain(pergunta.origens.iter().map(|o| &o.trecho))
                .any(|texto| texto.trim().is_empty())
            {
                problemas.push(Problema::novo(
                    "texto_vazio",
                    format!("pergunta {}", pergunta.id),
                ));
            }
            for valor in &pergunta.resposta {
                if !pergunta.origens.iter().any(|o| o.trecho.contains(valor)) {
                    problemas.push(Problema::novo(
                        "resposta_fora_do_trecho",
                        format!("pergunta {}: {valor}", pergunta.id),
                    ));
                }
            }
        }
        problemas
    }

    fn validar_tipos_especiais(&self) -> Vec<Problema> {
        let mut problemas = Vec::new();
        for pergunta in &self.perguntas {
            match pergunta.tipo {
                TipoPergunta::Varios if pergunta.origens.len() < 2 => {
                    problemas.push(Problema::novo(
                        "varios_sem_duas_origens",
                        format!(
                            "pergunta {} do tipo varios com {} origem(ns)",
                            pergunta.id,
                            pergunta.origens.len()
                        ),
                    ));
                }
                TipoPergunta::Conflito => {
                    // Compara os valores já trocados: dois fatos podem ter o mesmo valor.
                    let valores: BTreeSet<String> = pergunta
                        .resposta
                        .iter()
                        .map(|r| self.trocar(r).unwrap_or_else(|_| r.clone()))
                        .collect();
                    if valores.len() < 2 {
                        problemas.push(Problema::novo(
                            "conflito_valores_iguais",
                            format!(
                                "pergunta {} do tipo conflito com valores iguais: {:?}",
                                pergunta.id, pergunta.resposta
                            ),
                        ));
                    }
                }
                TipoPergunta::SemResposta if !pergunta.origens.is_empty() => {
                    problemas.push(Problema::novo(
                        "sem_resposta_com_origem",
                        format!(
                            "pergunta {} do tipo sem_resposta com {} origem(ns)",
                            pergunta.id,
                            pergunta.origens.len()
                        ),
                    ));
                }
                _ => {}
            }
        }
        problemas
    }

    fn validar_resposta_na_pergunta(&self) -> Vec<Problema> {
        let mut problemas = Vec::new();
        for pergunta in &self.perguntas {
            for item in &pergunta.resposta {
                let Ok(trocado) = self.trocar(item) else {
                    continue;
                };
                if pergunta.pergunta.contains(&trocado) {
                    problemas.push(Problema::novo(
                        "resposta_na_pergunta",
                        format!(
                            "pergunta {}: resposta aparece na pergunta: {trocado}",
                            pergunta.id
                        ),
                    ));
                }
            }
        }
        problemas
    }
}

/// Extrai os ids de `{{fato}}` em `texto`, na ordem de aparição.
fn ids_fato(texto: &str) -> Vec<&str> {
    let mut ids = Vec::new();
    let mut resto = texto;
    while let Some(inicio) = resto.find("{{") {
        let depois = &resto[inicio + 2..];
        let Some(fim) = depois.find("}}") else {
            break;
        };
        ids.push(depois[..fim].trim());
        resto = &depois[fim + 2..];
    }
    ids
}

fn carregar_fatos(caminho: &Path) -> Result<BTreeMap<String, Fato>, String> {
    let texto = fs::read_to_string(caminho)
        .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
    serde_json::from_str(&texto).map_err(|e| format!("fatos.json inválido: {e}"))
}

fn carregar_fontes(dir: &Path) -> Result<Vec<Fonte>, String> {
    let mut caminhos: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("não consegui ler {}: {e}", dir.display()))?
        .map(|entrada| entrada.map(|e| e.path()))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("não consegui ler {}: {e}", dir.display()))?;
    caminhos.retain(|p| p.extension().is_some_and(|ext| ext == "txt"));
    caminhos.sort();
    let mut fontes = Vec::with_capacity(caminhos.len());
    for caminho in caminhos {
        fontes.push(parse_fonte(&caminho)?);
    }
    Ok(fontes)
}

fn parse_fonte(caminho: &Path) -> Result<Fonte, String> {
    let texto = fs::read_to_string(caminho)
        .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
    let mut linhas = texto.lines();
    let Some(cabecalho) = linhas.next() else {
        return Err(format!("fonte vazia: {}", caminho.display()));
    };
    let mut id = String::new();
    let mut tipo = None;
    let mut cliente = String::new();
    let mut data = String::new();
    for parte in cabecalho.split(';') {
        let Some((chave, valor)) = parte.split_once('=') else {
            return Err(format!(
                "cabeçalho inválido em {}: {parte:?}",
                caminho.display()
            ));
        };
        match chave.trim() {
            "id" => id = valor.trim().to_string(),
            "cliente" => cliente = valor.trim().to_string(),
            "data" => data = valor.trim().to_string(),
            "tipo" => {
                tipo = Some(
                    serde_json::from_value::<TipoFonte>(serde_json::Value::String(
                        valor.trim().to_string(),
                    ))
                    .map_err(|e| format!("tipo inválido em {}: {e}", caminho.display()))?,
                );
            }
            outro => {
                return Err(format!(
                    "campo de cabeçalho desconhecido em {}: {outro}",
                    caminho.display()
                ));
            }
        }
    }
    let Some(tipo) = tipo else {
        return Err(format!("fonte sem tipo: {}", caminho.display()));
    };
    if id.is_empty() || cliente.is_empty() || data.is_empty() {
        return Err(format!(
            "fonte sem id, cliente ou data: {}",
            caminho.display()
        ));
    }
    let corpo = linhas.collect::<Vec<_>>().join("\n");
    Ok(Fonte {
        id,
        tipo,
        cliente,
        data,
        corpo,
    })
}

fn carregar_perguntas(caminho: &Path) -> Result<Vec<Pergunta>, String> {
    let texto = fs::read_to_string(caminho)
        .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
    let mut perguntas = Vec::new();
    for (numero, linha) in texto.lines().enumerate() {
        if linha.trim().is_empty() {
            continue;
        }
        let pergunta: Pergunta = serde_json::from_str(linha)
            .map_err(|e| format!("perguntas.jsonl linha {}: {e}", numero + 1))?;
        perguntas.push(pergunta);
    }
    Ok(perguntas)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn fato(valor: &str) -> Fato {
        Fato {
            valor: valor.to_string(),
            desde: "2026-03-02".to_string(),
            ate: "2026-08-14".to_string(),
        }
    }

    fn fonte(id: &str, cliente: &str, corpo: &str) -> Fonte {
        Fonte {
            id: id.to_string(),
            tipo: TipoFonte::Nota,
            cliente: cliente.to_string(),
            data: "2026-03-02".to_string(),
            corpo: corpo.to_string(),
        }
    }

    fn pergunta(
        id: &str,
        tipo: TipoPergunta,
        cliente: &str,
        pergunta: &str,
        resposta: Vec<&str>,
        origens: Vec<(&str, &str)>,
    ) -> Pergunta {
        Pergunta {
            id: id.to_string(),
            tipo,
            cliente: cliente.to_string(),
            pergunta: pergunta.to_string(),
            resposta: resposta.iter().map(|s| s.to_string()).collect(),
            origens: origens
                .iter()
                .map(|(fonte, trecho)| Origem {
                    fonte: fonte.to_string(),
                    trecho: trecho.to_string(),
                })
                .collect(),
            proibido: Vec::new(),
        }
    }

    fn base_valida() -> Base {
        let mut fatos = BTreeMap::new();
        fatos.insert("honorarios_alfa_v1".to_string(), fato("R$ 12.400,00"));
        fatos.insert("honorarios_alfa_v2".to_string(), fato("R$ 9.800,00"));
        let mut base = Base {
            fatos,
            fontes: vec![
                fonte(
                    "f1",
                    "alfa",
                    "Honorários: {{honorarios_alfa_v1}} desde 2026-03-02.",
                ),
                fonte(
                    "f2",
                    "alfa",
                    "Honorários atualizados: {{honorarios_alfa_v2}}.",
                ),
            ],
            perguntas: vec![
                pergunta(
                    "p1",
                    TipoPergunta::UmAssunto,
                    "alfa",
                    "Qual o valor dos honorários?",
                    vec!["{{honorarios_alfa_v1}}"],
                    vec![("f1", "Honorários: {{honorarios_alfa_v1}}")],
                ),
                pergunta(
                    "p2",
                    TipoPergunta::Varios,
                    "alfa",
                    "Quais valores de honorários apareceram?",
                    vec!["{{honorarios_alfa_v1}}", "{{honorarios_alfa_v2}}"],
                    vec![
                        ("f1", "Honorários: {{honorarios_alfa_v1}}"),
                        ("f2", "Honorários atualizados: {{honorarios_alfa_v2}}"),
                    ],
                ),
                pergunta(
                    "p3",
                    TipoPergunta::Mudou,
                    "alfa",
                    "O valor mudou?",
                    vec!["{{honorarios_alfa_v2}}"],
                    vec![("f2", "Honorários atualizados: {{honorarios_alfa_v2}}")],
                ),
                pergunta(
                    "p4",
                    TipoPergunta::Conflito,
                    "alfa",
                    "Qual valor vale?",
                    vec!["{{honorarios_alfa_v1}}", "{{honorarios_alfa_v2}}"],
                    vec![
                        ("f1", "Honorários: {{honorarios_alfa_v1}}"),
                        ("f2", "Honorários atualizados: {{honorarios_alfa_v2}}"),
                    ],
                ),
                pergunta(
                    "p5",
                    TipoPergunta::SemResposta,
                    "alfa",
                    "Qual o endereço da sede?",
                    vec![],
                    vec![],
                ),
            ],
        };
        base.perguntas[2].proibido = vec!["{{honorarios_alfa_v1}}".to_string()];
        base
    }

    #[test]
    fn id_repetido_origem_alheia_e_falta_de_origem() {
        let mut base = base_valida();
        base.fontes[1].id = "f1".to_string();
        assert!(codigos(&base).contains(&"id_repetido".to_string()));
        let mut base = base_valida();
        base.perguntas[0].cliente = "beta".to_string();
        assert!(codigos(&base).contains(&"origem_de_outro_cliente".to_string()));
        let mut base = base_valida();
        base.perguntas[0].origens.clear();
        assert!(codigos(&base).contains(&"sem_origem_ou_resposta".to_string()));
        let mut base = base_valida();
        base.perguntas[2].proibido.clear();
        assert!(codigos(&base).contains(&"mudou_sem_valor_antigo".to_string()));
    }

    #[test]
    fn trocar_um_fato_muda_fonte_trecho_e_resposta() {
        let mut base = base_valida();
        base.fatos
            .insert("honorarios_alfa_v1".to_string(), fato("R$ 77,00"));
        assert!(base.validar().is_empty());
        assert!(base.fontes_prontas().unwrap()[0].corpo.contains("R$ 77,00"));
        let p = &base.perguntas_prontas().unwrap()[0];
        assert_eq!(p.resposta, ["R$ 77,00"]);
        assert!(p.origens[0].trecho.contains("R$ 77,00"));
    }

    fn codigos(base: &Base) -> Vec<String> {
        base.validar().into_iter().map(|p| p.codigo).collect()
    }

    #[test]
    fn base_valida_sem_problemas() {
        let base = base_valida();
        assert_eq!(base.validar(), Vec::<Problema>::new());
    }

    #[test]
    fn trocar_substitui_fato() {
        let base = base_valida();
        assert_eq!(
            base.trocar("Valor: {{honorarios_alfa_v1}}!").unwrap(),
            "Valor: R$ 12.400,00!"
        );
    }

    #[test]
    fn trocar_fato_desconhecido_da_erro() {
        let base = base_valida();
        assert!(base.trocar("{{inexistente}}").is_err());
    }

    #[test]
    fn fontes_prontas_trocam_fato() {
        let base = base_valida();
        let prontas = base.fontes_prontas().unwrap();
        assert_eq!(
            prontas[0].corpo,
            "Honorários: R$ 12.400,00 desde 2026-03-02."
        );
    }

    #[test]
    fn perguntas_prontas_trocam_fato() {
        let base = base_valida();
        let prontas = base.perguntas_prontas().unwrap();
        assert_eq!(prontas[0].resposta, vec!["R$ 12.400,00".to_string()]);
        assert_eq!(
            prontas[0].origens[0].trecho,
            "Honorários: R$ 12.400,00".to_string()
        );
    }

    #[test]
    fn contagem_por_tipo() {
        let mut base = base_valida();
        let uma = [(TipoPergunta::UmAssunto, 1)];
        assert!(base.validar_contagem(&uma).is_empty());
        base.perguntas.retain(|p| p.tipo != TipoPergunta::UmAssunto);
        assert_eq!(base.validar_contagem(&uma)[0].codigo, "contagem_por_tipo");
    }

    #[test]
    fn fato_desconhecido() {
        let mut base = base_valida();
        base.fontes[0].corpo = "Valor: {{nao_existe}}".to_string();
        assert!(codigos(&base).contains(&"fato_desconhecido".to_string()));
    }

    #[test]
    fn fato_sem_uso() {
        let mut base = base_valida();
        base.fatos.insert("sem_uso".to_string(), fato("R$ 1,00"));
        assert!(codigos(&base).contains(&"fato_sem_uso".to_string()));
    }

    #[test]
    fn trecho_nao_existe() {
        let mut base = base_valida();
        base.perguntas[0].origens[0].trecho = "trecho que não está na fonte".to_string();
        assert!(codigos(&base).contains(&"trecho_nao_existe".to_string()));
    }

    #[test]
    fn pergunta_repetida_e_resposta_fora_do_trecho() {
        let mut base = base_valida();
        let mut copia = base.perguntas[0].clone();
        copia.id = "copia".to_string();
        copia.origens[0].trecho = "honorários".to_string();
        base.perguntas.push(copia);
        let codigos = codigos(&base);
        assert!(codigos.contains(&"pergunta_repetida".to_string()));
        assert!(codigos.contains(&"resposta_fora_do_trecho".to_string()));
    }

    #[test]
    fn valor_antigo_igual_ao_novo_e_texto_vazio() {
        let mut base = base_valida();
        let mudou = base
            .perguntas
            .iter_mut()
            .find(|p| p.tipo == TipoPergunta::Mudou)
            .unwrap();
        // Outro fato com o mesmo valor: os ids diferem, o texto que o modelo vê não.
        mudou.proibido = vec!["{{copia}}".to_string()];
        let igual = mudou.resposta[0].clone();
        base.fatos
            .insert("copia".to_string(), fato(&base.trocar(&igual).unwrap()));
        base.perguntas[0].origens[0].trecho = " ".to_string();
        let codigos = codigos(&base);
        assert!(codigos.contains(&"mudou_sem_valor_antigo".to_string()));
        assert!(codigos.contains(&"texto_vazio".to_string()));
    }

    #[test]
    fn varios_com_menos_de_duas_origens() {
        let mut base = base_valida();
        base.perguntas[1].origens.truncate(1);
        assert!(codigos(&base).contains(&"varios_sem_duas_origens".to_string()));
    }

    #[test]
    fn conflito_com_valores_iguais() {
        let mut base = base_valida();
        base.fatos
            .insert("honorarios_alfa_v2".to_string(), fato("R$ 12.400,00"));
        assert!(codigos(&base).contains(&"conflito_valores_iguais".to_string()));
    }

    #[test]
    fn sem_resposta_com_origem() {
        let mut base = base_valida();
        base.perguntas[4].origens.push(Origem {
            fonte: "f1".to_string(),
            trecho: "Honorários: {{honorarios_alfa_v1}}".to_string(),
        });
        assert!(codigos(&base).contains(&"sem_resposta_com_origem".to_string()));
    }

    #[test]
    fn resposta_na_pergunta() {
        let mut base = base_valida();
        base.perguntas[0].pergunta = "Qual o valor R$ 12.400,00?".to_string();
        assert!(codigos(&base).contains(&"resposta_na_pergunta".to_string()));
    }
}
