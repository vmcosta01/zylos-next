//! Piloto da F73 com programas de verdade e dados inventados (73.2 e 73.14). Cada resposta da ponte é
//! comparada com o que o próprio programa mostra. Quem instala os programas é `ponte-piloto.yml`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Registro};
use zylos_ponte::ferramentas::{todas, Pontes};
use zylos_ponte::oficina::Apoio;

// Apoio em memória: segredos num mapa, livro num vetor.
#[derive(Default)]
struct ApoioDeTeste {
    segredos: Mutex<HashMap<(String, String), String>>,
    livro: Mutex<Vec<(String, String, Value)>>,
}

impl Apoio for ApoioDeTeste {
    fn ler_segredo(&self, tenant: &str, nome: &str) -> Result<Option<String>, String> {
        Ok(self
            .segredos
            .lock()
            .map_err(|_| "trava dos segredos".to_string())?
            .get(&(tenant.to_string(), nome.to_string()))
            .cloned())
    }
    fn guardar_segredo(&self, tenant: &str, nome: &str, valor: &str) -> Result<(), String> {
        self.segredos
            .lock()
            .map_err(|_| "trava dos segredos".to_string())?
            .insert((tenant.to_string(), nome.to_string()), valor.to_string());
        Ok(())
    }
    fn registrar(&self, tenant: &str, tipo: &str, conteudo: Value) -> Result<(), String> {
        self.livro
            .lock()
            .map_err(|_| "trava do livro".to_string())?
            .push((tenant.to_string(), tipo.to_string(), conteudo));
        Ok(())
    }
}

// Ponte: chama ponte.<passo> e devolve o texto, imprimindo no máximo 60 linhas.
struct Ponte {
    registro: Registro,
    nome: &'static str,
    ctx: Contexto,
}

impl Ponte {
    async fn pedir(&self, passo: &str, args: Value) -> String {
        let mut args = args;
        args.as_object_mut()
            .expect("args é objeto")
            .insert("ponte".to_string(), Value::String(self.nome.to_string()));
        let saida = self
            .registro
            .chamar(&format!("ponte.{passo}"), args, &self.ctx)
            .await
            .unwrap_or_else(|e| panic!("ponte.{passo} falhou: {e}"));
        let partes = serde_json::to_value(&saida.partes).expect("partes em JSON");
        let partes = partes.as_array().expect("lista de partes").iter();
        let texto: Vec<&str> = partes.filter_map(|p| p["texto"].as_str()).collect();
        let texto = texto.join("\n");
        println!("## ponte.{passo}");
        for linha in texto.lines().take(60) {
            println!("{linha}");
        }
        if texto.lines().count() > 60 {
            println!("... (mais linhas omitidas)");
        }
        texto
    }
}

/// Um registro como o programa mostra na linha de comando, nunca lido do banco.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Linha {
    chave: String,
    titulo: String,
}

trait Programa {
    fn nome(&self) -> &'static str;
    fn pastas(&self) -> Vec<PathBuf>;
    fn banco(&self) -> PathBuf;
    /// A partir da primeira pasta.
    fn executavel(&self) -> PathBuf;
    fn tabela(&self) -> &'static str;
    fn coluna_chave(&self) -> &'static str;
    fn recurso(&self) -> &'static str;
    fn area(&self) -> &'static str;
    fn campos(&self) -> Vec<(&'static str, &'static str)>;
    fn criar(&self, titulo: &str);
    fn listar(&self) -> Vec<Linha>;
    fn renomear(&self, chave: &str, novo: &str);
}

// Roda um comando e devolve stdout; panic com stderr se o código não for 0.
fn rodar(programa: &Path, args: &[&str], envs: &[(&str, &str)]) -> String {
    let saida = std::process::Command::new(programa)
        .args(args)
        .envs(envs.iter().copied())
        .output()
        .unwrap_or_else(|e| panic!("não consegui rodar {}: {e}", programa.display()));
    if !saida.status.success() {
        panic!(
            "{} {args:?} falhou (código {:?}):\n{}",
            programa.display(),
            saida.status.code(),
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    String::from_utf8_lossy(&saida.stdout).into_owned()
}

fn texto(caminho: &Path) -> &str {
    caminho.to_str().expect("caminho em UTF-8")
}

fn env_var(nome: &str) -> String {
    std::env::var(nome).unwrap_or_else(|_| panic!("defina {nome}"))
}

fn desfossilizar(valor: &str) -> String {
    // O fossil escapa espaço como \s e barra como \\; desfaz na ordem inversa.
    valor
        .replace("\\\\", "\u{1}")
        .replace("\\s", " ")
        .replace('\u{1}', "\\")
}

// Fossil: um executável só, SQLite, chamados/tickets.
struct Fossil {
    exe: PathBuf,
    raiz: tempfile::TempDir,
    repo: PathBuf,
}

impl Fossil {
    fn novo() -> Self {
        let raiz = tempfile::tempdir().expect("pasta temporária");
        let origem = PathBuf::from(env_var("ZYLOS_PILOTO_FOSSIL"));
        // Só o programa na pasta autorizada: no Linux ele mora em /usr/bin, com todo o resto. E com
        // `.exe`, que a busca de comandos lê em qualquer tamanho.
        let exe = raiz.path().join("fossil.exe");
        std::fs::copy(&origem, &exe).expect("copiar o fossil");
        let repo = raiz.path().join("loja.fossil");
        let f = Fossil { exe, raiz, repo };
        f.rodar(&["init", texto(&f.repo)]);
        f
    }
    fn envs(&self) -> Vec<(&str, &str)> {
        let raiz = texto(self.raiz.path());
        vec![
            ("HOME", raiz),
            ("LOCALAPPDATA", raiz),
            ("USERPROFILE", raiz),
            ("USER", "ana"),
            ("USERNAME", "ana"),
        ]
    }
    fn rodar(&self, args: &[&str]) -> String {
        rodar(&self.exe, args, &self.envs())
    }
    /// As colunas pedidas da listagem do programa, separada por TAB e com os nomes na 1ª linha.
    fn chamados<const N: usize>(&self, colunas: [&str; N]) -> Vec<[String; N]> {
        let saida = self.rodar(&["ticket", "show", "0", "-R", texto(&self.repo)]);
        let mut linhas = saida.lines().map(|l| l.split('\t').collect::<Vec<_>>());
        let nomes = linhas.next().expect("cabeçalho do ticket show");
        let posicoes = colunas.map(|c| nomes.iter().position(|n| *n == c).expect(c));
        linhas
            .map(|l| posicoes.map(|i| desfossilizar(l[i])))
            .collect()
    }
}

impl Programa for Fossil {
    fn nome(&self) -> &'static str {
        "fossil"
    }
    fn pastas(&self) -> Vec<PathBuf> {
        vec![self.raiz.path().into()]
    }
    fn banco(&self) -> PathBuf {
        self.repo.clone()
    }
    fn executavel(&self) -> PathBuf {
        "fossil.exe".into()
    }
    fn tabela(&self) -> &'static str {
        "ticket"
    }
    /// `tkt_id` é a chave primária, mas o fossil dá outro número ao chamado a cada mudança.
    fn coluna_chave(&self) -> &'static str {
        "tkt_uuid"
    }
    fn recurso(&self) -> &'static str {
        "chamados"
    }
    fn area(&self) -> &'static str {
        "chamados"
    }
    fn campos(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("codigo", "tkt_uuid"),
            ("situacao", "status"),
            ("titulo", "title"),
        ]
    }
    fn criar(&self, titulo: &str) {
        self.rodar(&[
            "ticket",
            "add",
            "title",
            titulo,
            "status",
            "Open",
            "type",
            "Incident",
            "-R",
            texto(&self.repo),
        ]);
    }
    fn listar(&self) -> Vec<Linha> {
        let chamados = self.chamados(["tkt_uuid", "title"]).into_iter();
        chamados
            .map(|[chave, titulo]| Linha { chave, titulo })
            .collect()
    }
    fn renomear(&self, chave: &str, novo: &str) {
        self.rodar(&[
            "ticket",
            "change",
            chave,
            "title",
            novo,
            "-R",
            texto(&self.repo),
        ]);
    }
}

// Joplin: Node, SQLite com WAL, muitas tabelas, FTS.
struct Joplin {
    node: PathBuf,
    pasta: PathBuf,
    perfil: tempfile::TempDir,
}

impl Joplin {
    fn novo() -> Self {
        let j = Joplin {
            node: env_var("ZYLOS_PILOTO_NODE").into(),
            pasta: env_var("ZYLOS_PILOTO_JOPLIN").into(),
            perfil: tempfile::tempdir().expect("perfil temporário"),
        };
        j.rodar(&["mkbook", "Casa"]);
        j.rodar(&["use", "Casa"]);
        j
    }
    fn rodar(&self, args: &[&str]) -> String {
        let main = self.pasta.join("main.js");
        let perfil = texto(self.perfil.path());
        let fixos = [texto(&main), "--profile", perfil];
        rodar(&self.node, &[&fixos, args].concat(), &[])
    }
}

impl Programa for Joplin {
    fn nome(&self) -> &'static str {
        "joplin"
    }
    fn pastas(&self) -> Vec<PathBuf> {
        let irma = self
            .pasta
            .parent()
            .map(|p| p.join("@joplin").join("lib"))
            .unwrap_or_else(|| self.pasta.clone());
        vec![self.pasta.clone(), irma, self.perfil.path().into()]
    }
    fn banco(&self) -> PathBuf {
        self.perfil.path().join("database.sqlite")
    }
    fn executavel(&self) -> PathBuf {
        "main.js".into()
    }
    fn tabela(&self) -> &'static str {
        "notes"
    }
    fn coluna_chave(&self) -> &'static str {
        "id"
    }
    fn recurso(&self) -> &'static str {
        "notas"
    }
    fn area(&self) -> &'static str {
        "notas"
    }
    fn campos(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("codigo", "id"),
            ("titulo", "title"),
            ("criada", "created_time"),
        ]
    }
    fn criar(&self, titulo: &str) {
        self.rodar(&["mknote", titulo]);
    }
    fn listar(&self) -> Vec<Linha> {
        // `ls -l`: "f6551 26/12/2026 20:24 Comprar pão". O id inteiro só sai no `cat -v`.
        let mut registros = Vec::new();
        for linha in self.rodar(&["ls", "-l"]).lines() {
            let curto = linha.split(' ').next().expect("id curto");
            let nota = self.rodar(&["cat", curto, "-v"]);
            let id = nota.lines().find_map(|l| l.strip_prefix("id: "));
            registros.push(Linha {
                chave: id.expect("id da nota").trim().into(),
                titulo: nota.lines().next().expect("título da nota").into(),
            });
        }
        registros
    }
    fn renomear(&self, chave: &str, novo: &str) {
        self.rodar(&["set", chave, "title", novo]);
    }
}

// Cria a ponte e registra as ferramentas ponte.* no Registro.
fn montar_ponte(nome: &'static str) -> (Ponte, tempfile::TempDir) {
    let raiz = tempfile::tempdir().expect("raiz temporária");
    let apoio: Arc<dyn Apoio> = Arc::new(ApoioDeTeste::default());
    let pontes = Pontes::novas(raiz.path().into(), apoio);
    let mut registro = Registro::default();
    for f in todas(&pontes) {
        registro.registrar_arc(f).expect("registrar");
    }
    let ctx = Contexto {
        tenant: Some("local".into()),
        bot: Some("piloto".into()),
        ..Default::default()
    };
    (
        Ponte {
            registro,
            nome,
            ctx,
        },
        raiz,
    )
}

// Títulos inventados; um com acento e apóstrofo.
const TITULOS: [&str; 5] = [
    "Conserto do portão d'água",
    "Trocar lâmpada do corredor",
    "Revisar contrato do fornecedor",
    "Pagar aluguel do galpão",
    "Limpar o filtro do ar-condicionado",
];

// Desembrulha um valor pessoal: [[pessoal:nome|VALOR]] -> VALOR.
fn sem_etiqueta(valor: &str) -> String {
    if let Some(resto) = valor.strip_prefix("[[pessoal:") {
        if let Some((_, v)) = resto.split_once('|') {
            if let Some(v) = v.strip_suffix("]]") {
                return v.to_string();
            }
        }
    }
    valor.to_string()
}

// Acha o objeto JSON da linha cujo campo `codigo` é `chave`.
fn linha_com_codigo(texto: &str, chave: &str) -> Value {
    for linha in texto.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(linha) {
            if v.get("codigo").and_then(Value::as_str) == Some(chave) {
                return v;
            }
        }
    }
    panic!("nenhuma linha JSON com codigo {chave} em:\n{texto}");
}

// O caminho igual para os dois programas.
async fn pilotar(p: &dyn Programa) {
    let (ponte, raiz) = montar_ponte(p.nome());

    // 1. Cria 5 registros com títulos inventados.
    for titulo in TITULOS {
        p.criar(titulo);
    }

    // 2. Autoriza a ponte.
    let pastas: Vec<Value> = p
        .pastas()
        .iter()
        .map(|c| Value::String(c.to_string_lossy().into_owned()))
        .collect();
    let _ = ponte
        .pedir(
            "autorizar",
            json!({
                "programa": p.nome(),
                "pastas": pastas,
                "dono": "Pessoa Inventada",
                "autorizado_por": "Pessoa Inventada",
                "finalidade": "provar a ponte com um programa de teste e dados inventados",
                "oferta_oficial": "nenhuma",
                "entradas": ["banco_aberto"],
                "dados_pessoais": [],
            }),
        )
        .await;

    // 3. Procura: tem de dizer Sqlite e o nome do arquivo do banco, em menos de 60 s.
    let inicio = Instant::now();
    let texto = ponte.pedir("procurar", json!({})).await;
    let tempo = inicio.elapsed();
    println!("procurar levou {tempo:?}");
    assert!(tempo < Duration::from_secs(60), "procurar demorou demais");
    assert!(
        texto.contains("Sqlite"),
        "procurar não disse Sqlite:\n{texto}"
    );
    let nome_banco = p
        .banco()
        .file_name()
        .expect("banco tem nome")
        .to_string_lossy()
        .into_owned();
    assert!(
        texto.contains(&nome_banco),
        "procurar não citou {nome_banco}:\n{texto}"
    );

    // 4. Fonte, estrutura e código.
    let _ = ponte
        .pedir(
            "fonte",
            json!({
                "origem": {"tipo": "sqlite", "arquivo": p.banco().to_string_lossy()},
                "executavel": p.executavel().to_string_lossy(),
            }),
        )
        .await;
    let _ = ponte.pedir("estrutura", json!({"tabelas": []})).await;
    let _ = ponte
        .pedir("estrutura", json!({"tabelas": [p.tabela()]}))
        .await;
    let _ = ponte
        .pedir("codigo", json!({"tabelas": [p.tabela()]}))
        .await;

    // 5. Fotografa antes, renomeia o primeiro, fotografa depois.
    let _ = ponte
        .pedir(
            "fotografar",
            json!({"momento": "antes", "acao": "mudar o título de um registro"}),
        )
        .await;
    let antes = p.listar();
    assert_eq!(antes.len(), 5, "esperava 5 registros, veio {:?}", antes);
    let primeiro = &antes[0];
    let novo_titulo = "Título novo do primeiro registro";
    p.renomear(&primeiro.chave, novo_titulo);
    let depois = ponte
        .pedir(
            "fotografar",
            json!({"momento": "depois", "acao": "mudar o título de um registro"}),
        )
        .await;
    assert!(
        depois.contains(p.tabela()),
        "fotografar depois não citou a tabela {}:\n{depois}",
        p.tabela()
    );

    // 6. Conferir a tela de 3 registros.
    let lista = p.listar();
    assert_eq!(lista.len(), 5);
    for r in lista.iter().take(3) {
        let mut chave = serde_json::Map::new();
        chave.insert(p.coluna_chave().to_string(), Value::String(r.chave.clone()));
        let mut visto = serde_json::Map::new();
        visto.insert("title".to_string(), Value::String(r.titulo.clone()));
        let texto = ponte
            .pedir(
                "conferir_tela",
                json!({
                    "tabela": p.tabela(),
                    "chave": Value::Object(chave),
                    "visto": Value::Object(visto),
                }),
            )
            .await;
        assert!(
            texto.trim_start().starts_with("1 de 1"),
            "conferir_tela não começou com '1 de 1':\n{texto}"
        );
    }

    // 7. Mapear, caminho, gerar e contrato.
    let campos: serde_json::Map<String, Value> = p
        .campos()
        .iter()
        .map(|(pub_, col)| (pub_.to_string(), Value::String(col.to_string())))
        .collect();
    let _ = ponte
        .pedir(
            "mapear",
            json!({
                "tabela": p.tabela(),
                "area": p.area(),
                "recurso": p.recurso(),
                "campos": Value::Object(campos),
                "pessoais": {},
                "detalhes": {},
            }),
        )
        .await;
    let _ = ponte
        .pedir(
            "caminho",
            json!({
                "area": p.area(),
                "uso": "ler",
                "avaliacoes": [
                    {"degrau": "api_oficial", "situacao": "nao_serve", "motivo": "o programa não tem API oficial"},
                    {"degrau": "arquivos_de_troca", "situacao": "nao_serve", "motivo": "não há arquivo de troca"},
                    {"degrau": "banco_so_leitura", "situacao": "serve", "motivo": "o banco é aberto e pode ser lido sem alterar nada"},
                ],
            }),
        )
        .await;
    let _ = ponte.pedir("gerar", json!({})).await;
    let _ = ponte.pedir("contrato", json!({})).await;

    // 8. Consulta o recurso inteiro: cada título do programa tem de aparecer.
    let texto = ponte
        .pedir("consultar", json!({"recurso": p.recurso(), "max": 50}))
        .await;
    for r in p.listar() {
        let linha = linha_com_codigo(&texto, &r.chave);
        let titulo = linha
            .get("titulo")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("linha sem titulo: {linha}"));
        assert_eq!(
            sem_etiqueta(titulo),
            r.titulo,
            "título divergente para {}",
            r.chave
        );
    }

    // 9. Filtra pelo codigo do registro renomeado: só ele, com o título novo.
    let texto = ponte
        .pedir(
            "consultar",
            json!({
                "recurso": p.recurso(),
                "filtros": {"codigo": primeiro.chave.clone()},
                "max": 50,
            }),
        )
        .await;
    let linha = linha_com_codigo(&texto, &primeiro.chave);
    assert_eq!(
        linha["titulo"].as_str().map(sem_etiqueta).as_deref(),
        Some(novo_titulo),
        "filtro não devolveu o título novo: {linha}"
    );
    let total = texto
        .lines()
        .filter(|l| serde_json::from_str::<Value>(l).is_ok())
        .count();
    assert_eq!(total, 1, "filtro devolveu {total} linhas: {texto}");

    // 10. O programa continua funcionando: cria mais um e a ponte lê de novo.
    let sexto = "Sexto registro criado depois da ponte";
    p.criar(sexto);
    assert_eq!(p.listar().len(), 6);
    let texto = ponte
        .pedir("consultar", json!({"recurso": p.recurso(), "max": 50}))
        .await;
    assert!(
        texto.contains(sexto),
        "sexto registro não apareceu na consulta:\n{texto}"
    );

    // 11. Os documentos existem, e nenhum arquivo da ponte guardou o que está nas linhas.
    let pasta = raiz.path().join("local").join(p.nome());
    let mut textos = Vec::new();
    for nome in ["BRIDGE.md", "UNKNOWNS.md", "DATA-PROTECTION.md"] {
        let caminho = pasta.join(nome);
        let texto = std::fs::read_to_string(&caminho)
            .unwrap_or_else(|e| panic!("{} não existe: {e}", caminho.display()));
        assert!(!texto.trim().is_empty(), "{nome} está vazio");
        textos.push((nome, texto));
    }
    assert!(
        textos[0].1.contains(p.tabela()),
        "BRIDGE.md não cita a tabela {}",
        p.tabela()
    );
    for arquivo in std::fs::read_dir(&pasta).expect("pasta da ponte") {
        let arquivo = arquivo.expect("entrada da pasta").path();
        let bytes = std::fs::read(&arquivo).expect("arquivo da ponte");
        let guardado = String::from_utf8_lossy(&bytes);
        for titulo in TITULOS.iter().chain([&novo_titulo, &sexto]) {
            assert!(
                !guardado.contains(titulo),
                "{titulo:?} ficou em {arquivo:?}"
            );
        }
    }
    if let Ok(saida) = std::env::var("ZYLOS_PILOTO_SAIDA") {
        let destino = PathBuf::from(saida).join(p.nome());
        std::fs::create_dir_all(&destino).expect("criar pasta de saída");
        for (nome, _) in &textos {
            std::fs::copy(pasta.join(nome), destino.join(nome)).expect("copiar documento");
        }
    }
}

#[tokio::test]
#[ignore = "precisa dos programas instalados"]
async fn piloto_fossil() {
    pilotar(&Fossil::novo()).await;
}

#[tokio::test]
#[ignore = "precisa dos programas instalados"]
async fn piloto_joplin() {
    pilotar(&Joplin::novo()).await;
}

#[cfg(windows)]
#[test]
#[ignore = "precisa do registro do Windows"]
fn registro_do_windows() {
    let rastros = zylos_ponte::registro::do_registro("loja facil");
    for r in &rastros {
        println!("{r:?}");
    }
    let esperado: Vec<String> = std::env::var("ZYLOS_PILOTO_REGISTRO")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    for nome in &esperado {
        assert!(
            rastros.iter().any(|r| format!("{:?}", r.motor) == *nome),
            "motor {nome} não apareceu nos rastros"
        );
    }
    assert!(
        rastros
            .iter()
            .any(|r| r.motivo == "conexão guardada em Conexao"),
        "nenhum rastro com motivo 'conexão guardada em Conexao'"
    );
    assert!(
        !format!("{rastros:?}").contains("segredo"),
        "segredo vazou no Debug dos rastros"
    );
}
