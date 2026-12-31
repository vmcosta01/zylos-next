//! A fachada de alto nível da evolução (desembaraço C10): quem a usa (o gateway) não precisa
//! saber dos contadores do curador, da pauta do pesquisador nem da marca de quando o curador
//! rodou. Tudo isso é estado da evolução e mora aqui.

use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};

use crate::curador::{self, Contadores, Regras};
use crate::pesquisador::{ItemPauta, Pauta, Pesquisador, Rodada};
use crate::revisor::{self, Conversa, Revisor};
use crate::{memoria, Acao, Desfecho, Evolucao, LivroEvolucao, Nivel, Pastas, Politica, Resultado};

/// A evolução aberta numa casa, com o estado que as tarefas de fundo dividem.
pub struct Motor {
    ev: Evolucao,
    contadores: Mutex<Contadores>,
    /// Pauta do pesquisador (33.6); uma tarefa mexe por vez.
    pauta: futures::lock::Mutex<Pauta>,
    /// Quando o curador rodou pela última vez (`estado/curador.txt`).
    curador_rodou: Mutex<Option<DateTime<Utc>>>,
}

/// Arquivo com a marca de quando o curador rodou.
fn marca_do_curador(pastas: &Pastas) -> std::path::PathBuf {
    pastas.estado.join("curador.txt")
}

impl Motor {
    /// Abre a evolução na casa dada, com os contadores, a pauta e a marca do curador.
    pub fn abrir(casa: &Path, nivel: Nivel, livro: Arc<dyn LivroEvolucao>) -> Resultado<Self> {
        let pastas = Pastas::na_casa(casa);
        let contadores = Contadores::abrir(pastas.contadores())?;
        let pauta = Pauta::abrir(pastas.pauta())?;
        let curador_rodou = std::fs::read_to_string(marca_do_curador(&pastas))
            .ok()
            .and_then(|t| DateTime::parse_from_rfc3339(t.trim()).ok())
            .map(|d| d.with_timezone(&Utc));
        let ev = Evolucao::abrir(pastas, Politica { nivel }, livro)?;
        Ok(Self {
            ev,
            contadores: Mutex::new(contadores),
            pauta: futures::lock::Mutex::new(pauta),
            curador_rodou: Mutex::new(curador_rodou),
        })
    }

    /// A evolução por baixo (pastas, orçamento, conhecimento, propostas).
    pub fn evolucao(&self) -> &Evolucao {
        &self.ev
    }

    /// O trecho de memória do tenant para o fim da mensagem de sistema.
    pub fn memoria_para_prompt(&self, tenant: &str) -> Resultado<Option<String>> {
        memoria::para_prompt(self.ev.conhecimento(), tenant)
    }

    /// Revisa uma execução terminada e anota na pauta o que ficou para pesquisar.
    pub async fn revisar(&self, revisor: &Revisor, c: &Conversa) -> Resultado<revisor::Relatorio> {
        let rel = revisor.revisar(&self.ev, Some(&self.contadores), c).await?;
        if !rel.pesquisar.is_empty() {
            let mut p = self.pauta.lock().await;
            let origem = format!("{}#{}", c.bot, c.execucao_id);
            for q in &rel.pesquisar {
                p.anotar(q, &origem, Utc::now());
            }
            if let Err(e) = p.salvar() {
                tracing::warn!(erro = %e, "pauta do pesquisador não gravada");
            }
        }
        Ok(rel)
    }

    /// Conta as skills que uma execução leu (`leu = true`: vista e uso) ou copiou (uso).
    pub fn contar_usos(&self, chamadas: &[(bool, String)], quando: DateTime<Utc>) {
        if chamadas.is_empty() {
            return;
        }
        let mut g = self.contadores.lock().unwrap_or_else(|x| x.into_inner());
        for (leu, n) in chamadas {
            // Ler a skill é vê-la e segui-la; copiar é usá-la noutro lugar.
            if *leu {
                g.vista(n, quando);
            }
            g.uso(n, quando);
        }
        if let Err(x) = g.salvar() {
            tracing::warn!(erro = %x, "contadores das skills não gravados");
        }
    }

    /// Um guarda viu algo errado numa execução que usou a skill (54.6).
    pub fn alertar_skill(&self, nome: &str, quando: DateTime<Utc>) {
        self.mexer_contadores(|g| g.alerta(nome, quando));
    }

    fn mexer_contadores(&self, f: impl FnOnce(&mut Contadores)) {
        let mut g = self.contadores.lock().unwrap_or_else(|x| x.into_inner());
        f(&mut g);
        if let Err(x) = g.salvar() {
            tracing::warn!(erro = %x, "contadores das skills não gravados");
        }
    }

    /// Tira da quarentena as skills com 3 usos, nenhum alerta e nota positiva (54.6).
    pub async fn liberar_quarentena(&self) -> Vec<String> {
        let plano = {
            let g = self.contadores.lock().unwrap_or_else(|e| e.into_inner());
            curador::planejar_saida_da_quarentena(&g, self.ev.conhecimento())
        };
        let (nomes, mudanca) = match plano {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(erro = %e, "quarentena das skills: não deu para ler");
                return Vec::new();
            }
        };
        let Some(m) = mudanca else {
            return Vec::new();
        };
        match self.ev.propor(Acao::SkillPropria, m).await {
            Ok(Desfecho::Aplicada { .. }) => {
                self.mexer_contadores(|g| nomes.iter().for_each(|n| g.sair_da_quarentena(n)));
                nomes
            }
            Ok(_) => Vec::new(),
            Err(e) => {
                tracing::warn!(erro = %e, "quarentena das skills: mudança recusada");
                Vec::new()
            }
        }
    }

    /// Roda o curador se já é hora (ocioso o bastante e no máximo a cada 7 dias): arquiva as
    /// skills paradas e grava a marca. `juiz` compara o arquivamento com as ideias já recusadas.
    /// Devolve o relatório quando rodou.
    pub async fn curar_se_preciso(
        &self,
        agora: DateTime<Utc>,
        ultima_atividade: DateTime<Utc>,
        regras: &Regras,
        juiz: Option<&Revisor>,
    ) -> Option<curador::Relatorio> {
        self.liberar_quarentena().await;
        let rodou = *self.curador_rodou.lock().unwrap_or_else(|e| e.into_inner());
        if !curador::deve_rodar(agora, rodou, ultima_atividade, regras) {
            return None;
        }
        let (rel, mudanca) = {
            let g = self.contadores.lock().unwrap_or_else(|e| e.into_inner());
            curador::planejar(&g, self.ev.conhecimento(), agora, regras)
        };
        if let Some(m) = mudanca {
            match self.ev.propor_julgando(Acao::Arquivar, m, juiz).await {
                Ok(Desfecho::Aplicada { .. }) => {
                    let mut g = self.contadores.lock().unwrap_or_else(|e| e.into_inner());
                    curador::marcar_arquivadas(&mut g, &rel);
                    if let Err(e) = g.salvar() {
                        tracing::warn!(erro = %e, "curador: contadores não gravaram");
                    }
                }
                Ok(_) => {}
                Err(e) => tracing::warn!(erro = %e, "curador falhou"),
            }
        }
        *self.curador_rodou.lock().unwrap_or_else(|e| e.into_inner()) = Some(agora);
        if let Err(e) = std::fs::write(marca_do_curador(self.ev.pastas()), agora.to_rfc3339()) {
            // Sem a marca o curador roda de novo antes das 24 h.
            tracing::warn!(erro = %e, "curador: marca de 24 h não gravou");
        }
        Some(rel)
    }

    /// Pesquisa o item vencido mais antigo da pauta. `montar` recebe o item e devolve o
    /// pesquisador (com o modelo e a busca de quem chama); `None` = nada pesquisado.
    pub async fn pesquisar_proximo<F, Fut>(
        &self,
        agora: DateTime<Utc>,
        montar: F,
    ) -> Option<Resultado<Rodada>>
    where
        F: FnOnce(ItemPauta) -> Fut,
        Fut: std::future::Future<Output = Option<Pesquisador>>,
    {
        let mut pauta = self.pauta.lock().await;
        let item = pauta.proximo(agora)?;
        let p = montar(item).await?;
        Some(p.rodar_uma(&self.ev, &mut pauta, agora).await)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::LivroEmMemoria;

    fn abrir(casa: &Path) -> Motor {
        Motor::abrir(casa, Nivel::Sozinho, Arc::new(LivroEmMemoria::default())).expect("motor")
    }

    #[test]
    fn contar_usos_grava_e_sobrevive_a_reabrir() {
        let casa = tempfile::tempdir().expect("casa");
        let agora = Utc::now();
        abrir(casa.path()).contar_usos(&[(true, "lida".into()), (false, "copiada".into())], agora);
        let m = abrir(casa.path());
        let g = m.contadores.lock().expect("trava");
        let lida = g.ficha("lida").expect("lida");
        assert_eq!((lida.usos, lida.vistas), (1, 1));
        let copiada = g.ficha("copiada").expect("copiada");
        assert_eq!((copiada.usos, copiada.vistas), (1, 0));
    }

    #[tokio::test]
    async fn curador_so_roda_ocioso_e_grava_a_marca() {
        let casa = tempfile::tempdir().expect("casa");
        let regras = Regras::default();
        let agora = Utc::now();
        let m = abrir(casa.path());
        assert!(m
            .curar_se_preciso(agora, agora, &regras, None)
            .await
            .is_none());
        let parado = agora - regras.ocioso_minimo;
        assert!(m
            .curar_se_preciso(agora, parado, &regras, None)
            .await
            .is_some());
        // A marca vale até o próximo intervalo, também depois de reabrir.
        assert!(m
            .curar_se_preciso(agora, parado, &regras, None)
            .await
            .is_none());
        let m = abrir(casa.path());
        assert!(m
            .curar_se_preciso(agora, parado, &regras, None)
            .await
            .is_none());
    }
}
