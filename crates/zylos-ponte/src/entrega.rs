//! Entrega de respostas grandes sem travar o agente: guarda o corpo e devolve
//! pedaços, sempre para o mesmo dono.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use uuid::Uuid;
use zylos_bancos_locais::erro::{ClasseErro, ErroBanco, NovaTentativa};
use zylos_ferramentas::ErroFerramenta;

/// Mínimo de orçamento aplicado: abaixo disso o pedaço não avança.
const ORCAMENTO_MINIMO: usize = 200;

/// Dono de uma entrega: uma continuação só abre para o mesmo tenant e bot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dono<'a> {
    pub tenant: &'a str,
    pub bot: &'a str,
}

#[derive(Debug, Clone)]
struct Guardada {
    id: String,
    tenant: String,
    bot: String,
    corpo: String,
    /// Quantos caracteres do corpo foram guardados (pode ser menos que o total).
    guardados: usize,
    /// Total de caracteres do corpo original.
    total: usize,
    /// `true` quando o corpo passou do teto de bytes e o resto não foi guardado.
    truncado: bool,
    criada_em: Instant,
}

/// Entregas guardadas em memória, com tetos de itens e de bytes.
pub struct Entregas {
    itens: Mutex<VecDeque<Guardada>>,
    teto_itens: usize,
    teto_bytes: usize,
    validade: Duration,
}

impl Entregas {
    /// 64 itens, 32 MiB, 30 minutos.
    pub fn nova() -> Self {
        Self::com_limites(64, 32 * 1024 * 1024, Duration::from_secs(30 * 60))
    }

    pub fn com_limites(teto_itens: usize, teto_bytes: usize, validade: Duration) -> Self {
        Self {
            itens: Mutex::new(VecDeque::new()),
            teto_itens,
            teto_bytes,
            validade,
        }
    }

    /// Entrega resumo + corpo. Se couber no orçamento, devolve tudo; senão
    /// guarda o corpo e devolve o primeiro pedaço mais a linha de continuação.
    /// Nunca recusa por tamanho: o limite de entrega é separado do que se aceita ler.
    pub fn entregar(
        &self,
        dono: Dono<'_>,
        resumo: &str,
        corpo: String,
        orcamento: usize,
    ) -> String {
        let orcamento = orcamento.max(ORCAMENTO_MINIMO);
        let total = corpo.chars().count();
        // O resumo entra inteiro; o pedaço usa o que sobra do orçamento.
        let espaco = orcamento.saturating_sub(resumo.chars().count() + 1);
        if espaco >= total {
            return format!("{resumo}\n{corpo}");
        }
        // Corpo maior que o teto de bytes: guarda só o começo, em fronteira de caractere.
        let (corpo_guardado, truncado) = if corpo.len() > self.teto_bytes {
            let corte = fronteira_utf8(&corpo, self.teto_bytes);
            // Etiqueta sem o fim deixaria de esconder o valor para quem pedisse o meio dela.
            let corte = etiqueta_aberta(&corpo, corte).map_or(corte, |(inicio, _)| inicio);
            (corpo[..corte].to_owned(), true)
        } else {
            (corpo, false)
        };
        let guardados = corpo_guardado.chars().count();
        let id = Uuid::new_v4().to_string();
        let guardada = Guardada {
            id: id.clone(),
            tenant: dono.tenant.to_owned(),
            bot: dono.bot.to_owned(),
            corpo: corpo_guardado,
            guardados,
            total,
            truncado,
            criada_em: Instant::now(),
        };
        let saida = format!(
            "{resumo}\n{}",
            guardada.pedaco(0, espaco.max(ORCAMENTO_MINIMO))
        );
        let mut itens = self.travar();
        itens.push_back(guardada);
        self.podar(&mut itens);
        saida
    }

    fn travar(&self) -> std::sync::MutexGuard<'_, VecDeque<Guardada>> {
        self.itens.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Devolve o pedaço a partir de `de` (em caracteres). `de` fora do fim
    /// (maior que o guardado) é `Selecao`; id desconhecido, vencido ou de
    /// outro dono dão a mesma mensagem, com remédio "repita a consulta".
    pub fn continuar(
        &self,
        dono: Dono<'_>,
        id: &str,
        de: usize,
        orcamento: usize,
    ) -> Result<String, ErroBanco> {
        let orcamento = orcamento.max(ORCAMENTO_MINIMO);
        let mut itens = self.travar();
        self.podar(&mut itens);
        let Some(g) = itens.iter().find(|g| g.id == id) else {
            return Err(nao_encontrado());
        };
        if g.tenant != dono.tenant || g.bot != dono.bot {
            return Err(nao_encontrado());
        }
        if de > g.guardados {
            return Err(ErroBanco::novo(
                ClasseErro::Selecao,
                format!("posição {de} além do fim ({})", g.guardados),
                "comece de 0 ou de uma posição menor",
            ));
        }
        // Começar no meio de uma etiqueta mostraria o dado pessoal sem ela.
        let de = match etiqueta_aberta(&g.corpo, indice_byte(&g.corpo, de)) {
            Some((inicio, _)) => g.corpo[..inicio].chars().count(),
            None => de,
        };
        Ok(g.pedaco(de, orcamento))
    }

    /// Descarta vencidos e os mais antigos além do teto de itens.
    fn podar(&self, itens: &mut VecDeque<Guardada>) {
        let agora = Instant::now();
        itens.retain(|g| agora.duration_since(g.criada_em) <= self.validade);
        while itens.len() > self.teto_itens {
            itens.pop_front();
        }
    }
}

fn nao_encontrado() -> ErroBanco {
    ErroBanco::novo(
        ClasseErro::Selecao,
        "continuação não encontrada",
        "repita a consulta",
    )
}

impl Guardada {
    /// Até `espaco` caracteres a partir de `de`, com o aviso de continuação.
    fn pedaco(&self, de: usize, espaco: usize) -> String {
        let trecho = &self.corpo[indice_byte(&self.corpo, de)..];
        let pedaco = &trecho[..corte_seguro(trecho, indice_byte(trecho, espaco))];
        let proximo = de + pedaco.chars().count();
        let faltam = self.guardados - proximo;
        let aviso = match (faltam, self.truncado) {
   (0, false) => return pedaco.to_owned(),
   (0, true) => "[guardado até aqui: o resto não foi guardado; faça um pedido menor]".to_owned(),
   (_, false) => format!("[continua: faltam {faltam} de {} caracteres; chame ponte.continuar com id \"{}\" e de {proximo}]", self.total, self.id),
   (_, true) => format!("[continua: faltam {faltam} de {} caracteres guardados; o resto não foi guardado; chame ponte.continuar com id \"{}\" e de {proximo}]", self.guardados, self.id),
  };
        format!("{pedaco}\n{aviso}")
    }
}

/// Corte logo depois de um fim de linha dentro de `limite` bytes ou, sem um,
/// na fronteira de caractere; nunca no meio de uma etiqueta `[[…]]` que caiba.
/// Sempre avança: uma etiqueta maior que o limite sai inteira.
fn corte_seguro(texto: &str, limite: usize) -> usize {
    if limite >= texto.len() {
        return texto.len();
    }
    let corte = texto[..limite].rfind('\n').map_or(limite, |p| p + 1);
    match etiqueta_aberta(texto, corte) {
        None => corte,
        Some((0, fim)) => fim,
        Some((inicio, _)) => inicio,
    }
}

/// A etiqueta `[[…]]` cortada ao meio por `pos`: (início, fim).
fn etiqueta_aberta(texto: &str, pos: usize) -> Option<(usize, usize)> {
    let mut busca = 0;
    while let Some(inicio) = texto[busca..]
        .find("[[")
        .map(|i| busca + i)
        .filter(|i| *i < pos)
    {
        let fim = inicio + texto[inicio..].find("]]")? + 2;
        if fim > pos {
            return Some((inicio, fim));
        }
        busca = fim;
    }
    None
}

/// Maior fronteira de caractere `<= limite`.
fn fronteira_utf8(texto: &str, limite: usize) -> usize {
    let mut p = limite.min(texto.len());
    while !texto.is_char_boundary(p) {
        p -= 1;
    }
    p
}

/// Byte correspondente ao `n`-ésimo caractere (0-based); `n` além do fim
/// devolve o fim da string.
fn indice_byte(texto: &str, n: usize) -> usize {
    texto
        .char_indices()
        .nth(n)
        .map(|(i, _)| i)
        .unwrap_or(texto.len())
}

/// JSON compacto do erro, com a classe, a mensagem, a tentativa e o remédio.
pub fn erro_para_o_agente(e: &ErroBanco) -> String {
    #[derive(Serialize)]
    struct ErroJson<'a> {
        classe: &'a str,
        mensagem: &'a str,
        tentar_de_novo: &'a str,
        remedio: &'a str,
    }
    #[derive(Serialize)]
    struct Saida<'a> {
        erro: ErroJson<'a>,
    }
    let saida = Saida {
        erro: ErroJson {
            classe: nome_classe(e.classe),
            mensagem: &e.mensagem,
            tentar_de_novo: nome_tentativa(e.classe.nova_tentativa()),
            remedio: &e.remedio,
        },
    };
    serde_json::to_string(&saida).unwrap_or_else(|_| "{}".to_owned())
}

fn nome_classe(c: ClasseErro) -> &'static str {
    match c {
        ClasseErro::Selecao => "selecao",
        ClasseErro::NaoReconhecido => "nao_reconhecido",
        ClasseErro::NaoSuportado => "nao_suportado",
        ClasseErro::Malformado => "malformado",
        ClasseErro::Truncado => "truncado",
        ClasseErro::Integridade => "integridade",
        ClasseErro::Mudou => "mudou",
        ClasseErro::Acesso => "acesso",
        ClasseErro::Io => "io",
    }
}

fn nome_tentativa(t: NovaTentativa) -> &'static str {
    match t {
        NovaTentativa::Igual => "igual",
        NovaTentativa::ComOutroPedido => "com_outro_pedido",
        NovaTentativa::DoInicio => "do_inicio",
        NovaTentativa::Nao => "nao",
    }
}

/// Erro para a ferramenta: `passageiro` quando a mesma chamada pode dar
/// certo de novo, senão `falhou`; o texto é o JSON de `erro_para_o_agente`.
pub fn para_ferramenta(e: ErroBanco) -> ErroFerramenta {
    let texto = erro_para_o_agente(&e);
    if e.classe.nova_tentativa() == NovaTentativa::Igual {
        ErroFerramenta::passageiro(texto)
    } else {
        ErroFerramenta::falhou(texto)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Duration;

    fn dono() -> Dono<'static> {
        Dono {
            tenant: "t1",
            bot: "b1",
        }
    }

    fn outro_dono() -> Dono<'static> {
        Dono {
            tenant: "t2",
            bot: "b1",
        }
    }

    /// Extrai o id e o `de` da linha de continuação.
    fn extrair(saida: &str) -> (String, usize) {
        let linha = saida.lines().last().expect("linha de continuação");
        let id = linha
            .split("id \"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .expect("id")
            .to_owned();
        let de = linha
            .rsplit(" e de ")
            .next()
            .expect("de")
            .trim_end_matches(']')
            .trim()
            .parse()
            .expect("de numérico");
        (id, de)
    }

    #[test]
    fn cabendo_devolve_tudo_sem_guardar() {
        let e = Entregas::nova();
        let saida = e.entregar(dono(), "resumo", "corpo pequeno".to_owned(), 200);
        assert_eq!(saida, "resumo\ncorpo pequeno");
    }

    #[test]
    fn pedacos_emendados_reconstroem_o_corpo_exato() {
        let e = Entregas::nova();
        let corpo = "linha um com acento çãé\n[[pessoal:segredo]]\nlinha três\n".repeat(40);
        let saida = e.entregar(dono(), "resumo", corpo.clone(), 200);
        let (id, mut de) = extrair(&saida);
        let mut montado = String::new();
        // Primeiro pedaço: tudo antes da linha de continuação.
        let primeiro = saida.rsplit_once('\n').map(|(a, _)| a).unwrap_or(&saida);
        montado.push_str(primeiro.strip_prefix("resumo\n").unwrap_or(primeiro));
        let mut guardas = 0;
        loop {
            let pedaco = e.continuar(dono(), &id, de, 200).expect("continua");
            guardas += 1;
            assert!(guardas < 100, "loop de continuação não termina");
            if let Some((texto, linha)) = pedaco.rsplit_once('\n') {
                if linha.starts_with("[continua:") {
                    montado.push_str(texto);
                    let (_, proximo) = extrair(&pedaco);
                    de = proximo;
                    continue;
                }
            }
            montado.push_str(&pedaco);
            break;
        }
        assert_eq!(montado, corpo);
    }

    #[test]
    fn posicao_no_meio_da_etiqueta_volta_ao_comeco_dela() {
        let corpo = format!("ab [[pessoal:nome|Zelinda Quixote]] {}", "x".repeat(400));
        let e = Entregas::nova();
        let (id, _) = extrair(&e.entregar(dono(), "r", corpo.clone(), 200));
        for de in 3..35 {
            let p = e.continuar(dono(), &id, de, 200).expect("continua");
            assert!(
                p.starts_with("[[pessoal:nome|Zelinda Quixote]]"),
                "{de}: {p}"
            );
        }
        // O teto de bytes cai dentro da etiqueta: ela inteira fica de fora.
        let e = Entregas::com_limites(4, 25, Duration::from_secs(60));
        let p = e.entregar(dono(), "r", corpo, 200);
        assert!(p.starts_with("r\nab \n[guardado"), "{p}");
    }

    #[test]
    fn outro_dono_nao_abre() {
        let e = Entregas::nova();
        let corpo = "x".repeat(500);
        let saida = e.entregar(dono(), "r", corpo, 200);
        let (id, de) = extrair(&saida);
        let err = e
            .continuar(outro_dono(), &id, de, 200)
            .expect_err("outro dono");
        assert_eq!(err.classe, ClasseErro::Selecao);
        assert_eq!(err.remedio, "repita a consulta");
    }

    #[test]
    fn id_desconhecido_e_vencido_mesma_mensagem() {
        let e = Entregas::com_limites(64, 1024 * 1024, Duration::from_millis(1));
        let corpo = "y".repeat(500);
        let saida = e.entregar(dono(), "r", corpo, 200);
        let (id, de) = extrair(&saida);
        std::thread::sleep(Duration::from_millis(5));
        let vencido = e.continuar(dono(), &id, de, 200).expect_err("vencido");
        let desconhecido = e
            .continuar(dono(), "00000000-0000-4000-8000-000000000000", 0, 200)
            .expect_err("desconhecido");
        assert_eq!(vencido.mensagem, desconhecido.mensagem);
        assert_eq!(vencido.remedio, desconhecido.remedio);
        assert_eq!(vencido.classe, ClasseErro::Selecao);
    }

    #[test]
    fn teto_de_itens_descarta_os_mais_antigos() {
        let e = Entregas::com_limites(2, 1024 * 1024, Duration::from_secs(60));
        let mut ids = Vec::new();
        for _ in 0..3 {
            let saida = e.entregar(dono(), "r", "z".repeat(500), 200);
            ids.push(extrair(&saida).0);
        }
        assert!(e.continuar(dono(), &ids[0], 0, 200).is_err());
        assert!(e.continuar(dono(), &ids[1], 0, 200).is_ok());
        assert!(e.continuar(dono(), &ids[2], 0, 200).is_ok());
    }

    #[test]
    fn orcamento_pequeno_termina() {
        let e = Entregas::nova();
        let corpo = "a".repeat(1000);
        let saida = e.entregar(dono(), "r", corpo, 10);
        let (id, mut de) = extrair(&saida);
        let mut passos = 0;
        loop {
            let pedaco = e.continuar(dono(), &id, de, 10).expect("continua");
            passos += 1;
            assert!(passos < 50, "não termina");
            if let Some((_, linha)) = pedaco.rsplit_once('\n') {
                if linha.starts_with("[continua:") {
                    de = extrair(&pedaco).1;
                    continue;
                }
            }
            break;
        }
        assert!(passos > 1);
    }

    #[test]
    fn de_alem_do_fim_e_selecao() {
        let e = Entregas::nova();
        let saida = e.entregar(dono(), "r", "w".repeat(500), 200);
        let (id, _) = extrair(&saida);
        let err = e
            .continuar(dono(), &id, 9999, 200)
            .expect_err("além do fim");
        assert_eq!(err.classe, ClasseErro::Selecao);
    }

    #[test]
    fn corpo_maior_que_teto_bytes_guarda_so_o_comeco() {
        let e = Entregas::com_limites(64, 600, Duration::from_secs(60));
        let saida = e.entregar(dono(), "r", "ç".repeat(1000), 200);
        assert!(saida.contains("o resto não foi guardado"));
        let (id, de) = extrair(&saida);
        let pedaco = e.continuar(dono(), &id, de, 200).expect("continua");
        assert!(pedaco.contains("o resto não foi guardado"));
    }

    #[test]
    fn erro_para_o_agente_cada_classe() {
        for (classe, tentativa) in [
            (ClasseErro::Selecao, "com_outro_pedido"),
            (ClasseErro::NaoReconhecido, "nao"),
            (ClasseErro::NaoSuportado, "nao"),
            (ClasseErro::Malformado, "nao"),
            (ClasseErro::Truncado, "nao"),
            (ClasseErro::Integridade, "nao"),
            (ClasseErro::Mudou, "do_inicio"),
            (ClasseErro::Acesso, "nao"),
            (ClasseErro::Io, "igual"),
        ] {
            let e = ErroBanco::novo(classe, "msg", "rem");
            let json = erro_para_o_agente(&e);
            assert!(
                json.contains(&format!("\"classe\":\"{}\"", nome_classe(classe))),
                "{json}"
            );
            assert!(
                json.contains(&format!("\"tentar_de_novo\":\"{tentativa}\"")),
                "{json}"
            );
            assert!(json.contains("\"mensagem\":\"msg\""), "{json}");
            assert!(json.contains("\"remedio\":\"rem\""), "{json}");
        }
    }

    #[test]
    fn para_ferramenta_passageiro_so_para_igual() {
        let e = Entregas::nova();
        let _ = &e;
        let io = ErroBanco::novo(ClasseErro::Io, "falha", "tente de novo");
        let sel = ErroBanco::novo(ClasseErro::Selecao, "não achou", "repita a consulta");
        assert_eq!(
            format!("{:?}", para_ferramenta(io)),
            format!(
                "{:?}",
                zylos_ferramentas::ErroFerramenta::passageiro(erro_para_o_agente(
                    &ErroBanco::novo(ClasseErro::Io, "falha", "tente de novo")
                ))
            )
        );
        assert_eq!(
            format!("{:?}", para_ferramenta(sel)),
            format!(
                "{:?}",
                zylos_ferramentas::ErroFerramenta::falhou(erro_para_o_agente(&ErroBanco::novo(
                    ClasseErro::Selecao,
                    "não achou",
                    "repita a consulta"
                )))
            )
        );
    }
}
