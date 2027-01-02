//! As ferramentas que só fazem conta ou leem o acervo local (F82.7): conferir citações, estimar o
//! prazo de uma intimação, calcular prescrição e ler a ficha da peça. Só a comparação das
//! frases com os artigos (F107.3) usa um modelo, o de apoio do próprio bot.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use crate::calendario_tjes::salvo;
use crate::djen::pasta_padrao;
use crate::leis::Leis;
use async_trait::async_trait;
use chrono::NaiveDate;
use serde_json::{json, Value};
use zylos_ferramentas::busca_sentido::Gasto;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::calendario::Calendario;
use zylos_juridico::djen::prazo_do_teor;
use zylos_juridico::frase_fiel::{self, Classe, Conferido};
use zylos_juridico::prazo_teor::Origem;
use zylos_juridico::prescricao::{calcular, relatorio, Fatos};
use zylos_juridico::prescricao_regras::{regras, Prazo as PrazoRegra};
use zylos_juridico::relatorio_texto;
use zylos_juridico::verificar::verificar_na_data;

fn invalido(msg: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(msg.into())
}

fn data(a: &Value, campo: &str) -> Result<NaiveDate, ErroFerramenta> {
    let texto = a.as_str().unwrap_or_default();
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").map_err(|_| {
        invalido(format!(
            "data inválida em {campo}: \"{texto}\"; use AAAA-MM-DD"
        ))
    })
}

/// `juridico.citacoes`.
pub struct Citacoes(Arc<Leis>);
impl Citacoes {
    pub fn nova(leis: Arc<Leis>) -> Self {
        Self(leis)
    }
}

#[async_trait]
impl Ferramenta for Citacoes {
    fn perfil(&self) -> &Perfil {
        static PERFIL: OnceLock<Perfil> = OnceLock::new();
        PERFIL.get_or_init(|| {
Perfil::novo(
"juridico.citacoes",
"Confere citações de lei e súmula contra o acervo local e, quando o bot tem outro modelo para isso, se cada frase diz o que o artigo diz. Mande as frases inteiras, não só os artigos. Use SEMPRE antes de entregar texto com lei, artigo ou súmula. Nunca mantenha citação 🔴 e corrija a frase 🟠.",
json!({
"type": "object",
"properties": {
"texto": {"type": "string", "minLength": 1, "maxLength": 200000},
"ano_dos_fatos": {"type": "integer", "minimum": 1900, "maximum": 2100, "description": "ano em que os fatos aconteceram: acusa a lei que ainda não valia ou já não vale"}
},
"required": ["texto"],
"additionalProperties": false
}),
Efeito::Leitura,
).com_tempo_limite(Duration::from_secs(240))
})
    }
    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let texto = argumentos["texto"].as_str().unwrap_or_default().to_string();
        let ano = argumentos["ano_dos_fatos"]
            .as_i64()
            .and_then(|a| i32::try_from(a).ok());
        let acervo = self.0.obter().await.map_err(|e| {
            ErroFerramenta::falhou(format!("{e} As citações NÃO foram conferidas."))
        })?;
        let conferir = move || {
            let rel = verificar_na_data(&texto, &acervo, ano);
            let pedidos = frase_fiel::pedidos(&texto, &rel, &acervo);
            (rel, pedidos)
        };
        let (rel, pedidos) = tokio::task::spawn_blocking(conferir)
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("Falha ao conferir citações: {e}")))?;
        let frases = comparar_frases(pedidos, ctx).await;
        let a_conferir = rel.fora + rel.fora_da_vigencia + rel.nao_classificadas.len();
        let aviso = if rel.tem_inexistente() {
            "REPROVADO: há citação que não existe; corrija ou tire antes de entregar.\n\n"
        } else if frases.trocas > 0 {
            "ATENÇÃO: há frase que não diz o que o artigo diz; corrija antes de entregar.\n\n"
        } else if a_conferir > 0 {
            "ATENÇÃO: há citação a conferir na fonte.\n\n"
        } else {
            ""
        };
        // O relatório das citações acaba na linha que prova que a saída não foi cortada.
        let mut dados = json!({
            "inexistentes": rel.inexistentes,
            "a_conferir": a_conferir,
            "frases_trocadas": frases.trocas,
        });
        frases.gasto.nos_dados(&mut dados);
        let texto = format!("{aviso}{}{}", frases.texto, relatorio_texto(&rel));
        Ok(Saida::texto(texto).com_dados(dados))
    }
}

/// Frases comparadas numa chamada, no máximo.
const MAX_FRASES: usize = 30;

#[derive(Default)]
struct Frases {
    texto: String,
    trocas: usize,
    gasto: Gasto,
}

/// F107.3: outro modelo lê cada frase junto do artigo. Quem escreveu não confere a si mesmo.
async fn comparar_frases(mut pedidos: Vec<frase_fiel::Pedido>, ctx: &Contexto) -> Frases {
    if pedidos.is_empty() {
        return Frases::default();
    }
    let outro = ctx
        .apoio
        .as_ref()
        .filter(|a| Some(a.modelo()) != ctx.modelo.as_deref());
    let Some(modelo) = outro else {
        return Frases {
            texto:
                "As frases NÃO foram comparadas com o texto dos artigos: falta outro modelo para \
                    conferir. Em `[modelos] resumo` do bot, ponha um que não seja o que escreve.\n\n"
                    .into(),
            ..Default::default()
        };
    };
    let de_fora = pedidos.len().saturating_sub(MAX_FRASES);
    pedidos.truncate(MAX_FRASES);
    let perguntas: Vec<String> = pedidos.iter().map(frase_fiel::instrucao).collect();
    let (respostas, gasto) = modelo
        .perguntar(frase_fiel::SISTEMA, &perguntas, &ctx.cancelar)
        .await;
    let mut respostas = respostas.into_iter();
    let itens: Vec<_> = pedidos
        .into_iter()
        .map(|p| {
            let c = match respostas.next().flatten() {
                Some(r) => frase_fiel::conferir(&p, &r),
                None => Conferido::Recusado("o modelo não respondeu".into()),
            };
            (p, c)
        })
        .collect();
    let trocada = |c: &Conferido| matches!(c, Conferido::Aceito(p) if p.classe != Classe::Fiel);
    Frases {
        trocas: itens.iter().filter(|(_, c)| trocada(c)).count(),
        texto: format!("{}\n", frase_fiel::relatorio(&itens, de_fora)),
        gasto,
    }
}
/// `juridico.prazo`.
pub struct Prazo;
#[async_trait]
impl Ferramenta for Prazo {
    fn perfil(&self) -> &Perfil {
        static PERFIL: OnceLock<Perfil> = OnceLock::new();
        PERFIL.get_or_init(|| {
Perfil::novo(
"juridico.prazo",
"Estima o vencimento do prazo de uma intimação a partir do teor e da data em que ela foi disponibilizada no diário. Nunca calcule prazo de cabeça: use esta ferramenta.",
json!({
"type": "object",
"properties": {
"texto": {"type": "string", "description": "o teor da intimação"},
"tribunal": {"type": "string", "description": "a sigla, como TJES"},
"orgao": {"type": "string"},
"classe": {"type": "string"},
"disponibilizacao": {"type": "string", "description": "AAAA-MM-DD"},
"feriados": {"type": "array", "items": {"type": "string"}, "description": "feriados locais e suspensões, AAAA-MM-DD"}
},
"required": ["texto", "disponibilizacao"],
"additionalProperties": false
}),
Efeito::Leitura,
).com_tempo_limite(Duration::from_secs(10))
})
    }
    async fn executar(&self, argumentos: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let campo = |c: &str| argumentos[c].as_str().unwrap_or_default();
        let disponibilizacao = data(&argumentos["disponibilizacao"], "disponibilizacao")?;
        let feriados: Vec<NaiveDate> = argumentos["feriados"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| data(f, "feriados"))
            .collect::<Result<_, _>>()?;
        let origem = Origem {
            texto: campo("texto"),
            tribunal: campo("tribunal"),
            orgao: campo("orgao"),
            classe: campo("classe"),
        };
        let mut cal = Calendario::default().com_datas(feriados);
        if let Ok(pasta) = pasta_padrao() {
            cal = cal.com_tjes(salvo(&pasta));
        }
        let (linhas, peca) = prazo_do_teor(&origem, disponibilizacao, &cal);
        let peca = peca.unwrap_or("[VERIFICAR] o teor não nomeia a peça");
        Ok(Saida::texto(format!(
            "{linhas}- **Peça sugerida:** {peca}\n"
        )))
    }
}

/// `juridico.prescricao`.
pub struct Prescricao;
#[async_trait]
impl Ferramenta for Prescricao {
    fn perfil(&self) -> &Perfil {
        static PERFIL: OnceLock<Perfil> = OnceLock::new();
        PERFIL.get_or_init(|| {
Perfil::novo(
"juridico.prescricao",
"Calcula a prescrição. Chame primeiro com listar_regras para saber o id da regra; depois com os fatos.",
json!({
"type": "object",
"properties": {
"listar_regras": {"type": "boolean"},
"fatos": {"type": "object", "description": "regra (id), inicio, ciencia, ajuizamento (AAAA-MM-DD ou null), suspensoes [{causa, inicio, fim}], interrupcoes [{causa, data, propositura, ultimo_ato}]; propositura é o dia em que a ação foi proposta"}
},
"additionalProperties": false
}),
Efeito::Leitura,
).com_tempo_limite(Duration::from_secs(10))
})
    }
    async fn executar(&self, argumentos: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        if argumentos
            .get("listar_regras")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            let mut linhas = String::new();
            for r in regras() {
                let prazo = match r.prazo {
                    PrazoRegra::Anos(n) => format!("{n} ano(s)"),
                    PrazoRegra::Meses(n) => format!("{n} meses"),
                    PrazoRegra::Dias(n) => format!("{n} dia(s)"),
                };
                linhas.push_str(&format!(
                    "{} — {} — {} — {} — conta {}\n",
                    r.id, r.nome, prazo, r.artigo, r.conta_de
                ));
            }
            return Ok(Saida::texto(linhas));
        }
        let fatos_val = match argumentos.get("fatos") {
            Some(v) if v.is_object() => v.clone(),
            _ => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "Informe listar_regras ou o objeto fatos.".to_string(),
                ))
            }
        };
        let fatos: Fatos = serde_json::from_value(fatos_val)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("Fatos inválidos: {e}")))?;
        let resp = calcular(&fatos)
            .map_err(|e| ErroFerramenta::falhou(format!("Falha ao calcular prescrição: {e}")))?;
        Ok(Saida::texto(relatorio(&resp)))
    }
}

/// `juridico.ficha`.
pub struct Ficha(pub Arc<Leis>);
#[async_trait]
impl Ferramenta for Ficha {
    fn perfil(&self) -> &Perfil {
        static PERFIL: OnceLock<Perfil> = OnceLock::new();
        PERFIL.get_or_init(|| {
Perfil::novo(
"juridico.ficha",
"A ficha de um tipo de peça (contestação, apelação, agravo...): quando usar, o que ter em mãos, artigos, estrutura e conferência. Leia antes de redigir. Com 'peca', diz o que falta no texto pronto. Sem nada, lista as fichas.",
json!({
"type": "object",
"properties": {
"nome": {"type": "string"},
"peca": {"type": "string", "description": "o texto da peça pronta, com o nome dela no título"}
},
"additionalProperties": false
}),
Efeito::Leitura,
)
})
    }
    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        use zylos_juridico::fichas;
        let achada = match (a["nome"].as_str(), a["peca"].as_str()) {
            (Some(nome), _) => fichas::achar(nome),
            (None, Some(peca)) => fichas::da_peca(peca),
            (None, None) => None,
        };
        let Some(ficha) = achada else {
            let nomes: Vec<&str> = fichas::todas().iter().map(|f| f.titulo.as_str()).collect();
            let aviso = match (a["nome"].as_str(), a["peca"].as_str()) {
                (Some(nome), _) => format!("Não há ficha com o nome \"{nome}\". "),
                (None, Some(_)) => "Não reconheci o tipo da peça; NADA foi conferido. ".to_string(),
                (None, None) => String::new(),
            };
            return Ok(Saida::texto(format!(
                "{aviso}Fichas que existem:\n- {}",
                nomes.join("\n- ")
            )));
        };
        let Some(peca) = a["peca"].as_str() else {
            let artigos = ficha.artigos.join("\n");
            let lei = self.0.bloco(artigos).await.unwrap_or_default();
            return Ok(Saida::texto(format!("{}\n\n{lei}", ficha.texto())));
        };
        let faltam = ficha.faltam(peca);
        Ok(Saida::texto(if faltam.is_empty() {
            format!(
                "{}: nada falta entre os itens conferidos por palavra.",
                ficha.titulo
            )
        } else {
            format!(
                "{}: não achei no texto:\n- {}",
                ficha.titulo,
                faltam.join("\n- ")
            )
        }))
    }
}

/// `juridico.estrategia`.
pub struct Estrategia;
#[async_trait]
impl Ferramenta for Estrategia {
    fn perfil(&self) -> &Perfil {
        static PERFIL: OnceLock<Perfil> = OnceLock::new();
        PERFIL.get_or_init(|| {
            Perfil::novo(
                "juridico.estrategia",
                "A estratégia antes da peça. Chame com o caso para receber as regras e o formato; pense e chame de novo com a estratégia preenchida. Ela é conferida, e volta o que a peça deve seguir. Use antes de redigir quando há mais de um caminho possível.",
                json!({
                    "type": "object",
                    "properties": {
                        "caso": {"type": "string", "minLength": 1, "maxLength": 200000, "description": "o resumo do caso, com quem representamos"},
                        "estrategia": {"type": "object", "description": "o objeto pedido na primeira chamada"}
                    },
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
        })
    }
    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        use zylos_juridico::estrategia;
        if a["estrategia"].is_object() {
            let e = estrategia::ler(&a["estrategia"].to_string())
                .map_err(|p| invalido(format!("estratégia recusada: {p}")))?;
            return Ok(Saida::texto(estrategia::para_a_peca(&e)));
        }
        let caso = a["caso"]
            .as_str()
            .ok_or_else(|| invalido("diga o caso ou a estrategia"))?;
        Ok(Saida::texto(estrategia::pedido(caso)))
    }
}
