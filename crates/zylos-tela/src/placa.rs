//! F95 95.3: comprime a tela em H.264 com a placa de vídeo, pelo Media Foundation, com o menor
//! atraso. Sem placa que sirva, usa o compressor do próprio Windows.

use std::collections::VecDeque;
use std::mem::ManuallyDrop;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::core::{Interface, GUID};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED,
};
use windows::Win32::System::Variant::VARIANT;

use crate::video::{codec, tem_chave};

const QUADROS_POR_SEGUNDO: u32 = 30;
/// Um quadro, em unidades de 100 ns.
const DURACAO: i64 = 10_000_000 / QUADROS_POR_SEGUNDO as i64;
/// Sem lugar para um quadro novo por este tempo, a placa travou.
const PRAZO: Duration = Duration::from_secs(2);
/// O primeiro quadro espera a placa acordar; os outros saem em poucos milissegundos.
const ESPERA_DO_PRIMEIRO: Duration = Duration::from_millis(500);
const ESPERA: Duration = Duration::from_millis(100);

enum Pedido {
    Quadro {
        nv12: Vec<u8>,
        chave: bool,
        resposta: Sender<Result<Vec<u8>, String>>,
    },
    Taxa(u32),
}

/// Os objetos COM não mudam de thread: uma só é dona de tudo e atende os pedidos.
pub struct Placa {
    pedidos: Option<Sender<Pedido>>,
    thread: Option<JoinHandle<()>>,
    na_placa: bool,
}

impl Placa {
    pub fn abrir(largura: u32, altura: u32, bits: u32) -> Result<Self, String> {
        let (pedidos, fila) = channel();
        let (pronta, abriu) = channel();
        let thread = std::thread::Builder::new()
            .name("video-da-tela".into())
            .spawn(move || atender((largura, altura), bits, &fila, &pronta))
            .map_err(|e| format!("abrir a thread do vídeo: {e}"))?;
        let mut placa = Self {
            pedidos: Some(pedidos),
            thread: Some(thread),
            na_placa: false,
        };
        placa.na_placa = abriu.recv().map_err(|_| parou())??;
        Ok(placa)
    }

    /// Quem comprime é a placa de vídeo, e não o processador?
    pub fn na_placa(&self) -> bool {
        self.na_placa
    }

    /// Bloqueia até sair um quadro em Annex B; vazio se o compressor ainda não soltou nada.
    pub fn comprimir(&self, nv12: Vec<u8>, chave: bool) -> Result<Vec<u8>, String> {
        let (resposta, saiu) = channel();
        self.pedir(Pedido::Quadro {
            nv12,
            chave,
            resposta,
        })?;
        saiu.recv().map_err(|_| parou())?
    }

    /// Muda a taxa no meio; compressor que não aceita segue com a antiga.
    pub fn taxa(&self, bits: u32) {
        let _ = self.pedir(Pedido::Taxa(bits));
    }

    fn pedir(&self, pedido: Pedido) -> Result<(), String> {
        let pedidos = self.pedidos.as_ref().ok_or_else(parou)?;
        pedidos.send(pedido).map_err(|_| parou())
    }
}

impl Drop for Placa {
    fn drop(&mut self) {
        // Fechar a fila é o que faz a thread acabar.
        self.pedidos = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn parou() -> String {
    "o compressor de vídeo parou".into()
}

fn atender(
    lados: (u32, u32),
    bits: u32,
    fila: &Receiver<Pedido>,
    pronta: &Sender<Result<bool, String>>,
) {
    // As variáveis caem na ordem inversa: o compressor morre antes de o Windows ser desligado.
    let aberto = Windows::ligar().and_then(|w| Ok((w, Compressor::abrir(lados, bits)?)));
    let (_windows, mut compressor) = match aberto {
        Ok(aberto) => aberto,
        Err(e) => {
            let _ = pronta.send(Err(e));
            return;
        }
    };
    let _ = pronta.send(Ok(compressor.na_placa));
    for pedido in fila {
        match pedido {
            Pedido::Quadro {
                nv12,
                chave,
                resposta,
            } => {
                let _ = resposta.send(compressor.comprimir(&nv12, chave));
            }
            Pedido::Taxa(bits) => compressor.ajustar(&CODECAPI_AVEncCommonMeanBitRate, bits),
        }
    }
}

/// O Media Foundation ligado nesta thread.
struct Windows;

impl Windows {
    fn ligar() -> Result<Self, String> {
        // SAFETY: a thread é nossa e ainda não usou COM.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
            .ok()
            .map_err(|e| format!("ligar o COM: {e}"))?;
        // SAFETY: COM ligado acima; o `MFShutdown` do Drop faz o par.
        if let Err(e) = unsafe { MFStartup(MF_VERSION, MFSTARTUP_LITE) } {
            // SAFETY: desfaz o CoInitializeEx acima.
            unsafe { CoUninitialize() };
            return Err(format!("ligar o Media Foundation: {e}"));
        }
        Ok(Self)
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        // SAFETY: par do que `ligar` fez, na mesma thread, já sem objetos COM vivos.
        unsafe {
            let _ = MFShutdown();
            CoUninitialize();
        }
    }
}

struct Compressor {
    transformador: IMFTransform,
    ajustes: Option<ICodecAPI>,
    /// Só os assíncronos (os da placa) avisam por eventos.
    eventos: Option<IMFMediaEventGenerator>,
    entrada: u32,
    saida: u32,
    na_placa: bool,
    quadros: i64,
    /// Quantos quadros a placa já disse que aceita.
    lugares: u32,
    prontos: VecDeque<Vec<u8>>,
    saiu: bool,
}

impl Compressor {
    fn abrir(lados: (u32, u32), bits: u32) -> Result<Self, String> {
        let mut motivo = "este Windows não tem compressor H.264".to_string();
        for (tipo, na_placa) in [
            (MFT_ENUM_FLAG_HARDWARE, true),
            (MFT_ENUM_FLAG_SYNCMFT, false),
        ] {
            for ativador in procurar(tipo)? {
                match Self::montar(&ativador, na_placa, lados, bits) {
                    Ok(c) => return Ok(c),
                    Err(e) => motivo = format!("abrir o compressor: {e}"),
                }
            }
        }
        Err(motivo)
    }

    fn montar(
        ativador: &IMFActivate,
        na_placa: bool,
        lados: (u32, u32),
        bits: u32,
    ) -> windows::core::Result<Self> {
        // SAFETY: o ativador veio do MFTEnumEx nesta thread.
        let transformador: IMFTransform = unsafe { ativador.ActivateObject() }?;
        // SAFETY: consulta e destrava um objeto vivo; sem atributos, ele é síncrono.
        let assincrono = unsafe {
            match transformador.GetAttributes() {
                Ok(a) if a.GetUINT32(&MF_TRANSFORM_ASYNC).unwrap_or(0) != 0 => {
                    a.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1)?;
                    true
                }
                _ => false,
            }
        };
        let (mut entrada, mut saida) = ([0], [0]);
        // SAFETY: os vetores vivem durante a chamada. Quem não a implementa usa 0 e 0.
        let _ = unsafe { transformador.GetStreamIDs(&mut entrada, &mut saida) };
        let c = Self {
            ajustes: transformador.cast().ok(),
            eventos: assincrono.then(|| transformador.cast()).transpose()?,
            entrada: entrada[0],
            saida: saida[0],
            na_placa,
            quadros: 0,
            lugares: 0,
            prontos: VecDeque::new(),
            saiu: false,
            transformador,
        };
        c.ajustar(
            &CODECAPI_AVEncCommonRateControlMode,
            eAVEncCommonRateControlMode_CBR.0 as u32,
        );
        c.ajustar(&CODECAPI_AVEncCommonMeanBitRate, bits);
        c.ajustar(&CODECAPI_AVLowLatencyMode, true);
        c.ajustar(&CODECAPI_AVEncMPVDefaultBPictureCount, 0u32);
        // Quadro-chave só quando se pede: a ligação não perde pedaços.
        c.ajustar(&CODECAPI_AVEncMPVGOPSize, 3000u32);

        let de_saida = tipo_de_video(&MFVideoFormat_H264, lados)?;
        // SAFETY: atributos num tipo recém-criado; a saída vem antes da entrada, como o
        // compressor exige, e só então ele começa.
        unsafe {
            de_saida.SetUINT32(&MF_MT_AVG_BITRATE, bits)?;
            de_saida.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32)?;
            c.transformador.SetOutputType(c.saida, &de_saida, 0)?;
            let de_entrada = tipo_de_video(&MFVideoFormat_NV12, lados)?;
            c.transformador.SetInputType(c.entrada, &de_entrada, 0)?;
            c.transformador
                .ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            c.transformador
                .ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
        }
        Ok(c)
    }

    /// Cada compressor aceita os ajustes que quer; os recusados ficam no padrão dele.
    fn ajustar(&self, qual: &GUID, valor: impl Into<VARIANT>) {
        if let Some(ajustes) = &self.ajustes {
            // SAFETY: a chave e o valor vivem durante a chamada.
            let _ = unsafe { ajustes.SetValue(qual, &valor.into()) };
        }
    }

    fn comprimir(&mut self, nv12: &[u8], chave: bool) -> Result<Vec<u8>, String> {
        let comecou = Instant::now();
        while self.eventos.is_some() && self.lugares == 0 {
            if !self.acompanhar(comecou + PRAZO)? {
                return Err("a placa de vídeo não respondeu".into());
            }
        }
        let amostra = self.amostra(nv12).map_err(|e| format!("quadro: {e}"))?;
        if chave {
            self.ajustar(&CODECAPI_AVEncVideoForceKeyFrame, 1u32);
        }
        // SAFETY: amostra e transformador vivos, nesta thread; há lugar, conferido acima.
        unsafe { self.transformador.ProcessInput(self.entrada, &amostra, 0) }
            .map_err(|e| format!("mandar o quadro: {e}"))?;
        self.quadros += 1;

        if self.eventos.is_some() {
            self.lugares -= 1;
            let espera = if self.saiu {
                ESPERA
            } else {
                ESPERA_DO_PRIMEIRO
            };
            let limite = Instant::now() + espera;
            while self.prontos.is_empty() && self.acompanhar(limite)? {}
        } else {
            while let Some(quadro) = self.tirar()? {
                self.prontos.push_back(quadro);
            }
        }
        let quadro = self.prontos.pop_front().unwrap_or_default();
        self.saiu |= !quadro.is_empty();
        Ok(quadro)
    }

    /// Trata um aviso da placa. `false` quando nenhum veio até o limite.
    fn acompanhar(&mut self, limite: Instant) -> Result<bool, String> {
        let Some(eventos) = &self.eventos else {
            return Ok(false);
        };
        let tipo = loop {
            // SAFETY: gerador vivo, nesta thread; não bloqueia.
            match unsafe {
                eventos
                    .GetEvent(MF_EVENT_FLAG_NO_WAIT)
                    .and_then(|e| e.GetType())
            } {
                Ok(tipo) => break tipo,
                Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => {
                    if Instant::now() >= limite {
                        return Ok(false);
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(e) => return Err(format!("aviso da placa: {e}")),
            }
        };
        if tipo == METransformNeedInput.0 as u32 {
            self.lugares += 1;
        } else if tipo == METransformHaveOutput.0 as u32 {
            let quadro = self.tirar()?;
            self.prontos.extend(quadro);
        }
        Ok(true)
    }

    /// Um quadro comprimido; `None` se o compressor quer mais entrada antes.
    fn tirar(&self) -> Result<Option<Vec<u8>>, String> {
        let erro = |e: windows::core::Error| format!("tirar o quadro: {e}");
        for _ in 0..3 {
            // SAFETY: só lê o que o compressor pede.
            let pede =
                unsafe { self.transformador.GetOutputStreamInfo(self.saida) }.map_err(erro)?;
            let ele_traz =
                MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0;
            let nossa = (pede.dwFlags & ele_traz as u32 == 0)
                .then(|| amostra_vazia(pede.cbSize))
                .transpose()
                .map_err(erro)?;
            let mut saidas = [MFT_OUTPUT_DATA_BUFFER {
                dwStreamID: self.saida,
                pSample: ManuallyDrop::new(nossa),
                dwStatus: 0,
                pEvents: ManuallyDrop::new(None),
            }];
            let mut estado = 0;
            // SAFETY: `saidas` e `estado` vivem durante a chamada.
            let feito = unsafe {
                self.transformador
                    .ProcessOutput(0, &mut saidas, &mut estado)
            };
            // A posse volta para cá uma vez só, também no erro.
            let [saida] = saidas;
            let amostra = ManuallyDrop::into_inner(saida.pSample);
            drop(ManuallyDrop::into_inner(saida.pEvents));
            match feito {
                Ok(()) => {
                    let quadro = amostra.map(|a| ler(&a)).transpose().map_err(erro)?;
                    return Ok(quadro
                        .filter(|q| !q.is_empty())
                        .map(|q| self.com_cabecalho(q)));
                }
                Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(None),
                // SAFETY: aceita o tipo que o próprio compressor propõe e tenta de novo.
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => unsafe {
                    let tipo = self
                        .transformador
                        .GetOutputAvailableType(self.saida, 0)
                        .map_err(erro)?;
                    self.transformador
                        .SetOutputType(self.saida, &tipo, 0)
                        .map_err(erro)?;
                },
                Err(e) => return Err(erro(e)),
            }
        }
        Err("o compressor muda de formato sem parar".into())
    }

    /// Alguns compressores deixam SPS e PPS só no tipo de saída; o celular precisa deles no quadro.
    fn com_cabecalho(&self, quadro: Vec<u8>) -> Vec<u8> {
        if !tem_chave(&quadro) || codec(&quadro).is_some() {
            return quadro;
        }
        // SAFETY: lê um atributo para um vetor do tamanho que ele mesmo informa.
        let cabecalho = unsafe {
            self.transformador
                .GetOutputCurrentType(self.saida)
                .and_then(|tipo| {
                    let tamanho = tipo.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER)?;
                    let mut dados = vec![0; tamanho as usize];
                    tipo.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut dados, None)?;
                    Ok(dados)
                })
        };
        let mut inteiro = cabecalho.unwrap_or_default();
        inteiro.extend(quadro);
        inteiro
    }

    fn amostra(&self, nv12: &[u8]) -> windows::core::Result<IMFSample> {
        let amostra = amostra_vazia(nv12.len() as u32)?;
        let mut destino = std::ptr::null_mut();
        // SAFETY: o buffer acabou de ser criado com `nv12.len()` bytes; é travado antes da cópia
        // e solto depois dela.
        unsafe {
            let buffer = amostra.GetBufferByIndex(0)?;
            buffer.Lock(&mut destino, None, None)?;
            std::ptr::copy_nonoverlapping(nv12.as_ptr(), destino, nv12.len());
            buffer.Unlock()?;
            buffer.SetCurrentLength(nv12.len() as u32)?;
            amostra.SetSampleTime(self.quadros * DURACAO)?;
            amostra.SetSampleDuration(DURACAO)?;
        }
        Ok(amostra)
    }
}

fn procurar(tipo: MFT_ENUM_FLAG) -> Result<Vec<IMFActivate>, String> {
    let video = |formato| MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: formato,
    };
    let (entrada, saida) = (video(MFVideoFormat_NV12), video(MFVideoFormat_H264));
    let mut lista = std::ptr::null_mut();
    let mut quantos = 0;
    // SAFETY: os ponteiros vivem durante a chamada.
    unsafe {
        MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            tipo | MFT_ENUM_FLAG_SORTANDFILTER,
            Some(&entrada),
            Some(&saida),
            &mut lista,
            &mut quantos,
        )
    }
    .map_err(|e| format!("procurar o compressor: {e}"))?;
    if lista.is_null() {
        return Ok(Vec::new());
    }
    // SAFETY: a lista tem `quantos` itens; cada um passa a ser nosso uma vez, e só a memória da
    // lista é devolvida.
    unsafe {
        let achados = (0..quantos as usize)
            .filter_map(|i| lista.add(i).read())
            .collect();
        CoTaskMemFree(Some(lista.cast()));
        Ok(achados)
    }
}

fn tipo_de_video(formato: &GUID, (l, a): (u32, u32)) -> windows::core::Result<IMFMediaType> {
    let par = |alto: u32, baixo: u32| u64::from(alto) << 32 | u64::from(baixo);
    // SAFETY: cria um objeto e preenche os atributos dele.
    unsafe {
        let tipo = MFCreateMediaType()?;
        tipo.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        tipo.SetGUID(&MF_MT_SUBTYPE, formato)?;
        tipo.SetUINT64(&MF_MT_FRAME_SIZE, par(l, a))?;
        tipo.SetUINT64(&MF_MT_FRAME_RATE, par(QUADROS_POR_SEGUNDO, 1))?;
        tipo.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, par(1, 1))?;
        tipo.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        // As cores de `rgba_para_nv12`; sem dizer, o celular adivinha pelo tamanho.
        tipo.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        tipo.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
        tipo.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
        tipo.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
        Ok(tipo)
    }
}

fn amostra_vazia(tamanho: u32) -> windows::core::Result<IMFSample> {
    // SAFETY: cria os dois objetos e põe um no outro.
    unsafe {
        let amostra = MFCreateSample()?;
        amostra.AddBuffer(&MFCreateMemoryBuffer(tamanho)?)?;
        Ok(amostra)
    }
}

fn ler(amostra: &IMFSample) -> windows::core::Result<Vec<u8>> {
    let (mut dados, mut tamanho) = (std::ptr::null_mut(), 0);
    // SAFETY: entre `Lock` e `Unlock`, `dados` aponta para `tamanho` bytes válidos.
    unsafe {
        let buffer = amostra.ConvertToContiguousBuffer()?;
        buffer.Lock(&mut dados, None, Some(&mut tamanho))?;
        let copia = std::slice::from_raw_parts(dados, tamanho as usize).to_vec();
        buffer.Unlock()?;
        Ok(copia)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::video::tamanho_nv12;

    #[test]
    fn comprime_trinta_quadros() {
        let (l, a) = (640, 360);
        let placa = match Placa::abrir(l, a, 2_000_000) {
            Ok(p) => p,
            // Há Windows sem Media Foundation (as edições N e alguns servidores).
            Err(e) => return eprintln!("sem vídeo neste Windows: {e}"),
        };
        println!("na placa: {}", placa.na_placa());
        let mut saidos = Vec::new();
        for i in 0..30 {
            let mut nv12 = vec![128; tamanho_nv12(l, a)];
            for linha in nv12[..(l * a) as usize]
                .chunks_exact_mut(l as usize)
                .take(40)
            {
                linha[i * 10..i * 10 + 40].fill(235);
            }
            if i == 15 {
                placa.taxa(4_000_000);
            }
            saidos.push(placa.comprimir(nv12, i == 0).unwrap());
        }
        saidos.retain(|q| !q.is_empty());
        assert!(saidos.len() >= 25, "só {} quadros", saidos.len());
        assert!(tem_chave(&saidos[0]));
        assert!(codec(&saidos[0]).is_some());
    }
}
