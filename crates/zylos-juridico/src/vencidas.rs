//! Lista de regras vencidas que os modelos repetem.
use regex::Regex;
use std::sync::OnceLock;

/// Regra vencida: o que se diz, o que vale hoje e a fonte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regra {
    /// Identificador curto da regra.
    pub id: &'static str,
    /// A regra atual, em português simples.
    pub hoje: &'static str,
    /// Fonte da regra atual.
    pub fonte: &'static str,
    /// Ano em que a regra mudou.
    pub desde: i32,
    /// Padrões que acusam a frase vencida.
    pub acusa: &'static [&'static str],
    /// Padrões que salvam a frase.
    pub salva: &'static [&'static str],
}

/// Data em que a lista foi conferida.
pub const CONFERIDA_EM: &str = "2026-12-23";

/// Trecho acusado como vencido.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Vencida {
    /// Trecho original da frase.
    pub trecho: String,
    /// Identificador da regra acusada.
    pub regra: &'static str,
    /// A regra atual.
    pub hoje: &'static str,
    /// Fonte da regra atual.
    pub fonte: &'static str,
    /// Data em que a lista foi conferida.
    pub conferida_em: &'static str,
}

/// Regras vencidas de contratos, sociedades e família.
pub const REGRAS: &[Regra] = &[
Regra {
id: "quorum-limitada",
hoje: "Basta mais da metade do capital, se o contrato não exigir mais.",
fonte: "Código Civil, art. 1.076, II (Lei 14.451/2022)",
desde: 2022,
acusa: &[
r"(tres quartos|3/4|75 ?%|setenta e cinco por cento).{0,100}(contrato (social|da (empresa|sociedade|limitada))|incorporacao|fusao|dissolucao|reforma do contrato)",
r"(contrato (social|da (empresa|sociedade|limitada))|incorporacao|fusao|dissolucao).{0,100}(tres quartos|3/4|75 ?%|setenta e cinco por cento)",
],
salva: &[
r"contrato social (exige|preve|fixa|estabelece|exigir|previr)",
r"acordo de socios",
r"quorum contratual",
r"mais da metade",
r"os socios (ajustam|convencionam|estabelecem)",
r"penhor|quotas representativas",
],
},
Regra {
id: "administrador-nao-socio",
hoje: "2/3 dos sócios enquanto o capital não está integralizado e mais da metade do capital depois.",
fonte: "Código Civil, art. 1.061 (Lei 14.451/2022)",
desde: 2022,
acusa: &[r"(administrador|gestor|gerente|diretor)(es)? (de fora|externo|estranho).{0,100}(unanimidade|todos os socios)",
r"(unanimidade|todos os socios).{0,100}(administrador|gestor|gerente|diretor)(es)? (de fora|externo|estranho)",

r"(administrador(es)?|gestor(es)?) (que )?(nao[- ]socios?|nao (e|sejam?|for(em)?) socios?|estranhos? ao quadro).{0,100}(unanimidade|unanime|todos os socios|(dois tercos|2/3).{0,100}(depois|apos|integralizado))",
r"(unanimidade|unanime|todos os socios).{0,100}(administrador(es)?|gestor(es)?) (que )?(nao[- ]socios?|nao (e|sejam?|for(em)?) socios?|estranhos? ao quadro)",
r"(dois tercos|2/3).{0,100}(apos a|depois da|depois de) integraliza.{0,100}nao[- ]socio",
],
salva: &[
r"mais da metade",
r"contrato social (exige|preve|fixa|exigir)",
],
},
Regra {
id: "eireli",
hoje: "A EIRELI acabou; as que existiam viraram sociedade limitada unipessoal, sem capital mínimo.",
fonte: "Lei 14.195/2021, art. 41, e art. 980-A do Código Civil, revogado (Lei 14.382/2022)",
desde: 2021,
acusa: &[r"\beireli.{0,100}(continua|(e|segue sendo) uma (forma|especie|modalidade)|ainda existe)",

r"(constitu|abrir|abra|criar|crie|registr|optar|opcao|transformar|adotar|ser uma?|como uma?|por meio de uma?).{0,100}\b(eireli|empresa individual de responsabilidade limitada)",
r"\b(eireli|empresa individual de responsabilidade limitada).{0,100}(exige|requer|precisa|capital|e (a melhor|uma) opcao|permite|pode ser constitu)",
r"(100|cem)( \(cem\))? (vezes o maior )?salarios? minimos?.{0,100}(socio unico|unico socio|titular|sozinho|capital)",
r"(socio unico|unico socio|capital|sozinho).{0,100}(100|cem)( \(cem\))? (vezes o maior )?salarios? minimos?",
],
salva: &[
r"converti|transformad|viraram|virou|acabou|sem capital minimo|indeniza|condena",
],
},
Regra {
id: "limitada-dois-socios",
hoje: "A limitada pode ter um sócio só.",
fonte: "Código Civil, art. 1.052, § 1º (Lei 13.874/2019)",
desde: 2019,
acusa: &[r"limitada.{0,100}(so|somente|apenas|exige|precisa|requer|deve|necessita).{0,40}(dois|duas|2)( ou mais)? (socios|pessoas|quotistas)",
r"(sozinh[oa]|uma (unica )?pessoa|unico socio).{0,100}nao (pode|consegue).{0,100}limitada",
r"limitada.{0,100}(so|somente|apenas|exige|precisa|requer|deve).{0,40}(dois|2) ou mais socios",

r"limitada.{0,100}(pelo menos|no minimo|minimo de|ao menos|dois ou mais|exige|precisa de|requer|necessita de).{0,20}(dois|2|duas pessoas|pluralidade)( ou mais)?( \(dois\))?( socios)?\b",
r"(pelo menos|no minimo|minimo de|ao menos).{0,12}(dois|2)( \(dois\))? socios.{0,100}limitada",
r"180( \(cento e oitenta\))? dias.{0,100}(pluralidade|recompo|novo socio|outro socio|segundo socio)",
r"(pluralidade|recompo|novo socio|outro socio|segundo socio).{0,100}(180|cento e oitenta).{0,30}dias",
],
salva: &[
r"um socio so|unipessoal|unico socio pode|nao precisa|quotas|testemunhas|administradores|assinad[ao]",
],
},
Regra {
id: "divorcio-cartorio-filhos",
hoje: "Cabe, se a guarda, a convivência e os alimentos já foram resolvidos na Justiça.",
fonte: "Resolução CNJ 35/2007, art. 34, § 2º (redação da Resolução 571/2024)",
desde: 2024,
acusa: &[r"divorci(o|ar).{0,100}cartorio.{0,100}nao (pode haver|pode ter|da|havendo|houver).{0,100}(filh|menor|incapa)",
r"(filh|menor|incapa).{0,100}(nao (da|pode|cabe|consegue)|proibid|vedad|impossivel).{0,100}(divorci|cartorio).{0,100}(cartorio|divorci|escritura)",
r"divorcio.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao).{0,100}(nao (admite|aceita|permite)|exige (a )?(ausencia|inexistencia)).{0,100}(filh|menor|incapa)",
r"(filh|menor|incapa).{0,100}divorcio (so|somente|apenas|tem de|precisa|deve).{0,100}(judicial|justica|juiz)",

r"divorcio.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao|tabelionato).{0,100}(proibid|vedad|impossivel|nao (pode|cabe|e possivel|e permitid|e admitid)|so (cabe|pode|e possivel|e admitid|e permitid)|somente|apenas|inexist|nao houver|sem filhos|desde que nao).{0,100}(filh|menor|incapa)",
r"divorcio.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao|tabelionato).{0,100}(filh|menor|incapa).{0,100}(proibid|vedad|impossivel|nao (pode|cabe|e possivel|e permitid|e admitid))",
r"(filh|menor|incapa).{0,100}divorcio.{0,100}(proibid|vedad|impossivel|nao (pode|cabe|e possivel|e permitid|e admitid)|obrigatoriamente|necessariamente|so (cabe|pode)|(tem|precisa|deve) (de|que )?(ser|correr|tramitar)).{0,100}(cartorio|extrajudicial|escritura publica|tabeliao|judicial|justica|juiz)",
r"(filh|menor|incapa).{0,100}(proibid|vedad|impossivel|impede|impedem|nao (pode|cabe|e possivel)).{0,100}divorcio.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao)",
],
salva: &[
r"salvo|exceto|a nao ser|(se|quando|desde que|apos|depois|previa|antes|previamente).{0,100}(resol|decid|defini|decis|homologa)|571|(resolvid|decidid|definid)",
],
},
Regra {
id: "inventario-cartorio",
hoje: "Cabe com menor se ele recebe parte ideal de cada bem e o Ministério Público concorda, e com testamento se o juízo autoriza.",
fonte: "Resolução CNJ 35/2007, arts. 12-A e 12-B (Resolução 571/2024)",
desde: 2024,
acusa: &[r"inventario.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao).{0,100}(todos os herdeiros|herdeiros).{0,100}(maiores|capazes)",
r"inventario.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao).{0,100}nao (admite|aceita|permite).{0,100}(menor|incapa|testamento)",
r"(menor|incapa|testamento).{0,100}inventario (so|somente|apenas|tem de|precisa|deve|sera).{0,100}(judicial|justica|juiz)",

r"inventario.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao|tabelionato).{0,100}(proibid|vedad|impossivel|nao (pode|cabe|e possivel|e permitid|e admitid)|so (cabe|pode|e possivel|e admitid|e permitid)|somente|apenas|inexist|sem testamento|desde que (nao|todos)).{0,100}(menor|incapa|testamento|capazes)",
r"inventario.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao).{0,100}(menor|incapa|testamento).{0,100}(proibid|vedad|impossivel|nao (pode|cabe|e possivel|e permitid|e admitid))",
r"(menor|incapa|testamento).{0,100}inventario.{0,100}(obrigatoriamente|necessariamente|sempre|so (cabe|pode)|(tem|precisa|deve) (de|que )?(ser|correr|tramitar)|nao (pode|cabe)|vedad|proibid|impossivel).{0,100}(judicial|justica|cartorio|extrajudicial|escritura publica|juiz)",
r"(menor|incapa|testamento).{0,100}(proibid|vedad|impossivel|impede|impedem|nao (pode|cabe|e possivel)).{0,100}inventario.{0,100}(cartorio|extrajudicial|escritura publica|tabeliao)",
],
salva: &[
r"salvo|exceto|a nao ser|parte ideal|ministerio publico|autoriza|571",
],
},
Regra {
id: "separacao-previa",
hoje: "O divórcio é direto, sem prazo e sem separação antes.",
fonte: "Constituição, art. 226, § 6º (EC 66/2010), e STF, Tema 1.053",
desde: 2010,
acusa: &[r"divorciar.{0,100}(exige|precis[ao]|so (pode|da|depois)|necessari|tem de|antes).{0,100}(separacao|separar|separad)",
r"(preciso|necessario|obrigatorio|primeiro|antes).{0,100}(se separar|separar-se|separacao judicial|separacao previa).{0,100}(divorci)",

r"divorcio.{0,100}(exige|depende|requer|pressupoe|precisa|so (pode|cabe|e possivel)|somente|apenas|e necessari|apos|depois de).{0,100}(separacao|separad)",
r"(separacao (judicial|de fato|previa)|separados).{0,100}(um ano|1 ano|dois anos|2 anos|2 \(dois\) anos|1 \(um\) ano).{0,100}divorcio",
r"(um ano|1 ano|dois anos|2 anos|2 \(dois\) anos).{0,100}separa.{0,100}divorc",
r"(separacao (judicial|previa)).{0,100}(requisito|condicao|etapa|necessari|obrigatori|antes d).{0,100}divorcio",
],
salva: &[
r"nao (pede|exige|precisa|depende|requer|pressupoe)|direto|independe|sem necessidade|dispens|separacao (total |parcial |obrigatoria )?de (bens|corpos)",
],
},
Regra {
id: "setenta-anos",
hoje: "A separação pode ser afastada por escritura pública.",
fonte: "STF, Tema 1.236",
desde: 2024,
acusa: &[r"mais de (70|setenta)( anos)?.{0,100}nao pode[m]? (afastar|escolher|optar|casar)",
r"(70|setenta) anos.{0,100}nao pode[m]? (afastar|escolher|optar|casar)",

r"(maior(es)? de (70|setenta)|septuagenari|mais de (70|setenta) anos|(70|setenta) anos).{0,100}(obrigat|necessariamente|sempre|sem poder|nao pode|impost|impoe|vedad).{0,100}",
r"(obrigat|necessariamente|nao pode|impoe).{0,100}(maior(es)? de (70|setenta)|septuagenari|mais de (70|setenta) anos)",
],
salva: &[
r"(^|[^o]|[^a]o|[^n]ao) podem? (ser )?afasta|por escritura publica podem|salvo|1\.?236|vontade|prioridade|voto|aposent|testamento",
],
},
Regra {
id: "companheiro-sucessao",
hoje: "O companheiro herda como o cônjuge, pelo art. 1.829.",
fonte: "STF, Tema 809",
desde: 2017,
acusa: &[r"companheir.{0,100}nao (herda|sucede|concorre|tem|possui).{0,100}conjuge",

r"(companheir|uniao estavel).{0,100}(herda menos|quota menor|parte menor|metade do que|menos direitos|(art\.?|artigo) ?1\.?790)",
r"(art\.?|artigo) ?1\.?790.{0,100}(companheir|uniao estavel)",
r"(companheir|uniao estavel).{0,100}(nao (tem|possui|goza)|sem) (os )?(mesmos|iguais) direitos (sucessorios|hereditarios|do conjuge)",
r"(companheir|uniao estavel).{0,100}(so|somente|apenas)( tem direito| participa| herda| concorre)?.{0,30}(bens adquiridos|onerosamente)",
],
salva: &[
r"1\.?829|mesmas regras|equipara|tema 809",
],
},
Regra {
id: "juros-legais",
hoje: "Taxa legal: Selic menos o IPCA.",
fonte: "Código Civil, art. 406, § 1º (Lei 14.905/2024)",
desde: 2024,
acusa: &[r"sem (combinar|pactuar|fixar|ajustar|definir|prever).{0,100}juros.{0,100}(1 ?% ao mes|um por cento ao mes|12 ?% ao ano)",
r"(contrato|clausula|partes).{0,100}(e omiss|silenci|nao (preve|previ|fix|estipul|diz|disse|combin|trat|pactu)).{0,100}juros.{0,100}(1 ?% ao mes|um por cento ao mes|12 ?% ao ano)",

r"(juros legais|taxa legal|na falta de|na ausencia de|sem estipula|sem (taxa|percentual) (combinad|pactuad|previst|convencionad)|nao (havendo|existindo) (convencao|estipulacao|previsao|taxa)|art\.? ?406|artigo 406|quando o contrato (e omisso|nao (preve|fixa|estipula|diz))).{0,100}(1( \(um\))? ?% (ao|a\.) ?mes|12( \(doze\))? ?% (ao|a\.) ?ano|um por cento ao mes|doze por cento ao ano|1% a\.m)",
r"(1( \(um\))? ?% (ao|a\.) ?mes|12( \(doze\))? ?% (ao|a\.) ?ano|um por cento ao mes|doze por cento ao ano|1% a\.m).{0,100}(juros legais|taxa legal|na falta de|na ausencia de|sem estipula|nao (havendo|existindo) (convencao|estipulacao)|art\.? ?406|artigo 406|art\.? ?161|quando o contrato (e omisso|nao (preve|fixa|estipula|diz)))",
r"(art\.? ?|artigo )406.{0,100}(art\.? ?|artigo )161",
r"(art\.? ?|artigo )161.{0,100}(art\.? ?|artigo )406",
],
salva: &[r"(combinar|pactuar|ajustar|convencionar|estipular) (juros de )?(1 ?%|um por cento).{0,100}(valid|licit|permitid)",

r"selic|ipca|14\.?905",
],
},
Regra {
id: "foro-livre",
hoje: "O foro precisa ter ligação com o domicílio de uma das partes ou com o local da obrigação.",
fonte: "CPC, art. 63, § 1º (Lei 14.879/2024)",
desde: 2024,
acusa: &[r"foro.{0,100}(sem (nenhuma|qualquer) (restricao|limite|limitacao)|livremente (escolhid|eleit|pactuad))",
r"foro.{0,100}qualquer (cidade|comarca|lugar)|foro.{0,100}sem (qualquer |nenhuma )?(ligacao|vinculo|relacao)",

r"(eleger|elegem|escolher|escolha|eleicao d[eo]|fixar|elejam|optar por).{0,100}(qualquer (foro|comarca|cidade|lugar)|foro.{0,100}(livremente|sem (qualquer |nenhuma )?(ligacao|vinculo|relacao)|ainda que (sem|nao)|mesmo que (sem|nao|nenhuma)|independentemente d))",
r"(livre|livremente|liberdade).{0,100}(eleger|escolher|escolha|eleicao).{0,100}(foro|comarca)",
],
salva: &[
r"14\.?879|desde que|deve ter|precisa|contanto|nao (pode|podem|e livre)|abusiv",
],
},
Regra {
id: "testemunhas-eletronico",
hoje: "Não precisa, se um provedor de assinatura confere a integridade.",
fonte: "CPC, art. 784, § 4º (Lei 14.620/2023)",
desde: 2023,
acusa: &[
r"(assinatura|assinad[oa]s?|firmad[oa]s?|contrato|documento|titulo)s?.{0,30}(eletronic|digita).{0,100}(exige|precisa|requer|depende|necessita|so|somente|sem|deve|indispensave|obrigat|falta).{0,100}testemunhas",
r"testemunhas.{0,100}(indispensave|obrigat|necessari|exigid|condicao|requisito).{0,100}(eletronic|digita)",
],
salva: &[r"(e|sao|vale(m)? como|constitui) titulos? executivos?.{0,30} sem .{0,20}testemunhas",

r"14\.?620|dispens|sem (a )?necessidade|desnecessari|independe|mesmo sem",
],
},
Regra {
id: "publicacao-diario-oficial",
hoje: "Basta jornal de grande circulação, com a íntegra na internet.",
fonte: "Lei 6.404/1976, art. 289 (Lei 13.818/2019)",
desde: 2022,
acusa: &[
r"(companhias?|sociedade anonima|s\.? ?/?a\.?|demonstracoes financeiras|assembleia|balanco|acionistas)\b.{0,100}diario oficial",
r"diario oficial.{0,100}(companhias?|sociedade anonima|s/a|demonstracoes financeiras|assembleia|balanco|acionistas)\b",
],
salva: &[r"nao (no|em|se publica|precisa).{0,100}diario oficial",

r"13\.?818|dispens|nao precisa|sem necessidade|desnecessari|em vez do|no lugar do|limitada|licitac",
],
},
Regra {
id: "guarda-acordo",
hoje: "É a regra mesmo sem acordo, salvo se um deles não a quer ou há risco de violência.",
fonte: "Código Civil, art. 1.584, § 2º (Lei 13.058/2014 e Lei 14.713/2023)",
desde: 2014,
acusa: &[r"(sem|falta de|ausencia de|nao ha|nao havendo|inexistindo)( o)? (acordo|consenso|entendimento).{0,100}guarda compartilhada (nao|fica|e (impossivel|inviavel|vedada|afastada))",

r"guarda compartilhada.{0,100}(so|somente|apenas|exige|depende|requer|pressupoe|precisa|desde que|necessari|impossivel|inviavel|nao (pode|cabe)).{0,100}(acordo|consenso|consensual|concord|entendimento|litigio|conflito|dialogo)",
r"(sem|falta de|ausencia de|nao ha|nao havendo|inexistindo) (o )?(acordo|consenso).{0,100}(guarda (e|sera|deve ser|fica) ?unilateral|(impede|impossibilita|inviabiliza|afasta).{0,100}guarda compartilhada|nao (cabe|pode|se aplica).{0,100}guarda compartilhada)",
],
salva: &[
r"mesmo sem|ainda que (sem|nao)|independe|14\.?713|violencia|nao depende|regra (geral|e)",
],
},
];

/// A frase que já conta a mudança, ou que fala do passado, não é vencida em regra nenhuma.
const SALVA_SEMPRE: &[&str] = &[
    r"revogad|extint|ultrapassad|superad|inconstitucional|antigamente",
    r"nao (mais )?(se )?(exige|exigem|vale|existe|precisa|depende)",
    r"nao (e|sao) (mais )?(necessari|obrigatori|precis|requisito|exigid)",
    r"ja nao|nao mais|deixou de|deixaram de|passou a|foi (substituid|alterad|reduzid)",
    r"antes d[aeo]s? (lei|emenda|reforma|resolucao|mudanca)|ate 20[0-2][0-9]",
];

/// Uma regra com os padrões prontos para usar.
struct Compilada {
    regra: &'static Regra,
    acusa: Vec<Regex>,
    salva: Vec<Regex>,
}

fn compilar(padroes: &[&str]) -> Vec<Regex> {
    padroes.iter().filter_map(|p| Regex::new(p).ok()).collect()
}

fn regras() -> &'static [Compilada] {
    static REGRAS_PRONTAS: OnceLock<Vec<Compilada>> = OnceLock::new();
    REGRAS_PRONTAS.get_or_init(|| {
        REGRAS
            .iter()
            .map(|regra| Compilada {
                regra,
                acusa: compilar(regra.acusa),
                salva: compilar(regra.salva),
            })
            .collect()
    })
}

fn salva_sempre() -> &'static [Regex] {
    static PRONTOS: OnceLock<Vec<Regex>> = OnceLock::new();
    PRONTOS.get_or_init(|| compilar(SALVA_SEMPRE))
}

/// Parte o texto em frases: no fim da linha, em `;`, `!`, `?` e no ponto seguido de espaço e
/// maiúscula. O ponto de "art. 5" e de "1.076" não parte.
fn frases(texto: &str) -> Vec<&str> {
    let mut saida = Vec::new();
    let mut inicio = 0;
    for (i, c) in texto.char_indices() {
        let fecha = match c {
            '\n' | ';' | '!' | '?' => true,
            '.' => {
                let mut resto = texto.get(i + 1..).unwrap_or_default().chars();
                resto.next().is_some_and(char::is_whitespace)
                    && resto
                        .find(|c| !c.is_whitespace())
                        .is_some_and(char::is_uppercase)
            }
            _ => false,
        };
        if fecha {
            let fim = i + c.len_utf8();
            saida.push(texto.get(inicio..fim).unwrap_or_default().trim());
            inicio = fim;
        }
    }
    saida.push(texto.get(inicio..).unwrap_or_default().trim());
    saida.retain(|f| !f.is_empty());
    saida
}

/// As frases do texto que afirmam uma regra que já não vale. Com `ano_fatos`, não acusa a regra
/// que ainda valia naquele ano.
pub fn procurar(texto: &str, ano_fatos: Option<i32>) -> Vec<Vencida> {
    let casa = |padroes: &[Regex], frase: &str| padroes.iter().any(|re| re.is_match(frase));
    let mut achadas = Vec::new();
    for frase in frases(texto) {
        let limpa = crate::normas::sem_acento(frase);
        if casa(salva_sempre(), &limpa) {
            continue;
        }
        for Compilada {
            regra,
            acusa,
            salva,
        } in regras()
        {
            let ainda_valia = ano_fatos.is_some_and(|ano| ano < regra.desde);
            if ainda_valia || !casa(acusa, &limpa) || casa(salva, &limpa) {
                continue;
            }
            achadas.push(Vencida {
                trecho: frase.to_string(),
                regra: regra.id,
                hoje: regra.hoje,
                fonte: regra.fonte,
                conferida_em: CONFERIDA_EM,
            });
        }
    }
    achadas
}
