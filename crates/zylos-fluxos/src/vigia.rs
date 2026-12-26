//! Vigia de arquivos para os gatilhos "arquivo mudou" (F59.6, base do F34.12).
//!
//! O sistema avisa quando algo muda (crate `notify`) em vez de a pasta ser varrida a cada
//! poucos segundos. Os avisos crus passam pelo [`Juntador`], que fecha um lote numa janela
//! fixa de [`JANELA`] a partir do primeiro aviso:
//!
//! - criar e apagar o mesmo arquivo dentro da janela se anulam;
//! - apagar e criar de novo vira "alterado";
//! - apagar uma pasta engole os avisos dos arquivos de dentro.
//!
//! Se a pasta vigiada for apagada, a [`Vigia`] morre ([`Vigia::viva`] diz `false`) e quem a
//! usa cria outra quando a pasta voltar. Se o sistema não deixar vigiar (limite de vigias do
//! inotify, por exemplo), [`Vigia::nova`] devolve [`ErroVigia`] e quem chama volta à varredura;
//! nada aqui derruba o processo.
//!
//! Ideia de rokartur/rscode (Apache-2.0), sem código copiado.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use notify::event::{ModifyKind, RenameMode};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

/// Tempo que um lote fica aberto depois do primeiro aviso.
pub const JANELA: Duration = Duration::from_millis(75);

/// O que aconteceu com um caminho dentro de um lote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mudanca {
    Criado,
    Alterado,
    Apagado,
}

/// Junta avisos numa janela fixa de [`JANELA`].
#[derive(Debug, Default)]
pub struct Juntador {
    inicio: Option<Instant>,
    mudancas: BTreeMap<PathBuf, Mudanca>,
    /// O que nasceu neste lote, mesmo que saia como "alterado" (apagado e criado de novo).
    criados: BTreeSet<PathBuf>,
}

impl Juntador {
    /// Anota um aviso. A janela começa no primeiro aviso de um lote.
    pub fn anotar(&mut self, caminho: PathBuf, m: Mudanca, agora: Instant) {
        self.inicio.get_or_insert(agora);
        if m == Mudanca::Criado {
            self.criados.insert(caminho.clone());
        }
        let antes = self.mudancas.get(&caminho).copied();
        match (antes, m) {
            (Some(Mudanca::Criado), Mudanca::Apagado) => {
                self.mudancas.remove(&caminho);
            }
            (Some(Mudanca::Criado), Mudanca::Alterado) => {}
            (Some(Mudanca::Apagado), Mudanca::Criado) => {
                self.mudancas.insert(caminho, Mudanca::Alterado);
            }
            _ => {
                self.mudancas.insert(caminho, m);
            }
        }
    }

    /// Entrega o lote se a janela já fechou; senão, nada.
    pub fn colher(&mut self, agora: Instant) -> Vec<(PathBuf, Mudanca)> {
        match self.inicio {
            Some(t) if agora.duration_since(t) >= JANELA => {}
            _ => return Vec::new(),
        }
        self.inicio = None;
        self.criados.clear();
        let lote = std::mem::take(&mut self.mudancas);
        let apagados: Vec<PathBuf> = lote
            .iter()
            .filter(|(_, m)| **m == Mudanca::Apagado)
            .map(|(p, _)| p.clone())
            .collect();
        lote.into_iter()
            .filter(|(p, _)| !apagados.iter().any(|d| p != d && p.starts_with(d)))
            .collect()
    }
}

/// Por que a vigia não começou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroVigia {
    /// O sistema não deixa vigiar mais pastas (ex.: `fs.inotify.max_user_watches`).
    Limite,
    /// Qualquer outro problema do sistema.
    Outro(String),
}

impl fmt::Display for ErroVigia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Limite => write!(f, "limite de vigias do sistema atingido"),
            Self::Outro(m) => write!(f, "a vigia de arquivos não começou: {m}"),
        }
    }
}

impl From<notify::Error> for ErroVigia {
    fn from(e: notify::Error) -> Self {
        match e.kind {
            notify::ErrorKind::MaxFilesWatch => Self::Limite,
            _ => Self::Outro(e.to_string()),
        }
    }
}

#[derive(Default)]
struct Fila {
    juntador: Juntador,
    erro: Option<String>,
}

/// Vigia uma pasta e entrega, em lotes, os arquivos que mudaram.
pub struct Vigia {
    raiz: PathBuf,
    /// A raiz como o sistema a escreve nos avisos (no macOS, `/private/var/...`).
    raiz_real: PathBuf,
    ignorar: Vec<String>,
    fila: Arc<Mutex<Fila>>,
    observador: Mutex<RecommendedWatcher>,
}

impl Vigia {
    /// Começa a vigiar `raiz`, sem entrar nas pastas cujo nome está em `ignorar`.
    ///
    /// A raiz é vigiada sem descer e cada pasta de primeiro nível que não é ignorada é vigiada
    /// com tudo o que tem dentro: assim `target/` ou `node_modules/` não gastam vigias do
    /// sistema. Pastas novas de primeiro nível entram em [`Vigia::colher`].
    pub fn nova(raiz: &Path, ignorar: &[&str]) -> Result<Self, ErroVigia> {
        let fila = Arc::new(Mutex::new(Fila::default()));
        let f2 = Arc::clone(&fila);
        let mut observador = notify::recommended_watcher(move |ev: notify::Result<Event>| {
            let Ok(mut f) = f2.lock() else { return };
            match ev {
                Ok(ev) => anotar_evento(&mut f.juntador, ev, Instant::now()),
                Err(e) => f.erro = Some(e.to_string()),
            }
        })?;
        observador.watch(raiz, RecursiveMode::NonRecursive)?;
        let ignorar: Vec<String> = ignorar.iter().map(|s| (*s).to_string()).collect();
        let es = std::fs::read_dir(raiz).map_err(|e| ErroVigia::Outro(e.to_string()))?;
        for e in es.flatten() {
            let nome = e.file_name().to_string_lossy().into_owned();
            let pasta = e.file_type().is_ok_and(|t| t.is_dir());
            if pasta && !ignorar.contains(&nome) {
                observador.watch(&e.path(), RecursiveMode::Recursive)?;
            }
        }
        Ok(Self {
            raiz: raiz.to_path_buf(),
            raiz_real: raiz.canonicalize().unwrap_or_else(|_| raiz.to_path_buf()),
            ignorar,
            fila,
            observador: Mutex::new(observador),
        })
    }

    /// `false` quando a pasta sumiu ou o sistema avisou um erro: crie outra vigia.
    pub fn viva(&self) -> bool {
        self.raiz.is_dir() && self.fila.lock().is_ok_and(|f| f.erro.is_none())
    }

    /// O lote fechado, como caminhos relativos com `/`, sem pastas e sem os ignorados.
    pub fn colher(&self, agora: Instant) -> Vec<(String, Mudanca)> {
        let (criados, lote) = match self.fila.lock() {
            Ok(mut f) => (f.juntador.criados.clone(), f.juntador.colher(agora)),
            Err(_) => return Vec::new(),
        };
        let mut saem = Vec::new();
        for (caminho, m) in lote {
            let Some(rel) = self.relativo(&caminho) else {
                continue;
            };
            if rel.is_empty() || rel.split('/').any(|c| self.ignorar.iter().any(|i| i == c)) {
                continue;
            }
            if m != Mudanca::Apagado && caminho.is_dir() {
                // Pasta já vigiada que só mudou (no Windows, a data dela muda quando um arquivo
                // de dentro é criado ou apagado) não é pasta nova.
                if !rel.contains('/') && criados.contains(&caminho) {
                    if let Ok(mut o) = self.observador.lock() {
                        let _ = o.watch(&caminho, RecursiveMode::Recursive);
                    }
                    // O que entrou antes da vigia começar não deu aviso: sai como criado.
                    for dentro in self.arquivos_em(&caminho) {
                        saem.push((dentro, Mudanca::Criado));
                    }
                }
                continue;
            }
            saem.push((rel, m));
        }
        saem
    }

    /// Arquivos de dentro de `pasta` (relativos à raiz), sem os ignorados.
    fn arquivos_em(&self, pasta: &Path) -> Vec<String> {
        let mut achados = Vec::new();
        let mut pilha = vec![pasta.to_path_buf()];
        while let Some(d) = pilha.pop() {
            let Ok(es) = std::fs::read_dir(&d) else {
                continue;
            };
            for e in es.flatten() {
                let Ok(tipo) = e.file_type() else { continue };
                let nome = e.file_name().to_string_lossy().into_owned();
                if tipo.is_symlink() || self.ignorar.contains(&nome) {
                    continue;
                }
                if tipo.is_dir() {
                    pilha.push(e.path());
                } else if let Some(rel) = self.relativo(&e.path()) {
                    achados.push(rel);
                }
            }
        }
        achados
    }

    fn relativo(&self, caminho: &Path) -> Option<String> {
        let rel = caminho
            .strip_prefix(&self.raiz)
            .or_else(|_| caminho.strip_prefix(&self.raiz_real))
            .ok()?;
        Some(rel.to_string_lossy().replace('\\', "/"))
    }
}

/// Traduz um aviso do sistema para o [`Juntador`].
fn anotar_evento(j: &mut Juntador, ev: Event, agora: Instant) {
    let conforme_existe = |p: &Path| {
        if p.exists() {
            Mudanca::Alterado
        } else {
            Mudanca::Apagado
        }
    };
    match ev.kind {
        EventKind::Access(_) => {}
        EventKind::Create(_) => ev
            .paths
            .into_iter()
            .for_each(|p| j.anotar(p, Mudanca::Criado, agora)),
        EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(RenameMode::From)) => ev
            .paths
            .into_iter()
            .for_each(|p| j.anotar(p, Mudanca::Apagado, agora)),
        EventKind::Modify(ModifyKind::Name(RenameMode::To)) => ev
            .paths
            .into_iter()
            .for_each(|p| j.anotar(p, Mudanca::Criado, agora)),
        EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => {
            let mut ps = ev.paths.into_iter();
            if let Some(de) = ps.next() {
                j.anotar(de, Mudanca::Apagado, agora);
            }
            ps.for_each(|p| j.anotar(p, Mudanca::Criado, agora));
        }
        _ => ev.paths.into_iter().for_each(|p| {
            let m = conforme_existe(&p);
            j.anotar(p, m, agora);
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn janela_fixa_a_partir_do_primeiro_aviso() {
        let mut j = Juntador::default();
        let t = Instant::now();
        j.anotar(p("/r/a"), Mudanca::Alterado, t);
        j.anotar(p("/r/b"), Mudanca::Alterado, t + Duration::from_millis(70));
        assert!(j.colher(t + Duration::from_millis(74)).is_empty());
        let lote = j.colher(t + JANELA);
        assert_eq!(lote.len(), 2);
        assert!(j.colher(t + JANELA * 3).is_empty(), "lote já entregue");
    }

    #[test]
    fn criar_e_apagar_se_anulam_e_apagar_e_criar_vira_alterado() {
        let mut j = Juntador::default();
        let t = Instant::now();
        j.anotar(p("/r/tmp"), Mudanca::Criado, t);
        j.anotar(p("/r/tmp"), Mudanca::Alterado, t);
        j.anotar(p("/r/tmp"), Mudanca::Apagado, t);
        j.anotar(p("/r/a"), Mudanca::Apagado, t);
        j.anotar(p("/r/a"), Mudanca::Criado, t);
        assert_eq!(j.colher(t + JANELA), vec![(p("/r/a"), Mudanca::Alterado)]);
    }

    #[test]
    fn apagar_pasta_engole_os_filhos() {
        let mut j = Juntador::default();
        let t = Instant::now();
        j.anotar(p("/r/src/a.rs"), Mudanca::Alterado, t);
        j.anotar(p("/r/src/b.rs"), Mudanca::Apagado, t);
        j.anotar(p("/r/src"), Mudanca::Apagado, t);
        j.anotar(p("/r/srcx"), Mudanca::Alterado, t);
        assert_eq!(
            j.colher(t + JANELA),
            vec![
                (p("/r/src"), Mudanca::Apagado),
                (p("/r/srcx"), Mudanca::Alterado)
            ]
        );
    }

    #[test]
    fn renomear_vira_apagado_e_criado() {
        let mut j = Juntador::default();
        let t = Instant::now();
        let ev = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
            .add_path(p("/r/velho"))
            .add_path(p("/r/novo"));
        anotar_evento(&mut j, ev, t);
        assert_eq!(
            j.colher(t + JANELA),
            vec![
                (p("/r/novo"), Mudanca::Criado),
                (p("/r/velho"), Mudanca::Apagado)
            ]
        );
    }

    /// Espera o sistema entregar um lote não vazio (até 5 s).
    fn esperar(v: &Vigia) -> Vec<(String, Mudanca)> {
        let fim = Instant::now() + Duration::from_secs(5);
        let mut tudo = Vec::new();
        while Instant::now() < fim {
            std::thread::sleep(JANELA);
            let lote = v.colher(Instant::now());
            if !lote.is_empty() {
                tudo.extend(lote);
                // Deixa chegar o resto de uma rajada.
                std::thread::sleep(JANELA * 4);
                tudo.extend(v.colher(Instant::now() + JANELA));
                return tudo;
            }
        }
        tudo
    }

    #[test]
    fn vigia_ve_arquivo_e_ignora_target() {
        let t = tempfile::tempdir().unwrap();
        let raiz = t.path();
        std::fs::create_dir_all(raiz.join("src")).unwrap();
        std::fs::create_dir_all(raiz.join("target")).unwrap();
        let v = Vigia::nova(raiz, &["target"]).unwrap();
        std::fs::write(raiz.join("target/x.o"), "x").unwrap();
        std::fs::write(raiz.join("src/a.rs"), "fn a() {}").unwrap();
        let lote = esperar(&v);
        assert!(lote.iter().any(|(c, _)| c == "src/a.rs"), "{lote:?}");
        assert!(
            lote.iter().all(|(c, _)| !c.starts_with("target")),
            "{lote:?}"
        );
    }

    #[test]
    fn pasta_nova_de_primeiro_nivel_passa_a_ser_vigiada() {
        let t = tempfile::tempdir().unwrap();
        let raiz = t.path();
        let v = Vigia::nova(raiz, &[]).unwrap();
        std::fs::create_dir_all(raiz.join("docs")).unwrap();
        // A pasta não sai no lote, mas é ao colher que ela passa a ser vigiada.
        std::thread::sleep(JANELA * 4);
        assert!(v.colher(Instant::now() + JANELA).is_empty());
        std::fs::write(raiz.join("docs/a.md"), "x").unwrap();
        let lote = esperar(&v);
        assert!(lote.iter().any(|(c, _)| c == "docs/a.md"), "{lote:?}");
    }

    #[test]
    fn arquivos_de_pasta_nova_antes_da_vigia_saem_como_criados() {
        let t = tempfile::tempdir().unwrap();
        let raiz = t.path();
        let v = Vigia::nova(raiz, &["target"]).unwrap();
        std::fs::create_dir_all(raiz.join("lib/sub")).unwrap();
        std::fs::create_dir_all(raiz.join("lib/target")).unwrap();
        std::fs::write(raiz.join("lib/sub/a.rs"), "x").unwrap();
        std::fs::write(raiz.join("lib/target/b.o"), "x").unwrap();
        let lote = esperar(&v);
        assert!(
            lote.contains(&("lib/sub/a.rs".to_string(), Mudanca::Criado)),
            "{lote:?}"
        );
        assert!(lote.iter().all(|(c, _)| !c.contains("target")), "{lote:?}");
    }

    /// No Windows, mexer num arquivo muda também a data da pasta dele, e a raiz avisa.
    #[test]
    fn pasta_conhecida_que_so_mudou_nao_solta_os_arquivos_de_dentro() {
        let t = tempfile::tempdir().unwrap();
        let notas = t.path().join("notas");
        std::fs::create_dir_all(&notas).unwrap();
        std::fs::write(notas.join("a.md"), "x").unwrap();
        let v = Vigia::nova(t.path(), &[]).unwrap();
        let antes = std::fs::metadata(&notas).unwrap().permissions();
        let mut so_leitura = antes.clone();
        so_leitura.set_readonly(true);
        std::fs::set_permissions(&notas, so_leitura).unwrap();
        std::fs::set_permissions(&notas, antes).unwrap();
        std::thread::sleep(JANELA * 4);
        let lote = v.colher(Instant::now() + JANELA);
        assert!(lote.is_empty(), "{lote:?}");
    }

    #[test]
    fn raiz_apagada_mata_a_vigia() {
        let t = tempfile::tempdir().unwrap();
        let raiz = t.path().join("proj");
        std::fs::create_dir_all(&raiz).unwrap();
        let v = Vigia::nova(&raiz, &[]).unwrap();
        assert!(v.viva());
        std::fs::remove_dir_all(&raiz).unwrap();
        assert!(!v.viva());
    }
}
