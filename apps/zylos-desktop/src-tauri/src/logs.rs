//! Logs em arquivo do desktop e do gateway embutido (19.E4) e o mascaramento usado ao
//! mostrar ou exportar esses logs (19.E3).
//!
//! Um arquivo por dia (`desktop-2026-11-30.log`, `gateway-2026-11-30.log`), na pasta de logs
//! dos dados do app. Passou de 10 MB no mesmo dia, abre `...-2026-11-30.1.log`, `.2.log` e
//! assim por diante. Arquivos com mais de 7 dias são apagados na partida e na virada do dia.
//! As datas são UTC (o nome do arquivo não muda com fuso nem horário de verão).

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tamanho de cada arquivo antes de abrir a parte seguinte.
pub const TAMANHO_MAXIMO: u64 = 10 * 1024 * 1024;
/// Dias guardados.
pub const DIAS_GUARDADOS: i64 = 7;

/// Dia civil (UTC) de um instante em dias desde 1970-01-01.
fn civil(dias: i64) -> (i64, u32, u32) {
    // Algoritmo de Howard Hinnant (days_from_civil ao contrário).
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Dias desde 1970-01-01 de uma data civil.
fn dias_de(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn hoje() -> i64 {
    let s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (s / 86_400) as i64
}

fn texto_da_data(dias: i64) -> String {
    let (y, m, d) = civil(dias);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Lê `prefixo-AAAA-MM-DD[.N].log` e devolve (dia, parte).
fn data_do_nome(nome: &str, prefixo: &str) -> Option<(i64, u32)> {
    let resto = nome.strip_prefix(prefixo)?.strip_prefix('-')?;
    let resto = resto.strip_suffix(".log")?;
    let (data, parte) = match resto.split_once('.') {
        Some((d, p)) => (d, p.parse().ok()?),
        None => (resto, 0),
    };
    let mut it = data.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: u32 = it.next()?.parse().ok()?;
    let d: u32 = it.next()?.parse().ok()?;
    if it.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((dias_de(y, m, d), parte))
}

fn nome_do_arquivo(prefixo: &str, dia: i64, parte: u32) -> String {
    if parte == 0 {
        format!("{prefixo}-{}.log", texto_da_data(dia))
    } else {
        format!("{prefixo}-{}.{parte}.log", texto_da_data(dia))
    }
}

/// Arquivos do prefixo, do mais antigo para o mais novo.
pub fn arquivos(pasta: &Path, prefixo: &str) -> Vec<PathBuf> {
    let mut v: Vec<(i64, u32, PathBuf)> = std::fs::read_dir(pasta)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let nome = e.file_name().to_string_lossy().into_owned();
            data_do_nome(&nome, prefixo).map(|(d, p)| (d, p, e.path()))
        })
        .collect();
    v.sort();
    v.into_iter().map(|(_, _, p)| p).collect()
}

/// Apaga os arquivos do prefixo com mais de [`DIAS_GUARDADOS`] dias.
pub fn limpar(pasta: &Path, prefixo: &str, hoje: i64) {
    for p in arquivos(pasta, prefixo) {
        let nome = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Some((dia, _)) = data_do_nome(&nome, prefixo) {
            if hoje - dia >= DIAS_GUARDADOS {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

struct Aberto {
    dia: i64,
    parte: u32,
    tamanho: u64,
    arquivo: File,
}

/// Escritor de log diário com rotação por tamanho. Seguro entre threads.
pub struct ArquivoDiario {
    pasta: PathBuf,
    prefixo: String,
    maximo: u64,
    aberto: Mutex<Option<Aberto>>,
    relogio: fn() -> i64,
}

impl ArquivoDiario {
    pub fn novo(pasta: PathBuf, prefixo: &str) -> Arc<Self> {
        Self::com(pasta, prefixo, TAMANHO_MAXIMO, hoje)
    }

    fn com(pasta: PathBuf, prefixo: &str, maximo: u64, relogio: fn() -> i64) -> Arc<Self> {
        let _ = std::fs::create_dir_all(&pasta);
        limpar(&pasta, prefixo, relogio());
        Arc::new(Self {
            pasta,
            prefixo: prefixo.to_string(),
            maximo,
            aberto: Mutex::new(None),
            relogio,
        })
    }

    /// Abre o arquivo do dia na última parte que ainda cabe.
    fn abrir(&self, dia: i64) -> Option<Aberto> {
        let _ = std::fs::create_dir_all(&self.pasta);
        let mut parte = 0;
        loop {
            let caminho = self.pasta.join(nome_do_arquivo(&self.prefixo, dia, parte));
            let tamanho = std::fs::metadata(&caminho).map(|m| m.len()).unwrap_or(0);
            if tamanho < self.maximo || parte > 10_000 {
                let arquivo = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&caminho)
                    .ok()?;
                return Some(Aberto {
                    dia,
                    parte,
                    tamanho,
                    arquivo,
                });
            }
            parte += 1;
        }
    }

    /// Grava bytes (uma ou mais linhas inteiras).
    pub fn gravar(&self, bytes: &[u8]) {
        let dia = (self.relogio)();
        let mut g = self.aberto.lock().unwrap_or_else(|e| e.into_inner());
        let trocar = match g.as_ref() {
            None => true,
            Some(a) => a.dia != dia || a.tamanho >= self.maximo,
        };
        if trocar {
            let virou_o_dia = g.as_ref().is_some_and(|a| a.dia != dia);
            let proxima = match g.take() {
                Some(a) if a.dia == dia => {
                    // Mesma data, arquivo cheio: próxima parte.
                    let caminho = self
                        .pasta
                        .join(nome_do_arquivo(&self.prefixo, dia, a.parte + 1));
                    OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(caminho)
                        .ok()
                        .map(|arquivo| Aberto {
                            dia,
                            parte: a.parte + 1,
                            tamanho: 0,
                            arquivo,
                        })
                }
                _ => self.abrir(dia),
            };
            if virou_o_dia {
                limpar(&self.pasta, &self.prefixo, dia);
            }
            *g = proxima;
        }
        if let Some(a) = g.as_mut() {
            if a.arquivo.write_all(bytes).is_ok() {
                a.tamanho += bytes.len() as u64;
            }
        }
    }

    /// Grava uma linha (acrescenta a quebra).
    pub fn linha(&self, texto: &str) {
        let mut b = Vec::with_capacity(texto.len() + 1);
        b.extend_from_slice(texto.as_bytes());
        b.push(b'\n');
        self.gravar(&b);
    }
}

/// Escritor para o `tracing_subscriber` (cada evento vira uma chamada de `write`).
#[derive(Clone)]
pub struct Escritor(pub Arc<ArquivoDiario>);

impl Write for Escritor {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.gravar(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Escritor {
    type Writer = Escritor;
    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Últimas `n` linhas do prefixo, juntando os arquivos do mais novo para trás.
pub fn ultimas_linhas(pasta: &Path, prefixo: &str, n: usize) -> Vec<String> {
    let mut saida: Vec<String> = Vec::new();
    for p in arquivos(pasta, prefixo).into_iter().rev() {
        let Ok(bytes) = std::fs::read(&p) else {
            continue;
        };
        let texto = String::from_utf8_lossy(&bytes);
        let mut deste: Vec<String> = texto.lines().map(str::to_string).collect();
        let falta = n.saturating_sub(saida.len());
        if deste.len() > falta {
            deste.drain(..deste.len() - falta);
        }
        deste.append(&mut saida);
        saida = deste;
        if saida.len() >= n {
            break;
        }
    }
    saida
}

/// Tira das linhas o que não pode sair do computador: os segredos conhecidos (chaves do
/// cofre, token do processo, token do remoto) trocados por `••••`, e tudo o que o detector
/// do F14 (`zylos-egress`) reconhece como chave, token, senha, e-mail, telefone, CPF, cartão.
/// Códigos de escape de cor do terminal também saem.
pub fn mascarar(texto: &str, conhecidos: &[String]) -> String {
    let mut t = tirar_cores(texto);
    // Busca no texto original e une os intervalos: um segredo que é prefixo de outro
    // não deixa a cauda do mais longo em claro, e ocorrências sobrepostas viram uma.
    let mut intervalos: Vec<(usize, usize)> = Vec::new();
    for s in conhecidos {
        let s = s.trim();
        if s.len() < 8 {
            continue;
        }
        let mut pos = 0;
        while let Some(achado) = t[pos..].find(s) {
            let inicio = pos + achado;
            intervalos.push((inicio, inicio + s.len()));
            // Só um caractere adiante, para achar também a ocorrência que se sobrepõe.
            pos = inicio + s.chars().next().map_or(1, char::len_utf8);
        }
    }
    for (i, f) in unir_intervalos(intervalos).into_iter().rev() {
        t.replace_range(i..f, "••••");
    }
    t = mascarar_hex_longo(&t);
    let achados = zylos_egress::EgressChecker::new().check(&t).findings;
    let mut trechos: Vec<(usize, usize, String)> = achados
        .into_iter()
        .filter(|f| serve_para_log(&t, f))
        .map(|f| (f.start, f.end, f.redacted_text))
        .collect();
    // Do fim para o começo, unindo sobreposições: fica o texto do primeiro e o fim
    // estende até o último, para a cauda do segundo não ficar em claro.
    trechos.sort_by_key(|(i, f, _)| (*i, std::cmp::Reverse(*f)));
    let mut escolhidos: Vec<(usize, usize, String)> = Vec::new();
    for (i, f, r) in trechos {
        if !t.is_char_boundary(i) || !t.is_char_boundary(f) {
            continue;
        }
        if let Some(ultimo) = escolhidos.last_mut() {
            if i < ultimo.1 {
                ultimo.1 = ultimo.1.max(f);
                continue;
            }
        }
        escolhidos.push((i, f, r));
    }
    for (i, f, r) in escolhidos.into_iter().rev() {
        t.replace_range(i..f, &r);
    }
    t
}

/// Une intervalos sobrepostos ou adjacentes, em ordem de início. Intervalos fora de
/// ordem ou repetidos também se juntam; o resultado é crescente e sem sobreposição.
fn unir_intervalos(mut intervalos: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    intervalos.sort_unstable();
    let mut unidos: Vec<(usize, usize)> = Vec::with_capacity(intervalos.len());
    for (i, f) in intervalos {
        if let Some(ultimo) = unidos.last_mut() {
            if i <= ultimo.1 {
                ultimo.1 = ultimo.1.max(f);
                continue;
            }
        }
        unidos.push((i, f));
    }
    unidos
}

/// Nem tudo o que o F14 acha é segredo num log. Palavras de saúde ("diagnóstico") e IPs
/// (`127.0.0.1`) são o assunto do próprio log; e um "telefone" grudado num nome de arquivo
/// ou num identificador (`zylos-diagnostico-1796013974.zip`) é um horário, não um número
/// de alguém. Sem este filtro o caminho do diagnóstico saía ilegível.
fn serve_para_log(t: &str, f: &zylos_egress::SensitiveFinding) -> bool {
    match f.category.as_str() {
        "health_data" | "ip_address" => false,
        "phone" => {
            let antes = t[..f.start].chars().next_back();
            let mut depois = t[f.end..].chars();
            let (d1, d2) = (depois.next(), depois.next());
            let grudado_antes =
                antes.is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '/'));
            let grudado_depois = d1.is_some_and(|c| c.is_alphanumeric() || c == '_')
                || (d1 == Some('.') && d2.is_some_and(char::is_alphanumeric));
            !(grudado_antes || grudado_depois)
        }
        _ => true,
    }
}

/// Sequências de 40 ou mais dígitos hexadecimais viram `••••`: tokens de processo de partidas
/// anteriores (que o app já não conhece) e outros segredos em hex.
fn mascarar_hex_longo(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut corrida = String::new();
    let despejar = |corrida: &mut String, out: &mut String| {
        if corrida.len() >= 40 {
            out.push_str("••••");
        } else {
            out.push_str(corrida);
        }
        corrida.clear();
    };
    for c in s.chars() {
        if c.is_ascii_hexdigit() {
            corrida.push(c);
        } else {
            despejar(&mut corrida, &mut out);
            out.push(c);
        }
    }
    despejar(&mut corrida, &mut out);
    out
}

/// Mascara só os textos de um JSON (números e a estrutura ficam como estão).
pub fn mascarar_json(v: &mut serde_json::Value, conhecidos: &[String]) {
    match v {
        serde_json::Value::String(s) => *s = mascarar(s, conhecidos),
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| mascarar_json(x, conhecidos)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|x| mascarar_json(x, conhecidos)),
        _ => {}
    }
}

fn tirar_cores(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\u{1b}' && it.peek() == Some(&'[') {
            it.next();
            for c in it.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datas_vao_e_voltam() {
        assert_eq!(texto_da_data(0), "1970-01-01");
        let d = dias_de(2026, 11, 30);
        assert_eq!(texto_da_data(d), "2026-11-30");
        assert_eq!(texto_da_data(dias_de(2028, 2, 29)), "2028-02-29");
        assert_eq!(
            data_do_nome("gateway-2026-11-30.3.log", "gateway"),
            Some((d, 3))
        );
        assert_eq!(data_do_nome("gateway-2026-11-30.log", "desktop"), None);
        assert_eq!(data_do_nome("gateway-2026-13-30.log", "gateway"), None);
        assert_eq!(data_do_nome("gateway.log", "gateway"), None);
    }

    #[test]
    fn roda_por_tamanho_e_por_dia_e_apaga_o_velho() {
        use std::sync::atomic::{AtomicI64, Ordering};
        static DIA: AtomicI64 = AtomicI64::new(0);
        fn relogio() -> i64 {
            DIA.load(Ordering::SeqCst)
        }
        let dir = tempfile::tempdir().unwrap();
        let base = dias_de(2026, 11, 1);
        // Um arquivo de 8 dias atrás e um de 6: só o primeiro some.
        std::fs::write(dir.path().join(nome_do_arquivo("d", base - 8, 0)), "velho").unwrap();
        std::fs::write(
            dir.path().join(nome_do_arquivo("d", base - 6, 0)),
            "recente",
        )
        .unwrap();
        DIA.store(base, Ordering::SeqCst);
        let a = ArquivoDiario::com(dir.path().to_path_buf(), "d", 20, relogio);
        assert!(!dir.path().join(nome_do_arquivo("d", base - 8, 0)).exists());
        assert!(dir.path().join(nome_do_arquivo("d", base - 6, 0)).exists());

        a.linha("linha um (16 b)"); // 16 bytes
        a.linha("linha dois"); // passa de 20: fica no mesmo arquivo
        a.linha("linha tres"); // arquivo cheio: abre a parte .1
        assert!(dir.path().join(nome_do_arquivo("d", base, 1)).exists());

        // Vira o dia: arquivo novo e limpeza (o de base-6 agora tem 7 dias).
        DIA.store(base + 1, Ordering::SeqCst);
        a.linha("amanha");
        assert!(dir.path().join(nome_do_arquivo("d", base + 1, 0)).exists());
        assert!(!dir.path().join(nome_do_arquivo("d", base - 6, 0)).exists());

        let ult = ultimas_linhas(dir.path(), "d", 3);
        assert_eq!(ult, vec!["linha dois", "linha tres", "amanha"]);
        assert_eq!(ultimas_linhas(dir.path(), "d", 100).len(), 4);
    }

    #[test]
    fn mascara_segredos_conhecidos_e_os_que_o_detector_ve() {
        let chave = "chave-do-cofre-123456";
        let linha = format!(
            "\u{1b}[32mINFO\u{1b}[0m usando {chave}; OPENAI sk-{} e api_key=abcdef0123456789abcd para joao@exemplo.com",
            "a".repeat(40)
        );
        let m = mascarar(&linha, &[chave.to_string(), "curta".into()]);
        assert!(!m.contains(chave), "{m}");
        assert!(!m.contains("sk-aaaa"), "{m}");
        assert!(!m.contains("abcdef0123456789abcd"), "{m}");
        assert!(!m.contains("joao@exemplo.com"), "{m}");
        assert!(!m.contains('\u{1b}'), "{m}");
        assert!(m.starts_with("INFO usando ••••"), "{m}");

        let velho = format!("token antigo {} fim", "ab12".repeat(16));
        assert_eq!(mascarar(&velho, &[]), "token antigo •••• fim");
        assert_eq!(mascarar("sha curto deadbeef", &[]), "sha curto deadbeef");
    }

    #[test]
    fn prefixo_antes_do_mais_longo_nao_deixa_cauda() {
        let curto = "abcdefgh";
        let longo = "abcdefghXYZ123";
        let m = mascarar("token abcdefghXYZ123 fim", &[curto.into(), longo.into()]);
        assert_eq!(m, "token •••• fim");
    }

    #[test]
    fn mais_longo_antes_do_prefixo_nao_deixa_cauda() {
        let curto = "abcdefgh";
        let longo = "abcdefghXYZ123";
        let m = mascarar("token abcdefghXYZ123 fim", &[longo.into(), curto.into()]);
        assert_eq!(m, "token •••• fim");
    }

    #[test]
    fn segredo_com_acento_repetido_nao_quebra() {
        assert_eq!(mascarar("ééééééééé", &["éééé".into()]), "••••");
    }

    #[test]
    fn dois_segredos_sobrepostos_no_texto() {
        let m = mascarar(
            "token abcdefghXYZ123 fim",
            &["cdefghXYZ123".into(), "abcdefgh".into()],
        );
        assert_eq!(m, "token •••• fim");
    }

    #[test]
    fn caminho_do_diagnostico_continua_legivel() {
        let caminho = "gravado em /tmp/dados/diagnosticos/zylos-diagnostico-1796013974.zip";
        assert_eq!(mascarar(caminho, &[]), caminho);
        assert_eq!(
            mascarar("ouvindo em 127.0.0.1:3917", &[]),
            "ouvindo em 127.0.0.1:3917"
        );
        let fone = mascarar("ligue para (11) 98765-4321 amanhã", &[]);
        assert!(!fone.contains("98765-4321"), "{fone}");
    }

    proptest::proptest! {
        #[test]
        fn segredos_nunca_aparecem_na_saida(
            segredos in proptest::collection::vec("[a-zA-Z0-9]{8,30}", 1..=3),
            volta in "[a-z ]{0,40}",
        ) {
            let texto = format!("{volta} {} {volta}", segredos.join(""));
            let saida = mascarar(&texto, &segredos);
            for s in &segredos {
                proptest::prop_assert!(volta.contains(s) || !saida.contains(s), "{s} em {saida}");
            }
        }

        #[test]
        fn texto_sem_segredo_sai_igual(texto in "[a-z ]{0,40}") {
            proptest::prop_assert_eq!(mascarar(&texto, &[]), texto);
        }
    }

    #[test]
    fn json_mascarado_continua_json() {
        let mut v = serde_json::json!({
            "pronto_desde": 1_796_013_881u64,
            "nota": "fale com ana@exemplo.com",
            "lista": ["ok", "password=abcdefghijklmnop1234"],
        });
        mascarar_json(&mut v, &[]);
        assert_eq!(v["pronto_desde"], 1_796_013_881u64);
        assert!(!v["nota"].as_str().unwrap().contains("ana@"));
        assert!(!v["lista"][1]
            .as_str()
            .unwrap()
            .contains("abcdefghijklmnop1234"));
    }
}
