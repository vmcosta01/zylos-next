use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Vista {
    pub(crate) protocolo: Protocolo,
    pub(crate) achados: Vec<Achado>,
    pub(crate) roteiro: Vec<Passo>,
    pub(crate) conferencia_vale: bool,
    pub(crate) falta: Option<String>,
    pub(crate) pasta: String,
}

/// O que a entrega do recibo responde: a vista e, se o recibo não foi lido, por quê.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct RespostaRecibo {
    #[serde(flatten)]
    pub(crate) vista: Vista,
    pub(crate) problema: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Protocolo {
    pub(crate) id: String,
    pub(crate) dados: Dados,
    pub(crate) arquivos: Vec<Arquivo>,
    pub(crate) conferido: Option<Conferido>,
    pub(crate) situacao: Situacao,
    pub(crate) recibo: Option<Recibo>,
    pub(crate) historico: Vec<Evento>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub(crate) struct Dados {
    pub(crate) numero: String,
    pub(crate) grau: u8,
    pub(crate) representado: String,
    pub(crate) partes: Vec<String>,
    pub(crate) prazo: Option<String>,
    pub(crate) sem_prazo: bool,
    pub(crate) procuracao_nos_autos: bool,
    pub(crate) gratuidade: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Arquivo {
    pub(crate) id: u32,
    pub(crate) papel: Papel,
    pub(crate) tipo_documento: String,
    pub(crate) descricao: String,
    pub(crate) nome_original: String,
    pub(crate) bytes: u64,
    pub(crate) partes: Vec<Parte>,
    pub(crate) avisos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Parte {
    pub(crate) nome: String,
    pub(crate) bytes: u64,
    pub(crate) paginas: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Conferido {
    pub(crate) quem: String,
    pub(crate) quando: String,
    pub(crate) motivo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Recibo {
    pub(crate) confirmado_por: String,
    pub(crate) quando: String,
    pub(crate) lido: Option<ReciboLido>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct ReciboLido {
    pub(crate) numero: String,
    pub(crate) quando: String,
    pub(crate) identificador: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Evento {
    pub(crate) quando: String,
    pub(crate) quem: String,
    pub(crate) o_que: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Achado {
    pub(crate) gravidade: Gravidade,
    pub(crate) texto: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Passo {
    pub(crate) ordem: u32,
    pub(crate) campo: String,
    pub(crate) valor: String,
    pub(crate) copiar: bool,
    pub(crate) arquivo: Option<String>,
    pub(crate) nota: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct LimitesEmUso {
    pub(crate) limites: Limites,
    pub(crate) conferido_por: Option<String>,
    pub(crate) quando: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub(crate) struct Limites {
    pub(crate) peticao_pdf: Limite,
    pub(crate) anexo_pdf: Limite,
    pub(crate) audio: Limite,
    pub(crate) video: Limite,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub(crate) struct Limite {
    pub(crate) bytes: u64,
    pub(crate) fonte: String,
    pub(crate) data: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Papel {
    Peticao,
    Anexo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Situacao {
    Preparando,
    Conferido,
    NaoConfirmado,
    Protocolado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Gravidade {
    Impede,
    Atencao,
}

pub(crate) fn rotulo_situacao(situacao: Situacao) -> &'static str {
    match situacao {
        Situacao::Preparando => crate::t!("Preparando", "Preparing"),
        Situacao::Conferido => crate::t!("Conferido", "Checked"),
        Situacao::NaoConfirmado => crate::t!("Não confirmado", "Not confirmed"),
        Situacao::Protocolado => crate::t!("Protocolado", "Filed"),
    }
}

pub(crate) fn tamanho_legivel(bytes: u64) -> String {
    if bytes < 1_000 {
        return format!("{bytes} B");
    }
    if bytes < 1_000_000 {
        return format!("{:.1} KB", bytes as f64 / 1_000.0).replace('.', ",");
    }
    format!("{:.1} MB", bytes as f64 / 1_000_000.0).replace('.', ",")
}

pub(crate) fn ordem_apos_mover(ids: &[u32], indice: usize, subir: bool) -> Option<Vec<u32>> {
    if indice >= ids.len() {
        return None;
    }
    let destino = if subir {
        indice.checked_sub(1)?
    } else {
        if indice + 1 >= ids.len() {
            return None;
        }
        indice + 1
    };
    let mut nova = ids.to_vec();
    let item = nova.remove(indice);
    nova.insert(destino, item);
    Some(nova)
}

pub(crate) fn tem_impede(achados: &[Achado]) -> bool {
    achados.iter().any(|a| a.gravidade == Gravidade::Impede)
}

/// Data e hora como a pessoa lê. O gateway manda UTC com fuso; o recibo do PJe vem sem fuso,
/// já na hora do tribunal, e não muda. Texto que não é data volta como veio.
pub(crate) fn data_e_hora(texto: &str, deslocamento_min: i64) -> String {
    let instante = chrono::DateTime::parse_from_rfc3339(texto)
        .map(|t| t.naive_utc() + chrono::Duration::minutes(deslocamento_min))
        .or_else(|_| texto.parse::<chrono::NaiveDateTime>());
    match instante {
        Ok(t) => t.format("%d/%m/%Y %H:%M").to_string(),
        Err(_) => texto.to_string(),
    }
}

/// [`data_e_hora`] no fuso do navegador.
pub(crate) fn quando_aqui(texto: &str) -> String {
    let fuso = js_sys::Date::new(&texto.into()).get_timezone_offset();
    data_e_hora(texto, -(fuso as i64))
}

/// Quem fez, sem o nome do espaço na frente. No modo sem login, é a própria pessoa.
pub(crate) fn quem_fez(quem: &str) -> String {
    match quem.split_once(':') {
        Some(("local", "dono")) => crate::t!("você", "you").to_string(),
        Some((_, nome)) => nome.to_string(),
        None => quem.to_string(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn vista_exemplo() -> Vista {
        let json = r#"{
          "protocolo": {
            "id": "prot-2026-001",
            "dados": {
              "numero": "0001234-56.2026.8.08.0001",
              "grau": 1,
              "representado": "Maria das Dores",
              "partes": ["João Silva"],
              "prazo": "2026-07-15",
              "sem_prazo": false,
              "procuracao_nos_autos": true,
              "gratuidade": false
            },
            "arquivos": [
              {
                "id": 1,
                "papel": "peticao",
                "tipo_documento": "peticao_inicial",
                "descricao": "Petição inicial",
                "nome_original": "peticao.pdf",
                "bytes": 250000,
                "partes": [
                  {"nome": "peticao.pdf", "bytes": 250000, "paginas": [1, 3]}
                ],
                "avisos": []
              },
              {
                "id": 2,
                "papel": "anexo",
                "tipo_documento": "documento",
                "descricao": "Contrato",
                "nome_original": "contrato.pdf",
                "bytes": 1200000,
                "partes": [
                  {"nome": "contrato.pdf", "bytes": 1200000, "paginas": null}
                ],
                "avisos": ["Arquivo grande"]
              }
            ],
            "conferido": {"quem": "Ana", "quando": "2026-07-01T10:00:00", "motivo": null},
            "situacao": "conferido",
            "recibo": null,
            "historico": [
              {"quando": "2026-07-01T10:00:00", "quem": "Ana", "o_que": "Conferiu"}
            ]
          },
          "achados": [
            {"defeito": "tamanho", "gravidade": "atencao", "texto": "Anexo acima do limite"}
          ],
          "roteiro": [
            {"ordem": 1, "campo": "numero", "valor": "0001234-56.2026.8.08.0001", "copiar": true, "arquivo": null, "nota": null}
          ],
          "conferencia_vale": true,
          "falta": null,
          "pasta": "protocolos/prot-2026-001"
        }"#;
        serde_json::from_str(json).expect("JSON de exemplo deve desserializar")
    }

    #[test]
    fn le_json_completo() {
        let vista = vista_exemplo();
        assert_eq!(vista.protocolo.id, "prot-2026-001");
        assert_eq!(vista.protocolo.dados.numero, "0001234-56.2026.8.08.0001");
        assert_eq!(vista.protocolo.dados.prazo.as_deref(), Some("2026-07-15"));
        assert_eq!(vista.protocolo.arquivos.len(), 2);
        assert_eq!(vista.protocolo.arquivos[0].papel, Papel::Peticao);
        assert_eq!(vista.protocolo.arquivos[0].partes[0].paginas, Some((1, 3)));
        assert_eq!(vista.protocolo.arquivos[1].partes[0].paginas, None);
        assert_eq!(vista.protocolo.situacao, Situacao::Conferido);
        assert!(vista.protocolo.recibo.is_none());
        assert_eq!(vista.achados[0].gravidade, Gravidade::Atencao);
        assert_eq!(vista.roteiro[0].ordem, 1);
        assert!(vista.roteiro[0].copiar);
        assert!(vista.conferencia_vale);
        assert_eq!(vista.falta, None);
        assert_eq!(vista.pasta, "protocolos/prot-2026-001");
    }

    #[test]
    fn tamanhos() {
        assert_eq!(tamanho_legivel(500), "500 B");
        assert_eq!(tamanho_legivel(999), "999 B");
        assert_eq!(tamanho_legivel(1_000), "1,0 KB");
        assert_eq!(tamanho_legivel(250_000), "250,0 KB");
        assert_eq!(tamanho_legivel(1_000_000), "1,0 MB");
        assert_eq!(tamanho_legivel(1_234_567), "1,2 MB");
    }

    #[test]
    fn mover_no_meio() {
        let ids = vec![1, 2, 3];
        assert_eq!(ordem_apos_mover(&ids, 1, true), Some(vec![2, 1, 3]));
        assert_eq!(ordem_apos_mover(&ids, 1, false), Some(vec![1, 3, 2]));
    }

    #[test]
    fn mover_nas_pontas() {
        let ids = vec![1, 2, 3];
        assert_eq!(ordem_apos_mover(&ids, 0, true), None);
        assert_eq!(ordem_apos_mover(&ids, 2, false), None);
        assert_eq!(ordem_apos_mover(&ids, 0, false), Some(vec![2, 1, 3]));
        assert_eq!(ordem_apos_mover(&ids, 2, true), Some(vec![1, 3, 2]));
    }

    #[test]
    fn tem_impede_detecta() {
        let vista = vista_exemplo();
        assert!(!tem_impede(&vista.achados));
        let mut achados = vista.achados.clone();
        achados.push(Achado {
            gravidade: Gravidade::Impede,
            texto: "Prazo vencido".to_string(),
        });
        assert!(tem_impede(&achados));
    }

    #[test]
    fn limites_em_uso() {
        let json = r#"{
          "limites": {
            "peticao_pdf": {"bytes": 5000000, "fonte": "TJES", "data": "2026-01-01"},
            "anexo_pdf": {"bytes": 10000000, "fonte": "TJES", "data": "2026-01-01"},
            "audio": {"bytes": 20000000, "fonte": "TJES", "data": "2026-01-01"},
            "video": {"bytes": 50000000, "fonte": "TJES", "data": "2026-01-01"}
          },
          "conferido_por": "Ana",
          "quando": "2026-07-01T10:00:00"
        }"#;
        let uso: LimitesEmUso = serde_json::from_str(json).expect("limites devem desserializar");
        assert_eq!(uso.limites.peticao_pdf.bytes, 5_000_000);
        assert_eq!(uso.conferido_por.as_deref(), Some("Ana"));
        let texto = serde_json::to_string(&uso.limites).expect("limites devem serializar");
        assert!(texto.contains("peticao_pdf"));
    }

    #[test]
    fn data_e_hora_no_fuso_da_pessoa() {
        assert_eq!(
            data_e_hora("2026-12-25T01:29:57.391486055+00:00", -180),
            "24/12/2026 22:29"
        );
        assert_eq!(data_e_hora("2026-12-25T09:30:00", -180), "25/12/2026 09:30");
        assert_eq!(data_e_hora("ontem", -180), "ontem");
    }
}
