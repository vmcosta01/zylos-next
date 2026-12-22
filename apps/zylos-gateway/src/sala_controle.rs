//! F49.15: controle remoto da tela do dono durante a chamada.
//!
//! Quem está na chamada pede o controle; o dono aprova por alguns minutos (até 30); os
//! cliques e teclas de quem recebeu viram mouse e teclado **no computador onde o gateway
//! roda** (a máquina do dono). Mexer no mouse devolve o controle ao dono na hora. As regras
//! de quem pode o quê ficam em [`zylos_live_comm::controle`]; aqui ficam as travas da
//! máquina, as mesmas da entrada remota ([`crate::remote_input`]):
//!
//! - **Desligado por padrão.** Só liga com `ZYLOS_SALA_CONTROLE=1` e o gateway compilado com
//!   `--features input-injection`.
//! - Botões e teclas só das listas curtas de `remote_input`; atalhos que fogem da janela
//!   (Ctrl+Esc, Alt+Tab e parentes) são recusados; 60 eventos por segundo no máximo.
//! - Teclas que ficaram apertadas são soltas quando o controle acaba.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use zylos_live_comm::controle::{ponto_na_tela, Controle, Recusa, Situacao};

use crate::remote_input::{botao_valido, tecla_permitida, InjetorEntrada, LimiteDeTaxa};

/// Variável que liga o controle remoto na sala (padrão: desligado).
pub const CONTROLE_ENV: &str = "ZYLOS_SALA_CONTROLE";
/// De quanto em quanto tempo o vigia confere o prazo e o mouse do dono.
pub const VIGIA: Duration = Duration::from_millis(250);
/// Quantos pixels o mouse precisa andar sozinho para contar como o dono mexendo.
pub const TOLERANCIA_PX: i32 = 3;

/// Pedidos de controle que chegam pelo WebSocket da sala.
#[derive(Debug, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum PedidoControle {
    /// Pede o controle da tela do dono.
    ControlePedir,
    /// O dono responde ao pedido.
    ControleResponder {
        aceito: bool,
        #[serde(default)]
        minutos: u32,
    },
    /// Termina o controle (o dono ou quem controla).
    ControleDevolver,
    /// Uma ação de quem controla.
    ControleAcao { id: String, acao: Acao },
}

/// Ação no computador do dono. Coordenadas de 0 a 1 na imagem da tela compartilhada.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acao {
    Clique { x: f64, y: f64, botao: String },
    Tecla { tecla: String, apertada: bool },
}

/// O que o controle da sala precisa saber da máquina.
pub trait Tela: Send + Sync {
    /// Tamanho da tela em pixels da imagem capturada (o que o injetor espera).
    fn tamanho(&self) -> Result<(u32, u32), String>;
}

/// O monitor primário deste computador.
pub struct MonitorPrimario;

impl Tela for MonitorPrimario {
    fn tamanho(&self) -> Result<(u32, u32), String> {
        zylos_computer_view::session::tamanho_do_monitor_primario()
    }
}

struct Maquina {
    apertadas: Vec<String>,
    limite: LimiteDeTaxa,
    /// Onde o mouse deveria estar se ninguém mexeu (depois da última ação ou leitura).
    esperada: Option<(i32, i32)>,
}

/// O controle remoto de todas as salas deste gateway (a máquina é uma só).
pub struct ControleDaSala {
    injetor: Arc<dyn InjetorEntrada>,
    tela: Arc<dyn Tela>,
    salas: Mutex<HashMap<String, Controle>>,
    maquina: Mutex<Maquina>,
}

/// O que mudou, para o gateway avisar a sala.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mudanca {
    /// `quem` pediu: avisar o dono.
    Pedido { quem: String },
    /// `para` está com o controle por `segundos`.
    Concedido { para: String, segundos: u64 },
    /// O controle voltou ao dono; `motivo` para a tela.
    Devolvido { de: String, motivo: &'static str },
    /// O dono recusou o pedido de `quem`.
    Recusado { quem: String },
    /// Nada a avisar.
    Nada,
}

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// `true` se apertar `tecla` com `apertadas` já seguradas abriria um atalho do sistema.
fn atalho_bloqueado(apertadas: &[String], tecla: &str) -> bool {
    let tem = |t: &str| apertadas.iter().any(|a| a == t);
    match tecla {
        "Escape" => tem("Control") || tem("Alt"),
        "Tab" => tem("Alt"),
        "Control" => tem("Escape"),
        "Alt" => tem("Escape") || tem("Tab"),
        _ => false,
    }
}

impl ControleDaSala {
    pub fn novo(injetor: Arc<dyn InjetorEntrada>, tela: Arc<dyn Tela>) -> Self {
        Self {
            injetor,
            tela,
            salas: Mutex::new(HashMap::new()),
            maquina: Mutex::new(Maquina {
                apertadas: Vec::new(),
                limite: LimiteDeTaxa::new(),
                esperada: None,
            }),
        }
    }

    /// Liga só com `ZYLOS_SALA_CONTROLE=1` e o injetor real compilado.
    pub fn do_ambiente() -> Option<Arc<Self>> {
        let pedido = std::env::var(CONTROLE_ENV).is_ok_and(|v| v.trim() == "1");
        if !pedido {
            return None;
        }
        #[cfg(feature = "input-injection")]
        {
            match crate::remote_input::InjetorReal::novo() {
                Ok(i) => {
                    tracing::warn!(
                        "controle remoto da sala LIGADO ({CONTROLE_ENV}=1): quem o dono aprovar move o mouse e digita neste computador"
                    );
                    Some(Arc::new(Self::novo(Arc::new(i), Arc::new(MonitorPrimario))))
                }
                Err(e) => {
                    tracing::error!("controle remoto da sala pedido, mas o injetor não subiu: {e}");
                    None
                }
            }
        }
        #[cfg(not(feature = "input-injection"))]
        {
            tracing::error!(
                "{CONTROLE_ENV}=1, mas este gateway foi compilado sem `--features input-injection`: o controle remoto da sala continua desligado"
            );
            None
        }
    }

    /// Quem está com o controle da sala agora.
    pub fn com_controle(&self, sala: &str) -> Option<String> {
        match travar(&self.salas)
            .get(sala)
            .map(|c| c.situacao(Instant::now()))
        {
            Some(Situacao::Concedido { para, .. }) => Some(para),
            _ => None,
        }
    }

    /// Trata um pedido de `quem` (que é dono ou não) na sala.
    pub fn pedido(
        &self,
        sala: &str,
        quem: &str,
        e_dono: bool,
        pedido: PedidoControle,
    ) -> Result<Mudanca, String> {
        let agora = Instant::now();
        match pedido {
            PedidoControle::ControlePedir => {
                if e_dono {
                    return Err("o dono já tem a própria tela".into());
                }
                let mut salas = travar(&self.salas);
                // Uma concessão por máquina: outra sala com controle ativo ocupa o mouse.
                let ocupada = salas.iter().any(|(s, c)| {
                    s != sala && matches!(c.situacao(agora), Situacao::Concedido { .. })
                });
                if ocupada {
                    return Err(Recusa::Ocupado.texto().into());
                }
                salas
                    .entry(sala.to_string())
                    .or_default()
                    .pedir(quem, agora)
                    .map_err(|r| r.texto().to_string())?;
                Ok(Mudanca::Pedido {
                    quem: quem.to_string(),
                })
            }
            PedidoControle::ControleResponder { aceito, minutos } => {
                if !e_dono {
                    return Err("só o dono concede o controle".into());
                }
                let mut salas = travar(&self.salas);
                // De novo aqui: duas salas com pedido pendente não podem ganhar as duas.
                let ocupada = salas.iter().any(|(s, c)| {
                    s != sala && matches!(c.situacao(agora), Situacao::Concedido { .. })
                });
                if aceito && ocupada {
                    return Err(Recusa::Ocupado.texto().into());
                }
                let c = salas.entry(sala.to_string()).or_default();
                let quem_pediu = match c.situacao(agora) {
                    Situacao::Pedido { por } => por,
                    _ => return Err(Recusa::NinguemPediu.texto().into()),
                };
                if aceito {
                    // O mouse do dono, agora, é a referência para notar que ele mexeu; fica
                    // pronta antes de o vigia ver a concessão.
                    travar(&self.maquina).esperada = self.injetor.posicao();
                }
                match c
                    .responder(aceito, minutos, agora)
                    .map_err(|r| r.texto().to_string())?
                {
                    Some((para, ate)) => Ok(Mudanca::Concedido {
                        para,
                        segundos: ate.saturating_duration_since(agora).as_secs(),
                    }),
                    None => Ok(Mudanca::Recusado { quem: quem_pediu }),
                }
            }
            PedidoControle::ControleDevolver => {
                let de = travar(&self.salas)
                    .get_mut(sala)
                    .and_then(|c| c.devolver(quem, e_dono, agora));
                Ok(match de {
                    Some(de) => {
                        self.soltar_teclas();
                        Mudanca::Devolvido {
                            de,
                            motivo: "o controle foi devolvido",
                        }
                    }
                    None => Mudanca::Nada,
                })
            }
            PedidoControle::ControleAcao { id, acao } => {
                // A trava das salas fica segura até a ação acabar: devolver, vencer ou o dono
                // mexer no mouse não passam no meio (ordem das travas: salas, depois máquina).
                let mut salas = travar(&self.salas);
                salas
                    .get_mut(sala)
                    .ok_or_else(|| Recusa::SemControle.texto().to_string())?
                    .acao(quem, &id, None, agora)
                    .map_err(|r| r.texto().to_string())?;
                let r = self.executar(acao).map(|()| Mudanca::Nada);
                drop(salas);
                r
            }
        }
    }

    fn executar(&self, acao: Acao) -> Result<(), String> {
        let mut m = travar(&self.maquina);
        if !m.limite.permite() {
            return Err("ações demais por segundo".into());
        }
        match acao {
            Acao::Clique { x, y, botao } => {
                if !botao_valido(&botao) {
                    return Err("botão inválido".into());
                }
                let (w, h) = self.tela.tamanho()?;
                let (px, py) = ponto_na_tela(x, y, w, h).ok_or("ponto fora da tela")?;
                self.injetor.clique(px, py, &botao)?;
                m.esperada = self.injetor.posicao();
                Ok(())
            }
            Acao::Tecla { tecla, apertada } => {
                if !tecla_permitida(&tecla) {
                    return Err("tecla não permitida".into());
                }
                if apertada {
                    if atalho_bloqueado(&m.apertadas, &tecla) {
                        return Err("atalho do sistema bloqueado".into());
                    }
                    self.injetor.tecla(&tecla, true)?;
                    if !m.apertadas.contains(&tecla) {
                        m.apertadas.push(tecla);
                    }
                } else {
                    self.injetor.tecla(&tecla, false)?;
                    m.apertadas.retain(|a| *a != tecla);
                }
                Ok(())
            }
        }
    }

    /// Solta as teclas que ficaram apertadas (fim do controle).
    fn soltar_teclas(&self) {
        let apertadas = std::mem::take(&mut travar(&self.maquina).apertadas);
        for t in apertadas {
            if let Err(e) = self.injetor.tecla(&t, false) {
                tracing::warn!("controle da sala: tecla {t} não foi solta: {e}");
            }
        }
    }

    /// Alguém saiu da sala: se era quem controlava ou pedia (ou o dono), o controle acaba.
    pub fn saiu(&self, sala: &str, quem: &str, e_dono: bool) -> Mudanca {
        let de = {
            let mut salas = travar(&self.salas);
            let de = salas
                .get_mut(sala)
                .and_then(|c| c.devolver(quem, e_dono, Instant::now()));
            if e_dono {
                salas.remove(sala);
            }
            de
        };
        match de {
            Some(de) => {
                self.soltar_teclas();
                Mudanca::Devolvido {
                    de,
                    motivo: "quem estava no controle saiu",
                }
            }
            None => Mudanca::Nada,
        }
    }

    /// Uma volta do vigia: o prazo venceu ou o dono mexeu no mouse? Devolve as salas cujo
    /// controle acabou, com o motivo.
    pub fn vigiar(&self) -> Vec<(String, Mudanca)> {
        let agora = Instant::now();
        let mut acabou = Vec::new();
        let ativo = {
            let mut salas = travar(&self.salas);
            for (sala, c) in salas.iter_mut() {
                if let Some(de) = c.vencer(agora) {
                    acabou.push((
                        sala.clone(),
                        Mudanca::Devolvido {
                            de,
                            motivo: "o tempo do controle acabou",
                        },
                    ));
                }
            }
            salas
                .iter()
                .find(|(_, c)| matches!(c.situacao(agora), Situacao::Concedido { .. }))
                .map(|(s, _)| s.clone())
        };
        if let Some(sala) = ativo {
            let mexeu = {
                let mut m = travar(&self.maquina);
                let atual = self.injetor.posicao();
                let mexeu = match (m.esperada, atual) {
                    (Some((ex, ey)), Some((ax, ay))) => {
                        (ex - ax).abs() > TOLERANCIA_PX || (ey - ay).abs() > TOLERANCIA_PX
                    }
                    _ => false,
                };
                if m.esperada.is_none() {
                    m.esperada = atual;
                }
                mexeu
            };
            if mexeu {
                let de = travar(&self.salas)
                    .get_mut(&sala)
                    .and_then(|c| c.humano_mexeu(agora));
                if let Some(de) = de {
                    acabou.push((
                        sala,
                        Mudanca::Devolvido {
                            de,
                            motivo: "o dono mexeu no mouse e pegou o controle de volta",
                        },
                    ));
                }
            }
        }
        if !acabou.is_empty() {
            self.soltar_teclas();
        }
        acabou
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Anota o que receberia; o mouse "anda" só quando o teste manda.
    #[derive(Default)]
    struct Falso {
        feito: Mutex<Vec<String>>,
        mouse: Mutex<(i32, i32)>,
    }

    impl InjetorEntrada for Falso {
        fn clique(&self, x: i32, y: i32, botao: &str) -> Result<(), String> {
            *travar(&self.mouse) = (x, y);
            travar(&self.feito).push(format!("clique {x},{y} {botao}"));
            Ok(())
        }
        fn tecla(&self, tecla: &str, apertada: bool) -> Result<(), String> {
            travar(&self.feito).push(format!("tecla {tecla} {apertada}"));
            Ok(())
        }
        fn posicao(&self) -> Option<(i32, i32)> {
            Some(*travar(&self.mouse))
        }
    }

    struct Tela1080;
    impl Tela for Tela1080 {
        fn tamanho(&self) -> Result<(u32, u32), String> {
            Ok((1920, 1080))
        }
    }

    fn montar() -> (Arc<Falso>, ControleDaSala) {
        let f = Arc::new(Falso::default());
        let c = ControleDaSala::novo(f.clone(), Arc::new(Tela1080));
        (f, c)
    }

    fn pedido(json: &str) -> PedidoControle {
        serde_json::from_str(json).unwrap()
    }

    fn conceder(c: &ControleDaSala) {
        c.pedido("s", "b", false, pedido(r#"{"tipo":"controle_pedir"}"#))
            .unwrap();
        let m = c
            .pedido(
                "s",
                "dono",
                true,
                pedido(r#"{"tipo":"controle_responder","aceito":true,"minutos":5}"#),
            )
            .unwrap();
        assert!(
            matches!(m, Mudanca::Concedido { ref para, segundos } if para == "b" && segundos >= 299)
        );
    }

    #[test]
    fn so_o_dono_concede_e_so_quem_recebeu_age() {
        let (f, c) = montar();
        assert!(c
            .pedido("s", "dono", true, pedido(r#"{"tipo":"controle_pedir"}"#))
            .is_err());
        c.pedido("s", "b", false, pedido(r#"{"tipo":"controle_pedir"}"#))
            .unwrap();
        assert!(c
            .pedido(
                "s",
                "b",
                false,
                pedido(r#"{"tipo":"controle_responder","aceito":true}"#)
            )
            .is_err());
        conceder_depois_do_pedido(&c);
        let clique = r#"{"tipo":"controle_acao","id":"1","acao":{"clique":{"x":0.5,"y":0.5,"botao":"left"}}}"#;
        assert!(c.pedido("s", "c", false, pedido(clique)).is_err());
        c.pedido("s", "b", false, pedido(clique)).unwrap();
        assert_eq!(travar(&f.feito).as_slice(), ["clique 960,540 left"]);
        // A mesma ação de novo (resposta perdida) não clica duas vezes.
        assert!(c
            .pedido("s", "b", false, pedido(clique))
            .unwrap_err()
            .contains("já foi recebida"));
    }

    fn conceder_depois_do_pedido(c: &ControleDaSala) {
        c.pedido(
            "s",
            "dono",
            true,
            pedido(r#"{"tipo":"controle_responder","aceito":true}"#),
        )
        .unwrap();
    }

    #[test]
    fn dono_mexendo_no_mouse_pega_o_controle_de_volta() {
        let (f, c) = montar();
        conceder(&c);
        assert!(c.vigiar().is_empty());
        *travar(&f.mouse) = (100, 100);
        let fim = c.vigiar();
        assert_eq!(fim.len(), 1);
        assert!(
            matches!(&fim[0].1, Mudanca::Devolvido { de, motivo } if de == "b" && motivo.contains("mexeu"))
        );
        assert_eq!(c.com_controle("s"), None);
    }

    #[test]
    fn clique_de_quem_controla_nao_conta_como_dono_mexendo() {
        let (_f, c) = montar();
        conceder(&c);
        c.pedido(
            "s",
            "b",
            false,
            pedido(r#"{"tipo":"controle_acao","id":"1","acao":{"clique":{"x":1.0,"y":1.0,"botao":"left"}}}"#),
        )
        .unwrap();
        assert!(c.vigiar().is_empty());
        assert_eq!(c.com_controle("s").as_deref(), Some("b"));
    }

    #[test]
    fn teclas_e_atalhos() {
        let (f, c) = montar();
        conceder(&c);
        let tecla = |id: &str, t: &str, a: bool| {
            pedido(&format!(
                r#"{{"tipo":"controle_acao","id":"{id}","acao":{{"tecla":{{"tecla":"{t}","apertada":{a}}}}}}}"#
            ))
        };
        c.pedido("s", "b", false, tecla("1", "Alt", true)).unwrap();
        assert!(c
            .pedido("s", "b", false, tecla("2", "Tab", true))
            .unwrap_err()
            .contains("atalho"));
        assert!(c.pedido("s", "b", false, tecla("3", "Meta", true)).is_err());
        // Devolver solta o Alt que ficou apertado.
        let m = c
            .pedido("s", "b", false, pedido(r#"{"tipo":"controle_devolver"}"#))
            .unwrap();
        assert!(matches!(m, Mudanca::Devolvido { .. }));
        assert_eq!(
            travar(&f.feito).as_slice(),
            ["tecla Alt true", "tecla Alt false"]
        );
    }

    #[test]
    fn quem_saiu_perde_o_controle_e_outra_sala_espera() {
        let (_f, c) = montar();
        conceder(&c);
        assert!(c
            .pedido("t", "x", false, pedido(r#"{"tipo":"controle_pedir"}"#))
            .is_err());
        assert!(matches!(c.saiu("s", "b", false), Mudanca::Devolvido { .. }));
        c.pedido("t", "x", false, pedido(r#"{"tipo":"controle_pedir"}"#))
            .unwrap();
    }

    #[test]
    fn duas_salas_nao_ganham_o_controle_ao_mesmo_tempo() {
        let (_f, c) = montar();
        c.pedido("s", "b", false, pedido(r#"{"tipo":"controle_pedir"}"#))
            .unwrap();
        c.pedido("t", "x", false, pedido(r#"{"tipo":"controle_pedir"}"#))
            .unwrap();
        let aceitar = r#"{"tipo":"controle_responder","aceito":true}"#;
        c.pedido("s", "d1", true, pedido(aceitar)).unwrap();
        assert!(c.pedido("t", "d2", true, pedido(aceitar)).is_err());
    }

    #[test]
    fn recusa_avisa_quem_pediu() {
        let (_f, c) = montar();
        c.pedido("s", "b", false, pedido(r#"{"tipo":"controle_pedir"}"#))
            .unwrap();
        let m = c
            .pedido(
                "s",
                "dono",
                true,
                pedido(r#"{"tipo":"controle_responder","aceito":false}"#),
            )
            .unwrap();
        assert_eq!(m, Mudanca::Recusado { quem: "b".into() });
    }
}
