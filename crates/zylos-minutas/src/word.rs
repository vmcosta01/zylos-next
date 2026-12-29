//! O contrato em Word do começo ao fim: ler para revisar, comparar versões e marcar as mudanças.

use zylos_juridico::verificar::Acervo;
use zylos_word::edicao::{editar, Acao, Assinatura, Editado, Pedido};
use zylos_word::vista::{linhas, Linha, Versao};
use zylos_word::{alertas, comparar, leitura, pacote, texto};

use crate::conferencia::{conferir, conferir_cobertura, pedidos, relatorio};
use crate::mecanica;
use crate::revisao::Revisao;

/// O que o contrato diz hoje, pronto para revisar.
pub struct Lido {
    /// Com cada alteração marcada, comentário e nota ditos por extenso.
    pub texto: String,
    /// O que [`mecanica`] achou.
    pub achados: Vec<String>,
}

/// O contrato no Word e o relatório para uma pessoa.
pub struct Marcado {
    /// O marcado e o limpo; `None` quando nenhuma mudança entrou no Word.
    pub word: Option<(Vec<u8>, Vec<u8>)>,
    pub relatorio: String,
    /// As cláusulas que o modelo não disse ter lido.
    pub sem_parecer: Vec<String>,
}

/// Lê o contrato com as marcas e confere o que não precisa de modelo.
pub fn ler(bytes: &[u8]) -> Result<Lido, String> {
    let documento = leitura::ler(&pacote::Pacote::abrir(bytes)?)?;
    Ok(Lido {
        texto: texto::texto(&documento),
        achados: mecanica::conferir(&linhas(&documento, Versao::Aceita)),
    })
}

/// O que mudou de uma versão para a outra, com ou sem marca.
pub fn comparar_versoes(antes: &[u8], depois: &[u8]) -> Result<String, String> {
    let (antes, depois) = (linhas_de_hoje(antes)?, linhas_de_hoje(depois)?);
    Ok(alertas::relatorio(&comparar::comparar(&antes, &depois)))
}

/// Confere a revisão e marca no Word o que passou, em nome de `autor`. A mudança que não cabe no
/// arquivo vira comentário ou aviso, sem perder as outras.
pub fn marcar(
    bytes: &[u8],
    revisao: Revisao,
    acervo: Option<&Acervo>,
    autor: &str,
) -> Result<Marcado, String> {
    let linhas = linhas_de_hoje(bytes)?;
    let contrato: Vec<&str> = linhas.iter().map(|l| l.texto.as_str()).collect();
    let mut conferida = conferir(revisao, &contrato.join("\n"), acervo);
    conferir_cobertura(&mut conferida, &linhas);
    let assinatura = Assinatura {
        autor: autor.to_string(),
        data: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    };
    let mut aceitos: Vec<Pedido> = Vec::new();
    let mut editado: Option<Editado> = None;
    for pedido in pedidos(&conferida.revisao) {
        let trecho = pedido.trecho.clone();
        match encaixar(bytes, &mut aceitos, pedido, &assinatura) {
            Ok((novo, None)) => editado = Some(novo),
            Ok((novo, Some(aviso))) => {
                editado = Some(novo);
                conferida.avisos.push(format!("{trecho:?}: {aviso}"));
            }
            Err(motivo) => conferida
                .avisos
                .push(format!("{trecho:?}: ficou fora do Word ({motivo})")),
        }
    }
    Ok(Marcado {
        word: editado.map(|e| (e.marcado, e.limpo)),
        relatorio: relatorio(&conferida),
        sem_parecer: conferida.sem_parecer,
    })
}

fn linhas_de_hoje(bytes: &[u8]) -> Result<Vec<Linha>, String> {
    let documento = leitura::ler(&pacote::Pacote::abrir(bytes)?)?;
    Ok(linhas(&documento, Versao::Aceita))
}

/// Tenta o pedido como veio, depois sem entrar na numeração (que mudaria o número das outras
/// cláusulas) e por fim só como comentário. Devolve o arquivo e o aviso do que mudou no pedido.
fn encaixar(
    bytes: &[u8],
    aceitos: &mut Vec<Pedido>,
    pedido: Pedido,
    assinatura: &Assinatura,
) -> Result<(Editado, Option<String>), String> {
    let mut tentar = |pedido: Pedido| {
        aceitos.push(pedido);
        let saida = editar(bytes, aceitos, assinatura, false);
        if saida.is_err() {
            aceitos.pop();
        }
        saida
    };
    let motivo = match tentar(pedido.clone()) {
        Ok(editado) => return Ok((editado, None)),
        Err(motivo) => motivo,
    };
    if pedido.numerar {
        let sem_numero = Pedido {
            numerar: false,
            ..pedido.clone()
        };
        if let Ok(editado) = tentar(sem_numero) {
            let aviso = "a cláusula nova entrou sem número, para não mudar o número das outras";
            return Ok((editado, Some(aviso.into())));
        }
    }
    let comentario = Pedido {
        acao: Acao::Comentar,
        comentario: com_a_redacao(&pedido),
        numerar: false,
        texto: String::new(),
        ..pedido
    };
    let editado = tentar(comentario).map_err(|_| motivo.clone())?;
    Ok((
        editado,
        Some(format!("entrou só como comentário ({motivo})")),
    ))
}

fn com_a_redacao(pedido: &Pedido) -> String {
    match pedido.acao {
        Acao::Trocar | Acao::Incluir => {
            format!("{} Redação sugerida: {}", pedido.comentario, pedido.texto)
        }
        Acao::Excluir => format!("{} Sugestão: excluir.", pedido.comentario),
        Acao::Comentar => pedido.comentario.clone(),
    }
}
