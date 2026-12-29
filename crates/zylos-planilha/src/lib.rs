//! Planilha própria do zylos (F47.11).
//!
//! O motor é o [IronCalc](https://github.com/ironcalc/IronCalc) (MIT ou Apache-2.0): abas,
//! referências entre abas, intervalos nomeados, recálculo por dependência, as funções do Excel
//! e os erros no padrão dele (`#DIV/0!`, `#REF!`...). Aqui fica a camada do zylos por cima:
//! endereços como `Aba!A1:C10`, leitura limitada (o agente nunca recebe a planilha inteira),
//! escrita em lote, formatos prontos (moeda R$, %, data), CSV e `.xlsx`, e a [`Loja`] com
//! versões, para desfazer de uma vez tudo o que uma escrita fez.
//!
//! As fórmulas usam os nomes em inglês do Excel (`SUM`, `VLOOKUP`), que é o que o `.xlsx`
//! guarda; o IronCalc ainda não traz português.
//!
//! # Examples
//!
//! ```
//! use zylos_planilha::Planilha;
//! let mut p = Planilha::nova("orçamento").unwrap();
//! p.escrever(&[("A1".into(), "10".into()), ("A2".into(), "=A1*2".into())]).unwrap();
//! let g = p.ler("A2", 10).unwrap();
//! assert_eq!(g.celulas[0][0].valor, "20");
//! ```

pub mod grafico;
pub mod loja;

pub use grafico::TipoGrafico;
pub use loja::Loja;

use std::io::Cursor;

use ironcalc::base::expressions::types::Area;
use ironcalc::base::types::CellType;
use ironcalc::base::UserModel;
use serde::Serialize;

/// Idioma das fórmulas e convenções de número (o IronCalc não tem português ainda).
const IDIOMA: &str = "en";
const LOCAL: &str = "en";
const FUSO: &str = "UTC";
/// Mais linhas ou colunas congeladas que isso não cabe na tela.
pub const MAX_CONGELADAS: i32 = 10;
/// Limites do Excel.
const MAX_LINHA: i32 = 1_048_576;
const MAX_COLUNA: i32 = 16_384;

/// Máximo de células formatadas de uma vez (uma coluna inteira cabe).
pub const MAX_FORMATAR: usize = 2_000_000;

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    #[error("endereço inválido: {0}")]
    Endereco(String),
    #[error("aba não existe: {0}")]
    AbaInexistente(String),
    #[error("intervalo grande demais: {0} células (máximo {1})")]
    Grande(usize, usize),
    #[error("arquivo xlsx: {0}")]
    Xlsx(String),
    #[error("planilha: {0}")]
    Motor(String),
    #[error("arquivo: {0}")]
    Io(#[from] std::io::Error),
}

impl From<String> for Erro {
    fn from(e: String) -> Self {
        Erro::Motor(e)
    }
}

/// Um intervalo retangular numa aba (linhas e colunas começam em 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intervalo {
    pub aba: u32,
    pub linha: i32,
    pub coluna: i32,
    pub largura: i32,
    pub altura: i32,
}

impl Intervalo {
    pub fn celulas(&self) -> usize {
        self.largura as usize * self.altura as usize
    }

    fn area(&self) -> Area {
        Area {
            sheet: self.aba,
            row: self.linha,
            column: self.coluna,
            width: self.largura,
            height: self.altura,
        }
    }
}

/// O que a leitura devolve por célula.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Celula {
    /// Valor como aparece na tela (já formatado).
    pub valor: String,
    /// Fórmula, quando a célula tem uma.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
}

/// Uma célula com erro de cálculo, com o endereço pronto para `ler`.
#[derive(Debug, Clone, PartialEq)]
pub struct CelulaComErro {
    pub endereco: String,
    pub celula: Celula,
}

/// Leitura de um intervalo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Grade {
    pub aba: String,
    /// Endereço do canto de cima à esquerda (ex.: `B2`).
    pub inicio: String,
    pub celulas: Vec<Vec<Celula>>,
}

/// Formato pedido para um intervalo. Campos ausentes não mudam nada.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Formato {
    /// `moeda` (R$), `pct`, `data`, `numero`, `inteiro`, `texto` ou um código do Excel.
    pub numero: Option<String>,
    pub negrito: Option<bool>,
    pub italico: Option<bool>,
    /// Cor `#RRGGBB`.
    pub cor_texto: Option<String>,
    pub cor_fundo: Option<String>,
    /// `left`, `center` ou `right`.
    pub alinhamento: Option<String>,
    pub quebrar_texto: Option<bool>,
}

/// Código de número do Excel para os nomes prontos.
pub fn codigo_de_numero(nome: &str) -> String {
    match nome.trim() {
        "moeda" => "\"R$\" #,##0.00".into(),
        "pct" => "0.00%".into(),
        "data" => "dd/mm/yyyy".into(),
        "numero" => "#,##0.00".into(),
        "inteiro" => "0".into(),
        "texto" => "@".into(),
        outro => outro.into(),
    }
}

fn cor_valida(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit())
}

/// Letras da coluna (1 = A, 27 = AA).
pub fn letras_da_coluna(mut c: i32) -> String {
    let mut s = Vec::new();
    while c > 0 {
        let r = ((c - 1) % 26) as u8;
        s.push(b'A' + r);
        c = (c - 1) / 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

/// Lê `A1`, `$B$2`, `AA10` → (linha, coluna).
pub fn ler_celula(t: &str) -> Option<(i32, i32)> {
    let t = t.trim().replace('$', "");
    let fim_letras = t.find(|c: char| c.is_ascii_digit())?;
    let (letras, num) = t.split_at(fim_letras);
    if letras.is_empty() || !letras.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut col: i64 = 0;
    for c in letras.chars() {
        col = col * 26 + (c.to_ascii_uppercase() as u8 - b'A' + 1) as i64;
        if col > MAX_COLUNA as i64 {
            return None;
        }
    }
    let linha: i32 = num.parse().ok()?;
    ((1..=MAX_LINHA).contains(&linha)).then_some((linha, col as i32))
}

/// Separa `Aba!A1:B2` (aba entre aspas simples quando tem espaço) em (aba, resto).
fn separar_aba(t: &str) -> (Option<String>, &str) {
    let t = t.trim();
    match t.rfind('!') {
        Some(i) => {
            let aba = t[..i].trim();
            let aba = aba
                .strip_prefix('\'')
                .and_then(|a| a.strip_suffix('\''))
                .map(|a| a.replace("''", "'"))
                .unwrap_or_else(|| aba.to_string());
            (Some(aba), &t[i + 1..])
        }
        None => (None, t),
    }
}

/// Uma planilha aberta.
pub struct Planilha {
    modelo: UserModel<'static>,
}

/// Uma linha achada pelo filtro: o número dela na aba e as células.
pub type LinhaAchada = (i32, Vec<Celula>);

impl Planilha {
    /// Planilha vazia com uma aba (`Sheet1`).
    pub fn nova(nome: &str) -> Result<Self, Erro> {
        let mut modelo = UserModel::new_empty("planilha", LOCAL, FUSO, IDIOMA)?;
        modelo.set_name(nome);
        Ok(Planilha { modelo })
    }

    /// Abre um `.xlsx`.
    pub fn de_xlsx(bytes: &[u8], nome: &str) -> Result<Self, Erro> {
        let wb = ironcalc::import::load_from_xlsx_bytes(bytes, nome, LOCAL, FUSO)
            .map_err(|e| Erro::Xlsx(e.to_string()))?;
        let m = ironcalc::base::Model::from_workbook(wb, IDIOMA)?;
        let mut p = Planilha {
            modelo: UserModel::from_model(m),
        };
        p.modelo.evaluate();
        Ok(p)
    }

    /// Salva como `.xlsx` (fórmulas, formatos, abas e nomes vão junto).
    pub fn para_xlsx(&self) -> Result<Vec<u8>, Erro> {
        let mut buf = Cursor::new(Vec::new());
        ironcalc::export::save_xlsx_to_writer(self.modelo.get_model(), &mut buf)
            .map_err(|e| Erro::Xlsx(e.to_string()))?;
        Ok(buf.into_inner())
    }

    pub fn nome(&self) -> String {
        self.modelo.get_name()
    }

    /// Nomes das abas, na ordem.
    pub fn abas(&self) -> Vec<String> {
        self.modelo
            .get_worksheets_properties()
            .into_iter()
            .map(|p| p.name)
            .collect()
    }

    fn indice_da_aba(&self, nome: &str) -> Result<u32, Erro> {
        self.abas()
            .iter()
            .position(|a| a.eq_ignore_ascii_case(nome))
            .map(|i| i as u32)
            .ok_or_else(|| Erro::AbaInexistente(nome.into()))
    }

    /// Cria uma aba no fim. Erro se o nome já existe.
    pub fn nova_aba(&mut self, nome: &str) -> Result<(), Erro> {
        if self.indice_da_aba(nome).is_ok() {
            return Err(Erro::Motor(format!("a aba {nome} já existe")));
        }
        self.modelo.new_sheet()?;
        let i = self.abas().len() as u32 - 1;
        self.modelo.rename_sheet(i, nome)?;
        Ok(())
    }

    /// Lê `A1`, `B2:D10`, `Aba!A1:C3` ou `'Minha aba'!B2` (sem aba = primeira aba).
    pub fn intervalo(&self, texto: &str) -> Result<Intervalo, Erro> {
        let (aba, resto) = separar_aba(texto);
        let aba = match aba {
            Some(a) => self.indice_da_aba(&a)?,
            None => 0,
        };
        let ruim = || Erro::Endereco(texto.to_string());
        let (a, b) = match resto.split_once(':') {
            Some((a, b)) => (a, b),
            None => (resto, resto),
        };
        let (l1, c1) = ler_celula(a).ok_or_else(ruim)?;
        let (l2, c2) = ler_celula(b).ok_or_else(ruim)?;
        Ok(Intervalo {
            aba,
            linha: l1.min(l2),
            coluna: c1.min(c2),
            largura: (c1 - c2).abs() + 1,
            altura: (l1 - l2).abs() + 1,
        })
    }

    /// Lê no máximo `max` células do intervalo: valor mostrado e fórmula.
    pub fn ler(&self, texto: &str, max: usize) -> Result<Grade, Erro> {
        let i = self.intervalo(texto)?;
        if i.celulas() > max {
            return Err(Erro::Grande(i.celulas(), max));
        }
        let m = self.modelo.get_model();
        let mut celulas = Vec::with_capacity(i.altura as usize);
        for l in i.linha..i.linha + i.altura {
            let mut linha = Vec::with_capacity(i.largura as usize);
            for c in i.coluna..i.coluna + i.largura {
                linha.push(Celula {
                    valor: m.get_formatted_cell_value(i.aba, l, c)?,
                    formula: m.get_cell_formula(i.aba, l, c)?,
                });
            }
            celulas.push(linha);
        }
        Ok(Grade {
            aba: self.abas()[i.aba as usize].clone(),
            inicio: format!("{}{}", letras_da_coluna(i.coluna), i.linha),
            celulas,
        })
    }

    /// Escreve em lote: cada par é (célula, entrada). A entrada é tratada como no teclado:
    /// `=...` é fórmula, número vira número, `TRUE`/`FALSE` lógico, o resto texto. Recalcula
    /// uma vez no fim.
    pub fn escrever(&mut self, pares: &[(String, String)]) -> Result<usize, Erro> {
        let mut alvos = Vec::with_capacity(pares.len());
        for (r, v) in pares {
            let i = self.intervalo(r)?;
            if i.celulas() != 1 {
                return Err(Erro::Endereco(format!("{r} (escreva uma célula por vez)")));
            }
            alvos.push((i, v));
        }
        self.modelo.pause_evaluation();
        let r = alvos.iter().try_for_each(|(i, v)| {
            self.modelo
                .set_user_input(i.aba, i.linha, i.coluna, v.as_str())
        });
        self.modelo.resume_evaluation();
        self.modelo.evaluate();
        r?;
        Ok(alvos.len())
    }

    /// Células com erro de cálculo na planilha inteira, por aba, linha e coluna.
    pub fn erros(&self) -> Result<Vec<CelulaComErro>, Erro> {
        let abas = self.abas();
        let mut celulas = self.modelo.get_model().get_all_cells();
        celulas.sort_by_key(|c| (c.index, c.row, c.column));
        let mut erros = Vec::new();
        for c in celulas {
            if self.modelo.get_cell_type(c.index, c.row, c.column)? != CellType::ErrorValue {
                continue;
            }
            let endereco = format!(
                "'{}'!{}{}",
                abas[c.index as usize].replace('\'', "''"),
                letras_da_coluna(c.column),
                c.row
            );
            let mut grade = self.ler(&endereco, 1)?;
            erros.push(CelulaComErro {
                endereco,
                celula: grade.celulas.remove(0).remove(0),
            });
        }
        Ok(erros)
    }

    /// Aplica um formato a um intervalo.
    pub fn formatar(&mut self, texto: &str, f: &Formato) -> Result<(), Erro> {
        let iv = self.intervalo(texto)?;
        let celulas = iv.largura as usize * iv.altura as usize;
        if celulas > MAX_FORMATAR {
            return Err(Erro::Grande(celulas, MAX_FORMATAR));
        }
        let area = iv.area();
        let mut mudar = |caminho: &str, valor: &str| -> Result<(), Erro> {
            self.modelo.update_range_style(&area, caminho, valor)?;
            Ok(())
        };
        let sn = |b: bool| if b { "true" } else { "false" };
        if let Some(n) = &f.numero {
            mudar("num_fmt", &codigo_de_numero(n))?;
        }
        if let Some(b) = f.negrito {
            mudar("font.b", sn(b))?;
        }
        if let Some(b) = f.italico {
            mudar("font.i", sn(b))?;
        }
        for (caminho, cor) in [
            ("font.color", &f.cor_texto),
            ("fill.fg_color", &f.cor_fundo),
        ] {
            if let Some(c) = cor {
                if !cor_valida(c) {
                    return Err(Erro::Motor(format!("cor inválida {c} (use #RRGGBB)")));
                }
                mudar(caminho, c)?;
            }
        }
        if let Some(a) = &f.alinhamento {
            if !["left", "center", "right"].contains(&a.as_str()) {
                return Err(Erro::Motor(format!("alinhamento inválido {a}")));
            }
            mudar("alignment.horizontal", a)?;
        }
        if let Some(b) = f.quebrar_texto {
            mudar("alignment.wrap_text", sn(b))?;
        }
        Ok(())
    }

    /// Coloca um CSV a partir da célula `A1` de uma aba nova (erro se ela já existe, para não
    /// misturar com dados velhos). Separador `,`, `;` ou tab, escolhido pela primeira linha.
    /// Devolve quantas linhas entraram.
    pub fn importar_csv(&mut self, aba: &str, texto: &str) -> Result<usize, Erro> {
        self.nova_aba(aba)?;
        let sep = separador(texto);
        let mut pares = Vec::new();
        let linhas = ler_csv(texto, sep);
        for (l, campos) in linhas.iter().enumerate() {
            for (c, v) in campos.iter().enumerate() {
                if !v.is_empty() {
                    let r = format!(
                        "'{}'!{}{}",
                        aba.replace('\'', "''"),
                        letras_da_coluna(c as i32 + 1),
                        l + 1
                    );
                    pares.push((r, v.clone()));
                }
            }
        }
        self.escrever(&pares)?;
        Ok(linhas.len())
    }

    /// Última linha e última coluna com conteúdo numa aba (0, 0 se vazia): o tamanho da grade.
    pub fn usado(&self, aba: &str) -> Result<(i32, i32), Erro> {
        let i = self.indice_da_aba(aba)?;
        Ok(self
            .modelo
            .get_model()
            .get_all_cells()
            .into_iter()
            .filter(|c| c.index == i)
            .fold((0, 0), |(l, c), x| (l.max(x.row), c.max(x.column))))
    }

    /// Linhas e colunas congeladas da aba (ficam paradas ao rolar; vão junto no `.xlsx`).
    pub fn congeladas(&self, aba: &str) -> Result<(i32, i32), Erro> {
        let i = self.indice_da_aba(aba)?;
        Ok((
            self.modelo.get_frozen_rows_count(i)?,
            self.modelo.get_frozen_columns_count(i)?,
        ))
    }

    /// Congela as primeiras `linhas` e `colunas` da aba (0 descongela; até [`MAX_CONGELADAS`]).
    pub fn congelar(&mut self, aba: &str, linhas: i32, colunas: i32) -> Result<(), Erro> {
        let i = self.indice_da_aba(aba)?;
        for n in [linhas, colunas] {
            if !(0..=MAX_CONGELADAS).contains(&n) {
                return Err(Erro::Endereco(format!(
                    "congele de 0 a {MAX_CONGELADAS} linhas ou colunas"
                )));
            }
        }
        self.modelo.set_frozen_rows_count(i, linhas)?;
        self.modelo.set_frozen_columns_count(i, colunas)?;
        Ok(())
    }

    /// Filtro: as linhas da aba (abaixo das congeladas, ou da 2ª se nada está congelado, que
    /// fica como cabeçalho) cujo valor mostrado na `coluna` contém `texto`, sem diferença de
    /// maiúsculas. Devolve até `max` linhas com as colunas `1..=colunas`, e se cortou.
    pub fn filtrar(
        &self,
        aba: &str,
        coluna: i32,
        texto: &str,
        colunas: i32,
        max: usize,
    ) -> Result<(Vec<LinhaAchada>, bool), Erro> {
        if !(1..=MAX_COLUNA).contains(&coluna) || !(1..=MAX_COLUNA).contains(&colunas) {
            return Err(Erro::Endereco(format!("coluna {coluna}")));
        }
        let i = self.indice_da_aba(aba)?;
        let (ul, _) = self.usado(aba)?;
        let primeira = self.congeladas(aba)?.0.max(1) + 1;
        let alvo = texto.trim().to_lowercase();
        if alvo.is_empty() {
            return Err(Erro::Endereco("texto do filtro vazio".into()));
        }
        let m = self.modelo.get_model();
        let mut achadas = Vec::new();
        for l in primeira..=ul {
            let v = m.get_formatted_cell_value(i, l, coluna)?;
            if !v.to_lowercase().contains(&alvo) {
                continue;
            }
            if achadas.len() == max {
                return Ok((achadas, true));
            }
            let mut linha = Vec::with_capacity(colunas as usize);
            for c in 1..=colunas {
                linha.push(Celula {
                    valor: m.get_formatted_cell_value(i, l, c)?,
                    formula: m.get_cell_formula(i, l, c)?,
                });
            }
            achadas.push((l, linha));
        }
        Ok((achadas, false))
    }

    /// A aba como CSV (valores mostrados, separador `,`), até a última linha e coluna usadas.
    pub fn para_csv(&self, aba: &str) -> Result<String, Erro> {
        let i = self.indice_da_aba(aba)?;
        let m = self.modelo.get_model();
        let (ul, uc) = self.usado(aba)?;
        let mut out = String::new();
        for l in 1..=ul {
            let campos: Vec<String> = (1..=uc)
                .map(|c| m.get_formatted_cell_value(i, l, c).map(|v| campo_csv(&v)))
                .collect::<Result<_, _>>()?;
            out.push_str(&campos.join(","));
            out.push('\n');
        }
        Ok(out)
    }
}

/// O separador mais frequente na primeira linha, fora de aspas.
fn separador(texto: &str) -> char {
    let mut aspas = false;
    let mut conta = [0usize; 3];
    for c in texto.chars() {
        if c == '\n' && !aspas {
            break;
        }
        match c {
            '"' => aspas = !aspas,
            ';' if !aspas => conta[0] += 1,
            '\t' if !aspas => conta[1] += 1,
            ',' if !aspas => conta[2] += 1,
            _ => {}
        }
    }
    let (i, n) = conta
        .iter()
        .enumerate()
        .max_by_key(|(i, n)| (**n, *i))
        .unwrap_or((2, &0));
    if *n == 0 {
        ','
    } else {
        [';', '\t', ','][i]
    }
}

/// CSV com aspas (RFC 4180): campo entre aspas pode ter separador, quebra e `""`.
fn ler_csv(texto: &str, sep: char) -> Vec<Vec<String>> {
    let mut linhas = Vec::new();
    let (mut linha, mut campo) = (Vec::new(), String::new());
    // `iniciou`: a linha atual já tem algo (até um "" vazio), então conta como linha.
    let (mut aspas, mut iniciou) = (false, false);
    let mut it = texto.chars().peekable();
    while let Some(c) = it.next() {
        match (aspas, c) {
            (true, '"') if it.peek() == Some(&'"') => {
                campo.push('"');
                it.next();
            }
            (true, '"') => aspas = false,
            (true, _) => campo.push(c),
            (false, '"') if campo.is_empty() => {
                aspas = true;
                iniciou = true;
            }
            (false, '\r') => {}
            (false, '\n') => {
                linha.push(std::mem::take(&mut campo));
                linhas.push(std::mem::take(&mut linha));
                iniciou = false;
            }
            (false, c) if c == sep => {
                linha.push(std::mem::take(&mut campo));
                iniciou = true;
            }
            (false, c) => {
                campo.push(c);
                iniciou = true;
            }
        }
    }
    if iniciou || !campo.is_empty() || !linha.is_empty() {
        linha.push(campo);
        linhas.push(linha);
    }
    linhas
}

fn campo_csv(v: &str) -> String {
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn congelar_vai_no_xlsx_e_filtro_acha_as_linhas() {
        let mut p = Planilha::nova("t").unwrap();
        let aba = p.abas()[0].clone();
        let pares: Vec<(String, String)> = [
            ("A1", "Cidade"),
            ("B1", "Total"),
            ("A2", "São Paulo"),
            ("B2", "10"),
            ("A3", "Rio"),
            ("B3", "20"),
            ("A4", "são josé"),
            ("B4", "=B2+B3"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        p.escrever(&pares).unwrap();
        assert_eq!(p.congeladas(&aba).unwrap(), (0, 0));
        p.congelar(&aba, 1, 1).unwrap();
        assert!(p.congelar(&aba, 11, 0).is_err());
        let de_volta = Planilha::de_xlsx(&p.para_xlsx().unwrap(), "t").unwrap();
        assert_eq!(de_volta.congeladas(&aba).unwrap(), (1, 1));
        let (achadas, cortado) = p.filtrar(&aba, 1, "SÃO", 2, 10).unwrap();
        assert!(!cortado);
        let linhas: Vec<i32> = achadas.iter().map(|(l, _)| *l).collect();
        assert_eq!(linhas, vec![2, 4]);
        assert_eq!(achadas[1].1[1].valor, "30");
        assert_eq!(achadas[1].1[1].formula.as_deref(), Some("=B2+B3"));
        // O cabeçalho nunca entra, e o corte avisa; texto vazio é recusado.
        assert!(p.filtrar(&aba, 1, "  ", 2, 2).is_err());
        let (achadas, cortado) = p.filtrar(&aba, 1, "o", 2, 2).unwrap();
        assert_eq!((achadas.len(), cortado), (2, true));
        assert_eq!(achadas[0].0, 2);
    }

    #[test]
    fn formatar_recusa_intervalo_gigante() {
        let mut p = Planilha::nova("t").unwrap();
        let f = Formato {
            negrito: Some(true),
            ..Default::default()
        };
        assert!(p.formatar("A1:C3", &f).is_ok());
        assert!(matches!(
            p.formatar("A1:XFD1048576", &f),
            Err(Erro::Grande(_, MAX_FORMATAR))
        ));
    }

    fn par(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn enderecos() {
        assert_eq!(ler_celula("A1"), Some((1, 1)));
        assert_eq!(ler_celula("$AA$10"), Some((10, 27)));
        assert_eq!(ler_celula("XFD1048576"), Some((1_048_576, 16_384)));
        assert_eq!(ler_celula("XFE1"), None);
        assert_eq!(ler_celula("A0"), None);
        assert_eq!(ler_celula("1A"), None);
        assert_eq!(letras_da_coluna(27), "AA");
        assert_eq!(letras_da_coluna(16_384), "XFD");
        let mut p = Planilha::nova("t").unwrap();
        p.nova_aba("Minha aba").unwrap();
        let i = p.intervalo("'Minha aba'!C3:A1").unwrap();
        assert_eq!(
            (i.aba, i.linha, i.coluna, i.largura, i.altura),
            (1, 1, 1, 3, 3)
        );
        assert!(matches!(
            p.intervalo("Nada!A1"),
            Err(Erro::AbaInexistente(_))
        ));
        assert!(p.nova_aba("minha ABA").is_err());
    }

    #[test]
    fn formulas_entre_abas_e_erros_do_excel() {
        let mut p = Planilha::nova("t").unwrap();
        p.nova_aba("Dados").unwrap();
        p.escrever(&[
            par("Sheet1!A1", "10"),
            par("Dados!A1", "=Sheet1!A1*2"),
            par("Sheet1!A2", "=1/0"),
            par("Sheet1!A3", "=VLOOKUP(10,A1:A1,1,FALSE)"),
            par("Sheet1!A4", "=SUM(A1,Dados!A1)"),
        ])
        .unwrap();
        let g = p.ler("Sheet1!A1:A4", 10).unwrap();
        let v: Vec<_> = g.celulas.iter().map(|l| l[0].valor.as_str()).collect();
        assert_eq!(v, ["10", "#DIV/0!", "10", "30"]);
        assert_eq!(
            g.celulas[3][0].formula.as_deref(),
            Some("=SUM(A1,Dados!A1)")
        );
        assert_eq!(p.ler("Dados!A1", 1).unwrap().celulas[0][0].valor, "20");
        assert!(matches!(
            p.ler("A1:Z100", 100),
            Err(Erro::Grande(2600, 100))
        ));
        assert!(p.escrever(&[par("A1:A2", "1")]).is_err());
    }

    #[test]
    fn erros_da_planilha_inteira_com_endereco_que_se_le() {
        let mut p = Planilha::nova("t").unwrap();
        p.nova_aba("Contas d'água").unwrap();
        p.escrever(&[
            par("Sheet1!A1", "0"),
            par("Sheet1!B1", "#DIV/0! escrito à mão"),
            par("'Contas d''água'!B10", "=B2+1"),
            par("'Contas d''água'!B2", "=1/Sheet1!A1"),
        ])
        .unwrap();
        let erros = p.erros().unwrap();
        let enderecos: Vec<_> = erros.iter().map(|e| e.endereco.as_str()).collect();
        assert_eq!(enderecos, ["'Contas d''água'!B2", "'Contas d''água'!B10"]);
        assert_eq!(erros[0].celula.valor, "#DIV/0!");
        assert_eq!(erros[0].celula.formula.as_deref(), Some("=1/Sheet1!A1"));

        p.escrever(&[par("Sheet1!A1", "2")]).unwrap();
        assert!(p.erros().unwrap().is_empty());
    }

    #[test]
    fn xlsx_ida_e_volta_mantem_formula_e_formato() {
        let mut p = Planilha::nova("t").unwrap();
        p.nova_aba("Resumo").unwrap();
        p.escrever(&[par("A1", "1234.5"), par("Resumo!B2", "=Sheet1!A1/2")])
            .unwrap();
        p.formatar(
            "A1",
            &Formato {
                numero: Some("moeda".into()),
                negrito: Some(true),
                cor_fundo: Some("#FFEE00".into()),
                ..Formato::default()
            },
        )
        .unwrap();
        let antes = p.ler("A1", 1).unwrap().celulas[0][0].valor.clone();
        assert!(
            antes.contains("R$") && antes.contains("1,234.50"),
            "{antes}"
        );
        let q = Planilha::de_xlsx(&p.para_xlsx().unwrap(), "t").unwrap();
        assert_eq!(q.abas(), ["Sheet1", "Resumo"]);
        assert_eq!(q.ler("A1", 1).unwrap().celulas[0][0].valor, antes);
        let b2 = q.ler("Resumo!B2", 1).unwrap().celulas[0][0].clone();
        assert_eq!(
            (b2.valor.as_str(), b2.formula.as_deref()),
            ("617.25", Some("=Sheet1!A1/2"))
        );
        assert!(p
            .formatar(
                "A1",
                &Formato {
                    cor_texto: Some("vermelho".into()),
                    ..Formato::default()
                }
            )
            .is_err());
    }

    #[test]
    fn csv_com_aspas_ida_e_volta() {
        let mut p = Planilha::nova("t").unwrap();
        let n = p
            .importar_csv(
                "Vendas",
                "nome;valor\n\"Silva; Ana\";10\n\"diz \"\"oi\"\"\";=B2*2\n",
            )
            .unwrap();
        assert_eq!(n, 3);
        assert_eq!(p.ler("Vendas!B3", 1).unwrap().celulas[0][0].valor, "20");
        let csv = p.para_csv("Vendas").unwrap();
        assert_eq!(csv, "nome,valor\nSilva; Ana,10\n\"diz \"\"oi\"\"\",20\n");
        assert_eq!(separador("a\tb\tc"), '\t');
        assert_eq!(separador("so um"), ',');
        assert_eq!(separador("a,\"b;c\",d"), ',');
        assert_eq!(ler_csv("x\n\"\"\ny\n", ',').len(), 3);
        assert!(p.importar_csv("Vendas", "a").is_err());
    }
}
