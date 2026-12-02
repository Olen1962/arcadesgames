//! # audio.rs
//! Sintetizador beeper 1-bit (ondas quadradas) estilo ZX Spectrum.
//! Usa `rodio` para reprodução de áudio procedural sem assets externos.

use rodio::{OutputStream, Source, Sink};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Gerenciador de áudio beeper. Mantém um `Sink` rodio ativo.
pub struct Beeper {
    _stream: Option<OutputStream>,
    sink: Option<Arc<Mutex<Sink>>>,
    ativo: bool,
}

impl Beeper {
    pub fn novo() -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok(result) => result,
            Err(_) => return Self {
                _stream: None,
                sink: None,
                ativo: false,
            },
        };

        let sink = match Sink::try_new(&stream_handle) {
            Ok(s) => Some(Arc::new(Mutex::new(s))),
            Err(_) => None,
        };

        let ativo = sink.is_some();

        Self {
            _stream: Some(stream),
            sink,
            ativo,
        }
    }

    /// Toca um bip de frequência e duração dadas (não bloqueante).
    pub fn bip(&self, frequencia: f32, duracao_segundos: f32, volume: f32) {
        if !self.ativo {
            return;
        }
        let amostras = gerar_bip(frequencia, duracao_segundos, volume);
        let fonte = AmostrasFonte {
            amostras,
            indice: 0,
            taxa: 44100,
            canais: 1,
        };
        if let Some(sink) = &self.sink {
            let sink = sink.lock().unwrap();
            sink.append(fonte);
        }
    }

}

impl Default for Beeper {
    fn default() -> Self {
        Self::novo()
    }
}

/// Gera amostras de onda quadrada para um bip.
fn gerar_bip(frequencia: f32, duracao_segundos: f32, volume: f32) -> Vec<f32> {
    let taxa: u32 = 44100;
    let num_amostras = (taxa as f32 * duracao_segundos) as usize;
    let mut amostras = Vec::with_capacity(num_amostras);

    let periodo = taxa as f32 / frequencia;

    for i in 0..num_amostras {
        let fase = (i as f32 % periodo) / periodo;
        let valor = if fase < 0.5 { 1.0 } else { -1.0 };
        // Envelope simples para evitar clique
        let env_inicio = ((i as f32) / (num_amostras as f32 * 0.1)).min(1.0);
        let env_fim =
            1.0 - (((i as f32) - (num_amostras as f32 * 0.9)).max(0.0) / (num_amostras as f32 * 0.1)).min(1.0);
        let envelope = env_inicio.min(env_fim);
        amostras.push(valor * volume * envelope);
    }

    amostras
}

/// Wrapper para converter Vec<f32> em fonte rodio.
struct AmostrasFonte {
    amostras: Vec<f32>,
    indice: usize,
    taxa: u32,
    canais: u16,
}

impl Iterator for AmostrasFonte {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.indice < self.amostras.len() {
            let amostra = self.amostras[self.indice];
            self.indice += 1;
            Some(amostra)
        } else {
            None
        }
    }
}

impl Source for AmostrasFonte {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.canais
    }

    fn sample_rate(&self) -> u32 {
        self.taxa
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(
            self.amostras.len() as f32 / self.taxa as f32,
        ))
    }
}
