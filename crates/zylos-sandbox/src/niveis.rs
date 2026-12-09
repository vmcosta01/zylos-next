use std::collections::HashMap;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

/// Níveis de hibernação do sandbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    /// Rodando normalmente.
    Quente,
    /// Processos pausados, memória mantida.
    Congelado,
    /// Estado salvo em disco, sem RAM.
    Instantaneo,
}

/// Política de tempos e limites para hibernação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Politica {
    /// Segundos ocioso antes de congelar.
    pub congelar_apos_s: u64,
    /// Segundos ocioso antes de virar instantâneo.
    pub instantaneo_apos_s: u64,
    /// Máximo de sandboxes quentes ociosos.
    pub max_quentes: usize,
}

impl Default for Politica {
    fn default() -> Self {
        Self {
            congelar_apos_s: 120,
            instantaneo_apos_s: 1800,
            max_quentes: 4,
        }
    }
}

/// Erros possíveis nas operações de nível.
#[derive(Debug, thiserror::Error)]
pub enum ErroNivel {
    /// Sandbox não encontrado.
    #[error("sandbox {0} não existe")]
    NaoExiste(String),
    /// Falha no motor de contêineres.
    #[error("motor: {0}")]
    Motor(String),
}

/// Abstração sobre o runtime de contêineres (Docker, testes etc.).
#[async_trait]
pub trait Motor: Send + Sync {
    /// Pausa processos do sandbox.
    async fn congelar(&self, id: &str) -> Result<(), String>;
    /// Retoma processos do sandbox.
    async fn descongelar(&self, id: &str) -> Result<(), String>;
    /// Salva estado em disco (sandbox deve estar parado ou congelado).
    async fn salvar(&self, id: &str) -> Result<(), String>;
    /// Restaura sandbox a partir de instantâneo.
    async fn restaurar(&self, id: &str) -> Result<(), String>;
}

/// Estado atual de um sandbox.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Estado {
    /// Identificador do sandbox.
    pub id: String,
    /// Nível atual.
    pub nivel: Nivel,
    /// Timestamp unix da última atividade.
    pub ocioso_desde: i64,
    /// Se está atendendo um turno agora.
    pub em_uso: bool,
}

/// Registro de mudança de nível.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mudanca {
    /// Identificador do sandbox.
    pub id: String,
    /// Nível anterior.
    pub de: Nivel,
    /// Nível posterior.
    pub para: Nivel,
}

/// Gerenciador de hibernação por níveis.
pub struct Hibernador<M: Motor> {
    motor: M,
    politica: Politica,
    estados: Mutex<HashMap<String, Estado>>,
}

impl<M: Motor> Hibernador<M> {
    /// Cria novo hibernador com motor e política.
    pub fn novo(motor: M, politica: Politica) -> Self {
        Self {
            motor,
            politica,
            estados: Mutex::new(HashMap::new()),
        }
    }

    /// Registra sandbox como quente e ocioso desde `agora`.
    pub async fn registrar(&self, id: &str, agora: i64) {
        let mut mapa = self.estados.lock().await;
        mapa.insert(
            id.to_string(),
            Estado {
                id: id.to_string(),
                nivel: Nivel::Quente,
                ocioso_desde: agora,
                em_uso: false,
            },
        );
    }

    /// Remove sandbox do gerenciamento.
    pub async fn esquecer(&self, id: &str) {
        let mut mapa = self.estados.lock().await;
        mapa.remove(id);
    }

    /// Garante que o sandbox esteja quente e marca em uso.
    /// Retorna o nível em que estava antes de acordar.
    pub async fn acordar(&self, id: &str) -> Result<Nivel, ErroNivel> {
        let mut mapa = self.estados.lock().await;
        let estado = mapa
            .get_mut(id)
            .ok_or_else(|| ErroNivel::NaoExiste(id.to_string()))?;

        let nivel_anterior = estado.nivel;

        match nivel_anterior {
            Nivel::Congelado => {
                self.motor.descongelar(id).await.map_err(ErroNivel::Motor)?;
                estado.nivel = Nivel::Quente;
            }
            Nivel::Instantaneo => {
                self.motor.restaurar(id).await.map_err(ErroNivel::Motor)?;
                estado.nivel = Nivel::Quente;
            }
            Nivel::Quente => {}
        }

        estado.em_uso = true;
        Ok(nivel_anterior)
    }

    /// Marca sandbox como ocioso a partir de `agora`.
    pub async fn soltar(&self, id: &str, agora: i64) -> Result<(), ErroNivel> {
        let mut mapa = self.estados.lock().await;
        let estado = mapa
            .get_mut(id)
            .ok_or_else(|| ErroNivel::NaoExiste(id.to_string()))?;

        estado.em_uso = false;
        estado.ocioso_desde = agora;
        Ok(())
    }

    /// Varre todos os sandboxes e aplica política de descida.
    /// Erros do motor não interrompem a varredura.
    pub async fn varrer(&self, agora: i64) -> Vec<Mudanca> {
        let mut mudancas = Vec::new();
        let mut mapa = self.estados.lock().await;

        // Coleta ids para evitar borrow checker dentro do loop
        let ids: Vec<String> = mapa.keys().cloned().collect();

        // Descida por tempo
        for id in &ids {
            let Some(estado) = mapa.get_mut(id) else {
                continue;
            };

            if estado.em_uso {
                continue;
            }

            let ocioso = (agora - estado.ocioso_desde).max(0) as u64;

            match estado.nivel {
                Nivel::Quente => {
                    if ocioso >= self.politica.instantaneo_apos_s {
                        // Quente direto para instantâneo: só salvar
                        if self.motor.salvar(id).await.is_ok() {
                            mudancas.push(Mudanca {
                                id: id.clone(),
                                de: Nivel::Quente,
                                para: Nivel::Instantaneo,
                            });
                            estado.nivel = Nivel::Instantaneo;
                        }
                    } else if ocioso >= self.politica.congelar_apos_s
                        && self.motor.congelar(id).await.is_ok()
                    {
                        mudancas.push(Mudanca {
                            id: id.clone(),
                            de: Nivel::Quente,
                            para: Nivel::Congelado,
                        });
                        estado.nivel = Nivel::Congelado;
                    }
                }
                Nivel::Congelado => {
                    if ocioso >= self.politica.instantaneo_apos_s
                        && self.motor.salvar(id).await.is_ok()
                    {
                        mudancas.push(Mudanca {
                            id: id.clone(),
                            de: Nivel::Congelado,
                            para: Nivel::Instantaneo,
                        });
                        estado.nivel = Nivel::Instantaneo;
                    }
                }
                Nivel::Instantaneo => {}
            }
        }

        // Limite de quentes ociosos: congela os mais antigos
        let mut quentes_ociosos: Vec<(String, i64)> = mapa
            .iter()
            .filter(|(_, e)| e.nivel == Nivel::Quente && !e.em_uso)
            .map(|(id, e)| (id.clone(), e.ocioso_desde))
            .collect();

        if quentes_ociosos.len() > self.politica.max_quentes {
            // Ordena por ocioso_desde crescente (mais antigo primeiro)
            quentes_ociosos.sort_by_key(|&(_, ts)| ts);

            let excesso = quentes_ociosos.len() - self.politica.max_quentes;
            for (id, _) in quentes_ociosos.into_iter().take(excesso) {
                if self.motor.congelar(&id).await.is_ok() {
                    if let Some(estado) = mapa.get_mut(&id) {
                        mudancas.push(Mudanca {
                            id: id.clone(),
                            de: Nivel::Quente,
                            para: Nivel::Congelado,
                        });
                        estado.nivel = Nivel::Congelado;
                    }
                }
            }
        }

        mudancas
    }

    /// Lista todos os estados ordenados por id.
    pub async fn estados(&self) -> Vec<Estado> {
        let mapa = self.estados.lock().await;
        let mut lista: Vec<Estado> = mapa.values().cloned().collect();
        lista.sort_by(|a, b| a.id.cmp(&b.id));
        lista
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;
    use tokio::sync::Mutex as TokioMutex;

    /// Motor falso que registra chamadas e pode falhar por id.
    #[derive(Clone)]
    struct MotorFalso {
        chamadas: Arc<TokioMutex<Vec<String>>>,
        falhar_ids: Vec<String>,
    }

    impl MotorFalso {
        fn novo(falhar_ids: Vec<String>) -> Self {
            Self {
                chamadas: Arc::new(TokioMutex::new(Vec::new())),
                falhar_ids,
            }
        }

        async fn registrar_chamada(&self, op: &str, id: &str) -> Result<(), String> {
            let registro = format!("{}:{}", op, id);
            self.chamadas.lock().await.push(registro);
            if self.falhar_ids.contains(&id.to_string()) {
                Err(format!("falha simulada em {}", id))
            } else {
                Ok(())
            }
        }

        async fn obter_chamadas(&self) -> Vec<String> {
            self.chamadas.lock().await.clone()
        }
    }

    #[async_trait]
    impl Motor for MotorFalso {
        async fn congelar(&self, id: &str) -> Result<(), String> {
            self.registrar_chamada("congelar", id).await
        }

        async fn descongelar(&self, id: &str) -> Result<(), String> {
            self.registrar_chamada("descongelar", id).await
        }

        async fn salvar(&self, id: &str) -> Result<(), String> {
            self.registrar_chamada("salvar", id).await
        }

        async fn restaurar(&self, id: &str) -> Result<(), String> {
            self.registrar_chamada("restaurar", id).await
        }
    }

    fn politica_teste() -> Politica {
        Politica {
            congelar_apos_s: 10,
            instantaneo_apos_s: 30,
            max_quentes: 2,
        }
    }

    #[tokio::test]
    async fn congela_depois_do_prazo_e_acorda() {
        let motor = MotorFalso::novo(vec![]);
        let hib = Hibernador::novo(motor.clone(), politica_teste());

        hib.registrar("s1", 0).await;
        let mudancas = hib.varrer(15).await;

        assert_eq!(mudancas.len(), 1);
        assert_eq!(mudancas[0].de, Nivel::Quente);
        assert_eq!(mudancas[0].para, Nivel::Congelado);

        let nivel_antigo = hib.acordar("s1").await.unwrap();
        assert_eq!(nivel_antigo, Nivel::Congelado);

        let estados = hib.estados().await;
        assert_eq!(estados[0].nivel, Nivel::Quente);
        assert!(estados[0].em_uso);

        let chamadas = motor.obter_chamadas().await;
        assert!(chamadas.contains(&"congelar:s1".to_string()));
        assert!(chamadas.contains(&"descongelar:s1".to_string()));
    }

    #[tokio::test]
    async fn instantaneo_depois_do_prazo_longo() {
        let motor = MotorFalso::novo(vec![]);
        let hib = Hibernador::novo(motor.clone(), politica_teste());

        hib.registrar("s1", 0).await;
        let mudancas = hib.varrer(35).await;

        assert_eq!(mudancas.len(), 1);
        assert_eq!(mudancas[0].de, Nivel::Quente);
        assert_eq!(mudancas[0].para, Nivel::Instantaneo);

        let nivel_antigo = hib.acordar("s1").await.unwrap();
        assert_eq!(nivel_antigo, Nivel::Instantaneo);

        let estados = hib.estados().await;
        assert_eq!(estados[0].nivel, Nivel::Quente);

        let chamadas = motor.obter_chamadas().await;
        assert!(chamadas.contains(&"salvar:s1".to_string()));
        assert!(chamadas.contains(&"restaurar:s1".to_string()));
    }

    #[tokio::test]
    async fn em_uso_nunca_desce() {
        let motor = MotorFalso::novo(vec![]);
        let hib = Hibernador::novo(motor.clone(), politica_teste());

        hib.registrar("s1", 0).await;
        hib.acordar("s1").await.unwrap();

        let mudancas = hib.varrer(100).await;
        assert!(mudancas.is_empty());

        let estados = hib.estados().await;
        assert_eq!(estados[0].nivel, Nivel::Quente);
        assert!(estados[0].em_uso);

        let chamadas = motor.obter_chamadas().await;
        assert!(chamadas.is_empty());
    }

    #[tokio::test]
    async fn limite_de_quentes_congela_o_mais_ocioso() {
        let motor = MotorFalso::novo(vec![]);
        let hib = Hibernador::novo(motor.clone(), politica_teste());

        // max_quentes = 2, registramos 3 quentes ociosos com tempos diferentes
        hib.registrar("a", 0).await;
        hib.registrar("b", 5).await;
        hib.registrar("c", 8).await;

        // Nenhum passou do prazo de congelar (10s), mas excede max_quentes
        let mudancas = hib.varrer(9).await;

        // Deve congelar o mais antigo ("a") para ficar dentro do limite
        assert_eq!(mudancas.len(), 1);
        assert_eq!(mudancas[0].id, "a");
        assert_eq!(mudancas[0].de, Nivel::Quente);
        assert_eq!(mudancas[0].para, Nivel::Congelado);

        let estados = hib.estados().await;
        let a = estados.iter().find(|e| e.id == "a").unwrap();
        let b = estados.iter().find(|e| e.id == "b").unwrap();
        let c = estados.iter().find(|e| e.id == "c").unwrap();

        assert_eq!(a.nivel, Nivel::Congelado);
        assert_eq!(b.nivel, Nivel::Quente);
        assert_eq!(c.nivel, Nivel::Quente);
    }

    #[tokio::test]
    async fn erro_do_motor_nao_para_a_varredura() {
        // "falho" vai dar erro em todas as operações
        let motor = MotorFalso::novo(vec!["falho".to_string()]);
        let hib = Hibernador::novo(motor.clone(), politica_teste());

        hib.registrar("ok", 0).await;
        hib.registrar("falho", 0).await;

        let mudancas = hib.varrer(15).await;

        // Apenas "ok" deve ter sido congelado com sucesso
        assert_eq!(mudancas.len(), 1);
        assert_eq!(mudancas[0].id, "ok");
        assert_eq!(mudancas[0].para, Nivel::Congelado);

        let estados = hib.estados().await;
        let ok = estados.iter().find(|e| e.id == "ok").unwrap();
        let falho = estados.iter().find(|e| e.id == "falho").unwrap();

        assert_eq!(ok.nivel, Nivel::Congelado);
        // "falho" permanece quente porque o motor falhou
        assert_eq!(falho.nivel, Nivel::Quente);
    }

    #[tokio::test]
    async fn acordar_inexistente_da_erro() {
        let motor = MotorFalso::novo(vec![]);
        let hib = Hibernador::novo(motor, politica_teste());

        let resultado = hib.acordar("nao_existe").await;
        assert!(resultado.is_err());

        let erro = resultado.unwrap_err();
        assert!(matches!(erro, ErroNivel::NaoExiste(_)));
        assert!(erro.to_string().contains("não existe"));
    }
}
