//! O código do projeto como memória (F39.63): quem chama quem, quem depende de quem e que teste
//! cobre o quê ficam guardados fora do repositório, presos ao commit em que valiam. O bot
//! recebe um resumo no começo da conversa, sem ligar ferramenta de análise.
//!
//! Só vale para a raiz de um repositório git. O banco é um por repositório (as cópias de
//! trabalho do mesmo repositório dividem o mesmo), e uma ligação só aparece se os dois arquivos
//! dela estão no disco como estavam na leitura. `ZYLOS_MAPA_CODIGO=0` desliga.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use zylos_fatos::codigo::{impressao, ArquivoLido, Ligacao, MapaCodigo, Mudou, TipoLigacao};
use zylos_grafo_codigo::atualizar::atualizar as atualizar_grafo;
use zylos_grafo_codigo::simbolo::Testes;
use zylos_grafo_codigo::{
    Confianca, GrafoCodigo, OpcoesGrafo, SimboloNodo, TipoAresta, TipoSimbolo,
};

/// Mudados demais para conferir um a um: troca grande de ramo, não um arquivo mal lido.
const MAX_CONFERIDOS: usize = 200;

/// Tamanho máximo do resumo, em bytes (cerca de 600 tokens).
const MAX_RESUMO: usize = 2400;
/// Nomes citados na mensagem que ganham as ligações no resumo, e quantas de cada um.
const MAX_CITADOS: usize = 8;
const MAX_LIGACOES: usize = 6;

/// O mapa está ligado? (`ZYLOS_MAPA_CODIGO=0` desliga.)
pub fn ligado() -> bool {
    std::env::var("ZYLOS_MAPA_CODIGO").as_deref() != Ok("0")
}

/// A busca pelo sentido está ligada? (`ZYLOS_BUSCA_SENTIDO=0` desliga.)
pub(crate) fn busca_sentido_ligada() -> bool {
    std::env::var("ZYLOS_BUSCA_SENTIDO").as_deref() != Ok("0")
}

/// Onde fica o git da pasta: o que é só desta cópia de trabalho (`HEAD`) e o que é do
/// repositório todo.
struct Git {
    proprio: PathBuf,
    comum: PathBuf,
}

impl Git {
    /// `None` se a pasta não é a raiz de um repositório.
    fn de(pasta: &Path) -> Option<Self> {
        let git = pasta.join(".git");
        if git.is_dir() {
            return Some(Self {
                proprio: git.clone(),
                comum: git,
            });
        }
        // Cópia de trabalho (`git worktree`): `.git` é um arquivo que aponta para a pasta dela.
        let texto = std::fs::read_to_string(&git).ok()?;
        let proprio = pasta.join(texto.strip_prefix("gitdir:")?.trim());
        let comum = match std::fs::read_to_string(proprio.join("commondir")) {
            Ok(c) => proprio.join(c.trim()),
            Err(_) => proprio.clone(),
        };
        Some(Self { proprio, comum })
    }

    fn commit(&self) -> Option<String> {
        let head = std::fs::read_to_string(self.proprio.join("HEAD")).ok()?;
        let Some(nome) = head.trim().strip_prefix("ref: ") else {
            return hash_valido(&head);
        };
        if let Ok(solta) = std::fs::read_to_string(self.comum.join(nome)) {
            return hash_valido(&solta);
        }
        let empacotadas = std::fs::read_to_string(self.comum.join("packed-refs")).ok()?;
        empacotadas
            .lines()
            .filter_map(|l| l.split_once(' '))
            .find(|(_, n)| *n == nome)
            .and_then(|(hash, _)| hash_valido(hash))
    }

    fn banco(&self, casa: &Path) -> PathBuf {
        let chave = crate::grafo::chave_da_pasta(&self.comum);
        casa.join("grafo").join(format!("{chave}.db"))
    }
}

/// Onde o zylos guarda algo sobre o projeto desta pasta, terminado em `sufixo`. É um só por
/// repositório: subpastas e cópias de trabalho dividem o mesmo. Fora do git, um por pasta.
pub(crate) fn arquivo_da_casa(casa: &Path, pasta: &Path, sufixo: &str) -> PathBuf {
    let inteira = pasta.canonicalize().unwrap_or_else(|_| pasta.to_path_buf());
    let comum = inteira.ancestors().find_map(Git::de).map(|g| g.comum);
    let chave = crate::grafo::chave_da_pasta(&comum.unwrap_or(inteira));
    casa.join("grafo").join(format!("{chave}{sufixo}"))
}

fn hash_valido(s: &str) -> Option<String> {
    let s = s.trim();
    let certo = matches!(s.len(), 40 | 64) && s.bytes().all(|b| b.is_ascii_hexdigit());
    certo.then(|| s.to_string())
}

/// O mapa guardado já é do commit em que a pasta está? Pasta sem commit conta como em dia:
/// não há o que guardar.
pub fn em_dia(casa: &Path, pasta: &Path) -> bool {
    let Some((git, commit)) = Git::de(pasta).and_then(|g| g.commit().map(|c| (g, c))) else {
        return true;
    };
    let banco = git.banco(casa);
    if !banco.is_file() {
        return false;
    }
    let Ok(m) = MapaCodigo::abrir(&banco) else {
        return false;
    };
    let igual = |guardado: Result<Option<String>, _>, agora: &str| {
        guardado.is_ok_and(|g: Option<String>| g.as_deref() == Some(agora))
    };
    igual(m.commit(), &commit) && igual(m.leitor(), zylos_grafo_codigo::versao_do_leitor())
}

/// Guarda o grafo como o mapa do commit atual. `Ok(None)` quando a pasta não é a raiz de um
/// repositório com commit.
pub fn gravar(
    casa: &Path,
    pasta: &Path,
    g: &GrafoCodigo,
    textos: &[(String, String)],
) -> Result<Option<Mudou>, String> {
    let Some((git, commit)) = Git::de(pasta).and_then(|g| g.commit().map(|c| (g, c))) else {
        return Ok(None);
    };
    let banco = git.banco(casa);
    if let Some(pai) = banco.parent() {
        std::fs::create_dir_all(pai).map_err(|e| format!("{}: {e}", pai.display()))?;
    }
    let mut m = MapaCodigo::abrir(&banco).map_err(|e| e.to_string())?;
    let conferidos = textos_conferidos(&m, pasta, textos)?;
    let refeito = conferidos.as_deref().map(GrafoCodigo::de_textos);
    let g = refeito.as_ref().unwrap_or(g);
    let textos = conferidos.as_deref().unwrap_or(textos);
    let arquivos: Vec<ArquivoLido> = textos
        .iter()
        .map(|(arquivo, texto)| ArquivoLido {
            arquivo: arquivo.clone(),
            impressao: impressao(texto.as_bytes()),
        })
        .collect();
    m.atualizar(
        &commit,
        zylos_grafo_codigo::versao_do_leitor(),
        &arquivos,
        &ligacoes_do_grafo(g),
        chrono::Utc::now(),
    )
    .map(Some)
    .map_err(|e| e.to_string())
}

/// F65.16: quando um arquivo que mudou volta mal analisado (um símbolo sumiu do grafo, mas o
/// nome continua no texto), o mapa fica por mais uma leitura com a versão anterior dele. A
/// impressão guardada é a do texto antigo, então o [`resumo`] esconde as ligações do arquivo
/// enquanto o disco for outro. `None`: nada a trocar no que foi lido.
fn textos_conferidos(
    m: &MapaCodigo,
    pasta: &Path,
    textos: &[(String, String)],
) -> Result<Option<Vec<(String, String)>>, String> {
    let anteriores = textos_anteriores(m, pasta, textos)?;
    if anteriores.is_empty() {
        return Ok(None);
    }
    let mudancas: Vec<(String, Option<String>)> = textos
        .iter()
        .filter(|(arquivo, _)| anteriores.contains_key(arquivo))
        .map(|(arquivo, texto)| (arquivo.clone(), Some(texto.clone())))
        .collect();
    let reler = |arquivo: &str| std::fs::read_to_string(pasta.join(arquivo)).ok();
    let conferido = atualizar_grafo(&anteriores, &mudancas, &reler);
    if !conferido.mantidos.is_empty() {
        tracing::warn!(
            arquivos = conferido.mantidos.len(),
            "mapa do código: leitura duvidosa, fica a versão anterior por enquanto"
        );
    }
    let novos: Vec<(String, String)> = textos
        .iter()
        .map(|(arquivo, texto)| {
            let texto = conferido.textos.get(arquivo).unwrap_or(texto);
            (arquivo.clone(), texto.clone())
        })
        .collect();
    Ok((novos != textos).then_some(novos))
}

/// O texto que cada arquivo mudado tinha na leitura anterior, quando o git prova que era ele.
fn textos_anteriores(
    m: &MapaCodigo,
    pasta: &Path,
    textos: &[(String, String)],
) -> Result<BTreeMap<String, String>, String> {
    let Some(commit) = m.commit().map_err(|e| e.to_string())? else {
        return Ok(BTreeMap::new());
    };
    let guardadas = m.impressoes().map_err(|e| e.to_string())?;
    let mudados: Vec<(&String, &String)> = textos
        .iter()
        .filter_map(|(arquivo, texto)| {
            let guardada = guardadas.get(arquivo)?;
            (impressao(texto.as_bytes()) != *guardada).then_some((arquivo, guardada))
        })
        .collect();
    if mudados.len() > MAX_CONFERIDOS {
        tracing::warn!(
            mudados = mudados.len(),
            "mapa do código: mudou arquivo demais para conferir um a um"
        );
        return Ok(BTreeMap::new());
    }
    Ok(mudados
        .into_iter()
        .filter_map(|(arquivo, guardada)| {
            let antigo = texto_anterior(pasta, &commit, arquivo)?;
            // No Windows, o git guarda LF e põe CRLF no disco (`autocrlf`), e a impressão é a
            // do disco. O texto volta como estava lá.
            let em_crlf = antigo.replace("\r\n", "\n").replace('\n', "\r\n");
            [antigo, em_crlf]
                .into_iter()
                .find(|t| impressao(t.as_bytes()) == *guardada)
                .map(|t| (arquivo.clone(), t))
        })
        .collect())
}

/// Texto do arquivo no commit anterior, via `git cat-file blob`. Falha do git = sem anterior.
fn texto_anterior(pasta: &Path, commit: &str, arquivo: &str) -> Option<String> {
    let saida = std::process::Command::new(zylos_egress::programa_fixo::comando("git"))
        .args(["cat-file", "blob", &format!("{commit}:{arquivo}")])
        .current_dir(pasta)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    String::from_utf8(saida.stdout).ok()
}

/// Lê o código e refaz o mapa se ele ficou para trás. Demora segundos num repositório grande:
/// chame fora do laço assíncrono. Duas conversas no mesmo repositório não leem duas vezes.
pub fn atualizar(casa: &Path, pasta: &Path) -> Result<Option<Mudou>, String> {
    static UMA_POR_VEZ: Mutex<()> = Mutex::new(());
    let _vez = UMA_POR_VEZ.lock().unwrap_or_else(|e| e.into_inner());
    if em_dia(casa, pasta) {
        return Ok(None);
    }
    let (g, textos) = GrafoCodigo::construir_com_textos(pasta, &OpcoesGrafo::default())
        .map_err(|e| e.to_string())?;
    gravar(casa, pasta, &g, &textos)
}

/// As ligações firmes do grafo: um alvo só, sem palpite. Teste só entra como quem testa.
fn ligacoes_do_grafo(g: &GrafoCodigo) -> Vec<Ligacao> {
    let testes = Testes::de(g);
    let mut vistas = HashSet::new();
    let mut v = Vec::new();
    let mut juntar = |l: Ligacao| {
        let chave = (
            l.tipo,
            l.de.clone(),
            l.de_arquivo.clone(),
            l.para.clone(),
            l.para_arquivo.clone(),
        );
        if vistas.insert(chave) {
            v.push(l);
        }
    };
    for a in &g.arestas {
        // Mais de um alvo é dúvida entre nomes iguais: a memória só guarda o que é certo.
        let [alvo] = a.para[..] else { continue };
        let (Some(de), Some(para)) = (g.simbolos.get(a.de), g.simbolos.get(alvo)) else {
            continue;
        };
        let modulo = |s: &SimboloNodo| s.tipo == TipoSimbolo::Modulo;
        if a.confianca == Confianca::Baixa || modulo(de) || modulo(para) || testes.contem(alvo) {
            continue;
        }
        let tipo = match a.tipo {
            _ if testes.contem(a.de) => TipoLigacao::TesteDe,
            TipoAresta::Chama => TipoLigacao::Chama,
            TipoAresta::UsaTipo | TipoAresta::Implementa => TipoLigacao::DependeDe,
        };
        juntar(Ligacao {
            tipo,
            de: nome(de),
            de_arquivo: de.arquivo.clone(),
            linha: a.linha,
            para: nome(para),
            para_arquivo: para.arquivo.clone(),
        });
        if tipo != TipoLigacao::TesteDe && de.arquivo != para.arquivo {
            juntar(Ligacao {
                tipo: TipoLigacao::DependeDe,
                de: de.arquivo.clone(),
                de_arquivo: de.arquivo.clone(),
                linha: a.linha,
                para: para.arquivo.clone(),
                para_arquivo: para.arquivo.clone(),
            });
        }
    }
    v
}

fn nome(s: &SimboloNodo) -> String {
    match &s.dono {
        Some(dono) => format!("{dono}::{}", s.nome),
        None => s.nome.clone(),
    }
}

/// O que o bot lembra do código deste repositório, com as ligações dos nomes citados na
/// mensagem. `None` se nada foi guardado ainda.
pub fn resumo(casa: &Path, pasta: &Path, mensagem: &str) -> Option<String> {
    let banco = Git::de(pasta)?.banco(casa);
    if !banco.is_file() {
        return None;
    }
    let mapa = MapaCodigo::abrir(&banco).ok()?;
    let commit = mapa.commit().ok()??;
    let centrais = mapa.centrais(8).ok()?;
    let citados = mapa.conhecidos(&nomes_citados(mensagem)).ok()?;
    let mut ligacoes = Vec::new();
    for nome in &citados {
        ligacoes.extend(mapa.vizinhanca(nome, MAX_LIGACOES).ok()?);
    }

    let mut arquivos: BTreeSet<String> = centrais.iter().map(|(_, a, _)| a.clone()).collect();
    for l in &ligacoes {
        arquivos.extend([l.de_arquivo.clone(), l.para_arquivo.clone()]);
    }
    let arquivos: Vec<String> = arquivos.into_iter().collect();
    let ler = |a: &str| std::fs::read(pasta.join(a)).ok();
    let mudados = mapa.mudados(&ler, &arquivos).ok()?;

    let mut linhas = Vec::new();
    let centrais: Vec<String> = centrais
        .iter()
        .filter(|(_, a, _)| !mudados.contains(a))
        .map(|(nome, a, n)| format!("{nome} ({a}, usado por {n} arquivos)"))
        .collect();
    if !centrais.is_empty() {
        linhas.push(format!("Símbolos mais usados: {}", centrais.join("; ")));
    }
    let pastas: Vec<String> = mapa
        .dependencias_entre_pastas(8)
        .ok()?
        .iter()
        .map(|(a, b, n)| format!("{a} depende de {b} ({n})"))
        .collect();
    if !pastas.is_empty() {
        linhas.push(format!("Pastas: {}", pastas.join("; ")));
    }
    let mut frases: Vec<String> = ligacoes
        .iter()
        .filter(|l| !mudados.contains(&l.de_arquivo) && !mudados.contains(&l.para_arquivo))
        .map(frase)
        .collect();
    let mut vistas = HashSet::new();
    frases.retain(|f| vistas.insert(f.clone()));
    if !frases.is_empty() {
        linhas.push("Citados na mensagem:".into());
        linhas.append(&mut frases);
    }
    if linhas.is_empty() {
        return None;
    }
    let curto: String = commit.chars().take(7).collect();
    let mut t = format!("Mapa do código deste projeto (guardado na memória, commit {curto}; confira no arquivo antes de editar):");
    for l in linhas {
        if t.len() + 1 + l.len() > MAX_RESUMO {
            break;
        }
        t.push('\n');
        t.push_str(&l);
    }
    Some(t)
}

fn frase(l: &Ligacao) -> String {
    let (de, para) = (
        format!("{} ({}:{})", l.de, l.de_arquivo, l.linha),
        format!("{} ({})", l.para, l.para_arquivo),
    );
    match l.tipo {
        // De arquivo para arquivo, o nome já é o caminho.
        TipoLigacao::DependeDe if l.de == l.de_arquivo => {
            format!("- {} depende de {}", l.de, l.para)
        }
        TipoLigacao::DependeDe => format!("- {de} depende de {para}"),
        TipoLigacao::Chama => format!("- {de} chama {para}"),
        TipoLigacao::TesteDe => format!("- teste {de} testa {para}"),
    }
}

/// O que na mensagem parece nome de código: caminho de arquivo, `snake_case`, `Tipo::metodo`,
/// `CamelCase` ou qualquer palavra entre crases.
fn nomes_citados(mensagem: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    // Os trechos ímpares estão entre crases.
    for (i, trecho) in mensagem.split('`').enumerate() {
        let separa = |c: char| !(c.is_alphanumeric() || matches!(c, '_' | ':' | '/' | '.' | '-'));
        for p in trecho.split(separa) {
            let p = p.trim_matches([':', '.', '-', '/']);
            let parece_codigo = i % 2 == 1
                || p.contains(['_', '/'])
                || p.contains("::")
                || p.chars().skip(1).any(char::is_uppercase);
            if parece_codigo && p.chars().count() >= 3 && !v.iter().any(|x| x == p) {
                v.push(p.to_string());
            }
        }
    }
    v.truncate(MAX_CITADOS);
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    /// Repositório de mentira com três arquivos: `foo`, quem a chama e o teste dela.
    fn repo(d: &Path) -> PathBuf {
        let p = d.join("proj");
        for (a, t) in [
            (".git/HEAD", format!("{COMMIT}\n")),
            ("src/a.rs", "pub fn foo() {}\n".into()),
            ("src/b.rs", "pub fn bar() {\n    foo();\n}\n".into()),
            (
                "tests/t.rs",
                "#[test]\nfn confere() {\n    foo();\n}\n".into(),
            ),
        ] {
            let a = p.join(a);
            std::fs::create_dir_all(a.parent().unwrap()).unwrap();
            std::fs::write(a, t).unwrap();
        }
        p
    }

    #[test]
    fn arquivo_mal_lido_mantem_a_versao_anterior_e_a_ligacao() {
        mantem_a_versao_anterior("false", "\n");
    }

    /// Como no Windows: CRLF no disco e LF no git.
    #[test]
    fn arquivo_mal_lido_com_quebra_do_windows_tambem_mantem_a_ligacao() {
        mantem_a_versao_anterior("true", "\r\n");
    }

    fn mantem_a_versao_anterior(autocrlf: &str, quebra: &str) {
        let d = tempfile::tempdir().unwrap();
        let casa = d.path().join("casa");
        let p = d.path().join("proj");
        std::fs::create_dir_all(p.join("src")).unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&p)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "teste@zylos"]);
        git(&["config", "user.name", "teste"]);
        git(&["config", "core.autocrlf", autocrlf]);
        let gravar = |arquivo: &str, texto: &str| {
            std::fs::write(p.join(arquivo), texto.replace('\n', quebra)).unwrap()
        };
        let bom = "pub fn bar() {\n    foo();\n}\n";
        gravar("src/a.rs", "pub fn foo() {}\n");
        gravar("src/b.rs", bom);
        git(&["add", "."]);
        git(&["commit", "-qm", "um"]);
        atualizar(&casa, &p).unwrap().unwrap();
        gravar("src/b.rs", "pub fn bar( {\n    foo(\n");
        git(&["add", "."]);
        git(&["commit", "-qm", "dois"]);
        atualizar(&casa, &p).unwrap().unwrap();
        let banco = Git::de(&p).unwrap().banco(&casa);
        let m = MapaCodigo::abrir(&banco).unwrap();
        let ligacoes = m.vizinhanca("foo", 6).unwrap();
        assert!(
            ligacoes.iter().any(|l| l.de == "bar" && l.para == "foo"),
            "esperava bar chamando foo, veio {ligacoes:?}"
        );
        gravar("src/b.rs", bom);
        let r = resumo(&casa, &p, "`foo`").unwrap();
        assert!(r.contains("bar"), "o arquivo bom voltou ao disco: {r}");
        gravar("src/b.rs", "pub fn outra() {}\n");
        git(&["add", "."]);
        git(&["commit", "-qm", "tres"]);
        atualizar(&casa, &p).unwrap().unwrap();
        let m = MapaCodigo::abrir(&banco).unwrap();
        let ligacoes = m.vizinhanca("foo", 6).unwrap();
        assert!(
            !ligacoes.iter().any(|l| l.de == "bar" && l.para == "foo"),
            "esperava a ligação sumir, veio {ligacoes:?}"
        );
    }

    #[test]
    fn leitor_antigo_deixa_o_mapa_fora_de_dia_e_atualizar_o_refaz() {
        let d = tempfile::tempdir().unwrap();
        let (casa, p) = (d.path().join("casa"), repo(d.path()));
        atualizar(&casa, &p).unwrap().unwrap();
        assert!(em_dia(&casa, &p));
        let banco = Git::de(&p).unwrap().banco(&casa);
        let mut m = MapaCodigo::abrir(&banco).unwrap();
        let lido = zylos_fatos::codigo::ArquivoLido {
            arquivo: "src/a.rs".into(),
            impressao: "x".into(),
        };
        m.atualizar(COMMIT, "antigo", &[lido], &[], chrono::Utc::now())
            .unwrap();
        assert!(!em_dia(&casa, &p));
        atualizar(&casa, &p).unwrap().unwrap();
        assert!(em_dia(&casa, &p));
    }

    #[test]
    fn o_bot_lembra_quem_chama_e_quem_testa_ate_o_arquivo_mudar() {
        let d = tempfile::tempdir().unwrap();
        let (casa, p) = (d.path().join("casa"), repo(d.path()));
        assert_eq!(resumo(&casa, &p, "`foo`"), None);
        assert!(!em_dia(&casa, &p));
        atualizar(&casa, &p).unwrap().unwrap();
        assert!(em_dia(&casa, &p));

        let r = resumo(&casa, &p, "o que quebra se eu mudar `foo`?").unwrap();
        assert!(r.contains("- bar (src/b.rs:2) chama foo (src/a.rs)"), "{r}");
        assert!(
            r.contains("- teste confere (tests/t.rs:3) testa foo (src/a.rs)"),
            "{r}"
        );

        std::fs::write(p.join("src/b.rs"), "pub fn bar() {}\n").unwrap();
        let r = resumo(&casa, &p, "`foo`").unwrap();
        assert!(!r.contains("bar"), "{r}");
        assert!(r.contains("teste confere"), "{r}");
    }

    #[test]
    fn commit_vem_da_ref_solta_da_empacotada_e_da_copia_de_trabalho() {
        let d = tempfile::tempdir().unwrap();
        let p = repo(d.path());
        let commit = |p: &Path| Git::de(p).unwrap().commit();
        assert_eq!(commit(&p).as_deref(), Some(COMMIT));
        std::fs::write(p.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        assert_eq!(commit(&p), None);
        std::fs::write(
            p.join(".git/packed-refs"),
            format!("# pack-refs with: peeled\n{COMMIT} refs/heads/main\n"),
        )
        .unwrap();
        assert_eq!(commit(&p).as_deref(), Some(COMMIT));
        let solta = "f".repeat(40);
        std::fs::create_dir_all(p.join(".git/refs/heads")).unwrap();
        std::fs::write(p.join(".git/refs/heads/main"), &solta).unwrap();
        assert_eq!(commit(&p), Some(solta));

        let copia = d.path().join("copia");
        std::fs::create_dir_all(&copia).unwrap();
        std::fs::write(copia.join(".git"), "gitdir: ../proj/.git/worktrees/copia\n").unwrap();
        let dela = p.join(".git/worktrees/copia");
        std::fs::create_dir_all(&dela).unwrap();
        std::fs::write(dela.join("HEAD"), COMMIT).unwrap();
        std::fs::write(dela.join("commondir"), "../..\n").unwrap();
        assert_eq!(commit(&copia).as_deref(), Some(COMMIT));
        let casa = d.path();
        assert_eq!(
            Git::de(&copia).unwrap().banco(casa),
            Git::de(&p).unwrap().banco(casa)
        );
        let resumos = |p: &Path| arquivo_da_casa(casa, p, "-resumos.json");
        assert_eq!(resumos(&copia), resumos(&p.join("src")));
        assert_ne!(resumos(&copia), resumos(casa));
    }

    #[test]
    fn so_parece_nome_o_que_tem_cara_de_codigo() {
        let v =
            nomes_citados("Mude `foo` e Grafo::abrir no src/a.rs, sem mexer em ler_tudo. Obrigado");
        assert_eq!(v, ["foo", "Grafo::abrir", "src/a.rs", "ler_tudo"]);
    }
}
