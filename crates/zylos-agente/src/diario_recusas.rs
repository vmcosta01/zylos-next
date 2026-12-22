//! F39.95: diário de recusas do provedor.
//!
//! Se um provedor já recusou um conteúdo, o zylos não o reenvia ao mesmo provedor e modelo:
//! o pedido para antes da rede e volta uma recusa local que cita o registro. O diário guarda
//! só hashes sha256 (texto com 20+ caracteres ou imagem); o conteúdo nunca vai para o disco.
//!
//! O gateway guarda o diário em `<casa>/recusas.jsonl` ([`usar_arquivo`] na subida);
//! `ZYLOS_DIARIO_RECUSAS` troca o caminho e `0` desliga. Sem nenhum dos dois (testes, CLI
//! avulsa) o diário fica só na memória, para não sujar a máquina. A leitura é fail-open:
//! arquivo ausente ou linha ilegível não derruba o turno.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::{Mensagem, MotivoParada, Parte, RespostaConversa};

/// Prazo padrão de validade de um registro: 7 dias.
pub const PRAZO_PADRAO_S: i64 = 7 * 24 * 3600;

/// Texto menor que isto (depois de trim) não é registrado.
const MIN_CHARS: usize = 20;

/// Teto de registros na memória; os mais velhos saem.
const MAX_MEM: usize = 2000;

fn sha_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// De que tipo era o conteúdo recusado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modalidade {
    Texto,
    Imagem,
}

/// Uma recusa registrada (só o hash, nunca o conteúdo).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Registro {
    /// Os 12 primeiros hex do hash.
    pub id: String,
    pub hash: String,
    pub modalidade: Modalidade,
    pub provedor: String,
    pub modelo: String,
    /// Unix, em segundos.
    pub em: i64,
}

fn de_partes(partes: &[Parte]) -> Vec<(Modalidade, String)> {
    let mut v = Vec::new();
    for p in partes {
        // Só texto e imagem contam; raciocínio e blocos desconhecidos ficam de fora.
        if let Parte::Texto { texto } = p {
            let t = texto.trim();
            if t.chars().count() >= MIN_CHARS {
                v.push((Modalidade::Texto, sha_hex(t)));
            }
        } else if let Parte::Imagem { base64, .. } = p {
            v.push((Modalidade::Imagem, sha_hex(base64)));
        }
    }
    v
}

/// Os pedaços da última mensagem de entrada (da pessoa ou resultado de ferramenta).
pub fn pedacos(m: &[Mensagem]) -> Vec<(Modalidade, String)> {
    m.iter()
        .rev()
        .find_map(|msg| match msg {
            Mensagem::Usuario { partes } | Mensagem::ResultadoFerramenta { partes, .. } => {
                Some(de_partes(partes))
            }
            Mensagem::Assistente { .. } => None,
        })
        .unwrap_or_default()
}

/// Os pedaços de todas as mensagens de entrada.
pub fn todos_os_pedacos(m: &[Mensagem]) -> Vec<(Modalidade, String)> {
    m.iter()
        .flat_map(|msg| match msg {
            Mensagem::Usuario { partes } | Mensagem::ResultadoFerramenta { partes, .. } => {
                de_partes(partes)
            }
            Mensagem::Assistente { .. } => Vec::new(),
        })
        .collect()
}

/// O diário: na memória, com cópia opcional em JSONL.
pub struct DiarioRecusas {
    caminho: Option<PathBuf>,
    prazo_s: i64,
    regs: Mutex<Vec<Registro>>,
}

impl DiarioRecusas {
    /// Só na memória (sem arquivo).
    pub fn em_memoria(prazo_s: i64) -> Self {
        Self {
            caminho: None,
            prazo_s,
            regs: Mutex::new(Vec::new()),
        }
    }

    /// Abre o diário de um arquivo JSONL. Fail-open: arquivo ausente ou ilegível = vazio;
    /// linha ilegível = pulada (sem mostrar a linha). Nunca entra em pânico.
    pub fn abrir(caminho: PathBuf, prazo_s: i64) -> Self {
        let d = Self {
            caminho: Some(caminho.clone()),
            prazo_s,
            regs: Mutex::new(Vec::new()),
        };
        let Ok(arq) = File::open(&caminho) else {
            return d;
        };
        let mut lidos = Vec::new();
        for linha in BufReader::new(arq).lines() {
            let Ok(l) = linha else {
                tracing::warn!("diário de recusas ilegível; sigo vazio");
                lidos.clear();
                break;
            };
            let l = l.trim();
            if l.is_empty() {
                continue;
            }
            match serde_json::from_str::<Registro>(l) {
                Ok(r) => lidos.push(r),
                Err(_) => tracing::warn!("linha ilegível do diário de recusas ignorada"),
            }
        }
        {
            let mut regs = d.travado();
            regs.extend(lidos);
            cortar(&mut regs);
        }
        d
    }

    fn travado(&self) -> MutexGuard<'_, Vec<Registro>> {
        self.regs.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Registra os pedaços da última entrada ainda não registrados para provedor e modelo.
    pub fn registrar(&self, m: &[Mensagem], provedor: &str, modelo: &str) -> Vec<Registro> {
        let agora = Utc::now().timestamp();
        let mut regs = self.travado();
        let mut conhecidos: HashSet<String> = regs
            .iter()
            // Registro vencido não conta: a recusa nova vale por mais um prazo.
            .filter(|r| {
                r.provedor == provedor
                    && r.modelo == modelo
                    && agora.saturating_sub(r.em) <= self.prazo_s
            })
            .map(|r| r.hash.clone())
            .collect();
        let novos: Vec<Registro> = pedacos(m)
            .into_iter()
            .filter(|(_, h)| conhecidos.insert(h.clone()))
            .map(|(modalidade, hash)| Registro {
                id: hash.chars().take(12).collect(),
                hash,
                modalidade,
                provedor: provedor.to_string(),
                modelo: modelo.to_string(),
                em: agora,
            })
            .collect();
        regs.extend(novos.iter().cloned());
        cortar(&mut regs);
        drop(regs);
        self.anexar(&novos);
        novos
    }

    /// O primeiro registro do mesmo provedor e modelo, ainda no prazo, cujo hash está em
    /// alguma entrada do pedido.
    pub fn ja_recusado(
        &self,
        m: &[Mensagem],
        provedor: &str,
        modelo: &str,
        agora: i64,
    ) -> Option<Registro> {
        let hashes: HashSet<String> = todos_os_pedacos(m).into_iter().map(|(_, h)| h).collect();
        if hashes.is_empty() {
            return None;
        }
        self.travado()
            .iter()
            .find(|r| {
                r.provedor == provedor
                    && r.modelo == modelo
                    && agora.saturating_sub(r.em) <= self.prazo_s
                    && hashes.contains(&r.hash)
            })
            .cloned()
    }

    /// Acrescenta os registros novos ao arquivo. Erro só vira aviso.
    fn anexar(&self, novos: &[Registro]) {
        let Some(caminho) = &self.caminho else {
            return;
        };
        if novos.is_empty() {
            return;
        }
        if let Some(pai) = caminho.parent().filter(|p| !p.as_os_str().is_empty()) {
            if fs::create_dir_all(pai).is_err() {
                tracing::warn!("não criei a pasta do diário de recusas");
            }
        }
        let mut texto = String::new();
        for r in novos {
            if let Ok(l) = serde_json::to_string(r) {
                texto.push_str(&l);
                texto.push('\n');
            }
        }
        let gravou = OpenOptions::new()
            .create(true)
            .append(true)
            .open(caminho)
            .and_then(|mut f| f.write_all(texto.as_bytes()));
        if gravou.is_err() {
            tracing::warn!("diário de recusas não gravado");
        }
    }
}

fn cortar(regs: &mut Vec<Registro>) {
    if regs.len() > MAX_MEM {
        let sobra = regs.len() - MAX_MEM;
        regs.drain(..sobra);
    }
}

/// A resposta local no lugar do reenvio.
pub fn resposta_bloqueada(r: &Registro) -> RespostaConversa {
    let tipo = match r.modalidade {
        Modalidade::Texto => "texto",
        Modalidade::Imagem => "imagem",
    };
    RespostaConversa {
        partes: vec![Parte::texto(format!(
            "O provedor já recusou este conteúdo (registro {}, {tipo}); não reenviei para não \
             gastar cota. Mude o pedido ou use outro modelo.",
            r.id
        ))],
        chamadas: Vec::new(),
        motivo_parada: MotivoParada::Recusa,
        uso: None,
    }
}

static ARQUIVO: OnceLock<PathBuf> = OnceLock::new();

/// O arquivo do diário deste processo (o gateway chama na subida, antes do primeiro pedido).
pub fn usar_arquivo(caminho: PathBuf) {
    let _ = ARQUIVO.set(caminho);
}

/// O diário do processo. `ZYLOS_DIARIO_RECUSAS=0` desliga; outro valor é o caminho do
/// arquivo; sem a variável, o de [`usar_arquivo`] ou só a memória.
pub fn global() -> Option<&'static DiarioRecusas> {
    static GLOBAL: OnceLock<Option<DiarioRecusas>> = OnceLock::new();
    GLOBAL
        .get_or_init(|| match std::env::var("ZYLOS_DIARIO_RECUSAS") {
            Ok(v) if v.trim() == "0" => None,
            Ok(v) if !v.trim().is_empty() => Some(DiarioRecusas::abrir(
                PathBuf::from(v.trim()),
                PRAZO_PADRAO_S,
            )),
            _ => Some(match ARQUIVO.get() {
                Some(p) => DiarioRecusas::abrir(p.clone(), PRAZO_PADRAO_S),
                None => DiarioRecusas::em_memoria(PRAZO_PADRAO_S),
            }),
        })
        .as_ref()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tmp(nome: &str) -> PathBuf {
        let p =
            std::env::temp_dir().join(format!("zylos-recusas-{}-{nome}.jsonl", std::process::id()));
        let _ = fs::remove_file(&p);
        p
    }

    fn img(b64: &str) -> Mensagem {
        Mensagem::Usuario {
            partes: vec![Parte::Imagem {
                mime: "image/png".into(),
                base64: b64.into(),
            }],
        }
    }

    const LONGO: &str = "conteúdo que o provedor recusou e não deve voltar";

    #[test]
    fn recusa_bloqueia_depois_em_outro_historico() {
        let p = tmp("bloqueia");
        let d = DiarioRecusas::abrir(p.clone(), PRAZO_PADRAO_S);
        let novos = d.registrar(&[Mensagem::usuario(LONGO)], "prov", "m1");
        assert_eq!(novos.len(), 1);
        assert_eq!(novos[0].id, novos[0].hash[..12]);
        assert!(d
            .registrar(&[Mensagem::usuario(LONGO)], "prov", "m1")
            .is_empty());
        // Outro processo lendo o mesmo arquivo, outro histórico.
        let d2 = DiarioRecusas::abrir(p.clone(), PRAZO_PADRAO_S);
        let outro = [
            Mensagem::usuario("uma conversa diferente que começa aqui"),
            Mensagem::usuario(LONGO),
        ];
        let r = d2
            .ja_recusado(&outro, "prov", "m1", Utc::now().timestamp())
            .expect("deveria bloquear");
        let resp = resposta_bloqueada(&r);
        assert_eq!(resp.motivo_parada, MotivoParada::Recusa);
        assert!(resp.texto().contains(&r.id));
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn outro_modelo_nao_bloqueia() {
        let d = DiarioRecusas::em_memoria(PRAZO_PADRAO_S);
        d.registrar(&[Mensagem::usuario(LONGO)], "prov", "m1");
        let agora = Utc::now().timestamp();
        let m = [Mensagem::usuario(LONGO)];
        assert!(d.ja_recusado(&m, "prov", "m2", agora).is_none());
        assert!(d.ja_recusado(&m, "outro", "m1", agora).is_none());
    }

    #[test]
    fn fora_do_prazo_nao_bloqueia() {
        let d = DiarioRecusas::em_memoria(10);
        let m = [Mensagem::usuario(LONGO)];
        d.registrar(&m, "prov", "m1");
        let agora = Utc::now().timestamp();
        assert!(d.ja_recusado(&m, "prov", "m1", agora).is_some());
        assert!(d.ja_recusado(&m, "prov", "m1", agora + 11).is_none());
    }

    #[test]
    fn linha_ilegivel_e_ignorada() {
        let p = tmp("lixo");
        let r = |h: char, em| Registro {
            id: h.to_string().repeat(12),
            hash: h.to_string().repeat(64),
            modalidade: Modalidade::Texto,
            provedor: "prov".into(),
            modelo: "m1".into(),
            em,
        };
        let (r1, r2) = (r('a', 100), r('b', 200));
        fs::write(
            &p,
            format!(
                "{}\nlixo{{\n{}\n",
                serde_json::to_string(&r1).unwrap(),
                serde_json::to_string(&r2).unwrap()
            ),
        )
        .unwrap();
        let d = DiarioRecusas::abrir(p.clone(), PRAZO_PADRAO_S);
        assert_eq!(*d.travado(), vec![r1, r2]);
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn arquivo_nao_guarda_o_conteudo() {
        let p = tmp("nao_vaza");
        let texto = "a chave do teste é sk-teste-123 e não pode ir para o disco";
        let d = DiarioRecusas::abrir(p.clone(), PRAZO_PADRAO_S);
        let novos = d.registrar(
            &[Mensagem::usuario(texto), img("aW1hZ2VtIHJlY3VzYWRh")],
            "prov",
            "m1",
        );
        assert_eq!(
            novos.len(),
            1,
            "só a última entrada (a imagem) é registrada"
        );
        d.registrar(&[Mensagem::usuario(texto)], "prov", "m1");
        let bruto = fs::read_to_string(&p).unwrap();
        assert_eq!(bruto.lines().count(), 2);
        assert!(!bruto.contains("sk-teste-123"));
        assert!(!bruto.contains("não pode ir"));
        assert!(!bruto.contains("aW1hZ2VtIHJlY3VzYWRh"));
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn texto_curto_nao_registra() {
        let d = DiarioRecusas::em_memoria(PRAZO_PADRAO_S);
        assert!(d
            .registrar(&[Mensagem::usuario("oi")], "prov", "m1")
            .is_empty());
        let vinte = "a".repeat(MIN_CHARS);
        assert_eq!(
            d.registrar(&[Mensagem::usuario(vinte)], "prov", "m1").len(),
            1
        );
    }

    #[test]
    fn registro_vencido_nao_impede_registrar_de_novo() {
        let d = DiarioRecusas::em_memoria(-1);
        let m = [Mensagem::usuario(LONGO)];
        assert_eq!(d.registrar(&m, "prov", "m1").len(), 1);
        // Com prazo negativo tudo já venceu: a recusa nova vira registro novo.
        assert_eq!(d.registrar(&m, "prov", "m1").len(), 1);
    }
}
