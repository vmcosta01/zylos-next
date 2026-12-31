//! Os nomes dos arquivos na memória, num texto corrido, para varrer 1 milhão deles de uma vez.

use super::procura::{normalizar, ordenar, ruidosa, Achado, Procura, Semelhanca};
use memchr::memmem::Finder;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::num::NonZeroU32;
use std::ops::Range;

/// Empatados demais: basta montar o caminho destes, os mais bem colocados.
const MAX_CANDIDATOS: usize = 20_000;
/// Abaixo disto não vale a pena refazer os vetores para tirar os mortos.
const MIN_PARA_COMPACTAR: usize = 10_000;
/// Com menos itens que isto, abrir outra thread demora mais do que ajuda.
const MIN_POR_THREAD: usize = 50_000;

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

/// Uma posição em `itens`, mais um: assim `Option` não ocupa espaço a mais.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Posicao(NonZeroU32);

impl Posicao {
    fn nova(indice: usize) -> Option<Self> {
        let mais_um = u32::try_from(indice).ok()?.checked_add(1)?;
        NonZeroU32::new(mais_um).map(Self)
    }

    fn indice(self) -> usize {
        self.0.get() as usize - 1
    }
}

struct Item {
    id: u64,
    /// O lugar da pasta mãe em `casas`.
    mae: u32,
    /// O item que entrou antes dele na mesma pasta.
    irmao: Option<Posicao>,
    inicio_corrido: u32,
    inicio_nome: u32,
    tamanho_nome: u16,
    pasta: bool,
    ruidoso: bool,
    vivo: bool,
}

/// Uma pasta, no mesmo lugar de `casas` mesmo que mude de nome ou de mãe. Também há uma para mãe
/// citada por um item e ainda não vista.
#[derive(Default)]
struct Casa {
    /// `None` enquanto o item da própria pasta não é conhecido.
    item: Option<Posicao>,
    mae: u32,
    ruidosa: bool,
    /// O último item que entrou nela; os outros vêm por `irmao`.
    filho: Option<Posicao>,
}

/// Onde uma pasta fica em relação à base da busca.
#[derive(Clone, Copy)]
enum Lugar {
    NaoVisto,
    Fora,
    Dentro {
        ruidoso: bool,
        /// Quantas pastas há entre a base e o que está aqui dentro.
        fundo: u32,
    },
}

/// Trocar ou tirar um item só o marca como morto: ele fica em `itens` até compactar.
#[derive(Default)]
pub(crate) struct Indice {
    /// Os nomes normalizados, cada um seguido de `\0`, na ordem de `itens`.
    corrido: String,
    /// Os nomes como estão no disco.
    nomes: String,
    itens: Vec<Item>,
    casas: Vec<Casa>,
    /// Do id para a posição do item vivo.
    onde: PorId<Posicao>,
    /// Do id de uma pasta para o lugar dela em `casas`.
    casa_do_id: PorId<u32>,
}

impl Indice {
    /// Põe ou substitui o item `id`. O que não couber em 4 GB de nomes fica de fora.
    pub(crate) fn por(&mut self, id: u64, pai: u64, nome: &str, pasta: bool) {
        let antigo = self.onde.get(&id).copied();
        let igual = |posicao: Posicao| {
            let item = &self.itens[posicao.indice()];
            item.pasta == pasta
                && self.nome(item) == nome
                && self.casa_do_id.get(&pai) == Some(&item.mae)
        };
        if antigo.is_some_and(igual) {
            return;
        }
        let normalizado = normalizar(nome);
        let (Ok(inicio_corrido), Ok(inicio_nome), Ok(tamanho_nome), Some(posicao), Ok(_)) = (
            u32::try_from(self.corrido.len()),
            u32::try_from(self.nomes.len()),
            u16::try_from(nome.len()),
            Posicao::nova(self.itens.len()),
            // Um item acrescenta no máximo duas casas: a dele e a da mãe.
            u32::try_from(self.casas.len() + 2),
        ) else {
            return;
        };
        self.tirar(id);
        self.corrido.push_str(&normalizado);
        self.corrido.push('\0');
        self.nomes.push_str(nome);
        let mae = self.casa(pai);
        let ruidoso = ruidosa(nome);
        let irmao = self.casas[mae as usize].filho.replace(posicao);
        self.itens.push(Item {
            id,
            mae,
            irmao,
            inicio_corrido,
            inicio_nome,
            tamanho_nome,
            pasta,
            ruidoso,
            vivo: true,
        });
        self.onde.insert(id, posicao);
        if pasta {
            let casa = self.casa(id) as usize;
            self.casas[casa].item = Some(posicao);
            self.casas[casa].mae = mae;
            self.casas[casa].ruidosa = ruidoso;
        }
        if self.itens.len() > MIN_PARA_COMPACTAR && self.onde.len() < self.itens.len() / 2 {
            self.compactar();
        }
    }

    pub(crate) fn tirar(&mut self, id: u64) {
        let Some(posicao) = self.onde.remove(&id) else {
            return;
        };
        let item = &mut self.itens[posicao.indice()];
        item.vivo = false;
        if item.pasta {
            let casa = self.casa(id) as usize;
            self.casas[casa].item = None;
        }
    }

    pub(crate) fn conhece(&self, id: u64) -> bool {
        self.onde.contains_key(&id)
    }

    fn casa(&mut self, id: u64) -> u32 {
        let nova = self.casas.len() as u32;
        let casa = *self.casa_do_id.entry(id).or_insert(nova);
        if casa == nova {
            self.casas.push(Casa::default());
        }
        casa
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
        for pasta in lidas.keys() {
            let Some(&casa) = self.casa_do_id.get(pasta) else {
                continue;
            };
            // Refaz a corrente dos filhos sem os mortos: numa pasta que muda o tempo todo, eles
            // seriam cada vez mais.
            let mut proximo = self.casas[casa as usize].filho.take();
            while let Some(posicao) = proximo {
                let item = &self.itens[posicao.indice()];
                proximo = item.irmao;
                if !item.vivo {
                    continue;
                }
                let id = item.id;
                if presentes.contains_key(&id) {
                    let irmao = self.casas[casa as usize].filho.replace(posicao);
                    self.itens[posicao.indice()].irmao = irmao;
                } else {
                    self.tirar(id);
                }
            }
        }
    }

    fn compactar(&mut self) {
        let velho = std::mem::take(self);
        // A mãe vem pelo lugar em `casas`: falta o caminho de volta para o id.
        let mut ids = vec![0; velho.casas.len()];
        for (&id, &casa) in &velho.casa_do_id {
            ids[casa as usize] = id;
        }
        for item in velho.itens.iter().filter(|item| item.vivo) {
            self.por(
                item.id,
                ids[item.mae as usize],
                velho.nome(item),
                item.pasta,
            );
        }
    }

    /// Os itens abaixo de `base` (sem ela) que casam, no máximo `teto`, os melhores primeiro; e
    /// quantos casaram ao todo.
    pub(crate) fn buscar(&self, base: u64, procura: &Procura, teto: usize) -> (Vec<Achado>, usize) {
        let Some(&base) = self.casa_do_id.get(&base) else {
            return (Vec::new(), 0);
        };
        let lugares = self.lugares(base);
        let nucleos = std::thread::available_parallelism().map_or(1, usize::from);
        let parte = self.itens.len().div_ceil(nucleos).max(MIN_POR_THREAD);
        let partes: Vec<Melhores> = std::thread::scope(|escopo| {
            let threads: Vec<_> = (0..self.itens.len())
                .step_by(parte)
                .skip(1)
                .map(|inicio| {
                    let faixa = inicio..self.itens.len().min(inicio + parte);
                    escopo.spawn(|| self.melhores(faixa, base, &lugares, procura))
                })
                .collect();
            let primeira = self.melhores(0..self.itens.len().min(parte), base, &lugares, procura);
            let outras = threads.into_iter().map(|thread| {
                thread
                    .join()
                    .unwrap_or_else(|panico| std::panic::resume_unwind(panico))
            });
            std::iter::once(primeira).chain(outras).collect()
        });
        let mut melhores = Melhores::default();
        for parte in partes {
            melhores.total += parte.total;
            melhores.candidatos.extend(parte.candidatos);
        }
        melhores.cortar();
        let mut candidatos = melhores.candidatos;
        // O caminho só desempata: quem perde do último que cabe não precisa dele.
        if teto > 0 && candidatos.len() > teto {
            let ultimo = candidatos.select_nth_unstable(teto - 1).1.nota;
            candidatos.retain(|candidato| candidato.nota <= ultimo);
        }
        let mut achados: Vec<Achado> = candidatos
            .into_iter()
            .map(|candidato| self.achado(&self.itens[candidato.posicao], base))
            .collect();
        ordenar(&mut achados, procura);
        achados.truncate(teto);
        (achados, melhores.total)
    }

    /// Os itens da faixa que casam e estão abaixo da base.
    fn melhores(
        &self,
        faixa: Range<usize>,
        base: u32,
        lugares: &[Lugar],
        procura: &Procura,
    ) -> Melhores {
        let mut melhores = Melhores::default();
        let da_base = self.casas[base as usize].item;
        self.cada_com(procura.maior_trecho(), faixa, |posicao| {
            let item = &self.itens[posicao];
            let Lugar::Dentro { ruidoso, fundo } = lugares[item.mae as usize] else {
                return;
            };
            if !item.vivo || da_base.is_some_and(|base| base.indice() == posicao) {
                return;
            }
            let nome = self.nome_normalizado(posicao);
            if !procura.basta_o_trecho() && !procura.casa_normalizado(nome) {
                return;
            }
            melhores.por(Candidato {
                nota: (ruidoso || item.ruidoso, procura.semelhanca(nome), fundo),
                posicao,
            });
        });
        melhores
    }

    /// As posições dos nomes da faixa que contêm o trecho, cada uma só uma vez.
    fn cada_com(&self, trecho: &str, faixa: Range<usize>, mut fazer: impl FnMut(usize)) {
        if trecho.is_empty() {
            return faixa.for_each(fazer);
        }
        if faixa.is_empty() {
            return;
        }
        let corrido = &self.corrido.as_bytes()[..self.fim_corrido(faixa.end - 1)];
        let buscador = Finder::new(trecho);
        let mut de = self.itens[faixa.start].inicio_corrido as usize;
        let mut proxima = faixa.start;
        while let Some(distancia) = buscador.find(&corrido[de..]) {
            let posicao = self.posicao_do_byte(de + distancia, proxima);
            fazer(posicao);
            proxima = posicao + 1;
            de = self.fim_corrido(posicao);
        }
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

    /// Onde cada pasta de `casas` fica. Sobe de cada uma até a base ou até outra já resolvida.
    fn lugares(&self, base: u32) -> Vec<Lugar> {
        let mut lugares = vec![Lugar::NaoVisto; self.casas.len()];
        lugares[base as usize] = Lugar::Dentro {
            ruidoso: false,
            fundo: 0,
        };
        let mut subida = Vec::new();
        for casa in 0..self.casas.len() {
            let mut atual = casa;
            while matches!(lugares[atual], Lugar::NaoVisto) {
                // Vale "fora" até prova em contrário: assim um ciclo (a raiz do NTFS é mãe de si
                // mesma) termina aqui.
                lugares[atual] = Lugar::Fora;
                if self.casas[atual].item.is_none() {
                    break;
                }
                subida.push(atual);
                atual = self.casas[atual].mae as usize;
            }
            let mut lugar = lugares[atual];
            for casa in subida.drain(..).rev() {
                if let Lugar::Dentro { ruidoso, fundo } = &mut lugar {
                    *ruidoso |= self.casas[casa].ruidosa;
                    *fundo += 1;
                }
                lugares[casa] = lugar;
            }
        }
        lugares
    }

    /// Só para item que `lugares` já disse estar abaixo da base.
    fn achado(&self, item: &Item, base: u32) -> Achado {
        let mut partes = vec![self.nome(item)];
        let mut mae = item.mae;
        while let Some(posicao) = self.casas[mae as usize].item.filter(|_| mae != base) {
            let pasta = &self.itens[posicao.indice()];
            partes.push(self.nome(pasta));
            mae = pasta.mae;
        }
        partes.reverse();
        Achado {
            caminho: partes.join("/"),
            pasta: item.pasta,
        }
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

/// O menor é o melhor; `posicao` só desempata.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Candidato {
    /// Em pasta ruidosa, semelhança do nome e fundura: a ordem de `ordenar`, antes do caminho.
    nota: (bool, Semelhanca, u32),
    posicao: usize,
}

#[derive(Default)]
struct Melhores {
    candidatos: Vec<Candidato>,
    total: usize,
}

impl Melhores {
    fn por(&mut self, candidato: Candidato) {
        self.total += 1;
        self.candidatos.push(candidato);
        if self.candidatos.len() >= 2 * MAX_CANDIDATOS {
            self.cortar();
        }
    }

    fn cortar(&mut self) {
        if self.candidatos.len() > MAX_CANDIDATOS {
            self.candidatos.select_nth_unstable(MAX_CANDIDATOS);
            self.candidatos.truncate(MAX_CANDIDATOS);
        }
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

    /// O que o índice deve saber: de cada id, a mãe, o nome e se é pasta.
    type Modelo = std::collections::BTreeMap<u64, (u64, String, bool)>;

    /// Os caminhos abaixo da raiz cujo nome contém o texto, achados sem índice nenhum.
    fn pelo_modelo(modelo: &Modelo, texto: &str) -> Vec<String> {
        let caminho = |id: u64| {
            let (mut mae, nome, _) = &modelo[&id];
            let mut partes = vec![nome.as_str()];
            while mae != RAIZ {
                let (avo, pasta, true) = modelo.get(&mae)? else {
                    return None;
                };
                partes.push(pasta);
                mae = *avo;
                if partes.len() > 210 {
                    return None;
                }
            }
            partes.reverse();
            Some(partes.join("/"))
        };
        let casam = modelo
            .iter()
            .filter(|(_, (_, nome, _))| nome.contains(texto));
        let mut caminhos: Vec<_> = casam.filter_map(|(&id, _)| caminho(id)).collect();
        caminhos.sort();
        caminhos
    }

    /// Milhares de mudanças ao acaso (sempre as mesmas), com itens para várias threads.
    #[test]
    fn mudancas_ao_acaso_dao_o_mesmo_que_procurar_sem_indice() {
        let mut semente = 7_u64;
        let mut ao_acaso = move |ate: u64| {
            semente = semente
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (semente >> 33) % ate
        };
        let mut indice = Indice::default();
        let mut modelo = Modelo::new();
        indice.por(RAIZ, RAIZ, ".", true);
        // Do 10 ao 209 são pastas, quase sempre; o resto, arquivos.
        for id in (10..2 * MIN_POR_THREAD as u64).chain((0..3_000).map(|_| 0)) {
            let id = if id == 0 { 10 + ao_acaso(400) } else { id };
            if ao_acaso(8) == 0 {
                indice.tirar(id);
                modelo.remove(&id);
                continue;
            }
            let mae = match ao_acaso(210) {
                acaso @ 10.. => acaso,
                _ => RAIZ,
            };
            let nome = format!("n{}", ao_acaso(5_000));
            let pasta = id < 210 && ao_acaso(20) > 0;
            indice.por(id, mae, &nome, pasta);
            modelo.insert(id, (mae, nome, pasta));
        }
        for _ in 0..50 {
            // Relê duas pastas: some um pedaço de cada uma e um arquivo passa de uma para a outra.
            let pastas = [10 + ao_acaso(100), 110 + ao_acaso(100)];
            modelo.retain(|_, (mae, ..)| !pastas.contains(mae) || ao_acaso(4) > 0);
            let de_uma = modelo.iter_mut().find(|(_, (mae, ..))| *mae == pastas[0]);
            if let Some((_, (mae, ..))) = de_uma {
                *mae = pastas[1];
            }
            let conteudo = |pasta| {
                let dela = modelo.iter().filter(move |(_, (mae, ..))| *mae == pasta);
                dela.map(|(&id, (_, nome, pasta))| ItemLido {
                    id,
                    nome: nome.clone(),
                    pasta: *pasta,
                    link: false,
                })
                .collect()
            };
            indice.trocar_conteudo(&PorId::from_iter(pastas.map(|p| (p, conteudo(p)))));
        }
        for texto in ["n12", "n4999", "n"] {
            let procura = Procura::nova(texto).unwrap();
            let (achados, total) = indice.buscar(RAIZ, &procura, MAX_CANDIDATOS);
            let mut achados: Vec<_> = achados.into_iter().map(|a| a.caminho).collect();
            achados.sort();
            let esperados = pelo_modelo(&modelo, texto);
            assert_eq!(total, esperados.len(), "{texto}");
            assert!(total > 0, "{texto}");
            if total <= MAX_CANDIDATOS {
                assert_eq!(achados, esperados, "{texto}");
            }
        }
    }

    /// O disco cheio do aceite no PC tinha 2,4 milhões de itens.
    #[test]
    #[ignore = "medida de tempo: rode com --release -- --ignored"]
    fn milhoes_de_arquivos_em_menos_de_200_ms() {
        for milhares in [1_000, 2_400] {
            medir(milhares * 1_000);
        }
    }

    /// Um item em cada 20 é pasta, cada pasta dentro de outra.
    fn medir(itens: u64) {
        let palavras = ["contrato", "relatório", "foto", "nota", "petição", "vídeo"];
        let palavra = |n: u64| palavras[(n % 6) as usize];
        let comeco = Instant::now();
        let mut indice = Indice::default();
        let pastas = itens / 20;
        for pasta in 0..pastas {
            let pai = if pasta < 100 {
                RAIZ
            } else {
                1_000 + pasta / 10
            };
            indice.por(1_000 + pasta, pai, &format!("Pasta {pasta}"), true);
        }
        for arquivo in 0..itens - pastas {
            let nome = format!(
                "{} {} {arquivo}.docx",
                palavra(arquivo),
                palavra(arquivo / 7)
            );
            // O NTFS espalha os arquivos de uma pasta pela tabela.
            let pasta = 1_000 + arquivo.wrapping_mul(7_919) % pastas;
            indice.por(10_000_000 + arquivo, pasta, &nome, false);
        }
        println!("{itens} itens, montar: {:?}", comeco.elapsed());

        let textos = [
            "contrato",
            "94999",
            "nada disso",
            "foto nota",
            "*9.docx",
            "docx",
            "a",
            "?*",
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
