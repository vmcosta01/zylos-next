//! F95: a tela do PC no app, com um computador de mentira do outro lado.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{bail, Result};
use zylos_ferramentas::mobile::{achar, Alvo, Elemento};
use zylos_gateway::celular::maos::Maos;
use zylos_gateway::celular::tela::{Computador, Permissao};
use zylos_gateway::celular::video::Compressor;
use zylos_gateway::remote_input::InjetorEntrada;
use zylos_gateway::sala_controle::Tela;
use zylos_tela::RgbaImage;

use crate::{aba_celular, adb, ate, no_banco, Pc, LENTO, PIN};

/// Anota o que o celular mandou em vez de mexer na máquina do teste.
#[derive(Default)]
struct Anotador(Mutex<Vec<String>>);

impl Anotador {
    fn anotar(&self, o_que: String) -> Result<(), String> {
        let mut lista = self.0.lock().map_err(|e| e.to_string())?;
        lista.push(o_que);
        Ok(())
    }

    fn tem(&self, o_que: &str) -> bool {
        self.0.lock().is_ok_and(|l| l.iter().any(|x| x == o_que))
    }
}

impl InjetorEntrada for Anotador {
    fn clique(&self, _: i32, _: i32, botao: &str) -> Result<(), String> {
        self.anotar(format!("clique {botao}"))
    }
    fn tecla(&self, tecla: &str, apertada: bool) -> Result<(), String> {
        self.anotar(format!("tecla {tecla} {apertada}"))
    }
    fn mover(&self, _: i32, _: i32) -> Result<(), String> {
        self.anotar("mover".into())
    }
    fn botao(&self, botao: &str, apertado: bool) -> Result<(), String> {
        self.anotar(format!("botao {botao} {apertado}"))
    }
    fn texto(&self, texto: &str) -> Result<(), String> {
        self.anotar(format!("texto {texto}"))
    }
}

const LARGURA: u32 = 1280;
const ALTURA: u32 = 720;

struct Monitor;

impl Tela for Monitor {
    fn tamanho(&self) -> Result<(u32, u32), String> {
        Ok((LARGURA, ALTURA))
    }
}

struct PcDeMentira(Arc<Anotador>);

/// Um vídeo de verdade (H.264 Main, 320x180, todo magenta, 12 quadros) no lugar da placa.
struct Clipe(std::vec::IntoIter<Vec<u8>>);

impl Clipe {
    fn novo() -> Self {
        const INICIO: [u8; 4] = [0, 0, 1, 0x65];
        let clipe = include_bytes!("magenta.h264");
        // O primeiro quadro leva junto o que vem antes dele (SPS e PPS).
        let chave = clipe.windows(4).position(|j| j == INICIO).unwrap_or(0);
        let mut cortes: Vec<usize> = (chave + 3..clipe.len().saturating_sub(3))
            .filter(|&i| clipe[i..i + 3] == [0, 0, 1])
            .collect();
        cortes.push(clipe.len());
        let mut de = 0;
        let quadros: Vec<_> = cortes
            .into_iter()
            .map(|ate| clipe[std::mem::replace(&mut de, ate)..ate].to_vec())
            .collect();
        Self(quadros.into_iter())
    }
}

impl Compressor for Clipe {
    fn comprimir(&mut self, _: Vec<u8>, chave: bool) -> Result<Vec<u8>, String> {
        if chave {
            *self = Self::novo();
        }
        Ok(self.0.next().unwrap_or_default())
    }
    fn taxa(&mut self, _: u32) {}
}

impl Computador for PcDeMentira {
    fn fotografar(&self) -> Result<RgbaImage, String> {
        let mut imagem = RgbaImage::new(LARGURA, ALTURA);
        for (x, y, p) in imagem.enumerate_pixels_mut() {
            p.0 = [(x / 5) as u8, (y / 3) as u8, 160, 255];
        }
        Ok(imagem)
    }
    fn cursor(&self) -> Option<(f64, f64)> {
        None
    }
    fn compressor(&self, _: u32, _: u32, _: u32) -> Result<Box<dyn Compressor>, String> {
        Ok(Box::new(Clipe::novo()))
    }
    fn maos(&self) -> Result<Maos, String> {
        Ok(Maos::nova(self.0.clone(), Arc::new(Monitor)))
    }
    fn copiado(&self) -> Result<String, String> {
        Ok("texto do PC".into())
    }
    fn copiar(&self, texto: &str) -> Result<(), String> {
        self.0.anotar(format!("copiar {texto}"))
    }
}

impl Pc {
    /// Libera no PC, abre com o PIN, clica, digita e para pelo PC.
    pub async fn ver_o_pc(&self) -> Result<()> {
        let anotador = Arc::new(Anotador::default());
        self.relay
            .tela
            .trocar_computador(Arc::new(PcDeMentira(anotador.clone())));
        self.relay
            .store
            .definir_tela(&self.tenant, &self.id, Permissao::Mexer)
            .map_err(no_banco)?;
        let aba = adb::esperar_parado("a aba Celular", LENTO, aba_celular).await?;
        adb::tocar_em(aba).await?;
        adb::tocar("Ver e mexer no PC").await?;
        adb::esperar_texto("Confirme que é você", LENTO).await?;
        adb::escrever(0, PIN).await?;
        adb::tocar("Confirmar").await?;
        // Os botões só dizem que a sessão abriu; o aviso some quando o primeiro quadro é desenhado.
        adb::esperar_texto("Toque direto", LENTO).await?;
        adb::esperar("a imagem do PC", LENTO, |t| {
            let abrindo = |e: &Elemento| e.visivel() && e.texto.starts_with("Abrindo a tela");
            (!t.iter().any(abrindo)).then_some(())
        })
        .await?;
        // Só o vídeo é magenta: em JPEG, a tela de mentira é outra.
        ate("o vídeo do PC na tela", LENTO, || async {
            Ok((adb::pontos_magenta().await? > 10_000).then_some(()))
        })
        .await?;
        adb::shell("input tap 400 700").await?;
        chegou(&anotador, "botao left false").await?;
        adb::tocar("Atalhos").await?;
        // Antes de o painel abrir, "Esc" acharia o "Já escolhi" da página de trás.
        adb::esperar_texto("Menu Iniciar", LENTO).await?;
        adb::tocar("Esc").await?;
        chegou(&anotador, "tecla Escape false").await?;
        adb::tocar("Trazer texto copiado").await?;
        adb::esperar_texto("O texto do PC foi copiado para o celular.", LENTO).await?;
        self.relay.tela.parar("parada no PC");
        adb::esperar_texto("Pararam a tela do PC no próprio PC.", LENTO).await
    }

    /// Com a pasta escolhida no PC, baixa um arquivo e o guarda com a janela do Android.
    pub async fn baixar_arquivo(&self) -> Result<()> {
        const NOME: &str = "conta-e2e.txt";
        const CONTEUDO: &str = "doze reais";
        let pasta = tempfile::tempdir()?;
        std::fs::write(pasta.path().join(NOME), CONTEUDO)?;
        self.relay
            .store
            .definir_pasta(&self.tenant, pasta.path().to_str())
            .map_err(no_banco)?;
        // O aviso de conexão perdida só sai com um toque, e pode estar por cima dos botões.
        let fechar = Alvo::Texto("Fechar notificação".into());
        if let Some(x) = achar(&adb::tela().await?, &fechar) {
            adb::tocar_em(x.centro()).await?;
        }
        adb::tocar("Já escolhi").await?;
        adb::tocar(&format!("Baixar {NOME}")).await?;
        adb::esperar_texto("Confirme que é você", LENTO).await?;
        adb::escrever(0, PIN).await?;
        adb::tocar("Confirmar").await?;
        // O botão de salvar da janela do Android; o texto muda com o idioma.
        let salvar = adb::esperar_parado("o botão de salvar", LENTO, |t| {
            t.iter()
                .find(|e| e.visivel() && e.id.ends_with("button1"))
                .map(Elemento::centro)
        })
        .await?;
        adb::tocar_em(salvar).await?;
        adb::esperar_texto("Arquivo guardado no celular.", LENTO).await?;
        // Com a barra no fim: `/sdcard` é um atalho, e o `find` não entra num atalho.
        let achado = adb::shell(&format!("find /sdcard/ -name {NOME} -exec cat {{}} +")).await?;
        if achado != CONTEUDO {
            let pasta = adb::shell("ls -l /sdcard/Download").await;
            bail!("o celular guardou {achado:?}; na pasta Download: {pasta:?}");
        }
        Ok(())
    }
}

async fn chegou(anotador: &Anotador, o_que: &str) -> Result<()> {
    ate(o_que, Duration::from_secs(20), || async {
        Ok(anotador.tem(o_que).then_some(()))
    })
    .await
}
