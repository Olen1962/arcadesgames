//! Efeitos sonoros do jogo Impact!, com ficheiros WAV externos em assets/.

use crate::audio::Beeper;
use std::collections::HashMap;
use std::time::Duration;

const VOLUME: f32 = 0.65;

const FICHEIROS: [&str; 6] = [
    "mixkit-space-deploy-whizz-3003.wav",
    "mixkit-electro-hit-3203.wav",
    "mixkit-space-shot-whoosh-3001.wav",
    "mixkit-space-coin-win-notification-271.wav",
    "mixkit-arcade-space-shooter-dead-notification-272.wav",
    "mixkit-arcade-fast-game-over-233.wav",
];

type Amostras = (u16, u32, Vec<f32>);

pub struct ImpactAudio {
    beeper: Beeper,
    efeitos: HashMap<&'static str, Amostras>,
}

impl ImpactAudio {
    pub fn novo() -> Self {
        let efeitos = FICHEIROS
            .iter()
            .filter_map(|nome| {
                let caminho = format!("assets/{}", nome);
                Beeper::carregar_ficheiro(&caminho)
                    .map(|amostras| (*nome, amostras))
            })
            .collect();

        Self {
            beeper: Beeper::novo(),
            efeitos,
        }
    }

    fn efeito(&self, ficheiro: &str, max_ms: u64) {
        if let Some((canais, taxa, amostras)) = self.efeitos.get(ficheiro) {
            self.beeper.tocar_amostras(
                *canais,
                *taxa,
                amostras,
                VOLUME,
                Duration::from_millis(max_ms),
            );
        }
    }

    /// Interrompe os efeitos anteriores na transição de nível.
    pub fn parar_todos(&self) {
        self.beeper.parar_todos();
    }

    /// Disparo / lançamento da bola.
    pub fn bip_lancar_bola(&self) {
        self.efeito("mixkit-space-deploy-whizz-3003.wav", 420);
    }

    /// Impacto da bola num tijolo.
    pub fn bip_colisao_tijolo(&self) {
        if self.efeitos.contains_key("mixkit-electro-hit-3203.wav") {
            self.efeito("mixkit-electro-hit-3203.wav", 150);
        } else {
            // Alternativa sintetizada quando o WAV não está disponível.
            self.beeper.bip(185.0, 0.055, 0.38);
        }
    }

    /// Impacto da bola na raquete.
    pub fn bip_colisao_paddle(&self) {
        self.efeito("mixkit-space-shot-whoosh-3001.wav", 180);
    }

    /// Recolha de power-up.
    pub fn bip_powerup(&self) {
        self.efeito("mixkit-space-coin-win-notification-271.wav", 510);
    }

    /// Perda de vida.
    pub fn bip_vida_perdida(&self) {
        self.efeito("mixkit-arcade-space-shooter-dead-notification-272.wav", 940);
    }

    /// Fim do jogo.
    pub fn bip_fim_jogo(&self) {
        self.efeito("mixkit-arcade-fast-game-over-233.wav", 730);
    }

    /// Conclusão de nível.
    pub fn bip_nivel_completo(&self) {
        self.efeito("mixkit-space-coin-win-notification-271.wav", 510);
    }
}

impl Default for ImpactAudio {
    fn default() -> Self { Self::novo() }
}
