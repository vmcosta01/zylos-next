//! O alvo do experimento: o que medir, como medir e o selo que trava a medição.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use zylos_medicao::prova::{Regras, Sentido};

/// Direção da nota: menor é melhor (tempo, bytes) ou maior é melhor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direcao {
    /// Menor é melhor (tempo, bytes).
    Menor,
    /// Maior é melhor (cobertura, pontos).
    Maior,
}

impl From<Direcao> for Sentido {
    fn from(d: Direcao) -> Sentido {
        match d {
            Direcao::Menor => Sentido::Menor,
            Direcao::Maior => Sentido::Maior,
        }
    }
}

/// Como a nota se comporta de uma execução para outra (F98.1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Medicao {
    /// A nota tem ruído (tempo, memória): cada tentativa é provada em rodadas sorteadas.
    #[default]
    Repetida,
    /// A mesma versão dá sempre a mesma nota (bytes, pontos): uma execução basta.
    Exata,
}

/// O alvo do experimento: nome, objetivo, comando de medição e arquivos editáveis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Alvo {
    /// Nome curto (vira nome de ramo): `[a-z0-9-]`, 1..=40 chars.
    pub nome: String,
    /// Frase para o propositor ("deixe X mais rápido").
    pub objetivo: String,
    /// argv, SEM shell; `[0]` é o programa. `{compilados}` vira a pasta de compilação da cópia
    /// medida (a mesma que o cargo recebe em `CARGO_TARGET_DIR`).
    pub comando: Vec<String>,
    /// argv que compila antes de medir, fora da nota e do pico de memória. Opcional.
    #[serde(default)]
    pub preparar: Vec<String>,
    /// Tempo limite do `preparar`, em segundos (padrão 1800, 1..=7200).
    #[serde(default = "padrao_tempo_preparar")]
    pub tempo_preparar_s: u64,
    /// Prefixo da nota; a nota é a última linha da saída que começa com ele.
    pub prefixo_nota: String,
    /// Menor é melhor ou maior é melhor.
    pub direcao: Direcao,
    /// Tempo limite da medição, em segundos (padrão 300, 1..=3600).
    #[serde(default = "padrao_tempo")]
    pub tempo_limite_s: u64,
    /// Máximo de tentativas do experimento (padrão 20, 1..=200).
    #[serde(default = "padrao_tentativas")]
    pub max_tentativas: u32,
    /// Ganho exigido, em %, por linha a mais (F43.16). Padrão 0,05: +20 linhas pedem 1%.
    #[serde(default = "padrao_custo_linha")]
    pub custo_por_linha_pct: f64,
    /// Para depois de tantas tentativas seguidas sem ganho (F43.17); sem valor, só o teto.
    #[serde(default)]
    pub paciencia: Option<u32>,
    /// Tentativas seguidas sem ganho que contam como "empacou" e pedem direção nova
    /// (F43.17); 0 desliga. Padrão 3.
    #[serde(default = "padrao_empacou")]
    pub empacou_apos: u32,
    /// Quantas trocas de estratégia o laço pode pedir (F43.17). Padrão 2.
    #[serde(default = "padrao_trocas")]
    pub max_trocas: u32,
    /// A nota tem ruído (padrão) ou é sempre a mesma.
    #[serde(default)]
    pub medicao: Medicao,
    /// Rodadas antes da primeira decisão (padrão 7, o mínimo que prova algo).
    #[serde(default = "padrao_rodadas_min")]
    pub rodadas_minimas: u32,
    /// Rodadas da única extensão (padrão 21).
    #[serde(default = "padrao_rodadas_max")]
    pub rodadas_maximas: u32,
    /// Ganho mínimo, em %, que vale guardar (padrão 3).
    #[serde(default = "padrao_ganho_min")]
    pub ganho_minimo_pct: f64,
    /// F98.2: as linhas da saída que começam com isto são o resultado, e têm de continuar
    /// iguais às do original.
    #[serde(default)]
    pub prefixo_resultado: Option<String>,
    /// Arquivos que o comando grava e que também são resultado (apagados antes de cada medida).
    #[serde(default)]
    pub arquivos_resultado: Vec<String>,
    /// Bancos SQLite que o comando grava e que também são resultado.
    #[serde(default)]
    pub bancos_resultado: Vec<String>,
    /// Folga dos números do resultado, além do que já varia sozinho: fração do maior número da
    /// linha (0,001 = 0,1% dele).
    #[serde(default)]
    pub tolerancia_resultado: f64,
    /// Por que este alvo não confere o resultado. Obrigatório quando nada é conferido.
    #[serde(default)]
    pub sem_conferencia: Option<String>,
    /// Caminhos relativos à raiz, com `/`; item terminando em `/` é pasta inteira.
    pub editaveis: Vec<String>,
    /// Arquivos que a medição lê (script, dados); não podem ser editados.
    #[serde(default)]
    pub selados: Vec<String>,
}

fn padrao_tempo() -> u64 {
    300
}

fn padrao_tempo_preparar() -> u64 {
    1800
}

fn padrao_rodadas_min() -> u32 {
    Regras::default().minimo
}

fn padrao_rodadas_max() -> u32 {
    Regras::default().maximo
}

fn padrao_ganho_min() -> f64 {
    Regras::default().ganho_minimo * 100.0
}

fn padrao_tentativas() -> u32 {
    20
}

fn padrao_custo_linha() -> f64 {
    0.05
}

fn padrao_empacou() -> u32 {
    3
}

fn padrao_trocas() -> u32 {
    2
}

/// Nome de ramo válido: `[a-z0-9-]`, 1..=40 chars.
fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 40
        && nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Normaliza `\` para `/` e recusa caminho absoluto ou com `..`.
fn normalizar(caminho: &str) -> Result<String, String> {
    if caminho.is_empty() {
        return Err("caminho vazio não vale".to_string());
    }
    if caminho.contains('\\') {
        return Err(format!("caminho com barra invertida não vale: {}", caminho));
    }
    if caminho.starts_with('/') {
        return Err(format!("caminho absoluto não vale: {}", caminho));
    }
    if caminho.split('/').any(|p| p == "..") {
        return Err(format!("caminho com `..` não vale: {}", caminho));
    }
    Ok(caminho.to_string())
}

impl Alvo {
    /// Lê o alvo de um arquivo TOML e valida tudo.
    pub fn ler(caminho: &Path) -> Result<Alvo, String> {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler {}: {}", caminho.display(), e))?;
        let alvo: Alvo = toml::from_str(&texto)
            .map_err(|e| format!("toml ruim em {}: {}", caminho.display(), e))?;
        alvo.validar()?;
        Ok(alvo)
    }

    /// Confere tudo: nome, comando, prefixo, limites, caminhos e conflitos com selados.
    pub fn validar(&self) -> Result<(), String> {
        if !nome_valido(&self.nome) {
            return Err("nome do alvo precisa ter 1 a 40 letras minúsculas, dígitos ou -".into());
        }
        if self.comando.is_empty() {
            return Err("comando não pode ficar vazio".into());
        }
        if self.comando.iter().any(|p| p.is_empty()) {
            return Err("comando tem item vazio".into());
        }
        if self.prefixo_nota.is_empty() {
            return Err("prefixo da nota não pode ficar vazio".into());
        }
        if self.tempo_limite_s < 1 || self.tempo_limite_s > 3600 {
            return Err("tempo limite precisa estar entre 1 e 3600 segundos".into());
        }
        if self.max_tentativas < 1 || self.max_tentativas > 200 {
            return Err("max_tentativas precisa estar entre 1 e 200".into());
        }
        if !(0.0..=10.0).contains(&self.custo_por_linha_pct) {
            return Err("custo_por_linha_pct precisa estar entre 0 e 10".into());
        }
        if self.paciencia == Some(0) {
            return Err("paciencia, quando dada, precisa ser ao menos 1".into());
        }
        if self.max_trocas > 10 {
            return Err("max_trocas precisa estar entre 0 e 10".into());
        }
        if self.preparar.iter().any(|p| p.is_empty()) {
            return Err("preparar tem item vazio".into());
        }
        if !(1..=7200).contains(&self.tempo_preparar_s) {
            return Err("tempo de preparar precisa estar entre 1 e 7200 segundos".into());
        }
        self.regras().validar()?;
        if !(0.0..=0.5).contains(&self.tolerancia_resultado) {
            return Err("tolerancia_resultado precisa estar entre 0 e 0,5".into());
        }
        if self.prefixo_resultado.as_deref() == Some("") {
            return Err("prefixo do resultado não pode ficar vazio".into());
        }
        let motivo = self.sem_conferencia.as_deref().map(str::trim);
        if self.confere_resultado() == motivo.is_some() || motivo == Some("") {
            return Err(
                "diga o que é o resultado (prefixo_resultado, arquivos_resultado ou \
                 bancos_resultado) ou, em sem_conferencia, por que não há o que conferir"
                    .into(),
            );
        }
        if self.editaveis.is_empty() {
            return Err("lista de editáveis não pode ficar vazia".into());
        }

        let mut editaveis = Vec::new();
        for e in &self.editaveis {
            let e = normalizar(e)?;
            if let Some(motivo) = crate::melhorias::caminho_proibido(&e) {
                return Err(format!("{} não pode ser editável (motivo: {})", e, motivo));
            }
            editaveis.push(e);
        }

        let mut selados = Vec::new();
        for s in &self.selados {
            let s = normalizar(s)?;
            if s.ends_with('/') {
                return Err(format!("selado tem de ser arquivo, não pasta: {}", s));
            }
            if let Some(motivo) = crate::melhorias::caminho_proibido(&s) {
                return Err(format!("{} não pode ser selado (motivo: {})", s, motivo));
            }
            selados.push(s);
        }

        for r in self.gravados() {
            let r = normalizar(r)?;
            let dentro = |p: &String| r == *p || (p.ends_with('/') && r.starts_with(p.as_str()));
            if r.ends_with('/') || editaveis.iter().chain(&selados).any(dentro) {
                return Err(format!(
                    "{r} é resultado: tem de ser um arquivo fora dos editáveis e dos selados"
                ));
            }
        }

        for e in &editaveis {
            for s in &selados {
                // editável igual a um selado, ou dentro dele
                if e == s || e.starts_with(&format!("{}/", s)) {
                    return Err(format!(
                        "{} é editável mas é (ou está dentro de) selado: {}",
                        e, s
                    ));
                }
                // selado dentro de pasta editável
                if e.ends_with('/') && s.starts_with(e.as_str()) {
                    return Err(format!(
                        "{} é selado mas está dentro da pasta editável {}",
                        s, e
                    ));
                }
            }
        }
        Ok(())
    }

    /// As regras da prova deste alvo.
    pub fn regras(&self) -> Regras {
        Regras {
            minimo: self.rodadas_minimas,
            maximo: self.rodadas_maximas,
            ganho_minimo: self.ganho_minimo_pct / 100.0,
            ..Regras::default()
        }
    }

    /// Os arquivos de resultado que o comando grava, bancos inclusive.
    pub fn gravados(&self) -> impl Iterator<Item = &String> {
        self.arquivos_resultado.iter().chain(&self.bancos_resultado)
    }

    /// Há resultado a conferir?
    pub fn confere_resultado(&self) -> bool {
        self.prefixo_resultado.is_some() || self.gravados().next().is_some()
    }

    /// Confere que cada caminho tocado está na lista de editáveis, fora dos selados.
    pub fn conferir_toque(&self, tocados: &[String]) -> Result<(), String> {
        for tocado_bruto in tocados {
            let tocado = normalizar(tocado_bruto)
                .map_err(|e| format!("toque ruim em {}: {}", tocado_bruto, e))?;
            if let Some(motivo) = crate::melhorias::caminho_proibido(&tocado) {
                return Err(format!("mexe em {}, que é proibido ({})", tocado, motivo));
            }
            if self
                .selados
                .iter()
                .any(|s| tocado == *s || tocado.starts_with(&format!("{}/", s)))
            {
                return Err(format!("mexe em {}, que é da medição (selado)", tocado));
            }
            let na_lista = self.editaveis.iter().any(|e| {
                if let Some(pasta) = e.strip_suffix('/') {
                    tocado.starts_with(&format!("{}/", pasta))
                } else {
                    tocado == *e
                }
            });
            if !na_lista {
                return Err(format!(
                    "mexe em {}, que não está na lista do que pode mudar",
                    tocado
                ));
            }
        }
        Ok(())
    }

    /// Selo da medição: sha256 hex do comando e do conteúdo dos selados (e do próprio
    /// arquivo do alvo). Selado ausente entra só com a marca "ausente".
    pub fn selo(&self, raiz: &Path, arquivo_do_alvo: &Path) -> Result<String, String> {
        let mut h = Sha256::new();
        for item in &self.comando {
            h.update(item.as_bytes());
            h.update([0u8]);
        }

        // Nome curto para ordenar: selados e o próprio arquivo do alvo.
        let nome_do_alvo = arquivo_do_alvo
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| "arquivo do alvo sem nome".to_string())?;

        // Cada entrada leva o caminho de onde é lida: um selado com o mesmo nome do arquivo do
        // alvo continua sendo lido da raiz.
        let mut entradas: Vec<(String, PathBuf)> = self
            .selados
            .iter()
            .map(|s| (s.clone(), raiz.join(s)))
            .collect();
        entradas.push((nome_do_alvo, arquivo_do_alvo.to_path_buf()));
        entradas.sort();

        for (nome, caminho) in entradas {
            h.update(nome.as_bytes());
            h.update([0u8]);
            match std::fs::read(caminho) {
                Ok(bytes) => {
                    h.update((bytes.len() as u64).to_le_bytes());
                    h.update(&bytes);
                }
                Err(_) => {
                    // Selado ausente não é erro: entra só a marca.
                    h.update(b"ausente");
                }
            }
        }

        Ok(hex::encode(h.finalize()))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TOML_BOM: &str = r#"
nome = "tempo-teste"
objetivo = "deixe o teste mais rápido"
comando = ["cargo", "test"]
prefixo_nota = "nota:"
direcao = "menor"
sem_conferencia = "os testes já conferem"
editaveis = ["src/", "tests/foo.rs"]
selados = ["bench/dado.txt"]
"#;

    fn alvo_base() -> Alvo {
        toml::from_str(TOML_BOM).unwrap()
    }

    fn escrever(raiz: &Path, rel: &str, conteudo: &[u8]) {
        let caminho = raiz.join(rel);
        std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        std::fs::write(caminho, conteudo).unwrap();
    }

    #[test]
    fn le_toml_valido() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("alvo.toml");
        std::fs::write(&caminho, TOML_BOM).unwrap();
        let alvo = Alvo::ler(&caminho).unwrap();
        assert_eq!(alvo.tempo_limite_s, 300);
        assert_eq!(alvo.max_tentativas, 20);
    }

    #[test]
    fn recusa_entradas_ruins() {
        let casos: Vec<(&str, Alvo)> = vec![
            (
                "nome ruim",
                Alvo {
                    nome: "Nome_Ruim".into(),
                    ..alvo_base()
                },
            ),
            (
                "comando vazio",
                Alvo {
                    comando: vec![],
                    ..alvo_base()
                },
            ),
            (
                "prefixo vazio",
                Alvo {
                    prefixo_nota: "".into(),
                    ..alvo_base()
                },
            ),
            (
                "tempo baixo",
                Alvo {
                    tempo_limite_s: 0,
                    ..alvo_base()
                },
            ),
            (
                "tempo alto",
                Alvo {
                    tempo_limite_s: 3601,
                    ..alvo_base()
                },
            ),
            (
                "tentativas baixas",
                Alvo {
                    max_tentativas: 0,
                    ..alvo_base()
                },
            ),
            (
                "tentativas altas",
                Alvo {
                    max_tentativas: 201,
                    ..alvo_base()
                },
            ),
            (
                "sem editáveis",
                Alvo {
                    editaveis: vec![],
                    ..alvo_base()
                },
            ),
            (
                "caminho absoluto",
                Alvo {
                    editaveis: vec!["/etc/passwd".into()],
                    ..alvo_base()
                },
            ),
            (
                "com..",
                Alvo {
                    editaveis: vec!["a/../b.rs".into()],
                    ..alvo_base()
                },
            ),
            (
                "com barra invertida",
                Alvo {
                    editaveis: vec!["src\\a.rs".into()],
                    ..alvo_base()
                },
            ),
            (
                "editável igual a selado",
                Alvo {
                    selados: vec!["tests/foo.rs".into()],
                    ..alvo_base()
                },
            ),
            (
                "selado dentro de pasta editável",
                Alvo {
                    selados: vec!["src/segredo.txt".into()],
                    ..alvo_base()
                },
            ),
            (
                "caminho vazio",
                Alvo {
                    editaveis: vec!["".into()],
                    ..alvo_base()
                },
            ),
            (
                "selado que é pasta",
                Alvo {
                    selados: vec!["bench/".into()],
                    ..alvo_base()
                },
            ),
            (
                "sem dizer o que é o resultado",
                Alvo {
                    sem_conferencia: None,
                    ..alvo_base()
                },
            ),
            (
                "resultado e motivo para não conferir",
                Alvo {
                    prefixo_resultado: Some("r:".into()),
                    ..alvo_base()
                },
            ),
            (
                "resultado dentro do que pode mudar",
                Alvo {
                    sem_conferencia: None,
                    arquivos_resultado: vec!["src/saida.txt".into()],
                    ..alvo_base()
                },
            ),
            (
                "rodadas de menos",
                Alvo {
                    rodadas_minimas: 3,
                    ..alvo_base()
                },
            ),
            (
                "editável proibido",
                Alvo {
                    editaveis: vec![".github/workflows/ci.yml".into()],
                    ..alvo_base()
                },
            ),
        ];
        for (nome, alvo) in casos {
            assert!(alvo.validar().is_err(), "deveria recusar: {}", nome);
        }
    }

    #[test]
    fn toque_aceita_pasta_e_arquivo_exato() {
        let alvo = alvo_base();
        alvo.conferir_toque(&["src/a/b.rs".into(), "tests/foo.rs".into()])
            .unwrap();
    }

    #[test]
    fn toque_recusa_o_que_deve() {
        let alvo = alvo_base();
        assert!(alvo.conferir_toque(&["bench/dado.txt".into()]).is_err());
        assert!(alvo.conferir_toque(&["docs/x.md".into()]).is_err());
        assert!(alvo.conferir_toque(&["../fora.rs".into()]).is_err());
        assert!(alvo.conferir_toque(&["Cargo.lock".into()]).is_err());
        assert!(alvo.conferir_toque(&["src/teto.rs".into()]).is_err());
    }

    #[test]
    fn selo_muda_com_selado_e_comando() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_base();
        escrever(dir.path(), "bench/dado.txt", b"v1");
        let alvo_caminho = dir.path().join("alvo.toml");
        std::fs::write(&alvo_caminho, TOML_BOM).unwrap();

        let s1 = alvo.selo(dir.path(), &alvo_caminho).unwrap();

        // mudou o script selado -> selo muda
        escrever(dir.path(), "bench/dado.txt", b"v2");
        let s2 = alvo.selo(dir.path(), &alvo_caminho).unwrap();
        assert_ne!(s1, s2);

        // voltou o conteúdo, mudou o comando -> selo muda
        escrever(dir.path(), "bench/dado.txt", b"v1");
        let outro = Alvo {
            comando: vec!["cargo".into(), "bench".into()],
            ..alvo_base()
        };
        let s3 = outro.selo(dir.path(), &alvo_caminho).unwrap();
        assert_ne!(s1, s3);
    }

    #[test]
    fn selo_nao_muda_com_editavel() {
        let dir = tempfile::tempdir().unwrap();
        let alvo = alvo_base();
        escrever(dir.path(), "bench/dado.txt", b"v1");
        let alvo_caminho = dir.path().join("alvo.toml");
        std::fs::write(&alvo_caminho, TOML_BOM).unwrap();

        let s1 = alvo.selo(dir.path(), &alvo_caminho).unwrap();
        escrever(dir.path(), "src/a/b.rs", b"mudanca");
        let s2 = alvo.selo(dir.path(), &alvo_caminho).unwrap();
        assert_eq!(s1, s2);
    }
}
