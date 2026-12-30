//! F71.1 e F71.2: a fonte de recuperação do gateway.
//!
//! A recuperação no arranque já existe no agente (`zylos_agente::recuperacao`): o
//! envelope entra na primeira volta e fica em `Execucao.recuperacao`. A fonte de
//! dados é a execução mais nova já terminada da mesma conversa, do mesmo tenant,
//! dono e bot. Este módulo monta os `Dados` a partir dela, sem tocar no agente.

use async_trait::async_trait;
use zylos_agente::estado_compacto::{caminhos_editados, candidatos, normalizar_caminho, Secao};
use zylos_agente::recuperacao::{Dados, Fonte};
use zylos_agente::{EstadoExecucao, Execucao};

/// Máximo de erros que o envelope carrega (os mais novos).
const MAX_ERROS: usize = 5;

/// A fonte de recuperação de uma execução nova: os dados já montados da execução
/// anterior, ou vazios quando não há execução anterior.
pub(crate) struct UltimaExecucao {
    dados: Dados,
}

impl UltimaExecucao {
    /// Fonte com os dados de `anterior`.
    pub(crate) fn de(anterior: &Execucao) -> Self {
        Self {
            dados: dados_da(anterior),
        }
    }

    /// Fonte de uma conversa nova que começa a partir de `anterior` (C10).
    pub(crate) fn origem(anterior: &Execucao) -> Self {
        Self {
            dados: dados_de_origem(anterior),
        }
    }

    /// Fonte vazia, sem execução anterior.
    pub(crate) fn nenhuma() -> Self {
        Self {
            dados: Dados::default(),
        }
    }
}

#[async_trait]
impl Fonte for UltimaExecucao {
    async fn carregar(&self) -> Result<Dados, String> {
        Ok(self.dados.clone())
    }
}

/// Os dados de recuperação de uma execução terminada: o pedido é a tarefa dela; o
/// próximo passo é o primeiro item do plano ainda não feito (em andamento ganha do
/// pendente); as pendências são os outros itens abertos do plano; os erros são o erro
/// final dela e os candidatos de erro das mensagens, até 5, os mais novos.
pub(crate) fn dados_da(e: &Execucao) -> Dados {
    let (proximo_passo, pendencias) = proximo_e_pendencias(&e.plano);
    // Os candidatos vêm na ordem das mensagens: os mais novos primeiro, depois do erro final.
    let candidatos = candidatos(&e.mensagens, &e.arquivo_contexto);
    let erros = e
        .erro
        .iter()
        .cloned()
        .chain(
            candidatos
                .into_iter()
                .rev()
                .filter(|c| c.secao == Secao::Erro)
                .map(|c| c.texto),
        )
        .take(MAX_ERROS)
        .collect();
    Dados {
        pedido: Some(e.tarefa.clone()),
        situacao: situacao_da(e, proximo_passo.is_some()),
        resultado: e
            .resposta
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .map(str::to_string),
        proximo_passo,
        erros,
        pendencias,
        arquivos: Vec::new(),
        pedidos_anteriores: Vec::new(),
        memorias: Vec::new(),
        complemento: None,
    }
}

/// Os dados para uma conversa nova que começa a partir de `e` (C10): além de `dados_da`, os
/// arquivos tocados e os pedidos anteriores da pessoa.
pub(crate) fn dados_de_origem(e: &Execucao) -> Dados {
    let mut dados = dados_da(e);
    dados.arquivos = arquivos_de(&e.passos);
    dados.pedidos_anteriores = pedidos_anteriores_de(e);
    dados
}

/// Linhas "editados: ..." e "lidos: ...", cada lista sem repetição, o mais recente primeiro,
/// até 30 caminhos, com " e mais N" se passou.
fn arquivos_de(passos: &[zylos_agente::Passo]) -> Vec<String> {
    let mut editados: Vec<String> = Vec::new();
    let mut lidos: Vec<String> = Vec::new();
    for p in passos.iter().rev() {
        let Some(d) = p.ferramenta() else { continue };
        if d.erro {
            continue;
        }
        if d.nome == "arquivos.ler" {
            if let Some(c) = d.argumentos["caminho"].as_str() {
                let c = normalizar_caminho(c);
                if !editados.contains(&c) && !lidos.contains(&c) {
                    lidos.push(c);
                }
            }
        } else {
            for c in caminhos_editados(&d.nome, &d.argumentos) {
                if !editados.contains(&c) {
                    editados.push(c);
                }
            }
        }
    }
    let mut linhas = Vec::new();
    if !editados.is_empty() {
        linhas.push(format!("editados: {}", lista_limitada(&editados)));
    }
    if !lidos.is_empty() {
        linhas.push(format!("lidos: {}", lista_limitada(&lidos)));
    }
    linhas
}

/// Os caminhos, o mais recente primeiro, até 30, com " e mais N" se passou.
fn lista_limitada(caminhos: &[String]) -> String {
    const MAX: usize = 30;
    if caminhos.len() <= MAX {
        return caminhos.join(", ");
    }
    format!(
        "{}, e mais {}",
        caminhos[..MAX].join(", "),
        caminhos.len() - MAX
    )
}

/// Os pedidos anteriores da pessoa: mensagens do usuário, sem notas "[...]", sem vazias e
/// sem o pedido atual; os 11 mais recentes, da mais nova para a mais antiga.
fn pedidos_anteriores_de(e: &Execucao) -> Vec<String> {
    let atual = e.tarefa.trim();
    e.mensagens
        .iter()
        .rev()
        .filter_map(|m| match m {
            zylos_pensar::conversa::Mensagem::Usuario { partes } => Some(
                partes
                    .iter()
                    .filter_map(|p| match p {
                        zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            _ => None,
        })
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty() && !t.starts_with('[') && t != atual)
        .take(11)
        .collect()
}

/// Plano sem item aberto. O pedido pode ter mais do que o bot pôs no plano.
const PLANO_FEITO: &str = "terminou, sem nada pendente no plano; não recomece; se a pessoa pedir \
    para continuar, faça só o que o pedido tinha fora do plano; senão, siga só com o que for \
    pedido agora";

/// Sem plano, o pedido anterior pode ter passos que a execução não fez: quem decide é o
/// modelo, comparando o pedido com o resultado.
const SEM_PLANO: &str = "a execução terminou e não havia plano; se a pessoa pedir para \
    continuar, compare o pedido com o resultado e faça já o que ainda falta, sem refazer o que \
    está pronto; senão, siga só com o que for pedido agora";

/// Como o trabalho anterior acabou, a partir do estado e de haver item aberto no plano.
fn situacao_da(e: &Execucao, tem_item_aberto: bool) -> Option<String> {
    let situacao = match e.estado {
        EstadoExecucao::Concluida if tem_item_aberto => {
            "a execução terminou, mas o plano ficou com itens abertos"
        }
        EstadoExecucao::Concluida if e.plano.is_empty() => SEM_PLANO,
        EstadoExecucao::Concluida => PLANO_FEITO,
        EstadoExecucao::Falhou => "parou por erro antes de terminar",
        EstadoExecucao::Cancelada => "foi cancelada antes de terminar",
        _ => return None,
    };
    Some(situacao.into())
}

/// O primeiro item ainda não feito do plano (em andamento ganha do pendente) e os
/// outros itens abertos, na ordem do plano. Itens feitos ou cancelados não entram.
fn proximo_e_pendencias(plano: &[zylos_agente::ItemPlano]) -> (Option<String>, Vec<String>) {
    let abertos: Vec<&zylos_agente::ItemPlano> = plano
        .iter()
        .filter(|i| i.estado == "fazendo" || i.estado == "pendente")
        .collect();
    let proximo = abertos
        .iter()
        .find(|i| i.estado == "fazendo")
        .or_else(|| abertos.first())
        .map(|i| i.descricao.clone());
    let pendencias = abertos
        .iter()
        .filter(|i| Some(&i.descricao) != proximo.as_ref())
        .map(|i| i.descricao.clone())
        .collect();
    (proximo, pendencias)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_agente::{ItemPlano, PedidoExecucao};
    use zylos_pensar::conversa::Mensagem;

    fn passo_ferramenta(nome: &str, argumentos: serde_json::Value) -> zylos_agente::Passo {
        zylos_agente::Passo {
            numero: 1,
            tipo: zylos_agente::TipoPasso::Ferramenta,
            inicio: chrono::Utc::now(),
            fim: None,
            uso: None,
            custo_usd: None,
            detalhe: serde_json::json!({"nome": nome, "argumentos": argumentos}),
        }
    }

    fn execucao_com_passos(passos: Vec<zylos_agente::Passo>, mensagens: Vec<Mensagem>) -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "pedido atual".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: Some("conversa-1".into()),
            espaco_modo: Default::default(),
        });
        e.passos = passos;
        e.mensagens = mensagens;
        e
    }

    #[test]
    fn origem_dedup_e_erro_fora() {
        let e = execucao_com_passos(
            vec![
                passo_ferramenta("arquivos.editar", serde_json::json!({"caminho": "a.rs"})),
                passo_ferramenta("arquivos.ler", serde_json::json!({"caminho": "b.rs"})),
                passo_ferramenta("arquivos.editar", serde_json::json!({"caminho": "a.rs"})),
                passo_ferramenta("arquivos.ler", serde_json::json!({"caminho": "c.rs"})),
            ],
            vec![],
        );
        let mut e = e;
        e.passos[3].detalhe = serde_json::json!({"nome": "arquivos.ler", "argumentos": {"caminho": "c.rs"}, "erro": true});
        let dados = dados_de_origem(&e);
        assert_eq!(dados.arquivos, vec!["editados: a.rs", "lidos: b.rs"]);
    }

    #[test]
    fn origem_lido_e_editado_so_em_editados() {
        let e = execucao_com_passos(
            vec![
                passo_ferramenta("arquivos.ler", serde_json::json!({"caminho": "a.rs"})),
                passo_ferramenta("arquivos.editar", serde_json::json!({"caminho": "a.rs"})),
            ],
            vec![],
        );
        let dados = dados_de_origem(&e);
        assert_eq!(dados.arquivos, vec!["editados: a.rs"]);
    }

    #[test]
    fn origem_pedidos_anteriores_sem_nota_e_atual() {
        let e = execucao_com_passos(
            vec![],
            vec![
                Mensagem::usuario("pedido antigo"),
                Mensagem::usuario("[nota do zylos]"),
                Mensagem::usuario("pedido atual"),
                Mensagem::usuario("   "),
                Mensagem::usuario("pedido recente"),
            ],
        );
        let dados = dados_de_origem(&e);
        assert_eq!(
            dados.pedidos_anteriores,
            vec!["pedido recente", "pedido antigo"]
        );
    }

    #[tokio::test]
    async fn nenhuma_recupera_sem_dados_com_aviso() {
        let dados = zylos_agente::recuperacao::recuperar(
            &UltimaExecucao::nenhuma(),
            zylos_agente::recuperacao::PRAZO,
            Default::default(),
        )
        .await;
        assert_eq!(
            dados.situacao,
            zylos_agente::recuperacao::Situacao::SemDados
        );
        assert!(dados.aviso.is_some());
    }

    fn execucao_com_plano() -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "refatorar o módulo de login".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: Some("conversa-1".into()),
            espaco_modo: Default::default(),
        });
        e.plano = vec![
            ItemPlano {
                id: "1".into(),
                descricao: "mapear o fluxo atual".into(),
                estado: "feito".into(),
            },
            ItemPlano {
                id: "2".into(),
                descricao: "reescrever o login".into(),
                estado: "fazendo".into(),
            },
            ItemPlano {
                id: "3".into(),
                descricao: "rodar os testes".into(),
                estado: "pendente".into(),
            },
        ];
        e.erro = Some("falhou ao compilar".into());
        e
    }

    #[test]
    fn plano_com_erro_vira_pedido_proximo_passo_pendencia_e_erro() {
        let d = dados_da(&execucao_com_plano());
        assert_eq!(d.pedido.as_deref(), Some("refatorar o módulo de login"));
        assert_eq!(d.proximo_passo.as_deref(), Some("reescrever o login"));
        assert_eq!(d.pendencias, vec!["rodar os testes".to_string()]);
        assert_eq!(d.erros, vec!["falhou ao compilar".to_string()]);
        assert!(d.memorias.is_empty());
        assert_eq!(d.complemento, None);
    }

    #[test]
    fn concluida_sem_plano_tem_situacao_e_resultado() {
        let mut e = execucao_com_plano();
        e.plano.clear();
        e.erro = None;
        e.estado = EstadoExecucao::Concluida;
        e.resposta = Some("login reescrito".into());
        let d = dados_da(&e);
        assert_eq!(d.situacao.as_deref(), Some(SEM_PLANO));
        assert_eq!(d.resultado.as_deref(), Some("login reescrito"));
    }

    #[test]
    fn concluida_com_o_plano_feito_diz_que_nada_ficou_pendente() {
        let mut e = execucao_com_plano();
        e.estado = EstadoExecucao::Concluida;
        for i in &mut e.plano {
            i.estado = "feito".into();
        }
        assert_eq!(dados_da(&e).situacao.as_deref(), Some(PLANO_FEITO));
    }

    #[test]
    fn concluida_com_plano_aberto_diz_que_ficou_aberto() {
        let mut e = execucao_com_plano();
        e.estado = EstadoExecucao::Concluida;
        e.resposta = Some("login reescrito".into());
        let d = dados_da(&e);
        assert_eq!(
            d.situacao.as_deref(),
            Some("a execução terminou, mas o plano ficou com itens abertos")
        );
        assert_eq!(d.resultado.as_deref(), Some("login reescrito"));
    }
    #[test]
    fn falhou_diz_que_parou_por_erro() {
        let mut e = execucao_com_plano();
        e.estado = EstadoExecucao::Falhou;
        let d = dados_da(&e);
        assert_eq!(
            d.situacao.as_deref(),
            Some("parou por erro antes de terminar")
        );
    }

    #[test]
    fn cancelada_diz_que_foi_cancelada() {
        let mut e = execucao_com_plano();
        e.estado = EstadoExecucao::Cancelada;
        let d = dados_da(&e);
        assert_eq!(
            d.situacao.as_deref(),
            Some("foi cancelada antes de terminar")
        );
    }
    #[test]
    fn sem_item_em_andamento_o_primeiro_pendente_e_o_proximo() {
        let mut e = execucao_com_plano();
        e.plano[1].estado = "pendente".into();
        let d = dados_da(&e);
        assert_eq!(d.proximo_passo.as_deref(), Some("reescrever o login"));
        assert_eq!(d.pendencias, vec!["rodar os testes".to_string()]);
    }

    #[test]
    fn plano_vazio_e_sem_erro_nao_tem_proximo_nem_pendencia() {
        let mut e = execucao_com_plano();
        e.plano.clear();
        e.erro = None;
        let d = dados_da(&e);
        assert_eq!(d.pedido.as_deref(), Some("refatorar o módulo de login"));
        assert_eq!(d.proximo_passo, None);
        assert!(d.pendencias.is_empty());
        assert!(d.erros.is_empty());
    }
}
