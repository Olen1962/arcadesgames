//! # audio.rs
//! Reprodução de efeitos sonoros e sintetizador beeper estilo ZX Spectrum.

use rodio::{Decoder, OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Gerenciador de áudio. Mantém um Sink rodio ativo.
pub struct Beeper {
    _stream: Option<OutputStream>,
    sink: Option<Arc<Mutex<Sink>>>,
    ativo: bool,
}

impl Beeper {
    pub fn novo() -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok(result) => result,
            Err(erro) => {
                eprintln!("[AUDIO] Não foi possível abrir a saída de áudio: {erro:?}");
                return Self { _stream: None, sink: None, ativo: false };
            }
        };

        let sink = match Sink::try_new(&stream_handle) {
            Ok(s) => Some(Arc::new(Mutex::new(s))),
            Err(erro) => {
                eprintln!("[AUDIO] Não foi possível criar o Sink: {erro:?}");
                None
            }
        };

        let ativo = sink.is_some();
        Self { _stream: Some(stream), sink, ativo }
    }

    /// Descodifica um ficheiro uma única vez, para manter as amostras em memória.
    pub fn carregar_ficheiro(caminho: &str) -> Option<(u16, u32, Vec<f32>)> {
        let ficheiro = File::open(caminho).map_err(|erro| {
            eprintln!("[AUDIO] Não foi possível abrir '{caminho}': {erro}");
            erro
        }).ok()?;
        let fonte = Decoder::new(BufReader::new(ficheiro)).map_err(|erro| {
            eprintln!("[AUDIO] Não foi possível descodificar '{caminho}': {erro}");
            erro
        }).ok()?;
        let canais = fonte.channels();
        let taxa = fonte.sample_rate();
        let amostras = fonte.convert_samples::<f32>().collect();
        Some((canais, taxa, amostras))
    }

    /// Reproduz amostras já descodificadas, sem acesso ao disco.
    pub fn tocar_amostras(
        &self,
        canais: u16,
        taxa: u32,
        amostras: &[f32],
        volume: f32,
        duracao_maxima: Duration,
    ) {
        if !self.ativo || amostras.is_empty() {
            return;
        }

        let fonte = rodio::buffer::SamplesBuffer::new(canais, taxa, amostras.to_vec())
            .take_duration(duracao_maxima)
            .amplify(volume);

        if let Some(sink) = &self.sink {
            if let Ok(sink) = sink.lock() {
                // O efeito mais recente substitui os anteriores sem deixar o Sink pausado.
                sink.clear();
                sink.append(fonte);
                sink.play();
            }
        }
    }

    /// Interrompe imediatamente o efeito actual e limpa a fila de reprodução.
    pub fn parar_todos(&self) {
        if let Some(sink) = &self.sink {
            if let Ok(sink) = sink.lock() {
                sink.clear();
                sink.play();
            }
        }
    }

    /// Toca um bip de frequência e duração dadas (não bloqueante).
    pub fn bip(&self, frequencia: f32, duracao_segundos: f32, volume: f32) {
        if !self.ativo { return; }
        let amostras = gerar_bip(frequencia, duracao_segundos, volume);
        let fonte = AmostrasFonte { amostras, indice: 0, taxa: 44100, canais: 1 };
        if let Some(sink) = &self.sink {
            if let Ok(sink) = sink.lock() { sink.append(fonte); }
        }
    }
}

impl Default for Beeper {
    fn default() -> Self { Self::novo() }
}

fn gerar_bip(frequencia: f32, duracao_segundos: f32, volume: f32) -> Vec<f32> {
    let taxa: u32 = 44100;
    let num_amostras = (taxa as f32 * duracao_segundos) as usize;
    let mut amostras = Vec::with_capacity(num_amostras);
    let periodo = taxa as f32 / frequencia;

    for i in 0..num_amostras {
        let fase = (i as f32 % periodo) / periodo;
        let valor = if fase < 0.5 { 1.0 } else { -1.0 };
        let env_inicio = ((i as f32) / (num_amostras as f32 * 0.1)).min(1.0);
        let env_fim = 1.0 - (((i as f32) - (num_amostras as f32 * 0.9)).max(0.0) / (num_amostras as f32 * 0.1)).min(1.0);
        amostras.push(valor * volume * env_inicio.min(env_fim));
    }
    amostras
}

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
        } else { None }
    }
}

impl Source for AmostrasFonte {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { self.canais }
    fn sample_rate(&self) -> u32 { self.taxa }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(self.amostras.len() as f32 / self.taxa as f32))
    }
}


/// Gestor reutilizável de efeitos WAV pré-carregados.
#[derive(Clone)]
pub struct WavAudio {
    beeper: std::sync::Arc<Beeper>,
    efeitos: std::sync::Arc<std::collections::HashMap<&'static str, (u16, u32, Vec<f32>)>>,
}

impl WavAudio {
    pub fn novo(jogo: &str, ficheiros: &[&'static str]) -> Self {
        let efeitos = ficheiros.iter().filter_map(|nome| {
            let caminho = format!("{}/assets/{}", env!("CARGO_MANIFEST_DIR"), nome);
            Beeper::carregar_ficheiro(&caminho).map(|amostras| (*nome, amostras))
        }).collect::<std::collections::HashMap<_, _>>();

        eprintln!("[AUDIO] {jogo}: {}/{} efeitos WAV carregados.", efeitos.len(), ficheiros.len());
        Self { beeper: std::sync::Arc::new(Beeper::novo()), efeitos: std::sync::Arc::new(efeitos) }
    }

    pub fn tocar(&self, ficheiro: &str, max_ms: u64, volume: f32) {
        if let Some((canais, taxa, amostras)) = self.efeitos.get(ficheiro) {
            self.beeper.tocar_amostras(
                *canais, *taxa, amostras, volume,
                Duration::from_millis(max_ms),
            );
        }
    }

    pub fn parar_todos(&self) {
        self.beeper.parar_todos();
    }
}
