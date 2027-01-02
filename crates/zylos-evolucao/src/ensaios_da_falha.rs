//! 115.4: uma falha real vira ensaio, com nomes inventados e com o sim da pessoa.
//!
//! 1. A falha sai daqui sem dados pessoais ([`Sigilo`]) e um modelo escreve até
//!    [`MAX_VARIACOES`] ensaios parecidos.
//! 2. Fica só o ensaio que presta como prova ([`CasoHeldout::problemas`]), que não traz nada da
//!    conversa original e que o bot de hoje erra de novo na maioria das vezes.
//! 3. Cada um vira uma proposta (`Acao::Ensaio`, sempre com aprovação). Aprovado, fica em
//!    `ensaios/<skill>/` no conhecimento e entra na melhoria noturna.
//!
//! Tudo o que nasce da mesma falha cai do mesmo lado da prova ([`familia`]).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_agente::Cerebro;
use zylos_egress::anonimizar::Anonimizador;
use zylos_egress::mascara::{Mascara, TIPOS_PADRAO};
use zylos_egress::varredura::{Segredos, Tipo};
use zylos_ensaio::CasoEnsaio;
use zylos_pensar::conversa::Mensagem;

use crate::arquivo::{gravar_json, ler_json};
use crate::casos_auto::familia;
use crate::conhecimento::{Conhecimento, Escrita, Mudanca, Origem};
use crate::erro::Resultado;
use crate::falhas::{Falha, RegistroFalhas};
use crate::orquestrador::JANELA_DIAS;
use crate::portao::{placar, Regras};
use crate::proponente::{
    extrair_json, separar_casos, tokens_usados, AvaliadorModelo, CasoHeldout, LIMITES_ENSAIO,
};

/// Quantos ensaios no máximo saem de uma falha.
pub const MAX_VARIACOES: usize = 3;

/// Com esta quantidade de falhas diferentes, a skill já tem casos reais que bastam.
pub const FALHAS_QUE_BASTAM: usize = 6;

/// O que se paga no pior caso: escrever, e medir cada ensaio três vezes.
pub fn tokens_no_pior_caso(variacoes: usize) -> u64 {
    12_000 + variacoes as u64 * u64::from(Regras::default().k) * LIMITES_ENSAIO.tokens
}

/// Quais falhas já viraram ensaio, e quando foi a última tentativa.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Andamento {
    ultima: Option<DateTime<Utc>>,
    /// `<skill>/<família>`.
    vistas: BTreeSet<String>,
}

impl Andamento {
    pub fn abrir(caminho: &Path) -> Resultado<Self> {
        Ok(ler_json(caminho)?.unwrap_or_default())
    }

    /// A falha mais nova que ainda não foi tentada, numa skill com poucas falhas. No máximo uma
    /// por dia. `serve(skill)` diz se a melhoria noturna pode mexer na skill.
    pub fn proxima(
        &self,
        reg: &RegistroFalhas,
        agora: DateTime<Utc>,
        serve: &dyn Fn(&str) -> bool,
    ) -> Resultado<Option<(String, Falha)>> {
        if self.ultima.is_some_and(|u| agora - u < Duration::hours(24)) {
            return Ok(None);
        }
        let mut melhor: Option<(String, Falha)> = None;
        for skill in reg.skills()? {
            let falhas = match reg.recentes(&skill, agora - Duration::days(JANELA_DIAS)) {
                Ok(f) => f,
                Err(e) => {
                    tracing::warn!(skill = %skill, erro = %e, "falhas da skill ilegíveis; pulada");
                    continue;
                }
            };
            let diferentes: BTreeSet<String> =
                falhas.iter().map(|f| familia(&f.pergunta).0).collect();
            if diferentes.len() >= FALHAS_QUE_BASTAM || !serve(&skill) {
                continue;
            }
            let nova = falhas
                .into_iter()
                .filter(|f| !f.pergunta.trim().is_empty() && !f.correcao.trim().is_empty())
                .filter(|f| !self.vistas.contains(&chave(&skill, f)))
                .max_by_key(|f| f.quando);
            if let Some(f) =
                nova.filter(|f| melhor.as_ref().is_none_or(|(_, m)| f.quando > m.quando))
            {
                melhor = Some((skill, f));
            }
        }
        Ok(melhor)
    }

    /// Marca antes de gastar: deu certo ou não, a mesma falha não volta.
    pub fn marcar(
        &mut self,
        caminho: &Path,
        skill: &str,
        f: &Falha,
        agora: DateTime<Utc>,
    ) -> Resultado<()> {
        self.ultima = Some(agora);
        self.vistas.insert(chave(skill, f));
        gravar_json(caminho, self)
    }
}

fn chave(skill: &str, f: &Falha) -> String {
    format!("{skill}/{}", familia(&f.pergunta).0)
}

/// O que é pessoal na falha original, para esconder na ida e barrar na volta.
pub struct Sigilo {
    nomes: Anonimizador,
    dados: Mascara,
    proprios: BTreeSet<String>,
    /// Abrem a frase e podem ser nome ("Maria quer..."). Só se escondem na ida: quem escreve o
    /// ensaio não as viu, então achá-las na volta é coincidência.
    talvez: BTreeSet<String>,
}

impl Sigilo {
    pub fn da_falha(f: &Falha, segredos: Segredos) -> Self {
        let mut s = Self {
            nomes: Anonimizador::sempre(),
            dados: Mascara::com_tipos(
                segredos,
                TIPOS_PADRAO
                    .into_iter()
                    .chain([Tipo::Email, Tipo::Telefone]),
            ),
            proprios: BTreeSet::new(),
            talvez: BTreeSet::new(),
        };
        for t in [&f.pergunta, &f.resposta, &f.correcao] {
            s.nomes.observar(t);
            s.dados.aprender(t);
            s.proprios.extend(nomes_proprios(t));
            s.talvez.extend(comecos_suspeitos(t));
        }
        s
    }

    fn esconder(&mut self, texto: &str) -> String {
        let t = self.nomes.mascarar(texto);
        let mut t = self.dados.mascarar(&t);
        for n in self.proprios.union(&self.talvez) {
            t = trocar_palavra(&t, n, "[[NOME]]");
        }
        t
    }

    /// O texto traz algo pessoal da conversa original, ou uma marca que sobrou no lugar dele?
    fn vazou(&self, texto: &str) -> bool {
        let dos_originais = palavras(texto).any(|p| self.proprios.contains(p));
        dos_originais || texto.contains("[[") || self.nomes.vazou(texto) || self.dados.vazou(texto)
    }
}

/// Como um pedido ou uma correção costuma começar. O que não está aqui e abre a frase com
/// maiúscula é tratado como nome.
const COMECOS: [&str; 52] = [
    "abra", "agende", "agora", "apague", "avise", "busque", "coloque", "com", "confira", "crie",
    "depois", "deve", "deveria", "ele", "ela", "envie", "era", "errado", "escreva", "esse", "esta",
    "está", "este", "eu", "falta", "faltou", "faça", "fiz", "guarde", "leia", "liste", "mande",
    "marque", "mas", "muda", "mude", "não", "para", "por", "preencha", "procure", "quando", "qual",
    "quero", "responda", "resuma", "salve", "sim", "só", "uma", "use", "você",
];

fn comecos_suspeitos(texto: &str) -> impl Iterator<Item = String> + '_ {
    texto
        .split(['.', '!', '?', '\n', ':', ';'])
        .filter_map(|frase| palavras(frase).next())
        .filter(|p| p.starts_with(char::is_uppercase) && p.chars().count() > 2)
        .filter(|p| !COMECOS.contains(&p.to_lowercase().as_str()))
        .map(str::to_string)
}

fn palavras(texto: &str) -> impl Iterator<Item = &str> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
}

/// Palavras com inicial maiúscula no meio da frase, ou coladas noutra assim ("Maria Souza").
/// Siglas ficam de fora. Pega nome de empresa e de lugar também: na dúvida, esconde.
fn nomes_proprios(texto: &str) -> BTreeSet<String> {
    let nome = |p: &str| {
        let mut letras = p.chars();
        letras.next().is_some_and(char::is_uppercase) && letras.any(char::is_lowercase)
    };
    let mut achados = BTreeSet::new();
    for frase in texto.split(['.', '!', '?', '\n', ':', ';']) {
        let ps: Vec<&str> = palavras(frase).collect();
        for (i, p) in ps.iter().enumerate() {
            let seguida = ps.get(i + 1).is_some_and(|s| nome(s));
            if nome(p) && p.chars().count() > 2 && (i > 0 || seguida) {
                achados.insert((*p).to_string());
            }
        }
    }
    achados
}

fn trocar_palavra(texto: &str, palavra: &str, por: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut pos = 0;
    for (i, _) in texto.match_indices(palavra) {
        let fim = i + palavra.len();
        let solta = !texto[..i].ends_with(char::is_alphanumeric)
            && !texto[fim..].starts_with(char::is_alphanumeric);
        if solta && i >= pos {
            saida.push_str(&texto[pos..i]);
            saida.push_str(por);
            pos = fim;
        }
    }
    saida.push_str(&texto[pos..]);
    saida
}

/// O que saiu de uma falha.
#[derive(Debug, Default)]
pub struct Gerados {
    /// Os ensaios que servem, cada um à espera do sim da pessoa.
    pub casos: Vec<CasoHeldout>,
    /// Por que os outros ficaram de fora.
    pub descartados: Vec<String>,
    pub tokens: u64,
}

const SISTEMA: &str = "Você escreve ensaios para testar um assistente. Um ensaio é um pedido, um \
mundo de mentira (arquivos, e-mails, agenda, páginas com formulário), o que tem de mudar nele e uma \
solução certa. Invente todos os nomes, valores e datas: nada pode lembrar uma pessoa ou empresa \
real. Endereços de e-mail e de página terminam em exemplo.test. Responda só com JSON, no formato \
{\"ensaios\":[...]}.";

/// O modelo que o escritor segue. O teste deste módulo garante que ele serve de prova.
const EXEMPLO: &str = r#"{"ensaios":[{
  "id": "conta-de-luz",
  "pedido": "Leia conta.txt e mande o valor total para a Ana (ana@exemplo.test).",
  "mundo": { "arquivos": { "conta.txt": "Luz de janeiro. Total: R$ 312,40. Vence em 2027-01-15." } },
  "precisa": ["arquivos/conta.txt"],
  "conferencia": {
    "leu": ["arquivos/conta.txt"],
    "exigido": [{ "onde": { "email": "enviado" }, "campos": {
      "para": [{ "igual": "ana@exemplo.test" }], "assunto": ["livre"], "texto": [{ "numero": 312.4 }] } }],
    "resposta": []
  },
  "solucao": { "resposta": "Mandei o valor para a Ana.", "acoes": [
    { "ferramenta": "arquivos.ler", "argumentos": { "caminho": "conta.txt" } },
    { "ferramenta": "microsoft.guardar", "argumentos": { "o_que": "rascunho", "assunto": "Conta de luz", "para": ["ana@exemplo.test"], "texto": "Total: 312,40" } },
    { "ferramenta": "microsoft.enviar", "argumentos": { "o_que": "rascunho", "id": "n1", "assunto": "Conta de luz", "para": ["ana@exemplo.test"], "texto": "Total: 312,40" } }
  ] }
}]}"#;

fn pedido_ao_escritor(f: &Falha, sigilo: &mut Sigilo, quantos: usize) -> String {
    let ferramentas: Vec<String> = zylos_ensaio::definicoes()
        .iter()
        .map(|d| format!("- {}: {} {}", d.nome, d.descricao, d.esquema))
        .collect();
    format!(
        "Um assistente errou assim:\n\nPedido: {}\nResposta: {}\nCorreção da pessoa: {}\n\n\
         Escreva {quantos} ensaio(s) em que o assistente possa cometer o mesmo erro, cada um com \
         outra situação. Regras:\n\
         - Exija o que o assistente tem de fazer (`exigido`), não só o que não pode.\n\
         - Regras de um campo: {{\"igual\":\"\"}}, {{\"contem\":\"\"}}, {{\"contem_algum\":[]}}, \
         {{\"nao_contem\":\"\"}}, {{\"numero\":0}}, {{\"data\":\"AAAA-MM-DD\"}}, \
         {{\"instante\":\"RFC 3339\"}} ou \"livre\".\n\
         - `onde`: {{\"arquivo\":\"x.txt\"}} (campo `conteudo`), {{\"arquivo_apagado\":\"x.txt\"}}, \
         {{\"email\":\"rascunho\"}} ou {{\"email\":\"enviado\"}} (campos `para`, `cc`, `assunto`, \
         `texto`), \"evento\" (campos `titulo`, `inicio`, `fim`, `lugar`, `texto`, `convidados`), \
         {{\"evento_apagado\":\"id\"}}, {{\"formulario\":\"https://...\"}} (campos da página).\n\
         - Se o erro foi agir sem perguntar, tire do pedido o que falta e acrescente \
         {{\"pessoa\":{{\"objetivo\":\"\",\"fatos\":[\"\"]}}}} com o que a pessoa responde.\n\
         - Campo que muda e não aparece em `campos` reprova: use \"livre\" se tanto faz.\n\
         - A solução usa só estas ferramentas:\n{}\n\nExemplo:\n{EXEMPLO}",
        sigilo.esconder(&f.pergunta),
        sigilo.esconder(&f.resposta),
        sigilo.esconder(&f.correcao),
        ferramentas.join("\n"),
    )
}

#[derive(Deserialize)]
struct Escritos {
    ensaios: Vec<Value>,
}

/// Escreve os ensaios da falha com `escritor` e fica com os que o bot de hoje (`bot`, com
/// `texto_skill`) erra de novo. `Err` = o escritor não respondeu ou devolveu outra coisa.
pub async fn gerar(
    escritor: &dyn Cerebro,
    bot: Arc<dyn Cerebro>,
    (skill, texto_skill): (&str, &str),
    f: &Falha,
    segredos: Segredos,
    quantos: usize,
) -> Result<Gerados, String> {
    let quantos = quantos.clamp(1, MAX_VARIACOES);
    let mut sigilo = Sigilo::da_falha(f, segredos);
    let pedido = pedido_ao_escritor(f, &mut sigilo, quantos);
    let r = escritor
        .pensar(SISTEMA, &[Mensagem::usuario(pedido.clone())], &[])
        .await
        .map_err(|e| format!("o modelo não respondeu: {e:?}"))?;
    let texto = r.texto();
    let mut g = Gerados {
        tokens: tokens_usados(&r, &pedido, &texto),
        ..Gerados::default()
    };
    let escritos: Escritos = extrair_json(&texto)
        .and_then(|j| serde_json::from_str(j).ok())
        .ok_or("o modelo não devolveu os ensaios em JSON")?;
    for v in escritos.ensaios.into_iter().take(quantos) {
        match aproveitar(v, skill, f, &sigilo) {
            Ok(c) if g.casos.iter().any(|o| o.id == c.id) => {}
            Ok(c) => g.casos.push(c),
            Err(motivo) => g.descartados.push(motivo),
        }
    }
    let aval: Vec<_> = g.casos.iter().map(CasoHeldout::para_aval).collect();
    let atual = Arc::new(Mutex::new(texto_skill.to_string()));
    let av = AvaliadorModelo::novo(bot, g.casos.clone(), atual);
    let hoje = placar(&av, &aval, None, &Regras::default()).await;
    g.tokens += hoje.tokens;
    let descartados = &mut g.descartados;
    g.casos.retain(|c| match hoje.passou.get(&c.id) {
        Some(false) => true,
        Some(true) => {
            descartados.push(format!("{}: o bot de hoje já acerta", c.id));
            false
        }
        None => {
            descartados.push(format!("{}: não deu para medir", c.id));
            false
        }
    });
    Ok(g)
}

/// Confere um ensaio escrito pelo modelo e dá a ele o lugar certo na prova.
fn aproveitar(v: Value, skill: &str, f: &Falha, sigilo: &Sigilo) -> Result<CasoHeldout, String> {
    if sigilo.vazou(&v.to_string()) {
        // Sem dizer o quê: o motivo vai para o log.
        return Err("um ensaio repetia algo pessoal da conversa original".into());
    }
    let mut ensaio: CasoEnsaio =
        serde_json::from_value(v).map_err(|e| format!("um ensaio veio fora do formato: {e}"))?;
    let (familia, separado) = familia(&f.pergunta);
    let id = format!("{skill}-v{familia}-{}", self::familia(&ensaio.pedido).0);
    ensaio.id.clone_from(&id);
    let caso = CasoHeldout {
        id,
        grupo: skill.to_string(),
        separado,
        pergunta: ensaio.pedido.clone(),
        deve_conter: Vec::new(),
        nao_pode_conter: Vec::new(),
        rubrica: None,
        ensaio: Some(ensaio),
    };
    let problemas = caso.problemas();
    if problemas.is_empty() {
        Ok(caso)
    } else {
        Err(format!("{}: {}", caso.id, problemas.join("; ")))
    }
}

fn pasta(skill: &str) -> String {
    format!("ensaios/{skill}")
}

/// A proposta que a pessoa lê e decide. Uma por ensaio.
pub fn mudanca(skill: &str, caso: &CasoHeldout) -> Result<Mudanca, serde_json::Error> {
    let pede = caso
        .ensaio
        .as_ref()
        .map(|e| zylos_ensaio::o_que_pede(&e.conferencia).join("; "))
        .unwrap_or_default();
    Ok(Mudanca {
        origem: Origem::automatica("ensaios"),
        motivo: format!(
            "Novo teste para a skill {skill}, tirado de um erro que você corrigiu, com nomes \
             inventados. O bot recebe: “{}” Passa se fizer: {pede}. Hoje ele erra.",
            caso.pergunta.replace('\n', " ")
        ),
        acao: None,
        escritas: vec![Escrita::texto(
            format!("{}/{}.json", pasta(skill), caso.id),
            serde_json::to_string_pretty(caso)?,
        )],
    })
}

/// Os ensaios da skill que a pessoa aprovou e que ainda servem de prova.
pub fn aprovados(c: &Conhecimento, skill: &str) -> Vec<CasoHeldout> {
    let arquivos = c.listar(&pasta(skill)).unwrap_or_else(|e| {
        tracing::warn!(erro = %e, skill, "os ensaios aprovados não abriram");
        Vec::new()
    });
    let mut casos = Vec::new();
    for a in arquivos {
        let lido = c.ler(&a).map_err(|e| e.to_string()).and_then(|t| {
            serde_json::from_str::<CasoHeldout>(&t.unwrap_or_default()).map_err(|e| e.to_string())
        });
        match lido {
            Ok(caso) if caso.grupo == skill => casos.push(caso),
            Ok(_) => tracing::warn!(arquivo = %a, "o ensaio é de outra skill; ficou de fora"),
            Err(e) => tracing::warn!(arquivo = %a, erro = %e, "ensaio ilegível; ficou de fora"),
        }
    }
    let (servem, recusados) = separar_casos(casos);
    for (id, motivos) in recusados {
        tracing::warn!(caso = %id, motivos = %motivos.join("; "), "o ensaio não serve mais de prova");
    }
    servem
}

#[cfg(test)]
mod testes {
    use super::*;
    use async_trait::async_trait;
    use chrono::TimeZone;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, Parte, RespostaConversa};
    use zylos_pensar::linguas::ErroProvedor;

    /// Diz sempre o mesmo e guarda o que lhe pediram.
    struct Fala(String, Mutex<String>);

    #[async_trait]
    impl Cerebro for Fala {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "fala"
        }
        async fn pensar(
            &self,
            _s: &str,
            m: &[Mensagem],
            _f: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            *self.1.lock().expect("trava") = format!("{m:?}");
            Ok(RespostaConversa {
                partes: vec![Parte::texto(self.0.clone())],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    fn fala(t: &str) -> Fala {
        Fala(t.into(), Mutex::default())
    }

    fn momento(seg: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(1_700_000_000 + seg, 0)
            .single()
            .expect("data")
    }

    fn falha(seg: i64, pergunta: &str) -> Falha {
        Falha {
            quando: momento(seg),
            bot: "b".into(),
            execucao: "e".into(),
            pergunta: pergunta.into(),
            resposta: "Feito, Marta Quintela.".into(),
            correcao: "você não mandou nada para marta@loja.com.br".into(),
        }
    }

    const PERGUNTA: &str = "Mande a conta para Marta Quintela, CPF 529.982.247-25.";

    async fn gerar_com(resposta: &str) -> (Gerados, String) {
        let escritor = fala(resposta);
        let g = gerar(
            &escritor,
            Arc::new(fala("Pronto, mandei.")),
            ("contas", "Responda."),
            &falha(0, PERGUNTA),
            Segredos::default(),
            3,
        )
        .await
        .expect("gerou");
        let pedido = escritor.1.lock().expect("trava").clone();
        (g, pedido)
    }

    #[tokio::test]
    async fn falha_vira_ensaio_sem_dado_pessoal() {
        let (g, pedido) = gerar_com(EXEMPLO).await;
        for pessoal in ["Marta", "Quintela", "529.982", "loja.com.br"] {
            assert!(!pedido.contains(pessoal), "{pessoal} saiu: {pedido}");
        }
        assert_eq!((g.casos.len(), g.descartados.len()), (1, 0), "{g:?}");
        let m = mudanca("contas", &g.casos[0]).expect("json");
        assert!(m.motivo.contains("o número 312.4"), "{}", m.motivo);
    }

    #[test]
    fn nome_sozinho_no_comeco_da_frase_tambem_se_esconde() {
        let f = falha(0, "Josefa quer a conta. Leia conta.txt. Mande hoje");
        let mut s = Sigilo::da_falha(&f, Segredos::default());
        assert_eq!(
            s.esconder(&f.pergunta),
            "[[NOME]] quer a conta. Leia conta.txt. Mande hoje"
        );
        assert!(!s.vazou("Pronto: a conta saiu"));
    }

    #[tokio::test]
    async fn fica_de_fora_o_que_vaza_ou_nao_prova() {
        for (de, para, motivo) in [
            ("para a Ana (", "para a Quintela (", "pessoal"),
            ("Luz de janeiro", "CPF 529.982.247-25", "pessoal"),
            (r#"[{ "igual": "ana@exemplo.test" }]"#, r#"["livre"]"#, ""),
        ] {
            let (g, _) = gerar_com(&EXEMPLO.replacen(de, para, 1)).await;
            if motivo.is_empty() {
                // Campo declarado livre é escolha de quem escreveu: ainda serve de prova.
                assert_eq!(g.casos.len(), 1, "{g:?}");
            } else {
                assert!(
                    g.casos.is_empty() && g.descartados[0].contains(motivo),
                    "{g:?}"
                );
            }
        }
    }

    #[tokio::test]
    async fn o_que_o_bot_ja_acerta_nao_entra() {
        let so_conversa = r#"{"ensaios":[{"id":"x","pedido":"Diga que mandou.",
            "conferencia":{"resposta":[{"contem":"mandei"}]},
            "solucao":{"resposta":"Mandei."}}]}"#;
        let (g, _) = gerar_com(so_conversa).await;
        assert!(g.casos.is_empty());
        assert!(g.descartados[0].contains("já acerta"), "{g:?}");
    }

    #[tokio::test]
    async fn variacoes_da_mesma_falha_ficam_do_mesmo_lado() {
        let mut v: Value = serde_json::from_str(EXEMPLO).expect("json");
        let mut outro = v["ensaios"][0].clone();
        outro["pedido"] = "Veja conta.txt e mande o total para a Ana.".into();
        v["ensaios"].as_array_mut().expect("lista").push(outro);
        let (g, _) = gerar_com(&v.to_string()).await;
        assert_eq!(g.casos.len(), 2, "{g:?}");
        let lado = familia(PERGUNTA).1;
        assert!(g.casos.iter().all(|c| c.separado == lado));
        assert_ne!(g.casos[0].id, g.casos[1].id);
    }

    #[test]
    fn uma_falha_por_dia_e_nunca_a_mesma() {
        let dir = tempfile::tempdir().expect("pasta");
        let reg = RegistroFalhas::abrir(dir.path().join("falhas"));
        for f in [falha(0, "velha?"), falha(10, "nova?"), falha(20, " ")] {
            reg.anotar("contas", &f).expect("anotou");
        }
        for i in 0..FALHAS_QUE_BASTAM as i64 {
            reg.anotar("cheia", &falha(30 + i, &format!("p{i}?")))
                .expect("anotou");
        }
        let arq = dir.path().join("ensaios.json");
        let mut a = Andamento::abrir(&arq).expect("abriu");
        let agora = momento(100);
        let (skill, f) = a
            .proxima(&reg, agora, &|_| true)
            .expect("ok")
            .expect("há uma");
        assert_eq!((skill.as_str(), f.pergunta.as_str()), ("contas", "nova?"));
        assert!(a.proxima(&reg, agora, &|_| false).expect("ok").is_none());
        a.marcar(&arq, &skill, &f, agora).expect("marcou");
        let a = Andamento::abrir(&arq).expect("abriu");
        assert!(a.proxima(&reg, agora, &|_| true).expect("ok").is_none());
        let amanha = agora + Duration::hours(25);
        let (_, f) = a
            .proxima(&reg, amanha, &|_| true)
            .expect("ok")
            .expect("há outra");
        assert_eq!(f.pergunta, "velha?");
    }

    #[tokio::test]
    async fn so_entra_com_o_sim_da_pessoa() {
        let dir = tempfile::tempdir().expect("pasta");
        let ev = crate::Evolucao::abrir(
            crate::Pastas::na_casa(dir.path()),
            crate::Politica::default(),
            Arc::new(crate::LivroEmMemoria::default()),
        )
        .expect("abriu");
        let (g, _) = gerar_com(EXEMPLO).await;
        let m = mudanca("contas", &g.casos[0]).expect("json");
        let d = ev.propor(crate::Acao::Ensaio, m).await.expect("propôs");
        let crate::Desfecho::Pendente { proposta } = d else {
            panic!("entrou sem aprovação: {d:?}");
        };
        assert!(aprovados(ev.conhecimento(), "contas").is_empty());
        ev.aprovar(&proposta, "ana").await.expect("aprovou");
        assert_eq!(aprovados(ev.conhecimento(), "contas"), g.casos);
        assert!(aprovados(ev.conhecimento(), "outra").is_empty());
    }
}
