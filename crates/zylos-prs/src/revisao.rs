//! Revisão dupla de código antes do lote (F39.9/39.10), com achados por gravidade e evidência
//! (F50.1/50.2), "não revisado nunca é aprovação" (F58.13) e revisão cega presa ao par
//! base × head, em que só o revisor fecha um achado aberto (F58.9).

use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;

use crate::achados::{self, Achado, Leitura};
use crate::estado::{AchadoResolvido, Estado};
use crate::exclusoes::Excluido;
use crate::modelo::ArquivoMudado;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    Autor,
    Auditor,
    /// D.10: a terceira opinião de um rascunho do próprio zylos.
    Terceiro,
}

impl Papel {
    pub fn nome(self) -> &'static str {
        match self {
            Papel::Autor => "autor",
            Papel::Auditor => "auditor",
            Papel::Terceiro => "terceiro revisor",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tipo")]
pub enum MotivoPulo {
    Orcamento {
        teto_usd_centavos: u64,
        gasto_usd_centavos: u64,
    },
    SemRevisor,
    Erro {
        detalhe: String,
    },
    /// Resposta vazia, cortada, fora do formato ou "não revisei" (F58.13).
    NaoRevisado {
        motivo: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "veredito")]
pub enum Veredito {
    Aprova,
    Reprova {
        pontos: Vec<String>,
        /// Achados estruturados (F50.1); vazio nos registros antigos.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        achados: Vec<Achado>,
    },
    Pulado {
        motivo: MotivoPulo,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parecer {
    pub papel: Papel,
    pub modelo: String,
    pub veredito: Veredito,
    /// Ids de achados abertos que este revisor diz que o commit corrigiu (F58.9).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resolvidos: Vec<String>,
    /// F78.8: alarmes falsos tirados pelo filtro fixo ou pela releitura, para a pessoa ver.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub descartados: Vec<Excluido>,
}

impl Parecer {
    /// Parecer a partir da resposta lida: achado Maior ou Bloqueador reprova; não revisado é
    /// pulo (nunca aprovação).
    pub fn de_leitura(papel: Papel, modelo: String, leitura: Leitura) -> Parecer {
        let (veredito, resolvidos) = match leitura {
            Leitura::NaoRevisado { motivo } => (
                Veredito::Pulado {
                    motivo: MotivoPulo::NaoRevisado { motivo },
                },
                Vec::new(),
            ),
            Leitura::Revisado {
                achados,
                resolvidos,
            } => {
                let veredito = if achados::impede(&achados) {
                    Veredito::Reprova {
                        pontos: achados
                            .iter()
                            .filter(|a| achados::impede(std::slice::from_ref(*a)))
                            .map(achados::resumo)
                            .collect(),
                        achados,
                    }
                } else {
                    Veredito::Aprova
                };
                (veredito, resolvidos)
            }
        };
        Parecer {
            papel,
            modelo,
            veredito,
            resolvidos,
            descartados: Vec::new(),
        }
    }

    fn achados(&self) -> &[Achado] {
        match &self.veredito {
            Veredito::Reprova { achados, .. } => achados,
            _ => &[],
        }
    }
}

/// F50.7: junta os pareceres das cópias independentes de um papel num só.
fn juntar_copias(papel: Papel, modelo: String, mut copias: Vec<Parecer>) -> Parecer {
    match copias.len() {
        0 => {
            let erro = MotivoPulo::Erro {
                detalhe: "nenhuma cópia do revisor rodou".into(),
            };
            return pulado(papel, modelo, erro);
        }
        1 => return copias.remove(0),
        _ => {}
    }
    // Uma cópia que não revisou não deixa a outra aprovar sozinha.
    if let Some(p) = copias
        .iter()
        .find(|p| matches!(p.veredito, Veredito::Pulado { .. }))
    {
        return p.clone();
    }
    // Formato antigo, só `pontos` sem achados: sem achados estruturados em nenhuma cópia, a
    // reprovação vale como veio (não perde os pontos).
    let antiga = copias
        .iter()
        .find(|p| matches!(&p.veredito, Veredito::Reprova { achados, .. } if achados.is_empty()));
    if let Some(p) = antiga {
        if copias.iter().all(|c| c.achados().is_empty()) {
            return p.clone();
        }
    }
    let por_copia: Vec<(String, Vec<Achado>)> = copias
        .iter()
        .enumerate()
        .map(|(i, p)| (format!("{modelo}#{}", i + 1), p.achados().to_vec()))
        .collect();
    let achados = achados::sintetizar(&por_copia);
    let mut resolvidos: Vec<String> = Vec::new();
    for id in copias.iter().flat_map(|p| &p.resolvidos) {
        if !resolvidos.contains(id) {
            resolvidos.push(id.clone());
        }
    }
    let descartados = copias.into_iter().flat_map(|p| p.descartados).collect();
    let leitura = Leitura::Revisado {
        achados,
        resolvidos,
    };
    Parecer {
        descartados,
        ..Parecer::de_leitura(papel, modelo, leitura)
    }
}

/// Teto de caracteres do diff mandado aos revisores.
pub const TETO_DIFF: usize = 150_000;

/// O que o revisor recebe. Sem campo para o prompt, a conversa ou a defesa do autor, de
/// propósito (revisão cega, F58.9): só o diff e os achados que continuam abertos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PedidoRevisao {
    pub numero: u64,
    pub titulo: String,
    pub sha: String,
    /// Commit da base (master) contra o qual o diff foi lido; "" se não deu para saber.
    pub base: String,
    /// merge-base entre base e head; "" se não deu para saber.
    pub merge_base: String,
    /// 54.8: hash da árvore do head (`git rev-parse {sha}^{tree}`); "" se não deu para saber.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub arvore: String,
    pub arquivos: Vec<ArquivoMudado>,
    /// Diff entre o merge-base e o head (já mascarado e cortado em [`TETO_DIFF`]); "" se não
    /// deu para ler.
    pub diff: String,
    /// Achados de rodadas anteriores ainda abertos, com o id que o revisor usa em `resolvidos`.
    pub abertos: Vec<(String, Achado)>,
    /// 48.1: instruções do repositório para os arquivos do PR; não entram na chave da revisão.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instrucoes: Vec<String>,
    /// 54.7: conteúdo dos arquivos mudados no head (caminho, texto), para conferir âncoras e
    /// citações dos achados. Só vai ao revisor na releitura (F78.8), mascarado.
    #[serde(skip)]
    pub conteudos: Vec<(String, String)>,
    /// F50.10: a lista geral de termos proibidos (F45.7, [`PROIBIDOS`]), lida da base. O que o
    /// revisor escreve vai para um comentário público.
    #[serde(skip)]
    pub proibidos: String,
}

/// Onde fica a lista geral de termos proibidos do repositório.
pub const PROIBIDOS: &str = ".github/proibidos.sha256";

impl PedidoRevisao {
    /// Chave do veredito (F58.9): o mesmo head sobre outra base é outra revisão.
    pub fn chave(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.numero, self.sha, self.base, self.merge_base
        )
    }
}

#[async_trait::async_trait]
pub trait Revisor: Send + Sync {
    /// Modelo que este revisor usa para o papel (para conferir que autor ≠ auditor ANTES de gastar).
    fn modelo(&self, papel: Papel) -> String;
    /// D.10: há um terceiro modelo configurado?
    fn tem_terceiro(&self) -> bool {
        false
    }
    fn custo_estimado(&self, papel: Papel) -> f64;
    /// F50.7: quantas cópias independentes de cada papel revisam o mesmo pedido (1 = uma só).
    fn copias(&self) -> u8 {
        1
    }
    /// Devolve o parecer e o custo real em dólares.
    async fn parecer(&self, papel: Papel, pedido: &PedidoRevisao) -> (Parecer, f64);
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistroRevisao {
    pub numero: u64,
    pub sha: String,
    #[serde(default)]
    pub base: String,
    #[serde(default)]
    pub merge_base: String,
    /// Achados desta rodada, juntados dos dois revisores (F50.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub achados: Vec<Achado>,
    pub autor: Parecer,
    pub auditor: Parecer,
    pub liberado: bool,
    pub divergencia: Option<String>,
    pub quando: String,
    /// 48.2: achados desta rodada tirados por lições de rejeição.
    #[serde(default)]
    pub filtrados_por_licao: usize,
    /// F50.3/50.4: o que a revisão pede ao Victor (laço sem parar, conserto desfeito,
    /// contestação perdida).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pergunta: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisaoRevisao {
    Liberado,
    Bloqueado { motivos: Vec<String> },
}

/// Regra pura: Liberado só com Aprova + Aprova e modelos de famílias diferentes (63.5: duas
/// rotas do mesmo modelo, ou Opus e Sonnet, são uma opinião só; aí sobe para a pessoa).
/// Qualquer Pulado → Bloqueado com motivo em português. Reprova → motivo com os pontos.
pub fn decidir(autor: &Parecer, auditor: &Parecer) -> DecisaoRevisao {
    let mut motivos = Vec::new();

    let (fa, fb) = (
        zylos_panel::familia::familia_do_modelo(&autor.modelo),
        zylos_panel::familia::familia_do_modelo(&auditor.modelo),
    );
    if zylos_panel::familia::modelo_normalizado(&autor.modelo)
        == zylos_panel::familia::modelo_normalizado(&auditor.modelo)
    {
        motivos.push("autor e auditor não podem ser o mesmo modelo".to_string());
    } else if fa == fb {
        motivos.push(format!(
            "autor e auditor são da mesma família de modelo ({fa}): não é uma segunda opinião; \
             precisa de revisão de uma pessoa ou de um modelo de outra família"
        ));
    }

    for p in [autor, auditor] {
        match &p.veredito {
            Veredito::Aprova => {}
            Veredito::Reprova { pontos, .. } => {
                let nome = p.papel.nome();
                for ponto in pontos {
                    motivos.push(format!("{} reprovou: {}", nome, ponto));
                }
            }
            Veredito::Pulado { motivo } => {
                let nome = p.papel.nome();
                let texto = match motivo {
                    MotivoPulo::Orcamento { .. } => {
                        format!("revisão do {} pulada: limite de gasto do dia", nome)
                    }
                    MotivoPulo::SemRevisor => {
                        format!("revisão do {} pulada: sem revisor disponível", nome)
                    }
                    MotivoPulo::Erro { detalhe } => {
                        format!("revisão do {} pulada: {}", nome, detalhe)
                    }
                    MotivoPulo::NaoRevisado { motivo } => {
                        format!("a revisão do {} não conta: {}", nome, motivo)
                    }
                };
                motivos.push(texto);
            }
        }
    }

    if motivos.is_empty() {
        DecisaoRevisao::Liberado
    } else {
        DecisaoRevisao::Bloqueado { motivos }
    }
}

/// "o autor aprovou e o auditor reprovou: `<pontos>`" (ou o contrário); None se concordam ou se algum foi pulado.
pub fn divergencia(autor: &Parecer, auditor: &Parecer) -> Option<String> {
    match (&autor.veredito, &auditor.veredito) {
        (Veredito::Aprova, Veredito::Reprova { pontos, .. }) => Some(format!(
            "o autor aprovou e o auditor reprovou: {}",
            pontos.join(", ")
        )),
        (Veredito::Reprova { pontos, .. }, Veredito::Aprova) => Some(format!(
            "o auditor aprovou e o autor reprovou: {}",
            pontos.join(", ")
        )),
        _ => None,
    }
}

/// Achados abertos do PR que esta rodada não repetiu e que impedem aprovar (F58.9: o silêncio de
/// uma rodada não fecha achado; só `resolvidos` fecha).
fn motivos_abertos(estado: &Estado, numero: u64, desta_rodada: &[Achado]) -> Vec<String> {
    let ids: std::collections::BTreeSet<String> = desta_rodada.iter().map(achados::id).collect();
    estado
        .achados_abertos
        .get(&numero)
        .into_iter()
        .flatten()
        .filter(|(id, a)| !ids.contains(*id) && achados::impede(std::slice::from_ref(*a)))
        .map(|(_, a)| {
            format!(
                "achado de rodada anterior continua aberto: {}",
                achados::resumo(a)
            )
        })
        .collect()
}

/// [`decidir`] somando os achados que continuam abertos de rodadas anteriores.
pub fn decidir_com_abertos(estado: &Estado, reg: &RegistroRevisao) -> DecisaoRevisao {
    let mut motivos = match decidir(
        &sem_licoes(estado, &reg.autor),
        &sem_licoes(estado, &reg.auditor),
    ) {
        DecisaoRevisao::Liberado => Vec::new(),
        DecisaoRevisao::Bloqueado { motivos } => motivos,
    };
    motivos.extend(motivos_abertos(estado, reg.numero, &reg.achados));
    if motivos.is_empty() {
        DecisaoRevisao::Liberado
    } else {
        DecisaoRevisao::Bloqueado { motivos }
    }
}

/// 48.2: o parecer como se os achados rejeitados em lições não tivessem sido apontados. O
/// parecer guardado no registro não muda; só a decisão usa esta versão.
fn sem_licoes(estado: &Estado, p: &Parecer) -> Parecer {
    let Veredito::Reprova { achados, .. } = &p.veredito else {
        return p.clone();
    };
    if achados.is_empty() {
        return p.clone();
    }
    let (restam, _) = crate::licoes::filtrar(&estado.licoes_revisao, achados.clone());
    Parecer::de_leitura(
        p.papel,
        p.modelo.clone(),
        Leitura::Revisado {
            achados: restam,
            resolvidos: p.resolvidos.clone(),
        },
    )
}

/// Atualiza os achados abertos do PR com a rodada (sem os rejeitados em lições, 48.2): entram os
/// que impedem aprovar; saem os que algum revisor deu como resolvidos e os de arquivo que não
/// está mais no diff (o conserto foi desfazer a mudança, e ninguém mais fala dele), desde que
/// ninguém repita nesta rodada.
fn atualizar_abertos(
    estado: &mut Estado,
    pedido: &PedidoRevisao,
    autor: &Parecer,
    auditor: &Parecer,
) -> (Vec<Achado>, usize) {
    let (numero, sha) = (pedido.numero, &pedido.sha);
    let (juntos, filtrados) = crate::licoes::filtrar(
        &estado.licoes_revisao,
        achados::sintetizar(&[
            (autor.modelo.clone(), autor.achados().to_vec()),
            (auditor.modelo.clone(), auditor.achados().to_vec()),
        ]),
    );
    let ids: std::collections::BTreeSet<String> = juntos.iter().map(achados::id).collect();
    let abertos = estado.achados_abertos.entry(numero).or_default();
    let resolvidos = estado.achados_resolvidos.entry(numero).or_default();
    let leram = [autor, auditor]
        .iter()
        .all(|p| !matches!(p.veredito, Veredito::Pulado { .. }));
    let saiu_do_diff = |a: &Achado| {
        let mudou = |arq: &String| pedido.arquivos.iter().any(|m| m.caminho == *arq);
        !pedido.arquivos.is_empty() && a.arquivo.as_ref().is_some_and(|arq| !mudou(arq))
    };
    let desfeitos: Vec<String> = abertos
        .iter()
        .filter(|(_, a)| leram && saiu_do_diff(a))
        .map(|(id, _)| id.clone())
        .collect();
    let fechados = autor.resolvidos.iter().chain(&auditor.resolvidos);
    for id in fechados.chain(&desfeitos) {
        if ids.contains(id) {
            continue;
        }
        if let Some(achado) = abertos.remove(id) {
            let sha = sha.to_string();
            resolvidos.insert(id.clone(), AchadoResolvido { achado, sha });
        }
    }
    for a in juntos
        .iter()
        .filter(|a| achados::impede(std::slice::from_ref(*a)))
    {
        let id = achados::id(a);
        resolvidos.remove(&id);
        abertos.insert(id, a.clone());
    }
    if abertos.is_empty() {
        estado.achados_abertos.remove(&numero);
    }
    if resolvidos.is_empty() {
        estado.achados_resolvidos.remove(&numero);
    }
    (juntos, filtrados)
}

/// F58.3: mexer na superfície depois de um achado resolvido reabre o achado (a correção pode
/// ter sido desfeita por uma regra ou configuração). `mudados_desde(sha)` lista os arquivos
/// mudados do sha da resolução até `sha_atual`; sem a lista, reabre por segurança. Sem
/// superfície no meio, o achado segue resolvido a partir do sha atual. Devolve os motivos.
pub fn reabrir_por_superficie(
    estado: &mut Estado,
    numero: u64,
    sha_atual: &str,
    mudados_desde: &dyn Fn(&str) -> Option<Vec<String>>,
) -> Vec<String> {
    let Some(resolvidos) = estado.achados_resolvidos.remove(&numero) else {
        return Vec::new();
    };
    use std::collections::BTreeMap;
    let mut ja_vistos: BTreeMap<String, Option<Vec<String>>> = BTreeMap::new();
    let mut motivos = Vec::new();
    let mut ficam = BTreeMap::new();
    for (id, mut r) in resolvidos {
        if r.sha == sha_atual {
            ficam.insert(id, r);
            continue;
        }
        let mudados = ja_vistos
            .entry(r.sha.clone())
            .or_insert_with(|| mudados_desde(&r.sha));
        let motivo = match mudados {
            None => "não deu para conferir o que mudou depois da resolução".to_string(),
            Some(lista) => match lista.iter().find(|c| crate::olhar::e_superficie(c)) {
                Some(c) => format!("`{c}` é superfície e mudou depois da resolução"),
                None => {
                    r.sha = sha_atual.to_string();
                    ficam.insert(id, r);
                    continue;
                }
            },
        };
        motivos.push(format!(
            "achado reaberto ({motivo}): {}",
            achados::resumo(&r.achado)
        ));
        estado
            .achados_abertos
            .entry(numero)
            .or_default()
            .insert(id, r.achado);
    }
    if !ficam.is_empty() {
        estado.achados_resolvidos.insert(numero, ficam);
    }
    motivos
}

/// F50.3/50.4, depois de atualizar os abertos de uma rodada nova: contestações do autor (aceita
/// vira lição; perdida vira pergunta) e o laço de revisão, que só conta rodadas revisadas de
/// verdade. `antes` são os abertos do PR antes da rodada; os que ela fechou são os consertos.
fn pergunta_ao_victor(
    estado: &mut Estado,
    numero: u64,
    antes: &BTreeMap<String, Achado>,
    desta_rodada: &[Achado],
    pareceres: [&Parecer; 2],
    agora: &str,
) -> Option<String> {
    let abertos_agora = estado.achados_abertos.get(&numero);
    let consertados: Vec<Achado> = antes
        .iter()
        .filter(|(id, _)| !abertos_agora.is_some_and(|m| m.contains_key(*id)))
        .map(|(_, a)| a.clone())
        .collect();
    let mut perguntas = Vec::new();
    let pulados = pareceres
        .iter()
        .filter(|p| matches!(p.veredito, Veredito::Pulado { .. }))
        .count();
    // Contestação só se julga numa rodada em que os dois revisores leram o diff; senão espera.
    if pulados == 0 {
        for (id, motivo) in estado.contestacoes.remove(&numero).unwrap_or_default() {
            let ainda = desta_rodada.iter().any(|a| achados::id(a) == id);
            // O revisor convencido costuma dar o achado como resolvido na mesma rodada: volta para
            // os abertos, de onde a contestação aceita o tira gravando a lição (defeito 81).
            if let (false, Some(a)) = (ainda, antes.get(&id)) {
                if let Some(r) = estado.achados_resolvidos.get_mut(&numero) {
                    r.remove(&id);
                }
                let abertos = estado.achados_abertos.entry(numero).or_default();
                abertos.entry(id.clone()).or_insert_with(|| a.clone());
            }
            match crate::triagem_autor::contestacao_aceita(
                estado, numero, &id, &motivo, ainda, agora,
            ) {
                Ok(Some(_)) => {}
                Ok(None) => perguntas.push(format!(
                    "a contestação do achado {id} não convenceu o revisor"
                )),
                Err(e) => tracing::warn!("contestação do achado {id} sem efeito: {e}"),
            }
        }
    }
    if pulados < pareceres.len() {
        let laco = estado.lacos.entry(numero).or_default();
        if let crate::laco::Proximo::PerguntarAoVictor { motivo } =
            laco.registrar(desta_rodada, &consertados)
        {
            perguntas.push(motivo);
        }
    }
    (!perguntas.is_empty()).then(|| perguntas.join("; "))
}

fn pulado(papel: Papel, modelo: String, motivo: MotivoPulo) -> Parecer {
    Parecer {
        papel,
        modelo,
        veredito: Veredito::Pulado { motivo },
        resolvidos: Vec::new(),
        descartados: Vec::new(),
    }
}

/// Faz a revisão dupla respeitando o teto: para cada papel, se gasto_do_dia + custo_estimado > teto
/// → Pulado{Orcamento} sem chamar o revisor; senão chama e soma o gasto real (estado.somar_gasto).
/// `revisor` None → os dois Pulado{SemRevisor}. Se `modelo(Autor)` == `modelo(Auditor)` → nem chama:
/// os dois Pulado{Erro{"autor e auditor com o mesmo modelo"}}.
/// Se a rodada libera e é a primeira limpa do PR, faz outra: só duas seguidas liberam (F50.4).
/// Guarda o RegistroRevisao em `estado.revisoes` (chave [`PedidoRevisao::chave`]: número, head,
/// base e merge-base) e devolve (decisão, registro). Se já existe registro para a chave,
/// reaproveita (não gasta de novo). A decisão também conta os achados abertos de rodadas
/// anteriores (F58.9).
pub async fn revisar(
    revisor: Option<&dyn Revisor>,
    pedido: &PedidoRevisao,
    estado: &mut Estado,
    teto_dia_usd: f64,
    hoje: &str,
    agora: &str,
) -> (DecisaoRevisao, RegistroRevisao) {
    let chave = pedido.chave();
    if let Some(reg) = estado.revisoes.get(&chave) {
        let mut reg = reg.clone();
        let decisao = decidir_com_abertos(estado, &reg);
        reg.liberado = matches!(decisao, DecisaoRevisao::Liberado);
        return (decisao, reg);
    }

    let (mut decisao, mut registro) =
        uma_rodada(revisor, pedido, estado, teto_dia_usd, hoje, agora).await;
    // F50.4: uma rodada limpa pode ser sorte do revisor. O PR só entra com duas seguidas.
    let limpas = |e: &Estado| e.lacos.get(&pedido.numero).map_or(0, |l| l.limpas_seguidas);
    if matches!(decisao, DecisaoRevisao::Liberado)
        && limpas(estado) < crate::laco::LIMPAS_PARA_PARAR
    {
        let primeira = registro;
        (decisao, registro) = uma_rodada(revisor, pedido, estado, teto_dia_usd, hoje, agora).await;
        registro.pergunta = registro.pergunta.or(primeira.pergunta);
        registro.filtrados_por_licao = registro
            .filtrados_por_licao
            .max(primeira.filtrados_por_licao);
        for a in primeira.achados {
            if !registro
                .achados
                .iter()
                .any(|b| achados::id(b) == achados::id(&a))
            {
                registro.achados.push(a);
            }
        }
        // Faltou dinheiro para a segunda: não guarda, e ela é feita quando o teto deixar.
        let sem_dinheiro = |p: &Parecer| {
            let Veredito::Pulado { motivo } = &p.veredito else {
                return false;
            };
            matches!(motivo, MotivoPulo::Orcamento { .. })
        };
        if sem_dinheiro(&registro.autor) || sem_dinheiro(&registro.auditor) {
            return (decisao, registro);
        }
    }
    estado.revisoes.insert(chave, registro.clone());
    (decisao, registro)
}

/// Uma rodada da revisão dupla, sem reaproveitar registro.
async fn uma_rodada(
    revisor: Option<&dyn Revisor>,
    pedido: &PedidoRevisao,
    estado: &mut Estado,
    teto_dia_usd: f64,
    hoje: &str,
    agora: &str,
) -> (DecisaoRevisao, RegistroRevisao) {
    let (autor_parecer, auditor_parecer) = match revisor {
        None => (
            pulado(Papel::Autor, String::new(), MotivoPulo::SemRevisor),
            pulado(Papel::Auditor, String::new(), MotivoPulo::SemRevisor),
        ),
        Some(rev) => avaliar_papeis(rev, pedido, estado, teto_dia_usd, hoje).await,
    };

    let antes = estado
        .achados_abertos
        .get(&pedido.numero)
        .cloned()
        .unwrap_or_default();
    let (desta_rodada, filtrados_por_licao) =
        atualizar_abertos(estado, pedido, &autor_parecer, &auditor_parecer);
    let pergunta = pergunta_ao_victor(
        estado,
        pedido.numero,
        &antes,
        &desta_rodada,
        [&autor_parecer, &auditor_parecer],
        agora,
    );
    let mut registro = RegistroRevisao {
        numero: pedido.numero,
        sha: pedido.sha.clone(),
        base: pedido.base.clone(),
        merge_base: pedido.merge_base.clone(),
        achados: desta_rodada,
        divergencia: divergencia(&autor_parecer, &auditor_parecer),
        autor: autor_parecer,
        auditor: auditor_parecer,
        liberado: false,
        quando: agora.to_string(),
        filtrados_por_licao,
        pergunta,
    };
    let decisao = decidir_com_abertos(estado, &registro);
    registro.liberado = matches!(decisao, DecisaoRevisao::Liberado);
    (decisao, registro)
}

/// D.10: o rascunho de uma melhoria do próprio zylos só fica pronto com três revisões limpas do
/// commit atual, de duas famílias de modelo ([`zylos_panel::rascunho`]). Faz a revisão dupla e,
/// se ela liberar, a terceira. `Err` diz o que falta.
pub async fn pode_sair_de_rascunho(
    rev: &dyn Revisor,
    pedido: &PedidoRevisao,
    estado: &mut Estado,
    teto_dia_usd: f64,
    hoje: &str,
    agora: &str,
) -> Result<(), String> {
    use zylos_panel::rascunho::{self, Revisao};
    let (decisao, reg) = revisar(Some(rev), pedido, estado, teto_dia_usd, hoje, agora).await;
    if let DecisaoRevisao::Bloqueado { motivos } = decisao {
        return Err(motivos.join("; "));
    }
    if !rev.tem_terceiro() {
        return Err("falta configurar o terceiro revisor (`modelo_terceiro`)".into());
    }
    let chave = pedido.chave();
    let terceiro = match estado.terceiras.get(&chave) {
        Some(p) => p.clone(),
        None => {
            let modelo = rev.modelo(Papel::Terceiro);
            let p = avaliar(
                rev,
                Papel::Terceiro,
                modelo,
                pedido,
                estado,
                teto_dia_usd,
                hoje,
            )
            .await;
            // Só o que foi lido de verdade vale para as próximas rodadas.
            if !matches!(p.veredito, Veredito::Pulado { .. }) {
                estado.terceiras.insert(chave, p.clone());
            }
            p
        }
    };
    let revisoes: Vec<Revisao> = [&reg.autor, &reg.auditor, &terceiro]
        .into_iter()
        .filter(|p| !matches!(p.veredito, Veredito::Pulado { .. }))
        .map(|p| Revisao {
            sha: pedido.sha.clone(),
            modelo: p.modelo.clone(),
            limpa: p.veredito == Veredito::Aprova,
        })
        .collect();
    rascunho::pode_sair_de_rascunho(&revisoes, &pedido.sha)
}

/// Os dois papéis de um pedido, com a validação de família antes de gastar.
pub(crate) async fn avaliar_papeis(
    rev: &dyn Revisor,
    pedido: &PedidoRevisao,
    estado: &mut Estado,
    teto_dia_usd: f64,
    hoje: &str,
) -> (Parecer, Parecer) {
    let modelo_autor = rev.modelo(Papel::Autor);
    let modelo_auditor = rev.modelo(Papel::Auditor);
    if zylos_panel::familia::familia_do_modelo(&modelo_autor)
        == zylos_panel::familia::familia_do_modelo(&modelo_auditor)
    {
        let erro = MotivoPulo::Erro {
            detalhe: "autor e auditor com o mesmo modelo ou a mesma família de modelo".to_string(),
        };
        return (
            pulado(Papel::Autor, modelo_autor, erro.clone()),
            pulado(Papel::Auditor, modelo_auditor, erro),
        );
    }
    let a = avaliar(
        rev,
        Papel::Autor,
        modelo_autor,
        pedido,
        estado,
        teto_dia_usd,
        hoje,
    )
    .await;
    let b = avaliar(
        rev,
        Papel::Auditor,
        modelo_auditor,
        pedido,
        estado,
        teto_dia_usd,
        hoje,
    )
    .await;
    (a, b)
}

/// Um papel: pula por orçamento sem chamar ou chama e soma o gasto real.
async fn avaliar(
    rev: &dyn Revisor,
    papel: Papel,
    modelo: String,
    pedido: &PedidoRevisao,
    estado: &mut Estado,
    teto_dia_usd: f64,
    hoje: &str,
) -> Parecer {
    // O orçamento é conferido para todas as cópias antes da primeira chamada: nenhuma cópia
    // paga fica sem par por falta de dinheiro.
    let n = rev.copias().max(1);
    let gasto_atual = estado.gasto_do_dia(hoje);
    if gasto_atual + rev.custo_estimado(papel) * f64::from(n) > teto_dia_usd {
        return pulado(
            papel,
            modelo,
            MotivoPulo::Orcamento {
                teto_usd_centavos: (teto_dia_usd * 100.0).round() as u64,
                gasto_usd_centavos: (gasto_atual * 100.0).round() as u64,
            },
        );
    }
    let mut copias = Vec::new();
    for _ in 0..n {
        let (parecer, custo_real) = rev.parecer(papel, pedido).await;
        estado.gastar(hoje, custo_real);
        copias.push(parecer);
    }
    juntar_copias(papel, modelo, copias)
}

/// Texto do aviso ao Victor quando houve pulo por orçamento (None se não houve).
pub fn aviso_pulo(reg: &RegistroRevisao, teto_dia_usd: f64) -> Option<String> {
    let mut houve_pulo_orcamento = false;
    for p in [&reg.autor, &reg.auditor] {
        if let Veredito::Pulado {
            motivo: MotivoPulo::Orcamento { .. },
        } = &p.veredito
        {
            houve_pulo_orcamento = true;
        }
    }
    if !houve_pulo_orcamento {
        return None;
    }
    Some(format!(
        "A revisão independente do PR #{} foi pulada porque o limite de gasto com modelos de hoje (US$ {:.2}) acabou. Ele não entra sozinho; dê o seu sim se quiser.",
        reg.numero, teto_dia_usd
    ))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::StatusArquivo;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct RevisorFalso {
        modelo_autor: String,
        modelo_auditor: String,
        custo_autor: f64,
        custo_auditor: f64,
        veredito_autor: Veredito,
        veredito_auditor: Veredito,
        chamadas: AtomicU32,
    }

    impl RevisorFalso {
        fn novo(
            modelo_autor: &str,
            modelo_auditor: &str,
            custo_autor: f64,
            custo_auditor: f64,
            veredito_autor: Veredito,
            veredito_auditor: Veredito,
        ) -> Self {
            Self {
                modelo_autor: modelo_autor.to_string(),
                modelo_auditor: modelo_auditor.to_string(),
                custo_autor,
                custo_auditor,
                veredito_autor,
                veredito_auditor,
                chamadas: AtomicU32::new(0),
            }
        }

        fn total_chamadas(&self) -> u32 {
            self.chamadas.load(Ordering::SeqCst)
        }
    }

    #[async_trait::async_trait]
    impl Revisor for RevisorFalso {
        fn modelo(&self, papel: Papel) -> String {
            match papel {
                Papel::Autor => self.modelo_autor.clone(),
                Papel::Auditor => self.modelo_auditor.clone(),
                Papel::Terceiro => "z-ai/glm-5.3".into(),
            }
        }

        fn custo_estimado(&self, papel: Papel) -> f64 {
            match papel {
                Papel::Autor => self.custo_autor,
                Papel::Auditor => self.custo_auditor,
                Papel::Terceiro => 0.0,
            }
        }

        async fn parecer(&self, papel: Papel, _pedido: &PedidoRevisao) -> (Parecer, f64) {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            let (veredito, custo) = match papel {
                Papel::Autor => (self.veredito_autor.clone(), self.custo_autor),
                Papel::Auditor => (self.veredito_auditor.clone(), self.custo_auditor),
                Papel::Terceiro => (Veredito::Aprova, 0.0),
            };
            let parecer = Parecer {
                papel,
                modelo: self.modelo(papel),
                veredito,
                resolvidos: vec![],
                descartados: vec![],
            };
            (parecer, custo)
        }
    }

    fn pedido_teste() -> PedidoRevisao {
        PedidoRevisao {
            numero: 7,
            titulo: "teste".to_string(),
            sha: "abc123".to_string(),
            base: "b0".to_string(),
            merge_base: "m0".to_string(),
            arvore: String::new(),
            diff: String::new(),
            abertos: vec![],
            instrucoes: vec![],
            conteudos: Vec::new(),
            proibidos: String::new(),
            arquivos: vec![ArquivoMudado {
                caminho: "src/lib.rs".to_string(),
                adicionadas: 10,
                removidas: 2,
                status: StatusArquivo::Modificado,
            }],
        }
    }

    fn estado_vazio() -> Estado {
        Estado::default()
    }

    /// 63.5: Opus e Sonnet (ou duas rotas do mesmo modelo) são uma família só: não libera e
    /// não gasta.
    #[tokio::test]
    async fn mesma_familia_de_modelo_nao_libera() {
        for (a, b) in [
            ("claude-opus-5-5", "claude-sonnet-5-5"),
            ("openrouter/openai/gpt-6-astra", "gpt-6-astra[1m]"),
        ] {
            let revisor = RevisorFalso::novo(a, b, 0.05, 0.05, Veredito::Aprova, Veredito::Aprova);
            let mut estado = estado_vazio();
            let (decisao, _) = revisar(
                Some(&revisor),
                &pedido_teste(),
                &mut estado,
                1.0,
                "2026-12-16",
                "agora",
            )
            .await;
            assert!(
                matches!(decisao, DecisaoRevisao::Bloqueado { .. }),
                "{a} {b}"
            );
            assert_eq!(revisor.total_chamadas(), 0, "{a} {b}");
        }
        let p = |m: &str| {
            Parecer::de_leitura(
                Papel::Autor,
                m.into(),
                Leitura::Revisado {
                    achados: vec![],
                    resolvidos: vec![],
                },
            )
        };
        let mut aud = p("claude-sonnet-5-5");
        aud.papel = Papel::Auditor;
        match decidir(&p("claude-opus-5-5"), &aud) {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos[0].contains("mesma família"), "{motivos:?}")
            }
            outro => panic!("{outro:?}"),
        }
    }

    #[tokio::test]
    async fn dois_aprova_modelos_diferentes_liberado() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;

        assert_eq!(decisao, DecisaoRevisao::Liberado);
        assert!(reg.liberado);
        // F50.4: duas rodadas limpas seguidas, com dois revisores em cada uma.
        assert_eq!(revisor.total_chamadas(), 4);
        let gasto = estado.gasto_do_dia("2026-12-06");
        assert!((gasto - 0.20).abs() < 1e-9);
    }

    /// F50.4: limpa na primeira e bloqueador na segunda não entra.
    #[tokio::test]
    async fn uma_rodada_limpa_so_nao_libera() {
        let rev = RevisorRoteiro {
            roteiro: std::sync::Mutex::new(vec![
                (Papel::Autor, leitura(LIMPA)),
                (Papel::Auditor, leitura(LIMPA)),
                (Papel::Autor, leitura(LIMPA)),
                (Papel::Auditor, leitura(COM_BLOQUEADOR)),
            ]),
        };
        let mut estado = estado_vazio();
        let (d, reg) = revisar(Some(&rev), &pedido_teste(), &mut estado, 1.0, "d", "t").await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        assert_eq!(reg.achados.len(), 1);
    }

    /// Sem dinheiro para a segunda rodada, o PR espera e ela é feita no dia seguinte.
    #[tokio::test]
    async fn segunda_rodada_sem_dinheiro_fica_para_depois() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let (pedido, mut estado) = (pedido_teste(), estado_vazio());
        let (d, _) = revisar(Some(&revisor), &pedido, &mut estado, 0.12, "d1", "t").await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        let (d, _) = revisar(Some(&revisor), &pedido, &mut estado, 0.12, "d2", "t").await;
        assert_eq!(d, DecisaoRevisao::Liberado);
        assert_eq!(revisor.total_chamadas(), 4);
    }

    #[tokio::test]
    async fn aprova_reprova_bloqueado_com_divergencia() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Reprova {
                pontos: vec!["falta teste".to_string(), "nome ruim".to_string()],
                achados: vec![],
            },
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;

        match &decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("falta teste")));
            }
            _ => panic!("esperava bloqueado"),
        }
        assert!(!reg.liberado);
        let div = reg.divergencia.unwrap();
        assert!(div.contains("falta teste"));
        assert!(div.contains("nome ruim"));
    }

    #[tokio::test]
    async fn mesmo_modelo_nenhuma_chamada_bloqueado() {
        let revisor = RevisorFalso::novo(
            "mesmo-modelo",
            "mesmo-modelo",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, _reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;

        assert_eq!(revisor.total_chamadas(), 0);
        match decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("mesmo modelo")));
            }
            _ => panic!("esperava bloqueado"),
        }
    }

    #[tokio::test]
    async fn teto_insuficiente_auditor_pulado() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.08,
            0.08,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        // Teto 0.10, custo 0.08 por papel. Autor roda (0+0.08 <= 0.10), auditor pula (0.08+0.08 > 0.10)
        let (decisao, reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            0.10,
            "2026-12-06",
            "agora",
        )
        .await;

        assert_eq!(revisor.total_chamadas(), 1);
        match decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("limite de gasto")));
            }
            _ => panic!("esperava bloqueado"),
        }
        assert!(matches!(
            reg.auditor.veredito,
            Veredito::Pulado {
                motivo: MotivoPulo::Orcamento { .. }
            }
        ));

        let aviso = aviso_pulo(&reg, 0.10).unwrap();
        assert!(aviso.contains("#7"));
        assert!(aviso.contains("limite"));
    }

    #[tokio::test]
    async fn revisor_none_bloqueado_sem_revisor() {
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, reg) = revisar(None, &pedido, &mut estado, 1.0, "2026-12-06", "agora").await;

        match decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("sem revisor")));
            }
            _ => panic!("esperava bloqueado"),
        }
        assert!(matches!(
            reg.autor.veredito,
            Veredito::Pulado {
                motivo: MotivoPulo::SemRevisor
            }
        ));
        assert!(matches!(
            reg.auditor.veredito,
            Veredito::Pulado {
                motivo: MotivoPulo::SemRevisor
            }
        ));
    }

    #[tokio::test]
    async fn segunda_chamada_reaproveita_registro() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let _ = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;
        assert_eq!(revisor.total_chamadas(), 4);

        // Segunda chamada com o mesmo numero:sha
        let _ = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "depois",
        )
        .await;
        // Continua 4, não chamou de novo
        assert_eq!(revisor.total_chamadas(), 4);
    }

    #[test]
    fn pedido_revisao_serializado_sem_prompt_nem_conversa() {
        let pedido = pedido_teste();
        let json = serde_json::to_string(&pedido).unwrap();
        assert!(!json.contains("prompt"));
        assert!(!json.contains("conversa"));
    }

    /// Revisor que devolve, por papel, as leituras da fila (uma por chamada).
    struct RevisorRoteiro {
        roteiro: std::sync::Mutex<Vec<(Papel, Leitura)>>,
    }

    #[async_trait::async_trait]
    impl Revisor for RevisorRoteiro {
        fn modelo(&self, papel: Papel) -> String {
            format!("{papel:?}").to_lowercase()
        }
        fn custo_estimado(&self, _papel: Papel) -> f64 {
            0.0
        }
        async fn parecer(&self, papel: Papel, _pedido: &PedidoRevisao) -> (Parecer, f64) {
            let mut r = self.roteiro.lock().unwrap();
            // Fora do roteiro, a segunda rodada da F50.4 sai limpa.
            let pos = r.iter().position(|(p, _)| *p == papel);
            let leitura = pos.map_or_else(|| leitura(LIMPA), |i| r.remove(i).1);
            (Parecer::de_leitura(papel, self.modelo(papel), leitura), 0.0)
        }
    }

    fn leitura(json: &str) -> Leitura {
        achados::ler_resposta(json, achados::Fim::Completo)
    }

    const LIMPA: &str = r#"{"achados":[]}"#;
    const COM_BLOQUEADOR: &str = r#"{"achados":[{"gravidade":"bloqueador","arquivo":"src/lib.rs","linha":3,"evidencia":"x.unwrap()","texto":"unwrap em dado de rede"}]}"#;

    /// Uma rodada com um bloqueador e outra em que os dois revisores respondem `segunda`.
    async fn duas_rodadas(
        mexer: impl FnOnce(&mut Estado, &mut PedidoRevisao, &str) -> String,
    ) -> (Estado, DecisaoRevisao, String) {
        let (mut estado, mut pedido) = (estado_vazio(), pedido_teste());
        let com = leitura(COM_BLOQUEADOR);
        let Leitura::Revisado { achados: a, .. } = &com else {
            panic!("leitura");
        };
        let id = achados::id(&a[0]);
        let rev = RevisorRoteiro {
            roteiro: std::sync::Mutex::new(vec![
                (Papel::Autor, com.clone()),
                (Papel::Auditor, com),
            ]),
        };
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        pedido.sha = "def456".into();
        let segunda = leitura(&mexer(&mut estado, &mut pedido, &id));
        rev.roteiro
            .lock()
            .unwrap()
            .extend([(Papel::Autor, segunda.clone()), (Papel::Auditor, segunda)]);
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        (estado, d, id)
    }

    /// Defeito 81: a contestação aceita vira lição mesmo com o achado dado como resolvido.
    #[tokio::test]
    async fn contestacao_aceita_na_rodada_que_resolve_grava_a_licao() {
        let (estado, d, id) = duas_rodadas(|estado, _, id| {
            let motivo = BTreeMap::from([(id.to_string(), "não vem da rede".to_string())]);
            estado.contestacoes.insert(7, motivo);
            format!(r#"{{"achados":[],"resolvidos":["{id}"]}}"#)
        })
        .await;
        assert_eq!(d, DecisaoRevisao::Liberado);
        assert!(estado.licoes_revisao.iter().any(|l| l.id == id));
        assert!(!estado.achados_abertos.contains_key(&7));
        assert!(
            !estado.achados_resolvidos.contains_key(&7) || estado.achados_resolvidos[&7].is_empty()
        );
    }

    /// Defeito 82: desfazer a mudança do arquivo fecha o bloqueador; sem desfazer, ele fica.
    #[tokio::test]
    async fn bloqueador_fecha_quando_o_arquivo_sai_do_diff() {
        let (_, d, _) = duas_rodadas(|_, _, _| LIMPA.into()).await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        let (estado, d, _) = duas_rodadas(|_, pedido, _| {
            pedido.arquivos[0].caminho = "src/outro.rs".into();
            LIMPA.into()
        })
        .await;
        assert_eq!(d, DecisaoRevisao::Liberado);
        assert!(!estado.achados_abertos.contains_key(&7));
    }

    /// Estado com um achado do PR 7 resolvido no commit `sha`; devolve o id.
    fn com_resolvido(estado: &mut Estado, sha: &str) -> String {
        let Leitura::Revisado { achados, .. } = leitura(COM_BLOQUEADOR) else {
            panic!("leitura");
        };
        let achado = achados.into_iter().next().unwrap();
        let id = achados::id(&achado);
        let sha = sha.to_string();
        estado
            .achados_resolvidos
            .entry(7)
            .or_default()
            .insert(id.clone(), AchadoResolvido { achado, sha });
        id
    }

    #[test]
    fn mexer_na_superficie_reabre_o_achado_resolvido() {
        let mut estado = estado_vazio();
        let id = com_resolvido(&mut estado, "a");
        // Push que só mexe em código: segue resolvido, agora a partir de "b".
        let so_codigo = |_: &str| Some(vec!["src/x.rs".to_string()]);
        assert!(reabrir_por_superficie(&mut estado, 7, "b", &so_codigo).is_empty());
        assert!(!estado.achados_abertos.contains_key(&7));
        assert_eq!(estado.achados_resolvidos[&7][&id].sha, "b");
        // Push que muda uma regra: volta a ficar aberto.
        let superficie = |de: &str| {
            assert_eq!(de, "b");
            Some(vec!["src/x.rs".to_string(), "AGENTS.md".to_string()])
        };
        let motivos = reabrir_por_superficie(&mut estado, 7, "c", &superficie);
        assert_eq!(motivos.len(), 1);
        assert!(motivos[0].contains("AGENTS.md"), "{motivos:?}");
        assert!(estado.achados_abertos[&7].contains_key(&id));
        assert!(!estado.achados_resolvidos.contains_key(&7));
    }

    #[test]
    fn sem_saber_o_que_mudou_reabre_por_seguranca() {
        let mut estado = estado_vazio();
        let id = com_resolvido(&mut estado, "a");
        // Mesmo head: nada a conferir.
        assert!(reabrir_por_superficie(&mut estado, 7, "a", &|_| None).is_empty());
        let motivos = reabrir_por_superficie(&mut estado, 7, "c", &|_| None);
        assert!(motivos[0].contains("não deu para conferir"), "{motivos:?}");
        assert!(estado.achados_abertos[&7].contains_key(&id));
    }

    #[tokio::test]
    async fn achado_aberto_so_fecha_quando_o_revisor_diz_que_resolveu() {
        let mut estado = estado_vazio();
        let mut pedido = pedido_teste();
        let rev = RevisorRoteiro {
            roteiro: std::sync::Mutex::new(vec![
                (Papel::Autor, leitura(LIMPA)),
                (Papel::Auditor, leitura(COM_BLOQUEADOR)),
            ]),
        };
        let (d, reg) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        assert_eq!(reg.achados.len(), 1);
        let id = achados::id(&reg.achados[0]);
        assert!(estado.achados_abertos[&7].contains_key(&id));

        // Commit novo: os dois aprovam sem falar do achado. O silêncio não fecha.
        pedido.sha = "def456".into();
        rev.roteiro.lock().unwrap().extend([
            (Papel::Autor, leitura(LIMPA)),
            (Papel::Auditor, leitura(LIMPA)),
        ]);
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        match d {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(
                    motivos.iter().any(|m| m.contains("continua aberto")),
                    "{motivos:?}"
                )
            }
            outra => panic!("{outra:?}"),
        }

        // Outro commit: o auditor dá o achado como resolvido. Agora libera.
        pedido.sha = "fed789".into();
        let resolvido = format!(r#"{{"achados":[],"resolvidos":["{id}"]}}"#);
        rev.roteiro.lock().unwrap().extend([
            (Papel::Autor, leitura(LIMPA)),
            (Papel::Auditor, leitura(&resolvido)),
        ]);
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        assert_eq!(d, DecisaoRevisao::Liberado);
        assert!(!estado.achados_abertos.contains_key(&7));
    }

    #[tokio::test]
    async fn achado_rejeitado_em_licao_nao_bloqueia_o_pr_seguinte() {
        let mut estado = estado_vazio();
        let rejeitado = match leitura(COM_BLOQUEADOR) {
            Leitura::Revisado { achados, .. } => achados[0].clone(),
            outra => panic!("{outra:?}"),
        };
        estado.licoes_revisao.push(crate::licoes::LicaoRevisao {
            id: achados::id(&rejeitado),
            arquivo: rejeitado.arquivo.clone(),
            texto: rejeitado.texto.clone(),
            motivo: "o dado não vem da rede".into(),
            correcao: None,
            numero: 6,
            quando: "2026-12-14T10:00:00Z".into(),
        });
        let rev = RevisorRoteiro {
            roteiro: std::sync::Mutex::new(vec![
                (Papel::Autor, leitura(LIMPA)),
                (Papel::Auditor, leitura(COM_BLOQUEADOR)),
                (Papel::Auditor, leitura(COM_BLOQUEADOR)),
            ]),
        };
        let (d, reg) = revisar(Some(&rev), &pedido_teste(), &mut estado, 1.0, "d", "t").await;
        assert_eq!(d, DecisaoRevisao::Liberado);
        assert_eq!(reg.filtrados_por_licao, 1);
        assert!(reg.achados.is_empty());
        assert!(matches!(reg.auditor.veredito, Veredito::Reprova { .. }));
        assert!(!estado.achados_abertos.contains_key(&7));
    }

    #[tokio::test]
    async fn resolvido_mas_repetido_na_mesma_rodada_continua_aberto() {
        let mut estado = estado_vazio();
        let pedido = pedido_teste();
        let primeiro = leitura(COM_BLOQUEADOR);
        let Leitura::Revisado { achados: a, .. } = &primeiro else {
            panic!()
        };
        let id = achados::id(&a[0]);
        let resolvido = format!(r#"{{"achados":[],"resolvidos":["{id}"]}}"#);
        let rev = RevisorRoteiro {
            roteiro: std::sync::Mutex::new(vec![
                (Papel::Autor, leitura(&resolvido)),
                (Papel::Auditor, primeiro),
            ]),
        };
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        assert!(estado.achados_abertos[&7].contains_key(&id));
    }

    #[tokio::test]
    async fn mesma_head_sobre_outra_base_e_outra_revisao() {
        let mut estado = estado_vazio();
        let mut pedido = pedido_teste();
        let rev = RevisorRoteiro {
            roteiro: std::sync::Mutex::new(vec![
                (Papel::Autor, leitura(LIMPA)),
                (Papel::Auditor, leitura(LIMPA)),
            ]),
        };
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        assert_eq!(d, DecisaoRevisao::Liberado);
        // Mesma chave: reaproveita, não chama de novo (o roteiro está vazio).
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        assert_eq!(d, DecisaoRevisao::Liberado);
        // Base andou: o veredito anterior não vale; revisa de novo.
        pedido.base = "b1".into();
        pedido.merge_base = "m1".into();
        rev.roteiro.lock().unwrap().extend([
            (Papel::Autor, leitura(LIMPA)),
            (Papel::Auditor, leitura(COM_BLOQUEADOR)),
        ]);
        let (d, _) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        assert_eq!(estado.revisoes.len(), 2);
    }

    #[tokio::test]
    async fn revisao_cortada_ou_vazia_nunca_libera() {
        let mut estado = estado_vazio();
        let pedido = pedido_teste();
        let rev = RevisorRoteiro {
            roteiro: std::sync::Mutex::new(vec![
                (Papel::Autor, leitura(LIMPA)),
                (
                    Papel::Auditor,
                    achados::ler_resposta(LIMPA, achados::Fim::Cortado),
                ),
            ]),
        };
        let (d, reg) = revisar(Some(&rev), &pedido, &mut estado, 1.0, "d", "t").await;
        match d {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(
                    motivos.iter().any(|m| m.contains("não conta")),
                    "{motivos:?}"
                )
            }
            outra => panic!("{outra:?}"),
        }
        assert!(!reg.liberado);
    }

    #[test]
    fn detalhe_sozinho_aprova_e_bloqueador_reprova_com_resumo() {
        let p = Parecer::de_leitura(
            Papel::Autor,
            "m".into(),
            leitura(r#"{"achados":[{"gravidade":"detalhe","texto":"nome"}]}"#),
        );
        assert_eq!(p.veredito, Veredito::Aprova);
        let p = Parecer::de_leitura(Papel::Autor, "m".into(), leitura(COM_BLOQUEADOR));
        match p.veredito {
            Veredito::Reprova { pontos, achados } => {
                assert_eq!(achados.len(), 1);
                assert!(pontos[0].starts_with("[bloqueador] src/lib.rs:3"));
            }
            outro => panic!("{outro:?}"),
        }
    }

    fn achado_maior() -> Achado {
        Achado {
            gravidade: crate::achados::Gravidade::Maior,
            arquivo: Some("src/lib.rs".into()),
            linha: Some(3),
            evidencia: "evidencia".into(),
            texto: "texto".into(),
            fontes: vec![],
            rebaixado: false,
            recusa: None,
        }
    }

    fn reprova_com(a: Achado) -> Veredito {
        Veredito::Reprova {
            pontos: vec!["texto".into()],
            achados: vec![a],
        }
    }

    /// Estado com o achado Maior aberto no PR 7 e contestado pelo autor.
    fn estado_contestado() -> (Estado, String) {
        let mut estado = estado_vazio();
        let a = achado_maior();
        let id = achados::id(&a);
        estado
            .achados_abertos
            .entry(7)
            .or_default()
            .insert(id.clone(), a);
        estado
            .contestacoes
            .entry(7)
            .or_default()
            .insert(id.clone(), "o dado não vem da rede".into());
        (estado, id)
    }

    #[tokio::test]
    async fn contestacao_aceita_libera_e_vira_licao() {
        let (mut estado, id) = estado_contestado();
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.0,
            0.0,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let (decisao, reg) =
            revisar(Some(&revisor), &pedido_teste(), &mut estado, 1.0, "d", "t").await;
        assert_eq!(decisao, DecisaoRevisao::Liberado);
        assert_eq!(estado.licoes_revisao.len(), 1);
        assert_eq!(estado.licoes_revisao[0].id, id);
        assert!(!estado.achados_abertos.contains_key(&7));
        assert!(estado.contestacoes.is_empty());
        assert_eq!(reg.pergunta, None);
    }

    #[tokio::test]
    async fn contestacao_perdida_continua_aberto_e_pergunta() {
        let (mut estado, id) = estado_contestado();
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.0,
            0.0,
            Veredito::Aprova,
            reprova_com(achado_maior()),
        );
        let (decisao, reg) =
            revisar(Some(&revisor), &pedido_teste(), &mut estado, 1.0, "d", "t").await;
        assert!(matches!(decisao, DecisaoRevisao::Bloqueado { .. }));
        assert!(estado.achados_abertos[&7].contains_key(&id));
        assert!(estado.licoes_revisao.is_empty());
        let pergunta = reg.pergunta.expect("pergunta esperada");
        assert!(pergunta.contains("não convenceu"), "{pergunta}");
    }

    #[tokio::test]
    async fn cinco_rodadas_com_o_mesmo_achado_perguntam_na_quinta() {
        let mut estado = estado_vazio();
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.0,
            0.0,
            Veredito::Aprova,
            reprova_com(achado_maior()),
        );
        let mut pedido = pedido_teste();
        for i in 1..=5 {
            pedido.sha = format!("sha{i}");
            let (_, reg) = revisar(Some(&revisor), &pedido, &mut estado, 1.0, "d", "t").await;
            if i < 5 {
                assert_eq!(reg.pergunta, None, "rodada {i}");
            } else {
                let p = reg.pergunta.expect("pergunta esperada");
                assert!(p.contains("5 rodadas"), "{p}");
            }
        }
    }

    #[tokio::test]
    async fn rodada_pulada_nao_conta_no_laco() {
        let mut estado = estado_vazio();
        let (_, reg) = revisar(None, &pedido_teste(), &mut estado, 1.0, "d", "t").await;
        assert_eq!(reg.pergunta, None);
        assert!(estado.lacos.is_empty());
    }

    #[tokio::test]
    async fn contestacao_espera_rodada_com_os_dois_revisores() {
        let (mut estado, id) = estado_contestado();
        let (decisao, _) = revisar(None, &pedido_teste(), &mut estado, 1.0, "d", "t").await;
        assert!(matches!(decisao, DecisaoRevisao::Bloqueado { .. }));
        assert!(estado.achados_abertos[&7].contains_key(&id));
        assert!(estado.licoes_revisao.is_empty());
        assert_eq!(estado.contestacoes[&7].len(), 1);
    }

    /// F50.7: cópias independentes por papel; cada chamada tira a próxima resposta da lista
    /// (autor primeiro, depois auditor).
    struct RevisorGemeo {
        respostas: std::sync::Mutex<Vec<Veredito>>,
    }

    #[async_trait::async_trait]
    impl Revisor for RevisorGemeo {
        fn modelo(&self, papel: Papel) -> String {
            match papel {
                Papel::Autor => "modelo-a".into(),
                Papel::Auditor => "modelo-b".into(),
                Papel::Terceiro => "modelo-c".into(),
            }
        }
        fn custo_estimado(&self, _papel: Papel) -> f64 {
            0.0
        }
        fn copias(&self) -> u8 {
            2
        }
        async fn parecer(&self, papel: Papel, _pedido: &PedidoRevisao) -> (Parecer, f64) {
            let veredito = self.respostas.lock().unwrap().remove(0);
            let parecer = Parecer {
                papel,
                modelo: self.modelo(papel),
                veredito,
                resolvidos: vec![],
                descartados: vec![],
            };
            (parecer, 0.0)
        }
    }

    async fn revisar_gemeo(respostas: Vec<Veredito>) -> (DecisaoRevisao, RegistroRevisao) {
        let rev = RevisorGemeo {
            respostas: std::sync::Mutex::new(respostas),
        };
        let mut estado = estado_vazio();
        revisar(Some(&rev), &pedido_teste(), &mut estado, 1.0, "d", "t").await
    }

    #[tokio::test]
    async fn uma_copia_que_reprova_bloqueia_e_aparece_como_fonte() {
        let (d, reg) = revisar_gemeo(vec![
            Veredito::Aprova,
            Veredito::Aprova,
            Veredito::Aprova,
            reprova_com(achado_maior()),
        ])
        .await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        assert_eq!(reg.achados.len(), 1);
        assert!(
            reg.achados[0].fontes.iter().any(|f| f == "modelo-b#2"),
            "{:?}",
            reg.achados[0].fontes
        );
    }

    #[tokio::test]
    async fn duas_copias_com_o_mesmo_achado_viram_um_so_com_duas_fontes() {
        let (_, reg) = revisar_gemeo(vec![
            Veredito::Aprova,
            Veredito::Aprova,
            reprova_com(achado_maior()),
            reprova_com(achado_maior()),
        ])
        .await;
        assert_eq!(reg.achados.len(), 1);
        assert_eq!(reg.achados[0].fontes.len(), 2);
    }

    #[test]
    fn copia_pulada_nao_deixa_a_outra_aprovar() {
        let aprova = Parecer {
            papel: Papel::Auditor,
            modelo: "modelo-b".into(),
            veredito: Veredito::Aprova,
            resolvidos: vec![],
            descartados: vec![],
        };
        let p = juntar_copias(
            Papel::Auditor,
            "modelo-b".into(),
            vec![
                pulado(Papel::Auditor, "modelo-b".into(), MotivoPulo::SemRevisor),
                aprova,
            ],
        );
        assert!(matches!(p.veredito, Veredito::Pulado { .. }));
        assert!(matches!(
            juntar_copias(Papel::Autor, "x".into(), vec![]).veredito,
            Veredito::Pulado { .. }
        ));
    }

    /// Duas cópias de cada papel sobre o RevisorFalso.
    struct Dobro(RevisorFalso);

    #[async_trait::async_trait]
    impl Revisor for Dobro {
        fn modelo(&self, papel: Papel) -> String {
            self.0.modelo(papel)
        }
        fn custo_estimado(&self, papel: Papel) -> f64 {
            self.0.custo_estimado(papel)
        }
        fn copias(&self) -> u8 {
            2
        }
        async fn parecer(&self, papel: Papel, pedido: &PedidoRevisao) -> (Parecer, f64) {
            self.0.parecer(papel, pedido).await
        }
    }

    #[tokio::test]
    async fn orcamento_que_nao_cobre_as_duas_copias_nao_chama_nenhuma() {
        let dobro = Dobro(RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.6,
            0.6,
            Veredito::Aprova,
            Veredito::Aprova,
        ));
        let mut estado = estado_vazio();
        let (d, reg) = revisar(Some(&dobro), &pedido_teste(), &mut estado, 1.0, "d", "t").await;
        assert!(matches!(d, DecisaoRevisao::Bloqueado { .. }));
        assert_eq!(dobro.0.total_chamadas(), 0);
        assert!(matches!(reg.autor.veredito, Veredito::Pulado { .. }));
    }
}
