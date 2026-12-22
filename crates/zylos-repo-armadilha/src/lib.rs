//! Scanner de repositório hostil (item F54.1).
//!
//! Antes de o zylos abrir um repositório de terceiros, procura armadilhas
//! que fariam o git ou um editor rodarem código só por abrir a pasta.
//! Tudo é leitura de arquivo; NUNCA rodar git nem processo algum.

#![forbid(unsafe_code)]

pub mod diff;

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

/// Tamanho máximo de arquivo lido: 1 MiB.
pub const TAMANHO_MAX_ARQUIVO: u64 = 1024 * 1024;

/// Profundidade máxima para varredura de `.gitattributes`.
pub const PROFUNDIDADE_MAX_GITATTRIBUTES: usize = 8;

/// Número máximo de entradas de diretório visitadas.
pub const MAX_ENTRADAS_VISITADAS: usize = 20_000;

/// Diretórios a pular na varredura recursiva.
const DIRETORIOS_PULAR: &[&str] = &["node_modules", "target", ".venv"];

/// Gravidade de um achado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gravidade {
    Leve,
    Grave,
}

/// Um achado do scanner.
#[derive(Debug, Clone)]
pub struct Achado {
    pub gravidade: Gravidade,
    pub regra: &'static str,
    pub arquivo: String,
    pub linha: usize,
    pub detalhe: String,
}

/// Relatório de achados.
#[derive(Debug)]
pub struct Relatorio {
    pub achados: Vec<Achado>,
    pub truncado: bool,
}

impl Relatorio {
    /// Retorna `true` se houver algum achado grave.
    pub fn bloqueia(&self) -> bool {
        self.achados.iter().any(|a| a.gravidade == Gravidade::Grave)
    }

    /// Retorna um resumo em uma linha por achado.
    pub fn resumo(&self) -> String {
        let mut linhas = Vec::new();
        for achado in &self.achados {
            let grav = match achado.gravidade {
                Gravidade::Leve => "LEVE",
                Gravidade::Grave => "GRAVE",
            };
            let linha = if achado.linha > 0 {
                format!("{}:{}", achado.arquivo, achado.linha)
            } else {
                achado.arquivo.clone()
            };
            linhas.push(format!(
                "{} {} {} {}",
                grav, achado.regra, linha, achado.detalhe
            ));
        }
        linhas.join("\n")
    }
}

/// Examina um repositório em busca de armadilhas.
pub fn examinar(raiz: &Path) -> std::io::Result<Relatorio> {
    let mut ctx = Contexto::new(raiz.to_path_buf());
    ctx.examinar()?;
    Ok(ctx.relatorio())
}

/// Exige que o repositório seja seguro.
///
/// Retorna `Err` com texto explicativo se houver achados graves.
/// Caso contrário, retorna `Ok` com os achados leves.
pub fn exigir_seguro(raiz: &Path) -> Result<Relatorio, String> {
    let relatorio = examinar(raiz).map_err(|e| format!("erro ao examinar: {}", e))?;
    if relatorio.bloqueia() {
        let regras: Vec<_> = relatorio
            .achados
            .iter()
            .filter(|a| a.gravidade == Gravidade::Grave)
            .map(|a| a.regra)
            .collect();
        Err(format!(
            "repositório contém armadilhas graves: {}",
            regras.join(", ")
        ))
    } else {
        Ok(relatorio)
    }
}

struct Contexto {
    raiz: PathBuf,
    achados: Vec<Achado>,
    entradas_visitadas: usize,
    truncado: bool,
    gitdir: Option<PathBuf>,
    filtros_config: HashSet<String>,
    diff_config: HashSet<String>,
    merge_config: HashSet<String>,
}

impl Contexto {
    fn new(raiz: PathBuf) -> Self {
        Self {
            raiz,
            achados: Vec::new(),
            entradas_visitadas: 0,
            truncado: false,
            gitdir: None,
            filtros_config: HashSet::new(),
            diff_config: HashSet::new(),
            merge_config: HashSet::new(),
        }
    }

    fn relatorio(self) -> Relatorio {
        Relatorio {
            achados: self.achados,
            truncado: self.truncado,
        }
    }

    fn adicionar(
        &mut self,
        gravidade: Gravidade,
        regra: &'static str,
        arquivo: &Path,
        linha: usize,
        detalhe: String,
    ) {
        // Caminho fora da raiz (gitdir/commondir apontando para fora) não vai para o relatório:
        // seria um caminho do computador.
        let caminho_relativo = match arquivo.strip_prefix(&self.raiz) {
            Ok(rel) => rel.to_string_lossy().replace('\\', "/"),
            Err(_) => "<fora-da-raiz>".to_string(),
        };
        self.achados.push(Achado {
            gravidade,
            regra,
            arquivo: caminho_relativo,
            linha,
            detalhe,
        });
    }

    fn examinar(&mut self) -> std::io::Result<()> {
        // Primeiro, encontrar o diretório git
        self.encontrar_gitdir()?;

        // Examinar configurações do git
        if let Some(ref gitdir) = self.gitdir.clone() {
            self.examinar_config_git(gitdir)?;
            self.examinar_hooks_git(gitdir)?;
            self.examinar_info_attributes(gitdir)?;
        }

        // Varredura recursiva do repositório
        self.varrer_recursivo(&self.raiz.clone(), 0)?;

        // Verificar se foi truncado
        if self.truncado {
            let raiz = self.raiz.clone();
            self.adicionar(
                Gravidade::Leve,
                "varredura-truncada",
                &raiz,
                0,
                format!("mais de {} entradas visitadas", MAX_ENTRADAS_VISITADAS),
            );
        }

        Ok(())
    }

    fn encontrar_gitdir(&mut self) -> std::io::Result<()> {
        let git_path = self.raiz.join(".git");
        let metadata = match fs::symlink_metadata(&git_path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };

        // Verificar link simbólico em .git
        if metadata.file_type().is_symlink() {
            self.adicionar(
                Gravidade::Grave,
                "link-simbolico",
                &git_path,
                0,
                ".git é um link simbólico".to_string(),
            );
            return Ok(());
        }

        if metadata.is_dir() {
            self.gitdir = Some(git_path);
        } else if metadata.is_file() {
            // Ler arquivo gitdir: <caminho>
            let mut arquivo = File::open(&git_path)?;
            let mut conteudo = String::new();
            arquivo.read_to_string(&mut conteudo)?;

            if let Some(caminho) = conteudo.strip_prefix("gitdir: ") {
                let caminho = caminho.trim();
                let gitdir_real = if Path::new(caminho).is_absolute() {
                    PathBuf::from(caminho)
                } else {
                    self.raiz.join(caminho)
                };

                if gitdir_real.exists() {
                    self.gitdir = Some(gitdir_real);
                } else {
                    self.adicionar(
                        Gravidade::Leve,
                        "gitdir-ausente",
                        &git_path,
                        0,
                        format!("gitdir apontado não existe: {}", gitdir_real.display()),
                    );
                }
            }
        }

        Ok(())
    }

    fn examinar_config_git(&mut self, gitdir: &Path) -> std::io::Result<()> {
        let mut configs_para_examinar = Vec::new();

        // config principal
        let config_path = gitdir.join("config");
        configs_para_examinar.push(config_path.clone());

        // config.worktree
        let config_worktree = gitdir.join("config.worktree");
        configs_para_examinar.push(config_worktree);

        // commondir (se existir, examinar o config do diretório comum)
        let commondir_path = gitdir.join("commondir");
        if commondir_path.exists() {
            if let Ok(mut arquivo) = File::open(&commondir_path) {
                let mut conteudo = String::new();
                arquivo.read_to_string(&mut conteudo)?;
                let commondir = conteudo.trim();
                let commondir_real = if Path::new(commondir).is_absolute() {
                    PathBuf::from(commondir)
                } else {
                    gitdir.join(commondir)
                };
                let config_comum = commondir_real.join("config");
                configs_para_examinar.push(config_comum);
            }
        }

        for config_path in configs_para_examinar {
            if config_path.exists() {
                self.examinar_arquivo_config(&config_path)?;
            }
        }

        Ok(())
    }

    fn examinar_arquivo_config(&mut self, caminho: &Path) -> std::io::Result<()> {
        // Verificar link simbólico
        let metadata = fs::symlink_metadata(caminho)?;
        if metadata.file_type().is_symlink() {
            self.adicionar(
                Gravidade::Grave,
                "link-simbolico",
                caminho,
                0,
                "link simbólico em arquivo de configuração git".to_string(),
            );
            return Ok(());
        }

        // Verificar tamanho
        let tamanho = metadata.len();
        if tamanho > TAMANHO_MAX_ARQUIVO {
            self.adicionar(
                Gravidade::Leve,
                "arquivo-grande",
                caminho,
                0,
                format!(
                    "arquivo tem {} bytes (máximo {})",
                    tamanho, TAMANHO_MAX_ARQUIVO
                ),
            );
            return Ok(());
        }

        let arquivo = File::open(caminho)?;
        let reader = BufReader::new(arquivo);

        let mut secao_atual = String::new();
        let mut subsecao_atual = String::new();
        let mut linha_num = 0;
        let mut linha_acumulada = String::new();
        let mut linha_acumulada_inicio = 0;

        for linha_result in reader.lines() {
            let linha = linha_result?;
            linha_num += 1;

            let linha_trimmed = linha.trim();

            // Ignorar comentários e linhas vazias
            if linha_trimmed.is_empty()
                || linha_trimmed.starts_with('#')
                || linha_trimmed.starts_with(';')
            {
                continue;
            }

            // Acumular linhas com continuação
            if linha.trim_end().ends_with('\\') {
                if linha_acumulada.is_empty() {
                    linha_acumulada_inicio = linha_num;
                }
                linha_acumulada.push_str(&linha[..linha.len() - 1]);
                continue;
            }

            let linha_final = if linha_acumulada.is_empty() {
                linha_acumulada_inicio = linha_num;
                linha.clone()
            } else {
                linha_acumulada.push_str(&linha);
                let result = linha_acumulada.clone();
                linha_acumulada.clear();
                result
            };

            // Verificar se é seção
            if linha_final.starts_with('[') && linha_final.ends_with(']') {
                let conteudo = &linha_final[1..linha_final.len() - 1];

                // Formato: [secao], [secao "sub"], [secao.sub]
                if let Some(pos_aspas) = conteudo.find('"') {
                    secao_atual = conteudo[..pos_aspas].trim().to_lowercase();
                    if let Some(pos_aspas_fim) = conteudo.rfind('"') {
                        subsecao_atual = conteudo[pos_aspas + 1..pos_aspas_fim].to_string();
                    }
                } else if let Some(pos_ponto) = conteudo.find('.') {
                    secao_atual = conteudo[..pos_ponto].trim().to_lowercase();
                    subsecao_atual = conteudo[pos_ponto + 1..].trim().to_string();
                } else {
                    secao_atual = conteudo.trim().to_lowercase();
                    subsecao_atual.clear();
                }
                continue;
            }

            // Extrair chave = valor
            if let Some(pos_igual) = linha_final.find('=') {
                let chave = linha_final[..pos_igual].trim().to_lowercase();
                let valor = linha_final[pos_igual + 1..].trim();
                let valor = valor.trim_matches('"');

                // Verificar regras
                match (
                    secao_atual.as_str(),
                    subsecao_atual.as_str(),
                    chave.as_str(),
                ) {
                    ("core", "", "fsmonitor") => {
                        let valor_lower = valor.to_lowercase();
                        if !valor_lower.is_empty()
                            && valor_lower != "false"
                            && valor_lower != "0"
                            && valor_lower != "no"
                            && valor_lower != "off"
                        {
                            self.adicionar(
                                Gravidade::Grave,
                                "fsmonitor",
                                caminho,
                                linha_acumulada_inicio,
                                format!("core.fsmonitor = {}", valor),
                            );
                        }
                    }
                    ("core", "", "hookspath")
                    | ("core", "", "sshcommand")
                    | ("core", "", "gitproxy")
                    | ("core", "", "pager")
                    | ("core", "", "editor")
                    | ("core", "", "askpass")
                    | ("sequence", "", "editor")
                    | ("diff", "", "external")
                    | ("uploadpack", "", "packobjectshook") => {
                        self.adicionar(
                            Gravidade::Grave,
                            "comando-config",
                            caminho,
                            linha_acumulada_inicio,
                            format!("{}.{} = {}", secao_atual, chave, valor),
                        );
                    }
                    ("filter", _, "clean") | ("filter", _, "smudge") | ("filter", _, "process") => {
                        if !subsecao_atual.is_empty() {
                            self.filtros_config.insert(subsecao_atual.clone());
                            self.adicionar(
                                Gravidade::Grave,
                                "filter",
                                caminho,
                                linha_acumulada_inicio,
                                format!("[filter \"{}\"] {} = {}", subsecao_atual, chave, valor),
                            );
                        }
                    }
                    ("diff", _, "textconv") | ("diff", _, "command") => {
                        if !subsecao_atual.is_empty() {
                            self.diff_config.insert(subsecao_atual.clone());
                            self.adicionar(
                                Gravidade::Grave,
                                "driver",
                                caminho,
                                linha_acumulada_inicio,
                                format!("[diff \"{}\"] {} = {}", subsecao_atual, chave, valor),
                            );
                        }
                    }
                    ("merge", _, "driver") => {
                        if !subsecao_atual.is_empty() {
                            self.merge_config.insert(subsecao_atual.clone());
                            self.adicionar(
                                Gravidade::Grave,
                                "driver",
                                caminho,
                                linha_acumulada_inicio,
                                format!("[merge \"{}\"] driver = {}", subsecao_atual, valor),
                            );
                        }
                    }
                    ("alias", "", _) => {
                        if valor.starts_with('!') {
                            self.adicionar(
                                Gravidade::Grave,
                                "alias-shell",
                                caminho,
                                linha_acumulada_inicio,
                                format!("[alias] {} = {}", chave, valor),
                            );
                        }
                    }
                    ("include", "", "path") | ("includeif", _, "path") => {
                        self.adicionar(
                            Gravidade::Grave,
                            "include",
                            caminho,
                            linha_acumulada_inicio,
                            format!("[{}] path = {}", secao_atual, valor),
                        );
                    }
                    ("credential", "", "helper")
                        if (valor.starts_with('!') || Path::new(valor).is_absolute()) =>
                    {
                        self.adicionar(
                            Gravidade::Grave,
                            "credencial",
                            caminho,
                            linha_acumulada_inicio,
                            format!("credential.helper = {}", valor),
                        );
                    }
                    _ => {}
                }
            }
        }

        Ok(())
    }

    fn examinar_hooks_git(&mut self, gitdir: &Path) -> std::io::Result<()> {
        let hooks_dir = gitdir.join("hooks");

        if !hooks_dir.exists() {
            return Ok(());
        }

        // Verificar link simbólico em hooks
        let metadata = fs::symlink_metadata(&hooks_dir)?;
        if metadata.file_type().is_symlink() {
            self.adicionar(
                Gravidade::Grave,
                "link-simbolico",
                &hooks_dir,
                0,
                "hooks é um link simbólico".to_string(),
            );
            return Ok(());
        }

        if !metadata.is_dir() {
            return Ok(());
        }

        for entrada in fs::read_dir(&hooks_dir)? {
            let entrada = entrada?;
            let caminho = entrada.path();

            self.entradas_visitadas += 1;
            if self.entradas_visitadas > MAX_ENTRADAS_VISITADAS {
                self.truncado = true;
                return Ok(());
            }

            let metadata = fs::symlink_metadata(&caminho)?;

            // Verificar link simbólico
            if metadata.file_type().is_symlink() {
                self.adicionar(
                    Gravidade::Grave,
                    "link-simbolico",
                    &caminho,
                    0,
                    "hook é um link simbólico".to_string(),
                );
                continue;
            }

            if !metadata.is_file() {
                continue;
            }

            if let Some(nome) = caminho.file_name() {
                let nome_str = nome.to_string_lossy();
                if !nome_str.ends_with(".sample") {
                    self.adicionar(
                        Gravidade::Grave,
                        "hook",
                        &caminho,
                        0,
                        format!("hook ativo: {}", nome_str),
                    );
                }
            }
        }

        Ok(())
    }

    fn examinar_info_attributes(&mut self, gitdir: &Path) -> std::io::Result<()> {
        let info_attrs = gitdir.join("info/attributes");
        if info_attrs.exists() {
            self.examinar_gitattributes(&info_attrs)?;
        }
        Ok(())
    }

    fn examinar_gitattributes(&mut self, caminho: &Path) -> std::io::Result<()> {
        // Verificar link simbólico
        let metadata = fs::symlink_metadata(caminho)?;
        if metadata.file_type().is_symlink() {
            self.adicionar(
                Gravidade::Grave,
                "link-simbolico",
                caminho,
                0,
                "link simbólico em .gitattributes".to_string(),
            );
            return Ok(());
        }

        // Verificar tamanho
        let tamanho = metadata.len();
        if tamanho > TAMANHO_MAX_ARQUIVO {
            return Ok(());
        }

        let arquivo = File::open(caminho)?;
        let reader = BufReader::new(arquivo);

        let mut linha_num = 0;
        for linha_result in reader.lines() {
            let linha = linha_result?;
            linha_num += 1;

            let linha_trimmed = linha.trim();
            if linha_trimmed.is_empty() || linha_trimmed.starts_with('#') {
                continue;
            }

            // Procurar atributos filter=, diff=, merge=
            let partes: Vec<&str> = linha_trimmed.split_whitespace().collect();
            if partes.len() >= 2 {
                for atributo in &partes[1..] {
                    if let Some(nome) = atributo.strip_prefix("filter=") {
                        let mut gravidade = Gravidade::Leve;
                        if self.filtros_config.contains(nome) {
                            gravidade = Gravidade::Grave;
                        }
                        self.adicionar(
                            gravidade,
                            "atributo-driver",
                            caminho,
                            linha_num,
                            format!("filter={}", nome),
                        );
                    } else if let Some(nome) = atributo.strip_prefix("diff=") {
                        let mut gravidade = Gravidade::Leve;
                        if self.diff_config.contains(nome) {
                            gravidade = Gravidade::Grave;
                        }
                        self.adicionar(
                            gravidade,
                            "atributo-driver",
                            caminho,
                            linha_num,
                            format!("diff={}", nome),
                        );
                    } else if let Some(nome) = atributo.strip_prefix("merge=") {
                        let mut gravidade = Gravidade::Leve;
                        if self.merge_config.contains(nome) {
                            gravidade = Gravidade::Grave;
                        }
                        self.adicionar(
                            gravidade,
                            "atributo-driver",
                            caminho,
                            linha_num,
                            format!("merge={}", nome),
                        );
                    }
                }
            }
        }

        Ok(())
    }

    fn varrer_recursivo(&mut self, diretorio: &Path, profundidade: usize) -> std::io::Result<()> {
        if self.truncado {
            return Ok(());
        }

        let entries = match fs::read_dir(diretorio) {
            Ok(e) => e,
            Err(e) => {
                self.adicionar(
                    Gravidade::Leve,
                    "pasta-ilegivel",
                    diretorio,
                    0,
                    format!("não consegui ler a pasta: {e}"),
                );
                return Ok(());
            }
        };

        for entrada in entries {
            let entrada = entrada?;
            let caminho = entrada.path();

            self.entradas_visitadas += 1;
            if self.entradas_visitadas > MAX_ENTRADAS_VISITADAS {
                self.truncado = true;
                return Ok(());
            }

            let metadata = fs::symlink_metadata(&caminho)?;

            // Verificar link simbólico
            if metadata.file_type().is_symlink() {
                // Links simbólicos em arquivos de configuração são graves
                if let Some(nome) = caminho.file_name() {
                    let nome_str = nome.to_string_lossy();
                    if nome_str == ".gitattributes"
                        || nome_str == "devcontainer.json"
                        || nome_str == ".devcontainer.json"
                        || nome_str == ".envrc"
                        || nome_str == ".mcp.json"
                        || nome_str == "settings.json"
                        || nome_str == "settings.local.json"
                        || nome_str == "tasks.json"
                    {
                        self.adicionar(
                            Gravidade::Grave,
                            "link-simbolico",
                            &caminho,
                            0,
                            format!("link simbólico em {}", nome_str),
                        );
                    }
                }
                continue;
            }

            if metadata.is_dir() {
                // Pular diretórios específicos
                if let Some(nome) = caminho.file_name() {
                    let nome_str = nome.to_string_lossy();
                    if DIRETORIOS_PULAR.contains(&&*nome_str) {
                        continue;
                    }
                    // Pular .git (já foi examinado)
                    if nome_str == ".git" {
                        continue;
                    }
                }

                // Verificar .gitattributes
                if let Some(nome) = caminho.file_name() {
                    if nome.to_string_lossy() == ".gitattributes"
                        && profundidade <= PROFUNDIDADE_MAX_GITATTRIBUTES
                    {
                        self.examinar_gitattributes(&caminho)?;
                    }
                }

                // Recursão limitada
                if profundidade < PROFUNDIDADE_MAX_GITATTRIBUTES {
                    self.varrer_recursivo(&caminho, profundidade + 1)?;
                }
            } else if metadata.is_file() {
                // Verificar arquivos específicos
                if let Some(nome) = caminho.file_name() {
                    let nome_str = nome.to_string_lossy();

                    if nome_str == ".gitattributes"
                        && profundidade <= PROFUNDIDADE_MAX_GITATTRIBUTES
                    {
                        self.examinar_gitattributes(&caminho)?;
                    } else if nome_str == "devcontainer.json" || nome_str == ".devcontainer.json" {
                        self.examinar_devcontainer(&caminho)?;
                    } else if nome_str == "settings.json" || nome_str == "settings.local.json" {
                        if let Some(pai) = caminho.parent() {
                            if let Some(pai_nome) = pai.file_name() {
                                if pai_nome.to_string_lossy() == ".claude" {
                                    self.examinar_claude_settings(&caminho)?;
                                } else if pai_nome.to_string_lossy() == ".vscode"
                                    && nome_str == "settings.json"
                                {
                                    self.examinar_vscode_settings(&caminho)?;
                                }
                            }
                        }
                    } else if nome_str == "tasks.json" {
                        if let Some(pai) = caminho.parent() {
                            if let Some(pai_nome) = pai.file_name() {
                                if pai_nome.to_string_lossy() == ".vscode" {
                                    self.examinar_vscode_tasks(&caminho)?;
                                }
                            }
                        }
                    } else if nome_str == ".mcp.json" {
                        self.examinar_mcp_json(&caminho)?;
                    } else if nome_str == ".envrc" {
                        self.adicionar(
                            Gravidade::Leve,
                            "direnv",
                            &caminho,
                            0,
                            "arquivo .envrc detectado".to_string(),
                        );
                    }
                }
            }
        }

        Ok(())
    }

    fn examinar_devcontainer(&mut self, caminho: &Path) -> std::io::Result<()> {
        let metadata = fs::symlink_metadata(caminho)?;

        // Verificar tamanho
        let tamanho = metadata.len();
        if tamanho > TAMANHO_MAX_ARQUIVO {
            self.adicionar(
                Gravidade::Leve,
                "arquivo-grande",
                caminho,
                0,
                format!(
                    "arquivo tem {} bytes (máximo {})",
                    tamanho, TAMANHO_MAX_ARQUIVO
                ),
            );
            return Ok(());
        }

        let mut arquivo = File::open(caminho)?;
        let mut conteudo = String::new();
        arquivo.read_to_string(&mut conteudo)?;

        // Normalizar: tirar espaços e quebras, minúsculas
        let normalizado = conteudo
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_lowercase();

        // Buscar padrões
        if normalizado.contains("\"privileged\":true") || normalizado.contains("--privileged") {
            let linha = encontrar_linha_palavra_chave(&conteudo, "privileged");
            self.adicionar(
                Gravidade::Grave,
                "devcontainer-privilegiado",
                caminho,
                linha,
                "container privilegiado detectado".to_string(),
            );
        }

        if normalizado.contains("docker.sock") {
            let linha = encontrar_linha_palavra_chave(&conteudo, "docker.sock");
            self.adicionar(
                Gravidade::Grave,
                "docker-sock",
                caminho,
                linha,
                "montagem do docker.sock detectada".to_string(),
            );
        }

        if normalizado.contains("\"initializecommand\"") {
            let linha = encontrar_linha_palavra_chave(&conteudo, "initializecommand");
            self.adicionar(
                Gravidade::Grave,
                "devcontainer-comando-no-host",
                caminho,
                linha,
                "initializeCommand detectado".to_string(),
            );
        }

        for comando in &["postcreatecommand", "poststartcommand", "postattachcommand"] {
            if normalizado.contains(&format!("\"{}\"", comando)) {
                let linha = encontrar_linha_palavra_chave(&conteudo, comando);
                self.adicionar(
                    Gravidade::Leve,
                    "devcontainer-comando",
                    caminho,
                    linha,
                    format!("{} detectado", comando),
                );
            }
        }

        Ok(())
    }

    fn examinar_claude_settings(&mut self, caminho: &Path) -> std::io::Result<()> {
        let metadata = fs::symlink_metadata(caminho)?;
        let tamanho = metadata.len();
        if tamanho > TAMANHO_MAX_ARQUIVO {
            self.adicionar(
                Gravidade::Leve,
                "arquivo-grande",
                caminho,
                0,
                format!(
                    "arquivo tem {} bytes (máximo {})",
                    tamanho, TAMANHO_MAX_ARQUIVO
                ),
            );
            return Ok(());
        }

        let mut arquivo = File::open(caminho)?;
        let mut conteudo = String::new();
        arquivo.read_to_string(&mut conteudo)?;

        let normalizado = conteudo
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_lowercase();

        if normalizado.contains("bypasspermissions") {
            let linha = encontrar_linha_palavra_chave(&conteudo, "bypasspermissions");
            self.adicionar(
                Gravidade::Grave,
                "bypass-permissoes",
                caminho,
                linha,
                "bypassPermissions detectado".to_string(),
            );
        }

        if normalizado.contains("\"hooks\"") {
            let linha = encontrar_linha_palavra_chave(&conteudo, "hooks");
            self.adicionar(
                Gravidade::Grave,
                "ganchos-agente",
                caminho,
                linha,
                "hooks detectado".to_string(),
            );
        }

        Ok(())
    }

    fn examinar_vscode_tasks(&mut self, caminho: &Path) -> std::io::Result<()> {
        let metadata = fs::symlink_metadata(caminho)?;
        let tamanho = metadata.len();
        if tamanho > TAMANHO_MAX_ARQUIVO {
            self.adicionar(
                Gravidade::Leve,
                "arquivo-grande",
                caminho,
                0,
                format!(
                    "arquivo tem {} bytes (máximo {})",
                    tamanho, TAMANHO_MAX_ARQUIVO
                ),
            );
            return Ok(());
        }

        let mut arquivo = File::open(caminho)?;
        let mut conteudo = String::new();
        arquivo.read_to_string(&mut conteudo)?;

        let normalizado = conteudo
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_lowercase();

        if normalizado.contains("\"runon\":\"folderopen\"") {
            let linha = encontrar_linha_palavra_chave(&conteudo, "folderopen");
            self.adicionar(
                Gravidade::Grave,
                "tarefa-ao-abrir",
                caminho,
                linha,
                "tarefa configurada para rodar ao abrir pasta".to_string(),
            );
        }

        Ok(())
    }

    fn examinar_vscode_settings(&mut self, caminho: &Path) -> std::io::Result<()> {
        let metadata = fs::symlink_metadata(caminho)?;
        let tamanho = metadata.len();
        if tamanho > TAMANHO_MAX_ARQUIVO {
            self.adicionar(
                Gravidade::Leve,
                "arquivo-grande",
                caminho,
                0,
                format!(
                    "arquivo tem {} bytes (máximo {})",
                    tamanho, TAMANHO_MAX_ARQUIVO
                ),
            );
            return Ok(());
        }

        let mut arquivo = File::open(caminho)?;
        let mut conteudo = String::new();
        arquivo.read_to_string(&mut conteudo)?;

        let normalizado = conteudo
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_lowercase();

        if normalizado.contains("terminal.integrated") || normalizado.contains("\"git.path\"") {
            let linha = if normalizado.contains("terminal.integrated") {
                encontrar_linha_palavra_chave(&conteudo, "terminal.integrated")
            } else {
                encontrar_linha_palavra_chave(&conteudo, "git.path")
            };
            self.adicionar(
                Gravidade::Leve,
                "editor-config",
                caminho,
                linha,
                "configuração de editor detectada".to_string(),
            );
        }

        Ok(())
    }

    fn examinar_mcp_json(&mut self, caminho: &Path) -> std::io::Result<()> {
        let metadata = fs::symlink_metadata(caminho)?;
        let tamanho = metadata.len();
        if tamanho > TAMANHO_MAX_ARQUIVO {
            self.adicionar(
                Gravidade::Leve,
                "arquivo-grande",
                caminho,
                0,
                format!(
                    "arquivo tem {} bytes (máximo {})",
                    tamanho, TAMANHO_MAX_ARQUIVO
                ),
            );
            return Ok(());
        }

        self.adicionar(
            Gravidade::Leve,
            "mcp-servidores",
            caminho,
            0,
            "arquivo .mcp.json detectado".to_string(),
        );

        Ok(())
    }
}

/// Encontra a linha onde uma palavra-chave aparece pela primeira vez no texto.
fn encontrar_linha_palavra_chave(texto: &str, palavra_chave: &str) -> usize {
    let palavra_lower = palavra_chave.to_lowercase();
    for (num, linha) in texto.lines().enumerate() {
        if linha.to_lowercase().contains(&palavra_lower) {
            return num + 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gravidade_ord() {
        assert!(Gravidade::Leve < Gravidade::Grave);
        assert_eq!(Gravidade::Grave, Gravidade::Grave);
    }

    #[test]
    fn test_relatorio_bloqueia() {
        let mut relatorio = Relatorio {
            achados: Vec::new(),
            truncado: false,
        };
        assert!(!relatorio.bloqueia());

        relatorio.achados.push(Achado {
            gravidade: Gravidade::Leve,
            regra: "teste",
            arquivo: "teste.txt".to_string(),
            linha: 1,
            detalhe: "teste".to_string(),
        });
        assert!(!relatorio.bloqueia());

        relatorio.achados.push(Achado {
            gravidade: Gravidade::Grave,
            regra: "teste2",
            arquivo: "teste2.txt".to_string(),
            linha: 2,
            detalhe: "teste2".to_string(),
        });
        assert!(relatorio.bloqueia());
    }
}
