//! Conversas pausadas no SSD, em páginas (68.9).
//!
//! O cache KV só cresce: uma página fechada de 128 posições nunca mais muda. Por isso
//! cada página é gravada uma vez só e dividida entre os pontos de uma conversa e entre as
//! conversas com o mesmo começo. O que muda a cada palavra (estado do GDN, PLE e o fim
//! aberto do cache) vai num arquivo de ponto, no formato de `foto`.
//!
//! Na pasta:
//! - `paginas/<nome>.pag`: a página `i` de todas as camadas de atenção. O nome é o
//!   SHA-256 do nome da página anterior, do dono, do modelo e das 128 palavras, então
//!   duas conversas só dividem uma página se todo o texto até ela for igual;
//! - `pontos/<sha256 do dono e da conversa>-<sequência>.ponto`: os nomes das páginas e a foto do
//!   resto. A lista de pontos é a própria pasta; não há índice à parte para estragar.
//!
//! As páginas são gravadas antes do ponto, e cada arquivo só ganha o nome depois de estar
//! inteiro no disco: uma queda no meio deixa o ponto anterior valendo. Na volta tudo é
//! conferido, e o que não passa não é usado.
//!
//! Para poupar o SSD, os valores vão em 16 bits (`foto`) e há um limite de bytes gravados
//! por dia (`desgaste`). Ao chegar nele, `guardar` recusa e a conversa fica só na RAM.
//!
//! Sigilo: conversas de donos diferentes não dividem nada, nem um começo igual. Os
//! arquivos guardam o texto sem cifra, como o banco de conversas do zylos; em Unix a pasta
//! só abre para o usuário, e no Windows vale a proteção da pasta em que ela fica.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sha2::{Digest, Sha256};

use crate::atencao::CacheKvMotor;
use crate::desgaste::{hoje, GravadoNoDia};
use crate::foto::{self, ChaveFoto, ErroFoto, Leitor};
use crate::indexador::CacheIndexadorMotor;
use crate::paginas::{Pagina, Paginas, LINHAS_POR_PAGINA};
use crate::passada::ErroPassada;
use crate::trava::Trava;
use crate::tronco::EstadoMotor;

const MARCA_PAGINA: &[u8; 4] = b"ZPAG";
const MARCA_PONTO: &[u8; 4] = b"ZPTO";
const VERSAO: u32 = 2;
/// Tamanho de um nome (SHA-256 em hexadecimal).
const NOME: usize = 64;
/// Tamanho da soma no fim de cada arquivo.
const SOMA: usize = 32;
const PONTOS_POR_CONVERSA: usize = 3;
/// Espaço que sempre fica livre no disco.
const MINIMO_LIVRE: u64 = 4 * 1024 * 1024 * 1024;

/// Guarda as conversas pausadas numa pasta, que é só deste objeto enquanto ele existe.
pub struct ArmazemConversas {
    paginas: PathBuf,
    pontos: PathBuf,
    teto_bytes: u64,
    /// Uma operação por vez: apagar páginas sem dono não pode cruzar com uma gravação.
    vez: Mutex<GravadoNoDia>,
    _pasta_nossa: Trava,
}

/// Um arquivo de ponto, como o nome dele diz.
struct Ponto {
    caminho: PathBuf,
    conversa: String,
    sequencia: u64,
}

/// O que uma camada de atenção tem numa página.
struct ParteDaPagina {
    k: Pagina,
    v: Pagina,
    chaves_indice: Pagina,
    blocos_indice: Vec<f32>,
}

fn formato(motivo: impl Into<String>) -> ErroFoto {
    ErroFoto::Formato(motivo.into())
}

fn de_passada(e: ErroPassada) -> ErroFoto {
    formato(e.to_string())
}

impl ArmazemConversas {
    /// Abre (criando, se preciso) a pasta, com um teto para o total de bytes e um
    /// limite de bytes gravados por dia, e apaga o que uma queda deixou pela metade.
    ///
    /// Dá erro se outro processo já usa a pasta.
    pub fn abrir(
        pasta: impl Into<PathBuf>,
        teto_bytes: u64,
        limite_por_dia: u64,
    ) -> Result<Self, ErroFoto> {
        let pasta = pasta.into();
        let (paginas, pontos) = (pasta.join("paginas"), pasta.join("pontos"));
        fs::create_dir_all(&paginas)?;
        fs::create_dir_all(&pontos)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for nossa in [&pasta, &paginas, &pontos] {
                fs::set_permissions(nossa, fs::Permissions::from_mode(0o700))?;
            }
        }
        let trava = Trava::adquirir(&pasta.join("em-uso.trava"))
            .map_err(|e| io::Error::new(io::ErrorKind::WouldBlock, e.to_string()))?;
        let armazem = Self {
            paginas,
            pontos,
            teto_bytes,
            vez: Mutex::new(GravadoNoDia::abrir(
                pasta.join("gravado-no-dia"),
                limite_por_dia,
            )),
            _pasta_nossa: trava,
        };
        for pasta in [&armazem.paginas, &armazem.pontos] {
            for nome in nomes_em(pasta)? {
                let nosso = nome.strip_suffix(".tmp").is_some_and(|base| {
                    nome_da_pagina(base).is_some() || partes_do_ponto(base).is_some()
                });
                if nosso {
                    remover(&pasta.join(nome))?;
                }
            }
        }
        armazem.apagar_paginas_sem_dono()?;
        Ok(armazem)
    }

    /// Guarda a conversa depois de ler `tokens`. Devolve quantos bytes gravou: as páginas
    /// que já estavam no disco não são escritas de novo.
    ///
    /// Ficam os 3 pontos mais novos de cada conversa. Acima do teto sai o ponto mais
    /// antigo de qualquer uma, nunca o que acabou de entrar.
    pub fn guardar(
        &self,
        chave: &ChaveFoto,
        tokens: &[u32],
        e: &EstadoMotor,
        livre_no_disco: u64,
    ) -> Result<u64, ErroFoto> {
        let mut do_dia = self.pegar_vez();
        if livre_no_disco < MINIMO_LIVRE {
            return Err(ErroFoto::PoucoEspaco {
                livre: livre_no_disco,
                minimo: MINIMO_LIVRE,
            });
        }
        conferir_estado(tokens, e)?;
        let nomes = nomes_das_paginas(chave, tokens)?;
        let ponto = montar_ponto(&nomes, &foto::fotografar(chave, tokens, &so_o_fim(e)?)?);
        // Todas as páginas de um estado têm o mesmo tamanho.
        let por_pagina = match nomes.first() {
            Some(nome) => montar_pagina(nome, e, 0)?.len(),
            None => 0,
        };
        let total = (ponto.len() + nomes.len() * por_pagina) as u64;
        if total > self.teto_bytes {
            return Err(ErroFoto::MaiorQueTeto {
                bytes: total,
                teto: self.teto_bytes,
            });
        }

        let mut novas = Vec::new();
        for (i, nome) in nomes.iter().enumerate() {
            let caminho = self.caminho_da_pagina(nome);
            if !caminho.try_exists()? {
                novas.push((i, nome, caminho));
            }
        }
        let a_gravar = (ponto.len() + novas.len() * por_pagina) as u64;
        do_dia.reservar(a_gravar, hoje())?;
        for (i, nome, caminho) in novas {
            foto::gravar_atomico(&caminho, &montar_pagina(nome, e, i)?)?;
        }
        let sequencia = self
            .listar()?
            .last()
            .map_or(1, |p| p.sequencia.saturating_add(1));
        let conversa = nome_da_conversa(&chave.dono, &chave.conversa)?;
        let arquivo = self.pontos.join(format!("{conversa}-{sequencia}.ponto"));
        foto::gravar_atomico(&arquivo, &ponto)?;
        self.podar()?;
        Ok(a_gravar)
    }

    // peça solta: os testes e as medições leem a última conversa guardada
    /// Estado e texto do ponto mais novo da conversa que passar em toda a conferência.
    ///
    /// `None` quer dizer que não há o que retomar, e o motor relê o texto.
    pub fn ultima(
        &self,
        chave: &ChaveFoto,
        molde: &EstadoMotor,
    ) -> Result<Option<(EstadoMotor, Vec<u32>)>, ErroFoto> {
        let _vez = self.pegar_vez();
        let conversa = nome_da_conversa(&chave.dono, &chave.conversa)?;
        for ponto in self.listar()?.iter().rev() {
            if ponto.conversa == conversa {
                if let Ok(lido) = self.carregar(ponto, chave, molde) {
                    return Ok(Some(lido));
                }
            }
        }
        Ok(None)
    }

    /// O ponto mais fundo, de qualquer conversa do mesmo dono e modelo, cujo texto tem mais de
    /// `mais_que` palavras e é começo exato de `novos`, deixando pelo menos 1 palavra para ler. Devolve o estado e quantas
    /// palavras ele cobre.
    pub fn buscar_comeco(
        &self,
        chave: &ChaveFoto,
        novos: &[u32],
        mais_que: usize,
        molde: &EstadoMotor,
    ) -> Result<Option<(EstadoMotor, usize)>, ErroFoto> {
        let _vez = self.pegar_vez();
        let mut servem = Vec::new();
        for ponto in self.listar()? {
            let Ok((dona, tokens)) = ler_chave_e_tokens(&ponto.caminho, novos.len()) else {
                continue;
            };
            if sem_conversa(&dona) == sem_conversa(chave)
                && (mais_que + 1..novos.len()).contains(&tokens.len())
                && novos.starts_with(&tokens)
            {
                servem.push((tokens.len(), ponto, dona));
            }
        }
        servem.sort_by_key(|(lidas, ..)| *lidas);
        for (lidas, ponto, dona) in servem.iter().rev() {
            if let Ok((estado, _)) = self.carregar(ponto, dona, molde) {
                return Ok(Some((estado, *lidas)));
            }
        }
        Ok(None)
    }

    /// Apaga os pontos da conversa e, na hora, as páginas que só ela usava. Devolve
    /// quantos pontos saíram.
    pub fn apagar_conversa(&self, dono: &str, conversa: &str) -> Result<usize, ErroFoto> {
        let _vez = self.pegar_vez();
        let conversa = nome_da_conversa(dono, conversa)?;
        let mut apagados = 0;
        for ponto in self.listar()? {
            if ponto.conversa == conversa {
                remover(&ponto.caminho)?;
                apagados += 1;
            }
        }
        self.apagar_paginas_sem_dono()?;
        Ok(apagados)
    }

    /// Apaga todas as conversas do dono, de qualquer modelo. Devolve quantos pontos saíram.
    pub fn apagar_dono(&self, dono: &str) -> Result<usize, ErroFoto> {
        let _vez = self.pegar_vez();
        let mut apagados = 0;
        for ponto in self.listar()? {
            let palavras = usize::try_from(fs::metadata(&ponto.caminho)?.len() / 4);
            let chave = ler_chave_e_tokens(&ponto.caminho, palavras.unwrap_or(usize::MAX / 8));
            // De um ponto ilegível não se sabe o dono, e ele também não serve a ninguém.
            if chave.map_or(true, |(chave, _)| chave.dono == dono) {
                remover(&ponto.caminho)?;
                apagados += 1;
            }
        }
        self.apagar_paginas_sem_dono()?;
        Ok(apagados)
    }

    /// Bytes gravados hoje no SSD, contando os que já foram apagados.
    pub fn gravados_hoje(&self) -> u64 {
        self.pegar_vez().bytes(hoje())
    }

    fn pegar_vez(&self) -> MutexGuard<'_, GravadoNoDia> {
        self.vez.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn caminho_da_pagina(&self, nome: &str) -> PathBuf {
        self.paginas.join(format!("{nome}.pag"))
    }

    /// Os pontos da pasta, do mais antigo para o mais novo.
    fn listar(&self) -> Result<Vec<Ponto>, ErroFoto> {
        let mut pontos: Vec<Ponto> = nomes_em(&self.pontos)?
            .iter()
            .filter_map(|nome| {
                let (conversa, sequencia) = partes_do_ponto(nome)?;
                Some(Ponto {
                    caminho: self.pontos.join(nome),
                    conversa: conversa.to_string(),
                    sequencia,
                })
            })
            .collect();
        pontos.sort_by_key(|p| p.sequencia);
        Ok(pontos)
    }

    /// Apaga os pontos que passam de 3 por conversa ou do teto, e depois as páginas deles.
    fn podar(&self) -> Result<(), ErroFoto> {
        let mut por_conversa: HashMap<String, usize> = HashMap::new();
        let mut contadas = HashSet::new();
        let mut total = 0;
        let mut cheio = false;
        // Do mais novo para o mais antigo: depois do primeiro que não cabe, saem todos.
        for (idade, ponto) in self.listar()?.iter().rev().enumerate() {
            let da_conversa = por_conversa.entry(ponto.conversa.clone()).or_default();
            *da_conversa += 1;
            let mut sai = cheio || *da_conversa > PONTOS_POR_CONVERSA;
            if !sai {
                total += fs::metadata(&ponto.caminho)?.len();
                for nome in paginas_do_ponto(&ponto.caminho)? {
                    let bytes = fs::metadata(self.caminho_da_pagina(&nome)).map_or(0, |m| m.len());
                    if contadas.insert(nome) {
                        total += bytes;
                    }
                }
                cheio = total > self.teto_bytes;
                sai = cheio && idade > 0;
            }
            if sai {
                remover(&ponto.caminho)?;
            }
        }
        self.apagar_paginas_sem_dono()
    }

    fn apagar_paginas_sem_dono(&self) -> Result<(), ErroFoto> {
        let mut usadas = HashSet::new();
        for ponto in self.listar()? {
            usadas.extend(paginas_do_ponto(&ponto.caminho)?);
        }
        for arquivo in nomes_em(&self.paginas)? {
            if nome_da_pagina(&arquivo).is_some_and(|nome| !usadas.contains(nome)) {
                remover(&self.paginas.join(arquivo))?;
            }
        }
        Ok(())
    }

    /// Lê e confere um ponto e as páginas dele. O ponto estragado é apagado, para não
    /// ocupar o lugar de um bom entre os 3 da conversa.
    fn carregar(
        &self,
        ponto: &Ponto,
        chave: &ChaveFoto,
        molde: &EstadoMotor,
    ) -> Result<(EstadoMotor, Vec<u32>), ErroFoto> {
        let bytes = fs::read(&ponto.caminho)?;
        let Ok(dados) = conferir_soma(&bytes) else {
            remover(&ponto.caminho)?;
            return Err(ErroFoto::Estragada);
        };
        let mut r = Leitor::novo(dados);
        let nomes = ler_nomes(&mut r)?;
        let tamanho = usize::try_from(r.u64()?).map_err(|_| ErroFoto::Estragada)?;
        let (fim, tokens) = foto::restaurar(chave, r.tomar(tamanho)?, molde)?;
        if nomes != nomes_das_paginas(chave, &tokens)? {
            return Err(formato("as páginas do ponto não são as do texto"));
        }
        let mut paginas = Vec::with_capacity(nomes.len());
        for nome in &nomes {
            paginas.push(self.ler_pagina(nome, &fim)?);
        }
        let estado = juntar(fim, &paginas)?;
        conferir_estado(&tokens, &estado)?;
        Ok((estado, tokens))
    }

    /// Lê uma página, uma parte por camada de atenção de `molde`. A estragada é apagada,
    /// para que a próxima gravação do mesmo texto a escreva de novo.
    fn ler_pagina(&self, nome: &str, molde: &EstadoMotor) -> Result<Vec<ParteDaPagina>, ErroFoto> {
        let caminho = self.caminho_da_pagina(nome);
        let bytes = fs::read(&caminho)?;
        let lida = desmontar_pagina(nome, &bytes, molde);
        if lida.is_err() {
            remover(&caminho)?;
        }
        lida
    }
}

/// O nome da conversa nos arquivos. O mesmo identificador em outro dono é outra conversa.
fn nome_da_conversa(dono: &str, conversa: &str) -> Result<String, ErroFoto> {
    let bytes = serde_json::to_vec(&(dono, conversa))
        .map_err(|e| formato(format!("nome inválido: {e}")))?;
    Ok(foto::sha256_hex(&bytes))
}

/// O dono e a identidade do modelo, sem a conversa.
fn sem_conversa(chave: &ChaveFoto) -> ChaveFoto {
    ChaveFoto {
        conversa: String::new(),
        ..chave.clone()
    }
}

/// Os nomes das páginas fechadas de `tokens`, cada um preso a todo o texto até ela.
fn nomes_das_paginas(chave: &ChaveFoto, tokens: &[u32]) -> Result<Vec<String>, ErroFoto> {
    let identidade = serde_json::to_vec(&sem_conversa(chave))
        .map_err(|e| formato(format!("chave inválida: {e}")))?;
    let mut nomes: Vec<String> = Vec::with_capacity(tokens.len() / LINHAS_POR_PAGINA);
    for palavras in tokens.as_chunks::<LINHAS_POR_PAGINA>().0 {
        let mut dados = nomes.last().map_or(Vec::new(), |n| n.as_bytes().to_vec());
        dados.extend_from_slice(&identidade);
        dados.extend(palavras.iter().flat_map(|t| t.to_le_bytes()));
        nomes.push(foto::sha256_hex(&dados));
    }
    Ok(nomes)
}

/// Confere que o estado é o de `tokens` lidos em ordem desde a posição zero.
fn conferir_estado(tokens: &[u32], e: &EstadoMotor) -> Result<(), ErroFoto> {
    for kv in e.kv.iter().flatten() {
        let (indice, kpool) = kv.indexador();
        if kv.posicoes() != tokens.len() {
            return Err(formato("o cache KV não tem uma posição por palavra"));
        }
        if kpool != 0 && indice.len() != tokens.len() {
            return Err(formato("o índice não tem uma chave por palavra"));
        }
        if kpool != 0 && !LINHAS_POR_PAGINA.is_multiple_of(kpool) {
            return Err(formato("os blocos do índice não cabem inteiros na página"));
        }
        if indice.posicoes().iter().enumerate().any(|(i, &p)| i != p) {
            return Err(formato("o índice pula posições"));
        }
    }
    Ok(())
}

/// O estado sem as páginas fechadas do cache KV.
fn so_o_fim(e: &EstadoMotor) -> Result<EstadoMotor, ErroFoto> {
    let mut kv_do_fim = Vec::with_capacity(e.kv.len());
    for kv in &e.kv {
        kv_do_fim.push(match kv {
            Some(kv) => Some(fim_do_cache(kv).map_err(de_passada)?),
            None => None,
        });
    }
    Ok(EstadoMotor {
        gdn: e.gdn.clone(),
        kv: kv_do_fim,
        ple: e.ple.clone(),
    })
}

fn fim_do_cache(kv: &CacheKvMotor) -> Result<CacheKvMotor, ErroPassada> {
    let fim = |p: &Paginas| Paginas::de_paginas(Vec::new(), p.fim().to_vec(), p.largura());
    let (k, v) = kv.paginas();
    let cache = CacheKvMotor::de_paginas(fim(k)?, fim(v)?)?;
    let (indice, kpool) = kv.indexador();
    if kpool == 0 {
        return Ok(cache);
    }
    let fechadas = indice.paginas().cheias().len() * LINHAS_POR_PAGINA;
    let indice = CacheIndexadorMotor::de_paginas(
        fim(indice.paginas())?,
        indice.posicoes()[fechadas..].to_vec(),
        indice.blocos()[fechadas / kpool * indice.paginas().largura()..].to_vec(),
        kpool,
    )?;
    cache.com_indexador(indice, kpool)
}

/// Põe as páginas fechadas antes do fim aberto de cada camada.
fn juntar(mut fim: EstadoMotor, paginas: &[Vec<ParteDaPagina>]) -> Result<EstadoMotor, ErroFoto> {
    if paginas.is_empty() {
        return Ok(fim);
    }
    for (parte, kv) in fim.kv.iter_mut().flatten().enumerate() {
        let da_camada: Vec<&ParteDaPagina> = paginas.iter().map(|p| &p[parte]).collect();
        *kv = juntar_cache(kv, &da_camada).map_err(de_passada)?;
    }
    Ok(fim)
}

fn juntar_cache(
    fim: &CacheKvMotor,
    partes: &[&ParteDaPagina],
) -> Result<CacheKvMotor, ErroPassada> {
    let completar = |fim: &Paginas, pagina: fn(&ParteDaPagina) -> &Pagina| {
        let cheias: Vec<Pagina> = partes.iter().map(|p| Arc::clone(pagina(p))).collect();
        let largura = cheias.first().map_or(0, |p| p.len() / LINHAS_POR_PAGINA);
        Paginas::de_paginas(cheias, fim.fim().to_vec(), largura)
    };
    let (k, v) = fim.paginas();
    let cache = CacheKvMotor::de_paginas(completar(k, |p| &p.k)?, completar(v, |p| &p.v)?)?;
    let (indice, kpool) = fim.indexador();
    if kpool == 0 {
        return Ok(cache);
    }
    let chaves = completar(indice.paginas(), |p| &p.chaves_indice)?;
    let mut blocos: Vec<f32> = Vec::new();
    for parte in partes {
        blocos.extend_from_slice(&parte.blocos_indice);
    }
    blocos.extend_from_slice(indice.blocos());
    let posicoes = (0..chaves.len()).collect();
    let indice = CacheIndexadorMotor::de_paginas(chaves, posicoes, blocos, kpool)?;
    cache.com_indexador(indice, kpool)
}

/// Bytes da página `i`: marca, versão, nome e, por camada de atenção, quatro listas de
/// valores (k, v, chaves e blocos do índice), cada uma com o seu tamanho na frente.
fn montar_pagina(nome: &str, e: &EstadoMotor, i: usize) -> Result<Vec<u8>, ErroFoto> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MARCA_PAGINA);
    bytes.extend_from_slice(&VERSAO.to_le_bytes());
    bytes.extend_from_slice(nome.as_bytes());
    for kv in e.kv.iter().flatten() {
        let (k, v) = kv.paginas();
        let (indice, kpool) = kv.indexador();
        let chaves: &[f32] = indice.paginas().cheias().get(i).map_or(&[], |p| p);
        let por_pagina = chaves.len().checked_div(kpool).unwrap_or(0);
        let blocos = &indice.blocos()[i * por_pagina..(i + 1) * por_pagina];
        for valores in [&k.cheias()[i][..], &v.cheias()[i], chaves, blocos] {
            bytes.extend_from_slice(&(valores.len() as u32).to_le_bytes());
            foto::por_em_16(&mut bytes, valores)?;
        }
    }
    Ok(com_soma(bytes))
}

fn desmontar_pagina(
    nome: &str,
    bytes: &[u8],
    molde: &EstadoMotor,
) -> Result<Vec<ParteDaPagina>, ErroFoto> {
    let mut r = Leitor::novo(conferir_soma(bytes)?);
    if r.tomar(4)? != MARCA_PAGINA || r.u32()? != VERSAO || r.tomar(NOME)? != nome.as_bytes() {
        return Err(ErroFoto::Estragada);
    }
    let mut lista = || {
        let quantos = r.u32()? as usize;
        r.em_16(quantos)
    };
    let mut partes = Vec::new();
    for _ in molde.kv.iter().flatten() {
        partes.push(ParteDaPagina {
            k: lista()?.into(),
            v: lista()?.into(),
            chaves_indice: lista()?.into(),
            blocos_indice: lista()?,
        });
    }
    if r.resto() != 0 {
        return Err(ErroFoto::Estragada);
    }
    Ok(partes)
}

/// Bytes do ponto: marca, versão, nomes das páginas e a foto do resto.
fn montar_ponto(nomes: &[String], foto: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(foto.len() + nomes.len() * NOME + 64);
    bytes.extend_from_slice(MARCA_PONTO);
    bytes.extend_from_slice(&VERSAO.to_le_bytes());
    bytes.extend_from_slice(&(nomes.len() as u32).to_le_bytes());
    for nome in nomes {
        bytes.extend_from_slice(nome.as_bytes());
    }
    bytes.extend_from_slice(&(foto.len() as u64).to_le_bytes());
    bytes.extend_from_slice(foto);
    com_soma(bytes)
}

fn ler_nomes(r: &mut Leitor<'_>) -> Result<Vec<String>, ErroFoto> {
    if r.tomar(4)? != MARCA_PONTO || r.u32()? != VERSAO {
        return Err(ErroFoto::Estragada);
    }
    let quantos = r.u32()? as usize;
    let nomes = r.tomar(quantos.saturating_mul(NOME))?;
    nomes
        .as_chunks::<NOME>()
        .0
        .iter()
        .map(|nome| String::from_utf8(nome.to_vec()).map_err(|_| ErroFoto::Estragada))
        .collect()
}

/// Os nomes das páginas de um ponto, lendo só o começo do arquivo.
///
/// Um ponto estragado não segura página nenhuma. Um erro de leitura sobe, para ninguém
/// apagar as páginas de um ponto que só não pôde ser lido agora.
fn paginas_do_ponto(caminho: &Path) -> Result<Vec<String>, ErroFoto> {
    let mut arquivo = File::open(caminho)?;
    let mut bytes = ler_ate(&mut arquivo, 12)?;
    let quantos = Leitor::novo(bytes.get(8..).unwrap_or_default()).u32();
    let tamanho = u64::from(quantos.unwrap_or(0)) * NOME as u64;
    bytes.extend(ler_ate(&mut arquivo, tamanho)?);
    Ok(ler_nomes(&mut Leitor::novo(&bytes)).unwrap_or_default())
}

/// Chave e texto de um ponto, lendo só o começo do arquivo: o bastante para um texto de
/// até `ate` palavras. Um texto maior pode dar erro.
fn ler_chave_e_tokens(caminho: &Path, ate: usize) -> Result<(ChaveFoto, Vec<u32>), ErroFoto> {
    /// Folga para os cabeçalhos e para a chave em JSON.
    const FOLGA: usize = 64 * 1024;
    let nomes = ate / LINHAS_POR_PAGINA * NOME;
    let mut arquivo = File::open(caminho)?;
    let bytes = ler_ate(&mut arquivo, (nomes + ate * 4 + FOLGA) as u64)?;
    let mut r = Leitor::novo(&bytes);
    ler_nomes(&mut r)?;
    r.u64()?;
    foto::chave_e_tokens(r.tomar(r.resto())?)
}

fn ler_ate(arquivo: &mut File, bytes: u64) -> io::Result<Vec<u8>> {
    let mut lidos = Vec::new();
    arquivo.take(bytes).read_to_end(&mut lidos)?;
    Ok(lidos)
}

fn com_soma(mut bytes: Vec<u8>) -> Vec<u8> {
    let soma = Sha256::digest(&bytes);
    bytes.extend_from_slice(&soma);
    bytes
}

/// Confere a soma do fim do arquivo e devolve o que vem antes dela.
fn conferir_soma(bytes: &[u8]) -> Result<&[u8], ErroFoto> {
    match bytes.split_last_chunk::<SOMA>() {
        Some((dados, soma)) if Sha256::digest(dados).as_slice() == soma => Ok(dados),
        _ => Err(ErroFoto::Estragada),
    }
}

fn nomes_em(pasta: &Path) -> Result<Vec<String>, ErroFoto> {
    let mut nomes = Vec::new();
    for entrada in fs::read_dir(pasta)? {
        // Nome que não é texto não é nosso.
        nomes.extend(entrada?.file_name().into_string().ok());
    }
    Ok(nomes)
}

/// `true` se é um SHA-256 em hexadecimal como nós escrevemos.
fn e_nome(texto: &str) -> bool {
    texto.len() == NOME
        && texto
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// O nome da página de `<nome>.pag`, ou `None` se o arquivo não é nosso.
fn nome_da_pagina(arquivo: &str) -> Option<&str> {
    arquivo.strip_suffix(".pag").filter(|nome| e_nome(nome))
}

/// Conversa e sequência de `<conversa>-<sequência>.ponto`, ou `None` se não é nosso.
fn partes_do_ponto(arquivo: &str) -> Option<(&str, u64)> {
    let (conversa, sequencia) = arquivo.strip_suffix(".ponto")?.split_once('-')?;
    let sequencia = sequencia.parse().ok()?;
    e_nome(conversa).then_some((conversa, sequencia))
}

/// Apaga um arquivo; já não existir também serve.
fn remover(caminho: &Path) -> Result<(), ErroFoto> {
    match fs::remove_file(caminho) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::leitura::testes::{bits_do_estado, modelo_com_qsa, ples, refs};
    use crate::leitura::{ler, Opcoes};
    use crate::tronco::{passo, MisturaMotor, ModeloMotor};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::LazyLock;

    const SOBRA: u64 = 1 << 40;
    const SEM_TETO: u64 = u64::MAX;
    const TOTAL: usize = 270;

    /// Conversa de 270 palavras (duas páginas e um fim) e o estado em alguns pontos dela.
    struct Cena {
        m: ModeloMotor,
        molde: EstadoMotor,
        tokens: Vec<u32>,
        ples: Vec<Vec<f32>>,
        estados: HashMap<usize, EstadoMotor>,
    }

    static CENA: LazyLock<Cena> = LazyLock::new(|| {
        let mut m = modelo_com_qsa();
        for camada in &mut m.camadas {
            if let MisturaMotor::Atencao(p) = &mut camada.mistura {
                // Blocos de 4, como no Qwen4: há palavras fora de bloco no fim.
                p.indexador.as_mut().unwrap().kpool = 4;
            }
        }
        let molde = EstadoMotor::novo(&m);
        let ples = ples(TOTAL + 1);
        let tokens: Vec<u32> = (0..TOTAL as u32).map(|i| (i * 7 + i / 9) % 60).collect();
        let como_usize: Vec<usize> = tokens.iter().map(|&t| t as usize).collect();
        let mut e = molde.clone();
        let mut lidas = 0;
        let mut estados = HashMap::new();
        for ate in [100, 128, 256, 262, TOTAL] {
            let trecho = lidas..ate;
            let embs = refs(&ples[trecho.clone()]);
            ler(
                &m,
                &mut e,
                &como_usize[trecho],
                lidas,
                &embs,
                Opcoes::default(),
            )
            .unwrap();
            estados.insert(ate, e.clone());
            lidas = ate;
        }
        Cena {
            m,
            molde,
            tokens,
            ples,
            estados,
        }
    });

    impl Cena {
        fn guardar(&self, a: &ArmazemConversas, conversa: &str, ate: usize) -> u64 {
            a.guardar(
                &chave(conversa),
                &self.tokens[..ate],
                &self.estados[&ate],
                SOBRA,
            )
            .unwrap()
        }

        /// Quantas palavras a conversa retoma, conferindo que o estado é o certo.
        fn retomada(&self, a: &ArmazemConversas, conversa: &str) -> Option<usize> {
            let (e, tokens) = a.ultima(&chave(conversa), &self.molde).unwrap()?;
            assert_eq!(tokens, self.tokens[..tokens.len()]);
            quase_igual(&e, &self.estados[&tokens.len()]);
            Some(tokens.len())
        }
    }

    /// Confere o estado que voltou do disco: em 16 bits ele perde um fio de precisão.
    fn quase_igual(voltou: &EstadoMotor, original: &EstadoMotor) {
        let (voltou, original) = (bits_do_estado(voltou), bits_do_estado(original));
        assert_eq!(voltou.len(), original.len());
        for (v, o) in voltou.iter().zip(&original) {
            if v != o {
                quase_iguais(&valores(v), &valores(o), 1.6e-5);
            }
        }
    }

    fn valores(bits: &[u32]) -> Vec<f32> {
        bits.iter().map(|&b| f32::from_bits(b)).collect()
    }

    /// Erro de no máximo `parte` do maior valor.
    fn quase_iguais(voltou: &[f32], original: &[f32], parte: f32) {
        assert_eq!(voltou.len(), original.len());
        let maior = original.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        for (a, b) in voltou.iter().zip(original) {
            assert!((a - b).abs() <= maior * parte, "{a} e {b}");
        }
    }

    /// Pasta temporária apagada no fim do teste.
    struct Pasta(PathBuf);

    impl Pasta {
        fn nova() -> Self {
            static CONTADOR: AtomicU64 = AtomicU64::new(0);
            let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
            let nome = format!("zylos-conversas-{}-{n}", std::process::id());
            Self(std::env::temp_dir().join(nome))
        }

        fn abrir(&self, teto: u64) -> ArmazemConversas {
            ArmazemConversas::abrir(&self.0, teto, SEM_TETO).unwrap()
        }

        fn arquivos(&self, qual: &str) -> Vec<PathBuf> {
            let mut nomes = nomes_em(&self.0.join(qual)).unwrap();
            nomes.sort();
            nomes.iter().map(|n| self.0.join(qual).join(n)).collect()
        }

        fn quantos(&self) -> (usize, usize) {
            (
                self.arquivos("paginas").len(),
                self.arquivos("pontos").len(),
            )
        }
    }

    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn chave(conversa: &str) -> ChaveFoto {
        ChaveFoto {
            dono: "dono".to_string(),
            conversa: conversa.to_string(),
            modelo: "a".repeat(64),
            contexto: 1024,
            formato: "f32".to_string(),
            modelo_conversa: "teste".to_string(),
        }
    }

    fn estragar(arquivo: &Path) {
        let mut bytes = fs::read(arquivo).unwrap();
        let meio = bytes.len() / 2;
        bytes[meio] ^= 1;
        fs::write(arquivo, bytes).unwrap();
    }

    #[test]
    fn volta_depois_de_reabrir_e_continua_a_conversa() {
        let cena = &*CENA;
        for ate in [100, 128, 256, TOTAL] {
            let pasta = Pasta::nova();
            cena.guardar(&pasta.abrir(SEM_TETO), "a", ate);
            assert_eq!(cena.retomada(&pasta.abrir(SEM_TETO), "a"), Some(ate));
        }
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        cena.guardar(&a, "a", TOTAL);
        let (mut voltou, _) = a.ultima(&chave("a"), &cena.molde).unwrap().unwrap();
        let mut seguiu = cena.estados[&TOTAL].clone();
        let ple = Some(cena.ples[TOTAL].as_slice());
        let x = passo(&cena.m, &mut voltou, 5, TOTAL, ple).unwrap();
        let y = passo(&cena.m, &mut seguiu, 5, TOTAL, ple).unwrap();
        quase_iguais(&x.logits, &y.logits, 1e-3);
        assert!(a.ultima(&chave("outra"), &cena.molde).unwrap().is_none());
    }

    #[test]
    fn pagina_e_gravada_uma_vez_e_dividida_ate_a_ultima_dona_sair() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        let tamanho = |arquivo: &PathBuf| fs::metadata(arquivo).unwrap().len();
        let primeira = cena.guardar(&a, "a", 262);
        assert_eq!(pasta.quantos(), (2, 1));
        let paginas: u64 = pasta.arquivos("paginas").iter().map(tamanho).sum();
        assert_eq!(primeira, paginas + tamanho(&pasta.arquivos("pontos")[0]));
        // Outra conversa com o mesmo começo grava só o ponto.
        let segunda = cena.guardar(&a, "b", 262);
        assert_eq!(segunda, primeira - paginas);
        assert_eq!(pasta.quantos(), (2, 2));
        // Outro modelo não divide página com este, nem com o mesmo texto.
        let mut outro_modelo = chave("c");
        outro_modelo.modelo = "b".repeat(64);
        a.guardar(
            &outro_modelo,
            &cena.tokens[..262],
            &cena.estados[&262],
            SOBRA,
        )
        .unwrap();
        assert_eq!(pasta.quantos(), (4, 3));
        assert_eq!(a.apagar_conversa("dono", "c").unwrap(), 1);

        assert_eq!(a.apagar_conversa("dono", "a").unwrap(), 1);
        assert_eq!(cena.retomada(&a, "a"), None);
        assert_eq!(cena.retomada(&a, "b"), Some(262));
        assert_eq!(a.apagar_conversa("dono", "b").unwrap(), 1);
        assert_eq!(pasta.quantos(), (0, 0));
        assert_eq!(a.apagar_conversa("dono", "b").unwrap(), 0);
    }

    #[test]
    fn queda_no_meio_da_gravacao_deixa_o_ponto_anterior() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        cena.guardar(&pasta.abrir(SEM_TETO), "a", 128);
        // Uma gravação inteira noutra pasta dá os arquivos que uma queda deixaria.
        let inteira = Pasta::nova();
        cena.guardar(&inteira.abrir(SEM_TETO), "a", TOTAL);
        let nome = |p: &PathBuf| p.file_name().unwrap().to_str().unwrap().to_string();
        let nova = inteira
            .arquivos("paginas")
            .into_iter()
            .find(|p| !pasta.arquivos("paginas").iter().any(|q| nome(p) == nome(q)))
            .unwrap();
        let ponto = &inteira.arquivos("pontos")[0];
        // Caiu gravando a página, depois dela, e gravando o ponto.
        let conversa = nome(ponto).split_once('-').unwrap().0.to_string();
        for (origem, destino) in [
            (&nova, format!("paginas/{}.tmp", nome(&nova))),
            (&nova, format!("paginas/{}", nome(&nova))),
            (ponto, format!("pontos/{conversa}-2.ponto.tmp")),
        ] {
            let bytes = fs::read(origem).unwrap();
            fs::write(pasta.0.join(destino), &bytes[..bytes.len() / 2]).unwrap();
            let a = pasta.abrir(SEM_TETO);
            assert_eq!(cena.retomada(&a, "a"), Some(128));
            assert_eq!(pasta.quantos(), (1, 1));
        }
        // O que não é nosso fica, mesmo com nome parecido.
        for alheio in ["paginas/foto.pag", "paginas/x.tmp", "pontos/leia-1.ponto"] {
            fs::write(pasta.0.join(alheio), "alheio").unwrap();
        }
        assert_eq!(cena.retomada(&pasta.abrir(SEM_TETO), "a"), Some(128));
        assert_eq!(pasta.quantos(), (3, 2));
    }

    #[test]
    fn arquivo_estragado_nunca_e_usado_e_a_pagina_volta_a_ser_gravada() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        cena.guardar(&a, "a", 128);
        let so_a_primeira = pasta.arquivos("paginas");
        cena.guardar(&a, "a", 262);
        cena.guardar(&a, "a", TOTAL);
        let ponto = |n: usize| pasta.arquivos("pontos")[n].clone();
        estragar(&ponto(2));
        assert_eq!(cena.retomada(&a, "a"), Some(262));
        // A segunda página estragada derruba o ponto de 262, mas não o de 128.
        let segunda = pasta
            .arquivos("paginas")
            .into_iter()
            .find(|p| !so_a_primeira.contains(p))
            .unwrap();
        estragar(&segunda);
        assert_eq!(cena.retomada(&a, "a"), Some(128));
        assert!(!segunda.exists());
        cena.guardar(&a, "a", 262);
        assert_eq!(cena.retomada(&a, "a"), Some(262));
        // Uma página trocada por outra, inteira, também não serve.
        fs::copy(&so_a_primeira[0], &segunda).unwrap();
        assert_eq!(cena.retomada(&a, "a"), Some(128));
        // Ponto cortado em qualquer lugar: nem pânico, nem estado errado.
        a.apagar_conversa("dono", "a").unwrap();
        cena.guardar(&a, "a", 128);
        let unico = ponto(0);
        let bytes = fs::read(&unico).unwrap();
        for corte in [0, 3, 8, 11, 12, 50, 76, 84, 200, bytes.len() - 1] {
            fs::write(&unico, &bytes[..corte]).unwrap();
            assert_eq!(cena.retomada(&a, "a"), None, "corte em {corte}");
            assert!(!unico.exists());
            fs::write(&unico, &bytes[..corte]).unwrap();
            let achado = a.buscar_comeco(&chave("b"), &cena.tokens, 0, &cena.molde);
            assert!(achado.unwrap().is_none(), "corte em {corte}");
        }
    }

    #[test]
    fn ficam_tres_pontos_por_conversa_e_o_teto_tira_o_mais_antigo() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        for ate in [100, 128, 256, 262] {
            cena.guardar(&a, "a", ate);
        }
        assert_eq!(pasta.quantos(), (2, 3));
        cena.guardar(&a, "b", 100);
        assert_eq!(pasta.quantos(), (2, 4));
        drop(a);

        // Cabem os dois pontos mais novos (a até 262, b até 100) e nada mais.
        let bytes = |p: &PathBuf| fs::metadata(p).unwrap().len();
        let paginas: u64 = pasta.arquivos("paginas").iter().map(bytes).sum();
        let ponto_100 = {
            let so = Pasta::nova();
            cena.guardar(&so.abrir(SEM_TETO), "b", 100)
        };
        let ponto_262 = {
            let so = Pasta::nova();
            cena.guardar(&so.abrir(SEM_TETO), "a", 262) - paginas
        };
        let a = pasta.abrir(paginas + ponto_262 + ponto_100);
        cena.guardar(&a, "b", 100);
        // Os dois de b ficam; o de a, com as páginas dele, já não cabe.
        assert_eq!(cena.retomada(&a, "b"), Some(100));
        assert_eq!(cena.retomada(&a, "a"), None);
        assert_eq!(pasta.quantos(), (0, 2));
        // O que sozinho passa do teto é recusado sem tocar no resto.
        let grande = a.guardar(&chave("c"), &cena.tokens, &cena.estados[&TOTAL], SOBRA);
        assert!(grande.is_ok() || matches!(grande, Err(ErroFoto::MaiorQueTeto { .. })));
        drop(a);
        let a = pasta.abrir(paginas);
        let recusado = a.guardar(&chave("c"), &cena.tokens[..262], &cena.estados[&262], SOBRA);
        assert!(matches!(recusado, Err(ErroFoto::MaiorQueTeto { .. })));
    }

    #[test]
    fn comeco_de_outra_conversa_serve_se_for_exato_e_do_mesmo_modelo() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        for (conversa, ate) in [("a", 256), ("b", 100), ("c", 128)] {
            cena.guardar(&a, conversa, ate);
        }
        let nova = chave("nova");
        let cobre = |texto: &[u32]| -> Option<usize> {
            let (e, n) = a.buscar_comeco(&nova, texto, 0, &cena.molde).unwrap()?;
            quase_igual(&e, &cena.estados[&n]);
            Some(n)
        };
        assert_eq!(cobre(&cena.tokens), Some(256));
        // Sobra sempre uma palavra para ler.
        assert_eq!(cobre(&cena.tokens[..256]), Some(128));
        assert_eq!(cobre(&cena.tokens[..100]), None);
        // Só serve o que cobre mais do que já está na RAM.
        let mais_que_a_ram = |n| {
            a.buscar_comeco(&nova, &cena.tokens, n, &cena.molde)
                .unwrap()
        };
        assert_eq!(mais_que_a_ram(255).map(|(_, n)| n), Some(256));
        assert!(mais_que_a_ram(256).is_none());
        let mut trocado = cena.tokens.clone();
        trocado[110] ^= 1;
        assert_eq!(cobre(&trocado), Some(100));
        let mut outro_modelo = nova.clone();
        outro_modelo.modelo = "b".repeat(64);
        let achado = a.buscar_comeco(&outro_modelo, &cena.tokens, 0, &cena.molde);
        assert!(achado.unwrap().is_none());
    }

    #[test]
    fn limite_do_dia_recusa_sem_gravar_nem_perder_o_que_ja_tinha() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        let primeira = cena.guardar(&pasta.abrir(SEM_TETO), "a", 128);
        let a = ArmazemConversas::abrir(&pasta.0, SEM_TETO, primeira + 1).unwrap();
        assert_eq!(a.gravados_hoje(), primeira);
        let cheio = a.guardar(&chave("a"), &cena.tokens[..256], &cena.estados[&256], SOBRA);
        assert!(matches!(cheio, Err(ErroFoto::LimiteDoDia { .. })));
        assert_eq!(pasta.quantos(), (1, 1));
        assert_eq!(a.gravados_hoje(), primeira);
        assert_eq!(cena.retomada(&a, "a"), Some(128));
    }

    #[test]
    fn recusa_disco_cheio_estado_de_outro_texto_e_pasta_em_uso() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        let e = &cena.estados[&128];
        let pouco = a.guardar(&chave("a"), &cena.tokens[..128], e, MINIMO_LIVRE - 1);
        assert!(matches!(pouco, Err(ErroFoto::PoucoEspaco { .. })));
        let outro = a.guardar(&chave("a"), &cena.tokens[..129], e, SOBRA);
        assert!(matches!(outro, Err(ErroFoto::Formato(_))));
        assert_eq!(pasta.quantos(), (0, 0));
        assert!(ArmazemConversas::abrir(&pasta.0, SEM_TETO, SEM_TETO).is_err());
        drop(a);
        assert!(ArmazemConversas::abrir(&pasta.0, SEM_TETO, SEM_TETO).is_ok());
    }

    #[test]
    fn pagina_e_presa_a_todo_o_texto_antes_dela() {
        let cena = &*CENA;
        let texto = &cena.tokens[..256];
        let nomes = nomes_das_paginas(&chave("a"), texto).unwrap();
        // As mesmas 128 palavras depois de outro começo são outra página.
        let mut outro_comeco = texto.to_vec();
        outro_comeco[0] ^= 1;
        let outros = nomes_das_paginas(&chave("a"), &outro_comeco).unwrap();
        assert_ne!(nomes[1], outros[1]);

        // Um ponto inteiro, com soma certa, que aponta as páginas fora da ordem do texto.
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        cena.guardar(&a, "a", 256);
        let fim = so_o_fim(&cena.estados[&256]).unwrap();
        let foto = foto::fotografar(&chave("a"), texto, &fim).unwrap();
        let trocados = [nomes[1].clone(), nomes[0].clone()];
        fs::write(&pasta.arquivos("pontos")[0], montar_ponto(&trocados, &foto)).unwrap();
        assert_eq!(cena.retomada(&a, "a"), None);
    }

    #[test]
    fn nada_passa_de_um_dono_para_outro() {
        let cena = &*CENA;
        let pasta = Pasta::nova();
        let a = pasta.abrir(SEM_TETO);
        cena.guardar(&a, "a", 262);
        // Outro dono, com o mesmo nome de conversa e o mesmo texto.
        let mut outro = chave("a");
        outro.dono = "outro".to_string();
        assert!(a.ultima(&outro, &cena.molde).unwrap().is_none());
        let comeco = a.buscar_comeco(&outro, &cena.tokens, 0, &cena.molde);
        assert!(comeco.unwrap().is_none());
        let (texto, e) = (&cena.tokens[..262], &cena.estados[&262]);
        a.guardar(&outro, texto, e, SOBRA).unwrap();
        assert_eq!(pasta.quantos(), (4, 2));
        // Apagar a de um não mexe na do outro.
        assert_eq!(a.apagar_conversa("outro", "a").unwrap(), 1);
        assert_eq!(pasta.quantos(), (2, 1));
        assert_eq!(cena.retomada(&a, "a"), Some(262));
    }

    #[cfg(unix)]
    #[test]
    fn pasta_so_abre_para_o_usuario() {
        use std::os::unix::fs::PermissionsExt;
        let pasta = Pasta::nova();
        let _a = pasta.abrir(SEM_TETO);
        for nossa in ["", "paginas", "pontos"] {
            let modo = fs::metadata(pasta.0.join(nossa)).unwrap().permissions();
            assert_eq!(modo.mode() & 0o777, 0o700);
        }
    }
}
