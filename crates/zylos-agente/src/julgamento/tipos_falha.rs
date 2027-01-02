//! Item 70.11: nome fixo e lado de cada falha, contados do primeiro passo
//! de que a execução não se recuperou. Substitui a classificação por
//! palavra-chave do texto do erro.

use crate::{Execucao, MotivoFim, Passo, TipoPasso};
use serde::{Deserialize, Serialize};

/// De quem é a falha: o modelo, o harness, o avaliador ou ninguém com certeza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lado {
    /// O modelo errou.
    Modelo,
    /// O harness errou.
    Harness,
    /// O avaliador errou.
    Avaliador,
    /// Não dá para dizer de quem é.
    Indefinido,
}

/// Nome fixo de uma falha, independente do texto que a descreveu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Codigo {
    /// A ferramenta chamada não existe.
    FerramentaInexistente,
    /// Os argumentos não batem com o esperado.
    ArgumentoInvalido,
    /// A ferramenta rodou e falhou.
    FerramentaFalhou,
    /// O tempo acabou.
    TempoEsgotado,
    /// O limite de passos acabou.
    LimiteDePassos,
    /// O orçamento acabou.
    OrcamentoEsgotado,
    /// O contexto se perdeu.
    ContextoPerdido,
    /// A resposta foi cortada.
    RespostaCortada,
    /// O provedor não respondeu.
    ProvedorFora,
    /// A mesma chamada se repetiu sem saída.
    RepeticaoSemSaida,
    /// Um id foi inventado.
    IdInventado,
    /// O formato não bateu.
    FormatoErrado,
    /// Conclusão sem prova.
    ConclusaoSemProva,
    /// O modelo recusou.
    Recusa,
    /// A resposta veio vazia.
    RespostaVazia,
    /// O objetivo não foi atingido.
    ObjetivoNaoAtingido,
    /// O juiz falhou.
    JuizFalhou,
    /// A permissão foi negada.
    PermissaoNegada,
    /// A execução foi interrompida.
    Interrompida,
    /// Ninguém sabe o que foi.
    Desconhecida,
}

impl Codigo {
    /// De quem é a falha deste código.
    pub fn lado(self) -> Lado {
        match self {
            Codigo::FerramentaInexistente
            | Codigo::ArgumentoInvalido
            | Codigo::TempoEsgotado
            | Codigo::LimiteDePassos
            | Codigo::ContextoPerdido
            | Codigo::RespostaCortada
            | Codigo::RepeticaoSemSaida
            | Codigo::FormatoErrado => Lado::Harness,
            Codigo::IdInventado
            | Codigo::ConclusaoSemProva
            | Codigo::Recusa
            | Codigo::RespostaVazia
            | Codigo::ObjetivoNaoAtingido => Lado::Modelo,
            Codigo::JuizFalhou => Lado::Avaliador,
            // Um comando que falha pode ser do modelo, da tarefa ou do harness: não se chuta.
            Codigo::FerramentaFalhou
            | Codigo::ProvedorFora
            | Codigo::OrcamentoEsgotado
            | Codigo::PermissaoNegada
            | Codigo::Interrompida
            | Codigo::Desconhecida => Lado::Indefinido,
        }
    }

    /// Frase curta para a pessoa, sem jargão de código.
    pub fn nome(self) -> &'static str {
        match self {
            Codigo::FerramentaInexistente => "ferramenta inexistente",
            Codigo::ArgumentoInvalido => "argumento inválido",
            Codigo::FerramentaFalhou => "ferramenta falhou",
            Codigo::TempoEsgotado => "tempo esgotado",
            Codigo::LimiteDePassos => "limite de passos atingido",
            Codigo::OrcamentoEsgotado => "orçamento esgotado",
            Codigo::ContextoPerdido => "contexto perdido",
            Codigo::RespostaCortada => "resposta cortada",
            Codigo::ProvedorFora => "provedor fora do ar",
            Codigo::RepeticaoSemSaida => "repetição sem saída",
            Codigo::IdInventado => "id inventado",
            Codigo::FormatoErrado => "formato errado",
            Codigo::ConclusaoSemProva => "conclusão sem prova",
            Codigo::Recusa => "recusa do modelo",
            Codigo::RespostaVazia => "resposta vazia",
            Codigo::ObjetivoNaoAtingido => "objetivo não atingido",
            Codigo::JuizFalhou => "juiz falhou",
            Codigo::PermissaoNegada => "permissão negada",
            Codigo::Interrompida => "interrompida",
            Codigo::Desconhecida => "falha desconhecida",
        }
    }
}

/// O diagnóstico de uma execução: código, lado, passo e trecho do erro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostico {
    /// O nome fixo da falha.
    pub codigo: Codigo,
    /// De quem é a falha.
    pub lado: Lado,
    /// O passo de que a execução não se recuperou, se houver.
    pub passo: Option<u32>,
    /// Trecho do erro, até 200 caracteres.
    pub trecho: String,
}

/// Classifica o texto de um erro em um código, do mais específico ao mais geral.
pub fn do_texto(texto: &str) -> Codigo {
    let t = texto.to_lowercase();
    if t.contains("juiz indispon") || t.contains("avaliador indispon") {
        return Codigo::JuizFalhou;
    }
    if t.contains("ferramenta desconhecida") || t.contains("unknown tool") {
        return Codigo::FerramentaInexistente;
    }
    if t.contains("argumentos inválidos")
        || t.contains("argumentos invalidos")
        || t.contains("schema")
        || t.contains("esquema")
    {
        return Codigo::ArgumentoInvalido;
    }
    if t.contains("tempo esgotado") || t.contains("timeout") || t.contains("timed out") {
        return Codigo::TempoEsgotado;
    }
    // O erro de verdade diz a conta: "chegou ao limite de 2 passos" (do #545, que corrigia o
    // mesmo caso no classificador antigo do portão, trocado por este na F70).
    let limite_de = |unidade: &str| {
        let palavras: Vec<&str> = t.split_whitespace().collect();
        palavras.windows(4).any(|j| {
            j[..2] == ["limite", "de"]
                && j[2].starts_with(|c: char| c.is_ascii_digit())
                && j[3].starts_with(unidade)
        })
    };
    if limite_de("segundo") {
        return Codigo::TempoEsgotado;
    }
    if t.contains("limite de passos") || limite_de("passo") {
        return Codigo::LimiteDePassos;
    }
    if limite_de("token") {
        return Codigo::ContextoPerdido;
    }
    if t.contains("mesma chamada") || t.contains("repetição") || t.contains("repeticao") {
        return Codigo::RepeticaoSemSaida;
    }
    if t.contains("limite de tokens") || t.contains("contexto") {
        return Codigo::ContextoPerdido;
    }
    if t.contains("parse") || t.contains("json") || t.contains("formato") {
        return Codigo::FormatoErrado;
    }
    if t.contains("permission denied") || t.contains("permissão negada") || t.contains("negada") {
        return Codigo::PermissaoNegada;
    }
    if t.contains("overloaded") || t.contains("provedor") || eh_http_5xx(&t) {
        return Codigo::ProvedorFora;
    }
    Codigo::Desconhecida
}

/// Diz se o texto cita um código http de 500 a 599 ("HTTP 503", "status 502").
fn eh_http_5xx(t: &str) -> bool {
    ["http ", "status ", "erro "].iter().any(|antes| {
        t.split(antes).skip(1).any(|resto| {
            let codigo: String = resto.chars().take_while(char::is_ascii_digit).collect();
            codigo.len() == 3 && codigo.starts_with('5')
        })
    })
}

/// O primeiro passo de ferramenta com erro de que a execução não se recuperou.
pub fn primeiro_sem_volta(e: &Execucao) -> Option<&Passo> {
    for (i, passo) in e.passos.iter().enumerate() {
        if passo.tipo != TipoPasso::Ferramenta || !erro_do_passo(passo) {
            continue;
        }
        let recuperou = e.passos[i + 1..].iter().any(|posterior| {
            posterior.tipo == TipoPasso::Ferramenta
                && !erro_do_passo(posterior)
                && (mesma_ferramenta(passo, posterior) || mesmos_argumentos(passo, posterior))
        });
        if !recuperou {
            return Some(passo);
        }
    }
    None
}

/// Diz se o passo de ferramenta deu erro.
fn erro_do_passo(passo: &Passo) -> bool {
    passo
        .detalhe
        .get("erro")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Diz se os dois passos chamam a mesma ferramenta.
fn mesma_ferramenta(a: &Passo, b: &Passo) -> bool {
    match (nome_da_ferramenta(a), nome_da_ferramenta(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// Diz se os dois passos têm os mesmos argumentos.
fn mesmos_argumentos(a: &Passo, b: &Passo) -> bool {
    match (argumentos_do_passo(a), argumentos_do_passo(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// O nome da ferramenta do passo, se houver.
fn nome_da_ferramenta(passo: &Passo) -> Option<String> {
    passo
        .detalhe
        .get("nome")
        .and_then(|v| v.as_str())
        .map(str::to_owned)
}

/// Os argumentos do passo, se houver.
fn argumentos_do_passo(passo: &Passo) -> Option<&serde_json::Value> {
    passo.detalhe.get("argumentos")
}

/// Diagnóstico da execução, ou None se ela terminou limpa ou ainda não terminou.
pub fn diagnosticar(e: &Execucao) -> Option<Diagnostico> {
    if !e.estado.terminou() {
        return None;
    }
    let motivo_vence = matches!(
        e.motivo_fim,
        Some(MotivoFim::Recusa)
            | Some(MotivoFim::Cancelada)
            | Some(MotivoFim::HumanoAssumiu)
            | Some(MotivoFim::ErroProvedor)
    );
    if !motivo_vence {
        if let Some(passo) = primeiro_sem_volta(e) {
            let texto = passo
                .detalhe
                .get("erro_texto")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let mut codigo = do_texto(texto);
            if codigo == Codigo::Desconhecida {
                codigo = Codigo::FerramentaFalhou;
            }
            return Some(Diagnostico {
                codigo,
                lado: codigo.lado(),
                passo: Some(passo.numero),
                trecho: trecho(texto),
            });
        }
    }
    let codigo = match e.motivo_fim {
        Some(MotivoFim::LimitePassos) => Codigo::LimiteDePassos,
        Some(MotivoFim::LimiteTempo) => Codigo::TempoEsgotado,
        Some(MotivoFim::Orcamento) => Codigo::OrcamentoEsgotado,
        Some(MotivoFim::Repeticao)
        | Some(MotivoFim::SemProgresso)
        | Some(MotivoFim::TextoRepetido) => Codigo::RepeticaoSemSaida,
        Some(MotivoFim::ErroProvedor) => Codigo::ProvedorFora,
        Some(MotivoFim::Recusa) => Codigo::Recusa,
        Some(MotivoFim::RespostaVazia) => Codigo::RespostaVazia,
        Some(MotivoFim::SemEvidencia)
        | Some(MotivoFim::SemVerificacao)
        | Some(MotivoFim::SemEntrega) => Codigo::ConclusaoSemProva,
        Some(MotivoFim::FormatoInvalido) => Codigo::FormatoErrado,
        Some(MotivoFim::ObjetivoImpossivel) | Some(MotivoFim::ObjetivoNaoCumprido) => {
            Codigo::ObjetivoNaoAtingido
        }
        Some(MotivoFim::Truncada) => Codigo::RespostaCortada,
        Some(MotivoFim::IdsInventados) => Codigo::IdInventado,
        Some(MotivoFim::Cancelada) | Some(MotivoFim::HumanoAssumiu) => Codigo::Interrompida,
        Some(MotivoFim::Resposta) | None => {
            let erro = e.erro.as_deref()?;
            do_texto(erro)
        }
    };
    let trecho = e.erro.as_deref().map(trecho).unwrap_or_default();
    Some(Diagnostico {
        codigo,
        lado: codigo.lado(),
        passo: e.passos.last().map(|p| p.numero),
        trecho,
    })
}

/// Corta o texto em até 200 caracteres.
fn trecho(texto: &str) -> String {
    texto.chars().take(200).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    /// Execução de teste, com a tarefa "some 2 e 2".
    fn execucao() -> Execucao {
        Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "some 2 e 2".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    /// Adiciona um passo de ferramenta e o fecha.
    fn passo_ferramenta(e: &mut Execucao, detalhe: serde_json::Value) {
        let i = e.novo_passo(TipoPasso::Ferramenta, detalhe);
        e.fechar_passo(i);
    }

    /// A mensagem real do limite traz o número no meio ("limite de 2 passos").
    #[test]
    fn limite_com_numero_no_meio() {
        assert_eq!(
            do_texto("chegou ao limite de 2 passos sem terminar"),
            Codigo::LimiteDePassos
        );
        assert_eq!(do_texto("limite de 30 segundos"), Codigo::TempoEsgotado);
        assert_eq!(
            do_texto("parou no limite de 1 passo."),
            Codigo::LimiteDePassos
        );
        assert_eq!(
            do_texto("passou do limite de crédito do cliente"),
            Codigo::Desconhecida
        );
    }

    /// Erro recuperado não é apontado.
    #[test]
    fn erro_recuperado_nao_e_apontado() {
        let mut e = execucao();
        passo_ferramenta(
            &mut e,
            json!({"nome": "terminal.rodar", "id_chamada": "1", "argumentos": {"comando": "ls"}, "erro": true, "erro_texto": "falhou"}),
        );
        passo_ferramenta(
            &mut e,
            json!({"nome": "terminal.rodar", "id_chamada": "2", "argumentos": {"comando": "ls"}, "erro": false}),
        );
        assert_eq!(primeiro_sem_volta(&e), None);
    }

    /// De dois erros sem volta, aponta o primeiro.
    #[test]
    fn de_dois_erros_sem_volta_aponta_o_primeiro() {
        let mut e = execucao();
        passo_ferramenta(
            &mut e,
            json!({"nome": "arquivos.ler", "id_chamada": "1", "argumentos": {"caminho": "a.txt"}, "erro": true, "erro_texto": "falhou"}),
        );
        passo_ferramenta(
            &mut e,
            json!({"nome": "arquivos.ler", "id_chamada": "2", "argumentos": {"caminho": "b.txt"}, "erro": true, "erro_texto": "falhou"}),
        );
        let passo = primeiro_sem_volta(&e).expect("deve haver um passo sem volta");
        assert_eq!(passo.numero, 1);
    }

    /// Texto que ninguém conhece é Desconhecida, do lado Indefinido.
    #[test]
    fn texto_desconhecido_e_desconhecida_indefinida() {
        assert_eq!(do_texto("algo estranho aconteceu"), Codigo::Desconhecida);
        assert_eq!(do_texto(""), Codigo::Desconhecida);
        assert_eq!(Codigo::Desconhecida.lado(), Lado::Indefinido);
    }

    /// Cancelada vence erro de ferramenta.
    #[test]
    fn cancelada_vence_erro_de_ferramenta() {
        let mut e = execucao();
        passo_ferramenta(
            &mut e,
            json!({"nome": "terminal.rodar", "id_chamada": "1", "argumentos": {"comando": "ls"}, "erro": true, "erro_texto": "falhou"}),
        );
        e.estado = crate::EstadoExecucao::Cancelada;
        e.motivo_fim = Some(MotivoFim::Cancelada);
        let d = diagnosticar(&e).expect("deve diagnosticar");
        assert_eq!(d.codigo, Codigo::Interrompida);
        assert_eq!(d.lado, Lado::Indefinido);
    }

    /// Concluída limpa dá None.
    #[test]
    fn concluida_limpa_da_none() {
        let mut e = execucao();
        e.estado = crate::EstadoExecucao::Concluida;
        e.motivo_fim = Some(MotivoFim::Resposta);
        assert_eq!(diagnosticar(&e), None);
    }
}
