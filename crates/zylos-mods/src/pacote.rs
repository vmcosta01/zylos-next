use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const API_ATUAL: u32 = 1;
pub const ARQUIVO: &str = "mod.toml";

const EVENTOS_VALIDOS: &[&str] = &[
    "antes_ferramenta",
    "depois_ferramenta",
    "pedido_aprovacao",
    "fim_turno",
    "antes_compactar",
    "depois_compactar",
    "inicio_sessao",
    "fim_sessao",
    "arquivo_mudou",
    "subagente_inicio",
    "subagente_fim",
    "enviar_mensagem",
    "inicio_turno",
];

const EVENTOS_COM_FERRAMENTAS: &[&str] = &[
    "antes_ferramenta",
    "depois_ferramenta",
    "pedido_aprovacao",
    "arquivo_mudou",
];

const LUGARES_TELA: &[&str] = &["painel", "faixa", "status", "aviso", "pensando"];

/// Descrição de um comando declarado em `[[comando]]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComandoMod {
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
}

/// Descrição de uma ferramenta declarada em `[[ferramenta]]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FerramentaMod {
    pub nome: String,
    /// Descrição obrigatória, não vazia, até 500 caracteres.
    pub descricao: String,
    /// JSON Schema dos argumentos, em texto JSON (objeto com "type": "object").
    #[serde(default = "esquema_padrao")]
    pub esquema: String,
}

fn esquema_padrao() -> String {
    "{\"type\":\"object\",\"properties\":{}}".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pacote {
    pub api: u32,
    pub nome: String,
    pub versao: u64,
    #[serde(default)]
    pub autor: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default = "wasm_padrao")]
    pub wasm: String,
    #[serde(default)]
    pub permissoes: Permissoes,
    #[serde(default)]
    pub recursos: Recursos,
    #[serde(default)]
    pub gancho: Vec<GanchoMod>,
    #[serde(default)]
    pub comando: Vec<ComandoMod>,
    #[serde(default)]
    pub ferramenta: Vec<FerramentaMod>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Permissoes {
    pub rede: Vec<String>,
    pub ler: Vec<String>,
    pub estado: bool,
    pub tela: Vec<String>,
    pub comandos: Vec<String>,
    pub ferramentas: Vec<String>,
    pub memoria_mb: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Recursos {
    pub skills: Vec<String>,
    pub subagentes: Vec<String>,
    pub mcp: Vec<String>,
    pub temas: Vec<String>,
    pub estilos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GanchoMod {
    pub nome: String,
    pub evento: String,
    #[serde(default)]
    pub ferramentas: Vec<String>,
    #[serde(default)]
    pub tempo_limite_s: Option<u64>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroPacote {
    #[error("mod.toml ilegível: {0}")]
    Ilegivel(String),
    #[error("mod.toml inválido: {0}")]
    Invalido(String),
    #[error("o mod pede a interface {pedida}, este zylos só tem até {atual}")]
    ApiNova { pedida: u32, atual: u32 },
    #[error("o mod usa a interface {0}, que este zylos não aceita mais")]
    ApiVelha(u32),
    #[error("erro de leitura: {0}")]
    Leitura(String),
}

fn wasm_padrao() -> String {
    "mod.wasm".to_string()
}

/// Lê e valida o texto de um `mod.toml`.
pub fn ler_pacote(texto: &str) -> Result<Pacote, ErroPacote> {
    let pacote: Pacote = toml::from_str(texto).map_err(|e| ErroPacote::Ilegivel(e.to_string()))?;
    pacote.validar()?;
    Ok(pacote)
}

impl Pacote {
    /// Valida todas as regras do pacote.
    pub fn validar(&self) -> Result<(), ErroPacote> {
        if self.api == 0 {
            return Err(ErroPacote::ApiVelha(0));
        }
        if self.api > API_ATUAL {
            return Err(ErroPacote::ApiNova {
                pedida: self.api,
                atual: API_ATUAL,
            });
        }
        if !nome_valido(&self.nome) {
            return Err(ErroPacote::Invalido(format!(
                "nome '{}' fora do padrão ^[a-z][a-z0-9-]{{1,39}}$",
                self.nome
            )));
        }
        if self.versao < 1 {
            return Err(ErroPacote::Invalido("versao deve ser >= 1".into()));
        }
        validar_caminho_relativo(&self.wasm, "wasm")?;

        self.permissoes.validar()?;
        validar_recursos(&self.recursos)?;
        validar_ganchos(&self.gancho)?;
        self.validar_comandos_ferramentas()?;
        Ok(())
    }

    /// Confere os blocos `[[comando]]` e `[[ferramenta]]` contra as permissões.
    fn validar_comandos_ferramentas(&self) -> Result<(), ErroPacote> {
        let mut comandos_vistos: BTreeSet<String> = BTreeSet::new();
        for c in &self.comando {
            if !self.permissoes.comandos.iter().any(|p| p == &c.nome) {
                return Err(ErroPacote::Invalido(format!(
                    "o comando /{} não está nas permissões",
                    c.nome
                )));
            }
            if !comandos_vistos.insert(c.nome.clone()) {
                return Err(ErroPacote::Invalido(format!(
                    "comando '{}' repetido",
                    c.nome
                )));
            }
            if c.descricao.chars().count() > 200 {
                return Err(ErroPacote::Invalido(format!(
                    "descrição do comando '{}' passa de 200 caracteres",
                    c.nome
                )));
            }
        }

        let mut ferramentas_vistas: BTreeSet<String> = BTreeSet::new();
        for f in &self.ferramenta {
            if !self.permissoes.ferramentas.iter().any(|p| p == &f.nome) {
                return Err(ErroPacote::Invalido(format!(
                    "a ferramenta {} não está nas permissões",
                    f.nome
                )));
            }
            if !ferramentas_vistas.insert(f.nome.clone()) {
                return Err(ErroPacote::Invalido(format!(
                    "ferramenta '{}' repetida",
                    f.nome
                )));
            }
            if f.descricao.is_empty() {
                return Err(ErroPacote::Invalido(format!(
                    "a ferramenta {} tem descrição vazia",
                    f.nome
                )));
            }
            if f.descricao.chars().count() > 500 {
                return Err(ErroPacote::Invalido(format!(
                    "descrição da ferramenta {} passa de 500 caracteres",
                    f.nome
                )));
            }
            let esquema: serde_json::Value = serde_json::from_str(&f.esquema).map_err(|_| {
                ErroPacote::Invalido(format!(
                    "a ferramenta {} tem esquema que não é JSON válido",
                    f.nome
                ))
            })?;
            if !esquema.is_object() {
                return Err(ErroPacote::Invalido(format!(
                    "a ferramenta {} tem esquema que não é um objeto",
                    f.nome
                )));
            }
            if esquema.get("type").and_then(|t| t.as_str()) != Some("object") {
                return Err(ErroPacote::Invalido(format!(
                    "a ferramenta {} precisa de esquema com \"type\": \"object\"",
                    f.nome
                )));
            }
        }

        for nome in &self.permissoes.ferramentas {
            if !ferramentas_vistas.contains(nome) {
                return Err(ErroPacote::Invalido(format!(
                    "falta descrever a ferramenta {}",
                    nome
                )));
            }
        }
        Ok(())
    }
}

/// Lê `pasta/mod.toml`, valida e confere que o wasm existe.
pub fn ler_pasta(pasta: &Path) -> Result<Pacote, ErroPacote> {
    let arq = pasta.join(ARQUIVO);
    let texto = std::fs::read_to_string(&arq)
        .map_err(|e| ErroPacote::Leitura(format!("{}: {}", arq.display(), e)))?;
    let pacote = ler_pacote(&texto)?;
    let wasm = pasta.join(&pacote.wasm);
    if !wasm.exists() {
        return Err(ErroPacote::Invalido(format!(
            "falta o arquivo wasm '{}'",
            pacote.wasm
        )));
    }
    // Um link simbólico dentro da pasta não pode apontar o wasm para fora dela.
    let dentro = match (pasta.canonicalize(), wasm.canonicalize()) {
        (Ok(base), Ok(w)) => w.starts_with(base),
        _ => false,
    };
    if !dentro {
        return Err(ErroPacote::Invalido(format!(
            "o arquivo wasm '{}' fica fora da pasta do mod",
            pacote.wasm
        )));
    }
    Ok(pacote)
}

impl Permissoes {
    fn validar(&self) -> Result<(), ErroPacote> {
        // rede: hosts exatos ou *.dominio, sem "*", sem esquema, sem barra, sem porta
        let mut rede_visto = BTreeSet::new();
        for h in &self.rede {
            if h.is_empty() || h == "*" {
                return Err(ErroPacote::Invalido(format!("rede inválida: '{}'", h)));
            }
            if h.contains("://") || h.contains('/') || h.contains(':') {
                return Err(ErroPacote::Invalido(format!("rede inválida: '{}'", h)));
            }
            if !rede_visto.insert(h.clone()) {
                return Err(ErroPacote::Invalido(format!("rede repetida: '{}'", h)));
            }
            if let Some(resto) = h.strip_prefix("*.") {
                if resto.is_empty() || !dominio_valido(resto) {
                    return Err(ErroPacote::Invalido(format!("rede inválida: '{}'", h)));
                }
            } else if !dominio_valido(h) {
                return Err(ErroPacote::Invalido(format!("rede inválida: '{}'", h)));
            }
        }

        // ler: "projeto:..." ou "mod:...", sem ".."
        let mut ler_visto = BTreeSet::new();
        for c in &self.ler {
            let (prefixo, sub) = if let Some(s) = c.strip_prefix("projeto:") {
                ("projeto", s)
            } else if let Some(s) = c.strip_prefix("mod:") {
                ("mod", s)
            } else {
                return Err(ErroPacote::Invalido(format!(
                    "ler sem prefixo válido: '{}'",
                    c
                )));
            };
            if sub.is_empty() {
                return Err(ErroPacote::Invalido(format!("ler sem subcaminho: '{}'", c)));
            }
            if sub.contains("..") || sub.starts_with('/') || sub.contains('\\') {
                return Err(ErroPacote::Invalido(format!("ler inválido: '{}'", c)));
            }
            if !ler_visto.insert((prefixo, sub)) {
                return Err(ErroPacote::Invalido(format!("ler repetido: '{}'", c)));
            }
        }

        // tela
        let mut tela_visto = BTreeSet::new();
        for t in &self.tela {
            if !LUGARES_TELA.contains(&t.as_str()) {
                return Err(ErroPacote::Invalido(format!("tela inválida: '{}'", t)));
            }
            if !tela_visto.insert(t) {
                return Err(ErroPacote::Invalido(format!("tela repetida: '{}'", t)));
            }
        }

        // comandos
        let mut cmd_visto = BTreeSet::new();
        for c in &self.comandos {
            if !comando_valido(c) {
                return Err(ErroPacote::Invalido(format!(
                    "comando fora do padrão: '{}'",
                    c
                )));
            }
            if !cmd_visto.insert(c) {
                return Err(ErroPacote::Invalido(format!("comando repetido: '{}'", c)));
            }
        }

        // ferramentas: grupo.acao (2 ou 3 segmentos)
        let mut fer_visto = BTreeSet::new();
        for f in &self.ferramentas {
            if !ferramenta_valida(f) {
                return Err(ErroPacote::Invalido(format!(
                    "ferramenta fora do padrão: '{}'",
                    f
                )));
            }
            if !fer_visto.insert(f) {
                return Err(ErroPacote::Invalido(format!(
                    "ferramenta repetida: '{}'",
                    f
                )));
            }
        }

        // memoria_mb
        if let Some(m) = self.memoria_mb {
            if !(1..=512).contains(&m) {
                return Err(ErroPacote::Invalido(format!(
                    "memoria_mb fora do intervalo: {}",
                    m
                )));
            }
        }

        Ok(())
    }

    /// Resumo legível em português, uma frase por permissão.
    pub fn resumo(&self) -> Vec<String> {
        let mut r = Vec::new();
        if !self.rede.is_empty() {
            r.push(format!(
                "acessar a internet só em: {}",
                self.rede.join(", ")
            ));
        }
        for c in &self.ler {
            let (onde, sub) = if let Some(s) = c.strip_prefix("projeto:") {
                ("pasta do projeto", s)
            } else if let Some(s) = c.strip_prefix("mod:") {
                ("pasta do próprio mod", s)
            } else {
                ("", c.as_str())
            };
            r.push(format!("ler arquivos da {}: {}", onde, sub));
        }
        if self.estado {
            r.push("guardar dados entre um uso e outro".into());
        }
        if !self.tela.is_empty() {
            r.push(format!("mostrar na tela: {}", self.tela.join(", ")));
        }
        if !self.comandos.is_empty() {
            r.push(format!(
                "criar os comandos: {}",
                self.comandos
                    .iter()
                    .map(|c| format!("/{}", c))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !self.ferramentas.is_empty() {
            r.push(format!(
                "dar ao agente as ferramentas: {}",
                self.ferramentas.join(", ")
            ));
        }
        if let Some(m) = self.memoria_mb {
            r.push(format!("usar até {} MB de memória", m));
        }
        if r.is_empty() {
            r.push("nenhuma permissão especial".into());
        }
        r
    }

    /// Hash SHA256 hex do JSON, ordenando e deduplicando listas.
    pub fn hash(&self) -> String {
        let mut normalizada = self.clone();
        dedup_sort(&mut normalizada.rede);
        dedup_sort(&mut normalizada.ler);
        dedup_sort(&mut normalizada.tela);
        dedup_sort(&mut normalizada.comandos);
        dedup_sort(&mut normalizada.ferramentas);
        let bytes = serde_json::to_vec(&normalizada).unwrap_or_default();
        let mut h = Sha256::new();
        h.update(&bytes);
        hex::encode(h.finalize())
    }
}

/// Confere se `host` casa algum dos padrões (exatos ou `*.dominio`), sem diferença de maiúsculas.
pub fn host_permitido(padroes: &[String], host: &str) -> bool {
    let host_min = host.to_ascii_lowercase();
    for p in padroes {
        let p_min = p.to_ascii_lowercase();
        if let Some(sufixo) = p_min.strip_prefix("*.") {
            if host_min.ends_with(sufixo) {
                let antes = &host_min[..host_min.len() - sufixo.len()];
                if antes.ends_with('.') && antes.len() > 1 {
                    return true;
                }
            }
        } else if p_min == host_min {
            return true;
        }
    }
    false
}

// --- helpers ---

fn nome_valido(s: &str) -> bool {
    if s.len() < 3 || s.len() > 40 {
        return false;
    }
    let mut it = s.chars();
    let primeira = match it.next() {
        Some(c) if c.is_ascii_lowercase() => c,
        _ => return false,
    };
    let _ = primeira;
    for c in it {
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return false;
        }
    }
    true
}

fn comando_valido(s: &str) -> bool {
    if s.is_empty() || s.len() > 32 {
        return false;
    }
    let mut it = s.chars();
    match it.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    for c in it {
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return false;
        }
    }
    true
}

fn segmento_ferramenta(s: &str) -> bool {
    if s.is_empty() || s.len() > 32 {
        return false;
    }
    let mut it = s.chars();
    match it.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    for c in it {
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
            return false;
        }
    }
    true
}

fn ferramenta_valida(s: &str) -> bool {
    let partes: Vec<&str> = s.split('.').collect();
    if partes.len() < 2 || partes.len() > 3 {
        return false;
    }
    partes.iter().all(|p| segmento_ferramenta(p))
}

fn dominio_valido(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    for parte in s.split('.') {
        if parte.is_empty() {
            return false;
        }
        for (i, c) in parte.chars().enumerate() {
            if c.is_ascii_alphanumeric() {
                continue;
            }
            if c == '-' && i > 0 && i < parte.len() - 1 {
                continue;
            }
            return false;
        }
    }
    true
}

fn validar_caminho_relativo(c: &str, campo: &str) -> Result<(), ErroPacote> {
    if c.is_empty() {
        return Err(ErroPacote::Invalido(format!("{} vazio", campo)));
    }
    if c.contains("..") || c.starts_with('/') || c.contains('\\') {
        return Err(ErroPacote::Invalido(format!("{} inválido: '{}'", campo, c)));
    }
    let p = PathBuf::from(c);
    if p.is_absolute() {
        return Err(ErroPacote::Invalido(format!("{} absoluto: '{}'", campo, c)));
    }
    // `Path::components` some com os "." do meio: confere os pedaços do texto também.
    if c.split('/').any(|x| x.is_empty() || x == ".")
        || !p
            .components()
            .all(|x| matches!(x, std::path::Component::Normal(_)))
    {
        return Err(ErroPacote::Invalido(format!("{} inválido: '{}'", campo, c)));
    }
    Ok(())
}

fn validar_recursos(r: &Recursos) -> Result<(), ErroPacote> {
    for lista in [&r.skills, &r.subagentes, &r.mcp, &r.temas, &r.estilos] {
        let mut visto = BTreeSet::new();
        for c in lista {
            validar_caminho_relativo(c, "recurso")?;
            if !visto.insert(c) {
                return Err(ErroPacote::Invalido(format!("recurso repetido: '{}'", c)));
            }
        }
    }
    Ok(())
}

fn validar_ganchos(gs: &[GanchoMod]) -> Result<(), ErroPacote> {
    let mut nomes = BTreeSet::new();
    for g in gs {
        if g.nome.is_empty() {
            return Err(ErroPacote::Invalido("gancho sem nome".into()));
        }
        if !EVENTOS_VALIDOS.contains(&g.evento.as_str()) {
            return Err(ErroPacote::Invalido(format!(
                "evento de gancho inválido: '{}'",
                g.evento
            )));
        }
        if !nomes.insert(&g.nome) {
            return Err(ErroPacote::Invalido(format!(
                "nome de gancho repetido: '{}'",
                g.nome
            )));
        }
        let aceita_ferramentas = EVENTOS_COM_FERRAMENTAS.contains(&g.evento.as_str());
        if !g.ferramentas.is_empty() && !aceita_ferramentas {
            return Err(ErroPacote::Invalido(format!(
                "gancho '{}' não aceita lista de ferramentas",
                g.evento
            )));
        }
        if let Some(t) = g.tempo_limite_s {
            if !(1..=60).contains(&t) {
                return Err(ErroPacote::Invalido(format!(
                    "tempo_limite_s fora do intervalo: {}",
                    t
                )));
            }
        }
    }
    Ok(())
}

fn dedup_sort<T: Ord>(v: &mut Vec<T>) {
    v.sort();
    v.dedup();
}

#[cfg(test)]
mod testes {
    use super::*;

    const MINIMO: &str = r#"
api = 1
nome = "meu-mod"
versao = 1
"#;

    #[test]
    fn minimo_valido() {
        let p = ler_pacote(MINIMO).expect("mínimo deveria validar");
        assert_eq!(p.nome, "meu-mod");
        assert_eq!(p.wasm, "mod.wasm");
        assert!(p.permissoes.rede.is_empty());
    }

    #[test]
    fn invalido_nome() {
        let t = "api = 1\nnome = \"_ruim\"\nversao = 1\n";
        let err = ler_pacote(t).unwrap_err();
        match err {
            ErroPacote::Invalido(_) => {}
            _ => panic!("esperava Invalido, veio {:?}", err),
        }
    }

    #[test]
    fn api_nova() {
        let t = "api = 99\nnome = \"ok\"\nversao = 1\n";
        let err = ler_pacote(t).unwrap_err();
        match err {
            ErroPacote::ApiNova {
                pedida: 99,
                atual: API_ATUAL,
            } => {}
            _ => panic!("esperava ApiNova, veio {:?}", err),
        }
    }

    #[test]
    fn hash_independe_de_ordem() {
        let mut a = Permissoes {
            rede: vec!["b.com".into(), "a.com".into()],
            tela: vec!["faixa".into(), "painel".into()],
            ..Default::default()
        };
        let b = Permissoes {
            rede: vec!["a.com".into(), "b.com".into()],
            tela: vec!["painel".into(), "faixa".into()],
            ..Default::default()
        };
        assert_eq!(a.hash(), b.hash());
        a.comandos.push("hora".into());
        assert_ne!(a.hash(), b.hash());
    }
}

#[cfg(test)]
mod testes_comando {
    use super::*;

    fn toml_comando(descricao: &str) -> String {
        format!(
            "api = 1\nnome = \"exemplo\"\nversao = 1\nwasm = \"mod.wasm\"\n\
             [permissoes]\ncomandos = [\"oi\"]\nferramentas = [\"grupo.acao\"]\n\n\
             [[comando]]\nnome = \"oi\"\ndescricao = \"{}\"\n\n\
             [[ferramenta]]\nnome = \"grupo.acao\"\ndescricao = \"faz a acao\"\n",
            descricao
        )
    }

    #[test]
    fn aceita_comando_e_ferramenta_validos() {
        let texto = toml_comando("diz oi");
        let p = ler_pacote(&texto).expect("deveria ser válido");
        assert_eq!(p.comando.len(), 1);
        assert_eq!(p.ferramenta.len(), 1);
        assert_eq!(
            p.ferramenta[0].esquema,
            "{\"type\":\"object\",\"properties\":{}}"
        );
    }

    #[test]
    fn rejeita_ferramenta_fora_das_permissoes() {
        let texto =
            toml_comando("diz oi").replace("nome = \"grupo.acao\"", "nome = \"outro.acao\"");
        let erro = ler_pacote(&texto).expect_err("deveria falhar");
        assert!(
            matches!(erro, ErroPacote::Invalido(ref m) if m.contains("não está nas permissões"))
        );
    }

    #[test]
    fn rejeita_ferramenta_sem_descricao() {
        let mut texto = toml_comando("diz oi");
        texto = texto.replace("descricao = \"faz a acao\"\n", "");
        let erro = ler_pacote(&texto).expect_err("deveria falhar");
        // Sem o campo, o TOML nem é lido (campo obrigatório).
        assert!(
            matches!(erro, ErroPacote::Ilegivel(_)),
            "erro inesperado: {:?}",
            erro
        );
    }

    #[test]
    fn rejeita_esquema_que_nao_e_objeto() {
        let mut texto = toml_comando("diz oi");
        texto.push_str("esquema = \"[1,2]\"\n");
        let erro = ler_pacote(&texto).expect_err("deveria falhar");
        assert!(
            matches!(erro, ErroPacote::Invalido(ref m) if m.contains("não é um objeto")),
            "erro inesperado: {:?}",
            erro
        );
    }

    #[test]
    fn rejeita_esquema_com_type_string() {
        let mut texto = toml_comando("diz oi");
        texto.push_str("esquema = \"{\\\"type\\\":\\\"string\\\"}\"\n");
        let erro = ler_pacote(&texto).expect_err("deveria falhar");
        assert!(
            matches!(erro, ErroPacote::Invalido(ref m) if m.contains("type")),
            "erro inesperado: {:?}",
            erro
        );
    }

    #[test]
    fn rejeita_ferramenta_com_descricao_vazia() {
        let texto =
            toml_comando("diz oi").replace("descricao = \"faz a acao\"", "descricao = \"\"");
        let erro = ler_pacote(&texto).expect_err("deveria falhar");
        assert!(matches!(erro, ErroPacote::Invalido(ref m) if m.contains("descrição vazia")));
    }

    #[test]
    fn rejeita_ferramenta_das_permissoes_sem_bloco() {
        let texto = toml_comando("diz oi").replace(
            "ferramentas = [\"grupo.acao\"]",
            "ferramentas = [\"grupo.acao\", \"grupo.outra\"]",
        );
        let erro = ler_pacote(&texto).expect_err("deveria falhar");
        assert!(matches!(erro, ErroPacote::Invalido(ref m) if m.contains("falta descrever")));
    }

    #[test]
    fn rejeita_comando_fora_das_permissoes() {
        let texto = toml_comando("diz oi").replace(
            "[[comando]]\nnome = \"oi\"",
            "[[comando]]\nnome = \"tchau\"",
        );
        let erro = ler_pacote(&texto).expect_err("deveria falhar");
        assert!(
            matches!(erro, ErroPacote::Invalido(ref m) if m.contains("não está nas permissões"))
        );
    }
}
