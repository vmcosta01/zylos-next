//! `juridico.honorarios`, `juridico.horas` e `juridico.fatura` (F85.9): o livro de honorários.
//!
//! Ler é livre, anotar hora é escrita comum, e tudo que mexe em contrato, fatura ou pagamento pede
//! aprovação. O nome do cliente e o número do processo não vão para o modelo.

use async_trait::async_trait;
use chrono::NaiveDate;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::honorarios::{
    contas, ErroHonorarios, Fatura, Item, Livro, NovoContrato, Periodicidade, Situacao,
};

/// Uma ação já com o livro aberto: `(livro, quem, argumentos)`.
type Acao = fn(&mut Livro, &str, &Value) -> Result<String, ErroFerramenta>;

fn invalido(t: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(t.into())
}

fn erro(e: ErroHonorarios) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
}

fn texto<'a>(a: &'a Value, campo: &str) -> Result<&'a str, ErroFerramenta> {
    a[campo]
        .as_str()
        .ok_or_else(|| invalido(format!("falta o campo `{campo}` (texto)")))
}

fn inteiro(a: &Value, campo: &str) -> Result<i64, ErroFerramenta> {
    a[campo]
        .as_i64()
        .ok_or_else(|| invalido(format!("falta o campo `{campo}` (número inteiro)")))
}

fn dia(a: &Value, campo: &str) -> Result<NaiveDate, ErroFerramenta> {
    let t = texto(a, campo)?;
    t.parse()
        .map_err(|_| invalido(format!("`{campo}` precisa ser uma data AAAA-MM-DD: {t}")))
}

/// Campo de valor que pode faltar; presente e ilegível é erro.
fn opcional(
    a: &Value,
    campo: &str,
    ler: fn(&str) -> Result<i64, ErroHonorarios>,
) -> Result<Option<i64>, ErroFerramenta> {
    match &a[campo] {
        Value::Null => Ok(None),
        _ => ler(texto(a, campo)?).map(Some).map_err(erro),
    }
}

fn desconhecida(acao: &str) -> ErroFerramenta {
    invalido(format!("ação desconhecida: {acao}"))
}

fn hoje() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// Abre o livro do `tenant` dentro da `casa` do zylos. O comando do dono usa o mesmo.
pub fn livro(casa: &Path, tenant: &str) -> Result<Livro, ErroHonorarios> {
    let pasta = crate::pje::estado::nome_da_pasta(tenant);
    Livro::abrir(&casa.join("honorarios").join(pasta).join("honorarios.db"))
}

async fn rodar(
    casa: &Path,
    ctx: &Contexto,
    args: Value,
    acao: Acao,
) -> Result<Saida, ErroFerramenta> {
    let casa = casa.to_path_buf();
    let tenant = crate::pje::tenant(ctx);
    let quem = format!("bot {}", ctx.bot.as_deref().unwrap_or("sem nome"));
    tokio::task::spawn_blocking(move || {
        let mut livro = livro(&casa, &tenant).map_err(erro)?;
        acao(&mut livro, &quem, &args).map(Saida::texto)
    })
    .await
    .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
}

fn data(d: chrono::NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn situacao(s: Situacao) -> &'static str {
    match s {
        Situacao::EmAberto => "em aberto",
        Situacao::Parcial => "parcial",
        Situacao::Paga => "paga",
        Situacao::Vencida => "vencida",
        Situacao::Cancelada => "cancelada",
    }
}

fn texto_fatura(f: &Fatura) -> String {
    let mut s = format!(
        "fatura {}, {} (contrato {}), de {} a {}, vencimento {}\n",
        f.numero,
        f.titulo,
        f.contrato,
        data(f.de),
        data(f.ate),
        data(f.vencimento)
    );
    s.push_str(&texto_itens(&f.itens));
    s.push_str(&format!(
        "total: {}\npago: {}\nsituação: {}\n",
        contas::reais(f.total_centavos),
        contas::reais(f.pago_centavos),
        situacao(f.situacao)
    ));
    if let Some(nota) = &f.nota_fiscal {
        s.push_str(&format!("nota fiscal: {nota}\n"));
    }
    if let Some(motivo) = &f.motivo_cancelamento {
        s.push_str(&format!("motivo do cancelamento: {motivo}\n"));
    }
    s
}

fn texto_itens(itens: &[Item]) -> String {
    itens
        .iter()
        .map(|i| format!("  {}: {}\n", i.descricao, contas::reais(i.centavos)))
        .collect()
}

fn ou_vazio(t: String, vazio: &str) -> String {
    if t.is_empty() {
        vazio.to_string()
    } else {
        t
    }
}

fn consultar(livro: &mut Livro, _quem: &str, a: &Value) -> Result<String, ErroFerramenta> {
    match texto(a, "acao")? {
        "contratos" => {
            let mut t = String::new();
            for c in livro.contratos().map_err(erro)? {
                t.push_str(&format!("contrato {}: {}", c.id, c.dados.titulo));
                if let Some(d) = c.encerrado_em {
                    t.push_str(&format!(" (encerrado em {})", data(d)));
                }
                t.push('\n');
            }
            Ok(ou_vazio(t, "Nenhum contrato.\n")
                + "O nome do cliente só aparece no comando `zylos honorarios contratos`.")
        }
        "horas" => {
            let mut t = String::new();
            for h in livro.horas(inteiro(a, "contrato")?).map_err(erro)? {
                let cobrada = h.fatura.map(|n| format!(" (fatura {n})"));
                t.push_str(&format!(
                    "hora {}: {}, {}, {}{}\n",
                    h.id,
                    data(h.dia),
                    contas::horas(h.minutos),
                    h.descricao,
                    cobrada.unwrap_or_default()
                ));
            }
            Ok(ou_vazio(t, "Nenhuma hora anotada."))
        }
        "previa" => {
            let p = livro
                .previa(inteiro(a, "contrato")?, dia(a, "de")?, dia(a, "ate")?)
                .map_err(erro)?;
            if p.itens.is_empty() {
                return Ok("Nada a cobrar no período.".into());
            }
            Ok(format!(
                "prévia do contrato {}, de {} a {}\n{}total: {}\nimpressão: {}\n\
                 Para fechar, chame juridico.fatura com acao \"fechar\", o mesmo contrato, de e \
                 ate, o vencimento, este total e esta impressão.",
                p.contrato,
                data(p.de),
                data(p.ate),
                texto_itens(&p.itens),
                contas::reais(p.total_centavos),
                p.impressao().map_err(erro)?
            ))
        }
        "faturas" => {
            let faturas = livro.faturas(hoje()).map_err(erro)?;
            Ok(ou_vazio(
                faturas.iter().map(texto_fatura).collect(),
                "Nenhuma fatura.",
            ))
        }
        "fatura" => {
            let f = livro.fatura(inteiro(a, "numero")?, hoje()).map_err(erro)?;
            Ok(texto_fatura(&f))
        }
        "registro" => {
            let mut t = String::new();
            for r in livro.registro().map_err(erro)?.iter().rev().take(50) {
                t.push_str(&format!("{}, {}: {}, {}", r.quando, r.quem, r.acao, r.alvo));
                // O detalhe destes dois traz o nome do cliente.
                if !matches!(r.acao.as_str(), "contrato criado" | "fatura fechada") {
                    t.push_str(&format!(", {}", r.detalhe));
                }
                t.push('\n');
            }
            Ok(ou_vazio(t, "Registro vazio."))
        }
        outra => Err(desconhecida(outra)),
    }
}

fn mexer_nas_horas(livro: &mut Livro, quem: &str, a: &Value) -> Result<String, ErroFerramenta> {
    match texto(a, "acao")? {
        "anotar" => {
            let minutos = contas::ler_minutos(texto(a, "duracao")?).map_err(erro)?;
            let id = livro
                .anotar_horas(
                    quem,
                    inteiro(a, "contrato")?,
                    dia(a, "dia")?,
                    minutos,
                    texto(a, "descricao")?,
                    hoje(),
                )
                .map_err(erro)?;
            Ok(format!("hora {id} anotada: {}", contas::horas(minutos)))
        }
        "apagar" => {
            let id = inteiro(a, "hora")?;
            livro
                .apagar_horas(quem, id, texto(a, "motivo")?)
                .map_err(erro)?;
            Ok(format!("hora {id} apagada"))
        }
        outra => Err(desconhecida(outra)),
    }
}

fn mexer_na_fatura(livro: &mut Livro, quem: &str, a: &Value) -> Result<String, ErroFerramenta> {
    let motivo = || texto(a, "motivo");
    match texto(a, "acao")? {
        "contrato" => {
            let novo = NovoContrato {
                titulo: texto(a, "titulo")?.into(),
                cliente: texto(a, "cliente")?.into(),
                processo: None,
                fixo_centavos: opcional(a, "fixo", contas::ler_reais)?,
                fixo_periodicidade: match a["periodicidade"].as_str() {
                    None | Some("unico") => Periodicidade::Unico,
                    Some("mensal") => Periodicidade::Mensal,
                    Some(p) => return Err(invalido(format!("periodicidade desconhecida: {p}"))),
                },
                hora_centavos: opcional(a, "hora", contas::ler_reais)?,
                exito_centesimos: opcional(a, "exito", contas::ler_percentual)?,
                inicio: dia(a, "inicio")?,
            };
            let id = livro.criar_contrato(quem, &novo).map_err(erro)?;
            Ok(format!("contrato {id} criado"))
        }
        "encerrar_contrato" => {
            let id = inteiro(a, "contrato")?;
            livro
                .encerrar_contrato(quem, id, dia(a, "dia")?)
                .map_err(erro)?;
            Ok(format!("contrato {id} encerrado"))
        }
        "exito" => {
            let base = contas::ler_reais(texto(a, "resultado")?).map_err(erro)?;
            let id = livro
                .anotar_exito(
                    quem,
                    inteiro(a, "contrato")?,
                    dia(a, "dia")?,
                    base,
                    texto(a, "descricao")?,
                    hoje(),
                )
                .map_err(erro)?;
            Ok(format!("êxito {id} anotado"))
        }
        "apagar_exito" => {
            let id = inteiro(a, "exito_id")?;
            livro.apagar_exito(quem, id, motivo()?).map_err(erro)?;
            Ok(format!("êxito {id} apagado"))
        }
        "fechar" => {
            let (contrato, de, ate) = (inteiro(a, "contrato")?, dia(a, "de")?, dia(a, "ate")?);
            let total = contas::ler_reais(texto(a, "total")?).map_err(erro)?;
            // O total é o que a pessoa lê no pedido de aprovação: tem de ser o da prévia.
            let certo = livro
                .previa(contrato, de, ate)
                .map_err(erro)?
                .total_centavos;
            if certo != total {
                return Err(invalido(format!(
                    "o total pedido é {}, e o da prévia é {}",
                    contas::reais(total),
                    contas::reais(certo)
                )));
            }
            let (vencimento, impressao) = (dia(a, "vencimento")?, texto(a, "impressao")?);
            let numero = livro
                .fechar(quem, contrato, de, ate, vencimento, impressao)
                .map_err(erro)?;
            Ok(format!("fatura {numero} fechada: {}", contas::reais(total)))
        }
        "cancelar" => {
            let numero = inteiro(a, "numero")?;
            livro.cancelar(quem, numero, motivo()?).map_err(erro)?;
            Ok(format!("fatura {numero} cancelada"))
        }
        "pagar" => {
            let valor = contas::ler_reais(texto(a, "valor")?).map_err(erro)?;
            let id = livro
                .pagar(quem, inteiro(a, "numero")?, dia(a, "dia")?, valor)
                .map_err(erro)?;
            Ok(format!(
                "pagamento {id} registrado: {}",
                contas::reais(valor)
            ))
        }
        "estornar" => {
            let id = inteiro(a, "pagamento")?;
            livro.estornar(quem, id, motivo()?).map_err(erro)?;
            Ok(format!("pagamento {id} estornado"))
        }
        "nota" => {
            let numero = inteiro(a, "numero")?;
            livro
                .anotar_nota(quem, numero, texto(a, "nota")?)
                .map_err(erro)?;
            Ok(format!("nota anotada na fatura {numero}"))
        }
        outra => Err(desconhecida(outra)),
    }
}

/// `juridico.honorarios`.
pub struct Honorarios {
    casa: PathBuf,
}

impl Honorarios {
    /// `casa` é a pasta de dados do zylos.
    pub fn novo(casa: PathBuf) -> Self {
        Self { casa }
    }
}

#[async_trait]
impl Ferramenta for Honorarios {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
            Perfil::novo(
                "juridico.honorarios",
                "Consulta o livro de honorários: contratos, horas, prévia, faturas e registro.",
                json!({
                    "type": "object",
                    "properties": {
                        "acao": {"type": "string", "enum": ["contratos", "horas", "previa", "faturas", "fatura", "registro"]},
                        "contrato": {"type": "integer", "description": "id do contrato"},
                        "de": {"type": "string", "description": "data inicial AAAA-MM-DD"},
                        "ate": {"type": "string", "description": "data final AAAA-MM-DD"},
                        "numero": {"type": "integer", "description": "número da fatura"}
                    },
                    "required": ["acao"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_tempo_limite(Duration::from_secs(60))
        })
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        rodar(&self.casa, ctx, args, consultar).await
    }
}

/// `juridico.horas`.
pub struct Horas {
    casa: PathBuf,
}

impl Horas {
    /// `casa` é a pasta de dados do zylos.
    pub fn novo(casa: PathBuf) -> Self {
        Self { casa }
    }
}

#[async_trait]
impl Ferramenta for Horas {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
            Perfil::novo(
                "juridico.horas",
                "Anota ou apaga horas de um contrato.",
                json!({
                    "type": "object",
                    "properties": {
                        "acao": {"type": "string", "enum": ["anotar", "apagar"]},
                        "contrato": {"type": "integer", "description": "id do contrato"},
                        "dia": {"type": "string", "description": "data AAAA-MM-DD"},
                        "duracao": {"type": "string", "description": "duração, ex.: 1h30"},
                        "descricao": {"type": "string", "description": "o que foi feito"},
                        "hora": {"type": "integer", "description": "id da hora"},
                        "motivo": {"type": "string", "description": "motivo da remoção"}
                    },
                    "required": ["acao"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_tempo_limite(Duration::from_secs(60))
        })
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        rodar(&self.casa, ctx, args, mexer_nas_horas).await
    }
}

/// `juridico.fatura`.
pub struct FaturaDoBot {
    casa: PathBuf,
}

impl FaturaDoBot {
    /// `casa` é a pasta de dados do zylos.
    pub fn novo(casa: PathBuf) -> Self {
        Self { casa }
    }
}

#[async_trait]
impl Ferramenta for FaturaDoBot {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
            Perfil::novo(
                "juridico.fatura",
                "Cria contratos, fecha e cancela faturas, registra pagamentos e êxitos. Antes de fechar, consulte a prévia com juridico.honorarios. Não emite nota nem manda cobrança.",
                json!({
                    "type": "object",
                    "properties": {
                        "acao": {"type": "string", "enum": ["contrato", "encerrar_contrato", "exito", "apagar_exito", "fechar", "cancelar", "pagar", "estornar", "nota"]},
                        "titulo": {"type": "string", "description": "título do contrato"},
                        "cliente": {"type": "string", "description": "nome do cliente"},
                        "fixo": {"type": "string", "description": "valor fixo, ex.: R$ 450,00"},
                        "periodicidade": {"type": "string", "enum": ["unico", "mensal"]},
                        "hora": {"type": "string", "description": "valor da hora, ex.: R$ 450,00"},
                        "exito": {"type": "string", "description": "percentual de êxito, ex.: 20%"},
                        "inicio": {"type": "string", "description": "data de início AAAA-MM-DD"},
                        "contrato": {"type": "integer", "description": "id do contrato"},
                        "dia": {"type": "string", "description": "data AAAA-MM-DD"},
                        "resultado": {"type": "string", "description": "valor do resultado, ex.: R$ 10.000,00"},
                        "descricao": {"type": "string", "description": "descrição"},
                        "exito_id": {"type": "integer", "description": "id do êxito"},
                        "de": {"type": "string", "description": "data inicial AAAA-MM-DD"},
                        "ate": {"type": "string", "description": "data final AAAA-MM-DD"},
                        "vencimento": {"type": "string", "description": "data de vencimento AAAA-MM-DD"},
                        "total": {"type": "string", "description": "total da prévia, ex.: R$ 450,00"},
                        "impressao": {"type": "string", "description": "impressão da prévia"},
                        "numero": {"type": "integer", "description": "número da fatura"},
                        "motivo": {"type": "string", "description": "motivo"},
                        "valor": {"type": "string", "description": "valor do pagamento, ex.: R$ 450,00"},
                        "pagamento": {"type": "integer", "description": "id do pagamento"},
                        "nota": {"type": "string", "description": "número da nota fiscal"}
                    },
                    "required": ["acao"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_aprovacao_obrigatoria(true)
            .com_tempo_limite(Duration::from_secs(60))
        })
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        rodar(&self.casa, ctx, args, mexer_na_fatura).await
    }
}
