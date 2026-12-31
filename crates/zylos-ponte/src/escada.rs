use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::autorizacao::Entrada;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Degrau {
    ApiOficial,
    ArquivosDeTroca,
    BancoSoLeitura,
    AutomacaoDeTela,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Uso {
    Ler,
    Gravar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    Serve,
    NaoServe,
    NaoSei,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Avaliacao {
    pub degrau: Degrau,
    pub situacao: Situacao,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Escolha {
    pub area: String,
    pub uso: Uso,
    pub degrau: Option<Degrau>,
    pub motivo: String,
    pub avaliacoes: Vec<Avaliacao>,
    pub pendentes: Vec<Degrau>,
}

// Degrau -> entrada que o autoriza. BancoSoLeitura aceita as duas formas de banco.
fn entrada_de(degrau: Degrau) -> Option<Entrada> {
    Some(match degrau {
        Degrau::ApiOficial => Entrada::ApiOficial,
        Degrau::ArquivosDeTroca => Entrada::ArquivosDeTroca,
        Degrau::BancoSoLeitura => Entrada::BancoAberto,
        Degrau::AutomacaoDeTela => Entrada::AutomacaoDeTela,
    })
}

// BancoSoLeitura vale com BancoAberto ou BancoComSenhaEntregue.
fn autorizado(degrau: Degrau, entradas: &[Entrada]) -> bool {
    match degrau {
        Degrau::BancoSoLeitura => {
            entradas.contains(&Entrada::BancoAberto)
                || entradas.contains(&Entrada::BancoComSenhaEntregue)
        }
        _ => entrada_de(degrau).is_some_and(|e| entradas.contains(&e)),
    }
}

pub fn escolher(
    area: &str,
    uso: Uso,
    avaliacoes: Vec<Avaliacao>,
    entradas_licitas: &[Entrada],
) -> Result<Escolha, String> {
    // Repetido: a ordem da escada não pode ser decidida com duas avaliações do mesmo degrau.
    let mut vistos = HashSet::new();
    for a in &avaliacoes {
        if !vistos.insert(a.degrau) {
            return Err(format!("degrau repetido: {:?}", a.degrau));
        }
    }
    // NaoServe sem motivo não diz por que o degrau foi descartado.
    for a in &avaliacoes {
        if a.situacao == Situacao::NaoServe && a.motivo.trim().is_empty() {
            return Err(format!("motivo vazio para NaoServe em {:?}", a.degrau));
        }
    }
    // Banco só leitura nunca grava: vira NaoServe, mesmo que a avaliação diga Serve.
    let mut avaliacoes = avaliacoes;
    for a in &mut avaliacoes {
        if a.degrau == Degrau::BancoSoLeitura && uso == Uso::Gravar {
            a.situacao = Situacao::NaoServe;
            a.motivo =
                "o banco é só leitura; gravar só pelo caminho que o programa usa".to_string();
        }
    }
    // Serve sem autorização não vale: vira NaoServe com o motivo.
    for a in &mut avaliacoes {
        if a.situacao == Situacao::Serve && !autorizado(a.degrau, entradas_licitas) {
            a.situacao = Situacao::NaoServe;
            a.motivo = format!("sem autorização para {:?}", a.degrau);
        }
    }
    // Primeiro Serve, na ordem da escada.
    let escolhido = avaliacoes
        .iter()
        .filter(|a| a.situacao == Situacao::Serve)
        .min_by_key(|a| a.degrau);
    let Some(escolhido) = escolhido else {
        return Ok(Escolha {
            area: area.to_string(),
            uso,
            degrau: None,
            motivo: "nenhum degrau serve".to_string(),
            pendentes: avaliacoes
                .iter()
                .filter(|a| a.situacao == Situacao::NaoSei)
                .map(|a| a.degrau)
                .collect(),
            avaliacoes,
        });
    };
    // Todo degrau acima do escolhido precisa ter sido avaliado.
    let mut pendentes = Vec::new();
    for degrau in [
        Degrau::ApiOficial,
        Degrau::ArquivosDeTroca,
        Degrau::BancoSoLeitura,
        Degrau::AutomacaoDeTela,
    ] {
        if degrau >= escolhido.degrau {
            break;
        }
        match avaliacoes.iter().find(|a| a.degrau == degrau) {
            None => {
                return Err(format!(
                    "degrau acima do escolhido não avaliado: {:?}",
                    degrau
                ))
            }
            Some(a) if a.situacao == Situacao::NaoSei => pendentes.push(degrau),
            _ => {}
        }
    }
    let motivo = if pendentes.is_empty() {
        format!("usar {:?} para {}", escolhido.degrau, area)
    } else {
        format!(
            "usar {:?} para {}, mas há um caminho melhor ainda não conferido: {:?}",
            escolhido.degrau, area, pendentes
        )
    };
    Ok(Escolha {
        area: area.to_string(),
        uso,
        degrau: Some(escolhido.degrau),
        motivo,
        avaliacoes,
        pendentes,
    })
}

impl Escolha {
    // Uma frase para o BRIDGE.md.
    pub fn texto(&self) -> String {
        match self.degrau {
            Some(d) => format!("{}: usar {:?} ({})", self.area, d, self.motivo),
            None => format!("{}: nenhum degrau serve ({})", self.area, self.motivo),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatoTroca {
    Hl7v2,
    FhirJson,
    Xdt,
    Csv,
    XmlOutro,
    Desconhecido,
}

const TETO_BYTES: usize = 5 * 1024 * 1024;

pub fn reconhecer(conteudo: &[u8]) -> FormatoTroca {
    if conteudo.len() > TETO_BYTES {
        return FormatoTroca::Desconhecido;
    }
    // HL7: MSH| com o 2º campo ^~\& (aceita BOM e 0x0B antes).
    let mut inicio = 0;
    if conteudo.starts_with(&[0xEF, 0xBB, 0xBF]) {
        inicio = 3;
    }
    while inicio < conteudo.len() && conteudo[inicio] == 0x0B {
        inicio += 1;
    }
    if conteudo[inicio..].starts_with(b"MSH|") {
        let resto = &conteudo[inicio + 4..];
        let fim = resto
            .iter()
            .position(|&b| b == b'\r' || b == b'\n')
            .unwrap_or(resto.len());
        if resto[..fim].starts_with(b"^~\\&") {
            return FormatoTroca::Hl7v2;
        }
    }
    // FHIR: JSON objeto com resourceType texto.
    if let Ok(valor) = serde_json::from_slice::<serde_json::Value>(conteudo) {
        if let Some(rt) = valor.get("resourceType").and_then(|v| v.as_str()) {
            if !rt.is_empty() {
                return FormatoTroca::FhirJson;
            }
        }
    }
    // xDT: as 3 primeiras linhas (ou todas, se houver menos) com tamanho certo e a 1ª com campo 8000.
    if eh_xdt(conteudo) {
        return FormatoTroca::Xdt;
    }
    // CSV: ≥ 2 linhas com o mesmo número (≥ 2) de separadores fora de aspas.
    if eh_csv(conteudo) {
        return FormatoTroca::Csv;
    }
    // XML: <?xml ou < + nome.
    let texto = String::from_utf8_lossy(conteudo);
    let t = texto.trim_start();
    if t.starts_with("<?xml") {
        return FormatoTroca::XmlOutro;
    }
    if t.starts_with('<')
        && t.len() > 1
        && (t.as_bytes()[1].is_ascii_alphabetic() || t.as_bytes()[1] == b'_')
    {
        return FormatoTroca::XmlOutro;
    }
    FormatoTroca::Desconhecido
}

/// xDT (LDT, BDT, GDT): a 1ª linha é o campo 8000 e as 3 primeiras têm o tamanho certo.
fn eh_xdt(conteudo: &[u8]) -> bool {
    let inicio: String = conteudo
        .split_inclusive(|b| *b == b'\n')
        .take(3)
        .flatten()
        .map(|b| char::from(*b))
        .collect();
    campos_xdt(&inicio).is_ok_and(|c| c.first().is_some_and(|(campo, _)| campo == "8000"))
}

// CSV: ≥ 2 linhas com o mesmo número (≥ 2) de separadores fora de aspas.
fn eh_csv(conteudo: &[u8]) -> bool {
    let texto = String::from_utf8_lossy(conteudo);
    let mut contagens: Vec<usize> = Vec::new();
    for linha in texto.split_inclusive('\n') {
        let l = linha.strip_suffix('\n').unwrap_or(linha);
        let l = l.strip_suffix('\r').unwrap_or(l);
        if l.trim().is_empty() {
            continue;
        }
        contagens.push(contar_separadores(l));
    }
    if contagens.len() < 2 {
        return false;
    }
    let primeiro = contagens[0];
    primeiro >= 2 && contagens.iter().all(|&c| c == primeiro)
}

fn contar_separadores(linha: &str) -> usize {
    let mut dentro = false;
    let mut n = 0;
    for b in linha.bytes() {
        match b {
            b'"' => dentro = !dentro,
            b';' | b',' | b'\t' if !dentro => n += 1,
            _ => {}
        }
    }
    n
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArquivoDeTroca {
    pub caminho: String,
    pub formato: FormatoTroca,
    pub modificado_ms: i64,
}

const NOMES_TROCA: &[&str] = &[
    "import",
    "export",
    "entrada",
    "saida",
    "intercambio",
    "troca",
    "remessa",
    "retorno",
    "gdt",
    "hl7",
    "in",
    "out",
    "spool",
    "integracao",
];

// Pastas relativas (até 6 níveis, sem seguir link) que sugerem troca ou têm ≥ 3 arquivos do mesmo formato.
pub fn pastas_de_troca(raiz: &Path, max: usize) -> Vec<(String, FormatoTroca, usize)> {
    let mut resultado: Vec<(String, FormatoTroca, usize)> = Vec::new();
    for entrada in WalkDir::new(raiz)
        .max_depth(6)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entrada.file_type().is_dir() {
            continue;
        }
        let caminho = entrada.path();
        let Ok(rel) = caminho.strip_prefix(raiz) else {
            continue;
        };
        if rel.as_os_str().is_empty() {
            continue;
        }
        let nome = rel
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let sugere = NOMES_TROCA.iter().any(|p| {
            nome.split(|c: char| !c.is_alphanumeric())
                .any(|parte| parte == *p)
        });
        // Conta formatos dos arquivos diretos da pasta (até 20, 4 KiB cada).
        let mut contagem: Vec<(FormatoTroca, usize)> = Vec::new();
        let mut lidos = 0;
        let rd = match std::fs::read_dir(caminho) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for item in rd.flatten() {
            if !item.file_type().map(|t| t.is_file()).unwrap_or(false) {
                continue;
            }
            if lidos >= 20 {
                break;
            }
            lidos += 1;
            let Some(formato) = formato_do_arquivo(&item.path()) else {
                continue;
            };
            if formato == FormatoTroca::Desconhecido {
                continue;
            }
            match contagem.iter_mut().find(|(f, _)| *f == formato) {
                Some((_, c)) => *c += 1,
                None => contagem.push((formato, 1)),
            }
        }
        let (formato, quantidade) = match contagem.iter().max_by_key(|(_, c)| *c) {
            Some((f, c)) => (*f, *c),
            None => (FormatoTroca::Desconhecido, 0),
        };
        if sugere || quantidade >= 3 {
            resultado.push((rel.to_string_lossy().into_owned(), formato, quantidade));
        }
    }
    resultado.sort();
    resultado.truncate(max);
    resultado
}

/// Reconhece pelo começo do arquivo; um arquivo grande cortado ao meio perde a última linha.
fn formato_do_arquivo(caminho: &Path) -> Option<FormatoTroca> {
    const COMECO: u64 = 64 * 1024;
    let arquivo = std::fs::File::open(caminho).ok()?;
    let grande = arquivo.metadata().ok()?.len() > COMECO;
    let mut comeco = Vec::new();
    arquivo.take(COMECO).read_to_end(&mut comeco).ok()?;
    if grande {
        if comeco.trim_ascii_start().starts_with(b"{")
            && comeco.windows(14).any(|j| j == b"\"resourceType\"")
        {
            return Some(FormatoTroca::FhirJson);
        }
        comeco.truncate(comeco.iter().rposition(|b| matches!(b, b'\n' | b'\r'))? + 1);
    }
    Some(reconhecer(&comeco))
}

// Segmentos separados por \r ou \n; no MSH o campo 1 é o próprio `|`.
pub fn mensagens_hl7(conteudo: &str) -> Result<Vec<Vec<Vec<String>>>, String> {
    if conteudo.len() > TETO_BYTES {
        return Err("conteúdo acima de 5 MiB".to_string());
    }
    let mut mensagens: Vec<Vec<Vec<String>>> = Vec::new();
    let mut atual: Vec<Vec<String>> = Vec::new();
    for segmento in conteudo.split(['\r', '\n']) {
        if segmento.is_empty() {
            continue;
        }
        let campos: Vec<String> = if let Some(resto) = segmento.strip_prefix("MSH|") {
            let mut v = vec!["MSH".to_string(), "|".to_string()];
            v.extend(resto.split('|').map(str::to_string));
            v
        } else {
            segmento.split('|').map(str::to_string).collect()
        };
        if campos.first().map(|c| c.as_str()) == Some("MSH") && !atual.is_empty() {
            mensagens.push(std::mem::take(&mut atual));
        }
        atual.push(campos);
    }
    if !atual.is_empty() {
        mensagens.push(atual);
    }
    Ok(mensagens)
}

/// Linhas xDT: 3 dígitos de tamanho, 4 do campo e o valor. O tamanho declarado conta a linha
/// inteira, com os próprios dígitos e o CRLF, em bytes; o texto chega com um caractere por byte.
pub fn campos_xdt(conteudo: &str) -> Result<Vec<(String, String)>, String> {
    if conteudo.len() > TETO_BYTES {
        return Err("conteúdo acima de 5 MiB".to_string());
    }
    let mut resultado = Vec::new();
    for (i, linha) in conteudo.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let n = i + 1;
        let (Some(tamanho), Some(campo), Some(valor)) =
            (linha.get(..3), linha.get(3..7), linha.get(7..))
        else {
            return Err(format!("linha {n} curta demais"));
        };
        if !linha[..7].bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("linha {n} sem tamanho e campo"));
        }
        let real = linha.chars().count() + 2;
        if tamanho.parse() != Ok(real) {
            return Err(format!(
                "linha {n}: tamanho declarado {tamanho}, real {real}"
            ));
        }
        resultado.push((campo.to_string(), valor.to_string()));
    }
    Ok(resultado)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn av(degrau: Degrau, situacao: Situacao, motivo: &str) -> Avaliacao {
        Avaliacao {
            degrau,
            situacao,
            motivo: motivo.to_string(),
        }
    }

    #[test]
    fn escolhe_primeiro_serve() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![
                av(Degrau::ApiOficial, Situacao::NaoServe, "sem api"),
                av(Degrau::ArquivosDeTroca, Situacao::Serve, "pasta de troca"),
                av(Degrau::BancoSoLeitura, Situacao::Serve, "banco"),
            ],
            &[
                Entrada::ApiOficial,
                Entrada::ArquivosDeTroca,
                Entrada::BancoAberto,
            ],
        )
        .unwrap();
        assert_eq!(r.degrau, Some(Degrau::ArquivosDeTroca));
        assert!(r.pendentes.is_empty());
    }

    #[test]
    fn degrau_acima_faltando_da_erro() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![av(Degrau::BancoSoLeitura, Situacao::Serve, "banco")],
            &[Entrada::BancoAberto],
        );
        assert!(r.unwrap_err().contains("ApiOficial"));
    }

    #[test]
    fn nao_sei_vai_para_pendentes_e_motivo_avisa() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![
                av(Degrau::ApiOficial, Situacao::NaoSei, "não conferi"),
                av(Degrau::ArquivosDeTroca, Situacao::Serve, "pasta"),
            ],
            &[Entrada::ArquivosDeTroca],
        )
        .unwrap();
        assert_eq!(r.degrau, Some(Degrau::ArquivosDeTroca));
        assert_eq!(r.pendentes, vec![Degrau::ApiOficial]);
        assert!(r.motivo.contains("ainda não conferido"));
    }

    #[test]
    fn nao_serve_sem_motivo_da_erro() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![av(Degrau::ApiOficial, Situacao::NaoServe, " ")],
            &[],
        );
        assert!(r.is_err());
    }

    #[test]
    fn degrau_repetido_da_erro() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![
                av(Degrau::ApiOficial, Situacao::Serve, "a"),
                av(Degrau::ApiOficial, Situacao::Serve, "b"),
            ],
            &[Entrada::ApiOficial],
        );
        assert!(r.unwrap_err().contains("repetido"));
    }

    #[test]
    fn banco_so_leitura_nao_grava() {
        let r = escolher(
            "pacientes",
            Uso::Gravar,
            vec![
                av(Degrau::ApiOficial, Situacao::NaoServe, "sem api"),
                av(Degrau::ArquivosDeTroca, Situacao::NaoServe, "sem pasta"),
                av(Degrau::BancoSoLeitura, Situacao::Serve, "banco"),
                av(Degrau::AutomacaoDeTela, Situacao::Serve, "tela"),
            ],
            &[Entrada::BancoAberto, Entrada::AutomacaoDeTela],
        )
        .unwrap();
        assert_eq!(r.degrau, Some(Degrau::AutomacaoDeTela));
        let banco = r
            .avaliacoes
            .iter()
            .find(|a| a.degrau == Degrau::BancoSoLeitura)
            .unwrap();
        assert_eq!(banco.situacao, Situacao::NaoServe);
        assert!(banco.motivo.contains("só leitura"));
    }

    #[test]
    fn serve_sem_autorizacao_vira_nao_serve() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![
                av(Degrau::ApiOficial, Situacao::Serve, "api"),
                av(Degrau::ArquivosDeTroca, Situacao::Serve, "pasta"),
            ],
            &[Entrada::ArquivosDeTroca],
        )
        .unwrap();
        assert_eq!(r.degrau, Some(Degrau::ArquivosDeTroca));
        let api = r
            .avaliacoes
            .iter()
            .find(|a| a.degrau == Degrau::ApiOficial)
            .unwrap();
        assert_eq!(api.situacao, Situacao::NaoServe);
    }

    #[test]
    fn banco_com_senha_entregue_autoriza() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![
                av(Degrau::ApiOficial, Situacao::NaoServe, "sem"),
                av(Degrau::ArquivosDeTroca, Situacao::NaoServe, "sem"),
                av(Degrau::BancoSoLeitura, Situacao::Serve, "banco"),
            ],
            &[Entrada::BancoComSenhaEntregue],
        )
        .unwrap();
        assert_eq!(r.degrau, Some(Degrau::BancoSoLeitura));
    }

    #[test]
    fn nenhum_serve_degrau_none() {
        let r = escolher(
            "pacientes",
            Uso::Ler,
            vec![av(Degrau::ApiOficial, Situacao::NaoServe, "sem")],
            &[],
        )
        .unwrap();
        assert_eq!(r.degrau, None);
        assert!(r.texto().contains("nenhum degrau serve"));
    }

    #[test]
    fn reconhece_hl7_com_bom_e_0b() {
        let mut b = vec![0xEF, 0xBB, 0xBF, 0x0B];
        b.extend_from_slice(b"MSH|^~\\&|SIMHOSP|1.0\rMSH|^~\\&|X\r");
        assert_eq!(reconhecer(&b), FormatoTroca::Hl7v2);
    }

    #[test]
    fn reconhece_fhir() {
        assert_eq!(
            reconhecer(br#"{"resourceType":"Patient","id":"1"}"#),
            FormatoTroca::FhirJson
        );
        assert_eq!(
            reconhecer(br#"{"resourceType":42}"#),
            FormatoTroca::Desconhecido
        );
    }

    #[test]
    fn reconhece_xdt() {
        // 3 do tamanho + 4 do campo + 1 do valor + CRLF = 10
        let s = "01080001\r\n01180002ã\r\n";
        let latin1: Vec<u8> = s.chars().map(|c| c as u8).collect();
        assert_eq!(reconhecer(&latin1), FormatoTroca::Xdt);
    }

    #[test]
    fn reconhece_csv_e_xml() {
        assert_eq!(reconhecer(b"a;b;c\n1;2;3\n"), FormatoTroca::Csv);
        assert_eq!(reconhecer(b"a,b,\"x,y\"\n1,2,3\n"), FormatoTroca::Csv);
        assert_eq!(reconhecer(b"a;b\n1;2\n"), FormatoTroca::Desconhecido);
        assert_eq!(
            reconhecer(b"<?xml version=\"1.0\"?><raiz/>"),
            FormatoTroca::XmlOutro
        );
        assert_eq!(reconhecer(b"<raiz/>"), FormatoTroca::XmlOutro);
    }

    #[test]
    fn mensagens_hl7_separa_e_msh_campo1_e_barra() {
        let m =
            mensagens_hl7("MSH|^~\\&|SIMHOSP|1.0\rPID|1||123\rMSH|^~\\&|X\rPID|2||456\n").unwrap();
        assert!(mensagens_hl7(&"x".repeat(TETO_BYTES + 1)).is_err());
        assert_eq!(m.len(), 2);
        assert_eq!(m[0][0][0], "MSH");
        assert_eq!(m[0][0][1], "|");
        assert_eq!(m[0][0][2], "^~\\&");
        assert_eq!(m[1][1][0], "PID");
    }

    #[test]
    fn campos_xdt_conferindo_tamanho() {
        let ok = campos_xdt("01080001\r\n01180002ã\r\n").unwrap();
        assert_eq!(
            ok,
            vec![
                ("8000".to_string(), "1".to_string()),
                ("8000".to_string(), "2ã".to_string())
            ]
        );
        assert!(campos_xdt("00880001\r\n").is_err());
    }

    #[test]
    fn pastas_de_troca_por_nome_e_por_formato() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        std::fs::create_dir_all(dir.join("import")).unwrap();
        std::fs::create_dir_all(dir.join("dados")).unwrap();
        for i in 0..3 {
            let mut f = std::fs::File::create(dir.join(format!("dados/{i}.hl7"))).unwrap();
            f.write_all(b"MSH|^~\\&|X\r").unwrap();
        }
        let mut f = std::fs::File::create(dir.join("import/1.txt")).unwrap();
        f.write_all(b"a;b;c\n1;2;3\n").unwrap();
        let r = pastas_de_troca(dir, 10);
        assert!(r.iter().any(|(p, _, _)| p == "import"));
        assert!(r
            .iter()
            .any(|(p, f, q)| p == "dados" && *f == FormatoTroca::Hl7v2 && *q == 3));
    }
}
