//! F95: a tela do PC no app, com um computador de mentira do outro lado.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{ensure, Result};
use zylos_ferramentas::mobile::Elemento;
use zylos_gateway::celular::maos::Maos;
use zylos_gateway::celular::tela::{Computador, Permissao};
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
        adb::shell("input tap 400 700").await?;
        chegou(&anotador, "botao left false").await?;
        adb::tocar("Atalhos").await?;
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
        let achado = adb::shell(&format!("find /sdcard -name {NOME} -exec cat {{}} +")).await?;
        ensure!(achado == CONTEUDO, "o celular guardou {achado:?}");
        Ok(())
    }
}

async fn chegou(anotador: &Anotador, o_que: &str) -> Result<()> {
    ate(o_que, Duration::from_secs(20), || async {
        Ok(anotador.tem(o_que).then_some(()))
    })
    .await
}
