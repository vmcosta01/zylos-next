//! `juridico.conflito` (F99.5): antes de aceitar um cliente, procura o nome e o CPF ou CNPJ no que
//! o escritório já tem: processos lidos do PJe, publicações do Diário e contratos de honorários.
//! Só lê o que está nesta máquina, e só avisa.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::cnj;
use zylos_juridico::conflito::{
    alerta, citado, documento, lado, semelhanca, tem_documento, Lado, Papel, Semelhanca,
};

use crate::dia::{Config, Dia};
use crate::pje::{self, acervo, estado::Estado};

/// Mais que isto ninguém lê: o resto é contado.
const MAX_LINHAS: usize = 30;

#[derive(Debug, Clone, Deserialize)]
pub struct Pessoa {
    #[serde(default)]
    pub nome: Option<String>,
    #[serde(default)]
    pub documento: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achado {
    pub papel: Papel,
    pub lado: Lado,
    pub onde: String,
    /// Como foi reconhecida: o nome como está lá, ou o documento e a página.
    pub como: String,
    pub certo: bool,
}

/// O que foi olhado e o que ficou de fora: sem isto, "nada achado" engana.
#[derive(Debug, Default)]
pub struct Busca {
    pub achados: Vec<Achado>,
    pub processos: usize,
    pub sigilosos: usize,
    /// Conhecidos, mas sem as partes: nunca lidos no PJe, ou lidos sem elas.
    pub nao_lidos: usize,
    pub publicacoes: usize,
    pub contratos: usize,
    pub sem_oab: bool,
    /// Nome de uma palavra só não é procurado no texto das publicações: está em texto demais.
    pub nome_curto: bool,
    /// Veio um número que não é CPF nem CNPJ: a procura foi só pelo nome.
    pub documento_invalido: bool,
}

/// O que se procura de cada pessoa, já conferido.
struct Alvo {
    papel: Papel,
    nome: Option<String>,
    digitos: Option<String>,
    documento_invalido: bool,
}

fn alvo(papel: Papel, p: &Pessoa) -> Result<Alvo, String> {
    let limpo = |t: &Option<String>| {
        t.as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_string)
    };
    let escrito = limpo(&p.documento);
    let digitos = escrito.as_deref().and_then(documento);
    let documento_invalido = escrito.is_some() && digitos.is_none();
    let nome = limpo(&p.nome);
    if nome.is_none() && digitos.is_none() {
        if documento_invalido {
            return Err("CPF ou CNPJ inválido: confira os números".into());
        }
        return Err("diga o nome, o CPF ou o CNPJ".into());
    }
    Ok(Alvo {
        papel,
        nome,
        digitos,
        documento_invalido,
    })
}

pub fn procurar(
    casa: &Path,
    tenant: &str,
    config: Option<&Config>,
    novo: &Pessoa,
    contrarios: &[Pessoa],
) -> Result<Busca> {
    let mut alvos = vec![alvo(Papel::Novo, novo).map_err(anyhow::Error::msg)?];
    for c in contrarios {
        alvos.push(alvo(Papel::Adversario, c).map_err(anyhow::Error::msg)?);
    }
    let mut b = Busca {
        sem_oab: config.is_none(),
        nome_curto: alvos
            .iter()
            .any(|a| a.nome.as_deref().is_some_and(|n| !n.contains(' '))),
        documento_invalido: alvos.iter().any(|a| a.documento_invalido),
        ..Default::default()
    };
    let vistos = nos_processos(casa, tenant, config, &alvos, &mut b)?;
    nas_publicacoes(casa, tenant, &alvos, vistos, &mut b)?;
    let livro = crate::honorarios::livro(casa, tenant)?;
    for c in livro.contratos()? {
        b.contratos += 1;
        for a in &alvos {
            let achou = a
                .nome
                .as_deref()
                .and_then(|n| semelhanca(n, &c.dados.cliente));
            if let Some(s) = achou {
                b.achados.push(Achado {
                    papel: a.papel,
                    lado: Lado::Cliente,
                    onde: format!("contrato de honorários {}", c.id),
                    como: format!("nome \"{}\"", c.dados.cliente),
                    certo: s == Semelhanca::Igual,
                });
            }
        }
    }
    // O que pede atenção primeiro; depois, o nome igual antes do parecido.
    b.achados
        .sort_by_key(|a| (!alerta(a.papel, a.lado), !a.certo));
    Ok(b)
}

/// O que a leitura do PJe já respondeu; os processos vão com o número formatado.
#[derive(Default)]
struct Vistos {
    processos: HashSet<String>,
    /// Em segredo: nem a publicação deles é olhada.
    sigilosos: HashSet<String>,
    /// Alvo (a posição dele na lista) já achado no processo, com o lado.
    achados: HashSet<(usize, String)>,
}

fn nos_processos(
    casa: &Path,
    tenant: &str,
    config: Option<&Config>,
    alvos: &[Alvo],
    b: &mut Busca,
) -> Result<Vistos> {
    let estado = Estado::novo(casa, tenant);
    let oab = config.map(|c| (c.uf.as_str(), c.oab.as_str()));
    let mut vistos = Vistos::default();
    for n20 in estado.processos()? {
        let Some(numero) = cnj::ler(&n20) else {
            continue;
        };
        let Some(graus) = pje::guardados(casa, tenant, &numero)? else {
            b.sigilosos += 1;
            vistos.processos.insert(numero.formatado());
            vistos.sigilosos.insert(numero.formatado());
            continue;
        };
        vistos.processos.insert(numero.formatado());
        b.processos += usize::from(!graus.is_empty());
        if graus.iter().all(|g| g.processo.partes.is_empty()) {
            b.nao_lidos += 1;
        }
        for g in &graus {
            // A liberação do sigilo é para a pessoa ler, não para o nome ir a um modelo.
            let sigiloso = g.processo.sigiloso();
            if sigiloso {
                vistos.sigilosos.insert(numero.formatado());
            }
            let onde = if sigiloso {
                "processo em segredo de justiça (procure a ficha dele no zylos)".to_string()
            } else {
                format!("processo {}", numero.formatado())
            };
            for (i, a) in alvos.iter().enumerate() {
                let mut por_nome = false;
                for p in &g.processo.partes {
                    let Some(s) = a.nome.as_deref().and_then(|n| semelhanca(n, &p.nome)) else {
                        continue;
                    };
                    por_nome = true;
                    vistos.achados.insert((i, numero.formatado()));
                    let como = if sigiloso {
                        "nome de uma das partes".to_string()
                    } else {
                        format!("nome \"{}\"", p.nome)
                    };
                    b.achados.push(Achado {
                        papel: a.papel,
                        lado: lado(&g.processo.partes, p, oab),
                        onde: onde.clone(),
                        como,
                        certo: s == Semelhanca::Igual,
                    });
                }
                let Some(d) = &a.digitos else { continue };
                if let Some((peca, pagina)) = no_documento(&estado, &n20, g, d)? {
                    let peca = if sigiloso { "uma peça".into() } else { peca };
                    b.achados.push(Achado {
                        papel: a.papel,
                        lado: Lado::Desconhecido,
                        onde: onde.clone(),
                        como: format!(
                            "CPF ou CNPJ em {peca}, página {pagina}{}",
                            if por_nome {
                                ""
                            } else {
                                "; o nome não está entre as partes"
                            }
                        ),
                        certo: true,
                    });
                }
            }
        }
    }
    dedup(b);
    Ok(vistos)
}

/// Os dois graus do mesmo processo repetem as partes.
fn dedup(b: &mut Busca) {
    let mut unicos: Vec<Achado> = Vec::new();
    for a in b.achados.drain(..) {
        if !unicos.contains(&a) {
            unicos.push(a);
        }
    }
    b.achados = unicos;
}

/// A primeira peça que traz o CPF ou CNPJ, com a página.
fn no_documento(
    estado: &Estado,
    n20: &str,
    g: &acervo::Guardado,
    digitos: &str,
) -> Result<Option<(String, usize)>> {
    for e in &g.entradas {
        let (paginas, _) = acervo::abrir(estado, n20, g.grau, e)?;
        if let Some(i) = paginas.iter().position(|p| tem_documento(digitos, p)) {
            let nome = e.descricao.clone().unwrap_or_else(|| e.id.clone());
            return Ok(Some((nome, i + 1)));
        }
    }
    Ok(None)
}

fn nas_publicacoes(
    casa: &Path,
    tenant: &str,
    alvos: &[Alvo],
    mut vistos: Vistos,
    b: &mut Busca,
) -> Result<()> {
    let dia = Dia::novo(casa, tenant);
    b.nao_lidos += dia
        .processos()?
        .iter()
        .filter(|p| !vistos.processos.contains(&p.processo))
        .count();
    for (processo, data, texto) in dia.textos()? {
        b.publicacoes += 1;
        if vistos.sigilosos.contains(&processo) {
            continue;
        }
        for (i, a) in alvos.iter().enumerate() {
            let nome = a.nome.as_deref().is_some_and(|n| citado(n, &texto));
            let doc = a
                .digitos
                .as_deref()
                .is_some_and(|d| tem_documento(d, &texto));
            // Uma vez por processo basta.
            if !(nome || doc) || !vistos.achados.insert((i, processo.clone())) {
                continue;
            }
            b.achados.push(Achado {
                papel: a.papel,
                lado: Lado::Desconhecido,
                onde: format!("processo {processo}"),
                como: format!(
                    "{} na publicação de {}",
                    if doc { "CPF ou CNPJ" } else { "nome" },
                    data.format("%d/%m/%Y")
                ),
                certo: true,
            });
        }
    }
    Ok(())
}

fn nome_do_lado(l: Lado) -> &'static str {
    match l {
        Lado::Cliente => "cliente do escritório",
        Lado::Junto => "do mesmo lado de um cliente do escritório, com outro advogado",
        Lado::Contrario => "parte contrária a um cliente do escritório",
        Lado::Desconhecido => "lado não identificado, confira",
    }
}

pub fn relatorio(b: &Busca) -> String {
    let alertas = b.achados.iter().filter(|a| alerta(a.papel, a.lado)).count();
    let mut t =
        match (alertas, b.achados.len()) {
            (0, 0) => "NADA ENCONTRADO no que foi olhado. Isto não garante que não há conflito.\n"
                .to_string(),
            (0, _) => "HÁ O QUE CONFERIR: o nome ou o documento aparece, sem conflito evidente.\n"
                .to_string(),
            _ => "POSSÍVEL CONFLITO DE INTERESSES. Quem decide é o advogado.\n".to_string(),
        };
    for a in b.achados.iter().take(MAX_LINHAS) {
        t.push_str(&format!(
            "- {}{}: {}; {} ({}){}\n",
            if alerta(a.papel, a.lado) {
                "ATENÇÃO, "
            } else {
                ""
            },
            match a.papel {
                Papel::Novo => "cliente novo",
                Papel::Adversario => "parte contrária do cliente novo",
            },
            nome_do_lado(a.lado),
            a.onde,
            a.como,
            if a.certo {
                ""
            } else {
                ". Nome parecido: confira se é a mesma pessoa"
            }
        ));
    }
    if b.achados.len() > MAX_LINHAS {
        t.push_str(&format!("- e mais {}\n", b.achados.len() - MAX_LINHAS));
    }
    t.push_str(&format!(
        "Olhei {} processos lidos no PJe, {} publicações do Diário e {} contratos de honorários.\n",
        b.processos, b.publicacoes, b.contratos
    ));
    if b.sigilosos > 0 {
        t.push_str(&format!(
            "FICARAM DE FORA {} processos em segredo de justiça sem liberação.\n",
            b.sigilosos
        ));
    }
    if b.nao_lidos > 0 {
        t.push_str(&format!(
            "FICARAM SEM AS PARTES {} processos nunca lidos no PJe ou lidos sem elas: deles só olhei \
             as publicações. Para incluir as partes, leia-os com juridico.pje.\n",
            b.nao_lidos
        ));
    }
    if b.documento_invalido {
        t.push_str(
            "Um CPF ou CNPJ informado é inválido e não foi usado: essa pessoa foi procurada só pelo \
             nome. Confira os números.\n",
        );
    }
    if b.nome_curto {
        t.push_str(
            "Nome de uma palavra só não foi procurado nas publicações: diga o nome inteiro ou o CPF \
             ou CNPJ.\n",
        );
    }
    if b.sem_oab {
        t.push_str(
            "Sem a OAB do escritório no Painel do dia, não sei de que lado ele estava em cada \
             processo.\n",
        );
    }
    t
}

/// `juridico.conflito`.
pub struct Conflito {
    casa: PathBuf,
    config: Option<Config>,
}

impl Conflito {
    /// `config`: a OAB do ambiente, que vale quando a pessoa não gravou outra.
    pub fn novo(casa: PathBuf, oab: Option<String>, uf: Option<String>) -> Self {
        let config = oab.zip(uf).and_then(|(oab, uf)| {
            let c = Config {
                oab,
                uf,
                sufixos: Vec::new(),
            };
            c.conferida().ok()
        });
        Self { casa, config }
    }
}

#[derive(Deserialize)]
struct Args {
    #[serde(flatten)]
    novo: Pessoa,
    #[serde(default)]
    contrarios: Vec<Pessoa>,
}

#[async_trait]
impl Ferramenta for Conflito {
    fn perfil(&self) -> &Perfil {
        static P: OnceLock<Perfil> = OnceLock::new();
        P.get_or_init(|| {
            Perfil::novo(
                "juridico.conflito",
                "Conflito de interesses: antes de aceitar um cliente, procura o nome e o CPF ou CNPJ dele, e os da parte contrária, nos processos, publicações e contratos do escritório, e diz de que lado cada um estava. Basta o nome: procure logo com o que a pessoa disse, sem pedir antes o CPF nem a parte contrária, e mande na mesma chamada todos os contrários que ela citou. Não invente documento. Não consulta o tribunal. Repasse à pessoa também o que ficou de fora; quem decide é ela.",
                json!({
                    "type": "object",
                    "properties": {
                        "nome": {"type": "string", "description": "nome de quem quer contratar; vazio se só souber o documento"},
                        "documento": {"type": ["string", "null"], "description": "CPF ou CNPJ de quem quer contratar, só se a pessoa disse"},
                        "contrarios": {
                            "type": "array",
                            "maxItems": 10,
                            "description": "contra quem o cliente novo vai; lista vazia se a pessoa não disse",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "nome": {"type": "string"},
                                    "documento": {"type": ["string", "null"], "description": "CPF ou CNPJ, só se a pessoa disse"}
                                },
                                "required": ["nome"],
                                "additionalProperties": false
                            }
                        }
                    },
                    // Obrigatórios porque o servidor do modelo local só aceita campo opcional na
                    // ordem do esquema: começando por `nome`, não cabia mais `contrarios`.
                    "required": ["nome", "contrarios"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_tempo_limite(Duration::from_secs(120))
        })
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let a: Args = serde_json::from_value(args)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        for (papel, p) in std::iter::once((Papel::Novo, &a.novo))
            .chain(a.contrarios.iter().map(|p| (Papel::Adversario, p)))
        {
            alvo(papel, p).map_err(ErroFerramenta::ArgumentosInvalidos)?;
        }
        let (casa, tenant) = (self.casa.clone(), pje::tenant(ctx));
        // A OAB do ambiente é de quem instalou, não de outro tenant.
        let do_ambiente = self.config.clone().filter(|_| tenant == "local");
        tokio::task::spawn_blocking(move || {
            let config = Dia::novo(&casa, &tenant).config()?.or(do_ambiente);
            let b = procurar(&casa, &tenant, config.as_ref(), &a.novo, &a.contrarios)?;
            Ok::<_, anyhow::Error>(Saida::texto(relatorio(&b)))
        })
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
        .map_err(|e| ErroFerramenta::falhou(format!("{e:#}")))
    }
}
