//! Registro de decisões reais e desfechos, para treino do decisor.
//!
//! Cada decisão gravada vira uma linha JSON no arquivo do dia
//! (`decisor-AAAA-MM-DD.jsonl`): primeiro o caso, depois o desfecho
//! anotado por quem decidiu. [`juntar`] relê a pasta e monta exemplos
//! de treino unindo caso e desfecho pelo id.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::sombra::{Gravador, Registro};
use crate::{Caso, Distribuicao};

/// Gravador de registros em arquivos JSONL, um por dia (UTC).
///
/// Antes de gravar, passa o `estado` do caso pela função `mascarar`,
/// que deve anonimizar o texto (o daemon passa o anonimizador do
/// zylos-egress). Erros de disco são apenas reportados com
/// `eprintln!`: gravar nunca derruba quem chamou.
pub struct GravadorJsonl {
    pasta: PathBuf,
    mascarar: crate::sombra::Mascarar,
}

/// Uma trava só para o gravador e para `anotar_desfecho`: as linhas não se misturam.
static TRAVA: Mutex<()> = Mutex::new(());

impl GravadorJsonl {
    /// Cria um gravador que escreve em `pasta`, mascarando o estado
    /// de cada caso com `mascarar`.
    pub fn novo(pasta: impl Into<PathBuf>, mascarar: crate::sombra::Mascarar) -> Self {
        Self {
            pasta: pasta.into(),
            mascarar,
        }
    }

    /// Segundos desde a época Unix, ou 0 se o relógio estiver atrás.
    fn agora_segundos() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// Caminho do arquivo do dia `segundos` (UTC) dentro da pasta.
    fn caminho_dia(&self, segundos: u64) -> PathBuf {
        self.pasta
            .join(format!("decisor-{}.jsonl", dia_utc(segundos)))
    }
}

impl Gravador for GravadorJsonl {
    fn desfecho(&self, caso_id: &str, opcao_certa: &str, fonte: &str) {
        if let Err(e) = anotar_desfecho(&self.pasta, caso_id, opcao_certa, fonte) {
            eprintln!("decisor: falha ao anotar desfecho: {e}");
        }
    }

    fn gravar(&self, r: &Registro) {
        let _trava = match TRAVA.lock() {
            Ok(trava) => trava,
            Err(erro) => erro.into_inner(),
        };
        let segundos = Self::agora_segundos();
        let mut caso = r.caso.clone();
        caso.estado = (self.mascarar)(&caso.estado);
        let linha = serde_json::json!({
        "tipo": "caso",
        "hora": segundos,
         "caso": caso,
         "escolha_da_regra": r.escolha_da_regra,
          "decisor": r.decisor,
        "sombra": r.sombra,
        "erro": r.erro,
         "ms": r.ms,
        })
        .to_string();
        if let Err(e) = self.escrever(&linha, segundos) {
            eprintln!("decisor: falha ao gravar registro: {e}");
        }
    }
}

/// Acrescenta uma linha ao fim do arquivo, isolando uma linha final cortada por queda.
fn anexar(caminho: &Path, linha: &str) -> io::Result<()> {
    let mut arquivo = OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .open(caminho)?;
    let mut dados = String::new();
    if arquivo.metadata()?.len() > 0 {
        arquivo.seek(SeekFrom::End(-1))?;
        let mut ultimo = [0u8];
        arquivo.read_exact(&mut ultimo)?;
        if ultimo != *b"\n" {
            dados.push('\n');
        }
    }
    dados.push_str(linha);
    dados.push('\n');
    arquivo.write_all(dados.as_bytes())?;
    arquivo.sync_data()
}

impl GravadorJsonl {
    /// Acrescenta uma linha ao arquivo do dia atual, criando a pasta
    /// e o arquivo se preciso.
    fn escrever(&self, linha: &str, segundos: u64) -> io::Result<()> {
        fs::create_dir_all(&self.pasta)?;
        anexar(&self.caminho_dia(segundos), linha)
    }
}

/// Anota o desfecho de um caso já gravado, no arquivo do dia atual.
///
/// Acrescenta uma linha `{"tipo":"desfecho", ...}` com a opção certa
/// e a fonte do desfecho. Cria a pasta se faltar.
pub fn anotar_desfecho(
    pasta: &Path,
    caso_id: &str,
    opcao_certa: &str,
    fonte: &str,
) -> io::Result<()> {
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let linha = serde_json::json!({
     "tipo": "desfecho",
     "hora": segundos,
     "caso_id": caso_id,
     "opcao_certa": opcao_certa,
     "fonte": fonte,
    })
    .to_string();
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    fs::create_dir_all(pasta)?;
    anexar(
        &pasta.join(format!("decisor-{}.jsonl", dia_utc(segundos))),
        &linha,
    )
}

/// Um exemplo de treino: um caso com desfecho conhecido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exemplo {
    /// O caso observado.
    pub caso: Caso,
    /// A escolha feita pelas regras.
    pub escolha_da_regra: String,
    /// Distribuição do decisor em sombra, se houver.
    #[serde(default)]
    pub sombra: Option<Distribuicao>,
    /// A opção certa, segundo o desfecho.
    pub opcao_certa: String,
    /// Fonte do desfecho.
    pub fonte: String,
}

/// Uma decisão gravada, com o desfecho se alguém o anotou.
#[derive(Debug, Clone, PartialEq)]
pub struct Observado {
    /// Hora (segundos Unix) da última notícia: o desfecho ou, sem ele, a própria decisão.
    pub hora: u64,
    pub caso: Caso,
    pub escolha_da_regra: String,
    pub sombra: Option<Distribuicao>,
    /// A opção certa e a fonte do último desfecho anotado.
    pub desfecho: Option<(String, String)>,
}

/// Lê todos os `decisor-*.jsonl` da pasta em ordem de nome e junta
/// casos e desfechos pelo id.
///
/// O último desfecho de um caso vence. Casos sem desfecho e
/// desfechos cuja opção certa não está entre as opções do caso são
/// descartados. Linhas que não parseiam são ignoradas.
pub fn juntar(pasta: &Path) -> io::Result<Vec<Exemplo>> {
    Ok(observados(pasta)?
        .into_iter()
        .filter_map(|o| {
            let (opcao_certa, fonte) = o.desfecho?;
            Some(Exemplo {
                caso: o.caso,
                escolha_da_regra: o.escolha_da_regra,
                sombra: o.sombra,
                opcao_certa,
                fonte,
            })
        })
        .collect())
}

/// Todas as decisões gravadas na pasta, com ou sem desfecho. Desfecho cuja opção certa não está
/// entre as opções do caso não conta.
pub fn observados(pasta: &Path) -> io::Result<Vec<Observado>> {
    let mut entradas: Vec<PathBuf> = Vec::new();
    for entrada in fs::read_dir(pasta)? {
        let entrada = entrada?;
        let caminho = entrada.path();
        if let Some(nome) = caminho.file_name().and_then(|n| n.to_str()) {
            if nome.starts_with("decisor-") && nome.ends_with(".jsonl") {
                entradas.push(caminho);
            }
        }
    }
    entradas.sort();

    let mut casos: Vec<Observado> = Vec::new();
    // O último desfecho anotado para um caso vence.
    let mut desfechos: std::collections::HashMap<String, (u64, String, String)> =
        std::collections::HashMap::new();
    for caminho in entradas {
        let conteudo = fs::read_to_string(&caminho)?;
        for linha in conteudo.lines() {
            let linha = linha.trim();
            if linha.is_empty() {
                continue;
            }
            let Ok(valor) = serde_json::from_str::<serde_json::Value>(linha) else {
                continue;
            };
            let hora = valor["hora"].as_u64().unwrap_or(0);
            match valor.get("tipo").and_then(|t| t.as_str()) {
                Some("caso") => {
                    let Ok(caso) = serde_json::from_value::<Caso>(valor["caso"].clone()) else {
                        continue;
                    };
                    let Ok(escolha_da_regra) =
                        serde_json::from_value::<String>(valor["escolha_da_regra"].clone())
                    else {
                        continue;
                    };
                    let sombra = match serde_json::from_value::<Option<Distribuicao>>(
                        valor["sombra"].clone(),
                    ) {
                        Ok(sombra) => sombra,
                        Err(_) => continue,
                    };
                    casos.push(Observado {
                        hora,
                        caso,
                        escolha_da_regra,
                        sombra,
                        desfecho: None,
                    });
                }
                Some("desfecho") => {
                    let Ok(caso_id) = serde_json::from_value::<String>(valor["caso_id"].clone())
                    else {
                        continue;
                    };
                    let Ok(opcao_certa) =
                        serde_json::from_value::<String>(valor["opcao_certa"].clone())
                    else {
                        continue;
                    };
                    let Ok(fonte) = serde_json::from_value::<String>(valor["fonte"].clone()) else {
                        continue;
                    };
                    desfechos.insert(caso_id, (hora, opcao_certa, fonte));
                }
                _ => {}
            }
        }
    }

    for observado in &mut casos {
        let Some((hora, opcao_certa, fonte)) = desfechos.get(&observado.caso.id) else {
            continue;
        };
        if observado.caso.opcoes.iter().any(|o| o.id == *opcao_certa) {
            observado.hora = observado.hora.max(*hora);
            observado.desfecho = Some((opcao_certa.clone(), fonte.clone()));
        }
    }
    Ok(casos)
}

/// Converte segundos desde a época Unix para a data UTC
/// `AAAA-MM-DD`, sem crate de data (algoritmo civil-from-days).
pub fn dia_utc(segundos: u64) -> String {
    let dias = (segundos / 86_400) as i64;
    // Algoritmo de Howard Hinnant (civil_from_days), deslocado para
    // que o ano civil comece em março.
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let ano = if m <= 2 { y + 1 } else { y };
    format!("{ano:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::sombra::Registro;
    use crate::{Opcao, Ponto};
    use std::sync::atomic::{AtomicU64, Ordering};

    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    /// Pasta temporária única, removida ao sair do escopo.
    struct PastaTemporaria(PathBuf);

    impl PastaTemporaria {
        fn nova() -> Self {
            let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
            let caminho = std::env::temp_dir().join(format!(
                "zylos-decisor-teste-{}-{}",
                std::process::id(),
                n
            ));
            fs::create_dir_all(&caminho).unwrap();
            Self(caminho)
        }

        fn caminho(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for PastaTemporaria {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn opcao(id: &str) -> Opcao {
        Opcao {
            id: id.to_string(),
            descricao: format!("descrição de {id}"),
        }
    }

    fn caso(id: &str, estado: &str) -> Caso {
        Caso {
            id: id.to_string(),
            ponto: Ponto::Roteador,
            estado: estado.to_string(),
            opcoes: vec![opcao("a"), opcao("b")],
        }
    }

    fn registro(caso: Caso, escolha: &str) -> Registro {
        Registro {
            caso,
            escolha_da_regra: escolha.to_string(),
            decisor: "teste".to_string(),
            sombra: None,
            erro: None,
            ms: 0,
        }
    }

    #[test]
    fn dia_utc_converte_datas() {
        assert_eq!(dia_utc(0), "1970-01-01");
        assert_eq!(dia_utc(951_782_400), "2000-02-29");
        assert_eq!(dia_utc(1_798_000_000), "2026-12-23");
    }

    #[test]
    fn grava_e_junta_exemplo_mascarado() {
        let pasta = PastaTemporaria::nova();
        let gravador = GravadorJsonl::novo(
            pasta.caminho(),
            std::sync::Arc::new(|estado: &str| estado.replace("segredo", "***")),
        );
        gravador.gravar(&registro(caso("c1", "estado com segredo"), "a"));
        gravador.gravar(&registro(caso("c2", "outro estado"), "b"));
        anotar_desfecho(pasta.caminho(), "c1", "a", "regra").unwrap();

        let exemplos = juntar(pasta.caminho()).unwrap();
        assert_eq!(exemplos.len(), 1);
        let exemplo = &exemplos[0];
        assert_eq!(exemplo.caso.id, "c1");
        assert_eq!(exemplo.caso.estado, "estado com ***");
        assert_eq!(exemplo.escolha_da_regra, "a");
        assert_eq!(exemplo.opcao_certa, "a");
        assert_eq!(exemplo.fonte, "regra");
        assert!(exemplo.sombra.is_none());
    }

    #[test]
    fn desfecho_do_gravador_vira_exemplo() {
        let pasta = PastaTemporaria::nova();
        let gravador = GravadorJsonl::novo(pasta.caminho(), std::sync::Arc::new(|e| e.to_string()));
        gravador.gravar(&registro(caso("c1", "estado"), "a"));
        gravador.desfecho("c1", "b", "pessoa");

        let exemplos = juntar(pasta.caminho()).unwrap();
        assert_eq!(exemplos.len(), 1);
        assert_eq!(exemplos[0].caso.id, "c1");
        assert_eq!(exemplos[0].opcao_certa, "b");
        assert_eq!(exemplos[0].fonte, "pessoa");
    }

    #[test]
    fn desfecho_com_opcao_invalida_e_descartado() {
        let pasta = PastaTemporaria::nova();
        let gravador = GravadorJsonl::novo(pasta.caminho(), std::sync::Arc::new(|e| e.to_string()));
        gravador.gravar(&registro(caso("c1", "estado"), "a"));
        anotar_desfecho(pasta.caminho(), "c1", "inexistente", "regra").unwrap();

        assert!(juntar(pasta.caminho()).unwrap().is_empty());
    }

    #[test]
    fn linha_quebrada_e_ignorada() {
        let pasta = PastaTemporaria::nova();
        let gravador = GravadorJsonl::novo(pasta.caminho(), std::sync::Arc::new(|e| e.to_string()));
        gravador.gravar(&registro(caso("c1", "estado"), "a"));
        anotar_desfecho(pasta.caminho(), "c1", "a", "regra").unwrap();

        // Acrescenta uma linha quebrada no arquivo do dia.
        let mut arquivos = fs::read_dir(pasta.caminho())
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("jsonl"))
            .collect::<Vec<_>>();
        arquivos.sort();
        let mut arquivo = OpenOptions::new().append(true).open(&arquivos[0]).unwrap();
        writeln!(arquivo, "isto nao e json").unwrap();
        drop(arquivo);

        let exemplos = juntar(pasta.caminho()).unwrap();
        assert_eq!(exemplos.len(), 1);
        assert_eq!(exemplos[0].opcao_certa, "a");
    }

    #[test]
    fn ultimo_desfecho_vence() {
        let pasta = PastaTemporaria::nova();
        let gravador = GravadorJsonl::novo(pasta.caminho(), std::sync::Arc::new(|e| e.to_string()));
        gravador.gravar(&registro(caso("c1", "estado"), "a"));
        anotar_desfecho(pasta.caminho(), "c1", "a", "primeira").unwrap();
        anotar_desfecho(pasta.caminho(), "c1", "b", "segunda").unwrap();

        let exemplos = juntar(pasta.caminho()).unwrap();
        assert_eq!(exemplos.len(), 1);
        assert_eq!(exemplos[0].opcao_certa, "b");
        assert_eq!(exemplos[0].fonte, "segunda");
    }

    #[test]
    fn pasta_inexistente_devolve_erro() {
        let pasta = PastaTemporaria::nova();
        let caminho = pasta.caminho().join("nao-existe");
        assert!(juntar(&caminho).is_err());
    }
}
