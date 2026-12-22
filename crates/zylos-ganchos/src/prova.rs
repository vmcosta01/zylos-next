//! Prova de que cada gancho roda e quanto custa (F57.5), para o `zylos-cli doutor`.
//!
//! Cada gancho do tipo `comando` recebe um pedido de exemplo do seu evento, com a pasta
//! pessoal, os dados do zylos e a pasta de trabalho trocados por uma pasta temporária: nada é
//! escrito nos dados reais. A resposta tem o formato conferido (JSON inválido, campo que o
//! evento não aceita, código de saída diferente de 0 e 2 = FAIL). O custo é o tempo do gancho
//! menos o de um processo vazio aberto do mesmo jeito, medido em pares alternados (3, e até 9
//! quando o resultado fica perto do limite); passa do limite `max(40 ms, metade do processo
//! vazio)` = lento, com o motivo provável.
//!
//! Os tipos `http`, `modelo`, `verificador` e `wasm` não são provados aqui (gastariam rede ou
//! modelo): aparecem como "não provado", com o porquê.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::json;

use crate::rodar::{rodar_comando_com, Saida};
use crate::{Decisao, Entrada, Evento, Gancho, Resposta, Tipo};

/// Menor limite de custo, em milissegundos.
pub const LIMITE_MINIMO_MS: f64 = 40.0;
const PARES_MIN: usize = 3;
const PARES_MAX: usize = 9;
/// Variáveis trocadas pela pasta temporária.
const VARIAVEIS_DE_CASA: [&str; 8] = [
    "HOME",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "ZYLOS_DADOS",
];
/// Começos de comando que costumam explicar um gancho lento.
const LENTOS: [(&str, &str); 9] = [
    (
        "npx",
        "o `npx` procura e às vezes baixa o pacote a cada chamada",
    ),
    ("uvx", "o `uvx` monta o ambiente a cada chamada"),
    ("docker", "abre um contêiner a cada chamada"),
    ("powershell", "o PowerShell demora para abrir"),
    ("pwsh", "o PowerShell demora para abrir"),
    ("node", "abre o Node a cada chamada"),
    ("python", "abre o Python a cada chamada"),
    ("python3", "abre o Python a cada chamada"),
    ("cargo", "o `cargo` confere o projeto a cada chamada"),
];

/// O resultado da prova de um gancho.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "situacao", content = "motivo", rename_all = "snake_case")]
pub enum Veredito {
    Ok,
    /// Rodou certo, mas custa acima do limite; o texto diz quanto e o motivo provável.
    Lento(String),
    /// Não rodou ou respondeu fora do formato.
    Falhou(String),
    /// Não dá para provar sem gastar rede ou modelo.
    NaoProvado(String),
}

/// A prova de um gancho.
#[derive(Debug, Clone, Serialize)]
pub struct Prova {
    pub nome: String,
    pub fonte: String,
    pub evento: Evento,
    pub veredito: Veredito,
    /// Mediana do gancho menos a do processo vazio.
    pub custo_ms: Option<f64>,
    pub vazio_ms: Option<f64>,
    pub limite_ms: Option<f64>,
    pub pares: usize,
}

/// O pedido de exemplo de um evento, apontando para `pasta`.
pub fn entrada_de_exemplo(g: &Gancho, pasta: &Path) -> Entrada {
    let ev = g.evento;
    let ferramenta = ev.tem_ferramenta().then(|| {
        g.ferramentas
            .iter()
            .find(|f| !f.contains('*'))
            .cloned()
            .unwrap_or_else(|| "arquivo.ler".to_string())
    });
    Entrada {
        evento: ev,
        execucao_id: "prova-do-doutor".into(),
        bot: "prova".into(),
        pasta: Some(pasta.display().to_string()),
        argumentos: matches!(
            ev,
            Evento::AntesFerramenta | Evento::DepoisFerramenta | Evento::PedidoAprovacao
        )
        .then(|| json!({"caminho": "exemplo.txt"})),
        resultado: (ev == Evento::DepoisFerramenta).then(|| "conteúdo de exemplo".into()),
        erro: (ev == Evento::DepoisFerramenta).then_some(false),
        texto_final: (ev == Evento::FimTurno).then(|| "pronto".into()),
        caminho: (ev == Evento::ArquivoMudou).then(|| "exemplo.txt".into()),
        tarefa: Some("exemplo do doutor".into()),
        mensagem: (ev == Evento::EnviarMensagem).then(|| "olá".into()),
        orientacoes: if ev == Evento::Orientacao {
            vec!["exemplo".into()]
        } else {
            Vec::new()
        },
        ferramenta,
        ..Entrada::default()
    }
}

/// Os campos da resposta que este evento não aceita (resposta fora do formato).
pub fn campos_fora_do_evento(ev: Evento, r: &Resposta) -> Vec<&'static str> {
    let mut fora = Vec::new();
    if r.argumentos.is_some() && ev != Evento::AntesFerramenta {
        fora.push("argumentos");
    }
    if r.resultado.is_some() && ev != Evento::DepoisFerramenta {
        fora.push("resultado");
    }
    if r.continuar.is_some() && ev != Evento::FimTurno {
        fora.push("continuar");
    }
    if r.mensagem.is_some() && ev != Evento::EnviarMensagem {
        fora.push("mensagem");
    }
    if r.decisao == Some(Decisao::Bloquear) && !ev.pode_bloquear() {
        fora.push("decisao=bloquear");
    }
    fora
}

/// Uma pasta temporária com `casa/` e `projeto/`, apagada ao sair.
struct Temporaria(PathBuf);

impl Temporaria {
    fn nova(base: &Path) -> std::io::Result<Self> {
        static CONTADOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = CONTADOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let unico = format!("zylos-prova-{}-{agora}-{n}", std::process::id());
        let raiz = base.join(unico);
        std::fs::create_dir_all(raiz.join("casa"))?;
        std::fs::create_dir_all(raiz.join("projeto"))?;
        Ok(Self(raiz))
    }
}

impl Drop for Temporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn mediana(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    if v.len().is_multiple_of(2) {
        (v[m - 1] + v[m]) / 2.0
    } else {
        v[m]
    }
}

fn motivo_lento(comando: &str) -> &'static str {
    let primeiro = comando
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .trim_end_matches(".exe")
        .trim_end_matches(".cmd")
        .to_ascii_lowercase();
    LENTOS
        .iter()
        .find(|(p, _)| *p == primeiro)
        .map(|(_, m)| *m)
        .unwrap_or("o próprio comando demora; rode-o à mão com o mesmo JSON para ver onde")
}

async fn medir(g: &Gancho, entrada: &Entrada, pasta: &Path, amb: &[(&str, &Path)]) -> (Saida, f64) {
    let t = Instant::now();
    let s = rodar_comando_com(g, entrada, Some(pasta), amb).await;
    (s, t.elapsed().as_secs_f64() * 1000.0)
}

/// Prova um gancho. `base` é onde criar a pasta temporária (normalmente `std::env::temp_dir()`).
pub async fn provar(g: &Gancho, base: &Path) -> Prova {
    let mut prova = Prova {
        nome: g.nome.clone(),
        fonte: g.fonte.clone(),
        evento: g.evento,
        veredito: Veredito::Ok,
        custo_ms: None,
        vazio_ms: None,
        limite_ms: None,
        pares: 0,
    };
    if g.tipo != Tipo::Comando {
        let porque = match g.tipo {
            Tipo::Http => "manda um POST de verdade",
            Tipo::Modelo | Tipo::Verificador => "gasta modelo",
            _ => "roda dentro de um mod",
        };
        prova.veredito =
            Veredito::NaoProvado(format!("tipo {:?}: {porque}", g.tipo).to_lowercase());
        return prova;
    }
    let tmp = match Temporaria::nova(base) {
        Ok(t) => t,
        Err(e) => {
            prova.veredito =
                Veredito::Falhou(format!("não consegui criar a pasta temporária: {e}"));
            return prova;
        }
    };
    let casa = tmp.0.join("casa");
    let projeto = tmp.0.join("projeto");
    let amb: Vec<(&str, &Path)> = VARIAVEIS_DE_CASA
        .iter()
        .map(|k| (*k, casa.as_path()))
        .collect();
    let entrada = entrada_de_exemplo(g, &projeto);
    let vazio = Gancho {
        nome: "vazio".into(),
        comando: Some("exit 0".into()),
        ..g.clone()
    };

    let (mut tempos_g, mut tempos_v) = (Vec::new(), Vec::new());
    while prova.pares < PARES_MAX {
        let (_, tv) = medir(&vazio, &entrada, &projeto, &amb).await;
        let (saida, tg) = medir(g, &entrada, &projeto, &amb).await;
        prova.pares += 1;
        match saida {
            Saida::Falhou(m) | Saida::Ilegivel(m) => {
                prova.veredito = Veredito::Falhou(m);
                return prova;
            }
            Saida::Resposta(r) => {
                let fora = campos_fora_do_evento(g.evento, &r);
                if !fora.is_empty() {
                    prova.veredito = Veredito::Falhou(format!(
                        "respondeu {} em `{}`, que não aceita",
                        fora.join(", "),
                        serde_json::to_value(g.evento)
                            .ok()
                            .and_then(|v| v.as_str().map(str::to_string))
                            .unwrap_or_default()
                    ));
                    return prova;
                }
            }
        }
        tempos_v.push(tv);
        tempos_g.push(tg);
        if prova.pares >= PARES_MIN {
            let v = mediana(&mut tempos_v.clone());
            let custo = (mediana(&mut tempos_g.clone()) - v).max(0.0);
            let limite = LIMITE_MINIMO_MS.max(v / 2.0);
            // Longe do limite, 3 pares bastam; perto dele, mais pares até 9.
            if custo < limite / 2.0 || custo > limite * 2.0 {
                break;
            }
        }
    }
    let v = mediana(&mut tempos_v);
    let custo = (mediana(&mut tempos_g) - v).max(0.0);
    let limite = LIMITE_MINIMO_MS.max(v / 2.0);
    prova.vazio_ms = Some(v);
    prova.custo_ms = Some(custo);
    prova.limite_ms = Some(limite);
    if custo > limite {
        prova.veredito = Veredito::Lento(format!(
            "custa {custo:.0} ms a mais que um processo vazio (limite {limite:.0} ms): {}",
            motivo_lento(g.comando.as_deref().unwrap_or_default())
        ));
    }
    prova
}

/// Prova todos; lista vazia continua vazia (quem mostra diz "nenhum gancho").
pub async fn provar_todos(ganchos: &[Gancho], base: &Path) -> Vec<Prova> {
    let mut v = Vec::with_capacity(ganchos.len());
    for g in ganchos {
        v.push(provar(g, base).await);
    }
    v
}

/// Um tempo-limite mais curto para a prova, para um gancho travado não segurar o doutor.
pub fn para_prova(mut g: Gancho, teto: Duration) -> Gancho {
    let s = g.tempo_limite().min(teto).as_secs().max(1);
    g.tempo_limite_s = Some(s);
    g
}

#[cfg(all(test, unix))]
mod testes {
    use super::*;

    fn gancho(evento: Evento, comando: &str) -> Gancho {
        Gancho {
            nome: "teste".into(),
            evento,
            ferramentas: vec![],
            tipo: Tipo::Comando,
            comando: Some(comando.into()),
            url: None,
            instrucao: None,
            bot: None,
            tempo_limite_s: Some(10),
            se_falhar: None,
            pausa: false,
            modulo: None,
            fonte: "teste.toml".into(),
        }
    }

    #[tokio::test]
    async fn gancho_que_le_o_pedido_e_libera_passa() {
        let base = tempfile::tempdir().unwrap();
        let p = provar(
            &gancho(Evento::AntesFerramenta, "cat >/dev/null; echo '{}'"),
            base.path(),
        )
        .await;
        assert_eq!(p.veredito, Veredito::Ok, "{p:?}");
        assert!(p.pares >= PARES_MIN);
        assert!(p.custo_ms.is_some());
    }

    #[tokio::test]
    async fn gancho_quebrado_da_fail() {
        let base = tempfile::tempdir().unwrap();
        for cmd in [
            "exit 1",
            "echo '{\"decisao\": \"talvez\"}'",
            "programa-que-nao-existe-xyz",
        ] {
            let p = provar(&gancho(Evento::AntesFerramenta, cmd), base.path()).await;
            assert!(matches!(p.veredito, Veredito::Falhou(_)), "{cmd}: {p:?}");
        }
        // Campo que o evento não aceita.
        let p = provar(
            &gancho(Evento::FimSessao, "echo '{\"resultado\": \"x\"}'"),
            base.path(),
        )
        .await;
        assert!(
            matches!(&p.veredito, Veredito::Falhou(m) if m.contains("resultado")),
            "{p:?}"
        );
    }

    #[tokio::test]
    async fn gancho_lento_nomeia_o_motivo() {
        let base = tempfile::tempdir().unwrap();
        let p = provar(&gancho(Evento::FimSessao, "sleep 0.3"), base.path()).await;
        match p.veredito {
            Veredito::Lento(m) => {
                assert!(m.contains("ms a mais") && m.contains("rode-o à mão"), "{m}")
            }
            outro => panic!("{outro:?}"),
        }
        assert_eq!(motivo_lento("npx -y algo"), LENTOS[0].1);
        assert_eq!(motivo_lento("C:\\bin\\python.exe x.py"), LENTOS[6].1);
    }

    #[tokio::test]
    async fn nada_e_escrito_nos_dados_reais() {
        let base = tempfile::tempdir().unwrap();
        let real = std::env::var("HOME").unwrap_or_default();
        let marca = format!("zylos-prova-marca-{}", std::process::id());
        let cmd =
            format!("touch \"$HOME/{marca}\" \"$ZYLOS_DADOS/{marca}\" ./{marca}; echo '{{}}'");
        let p = provar(&gancho(Evento::InicioSessao, &cmd), base.path()).await;
        assert_eq!(p.veredito, Veredito::Ok, "{p:?}");
        assert!(
            !Path::new(&real).join(&marca).exists(),
            "escreveu na casa real"
        );
        assert!(!std::env::current_dir().unwrap().join(&marca).exists());
        // A pasta temporária foi apagada.
        assert_eq!(std::fs::read_dir(base.path()).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn tipos_sem_prova_e_lista_vazia() {
        let base = tempfile::tempdir().unwrap();
        let mut g = gancho(Evento::FimTurno, "");
        g.tipo = Tipo::Modelo;
        let p = provar(&g, base.path()).await;
        assert!(matches!(p.veredito, Veredito::NaoProvado(_)));
        assert!(provar_todos(&[], base.path()).await.is_empty());
    }

    #[test]
    fn exemplo_preenche_o_que_o_evento_usa() {
        let g = gancho(Evento::DepoisFerramenta, "x");
        let e = entrada_de_exemplo(&g, Path::new("/tmp/p"));
        assert_eq!(e.ferramenta.as_deref(), Some("arquivo.ler"));
        assert!(e.resultado.is_some() && e.argumentos.is_some());
        let e = entrada_de_exemplo(&gancho(Evento::FimTurno, "x"), Path::new("/tmp/p"));
        assert!(e.ferramenta.is_none() && e.texto_final.is_some());
    }
}
