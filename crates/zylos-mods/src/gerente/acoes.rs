use super::Gerente;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::Arc;

pub const ARQUIVO_DESLIGADOS: &str = "mods-desligados.txt";

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct ComandoInfo {
    pub mod_nome: String,
    pub nome: String,
    pub descricao: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct FerramentaInfo {
    pub mod_nome: String,
    pub nome: String,
    pub descricao: String,
    pub esquema: serde_json::Value,
    pub usa_rede: bool,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct StatusMod {
    pub mod_nome: String,
    pub texto: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Nativo {
    pub nome: &'static str,
    pub descricao: &'static str,
    pub ligado: bool,
}

/// Recursos nativos do zylos que o dono pode desligar como se fossem mods (linha "nativo:<nome>" no arquivo).
pub const NATIVOS: &[(&str, &str)] = &[
    ("ganchos", "regras de ganchos do usuário e do projeto"),
    ("memoria", "memória de longo prazo do bot"),
    ("busca-web", "ferramentas de busca na web"),
    ("modo-codigo", "execução de código JS/Python pelo bot"),
    ("lsp", "ferramentas de linguagem (LSP)"),
];

/// Lê a lista de desligados: uma entrada por linha, ignora vazias e linhas com `#`, apara espaços.
pub fn desligados(casa: &Path) -> BTreeSet<String> {
    let caminho = casa.join(ARQUIVO_DESLIGADOS);
    let conteudo = match fs::read_to_string(&caminho) {
        Ok(t) => t,
        Err(_) => return BTreeSet::new(),
    };
    conteudo
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect()
}

/// Grava a lista de desligados de forma atômica (arquivo temporário + rename).
pub fn gravar_desligados(casa: &Path, lista: &BTreeSet<String>) -> std::io::Result<()> {
    fs::create_dir_all(casa)?;
    let caminho = casa.join(ARQUIVO_DESLIGADOS);
    // Nome único por chamada: duas gravações ao mesmo tempo não dividem o temporário.
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temporario = casa.join(format!(
        "{ARQUIVO_DESLIGADOS}.tmp-{}-{n}",
        std::process::id()
    ));
    let mut conteudo = String::new();
    for nome in lista {
        conteudo.push_str(nome);
        conteudo.push('\n');
    }
    if let Err(e) = fs::write(&temporario, conteudo).and_then(|_| fs::rename(&temporario, &caminho))
    {
        let _ = fs::remove_file(&temporario);
        return Err(e);
    }
    Ok(())
}

/// Um recurso nativo está ligado quando não há linha "nativo:<nome>" nos desligados.
pub fn nativo_ligado(casa: &Path, nome: &str) -> bool {
    !desligados(casa).contains(&format!("nativo:{}", nome))
}

/// Estado (ligado/desligado) de todos os recursos nativos.
pub fn nativos(casa: &Path) -> Vec<Nativo> {
    let lista = desligados(casa);
    NATIVOS
        .iter()
        .map(|(nome, descricao)| Nativo {
            nome,
            descricao,
            ligado: !lista.contains(&format!("nativo:{}", nome)),
        })
        .collect()
}

impl Gerente {
    /// Lista todos os comandos expostos pelos mods carregados.
    pub fn comandos(&self) -> Vec<ComandoInfo> {
        let mapa = self.mods.read().expect("lock de mods envenenado");
        let mut resultado = Vec::new();
        for (nome, carregado) in mapa.iter() {
            let pacote = carregado.caixa.pacote();
            for cmd in &pacote.comando {
                if !pacote.permissoes.comandos.contains(&cmd.nome) {
                    continue;
                }
                resultado.push(ComandoInfo {
                    mod_nome: nome.clone(),
                    nome: cmd.nome.clone(),
                    descricao: cmd.descricao.clone(),
                });
            }
        }
        resultado
    }

    /// Roda um comando de mod; aceita "/x", "x" ou "mod:x".
    pub fn rodar_comando(&self, comando: &str, args: &str) -> Result<String, String> {
        let limpo = comando.trim_start_matches('/');
        let (dono, nome) = match limpo.split_once(':') {
            Some((m, n)) => (Some(m.to_string()), n.to_string()),
            None => (None, limpo.to_string()),
        };
        let mapa = self.mods.read().expect("lock de mods envenenado");
        let encontrados: Vec<String> = mapa
            .iter()
            .filter(|(nome_mod, carregado)| {
                // Só comandos que o dono aprovou nas permissões do mod, com ou sem prefixo.
                let tem = carregado
                    .caixa
                    .pacote()
                    .permissoes
                    .comandos
                    .iter()
                    .any(|c| c == &nome);
                tem && dono.as_deref().is_none_or(|d| nome_mod.as_str() == d)
            })
            .map(|(nome_mod, _)| nome_mod.clone())
            .collect();
        if encontrados.is_empty() {
            return Err(format!("comando /{} não existe", nome));
        }
        if dono.is_none() && encontrados.len() > 1 {
            return Err(format!(
                "o comando /{} existe nos mods {}: use /{}:{}",
                nome,
                encontrados.join(", "),
                encontrados[0],
                nome
            ));
        }
        let mod_nome = encontrados[0].clone();
        drop(mapa);
        let resposta = self.evento(
            &mod_nome,
            "comando",
            &serde_json::json!({"comando": nome, "args": args}).to_string(),
        )?;
        if let Ok(valor) = serde_json::from_str::<serde_json::Value>(&resposta) {
            if let Some(texto) = valor.get("texto").and_then(|t| t.as_str()) {
                return Ok(texto.to_string());
            }
        }
        Ok(resposta)
    }

    /// Lista todas as ferramentas expostas pelos mods carregados.
    pub fn ferramentas(&self) -> Vec<FerramentaInfo> {
        let mapa = self.mods.read().expect("lock de mods envenenado");
        let mut resultado = Vec::new();
        for (nome, carregado) in mapa.iter() {
            let pacote = carregado.caixa.pacote();
            for ferr in &pacote.ferramenta {
                let esquema = serde_json::from_str(&ferr.esquema)
                    .unwrap_or(serde_json::json!({"type": "object", "properties": {}}));
                resultado.push(FerramentaInfo {
                    mod_nome: nome.clone(),
                    nome: ferr.nome.clone(),
                    descricao: ferr.descricao.clone(),
                    esquema,
                    usa_rede: !pacote.permissoes.rede.is_empty(),
                });
            }
        }
        resultado
    }

    /// Roda uma ferramenta de um mod.
    pub fn rodar_ferramenta(
        &self,
        mod_nome: &str,
        nome: &str,
        argumentos: &serde_json::Value,
    ) -> Result<String, String> {
        let mapa = self.mods.read().expect("lock de mods envenenado");
        let carregado = mapa
            .get(mod_nome)
            .ok_or_else(|| format!("o mod {} não existe", mod_nome))?;
        if !carregado
            .caixa
            .pacote()
            .permissoes
            .ferramentas
            .iter()
            .any(|f| f == nome)
        {
            return Err(format!("o mod {} não tem a ferramenta {}", mod_nome, nome));
        }
        drop(mapa);
        self.evento(
            mod_nome,
            "ferramenta",
            &serde_json::json!({"ferramenta": nome, "argumentos": argumentos}).to_string(),
        )
    }

    /// Status de cada mod que declara "status" na tela.
    pub fn status(&self) -> Vec<StatusMod> {
        let mapa = self.mods.read().expect("lock de mods envenenado");
        let alvos: Vec<(String, Arc<super::Carregado>)> = mapa
            .iter()
            .filter(|(_, carregado)| {
                carregado
                    .caixa
                    .pacote()
                    .permissoes
                    .tela
                    .iter()
                    .any(|t| t == "status")
            })
            .map(|(nome, carregado)| (nome.clone(), carregado.clone()))
            .collect();
        drop(mapa);
        let mut resultado = Vec::new();
        for (nome, _) in alvos {
            match self.evento(&nome, "status", "{}") {
                Ok(resposta) => {
                    let bruto =
                        if let Ok(valor) = serde_json::from_str::<serde_json::Value>(&resposta) {
                            valor
                                .get("texto")
                                .and_then(|t| t.as_str())
                                .unwrap_or(&resposta)
                                .to_string()
                        } else {
                            resposta
                        };
                    let mut texto: String = bruto.chars().take(200).collect();
                    if bruto.chars().nth(200).is_some() {
                        texto.push('…');
                    }
                    resultado.push(StatusMod {
                        mod_nome: nome,
                        texto,
                    });
                }
                Err(e) => {
                    tracing::warn!(mod = %nome, erro = %e, "falha ao obter status do mod");
                }
            }
        }
        resultado
    }

    /// Desliga um mod: registra no arquivo e tira do mapa na hora.
    pub fn desligar(&self, nome: &str) -> std::io::Result<()> {
        let mut lista = desligados(&self.opcoes.casa);
        lista.insert(nome.to_string());
        gravar_desligados(&self.opcoes.casa, &lista)?;
        self.mods
            .write()
            .expect("lock de mods envenenado")
            .remove(nome);
        Ok(())
    }

    /// Liga um mod de volta; quem chama roda `recarregar()` depois.
    pub fn ligar(&self, nome: &str) -> std::io::Result<()> {
        let mut lista = desligados(&self.opcoes.casa);
        lista.remove(nome);
        gravar_desligados(&self.opcoes.casa, &lista)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_unica() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static CONTADOR: AtomicU32 = AtomicU32::new(0);
        let pasta = std::env::temp_dir().join(format!(
            "zylos-acoes-teste-{}-{}",
            std::process::id(),
            CONTADOR.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).expect("criar pasta temporária");
        pasta
    }

    #[test]
    fn arquivo_ausente_devolve_vazio() {
        let casa = pasta_unica();
        assert!(desligados(&casa).is_empty());
        let _ = fs::remove_dir_all(&casa);
    }

    #[test]
    fn le_e_grava_desligados() {
        let casa = pasta_unica();
        let mut lista = BTreeSet::new();
        lista.insert("mod-a".to_string());
        lista.insert("nativo:lsp".to_string());
        gravar_desligados(&casa, &lista).expect("gravar");
        let lida = desligados(&casa);
        assert_eq!(lida, lista);
        // gravou uma entrada por linha
        let conteudo = fs::read_to_string(casa.join(ARQUIVO_DESLIGADOS)).expect("ler arquivo");
        assert_eq!(conteudo.lines().count(), 2);
        let _ = fs::remove_dir_all(&casa);
    }

    #[test]
    fn ignora_vazias_comentarios_e_espacos() {
        let casa = pasta_unica();
        fs::write(
            casa.join(ARQUIVO_DESLIGADOS),
            "# comentário\n\n  mod-b  \n   \n# outro\nmod-c\n",
        )
        .expect("escrever");
        let lista = desligados(&casa);
        let esperado: BTreeSet<String> = ["mod-b", "mod-c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(lista, esperado);
        let _ = fs::remove_dir_all(&casa);
    }

    #[test]
    fn nativo_ligado_reflete_lista() {
        let casa = pasta_unica();
        assert!(nativo_ligado(&casa, "memoria"));
        let mut lista = BTreeSet::new();
        lista.insert("nativo:memoria".to_string());
        gravar_desligados(&casa, &lista).expect("gravar");
        assert!(!nativo_ligado(&casa, "memoria"));
        assert!(nativo_ligado(&casa, "lsp"));
        let _ = fs::remove_dir_all(&casa);
    }

    #[test]
    fn nativos_lista_todos_com_estado() {
        let casa = pasta_unica();
        let mut lista = BTreeSet::new();
        lista.insert("nativo:busca-web".to_string());
        gravar_desligados(&casa, &lista).expect("gravar");
        let todos = nativos(&casa);
        assert_eq!(todos.len(), NATIVOS.len());
        let busca = todos
            .iter()
            .find(|n| n.nome == "busca-web")
            .expect("busca-web");
        assert!(!busca.ligado);
        let outro = todos.iter().find(|n| n.nome == "memoria").expect("memoria");
        assert!(outro.ligado);
        let _ = fs::remove_dir_all(&casa);
    }
}
