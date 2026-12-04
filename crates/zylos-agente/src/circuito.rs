//! Disjuntor (circuit breaker) para chamadas aos verificadores.
//!
//! Depois de `falhas` falhas seguidas o portão abre: por `esfriar` o chamador
//! recebe `Negar` (decisão segura: o pedido vai para a pessoa). Depois do
//! esfriamento passa UMA chamada de prova; prova boa fecha, prova ruim reabre.
//! Se a prova nunca registra resultado (tarefa cancelada, pânico), depois de
//! `PRAZO_PROVA` uma nova prova é concedida. Todo o tempo é injetado
//! (`Instant` passado pelo chamador), então os testes são determinísticos.

/// Quantas falhas seguidas abrem o portão.
pub const FALHAS_PARA_ABRIR: u32 = 3;

/// Quanto tempo o portão fica aberto antes da chamada de prova.
pub const ESFRIAR: std::time::Duration = std::time::Duration::from_secs(30);

/// Prazo máximo de uma prova: se o resultado não chegar até aqui, uma nova
/// prova é concedida (evita MeioAberto para sempre).
pub const PRAZO_PROVA: std::time::Duration = std::time::Duration::from_secs(120);

/// Estado do disjuntor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    /// Normal: pode chamar o verificador.
    Fechado,
    /// Verificador doente: negar tudo até o esfriamento terminar.
    Aberto,
    /// Uma chamada de prova em andamento.
    MeioAberto,
}

/// O que o chamador pode fazer agora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permissao {
    /// Pode chamar o verificador.
    Chamar,
    /// Pode chamar: é a única tentativa de prova depois do esfriamento.
    Prova,
    /// NÃO chame: trate como "verificador fora do ar" (decisão segura). `resta` = quanto falta para a próxima tentativa.
    Negar { resta: std::time::Duration },
}

/// Mudança de estado que vira evidência no rastro da execução.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Mudanca {
    pub de: Estado,
    pub para: Estado,
    pub falhas_seguidas: u32,
    pub motivo: String,
}

/// Estado interno privado do disjuntor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Interno {
    Fechado,
    Aberto {
        aberto_em: std::time::Instant,
    },
    /// Prova em andamento; `desde` é quando a prova começou (para o prazo).
    MeioAberto {
        desde: std::time::Instant,
    },
}

/// Disjuntor com tempo injetado.
pub struct Circuito {
    nome: String,
    falhas_para_abrir: u32,
    esfriar: std::time::Duration,
    prazo_prova: std::time::Duration,
    estado: Interno,
    falhas: u32,
}

impl Circuito {
    /// Disjuntor padrão: 3 falhas, 30 s de esfriamento, 120 s de prazo de prova.
    pub fn novo(nome: &str) -> Self {
        Self::com_limites(nome, FALHAS_PARA_ABRIR, ESFRIAR, PRAZO_PROVA)
    }

    /// Disjuntor com limites próprios. `falhas` precisa ser >= 1.
    pub fn com_limites(
        nome: &str,
        falhas: u32,
        esfriar: std::time::Duration,
        prazo_prova: std::time::Duration,
    ) -> Self {
        Circuito {
            nome: nome.to_owned(),
            falhas_para_abrir: falhas.max(1),
            esfriar,
            prazo_prova,
            estado: Interno::Fechado,
            falhas: 0,
        }
    }

    /// Nome do disjuntor (para o rastro).
    pub fn nome(&self) -> &str {
        &self.nome
    }

    /// Estado atual.
    pub fn estado(&self) -> Estado {
        match self.estado {
            Interno::Fechado => Estado::Fechado,
            Interno::Aberto { .. } => Estado::Aberto,
            Interno::MeioAberto { .. } => Estado::MeioAberto,
        }
    }

    /// Quantas falhas seguidas o portão já contou.
    pub fn falhas_seguidas(&self) -> u32 {
        self.falhas
    }

    /// O chamador pode chamar o verificador neste instante?
    pub fn permite_em(&mut self, agora: std::time::Instant) -> Permissao {
        match self.estado {
            Interno::Fechado => Permissao::Chamar,
            Interno::MeioAberto { desde } => {
                // Prazo da prova: quando estourar, concede uma nova prova
                // (o resultado anterior nunca chegou: cancelamento, pânico...).
                let fim = desde.checked_add(self.prazo_prova).unwrap_or(desde);
                if agora < fim {
                    // Prova ainda em andamento: negar com quanto falta (nunca ZERO).
                    Permissao::Negar { resta: fim - agora }
                } else {
                    self.estado = Interno::MeioAberto { desde: agora };
                    Permissao::Prova
                }
            }
            Interno::Aberto { aberto_em } => {
                // Sem pânico de estouro: se `aberto_em + esfriar` não cabe, o
                // esfriamento nunca termina enquanto o instante não avance.
                match aberto_em.checked_add(self.esfriar) {
                    None => Permissao::Negar {
                        resta: self.esfriar,
                    },
                    Some(fim) => {
                        if agora < fim {
                            Permissao::Negar { resta: fim - agora }
                        } else {
                            // Esfriou: a primeira chamada vira a prova; as seguintes esperam.
                            self.estado = Interno::MeioAberto { desde: agora };
                            Permissao::Prova
                        }
                    }
                }
            }
        }
    }

    /// Chamada respondeu direito. Em MeioAberto fecha e devolve a mudança.
    pub fn sucesso_em(&mut self, agora: std::time::Instant) -> Option<Mudanca> {
        match self.estado {
            Interno::MeioAberto { .. } => {
                let mudanca = Mudanca {
                    de: Estado::MeioAberto,
                    para: Estado::Fechado,
                    falhas_seguidas: 0,
                    motivo: "prova bem-sucedida: portão fechado".to_owned(),
                };
                self.estado = Interno::Fechado;
                self.falhas = 0;
                let _ = agora;
                Some(mudanca)
            }
            Interno::Fechado => {
                // Sucesso zera a contagem de falhas seguidas.
                self.falhas = 0;
                None
            }
            Interno::Aberto { .. } => {
                // Chamada concedida antes da abertura chegou atrasada: zera o
                // contador, mas o estado (Aberto) fica como está.
                self.falhas = 0;
                None
            }
        }
    }

    /// Chamada falhou (erro, tempo esgotado, resposta ilegível). Devolve a mudança quando abre.
    pub fn falha_em(&mut self, agora: std::time::Instant, motivo: &str) -> Option<Mudanca> {
        match self.estado {
            Interno::Fechado => {
                self.falhas += 1;
                if self.falhas >= self.falhas_para_abrir {
                    let mudanca = Mudanca {
                        de: Estado::Fechado,
                        para: Estado::Aberto,
                        falhas_seguidas: self.falhas,
                        motivo: motivo.to_owned(),
                    };
                    self.estado = Interno::Aberto { aberto_em: agora };
                    Some(mudanca)
                } else {
                    None
                }
            }
            Interno::MeioAberto { .. } => {
                // A prova falhou: reabre com novo instante.
                let mudanca = Mudanca {
                    de: Estado::MeioAberto,
                    para: Estado::Aberto,
                    falhas_seguidas: self.falhas + 1,
                    motivo: motivo.to_owned(),
                };
                self.falhas += 1;
                self.estado = Interno::Aberto { aberto_em: agora };
                Some(mudanca)
            }
            Interno::Aberto { .. } => None,
        }
    }
}

/// Versão para dividir entre tarefas (`Arc<CircuitoCompartilhado>`), com relógio real.
pub struct CircuitoCompartilhado {
    circuito: std::sync::Mutex<Circuito>,
}

impl CircuitoCompartilhado {
    /// Disjuntor compartilhado padrão: 3 falhas, 30 s de esfriamento.
    pub fn novo(nome: &str) -> Self {
        CircuitoCompartilhado {
            circuito: std::sync::Mutex::new(Circuito::novo(nome)),
        }
    }

    /// Disjuntor compartilhado com limites próprios.
    pub fn com_limites(
        nome: &str,
        falhas: u32,
        esfriar: std::time::Duration,
        prazo_prova: std::time::Duration,
    ) -> Self {
        CircuitoCompartilhado {
            circuito: std::sync::Mutex::new(Circuito::com_limites(
                nome,
                falhas,
                esfriar,
                prazo_prova,
            )),
        }
    }

    fn trava(&self) -> std::sync::MutexGuard<'_, Circuito> {
        // Mutex envenenado não pode derrubar o agente.
        self.circuito.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// O chamador pode chamar o verificador agora?
    pub fn permite(&self) -> Permissao {
        self.trava().permite_em(std::time::Instant::now())
    }

    /// Chamada respondeu direito.
    pub fn sucesso(&self) -> Option<Mudanca> {
        self.trava().sucesso_em(std::time::Instant::now())
    }

    /// Chamada falhou.
    pub fn falha(&self, motivo: &str) -> Option<Mudanca> {
        self.trava().falha_em(std::time::Instant::now(), motivo)
    }

    /// Estado atual.
    pub fn estado(&self) -> Estado {
        self.trava().estado()
    }
}

/// Motivo que vai para o rastro quando o portão está fechado (F39.89).
pub fn motivo_negado(verificador: &str, resta: std::time::Duration) -> String {
    format!(
        "portão fechado: o {verificador} falhou {FALHAS_PARA_ABRIR} vezes seguidas; a decisão segura vale \
         (vai para a pessoa / só o piso fixo) e a próxima tentativa é em {} s",
        resta.as_secs()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn falhas_interrompidas_por_sucesso_fecham_nada() {
        // 1. 2 falhas + 1 sucesso + 2 falhas: continua Fechado.
        let mut c = Circuito::novo("revisor");
        let t0 = Instant::now();
        assert_eq!(c.falha_em(t0, "erro 1"), None);
        assert_eq!(c.falha_em(t0, "erro 2"), None);
        assert_eq!(c.sucesso_em(t0), None);
        assert_eq!(c.falhas_seguidas(), 0);
        assert_eq!(c.falha_em(t0, "erro 3"), None);
        assert_eq!(c.falha_em(t0, "erro 4"), None);
        assert_eq!(c.estado(), Estado::Fechado);
        assert_eq!(c.permite_em(t0), Permissao::Chamar);
    }

    #[test]
    fn tres_falhas_abrem_e_esfriam() {
        // 2. 3 falhas abrem; resta ≈1 s em t0+29s; Prova em t0+30s.
        let mut c = Circuito::novo("revisor");
        let t0 = Instant::now();
        assert_eq!(c.falha_em(t0, "erro 1"), None);
        assert_eq!(c.falha_em(t0, "erro 2"), None);
        let mudanca = c.falha_em(t0, "erro 3");
        assert_eq!(
            mudanca,
            Some(Mudanca {
                de: Estado::Fechado,
                para: Estado::Aberto,
                falhas_seguidas: 3,
                motivo: "erro 3".to_owned(),
            })
        );
        assert_eq!(c.estado(), Estado::Aberto);

        // Antes do esfriamento: nega com quanto falta.
        match c.permite_em(t0 + Duration::from_secs(29)) {
            Permissao::Negar { resta } => {
                assert!(resta > Duration::from_secs(0) && resta <= Duration::from_secs(1));
            }
            outra => panic!("esperava Negar, veio {:?}", outra),
        }
        // Ainda aberto: continua negando.
        match c.permite_em(t0 + Duration::from_secs(20)) {
            Permissao::Negar { .. } => {}
            outra => panic!("esperava Negar, veio {:?}", outra),
        }

        // No fim do esfriamento: a primeira chamada é a prova.
        assert_eq!(c.permite_em(t0 + Duration::from_secs(30)), Permissao::Prova);
        assert_eq!(c.estado(), Estado::MeioAberto);
        // Segunda chamada no mesmo instante, prova ainda pendente: nega com o
        // tempo que falta para o prazo da prova (nunca ZERO).
        match c.permite_em(t0 + Duration::from_secs(30)) {
            Permissao::Negar { resta } => {
                assert!(resta > Duration::ZERO);
                assert!(resta <= PRAZO_PROVA);
            }
            outra => panic!("esperava Negar, veio {:?}", outra),
        }
    }

    #[test]
    fn prova_boa_fecha_e_prova_ruim_reabre() {
        // 3a. Prova com sucesso fecha e zera.
        let mut c = Circuito::novo("juiz");
        let t0 = Instant::now();
        c.falha_em(t0, "a");
        c.falha_em(t0, "b");
        c.falha_em(t0, "c");
        assert_eq!(c.permite_em(t0 + Duration::from_secs(30)), Permissao::Prova);
        let fechou = c.sucesso_em(t0 + Duration::from_secs(31));
        assert_eq!(
            fechou,
            Some(Mudanca {
                de: Estado::MeioAberto,
                para: Estado::Fechado,
                falhas_seguidas: 0,
                motivo: "prova bem-sucedida: portão fechado".to_owned(),
            })
        );
        assert_eq!(c.estado(), Estado::Fechado);
        assert_eq!(c.falhas_seguidas(), 0);
        assert_eq!(
            c.permite_em(t0 + Duration::from_secs(31)),
            Permissao::Chamar
        );

        // 3b. Prova com falha reabre e conta 30 s a partir da falha.
        let mut d = Circuito::novo("juiz");
        let t1 = Instant::now();
        d.falha_em(t1, "a");
        d.falha_em(t1, "b");
        d.falha_em(t1, "c");
        assert_eq!(d.permite_em(t1 + Duration::from_secs(30)), Permissao::Prova);
        let reabriu = d.falha_em(t1 + Duration::from_secs(35), "prova falhou");
        assert_eq!(
            reabriu,
            Some(Mudanca {
                de: Estado::MeioAberto,
                para: Estado::Aberto,
                falhas_seguidas: 4,
                motivo: "prova falhou".to_owned(),
            })
        );
        // Ainda negando 30 s depois da falha da prova.
        match d.permite_em(t1 + Duration::from_secs(64)) {
            Permissao::Negar { .. } => {}
            outra => panic!("esperava Negar, veio {:?}", outra),
        }
        // Nova prova 30 s após a falha da prova.
        assert_eq!(d.permite_em(t1 + Duration::from_secs(65)), Permissao::Prova);
    }

    #[test]
    fn mudanca_só_nas_transições() {
        // 4. Nenhuma Mudanca nas falhas 1 e 2; só na 3ª.
        let mut c = Circuito::novo("x");
        let t0 = Instant::now();
        assert_eq!(c.falha_em(t0, "f1"), None);
        assert_eq!(c.falha_em(t0, "f2"), None);
        assert!(c.falha_em(t0, "f3").is_some());
        // Sucesso em Fechado não devolve nada.
        assert_eq!(c.sucesso_em(t0), None);
    }

    #[test]
    fn limite_um_abre_na_primeira_falha() {
        // 5. com_limites(_, 1, 5s, prazo): uma falha já abre.
        let mut c = Circuito::com_limites("rapido", 1, Duration::from_secs(5), PRAZO_PROVA);
        let t0 = Instant::now();
        let mudanca = c.falha_em(t0, "logo de cara");
        assert_eq!(
            mudanca,
            Some(Mudanca {
                de: Estado::Fechado,
                para: Estado::Aberto,
                falhas_seguidas: 1,
                motivo: "logo de cara".to_owned(),
            })
        );
        assert_eq!(c.estado(), Estado::Aberto);
        // 5 s depois vem a prova.
        assert_eq!(c.permite_em(t0 + Duration::from_secs(5)), Permissao::Prova);
    }

    #[test]
    fn sucesso_atrasado_em_aberto_nao_fecha() {
        // 6. Sucesso ou falha recebidos em Aberto não mudam o estado.
        let mut c = Circuito::novo("revisor");
        let t0 = Instant::now();
        c.falha_em(t0, "a");
        c.falha_em(t0, "b");
        c.falha_em(t0, "c");
        assert_eq!(c.estado(), Estado::Aberto);
        assert_eq!(c.sucesso_em(t0 + Duration::from_secs(10)), None);
        assert_eq!(c.falha_em(t0 + Duration::from_secs(10), "atrasada"), None);
        assert_eq!(c.estado(), Estado::Aberto);
        // E o portão continua negando até o fim do esfriamento.
        match c.permite_em(t0 + Duration::from_secs(15)) {
            Permissao::Negar { .. } => {}
            outra => panic!("esperava Negar, veio {:?}", outra),
        }
    }

    #[test]
    fn compartilhado_funciona_com_relógio_real() {
        let c = std::sync::Arc::new(CircuitoCompartilhado::novo("compartilhado"));
        assert_eq!(c.estado(), Estado::Fechado);
        assert_eq!(c.permite(), Permissao::Chamar);
        assert_eq!(c.falha("e1"), None);
        assert_eq!(c.falha("e2"), None);
        assert!(c.falha("e3").is_some());
        assert_eq!(c.estado(), Estado::Aberto);
        match c.permite() {
            Permissao::Negar { .. } => {}
            outra => panic!("esperava Negar, veio {:?}", outra),
        }
    }

    // ---- Testes dos achados ----

    #[test]
    fn prova_sem_resultado_ganha_nova_prova_apos_o_prazo() {
        // Achado 1: prova nunca registra resultado; após PRAZO_PROVA nova prova
        // é concedida, e enquanto ela está em andamento Negar traz o tempo
        // que falta (nunca ZERO).
        let mut c =
            Circuito::com_limites("juiz", 1, Duration::from_secs(5), Duration::from_secs(120));
        let t0 = Instant::now();
        c.falha_em(t0, "e");
        assert_eq!(c.permite_em(t0 + Duration::from_secs(5)), Permissao::Prova);

        // Prova em andamento: nega com o tempo restante do prazo.
        match c.permite_em(t0 + Duration::from_secs(50)) {
            Permissao::Negar { resta } => {
                assert!(resta > Duration::ZERO);
                assert!(resta <= Duration::from_secs(120));
            }
            outra => panic!("esperava Negar, veio {:?}", outra),
        }
        assert_eq!(c.estado(), Estado::MeioAberto);

        // Ainda no prazo: continua prova pendente (mesma prova, não nova).
        match c.permite_em(t0 + Duration::from_secs(119)) {
            Permissao::Negar { resta } => assert!(resta > Duration::ZERO),
            outra => panic!("esperava Negar, veio {:?}", outra),
        }

        // Depois do prazo: nova prova, com o prazo reiniciado.
        let t1 = t0 + Duration::from_secs(130);
        assert_eq!(c.permite_em(t1), Permissao::Prova);
        assert_eq!(c.estado(), Estado::MeioAberto);
        match c.permite_em(t1 + Duration::from_secs(1)) {
            Permissao::Negar { resta } => assert!(resta > Duration::from_secs(118)),
            outra => panic!("esperava Negar, veio {:?}", outra),
        }

        // E a nova prova ainda funciona: sucesso fecha.
        let fechou = c.sucesso_em(t1 + Duration::from_secs(2));
        assert!(fechou.is_some());
        assert_eq!(c.estado(), Estado::Fechado);
        assert_eq!(c.falhas_seguidas(), 0);
    }

    #[test]
    fn esfriar_que_estoura_o_instante_nao_panic() {
        // Achado 2: `aberto_em + esfriar` usa checked_add; um esfriamento que
        // não cabe no Instant nega (sem pânico e sem prova).
        let mut c = Circuito::com_limites("grande", 1, Duration::MAX, Duration::from_secs(10));
        let t0 = Instant::now();
        c.falha_em(t0, "e");
        assert_eq!(c.estado(), Estado::Aberto);
        match c.permite_em(t0 + Duration::from_secs(1)) {
            Permissao::Negar { resta } => assert!(resta > Duration::ZERO),
            outra => panic!("esperava Negar, veio {:?}", outra),
        }
    }

    #[test]
    fn sucesso_atrasado_em_aberto_zera_as_falhas() {
        // Achado 3: sucesso chegando com o estado Aberto zera o contador de
        // falhas sem mudar o estado.
        let mut c = Circuito::novo("revisor");
        let t0 = Instant::now();
        c.falha_em(t0, "a");
        c.falha_em(t0, "b");
        c.falha_em(t0, "c");
        assert_eq!(c.estado(), Estado::Aberto);
        assert_eq!(c.falhas_seguidas(), 3);

        assert_eq!(c.sucesso_em(t0 + Duration::from_secs(1)), None);
        assert_eq!(c.falhas_seguidas(), 0);
        assert_eq!(c.estado(), Estado::Aberto);

        // O contador zerado vale depois de fechar: prova boa fecha, e nem uma
        // falha sozinha reabre (faltam falhas para atingir o limite de novo).
        assert_eq!(c.permite_em(t0 + Duration::from_secs(30)), Permissao::Prova);
        c.sucesso_em(t0 + Duration::from_secs(31));
        assert_eq!(c.estado(), Estado::Fechado);
        assert_eq!(c.falha_em(t0 + Duration::from_secs(31), "uma só"), None);
        assert_eq!(c.estado(), Estado::Fechado);
        assert_eq!(c.falhas_seguidas(), 1);
    }
}
