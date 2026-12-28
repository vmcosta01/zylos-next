//! Os nomes dos arquivos na memória, num texto corrido, para varrer 1 milhão deles de uma vez.

use super::procura::{normalizar, ordenar, ruidosa, Achado, Procura};
use memchr::memmem::Finder;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Empatados demais: basta montar o caminho destes, os mais bem colocados.
const MAX_CANDIDATOS: usize = 20_000;
/// Abaixo disto não vale a pena refazer os vetores para tirar os mortos.
const MIN_PARA_COMPACTAR: usize = 10_000;

/// O id do NTFS já vem sem repetição: basta espalhar os bits. O resumo padrão do Rust, feito para
/// chaves que um estranho escolhe, deixa a busca mais lenta.
#[derive(Default)]
pub(super) struct EspalhaId(u64);

impl Hasher for EspalhaId {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u64(byte.into());
        }
    }
    fn write_u64(&mut self, id: u64) {
        let misturado = (self.0 ^ id).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = misturado ^ (misturado >> 32);
    }
}

pub(super) type PorId<V> = HashMap<u64, V, BuildHasherDefault<EspalhaId>>;

/// Um item da lista de uma pasta.
#[derive(Debug)]
pub(super) struct ItemLido {
    pub(super) id: u64,
    pub(super) nome: String,
    pub(super) pasta: bool,
    /// Link simbólico ou junção: o que há "dentro" mora em outro lugar.
    #[cfg_attr(
        not(windows),
        expect(dead_code, reason = "só o Windows monta o índice")
    )]
    pub(super) link: bool,
}

struct Item {
    id: u64,
    pai: u64,
    inicio_corrido: u32,
    inicio_nome: u32,
    tamanho_nome: u16,
    pasta: bool,
}

/// Onde uma pasta fica em relação à base da busca.
#[derive(Clone, Copy)]
struct Lugar {
    ruidoso: bool,
    /// Quantas pastas há entre a base e o que está aqui dentro.
    fundo: usize,
}

/// Trocar ou tirar um item só mexe em `onde`: o antigo fica morto em `itens`, até compactar.
#[derive(Default)]
pub(crate) struct Indice {
    /// Os nomes normalizados, cada um seguido de `\0`, na ordem de `itens`.
    corrido: String,
    /// Os nomes como estão no disco.
    nomes: String,
    itens: Vec<Item>,
    /// Do id para a posição em `itens`.
    onde: PorId<u32>,
}

impl Indice {
    /// Põe ou substitui o item `id`. O que não couber em 4 GB de nomes fica de fora.
    pub(crate) fn por(&mut self, id: u64, pai: u64, nome: &str, pasta: bool) {
        let igual = |&posicao: &u32| {
            let item = &self.itens[posicao as usize];
            item.pai == pai && item.pasta == pasta && self.nome(item) == nome
        };
        if self.onde.get(&id).is_some_and(igual) {
            return;
        }
        let normalizado = normalizar(nome);
        let (Ok(inicio_corrido), Ok(inicio_nome), Ok(tamanho_nome), Ok(posicao)) = (
            u32::try_from(self.corrido.len()),
            u32::try_from(self.nomes.len()),
            u16::try_from(nome.len()),
            u32::try_from(self.itens.len()),
        ) else {
            return;
        };
        self.corrido.push_str(&normalizado);
        self.corrido.push('\0');
        self.nomes.push_str(nome);
        self.itens.push(Item {
            id,
            pai,
            inicio_corrido,
            inicio_nome,
            tamanho_nome,
            pasta,
        });
        self.onde.insert(id, posicao);
        if self.itens.len() > MIN_PARA_COMPACTAR && self.onde.len() < self.itens.len() / 2 {
            self.compactar();
        }
    }

    pub(crate) fn tirar(&mut self, id: u64) {
        self.onde.remove(&id);
    }

    pub(crate) fn conhece(&self, id: u64) -> bool {
        self.onde.contains_key(&id)
    }

    /// Atualiza as pastas que foram lidas de novo: entra o que há nelas e sai o que não está mais
    /// em nenhuma.
    pub(super) fn trocar_conteudo(&mut self, lidas: &PorId<Vec<ItemLido>>) {
        for (&pasta, itens) in lidas {
            for item in itens {
                self.por(item.id, pasta, &item.nome, item.pasta);
            }
        }
        let presentes: PorId<()> = lidas.values().flatten().map(|i| (i.id, ())).collect();
        for posicao in 0..self.itens.len() {
            let Item { id, pai, .. } = self.itens[posicao];
            if lidas.contains_key(&pai) && !presentes.contains_key(&id) && self.vivo(posicao) {
                self.tirar(id);
            }
        }
    }

    fn compactar(&mut self) {
        let velho = std::mem::take(self);
        for (posicao, item) in velho.itens.iter().enumerate() {
            if velho.vivo(posicao) {
                self.por(item.id, item.pai, velho.nome(item), item.pasta);
            }
        }
    }

    /// Os itens abaixo de `base` (sem ela) que casam, no máximo `teto`, os melhores primeiro; e
    /// quantos casaram ao todo.
    pub(crate) fn buscar(&self, base: u64, procura: &Procura, teto: usize) -> (Vec<Achado>, usize) {
        let mut lugares = PorId::from_iter([(
            base,
            Some(Lugar {
                ruidoso: false,
                fundo: 0,
            }),
        )]);
        let mut candidatos = Vec::new();
        for posicao in self.posicoes_com(procura.maior_trecho()) {
            let nome = self.nome_normalizado(posicao);
            if !procura.casa_normalizado(nome) || !self.vivo(posicao) {
                continue;
            }
            let item = &self.itens[posicao];
            let Some(lugar) = self
                .lugar(item.pai, &mut lugares)
                .filter(|_| item.id != base)
            else {
                continue;
            };
            let ruidoso = lugar.ruidoso || ruidosa(self.nome(item));
            candidatos.push((ruidoso, procura.semelhanca(nome), lugar.fundo, posicao));
        }
        let total = candidatos.len();
        if total > MAX_CANDIDATOS {
            candidatos.select_nth_unstable(MAX_CANDIDATOS);
            candidatos.truncate(MAX_CANDIDATOS);
        }
        let mut achados: Vec<Achado> = candidatos
            .into_iter()
            .map(|(.., posicao)| self.achado(&self.itens[posicao], base))
            .collect();
        ordenar(&mut achados, procura);
        achados.truncate(teto);
        (achados, total)
    }

    /// As posições dos nomes que contêm o trecho, cada uma só uma vez.
    fn posicoes_com(&self, trecho: &str) -> Vec<usize> {
        if trecho.is_empty() {
            return (0..self.itens.len()).collect();
        }
        let buscador = Finder::new(trecho);
        let mut posicoes = Vec::new();
        let mut de = 0;
        let mut proxima = 0;
        while let Some(distancia) = buscador.find(&self.corrido.as_bytes()[de..]) {
            let posicao = self.posicao_do_byte(de + distancia, proxima);
            posicoes.push(posicao);
            proxima = posicao + 1;
            de = self.fim_corrido(posicao);
        }
        posicoes
    }

    /// O item cujo nome contém o byte, dado que ele não está antes de `minima`. Os saltos que
    /// dobram valem a pena porque, numa palavra comum, o próximo achado está logo adiante.
    fn posicao_do_byte(&self, byte: usize, minima: usize) -> usize {
        let comeca_ate = |item: &Item| item.inicio_corrido as usize <= byte;
        let mut inicio = minima;
        let mut salto = 1;
        while self.itens.get(inicio + salto).is_some_and(comeca_ate) {
            inicio += salto;
            salto *= 2;
        }
        let fim = (inicio + salto).min(self.itens.len());
        inicio + self.itens[inicio..fim].partition_point(comeca_ate) - 1
    }

    /// Sobe da pasta até a base; `None` quando não chega nela. Guarda a resposta de cada pasta do
    /// caminho, para 1 milhão de arquivos não subirem tudo de novo.
    fn lugar(&self, pasta: u64, lugares: &mut PorId<Option<Lugar>>) -> Option<Lugar> {
        let mut subida = Vec::new();
        let mut atual = pasta;
        let mut lugar = loop {
            if let Some(lugar) = lugares.get(&atual) {
                break *lugar;
            }
            // Vale "fora" até prova em contrário: assim um ciclo (a raiz do NTFS é mãe de si
            // mesma) termina aqui.
            lugares.insert(atual, None);
            let Some(&posicao) = self.onde.get(&atual) else {
                break None;
            };
            let item = &self.itens[posicao as usize];
            subida.push(item);
            atual = item.pai;
        };
        for item in subida.into_iter().rev() {
            lugar = lugar.map(|acima| Lugar {
                ruidoso: acima.ruidoso || ruidosa(self.nome(item)),
                fundo: acima.fundo + 1,
            });
            lugares.insert(item.id, lugar);
        }
        lugar
    }

    /// Só para item que `lugar` já disse estar abaixo da base.
    fn achado(&self, item: &Item, base: u64) -> Achado {
        let mut partes = vec![self.nome(item)];
        let mut pai = item.pai;
        while let Some(&posicao) = self.onde.get(&pai).filter(|_| pai != base) {
            let pasta = &self.itens[posicao as usize];
            partes.push(self.nome(pasta));
            pai = pasta.pai;
        }
        partes.reverse();
        Achado {
            caminho: partes.join("/"),
            pasta: item.pasta,
        }
    }

    fn vivo(&self, posicao: usize) -> bool {
        self.onde
            .get(&self.itens[posicao].id)
            .is_some_and(|&viva| viva as usize == posicao)
    }

    fn nome(&self, item: &Item) -> &str {
        let inicio = item.inicio_nome as usize;
        &self.nomes[inicio..inicio + usize::from(item.tamanho_nome)]
    }

    fn nome_normalizado(&self, posicao: usize) -> &str {
        &self.corrido[self.itens[posicao].inicio_corrido as usize..self.fim_corrido(posicao) - 1]
    }

    /// Logo depois do `\0` que fecha o nome.
    fn fim_corrido(&self, posicao: usize) -> usize {
        self.itens
            .get(posicao + 1)
            .map_or(self.corrido.len(), |item| item.inicio_corrido as usize)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Instant;

    const RAIZ: u64 = 5;

    /// `casos/2026/recurso.txt`, `casos/recurso.txt` e `fotos/recurso.txt`, com a raiz do NTFS,
    /// que é mãe de si mesma.
    fn indice() -> Indice {
        let mut indice = Indice::default();
        indice.por(12, 11, "recurso.txt", false);
        indice.por(RAIZ, RAIZ, ".", true);
        indice.por(10, RAIZ, "casos", true);
        indice.por(11, 10, "2026", true);
        indice.por(13, 10, "recurso.txt", false);
        indice.por(20, RAIZ, "fotos", true);
        indice.por(21, 20, "recurso.txt", false);
        indice
    }

    fn caminhos(indice: &Indice, base: u64, texto: &str) -> Vec<String> {
        let (achados, total) = indice.buscar(base, &Procura::nova(texto).unwrap(), 100);
        assert_eq!(achados.len(), total);
        achados.into_iter().map(|achado| achado.caminho).collect()
    }

    #[test]
    fn pasta_lida_de_novo_troca_so_o_que_ha_nela() {
        let mut indice = indice();
        let lido = |id, nome: &str| ItemLido {
            id,
            nome: nome.to_owned(),
            pasta: false,
            link: false,
        };
        // O recurso de `casos` vai para `fotos`, onde o de antes foi apagado; `2026` ganha um.
        indice.trocar_conteudo(&PorId::from_iter([
            (20, vec![lido(13, "recurso.txt")]),
            (
                11,
                vec![lido(12, "recurso.txt"), lido(14, "recurso novo.txt")],
            ),
        ]));
        // `casos` ainda cita, na memória, o recurso que saiu dela.
        indice.trocar_conteudo(&PorId::from_iter([(10, vec![])]));
        assert_eq!(caminhos(&indice, RAIZ, "recurso"), ["fotos/recurso.txt"]);
        assert!(!indice.conhece(21) && !indice.conhece(11));
    }

    #[test]
    fn so_acha_abaixo_da_base_com_o_caminho_a_partir_dela() {
        let indice = indice();
        assert_eq!(
            caminhos(&indice, 10, "recurso"),
            ["recurso.txt", "2026/recurso.txt"]
        );
        assert_eq!(
            caminhos(&indice, RAIZ, "rec*"),
            [
                "casos/recurso.txt",
                "fotos/recurso.txt",
                "casos/2026/recurso.txt"
            ]
        );
        assert_eq!(caminhos(&indice, 10, "casos"), [""; 0]);
        assert_eq!(caminhos(&indice, 10, "????"), ["2026"]);
    }

    #[test]
    fn renomear_a_pasta_muda_o_caminho_do_que_esta_nela() {
        let mut indice = indice();
        indice.por(11, 20, "de 2026", true);
        assert_eq!(
            caminhos(&indice, 20, "recurso"),
            ["recurso.txt", "de 2026/recurso.txt"]
        );
        assert_eq!(caminhos(&indice, RAIZ, "2026"), ["fotos/de 2026"]);
    }

    #[test]
    fn tirado_some_e_o_que_ficou_sem_pasta_tambem() {
        let mut indice = indice();
        indice.tirar(13);
        indice.tirar(11);
        assert_eq!(caminhos(&indice, 10, "recurso"), [""; 0]);
    }

    #[test]
    fn ciclo_e_pasta_desconhecida_ficam_fora() {
        let mut indice = indice();
        indice.por(30, 31, "a", true);
        indice.por(31, 30, "b", true);
        indice.por(32, 31, "perdido 1", false);
        indice.por(33, 99, "perdido 2", false);
        assert_eq!(caminhos(&indice, RAIZ, "perdido"), [""; 0]);
    }

    #[test]
    fn o_teto_corta_a_lista_e_nao_o_total() {
        let mut indice = indice();
        for id in 100..30_100 {
            indice.por(id, 20, &format!("item {id}"), false);
        }
        indice.por(50_000, RAIZ, "item", false);
        let (achados, total) = indice.buscar(RAIZ, &Procura::nova("item").unwrap(), 2);
        assert_eq!(total, 30_001);
        assert_eq!(achados[0].caminho, "item");
        assert_eq!(achados[1].caminho, "fotos/item 100");
    }

    #[test]
    fn trocar_o_nome_muitas_vezes_nao_enche_a_memoria() {
        let mut indice = indice();
        for vez in 0..50_000 {
            indice.por(13, 10, &format!("versao {vez}"), false);
        }
        assert!(indice.itens.len() <= MIN_PARA_COMPACTAR + 1);
        assert_eq!(caminhos(&indice, 10, "versao"), ["versao 49999"]);
        assert_eq!(caminhos(&indice, 20, "recurso"), ["recurso.txt"]);
    }

    #[test]
    #[ignore = "medida de 1 milhão: rode com --release -- --ignored"]
    fn um_milhao_de_arquivos_em_menos_de_200_ms() {
        let palavras = ["contrato", "relatório", "foto", "nota", "petição", "vídeo"];
        let palavra = |n: u64| palavras[(n % 6) as usize];
        let comeco = Instant::now();
        let mut indice = Indice::default();
        // 50 mil pastas, cada uma dentro de outra, com 19 arquivos cada.
        for pasta in 0..50_000_u64 {
            let pai = if pasta < 100 {
                RAIZ
            } else {
                1_000 + pasta / 10
            };
            indice.por(1_000 + pasta, pai, &format!("Pasta {pasta}"), true);
        }
        for arquivo in 0..950_000_u64 {
            let nome = format!(
                "{} {} {arquivo}.docx",
                palavra(arquivo),
                palavra(arquivo / 7)
            );
            indice.por(1_000_000 + arquivo, 1_000 + arquivo % 50_000, &nome, false);
        }
        println!("montar: {:?}", comeco.elapsed());

        let textos = [
            "contrato",
            "94999",
            "nada disso",
            "foto nota",
            "*9.docx",
            "docx",
            "a",
        ];
        for texto in textos {
            let procura = Procura::nova(texto).unwrap();
            let mut tempos: Vec<_> = (0..30)
                .map(|_| {
                    let comeco = Instant::now();
                    std::hint::black_box(indice.buscar(RAIZ, &procura, 200));
                    comeco.elapsed()
                })
                .collect();
            tempos.sort_unstable();
            let total = indice.buscar(RAIZ, &procura, 200).1;
            println!(
                "{texto}: {total} achados, p50 {:?}, p95 {:?}",
                tempos[15], tempos[28]
            );
            assert!(tempos[28].as_millis() < 200, "{texto}: {:?}", tempos[28]);
        }
    }
}
