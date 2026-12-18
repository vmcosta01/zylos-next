//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Representação da pasta virtual `dist` montada a partir do JSON de entrada.
#[derive(Debug, Clone)]
pub struct Dist {
    /// Mapa ordenado de caminhos relativos (normalizados com '/') para conteúdo de texto.
    arquivos: BTreeMap<String, String>,
}

impl Dist {
    /// Valida e constrói o `Dist` reproduzindo exatamente as checagens e mensagens do adaptador Python.
    pub fn de(d: &Map<String, Value>) -> Result<Dist, PyErr> {
        let arquivos_val = match d.get("arquivos") {
            Some(v) => v,
            None => return Err(err("EntradaInvalidaError", "arquivos precisa ser objeto")),
        };

        let obj = match arquivos_val.as_object() {
            Some(o) => o,
            None => return Err(err("EntradaInvalidaError", "arquivos precisa ser objeto")),
        };

        // Primeira passada: validação de chave e valor (ordem do iterador do Map, que é BTreeMap/ordenada)
        // O adaptador Python itera sobre dict.items(). Em Python 3.7+ dicts mantêm ordem de inserção.
        // Como recebemos serde_json::Map (que pode ser BTreeMap ou IndexMap), assumimos aqui que a ordem
        // de iteração deste mapa é a ordem relevante para os erros de validação de tipo/caminho.
        for (rel, val) in obj.iter() {
            if !caminho_ok(rel) {
                return Err(err(
                    "EntradaInvalidaError",
                    &format!("caminho inválido: {}", repr_str(rel)),
                ));
            }
            if !val.is_string() {
                return Err(err(
                    "EntradaInvalidaError",
                    &format!("conteúdo de {} precisa ser texto", repr_str(rel)),
                ));
            }
        }

        // Segunda passada: montagem e verificação de conflito arquivo/pasta.
        // Reproduzimos a lógica do loop de escrita do Python: makedirs(dirname) + open(write).
        let mut dist_map = BTreeMap::new();
        // Rastreamento de diretórios criados implicitamente pelos arquivos já processados
        let mut dirs_criados: BTreeMap<String, bool> = BTreeMap::new();

        for (rel, val) in obj.iter() {
            let texto = val.as_str().unwrap();
            let rel_norm = normalizar_rel(rel);

            // Verifica se o caminho atual colide com um diretório já criado por um arquivo anterior
            // Ex: "a/b.html" veio antes, criou dir "a". Agora vem "a". "a" é prefixo de "a/b.html"? Não, "a" == "a".
            // Na verdade, se "a/b.html" veio antes, "a" existe como dir. Tentar criar arquivo "a" falha.
            if dirs_criados.contains_key(&rel_norm) {
                // divergência conhecida
                return Err(err(
                    "EntradaInvalidaError",
                    &format!("caminho inválido: {}", repr_str(rel)),
                ));
            }

            // Verifica se algum componente intermediário do caminho atual já existe como arquivo
            // Ex: "a" veio antes (é arquivo). Agora vem "a/b.html". dirname é "a". "a" é arquivo? Sim. Falha.
            let partes: Vec<&str> = rel_norm.split('/').collect();
            let mut acumulado = String::new();
            let mut conflito = false;
            for (i, parte) in partes.iter().enumerate() {
                if i > 0 {
                    acumulado.push('/');
                }
                acumulado.push_str(parte);

                // Se não é o último componente, é um diretório implícito
                if i < partes.len() - 1 {
                    if dist_map.contains_key(&acumulado) {
                        // Um arquivo anterior ocupa este caminho intermediário
                        // divergência conhecida
                        // O Python daria NotADirectoryError ou FileExistsError no makedirs/open.
                        // Mapeamos para EntradaInvalidaError conforme especificado.
                        return Err(err(
                            "EntradaInvalidaError",
                            &format!("caminho inválido: {}", repr_str(rel)),
                        ));
                    }
                    dirs_criados.insert(acumulado.clone(), true);
                } else {
                    // Último componente: é o arquivo propriamente dito
                    // Já verificamos acima se ele colide com um dir criado anteriormente
                    if dirs_criados.contains_key(&acumulado) {
                        // divergência conhecida
                        return Err(err(
                            "EntradaInvalidaError",
                            &format!("caminho inválido: {}", repr_str(rel)),
                        ));
                    }
                }
            }

            dist_map.insert(rel_norm, texto.to_string());
        }

        Ok(Dist { arquivos: dist_map })
    }

    /// Verifica existência (arquivo ou pasta implícita) relativa a dist.
    /// Caminhos "../X" referem-se a um nível acima de dist (o adaptador aceita esse único nível).
    pub fn existe(&self, rel: &str) -> bool {
        let norm = normalizar_rel(rel);
        if norm == ".." {
            return false;
        }
        self.e_arquivo_interno(&norm) || self.e_pasta_interno(&norm)
    }

    /// Verifica se é arquivo existente na dist virtual.
    pub fn e_arquivo(&self, rel: &str) -> bool {
        let norm = normalizar_rel(rel);
        if norm.starts_with("../") || norm == ".." {
            return false;
        }
        self.e_arquivo_interno(&norm)
    }

    /// Verifica se é pasta (diretório implícito pelos caminhos dos arquivos).
    pub fn e_pasta(&self, rel: &str) -> bool {
        let norm = normalizar_rel(rel);
        if norm.starts_with("../") || norm == ".." {
            return false;
        }
        self.e_pasta_interno(&norm)
    }

    /// Path(rel).stat().st_size de um arquivo: bytes UTF-8 do texto, sem traduzir newlines.
    #[allow(dead_code, reason = "módulo incluído por vários plugins, nem todos chamam esta função")]
    pub fn tamanho(&self, rel: &str) -> Option<usize> {
        let norm = normalizar_rel(rel);
        if norm.starts_with("../") || norm == ".." {
            return None;
        }
        self.arquivos.get(&norm).map(|s| s.len())
    }

    /// Lê o conteúdo do arquivo aplicando tradução universal de newlines (\r\n e \r → \n).
    pub fn ler(&self, rel: &str) -> Option<String> {
        let norm = normalizar_rel(rel);
        if norm == ".." {
            return None;
        }
        self.arquivos.get(&norm).map(|s| traduzir_newlines(s))
    }

    /// Glob compatível com pathlib.Path.glob do Python 3.13 relativo a dist.
    /// Retorna caminhos relativos ordenados lexicograficamente (sorted()).
    pub fn glob(&self, padrao: &str) -> Vec<String> {
        let pat_norm = normalizar_rel(padrao);
        let regex_str = glob_para_regex(&pat_norm);
        let re = match regex::Regex::new(&regex_str) {
            Ok(r) => r,
            Err(_) => return Vec::new(),
        };

        let mut resultados: Vec<String> = Vec::new();

        // Coleta candidatos: todos os arquivos + todos os prefixos de diretório implícitos
        let mut candidatos: BTreeMap<String, bool> = BTreeMap::new(); // true = é arquivo
        for (caminho, _) in &self.arquivos {
            candidatos.insert(caminho.clone(), true);
            // Adiciona todos os prefixos de diretório
            let partes: Vec<&str> = caminho.split('/').collect();
            let mut acc = String::new();
            for (i, p) in partes.iter().enumerate() {
                if i > 0 {
                    acc.push('/');
                }
                acc.push_str(p);
                if i < partes.len() - 1 {
                    candidatos.entry(acc.clone()).or_insert(false);
                }
            }
        }

        for (caminho, _e_arquivo) in &candidatos {
            if re.is_match(caminho) {
                resultados.push(caminho.clone());
            }
        }

        // BTreeMap já mantém ordem lexicográfica, e iteramos em ordem.
        // Mas para garantir sorted() idêntico ao Python (que compara Paths parte a parte),
        // e como nossos caminhos são strings normalizadas com '/', a ordem lexicográfica
        // de strings coincide com a ordem de Paths do Python para componentes ASCII.
        resultados.sort();
        resultados.dedup();
        resultados
    }

    /// Lista index.html + compositions/*.html, ordenado e sem repetições.
    pub fn composicoes(&self) -> Vec<String> {
        let mut resultado: Vec<String> = Vec::new();

        if self.e_arquivo_interno("index.html") {
            resultado.push("index.html".to_string());
        }

        let comp_glob = self.glob("compositions/*.html");
        for c in comp_glob {
            resultado.push(c);
        }

        resultado.sort();
        resultado.dedup();
        resultado
    }

    fn e_arquivo_interno(&self, norm: &str) -> bool {
        self.arquivos.contains_key(norm)
    }

    fn e_pasta_interno(&self, norm: &str) -> bool {
        if norm.is_empty() {
            return true; // dist raiz é sempre uma pasta
        }
        let prefixo = if norm.ends_with('/') {
            norm.to_string()
        } else {
            format!("{}/", norm)
        };
        self.arquivos.keys().any(|k| k.starts_with(&prefixo))
    }
}

/// Formata o caminho para impressão como o script Python faria: "dist/" + rel.
pub fn mostrar(rel: &str) -> String {
    if rel.is_empty() {
        "dist".to_string()
    } else {
        format!("dist/{}", rel)
    }
}

/// Calcula número da linha (1-based) dado um offset em bytes dentro do texto.
/// Equivalente a text.count('\n', 0, idx) + 1 do Python.
pub fn linha_de(texto: &str, idx_byte: usize) -> usize {
    let limite = idx_byte.min(texto.len());
    let slice = &texto[..limite];
    slice.bytes().filter(|&b| b == b'\n').count() + 1
}

/// Extrai valor de atributo HTML/SVG (aspas duplas ou simples), case-insensitive no nome.
/// Usa regex::escape para sanitizar o nome do atributo.
pub fn attr(tag: &str, nome: &str) -> Option<String> {
    let escaped = regex::escape(nome);

    // Tenta aspas duplas primeiro
    let pattern_dbl = format!(r#"\b{}\s*=\s*"([^"]*)""#, escaped);
    if let Ok(re) = regex::RegexBuilder::new(&pattern_dbl)
        .case_insensitive(true)
        .build()
    {
        if let Some(caps) = re.captures(tag) {
            return caps.get(1).map(|m| m.as_str().to_string());
        }
    }

    // Tenta aspas simples
    let pattern_sgl = format!(r#"\b{}\s*=\s*'([^']*)'"#, escaped);
    if let Ok(re) = regex::RegexBuilder::new(&pattern_sgl)
        .case_insensitive(true)
        .build()
    {
        if let Some(caps) = re.captures(tag) {
            return caps.get(1).map(|m| m.as_str().to_string());
        }
    }

    None
}

// === Funções auxiliares internas ===

/// Normaliza barras invertidas para frente e remove trailing slash (exceto raiz).
fn normalizar_rel(rel: &str) -> String {
    let mut s = rel.replace('\\', "/");
    // Remove trailing slashes para consistência, mas preserva "../" no início
    while s.len() > 1 && s.ends_with('/') && !s.starts_with("../") {
        s.pop();
    }
    s
}

/// Validação de caminho reproduzindo `caminho_ok` do Python.
fn caminho_ok(rel: &str) -> bool {
    if rel.is_empty() {
        return false;
    }

    // Aceita "../" no início (um nível acima)
    let efetivo = if rel.starts_with("../") {
        &rel[3..]
    } else {
        rel
    };

    if efetivo.is_empty() {
        // "../" sozinho após strip seria vazio, mas "../" original tem len 3
        // Se rel == "../", efetivo == "", mas o Python aceita "../STORYBOARD.md"
        // "../" sozinho: partes = [".."], ".." in partes → False? Não:
        // No Python: rel="../", rel.startswith("../") → True, rel=rel[3:] → ""
        // partes = "".replace("\\","/").split("/") → [""]
        // "" not in partes → False (porque "" ESTÁ em [""])
        // Logo "../" sozinho retorna False. Correto.
        return false;
    }

    // Não pode começar com "/" (caminho absoluto)
    if efetivo.starts_with('/') {
        return false;
    }

    // Substitui backslash e splita
    let normalizado = efetivo.replace('\\', "/");
    let partes: Vec<&str> = normalizado.split('/').collect();

    // ".." não pode aparecer em nenhuma parte
    if partes.contains(&"..") {
        return false;
    }

    // Partes vazias não permitidas (ex: "a//b")
    if partes.contains(&"") {
        return false;
    }

    // Null byte não permitido
    if efetivo.contains('\x00') {
        return false;
    }

    true
}

/// Traduz \r\n e \r isolado para \n (modo texto universal do Python).
fn traduzir_newlines(s: &str) -> String {
    // Primeiro substitui \r\n por \n, depois \r restante por \n
    let sem_crlf = s.replace("\r\n", "\n");
    sem_crlf.replace('\r', "\n")
}

/// Converte padrão glob (pathlib semantics) para regex Rust.
/// `*` casa qualquer sequência exceto `/`.
/// `?` casa exatamente um caractere exceto `/`.
/// `[...]` classe de caracteres (pass-through com escape mínimo).
/// `**` casa zero ou mais componentes de diretório (incluindo nenhum).
fn glob_para_regex(padrao: &str) -> String {
    let mut regex = String::from("^");
    let chars: Vec<char> = padrao.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        match chars[i] {
            '*' => {
                if i + 1 < len && chars[i + 1] == '*' {
                    // **
                    // Verifica se é **/ ou /**/ ou ** no fim
                    let antes_slash = i == 0 || (i > 0 && chars[i - 1] == '/');
                    let depois_slash = i + 2 < len && chars[i + 2] == '/';
                    let no_fim = i + 2 == len;

                    if antes_slash && depois_slash {
                        // /**/ → casa zero ou mais dirs incluindo separadores
                        regex.push_str("(?:.+/)?");
                        i += 3; // pula **/
                    } else if antes_slash && no_fim {
                        // /** no final → casa tudo recursivamente
                        regex.push_str(".*");
                        i += 2;
                    } else {
                        // ** solto (sem / adjacente adequado) trata como dois * consecutivos
                        // Cada * casa [^/]*, então ** = [^/]*[^/]* = [^/]*
                        regex.push_str("[^/]*");
                        i += 2;
                    }
                } else {
                    // * simples
                    regex.push_str("[^/]*");
                    i += 1;
                }
            }
            '?' => {
                regex.push_str("[^/]");
                i += 1;
            }
            '[' => {
                // Classe de caracteres: encontrar ']' correspondente
                let start = i;
                i += 1;
                // Pula ] imediato após [ ou [! ou [^
                if i < len && (chars[i] == '!' || chars[i] == '^') {
                    i += 1;
                }
                if i < len && chars[i] == ']' {
                    i += 1;
                }
                while i < len && chars[i] != ']' {
                    i += 1;
                }
                if i < len {
                    // Encontrou ]
                    let conteudo: String = chars[start..=i].iter().collect();
                    // Converte [!...] para [^...]
                    let classe = if conteudo.len() >= 2 && conteudo.starts_with("[!") {
                        format!("[^{}]", &conteudo[2..conteudo.len() - 1])
                    } else {
                        conteudo
                    };
                    regex.push_str(&classe);
                    i += 1;
                } else {
                    // [ sem fechamento: trata literal
                    regex.push_str(&regex::escape("["));
                    i = start + 1;
                }
            }
            c => {
                // Escapa metacaracteres regex
                let s = c.to_string();
                regex.push_str(&regex::escape(&s));
                i += 1;
            }
        }
    }

    regex.push('$');
    regex
}
