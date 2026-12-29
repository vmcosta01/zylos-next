//! Mapa de quem chama quem no repositório, com arquivo e linha de cada ligação.

#![forbid(unsafe_code)]

mod ling_classes;
mod ling_outras;
mod ling_rust;
mod resolver;

pub mod atualizar;
pub mod caminho;
pub mod empacotar;
pub mod explicacao;
pub mod impacto;
pub mod impacto_docs;
pub mod lote;
pub mod manual;
pub mod pagina;
pub mod partes;
pub mod ranking;
pub mod relevancia;
pub mod reversa;
pub mod sentido;
pub mod simbolo;
mod tipos;
pub use impacto::*;

use std::sync::OnceLock;

/// Impressão do leitor (extratores, resolvedor e versões das gramáticas): muda sozinha
/// quando o código deles muda.
pub fn versao_do_leitor() -> &'static str {
    static VERSAO: OnceLock<String> = OnceLock::new();
    VERSAO.get_or_init(|| {
        let mut h: u64 = 0xcbf29ce484222325;
        for texto in [
            include_str!("ling_rust.rs"),
            include_str!("ling_outras.rs"),
            include_str!("ling_classes.rs"),
            include_str!("resolver.rs"),
            include_str!("lib.rs"),
            include_str!("partes.rs"),
            include_str!("../Cargo.toml"),
        ] {
            for b in texto.bytes() {
                if b == b'\r' {
                    continue;
                }
                h ^= u64::from(b);
                h = h.wrapping_mul(0x100000001b3);
            }
        }
        format!("{h:016x}")
    })
}

use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

/// Linguagens suportadas pelo grafo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Linguagem {
    /// Rust.
    Rust,
    /// Python.
    Python,
    /// TypeScript.
    TypeScript,
    /// TSX (TypeScript com JSX).
    Tsx,
    /// JavaScript.
    JavaScript,
    /// Go.
    Go,
    /// Java.
    Java,
    /// C#.
    CSharp,
    /// Kotlin.
    Kotlin,
    /// PHP.
    Php,
}

impl Linguagem {
    /// Descobre a linguagem pela extensão do arquivo.
    pub fn da_extensao(ext: &str) -> Option<Self> {
        match ext {
            "rs" => Some(Linguagem::Rust),
            "py" => Some(Linguagem::Python),
            "ts" | "mts" | "cts" => Some(Linguagem::TypeScript),
            "tsx" => Some(Linguagem::Tsx),
            "js" | "jsx" | "mjs" | "cjs" => Some(Linguagem::JavaScript),
            "go" => Some(Linguagem::Go),
            "java" => Some(Linguagem::Java),
            "cs" => Some(Linguagem::CSharp),
            "kt" | "kts" => Some(Linguagem::Kotlin),
            "php" => Some(Linguagem::Php),
            _ => None,
        }
    }
}

/// Tipo de símbolo encontrado na árvore sintática.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoSimbolo {
    /// Função livre.
    Funcao,
    /// Método dentro de impl ou classe.
    Metodo,
    /// Struct de Rust.
    Struct,
    /// Enum de Rust.
    Enum,
    /// Trait de Rust.
    Trait,
    /// Alias de tipo (`type`).
    Tipo,
    /// Classe de Python, TS ou JS.
    Classe,
    /// Interface de TypeScript.
    Interface,
    /// Módulo sintético de arquivo ou `mod` de Rust.
    Modulo,
    /// Constante.
    Constante,
    /// Macro de Rust.
    Macro,
}

/// Tipo de aresta do grafo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoAresta {
    /// Uma chamada de função ou método.
    Chama,
    /// Um tipo usado em assinatura ou anotação.
    UsaTipo,
    /// Um impl de trait ou herança de interface.
    Implementa,
}

/// Confiança na resolução de um uso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confianca {
    /// Único candidato no mesmo arquivo ou caminho qualificado.
    Alta,
    /// Único candidato no repositório.
    Media,
    /// Vários candidatos possíveis.
    Baixa,
}

/// Erro do grafo.
#[derive(Debug, thiserror::Error)]
pub enum ErroGrafo {
    /// Erro de leitura de arquivo ou pasta.
    #[error("erro de E/S: {0}")]
    Io(String),
    /// Linguagem não suportada ou consulta falhou.
    #[error("erro de linguagem: {0}")]
    Linguagem(String),
}

/// Definição achada num arquivo, sem id ainda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SimboloCru {
    /// Nome do símbolo.
    pub nome: String,
    /// Tipo do símbolo.
    pub tipo: TipoSimbolo,
    /// Linha inicial, começando em 1.
    pub linha: usize,
    /// Linha final, inclusive.
    pub linha_fim: usize,
    /// Dono que contém, como `Conta` num impl ou classe.
    pub dono: Option<String>,
}

/// Uso achado num arquivo: chamada, tipo usado ou impl de trait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UsoCru {
    /// Último segmento do alvo: `d` em `m::d()`, `depositar` em `c.depositar()`.
    pub nome_alvo: String,
    /// Qualificador: `m` em `m::d()`, `Conta` em `Conta::novo()`, `self` em `self.f()`.
    /// Para `x.f()` só quando o objeto é `self` ou `this`; senão nenhum.
    pub qualificador: Option<String>,
    /// Verdadeiro se foi chamada com ponto.
    pub metodo: bool,
    /// Tipo de aresta gerada.
    pub tipo: TipoAresta,
    /// Linha do uso, começando em 1.
    pub linha: usize,
}

/// Símbolo definido no repositório, com id e posição.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SimboloNodo {
    /// Id sequencial dentro do grafo.
    pub id: usize,
    /// Nome do símbolo.
    pub nome: String,
    /// Tipo do símbolo.
    pub tipo: TipoSimbolo,
    /// Caminho relativo, com `/`.
    pub arquivo: String,
    /// Linha inicial, começando em 1.
    pub linha: usize,
    /// Linha final, inclusive.
    pub linha_fim: usize,
    /// Dono que contém: impl, classe ou módulo.
    pub dono: Option<String>,
}

/// Aresta do grafo, com a evidência do uso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArestaEvidencia {
    /// Id do símbolo que contém o uso.
    pub de: usize,
    /// Candidatos resolvidos; vazio significa alvo de fora do repositório.
    pub para: Vec<usize>,
    /// Nome do alvo do uso.
    pub nome_alvo: String,
    /// Tipo da aresta.
    pub tipo: TipoAresta,
    /// Arquivo do uso.
    pub arquivo: String,
    /// Linha do uso, começando em 1.
    pub linha: usize,
    /// Linha do texto, aparada, com até 160 caracteres.
    pub trecho: String,
    /// Confiança da resolução.
    pub confianca: Confianca,
}

/// Grafo de chamadas do repositório.
#[derive(Debug, Clone, Serialize)]
pub struct GrafoCodigo {
    /// Todos os símbolos, por id.
    pub simbolos: Vec<SimboloNodo>,
    /// Todas as arestas.
    pub arestas: Vec<ArestaEvidencia>,
    /// Quantidade de arquivos lidos com sucesso.
    pub arquivos_lidos: usize,
    /// Arquivos pulados, com o motivo.
    pub arquivos_pulados: Vec<(String, String)>,
}

/// Opções de construção do grafo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpcoesGrafo {
    /// Limite de arquivos lidos.
    pub max_arquivos: usize,
    /// Tamanho máximo de um arquivo, em bytes.
    pub max_bytes_arquivo: u64,
    /// Nomes de pastas ignoradas na caminhada.
    pub ignoradas: Vec<String>,
}

impl Default for OpcoesGrafo {
    fn default() -> Self {
        OpcoesGrafo {
            max_arquivos: 5000,
            max_bytes_arquivo: 1024 * 1024,
            ignoradas: [
                ".git",
                "target",
                "node_modules",
                "dist",
                "build",
                ".venv",
                "venv",
                "__pycache__",
                "vendor",
                ".next",
                ".zylos",
                // Código antigo guardado só para consulta (convenção do zylos): duplicaria
                // símbolos e criaria ligações falsas.
                "arquivo",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        }
    }
}

/// Corta um trecho por caracteres, com até 160.
fn aparar(linha: &str) -> String {
    linha.trim().chars().take(160).collect()
}

/// O símbolo mais interno entre `ids` (de um só arquivo) que contém a linha, sem o
/// sintético de módulo (o último de `ids`). Menor faixa ganha; empate, o que começa depois.
fn mais_interno_entre(simbolos: &[SimboloNodo], ids: &[usize], linha: usize) -> Option<usize> {
    let reais = &ids[..ids.len().saturating_sub(1)];
    reais
        .iter()
        .map(|&i| &simbolos[i])
        .filter(|s| s.linha <= linha && linha <= s.linha_fim)
        .min_by_key(|s| (s.linha_fim - s.linha, std::cmp::Reverse(s.linha)))
        .map(|s| s.id)
}

impl GrafoCodigo {
    /// Constrói o grafo andando pelo repositório em `raiz`.
    pub fn construir(raiz: &Path, opcoes: &OpcoesGrafo) -> Result<Self, ErroGrafo> {
        Self::construir_com_textos(raiz, opcoes).map(|(g, _)| g)
    }

    /// Como [`Self::construir`], e devolve também o texto de cada arquivo lido, para quem
    /// busca no texto não ler o disco outra vez.
    pub fn construir_com_textos(
        raiz: &Path,
        opcoes: &OpcoesGrafo,
    ) -> Result<(Self, Vec<(String, String)>), ErroGrafo> {
        let mut textos: Vec<(String, String)> = Vec::new();
        let mut pulados: Vec<(String, String)> = Vec::new();
        Self::andar(raiz, raiz, opcoes, &mut textos, &mut pulados)?;
        let mut grafo = Self::de_textos(&textos);
        grafo.arquivos_pulados.extend(pulados);
        Ok((grafo, textos))
    }

    /// Caminhada recursiva e ordenada, pulando ignoradas e links simbólicos.
    fn andar(
        raiz: &Path,
        pasta: &Path,
        opcoes: &OpcoesGrafo,
        textos: &mut Vec<(String, String)>,
        pulados: &mut Vec<(String, String)>,
    ) -> Result<(), ErroGrafo> {
        if textos.len() >= opcoes.max_arquivos {
            return Ok(());
        }
        let entradas = fs::read_dir(pasta)
            .map_err(|e| ErroGrafo::Io(format!("{}: {}", pasta.display(), e)))?;
        let mut entradas: Vec<_> = entradas.filter_map(|e| e.ok()).collect();
        entradas.sort_by_key(|e| e.file_name());
        for entrada in entradas {
            if textos.len() >= opcoes.max_arquivos {
                return Ok(());
            }
            let caminho = entrada.path();
            let nome = entrada.file_name().to_string_lossy().to_string();
            let rel = caminho
                .strip_prefix(raiz)
                .unwrap_or(&caminho)
                .to_string_lossy()
                .replace('\\', "/");
            let tipo = match entrada.file_type() {
                Ok(t) => t,
                Err(e) => {
                    pulados.push((rel, format!("falha ao ler metadados: {}", e)));
                    continue;
                }
            };
            if tipo.is_symlink() {
                pulados.push((rel.clone(), "link simbólico".to_string()));
                continue;
            }
            if tipo.is_dir() {
                if opcoes.ignoradas.contains(&nome) {
                    pulados.push((rel, "pasta ignorada".to_string()));
                    continue;
                }
                Self::andar(raiz, &caminho, opcoes, textos, pulados)?;
                continue;
            }
            let ext = caminho
                .extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default();
            if Linguagem::da_extensao(&ext).is_none() {
                continue;
            }
            let meta = match entrada.metadata() {
                Ok(m) => m,
                Err(e) => {
                    pulados.push((rel, format!("falha ao ler metadados: {}", e)));
                    continue;
                }
            };
            if meta.len() > opcoes.max_bytes_arquivo {
                pulados.push((rel, "arquivo grande demais".to_string()));
                continue;
            }
            let bytes = match fs::read(&caminho) {
                Ok(b) => b,
                Err(e) => {
                    pulados.push((rel, format!("falha ao ler: {}", e)));
                    continue;
                }
            };
            match String::from_utf8(bytes) {
                Ok(texto) => textos.push((rel, texto)),
                Err(_) => pulados.push((rel, "não é UTF-8".to_string())),
            }
        }
        Ok(())
    }

    /// Constrói o grafo de textos em memória: (caminho relativo, texto).
    pub fn de_textos(arquivos: &[(String, String)]) -> Self {
        let mut simbolos: Vec<SimboloNodo> = Vec::new();
        // (índice do arquivo em `arquivos`, posição do uso nele, uso)
        let mut usos: Vec<(usize, usize, UsoCru)> = Vec::new();
        // por arquivo: ids dos seus símbolos (o sintético é o último)
        let mut por_arquivo: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut lidos = 0usize;
        let mut tipagens: Vec<(&str, tipos::Tipagem)> = Vec::new();
        let mut pulados: Vec<(String, String)> = Vec::new();
        for (ia, (arquivo, texto)) in arquivos.iter().enumerate() {
            let ext = arquivo.rsplit('.').next().unwrap_or_default();
            let extraido = match Linguagem::da_extensao(ext) {
                Some(Linguagem::Rust) => ling_rust::extrair_rust(texto).map(|(s, u, tipagem)| {
                    tipagens.push((arquivo.as_str(), tipagem));
                    (s, u)
                }),
                Some(Linguagem::Python) => ling_outras::extrair_python(texto),
                Some(Linguagem::TypeScript) => ling_outras::extrair_typescript(texto, false),
                Some(Linguagem::Tsx) => ling_outras::extrair_typescript(texto, true),
                Some(Linguagem::JavaScript) => ling_outras::extrair_javascript(texto),
                Some(Linguagem::Go) => ling_outras::extrair_go(texto),
                Some(
                    l @ (Linguagem::Java | Linguagem::CSharp | Linguagem::Kotlin | Linguagem::Php),
                ) => ling_classes::extrair(l, texto),
                None => {
                    pulados.push((arquivo.clone(), "extensão desconhecida".to_string()));
                    continue;
                }
            };
            let (cru, cru_usos) = match extraido {
                Ok(v) => v,
                Err(e) => {
                    pulados.push((arquivo.clone(), e.to_string()));
                    continue;
                }
            };
            let ids = por_arquivo.entry(ia).or_default();
            for s in cru {
                ids.push(simbolos.len());
                simbolos.push(SimboloNodo {
                    id: simbolos.len(),
                    nome: s.nome,
                    tipo: s.tipo,
                    arquivo: arquivo.clone(),
                    linha: s.linha,
                    linha_fim: s.linha_fim,
                    dono: s.dono,
                });
            }
            ids.push(simbolos.len());
            simbolos.push(SimboloNodo {
                id: simbolos.len(),
                nome: arquivo.clone(),
                tipo: TipoSimbolo::Modulo,
                arquivo: arquivo.clone(),
                linha: 1,
                linha_fim: texto.lines().count().max(1),
                dono: None,
            });
            usos.extend(cru_usos.into_iter().enumerate().map(|(i, u)| (ia, i, u)));
            lidos += 1;
        }
        // Candidatos por nome: o resolvedor só olha símbolos com o mesmo nome.
        let mut por_nome: HashMap<&str, Vec<SimboloNodo>> = HashMap::new();
        for s in &simbolos {
            por_nome.entry(s.nome.as_str()).or_default().push(s.clone());
        }
        let traits: HashSet<(&str, &str)> = simbolos
            .iter()
            .filter(|s| matches!(s.tipo, TipoSimbolo::Trait | TipoSimbolo::Interface))
            .map(|s| (s.arquivo.as_str(), s.nome.as_str()))
            .collect();
        let mut arestas: Vec<ArestaEvidencia> = Vec::new();
        // Chave inclui os alvos: `Arc::new(Conta::new())` tem dois `new` na mesma linha.
        let mut vistas: HashSet<(usize, String, usize, TipoAresta, Vec<usize>)> = HashSet::new();
        let mut linhas_cache: HashMap<usize, Vec<&str>> = HashMap::new();
        let tipos = tipos::Tipos::novo(&simbolos, &tipagens);
        let receptores: HashMap<&str, _> = tipagens
            .iter()
            .map(|(arquivo, t)| (*arquivo, &t.receptores))
            .collect();
        for (ia, posicao, uso) in &usos {
            let ids = por_arquivo.get(ia).map(Vec::as_slice).unwrap_or_default();
            let Some(&sintetico) = ids.last() else {
                continue;
            };
            let de = mais_interno_entre(&simbolos, ids, uso.linha).unwrap_or(sintetico);
            let linhas = linhas_cache
                .entry(*ia)
                .or_insert_with(|| arquivos[*ia].1.lines().collect());
            let trecho = aparar(
                linhas
                    .get(uso.linha.saturating_sub(1))
                    .copied()
                    .unwrap_or(""),
            );
            let candidatos = por_nome
                .get(uso.nome_alvo.as_str())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let arquivo = arquivos[*ia].0.as_str();
            let receptor = receptores
                .get(arquivo)
                .and_then(|r| r.get(posicao))
                .and_then(|tipo| tipos.dono(tipo, arquivo));
            let (mut para, confianca) =
                resolver::resolver_com_traits(candidatos, &simbolos[de], uso, &traits, receptor);
            // Recursão direta do próprio símbolo não vira aresta, nem entre vários candidatos.
            if uso.tipo == TipoAresta::Chama && para.contains(&de) {
                para.retain(|p| *p != de);
                if para.is_empty() {
                    continue;
                }
            }
            if !vistas.insert((de, uso.nome_alvo.clone(), uso.linha, uso.tipo, para.clone())) {
                continue;
            }
            arestas.push(ArestaEvidencia {
                de,
                para,
                nome_alvo: uso.nome_alvo.clone(),
                tipo: uso.tipo,
                arquivo: arquivos[*ia].0.clone(),
                linha: uso.linha,
                trecho,
                confianca,
            });
        }
        GrafoCodigo {
            simbolos,
            arestas,
            arquivos_lidos: lidos,
            arquivos_pulados: pulados,
        }
    }

    /// Busca por nome exato ou por `Dono::nome`.
    pub fn buscar(&self, nome: &str) -> Vec<&SimboloNodo> {
        let mut achados: Vec<&SimboloNodo> =
            self.simbolos.iter().filter(|s| s.nome == nome).collect();
        if let Some((dono, nome_curto)) = nome.rsplit_once("::") {
            for s in &self.simbolos {
                if s.nome == nome_curto && s.dono.as_deref() == Some(dono) && !achados.contains(&s)
                {
                    achados.push(s);
                }
            }
        }
        achados
    }

    /// Arestas cujo alvo inclui `id`.
    pub fn chamadores(&self, id: usize) -> Vec<&ArestaEvidencia> {
        self.arestas
            .iter()
            .filter(|a| a.para.contains(&id))
            .collect()
    }

    /// Arestas que saem de `id`.
    pub fn chamados(&self, id: usize) -> Vec<&ArestaEvidencia> {
        self.arestas.iter().filter(|a| a.de == id).collect()
    }

    /// Símbolo mais interno que contém a linha, ignorando o módulo sintético
    /// quando houver outro candidato.
    pub fn simbolo_na_linha(&self, arquivo: &str, linha: usize) -> Option<&SimboloNodo> {
        let faixas: Vec<&SimboloNodo> = self
            .simbolos
            .iter()
            .filter(|s| s.arquivo == arquivo && linha >= s.linha && linha <= s.linha_fim)
            .collect();
        let nao_sinteticos: Vec<&&SimboloNodo> = faixas
            .iter()
            .filter(|s| s.tipo != TipoSimbolo::Modulo)
            .collect();
        let candidatos: Vec<&SimboloNodo> = if nao_sinteticos.is_empty() {
            faixas
        } else {
            nao_sinteticos.into_iter().copied().collect()
        };
        candidatos
            .into_iter()
            .min_by_key(|s| (s.linha_fim - s.linha, std::cmp::Reverse(s.linha)))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    #[test]
    fn extensao_reconhece_linguagens() {
        assert_eq!(Linguagem::da_extensao("rs"), Some(Linguagem::Rust));
        assert_eq!(Linguagem::da_extensao("py"), Some(Linguagem::Python));
        assert_eq!(Linguagem::da_extensao("ts"), Some(Linguagem::TypeScript));
        assert_eq!(Linguagem::da_extensao("mts"), Some(Linguagem::TypeScript));
        assert_eq!(Linguagem::da_extensao("cts"), Some(Linguagem::TypeScript));
        assert_eq!(Linguagem::da_extensao("tsx"), Some(Linguagem::Tsx));
        assert_eq!(Linguagem::da_extensao("js"), Some(Linguagem::JavaScript));
        assert_eq!(Linguagem::da_extensao("jsx"), Some(Linguagem::JavaScript));
        assert_eq!(Linguagem::da_extensao("mjs"), Some(Linguagem::JavaScript));
        assert_eq!(Linguagem::da_extensao("cjs"), Some(Linguagem::JavaScript));
        assert_eq!(Linguagem::da_extensao("go"), Some(Linguagem::Go));
        assert_eq!(Linguagem::da_extensao("txt"), None);
    }

    fn simbolo(id: usize, nome: &str, tipo: TipoSimbolo, linha: usize, fim: usize) -> SimboloNodo {
        SimboloNodo {
            id,
            nome: nome.to_string(),
            tipo,
            arquivo: "a.rs".to_string(),
            linha,
            linha_fim: fim,
            dono: None,
        }
    }

    #[test]
    fn linha_interna_prefere_o_mais_interno() {
        let grafo = GrafoCodigo {
            simbolos: vec![
                simbolo(0, "a.rs", TipoSimbolo::Modulo, 1, 40),
                simbolo(1, "externa", TipoSimbolo::Funcao, 2, 30),
                simbolo(2, "interna", TipoSimbolo::Funcao, 10, 20),
            ],
            arestas: Vec::new(),
            arquivos_lidos: 1,
            arquivos_pulados: Vec::new(),
        };
        assert_eq!(grafo.simbolo_na_linha("a.rs", 15).map(|s| s.id), Some(2));
        assert_eq!(grafo.simbolo_na_linha("a.rs", 5).map(|s| s.id), Some(1));
        assert_eq!(grafo.simbolo_na_linha("a.rs", 35).map(|s| s.id), Some(0));
        assert_eq!(grafo.simbolo_na_linha("a.rs", 50), None);
    }

    #[test]
    fn construir_ignora_pasta_target() {
        let temp = tempfile::tempdir().expect("tempdir em teste");
        let raiz = temp.path();
        fs::create_dir_all(raiz.join("target/debug")).expect("pasta em teste");
        fs::write(raiz.join("target/debug/x.rs"), "fn x() {}").expect("arquivo em teste");
        fs::write(raiz.join("main.rs"), "fn main() {}").expect("arquivo em teste");
        let grafo = GrafoCodigo::construir(raiz, &OpcoesGrafo::default()).expect("grafo em teste");
        assert_eq!(grafo.arquivos_lidos, 1);
        assert!(grafo.simbolos.iter().any(|s| s.nome == "main"));
        assert!(grafo
            .simbolos
            .iter()
            .all(|s| !s.arquivo.starts_with("target/")));
    }
}
