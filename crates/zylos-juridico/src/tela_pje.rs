//! F86.6: a tela "Juntar documentos" do PJe, lida pela extensão, contra a pasta conferida. Diz os
//! próximos passos do preenchimento, ou para. Nunca propõe remover, marcar caixa nem assinar: só
//! informa qual é o botão de assinar quando a tela está igual à pasta.

use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use zylos_extensao_nucleo::acao::{
    Arquivo as ArquivoDoPasso, Controle, Desfecho, Passo, Tela, TipoControle,
};

use crate::normas::sem_acento;
use crate::pasta_protocolo::Protocolo;
use crate::roteiro_pje::descricao_parte;

/// Um arquivo que sobe ao PJe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub tipo: String,
    pub descricao: String,
    pub nome: String,
    pub sha256: String,
}

/// O que vai ao PJe, na ordem: a primeira parte da petição e depois todo o resto, como anexo.
pub fn itens(p: &Protocolo) -> Vec<Item> {
    let arquivos = p.peticao().into_iter().chain(p.anexos());
    arquivos
        .flat_map(|a| {
            let total = a.partes.len();
            a.partes.iter().enumerate().map(move |(i, parte)| Item {
                tipo: a.tipo_documento.trim().to_string(),
                descricao: descricao_parte(a.descricao.trim(), i, total),
                nome: parte.nome.clone(),
                sha256: parte.sha256.clone(),
            })
        })
        .collect()
}

/// Um passo da volta anterior e no que ele deu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Feito {
    pub passo: Passo,
    pub desfecho: Desfecho,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proximo {
    Fazer(Vec<Passo>),
    /// Tela igual à pasta. `assinar` é o selo do botão.
    Pronta {
        assinar: String,
        avisos: Vec<String>,
    },
    /// `ja` e `falta` são nomes de arquivos; vazios quando a página nem é deste processo.
    Parar {
        motivo: String,
        ja: Vec<String>,
        falta: Vec<String>,
    },
}

/// `rota` dá o endereço de onde a extensão baixa a parte com aquele nome.
pub fn proximo(
    p: &Protocolo,
    tela: &Tela,
    feitos: &[Feito],
    rota: &dyn Fn(&str) -> String,
) -> Proximo {
    let itens = itens(p);
    decidir(p, &itens, tela, feitos, rota).unwrap_or_else(|motivo| {
        let deste_processo = tela.texto.contains(&p.dados.numero);
        let (mut ja, mut falta) = (vec![], vec![]);
        for (i, item) in itens.into_iter().enumerate().filter(|_| deste_processo) {
            let lista = if aceito(&item.nome, i == 0, tela) {
                &mut ja
            } else {
                &mut falta
            };
            lista.push(item.nome);
        }
        Proximo::Parar { motivo, ja, falta }
    })
}

/// O nome no texto não basta: o recado de recusa do PJe também traz o nome do arquivo.
fn aceito(nome: &str, peticao: bool, tela: &Tela) -> bool {
    if peticao {
        let pede = |c: &Controle| rotulo_limpo(&c.rotulo) == "arquivo da peticao";
        return !tela.controles.iter().any(pede) && tela.texto.contains(nome);
    }
    tela.controles
        .iter()
        .any(|c| nome_do_anexo(&c.grupo) == Some(nome))
}

fn decidir(
    p: &Protocolo,
    itens: &[Item],
    tela: &Tela,
    feitos: &[Feito],
    rota: &dyn Fn(&str) -> String,
) -> Result<Proximo, String> {
    let incerto = |f: &Feito| matches!(f.desfecho, Desfecho::Incerto { .. });
    if feitos.iter().any(incerto) {
        return Err("não deu para saber se o último passo entrou; olhe a tela do PJe".into());
    }
    let Some((peticao, anexos)) = itens.split_first() else {
        return Err("a pasta não tem petição".into());
    };
    conferir_processo(&p.dados.numero, &tela.texto)?;
    let folha = Folha::reconhecer(tela)?;
    conferir_arquivos(&folha, peticao, anexos, &tela.texto)?;

    let passos = passos_que_faltam(&folha, peticao, anexos, rota)?;
    if let Some(motivo) = feitos.iter().find_map(|f| nao_entrou(f, &passos)) {
        return Err(motivo);
    }
    if !passos.is_empty() {
        return Ok(Proximo::Fazer(passos));
    }
    if folha.assinar.travado {
        return Err("o PJe ainda pede algo antes de assinar; olhe o que falta na tela".into());
    }
    Ok(Proximo::Pronta {
        assinar: folha.assinar.selo.clone(),
        avisos: folha.avisos(),
    })
}

struct Linha<'a> {
    nome: &'a str,
    tipo: &'a Controle,
    descricao: &'a Controle,
}

/// Os controles da tela de juntar documentos, cada um no seu lugar.
struct Folha<'a> {
    tipo: &'a Controle,
    descricao: &'a Controle,
    /// Some da tela quando o PJe aceita a petição.
    campo_da_peticao: Option<&'a Controle>,
    adicionar: Option<&'a Controle>,
    anexos: Vec<Linha<'a>>,
    assinar: &'a Controle,
    responder: Option<&'a Controle>,
    sigilosos: Vec<&'a Controle>,
}

const CONHECIDOS: &[(TipoControle, &str)] = &[
    (TipoControle::Lista, "tipo de documento"),
    (TipoControle::Texto, "descricao"),
    (TipoControle::Texto, "numero"),
    (TipoControle::Caixa, "sigiloso"),
    (TipoControle::Caixa, "responder expediente"),
    (TipoControle::Opcao, "arquivo pdf"),
    (TipoControle::Opcao, "editor de texto"),
    (TipoControle::Arquivo, "arquivo da peticao"),
    (TipoControle::Arquivo, "adicionar"),
    (TipoControle::Botao, "remover"),
    (TipoControle::Botao, "assinar documento(s)"),
];

impl<'a> Folha<'a> {
    fn reconhecer(tela: &'a Tela) -> Result<Self, String> {
        let estranho = tela.controles.iter().find(|c| {
            let rotulo = rotulo_limpo(&c.rotulo);
            !CONHECIDOS.contains(&(c.tipo, rotulo.as_str()))
        });
        if let Some(c) = estranho {
            return Err(desconhecida(&format!("\"{}\"", c.rotulo.trim())));
        }
        if tela.cortada || tela.retirados > 0 {
            return Err(desconhecida("controles que não consegui ler"));
        }
        let todos = |tipo, rotulo: &'static str| {
            let e_ele = move |c: &&Controle| c.tipo == tipo && rotulo_limpo(&c.rotulo) == rotulo;
            tela.controles.iter().filter(e_ele)
        };
        let da_peticao = |tipo, rotulo| {
            let fora = todos(tipo, rotulo).filter(|c| nome_do_anexo(&c.grupo).is_none());
            um_so(fora, rotulo)
        };
        let anexos = todos(TipoControle::Lista, "tipo de documento").filter_map(|tipo| {
            let nome = nome_do_anexo(&tipo.grupo)?;
            let mesma = |c: &&Controle| nome_do_anexo(&c.grupo) == Some(nome);
            let descricao = todos(TipoControle::Texto, "descricao").filter(mesma);
            Some(um_so(descricao, nome).map(|descricao| Linha {
                nome,
                tipo,
                descricao,
            }))
        });
        Ok(Folha {
            tipo: da_peticao(TipoControle::Lista, "tipo de documento")?,
            descricao: da_peticao(TipoControle::Texto, "descricao")?,
            campo_da_peticao: todos(TipoControle::Arquivo, "arquivo da peticao").next(),
            adicionar: todos(TipoControle::Arquivo, "adicionar").next(),
            anexos: anexos.collect::<Result<_, _>>()?,
            assinar: um_so(
                todos(TipoControle::Botao, "assinar documento(s)"),
                "assinar",
            )?,
            responder: todos(TipoControle::Caixa, "responder expediente").next(),
            sigilosos: todos(TipoControle::Caixa, "sigiloso").collect(),
        })
    }

    fn avisos(&self) -> Vec<String> {
        let resposta = self.responder.map(|c| {
            if c.marcado {
                "Vai como resposta a uma intimação e pode encerrar o prazo aberto".to_string()
            } else {
                "Há uma intimação aberta e esta petição não vai como resposta".to_string()
            }
        });
        let sigilosos = self.sigilosos.iter().filter(|c| c.marcado).map(|c| {
            let nome = nome_do_anexo(&c.grupo).unwrap_or("a petição");
            format!("Marcado como sigiloso: {nome}")
        });
        resposta.into_iter().chain(sigilosos).collect()
    }
}

fn desconhecida(achado: &str) -> String {
    format!("esta não é a tela de juntar documentos que o zylos conhece: há {achado}")
}

fn um_so<'a>(
    mut achados: impl Iterator<Item = &'a Controle>,
    rotulo: &str,
) -> Result<&'a Controle, String> {
    match (achados.next(), achados.next()) {
        (Some(c), None) => Ok(c),
        (None, _) => Err(desconhecida(&format!("falta de \"{rotulo}\""))),
        _ => Err(desconhecida(&format!("mais de um \"{rotulo}\""))),
    }
}

fn rotulo_limpo(rotulo: &str) -> String {
    let rotulo = sem_acento(rotulo).replace("(opcional)", "");
    rotulo.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Cada anexo aceito fica num grupo com o nome do arquivo, e um "✓" quando completo.
fn nome_do_anexo(grupo: &str) -> Option<&str> {
    let nome = grupo.trim().trim_end_matches('✓').trim();
    let (_, extensao) = nome.rsplit_once('.')?;
    let extensao = extensao.to_ascii_lowercase();
    matches!(extensao.as_str(), "pdf" | "mp3" | "mp4" | "ogg").then_some(nome)
}

fn conferir_processo(numero: &str, texto: &str) -> Result<(), String> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\d{7}-\d{2}\.\d{4}\.\d\.\d{2}\.\d{4}").ok());
    let Some(re) = re else {
        return Err("não consegui procurar o número do processo na tela".into());
    };
    if let Some(outro) = re.find_iter(texto).find(|m| m.as_str() != numero) {
        let outro = outro.as_str();
        return Err(format!("a tela mostra outro processo: {outro}"));
    }
    if !texto.contains(numero) {
        return Err(format!(
            "esta página não mostra o processo {numero}; entre no PJe e abra a tela de juntar \
             documentos dele"
        ));
    }
    Ok(())
}

/// O que já está na tela tem de ser o começo da pasta, na mesma ordem.
fn conferir_arquivos(
    folha: &Folha,
    peticao: &Item,
    anexos: &[Item],
    texto: &str,
) -> Result<(), String> {
    if folha.campo_da_peticao.is_none() && !texto.contains(&peticao.nome) {
        return Err("há outro arquivo no lugar da petição; remova na tela do PJe".into());
    }
    for (i, linha) in folha.anexos.iter().enumerate() {
        if anexos.get(i).is_none_or(|a| a.nome != linha.nome) {
            let nome = linha.nome;
            return Err(format!(
                "o anexo {nome} não é da pasta ou está fora de ordem; remova na tela do PJe"
            ));
        }
    }
    Ok(())
}

/// Anexar é sempre o último passo da volta: depois dele o PJe redesenha a tela.
fn passos_que_faltam(
    folha: &Folha,
    peticao: &Item,
    anexos: &[Item],
    rota: &dyn Fn(&str) -> String,
) -> Result<Vec<Passo>, String> {
    let mut passos = preencher(folha.tipo, folha.descricao, peticao)?;
    if let Some(campo) = folha.campo_da_peticao {
        passos.push(anexar(campo, std::slice::from_ref(peticao), rota));
        return Ok(passos);
    }
    let faltam = &anexos[folha.anexos.len()..];
    if faltam.is_empty() {
        for (linha, item) in folha.anexos.iter().zip(anexos) {
            passos.extend(preencher(linha.tipo, linha.descricao, item)?);
        }
        return Ok(passos);
    }
    let Some(adicionar) = folha.adicionar else {
        return Err(desconhecida("falta de \"Adicionar\""));
    };
    passos.push(anexar(adicionar, faltam, rota));
    Ok(passos)
}

fn preencher(tipo: &Controle, descricao: &Controle, item: &Item) -> Result<Vec<Passo>, String> {
    let mut passos = Vec::new();
    if tipo.valor.trim() != item.tipo {
        if !tipo.opcoes.iter().any(|o| o.trim() == item.tipo) {
            return Err(format!(
                "o PJe não oferece o tipo \"{}\" para {}",
                item.tipo, item.nome
            ));
        }
        passos.push(Passo::Escolher {
            selo: tipo.selo.clone(),
            valor: item.tipo.clone(),
        });
    }
    if descricao.valor.trim() != item.descricao {
        passos.push(Passo::Preencher {
            selo: descricao.selo.clone(),
            valor: item.descricao.clone(),
        });
    }
    Ok(passos)
}

fn anexar(campo: &Controle, itens: &[Item], rota: &dyn Fn(&str) -> String) -> Passo {
    let arquivos = itens.iter().map(|i| ArquivoDoPasso {
        nome: i.nome.clone(),
        tipo: tipo_do_arquivo(&i.nome).to_string(),
        sha256: i.sha256.clone(),
        rota: rota(&i.nome),
    });
    Passo::Anexar {
        selo: campo.selo.clone(),
        arquivos: arquivos.collect(),
    }
}

/// O tipo de mídia de uma parte pronta, pela extensão do nome.
pub fn tipo_do_arquivo(nome: &str) -> &'static str {
    match nome.rsplit('.').next() {
        Some("pdf") => "application/pdf",
        Some("mp3") => "audio/mpeg",
        Some("ogg") => "audio/ogg",
        Some("mp4") => "video/mp4",
        _ => "application/octet-stream",
    }
}

/// O que o PJe não aceitou na volta anterior: o passo, ou algum dos arquivos dele, ainda falta.
fn nao_entrou(feito: &Feito, faltam: &[Passo]) -> Option<String> {
    let o_que = match &feito.passo {
        Passo::Anexar { arquivos, .. } => {
            let ainda = |a: &&ArquivoDoPasso| faltam.iter().any(|p| anexa(p, &a.nome));
            let recusados = arquivos.iter().filter(ainda);
            let nomes: Vec<&str> = recusados.map(|a| a.nome.as_str()).collect();
            if nomes.is_empty() {
                return None;
            }
            format!("não aceitou {}", nomes.join(", "))
        }
        passo if !faltam.contains(passo) => return None,
        Passo::Escolher { valor, .. } => format!("não ficou com o tipo \"{valor}\""),
        Passo::Preencher { valor, .. } => format!("não ficou com a descrição \"{valor}\""),
        _ => "não aceitou o último passo".to_string(),
    };
    Some(match &feito.desfecho {
        Desfecho::NaoFeito { motivo } => format!("o PJe {o_que}: {motivo}"),
        _ => format!("o PJe {o_que}"),
    })
}

fn anexa(passo: &Passo, nome: &str) -> bool {
    matches!(passo, Passo::Anexar { arquivos, .. } if arquivos.iter().any(|a| a.nome == nome))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::pasta_protocolo::{Arquivo, Dados, Especie, Papel, Parte, Situacao};

    const NUMERO: &str = "0001234-09.2024.8.08.0024";

    fn arquivo(papel: Papel, tipo: &str, partes: &[&str]) -> Arquivo {
        let parte = |nome: &&str| Parte {
            nome: nome.to_string(),
            sha256: format!("sha de {nome}"),
            bytes: 1,
            paginas: None,
        };
        Arquivo {
            id: 1,
            papel,
            especie: Especie::Pdf,
            tipo_documento: tipo.into(),
            descricao: format!("Doc {tipo}"),
            nome_original: String::new(),
            sha256: String::new(),
            bytes: 1,
            extensao: "pdf".into(),
            texto: vec![],
            partes: partes.iter().map(parte).collect(),
            avisos: vec![],
        }
    }

    /// Petição em duas partes e uma procuração.
    fn pasta() -> Protocolo {
        Protocolo {
            versao: 1,
            id: "p".into(),
            dados: Dados {
                numero: NUMERO.into(),
                grau: 1,
                representado: "Fulana".into(),
                partes: vec![],
                prazo: None,
                sem_prazo: true,
                procuracao_nos_autos: false,
                gratuidade: false,
            },
            arquivos: vec![
                arquivo(Papel::Peticao, "Réplica", &["01_a.pdf", "02_b.pdf"]),
                arquivo(Papel::Anexo, "Procuração", &["03_c.pdf"]),
            ],
            conferido: None,
            situacao: Situacao::Conferido,
            recibo: None,
            historico: vec![],
        }
    }

    fn controle(tipo: TipoControle, rotulo: &str, grupo: &str, valor: &str) -> Controle {
        Controle {
            selo: format!("{rotulo}|{grupo}"),
            tipo,
            rotulo: rotulo.into(),
            nome: String::new(),
            grupo: grupo.into(),
            valor: valor.into(),
            opcoes: vec!["Selecione".into(), "Réplica".into(), "Procuração".into()],
            marcado: false,
            destino: String::new(),
            maximo: None,
            travado: false,
            pede_sim: None,
        }
    }

    /// A tela com a petição (se aceita) e os anexos dados por nome, tipo e descrição.
    fn tela(peticao: Option<&str>, anexos: &[[&str; 3]]) -> Tela {
        use TipoControle::{Arquivo as Campo, Botao, Caixa, Lista, Texto};
        let (tipo, descricao) = match peticao {
            Some(_) => ("Réplica", "Doc Réplica (parte 1 de 2)"),
            None => ("Selecione", ""),
        };
        let mut controles = vec![
            controle(Lista, "Tipo de documento", "Juntar documentos", tipo),
            controle(Texto, "Descrição", "Juntar documentos", descricao),
            controle(Texto, "Número (opcional)", "", ""),
            controle(Caixa, "Sigiloso", "", ""),
        ];
        let mut texto = format!("Número do processo: {NUMERO}");
        match peticao {
            None => controles.push(controle(Campo, "Arquivo da petição", "", "")),
            Some(nome) => {
                texto += &format!(" Petição: {nome}");
                controles.push(controle(Botao, "Remover", "", ""));
                controles.push(controle(Campo, "Adicionar", "Anexos", ""));
            }
        }
        for [nome, tipo, descricao] in anexos {
            texto += &format!(" {nome}");
            controles.push(controle(Lista, "Tipo de documento", nome, tipo));
            controles.push(controle(Texto, "Descrição", nome, descricao));
            controles.push(controle(Botao, "Remover", nome, ""));
        }
        controles.push(controle(Botao, "Assinar documento(s)", "", ""));
        Tela {
            url: String::new(),
            titulo: String::new(),
            impressao: String::new(),
            marca: String::new(),
            controles,
            texto,
            retirados: 0,
            cortada: false,
        }
    }

    fn completa() -> Tela {
        let b = ["02_b.pdf ✓", "Réplica", "Doc Réplica (parte 2 de 2)"];
        let c = ["03_c.pdf ✓", "Procuração", "Doc Procuração"];
        tela(Some("01_a.pdf"), &[b, c])
    }

    fn ver(tela: &Tela, feitos: &[Feito]) -> Proximo {
        proximo(&pasta(), tela, feitos, &|nome| format!("/{nome}"))
    }

    /// Cada passo como "selo=valor" ou "selo=arquivos".
    fn passos(proximo: Proximo) -> Vec<String> {
        let Proximo::Fazer(passos) = proximo else {
            panic!("era para fazer: {proximo:?}");
        };
        let um = |p: &Passo| match p {
            Passo::Escolher { selo, valor } | Passo::Preencher { selo, valor } => {
                format!("{selo}={valor}")
            }
            Passo::Anexar { selo, arquivos } => {
                let nomes: Vec<&str> = arquivos.iter().map(|a| a.rota.as_str()).collect();
                format!("{selo}={}", nomes.join(","))
            }
            outro => panic!("passo que não podia existir: {outro:?}"),
        };
        passos.iter().map(um).collect()
    }

    fn motivo(proximo: Proximo) -> String {
        match proximo {
            Proximo::Parar { motivo, .. } => motivo,
            outro => panic!("era para parar: {outro:?}"),
        }
    }

    #[test]
    fn do_vazio_ate_pronta() {
        assert_eq!(
            passos(ver(&tela(None, &[]), &[])),
            [
                "Tipo de documento|Juntar documentos=Réplica",
                "Descrição|Juntar documentos=Doc Réplica (parte 1 de 2)",
                "Arquivo da petição|=/01_a.pdf",
            ]
        );
        assert_eq!(
            passos(ver(&tela(Some("01_a.pdf"), &[]), &[])),
            ["Adicionar|Anexos=/02_b.pdf,/03_c.pdf"]
        );
        let sem_dados = [
            ["02_b.pdf", "Selecione", ""],
            ["03_c.pdf", "Procuração", ""],
        ];
        assert_eq!(
            passos(ver(&tela(Some("01_a.pdf"), &sem_dados), &[])),
            [
                "Tipo de documento|02_b.pdf=Réplica",
                "Descrição|02_b.pdf=Doc Réplica (parte 2 de 2)",
                "Descrição|03_c.pdf=Doc Procuração",
            ]
        );
        let pronta = Proximo::Pronta {
            assinar: "Assinar documento(s)|".into(),
            avisos: vec![],
        };
        assert_eq!(ver(&completa(), &[]), pronta);
    }

    #[test]
    fn para_quando_a_tela_nao_e_a_esperada() {
        type Caso = (fn(&mut Tela), &'static str);
        let casos: [Caso; 9] = [
            (
                |t| t.texto = t.texto.replace("0001234", "0009999"),
                "outro processo",
            ),
            (|t| t.texto = "01_a.pdf".into(), "não mostra o processo"),
            (
                |t| t.texto = t.texto.replace("01_a", "x"),
                "no lugar da petição",
            ),
            (|t| t.controles[0].rotulo = "Classe".into(), "\"Classe\""),
            (
                |t| t.controles.push(t.controles[1].clone()),
                "mais de um \"descricao\"",
            ),
            (
                |t| t.controles.push(t.controles[t.controles.len() - 1].clone()),
                "mais de um \"assinar\"",
            ),
            (
                |t| t.controles.retain(|c| !c.grupo.starts_with("02")),
                "03_c.pdf não é da pasta",
            ),
            (|t| t.retirados = 1, "não consegui ler"),
            (
                |t| t.controles.last_mut().unwrap().travado = true,
                "ainda pede algo",
            ),
        ];
        for (mudar, esperado) in casos {
            let mut t = completa();
            mudar(&mut t);
            let motivo = motivo(ver(&t, &[]));
            assert!(motivo.contains(esperado), "{motivo}");
        }
    }

    #[test]
    fn para_com_tipo_que_o_pje_nao_oferece() {
        let mut t = tela(None, &[]);
        t.controles[0].opcoes.retain(|o| o != "Réplica");
        assert!(motivo(ver(&t, &[])).contains("não oferece o tipo \"Réplica\""));
    }

    #[test]
    fn passo_que_nao_pegou_nao_se_repete() {
        let t = tela(Some("01_a.pdf"), &[]);
        let Proximo::Fazer(passos) = ver(&t, &[]) else {
            panic!("era para anexar");
        };
        let feito = |desfecho| Feito {
            passo: passos[0].clone(),
            desfecho,
        };
        let lido = String::new();
        let parou = ver(&t, &[feito(Desfecho::Feito { lido })]);
        let esperado = Proximo::Parar {
            motivo: "o PJe não aceitou 02_b.pdf, 03_c.pdf".into(),
            ja: vec!["01_a.pdf".into()],
            falta: vec!["02_b.pdf".into(), "03_c.pdf".into()],
        };
        assert_eq!(parou, esperado);
        let grande = Desfecho::NaoFeito {
            motivo: "grande demais".into(),
        };
        // O primeiro entrou e o segundo não: a volta nova pediria só o segundo, mas já parou.
        let mut so_um = tela(Some("01_a.pdf"), &[["02_b.pdf", "Selecione", ""]]);
        let lido = String::new();
        so_um.texto.push_str(" 03_c.pdf recusado");
        let esperado = Proximo::Parar {
            motivo: "o PJe não aceitou 03_c.pdf".into(),
            ja: vec!["01_a.pdf".into(), "02_b.pdf".into()],
            falta: vec!["03_c.pdf".into()],
        };
        assert_eq!(ver(&so_um, &[feito(Desfecho::Feito { lido })]), esperado);
        assert!(motivo(ver(&t, &[feito(grande)])).ends_with("03_c.pdf: grande demais"));
        let incerto = Desfecho::Incerto {
            motivo: String::new(),
        };
        assert!(motivo(ver(&completa(), &[feito(incerto)])).contains("não deu para saber"));
    }

    #[test]
    fn avisa_da_intimacao_e_do_sigilo() {
        let mut t = completa();
        t.controles[3].marcado = true;
        let mut responder = controle(TipoControle::Caixa, "Responder expediente", "", "");
        responder.marcado = true;
        t.controles.push(responder);
        let Proximo::Pronta { avisos, .. } = ver(&t, &[]) else {
            panic!("era para estar pronta");
        };
        assert!(avisos[0].contains("resposta a uma intimação"));
        assert_eq!(avisos[1], "Marcado como sigiloso: a petição");
    }
}
