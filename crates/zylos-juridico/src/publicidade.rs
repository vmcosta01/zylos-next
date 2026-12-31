//! Publicidade da advocacia (F93.17): aponta, num texto, o trecho que esbarra no Provimento
//! 205/2021 da OAB e o artigo. Não bloqueia nem aprova: a decisão é da pessoa.
//!
//! Texto do provimento conferido em 2026-12-29 no site da OAB, quando a revisão dele ainda não
//! tinha sido aprovada: <https://www.oab.org.br/leisnormas/legislacao/provimentos/205-2021>.

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::normas::sem_acento;

pub const FONTE: &str =
    "Provimento 205/2021 do Conselho Federal da OAB, texto conferido em 29/12/2026";

/// O que o provimento limita e nenhum programa vê no texto.
pub const FORA_DO_TEXTO: &str = "Não dá para ver pelo texto: imagens com ostentação ou símbolos da OAB (art. 5º, § 2º, e art. 6º, parágrafo único), quem recebe a mensagem (mala direta, Anexo Único) e, no anúncio pago, se há oferta de serviço (Anexo Único).";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    pub trecho: String,
    pub artigo: &'static str,
    pub motivo: &'static str,
}

/// Artigo, motivo e padrões. Valem sobre a frase em minúsculas e sem acento.
type Linha = (&'static str, &'static str, &'static [&'static str]);

const TABELA: &[Linha] = &[
    (
        "art. 3º, I",
        "fala de preço, desconto, forma de pagamento ou gratuidade do serviço",
        &[
            r"(consultas?|analise|avaliacao|atendimento|orientacao|diagnostico)( [\w%]+){0,3} (gratis|gratuit[ao]s?|sem custos?|sem compromisso)",
            r"(gratis|gratuit[ao]s?) (consulta|analise|avaliacao|atendimento)",
            r"so (paga|pague|pagara)( \w+){0,3} (se|quando|apos|depois|no)",
            r"nao (paga|pague|cobramos) nada",
            r"honorarios?( \w+){0,3} (a partir de|reduzidos?|acessiveis|promocionais|fixos?|(so|apenas|somente) no exito)",
            r"com descontos?( \w+)? de \d+|descontos? (de \d+ ?% )?(especia\w+|exclusiv\w+|imperdive\w+|para (novos )?clientes|n[oa]s? (honorarios|consulta))",
            r"em promocao|promocional|black friday|cupom",
            r"parcelamos|parcele (seus|os) honorarios",
            r"precos? (fixo|especia\w+|acessive\w+|justos?|baixos?|populares)",
        ],
    ),
    (
        "art. 3º, IV",
        "expressão persuasiva, de autoengrandecimento ou de comparação",
        &[
            r"(melhor|melhores|maior|maiores) (escritorios?|advogad[oa]s?|equipes?|bancas?|time|especialistas?|profissionais|defesa|atendimento|servicos?|advocacia|solucao)",
            r"(nossa|nosso|somos|equipe|escritorio|advogad[oa]s?)( \w+){0,3} mais (respeitad|premiad|experient|renomad|complet|procurad|conceituad|qualificad|preparad)\w*",
            r"(escritorio|equipe|time|advogad[oa]s?|somos|estrutura)( \w+){0,3} (e|sao|somos|tem|temos) (o|a|os|as) (melhor|maior)(es)?",
            r"(menos|nada menos) (do )?que o melhor|escolha certa|quem (entende|resolve) de verdade",
            r"(escritorio|advogad[oa]|equipe) (numero um|n[o.]? ?1|lider)|numero (um|1) em",
            r"imbative\w+|incomparave\w+|excelencia incontestavel|lider(es)? (de|no) mercado",
            r"(somos|sao|como) (a )?referencia|referencia (nacional|no estado|na regiao)",
            r"diferentes? d[eo]s? (outros|demais)",
            r"nao perca (tempo|(essa|esta|a) (chance|oportunidade))",
        ],
    ),
    (
        "art. 3º, caput e § 1º",
        "incita ao litígio ou à contratação (captação de clientela, art. 2º, VIII)",
        &[
            r"contrate|processe|venha nos procurar|para quem (ligar|contratar|fechar)",
            r"(entre|entrar) (ja |agora )?com (uma |sua |a )?(acao|processo)",
            r"(inicie|mova|abra|de entrada (em|n[oa])) (ja |agora )?(o |a )?(seu|sua) (processo|acao|pedido)",
            r"(garanta|exija|busque|recupere) (ja |agora )?(o |a |os |as )?(seu|sua|seus|suas) (direitos?|indenizac\w+|dinheiro|beneficios?|valores)",
            r"(fale|falar|entre em contato|chame|clique|ligue|agende|marque|procure)( \w+){0,5} (agora|ja|hoje|imediatamente|e (receba|garanta|resolva))",
            r"nao fique (no prejuizo|sem receber|parad[oa])|nao deixe para depois",
            r"(ultimas|poucas) vagas|vagas limitadas",
        ],
    ),
    (
        "art. 6º",
        "promessa de resultado",
        &[
            r"(resultados?|sucesso|vitoria|exito|causa|indenizacao|aprovacao|beneficio) (e |sao )?(garantid[oa]s?|cert[oa]s?|assegurad[oa]s?|ganha)",
            r"garantia( \w+)? de (exito|resultados?|sucesso|vitorias?)|(garanta|ganhar) (sua|seu) (causa|processo|acao|resultado|sucesso|vitoria)",
            r"garantimos|garanto|asseguramos|prometemos",
            r"voce( \w+){0,2} (vai|ira) (ganhar|vencer|receber)|voce (ganhara|vencera|recebera)",
            r"seu (beneficio|pedido|processo|dinheiro)( \w+){0,2} (sera|vai ser) (aprovado|deferido|ganho|devolvido)",
            r"dinheiro de volta( \w+){0,5},? garantido",
            r"100 ?% de (exito|sucesso|aproveitamento|vitorias?|aprovacao|garantia)",
        ],
    ),
    (
        "art. 4º, § 2º, e art. 6º, parágrafo único",
        "caso concreto ou resultado obtido usado na divulgação",
        &[
            r"(ganhamos|vencemos|conseguimos|conquistamos|obtivemos|revertemos|recuperamos)( \w+){0,5} (acao|acoes|causas?|processos?|indenizac\w+|liminar(es)?|decisao|decisoes|sentencas?|absolvic\w+|condenac\w+|beneficios?|aposentadorias?|pensao|pensoes|habeas corpus|clientes?|r\$)",
            r"recuperamos r\$",
            r"(ganhou|venceu|conseguiu|obteve) (\w+ ){0,2}(causa|acao|processo|liminar|indenizacao)( \w+){0,3} para (nosso|um|uma) cliente",
            r"nosso escritorio (ganhou|venceu|conseguiu|obteve|conquistou)",
            r"((nosso|nossa|meu|minha) cliente|clientes? noss[oa]s?)( \w+){0,4} (ganhou|recebeu|obteve|conseguiu|conquistou|teve|foi (absolvid|indenizad)[oa])",
            r"processo ganho em|clientes? (ganhou|recebeu) r\$",
            r"(mais uma|outra) (vitoria|liminar|causa ganha|conquista)",
            r"casos? de sucesso|causas? ganhas?|clientes (satisfeitos|indenizados)",
            r"\d[\d.]* (causas|processos|acoes) (ganh[ao]s|vencid[ao]s)",
        ],
    ),
    (
        "art. 3º, III",
        "anuncia especialidade: só com título certificado ou notória especialização",
        &[
            r"(especialistas?|expert(s|ise)?|autoridade) (em|no|na)|com (um |uma |nosso |nossa )?especialista",
            r"especializad[oa]s? em direito",
            r"(advogad[oa]s?|advocacia|escritorio|equipe|somos|profissionais)( \w+){0,2} especializad[oa]s?",
            r"(nossas? )?especialidades? (em|do escritorio)|nossas? especialidades?",
        ],
    ),
    (
        "art. 5º, § 1º",
        "ranking, prêmio ou honraria: é vedado pagar para aparecer",
        &[
            r"premiad[oa]s?|mais admirad[oa]s?",
            r"premio( \w+){0,2} (excelencia|destaque|melhor(es)? (escritorio|advogad|banca)\w*)",
            r"ranking( \w+){0,3} (escritorios|advogad[oa]s|advocacia)",
            r"top \d+",
            r"eleit[oa]s?( \w+){0,4} (melhor|melhores)",
        ],
    ),
    (
        "art. 6º, caput",
        "tamanho, qualidade ou estrutura do escritório, em divulgação ativa",
        &[
            r"(ampla|moderna|completa|excelente|sofisticada|melhor) (sede|estrutura|instalac\w+)",
            r"(sede|escritorio|estrutura|instalac\w+|salas)( \w+){0,6} (ampl[oa]s?|modern[oa]s?|(de )?luxo|luxuos[oa]s?|sofisticad[oa]s?|alto padrao|bairro nobre)",
            r"(sede|escritorio|estrutura) (com |de )+\d+ ?(m2|m²|metros)",
            r"mais de \d+ (advogados|filiais|unidades|salas)",
        ],
    ),
    (
        "art. 8º",
        "advocacia divulgada junto com outra atividade",
        &[
            r"(advocacia|advogad[oa]s?|juridic[oa]s?)(,|,? (e|&|\+|com|cuidamos d[ao])) (contabilidade|contador(a|es)?|imobiliaria|corretor(a|es)?|despachante|seguros|consultoria (financeira|empresarial|contabil)|marketing)",
            r"(contabilidade|imobiliaria|despachante|corretora|seguros) (e|&|\+) (advocacia|assessoria juridica)",
        ],
    ),
];

struct Regra {
    artigo: &'static str,
    motivo: &'static str,
    padrao: Regex,
}

static REGRAS: LazyLock<Vec<Regra>> = LazyLock::new(|| {
    TABELA
        .iter()
        .map(|&(artigo, motivo, padroes)| Regra {
            artigo,
            motivo,
            // `\W` no fim aceita os padrões que terminam em símbolo, como "R$".
            padrao: Regex::new(&format!(r"\b({})(\W|$)", padroes.join("|")))
                .expect("padrão fixo, conferido nos testes"),
        })
        .collect()
});

/// As regras, para quem chama completar a leitura: as expressões pegam só o que é conhecido.
pub fn regras() -> impl Iterator<Item = (&'static str, &'static str)> {
    TABELA.iter().map(|&(artigo, motivo, _)| (artigo, motivo))
}

/// O número de inscrição, como "OAB/ES 12.345" ou "OAB 12345/ES".
static INSCRICAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\boab\W{0,3}([a-z]{2}\W{0,3})?(n\w?\W{0,3})?\d[\d.]{2,}").expect("padrão fixo")
});

/// Cada frase, com o que há a olhar nela, na ordem do texto.
pub fn conferir(texto: &str) -> Vec<Achado> {
    let mut v = Vec::new();
    for frase in frases(texto) {
        let limpa = sem_acento(&frase).to_lowercase();
        for r in REGRAS.iter().filter(|r| r.padrao.is_match(&limpa)) {
            v.push(Achado {
                trecho: frase.clone(),
                artigo: r.artigo,
                motivo: r.motivo,
            });
        }
    }
    v
}

/// O Anexo Único exige a inscrição na OAB no cartão de visita.
pub fn falta_inscricao(texto: &str) -> bool {
    !INSCRICAO.is_match(&sem_acento(texto).to_lowercase())
}

fn frases(texto: &str) -> Vec<String> {
    let mut v = vec![String::new()];
    let mut letras = texto.chars().peekable();
    while let Some(c) = letras.next() {
        let atual = v.last_mut().expect("começa com uma");
        // Ponto só fecha a frase antes de espaço: "R$ 1.000" e "n.º 5" seguem inteiros.
        let fim = c == '\n'
            || matches!(c, '.' | '!' | '?') && letras.peek().is_none_or(|p| p.is_whitespace());
        atual.push(if c.is_whitespace() { ' ' } else { c });
        if fim {
            v.push(String::new());
        }
    }
    v.into_iter()
        .map(|f| f.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|f| !f.is_empty())
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aponta_o_trecho_e_o_artigo() {
        for (texto, artigo) in [
            ("Primeira consulta gratuita!", "art. 3º, I"),
            ("Aqui você só paga se ganhar.", "art. 3º, I"),
            ("Desconto de 20% para novos clientes.", "art. 3º, I"),
            ("Honorários a partir de R$ 500.", "art. 3º, I"),
            ("Somos o melhor escritório da cidade.", "art. 3º, IV"),
            ("A equipe mais premiada do estado.", "art. 5º, § 1º"),
            ("Contrate um advogado hoje.", "art. 3º, caput e § 1º"),
            ("Garanta já seus direitos.", "art. 3º, caput e § 1º"),
            ("Seu benefício garantido.", "art. 6º"),
            ("Causa ganha, 100% de êxito.", "art. 6º"),
            (
                "Conseguimos mais uma liminar para nosso cliente.",
                "art. 4º, § 2º, e art. 6º, parágrafo único",
            ),
            (
                "Nossa cliente recebeu R$ 80.000,00 de indenização.",
                "art. 4º, § 2º, e art. 6º, parágrafo único",
            ),
            ("Especialista em Direito de Família.", "art. 3º, III"),
            ("Conheça nossa moderna estrutura.", "art. 6º, caput"),
            ("Silva Advocacia e Contabilidade.", "art. 8º"),
        ] {
            let a = conferir(texto);
            assert!(a.iter().any(|x| x.artigo == artigo), "{texto}: {a:?}");
            assert!(a.iter().all(|x| x.trecho == texto), "{texto}: {a:?}");
        }
    }

    #[test]
    fn conteudo_informativo_passa() {
        for texto in [
            "O prazo para pedir a revisão do benefício é de dez anos, contados do primeiro pagamento.",
            "Quem não pode pagar as custas tem direito à gratuidade da justiça (art. 98 do CPC).",
            "Entenda o que muda com a nova lei do inventário extrajudicial.",
            "O pagamento da pensão pode ser descontado em folha.",
            "Maria Souza, advogada, OAB/ES 12.345. Direito do Trabalho. Rua A, 10, Vitória.",
            "O juiz pode conceder liminar quando há perigo de dano.",
            "Desconto indevido no contracheque pode ser devolvido em dobro.",
            "A falta de pagamento do prêmio não encerra o seguro sozinha.",
            "O servidor tem direito à promoção por tempo de serviço.",
            "O melhor interesse da criança orienta a guarda.",
            "A decisão garantiu ao trabalhador o adicional de insalubridade.",
        ] {
            assert_eq!(conferir(texto), [], "{texto}");
        }
    }

    #[test]
    fn a_frase_certa_num_texto_maior() {
        let a = conferir("A Lei n.º 8.078 protege o consumidor.\nGarantimos a sua indenização!");
        assert_eq!(a.len(), 1, "{a:?}");
        assert_eq!(a[0].trecho, "Garantimos a sua indenização!");
    }

    #[test]
    fn cartao_sem_inscricao() {
        assert!(falta_inscricao("Maria Souza, advogada"));
        for bom in ["OAB/ES 12.345", "OAB ES nº 12345", "OAB nº 12345/ES"] {
            assert!(!falta_inscricao(bom), "{bom}");
        }
    }
}
