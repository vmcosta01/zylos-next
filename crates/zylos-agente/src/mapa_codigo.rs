//! F39.63: o bot que trabalha num repositório começa a conversa sabendo o mapa do código
//! guardado (ver `zylos_ferramentas::mapa_codigo`), sem ferramenta de análise ligada.

use zylos_ferramentas::mapa_codigo;

use crate::{Agente, Execucao, Mensagem};

impl Agente {
    /// Põe o resumo do mapa na conversa. Se o commit mudou desde a última leitura, refaz o mapa
    /// em segundo plano: serve para a próxima conversa, esta não espera.
    pub(crate) async fn mostrar_mapa_codigo(&self, e: &mut Execucao) {
        // Só onde o bot tem pasta de fatos (o gateway); execução solta não guarda nada.
        if self.fatos_projeto.is_none() || !mapa_codigo::ligado() {
            return;
        }
        let Some(pasta) = self.pasta_da(e) else {
            return;
        };
        let casa = zylos_pensar::casa_zylos(&|n| std::env::var(n).ok());
        let pedido = e.tarefa.clone();
        let lido = tokio::task::spawn_blocking(move || {
            let resumo = mapa_codigo::resumo(&casa, &pasta, &pedido);
            if !mapa_codigo::em_dia(&casa, &pasta) {
                std::thread::spawn(move || {
                    if let Err(erro) = mapa_codigo::atualizar(&casa, &pasta) {
                        tracing::warn!(%erro, "não refiz o mapa do código");
                    }
                });
            }
            resumo
        });
        let Ok(Some(resumo)) = lido.await else {
            return;
        };
        // A conversa continuada já traz o de antes: só entra de novo se mudou.
        let nova = Mensagem::usuario(resumo);
        if !e.mensagens.contains(&nova) {
            e.mensagens.push(nova);
        }
    }
}
