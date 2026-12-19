//! `zylos-cli spec` (F56.7): mudanças revisáveis na especificação, aprovadas antes do código e
//! conferidas depois. Roda só no repositório local, sem gateway.
//!
//! Pastas (a partir de `--raiz`, padrão a pasta atual):
//! - `especificacoes/<capacidade>/spec.md`: a especificação de hoje;
//! - `mudancas/<nome>/proposta.md` e `mudancas/<nome>/especificacoes/<capacidade>/spec.md`;
//! - `mudancas/<nome>/aprovacao.json`: quem aprovou e a impressão digital do texto aprovado;
//! - `mudancas/arquivo/<data>-<nome>/`: mudanças já aplicadas.
//!
//! Antes de aprovar (F60): as dúvidas da seção `## Dúvidas` da proposta precisam de resposta
//! (`esclarecer`, 60.2) e o texto dos requisitos precisa passar no `checklist` (60.4).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::json;
use zylos_agente::analise_spec as analise;
use zylos_agente::checklist_requisito as checklist;
use zylos_agente::esclarecer;
use zylos_agente::especificacao::{self as esp, Aprovacao, Delta, Estado};
use zylos_agente::tarefas_spec as tarefas;

#[derive(Subcommand)]
pub enum SpecAcao {
    /// Cria o esqueleto de uma mudança (proposta + delta de uma capacidade)
    Nova {
        nome: String,
        /// Capacidade que a mudança toca (pasta em especificacoes/)
        #[arg(long)]
        capacidade: String,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Confere o formato e o delta contra a especificação de hoje
    Validar {
        nome: String,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Mostra o estado: proposta, válida, aprovada ou mudou depois de aprovada
    Estado {
        nome: String,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Pergunta as dúvidas da proposta, uma por vez, e grava as respostas (60.2)
    Esclarecer {
        nome: String,
        /// Respostas em ordem, por letra (ex.: `a,b`), sem perguntar no terminal
        #[arg(long)]
        respostas: Option<String>,
        /// Fica com a opção recomendada em experiência e técnico (nunca em escopo e segurança)
        #[arg(long)]
        aceitar_recomendadas: bool,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Confere o texto dos requisitos: obrigação, medida, caso de erro, ambiguidade (60.4)
    Checklist {
        nome: String,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Depois de aprovada: escreve `tarefas.md` (ou acrescenta só o que falta) e mostra o andamento (60.1)
    Tarefas {
        nome: String,
        /// Saída do `cargo test`: tarefa só conta como feita com teste que passou (ou recibo)
        #[arg(long)]
        saida_testes: Option<PathBuf>,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Confere spec, tarefas e regras do projeto; achado crítico sai com código 2 (60.3)
    Analisar {
        nome: String,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Uma pessoa aprova o texto de agora (grava a impressão digital)
    Aprovar {
        nome: String,
        /// Quem aprova (nome curto)
        #[arg(long)]
        por: String,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Depois do código: confere aprovação intacta e um teste que passou por cenário
    Conferir {
        nome: String,
        /// Saída do `cargo test` (linhas `test x ... ok`); `-` lê da entrada padrão
        #[arg(long)]
        saida_testes: PathBuf,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
    /// Aplica o delta na especificação e move a mudança para mudancas/arquivo/
    Arquivar {
        nome: String,
        /// Mesma saída de testes do `conferir`: só arquiva o que está provado
        #[arg(long)]
        saida_testes: PathBuf,
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
    },
}

/// Uma mudança lida do disco.
struct Mudanca {
    pasta: PathBuf,
    /// Arquivos que contam para a impressão (caminho relativo à pasta → texto).
    arquivos: BTreeMap<String, String>,
    /// (capacidade, delta)
    deltas: Vec<(String, Delta)>,
    aprovacao: Option<Aprovacao>,
}

fn nome_valido(nome: &str) -> Result<()> {
    if nome.is_empty()
        || nome == "arquivo"
        || !nome
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        bail!("nome inválido: use letras, números, - ou _ (e não \"arquivo\")");
    }
    Ok(())
}

fn ler_texto(p: &Path) -> Result<String> {
    fs::read_to_string(p).with_context(|| format!("ler {}", p.display()))
}

fn ler_mudanca(raiz: &Path, nome: &str) -> Result<Mudanca> {
    nome_valido(nome)?;
    let pasta = raiz.join("mudancas").join(nome);
    if !pasta.is_dir() {
        bail!("mudança não encontrada: {}", pasta.display());
    }
    let mut arquivos = BTreeMap::new();
    arquivos.insert("proposta.md".into(), ler_texto(&pasta.join("proposta.md"))?);
    let mut deltas = Vec::new();
    let dir = pasta.join("especificacoes");
    if dir.is_dir() {
        let mut caps: Vec<_> = fs::read_dir(&dir)?
            .filter_map(Result::ok)
            .filter(|e| e.path().join("spec.md").is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        caps.sort();
        for cap in caps {
            let texto = ler_texto(&dir.join(&cap).join("spec.md"))?;
            deltas.push((cap.clone(), esp::ler_delta(&texto)));
            arquivos.insert(format!("especificacoes/{cap}/spec.md"), texto);
        }
    }
    let ap = pasta.join("aprovacao.json");
    let aprovacao = if ap.is_file() {
        Some(serde_json::from_str(&ler_texto(&ap)?).context("aprovacao.json inválido")?)
    } else {
        None
    };
    Ok(Mudanca {
        pasta,
        arquivos,
        deltas,
        aprovacao,
    })
}

fn spec_atual(raiz: &Path, cap: &str) -> Result<Option<esp::Especificacao>> {
    let p = raiz.join("especificacoes").join(cap).join("spec.md");
    Ok(if p.is_file() {
        Some(esp::ler_especificacao(&ler_texto(&p)?))
    } else {
        None
    })
}

/// Vai na seção `## Dúvidas` de toda proposta nova, para quem edita a mudança (pessoa ou bot)
/// ver a regra de não adivinhar e o formato que `esclarecer` e `validar` aceitam.
const REGRA_DUVIDAS: &str =
    "<!-- Não adivinhe: dúvida de escopo ou de segurança e privacidade vira pergunta aqui, \
no máximo 3, uma por bloco neste formato (outras linhas nesta seção são recusadas):
### D1 [escopo] Pergunta?
- a) opção (recomendada)
- b) outra opção
Categorias: escopo, segurança, experiência, técnico. -->";

/// Vai no topo de todo `spec.md` novo (fora das seções, não conta como requisito): nome em
/// cada requisito e cenário, e dúvida no lugar de detalhe inventado.
const REGRA_SPEC: &str =
    "<!-- Cada requisito leva um nome curto depois de \"### Requisito:\" e cada \
cenário depois de \"#### Cenário:\". Não invente detalhe que o pedido não diz (formato de arquivo, \
limites, nomes): anote a dúvida em \"## Dúvidas\" da proposta.md, no formato de lá, e deixe o \
requisito sem esse detalhe. -->";

fn problemas(raiz: &Path, m: &Mudanca) -> Result<Vec<esp::Problema>> {
    let mut out = Vec::new();
    if m.deltas.is_empty() {
        out.push(esp::Problema {
            capacidade: String::new(),
            requisito: String::new(),
            motivo: "sem delta: falta especificacoes/<capacidade>/spec.md na mudança".into(),
        });
    }
    for (cap, d) in &m.deltas {
        out.extend(esp::validar(cap, spec_atual(raiz, cap)?.as_ref(), d));
    }
    for motivo in esclarecer::problemas_da_proposta(&m.arquivos["proposta.md"]) {
        out.push(esp::Problema {
            capacidade: String::new(),
            requisito: "proposta.md › Dúvidas".into(),
            motivo,
        });
    }
    Ok(out)
}

/// O que ainda impede aprovar uma mudança válida: dúvida sem resposta e checklist sujo.
fn bloqueios_de_aprovacao(m: &Mudanca) -> Vec<String> {
    let duvidas = esclarecer::ler_duvidas(&m.arquivos["proposta.md"]);
    let mut out = esclarecer::bloqueios_para_aprovar(&duvidas);
    let itens = checklist::conferir(&m.deltas);
    if !itens.is_empty() {
        out.push(format!(
            "checklist com {} item(ns):\n{}",
            itens.len(),
            checklist::escrever(&itens)
        ));
    }
    out
}

/// De onde vem a resposta de cada dúvida no `zylos spec esclarecer`.
struct Respondedor {
    respostas: Vec<char>,
    aceitar_recomendadas: bool,
    terminal: bool,
}

impl Respondedor {
    /// A letra para a dúvida, ou `None` para deixá-la pendente.
    fn responder(&mut self, d: &esclarecer::Duvida) -> Result<Option<char>> {
        if !self.respostas.is_empty() {
            return Ok(Some(self.respostas.remove(0)));
        }
        let pode = d.categoria.is_some_and(|c| c.pode_adivinhar());
        if self.aceitar_recomendadas && pode {
            return Ok(d.recomendada().map(|o| o.letra));
        }
        if !self.terminal {
            return Ok(None);
        }
        perguntar_no_terminal(d).map(Some)
    }
}

fn mostrar_duvida(d: &esclarecer::Duvida) -> String {
    let cat = d.categoria.map_or("sem categoria", |c| c.nome());
    let mut texto = format!("{} ({cat}) {}", d.id, d.pergunta);
    for o in &d.opcoes {
        let marca = if o.recomendada {
            "  ← recomendada"
        } else {
            ""
        };
        texto.push_str(&format!("\n  {}) {}{marca}", o.letra, o.texto));
    }
    texto
}

fn perguntar_no_terminal(d: &esclarecer::Duvida) -> Result<char> {
    eprintln!("{}", mostrar_duvida(d));
    loop {
        eprint!("letra: ");
        let mut linha = String::new();
        if std::io::stdin().read_line(&mut linha)? == 0 {
            bail!("entrada terminou antes da resposta de {}", d.id);
        }
        let letra = linha.trim().chars().next().map(|c| c.to_ascii_lowercase());
        match letra {
            Some(l) if d.opcoes.iter().any(|o| o.letra == l) => return Ok(l),
            _ => eprintln!("responda com a letra de uma das opções"),
        }
    }
}

fn ler_respostas(texto: Option<&str>) -> Result<Vec<char>> {
    let Some(texto) = texto else {
        return Ok(Vec::new());
    };
    texto
        .split(',')
        .map(|r| {
            let mut letras = r.trim().chars();
            match (letras.next(), letras.next()) {
                (Some(l), None) => Ok(l.to_ascii_lowercase()),
                _ => bail!("--respostas: use uma letra por dúvida, separadas por vírgula"),
            }
        })
        .collect()
}

fn estado_de(raiz: &Path, m: &Mudanca) -> Result<Estado> {
    Ok(esp::estado(
        problemas(raiz, m)?,
        m.aprovacao.as_ref(),
        &esp::impressao(&m.arquivos),
    ))
}

fn ler_saida(p: &Path) -> Result<String> {
    if p.as_os_str() == "-" {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)?;
        Ok(s)
    } else {
        ler_texto(p)
    }
}

/// Exige que a mudança esteja aprovada e o texto não tenha mudado depois.
fn exigir_aprovada(raiz: &Path, m: &Mudanca) -> Result<()> {
    match estado_de(raiz, m)? {
        Estado::Aprovada => Ok(()),
        Estado::MudouDepoisDeAprovada => {
            bail!("o texto mudou depois da aprovação: aprove de novo")
        }
        Estado::Valida => bail!("a mudança ainda não foi aprovada"),
        Estado::Proposta { problemas } => {
            bail!(
                "a mudança tem {} problema(s): rode `zylos spec validar`",
                problemas.len()
            )
        }
    }
}

/// O texto do arquivo, ou vazio se ele não existe.
fn ler_ou_vazio(p: &Path) -> Result<String> {
    if p.is_file() {
        ler_texto(p)
    } else {
        Ok(String::new())
    }
}

/// As tarefas gravadas da mudança (vazio se ainda não há `tarefas.md`).
fn tarefas_gravadas(m: &Mudanca) -> Result<Vec<tarefas::Tarefa>> {
    Ok(tarefas::ler(&ler_ou_vazio(&m.pasta.join("tarefas.md"))?))
}

/// Exige aprovação intacta e todos os cenários provados; devolve a conferência.
fn exigir_conferida(raiz: &Path, m: &Mudanca, saida: &Path) -> Result<esp::Conferencia> {
    exigir_aprovada(raiz, m)?;
    let passaram = esp::testes_que_passaram(&ler_saida(saida)?);
    Ok(esp::conferir(&m.deltas, &passaram))
}

fn mostrar(json_saida: bool, v: serde_json::Value, texto: String) {
    if json_saida {
        println!("{v}");
    } else {
        println!("{texto}");
    }
}

pub fn rodar(acao: SpecAcao, json_saida: bool) -> Result<()> {
    match acao {
        SpecAcao::Nova {
            nome,
            capacidade,
            raiz,
        } => {
            nome_valido(&nome)?;
            nome_valido(&capacidade)?;
            let pasta = raiz.join("mudancas").join(&nome);
            if pasta.exists() {
                bail!("já existe: {}", pasta.display());
            }
            let delta = pasta.join("especificacoes").join(&capacidade);
            fs::create_dir_all(&delta)?;
            fs::write(
                pasta.join("proposta.md"),
                format!("# {nome}\n\n## Por quê\n\n\n## O que muda\n\n\n## Dúvidas\n\n{REGRA_DUVIDAS}\n\n"),
            )?;
            fs::write(
                delta.join("spec.md"),
                format!("{REGRA_SPEC}\n\n## ACRESCENTA Requisitos\n\n### Requisito: \nO sistema DEVE \n\n\
#### Cenário: \n- QUANDO \n- ENTÃO \n- TESTE: \n"),
            )?;
            mostrar(
                json_saida,
                json!({"criada": pasta}),
                format!("criada {}", pasta.display()),
            );
        }
        SpecAcao::Validar { nome, raiz } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let ps = problemas(&raiz, &m)?;
            let texto = if ps.is_empty() {
                "ok: pronta para aprovar".to_string()
            } else {
                ps.iter()
                    .map(|p| format!("- {} / {}: {}", p.capacidade, p.requisito, p.motivo))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            mostrar(json_saida, json!({"problemas": ps}), texto);
            if !ps.is_empty() {
                std::process::exit(1);
            }
        }
        SpecAcao::Estado { nome, raiz } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let e = estado_de(&raiz, &m)?;
            let texto = match &e {
                Estado::Proposta { problemas } => {
                    format!("proposta ({} problema(s))", problemas.len())
                }
                Estado::Valida => "válida, esperando aprovação".into(),
                Estado::Aprovada => "aprovada: pode escrever o código".into(),
                Estado::MudouDepoisDeAprovada => "mudou depois de aprovada: aprove de novo".into(),
            };
            mostrar(json_saida, serde_json::to_value(&e)?, texto);
        }
        SpecAcao::Esclarecer {
            nome,
            respostas,
            aceitar_recomendadas,
            raiz,
        } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let caminho = m.pasta.join("proposta.md");
            let mut texto = m.arquivos["proposta.md"].clone();
            let duvidas = esclarecer::ler_duvidas(&texto);
            let ps = esclarecer::problemas_da_proposta(&texto);
            if !ps.is_empty() {
                bail!("dúvidas mal escritas:\n- {}", ps.join("\n- "));
            }
            let mut quem = Respondedor {
                respostas: ler_respostas(respostas.as_deref())?,
                aceitar_recomendadas,
                terminal: std::io::IsTerminal::is_terminal(&std::io::stdin()),
            };
            if quem.respostas.is_empty() && !quem.aceitar_recomendadas && !quem.terminal {
                bail!(
                    "sem terminal para perguntar: passe --respostas a,b ou --aceitar-recomendadas"
                );
            }
            let pendentes = esclarecer::pendentes(&duvidas);
            if quem.respostas.len() > pendentes.len() {
                bail!(
                    "--respostas tem {} letra(s), mas só {} dúvida(s) estão pendentes",
                    quem.respostas.len(),
                    pendentes.len()
                );
            }
            let mut respondidas = Vec::new();
            for d in pendentes {
                let Some(letra) = quem.responder(d)? else {
                    continue;
                };
                texto = esclarecer::responder(&texto, &d.id, letra).map_err(anyhow::Error::msg)?;
                fs::write(&caminho, &texto)?;
                respondidas.push(json!({"id": d.id, "resposta": letra.to_string()}));
            }
            let faltam = esclarecer::bloqueios_para_aprovar(&esclarecer::ler_duvidas(&texto));
            let mut saida = format!("{} resposta(s) gravada(s)", respondidas.len());
            for f in &faltam {
                saida.push_str(&format!("\n- {f}"));
            }
            mostrar(
                json_saida,
                json!({"respondidas": respondidas, "faltam": faltam}),
                saida,
            );
        }
        SpecAcao::Checklist { nome, raiz } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let itens = checklist::conferir(&m.deltas);
            mostrar(
                json_saida,
                json!({"itens": itens}),
                checklist::escrever(&itens),
            );
            if !itens.is_empty() {
                std::process::exit(1);
            }
        }
        SpecAcao::Tarefas {
            nome,
            saida_testes,
            raiz,
        } => {
            let m = ler_mudanca(&raiz, &nome)?;
            exigir_aprovada(&raiz, &m)?;
            let passaram = match &saida_testes {
                Some(p) => esp::testes_que_passaram(&ler_saida(p)?),
                None => Default::default(),
            };
            let existentes = tarefas_gravadas(&m)?;
            let lista = tarefas::convergir(&existentes, &tarefas::gerar(&m.deltas));
            let novas = lista.len() - existentes.len();
            if novas > 0 {
                fs::write(m.pasta.join("tarefas.md"), tarefas::escrever(&nome, &lista))?;
            }
            let andamento: Vec<_> = lista
                .iter()
                .map(|t| (t, tarefas::situacao(t, &passaram)))
                .collect();
            let feitas = andamento
                .iter()
                .filter(|(_, s)| *s == tarefas::Situacao::Feita)
                .count();
            let mut texto = format!(
                "{} tarefa(s), {novas} nova(s), {feitas} feita(s) com prova",
                lista.len()
            );
            for (t, s) in &andamento {
                if *s == tarefas::Situacao::MarcadaSemProva {
                    texto.push_str(&format!(
                        "\n- T{:03} marcada sem teste que passou nem recibo",
                        t.numero
                    ));
                }
            }
            mostrar(
                json_saida,
                json!({"tarefas": andamento.iter().map(|(t, s)| json!({"tarefa": t, "situacao": s})).collect::<Vec<_>>(), "novas": novas, "feitas": feitas}),
                texto,
            );
        }
        SpecAcao::Analisar { nome, raiz } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let regras_p = raiz.join("especificacoes").join("regras.md");
            let regras = analise::ler_regras(&ler_ou_vazio(&regras_p)?);
            let achados = analise::analisar(&m.deltas, &tarefas_gravadas(&m)?, &regras);
            mostrar(
                json_saida,
                json!({"achados": achados}),
                analise::escrever(&achados),
            );
            if analise::impede_comecar(&achados) {
                std::process::exit(2);
            }
        }
        SpecAcao::Aprovar { nome, por, raiz } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let ps = problemas(&raiz, &m)?;
            if !ps.is_empty() {
                bail!(
                    "não dá para aprovar com {} problema(s): rode `zylos spec validar`",
                    ps.len()
                );
            }
            let bloqueios = bloqueios_de_aprovacao(&m);
            if !bloqueios.is_empty() {
                bail!("ainda não dá para aprovar:\n- {}", bloqueios.join("\n- "));
            }
            let ap = Aprovacao {
                impressao: esp::impressao(&m.arquivos),
                por,
                em: chrono::Utc::now().to_rfc3339(),
            };
            fs::write(
                m.pasta.join("aprovacao.json"),
                serde_json::to_string_pretty(&ap)?,
            )?;
            mostrar(
                json_saida,
                serde_json::to_value(&ap)?,
                format!("aprovada ({})", &ap.impressao[..12]),
            );
        }
        SpecAcao::Conferir {
            nome,
            saida_testes,
            raiz,
        } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let c = exigir_conferida(&raiz, &m, &saida_testes)?;
            let mut texto = format!("{} cenário(s) provado(s)", c.provados.len());
            for (cap, r, cen) in &c.sem_teste {
                texto.push_str(&format!("\n- sem TESTE: {cap} / {r} / {cen}"));
            }
            for (cap, r, cen, t) in &c.teste_falhou_ou_sumiu {
                texto.push_str(&format!("\n- teste {t} não passou: {cap} / {r} / {cen}"));
            }
            mostrar(json_saida, serde_json::to_value(&c)?, texto);
            if !c.tudo_certo() {
                std::process::exit(1);
            }
        }
        SpecAcao::Arquivar {
            nome,
            saida_testes,
            raiz,
        } => {
            let m = ler_mudanca(&raiz, &nome)?;
            let c = exigir_conferida(&raiz, &m, &saida_testes)?;
            if !c.tudo_certo() {
                bail!("há cenários sem teste que passou: rode `zylos spec conferir`");
            }
            // Calcula tudo e acha o destino livre antes de gravar qualquer coisa.
            let arquivo = raiz.join("mudancas").join("arquivo");
            let dia = chrono::Utc::now().format("%Y-%m-%d").to_string();
            let destino = (1..1000)
                .map(|n| {
                    let sufixo = if n == 1 {
                        String::new()
                    } else {
                        format!("-{n}")
                    };
                    arquivo.join(format!("{dia}-{nome}{sufixo}"))
                })
                .find(|p| !p.exists())
                .context("sem nome livre em mudancas/arquivo")?;
            let mut novas = Vec::new();
            for (cap, d) in &m.deltas {
                let atual = spec_atual(&raiz, cap)?.unwrap_or_else(|| esp::Especificacao {
                    titulo: cap.clone(),
                    requisitos: Vec::new(),
                });
                novas.push((cap.clone(), esp::escrever(&esp::aplicar(&atual, d))));
            }
            for (cap, texto) in &novas {
                let dir = raiz.join("especificacoes").join(cap);
                fs::create_dir_all(&dir)?;
                fs::write(dir.join("spec.md"), texto)?;
            }
            fs::create_dir_all(&arquivo)?;
            fs::rename(&m.pasta, &destino)
                .with_context(|| format!("mover para {}", destino.display()))?;
            mostrar(
                json_saida,
                json!({"arquivada": destino, "capacidades": novas.iter().map(|n| &n.0).collect::<Vec<_>>()}),
                format!("especificação atualizada; mudança em {}", destino.display()),
            );
        }
    }
    Ok(())
}
