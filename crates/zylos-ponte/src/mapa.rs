//! Mapa de tabelas com provas: uma tabela só entra como provada com estrutura,
//! comando no código, diff de ação e conferências na tela (TAREFA 73.5).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use zylos_bancos_locais::Tabela;
use zylos_evidence_ledger::certeza::{Certeza, Confianca};

/// Uma prova: o fato (digest `fato:…`), um resumo legível e a certeza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prova {
    pub fato: String,
    pub resumo: String,
    pub certeza: Certeza,
}

/// Conferência de um registro na tela: coluna → bateu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConferenciaTela {
    pub chave: String,
    pub campos: BTreeMap<String, bool>,
    pub em: DateTime<Utc>,
}

/// Como a tabela exclui: fisicamente, por coluna lógica ou ainda não se sabe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Exclusao {
    Fisica,
    Logica {
        coluna: String,
        valor: String,
    },
    #[default]
    NaoSei,
}

/// Detalhes que a prova de tela pode revelar; o que não se sabe fica `None`/`NaoSei`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Detalhes {
    pub chaves: Vec<String>,
    pub geracao_id: Option<String>,
    pub exclusao: Exclusao,
    pub marcador_mudanca: Option<String>,
    pub tabelas_de_codigo: BTreeMap<String, String>,
    pub encoding: Option<String>,
    pub datas: Option<String>,
}

/// Uma tabela do mapa: as provas e os detalhes conhecidos.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabelaMapa {
    pub area: String,
    /// Nome público do que a tabela guarda (`clientes`): é o que o contrato mostra.
    #[serde(default)]
    pub recurso: String,
    pub estrutura: Option<(Tabela, Prova)>,
    pub codigo: Vec<Prova>,
    pub diffs: Vec<Prova>,
    pub tela: Vec<ConferenciaTela>,
    pub detalhes: Detalhes,
    /// Nome público do campo → coluna.
    pub campos: BTreeMap<String, String>,
}

/// O mapa inteiro: programa, versões provadas e tabelas por nome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mapa {
    pub versao: u32,
    pub programa: String,
    pub versoes_programa: BTreeSet<String>,
    pub fonte: Option<String>,
    pub tabelas: BTreeMap<String, TabelaMapa>,
    pub caminhos: BTreeMap<String, String>,
}

/// O que falta para uma tabela ser provada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Falta {
    Estrutura,
    Codigo,
    Diff,
    Tela { tem: usize },
    TelaNaoBateu { colunas: Vec<String> },
}

impl TabelaMapa {
    /// Falta alguma prova? Ordem fixa: estrutura, código, diff, tela.
    pub fn faltas(&self) -> Vec<Falta> {
        let mut faltas = Vec::new();
        if self.estrutura.is_none() {
            faltas.push(Falta::Estrutura);
        }
        if !self
            .codigo
            .iter()
            .any(|p| p.certeza.confianca != Confianca::Inferido)
        {
            faltas.push(Falta::Codigo);
        }
        if !self
            .diffs
            .iter()
            .any(|p| p.certeza.confianca != Confianca::Inferido)
        {
            faltas.push(Falta::Diff);
        }
        // Só a última conferência de cada chave vale; uma atual com campo
        // `false` derruba a tela mesmo que haja três boas.
        let mut atuais: BTreeMap<&str, &ConferenciaTela> = BTreeMap::new();
        for c in &self.tela {
            atuais.insert(c.chave.as_str(), c);
        }
        let mut boas = 0usize;
        let mut ruins: Vec<String> = Vec::new();
        for c in atuais.values() {
            if !c.campos.is_empty() && c.campos.values().all(|b| *b) {
                boas += 1;
            } else {
                for (coluna, bateu) in &c.campos {
                    if !bateu {
                        ruins.push(coluna.clone());
                    }
                }
            }
        }
        if !ruins.is_empty() {
            ruins.sort();
            ruins.dedup();
            faltas.push(Falta::TelaNaoBateu { colunas: ruins });
        }
        if boas < 3 {
            faltas.push(Falta::Tela { tem: boas });
        }
        faltas
    }

    /// Provada = nenhuma falta.
    pub fn provada(&self) -> bool {
        self.faltas().is_empty()
    }
}

impl Mapa {
    /// Mapa novo, versão 1, sem tabelas.
    pub fn novo(programa: &str) -> Self {
        Self {
            versao: 1,
            programa: programa.to_string(),
            versoes_programa: BTreeSet::new(),
            fonte: None,
            tabelas: BTreeMap::new(),
            caminhos: BTreeMap::new(),
        }
    }

    /// Devolve a tabela (criando se preciso); área vazia não apaga a que tem.
    pub fn tabela(&mut self, nome: &str, area: &str) -> &mut TabelaMapa {
        let entrada = self.tabelas.entry(nome.to_string()).or_default();
        if !area.is_empty() {
            entrada.area = area.to_string();
        }
        entrada
    }

    /// Tabelas provadas, em ordem de nome.
    pub fn provadas(&self) -> Vec<(&str, &TabelaMapa)> {
        self.tabelas
            .iter()
            .filter(|(_, t)| t.provada())
            .map(|(nome, t)| (nome.as_str(), t))
            .collect()
    }

    /// Mudou a estrutura? Só nome, tipo e chave das colunas; linhas não contam.
    pub fn estrutura_mudou(&self, nome: &str, atual: &Tabela) -> bool {
        let Some((anterior, _)) = self.tabelas.get(nome).and_then(|t| t.estrutura.as_ref()) else {
            return true;
        };
        if anterior.colunas.len() != atual.colunas.len() {
            return true;
        }
        anterior
            .colunas
            .iter()
            .zip(atual.colunas.iter())
            .any(|(a, b)| a.nome != b.nome || a.tipo != b.tipo || a.chave != b.chave)
    }

    /// Perguntas abertas: uma por falta de cada tabela e, nas provadas, um
    /// por detalhe não sabido. Textos estáveis, sem números que mudam.
    pub fn perguntas(&self) -> Vec<(String, String)> {
        let mut perguntas = Vec::new();
        for (nome, t) in &self.tabelas {
            for falta in t.faltas() {
                perguntas.push(match falta {
                    Falta::Estrutura => (
                        format!("Qual é a estrutura da tabela {nome}?"),
                        "Ler o banco e registrar as colunas, os tipos e a chave.".to_string(),
                    ),
                    Falta::Codigo => (
                        format!(
                            "Há algum comando no código do programa que toque a tabela {nome}?"
                        ),
                        "Buscar o nome da tabela no código do programa.".to_string(),
                    ),
                    Falta::Diff => (
                        format!("Alguma ação do programa já mudou a tabela {nome}?"),
                        "Fazer uma ação e comparar o banco antes e depois.".to_string(),
                    ),
                    Falta::Tela { .. } => (
                        format!("Quais registros da tabela {nome} já foram conferidos na tela?"),
                        "Conferir três registros na tela e registrar o que bateu.".to_string(),
                    ),
                    Falta::TelaNaoBateu { colunas } => (
                        format!(
                            "Por que as colunas {} da tabela {nome} não batem na tela?",
                            colunas.join(", ")
                        ),
                        "Conferir de novo esses registros na tela e no banco.".to_string(),
                    ),
                });
            }
            if t.provada() {
                let d = &t.detalhes;
                if d.chaves.is_empty() {
                    perguntas.push((
                        format!("Quais são as chaves da tabela {nome}?"),
                        "Ler a chave primária e as chaves estrangeiras no banco.".to_string(),
                    ));
                }
                if d.geracao_id.is_none() {
                    perguntas.push((
                        format!("Como o id da tabela {nome} é gerado?"),
                        "Observar a criação de um registro e ver de onde vem o id.".to_string(),
                    ));
                }
                if d.exclusao == Exclusao::NaoSei {
                    perguntas.push((
                        format!("A exclusão na tabela {nome} é física ou lógica?"),
                        "Excluir um registro e ver se a linha some ou muda uma coluna.".to_string(),
                    ));
                }
                if d.marcador_mudanca.is_none() {
                    perguntas.push((
                        format!("A tabela {nome} tem marcador de mudança?"),
                        "Alterar um registro e ver qual coluna muda.".to_string(),
                    ));
                }
                if d.encoding.is_none() {
                    perguntas.push((
                        format!("Qual é o encoding dos textos da tabela {nome}?"),
                        "Ler bytes de um texto e comparar com a tela.".to_string(),
                    ));
                }
                if d.datas.is_none() {
                    perguntas.push((
                        format!("Como as datas da tabela {nome} são guardadas?"),
                        "Comparar uma data na tela com o valor guardado no banco.".to_string(),
                    ));
                }
            }
        }
        perguntas
    }

    /// O BRIDGE.md: título, programa, versões, áreas, tabelas provadas e
    /// as ainda não provadas. Nenhum valor de linha aparece.
    pub fn bridge_md(&self) -> String {
        let mut s = String::new();
        s.push_str("# BRIDGE — mapa de tabelas com provas\n\n");
        s.push_str(&format!("Programa: {}\n\n", esc(&self.programa)));
        s.push_str("## Versões conhecidas\n\n");
        if self.versoes_programa.is_empty() {
            s.push_str("Nenhuma versão provada ainda.\n\n");
        } else {
            for v in &self.versoes_programa {
                s.push_str(&format!("- `{}`\n", v.chars().take(12).collect::<String>()));
            }
            s.push('\n');
        }
        if let Some(fonte) = &self.fonte {
            s.push_str(&format!("Fonte: {}\n\n", esc(fonte)));
        }
        // Áreas em ordem: as que têm caminho primeiro, depois as demais.
        let mut areas: Vec<&str> = self
            .tabelas
            .values()
            .map(|t| t.area.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        areas.sort_by_key(|a| (!self.caminhos.contains_key(*a), *a));
        for area in areas {
            if !area.is_empty() {
                s.push_str(&format!("## Área: {}\n\n", esc(area)));
            }
            if let Some(caminho) = self.caminhos.get(area) {
                s.push_str(&format!("Caminho escolhido: {}\n\n", esc(caminho)));
            }
            for (nome, t) in self.tabelas.iter().filter(|(_, t)| t.area == area) {
                if !t.provada() {
                    continue;
                }
                s.push_str(&format!("### Tabela: {}\n\n", esc(nome)));
                if let Some((tab, prova)) = &t.estrutura {
                    s.push_str("Colunas:\n\n");
                    s.push_str("| Coluna | Tipo | Chave |\n|---|---|---|\n");
                    for c in &tab.colunas {
                        s.push_str(&format!(
                            "| {} | {} | {} |\n",
                            esc(&c.nome),
                            esc(&c.tipo),
                            c.chave.map_or(String::new(), |k| k.to_string())
                        ));
                    }
                    s.push('\n');
                    s.push_str(&format!("Prova de estrutura: `{}`\n\n", esc(&prova.fato)));
                }
                if !t.campos.is_empty() {
                    s.push_str("Campos públicos:\n\n");
                    for (campo, coluna) in &t.campos {
                        s.push_str(&format!("- {} → {}\n", esc(campo), esc(coluna)));
                    }
                    s.push('\n');
                }
                s.push_str("Detalhes:\n\n");
                s.push_str(&format!(
                    "- Chaves: {}\n",
                    if t.detalhes.chaves.is_empty() {
                        "não sabido".to_string()
                    } else {
                        esc(&t.detalhes.chaves.join(", "))
                    }
                ));
                s.push_str(&format!(
                    "- Geração do id: {}\n",
                    esc(t.detalhes.geracao_id.as_deref().unwrap_or("não sabido"))
                ));
                s.push_str(&format!(
                    "- Exclusão: {}\n",
                    match &t.detalhes.exclusao {
                        Exclusao::Fisica => "física".to_string(),
                        Exclusao::Logica { coluna, valor } => {
                            format!("lógica por {} = {}", esc(coluna), esc(valor))
                        }
                        Exclusao::NaoSei => "não sabido".to_string(),
                    }
                ));
                s.push_str(&format!(
                    "- Marcador de mudança: {}\n",
                    esc(t
                        .detalhes
                        .marcador_mudanca
                        .as_deref()
                        .unwrap_or("não sabido"))
                ));
                s.push_str(&format!(
                    "- Encoding: {}\n",
                    esc(t.detalhes.encoding.as_deref().unwrap_or("não sabido"))
                ));
                s.push_str(&format!(
                    "- Datas: {}\n",
                    esc(t.detalhes.datas.as_deref().unwrap_or("não sabido"))
                ));
                if !t.detalhes.tabelas_de_codigo.is_empty() {
                    s.push_str("- Tabelas de código:\n");
                    for (coluna, tabela) in &t.detalhes.tabelas_de_codigo {
                        s.push_str(&format!(" - {} → {}\n", esc(coluna), esc(tabela)));
                    }
                }
                s.push('\n');
                s.push_str("Provas:\n\n");
                for p in t.codigo.iter().chain(t.diffs.iter()) {
                    s.push_str(&format!("- `{}` — {}\n", esc(&p.fato), esc(&p.resumo)));
                }
                if t.codigo.is_empty() && t.diffs.is_empty() {
                    s.push_str("- (nenhuma prova de código ou diff)\n");
                }
                s.push('\n');
            }
        }
        s.push_str("## Ainda não provadas\n\n");
        let mut alguma = false;
        for (nome, t) in &self.tabelas {
            if t.provada() {
                continue;
            }
            alguma = true;
            let faltas: Vec<String> = t
                .faltas()
                .iter()
                .map(|f| match f {
                    Falta::Estrutura => "estrutura".to_string(),
                    Falta::Codigo => "código".to_string(),
                    Falta::Diff => "diff".to_string(),
                    Falta::Tela { tem } => format!("tela ({tem} de 3)"),
                    Falta::TelaNaoBateu { colunas } => {
                        format!("tela não bateu: {}", colunas.join(", "))
                    }
                })
                .collect();
            s.push_str(&format!("- {}: falta {}\n", esc(nome), faltas.join("; ")));
        }
        if !alguma {
            s.push_str("Todas as tabelas estão provadas.\n");
        }
        s
    }
}

/// Escapa `|` e quebras de linha vindas do banco.
fn esc(s: &str) -> String {
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

/// Compara o que se vê na tela com o registro, coluna a coluna.
/// `colunas` é a ordem das colunas do registro; `visto` é o que a tela mostra.
pub fn conferir_tela(
    colunas: &[String],
    linha: &[zylos_bancos_locais::Valor],
    visto: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, bool>, String> {
    if visto.is_empty() {
        return Err("nada visto na tela".to_string());
    }
    if colunas.len() != linha.len() {
        return Err("número de colunas e de valores não bate".to_string());
    }
    let mut resultado = BTreeMap::new();
    for (coluna, texto) in visto {
        let valor = colunas
            .iter()
            .position(|c| c == coluna)
            .and_then(|i| linha.get(i))
            .ok_or_else(|| format!("a coluna {coluna} não existe na tabela"))?;
        resultado.insert(coluna.clone(), bate(valor, texto));
    }
    Ok(resultado)
}

/// Um valor bate com o que a tela mostra?
fn bate(valor: &zylos_bancos_locais::Valor, visto: &str) -> bool {
    use zylos_bancos_locais::Valor;
    let v = visto.trim();
    match valor {
        Valor::Nulo => v.is_empty(),
        // Vazio na tela só bate com nulo ou com texto vazio.
        Valor::Texto(t) if v.is_empty() => t.trim().is_empty(),
        _ if v.is_empty() => false,
        // Muito banco guarda data como texto; CPF e telefone, com ou sem pontuação.
        Valor::Texto(t) => {
            normaliza(v) == normaliza(t)
                || data_igual(t, v)
                || (eh_digitos_pontuados(v)
                    && eh_digitos_pontuados(t)
                    && !eh_data(v)
                    && !eh_data(t)
                    && digitos(v) == digitos(t))
        }
        Valor::Inteiro(n) | Valor::Decimal(n) => numero_igual(n, v),
        Valor::Data(d) => data_igual(d, v),
        Valor::Logico(b) => match normaliza(v).as_str() {
            "sim" | "s" | "true" => *b,
            "não" | "nao" | "n" | "false" => !*b,
            _ => false,
        },
        Valor::Binario { .. } => false,
    }
}

/// Normaliza para comparar texto: sem espaços nas pontas nem repetidos, sem caixa.
fn normaliza(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Só dígitos e pontuação `.-/() `, com ao menos 8 dígitos.
fn eh_digitos_pontuados(s: &str) -> bool {
    s.chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '/' | '(' | ')' | ' '))
        && s.chars().filter(|c| c.is_ascii_digit()).count() >= 8
}

fn digitos(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

/// Número igual por texto, sem float: `1.234,56` = `1234.56` = `10` = `10,00`.
fn numero_igual(a: &str, b: &str) -> bool {
    match (parse_decimal(a), parse_decimal(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// Decimal exato: (negativo, parte inteira sem zeros à esquerda, fração sem zeros à direita).
type DecimalExato = (bool, String, String);

fn parse_decimal(s: &str) -> Option<DecimalExato> {
    let t = s.trim();
    let (neg, resto) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let resto = resto
        .strip_prefix("R$")
        .map(str::trim)
        .unwrap_or(resto)
        .trim();
    if resto.is_empty() {
        return None;
    }
    // Separador decimal: vírgula ou ponto; o outro é milhar.
    let (int, frac) = if let Some(partes) = resto.split_once(',') {
        partes
    } else if resto.matches('.').count() == 1 {
        resto.split_once('.')?
    } else {
        (resto, "")
    };
    if !format!("{int}{frac}").contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    if !int.chars().all(|c| c.is_ascii_digit() || c == '.')
        || !frac.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let int = int.replace('.', "");
    let int = int.trim_start_matches('0');
    let int = if int.is_empty() { "0" } else { int };
    let frac = frac.trim_end_matches('0');
    Some((
        neg && !(int == "0" && frac.is_empty()),
        int.to_string(),
        frac.to_string(),
    ))
}

/// Data igual: `24/12/2026` = `2026-12-24` = `2026-12-24T00:00:00`.
fn data_igual(a: &str, b: &str) -> bool {
    match (parse_data(a), parse_data(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

fn eh_data(s: &str) -> bool {
    parse_data(s).is_some()
}

/// Data normalizada (ano, mês, dia); hora só é aceita como `00:00:00`.
fn parse_data(s: &str) -> Option<(u32, u32, u32)> {
    let t = s.trim();
    if let Some((d, resto)) = t.split_once('/') {
        let mut partes = resto.split('/');
        let mes = partes.next()?;
        let ano = partes.next()?;
        if partes.next().is_some() {
            return None;
        }
        let dia: u32 = d.parse().ok()?;
        let mes: u32 = mes.parse().ok()?;
        let ano: u32 = ano.parse().ok()?;
        if ano < 1000 || mes == 0 || mes > 12 || dia == 0 || dia > 31 {
            return None;
        }
        Some((ano, mes, dia))
    } else if let Some((data, hora)) = t.split_once('T') {
        if hora != "00:00:00" {
            return None;
        }
        parse_data(data)
    } else {
        let mut partes = t.split('-');
        let ano: u32 = partes.next()?.parse().ok()?;
        let mes: u32 = partes.next()?.parse().ok()?;
        let dia: u32 = partes.next()?.parse().ok()?;
        if partes.next().is_some() || ano < 1000 || mes == 0 || mes > 12 || dia == 0 || dia > 31 {
            return None;
        }
        Some((ano, mes, dia))
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use zylos_bancos_locais::{Coluna, Tabela, Valor};
    use zylos_evidence_ledger::certeza::{Autoridade, Cobertura, Confianca};

    fn certeza(confianca: Confianca) -> Certeza {
        Certeza {
            confianca,
            autoridade: Autoridade::ObservacaoAoVivo,
            limitacoes: Vec::new(),
            cobertura: Cobertura::Completa,
        }
    }

    fn prova(confianca: Confianca) -> Prova {
        Prova {
            fato: "fato:abc123".to_string(),
            resumo: "prova".to_string(),
            certeza: certeza(confianca),
        }
    }

    pub(crate) fn tabela_base() -> TabelaMapa {
        let mut t = TabelaMapa {
            area: "vendas".to_string(),
            estrutura: Some((
                Tabela {
                    nome: "clientes".to_string(),
                    colunas: vec![Coluna {
                        nome: "id".to_string(),
                        tipo: "INTEGER".to_string(),
                        anulavel: false,
                        chave: Some(1),
                    }],
                    linhas: Some(10),
                    ilegivel: None,
                },
                prova(Confianca::Observado),
            )),
            codigo: vec![prova(Confianca::Observado)],
            diffs: vec![prova(Confianca::Observado)],
            ..TabelaMapa::default()
        };
        for i in 0..3 {
            t.tela.push(ConferenciaTela {
                chave: format!("chave-{i}"),
                campos: BTreeMap::from([("id".to_string(), true)]),
                em: DateTime::from_timestamp(0, 0).unwrap(),
            });
        }
        t
    }

    #[test]
    fn so_pontos_nao_e_numero() {
        assert!(!numero_igual("...", "0"));
        assert!(numero_igual(",50", "0.5"));
    }

    #[test]
    fn provada_com_tudo() {
        assert!(tabela_base().provada());
        assert!(tabela_base().faltas().is_empty());
    }

    #[test]
    fn falta_estrutura() {
        let mut t = tabela_base();
        t.estrutura = None;
        assert_eq!(t.faltas(), vec![Falta::Estrutura]);
        assert!(!t.provada());
    }

    #[test]
    fn codigo_inferido_nao_conta() {
        let mut t = tabela_base();
        t.codigo = vec![prova(Confianca::Inferido)];
        assert_eq!(t.faltas(), vec![Falta::Codigo]);
    }

    #[test]
    fn diff_inferido_nao_conta() {
        let mut t = tabela_base();
        t.diffs = vec![prova(Confianca::Inferido)];
        assert_eq!(t.faltas(), vec![Falta::Diff]);
    }

    #[test]
    fn tela_com_duas_boas_falta_uma() {
        let mut t = tabela_base();
        t.tela.pop();
        assert_eq!(t.faltas(), vec![Falta::Tela { tem: 2 }]);
    }

    #[test]
    fn tela_sem_campos_nao_conta() {
        let mut t = tabela_base();
        t.tela[0].campos.clear();
        assert_eq!(t.faltas(), vec![Falta::Tela { tem: 2 }]);
    }

    #[test]
    fn tela_ruim_atual_derrota_tres_boas() {
        let mut t = tabela_base();
        t.tela.push(ConferenciaTela {
            chave: "chave-0".to_string(),
            campos: BTreeMap::from([("id".to_string(), false)]),
            em: DateTime::from_timestamp(0, 0).unwrap(),
        });
        assert_eq!(
            t.faltas(),
            vec![
                Falta::TelaNaoBateu {
                    colunas: vec!["id".to_string()]
                },
                Falta::Tela { tem: 2 }
            ]
        );
    }

    #[test]
    fn tela_antiga_ruim_nao_conta_se_a_atual_bate() {
        let mut t = tabela_base();
        t.tela[0].campos = BTreeMap::from([("id".to_string(), false)]);
        t.tela.push(ConferenciaTela {
            chave: "chave-0".to_string(),
            campos: BTreeMap::from([("id".to_string(), true)]),
            em: DateTime::from_timestamp(0, 0).unwrap(),
        });
        assert!(t.provada());
    }

    #[test]
    fn mapa_novo_e_tabela_cria_ou_devolve() {
        let mut m = Mapa::novo("prog");
        assert_eq!(m.versao, 1);
        let t = m.tabela("clientes", "vendas");
        assert_eq!(t.area, "vendas");
        let t = m.tabela("clientes", "");
        assert_eq!(t.area, "vendas");
        let t = m.tabela("clientes", "outra");
        assert_eq!(t.area, "outra");
    }

    #[test]
    fn provadas_so_as_completas() {
        let mut m = Mapa::novo("prog");
        *m.tabela("boa", "vendas") = tabela_base();
        *m.tabela("ruim", "vendas") = TabelaMapa::default();
        let nomes: Vec<&str> = m.provadas().into_iter().map(|(n, _)| n).collect();
        assert_eq!(nomes, vec!["boa"]);
    }

    #[test]
    fn estrutura_mudou_ignora_linhas() {
        let mut m = Mapa::novo("prog");
        *m.tabela("clientes", "vendas") = tabela_base();
        let mut atual = Tabela {
            nome: "clientes".to_string(),
            colunas: vec![Coluna {
                nome: "id".to_string(),
                tipo: "INTEGER".to_string(),
                anulavel: false,
                chave: Some(1),
            }],
            linhas: Some(999),
            ilegivel: None,
        };
        assert!(!m.estrutura_mudou("clientes", &atual));
        atual.colunas[0].tipo = "TEXT".to_string();
        assert!(m.estrutura_mudou("clientes", &atual));
        atual.colunas[0].tipo = "INTEGER".to_string();
        atual.colunas[0].chave = None;
        assert!(m.estrutura_mudou("clientes", &atual));
        assert!(m.estrutura_mudou("inexistente", &atual));
    }

    #[test]
    fn perguntas_estaveis_e_sem_numeros_que_mudam() {
        let mut m = Mapa::novo("prog");
        *m.tabela("clientes", "vendas") = TabelaMapa::default();
        let p1 = m.perguntas();
        let p2 = m.perguntas();
        assert_eq!(p1, p2);
        assert_eq!(p1.len(), 4);
        assert!(p1.iter().all(|(q, _)| q.contains("clientes")));
    }

    #[test]
    fn perguntas_de_detalhes_na_provada() {
        let mut m = Mapa::novo("prog");
        *m.tabela("clientes", "vendas") = tabela_base();
        let p = m.perguntas();
        assert_eq!(p.len(), 6);
        assert!(p.iter().any(|(q, _)| q.contains("chaves")));
        assert!(p.iter().any(|(q, _)| q.contains("encoding")));
    }

    #[test]
    fn bridge_md_escapa_pipe_e_nao_vaza_valor() {
        let mut m = Mapa::novo("prog");
        m.versoes_programa.insert("abcdef0123456789".to_string());
        let mut t = tabela_base();
        t.estrutura.as_mut().unwrap().0.colunas[0].nome = "id|segredo".to_string();
        *m.tabela("clientes", "vendas") = t;
        let md = m.bridge_md();
        assert!(md.contains("id\\|segredo"));
        assert!(md.contains("abcdef012345"));
        assert!(!md.contains("segredo\n"));
        assert!(md.contains("## Ainda não provadas"));
    }

    #[test]
    fn conferir_tela_vazio_e_erro() {
        let colunas = vec!["id".to_string()];
        let linha = vec![Valor::Inteiro("1".to_string())];
        assert!(conferir_tela(&colunas, &linha, &BTreeMap::new()).is_err());
    }

    #[test]
    fn conferir_tela_coluna_inexistente_e_erro() {
        let colunas = vec!["id".to_string()];
        let linha = vec![Valor::Inteiro("1".to_string())];
        let visto = BTreeMap::from([("outra".to_string(), "1".to_string())]);
        assert!(conferir_tela(&colunas, &linha, &visto).is_err());
    }

    #[test]
    fn conferir_tela_numeros_decimais_exatos() {
        let colunas = vec!["valor".to_string()];
        let linha = vec![Valor::Decimal("1234.56".to_string())];
        for visto in ["1.234,56", "R$ 1.234,56", "1234.56", "1234,56"] {
            let r = conferir_tela(
                &colunas,
                &linha,
                &BTreeMap::from([(colunas[0].clone(), visto.to_string())]),
            )
            .unwrap();
            assert!(r["valor"], "visto {visto}");
        }
        let r = conferir_tela(
            &colunas,
            &linha,
            &BTreeMap::from([(colunas[0].clone(), "1.234,57".to_string())]),
        )
        .unwrap();
        assert!(!r["valor"]);
    }

    #[test]
    fn conferir_tela_dez_e_dez_virgula_zero() {
        let colunas = vec!["valor".to_string()];
        let linha = vec![Valor::Inteiro("10".to_string())];
        let r = conferir_tela(
            &colunas,
            &linha,
            &BTreeMap::from([(colunas[0].clone(), "10,00".to_string())]),
        )
        .unwrap();
        assert!(r["valor"]);
    }

    #[test]
    fn conferir_tela_datas_equivalentes() {
        let colunas = vec!["nasc".to_string()];
        let linha = vec![Valor::Data("2026-12-24".to_string())];
        for visto in ["24/12/2026", "2026-12-24", "2026-12-24T00:00:00"] {
            let r = conferir_tela(
                &colunas,
                &linha,
                &BTreeMap::from([(colunas[0].clone(), visto.to_string())]),
            )
            .unwrap();
            assert!(r["nasc"], "visto {visto}");
        }
        let r = conferir_tela(
            &colunas,
            &linha,
            &BTreeMap::from([(colunas[0].clone(), "25/12/2026".to_string())]),
        )
        .unwrap();
        assert!(!r["nasc"]);
    }

    #[test]
    fn conferir_tela_cpf_e_telefone_por_digitos() {
        let colunas = vec!["cpf".to_string()];
        let linha = vec![Valor::Texto("529.982.247-25".to_string())];
        let r = conferir_tela(
            &colunas,
            &linha,
            &BTreeMap::from([(colunas[0].clone(), "52998224725".to_string())]),
        )
        .unwrap();
        assert!(r["cpf"]);
    }

    #[test]
    fn conferir_tela_logico_e_vazio() {
        let colunas = vec!["ativo".to_string(), "obs".to_string()];
        let linha = vec![Valor::Logico(true), Valor::Nulo];
        let visto = BTreeMap::from([
            ("ativo".to_string(), "SIM".to_string()),
            ("obs".to_string(), "".to_string()),
        ]);
        let r = conferir_tela(&colunas, &linha, &visto).unwrap();
        assert!(r["ativo"] && r["obs"]);
        let visto = BTreeMap::from([
            ("ativo".to_string(), "não".to_string()),
            ("obs".to_string(), "x".to_string()),
        ]);
        let r = conferir_tela(&colunas, &linha, &visto).unwrap();
        assert!(!r["ativo"] && !r["obs"]);
    }

    #[test]
    fn conferir_tela_texto_ignora_caixa_e_espacos() {
        let colunas = vec!["nome".to_string()];
        let linha = vec![Valor::Texto("João Silva".to_string())];
        let r = conferir_tela(
            &colunas,
            &linha,
            &BTreeMap::from([(colunas[0].clone(), " joão silva ".to_string())]),
        )
        .unwrap();
        assert!(r["nome"]);
    }

    #[test]
    fn conferir_tela_parcial_e_texto_com_data_ou_numero() {
        let colunas = ["id", "nasc", "codigo"].map(String::from);
        let linha = [
            Valor::Inteiro("1".into()),
            Valor::Texto("2026-12-24".into()),
            Valor::Texto("001".into()),
        ];
        let visto = BTreeMap::from([
            ("nasc".to_string(), "24/12/2026".to_string()),
            ("codigo".to_string(), "001".to_string()),
        ]);
        let r = conferir_tela(&colunas, &linha, &visto).unwrap();
        assert_eq!(r.len(), 2, "a tela não precisa mostrar todas as colunas");
        assert!(r["nasc"] && r["codigo"]);
    }
}
