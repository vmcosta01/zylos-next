#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{
    fs, io,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

#[derive(Debug)]
pub enum ErroEscrita {
    Io(io::Error),
    Preso { caminho: PathBuf },
    OriginalEm { bak: PathBuf, causa: String },
    Jsonc(String),
}

impl std::fmt::Display for ErroEscrita {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroEscrita::Io(e) => write!(f, "erro de I/O: {}", e),
            ErroEscrita::Preso { caminho } => write!(
                f,
                "o arquivo {} está aberto em outro programa; feche-o (editor, antivírus) e tente de novo",
                caminho.display()
            ),
            ErroEscrita::OriginalEm { bak, causa } => write!(
                f,
                "falha ao restaurar o original: {}; o arquivo original está em {}",
                causa,
                bak.display()
            ),
            ErroEscrita::Jsonc(msg) => write!(f, "erro no JSONC: {}", msg),
        }
    }
}

impl std::error::Error for ErroEscrita {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroEscrita::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ErroEscrita {
    fn from(e: io::Error) -> Self {
        ErroEscrita::Io(e)
    }
}

pub fn gravar_atomico(caminho: &Path, conteudo: &[u8], tentativas: u32) -> Result<(), ErroEscrita> {
    gravar_atomico_com(
        caminho,
        conteudo,
        tentativas.max(1),
        &mut |de, para| fs::rename(de, para),
        &mut |duracao| thread::sleep(duracao),
    )
}

fn gravar_atomico_com(
    caminho: &Path,
    conteudo: &[u8],
    tentativas: u32,
    renomear: &mut dyn FnMut(&Path, &Path) -> io::Result<()>,
    esperar: &mut dyn FnMut(Duration),
) -> Result<(), ErroEscrita> {
    let nome = caminho
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ErroEscrita::Jsonc("caminho inválido".to_string()))?;
    let mut n = 0u64;
    loop {
        n += 1;
        let tmp_nome = format!(".{}.zylos-{}.tmp", nome, uuid::Uuid::new_v4().simple());
        let tmp_caminho = caminho.with_file_name(&tmp_nome);
        match gravar_e_tentar_rename(
            &tmp_caminho,
            caminho,
            conteudo,
            tentativas,
            renomear,
            esperar,
        ) {
            Ok(()) => {
                // F72.1: sem sincronizar a pasta, uma queda de energia pode desfazer a troca de
                // nome. O arquivo novo já está no lugar, então falhar aqui é só aviso.
                if let Err(e) = zylos_egress::jsonl::sincronizar_pasta(caminho) {
                    tracing::warn!(erro = %e, "não sincronizei a pasta depois de gravar");
                }
                return Ok(());
            }
            Err(ErroEscrita::Preso { .. }) => {
                let _ = fs::remove_file(&tmp_caminho);
                return Err(ErroEscrita::Preso {
                    caminho: caminho.to_path_buf(),
                });
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp_caminho);
                if n >= 3 {
                    return Err(e);
                }
            }
        }
    }
}

fn gravar_temporario(tmp_caminho: &Path, caminho: &Path, conteudo: &[u8]) -> io::Result<()> {
    let original = fs::metadata(caminho).ok();
    let mut opcoes = fs::OpenOptions::new();
    opcoes.write(true).create_new(true);
    #[cfg(unix)]
    if original.is_some() {
        opcoes.mode(0o600);
    }
    let mut arquivo = opcoes.open(tmp_caminho)?;
    std::io::Write::write_all(&mut arquivo, conteudo)?;
    // O arquivo novo herda as permissões do que substitui (um script continua executável).
    if let Some(m) = original {
        arquivo.set_permissions(m.permissions())?;
    }
    arquivo.sync_all()
}

/// Arquivo preso por outro programa: acesso negado e, no Windows, violação de
/// compartilhamento (32) ou de trava (33), que o Rust não traduz para `PermissionDenied`.
fn preso(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::PermissionDenied
        || (cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33)))
}

fn gravar_e_tentar_rename(
    tmp_caminho: &Path,
    caminho: &Path,
    conteudo: &[u8],
    tentativas: u32,
    renomear: &mut dyn FnMut(&Path, &Path) -> io::Result<()>,
    esperar: &mut dyn FnMut(Duration),
) -> Result<(), ErroEscrita> {
    let mut espera_ms = 50u64;
    // F65.1: o antivírus ou o indexador também prendem o temporário recém-criado.
    for tentativa in 0..tentativas {
        match gravar_temporario(tmp_caminho, caminho, conteudo) {
            Ok(()) => break,
            Err(e) if preso(&e) && tentativa + 1 < tentativas => {
                esperar(Duration::from_millis(espera_ms));
                espera_ms = (espera_ms * 2).min(1000);
            }
            Err(e) if preso(&e) => {
                return Err(ErroEscrita::Preso {
                    caminho: caminho.to_path_buf(),
                })
            }
            Err(e) => return Err(ErroEscrita::Io(e)),
        }
    }

    let mut espera_ms = 50u64;
    for tentativa in 0..tentativas {
        match renomear(tmp_caminho, caminho) {
            Ok(()) => return Ok(()),
            Err(e) if preso(&e) => {
                if tentativa + 1 >= tentativas {
                    return Err(ErroEscrita::Preso {
                        caminho: caminho.to_path_buf(),
                    });
                }
                esperar(Duration::from_millis(espera_ms));
                espera_ms = (espera_ms * 2).min(1000);
            }
            Err(e) => return Err(ErroEscrita::Io(e)),
        }
    }
    Err(ErroEscrita::Preso {
        caminho: caminho.to_path_buf(),
    })
}

pub fn editar(
    caminho: &Path,
    carimbo: &str,
    mudar: impl FnOnce(&str) -> Result<String, ErroEscrita>,
    conferir: impl Fn(&str) -> Result<(), ErroEscrita>,
) -> Result<Option<PathBuf>, ErroEscrita> {
    let (original_texto, tinha_bom, usava_crlf, existia) = ler_original(caminho)?;

    let bak_caminho = if existia {
        let bak_nome = format!(
            "{}.zylos-{}.bak",
            caminho
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("arquivo"),
            carimbo
        );
        let bak_path = caminho.with_file_name(bak_nome);
        fs::copy(caminho, &bak_path)?;
        Some(bak_path)
    } else {
        None
    };

    let mut novo_texto = mudar(&original_texto)?;

    if tinha_bom {
        novo_texto = format!("\u{FEFF}{}", novo_texto);
    }

    if usava_crlf {
        novo_texto = novo_texto.replace("\n", "\r\n");
    }

    match gravar_atomico(caminho, novo_texto.as_bytes(), 5) {
        Ok(()) => {}
        Err(e) => {
            return restaurar_ou_erro(caminho, bak_caminho, e);
        }
    }

    let relido = fs::read_to_string(caminho).map_err(ErroEscrita::Io)?;
    if relido != novo_texto {
        return restaurar_ou_erro(
            caminho,
            bak_caminho,
            ErroEscrita::Jsonc("conteúdo gravado não confere".to_string()),
        );
    }

    let texto_para_conferir = if tinha_bom && relido.starts_with('\u{FEFF}') {
        &relido[3..]
    } else {
        &relido
    };

    if let Err(e) = conferir(texto_para_conferir) {
        return restaurar_ou_erro(caminho, bak_caminho, e);
    }

    Ok(bak_caminho)
}

fn ler_original(caminho: &Path) -> Result<(String, bool, bool, bool), ErroEscrita> {
    let conteudo = match fs::read(caminho) {
        Ok(c) => c,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok((String::new(), false, false, false));
        }
        Err(e) => return Err(e.into()),
    };

    let texto = String::from_utf8_lossy(&conteudo).into_owned();
    let tinha_bom = texto.starts_with('\u{FEFF}');
    let texto_sem_bom = if tinha_bom { &texto[3..] } else { &texto };

    let lf_count = texto_sem_bom.matches('\n').count();
    let crlf_count = texto_sem_bom.matches("\r\n").count();
    let usava_crlf = crlf_count > lf_count / 2;

    let texto_normalizado = if usava_crlf {
        texto_sem_bom.replace("\r\n", "\n")
    } else {
        texto_sem_bom.to_string()
    };

    Ok((texto_normalizado, tinha_bom, usava_crlf, true))
}

fn restaurar_ou_erro(
    caminho: &Path,
    bak_caminho: Option<PathBuf>,
    causa: ErroEscrita,
) -> Result<Option<PathBuf>, ErroEscrita> {
    let bak = match bak_caminho {
        Some(b) => b,
        None => return Err(causa),
    };

    let original = match fs::read(&bak) {
        Ok(c) => c,
        Err(e) => {
            return Err(ErroEscrita::OriginalEm {
                bak,
                causa: format!("não consegui ler o backup: {}", e),
            });
        }
    };

    match gravar_atomico(caminho, &original, 5) {
        Ok(()) => Err(causa),
        Err(e) => Err(ErroEscrita::OriginalEm {
            bak,
            causa: format!("não consegui restaurar: {}", e),
        }),
    }
}

struct Parser<'a> {
    texto: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn novo(texto: &'a str) -> Self {
        Parser { texto, pos: 0 }
    }

    fn pular_espacos(&mut self) {
        while self.pos < self.texto.len() {
            let c = self.texto.as_bytes()[self.pos];
            if c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                self.pos += 1;
            } else if self.texto[self.pos..].starts_with("//") {
                self.pular_comentario_linha();
            } else if self.texto[self.pos..].starts_with("/*") {
                self.pular_comentario_bloco();
            } else {
                break;
            }
        }
    }

    fn pular_comentario_linha(&mut self) {
        while self.pos < self.texto.len() && self.texto.as_bytes()[self.pos] != b'\n' {
            self.pos += 1;
        }
        if self.pos < self.texto.len() {
            self.pos += 1;
        }
    }

    fn pular_comentario_bloco(&mut self) {
        self.pos += 2;
        while self.pos + 1 < self.texto.len() {
            if &self.texto.as_bytes()[self.pos..self.pos + 2] == b"*/" {
                self.pos += 2;
                return;
            }
            self.pos += 1;
        }
        self.pos = self.texto.len();
    }

    fn pular_string(&mut self) -> Result<(), ErroEscrita> {
        self.pos += 1;
        while self.pos < self.texto.len() {
            let c = self.texto.as_bytes()[self.pos];
            if c == b'"' {
                self.pos += 1;
                return Ok(());
            }
            if c == b'\\' {
                self.pos += 2;
            } else {
                self.pos += 1;
            }
        }
        Err(ErroEscrita::Jsonc("string não terminada".to_string()))
    }

    fn pular_valor(&mut self) -> Result<(usize, usize), ErroEscrita> {
        self.pular_espacos();
        let inicio = self.pos;

        if self.pos >= self.texto.len() {
            return Err(ErroEscrita::Jsonc("fim inesperado".to_string()));
        }

        let c = self.texto.as_bytes()[self.pos];

        if c == b'"' {
            self.pular_string()?;
            return Ok((inicio, self.pos));
        }

        if c == b'{' {
            self.pular_objeto()?;
            return Ok((inicio, self.pos));
        }

        if c == b'[' {
            self.pular_array()?;
            return Ok((inicio, self.pos));
        }

        if c == b't' || c == b'f' || c == b'n' || c == b'-' || c.is_ascii_digit() {
            while self.pos < self.texto.len() {
                let c = self.texto.as_bytes()[self.pos];
                if c == b','
                    || c == b'}'
                    || c == b']'
                    || c == b' '
                    || c == b'\t'
                    || c == b'\n'
                    || c == b'\r'
                {
                    break;
                }
                self.pos += 1;
            }
            return Ok((inicio, self.pos));
        }

        Err(ErroEscrita::Jsonc(format!(
            "caractere inesperado: {}",
            c as char
        )))
    }

    fn pular_objeto(&mut self) -> Result<(), ErroEscrita> {
        self.pos += 1;
        loop {
            self.pular_espacos();
            if self.pos >= self.texto.len() {
                return Err(ErroEscrita::Jsonc("objeto não terminado".to_string()));
            }

            if self.texto.as_bytes()[self.pos] == b'}' {
                self.pos += 1;
                return Ok(());
            }

            if self.texto.as_bytes()[self.pos] == b',' {
                self.pos += 1;
                self.pular_espacos();
                if self.pos < self.texto.len() && self.texto.as_bytes()[self.pos] == b'}' {
                    self.pos += 1;
                    return Ok(());
                }
            }

            if self.texto.as_bytes()[self.pos] != b'"' {
                return Err(ErroEscrita::Jsonc("esperava chave".to_string()));
            }

            self.pular_string()?;

            self.pular_espacos();
            if self.pos >= self.texto.len() || self.texto.as_bytes()[self.pos] != b':' {
                return Err(ErroEscrita::Jsonc("esperava ':'".to_string()));
            }
            self.pos += 1;

            self.pular_valor()?;
        }
    }

    fn pular_array(&mut self) -> Result<(), ErroEscrita> {
        self.pos += 1;
        loop {
            self.pular_espacos();
            if self.pos >= self.texto.len() {
                return Err(ErroEscrita::Jsonc("array não terminado".to_string()));
            }

            if self.texto.as_bytes()[self.pos] == b']' {
                self.pos += 1;
                return Ok(());
            }

            if self.texto.as_bytes()[self.pos] == b',' {
                self.pos += 1;
                self.pular_espacos();
                if self.pos < self.texto.len() && self.texto.as_bytes()[self.pos] == b']' {
                    self.pos += 1;
                    return Ok(());
                }
            }

            self.pular_valor()?;
        }
    }
}

/// Põe `valor` no caminho `chaves` de um texto JSONC, mexendo só no trecho
/// do valor (ou na linha nova da chave): comentários, vírgulas finais e o
/// resto do arquivo ficam como estavam. Chaves intermediárias que faltam
/// viram objetos.
pub fn jsonc_por(
    texto: &str,
    chaves: &[&str],
    valor: &serde_json::Value,
) -> Result<String, ErroEscrita> {
    if chaves.is_empty() {
        return Err(ErroEscrita::Jsonc("caminho vazio".to_string()));
    }
    let base = if texto.trim().is_empty() {
        "{}\n"
    } else {
        texto
    };
    let mut parser = Parser::novo(base);
    parser.pular_espacos();
    let resultado = por_no_objeto(base, parser.pos, chaves, valor)?;
    jsonc_valido(&resultado)?;
    Ok(resultado)
}

/// Um membro `"chave": valor` de um objeto, com as posições no texto.
struct Membro {
    chave: String,
    chave_inicio: usize,
    valor_inicio: usize,
    valor_fim: usize,
}

/// Lê os membros do objeto que abre em `inicio`. Devolve os membros, a
/// posição logo depois da vírgula final (se o último membro tiver uma) e a
/// posição do `}`.
fn membros(texto: &str, inicio: usize) -> Result<(Vec<Membro>, Option<usize>, usize), ErroEscrita> {
    let bytes = texto.as_bytes();
    if bytes.get(inicio) != Some(&b'{') {
        return Err(ErroEscrita::Jsonc("esperava objeto".to_string()));
    }
    let mut parser = Parser::novo(texto);
    parser.pos = inicio + 1;
    let mut lista = Vec::new();
    let mut virgula_final = None;
    loop {
        parser.pular_espacos();
        match bytes.get(parser.pos) {
            None => return Err(ErroEscrita::Jsonc("objeto não terminado".to_string())),
            Some(b'}') => return Ok((lista, virgula_final, parser.pos)),
            Some(b'"') => {}
            Some(_) => return Err(ErroEscrita::Jsonc("esperava chave".to_string())),
        }
        let chave_inicio = parser.pos;
        parser.pular_string()?;
        let chave: String = serde_json::from_str(&texto[chave_inicio..parser.pos])
            .map_err(|e| ErroEscrita::Jsonc(format!("chave inválida: {e}")))?;
        parser.pular_espacos();
        if bytes.get(parser.pos) != Some(&b':') {
            return Err(ErroEscrita::Jsonc("esperava ':'".to_string()));
        }
        parser.pos += 1;
        let (valor_inicio, valor_fim) = parser.pular_valor()?;
        lista.push(Membro {
            chave,
            chave_inicio,
            valor_inicio,
            valor_fim,
        });
        parser.pular_espacos();
        virgula_final = None;
        match bytes.get(parser.pos) {
            Some(b',') => {
                parser.pos += 1;
                virgula_final = Some(parser.pos);
            }
            Some(b'}') => {}
            _ => return Err(ErroEscrita::Jsonc("esperava ',' ou '}'".to_string())),
        }
    }
}

fn por_no_objeto(
    texto: &str,
    inicio: usize,
    chaves: &[&str],
    valor: &serde_json::Value,
) -> Result<String, ErroEscrita> {
    let (lista, virgula_final, fim) = membros(texto, inicio)?;
    let (chave, resto) = (chaves[0], &chaves[1..]);

    if let Some(m) = lista.iter().find(|m| m.chave == chave) {
        if !resto.is_empty() {
            if texto.as_bytes()[m.valor_inicio] != b'{' {
                return Err(ErroEscrita::Jsonc(format!("\"{chave}\" não é um objeto")));
            }
            return por_no_objeto(texto, m.valor_inicio, resto, valor);
        }
        let novo = em_texto(
            &aninhar(resto, valor),
            recuo_da_linha(texto, m.chave_inicio),
        )?;
        return Ok(format!(
            "{}{}{}",
            &texto[..m.valor_inicio],
            novo,
            &texto[m.valor_fim..]
        ));
    }

    let recuo = match lista.first() {
        Some(m) => recuo_da_linha(texto, m.chave_inicio).to_string(),
        None => format!("{}  ", recuo_da_linha(texto, inicio)),
    };
    let entrada = format!(
        "\n{recuo}{}: {}",
        serde_json::to_string(chave).map_err(|e| ErroEscrita::Jsonc(e.to_string()))?,
        em_texto(&aninhar(resto, valor), &recuo)?
    );
    Ok(match (lista.last(), virgula_final) {
        // Último membro já tem vírgula: mantém o estilo e põe outra no novo.
        (Some(_), Some(depois)) => {
            format!("{}{entrada},{}", &texto[..depois], &texto[depois..])
        }
        (Some(ultimo), None) => {
            format!(
                "{},{entrada}{}",
                &texto[..ultimo.valor_fim],
                &texto[ultimo.valor_fim..]
            )
        }
        (None, _) => {
            let fecho = format!("\n{}", recuo_da_linha(texto, inicio));
            let meio = texto[inicio + 1..fim].trim_end_matches([' ', '\t', '\n', '\r']);
            format!(
                "{}{meio}{entrada}{fecho}{}",
                &texto[..=inicio],
                &texto[fim..]
            )
        }
    })
}

/// `{"a": {"b": valor}}` para o caminho `["a", "b"]`; o próprio valor se vazio.
fn aninhar(chaves: &[&str], valor: &serde_json::Value) -> serde_json::Value {
    chaves.iter().rev().fold(
        valor.clone(),
        |dentro, chave| serde_json::json!({ *chave: dentro }),
    )
}

/// O valor em JSON bonito, com as linhas depois da primeira recuadas como a
/// linha da chave.
fn em_texto(valor: &serde_json::Value, recuo: &str) -> Result<String, ErroEscrita> {
    let bonito =
        serde_json::to_string_pretty(valor).map_err(|e| ErroEscrita::Jsonc(e.to_string()))?;
    Ok(bonito.replace('\n', &format!("\n{recuo}")))
}

/// Tira a chave final de `chaves` do texto JSONC, com a vírgula que a separava, sem mexer
/// no resto. Devolve o texto igual se a chave (ou um objeto do caminho) não existe.
pub fn jsonc_tirar(texto: &str, chaves: &[&str]) -> Result<String, ErroEscrita> {
    let Some((ultima, caminho)) = chaves.split_last() else {
        return Err(ErroEscrita::Jsonc("caminho vazio".to_string()));
    };
    let mut parser = Parser::novo(texto);
    parser.pular_espacos();
    let mut inicio = parser.pos;
    for chave in caminho {
        let (lista, _, _) = membros(texto, inicio)?;
        match lista.iter().find(|m| m.chave == *chave) {
            Some(m) if texto.as_bytes()[m.valor_inicio] == b'{' => inicio = m.valor_inicio,
            _ => return Ok(texto.to_string()),
        }
    }
    let (lista, _, _) = membros(texto, inicio)?;
    let Some(i) = lista.iter().position(|m| m.chave == *ultima) else {
        return Ok(texto.to_string());
    };
    // Do fim do membro anterior (ou do `{`) até o fim deste: leva a vírgula de antes e a
    // quebra de linha, e o próximo membro fica no lugar.
    let corte_ini = match i {
        0 => inicio + 1,
        _ => lista[i - 1].valor_fim,
    };
    let mut corte_fim = lista[i].valor_fim;
    if i == 0 {
        // Primeiro membro: leva a vírgula de depois, se houver, em vez da de antes.
        let resto = &texto[corte_fim..];
        let espacos = resto.len() - resto.trim_start_matches([' ', '\t']).len();
        if resto[espacos..].starts_with(',') {
            corte_fim += espacos + 1;
        }
    }
    let resultado = format!("{}{}", &texto[..corte_ini], &texto[corte_fim..]);
    jsonc_valido(&resultado)?;
    Ok(resultado)
}

/// Os espaços e tabs no começo da linha onde fica `pos`.
fn recuo_da_linha(texto: &str, pos: usize) -> &str {
    let comeco = texto[..pos].rfind('\n').map_or(0, |i| i + 1);
    let linha = &texto[comeco..pos];
    &linha[..linha.len() - linha.trim_start_matches([' ', '\t']).len()]
}

pub fn jsonc_valido(texto: &str) -> Result<(), ErroEscrita> {
    let mut parser = Parser::novo(texto);
    parser.pular_espacos();

    if parser.pos >= texto.len() {
        return Err(ErroEscrita::Jsonc("texto vazio".to_string()));
    }

    parser.pular_valor()?;
    parser.pular_espacos();

    if parser.pos < texto.len() {
        return Err(ErroEscrita::Jsonc("texto extra após valor".to_string()));
    }

    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn temp_dir(nome: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!("zylos-escrita-{nome}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn limpar(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn jsonc_por_troca_com_comentarios() {
        let original = r#"{
  // comentário
  "mcpServers": {
    /* outro */
    "outro": {},
  },
  "outra": "coisa",
}
"#;
        let novo_valor = serde_json::json!({
            "command": "zylos",
            "args": ["--start"]
        });

        let resultado = jsonc_por(original, &["mcpServers", "zylos"], &novo_valor).unwrap();

        // Nenhuma linha original some nem muda: a chave nova só acrescenta
        // linhas, dentro de "mcpServers" e depois de "outro".
        let mut novas = resultado.lines();
        for linha in original.lines() {
            assert!(
                novas.any(|n| n == linha),
                "linha sumiu ou mudou: {linha:?}\n{resultado}"
            );
        }
        let (zylos, outro, outra) = (
            resultado.find("\"zylos\"").unwrap(),
            resultado.find("\"outro\"").unwrap(),
            resultado.find("\"outra\"").unwrap(),
        );
        assert!(outro < zylos && zylos < outra, "{resultado}");
        jsonc_valido(&resultado).unwrap();

        // Trocar a chave que já existe mexe só no valor.
        let de_novo =
            jsonc_por(&resultado, &["mcpServers", "zylos"], &serde_json::json!(1)).unwrap();
        assert_eq!(de_novo.matches("\"zylos\"").count(), 1);
        assert!(
            de_novo.contains("\"zylos\": 1,") && de_novo.contains("/* outro */"),
            "{de_novo}"
        );
        assert!(resultado.contains("\"command\": \"zylos\""));
    }

    #[test]
    fn jsonc_tirar_leva_a_virgula_certa() {
        let texto = "{\n  // c\n  \"a\": 1,\n  \"b\": {\"x\": 2},\n  \"c\": 3,\n}\n";
        assert_eq!(
            jsonc_tirar(texto, &["a"]).unwrap(),
            // O comentário logo acima da chave sai com ela.
            "{\n  \"b\": {\"x\": 2},\n  \"c\": 3,\n}\n"
        );
        assert_eq!(
            jsonc_tirar(texto, &["b"]).unwrap(),
            "{\n  // c\n  \"a\": 1,\n  \"c\": 3,\n}\n"
        );
        assert_eq!(
            jsonc_tirar(texto, &["c"]).unwrap(),
            "{\n  // c\n  \"a\": 1,\n  \"b\": {\"x\": 2},\n}\n"
        );
        assert_eq!(
            jsonc_tirar(texto, &["b", "x"]).unwrap(),
            "{\n  // c\n  \"a\": 1,\n  \"b\": {},\n  \"c\": 3,\n}\n"
        );
        assert_eq!(jsonc_tirar(texto, &["z"]).unwrap(), texto);
        assert_eq!(jsonc_tirar(texto, &["a", "q"]).unwrap(), texto);
    }

    #[test]
    fn jsonc_por_insere_nova_chave() {
        let texto = r#"{
  "a": 1,
  "b": 2
}
"#;
        let valor = serde_json::json!({"x": "y"});
        let resultado = jsonc_por(texto, &["c"], &valor).unwrap();

        assert!(resultado.contains("\"c\": {"));
        assert!(resultado.contains("\"a\": 1"));
        assert!(resultado.contains("\"b\": 2"));

        let vazio = "{}\n";
        let resultado2 = jsonc_por(vazio, &["nova"], &valor).unwrap();
        assert!(resultado2.contains("\"nova\": {"));
    }

    #[test]
    fn jsonc_por_cria_intermediario() {
        let texto = r#"{"a": 1}"#;
        let valor = serde_json::json!({"z": "w"});
        let resultado = jsonc_por(texto, &["b", "c"], &valor).unwrap();

        assert!(resultado.contains("\"b\""));
        assert!(resultado.contains("\"c\""));
        assert!(resultado.contains("\"z\": \"w\""));
    }

    #[test]
    fn editar_mantem_bom_e_crlf() {
        let dir = temp_dir("editar_mantem_bom_e_crlf");
        let caminho = dir.join("teste.json");

        let original = "\u{FEFF}{\r\n  \"a\": 1\r\n}\r\n";
        fs::write(&caminho, original).unwrap();

        let resultado = editar(
            &caminho,
            "123",
            |texto| Ok(texto.replace("\"a\": 1", "\"a\": 2")),
            |_| Ok(()),
        )
        .unwrap();

        let conteudo = fs::read_to_string(&caminho).unwrap();
        assert!(conteudo.starts_with('\u{FEFF}'));
        assert!(conteudo.contains("\r\n"));
        assert!(conteudo.contains("\"a\": 2"));

        let bak = resultado.unwrap();
        let bak_conteudo = fs::read_to_string(&bak).unwrap();
        assert_eq!(bak_conteudo, original);

        limpar(&dir);
    }

    #[test]
    fn gravar_atomico_com_retry() {
        let dir = temp_dir("gravar_atomico_com_retry");
        let caminho = dir.join("teste.txt");
        let conteudo = b"teste";

        let mut tentativas = 0;
        let mut esperas = vec![];

        let resultado = gravar_atomico_com(
            &caminho,
            conteudo,
            5,
            &mut |_, para| {
                tentativas += 1;
                if tentativas < 4 {
                    Err(io::Error::new(io::ErrorKind::PermissionDenied, "preso"))
                } else {
                    fs::write(para, conteudo)
                }
            },
            &mut |duracao| {
                esperas.push(duracao.as_millis());
            },
        );

        assert!(resultado.is_ok());
        assert_eq!(tentativas, 4);
        assert_eq!(esperas, vec![50, 100, 200]);

        limpar(&dir);
    }

    #[test]
    fn arquivo_preso_pelo_windows_espera() {
        assert!(preso(&io::Error::new(io::ErrorKind::PermissionDenied, "x")));
        // 32 e 33 são violação de compartilhamento e de trava no Windows; no unix, 5 é EIO.
        for codigo in [5, 32, 33] {
            assert_eq!(preso(&io::Error::from_raw_os_error(codigo)), cfg!(windows));
        }
        assert!(!preso(&io::Error::new(io::ErrorKind::NotFound, "x")));
    }

    #[test]
    fn gravar_atomico_com_sempre_falha() {
        let dir = temp_dir("gravar_atomico_com_sempre_falha");
        let caminho = dir.join("teste.txt");
        let conteudo = b"teste";

        let resultado = gravar_atomico_com(
            &caminho,
            conteudo,
            3,
            &mut |_, _| Err(io::Error::new(io::ErrorKind::PermissionDenied, "preso")),
            &mut |_| {},
        );

        assert!(matches!(resultado, Err(ErroEscrita::Preso { .. })));

        let tmps: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_str().unwrap_or("").contains(".tmp"))
            .collect();
        assert_eq!(tmps.len(), 0);

        limpar(&dir);
    }

    #[test]
    fn editar_conferir_falha_restaura() {
        let dir = temp_dir("editar_conferir_falha_restaura");
        let caminho = dir.join("teste.json");

        let original = "{\n  \"a\": 1\n}\n";
        fs::write(&caminho, original).unwrap();

        let resultado = editar(
            &caminho,
            "456",
            |_| Ok("{\n  \"a\": 2\n}\n".to_string()),
            |_| Err(ErroEscrita::Jsonc("inválido".to_string())),
        );

        assert!(resultado.is_err());

        let conteudo = fs::read_to_string(&caminho).unwrap();
        assert_eq!(conteudo, original);

        limpar(&dir);
    }

    /// Aceite da 57.1: 100 edições seguidas enquanto outro leitor abre o arquivo o tempo
    /// todo (no Windows, sem deixar apagar nem trocar, como antivírus e editores fazem):
    /// nenhuma leitura vê arquivo meio gravado e o comentário fica igual byte a byte.
    #[test]
    fn cem_edicoes_com_o_arquivo_preso_de_vez_em_quando() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;

        let dir = temp_dir("cem_edicoes");
        let caminho = dir.join("settings.json");
        let comentario = "  // meu comentário com acento: não mexa\r\n";
        fs::write(
            &caminho,
            format!("\u{FEFF}{{\r\n{comentario}  \"n\": 0,\r\n}}\r\n"),
        )
        .unwrap();

        let parar = Arc::new(AtomicBool::new(false));
        let leitor = {
            let (caminho, parar) = (caminho.clone(), parar.clone());
            std::thread::spawn(move || {
                let mut leituras = 0u32;
                while !parar.load(Ordering::Relaxed) {
                    let Ok(f) = abrir_preso(&caminho) else {
                        continue;
                    };
                    let mut texto = String::new();
                    use std::io::Read;
                    let _ = (&f).read_to_string(&mut texto);
                    std::thread::sleep(Duration::from_millis(3));
                    drop(f);
                    // Nunca meio gravado: BOM, comentário e fecho sempre lá.
                    assert!(
                        texto.starts_with('\u{FEFF}') && texto.ends_with("}\r\n"),
                        "{texto:?}"
                    );
                    assert!(texto.contains(comentario), "{texto:?}");
                    jsonc_valido(&texto[3..]).unwrap();
                    leituras += 1;
                    // "De vez em quando": preso ~3 ms a cada ~28 ms. Com 1 ms de folga o
                    // arquivo ficava preso ~75% do tempo e as 5 tentativas da escrita (50 ms a
                    // 400 ms) esgotavam no runner Windows do CI.
                    std::thread::sleep(Duration::from_millis(25));
                }
                leituras
            })
        };

        for i in 1..=100 {
            editar(
                &caminho,
                &format!("e{i}"),
                |t| jsonc_por(t, &["n"], &serde_json::json!(i)),
                jsonc_valido,
            )
            .unwrap();
        }
        parar.store(true, Ordering::Relaxed);
        assert!(leitor.join().unwrap() > 0);

        let fim = fs::read_to_string(&caminho).unwrap();
        assert_eq!(
            fim,
            format!("\u{FEFF}{{\r\n{comentario}  \"n\": 100,\r\n}}\r\n")
        );
        limpar(&dir);
    }

    /// Abre como um antivírus: no Windows sem compartilhar apagar/trocar (o rename falha
    /// com PermissionDenied enquanto está aberto); nos outros sistemas, abertura comum.
    fn abrir_preso(caminho: &Path) -> io::Result<fs::File> {
        let mut o = fs::OpenOptions::new();
        o.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            o.share_mode(1); // FILE_SHARE_READ
        }
        o.open(caminho)
    }
}
